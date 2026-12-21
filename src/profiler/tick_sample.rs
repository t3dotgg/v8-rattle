// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/tick-sample.cc, src/profiler/tick-sample.h

use crate::include::v8_embedder_state_scope::{EmbedderStateTag, embedder_state_tag};
use crate::include::v8_internal::{HEAP_OBJECT_TAG, HEAP_OBJECT_TAG_MASK, Internals, NULL_ADDRESS};
use crate::include::v8_unwinder::{RegisterState, SampleInfo, StateTag, is_external};
use crate::lib::optional::optional_2;
use crate::src::base::memory::memory;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::common::globals::{BITS_PER_BYTE, has_smi_tag};
use crate::src::execution::frame_constants::{InterpreterFrameConstants, UnoptimizedFrameConstants};
use crate::src::execution::frames::{InterpretedFrame, StackFrame, StackFrameIteratorForProfiler};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::vm_state::to_string;
use crate::src::objects::contexts::Context;
use crate::src::profiler::profiler_stats::{ProfilerStats, ProfilerStatsReason};
use crate::src::utils::utils::printf;
use rt::{Place as _, Ptr, Text as _};

/// TickSample captures the information collected for each sample.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TickSample {
    /// Instruction pointer.
    pub pc: Ptr<rt::c_void>,
    /// Top stack value (*sp).
    pub tos: Ptr<rt::c_void>,
    /// Address of the incumbent native context.
    pub context: Ptr<rt::c_void>,
    /// Address of the embedder native context.
    pub embedder_context: Ptr<rt::c_void>,
    pub timestamp: TimeTicks,
    /// Sampling interval used to capture.
    pub sampling_interval: TimeDelta,
    /// The state of the VM.
    pub state: StateTag,
    pub embedder_state: EmbedderStateTag,
    /// Number of captured frames.
    pub frames_count: u16,
    pub has_external_callback: bool,
    /// Whether the sample should update aggregated stats.
    pub update_stats: bool,
    /// An identifier to associate the sample with a trace event.
    pub trace_id: optional_2<usize>,
    /// Embedder-supplied opaque value captured by SampleContextExtractor.
    pub sample_context: Ptr<rt::c_void>,
    /// Call stack.
    pub stack: [Ptr<rt::c_void>; TickSample::MAX_FRAMES_COUNT as usize],
}

impl TickSample {
    #[inline(always)]
    pub unsafe fn external_callback_entry(&self) -> Ptr<Ptr<rt::c_void>> {
        Ptr::new(&raw const self.tos as *mut Ptr<rt::c_void>)
    }
}
const _: () = assert!(size_of::<u16>() * BITS_PER_BYTE as usize >= TickSample::MAX_FRAMES_COUNT_LOG2 as usize);

/// Internal profiling (with --prof + tools/$OS-tick-processor) wants to
/// include the runtime function we're calling. Externally exposed tick
/// samples don't care.
#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum RecordCEntryFrame {
    IncludeCEntryFrame,
    SkipCEntryFrame,
}

impl TickSample {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().pc = Ptr::null();
        *self.external_callback_entry().m() = Ptr::null();
        self.m().context = Ptr::null();
        self.m().embedder_context = Ptr::null();
        self.m().timestamp = TimeTicks::new();
        self.m().sampling_interval = TimeDelta::new();
        self.m().state = StateTag::OTHER;
        self.m().embedder_state = embedder_state_tag::EMPTY;
        self.m().frames_count = 0;
        self.m().has_external_callback = false;
        self.m().update_stats = true;
        self.m().trace_id = optional_2::<usize>::new();
        self.m().sample_context = Ptr::null();
    }

    pub const MAX_FRAMES_COUNT_LOG2: u32 = 8;

    pub const MAX_FRAMES_COUNT: u32 = ((1i32 << Self::MAX_FRAMES_COUNT_LOG2) - 1) as u32;
}

pub unsafe fn is_same_page(ptr1: usize, ptr2: usize) -> bool {
    let page_size: u32 = 4096;
    let mask = !((page_size - 1) as usize);
    (ptr1 & mask) == (ptr2 & mask)
}

/// Check if the code at specified address could potentially be a
/// frame setup code.
pub unsafe fn is_no_frame_region(address: usize) -> bool {
    let pc = Ptr::new(address as *mut u8);
    let mut pattern = IS_NO_FRAME_REGION_PATTERNS.p().cast::<IsNoFrameRegionPattern>();
    while pattern.bytes_count != 0 {
        let mut offset_ptr = pattern.offsets.p().cast::<i32>();
        while *offset_ptr != -1 {
            let offset = *offset_ptr;
            if offset == 0 || is_same_page(address, address.wrapping_sub(offset as usize)) {
                if rt::memcmp(
                    pc.offset((offset as isize).wrapping_neg()).cast::<rt::c_void>(),
                    pattern.bytes.p().cast::<rt::c_void>(),
                    pattern.bytes_count as usize,
                ) == 0
                {
                    return true;
                }
            } else {
                // It is not safe to examine bytes on another page as it might not be
                // allocated thus causing a SEGFAULT.
                // Check the pattern part that's on the same page and
                // pessimistically assume it could be the entire pattern match.
                if rt::memcmp(
                    pc.cast::<rt::c_void>(),
                    pattern.bytes.p().cast::<u8>().offset(offset as isize).cast::<rt::c_void>(),
                    pattern.bytes_count.wrapping_sub(offset) as usize,
                ) == 0
                {
                    return true;
                }
            }
            offset_ptr = offset_ptr.add(1);
        }
        pattern = pattern.add(1);
    }
    false
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IsNoFrameRegionPattern {
    pub bytes_count: i32,
    pub bytes: [u8; 8],
    pub offsets: [i32; 4],
}

pub static IS_NO_FRAME_REGION_PATTERNS: rt::Global<[IsNoFrameRegionPattern; 4]> = rt::Global::new([
    IsNoFrameRegionPattern { bytes_count: 4, bytes: [0x55, 0x48, 0x89, 0xE5, 0, 0, 0, 0], offsets: [0, 1, -1, 0] },
    IsNoFrameRegionPattern { bytes_count: 2, bytes: [0x5D, 0xC2, 0, 0, 0, 0, 0, 0], offsets: [0, 1, -1, 0] },
    IsNoFrameRegionPattern { bytes_count: 2, bytes: [0x5D, 0xC3, 0, 0, 0, 0, 0, 0], offsets: [0, 1, -1, 0] },
    IsNoFrameRegionPattern { bytes_count: 0, bytes: [0; 8], offsets: [0; 4] },
]);

impl TickSample {
    /// Initialize a tick sample from the isolate.
    /// \param isolate The isolate.
    /// \param state Execution state.
    /// \param record_c_entry_frame Include or skip the runtime function.
    /// \param update_stats Whether update the sample to the aggregated stats.
    /// \param use_simulator_reg_state When set to true and V8 is running under a
    ///                               simulator, the method will use the simulator
    ///                               register state rather than the one provided
    ///                               with |state| argument. Otherwise the method
    ///                               will use provided register |state| as is.
    #[cfg_attr(sanitizer, sanitize(address = "off"))]
    pub unsafe fn init(
        &self,
        v8_isolate: Ptr<Isolate>,
        reg_state: Ptr<RegisterState>,
        record_c_entry_frame: RecordCEntryFrame,
        update_stats: bool,
        use_simulator_reg_state: bool,
        sampling_interval: TimeDelta,
        trace_id: optional_2<usize>,
        sample_context: Ptr<rt::c_void>,
    ) {
        self.m().update_stats = update_stats;
        let mut info = rt::room!(SampleInfo);
        rt::object!(regs = RegisterState::construct_copy(reg_state));
        if !Self::get_stack_sample(
            v8_isolate,
            regs,
            record_c_entry_frame,
            self.stack.p().cast(),
            Self::MAX_FRAMES_COUNT as usize,
            info.p(),
            self.state.p(),
            use_simulator_reg_state,
        ) {
            // It is executing JS but failed to collect a stack trace.
            // Mark the sample as spoiled.
            self.m().pc = Ptr::null();
            return;
        }
        if !is_external(self.state) {
            self.m().state = info.vm_state;
        }
        self.m().pc = regs.pc;
        self.m().frames_count = info.frames_count as u16;
        self.m().has_external_callback = !info.external_callback_entry.is_null();
        self.m().context = info.context;
        self.m().embedder_context = info.embedder_context;
        self.m().embedder_state = info.embedder_state;
        if self.has_external_callback {
            *self.external_callback_entry().m() = info.external_callback_entry;
        } else if self.frames_count != 0 {
            // sp register may point at an arbitrary place in memory, make
            // sure sanitizers don't complain about it.
            // Sample potential return address value for frameless invocation of
            // stubs (we'll figure out later, if this value makes sense).

            // TODO(petermarshall): This read causes guard page violations on Windows.
            // Either fix this mechanism for frameless stubs or remove it.
            // tos =
            // i::ReadUnalignedValue<void*>(reinterpret_cast<i::address>(regs.sp));
            self.m().tos = Ptr::null();
        } else {
            self.m().tos = Ptr::null();
        }
        self.m().sampling_interval = sampling_interval;
        self.m().trace_id = trace_id;
        self.m().sample_context = sample_context;
        self.m().timestamp = TimeTicks::now();
    }

    /// Get a call stack sample from the isolate.
    /// \param isolate The isolate.
    /// \param state Register state.
    /// \param record_c_entry_frame Include or skip the runtime function.
    /// \param frames Caller allocated buffer to store stack frames.
    /// \param frames_limit Maximum number of frames to capture. The buffer must
    ///                    be large enough to hold the number of frames.
    /// \param sample_info The sample info is filled up by the function
    ///                   provides number of actual captured stack frames and
    ///                   the current VM state.
    /// \param out_state Output parameter. If non-nullptr pointer is provided,
    ///                 and the execution is currently in a fast API call,
    ///                 records StateTag::EXTERNAL to it. The caller could then
    ///                 use this as a marker to not take into account the actual
    ///                 VM state recorded in |sample_info|. In the case of fast
    ///                 API calls, the VM state must be EXTERNAL, as the callback
    ///                 is always an external C++ function.
    /// \param use_simulator_reg_state When set to true and V8 is running under a
    ///                               simulator, the method will use the simulator
    ///                               register state rather than the one provided
    ///                               with |state| argument. Otherwise the method
    ///                               will use provided register |state| as is.
    /// \note get_stack_sample is thread and signal safe and should only be called
    ///                     when the JS thread is paused or interrupted.
    ///                     Otherwise the behavior is undefined.
    /// IMPORTANT: 'GetStackSample' is sensitive to stack overflows. For this reason
    /// we try not to use any function/method marked as V8_EXPORT_PRIVATE with their
    /// only use-site in 'GetStackSample': The resulting linker stub needs quite
    /// a bit of stack space and has caused stack overflow crashes in the past.
    pub unsafe fn get_stack_sample(
        v8_isolate: Ptr<Isolate>,
        regs: Ptr<RegisterState>,
        record_c_entry_frame: RecordCEntryFrame,
        frames: Ptr<Ptr<rt::c_void>>,
        frames_limit: usize,
        sample_info: Ptr<SampleInfo>,
        out_state: Ptr<StateTag>,
        use_simulator_reg_state: bool,
    ) -> bool {
        let isolate = v8_isolate;
        sample_info.m().frames_count = 0;
        sample_info.m().vm_state = isolate.current_vm_state();
        sample_info.m().external_callback_entry = Ptr::null();
        sample_info.m().embedder_state = embedder_state_tag::EMPTY;
        sample_info.m().embedder_context = Ptr::null();
        sample_info.m().context = Ptr::null();
        if matches!(sample_info.vm_state, StateTag::GC) || v8_isolate.heap_mut().is_in_gc() {
            // GC can happen any time, not directly caused by its caller. Don't collect
            // stacks for it. We check for both GC VMState and is_in_gc, since we can
            // observe LOGGING VM states during GC.
            // TODO(leszeks): We could still consider GC stacks (as long as this isn't a
            // moving GC), e.g. to surface if one particular function is triggering all
            // the GCs. However, this is a user-visible change, and we would need to
            // adjust the symbolizer and devtools to expose this information.
            return true;
        }
        let embedder_state = isolate.current_embedder_state();
        if !embedder_state.is_null() {
            sample_info.m().embedder_context = Ptr::new(embedder_state.native_context_address() as *mut rt::c_void);
            sample_info.m().embedder_state = embedder_state.get_state();
        }
        let top_context = isolate.context();
        if top_context.base.base.ptr() != Context::NO_CONTEXT as usize {
            let top_native_context = top_context.native_context();
            sample_info.m().context = Ptr::new(top_native_context.base.base.ptr() as *mut rt::c_void);
        }
        let mut js_entry_sp = isolate.js_entry_sp();
        if js_entry_sp == 0 {
            // Not executing JS now.
            return true;
        }
        // With stack-switching, the js_entry_sp and current sp may be in different
        // stacks. Use the active stack base instead as the upper bound to correctly
        // validate addresses in the stack frame iterator.
        let stack = isolate.isolate_data_mut().active_stack();
        if !stack.is_null() && !stack.jmpbuf().parent.is_null() {
            js_entry_sp = stack.base();
        }
        rt::dcheck!(!regs.sp.is_null());
        // Check whether we interrupted setup/teardown of a stack frame in JS code.
        // Avoid this check for C++ code, as that would trigger false positives.
        // TODO(petermarshall): Code range is always null on ia32 so this check for
        // is_no_frame_region will never actually run there.
        if !regs.pc.is_null()
            && isolate.heap_mut().code_region().contains(regs.pc.raw() as usize)
            && is_no_frame_region(regs.pc.raw() as usize)
        {
            // The frame is not setup, so it'd be hard to iterate the stack. Bailout.
            ProfilerStats::instance().add_reason(ProfilerStatsReason::NoFrameRegion);
            return false;
        }
        let scope = isolate.external_callback_scope();
        let handler = Isolate::handler(isolate.thread_local_top_mut());
        // If there is a handler on top of the external callback scope then
        // we have already entered JavaScript again and the external callback
        // is not the top function.
        if !scope.is_null() && scope.js_stack_comparable_address() < handler {
            let external_callback_entry_ptr = scope.callback_entrypoint_address();
            sample_info.m().external_callback_entry = if external_callback_entry_ptr.is_null() {
                Ptr::null()
            } else {
                Ptr::new(*external_callback_entry_ptr as *mut rt::c_void)
            };
        }
        // 'Fast API calls' are similar to fast C calls (see frames.cc) in that
        // they don't build an exit frame when entering C from JS. They have the
        // added speciality of having separate "fast" and "default" callbacks, the
        // latter being the regular API callback called before the JS function is
        // optimized. When TurboFan optimizes the JS caller, the fast callback
        // gets executed instead of the default one, therefore we need to store
        // its address in the sample.
        let isolate_data = isolate.isolate_data_mut();
        let fast_c_fp = isolate_data.fast_c_call_caller_fp();
        if fast_c_fp != NULL_ADDRESS && isolate_data.fast_api_call_target() != NULL_ADDRESS {
            sample_info.m().external_callback_entry =
                Ptr::new(ExternalReference::unwrap_redirection(isolate_data.fast_api_call_target()) as *mut rt::c_void);
            if !out_state.is_null() {
                *out_state.m() = StateTag::EXTERNAL;
            }
        }
        rt::local!(
            it = StackFrameIteratorForProfiler::construct(
                isolate,
                regs.pc.raw() as usize,
                regs.fp.raw() as usize,
                regs.sp.raw() as usize,
                regs.lr.raw() as usize,
                js_entry_sp
            )
        );
        if it.done() {
            return true;
        }
        let mut i: usize = 0;
        if matches!(record_c_entry_frame, RecordCEntryFrame::IncludeCEntryFrame)
            && (it.top_frame_type() == StackFrame::EXIT || it.top_frame_type() == StackFrame::BUILTIN_EXIT)
        {
            let v = i;
            i = v.wrapping_add(1);
            *frames.add(v).m() = Ptr::new(ExternalReference::entrypoint_of(isolate.c_function()) as *mut rt::c_void);
        }
        while !it.done() && i < frames_limit {
            'next: {
                if it.frame().is_interpreted() {
                    // For interpreted frames use the bytecode array pointer as the pc.
                    let frame = it.frame().cast::<InterpretedFrame>();
                    // Since the sampler can interrupt execution at any point the
                    // bytecode_array might be garbage, so don't actually dereference it. We
                    // avoid the frame->GetXXX functions since they call Cast<BytecodeArray>,
                    // which has a heap access in its DCHECK.
                    let bytecode_array = *memory::<usize>(
                        frame.fp().wrapping_add(UnoptimizedFrameConstants::BYTECODE_ARRAY_FROM_FP as usize),
                    );
                    let bytecode_offset = *memory::<usize>(
                        frame.fp().wrapping_add(InterpreterFrameConstants::BYTECODE_OFFSET_FROM_FP as usize),
                    );
                    // If the bytecode array is a heap object and the bytecode offset is a
                    // Smi, use those, otherwise fall back to using the frame's pc.
                    if (bytecode_array as u32 as isize & HEAP_OBJECT_TAG_MASK) == HEAP_OBJECT_TAG as isize
                        && has_smi_tag!(bytecode_offset as u32)
                    {
                        let v = i;
                        i += 1;
                        *frames.add(v).m() =
                            Ptr::new(bytecode_array.wrapping_add(Internals::smi_value(bytecode_offset) as usize)
                                as *mut rt::c_void);
                        break 'next;
                    }
                }
                // For arm64, the PC for the frame sometimes doesn't come from the stack,
                // but from the link register instead. For this reason, we skip
                // authenticating it.
                let v = i;
                i = v.wrapping_add(1);
                *frames.add(v).m() = Ptr::new(it.frame().unauthenticated_pc() as *mut rt::c_void);
            }
            it.advance();
        }
        sample_info.m().frames_count = i;
        true
    }

    pub unsafe fn print(&self) {
        printf(c"TickSample: at %p\n".p(), rt::va!(self.p()));
        printf(c" - state: %s\n".p(), rt::va!(to_string(self.state)));
        printf(c" - pc: %p\n".p(), rt::va!(self.pc));
        printf(c" - stack: (%u frames)\n".p(), rt::va!(self.frames_count as i32));
        let mut i: u32 = 0;
        while i < self.frames_count as u32 {
            printf(c"    %p\n".p(), rt::va!(*self.stack.p().cast::<Ptr<rt::c_void>>().offset(i as isize)));
            i += 1;
        }
        printf(c" - has_external_callback: %d\n".p(), rt::va!(self.has_external_callback as i32));
        printf(
            c" - %s: %p\n".p(),
            rt::va!(if self.has_external_callback { c"external_callback_entry".p() } else { c"tos".p() }, self.tos),
        );
        printf(c" - update_stats: %d\n".p(), rt::va!(self.update_stats as i32));
        printf(c" - sampling_interval: %ld\n".p(), rt::va!(self.sampling_interval.in_microseconds()));
        printf(c"\n".p(), rt::va!());
    }
}

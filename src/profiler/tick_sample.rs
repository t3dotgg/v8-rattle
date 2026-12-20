// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/tick-sample.cc, src/profiler/tick-sample.h

use crate::include::v8_embedder_state_scope::EmbedderStateTag;
use crate::include::v8_internal::{HEAP_OBJECT_TAG, HEAP_OBJECT_TAG_MASK, Internals, NULL_ADDRESS};
use crate::include::v8_unwinder::{RegisterState, SampleInfo, StateTag, is_external};
use crate::lib::optional::optional;
use crate::src::base::memory::memory;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::common::globals::{BITS_PER_BYTE, has_smi_tag};
use crate::src::execution::embedder_state::EmbedderState;
use crate::src::execution::frame_constants::{InterpreterFrameConstants, UnoptimizedFrameConstants};
use crate::src::execution::frames::{InterpretedFrame, StackFrame, StackFrameIteratorBase, StackFrameIteratorForProfiler};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::vm_state::{ExternalCallbackScope, to_string};
use crate::src::heap::heap::Heap;
use crate::src::objects::contexts::Context;
use crate::src::profiler::profiler_stats::{ProfilerStats, ProfilerStatsReason};
use crate::src::utils::utils::print_f;
use crate::src::wasm::stacks::StackMemory;

/// TickSample captures the information collected for each sample.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TickSample {
    /// Instruction pointer.
    pub pc: *mut rt::c_void,
    /// Top stack value (*sp).
    pub tos: *mut rt::c_void,
    /// Address of the incumbent native context.
    pub context: *mut rt::c_void,
    /// Address of the embedder native context.
    pub embedder_context: *mut rt::c_void,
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
    pub trace_id: optional<usize>,
    /// Embedder-supplied opaque value captured by SampleContextExtractor.
    pub sample_context: *mut rt::c_void,
    /// Call stack.
    pub stack: [*mut rt::c_void; TickSample::MAX_FRAMES_COUNT as usize],
}

impl TickSample {
    #[inline(always)]
    pub unsafe fn external_callback_entry(&self) -> *mut *mut rt::c_void { &raw const self.tos as *mut *mut rt::c_void }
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
    pub unsafe fn construct(this: *mut Self) {
        (*this).pc = std::ptr::null_mut::<rt::c_void>();
        *(*this).external_callback_entry() = std::ptr::null_mut::<rt::c_void>();
        (*this).context = std::ptr::null_mut::<rt::c_void>();
        (*this).embedder_context = std::ptr::null_mut::<rt::c_void>();
        (*this).timestamp = TimeTicks::new();
        (*this).sampling_interval = TimeDelta::new();
        (*this).state = StateTag::OTHER;
        (*this).embedder_state = EmbedderStateTag::EMPTY;
        (*this).frames_count = 0;
        (*this).has_external_callback = false;
        (*this).update_stats = true;
        (*this).trace_id = optional::<usize>::new_2();
        (*this).sample_context = std::ptr::null_mut::<rt::c_void>();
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
    let pc = address as *mut u8;
    let mut pattern = IS_NO_FRAME_REGION_PATTERNS.p() as *mut IsNoFrameRegionPattern;
    while (*pattern).bytes_count != 0 {
        let mut offset_ptr = &raw mut (*pattern).offsets as *mut i32;
        while *offset_ptr != -1 {
            let offset = *offset_ptr;
            if offset == 0 || is_same_page(address, address.wrapping_sub(offset as usize)) {
                if rt::memcmp(
                    pc.offset((offset as isize).wrapping_neg()) as *const rt::c_void,
                    &raw mut (*pattern).bytes as *const rt::c_void,
                    (*pattern).bytes_count as usize,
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
                    pc as *const rt::c_void,
                    (&raw mut (*pattern).bytes as *mut u8).offset(offset as isize) as *const rt::c_void,
                    (*pattern).bytes_count.wrapping_sub(offset) as usize,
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
    /// *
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
    pub unsafe fn init(
        this: *mut Self,
        v8_isolate: *mut Isolate,
        reg_state: *const RegisterState,
        record_c_entry_frame: RecordCEntryFrame,
        update_stats: bool,
        use_simulator_reg_state: bool,
        sampling_interval: TimeDelta,
        trace_id: optional<usize>,
        sample_context: *mut rt::c_void,
    ) {
        (*this).update_stats = update_stats;
        let mut info = rt::room!(SampleInfo);
        rt::object!(regs = RegisterState::construct_copy(reg_state));
        if !Self::get_stack_sample(
            v8_isolate,
            regs,
            record_c_entry_frame,
            &raw mut (*this).stack as *mut *mut rt::c_void,
            Self::MAX_FRAMES_COUNT as usize,
            &raw mut info,
            &raw mut (*this).state,
            use_simulator_reg_state,
        ) {
            // It is executing JS but failed to collect a stack trace.
            // Mark the sample as spoiled.
            (*this).pc = std::ptr::null_mut::<rt::c_void>();
            return;
        }
        if !is_external((*this).state) {
            (*this).state = info.vm_state;
        }
        (*this).pc = (*regs).pc;
        (*this).frames_count = info.frames_count as u16;
        (*this).has_external_callback = !info.external_callback_entry.is_null();
        (*this).context = info.context;
        (*this).embedder_context = info.embedder_context;
        (*this).embedder_state = info.embedder_state;
        if (*this).has_external_callback {
            *(*this).external_callback_entry() = info.external_callback_entry;
        } else if (*this).frames_count != 0 {
            // sp register may point at an arbitrary place in memory, make
            // sure sanitizers don't complain about it.
            // Sample potential return address value for frameless invocation of
            // stubs (we'll figure out later, if this value makes sense).

            // TODO(petermarshall): This read causes guard page violations on Windows.
            // Either fix this mechanism for frameless stubs or remove it.
            // tos =
            // i::ReadUnalignedValue<void*>(reinterpret_cast<i::address>(regs.sp));
            (*this).tos = std::ptr::null_mut::<rt::c_void>();
        } else {
            (*this).tos = std::ptr::null_mut::<rt::c_void>();
        }
        (*this).sampling_interval = sampling_interval;
        (*this).trace_id = trace_id;
        (*this).sample_context = sample_context;
        (*this).timestamp = TimeTicks::now();
    }

    /// *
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
        v8_isolate: *mut Isolate,
        regs: *mut RegisterState,
        record_c_entry_frame: RecordCEntryFrame,
        frames: *mut *mut rt::c_void,
        frames_limit: usize,
        sample_info: *mut SampleInfo,
        out_state: *mut StateTag,
        use_simulator_reg_state: bool,
    ) -> bool {
        let isolate = v8_isolate;
        (*sample_info).frames_count = 0;
        (*sample_info).vm_state = Isolate::current_vm_state(isolate);
        (*sample_info).external_callback_entry = std::ptr::null_mut::<rt::c_void>();
        (*sample_info).embedder_state = EmbedderStateTag::EMPTY;
        (*sample_info).embedder_context = std::ptr::null_mut::<rt::c_void>();
        (*sample_info).context = std::ptr::null_mut::<rt::c_void>();
        if matches!((*sample_info).vm_state, StateTag::GC) || Heap::is_in_gc(Isolate::heap(v8_isolate)) {
            // GC can happen any time, not directly caused by its caller. Don't collect
            // stacks for it. We check for both GC VMState and is_in_gc, since we can
            // observe LOGGING VM states during GC.
            // TODO(leszeks): We could still consider GC stacks (as long as this isn't a
            // moving GC), e.g. to surface if one particular function is triggering all
            // the GCs. However, this is a user-visible change, and we would need to
            // adjust the symbolizer and devtools to expose this information.
            return true;
        }
        let embedder_state = Isolate::current_embedder_state(isolate);
        if !embedder_state.is_null() {
            (*sample_info).embedder_context = EmbedderState::native_context_address(embedder_state) as *mut rt::c_void;
            (*sample_info).embedder_state = EmbedderState::get_state(embedder_state);
        }
        let top_context = Isolate::context(isolate);
        if top_context.base.base.ptr() != Context::NO_CONTEXT as usize {
            let top_native_context = Context::native_context(top_context.arrow());
            (*sample_info).context = top_native_context.base.base.ptr() as *mut rt::c_void;
        }
        let mut js_entry_sp = Isolate::js_entry_sp(isolate);
        if js_entry_sp == 0 {
            // Not executing JS now.
            return true;
        }
        // With stack-switching, the js_entry_sp and current sp may be in different
        // stacks. Use the active stack base instead as the upper bound to correctly
        // validate addresses in the stack frame iterator.
        let stack = IsolateData::active_stack(Isolate::isolate_data_mut(isolate));
        if !stack.is_null() && !(*StackMemory::jmpbuf(stack)).parent.is_null() {
            js_entry_sp = StackMemory::base(stack);
        }
        // Check whether we interrupted setup/teardown of a stack frame in JS code.
        // Avoid this check for C++ code, as that would trigger false positives.
        // TODO(petermarshall): Code range is always null on ia32 so this check for
        // is_no_frame_region will never actually run there.
        if !(*regs).pc.is_null()
            && (*Heap::code_region(Isolate::heap(isolate))).contains((*regs).pc as usize)
            && is_no_frame_region((*regs).pc as usize)
        {
            // The frame is not setup, so it'd be hard to iterate the stack. Bailout.
            ProfilerStats::add_reason(ProfilerStats::instance(), ProfilerStatsReason::NoFrameRegion);
            return false;
        }
        let scope = Isolate::external_callback_scope(isolate);
        let handler = Isolate::handler(Isolate::thread_local_top(isolate));
        // If there is a handler on top of the external callback scope then
        // we have already entered JavaScript again and the external callback
        // is not the top function.
        if !scope.is_null() && ExternalCallbackScope::js_stack_comparable_address(scope) < handler {
            let external_callback_entry_ptr = ExternalCallbackScope::callback_entrypoint_address(scope);
            (*sample_info).external_callback_entry = if external_callback_entry_ptr.is_null() {
                std::ptr::null_mut::<rt::c_void>()
            } else {
                *external_callback_entry_ptr as *mut rt::c_void
            };
        }
        // 'Fast API calls' are similar to fast C calls (see frames.cc) in that
        // they don't build an exit frame when entering C from JS. They have the
        // added speciality of having separate "fast" and "default" callbacks, the
        // latter being the regular API callback called before the JS function is
        // optimized. When TurboFan optimizes the JS caller, the fast callback
        // gets executed instead of the default one, therefore we need to store
        // its address in the sample.
        let isolate_data = Isolate::isolate_data_mut(isolate);
        let fast_c_fp = IsolateData::fast_c_call_caller_fp(isolate_data);
        if fast_c_fp != NULL_ADDRESS && IsolateData::fast_api_call_target(isolate_data) != NULL_ADDRESS {
            (*sample_info).external_callback_entry =
                ExternalReference::unwrap_redirection(IsolateData::fast_api_call_target(isolate_data))
                    as *mut rt::c_void;
            if !out_state.is_null() {
                *out_state = StateTag::EXTERNAL;
            }
        }
        rt::local!(
            it = StackFrameIteratorForProfiler::construct(
                isolate,
                (*regs).pc as usize,
                (*regs).fp as usize,
                (*regs).sp as usize,
                (*regs).lr as usize,
                js_entry_sp
            )
        );
        if StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
            return true;
        }
        let mut i: usize = 0;
        if matches!(record_c_entry_frame, RecordCEntryFrame::IncludeCEntryFrame)
            && (StackFrameIteratorForProfiler::top_frame_type(it) == StackFrame::EXIT
                || StackFrameIteratorForProfiler::top_frame_type(it) == StackFrame::BUILTIN_EXIT)
        {
            let v = i;
            i = v.wrapping_add(1);
            *frames.add(v) = ExternalReference::entrypoint_of(Isolate::c_function(isolate)) as *mut rt::c_void;
        }
        while !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) && i < frames_limit {
            'next: {
                if StackFrame::is_interpreted(StackFrameIteratorForProfiler::frame(it)) {
                    // For interpreted frames use the bytecode array pointer as the pc.
                    let frame = StackFrameIteratorForProfiler::frame(it) as *mut InterpretedFrame;
                    // Since the sampler can interrupt execution at any point the
                    // bytecode_array might be garbage, so don't actually dereference it. We
                    // avoid the frame->GetXXX functions since they call Cast<BytecodeArray>,
                    // which has a heap access in its DCHECK.
                    let bytecode_array = *memory::<usize>(
                        StackFrame::fp(frame as *const StackFrame)
                            .wrapping_add(UnoptimizedFrameConstants::BYTECODE_ARRAY_FROM_FP as usize),
                    );
                    let bytecode_offset = *memory::<usize>(
                        StackFrame::fp(frame as *const StackFrame)
                            .wrapping_add(InterpreterFrameConstants::BYTECODE_OFFSET_FROM_FP as usize),
                    );
                    // If the bytecode array is a heap object and the bytecode offset is a
                    // Smi, use those, otherwise fall back to using the frame's pc.
                    if (bytecode_array as u32 as isize & HEAP_OBJECT_TAG_MASK) == HEAP_OBJECT_TAG as isize
                        && has_smi_tag!(bytecode_offset as u32)
                    {
                        let v = i;
                        i += 1;
                        *frames.add(v) = bytecode_array.wrapping_add(Internals::smi_value(bytecode_offset) as usize)
                            as *mut rt::c_void;
                        break 'next;
                    }
                }
                // For arm64, the PC for the frame sometimes doesn't come from the stack,
                // but from the link register instead. For this reason, we skip
                // authenticating it.
                let v = i;
                i = v.wrapping_add(1);
                *frames.add(v) =
                    StackFrame::unauthenticated_pc(StackFrameIteratorForProfiler::frame(it)) as *mut rt::c_void;
            }
            StackFrameIteratorForProfiler::advance(it);
        }
        (*sample_info).frames_count = i;
        true
    }

    pub unsafe fn print(this: *const Self) {
        print_f(c"TickSample: at %p\n".as_ptr(), rt::va!(this));
        print_f(c" - state: %s\n".as_ptr(), rt::va!(to_string((*this).state)));
        print_f(c" - pc: %p\n".as_ptr(), rt::va!((*this).pc));
        print_f(c" - stack: (%u frames)\n".as_ptr(), rt::va!((*this).frames_count as i32));
        let mut i: u32 = 0;
        while i < (*this).frames_count as u32 {
            print_f(
                c"    %p\n".as_ptr(),
                rt::va!(*(&raw const (*this).stack as *const *mut rt::c_void).offset(i as isize)),
            );
            i += 1;
        }
        print_f(c" - has_external_callback: %d\n".as_ptr(), rt::va!((*this).has_external_callback as i32));
        print_f(
            c" - %s: %p\n".as_ptr(),
            rt::va!(
                if (*this).has_external_callback { c"external_callback_entry".as_ptr() } else { c"tos".as_ptr() },
                (*this).tos
            ),
        );
        print_f(c" - update_stats: %d\n".as_ptr(), rt::va!((*this).update_stats as i32));
        print_f(
            c" - sampling_interval: %ld\n".as_ptr(),
            rt::va!(TimeDelta::in_microseconds(&raw const (*this).sampling_interval)),
        );
        print_f(c"\n".as_ptr(), rt::va!());
    }
}

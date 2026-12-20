// Copyright 2013 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/tick-sample.cc, src/profiler/tick-sample.h

use crate::include::v8_embedder_state_scope::{EmbedderStateTag, embedder_state_tag};
use crate::include::v8_internal::{Internals, kHeapObjectTag, kHeapObjectTagMask, kNullAddress, kSmiTag, kSmiTagMask};
use crate::include::v8_unwinder::{EXTERNAL, GC, IsExternal, OTHER, RegisterState, SampleInfo, StateTag};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::base::memory::Memory;
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::codegen::external_reference::ExternalReference;
use crate::src::common::globals::kBitsPerByte;
use crate::src::execution::embedder_state::EmbedderState;
use crate::src::execution::frame_constants::{InterpreterFrameConstants, UnoptimizedFrameConstants};
use crate::src::execution::frames::{InterpretedFrame, StackFrame, StackFrameIteratorBase, StackFrameIteratorForProfiler};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::isolate_data::IsolateData;
use crate::src::execution::vm_state::{ExternalCallbackScope, ToString};
use crate::src::heap::heap::Heap;
use crate::src::objects::contexts::Context;
use crate::src::profiler::profiler_stats::ProfilerStats;
use crate::src::utils::utils::PrintF;
use crate::src::wasm::stacks::StackMemory;

pub unsafe fn IsSamePage(ptr1: usize, ptr2: usize) -> bool {
    let kPageSize: u32 = 4096;
    let mask = !(kPageSize.wrapping_sub(1) as usize);
    (ptr1 & mask) == (ptr2 & mask)
}

/// Check if the code at specified address could potentially be a
/// frame setup code.
pub unsafe fn IsNoFrameRegion(address: usize) -> bool {
    let pc = address as *mut u8;
    let mut pattern = IsNoFrameRegion_patterns.p() as *mut IsNoFrameRegion_Pattern;
    while (*pattern).bytes_count != 0 {
        let mut offset_ptr = &raw mut (*pattern).offsets as *mut i32;
        while *offset_ptr != -1 {
            let offset = *offset_ptr;
            if offset == 0 || IsSamePage(address, address.wrapping_sub(offset as usize)) {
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
pub struct IsNoFrameRegion_Pattern {
    pub bytes_count: i32,
    pub bytes: [u8; 8],
    pub offsets: [i32; 4],
}

pub static IsNoFrameRegion_patterns: rt::Global<[IsNoFrameRegion_Pattern; 4]> = rt::Global::new([
    IsNoFrameRegion_Pattern { bytes_count: 4, bytes: [0x55, 0x48, 0x89, 0xE5, 0, 0, 0, 0], offsets: [0, 1, -1, 0] },
    IsNoFrameRegion_Pattern { bytes_count: 2, bytes: [0x5D, 0xC2, 0, 0, 0, 0, 0, 0], offsets: [0, 1, -1, 0] },
    IsNoFrameRegion_Pattern { bytes_count: 2, bytes: [0x5D, 0xC3, 0, 0, 0, 0, 0, 0], offsets: [0, 1, -1, 0] },
    IsNoFrameRegion_Pattern { bytes_count: 0, bytes: [0; 8], offsets: [0; 4] },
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
    pub unsafe fn Init(
        this: *mut Self,
        v8_isolate: *mut Isolate,
        reg_state: *const RegisterState,
        record_c_entry_frame: TickSample_RecordCEntryFrame,
        update_stats: bool,
        use_simulator_reg_state: bool,
        sampling_interval: TimeDelta,
        trace_id: __Cr_optional_15d95<usize>,
        sample_context: *mut rt::c_void,
    ) {
        (*this).update_stats_ = update_stats;
        let mut info = rt::room!(SampleInfo);
        rt::local!(regs, RegisterState);
        RegisterState::ctor_RegisterState_ref(regs, reg_state);
        let _regs = rt::guard(regs);
        if !Self::GetStackSample(
            v8_isolate,
            regs,
            record_c_entry_frame,
            &raw mut (*this).stack as *mut *mut rt::c_void,
            Self::kMaxFramesCount as usize,
            &raw mut info,
            &raw mut (*this).state,
            use_simulator_reg_state,
        ) {
            // It is executing JS but failed to collect a stack trace.
            // Mark the sample as spoiled.
            (*this).pc = std::ptr::null_mut::<rt::c_void>();
            return;
        }
        if !IsExternal((*this).state) {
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
            // i::ReadUnalignedValue<void*>(reinterpret_cast<i::Address>(regs.sp));
            (*this).tos = std::ptr::null_mut::<rt::c_void>();
        } else {
            (*this).tos = std::ptr::null_mut::<rt::c_void>();
        }
        (*this).sampling_interval_ = sampling_interval;
        (*this).trace_id_ = trace_id;
        (*this).sample_context_ = sample_context;
        (*this).timestamp = TimeTicks::Now();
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
    /// \note GetStackSample is thread and signal safe and should only be called
    ///                     when the JS thread is paused or interrupted.
    ///                     Otherwise the behavior is undefined.
    /// IMPORTANT: 'GetStackSample' is sensitive to stack overflows. For this reason
    /// we try not to use any function/method marked as V8_EXPORT_PRIVATE with their
    /// only use-site in 'GetStackSample': The resulting linker stub needs quite
    /// a bit of stack space and has caused stack overflow crashes in the past.
    pub unsafe fn GetStackSample(
        v8_isolate: *mut Isolate,
        regs: *mut RegisterState,
        record_c_entry_frame: TickSample_RecordCEntryFrame,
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
        (*sample_info).embedder_state = embedder_state_tag::EMPTY;
        (*sample_info).embedder_context = std::ptr::null_mut::<rt::c_void>();
        (*sample_info).context = std::ptr::null_mut::<rt::c_void>();
        if (*sample_info).vm_state == GC || Heap::IsInGC(Isolate::heap(v8_isolate)) {
            // GC can happen any time, not directly caused by its caller. Don't collect
            // stacks for it. We check for both GC VMState and IsInGC, since we can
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
            (*sample_info).embedder_state = EmbedderState::GetState(embedder_state);
        }
        let top_context = Isolate::context(isolate);
        if top_context.base.base.ptr() != Context::kNoContext as usize {
            let top_native_context = Context::native_context(top_context.op_arrow());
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
        let stack = IsolateData::active_stack(Isolate::isolate_data(isolate));
        if !stack.is_null() && !(*StackMemory::jmpbuf(stack)).parent.is_null() {
            js_entry_sp = StackMemory::base(stack);
        }
        // Check whether we interrupted setup/teardown of a stack frame in JS code.
        // Avoid this check for C++ code, as that would trigger false positives.
        // TODO(petermarshall): Code range is always null on ia32 so this check for
        // IsNoFrameRegion will never actually run there.
        if !(*regs).pc.is_null()
            && (*Heap::code_region(Isolate::heap(isolate))).contains((*regs).pc as usize)
            && IsNoFrameRegion((*regs).pc as usize)
        {
            // The frame is not setup, so it'd be hard to iterate the stack. Bailout.
            ProfilerStats::AddReason(ProfilerStats::Instance(), ProfilerStats::kNoFrameRegion);
            return false;
        }
        let scope = Isolate::external_callback_scope(isolate);
        let handler = Isolate::handler(Isolate::thread_local_top(isolate));
        // If there is a handler on top of the external callback scope then
        // we have already entered JavaScript again and the external callback
        // is not the top function.
        if !scope.is_null() && ExternalCallbackScope::JSStackComparableAddress(scope) < handler {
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
        let isolate_data = Isolate::isolate_data(isolate);
        let fast_c_fp = IsolateData::fast_c_call_caller_fp(isolate_data);
        if fast_c_fp != kNullAddress && IsolateData::fast_api_call_target(isolate_data) != kNullAddress {
            (*sample_info).external_callback_entry =
                ExternalReference::UnwrapRedirection(IsolateData::fast_api_call_target(isolate_data))
                    as *mut rt::c_void;
            if !out_state.is_null() {
                *out_state = EXTERNAL;
            }
        }
        rt::local!(it, StackFrameIteratorForProfiler);
        StackFrameIteratorForProfiler::ctor(
            it,
            isolate,
            (*regs).pc as usize,
            (*regs).fp as usize,
            (*regs).sp as usize,
            (*regs).lr as usize,
            js_entry_sp,
        );
        if StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
            return true;
        }
        let mut i: usize = 0;
        if record_c_entry_frame == Self::kIncludeCEntryFrame
            && (StackFrameIteratorForProfiler::top_frame_type(it) == StackFrame::EXIT
                || StackFrameIteratorForProfiler::top_frame_type(it) == StackFrame::BUILTIN_EXIT)
        {
            let v_1 = i;
            i = v_1.wrapping_add(1);
            *frames.add(v_1) = ExternalReference::EntrypointOf(Isolate::c_function(isolate)) as *mut rt::c_void;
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
                    let bytecode_array = *Memory::<usize>(
                        StackFrame::fp(frame as *const StackFrame)
                            .wrapping_add(UnoptimizedFrameConstants::kBytecodeArrayFromFp as usize),
                    );
                    let bytecode_offset = *Memory::<usize>(
                        StackFrame::fp(frame as *const StackFrame)
                            .wrapping_add(InterpreterFrameConstants::kBytecodeOffsetFromFp as usize),
                    );
                    // If the bytecode array is a heap object and the bytecode offset is a
                    // Smi, use those, otherwise fall back to using the frame's pc.
                    if (bytecode_array as u32 as isize & kHeapObjectTagMask) == kHeapObjectTag as isize
                        && (bytecode_offset as u32 as isize & kSmiTagMask) == kSmiTag as isize
                    {
                        let v_2 = i;
                        i = v_2.wrapping_add(1);
                        *frames.add(v_2) = bytecode_array.wrapping_add(Internals::SmiValue(bytecode_offset) as usize)
                            as *mut rt::c_void;
                        break 'next;
                    }
                }
                // For arm64, the PC for the frame sometimes doesn't come from the stack,
                // but from the link register instead. For this reason, we skip
                // authenticating it.
                let v_3 = i;
                i = v_3.wrapping_add(1);
                *frames.add(v_3) =
                    StackFrame::unauthenticated_pc(StackFrameIteratorForProfiler::frame(it)) as *mut rt::c_void;
            }
            StackFrameIteratorForProfiler::Advance(it);
        }
        (*sample_info).frames_count = i;
        true
    }

    pub unsafe fn print(this: *const Self) {
        PrintF(c"TickSample: at %p\n".as_ptr(), rt::va!(this));
        PrintF(c" - state: %s\n".as_ptr(), rt::va!(ToString((*this).state)));
        PrintF(c" - pc: %p\n".as_ptr(), rt::va!((*this).pc));
        PrintF(c" - stack: (%u frames)\n".as_ptr(), rt::va!((*this).frames_count as i32));
        let mut i: u32 = 0;
        while i < (*this).frames_count as u32 {
            PrintF(
                c"    %p\n".as_ptr(),
                rt::va!(*(&raw const (*this).stack as *const *mut rt::c_void).offset(i as isize)),
            );
            i = i.wrapping_add(1);
        }
        PrintF(c" - has_external_callback: %d\n".as_ptr(), rt::va!((*this).has_external_callback as i32));
        PrintF(
            c" - %s: %p\n".as_ptr(),
            rt::va!(
                if (*this).has_external_callback { c"external_callback_entry".as_ptr() } else { c"tos".as_ptr() },
                (*this).tos
            ),
        );
        PrintF(c" - update_stats: %d\n".as_ptr(), rt::va!((*this).update_stats_ as i32));
        PrintF(
            c" - sampling_interval: %ld\n".as_ptr(),
            rt::va!(TimeDelta::InMicroseconds(&raw const (*this).sampling_interval_)),
        );
        PrintF(c"\n".as_ptr(), rt::va!());
    }
}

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
    pub sampling_interval_: TimeDelta,
    /// The state of the VM.
    pub state: StateTag,
    pub embedder_state: EmbedderStateTag,
    /// Number of captured frames.
    pub frames_count: u16,
    pub has_external_callback: bool,
    /// Whether the sample should update aggregated stats.
    pub update_stats_: bool,
    /// An identifier to associate the sample with a trace event.
    pub trace_id_: __Cr_optional_15d95<usize>,
    /// Embedder-supplied opaque value captured by SampleContextExtractor.
    pub sample_context_: *mut rt::c_void,
    /// Call stack.
    pub stack: [*mut rt::c_void; TickSample::kMaxFramesCount as usize],
}

impl TickSample {
    #[inline(always)]
    pub unsafe fn external_callback_entry(&self) -> *mut *mut rt::c_void {
        (&raw const *self as *mut u8).add(8) as *mut *mut rt::c_void
    }
}
const _: () = assert!(size_of::<u16>() * kBitsPerByte as usize >= TickSample::kMaxFramesCountLog2 as usize);

/// Internal profiling (with --prof + tools/$OS-tick-processor) wants to
/// include the runtime function we're calling. Externally exposed tick
/// samples don't care.
pub type TickSample_RecordCEntryFrame = u32;
impl TickSample {
    pub const kIncludeCEntryFrame: TickSample_RecordCEntryFrame = 0;
    pub const kSkipCEntryFrame: TickSample_RecordCEntryFrame = 1;

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).pc = std::ptr::null_mut::<rt::c_void>();
        *(*this).external_callback_entry() = std::ptr::null_mut::<rt::c_void>();
        (*this).context = std::ptr::null_mut::<rt::c_void>();
        (*this).embedder_context = std::ptr::null_mut::<rt::c_void>();
        (*this).timestamp = TimeTicks::new();
        (*this).sampling_interval_ = TimeDelta::new();
        (*this).state = OTHER;
        (*this).embedder_state = embedder_state_tag::EMPTY;
        (*this).frames_count = 0;
        (*this).has_external_callback = false;
        (*this).update_stats_ = true;
        (*this).trace_id_ = __Cr_optional_15d95::<usize>::__Cr_new_2e22f();
        (*this).sample_context_ = std::ptr::null_mut::<rt::c_void>();
    }

    pub const kMaxFramesCountLog2: u32 = 8;

    pub const kMaxFramesCount: u32 = ((1i32 << Self::kMaxFramesCountLog2) - 1) as u32;
}

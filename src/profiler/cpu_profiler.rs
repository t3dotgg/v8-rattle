// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/cpu-profiler-inl.h, src/profiler/cpu-profiler.cc, src/profiler/cpu-profiler.h

use crate::builtin_definitions::builtin;
use crate::include::v8_internal::KB;
use crate::include::v8_platform::TracingController_vtable;
use crate::include::v8_profiler::{
    CpuProfileDeoptFrame, CpuProfilingLoggingMode, CpuProfilingNamingMode, CpuProfilingOptions, CpuProfilingResult,
    cpu_profiling_status, kEagerLogging, kLazyLogging,
};
use crate::include::v8_source_location::SourceLocation;
use crate::include::v8_unwinder::{EXTERNAL, JS, RegisterState};
use crate::lib::__atomic::atomic::{__Cr___atomic_base_65f19, __Cr___atomic_base_b8bb1, __Cr_atomic_d82f7, atomic_u32};
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::lib::__compare::ordering::{
    _CmpUnspecifiedParam, __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4,
    __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185,
};
use crate::lib::__hash_table::{__hash_iterator, __hash_node_3fde};
use crate::lib::__memory::unique_ptr::{
    unique_ptr_CpuProfilesCollection, unique_ptr_DiscardedSamplesDelegate, unique_ptr_ProfilerCodeObserver,
    unique_ptr_ProfilerEventsProcessor, unique_ptr_ProfilerListener, unique_ptr_ProfilingScope, unique_ptr_Sampler,
    unique_ptr_Symbolizer,
};
use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::{vector_CpuProfileDeoptFrame, vector_unique_ptr_CpuProfile};
use crate::lib::unordered_map::{__Cr_op_eq_T_T_95895, __hash_map_iterator};
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::atomicops::{Acquire_Load_isize, Relaxed_Load_i8, Release_Store_isize};
use crate::src::base::lazy_instance::LeakyObject;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::condition_variable::ConditionVariable;
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::platform::{Thread, Thread_Options};
use crate::src::base::platform::time::{TimeDelta, TimeTicks};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::builtins::builtins::{Builtin, Builtins, op_inc};
use crate::src::copies::lib::__memory::unique_ptr::make_unique_Symbolizer_0;
use crate::src::copies::lib::unordered_map::unordered_multimap_Isolate_ptr_CpuProfiler_ptr;
use crate::src::execution::frames::{StackFrame, StackFrameIterator, StackFrameIteratorBase};
use crate::src::execution::isolate::{Isolate, Isolate_PerIsolateThreadData, SetCurrentIsolateScope};
use crate::src::execution::v8threads::ThreadManager;
use crate::src::flags::flags::v8_flags;
use crate::src::heap::factory::Factory;
use crate::src::libsampler::sampler::Sampler;
use crate::src::logging::code_events::{LogEventListener, Logger, log_event_listener_code_tag};
use crate::src::logging::log::V8FileLogger;
use crate::src::objects::casting::internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15;
use crate::src::objects::code::Code;
use crate::src::objects::fixed_array::{TaggedArrayBase_WeakArrayList_c721, WeakArrayList};
use crate::src::objects::name::Name;
use crate::src::objects::script::Script;
use crate::src::objects::string::String_;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::profiler::circular_queue::SamplingCircularQueue_TickSampleEventRecord_246;
use crate::src::profiler::profile_generator::{
    CodeEntry, CodeEntryStorage, CpuProfile, CpuProfilesCollection, InstructionStreamMap,
};
use crate::src::profiler::profiler_listener::{CodeEventObserver, CodeEventObserver_vtable, ProfilerListener};
use crate::src::profiler::profiler_stats::ProfilerStats;
use crate::src::profiler::strings_storage::StringsStorage;
use crate::src::profiler::symbolizer::{Symbolizer, Symbolizer_SymbolizedSample};
use crate::src::profiler::tick_sample::TickSample;
use crate::src::profiler::weak_code_registry::WeakCodeRegistry;
use crate::src::sandbox::hardware_support::HardwareSandboxingDisabledOrSupportsSignalDeliveryInSandbox;
use crate::src::snapshot::embedded::embedded_data::EmbeddedData;
use crate::src::tracing::trace_event::{
    AddTraceEvent, ScopedTracer, TraceEventHelper, kEnabledForEventCallback_CategoryGroupEnabledFlags,
    kEnabledForRecording_CategoryGroupEnabledFlags, kNoId,
};
use crate::src::utils::allocation::{AlignedAllocWithRetry, AlignedFree};
use crate::src::utils::locked_queue::LockedQueue;
use crate::src::wasm::wasm_engine::{GetWasmEngine, WasmEngine};
use rt::offset_of;

impl CodeCreateEventRecord {
    // Include the non-inl header before the rest of the headers.

    #[inline(always)]
    pub unsafe fn UpdateCodeMap(this: *mut Self, instruction_stream_map: *mut InstructionStreamMap) {
        InstructionStreamMap::AddCode(
            instruction_stream_map,
            (*this).instruction_start,
            (*this).entry,
            (*this).instruction_size,
        );
    }
}

impl CodeMoveEventRecord {
    #[inline(always)]
    pub unsafe fn UpdateCodeMap(this: *mut Self, instruction_stream_map: *mut InstructionStreamMap) {
        InstructionStreamMap::MoveCode(
            instruction_stream_map,
            (*this).from_instruction_start,
            (*this).to_instruction_start,
        );
    }
}

impl CodeDisableOptEventRecord {
    #[inline(always)]
    pub unsafe fn UpdateCodeMap(this: *mut Self, instruction_stream_map: *mut InstructionStreamMap) {
        let entry = InstructionStreamMap::FindEntry(
            instruction_stream_map,
            (*this).instruction_start,
            std::ptr::null_mut::<usize>(),
        );
        if !entry.is_null() {
            CodeEntry::set_bailout_reason(entry, (*this).bailout_reason);
        }
    }
}

impl CodeDeoptEventRecord {
    #[inline(always)]
    pub unsafe fn UpdateCodeMap(this: *mut Self, instruction_stream_map: *mut InstructionStreamMap) {
        let entry = InstructionStreamMap::FindEntry(
            instruction_stream_map,
            (*this).instruction_start,
            std::ptr::null_mut::<usize>(),
        );
        if !entry.is_null() {
            rt::local!(frames_vector, vector_CpuProfileDeoptFrame);
            vector_CpuProfileDeoptFrame::__Cr_ctor_T_T_211_5699f(
                frames_vector,
                (*this).deopt_frames,
                (*this).deopt_frames.offset((*this).deopt_frame_count as isize),
            );
            let _frames_vector = rt::guard(frames_vector);
            CodeEntry::set_deopt_info(
                entry,
                (*this).deopt_reason,
                (*this).deopt_id,
                &mut rt::scoped(vector_CpuProfileDeoptFrame::__Cr_new_T_8c437(frames_vector)).0,
            );
        }
        if !(*this).deopt_frames.is_null() {
            rt::operator_delete((*this).deopt_frames as *mut rt::c_void);
        }
    }
}

impl ReportBuiltinEventRecord {
    #[inline(always)]
    pub unsafe fn UpdateCodeMap(this: *mut Self, instruction_stream_map: *mut InstructionStreamMap) {
        let mut entry = InstructionStreamMap::FindEntry(
            instruction_stream_map,
            (*this).instruction_start,
            std::ptr::null_mut::<usize>(),
        );
        if !entry.is_null() {
            CodeEntry::SetBuiltinId(entry, (*this).builtin);
            return;
        }
        if (*this).builtin == builtin::JSToWasmWrapper {
            // Make sure to add the generic js-to-wasm wrapper builtin, because that
            // one is supposed to show up in profiles.
            entry = CodeEntryStorage::Create::<11>(log_event_listener_code_tag::kBuiltin, rt::literal(b"js-to-wasm\0"));
            InstructionStreamMap::AddCode(
                instruction_stream_map,
                (*this).instruction_start,
                entry,
                (*this).instruction_size,
            );
        }
        if (*this).builtin == builtin::WasmToJsWrapperCSA {
            // Make sure to add the generic wasm-to-js wrapper builtin, because that
            // one is supposed to show up in profiles.
            entry = CodeEntryStorage::Create::<11>(log_event_listener_code_tag::kBuiltin, rt::literal(b"wasm-to-js\0"));
            InstructionStreamMap::AddCode(
                instruction_stream_map,
                (*this).instruction_start,
                entry,
                (*this).instruction_size,
            );
        }
    }
}

impl SamplingEventsProcessor {
    /// Tick sample events are filled directly in the buffer of the circular
    /// queue (because the structure is of fixed width, but usually not all
    /// stack frame entries are filled.) This method returns a pointer to the
    /// next record of the buffer.
    /// These methods are not thread-safe and should only ever be called by one
    /// producer (from CpuSampler::SampleStack()). For testing, use AddSample.
    #[inline]
    pub unsafe fn StartTickSample(this: *mut Self) -> *mut TickSample {
        let address = SamplingCircularQueue_TickSampleEventRecord_246::StartEnqueue(&raw mut (*this).ticks_buffer_)
            as *mut rt::c_void;
        if address.is_null() {
            return std::ptr::null_mut::<TickSample>();
        }
        let evt = address as *mut TickSampleEventRecord;
        TickSampleEventRecord::ctor_u32(
            evt,
            <__Cr___atomic_base_65f19<u32>>::to_u32(&raw const (*this).base.last_code_event_id_.base.base),
        );
        &raw mut (*evt).sample
    }
}

impl CodeDeleteEventRecord {
    #[inline(always)]
    pub unsafe fn UpdateCodeMap(this: *mut Self, instruction_stream_map: *mut InstructionStreamMap) {
        let removed = InstructionStreamMap::RemoveCode(instruction_stream_map, (*this).entry);
        rt::check!(removed, V8_Fatal, c"removed");
    }
}

impl SamplingEventsProcessor {
    #[inline]
    pub unsafe fn FinishTickSample(this: *mut Self) {
        SamplingCircularQueue_TickSampleEventRecord_246::FinishEnqueue(&raw mut (*this).ticks_buffer_);
    }
}

pub const kProfilerStackSize: i32 = 256 * KB;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuSampler {
    pub base: Sampler,
    pub processor_: *mut SamplingEventsProcessor,
    pub perThreadData_: *mut Isolate_PerIsolateThreadData,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuSampler_vtable {
    pub destroy: unsafe fn(*mut CpuSampler),
    pub delete: unsafe fn(*mut CpuSampler),
    pub SampleStack: unsafe fn(*mut CpuSampler, *const RegisterState),
}

pub static CpuSampler_VTABLE: rt::Const<(rt::VTable<CpuSampler_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: CpuSampler_vtable {
        destroy: CpuSampler::dtor,
        delete: |p0| unsafe {
            CpuSampler::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        SampleStack: CpuSampler::SampleStack,
    },
},));

impl CpuSampler {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Sampler::dtor(this as *mut Sampler); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, processor: *mut SamplingEventsProcessor) {
        Sampler::ctor(this as *mut Sampler, isolate as *mut crate::include::v8_isolate::Isolate);
        (*this).base.vptr = &raw const CpuSampler_VTABLE.0.0.slots as *const rt::Table;
        (*this).processor_ = processor;
        (*this).perThreadData_ = Isolate::FindPerThreadDataForThisThread(isolate);
    }

    #[inline]
    pub unsafe fn SampleStack(this: *mut Self, regs: *const RegisterState) {
        let isolate = Sampler::isolate(this as *const Sampler) as *mut Isolate;
        if Isolate::was_locker_ever_used(isolate)
            && (!ThreadManager::IsLockedByThread(
                Isolate::thread_manager(isolate),
                Isolate_PerIsolateThreadData::thread_id((*this).perThreadData_),
            ) || !Isolate_PerIsolateThreadData::thread_state((*this).perThreadData_).is_null())
        {
            ProfilerStats::AddReason(ProfilerStats::Instance(), ProfilerStats::kIsolateNotLocked);
            return;
        }
        let sample = SamplingEventsProcessor::StartTickSample((*this).processor_);
        if sample.is_null() {
            ProfilerStats::AddReason(ProfilerStats::Instance(), ProfilerStats::kTickBufferFull);
            return;
        }
        // Every bailout up until here resulted in a dropped sample. From now on,
        // the sample is created in the buffer.
        TickSample::Init(
            sample,
            isolate,
            regs,
            TickSample::kIncludeCEntryFrame,
            /* update_stats */ true,
            /* use_simulator_reg_state */ true,
            SamplingEventsProcessor::period((*this).processor_),
            __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(/* trace_id */ nullopt),
            ProfilerEventsProcessor::ExtractSampleContext((*this).processor_ as *const ProfilerEventsProcessor),
        );
        if (*this).base.is_counting_samples_ && !(*sample).timestamp.base.IsNull() {
            if (*sample).state == JS {
                (*this).base.js_sample_count_ = (*this).base.js_sample_count_.wrapping_add(1);
            }
            if (*sample).state == EXTERNAL {
                (*this).base.external_sample_count_ = (*this).base.external_sample_count_.wrapping_add(1);
            }
        }
        SamplingEventsProcessor::FinishTickSample((*this).processor_);
    }
}

impl ProfilingScope {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, listener: *mut ProfilerListener) {
        (*this).isolate_ = isolate;
        (*this).listener_ = listener;
        let mut profiler_count = Isolate::num_cpu_profilers((*this).isolate_);
        profiler_count = profiler_count.wrapping_add(1);
        Isolate::set_num_cpu_profilers((*this).isolate_, profiler_count);
        Isolate::SetIsProfiling((*this).isolate_, true);
        WasmEngine::EnableCodeLogging(GetWasmEngine(), (*this).isolate_);
        rt::check!(
            Logger::AddListener(Isolate::logger((*this).isolate_), (*this).listener_ as *mut LogEventListener),
            V8_Fatal,
            c"isolate_->logger()->AddListener(listener_)"
        );
        let file_logger = Isolate::v8_file_logger((*this).isolate_);
        // Populate the ProfilerCodeObserver with the initial functions and
        // callbacks on the heap.
        if !(*v8_flags.p()).prof_browser_mode.to_bool() {
            V8FileLogger::LogCodeObjects(file_logger);
        }
        V8FileLogger::LogCompiledFunctions(file_logger, true);
        V8FileLogger::LogAccessorCallbacks(file_logger);
    }

    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(
            Logger::RemoveListener(Isolate::logger((*this).isolate_), (*this).listener_ as *mut LogEventListener),
            V8_Fatal,
            c"isolate_->logger()->RemoveListener(listener_)"
        );
        let mut profiler_count = Isolate::num_cpu_profilers((*this).isolate_);
        profiler_count = profiler_count.wrapping_sub(1);
        Isolate::set_num_cpu_profilers((*this).isolate_, profiler_count);
        if profiler_count == 0 {
            Isolate::SetIsProfiling((*this).isolate_, false);
        }
    }
}

impl ProfilerEventsProcessor {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        symbolizer: *mut Symbolizer,
        code_observer: *mut ProfilerCodeObserver,
        profiles: *mut CpuProfilesCollection,
        sample_context_extractor: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate) -> *mut rt::c_void>,
    ) {
        Thread::ctor(
            this as *mut Thread,
            &Thread_Options::new_i8_ptr_i32(c"v8:ProfEvntProc".as_ptr(), kProfilerStackSize),
        );
        (*this).base_CodeEventObserver = CodeEventObserver::new();
        (*this).base_Thread.vptr = &raw const ProfilerEventsProcessor_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_CodeEventObserver.vptr = &raw const ProfilerEventsProcessor_VTABLE.0.1.slots as *const rt::Table;
        (*this).symbolizer_ = symbolizer;
        (*this).code_observer_ = code_observer;
        (*this).profiles_ = profiles;
        (*this).running_ = <__Cr_atomic_d82f7<bool>>::__Cr_new_T_e4ee5(true);
        ConditionVariable::ctor(&raw mut (*this).running_cond_);
        Mutex::ctor(&raw mut (*this).running_mutex_);
        LockedQueue::<CodeEventsContainer>::internal_ctor_b0a25(&raw mut (*this).events_buffer_);
        LockedQueue::<TickSampleEventRecord>::internal_ctor_57f32(&raw mut (*this).ticks_from_vm_buffer_);
        (*this).last_code_event_id_ = atomic_u32::__Cr_new_T_c444d(0);
        (*this).last_processed_code_event_id_ = 0;
        (*this).isolate_ = isolate;
        (*this).sample_context_extractor_ = sample_context_extractor;
        ProfilerCodeObserver::set_processor((*this).code_observer_, this);
    }
}

impl SamplingEventsProcessor {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        symbolizer: *mut Symbolizer,
        code_observer: *mut ProfilerCodeObserver,
        profiles: *mut CpuProfilesCollection,
        period: TimeDelta,
        use_precise_sampling: bool,
        sample_context_extractor: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate) -> *mut rt::c_void>,
    ) {
        ProfilerEventsProcessor::ctor(
            this as *mut ProfilerEventsProcessor,
            isolate,
            symbolizer,
            code_observer,
            profiles,
            sample_context_extractor,
        );
        (*this).base.base_Thread.vptr = &raw const SamplingEventsProcessor_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_CodeEventObserver.vptr =
            &raw const SamplingEventsProcessor_VTABLE.0.1.slots as *const rt::Table;
        SamplingCircularQueue_TickSampleEventRecord_246::ctor(&raw mut (*this).ticks_buffer_);
        let p_1 = rt::operator_new(size_of::<CpuSampler>()) as *mut CpuSampler;
        CpuSampler::ctor(p_1, isolate, this);
        (*this).sampler_ = unique_ptr_Sampler::new_165(p_1 as *mut Sampler);
        (*this).period_ = period;
        (*this).use_precise_sampling_ = use_precise_sampling;
        // Check whether the sampler can be used. If this fails on test bots, the
        // corresponding test probably needs to be disabled in the sandbox +
        // hardware support configuration until crbug.com/429173713 is resolved.
        rt::check!(
            HardwareSandboxingDisabledOrSupportsSignalDeliveryInSandbox(),
            V8_Fatal,
            c"HardwareSandboxingDisabledOrSupportsSignalDeliveryInSandbox()"
        );
        Sampler::Start((*this).sampler_.op_arrow());
    }

    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.base_Thread.vptr = &raw const SamplingEventsProcessor_VTABLE.0.0.slots as *const rt::Table;
        (*this).base.base_CodeEventObserver.vptr =
            &raw const SamplingEventsProcessor_VTABLE.0.1.slots as *const rt::Table;
        Sampler::Stop((*this).sampler_.op_arrow());
        unique_ptr_Sampler::__Cr_dtor_d6fa4(&raw mut (*this).sampler_);
        ProfilerEventsProcessor::dtor(this as *mut ProfilerEventsProcessor);
    }
}

impl ProfilerEventsProcessor {
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base_Thread.vptr = &raw const ProfilerEventsProcessor_VTABLE.0.0.slots as *const rt::Table;
        (*this).base_CodeEventObserver.vptr = &raw const ProfilerEventsProcessor_VTABLE.0.1.slots as *const rt::Table;
        ProfilerCodeObserver::clear_processor((*this).code_observer_);
        LockedQueue::<TickSampleEventRecord>::internal_dtor_3571d(&raw mut (*this).ticks_from_vm_buffer_);
        LockedQueue::<CodeEventsContainer>::internal_dtor_3571d(&raw mut (*this).events_buffer_);
        Mutex::dtor(&raw mut (*this).running_mutex_);
        ConditionVariable::dtor(&raw mut (*this).running_cond_);
        CodeEventObserver::dtor(&raw mut (*this).base_CodeEventObserver);
        Thread::dtor(this as *mut Thread);
    }

    pub unsafe fn ExtractSampleContext(this: *const Self) -> *mut rt::c_void {
        if (*this).sample_context_extractor_.is_none() {
            return std::ptr::null_mut::<rt::c_void>();
        }
        rt::known((*this).sample_context_extractor_)((*this).isolate_ as *mut crate::include::v8_isolate::Isolate)
    }

    pub unsafe fn Enqueue(this: *mut Self, event: *const CodeEventsContainer) {
        (*(*event).generic()).order =
            __Cr___atomic_base_b8bb1::<u32>::__Cr_op_inc_dcc9a(&raw mut (*this).last_code_event_id_.base);
        LockedQueue::<CodeEventsContainer>::Enqueue_CodeEventsContainer(&raw mut (*this).events_buffer_, *event);
    }

    pub unsafe fn AddDeoptStack(this: *mut Self, from: usize, fp_to_sp_delta: i32) {
        rt::local!(record, TickSampleEventRecord);
        TickSampleEventRecord::ctor_u32(
            record,
            <__Cr___atomic_base_65f19<u32>>::to_u32(&raw const (*this).last_code_event_id_.base.base),
        );
        rt::local!(regs, RegisterState);
        RegisterState::ctor(regs);
        let _regs = rt::guard(regs);
        let fp = Isolate::c_entry_fp(Isolate::thread_local_top((*this).isolate_));
        (*regs).sp = fp.wrapping_sub(fp_to_sp_delta as usize) as *mut rt::c_void;
        (*regs).fp = fp as *mut rt::c_void;
        (*regs).pc = from as *mut rt::c_void;
        TickSample::Init(
            &raw mut (*record).sample,
            (*this).isolate_,
            regs,
            TickSample::kSkipCEntryFrame,
            /* update_stats */ false,
            /* use_simulator_reg_state */ false,
            TimeDelta::new(),
            __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(/* trace_id */ nullopt),
            Self::ExtractSampleContext(this),
        );
        LockedQueue::<TickSampleEventRecord>::Enqueue_TickSampleEventRecord(
            &raw mut (*this).ticks_from_vm_buffer_,
            *record,
        );
    }

    /// Puts current stack into the tick sample events buffer.
    pub unsafe fn AddCurrentStack(this: *mut Self, update_stats: bool, trace_id: __Cr_optional_15d95<usize>) {
        rt::local!(record, TickSampleEventRecord);
        TickSampleEventRecord::ctor_u32(
            record,
            <__Cr___atomic_base_65f19<u32>>::to_u32(&raw const (*this).last_code_event_id_.base.base),
        );
        rt::local!(regs, RegisterState);
        RegisterState::ctor(regs);
        let _regs = rt::guard(regs);
        rt::local!(it, StackFrameIterator);
        StackFrameIterator::ctor_Isolate_ptr_ThreadLocalTop_ptr(
            it,
            (*this).isolate_,
            Isolate::thread_local_top((*this).isolate_),
        );
        if !StackFrameIteratorBase::done(it as *const StackFrameIteratorBase) {
            let frame = StackFrameIterator::frame(it);
            (*regs).sp = StackFrame::sp(frame) as *mut rt::c_void;
            (*regs).fp = StackFrame::fp(frame) as *mut rt::c_void;
            (*regs).pc = StackFrame::pc(frame) as *mut rt::c_void;
        }
        TickSample::Init(
            &raw mut (*record).sample,
            (*this).isolate_,
            regs,
            TickSample::kSkipCEntryFrame,
            update_stats,
            /* use_simulator_reg_state */ false,
            TimeDelta::new(),
            trace_id,
            Self::ExtractSampleContext(this),
        );
        LockedQueue::<TickSampleEventRecord>::Enqueue_TickSampleEventRecord(
            &raw mut (*this).ticks_from_vm_buffer_,
            *record,
        );
    }

    /// Add a sample into the tick sample events buffer. Used for testing.
    pub unsafe fn AddSample(this: *mut Self, sample: TickSample) {
        rt::local!(record, TickSampleEventRecord);
        TickSampleEventRecord::ctor_u32(
            record,
            <__Cr___atomic_base_65f19<u32>>::to_u32(&raw const (*this).last_code_event_id_.base.base),
        );
        (*record).sample = sample;
        LockedQueue::<TickSampleEventRecord>::Enqueue_TickSampleEventRecord(
            &raw mut (*this).ticks_from_vm_buffer_,
            *record,
        );
    }

    pub unsafe fn StopSynchronously(this: *mut Self) {
        let mut expected = true;
        if !<__Cr___atomic_base_65f19<bool>>::compare_exchange_strong(
            &raw mut (*this).running_.base,
            &raw mut expected,
            false,
            memory_order_relaxed,
        ) {
            return;
        }
        {
            let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).running_mutex_));
            ConditionVariable::NotifyOne(&raw mut (*this).running_cond_);
        }
        Thread::Join(this as *mut Thread);
    }

    /// Called from events processing thread (Run() method.)
    pub unsafe fn ProcessCodeEvent(this: *mut Self) -> bool {
        rt::local!(record, CodeEventsContainer);
        CodeEventsContainer::ctor(record, code_event_record_type::kNoEvent);
        if LockedQueue::<CodeEventsContainer>::Dequeue(&raw mut (*this).events_buffer_, record) {
            if (*(*record).generic()).type_ == code_event_record_type::kNativeContextMove {
                let nc_record: *mut NativeContextMoveEventRecord = (*record).NativeContextMoveEventRecord_();
                CpuProfilesCollection::UpdateNativeContextAddressForCurrentProfiles(
                    (*this).profiles_,
                    (*nc_record).from_address,
                    (*nc_record).to_address,
                );
            } else {
                ProfilerCodeObserver::CodeEventHandlerInternal((*this).code_observer_, record);
            }
            (*this).last_processed_code_event_id_ = (*(*record).generic()).order;
            return true;
        }
        false
    }

    pub unsafe fn CodeEventHandler(this: *mut Self, evt_rec: *const CodeEventsContainer) {
        match (*(*evt_rec).generic()).type_ {
            code_event_record_type::kCodeCreation
            | code_event_record_type::kCodeMove
            | code_event_record_type::kCodeDisableOpt
            | code_event_record_type::kCodeDelete
            | code_event_record_type::kNativeContextMove => {
                Self::Enqueue(this, evt_rec);
            }
            code_event_record_type::kCodeDeopt => {
                let rec = &raw const (*evt_rec).CodeDeoptEventRecord_;
                let pc = (*rec).pc;
                let fp_to_sp_delta = (*rec).fp_to_sp_delta;
                Self::Enqueue(this, evt_rec);
                Self::AddDeoptStack(this, pc, fp_to_sp_delta);
            }
            code_event_record_type::kNoEvent | code_event_record_type::kReportBuiltin => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }
}

impl SamplingEventsProcessor {
    pub unsafe fn SymbolizeAndAddToProfiles(this: *mut Self, record: *const TickSampleEventRecord) {
        let tick_sample = &raw const (*record).sample;
        rt::local!(symbolized, Symbolizer_SymbolizedSample);
        Symbolizer::SymbolizeTickSample(symbolized, (*this).base.symbolizer_, tick_sample);
        let _symbolized = rt::guard(symbolized);
        CpuProfilesCollection::AddPathToCurrentProfiles(
            (*this).base.profiles_,
            (*tick_sample).timestamp,
            &raw const (*symbolized).stack_trace,
            (*symbolized).src_pos,
            (*tick_sample).update_stats_,
            (*tick_sample).sampling_interval_,
            (*tick_sample).state,
            (*tick_sample).embedder_state,
            (*tick_sample).context as usize,
            (*tick_sample).embedder_context as usize,
            (*tick_sample).trace_id_,
            (*tick_sample).sample_context_,
        );
    }

    pub unsafe fn ProcessOneSample(this: *mut Self) -> ProfilerEventsProcessor_SampleProcessingResult {
        rt::local!(record1, TickSampleEventRecord);
        TickSampleEventRecord::ctor(record1);
        if LockedQueue::<TickSampleEventRecord>::Peek(&raw const (*this).base.ticks_from_vm_buffer_, record1)
            && (*record1).order == (*this).base.last_processed_code_event_id_
        {
            rt::local!(record, TickSampleEventRecord);
            TickSampleEventRecord::ctor(record);
            LockedQueue::<TickSampleEventRecord>::Dequeue(&raw mut (*this).base.ticks_from_vm_buffer_, record);
            Self::SymbolizeAndAddToProfiles(this, record);
            return ProfilerEventsProcessor::OneSampleProcessed;
        }
        let record = SamplingCircularQueue_TickSampleEventRecord_246::Peek(&raw mut (*this).ticks_buffer_)
            as *const TickSampleEventRecord;
        if record.is_null() {
            if LockedQueue::<TickSampleEventRecord>::IsEmpty(&raw const (*this).base.ticks_from_vm_buffer_) {
                return ProfilerEventsProcessor::NoSamplesInQueue;
            }
            return ProfilerEventsProcessor::FoundSampleForNextCodeEvent;
        }
        if (*record).order != (*this).base.last_processed_code_event_id_ {
            return ProfilerEventsProcessor::FoundSampleForNextCodeEvent;
        }
        Self::SymbolizeAndAddToProfiles(this, record);
        SamplingCircularQueue_TickSampleEventRecord_246::Remove(&raw mut (*this).ticks_buffer_);
        ProfilerEventsProcessor::OneSampleProcessed
    }

    pub unsafe fn Run(this: *mut Self) {
        // Set the current isolate such that trusted pointer tables etc are available.
        let _isolate_scope = rt::scoped(SetCurrentIsolateScope::new((*this).base.isolate_));
        let _guard = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).base.running_mutex_));
        while <__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
            &raw const (*this).base.running_.base,
            memory_order_relaxed,
        ) {
            let nextSampleTime = TimeTicks::Now().base.time_internal_op_add_TimeDelta_const_e8bf3((*this).period_);
            let mut now = TimeTicks::new();
            let mut result: ProfilerEventsProcessor_SampleProcessingResult = 0;
            // Keep processing existing events until we need to do next sample
            // or the ticks buffer is empty.
            loop {
                result = Self::ProcessOneSample(this);
                if result == ProfilerEventsProcessor::FoundSampleForNextCodeEvent {
                    // All ticks of the current last_processed_code_event_id_ are
                    // processed, proceed to the next code event.
                    ProfilerEventsProcessor::ProcessCodeEvent(this as *mut ProfilerEventsProcessor);
                }
                now = TimeTicks::Now();
                if !(result != ProfilerEventsProcessor::NoSamplesInQueue
                    && __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                        now.base.op_cmp(nextSampleTime.base),
                        _CmpUnspecifiedParam { _empty: 0 },
                    ))
                {
                    break;
                }
            }
            if __Cr_op_gt_strong_ordering__CmpUnspecifiedParam_c02e4(
                nextSampleTime.base.op_cmp(now.base),
                _CmpUnspecifiedParam { _empty: 0 },
            ) {
                // Allow another thread to interrupt the delay between samples in the
                // event of profiler shutdown.
                while __Cr_op_lt_strong_ordering__CmpUnspecifiedParam_a8185(
                    now.base.op_cmp(nextSampleTime.base),
                    _CmpUnspecifiedParam { _empty: 0 },
                ) && ConditionVariable::WaitFor(
                    &raw mut (*this).base.running_cond_,
                    &raw mut (*this).base.running_mutex_,
                    &nextSampleTime.base.op_sub_TimeTicks(now),
                ) {
                    // If true was returned, we got interrupted before the timeout
                    // elapsed. If this was not due to a change in running state, a
                    // spurious wakeup occurred (thus we should continue to wait).
                    if !<__Cr___atomic_base_65f19<bool>>::__Cr_load_memory_order_const_a0a8f(
                        &raw const (*this).base.running_.base,
                        memory_order_relaxed,
                    ) {
                        break;
                    }
                    now = TimeTicks::Now();
                }
            }
            // Schedule next sample.
            Sampler::DoSample((*this).sampler_.op_arrow());
        }
        // Process remaining tick events.
        loop {
            let mut result: ProfilerEventsProcessor_SampleProcessingResult = 0;
            loop {
                result = Self::ProcessOneSample(this);
                if result != ProfilerEventsProcessor::OneSampleProcessed {
                    break;
                }
            }
            if !ProfilerEventsProcessor::ProcessCodeEvent(this as *mut ProfilerEventsProcessor) {
                break;
            }
        }
    }

    pub unsafe fn SetSamplingInterval(this: *mut Self, period: TimeDelta) {
        if (*this).period_.op_eq(period) {
            return;
        }
        ProfilerEventsProcessor::StopSynchronously(this as *mut ProfilerEventsProcessor);
        (*this).period_ = period;
        <__Cr___atomic_base_65f19<bool>>::store(&raw mut (*this).base.running_.base, true, memory_order_relaxed);
        rt::check!(Thread::StartSynchronously(this as *mut Thread), V8_Fatal, c"StartSynchronously()");
    }

    /// SamplingCircularQueue has stricter alignment requirements than a normal new
    /// can fulfil, so we need to provide our own new/delete here.
    pub unsafe fn op_new(size: usize) -> *mut rt::c_void { AlignedAllocWithRetry(size, align_of::<Self>()) }

    pub unsafe fn op_delete(ptr: *mut rt::c_void) { AlignedFree(ptr); }
}

impl ProfilerCodeObserver {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate, storage: *mut CodeEntryStorage) {
        *(this as *mut CodeEventObserver) = CodeEventObserver::new();
        (*this).base.vptr = &raw const ProfilerCodeObserver_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).code_entries_ = storage;
        InstructionStreamMap::ctor(&raw mut (*this).code_map_, storage);
        (*this).weak_code_registry_ = WeakCodeRegistry::new(isolate);
        (*this).processor_ = std::ptr::null_mut::<ProfilerEventsProcessor>();
        Self::CreateEntriesForRuntimeCallStats(this);
        Self::LogBuiltins(this);
    }

    pub unsafe fn ClearCodeMap(this: *mut Self) {
        WeakCodeRegistry::Clear(&raw mut (*this).weak_code_registry_);
        InstructionStreamMap::Clear(&raw mut (*this).code_map_);
    }

    pub unsafe fn CodeEventHandler(this: *mut Self, evt_rec: *const CodeEventsContainer) {
        if !(*this).processor_.is_null() {
            ProfilerEventsProcessor::CodeEventHandler((*this).processor_, evt_rec);
            return;
        }
        Self::CodeEventHandlerInternal(this, evt_rec);
    }

    pub unsafe fn GetEstimatedMemoryUsage(this: *const Self) -> usize {
        // To avoid race condition in codemap,
        // for now limit computation in kEagerLogging mode
        if (*this).processor_.is_null() {
            return size_of::<Self>()
                .wrapping_add(InstructionStreamMap::GetEstimatedMemoryUsage(&raw const (*this).code_map_))
                .wrapping_add(StringsStorage::GetStringSize(CodeEntryStorage::strings((*this).code_entries_)));
        }
        0
    }

    pub unsafe fn CodeEventHandlerInternal(this: *mut Self, evt_rec: *const CodeEventsContainer) {
        let mut record = *evt_rec;
        match (*(*evt_rec).generic()).type_ {
            code_event_record_type::kCodeCreation => {
                CodeCreateEventRecord::UpdateCodeMap(record.CodeCreateEventRecord_(), &raw mut (*this).code_map_);
            }
            code_event_record_type::kCodeMove => {
                CodeMoveEventRecord::UpdateCodeMap(record.CodeMoveEventRecord_(), &raw mut (*this).code_map_);
            }
            code_event_record_type::kCodeDisableOpt => {
                CodeDisableOptEventRecord::UpdateCodeMap(
                    record.CodeDisableOptEventRecord_(),
                    &raw mut (*this).code_map_,
                );
            }
            code_event_record_type::kCodeDeopt => {
                CodeDeoptEventRecord::UpdateCodeMap(&raw mut record.CodeDeoptEventRecord_, &raw mut (*this).code_map_);
            }
            code_event_record_type::kReportBuiltin => {
                ReportBuiltinEventRecord::UpdateCodeMap(record.ReportBuiltinEventRecord_(), &raw mut (*this).code_map_);
            }
            code_event_record_type::kCodeDelete => {
                CodeDeleteEventRecord::UpdateCodeMap(record.CodeDeleteEventRecord_(), &raw mut (*this).code_map_);
            }
            _ => {}
        }
    }

    pub unsafe fn CreateEntriesForRuntimeCallStats(this: *mut Self) {}

    pub unsafe fn LogBuiltins(this: *mut Self) {
        let builtins = Isolate::builtins((*this).isolate_);
        let mut builtin = Builtins::kFirst;
        while builtin <= Builtins::kLast {
            'next: {
                // We add the embedded data entry below.
                if builtin == builtin::WasmToJsWrapperCSA {
                    break 'next;
                }
                rt::local!(evt_rec, CodeEventsContainer);
                CodeEventsContainer::ctor(evt_rec, code_event_record_type::kReportBuiltin);
                let rec: *mut ReportBuiltinEventRecord = (*evt_rec).ReportBuiltinEventRecord_();
                let code = Builtins::code(builtins, builtin);
                (*rec).instruction_start = Code::instruction_start(code.op_arrow());
                (*rec).instruction_size = Code::instruction_size(code.op_arrow()) as u32;
                (*rec).builtin = builtin;
                Self::CodeEventHandlerInternal(this, evt_rec);
            }
            op_inc(&raw mut builtin);
        }
        // We can call the WasmToJS wrapper from the embedded blob
        rt::local!(evt_rec, CodeEventsContainer);
        CodeEventsContainer::ctor(evt_rec, code_event_record_type::kReportBuiltin);
        let rec: *mut ReportBuiltinEventRecord = (*evt_rec).ReportBuiltinEventRecord_();
        (*rec).instruction_start = Builtins::EmbeddedEntryOf(builtin::WasmToJsWrapperCSA);
        (*rec).instruction_size =
            EmbeddedData::InstructionSizeOf(&EmbeddedData::FromBlob(), builtin::WasmToJsWrapperCSA);
        (*rec).builtin = builtin::WasmToJsWrapperCSA;
        Self::CodeEventHandlerInternal(this, evt_rec);
    }
}

impl CpuProfiler {
    pub unsafe fn GetProfilesCount(this: *mut Self) -> i32 {
        // The count of profiles doesn't depend on a security token.
        vector_unique_ptr_CpuProfile::size(CpuProfilesCollection::profiles((*this).profiles_.op_arrow())) as i32
    }

    pub unsafe fn GetProfile(this: *mut Self, index: i32) -> *mut CpuProfile {
        (*vector_unique_ptr_CpuProfile::__Cr_at_usize_ca7ed(
            CpuProfilesCollection::profiles((*this).profiles_.op_arrow()),
            index as usize,
        ))
        .get()
    }

    pub unsafe fn DeleteAllProfiles(this: *mut Self) {
        if (*this).is_profiling_ {
            Self::StopProcessor(this);
        }
        Self::ResetProfiles(this);
    }

    pub unsafe fn DeleteProfile(this: *mut Self, profile: *mut CpuProfile) {
        CpuProfilesCollection::RemoveProfile((*this).profiles_.op_arrow(), profile);
        if vector_unique_ptr_CpuProfile::empty(CpuProfilesCollection::profiles((*this).profiles_.op_arrow()))
            && !(*this).is_profiling_
        {
            // If this was the last profile, clean up all accessory data as well.
            Self::ResetProfiles(this);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfilersManager {
    pub profilers_: unordered_multimap_Isolate_ptr_CpuProfiler_ptr,
    pub mutex_: Mutex,
}

impl CpuProfilersManager {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        (*this).profilers_ = unordered_multimap_Isolate_ptr_CpuProfiler_ptr::new();
        Mutex::ctor(&raw mut (*this).mutex_);
    }

    #[inline]
    pub unsafe fn AddProfiler(this: *mut Self, isolate: *mut Isolate, profiler: *mut CpuProfiler) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        unordered_multimap_Isolate_ptr_CpuProfiler_ptr::emplace_Isolate_ptr_ref_b4fd(
            &raw mut (*this).profilers_,
            isolate,
            profiler,
        );
    }

    #[inline]
    pub unsafe fn RemoveProfiler(this: *mut Self, isolate: *mut Isolate, profiler: *mut CpuProfiler) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let range = unordered_multimap_Isolate_ptr_CpuProfiler_ptr::equal_range(
            &raw mut (*this).profilers_,
            &raw const isolate,
        );
        let mut it = range.first;
        while !__Cr_op_eq_T_T_95895::<*mut Isolate, *mut CpuProfiler>(it, range.second) {
            'next: {
                if (*it.op_arrow()).second != profiler {
                    break 'next;
                }
                unordered_multimap_Isolate_ptr_CpuProfiler_ptr::erase(&raw mut (*this).profilers_, it);
                return;
            }
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_3fde>>::op_inc(&raw mut it);
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn CallCollectSample(this: *mut Self, isolate: *mut Isolate, trace_id: __Cr_optional_15d95<usize>) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let range = unordered_multimap_Isolate_ptr_CpuProfiler_ptr::equal_range(
            &raw mut (*this).profilers_,
            &raw const isolate,
        );
        let mut it = range.first;
        while !__Cr_op_eq_T_T_95895::<*mut Isolate, *mut CpuProfiler>(it, range.second) {
            CpuProfiler::CollectSample((*it.op_arrow()).second, trace_id);
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_3fde>>::op_inc(&raw mut it);
        }
    }

    #[inline]
    pub unsafe fn GetAllProfilersMemorySize(this: *mut Self, isolate: *mut Isolate) -> usize {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        let mut estimated_memory: usize = 0;
        let range = unordered_multimap_Isolate_ptr_CpuProfiler_ptr::equal_range(
            &raw mut (*this).profilers_,
            &raw const isolate,
        );
        let mut it = range.first;
        while !__Cr_op_eq_T_T_95895::<*mut Isolate, *mut CpuProfiler>(it, range.second) {
            estimated_memory =
                estimated_memory.wrapping_add(CpuProfiler::GetEstimatedMemoryUsage((*it.op_arrow()).second));
            __hash_map_iterator::<__hash_iterator<*mut __hash_node_3fde>>::op_inc(&raw mut it);
        }
        estimated_memory
    }
}

pub static GetProfilersManager_object: rt::Global<LeakyObject<CpuProfilersManager>> = rt::Global::zeroed();

pub static GetProfilersManager_object_guard: rt::StaticGuard = rt::StaticGuard::new();

pub unsafe fn GetProfilersManager() -> *mut CpuProfilersManager {
    if GetProfilersManager_object_guard.begin() {
        LeakyObject::<CpuProfilersManager>::base_ctor_233_3f226(GetProfilersManager_object.p());
        GetProfilersManager_object_guard.end();
    }
    LeakyObject::<CpuProfilersManager>::base_get_79fc9(GetProfilersManager_object.p())
}

impl CpuProfiler {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        naming_mode: CpuProfilingNamingMode,
        logging_mode: CpuProfilingLoggingMode,
    ) {
        let p_1 = rt::operator_new(size_of::<CpuProfilesCollection>()) as *mut CpuProfilesCollection;
        CpuProfilesCollection::ctor(p_1, isolate);
        let p_2 = rt::operator_new(size_of::<ProfilerCodeObserver>()) as *mut ProfilerCodeObserver;
        ProfilerCodeObserver::ctor(p_2, isolate, &raw mut (*this).code_entries_);
        Self::ctor_CpuProfilesCollection_ptr(
            this,
            isolate,
            naming_mode,
            logging_mode,
            p_1,
            std::ptr::null_mut::<Symbolizer>(),
            std::ptr::null_mut::<ProfilerEventsProcessor>(),
            p_2,
        );
    }

    pub unsafe fn ctor_CpuProfilesCollection_ptr(
        this: *mut Self,
        isolate: *mut Isolate,
        naming_mode: CpuProfilingNamingMode,
        logging_mode: CpuProfilingLoggingMode,
        test_profiles: *mut CpuProfilesCollection,
        test_symbolizer: *mut Symbolizer,
        test_processor: *mut ProfilerEventsProcessor,
        test_code_observer: *mut ProfilerCodeObserver,
    ) {
        (*this).isolate_ = isolate;
        (*this).naming_mode_ = naming_mode;
        (*this).logging_mode_ = logging_mode;
        (*this).use_precise_sampling_ = true;
        (*this).sample_context_extractor_ = None;
        (*this).base_sampling_interval_ =
            TimeDelta::FromMicroseconds((*v8_flags.p()).cpu_profiler_sampling_interval.to_u32() as isize);
        CodeEntryStorage::ctor(&raw mut (*this).code_entries_);
        (*this).code_observer_ = unique_ptr_ProfilerCodeObserver::new_165(test_code_observer);
        (*this).profiles_ = unique_ptr_CpuProfilesCollection::new_165(test_profiles);
        (*this).symbolizer_ = unique_ptr_Symbolizer::new_165(test_symbolizer);
        (*this).processor_ = unique_ptr_ProfilerEventsProcessor::new_165(test_processor);
        (*this).profiler_listener_ = unique_ptr_ProfilerListener::new_157();
        (*this).profiling_scope_ = unique_ptr_ProfilingScope::new_157();
        (*this).is_profiling_ = false;
        CpuProfilesCollection::set_cpu_profiler((*this).profiles_.op_arrow(), this);
        CpuProfilersManager::AddProfiler(GetProfilersManager(), isolate, this);
        if logging_mode == kEagerLogging {
            Self::EnableLogging(this);
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        CpuProfilersManager::RemoveProfiler(GetProfilersManager(), (*this).isolate_, this);
        Self::DisableLogging(this);
        unique_ptr_CpuProfilesCollection::reset_CpuProfilesCollection_ptr(
            &raw mut (*this).profiles_,
            std::ptr::null_mut::<CpuProfilesCollection>(),
        );
        // We don't currently expect any references to refcounted strings to be
        // maintained with zero profiles after the code map is cleared.
        unique_ptr_ProfilingScope::__Cr_dtor_16035(&raw mut (*this).profiling_scope_);
        unique_ptr_ProfilerListener::__Cr_dtor_c26aa(&raw mut (*this).profiler_listener_);
        unique_ptr_ProfilerEventsProcessor::__Cr_dtor_1a918(&raw mut (*this).processor_);
        unique_ptr_Symbolizer::__Cr_dtor_e449d(&raw mut (*this).symbolizer_);
        unique_ptr_CpuProfilesCollection::__Cr_dtor_d7c8e(&raw mut (*this).profiles_);
        unique_ptr_ProfilerCodeObserver::__Cr_dtor_2e4b9(&raw mut (*this).code_observer_);
        CodeEntryStorage::dtor(&raw mut (*this).code_entries_);
    }

    pub unsafe fn set_sampling_interval(this: *mut Self, value: TimeDelta) { (*this).base_sampling_interval_ = value; }

    pub unsafe fn set_use_precise_sampling(this: *mut Self, value: bool) { (*this).use_precise_sampling_ = value; }

    pub unsafe fn set_sample_context_extractor(
        this: *mut Self,
        extractor: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate) -> *mut rt::c_void>,
    ) {
        (*this).sample_context_extractor_ = extractor;
    }

    pub unsafe fn ResetProfiles(this: *mut Self) {
        let p_1 = rt::operator_new(size_of::<CpuProfilesCollection>()) as *mut CpuProfilesCollection;
        CpuProfilesCollection::ctor(p_1, (*this).isolate_);
        unique_ptr_CpuProfilesCollection::reset_CpuProfilesCollection_ptr(&raw mut (*this).profiles_, p_1);
        CpuProfilesCollection::set_cpu_profiler((*this).profiles_.op_arrow(), this);
    }

    pub unsafe fn EnableLogging(this: *mut Self) {
        if (*this).profiling_scope_.to_bool() {
            return;
        }
        if !(*this).profiler_listener_.to_bool() {
            let p_1 = rt::operator_new(size_of::<ProfilerListener>()) as *mut ProfilerListener;
            ProfilerListener::ctor(
                p_1,
                (*this).isolate_,
                (*this).code_observer_.get() as *mut CodeEventObserver,
                ProfilerCodeObserver::code_entries((*this).code_observer_.op_arrow()),
                ProfilerCodeObserver::weak_code_registry((*this).code_observer_.op_arrow()),
                (*this).naming_mode_,
            );
            unique_ptr_ProfilerListener::reset_ProfilerListener_ptr(&raw mut (*this).profiler_listener_, p_1);
        }
        let p_2 = rt::operator_new(size_of::<ProfilingScope>()) as *mut ProfilingScope;
        ProfilingScope::ctor(p_2, (*this).isolate_, (*this).profiler_listener_.get());
        unique_ptr_ProfilingScope::reset_ProfilingScope_ptr(&raw mut (*this).profiling_scope_, p_2);
    }

    pub unsafe fn DisableLogging(this: *mut Self) {
        if !(*this).profiling_scope_.to_bool() {
            return;
        }
        unique_ptr_ProfilingScope::reset_ProfilingScope_ptr(
            &raw mut (*this).profiling_scope_,
            std::ptr::null_mut::<ProfilingScope>(),
        );
        unique_ptr_ProfilerListener::reset_ProfilerListener_ptr(
            &raw mut (*this).profiler_listener_,
            std::ptr::null_mut::<ProfilerListener>(),
        );
        ProfilerCodeObserver::ClearCodeMap((*this).code_observer_.op_arrow());
    }

    /// Computes a sampling interval sufficient to accommodate attached profiles.
    pub unsafe fn ComputeSamplingInterval(this: *mut Self) -> TimeDelta {
        CpuProfilesCollection::GetCommonSamplingInterval((*this).profiles_.op_arrow())
    }

    /// Dynamically updates the sampler to use a sampling interval sufficient for
    /// child profiles.
    pub unsafe fn AdjustSamplingInterval(this: *mut Self) {
        if !(*this).processor_.to_bool() {
            return;
        }
        let base_interval = Self::ComputeSamplingInterval(this);
        let this_1 = (*this).processor_.op_arrow();
        ((**(this_1 as *const *const ProfilerEventsProcessor_vtable)).SetSamplingInterval)(
            this_1,
            rt::same_bytes(base_interval),
        );
    }

    /// static
    /// |trace_id| is an optional identifier stored in the sample record used
    /// to associate the sample with a trace event.
    pub unsafe fn CollectSample_Isolate_ptr(isolate: *mut Isolate, trace_id: __Cr_optional_15d95<usize>) {
        CpuProfilersManager::CallCollectSample(GetProfilersManager(), isolate, trace_id);
    }

    pub unsafe fn CollectSample(this: *mut Self, trace_id: __Cr_optional_15d95<usize>) {
        if (*this).processor_.to_bool() {
            ProfilerEventsProcessor::AddCurrentStack((*this).processor_.op_arrow(), false, trace_id);
        }
    }

    pub unsafe fn GetAllProfilersMemorySize(isolate: *mut Isolate) -> usize {
        CpuProfilersManager::GetAllProfilersMemorySize(GetProfilersManager(), isolate)
    }

    pub unsafe fn GetEstimatedMemoryUsage(this: *const Self) -> usize {
        ProfilerCodeObserver::GetEstimatedMemoryUsage((*this).code_observer_.op_arrow())
    }

    pub unsafe fn StartProfiling(
        this: *mut Self,
        options: *mut CpuProfilingOptions,
        mut delegate: unique_ptr_DiscardedSamplesDelegate,
    ) -> CpuProfilingResult {
        let _delegate = rt::guard(&raw mut delegate);
        {
            rt::temp!(t_1, CpuProfilingOptions);
            CpuProfilingOptions::ctor(t_1.p(), options);
            Self::StartProfiling_i8_ptr(
                this,
                std::ptr::null::<i8>(),
                t_1.live(),
                unique_ptr_DiscardedSamplesDelegate::new(&raw mut delegate),
            )
        }
    }

    pub unsafe fn StartProfiling_i8_ptr(
        this: *mut Self,
        title: *const i8,
        options: *mut CpuProfilingOptions,
        mut delegate: unique_ptr_DiscardedSamplesDelegate,
    ) -> CpuProfilingResult {
        let _delegate = rt::guard(&raw mut delegate);
        let result: CpuProfilingResult = {
            rt::temp!(t_1, CpuProfilingOptions);
            CpuProfilesCollection::StartProfiling(
                (*this).profiles_.op_arrow(),
                title,
                {
                    CpuProfilingOptions::ctor(t_1.p(), options);
                    t_1.live()
                },
                unique_ptr_DiscardedSamplesDelegate::new(&raw mut delegate),
            )
        };
        // TODO(nicodubus): Revisit logic for if we want to do anything different for
        // kAlreadyStarted
        if result.status == cpu_profiling_status::kStarted || result.status == cpu_profiling_status::kAlreadyStarted {
            let mut trace_event_unique_category_group_enabled678 =
                Acquire_Load_isize(CpuProfiler_StartProfiling_trace_event_unique_atomic678.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled678.is_null() {
                let this_2 = TraceEventHelper::GetTracingController();
                trace_event_unique_category_group_enabled678 = ((**(this_2 as *const *const TracingController_vtable))
                    .GetCategoryGroupEnabled)(
                    this_2, c"v8".as_ptr()
                );
                Release_Store_isize(
                    CpuProfiler_StartProfiling_trace_event_unique_atomic678.p(),
                    trace_event_unique_category_group_enabled678 as usize as isize,
                );
            }
            let mut trace_event_unique_tracer678 = ScopedTracer::new();
            let _trace_event_unique_tracer678 = rt::guard(&raw mut trace_event_unique_tracer678);
            if (Relaxed_Load_i8(trace_event_unique_category_group_enabled678 as *const i8) as i32
                & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                    | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                != 0
            {
                let h = AddTraceEvent(
                    b'X' as i8,
                    trace_event_unique_category_group_enabled678,
                    c"CpuProfiler::StartProfiling".as_ptr(),
                    std::ptr::null::<i8>(),
                    kNoId,
                    kNoId,
                    0,
                );
                ScopedTracer::Initialize(
                    &raw mut trace_event_unique_tracer678,
                    trace_event_unique_category_group_enabled678,
                    c"CpuProfiler::StartProfiling".as_ptr(),
                    h,
                );
            }
            Self::AdjustSamplingInterval(this);
            Self::StartProcessorIfNotStarted(this);
            // after StartProcessorIfNotStarted processor_ must exist.
            // Collect script rundown at the start of profiling if trace category is
            // turned on
            let mut trace_event_unique_category_group_enabled690 =
                Acquire_Load_isize(CpuProfiler_StartProfiling_trace_event_unique_atomic690.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled690.is_null() {
                let this_3 = TraceEventHelper::GetTracingController();
                trace_event_unique_category_group_enabled690 = ((**(this_3 as *const *const TracingController_vtable))
                    .GetCategoryGroupEnabled)(
                    this_3,
                    c"disabled-by-default-devtools.v8-source-rundown".as_ptr(),
                );
                Release_Store_isize(
                    CpuProfiler_StartProfiling_trace_event_unique_atomic690.p(),
                    trace_event_unique_category_group_enabled690 as usize as isize,
                );
            }
            let source_rundown_trace_enabled: bool =
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled690 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    true
                } else {
                    false
                };
            let mut trace_event_unique_category_group_enabled693 =
                Acquire_Load_isize(CpuProfiler_StartProfiling_trace_event_unique_atomic693.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled693.is_null() {
                let this_4 = TraceEventHelper::GetTracingController();
                trace_event_unique_category_group_enabled693 = ((**(this_4 as *const *const TracingController_vtable))
                    .GetCategoryGroupEnabled)(
                    this_4,
                    c"disabled-by-default-devtools.v8-source-rundown-sources".as_ptr(),
                );
                Release_Store_isize(
                    CpuProfiler_StartProfiling_trace_event_unique_atomic693.p(),
                    trace_event_unique_category_group_enabled693 as usize as isize,
                );
            }
            let source_rundown_sources_trace_enabled: bool =
                if (Relaxed_Load_i8(trace_event_unique_category_group_enabled693 as *const i8) as i32
                    & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                        | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
                    != 0
                {
                    true
                } else {
                    false
                };
            if source_rundown_trace_enabled || source_rundown_sources_trace_enabled {
                let script_objects = Factory::script_list(Isolate::factory((*this).isolate_));
                let script_objects_len = *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(
                    &mut WeakArrayList::length(script_objects.internal_op_arrow_const_e867b().op_arrow()),
                );
                for i in 0..script_objects_len {
                    let mut script_object = Tagged_HeapObject::new();
                    if TaggedArrayBase_WeakArrayList_c721::internal_get_u32_const_a8eb7(
                        script_objects.internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase_WeakArrayList_c721,
                        i,
                    )
                    .base
                    .GetHeapObjectIfWeak::<{ TaggedImpl::<0, usize>::internal_kCanBeWeak_c7965 }>(
                        &raw mut script_object,
                    ) {
                        let script = internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<Script>(
                            script_object,
                            SourceLocation::CurrentIfDebug(),
                        );
                        if source_rundown_trace_enabled {
                            Script::TraceScriptRundown(script.op_arrow());
                        }
                        if source_rundown_sources_trace_enabled {
                            Script::TraceScriptRundownSources(script.op_arrow());
                        }
                    }
                }
            }
        }
        result
    }
}

pub static CpuProfiler_StartProfiling_trace_event_unique_atomic678: rt::Global<isize> = rt::Global::new(0);

pub static CpuProfiler_StartProfiling_trace_event_unique_atomic690: rt::Global<isize> = rt::Global::new(0);

pub static CpuProfiler_StartProfiling_trace_event_unique_atomic693: rt::Global<isize> = rt::Global::new(0);

impl CpuProfiler {
    pub unsafe fn StartProfiling_Tagged_String_(
        this: *mut Self,
        title: internal_Tagged_c3d49<String_>,
        options: *mut CpuProfilingOptions,
        mut delegate: unique_ptr_DiscardedSamplesDelegate,
    ) -> CpuProfilingResult {
        let _delegate = rt::guard(&raw mut delegate);
        {
            rt::temp!(t_1, CpuProfilingOptions);
            Self::StartProfiling_i8_ptr(
                this,
                CpuProfilesCollection::GetName(
                    (*this).profiles_.op_arrow(),
                    <internal_Tagged_c3d49<Name>>::internal_new_T_768_2b277::<String_>(title),
                ),
                {
                    CpuProfilingOptions::ctor(t_1.p(), options);
                    t_1.live()
                },
                unique_ptr_DiscardedSamplesDelegate::new(&raw mut delegate),
            )
        }
    }

    pub unsafe fn StartProcessorIfNotStarted(this: *mut Self) {
        if (*this).processor_.to_bool() {
            ProfilerEventsProcessor::AddCurrentStack(
                (*this).processor_.op_arrow(),
                false,
                __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt),
            );
            return;
        }
        if !(*this).profiling_scope_.to_bool() {
            Self::EnableLogging(this);
        }
        if !(*this).symbolizer_.to_bool() {
            unique_ptr_Symbolizer::__Cr_op_assign_T_93b4f(
                &raw mut (*this).symbolizer_,
                &mut rt::scoped(make_unique_Symbolizer_0(ProfilerCodeObserver::instruction_stream_map(
                    (*this).code_observer_.op_arrow(),
                )))
                .0,
            );
        }
        let sampling_interval = Self::ComputeSamplingInterval(this);
        let p_1 = SamplingEventsProcessor::op_new(size_of::<SamplingEventsProcessor>()) as *mut SamplingEventsProcessor;
        SamplingEventsProcessor::ctor(
            p_1,
            (*this).isolate_,
            (*this).symbolizer_.get(),
            (*this).code_observer_.get(),
            (*this).profiles_.get(),
            sampling_interval,
            (*this).use_precise_sampling_,
            (*this).sample_context_extractor_,
        );
        unique_ptr_ProfilerEventsProcessor::reset_ProfilerEventsProcessor_ptr(
            &raw mut (*this).processor_,
            p_1 as *mut ProfilerEventsProcessor,
        );
        (*this).is_profiling_ = true;
        // Enable stack sampling.
        ProfilerEventsProcessor::AddCurrentStack(
            (*this).processor_.op_arrow(),
            false,
            __Cr_optional_15d95::<usize>::__Cr_new_nullopt_t_17fdb(nullopt),
        );
        rt::check!(
            Thread::StartSynchronously((*this).processor_.op_arrow() as *mut Thread),
            V8_Fatal,
            c"processor_->StartSynchronously()"
        );
    }

    pub unsafe fn StopProfiling_i8_ptr(this: *mut Self, title: *const i8) -> *mut CpuProfile {
        let profile = CpuProfilesCollection::Lookup((*this).profiles_.op_arrow(), title);
        if !profile.is_null() {
            return Self::StopProfiling(this, CpuProfile::id(profile));
        }
        std::ptr::null_mut::<CpuProfile>()
    }

    pub unsafe fn StopProfiling(this: *mut Self, id: u32) -> *mut CpuProfile {
        if !(*this).is_profiling_ {
            return std::ptr::null_mut::<CpuProfile>();
        }
        let last_profile = CpuProfilesCollection::IsLastProfileLeft((*this).profiles_.op_arrow(), id);
        if last_profile {
            Self::StopProcessor(this);
        }
        let profile = CpuProfilesCollection::StopProfiling((*this).profiles_.op_arrow(), id);
        Self::AdjustSamplingInterval(this);
        if last_profile && (*this).logging_mode_ == kLazyLogging {
            Self::DisableLogging(this);
        }
        profile
    }

    pub unsafe fn StopProfiling_Tagged_String_(
        this: *mut Self,
        title: internal_Tagged_c3d49<String_>,
    ) -> *mut CpuProfile {
        Self::StopProfiling_i8_ptr(
            this,
            CpuProfilesCollection::GetName(
                (*this).profiles_.op_arrow(),
                <internal_Tagged_c3d49<Name>>::internal_new_T_768_2b277::<String_>(title),
            ),
        )
    }

    pub unsafe fn StopProcessor(this: *mut Self) {
        (*this).is_profiling_ = false;
        ProfilerEventsProcessor::StopSynchronously((*this).processor_.op_arrow());
        unique_ptr_ProfilerEventsProcessor::reset_ProfilerEventsProcessor_ptr(
            &raw mut (*this).processor_,
            std::ptr::null_mut::<ProfilerEventsProcessor>(),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventRecord {
    pub type_: CodeEventRecord_Type,
    pub order: u32,
}

pub type CodeEventRecord_Type = i32;
pub mod code_event_record_type {
    pub const kNoEvent: i32 = 0;
    pub const kCodeCreation: i32 = 1;
    pub const kCodeMove: i32 = 2;
    pub const kCodeDisableOpt: i32 = 3;
    pub const kCodeDeopt: i32 = 4;
    pub const kReportBuiltin: i32 = 5;
    pub const kCodeDelete: i32 = 6;
    pub const kNativeContextMove: i32 = 7;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeCreateEventRecord {
    pub base: CodeEventRecord,
    pub instruction_start: usize,
    pub entry: *mut CodeEntry,
    pub instruction_size: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeMoveEventRecord {
    pub base: CodeEventRecord,
    pub from_instruction_start: usize,
    pub to_instruction_start: usize,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeDisableOptEventRecord {
    pub base: CodeEventRecord,
    pub instruction_start: usize,
    pub bailout_reason: *const i8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeDeoptEventRecord {
    pub base: CodeEventRecord,
    pub instruction_start: usize,
    pub deopt_reason: *const i8,
    pub deopt_id: i32,
    pub pc: usize,
    pub fp_to_sp_delta: i32,
    pub deopt_frames: *mut CpuProfileDeoptFrame,
    pub deopt_frame_count: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReportBuiltinEventRecord {
    pub base: CodeEventRecord,
    pub instruction_start: usize,
    pub instruction_size: u32,
    pub builtin: Builtin,
}

/// Signals that a native context's address has changed.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeContextMoveEventRecord {
    pub base: CodeEventRecord,
    pub from_address: usize,
    pub to_address: usize,
}

/// A record type for sending samples from the main thread/signal handler to the
/// profiling thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TickSampleEventRecord {
    pub order: u32,
    pub sample: TickSample,
}

impl TickSampleEventRecord {
    /// The parameterless constructor is used when we dequeue data from
    /// the ticks buffer.
    #[inline]
    pub unsafe fn ctor(this: *mut Self) { TickSample::ctor(&raw mut (*this).sample); }

    #[inline]
    pub unsafe fn ctor_u32(this: *mut Self, order: u32) {
        (*this).order = order;
        TickSample::ctor(&raw mut (*this).sample);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeDeleteEventRecord {
    pub base: CodeEventRecord,
    pub entry: *mut CodeEntry,
}

/// A record type for sending code events (e.g. create, move, delete) to the
/// profiling thread.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CodeEventsContainer {
    pub CodeDeoptEventRecord_: CodeDeoptEventRecord,
}

impl CodeEventsContainer {
    #[inline(always)]
    pub unsafe fn generic(&self) -> *mut CodeEventRecord {
        &raw const self.CodeDeoptEventRecord_ as *mut CodeEventRecord
    }

    #[inline(always)]
    pub unsafe fn CodeCreateEventRecord_(&self) -> *mut CodeCreateEventRecord {
        &raw const self.CodeDeoptEventRecord_ as *mut CodeCreateEventRecord
    }

    #[inline(always)]
    pub unsafe fn CodeMoveEventRecord_(&self) -> *mut CodeMoveEventRecord {
        &raw const self.CodeDeoptEventRecord_ as *mut CodeMoveEventRecord
    }

    #[inline(always)]
    pub unsafe fn CodeDisableOptEventRecord_(&self) -> *mut CodeDisableOptEventRecord {
        &raw const self.CodeDeoptEventRecord_ as *mut CodeDisableOptEventRecord
    }

    #[inline(always)]
    pub unsafe fn ReportBuiltinEventRecord_(&self) -> *mut ReportBuiltinEventRecord {
        &raw const self.CodeDeoptEventRecord_ as *mut ReportBuiltinEventRecord
    }

    #[inline(always)]
    pub unsafe fn CodeDeleteEventRecord_(&self) -> *mut CodeDeleteEventRecord {
        &raw const self.CodeDeoptEventRecord_ as *mut CodeDeleteEventRecord
    }

    #[inline(always)]
    pub unsafe fn NativeContextMoveEventRecord_(&self) -> *mut NativeContextMoveEventRecord {
        &raw const self.CodeDeoptEventRecord_ as *mut NativeContextMoveEventRecord
    }
}

impl CodeEventsContainer {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, type_: CodeEventRecord_Type) { (*(*this).generic()).type_ = type_; }
}

/// Maintains the number of active CPU profilers in an isolate, and routes
/// logging to a given ProfilerListener.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilingScope {
    pub isolate_: *mut Isolate,
    pub listener_: *mut ProfilerListener,
}

/// This class implements both the profile events processor thread and
/// methods called by event producers: VM and stack sampler threads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerEventsProcessor {
    pub base_Thread: Thread,
    pub base_CodeEventObserver: CodeEventObserver,
    pub symbolizer_: *mut Symbolizer,
    pub code_observer_: *mut ProfilerCodeObserver,
    pub profiles_: *mut CpuProfilesCollection,
    pub running_: __Cr_atomic_d82f7<bool>,
    pub running_cond_: ConditionVariable,
    pub running_mutex_: Mutex,
    pub events_buffer_: LockedQueue<CodeEventsContainer>,
    pub ticks_from_vm_buffer_: LockedQueue<TickSampleEventRecord>,
    pub last_code_event_id_: atomic_u32,
    pub last_processed_code_event_id_: u32,
    pub isolate_: *mut Isolate,
    pub sample_context_extractor_: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate) -> *mut rt::c_void>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerEventsProcessor_vtable {
    pub destroy: unsafe fn(*mut ProfilerEventsProcessor),
    pub delete: unsafe fn(*mut ProfilerEventsProcessor),
    pub Run: unsafe fn(*mut ProfilerEventsProcessor),
    pub NotifyStartedAndDispatch: unsafe fn(*mut ProfilerEventsProcessor),
    pub Dispatch: unsafe fn(*mut ProfilerEventsProcessor),
    pub CodeEventHandler: unsafe fn(*mut ProfilerEventsProcessor, *const CodeEventsContainer),
    pub SetSamplingInterval: unsafe fn(*mut ProfilerEventsProcessor, usize),
    pub ProcessOneSample: unsafe fn(*mut ProfilerEventsProcessor) -> ProfilerEventsProcessor_SampleProcessingResult,
}

pub static ProfilerEventsProcessor_VTABLE: rt::Const<(
    rt::VTable<ProfilerEventsProcessor_vtable>,
    rt::VTable<CodeEventObserver_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProfilerEventsProcessor_vtable {
            destroy: ProfilerEventsProcessor::dtor,
            delete: |p0| unsafe {
                ProfilerEventsProcessor::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: |p0| rt::pure_virtual(),
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
            CodeEventHandler: ProfilerEventsProcessor::CodeEventHandler,
            SetSamplingInterval: |p0, p1| unsafe {
                ProfilerEventsProcessor::SetSamplingInterval(p0, rt::same_bytes(p1))
            },
            ProcessOneSample: |p0| rt::pure_virtual(),
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(ProfilerEventsProcessor, base_CodeEventObserver) as isize),
        type_info: std::ptr::null(),
        slots: CodeEventObserver_vtable {
            CodeEventHandler: |p0, p1| unsafe {
                ProfilerEventsProcessor::CodeEventHandler(
                    (p0 as *mut u8).sub(offset_of!(ProfilerEventsProcessor, base_CodeEventObserver))
                        as *mut ProfilerEventsProcessor,
                    p1,
                )
            },
            destroy: |p0| unsafe {
                ProfilerEventsProcessor::dtor(
                    (p0 as *mut u8).sub(offset_of!(ProfilerEventsProcessor, base_CodeEventObserver))
                        as *mut ProfilerEventsProcessor,
                )
            },
            delete: |p0| unsafe {
                ProfilerEventsProcessor::dtor(
                    (p0 as *mut u8).sub(offset_of!(ProfilerEventsProcessor, base_CodeEventObserver))
                        as *mut ProfilerEventsProcessor,
                );
                rt::operator_delete(
                    (p0 as *mut u8).sub(offset_of!(ProfilerEventsProcessor, base_CodeEventObserver)) as *mut rt::c_void
                );
            },
        },
    },
));

impl ProfilerEventsProcessor {
    #[inline]
    pub unsafe fn SetSamplingInterval(this: *mut Self, p1: TimeDelta) {}
}

pub type ProfilerEventsProcessor_SampleProcessingResult = u32;
impl ProfilerEventsProcessor {
    pub const OneSampleProcessed: ProfilerEventsProcessor_SampleProcessingResult = 0;
    pub const FoundSampleForNextCodeEvent: ProfilerEventsProcessor_SampleProcessingResult = 1;
    pub const NoSamplesInQueue: ProfilerEventsProcessor_SampleProcessingResult = 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingEventsProcessor {
    pub base: ProfilerEventsProcessor,
    pub ticks_buffer_: SamplingCircularQueue_TickSampleEventRecord_246,
    pub sampler_: unique_ptr_Sampler,
    /// Samples & code events processing period.
    pub period_: TimeDelta,
    /// Whether or not busy-waiting is used for
    /// low sampling intervals on Windows.
    pub use_precise_sampling_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SamplingEventsProcessor_vtable {
    pub destroy: unsafe fn(*mut SamplingEventsProcessor),
    pub delete: unsafe fn(*mut SamplingEventsProcessor),
    pub Run: unsafe fn(*mut SamplingEventsProcessor),
    pub NotifyStartedAndDispatch: unsafe fn(*mut SamplingEventsProcessor),
    pub Dispatch: unsafe fn(*mut SamplingEventsProcessor),
    pub CodeEventHandler: unsafe fn(*mut SamplingEventsProcessor, *const CodeEventsContainer),
    pub SetSamplingInterval: unsafe fn(*mut SamplingEventsProcessor, usize),
    pub ProcessOneSample: unsafe fn(*mut SamplingEventsProcessor) -> ProfilerEventsProcessor_SampleProcessingResult,
}

pub static SamplingEventsProcessor_VTABLE: rt::Const<(
    rt::VTable<SamplingEventsProcessor_vtable>,
    rt::VTable<CodeEventObserver_vtable>,
)> = rt::Const::new((
    rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: SamplingEventsProcessor_vtable {
            destroy: SamplingEventsProcessor::dtor,
            delete: |p0| unsafe {
                SamplingEventsProcessor::dtor(p0);
                SamplingEventsProcessor::op_delete(p0 as *mut rt::c_void);
            },
            Run: SamplingEventsProcessor::Run,
            NotifyStartedAndDispatch: |p0| unsafe { Thread::NotifyStartedAndDispatch(p0 as *mut Thread) },
            Dispatch: |p0| unsafe { Thread::Dispatch(p0 as *mut Thread) },
            CodeEventHandler: |p0, p1| unsafe {
                ProfilerEventsProcessor::CodeEventHandler(p0 as *mut ProfilerEventsProcessor, p1)
            },
            SetSamplingInterval: |p0, p1| unsafe {
                SamplingEventsProcessor::SetSamplingInterval(p0, rt::same_bytes(p1))
            },
            ProcessOneSample: SamplingEventsProcessor::ProcessOneSample,
        },
    },
    rt::VTable {
        offset_to_top: -(offset_of!(SamplingEventsProcessor, base.base_CodeEventObserver) as isize),
        type_info: std::ptr::null(),
        slots: CodeEventObserver_vtable {
            CodeEventHandler: |p0, p1| unsafe {
                ProfilerEventsProcessor::CodeEventHandler(
                    (p0 as *mut u8).sub(offset_of!(ProfilerEventsProcessor, base_CodeEventObserver))
                        as *mut ProfilerEventsProcessor,
                    p1,
                )
            },
            destroy: |p0| unsafe {
                SamplingEventsProcessor::dtor(
                    (p0 as *mut u8).sub(offset_of!(SamplingEventsProcessor, base.base_CodeEventObserver))
                        as *mut SamplingEventsProcessor,
                )
            },
            delete: |p0| unsafe {
                SamplingEventsProcessor::dtor(
                    (p0 as *mut u8).sub(offset_of!(SamplingEventsProcessor, base.base_CodeEventObserver))
                        as *mut SamplingEventsProcessor,
                );
                SamplingEventsProcessor::op_delete(
                    (p0 as *mut u8).sub(offset_of!(SamplingEventsProcessor, base.base_CodeEventObserver))
                        as *mut rt::c_void,
                );
            },
        },
    },
));

impl SamplingEventsProcessor {
    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn sampler(this: *mut Self) -> *mut Sampler { (*this).sampler_.get() }

    #[inline]
    pub unsafe fn period(this: *const Self) -> TimeDelta { (*this).period_ }
}

/// Builds and maintains an InstructionStreamMap tracking code objects on the VM
/// heap. While alive, logs generated code, callbacks, and builtins from the
/// isolate. Redirects events to the profiler events processor when present.
/// CodeEntry lifetime is associated with the given CodeEntryStorage.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerCodeObserver_vtable {
    pub CodeEventHandler: unsafe fn(*mut ProfilerCodeObserver, *const CodeEventsContainer),
    pub destroy: unsafe fn(*mut ProfilerCodeObserver),
    pub delete: unsafe fn(*mut ProfilerCodeObserver),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerCodeObserver {
    pub base: CodeEventObserver,
    pub isolate_: *mut Isolate,
    pub code_entries_: *mut CodeEntryStorage,
    pub code_map_: InstructionStreamMap,
    pub weak_code_registry_: WeakCodeRegistry,
    pub processor_: *mut ProfilerEventsProcessor,
}

impl rt::Destroy for ProfilerCodeObserver {
    #[inline(always)]
    unsafe fn destroy(this: *mut ProfilerCodeObserver) { ProfilerCodeObserver::dtor(this) }
}

pub static ProfilerCodeObserver_VTABLE: rt::Const<(rt::VTable<ProfilerCodeObserver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: ProfilerCodeObserver_vtable {
            CodeEventHandler: ProfilerCodeObserver::CodeEventHandler,
            destroy: ProfilerCodeObserver::dtor,
            delete: |p0| unsafe {
                ProfilerCodeObserver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

impl ProfilerCodeObserver {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*this).base.vptr = &raw const ProfilerCodeObserver_VTABLE.0.0.slots as *const rt::Table;
        WeakCodeRegistry::dtor(&raw mut (*this).weak_code_registry_);
        InstructionStreamMap::dtor(&raw mut (*this).code_map_);
        CodeEventObserver::dtor(this as *mut CodeEventObserver);
    }

    #[inline]
    pub unsafe fn code_entries(this: *mut Self) -> *mut CodeEntryStorage { (*this).code_entries_ }

    #[inline]
    pub unsafe fn instruction_stream_map(this: *mut Self) -> *mut InstructionStreamMap { &raw mut (*this).code_map_ }

    #[inline]
    pub unsafe fn weak_code_registry(this: *mut Self) -> *mut WeakCodeRegistry { &raw mut (*this).weak_code_registry_ }

    /// Redirects code events to be enqueued on the given events processor.
    #[inline]
    pub unsafe fn set_processor(this: *mut Self, processor: *mut ProfilerEventsProcessor) {
        (*this).processor_ = processor;
    }

    /// Stops redirection of code events onto an events processor.
    #[inline]
    pub unsafe fn clear_processor(this: *mut Self) {
        (*this).processor_ = std::ptr::null_mut::<ProfilerEventsProcessor>();
    }
}

/// The CpuProfiler is a sampling CPU profiler for JS frames. It corresponds to
/// v8::CpuProfiler at the API level. It spawns an additional thread which is
/// responsible for triggering samples and then symbolizing the samples with
/// function names. To symbolize on a background thread, the profiler copies
/// metadata about generated code off-heap.
///
/// Sampling is done using posix signals (except on Windows). The profiling
/// thread sends a signal to the main thread, based on a timer. The signal
/// handler can interrupt the main thread between any arbitrary instructions.
/// This means we are very careful about reading stack values during the signal
/// handler as we could be in the middle of an operation that is modifying the
/// stack.
///
/// The story on Windows is similar except we use thread suspend and resume.
///
/// Samples are passed to the profiling thread via a circular buffer. The
/// profiling thread symbolizes the samples by looking up the code pointers
/// against its own list of code objects. The profiling thread also listens for
/// code creation/move/deletion events (from the GC), to maintain its list of
/// code objects accurately.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CpuProfiler {
    pub isolate_: *mut Isolate,
    pub naming_mode_: CpuProfilingNamingMode,
    pub logging_mode_: CpuProfilingLoggingMode,
    pub use_precise_sampling_: bool,
    pub sample_context_extractor_: Option<unsafe fn(*mut crate::include::v8_isolate::Isolate) -> *mut rt::c_void>,
    /// Sampling interval to which per-profile sampling intervals will be clamped
    /// to a multiple of, or used as the default if unspecified.
    pub base_sampling_interval_: TimeDelta,
    /// Storage for CodeEntry objects allocated by the profiler. May live for
    /// multiple profiling sessions, independent of heap listener state.
    pub code_entries_: CodeEntryStorage,
    pub code_observer_: unique_ptr_ProfilerCodeObserver,
    pub profiles_: unique_ptr_CpuProfilesCollection,
    pub symbolizer_: unique_ptr_Symbolizer,
    pub processor_: unique_ptr_ProfilerEventsProcessor,
    pub profiler_listener_: unique_ptr_ProfilerListener,
    pub profiling_scope_: unique_ptr_ProfilingScope,
    pub is_profiling_: bool,
}

impl rt::Destroy for CpuProfiler {
    #[inline(always)]
    unsafe fn destroy(this: *mut CpuProfiler) { CpuProfiler::dtor(this) }
}

impl CpuProfiler {
    #[inline]
    pub unsafe fn sampling_interval(this: *const Self) -> TimeDelta { (*this).base_sampling_interval_ }

    #[inline]
    pub unsafe fn symbolizer(this: *const Self) -> *mut Symbolizer { (*this).symbolizer_.get() }

    #[cfg(feature = "cctest")]
    #[inline]
    pub unsafe fn processor(this: *const Self) -> *mut ProfilerEventsProcessor { (*this).processor_.get() }

    #[inline]
    pub unsafe fn isolate(this: *const Self) -> *mut Isolate { (*this).isolate_ }

    #[inline]
    pub unsafe fn code_entries(this: *mut Self) -> *mut CodeEntryStorage { &raw mut (*this).code_entries_ }

    #[inline]
    pub unsafe fn profiler_listener_for_test(this: *const Self) -> *mut ProfilerListener {
        (*this).profiler_listener_.get()
    }

    #[inline]
    pub unsafe fn code_map_for_test(this: *mut Self) -> *mut InstructionStreamMap {
        ProfilerCodeObserver::instruction_stream_map((*this).code_observer_.op_arrow())
    }
}

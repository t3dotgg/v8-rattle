// Copyright 2010 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/cpu-profiler-inl.h, src/profiler/cpu-profiler.cc, src/profiler/cpu-profiler.h
// What libv8.so has in another form than src/profiler/cpu_profiler.rs, or alone.

use super::*;
use crate::include::v8_platform::TracingControllerVtable;

/// This class implements both the profile events processor thread and
/// methods called by event producers: VM and stack sampler threads.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ProfilerEventsProcessor {
    pub base_thread: Thread,
    pub base_code_event_observer: CodeEventObserver,
    pub symbolizer: *mut Symbolizer,
    pub code_observer: *mut ProfilerCodeObserver,
    pub profiles: *mut CpuProfilesCollection,
    pub running: AtomicBool,
    pub running_cond: ConditionVariable,
    pub running_mutex: Mutex,
    pub events_buffer: LockedQueue<CodeEventsContainer>,
    pub ticks_from_vm_buffer: LockedQueue<TickSampleEventRecord>,
    pub last_code_event_id: atomic<u32, AtomicBaseTrue<u32>>,
    pub last_processed_code_event_id: u32,
    pub isolate: *mut Isolate,
    pub sample_context_extractor: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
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
    pub isolate: *mut Isolate,
    pub naming_mode: CpuProfilingNamingMode,
    pub logging_mode: CpuProfilingLoggingMode,
    pub use_precise_sampling: bool,
    pub sample_context_extractor: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    /// Sampling interval to which per-profile sampling intervals will be clamped
    /// to a multiple of, or used as the default if unspecified.
    pub base_sampling_interval: TimeDelta,
    /// Storage for CodeEntry objects allocated by the profiler. May live for
    /// multiple profiling sessions, independent of heap listener state.
    pub code_entries: CodeEntryStorage,
    pub code_observer: unique_ptr<ProfilerCodeObserver, default_delete<ProfilerCodeObserver>>,
    pub profiles: unique_ptr<CpuProfilesCollection, default_delete<CpuProfilesCollection>>,
    pub symbolizer: unique_ptr<Symbolizer, default_delete<Symbolizer>>,
    pub processor: unique_ptr<ProfilerEventsProcessor, default_delete<ProfilerEventsProcessor>>,
    pub profiler_listener: unique_ptr<ProfilerListener, default_delete<ProfilerListener>>,
    pub profiling_scope: unique_ptr<ProfilingScope, default_delete<ProfilingScope>>,
    pub is_profiling: bool,
}

impl ProfilerEventsProcessor {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        symbolizer: *mut Symbolizer,
        code_observer: *mut ProfilerCodeObserver,
        profiles: *mut CpuProfilesCollection,
        sample_context_extractor: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    ) {
        Thread::construct(
            this as *mut Thread,
            &ThreadOptions::with_name(c"v8:ProfEvntProc".as_ptr(), PROFILER_STACK_SIZE),
        );
        *rt::base_after::<Thread, _, CodeEventObserver>(this) = CodeEventObserver::new();
        (*this).base_thread.vptr = rt::table!(PROFILER_EVENTS_PROCESSOR_VTABLE);
        (*this).base_code_event_observer.vptr = rt::table!(PROFILER_EVENTS_PROCESSOR_VTABLE, 1);
        (*this).symbolizer = symbolizer;
        (*this).code_observer = code_observer;
        (*this).profiles = profiles;
        (*this).running = AtomicBool::from_d(true);
        ConditionVariable::construct(&raw mut (*this).running_cond);
        Mutex::construct(&raw mut (*this).running_mutex);
        LockedQueue::<CodeEventsContainer>::construct(&raw mut (*this).events_buffer);
        LockedQueue::<TickSampleEventRecord>::construct_tick_sample_event_record(&raw mut (*this).ticks_from_vm_buffer);
        (*this).last_code_event_id = atomic::<u32, AtomicBaseTrue<u32>>::from_d(0);
        (*this).last_processed_code_event_id = 0;
        (*this).isolate = isolate;
        (*this).sample_context_extractor = sample_context_extractor;
        ProfilerCodeObserver::set_processor((*this).code_observer, this);
    }
}

impl SamplingEventsProcessor {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        symbolizer: *mut Symbolizer,
        code_observer: *mut ProfilerCodeObserver,
        profiles: *mut CpuProfilesCollection,
        period: TimeDelta,
        use_precise_sampling: bool,
        sample_context_extractor: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    ) {
        ProfilerEventsProcessor::construct(
            this as *mut ProfilerEventsProcessor,
            isolate,
            symbolizer,
            code_observer,
            profiles,
            sample_context_extractor,
        );
        (*this).base.base_thread.vptr = rt::table!(SAMPLING_EVENTS_PROCESSOR_VTABLE);
        (*this).base.base_code_event_observer.vptr = rt::table!(SAMPLING_EVENTS_PROCESSOR_VTABLE, 1);
        SamplingCircularQueue246::construct(&raw mut (*this).ticks_buffer);
        let p = rt::operator_new(size_of::<CpuSampler>()) as *mut CpuSampler;
        CpuSampler::construct(p, isolate, this);
        (*this).sampler = unique_ptr::<Sampler, default_delete<Sampler>>::with_p(p as *mut Sampler);
        (*this).period = period;
        (*this).use_precise_sampling = use_precise_sampling;
        // Check whether the sampler can be used. If this fails on test bots, the
        // corresponding test probably needs to be disabled in the sandbox +
        // hardware support configuration until crbug.com/429173713 is resolved.
        check!(
            hardware_sandboxing_disabled_or_supports_signal_delivery_in_sandbox(),
            c"HardwareSandboxingDisabledOrSupportsSignalDeliveryInSandbox()"
        );
        Sampler::start((*this).sampler.arrow());
    }
}

impl CpuProfiler {
    pub unsafe fn set_sample_context_extractor(
        this: *mut Self,
        extractor: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    ) {
        (*this).sample_context_extractor = extractor;
    }

    pub unsafe fn start_profiling_str(
        this: *mut Self,
        title: *const i8,
        options: *mut CpuProfilingOptions,
        mut delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    ) -> CpuProfilingResult {
        let _delegate = rt::guard(&raw mut delegate);
        let result: CpuProfilingResult = {
            rt::temp!(t, CpuProfilingOptions);
            CpuProfilesCollection::start_profiling(
                (*this).profiles.arrow(),
                title,
                {
                    CpuProfilingOptions::construct_move(t.p(), options);
                    t.live()
                },
                unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::new_move(
                    &raw mut delegate,
                ),
            )
        };
        // TODO(nicodubus): Revisit logic for if we want to do anything different for
        // AlreadyStarted
        if matches!(result.status, CpuProfilingStatus::Started | CpuProfilingStatus::AlreadyStarted) {
            let mut trace_event_unique_category_group_enabled =
                acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC678.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled.is_null() {
                let object = TraceEventHelper::get_tracing_controller();
                trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                    .get_category_group_enabled)(
                    object, c"v8".as_ptr()
                );
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC678.p(),
                    trace_event_unique_category_group_enabled as usize as isize,
                );
            }
            rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
            if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
                & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                    | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                != 0
            {
                let h = add_trace_event(
                    b'X' as i8,
                    trace_event_unique_category_group_enabled,
                    c"CpuProfiler::StartProfiling".as_ptr(),
                    std::ptr::null::<i8>(),
                    NO_ID,
                    NO_ID,
                    0,
                );
                ScopedTracer::initialize(
                    &raw mut trace_event_unique_tracer,
                    trace_event_unique_category_group_enabled,
                    c"CpuProfiler::StartProfiling".as_ptr(),
                    h,
                );
            }
            Self::adjust_sampling_interval(this);
            Self::start_processor_if_not_started(this);
            // after start_processor_if_not_started processor must exist.
            // Collect script rundown at the start of profiling if trace category is
            // turned on
            let mut source_rundown_trace_enabled = false;
            let mut source_rundown_sources_trace_enabled = false;
            let mut trace_event_unique_category_group_enabled_2 =
                acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC690.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled_2.is_null() {
                let object = TraceEventHelper::get_tracing_controller();
                trace_event_unique_category_group_enabled_2 = ((**(object as *const *const TracingControllerVtable))
                    .get_category_group_enabled)(
                    object,
                    c"disabled-by-default-devtools.v8-source-rundown".as_ptr(),
                );
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC690.p(),
                    trace_event_unique_category_group_enabled_2 as usize as isize,
                );
            }
            if (relaxed_load_i8(trace_event_unique_category_group_enabled_2 as *const i8) as i32
                & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                    | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                != 0
            {
                source_rundown_trace_enabled = true;
            } else {
                source_rundown_trace_enabled = false;
            }
            let mut trace_event_unique_category_group_enabled_3 =
                acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC693.p()) as usize as *const u8;
            if trace_event_unique_category_group_enabled_3.is_null() {
                let object = TraceEventHelper::get_tracing_controller();
                trace_event_unique_category_group_enabled_3 = ((**(object as *const *const TracingControllerVtable))
                    .get_category_group_enabled)(
                    object,
                    c"disabled-by-default-devtools.v8-source-rundown-sources".as_ptr(),
                );
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC693.p(),
                    trace_event_unique_category_group_enabled_3 as usize as isize,
                );
            }
            if (relaxed_load_i8(trace_event_unique_category_group_enabled_3 as *const i8) as i32
                & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                    | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                != 0
            {
                source_rundown_sources_trace_enabled = true;
            } else {
                source_rundown_sources_trace_enabled = false;
            }
            if source_rundown_trace_enabled || source_rundown_sources_trace_enabled {
                let script_objects = Factory::script_list(Isolate::factory((*this).isolate));
                let script_objects_len =
                    *SafeHeapObjectSize::value_move(&mut WeakArrayList::length(script_objects.arrow().arrow()));
                for i in 0..script_objects_len {
                    let mut script_object = TaggedHeapObject::new();
                    if TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(
                        script_objects.arrow().arrow()
                            as *const TaggedArrayBase<WeakArrayList, MaybeObject, HeapObject>,
                        i,
                    )
                    .base
                    .get_heap_object_if_weak_weak(&raw mut script_object)
                    {
                        let script = cast::<TaggedHeapObject, Tagged<Script>, Script, HeapObject>(script_object);
                        if source_rundown_trace_enabled {
                            Script::trace_script_rundown(script.arrow());
                        }
                        if source_rundown_sources_trace_enabled {
                            Script::trace_script_rundown_sources(script.arrow());
                        }
                    }
                }
            }
        }
        result
    }
}

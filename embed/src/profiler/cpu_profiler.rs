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
    pub symbolizer: Ptr<Symbolizer>,
    pub code_observer: Ptr<ProfilerCodeObserver>,
    pub profiles: Ptr<CpuProfilesCollection>,
    pub running: AtomicBool,
    pub running_cond: ConditionVariable,
    pub running_mutex: Mutex,
    pub events_buffer: LockedQueue<CodeEventsContainer>,
    pub ticks_from_vm_buffer: LockedQueue<TickSampleEventRecord>,
    pub last_code_event_id: atomic<u32, __atomic_base<u32>>,
    pub last_processed_code_event_id: u32,
    pub isolate: Ptr<Isolate>,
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
    pub isolate: Ptr<Isolate>,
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
        &self,
        isolate: Ptr<Isolate>,
        symbolizer: Ptr<Symbolizer>,
        code_observer: Ptr<ProfilerCodeObserver>,
        profiles: Ptr<CpuProfilesCollection>,
        sample_context_extractor: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    ) {
        Thread::construct(self, Ptr::to(&mut ThreadOptions::with_name(c"v8:ProfEvntProc".p(), PROFILER_STACK_SIZE)));
        *rt::base_after!(self.p(), Thread, CodeEventObserver).m() = CodeEventObserver::new();
        self.m().vptr = Ptr::new(rt::table!(PROFILER_EVENTS_PROCESSOR_VTABLE));
        self.m().base_code_event_observer.vptr = Ptr::new(rt::table!(PROFILER_EVENTS_PROCESSOR_VTABLE, 1));
        self.m().symbolizer = symbolizer;
        self.m().code_observer = code_observer;
        self.m().profiles = profiles;
        self.m().running = AtomicBool::from_value(true);
        self.running_cond.construct();
        self.running_mutex.construct();
        self.events_buffer.construct();
        self.ticks_from_vm_buffer.construct_tick_sample_event_record();
        self.m().last_code_event_id = atomic::<u32, __atomic_base<u32>>::from_value(0);
        self.m().last_processed_code_event_id = 0;
        self.m().isolate = isolate;
        self.m().sample_context_extractor = sample_context_extractor;
        self.code_observer.set_processor(self.p());
    }
}

impl SamplingEventsProcessor {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        symbolizer: Ptr<Symbolizer>,
        code_observer: Ptr<ProfilerCodeObserver>,
        profiles: Ptr<CpuProfilesCollection>,
        period: TimeDelta,
        use_precise_sampling: bool,
        sample_context_extractor: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    ) {
        ProfilerEventsProcessor::construct(
            self,
            isolate,
            symbolizer,
            code_observer,
            profiles,
            sample_context_extractor,
        );
        self.m().vptr = Ptr::new(rt::table!(SAMPLING_EVENTS_PROCESSOR_VTABLE));
        self.m().base_code_event_observer.vptr = Ptr::new(rt::table!(SAMPLING_EVENTS_PROCESSOR_VTABLE, 1));
        self.ticks_buffer.construct();
        let p = rt::operator_new(size_of::<CpuSampler>()).cast::<CpuSampler>();
        p.construct(isolate, self.p());
        self.m().sampler = unique_ptr::<Sampler, default_delete<Sampler>>::with_ptr(p.cast());
        self.m().period = period;
        self.m().use_precise_sampling = use_precise_sampling;
        // Check whether the sampler can be used. If this fails on test bots, the
        // corresponding test probably needs to be disabled in the sandbox +
        // hardware support configuration until crbug.com/429173713 is resolved.
        check!(
            hardware_sandboxing_disabled_or_supports_signal_delivery_in_sandbox(),
            c"HardwareSandboxingDisabledOrSupportsSignalDeliveryInSandbox()"
        );
        self.sampler.start();
    }
}

impl CpuProfiler {
    pub unsafe fn set_sample_context_extractor(
        &self,
        extractor: Option<unsafe extern "C" fn(*mut v8_isolate::Isolate) -> *mut rt::c_void>,
    ) {
        self.m().sample_context_extractor = extractor;
    }

    pub unsafe fn start_profiling_str(
        &self,
        title: Ptr<i8>,
        options: Ptr<CpuProfilingOptions>,
        mut delegate: unique_ptr<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>,
    ) -> CpuProfilingResult {
        let _delegate = rt::guard(delegate.p());
        let result: CpuProfilingResult = {
            rt::temp!(t, CpuProfilingOptions);
            self.profiles.start_profiling(
                title,
                {
                    t.p().construct_move(options);
                    t.live()
                },
                unique_ptr::new_move(delegate.p()),
            )
        };
        // TODO(nicodubus): Revisit logic for if we want to do anything different for
        // AlreadyStarted
        if matches!(result.status, CpuProfilingStatus::Started | CpuProfilingStatus::AlreadyStarted) {
            let mut trace_event_unique_category_group_enabled =
                Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC678.p().raw()) as usize as *mut u8);
            if trace_event_unique_category_group_enabled.is_null() {
                let object = TraceEventHelper::get_tracing_controller();
                trace_event_unique_category_group_enabled = Ptr::new(((*object
                    .cast::<Ptr<TracingControllerVtable>>())
                .get_category_group_enabled)(
                    object.raw(), c"v8".as_ptr()
                ));
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC678.p().raw(),
                    trace_event_unique_category_group_enabled.raw() as usize as isize,
                );
            }
            rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
            if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
                & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                    | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                != 0
            {
                let h = add_trace_event(
                    b'X' as i8,
                    trace_event_unique_category_group_enabled,
                    c"CpuProfiler::StartProfiling".p(),
                    Ptr::null(),
                    NO_ID,
                    NO_ID,
                    0,
                );
                trace_event_unique_tracer.initialize(
                    trace_event_unique_category_group_enabled,
                    c"CpuProfiler::StartProfiling".p(),
                    h,
                );
            }
            self.adjust_sampling_interval();
            self.start_processor_if_not_started();
            // after start_processor_if_not_started processor must exist.
            // Collect script rundown at the start of profiling if trace category is
            // turned on
            let mut source_rundown_trace_enabled = false;
            let mut source_rundown_sources_trace_enabled = false;
            let mut trace_event_unique_category_group_enabled_2 =
                Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC690.p().raw()) as usize as *mut u8);
            if trace_event_unique_category_group_enabled_2.is_null() {
                let object = TraceEventHelper::get_tracing_controller();
                trace_event_unique_category_group_enabled_2 =
                    Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>()).get_category_group_enabled)(
                        object.raw(),
                        c"disabled-by-default-devtools.v8-source-rundown".as_ptr(),
                    ));
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC690.p().raw(),
                    trace_event_unique_category_group_enabled_2.raw() as usize as isize,
                );
            }
            if (relaxed_load_i8(trace_event_unique_category_group_enabled_2.raw() as *const i8) as i32
                & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                    | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                != 0
            {
                source_rundown_trace_enabled = true;
            } else {
                source_rundown_trace_enabled = false;
            }
            let mut trace_event_unique_category_group_enabled_3 =
                Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC693.p().raw()) as usize as *mut u8);
            if trace_event_unique_category_group_enabled_3.is_null() {
                let object = TraceEventHelper::get_tracing_controller();
                trace_event_unique_category_group_enabled_3 =
                    Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>()).get_category_group_enabled)(
                        object.raw(),
                        c"disabled-by-default-devtools.v8-source-rundown-sources".as_ptr(),
                    ));
                release_store_isize(
                    TRACE_EVENT_UNIQUE_ATOMIC693.p().raw(),
                    trace_event_unique_category_group_enabled_3.raw() as usize as isize,
                );
            }
            if (relaxed_load_i8(trace_event_unique_category_group_enabled_3.raw() as *const i8) as i32
                & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                    | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
                != 0
            {
                source_rundown_sources_trace_enabled = true;
            } else {
                source_rundown_sources_trace_enabled = false;
            }
            if source_rundown_trace_enabled || source_rundown_sources_trace_enabled {
                let script_objects = self.isolate.factory().script_list();
                let script_objects_len = *Ptr::to(&mut script_objects.length()).value_move();
                for i in 0..script_objects_len {
                    let mut script_object = TaggedHeapObject::new();
                    if TaggedArrayBase::<WeakArrayList, MaybeObject, HeapObject>::get(&script_objects, i)
                        .get_heap_object_if_weak_weak(script_object.p())
                    {
                        let script = cast::<Script, HeapObject, _, Tagged<Script>>(script_object);
                        if source_rundown_trace_enabled {
                            script.trace_script_rundown();
                        }
                        if source_rundown_sources_trace_enabled {
                            script.trace_script_rundown_sources();
                        }
                    }
                }
            }
        }
        result
    }
}

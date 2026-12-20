// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/tracing-cpu-profiler.cc, src/profiler/tracing-cpu-profiler.h

use crate::include::v8_isolate;
use crate::include::v8_context::Context;
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_platform::{Platform, PlatformVtable, Task, TaskRunner, TraceStateObserver, TracingControllerVtable};
use crate::include::v8_profiler::{
    CpuProfileSource, CpuProfilingLoggingMode, CpuProfilingMode, CpuProfilingNamingMode, CpuProfilingOptions,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{
    UniquePtrCpuProfiler, UniquePtrDiscardedSamplesDelegate, UniquePtrRunInterruptsTask, UniquePtrTask, make_unique,
};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_127_VALUE, source_location};
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::TimeDelta;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::{InterruptLevel, StackGuard};
use crate::src::init::v8::V8;
use crate::src::profiler::cpu_profiler::CpuProfiler;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS,
    TraceEventHelper,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingCpuProfilerImpl {
    pub base: TraceStateObserver,
    pub isolate: *mut Isolate,
    pub profiler: UniquePtrCpuProfiler,
    pub profiling_enabled: bool,
    pub mutex: Mutex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingCpuProfilerImplVtable {
    pub destroy: unsafe fn(*mut TracingCpuProfilerImpl),
    pub delete: unsafe fn(*mut TracingCpuProfilerImpl),
    pub on_trace_enabled: unsafe fn(*mut TracingCpuProfilerImpl),
    pub on_trace_disabled: unsafe fn(*mut TracingCpuProfilerImpl),
}

pub static TRACING_CPU_PROFILER_IMPL_VTABLE: rt::Const<(rt::VTable<TracingCpuProfilerImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracingCpuProfilerImplVtable {
            destroy: TracingCpuProfilerImpl::destroy,
            delete: |p0| unsafe {
                TracingCpuProfilerImpl::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            on_trace_enabled: TracingCpuProfilerImpl::on_trace_enabled,
            on_trace_disabled: TracingCpuProfilerImpl::on_trace_disabled,
        },
    },));

impl TracingCpuProfilerImpl {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        *(this as *mut TraceStateObserver) = TraceStateObserver::new();
        (*this).base.vptr = &raw const TRACING_CPU_PROFILER_IMPL_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate = isolate;
        (*this).profiler = UniquePtrCpuProfiler::new();
        (*this).profiling_enabled = false;
        Mutex::construct(&raw mut (*this).mutex);
        let object = V8::get_current_platform();
        let object_2 = ((**(object as *const *const PlatformVtable)).get_tracing_controller)(object);
        ((**(object_2 as *const *const TracingControllerVtable)).add_trace_state_observer)(
            object_2,
            this as *mut TraceStateObserver,
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        Self::stop_profiling(this);
        let object = V8::get_current_platform();
        let object_2 = ((**(object as *const *const PlatformVtable)).get_tracing_controller)(object);
        ((**(object_2 as *const *const TracingControllerVtable)).remove_trace_state_observer)(
            object_2,
            this as *mut TraceStateObserver,
        );
        Mutex::destroy(&raw mut (*this).mutex);
        UniquePtrCpuProfiler::destroy_2::<()>(&raw mut (*this).profiler);
        TraceStateObserver::destroy(this as *mut TraceStateObserver);
    }

    /// v8::TracingController::TraceStateObserver
    pub unsafe fn on_trace_enabled(this: *mut Self) {
        let mut enabled = false;
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC44.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"disabled-by-default-v8.cpu_profiler".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC44.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            enabled = true;
        } else {
            enabled = false;
        }
        if !enabled {
            return;
        }
        (*this).profiling_enabled = true;
        Isolate::request_interrupt(
            (*this).isolate,
            OnTraceEnabledClosure::to_fn(&OnTraceEnabledClosure { _empty: 0 }),
            this as *mut rt::c_void,
        );
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC44: rt::Global<isize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnTraceEnabledClosure {
    pub _empty: u8,
}

impl OnTraceEnabledClosure {
    #[inline]
    pub unsafe fn __invoke(p1: *mut v8_isolate::Isolate, data: *mut rt::c_void) {
        Self::call(std::ptr::null::<Self>(), p1, data);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut v8_isolate::Isolate, data: *mut rt::c_void) {
        TracingCpuProfilerImpl::start_profiling(data as *mut TracingCpuProfilerImpl);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunInterruptsTask {
    pub base: Task,
    pub isolate: *mut Isolate,
}

impl RunInterruptsTask {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Task::destroy(this as *mut Task); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { base: Task::new(), isolate };
        this.base.vptr = &raw const RUN_INTERRUPTS_TASK_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        StackGuard::handle_interrupts(Isolate::stack_guard((*this).isolate), InterruptLevel::AnyEffect);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunInterruptsTaskVtable {
    pub destroy: unsafe fn(*mut RunInterruptsTask),
    pub delete: unsafe fn(*mut RunInterruptsTask),
    pub run: unsafe fn(*mut RunInterruptsTask),
}

pub static RUN_INTERRUPTS_TASK_VTABLE: rt::Const<(rt::VTable<RunInterruptsTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunInterruptsTaskVtable {
            destroy: RunInterruptsTask::destroy,
            delete: |p0| unsafe {
                RunInterruptsTask::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            run: RunInterruptsTask::run,
        },
    },));

impl TracingCpuProfilerImpl {
    pub unsafe fn on_trace_disabled(this: *mut Self) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        if !(*this).profiling_enabled {
            return;
        }
        (*this).profiling_enabled = false;
        Isolate::request_interrupt(
            (*this).isolate,
            OnTraceDisabledClosure::to_fn(&OnTraceDisabledClosure { _empty: 0 }),
            this as *mut rt::c_void,
        );
        // It could be a long time until the Isolate next runs any JS which could be
        // interrupted, and we'd rather not leave the sampler thread running during
        // that time, so also post a task to run any interrupts.
        TaskRunner::post_task(
            rt::scoped(Platform::get_foreground_task_runner(
                V8::get_current_platform(),
                (*this).isolate as *mut v8_isolate::Isolate,
            ))
            .0
            .arrow(),
            UniquePtrTask::from_unique_ptr::<UniquePtrRunInterruptsTask, RunInterruptsTask>(
                &mut rt::scoped(make_unique::<RunInterruptsTask>(RunInterruptsTask::new((*this).isolate))).0,
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_127_VALUE.p() }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnTraceDisabledClosure {
    pub _empty: u8,
}

impl OnTraceDisabledClosure {
    #[inline]
    pub unsafe fn __invoke(p1: *mut v8_isolate::Isolate, data: *mut rt::c_void) {
        Self::call(std::ptr::null::<Self>(), p1, data);
    }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut v8_isolate::Isolate, *mut rt::c_void)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut v8_isolate::Isolate, data: *mut rt::c_void) {
        TracingCpuProfilerImpl::stop_profiling(data as *mut TracingCpuProfilerImpl);
    }
}

impl TracingCpuProfilerImpl {
    pub unsafe fn start_profiling(this: *mut Self) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        if !(*this).profiling_enabled || (*this).profiler.to_bool() {
            return;
        }
        let sampling_interval_us: i32 = 100;
        let p = rt::operator_new(size_of::<CpuProfiler>()) as *mut CpuProfiler;
        CpuProfiler::construct(
            p,
            (*this).isolate,
            CpuProfilingNamingMode::DebugNaming,
            CpuProfilingLoggingMode::LazyLogging,
        );
        UniquePtrCpuProfiler::reset::<()>(&raw mut (*this).profiler, p);
        CpuProfiler::set_sampling_interval(
            (*this).profiler.arrow(),
            TimeDelta::from_microseconds(sampling_interval_us as isize),
        );
        rt::object!(
            options = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                /* sampling_interval_us */ 0,
                MaybeLocal::<Context>::new(),
                CpuProfileSource::Internal
            )
        );
        {
            rt::temp!(t, CpuProfilingOptions);
            CpuProfiler::start_profiling_str(
                (*this).profiler.arrow(),
                rt::EMPTY.as_ptr(),
                {
                    CpuProfilingOptions::construct_move(t.p(), options);
                    t.live()
                },
                UniquePtrDiscardedSamplesDelegate::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }

    pub unsafe fn stop_profiling(this: *mut Self) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex));
        if !(*this).profiler.to_bool() {
            return;
        }
        CpuProfiler::stop_profiling((*this).profiler.arrow(), rt::EMPTY.as_ptr());
        UniquePtrCpuProfiler::reset::<()>(&raw mut (*this).profiler, std::ptr::null_mut::<CpuProfiler>());
    }
}

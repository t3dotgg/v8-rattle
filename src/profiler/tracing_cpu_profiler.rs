// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/tracing-cpu-profiler.cc, src/profiler/tracing-cpu-profiler.h

use crate::include::v8_isolate;
use crate::include::v8_context::Context;
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_platform::{Platform, Task, TaskRunner, TraceStateObserver};
use crate::include::v8_profiler::{
    CpuProfileSource, CpuProfilingLoggingMode, CpuProfilingMode, CpuProfilingNamingMode, CpuProfilingOptions,
    DiscardedSamplesDelegate,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{default_delete, make_unique, unique_ptr};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_127_VALUE, source_location};
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::TimeDelta;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::{InterruptLevel, StackGuard};
use crate::src::init::v8::V8;
use crate::src::profiler::cpu_profiler::CpuProfiler;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS,
    TraceEventHelper,
};
#[cfg(not(feature = "libv8.so"))]
use crate::include::v8_platform::TracingController;
#[cfg(not(feature = "libv8.so"))]
use crate::lib::memory::Delete;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingCpuProfilerImpl {
    pub base: TraceStateObserver,
    pub isolate: *mut Isolate,
    pub profiler: unique_ptr<CpuProfiler, default_delete<CpuProfiler>>,
    pub profiling_enabled: bool,
    pub mutex: Mutex,
}

#[cfg(not(feature = "libv8.so"))]
impl TracingCpuProfilerImpl {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const TracingCpuProfilerImplVtable)).delete)(this) }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingCpuProfilerImplVtable {
    pub destroy: unsafe fn(*mut TracingCpuProfilerImpl),
    pub delete: unsafe fn(*mut TracingCpuProfilerImpl),
    pub on_trace_enabled: unsafe fn(*mut TracingCpuProfilerImpl),
    pub on_trace_disabled: unsafe fn(*mut TracingCpuProfilerImpl),
}

#[cfg(not(feature = "libv8.so"))]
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

#[cfg(not(feature = "libv8.so"))]
rt::forward!(TracingCpuProfilerImpl as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

#[cfg(not(feature = "libv8.so"))]
impl TracingCpuProfilerImpl {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        *(this as *mut TraceStateObserver) = TraceStateObserver::new();
        (*this).base.vptr = rt::table!(TRACING_CPU_PROFILER_IMPL_VTABLE);
        (*this).isolate = isolate;
        (*this).profiler = unique_ptr::<CpuProfiler, default_delete<CpuProfiler>>::new();
        (*this).profiling_enabled = false;
        Mutex::construct(&raw mut (*this).mutex);
        TracingController::dyn_add_trace_state_observer(
            Platform::get_tracing_controller(V8::get_current_platform()),
            this as *mut TraceStateObserver,
        );
    }

    pub unsafe fn destroy(this: *mut Self) {
        Self::stop_profiling(this);
        TracingController::dyn_remove_trace_state_observer(
            Platform::get_tracing_controller(V8::get_current_platform()),
            this as *mut TraceStateObserver,
        );
        Mutex::destroy(&raw mut (*this).mutex);
        unique_ptr::<CpuProfiler, default_delete<CpuProfiler>>::destroy_2::<()>(&raw mut (*this).profiler);
        TraceStateObserver::destroy(this as *mut TraceStateObserver);
    }

    /// v8::TracingController::TraceStateObserver
    pub unsafe fn on_trace_enabled(this: *mut Self) {
        let mut enabled = false;
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC44.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TracingController::dyn_get_category_group_enabled(
                TraceEventHelper::get_tracing_controller(),
                c"disabled-by-default-v8.cpu_profiler".as_ptr(),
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
            Some(|_: *mut v8_isolate::Isolate, data: *mut rt::c_void| {
                Self::start_profiling(data as *mut Self);
            }),
            this as *mut rt::c_void,
        );
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC44: rt::Global<isize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunInterruptsTask {
    pub base: Task,
    pub isolate: *mut Isolate,
}

impl RunInterruptsTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const RunInterruptsTaskVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Task::destroy(this as *mut Task); }
}

#[cfg(not(feature = "libv8.so"))]
rt::forward!(RunInterruptsTask as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

impl RunInterruptsTask {
    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { base: Task::new(), isolate };
        this.base.vptr = rt::table!(RUN_INTERRUPTS_TASK_VTABLE);
        this
    }

    #[inline]
    pub unsafe fn run(this: *mut Self) {
        StackGuard::handle_interrupts(Isolate::stack_guard((*this).isolate), InterruptLevel::AnyEffect);
    }
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunInterruptsTaskVtable {
    pub destroy: unsafe fn(*mut RunInterruptsTask),
    pub delete: unsafe fn(*mut RunInterruptsTask),
    pub run: unsafe fn(*mut RunInterruptsTask),
}

#[cfg(not(feature = "libv8.so"))]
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
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn on_trace_disabled(this: *mut Self) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if !(*this).profiling_enabled {
            return;
        }
        (*this).profiling_enabled = false;
        Isolate::request_interrupt(
            (*this).isolate,
            Some(|_: *mut v8_isolate::Isolate, data: *mut rt::c_void| {
                Self::stop_profiling(data as *mut Self);
            }),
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
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr::<
                unique_ptr<RunInterruptsTask, default_delete<RunInterruptsTask>>,
                RunInterruptsTask,
            >(
                &mut rt::scoped(make_unique::<
                    RunInterruptsTask,
                    unique_ptr<RunInterruptsTask, default_delete<RunInterruptsTask>>,
                >(RunInterruptsTask::new((*this).isolate)))
                .0,
            ),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_127_VALUE.p() }),
        );
    }

    pub unsafe fn start_profiling(this: *mut Self) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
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
        unique_ptr::<CpuProfiler, default_delete<CpuProfiler>>::reset::<()>(&raw mut (*this).profiler, p);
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
                unique_ptr::<DiscardedSamplesDelegate, default_delete<DiscardedSamplesDelegate>>::from_mutrtcvoid(
                    std::ptr::null_mut::<rt::c_void>(),
                ),
            );
        }
    }

    pub unsafe fn stop_profiling(this: *mut Self) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
        if !(*this).profiler.to_bool() {
            return;
        }
        CpuProfiler::stop_profiling((*this).profiler.arrow(), rt::EMPTY.as_ptr());
        unique_ptr::<CpuProfiler, default_delete<CpuProfiler>>::reset::<()>(
            &raw mut (*this).profiler,
            std::ptr::null_mut::<CpuProfiler>(),
        );
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/profiler/tracing_cpu_profiler.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;

// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/tracing-cpu-profiler.cc, src/profiler/tracing-cpu-profiler.h
// What libv8.so has in another form than src/profiler/tracing_cpu_profiler.rs, or alone.

use super::*;
use crate::include::v8_platform::{PlatformVtable, TracingControllerVtable};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingCpuProfilerImplVtable {
    pub destroy: unsafe extern "C" fn(*mut TracingCpuProfilerImpl),
    pub delete: unsafe extern "C" fn(*mut TracingCpuProfilerImpl),
    pub on_trace_enabled: unsafe extern "C" fn(*mut TracingCpuProfilerImpl),
    pub on_trace_disabled: unsafe extern "C" fn(*mut TracingCpuProfilerImpl),
}

unsafe extern "C" fn tracing_cpu_profiler_impl_vtable_destroy(p0: *mut TracingCpuProfilerImpl) {
    TracingCpuProfilerImpl::destroy(p0)
}

unsafe extern "C" fn tracing_cpu_profiler_impl_vtable_delete(p0: *mut TracingCpuProfilerImpl) {
    TracingCpuProfilerImpl::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn tracing_cpu_profiler_impl_vtable_on_trace_enabled(p0: *mut TracingCpuProfilerImpl) {
    TracingCpuProfilerImpl::on_trace_enabled(p0)
}

unsafe extern "C" fn tracing_cpu_profiler_impl_vtable_on_trace_disabled(p0: *mut TracingCpuProfilerImpl) {
    TracingCpuProfilerImpl::on_trace_disabled(p0)
}

pub static TRACING_CPU_PROFILER_IMPL_VTABLE: rt::Const<(rt::VTable<TracingCpuProfilerImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracingCpuProfilerImplVtable {
            destroy: tracing_cpu_profiler_impl_vtable_destroy,
            delete: tracing_cpu_profiler_impl_vtable_delete,
            on_trace_enabled: tracing_cpu_profiler_impl_vtable_on_trace_enabled,
            on_trace_disabled: tracing_cpu_profiler_impl_vtable_on_trace_disabled,
        },
    },));

impl TracingCpuProfilerImpl {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        *(this as *mut TraceStateObserver) = TraceStateObserver::new();
        (*this).base.vptr = rt::table!(TRACING_CPU_PROFILER_IMPL_VTABLE);
        (*this).isolate = isolate;
        (*this).profiler = unique_ptr::<CpuProfiler, default_delete<CpuProfiler>>::new();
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
        unique_ptr::<CpuProfiler, default_delete<CpuProfiler>>::destroy_2::<()>(&raw mut (*this).profiler);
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

    pub unsafe extern "C" fn __invoke_c(p0: *mut v8_isolate::Isolate, p1: *mut rt::c_void) { Self::__invoke(p0, p1) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)> {
        Some(Self::__invoke_c)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut v8_isolate::Isolate, data: *mut rt::c_void) {
        TracingCpuProfilerImpl::start_profiling(data as *mut TracingCpuProfilerImpl);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunInterruptsTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut RunInterruptsTask),
    pub delete: unsafe extern "C" fn(*mut RunInterruptsTask),
    pub run: unsafe extern "C" fn(*mut RunInterruptsTask),
}

unsafe extern "C" fn run_interrupts_task_vtable_destroy(p0: *mut RunInterruptsTask) { RunInterruptsTask::destroy(p0) }

unsafe extern "C" fn run_interrupts_task_vtable_delete(p0: *mut RunInterruptsTask) {
    RunInterruptsTask::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn run_interrupts_task_vtable_run(p0: *mut RunInterruptsTask) { RunInterruptsTask::run(p0) }

pub static RUN_INTERRUPTS_TASK_VTABLE: rt::Const<(rt::VTable<RunInterruptsTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunInterruptsTaskVtable {
            destroy: run_interrupts_task_vtable_destroy,
            delete: run_interrupts_task_vtable_delete,
            run: run_interrupts_task_vtable_run,
        },
    },));

impl TracingCpuProfilerImpl {
    pub unsafe fn on_trace_disabled(this: *mut Self) {
        let _lock = rt::scoped(MutexGuard::new(&raw mut (*this).mutex));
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

    pub unsafe extern "C" fn __invoke_c(p0: *mut v8_isolate::Isolate, p1: *mut rt::c_void) { Self::__invoke(p0, p1) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)> {
        Some(Self::__invoke_c)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut v8_isolate::Isolate, data: *mut rt::c_void) {
        TracingCpuProfilerImpl::stop_profiling(data as *mut TracingCpuProfilerImpl);
    }
}

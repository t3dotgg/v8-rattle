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

unsafe extern "C" fn tracing_cpu_profiler_impl_vtable_destroy(p0: *mut TracingCpuProfilerImpl) { (*p0).destroy() }

unsafe extern "C" fn tracing_cpu_profiler_impl_vtable_delete(p0: *mut TracingCpuProfilerImpl) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn tracing_cpu_profiler_impl_vtable_on_trace_enabled(p0: *mut TracingCpuProfilerImpl) {
    (*p0).on_trace_enabled()
}

unsafe extern "C" fn tracing_cpu_profiler_impl_vtable_on_trace_disabled(p0: *mut TracingCpuProfilerImpl) {
    (*p0).on_trace_disabled()
}

pub static TRACING_CPU_PROFILER_IMPL_VTABLE: rt::Const<(rt::VTable<TracingCpuProfilerImplVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TracingCpuProfilerImplVtable {
            destroy: tracing_cpu_profiler_impl_vtable_destroy,
            delete: tracing_cpu_profiler_impl_vtable_delete,
            on_trace_enabled: tracing_cpu_profiler_impl_vtable_on_trace_enabled,
            on_trace_disabled: tracing_cpu_profiler_impl_vtable_on_trace_disabled,
        },
    },));

impl TracingCpuProfilerImpl {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        *self.p().cast::<TraceStateObserver>().m() = TraceStateObserver::new();
        self.m().vptr = Ptr::new(rt::table!(TRACING_CPU_PROFILER_IMPL_VTABLE));
        self.m().isolate = isolate;
        self.m().profiler = unique_ptr::<CpuProfiler, default_delete<CpuProfiler>>::new();
        self.m().profiling_enabled = false;
        self.mutex.construct();
        let object = V8::get_current_platform();
        let object_2 = Ptr::new(((*object.cast::<Ptr<PlatformVtable>>()).get_tracing_controller)(object.raw()));
        ((*object_2.cast::<Ptr<TracingControllerVtable>>()).add_trace_state_observer)(
            object_2.raw(),
            self.p().raw() as *mut TraceStateObserver,
        );
    }

    pub unsafe fn destroy(&self) {
        self.stop_profiling();
        let object = V8::get_current_platform();
        let object_2 = Ptr::new(((*object.cast::<Ptr<PlatformVtable>>()).get_tracing_controller)(object.raw()));
        ((*object_2.cast::<Ptr<TracingControllerVtable>>()).remove_trace_state_observer)(
            object_2.raw(),
            self.p().raw() as *mut TraceStateObserver,
        );
        self.mutex.destroy();
        self.profiler.destroy::<(), (), (), ()>();
        TraceStateObserver::destroy(self);
    }

    /// v8::TracingController::TraceStateObserver
    pub unsafe fn on_trace_enabled(&self) {
        let mut enabled = false;
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC44.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
                .get_category_group_enabled)(
                object.raw(),
                c"disabled-by-default-v8.cpu_profiler".as_ptr(),
            ));
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC44.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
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
        self.m().profiling_enabled = true;
        self.isolate.request_interrupt(OnTraceEnabledClosure { _empty: 0 }.to_fn(), self.p().cast());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OnTraceEnabledClosure {
    pub _empty: u8,
}

impl OnTraceEnabledClosure {
    #[inline]
    pub unsafe fn __invoke(p1: Ptr<v8_isolate::Isolate>, data: Ptr<rt::c_void>) { rt::zeroed!(Self).call(p1, data); }

    pub unsafe extern "C" fn __invoke_c(p0: *mut v8_isolate::Isolate, p1: *mut rt::c_void) {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)> {
        Some(Self::__invoke_c)
    }

    #[inline]
    pub unsafe fn call(&self, p1: Ptr<v8_isolate::Isolate>, data: Ptr<rt::c_void>) {
        data.cast::<TracingCpuProfilerImpl>().start_profiling();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunInterruptsTaskVtable {
    pub destroy: unsafe extern "C" fn(*mut RunInterruptsTask),
    pub delete: unsafe extern "C" fn(*mut RunInterruptsTask),
    pub run: unsafe extern "C" fn(*mut RunInterruptsTask),
}

unsafe extern "C" fn run_interrupts_task_vtable_destroy(p0: *mut RunInterruptsTask) { (*p0).destroy() }

unsafe extern "C" fn run_interrupts_task_vtable_delete(p0: *mut RunInterruptsTask) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn run_interrupts_task_vtable_run(p0: *mut RunInterruptsTask) { (*p0).run() }

pub static RUN_INTERRUPTS_TASK_VTABLE: rt::Const<(rt::VTable<RunInterruptsTaskVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: RunInterruptsTaskVtable {
            destroy: run_interrupts_task_vtable_destroy,
            delete: run_interrupts_task_vtable_delete,
            run: run_interrupts_task_vtable_run,
        },
    },));

impl TracingCpuProfilerImpl {
    pub unsafe fn on_trace_disabled(&self) {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        if !self.profiling_enabled {
            return;
        }
        self.m().profiling_enabled = false;
        self.isolate.request_interrupt(OnTraceDisabledClosure { _empty: 0 }.to_fn(), self.p().cast());
        // It could be a long time until the Isolate next runs any JS which could be
        // interrupted, and we'd rather not leave the sampler thread running during
        // that time, so also post a task to run any interrupts.
        rt::scoped(V8::get_current_platform().get_foreground_task_runner(self.isolate.cast())).0.post_task(
            unique_ptr::<Task, default_delete<Task>>::from_unique_ptr(Ptr::to(
                &mut rt::scoped(make_unique::<_, unique_ptr<RunInterruptsTask, default_delete<RunInterruptsTask>>>(
                    RunInterruptsTask::new(self.isolate),
                ))
                .0,
            )),
            SourceLocation::current(source_location { __ptr: SOURCE_LOCATION_IMPL_409_VALUE.p() }),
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
    pub unsafe fn __invoke(p1: Ptr<v8_isolate::Isolate>, data: Ptr<rt::c_void>) { rt::zeroed!(Self).call(p1, data); }

    pub unsafe extern "C" fn __invoke_c(p0: *mut v8_isolate::Isolate, p1: *mut rt::c_void) {
        Self::__invoke(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe extern "C" fn(*mut v8_isolate::Isolate, *mut rt::c_void)> {
        Some(Self::__invoke_c)
    }

    #[inline]
    pub unsafe fn call(&self, p1: Ptr<v8_isolate::Isolate>, data: Ptr<rt::c_void>) {
        data.cast::<TracingCpuProfilerImpl>().stop_profiling();
    }
}

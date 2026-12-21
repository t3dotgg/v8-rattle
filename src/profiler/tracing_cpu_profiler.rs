// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/tracing-cpu-profiler.cc, src/profiler/tracing-cpu-profiler.h

use std::ptr;
use crate::include::v8_isolate;
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_platform::{Task, TraceStateObserver};
use crate::include::v8_profiler::{
    CpuProfileSource, CpuProfilingLoggingMode, CpuProfilingMode, CpuProfilingNamingMode, CpuProfilingOptions,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::memory::{default_delete, make_unique, unique_ptr};
use crate::lib::source_location::{SOURCE_LOCATION_IMPL_409_VALUE, source_location};
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::platform::time::TimeDelta;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::InterruptLevel;
use crate::src::init::v8::V8;
use crate::src::profiler::cpu_profiler::CpuProfiler;
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS,
    TraceEventHelper,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingCpuProfilerImpl {
    pub base: TraceStateObserver,
    pub isolate: Ptr<Isolate>,
    pub profiler: unique_ptr<CpuProfiler, default_delete<CpuProfiler>>,
    pub profiling_enabled: bool,
    pub mutex: Mutex,
}

rt::derives!(TracingCpuProfilerImpl, base: TraceStateObserver);

#[cfg(not(feature = "libv8.so"))]
impl TracingCpuProfilerImpl {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TracingCpuProfilerImplVtable>>()).delete)(self.p().raw()) }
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
        type_info: ptr::null(),
        slots: TracingCpuProfilerImplVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            on_trace_enabled: |p0| unsafe { (*p0).on_trace_enabled() },
            on_trace_disabled: |p0| unsafe { (*p0).on_trace_disabled() },
        },
    },));

#[cfg(not(feature = "libv8.so"))]
impl TracingCpuProfilerImpl {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        *self.p().cast::<TraceStateObserver>().m() = TraceStateObserver::new();
        self.m().vptr = Ptr::new(rt::table!(TRACING_CPU_PROFILER_IMPL_VTABLE));
        self.m().isolate = isolate;
        self.m().profiler = unique_ptr::<CpuProfiler, default_delete<CpuProfiler>>::new();
        self.m().profiling_enabled = false;
        self.mutex.construct();
        V8::get_current_platform().get_tracing_controller().dyn_add_trace_state_observer(self.p().cast());
    }

    pub unsafe fn destroy(&self) {
        self.stop_profiling();
        V8::get_current_platform().get_tracing_controller().dyn_remove_trace_state_observer(self.p().cast());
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
            trace_event_unique_category_group_enabled = TraceEventHelper::get_tracing_controller()
                .dyn_get_category_group_enabled(c"disabled-by-default-v8.cpu_profiler".p());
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
        self.isolate.request_interrupt(
            Some(|_: *mut v8_isolate::Isolate, data: *mut rt::c_void| {
                let data = Ptr::new(data);
                data.cast::<Self>().start_profiling();
            }),
            self.p().cast(),
        );
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC44: rt::Global<isize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunInterruptsTask {
    pub base: Task,
    pub isolate: Ptr<Isolate>,
}

rt::derives!(RunInterruptsTask, base: Task);

impl RunInterruptsTask {
    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<RunInterruptsTaskVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { Task::destroy(self); }

    #[inline]
    pub unsafe fn new(isolate: Ptr<Isolate>) -> Self {
        let mut this = Self { base: Task::new(), isolate };
        this.vptr = Ptr::new(rt::table!(RUN_INTERRUPTS_TASK_VTABLE));
        this
    }

    #[inline]
    pub unsafe fn run(&self) { self.isolate.stack_guard().handle_interrupts(InterruptLevel::AnyEffect); }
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
        type_info: ptr::null(),
        slots: RunInterruptsTaskVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            run: |p0| unsafe { (*p0).run() },
        },
    },));

impl TracingCpuProfilerImpl {
    #[cfg(not(feature = "libv8.so"))]
    pub unsafe fn on_trace_disabled(&self) {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        if !self.profiling_enabled {
            return;
        }
        self.m().profiling_enabled = false;
        self.isolate.request_interrupt(
            Some(|_: *mut v8_isolate::Isolate, data: *mut rt::c_void| {
                let data = Ptr::new(data);
                data.cast::<Self>().stop_profiling();
            }),
            self.p().cast(),
        );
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

    pub unsafe fn start_profiling(&self) {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        if !self.profiling_enabled || self.profiler.to_bool() {
            return;
        }
        let sampling_interval_us: i32 = 100;
        self.profiler.reset::<(), (), (), ()>({
            let p = rt::operator_new(size_of::<CpuProfiler>()).cast::<CpuProfiler>();
            p.construct(self.isolate, CpuProfilingNamingMode::DebugNaming, CpuProfilingLoggingMode::LazyLogging);
            p
        });
        self.profiler.set_sampling_interval(TimeDelta::from_microseconds(sampling_interval_us as isize));
        rt::object!(
            options = CpuProfilingOptions::construct(
                CpuProfilingMode::LeafNodeLineNumbers,
                CpuProfilingOptions::NO_SAMPLE_LIMIT,
                /* sampling_interval_us */ 0,
                MaybeLocal::new(),
                CpuProfileSource::Internal
            )
        );
        rt::temp!(t, CpuProfilingOptions);
        self.profiler.start_profiling_str(
            Ptr::new(rt::EMPTY.as_ptr()),
            {
                t.p().construct_move(options);
                t.live()
            },
            unique_ptr::from_ptrrtcvoid(Ptr::null()),
        );
    }

    pub unsafe fn stop_profiling(&self) {
        let _lock = rt::scoped(MutexGuard::new(self.mutex.p()));
        if !self.profiler.to_bool() {
            return;
        }
        self.profiler.stop_profiling(Ptr::new(rt::EMPTY.as_ptr()));
        self.profiler.reset::<(), (), (), ()>(Ptr::null());
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/profiler/tracing_cpu_profiler.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;

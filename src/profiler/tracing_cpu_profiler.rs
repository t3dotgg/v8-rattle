// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/profiler/tracing-cpu-profiler.cc, src/profiler/tracing-cpu-profiler.h

use crate::include::v8_context::Context;
use crate::include::v8_local_handle::MaybeLocal;
use crate::include::v8_platform::{
    Platform, Platform_vtable, Task, TaskRunner, TracingController_TraceStateObserver, TracingController_vtable,
};
use crate::include::v8_profiler::{
    CpuProfilingOptions, cpu_profile_source, kDebugNaming, kLazyLogging, kLeafNodeLineNumbers,
};
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__memory::unique_ptr::{
    __Cr_unique_ptr_Task_abff1, make_unique_T_712, unique_ptr_CpuProfiler, unique_ptr_DiscardedSamplesDelegate,
};
use crate::lib::source_location::{__Cr_source_location___impl_value_f7aab, source_location};
use crate::src::base::atomicops::{Acquire_Load_isize, Relaxed_Load_i8, Release_Store_isize};
use crate::src::base::platform::mutex::{LockGuard, Mutex};
use crate::src::base::platform::time::TimeDelta;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::{StackGuard, stack_guard_interrupt_level};
use crate::src::init::v8::V8;
use crate::src::profiler::cpu_profiler::CpuProfiler;
use crate::src::tracing::trace_event::{
    TraceEventHelper, kEnabledForEventCallback_CategoryGroupEnabledFlags,
    kEnabledForRecording_CategoryGroupEnabledFlags,
};

impl TracingCpuProfilerImpl {
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        *(this as *mut TracingController_TraceStateObserver) = TracingController_TraceStateObserver::new();
        (*this).base.vptr = &raw const TracingCpuProfilerImpl_VTABLE.0.0.slots as *const rt::Table;
        (*this).isolate_ = isolate;
        (*this).profiler_ = unique_ptr_CpuProfiler::new_157();
        (*this).profiling_enabled_ = false;
        Mutex::ctor(&raw mut (*this).mutex_);
        let this_1 = V8::GetCurrentPlatform();
        let this_2 = ((**(this_1 as *const *const Platform_vtable)).GetTracingController)(this_1);
        ((**(this_2 as *const *const TracingController_vtable)).AddTraceStateObserver)(
            this_2,
            this as *mut TracingController_TraceStateObserver,
        );
    }

    pub unsafe fn dtor(this: *mut Self) {
        Self::StopProfiling(this);
        let this_1 = V8::GetCurrentPlatform();
        let this_2 = ((**(this_1 as *const *const Platform_vtable)).GetTracingController)(this_1);
        ((**(this_2 as *const *const TracingController_vtable)).RemoveTraceStateObserver)(
            this_2,
            this as *mut TracingController_TraceStateObserver,
        );
        Mutex::dtor(&raw mut (*this).mutex_);
        unique_ptr_CpuProfiler::__Cr_dtor_cff89(&raw mut (*this).profiler_);
        TracingController_TraceStateObserver::dtor(this as *mut TracingController_TraceStateObserver);
    }

    /// v8::TracingController::TraceStateObserver
    pub unsafe fn OnTraceEnabled(this: *mut Self) {
        let mut trace_event_unique_category_group_enabled44 =
            Acquire_Load_isize(TracingCpuProfilerImpl_OnTraceEnabled_trace_event_unique_atomic44.p()) as usize
                as *const u8;
        if trace_event_unique_category_group_enabled44.is_null() {
            let this_1 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled44 = ((**(this_1 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_1, c"disabled-by-default-v8.cpu_profiler".as_ptr()
            );
            Release_Store_isize(
                TracingCpuProfilerImpl_OnTraceEnabled_trace_event_unique_atomic44.p(),
                trace_event_unique_category_group_enabled44 as usize as isize,
            );
        }
        let enabled: bool = if (Relaxed_Load_i8(trace_event_unique_category_group_enabled44 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            true
        } else {
            false
        };
        if !enabled {
            return;
        }
        (*this).profiling_enabled_ = true;
        Isolate::RequestInterrupt(
            (*this).isolate_,
            TracingCpuProfilerImpl_OnTraceEnabled_Lambda::to_fn(&TracingCpuProfilerImpl_OnTraceEnabled_Lambda {
                _empty: 0,
            }),
            this as *mut rt::c_void,
        );
    }
}

pub static TracingCpuProfilerImpl_OnTraceEnabled_trace_event_unique_atomic44: rt::Global<isize> = rt::Global::new(0);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingCpuProfilerImpl_OnTraceEnabled_Lambda {
    pub _empty: u8,
}

impl TracingCpuProfilerImpl_OnTraceEnabled_Lambda {
    #[inline]
    pub unsafe fn __invoke(p1: *mut crate::include::v8_isolate::Isolate, data: *mut rt::c_void) {
        Self::call(std::ptr::null::<Self>(), p1, data);
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, *mut rt::c_void)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut crate::include::v8_isolate::Isolate, data: *mut rt::c_void) {
        TracingCpuProfilerImpl::StartProfiling(data as *mut TracingCpuProfilerImpl);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunInterruptsTask {
    pub base: Task,
    pub isolate_: *mut Isolate,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RunInterruptsTask_vtable {
    pub destroy: unsafe fn(*mut RunInterruptsTask),
    pub delete: unsafe fn(*mut RunInterruptsTask),
    pub Run: unsafe fn(*mut RunInterruptsTask),
}

pub static RunInterruptsTask_VTABLE: rt::Const<(rt::VTable<RunInterruptsTask_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: RunInterruptsTask_vtable {
            destroy: RunInterruptsTask::dtor,
            delete: |p0| unsafe {
                RunInterruptsTask::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            Run: RunInterruptsTask::Run,
        },
    },));

impl RunInterruptsTask {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Task::dtor(this as *mut Task); }

    #[inline]
    pub unsafe fn new(isolate: *mut Isolate) -> Self {
        let mut this = Self { base: Task::new(), isolate_: isolate };
        this.base.vptr = &raw const RunInterruptsTask_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) {
        StackGuard::HandleInterrupts(Isolate::stack_guard((*this).isolate_), stack_guard_interrupt_level::kAnyEffect);
    }
}

impl TracingCpuProfilerImpl {
    pub unsafe fn OnTraceDisabled(this: *mut Self) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if !(*this).profiling_enabled_ {
            return;
        }
        (*this).profiling_enabled_ = false;
        Isolate::RequestInterrupt(
            (*this).isolate_,
            TracingCpuProfilerImpl_OnTraceDisabled_Lambda::to_fn(&TracingCpuProfilerImpl_OnTraceDisabled_Lambda {
                _empty: 0,
            }),
            this as *mut rt::c_void,
        );
        // It could be a long time until the Isolate next runs any JS which could be
        // interrupted, and we'd rather not leave the sampler thread running during
        // that time, so also post a task to run any interrupts.
        TaskRunner::PostTask(
            rt::scoped(Platform::GetForegroundTaskRunner(
                V8::GetCurrentPlatform(),
                (*this).isolate_ as *mut crate::include::v8_isolate::Isolate,
            ))
            .0
            .op_arrow(),
            __Cr_unique_ptr_Task_abff1::__Cr_new_T_192_5224d::<RunInterruptsTask>(
                &mut rt::scoped(make_unique_T_712::<RunInterruptsTask>(RunInterruptsTask::new((*this).isolate_))).0,
            ),
            SourceLocation::Current(source_location { __ptr_: __Cr_source_location___impl_value_f7aab.p() }),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingCpuProfilerImpl_OnTraceDisabled_Lambda {
    pub _empty: u8,
}

impl TracingCpuProfilerImpl_OnTraceDisabled_Lambda {
    #[inline]
    pub unsafe fn __invoke(p1: *mut crate::include::v8_isolate::Isolate, data: *mut rt::c_void) {
        Self::call(std::ptr::null::<Self>(), p1, data);
    }

    #[inline]
    pub unsafe fn to_fn(
        this: *const Self,
    ) -> Option<unsafe fn(*mut crate::include::v8_isolate::Isolate, *mut rt::c_void)> {
        Some(Self::__invoke)
    }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut crate::include::v8_isolate::Isolate, data: *mut rt::c_void) {
        TracingCpuProfilerImpl::StopProfiling(data as *mut TracingCpuProfilerImpl);
    }
}

impl TracingCpuProfilerImpl {
    pub unsafe fn StartProfiling(this: *mut Self) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if !(*this).profiling_enabled_ || (*this).profiler_.to_bool() {
            return;
        }
        let sampling_interval_us: i32 = 100;
        let p_1 = rt::operator_new(size_of::<CpuProfiler>()) as *mut CpuProfiler;
        CpuProfiler::ctor(p_1, (*this).isolate_, kDebugNaming, kLazyLogging);
        unique_ptr_CpuProfiler::reset_CpuProfiler_ptr(&raw mut (*this).profiler_, p_1);
        CpuProfiler::set_sampling_interval(
            (*this).profiler_.op_arrow(),
            TimeDelta::FromMicroseconds(sampling_interval_us as isize),
        );
        rt::local!(options, CpuProfilingOptions);
        CpuProfilingOptions::ctor_CpuProfilingMode(
            options,
            kLeafNodeLineNumbers,
            CpuProfilingOptions::kNoSampleLimit,
            /* sampling_interval_us */ 0,
            MaybeLocal::<Context>::new(),
            cpu_profile_source::kInternal,
        );
        let _options = rt::guard(options);
        {
            rt::temp!(t_2, CpuProfilingOptions);
            CpuProfiler::StartProfiling_i8_ptr(
                (*this).profiler_.op_arrow(),
                rt::EMPTY.as_ptr(),
                {
                    CpuProfilingOptions::ctor(t_2.p(), options);
                    t_2.live()
                },
                unique_ptr_DiscardedSamplesDelegate::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>()),
            );
        }
    }

    pub unsafe fn StopProfiling(this: *mut Self) {
        let _lock = rt::scoped(LockGuard::<Mutex>::new(&raw mut (*this).mutex_));
        if !(*this).profiler_.to_bool() {
            return;
        }
        CpuProfiler::StopProfiling_i8_ptr((*this).profiler_.op_arrow(), rt::EMPTY.as_ptr());
        unique_ptr_CpuProfiler::reset_CpuProfiler_ptr(&raw mut (*this).profiler_, std::ptr::null_mut::<CpuProfiler>());
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingCpuProfilerImpl {
    pub base: TracingController_TraceStateObserver,
    pub isolate_: *mut Isolate,
    pub profiler_: unique_ptr_CpuProfiler,
    pub profiling_enabled_: bool,
    pub mutex_: Mutex,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingCpuProfilerImpl_vtable {
    pub destroy: unsafe fn(*mut TracingCpuProfilerImpl),
    pub delete: unsafe fn(*mut TracingCpuProfilerImpl),
    pub OnTraceEnabled: unsafe fn(*mut TracingCpuProfilerImpl),
    pub OnTraceDisabled: unsafe fn(*mut TracingCpuProfilerImpl),
}

pub static TracingCpuProfilerImpl_VTABLE: rt::Const<(rt::VTable<TracingCpuProfilerImpl_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracingCpuProfilerImpl_vtable {
            destroy: TracingCpuProfilerImpl::dtor,
            delete: |p0| unsafe {
                TracingCpuProfilerImpl::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            OnTraceEnabled: TracingCpuProfilerImpl::OnTraceEnabled,
            OnTraceDisabled: TracingCpuProfilerImpl::OnTraceDisabled,
        },
    },));

// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tracing/tracing-category-observer.cc, src/tracing/tracing-category-observer.h

use crate::include::v8_platform::{Platform_vtable, TracingController_TraceStateObserver, TracingController_vtable};
use crate::lib::__atomic::atomic::__Cr___atomic_base_b8bb1;
use crate::lib::__atomic::memory_order::memory_order_relaxed;
use crate::src::base::atomicops::{Acquire_Load_isize, Relaxed_Load_i8, Release_Store_isize};
use crate::src::init::v8::V8;
use crate::src::logging::tracing_flags::{
    TracingFlags_gc, TracingFlags_gc_stats, TracingFlags_ic_stats, TracingFlags_runtime_stats, TracingFlags_zone_stats,
};
use crate::src::tracing::trace_event::{
    TraceEventHelper, kEnabledForEventCallback_CategoryGroupEnabledFlags,
    kEnabledForRecording_CategoryGroupEnabledFlags,
};

pub static TracingCategoryObserver_instance_: rt::Global<*mut TracingCategoryObserver> =
    rt::Global::new(std::ptr::null_mut::<TracingCategoryObserver>());

impl TracingCategoryObserver {
    pub unsafe fn SetUp() {
        *TracingCategoryObserver_instance_.p() =
            rt::new_at(rt::operator_new(size_of::<Self>()) as *mut Self, Self::new());
        let this_2 = V8::GetCurrentPlatform();
        let this_3 = ((**(this_2 as *const *const Platform_vtable)).GetTracingController)(this_2);
        ((**(this_3 as *const *const TracingController_vtable)).AddTraceStateObserver)(
            this_3,
            *TracingCategoryObserver_instance_.p() as *mut TracingController_TraceStateObserver,
        );
    }

    pub unsafe fn TearDown() {
        let this_1 = V8::GetCurrentPlatform();
        let this_2 = ((**(this_1 as *const *const Platform_vtable)).GetTracingController)(this_1);
        ((**(this_2 as *const *const TracingController_vtable)).RemoveTraceStateObserver)(
            this_2,
            *TracingCategoryObserver_instance_.p() as *mut TracingController_TraceStateObserver,
        );
        let p_3 = *TracingCategoryObserver_instance_.p();
        if !p_3.is_null() {
            ((**(p_3 as *const *const TracingCategoryObserver_vtable)).delete)(p_3);
        }
    }

    /// v8::TracingController::TraceStateObserver
    pub unsafe fn OnTraceEnabled(this: *mut Self) {
        let mut trace_event_unique_category_group_enabled48 =
            Acquire_Load_isize(TracingCategoryObserver_OnTraceEnabled_trace_event_unique_atomic48.p()) as usize
                as *const u8;
        if trace_event_unique_category_group_enabled48.is_null() {
            let this_1 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled48 = ((**(this_1 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_1, c"disabled-by-default-v8.runtime_stats".as_ptr()
            );
            Release_Store_isize(
                TracingCategoryObserver_OnTraceEnabled_trace_event_unique_atomic48.p(),
                trace_event_unique_category_group_enabled48 as usize as isize,
            );
        }
        let mut enabled: bool = if (Relaxed_Load_i8(trace_event_unique_category_group_enabled48 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            true
        } else {
            false
        };
        if enabled {
            __Cr___atomic_base_b8bb1::<u32>::fetch_or_u32(
                TracingFlags_runtime_stats.p() as *mut __Cr___atomic_base_b8bb1<u32>,
                Self::ENABLED_BY_TRACING,
                memory_order_relaxed,
            );
        }
        let mut trace_event_unique_category_group_enabled54 =
            Acquire_Load_isize(TracingCategoryObserver_OnTraceEnabled_trace_event_unique_atomic54.p()) as usize
                as *const u8;
        if trace_event_unique_category_group_enabled54.is_null() {
            let this_2 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled54 = ((**(this_2 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_2,
                c"disabled-by-default-v8.runtime_stats_sampling".as_ptr(),
            );
            Release_Store_isize(
                TracingCategoryObserver_OnTraceEnabled_trace_event_unique_atomic54.p(),
                trace_event_unique_category_group_enabled54 as usize as isize,
            );
        }
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled54 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            enabled = true;
        } else {
            enabled = false;
        }
        if enabled {
            __Cr___atomic_base_b8bb1::<u32>::fetch_or_u32(
                TracingFlags_runtime_stats.p() as *mut __Cr___atomic_base_b8bb1<u32>,
                Self::ENABLED_BY_SAMPLING,
                memory_order_relaxed,
            );
        }
        let mut trace_event_unique_category_group_enabled60 =
            Acquire_Load_isize(TracingCategoryObserver_OnTraceEnabled_trace_event_unique_atomic60.p()) as usize
                as *const u8;
        if trace_event_unique_category_group_enabled60.is_null() {
            let this_3 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled60 = ((**(this_3 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_3, c"disabled-by-default-v8.gc".as_ptr()
            );
            Release_Store_isize(
                TracingCategoryObserver_OnTraceEnabled_trace_event_unique_atomic60.p(),
                trace_event_unique_category_group_enabled60 as usize as isize,
            );
        }
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled60 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            enabled = true;
        } else {
            enabled = false;
        }
        if enabled {
            __Cr___atomic_base_b8bb1::<u32>::fetch_or_u32(
                TracingFlags_gc.p() as *mut __Cr___atomic_base_b8bb1<u32>,
                Self::ENABLED_BY_TRACING,
                memory_order_relaxed,
            );
        }
        let mut trace_event_unique_category_group_enabled65 =
            Acquire_Load_isize(TracingCategoryObserver_OnTraceEnabled_trace_event_unique_atomic65.p()) as usize
                as *const u8;
        if trace_event_unique_category_group_enabled65.is_null() {
            let this_4 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled65 = ((**(this_4 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_4, c"disabled-by-default-v8.gc_stats".as_ptr()
            );
            Release_Store_isize(
                TracingCategoryObserver_OnTraceEnabled_trace_event_unique_atomic65.p(),
                trace_event_unique_category_group_enabled65 as usize as isize,
            );
        }
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled65 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            enabled = true;
        } else {
            enabled = false;
        }
        if enabled {
            __Cr___atomic_base_b8bb1::<u32>::fetch_or_u32(
                TracingFlags_gc_stats.p() as *mut __Cr___atomic_base_b8bb1<u32>,
                Self::ENABLED_BY_TRACING,
                memory_order_relaxed,
            );
        }
        let mut trace_event_unique_category_group_enabled71 =
            Acquire_Load_isize(TracingCategoryObserver_OnTraceEnabled_trace_event_unique_atomic71.p()) as usize
                as *const u8;
        if trace_event_unique_category_group_enabled71.is_null() {
            let this_5 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled71 = ((**(this_5 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_5, c"disabled-by-default-v8.ic_stats".as_ptr()
            );
            Release_Store_isize(
                TracingCategoryObserver_OnTraceEnabled_trace_event_unique_atomic71.p(),
                trace_event_unique_category_group_enabled71 as usize as isize,
            );
        }
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled71 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            enabled = true;
        } else {
            enabled = false;
        }
        if enabled {
            __Cr___atomic_base_b8bb1::<u32>::fetch_or_u32(
                TracingFlags_ic_stats.p() as *mut __Cr___atomic_base_b8bb1<u32>,
                Self::ENABLED_BY_TRACING,
                memory_order_relaxed,
            );
        }
        let mut trace_event_unique_category_group_enabled78 =
            Acquire_Load_isize(TracingCategoryObserver_OnTraceEnabled_trace_event_unique_atomic78.p()) as usize
                as *const u8;
        if trace_event_unique_category_group_enabled78.is_null() {
            let this_6 = TraceEventHelper::GetTracingController();
            trace_event_unique_category_group_enabled78 = ((**(this_6 as *const *const TracingController_vtable))
                .GetCategoryGroupEnabled)(
                this_6, c"disabled-by-default-v8.zone_stats".as_ptr()
            );
            Release_Store_isize(
                TracingCategoryObserver_OnTraceEnabled_trace_event_unique_atomic78.p(),
                trace_event_unique_category_group_enabled78 as usize as isize,
            );
        }
        if (Relaxed_Load_i8(trace_event_unique_category_group_enabled78 as *const i8) as i32
            & (kEnabledForRecording_CategoryGroupEnabledFlags as i32
                | kEnabledForEventCallback_CategoryGroupEnabledFlags as i32))
            != 0
        {
            enabled = true;
        } else {
            enabled = false;
        }
        if enabled {
            __Cr___atomic_base_b8bb1::<u32>::fetch_or_u32(
                TracingFlags_zone_stats.p() as *mut __Cr___atomic_base_b8bb1<u32>,
                Self::ENABLED_BY_TRACING,
                memory_order_relaxed,
            );
        }
    }
}

pub static TracingCategoryObserver_OnTraceEnabled_trace_event_unique_atomic48: rt::Global<isize> = rt::Global::new(0);

pub static TracingCategoryObserver_OnTraceEnabled_trace_event_unique_atomic54: rt::Global<isize> = rt::Global::new(0);

pub static TracingCategoryObserver_OnTraceEnabled_trace_event_unique_atomic60: rt::Global<isize> = rt::Global::new(0);

pub static TracingCategoryObserver_OnTraceEnabled_trace_event_unique_atomic65: rt::Global<isize> = rt::Global::new(0);

pub static TracingCategoryObserver_OnTraceEnabled_trace_event_unique_atomic71: rt::Global<isize> = rt::Global::new(0);

pub static TracingCategoryObserver_OnTraceEnabled_trace_event_unique_atomic78: rt::Global<isize> = rt::Global::new(0);

impl TracingCategoryObserver {
    pub unsafe fn OnTraceDisabled(this: *mut Self) {
        __Cr___atomic_base_b8bb1::<u32>::fetch_and_u32(
            TracingFlags_runtime_stats.p() as *mut __Cr___atomic_base_b8bb1<u32>,
            !(Self::ENABLED_BY_TRACING | Self::ENABLED_BY_SAMPLING),
            memory_order_relaxed,
        );
        __Cr___atomic_base_b8bb1::<u32>::fetch_and_u32(
            TracingFlags_gc.p() as *mut __Cr___atomic_base_b8bb1<u32>,
            !Self::ENABLED_BY_TRACING,
            memory_order_relaxed,
        );
        __Cr___atomic_base_b8bb1::<u32>::fetch_and_u32(
            TracingFlags_gc_stats.p() as *mut __Cr___atomic_base_b8bb1<u32>,
            !Self::ENABLED_BY_TRACING,
            memory_order_relaxed,
        );
        __Cr___atomic_base_b8bb1::<u32>::fetch_and_u32(
            TracingFlags_ic_stats.p() as *mut __Cr___atomic_base_b8bb1<u32>,
            !Self::ENABLED_BY_TRACING,
            memory_order_relaxed,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingCategoryObserver {
    pub base: TracingController_TraceStateObserver,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingCategoryObserver_vtable {
    pub destroy: unsafe fn(*mut TracingCategoryObserver),
    pub delete: unsafe fn(*mut TracingCategoryObserver),
    pub OnTraceEnabled: unsafe fn(*mut TracingCategoryObserver),
    pub OnTraceDisabled: unsafe fn(*mut TracingCategoryObserver),
}

pub static TracingCategoryObserver_VTABLE: rt::Const<(rt::VTable<TracingCategoryObserver_vtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracingCategoryObserver_vtable {
            destroy: TracingCategoryObserver::dtor,
            delete: |p0| unsafe {
                TracingCategoryObserver::dtor(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            OnTraceEnabled: TracingCategoryObserver::OnTraceEnabled,
            OnTraceDisabled: TracingCategoryObserver::OnTraceDisabled,
        },
    },));

impl TracingCategoryObserver {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TracingController_TraceStateObserver::new() };
        this.base.vptr = &raw const TracingCategoryObserver_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        TracingController_TraceStateObserver::dtor(this as *mut TracingController_TraceStateObserver);
    }
}

pub type TracingCategoryObserver_Mode = u32;
impl TracingCategoryObserver {
    pub const ENABLED_BY_NATIVE: TracingCategoryObserver_Mode = 1 << 0;
    pub const ENABLED_BY_TRACING: TracingCategoryObserver_Mode = 1 << 1;
    pub const ENABLED_BY_SAMPLING: TracingCategoryObserver_Mode = 1 << 2;
}

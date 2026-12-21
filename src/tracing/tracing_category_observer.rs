// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tracing/tracing-category-observer.cc, src/tracing/tracing-category-observer.h

use std::ptr;
use crate::include::v8_platform::TraceStateObserver;
use crate::lib::atomic::MEMORY_ORDER_RELAXED;
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::init::v8::V8;
use crate::src::logging::tracing_flags::{GC_STATS, IC_STATS, RUNTIME_STATS, TRACING_FLAGS_GC, ZONE_STATS};
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS,
    TraceEventHelper,
};
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingCategoryObserver {
    pub base: TraceStateObserver,
}

rt::derives!(TracingCategoryObserver, base: TraceStateObserver);

impl TracingCategoryObserver {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TraceStateObserver::new() };
        this.vptr = Ptr::new(rt::table!(TRACING_CATEGORY_OBSERVER_VTABLE));
        this
    }

    #[cfg(not(feature = "libv8.so"))]
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<TracingCategoryObserverVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) { TraceStateObserver::destroy(self); }
}

pub type TracingCategoryObserverMode = u32;
impl TracingCategoryObserver {
    pub const ENABLED_BY_NATIVE: TracingCategoryObserverMode = 1 << 0;
    pub const ENABLED_BY_TRACING: TracingCategoryObserverMode = 1 << 1;
    pub const ENABLED_BY_SAMPLING: TracingCategoryObserverMode = 1 << 2;
}

#[cfg(not(feature = "libv8.so"))]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingCategoryObserverVtable {
    pub destroy: unsafe fn(*mut TracingCategoryObserver),
    pub delete: unsafe fn(*mut TracingCategoryObserver),
    pub on_trace_enabled: unsafe fn(*mut TracingCategoryObserver),
    pub on_trace_disabled: unsafe fn(*mut TracingCategoryObserver),
}

#[cfg(not(feature = "libv8.so"))]
pub static TRACING_CATEGORY_OBSERVER_VTABLE: rt::Const<(rt::VTable<TracingCategoryObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TracingCategoryObserverVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            on_trace_enabled: |p0| unsafe { (*p0).on_trace_enabled() },
            on_trace_disabled: |p0| unsafe { (*p0).on_trace_disabled() },
        },
    },));

pub static TRACING_CATEGORY_OBSERVER_INSTANCE: rt::Global<Ptr<TracingCategoryObserver>> = rt::Global::new(Ptr::null());

#[cfg(not(feature = "libv8.so"))]
impl TracingCategoryObserver {
    pub unsafe fn set_up() {
        *TRACING_CATEGORY_OBSERVER_INSTANCE.p().m() =
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new());
        V8::get_current_platform()
            .get_tracing_controller()
            .dyn_add_trace_state_observer((*TRACING_CATEGORY_OBSERVER_INSTANCE.p()).cast());
    }

    pub unsafe fn tear_down() {
        V8::get_current_platform()
            .get_tracing_controller()
            .dyn_remove_trace_state_observer((*TRACING_CATEGORY_OBSERVER_INSTANCE.p()).cast());
        let p = *TRACING_CATEGORY_OBSERVER_INSTANCE.p();
        if !p.is_null() {
            p.delete();
        }
    }

    /// v8::TracingController::TraceStateObserver
    pub unsafe fn on_trace_enabled(&self) {
        let mut enabled = false;
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC48.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            trace_event_unique_category_group_enabled = TraceEventHelper::get_tracing_controller()
                .dyn_get_category_group_enabled(c"disabled-by-default-v8.runtime_stats".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC48.p().raw(),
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
        if enabled {
            RUNTIME_STATS.p().fetch_or(Self::ENABLED_BY_TRACING, MEMORY_ORDER_RELAXED);
        }
        let mut trace_event_unique_category_group_enabled_2 =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC54.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled_2.is_null() {
            trace_event_unique_category_group_enabled_2 = TraceEventHelper::get_tracing_controller()
                .dyn_get_category_group_enabled(c"disabled-by-default-v8.runtime_stats_sampling".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC54.p().raw(),
                trace_event_unique_category_group_enabled_2.raw() as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled_2.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            enabled = true;
        } else {
            enabled = false;
        }
        if enabled {
            RUNTIME_STATS.p().fetch_or(Self::ENABLED_BY_SAMPLING, MEMORY_ORDER_RELAXED);
        }
        let mut trace_event_unique_category_group_enabled_3 =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC60.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled_3.is_null() {
            trace_event_unique_category_group_enabled_3 = TraceEventHelper::get_tracing_controller()
                .dyn_get_category_group_enabled(c"disabled-by-default-v8.gc".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC60.p().raw(),
                trace_event_unique_category_group_enabled_3.raw() as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled_3.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            enabled = true;
        } else {
            enabled = false;
        }
        if enabled {
            TRACING_FLAGS_GC.p().fetch_or(Self::ENABLED_BY_TRACING, MEMORY_ORDER_RELAXED);
        }
        let mut trace_event_unique_category_group_enabled_4 =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC65.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled_4.is_null() {
            trace_event_unique_category_group_enabled_4 = TraceEventHelper::get_tracing_controller()
                .dyn_get_category_group_enabled(c"disabled-by-default-v8.gc_stats".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC65.p().raw(),
                trace_event_unique_category_group_enabled_4.raw() as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled_4.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            enabled = true;
        } else {
            enabled = false;
        }
        if enabled {
            GC_STATS.p().fetch_or(Self::ENABLED_BY_TRACING, MEMORY_ORDER_RELAXED);
        }
        let mut trace_event_unique_category_group_enabled_5 =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC71.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled_5.is_null() {
            trace_event_unique_category_group_enabled_5 = TraceEventHelper::get_tracing_controller()
                .dyn_get_category_group_enabled(c"disabled-by-default-v8.ic_stats".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC71.p().raw(),
                trace_event_unique_category_group_enabled_5.raw() as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled_5.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            enabled = true;
        } else {
            enabled = false;
        }
        if enabled {
            IC_STATS.p().fetch_or(Self::ENABLED_BY_TRACING, MEMORY_ORDER_RELAXED);
        }
        let mut trace_event_unique_category_group_enabled_6 =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC78.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled_6.is_null() {
            trace_event_unique_category_group_enabled_6 = TraceEventHelper::get_tracing_controller()
                .dyn_get_category_group_enabled(c"disabled-by-default-v8.zone_stats".p());
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC78.p().raw(),
                trace_event_unique_category_group_enabled_6.raw() as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled_6.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            enabled = true;
        } else {
            enabled = false;
        }
        if enabled {
            ZONE_STATS.p().fetch_or(Self::ENABLED_BY_TRACING, MEMORY_ORDER_RELAXED);
        }
    }
}

pub static TRACE_EVENT_UNIQUE_ATOMIC48: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC54: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC60: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC65: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC71: rt::Global<isize> = rt::Global::new(0);

pub static TRACE_EVENT_UNIQUE_ATOMIC78: rt::Global<isize> = rt::Global::new(0);

impl TracingCategoryObserver {
    pub unsafe fn on_trace_disabled(&self) {
        RUNTIME_STATS.p().fetch_and(!(Self::ENABLED_BY_TRACING | Self::ENABLED_BY_SAMPLING), MEMORY_ORDER_RELAXED);
        TRACING_FLAGS_GC.p().fetch_and(!Self::ENABLED_BY_TRACING, MEMORY_ORDER_RELAXED);
        GC_STATS.p().fetch_and(!Self::ENABLED_BY_TRACING, MEMORY_ORDER_RELAXED);
        IC_STATS.p().fetch_and(!Self::ENABLED_BY_TRACING, MEMORY_ORDER_RELAXED);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/tracing/tracing_category_observer.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;

// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tracing/tracing-category-observer.cc, src/tracing/tracing-category-observer.h

use crate::include::v8_platform::{PlatformVtable, TraceStateObserver, TracingControllerVtable};
use crate::lib::atomic::{AtomicBaseTrue, MEMORY_ORDER_RELAXED};
use crate::src::base::atomicops::{acquire_load_isize, relaxed_load_i8, release_store_isize};
use crate::src::init::v8::V8;
use crate::src::logging::tracing_flags::{GC_STATS, IC_STATS, RUNTIME_STATS, TRACING_FLAGS_GC, ZONE_STATS};
use crate::src::tracing::trace_event::{
    ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS, ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS,
    TraceEventHelper,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingCategoryObserver {
    pub base: TraceStateObserver,
}

impl TracingCategoryObserver {
    #[inline]
    pub unsafe fn new() -> Self {
        let mut this = Self { base: TraceStateObserver::new() };
        this.base.vptr = &raw const TRACING_CATEGORY_OBSERVER_VTABLE.0.0.slots as *const rt::Table;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { TraceStateObserver::destroy(this as *mut TraceStateObserver); }
}

pub type TracingCategoryObserverMode = u32;
impl TracingCategoryObserver {
    pub const ENABLED_BY_NATIVE: TracingCategoryObserverMode = 1 << 0;
    pub const ENABLED_BY_TRACING: TracingCategoryObserverMode = 1 << 1;
    pub const ENABLED_BY_SAMPLING: TracingCategoryObserverMode = 1 << 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingCategoryObserverVtable {
    pub destroy: unsafe fn(*mut TracingCategoryObserver),
    pub delete: unsafe fn(*mut TracingCategoryObserver),
    pub on_trace_enabled: unsafe fn(*mut TracingCategoryObserver),
    pub on_trace_disabled: unsafe fn(*mut TracingCategoryObserver),
}

pub static TRACING_CATEGORY_OBSERVER_VTABLE: rt::Const<(rt::VTable<TracingCategoryObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracingCategoryObserverVtable {
            destroy: TracingCategoryObserver::destroy,
            delete: |p0| unsafe {
                TracingCategoryObserver::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            on_trace_enabled: TracingCategoryObserver::on_trace_enabled,
            on_trace_disabled: TracingCategoryObserver::on_trace_disabled,
        },
    },));

pub static TRACING_CATEGORY_OBSERVER_INSTANCE: rt::Global<*mut TracingCategoryObserver> =
    rt::Global::new(std::ptr::null_mut::<TracingCategoryObserver>());

impl TracingCategoryObserver {
    pub unsafe fn set_up() {
        *TRACING_CATEGORY_OBSERVER_INSTANCE.p() =
            rt::new_at(rt::operator_new(size_of::<Self>()) as *mut Self, Self::new());
        let object = V8::get_current_platform();
        let object_2 = ((**(object as *const *const PlatformVtable)).get_tracing_controller)(object);
        ((**(object_2 as *const *const TracingControllerVtable)).add_trace_state_observer)(
            object_2,
            *TRACING_CATEGORY_OBSERVER_INSTANCE.p() as *mut TraceStateObserver,
        );
    }

    pub unsafe fn tear_down() {
        let object = V8::get_current_platform();
        let object_2 = ((**(object as *const *const PlatformVtable)).get_tracing_controller)(object);
        ((**(object_2 as *const *const TracingControllerVtable)).remove_trace_state_observer)(
            object_2,
            *TRACING_CATEGORY_OBSERVER_INSTANCE.p() as *mut TraceStateObserver,
        );
        let p = *TRACING_CATEGORY_OBSERVER_INSTANCE.p();
        if !p.is_null() {
            ((**(p as *const *const TracingCategoryObserverVtable)).delete)(p);
        }
    }

    /// v8::TracingController::TraceStateObserver
    pub unsafe fn on_trace_enabled(this: *mut Self) {
        let mut enabled = false;
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC48.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"disabled-by-default-v8.runtime_stats".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC48.p(),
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
        if enabled {
            AtomicBaseTrue::<u32>::fetch_or(
                RUNTIME_STATS.p() as *mut AtomicBaseTrue<u32>,
                Self::ENABLED_BY_TRACING,
                MEMORY_ORDER_RELAXED,
            );
        }
        let mut trace_event_unique_category_group_enabled_2 =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC54.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled_2.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled_2 = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object,
                c"disabled-by-default-v8.runtime_stats_sampling".as_ptr(),
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC54.p(),
                trace_event_unique_category_group_enabled_2 as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled_2 as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            enabled = true;
        } else {
            enabled = false;
        }
        if enabled {
            AtomicBaseTrue::<u32>::fetch_or(
                RUNTIME_STATS.p() as *mut AtomicBaseTrue<u32>,
                Self::ENABLED_BY_SAMPLING,
                MEMORY_ORDER_RELAXED,
            );
        }
        let mut trace_event_unique_category_group_enabled_3 =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC60.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled_3.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled_3 = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"disabled-by-default-v8.gc".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC60.p(),
                trace_event_unique_category_group_enabled_3 as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled_3 as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            enabled = true;
        } else {
            enabled = false;
        }
        if enabled {
            AtomicBaseTrue::<u32>::fetch_or(
                TRACING_FLAGS_GC.p() as *mut AtomicBaseTrue<u32>,
                Self::ENABLED_BY_TRACING,
                MEMORY_ORDER_RELAXED,
            );
        }
        let mut trace_event_unique_category_group_enabled_4 =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC65.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled_4.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled_4 = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"disabled-by-default-v8.gc_stats".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC65.p(),
                trace_event_unique_category_group_enabled_4 as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled_4 as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            enabled = true;
        } else {
            enabled = false;
        }
        if enabled {
            AtomicBaseTrue::<u32>::fetch_or(
                GC_STATS.p() as *mut AtomicBaseTrue<u32>,
                Self::ENABLED_BY_TRACING,
                MEMORY_ORDER_RELAXED,
            );
        }
        let mut trace_event_unique_category_group_enabled_5 =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC71.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled_5.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled_5 = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"disabled-by-default-v8.ic_stats".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC71.p(),
                trace_event_unique_category_group_enabled_5 as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled_5 as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            enabled = true;
        } else {
            enabled = false;
        }
        if enabled {
            AtomicBaseTrue::<u32>::fetch_or(
                IC_STATS.p() as *mut AtomicBaseTrue<u32>,
                Self::ENABLED_BY_TRACING,
                MEMORY_ORDER_RELAXED,
            );
        }
        let mut trace_event_unique_category_group_enabled_6 =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC78.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled_6.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled_6 = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"disabled-by-default-v8.zone_stats".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC78.p(),
                trace_event_unique_category_group_enabled_6 as usize as isize,
            );
        }
        if (relaxed_load_i8(trace_event_unique_category_group_enabled_6 as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            enabled = true;
        } else {
            enabled = false;
        }
        if enabled {
            AtomicBaseTrue::<u32>::fetch_or(
                ZONE_STATS.p() as *mut AtomicBaseTrue<u32>,
                Self::ENABLED_BY_TRACING,
                MEMORY_ORDER_RELAXED,
            );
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
    pub unsafe fn on_trace_disabled(this: *mut Self) {
        AtomicBaseTrue::<u32>::fetch_and(
            RUNTIME_STATS.p() as *mut AtomicBaseTrue<u32>,
            !(Self::ENABLED_BY_TRACING | Self::ENABLED_BY_SAMPLING),
            MEMORY_ORDER_RELAXED,
        );
        AtomicBaseTrue::<u32>::fetch_and(
            TRACING_FLAGS_GC.p() as *mut AtomicBaseTrue<u32>,
            !Self::ENABLED_BY_TRACING,
            MEMORY_ORDER_RELAXED,
        );
        AtomicBaseTrue::<u32>::fetch_and(
            GC_STATS.p() as *mut AtomicBaseTrue<u32>,
            !Self::ENABLED_BY_TRACING,
            MEMORY_ORDER_RELAXED,
        );
        AtomicBaseTrue::<u32>::fetch_and(
            IC_STATS.p() as *mut AtomicBaseTrue<u32>,
            !Self::ENABLED_BY_TRACING,
            MEMORY_ORDER_RELAXED,
        );
    }
}

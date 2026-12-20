// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/tracing/tracing-category-observer.cc, src/tracing/tracing-category-observer.h
// What libv8.so has in another form than src/tracing/tracing_category_observer.rs, or alone.

use super::*;
use crate::include::v8_platform::{PlatformVtable, TracingControllerVtable};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TracingCategoryObserverVtable {
    pub destroy: unsafe extern "C" fn(*mut TracingCategoryObserver),
    pub delete: unsafe extern "C" fn(*mut TracingCategoryObserver),
    pub on_trace_enabled: unsafe extern "C" fn(*mut TracingCategoryObserver),
    pub on_trace_disabled: unsafe extern "C" fn(*mut TracingCategoryObserver),
}

unsafe extern "C" fn tracing_category_observer_vtable_destroy(p0: *mut TracingCategoryObserver) {
    TracingCategoryObserver::destroy(p0)
}

unsafe extern "C" fn tracing_category_observer_vtable_delete(p0: *mut TracingCategoryObserver) {
    TracingCategoryObserver::destroy(p0);
    rt::operator_delete(p0 as *mut rt::c_void);
}

unsafe extern "C" fn tracing_category_observer_vtable_on_trace_enabled(p0: *mut TracingCategoryObserver) {
    TracingCategoryObserver::on_trace_enabled(p0)
}

unsafe extern "C" fn tracing_category_observer_vtable_on_trace_disabled(p0: *mut TracingCategoryObserver) {
    TracingCategoryObserver::on_trace_disabled(p0)
}

pub static TRACING_CATEGORY_OBSERVER_VTABLE: rt::Const<(rt::VTable<TracingCategoryObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: std::ptr::null(),
        slots: TracingCategoryObserverVtable {
            destroy: tracing_category_observer_vtable_destroy,
            delete: tracing_category_observer_vtable_delete,
            on_trace_enabled: tracing_category_observer_vtable_on_trace_enabled,
            on_trace_disabled: tracing_category_observer_vtable_on_trace_disabled,
        },
    },));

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

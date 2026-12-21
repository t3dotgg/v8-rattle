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

unsafe extern "C" fn tracing_category_observer_vtable_destroy(p0: *mut TracingCategoryObserver) { (*p0).destroy() }

unsafe extern "C" fn tracing_category_observer_vtable_delete(p0: *mut TracingCategoryObserver) {
    (*p0).destroy();
    rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
}

unsafe extern "C" fn tracing_category_observer_vtable_on_trace_enabled(p0: *mut TracingCategoryObserver) {
    (*p0).on_trace_enabled()
}

unsafe extern "C" fn tracing_category_observer_vtable_on_trace_disabled(p0: *mut TracingCategoryObserver) {
    (*p0).on_trace_disabled()
}

pub static TRACING_CATEGORY_OBSERVER_VTABLE: rt::Const<(rt::VTable<TracingCategoryObserverVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: TracingCategoryObserverVtable {
            destroy: tracing_category_observer_vtable_destroy,
            delete: tracing_category_observer_vtable_delete,
            on_trace_enabled: tracing_category_observer_vtable_on_trace_enabled,
            on_trace_disabled: tracing_category_observer_vtable_on_trace_disabled,
        },
    },));

impl TracingCategoryObserver {
    pub unsafe fn set_up() {
        *TRACING_CATEGORY_OBSERVER_INSTANCE.p().m() =
            rt::new_at(rt::operator_new(size_of::<Self>()).cast::<Self>(), Self::new());
        let object = V8::get_current_platform();
        let object_2 = Ptr::new(((*object.cast::<Ptr<PlatformVtable>>()).get_tracing_controller)(object.raw()));
        ((*object_2.cast::<Ptr<TracingControllerVtable>>()).add_trace_state_observer)(
            object_2.raw(),
            (*TRACING_CATEGORY_OBSERVER_INSTANCE.p()).raw() as *mut TraceStateObserver,
        );
    }

    pub unsafe fn tear_down() {
        let object = V8::get_current_platform();
        let object_2 = Ptr::new(((*object.cast::<Ptr<PlatformVtable>>()).get_tracing_controller)(object.raw()));
        ((*object_2.cast::<Ptr<TracingControllerVtable>>()).remove_trace_state_observer)(
            object_2.raw(),
            (*TRACING_CATEGORY_OBSERVER_INSTANCE.p()).raw() as *mut TraceStateObserver,
        );
        let p = *TRACING_CATEGORY_OBSERVER_INSTANCE.p();
        if !p.is_null() {
            ((*p.cast::<Ptr<TracingCategoryObserverVtable>>()).delete)(p.raw());
        }
    }

    /// v8::TracingController::TraceStateObserver
    pub unsafe fn on_trace_enabled(&self) {
        let mut enabled = false;
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC48.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
                .get_category_group_enabled)(
                object.raw(),
                c"disabled-by-default-v8.runtime_stats".as_ptr(),
            ));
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
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled_2 = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
                .get_category_group_enabled)(
                object.raw(),
                c"disabled-by-default-v8.runtime_stats_sampling".as_ptr(),
            ));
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
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled_3 = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
                .get_category_group_enabled)(
                object.raw(),
                c"disabled-by-default-v8.gc".as_ptr(),
            ));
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
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled_4 = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
                .get_category_group_enabled)(
                object.raw(),
                c"disabled-by-default-v8.gc_stats".as_ptr(),
            ));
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
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled_5 = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
                .get_category_group_enabled)(
                object.raw(),
                c"disabled-by-default-v8.ic_stats".as_ptr(),
            ));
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
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled_6 = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
                .get_category_group_enabled)(
                object.raw(),
                c"disabled-by-default-v8.zone_stats".as_ptr(),
            ));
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

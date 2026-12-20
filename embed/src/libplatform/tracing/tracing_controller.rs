// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/libplatform/tracing/tracing-controller.cc
// What libv8.so has in another form than src/libplatform/tracing/tracing_controller.rs, or alone.

use super::*;
use crate::include::libplatform::v8_tracing::{TraceBufferVtable, TracingControllerVtable};
use crate::include::v8_platform::TraceStateObserverVtable;

pub unsafe fn tracing_controller_construct_for_cxx(i0: usize) -> usize {
    TracingController::construct(i0 as *mut TracingController);
    0
}

pub unsafe fn tracing_controller_destroy_for_cxx(i0: usize) -> usize {
    TracingController::destroy(i0 as *mut TracingController);
    0
}

pub unsafe fn tracing_controller_destroy_delete_for_cxx(i0: usize) -> usize {
    TracingController::destroy(i0 as *mut TracingController);
    rt::operator_delete(i0 as *mut TracingController as *mut rt::c_void);
    0
}

impl TracingController {
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(TRACING_CONTROLLER_VTABLE);
        Self::stop_tracing(this);
        {
            // Free memory for category group names allocated via strdup.
            let _lock = rt::scoped(MutexGuard::new((*this).mutex.get()));
            let mut i = (*G_CATEGORY_INDEX.p()).wrapping_sub(1) as usize;
            while i >= G_NUM_BUILTIN_CATEGORIES as usize {
                let group = *(G_CATEGORY_GROUPS.p() as *mut *const i8).add(i);
                *(G_CATEGORY_GROUPS.p() as *mut *const i8).add(i) = std::ptr::null::<i8>();
                rt::free(group as *mut rt::c_void);
                i -= 1;
            }
            *G_CATEGORY_INDEX.p() = G_NUM_BUILTIN_CATEGORIES as isize;
        }
        unique_ptr::<TraceBuffer, default_delete<TraceBuffer>>::destroy_trace_buffer(&raw mut (*this).trace_buffer);
        UnorderedSetTraceStateObserver::destroy(&raw mut (*this).observers);
        unique_ptr::<TraceConfig, default_delete<TraceConfig>>::destroy_2::<()>(&raw mut (*this).trace_config);
        unique_ptr::<Mutex, default_delete<Mutex>>::destroy_2::<()>(&raw mut (*this).mutex);
        v8_platform::TracingController::destroy(this as *mut v8_platform::TracingController);
    }
}

pub unsafe fn tracing_controller_initialize_for_cxx(i0: usize, i1: usize) -> usize {
    TracingController::initialize(i0 as *mut TracingController, i1 as *mut TraceBuffer);
    0
}

impl TracingController {
    /// Takes ownership of |trace_buffer|.
    pub unsafe fn initialize(this: *mut Self, trace_buffer: *mut TraceBuffer) {
        unique_ptr::<TraceBuffer, default_delete<TraceBuffer>>::reset_trace_buffer(
            &raw mut (*this).trace_buffer,
            trace_buffer,
        );
    }
}

pub unsafe fn tracing_controller_current_timestamp_microseconds_for_cxx(i0: usize) -> usize {
    let r = TracingController::current_timestamp_microseconds(i0 as *mut TracingController);
    r as usize
}

pub unsafe fn tracing_controller_current_cpu_timestamp_microseconds_for_cxx(i0: usize) -> usize {
    let r = TracingController::current_cpu_timestamp_microseconds(i0 as *mut TracingController);
    r as usize
}

pub unsafe fn tracing_controller_add_trace_event_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
    i5: usize,
    s0: usize,
    s1: usize,
    s2: usize,
    s3: usize,
    s4: usize,
    s5: usize,
    s6: usize,
) -> usize {
    let r = TracingController::add_trace_event(
        i0 as *mut TracingController,
        i1 as i8,
        i2 as *const u8,
        i3 as *const i8,
        i4 as *const i8,
        i5 as usize,
        s0 as usize,
        s1 as i32,
        s2 as *mut *const i8,
        s3 as *const u8,
        s4 as *const usize,
        s5 as *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        s6 as u32,
    );
    r as usize
}

impl TracingController {
    pub unsafe fn add_trace_event(
        this: *mut Self,
        phase: i8,
        category_enabled_flag: *const u8,
        name: *const i8,
        scope: *const i8,
        id: usize,
        bind_id: usize,
        num_args: i32,
        arg_names: *mut *const i8,
        arg_types: *const u8,
        arg_values: *const usize,
        arg_convertables: *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        flags: u32,
    ) -> usize {
        let now_us: isize = ((**(this as *const *const TracingControllerVtable)).current_timestamp_microseconds)(this);
        ((**(this as *const *const TracingControllerVtable)).add_trace_event_with_timestamp)(
            this,
            phase,
            category_enabled_flag,
            name,
            scope,
            id,
            bind_id,
            num_args,
            arg_names,
            arg_types,
            arg_values,
            arg_convertables,
            flags,
            now_us,
        )
    }
}

pub unsafe fn tracing_controller_add_trace_event_with_timestamp_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
    i4: usize,
    i5: usize,
    s0: usize,
    s1: usize,
    s2: usize,
    s3: usize,
    s4: usize,
    s5: usize,
    s6: usize,
    s7: usize,
) -> usize {
    let r = TracingController::add_trace_event_with_timestamp(
        i0 as *mut TracingController,
        i1 as i8,
        i2 as *const u8,
        i3 as *const i8,
        i4 as *const i8,
        i5 as usize,
        s0 as usize,
        s1 as i32,
        s2 as *mut *const i8,
        s3 as *const u8,
        s4 as *const usize,
        s5 as *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        s6 as u32,
        s7 as isize,
    );
    r as usize
}

impl TracingController {
    pub unsafe fn add_trace_event_with_timestamp(
        this: *mut Self,
        phase: i8,
        category_enabled_flag: *const u8,
        name: *const i8,
        scope: *const i8,
        id: usize,
        bind_id: usize,
        num_args: i32,
        arg_names: *mut *const i8,
        arg_types: *const u8,
        arg_values: *const usize,
        arg_convertables: *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>,
        flags: u32,
        timestamp: isize,
    ) -> usize {
        let cpu_now_us: isize =
            ((**(this as *const *const TracingControllerVtable)).current_cpu_timestamp_microseconds)(this);
        let mut handle: usize = 0;
        if __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::load(
            &raw const (*this).recording.base,
            MEMORY_ORDER_ACQUIRE,
        ) {
            let object = (*this).trace_buffer.arrow();
            let trace_object: *mut TraceObject =
                ((**(object as *const *const TraceBufferVtable)).add_trace_event)(object, &raw mut handle);
            if !trace_object.is_null() {
                {
                    let _lock = rt::scoped(MutexGuard::new((*this).mutex.get()));
                    TraceObject::initialize(
                        trace_object,
                        phase,
                        category_enabled_flag,
                        name,
                        scope,
                        id,
                        bind_id,
                        num_args,
                        arg_names,
                        arg_types,
                        arg_values,
                        arg_convertables,
                        flags,
                        timestamp,
                        cpu_now_us,
                    );
                }
            }
        }
        handle
    }
}

pub unsafe fn tracing_controller_update_trace_event_duration_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    TracingController::update_trace_event_duration(
        i0 as *mut TracingController,
        i1 as *const u8,
        i2 as *const i8,
        i3 as usize,
    );
    0
}

impl TracingController {
    pub unsafe fn update_trace_event_duration(
        this: *mut Self,
        category_enabled_flag: *const u8,
        name: *const i8,
        handle: usize,
    ) {
        let now_us: isize = ((**(this as *const *const TracingControllerVtable)).current_timestamp_microseconds)(this);
        let cpu_now_us: isize =
            ((**(this as *const *const TracingControllerVtable)).current_cpu_timestamp_microseconds)(this);
        let object = (*this).trace_buffer.arrow();
        let trace_object: *mut TraceObject =
            ((**(object as *const *const TraceBufferVtable)).get_event_by_handle)(object, handle);
        if trace_object.is_null() {
            return;
        }
        TraceObject::update_duration(trace_object, now_us, cpu_now_us);
    }
}

pub unsafe fn tracing_controller_get_category_group_name_for_cxx(i0: usize) -> usize {
    let r = TracingController::get_category_group_name(i0 as *const u8);
    r as usize
}

pub unsafe fn tracing_controller_start_tracing_for_cxx(i0: usize, i1: usize) -> usize {
    TracingController::start_tracing(i0 as *mut TracingController, i1 as *mut TraceConfig);
    0
}

impl TracingController {
    pub unsafe fn start_tracing(this: *mut Self, trace_config: *mut TraceConfig) {
        unique_ptr::<TraceConfig, default_delete<TraceConfig>>::reset::<()>(
            &raw mut (*this).trace_config,
            trace_config,
        );
        __atomic_base::<bool, __cxx_atomic_base_impl<bool>>::store(
            &raw mut (*this).recording.base,
            true,
            MEMORY_ORDER_RELEASE,
        );
        rt::scoped!(UnorderedSetTraceStateObserver, observers_copy = UnorderedSetTraceStateObserver::new());
        {
            let _lock = rt::scoped(MutexGuard::new((*this).mutex.get()));
            Self::update_category_group_enabled_flags(this);
            UnorderedSetTraceStateObserver::assign(&raw mut observers_copy, &raw const (*this).observers);
        }
        let mut begin = UnorderedSetTraceStateObserver::begin_mut(&raw mut observers_copy);
        let end = UnorderedSetTraceStateObserver::end_mut(&raw mut observers_copy);
        while ne_hash_const_iterator::<*mut TraceStateObserver, *mut TraceStateObserver>(begin, end) {
            let o = *begin.deref();
            ((**(o as *const *const TraceStateObserverVtable)).on_trace_enabled)(o);
            __hash_const_iterator::<*mut __hash_node<*mut TraceStateObserver, *mut TraceStateObserver>>::inc(
                &raw mut begin,
            );
        }
    }
}

pub unsafe fn tracing_controller_stop_tracing_for_cxx(i0: usize) -> usize {
    TracingController::stop_tracing(i0 as *mut TracingController);
    0
}

impl TracingController {
    pub unsafe fn stop_tracing(this: *mut Self) {
        let mut expected = true;
        if !__atomic_base::<bool, __cxx_atomic_base_impl<bool>>::compare_exchange_strong(
            &raw mut (*this).recording.base,
            &raw mut expected,
            false,
            MEMORY_ORDER_SEQ_CST,
        ) {
            return;
        }
        Self::update_category_group_enabled_flags(this);
        rt::scoped!(UnorderedSetTraceStateObserver, observers_copy = UnorderedSetTraceStateObserver::new());
        {
            let _lock = rt::scoped(MutexGuard::new((*this).mutex.get()));
            UnorderedSetTraceStateObserver::assign(&raw mut observers_copy, &raw const (*this).observers);
        }
        let mut begin = UnorderedSetTraceStateObserver::begin_mut(&raw mut observers_copy);
        let end = UnorderedSetTraceStateObserver::end_mut(&raw mut observers_copy);
        while ne_hash_const_iterator::<*mut TraceStateObserver, *mut TraceStateObserver>(begin, end) {
            let o = *begin.deref();
            ((**(o as *const *const TraceStateObserverVtable)).on_trace_disabled)(o);
            __hash_const_iterator::<*mut __hash_node<*mut TraceStateObserver, *mut TraceStateObserver>>::inc(
                &raw mut begin,
            );
        }
        {
            let _lock = rt::scoped(MutexGuard::new((*this).mutex.get()));
            let object = (*this).trace_buffer.arrow();
            ((**(object as *const *const TraceBufferVtable)).flush)(object);
        }
    }
}

pub unsafe fn tracing_controller_update_category_group_enabled_flag_for_cxx(i0: usize, i1: usize) -> usize {
    TracingController::update_category_group_enabled_flag(i0 as *mut TracingController, i1 as usize);
    0
}

pub unsafe fn tracing_controller_update_category_group_enabled_flags_for_cxx(i0: usize) -> usize {
    TracingController::update_category_group_enabled_flags(i0 as *mut TracingController);
    0
}

pub unsafe fn tracing_controller_get_category_group_enabled_for_cxx(i0: usize, i1: usize) -> usize {
    let r = TracingController::get_category_group_enabled(i0 as *mut TracingController, i1 as *const i8);
    r as usize
}

pub unsafe fn tracing_controller_add_trace_state_observer_for_cxx(i0: usize, i1: usize) -> usize {
    TracingController::add_trace_state_observer(i0 as *mut TracingController, i1 as *mut TraceStateObserver);
    0
}

impl TracingController {
    pub unsafe fn add_trace_state_observer(this: *mut Self, observer: *mut TraceStateObserver) {
        {
            let _lock = rt::scoped(MutexGuard::new((*this).mutex.get()));
            UnorderedSetTraceStateObserver::insert_copy(&raw mut (*this).observers, &raw const observer);
            if !__atomic_base::<bool, __cxx_atomic_base_impl<bool>>::load(
                &raw const (*this).recording.base,
                MEMORY_ORDER_ACQUIRE,
            ) {
                return;
            }
        }
        // Fire the observer if recording is already in progress.
        ((**(observer as *const *const TraceStateObserverVtable)).on_trace_enabled)(observer);
    }
}

pub unsafe fn tracing_controller_remove_trace_state_observer_for_cxx(i0: usize, i1: usize) -> usize {
    TracingController::remove_trace_state_observer(i0 as *mut TracingController, i1 as *mut TraceStateObserver);
    0
}

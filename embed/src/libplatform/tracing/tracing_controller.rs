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
    TracingController::construct(rt::this(Ptr::new(i0 as *mut TracingController)));
    0
}

pub unsafe fn tracing_controller_destroy_for_cxx(i0: usize) -> usize {
    TracingController::destroy(rt::this(Ptr::new(i0 as *mut TracingController)));
    0
}

pub unsafe fn tracing_controller_destroy_delete_for_cxx(i0: usize) -> usize {
    Ptr::new(i0 as *mut TracingController).destroy();
    rt::operator_delete(Ptr::new(i0 as *mut TracingController).cast::<rt::c_void>());
    0
}

pub unsafe fn tracing_controller_initialize_for_cxx(i0: usize, i1: usize) -> usize {
    TracingController::initialize(rt::this(Ptr::new(i0 as *mut TracingController)), Ptr::new(i1 as *mut TraceBuffer));
    0
}

pub unsafe fn tracing_controller_current_timestamp_microseconds_for_cxx(i0: usize) -> usize {
    let r = TracingController::current_timestamp_microseconds(rt::this(Ptr::new(i0 as *mut TracingController)));
    r as usize
}

pub unsafe fn tracing_controller_current_cpu_timestamp_microseconds_for_cxx(i0: usize) -> usize {
    let r = TracingController::current_cpu_timestamp_microseconds(rt::this(Ptr::new(i0 as *mut TracingController)));
    r as usize
}

impl TracingController {
    pub unsafe fn add_trace_event(
        &self,
        phase: i8,
        category_enabled_flag: Ptr<u8>,
        name: Ptr<i8>,
        scope: Ptr<i8>,
        id: usize,
        bind_id: usize,
        num_args: i32,
        arg_names: Ptr<Ptr<i8>>,
        arg_types: Ptr<u8>,
        arg_values: Ptr<usize>,
        arg_convertables: Ptr<unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>>,
        flags: u32,
    ) -> usize {
        let now_us: isize =
            ((*self.p().cast::<Ptr<TracingControllerVtable>>()).current_timestamp_microseconds)(self.p().raw());
        ((*self.p().cast::<Ptr<TracingControllerVtable>>()).add_trace_event_with_timestamp)(
            self.p().raw(),
            phase,
            category_enabled_flag.raw(),
            name.raw(),
            scope.raw(),
            id,
            bind_id,
            num_args,
            arg_names.raw(),
            arg_types.raw(),
            arg_values.raw(),
            arg_convertables.raw(),
            flags,
            now_us,
        )
    }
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
        rt::this(Ptr::new(i0 as *mut TracingController)),
        i1 as i8,
        Ptr::new(i2 as *mut u8),
        Ptr::new(i3 as *mut i8),
        Ptr::new(i4 as *mut i8),
        i5 as usize,
        s0 as usize,
        s1 as i32,
        Ptr::new(s2 as *mut Ptr<i8>),
        Ptr::new(s3 as *mut u8),
        Ptr::new(s4 as *mut usize),
        Ptr::new(s5 as *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>),
        s6 as u32,
    );
    r as usize
}

impl TracingController {
    pub unsafe fn add_trace_event_with_timestamp(
        &self,
        phase: i8,
        category_enabled_flag: Ptr<u8>,
        name: Ptr<i8>,
        scope: Ptr<i8>,
        id: usize,
        bind_id: usize,
        num_args: i32,
        arg_names: Ptr<Ptr<i8>>,
        arg_types: Ptr<u8>,
        arg_values: Ptr<usize>,
        arg_convertables: Ptr<unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>>,
        flags: u32,
        timestamp: isize,
    ) -> usize {
        let cpu_now_us: isize =
            ((*self.p().cast::<Ptr<TracingControllerVtable>>()).current_cpu_timestamp_microseconds)(self.p().raw());
        let mut handle: usize = 0;
        if AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.recording, MEMORY_ORDER_ACQUIRE) {
            let object = self.trace_buffer.arrow();
            let trace_object =
                Ptr::new(((*object.cast::<Ptr<TraceBufferVtable>>()).add_trace_event)(object.raw(), handle.p().raw()));
            if !trace_object.is_null() {
                let _lock = rt::scoped(MutexGuard::new(self.mutex.get()));
                trace_object.initialize(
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
        handle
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
        rt::this(Ptr::new(i0 as *mut TracingController)),
        i1 as i8,
        Ptr::new(i2 as *mut u8),
        Ptr::new(i3 as *mut i8),
        Ptr::new(i4 as *mut i8),
        i5 as usize,
        s0 as usize,
        s1 as i32,
        Ptr::new(s2 as *mut Ptr<i8>),
        Ptr::new(s3 as *mut u8),
        Ptr::new(s4 as *mut usize),
        Ptr::new(s5 as *mut unique_ptr<ConvertableToTraceFormat, default_delete<ConvertableToTraceFormat>>),
        s6 as u32,
        s7 as isize,
    );
    r as usize
}

impl TracingController {
    pub unsafe fn update_trace_event_duration(&self, category_enabled_flag: Ptr<u8>, name: Ptr<i8>, handle: usize) {
        let now_us: isize =
            ((*self.p().cast::<Ptr<TracingControllerVtable>>()).current_timestamp_microseconds)(self.p().raw());
        let cpu_now_us: isize =
            ((*self.p().cast::<Ptr<TracingControllerVtable>>()).current_cpu_timestamp_microseconds)(self.p().raw());
        let object = self.trace_buffer.arrow();
        let trace_object =
            Ptr::new(((*object.cast::<Ptr<TraceBufferVtable>>()).get_event_by_handle)(object.raw(), handle));
        if trace_object.is_null() {
            return;
        }
        trace_object.update_duration(now_us, cpu_now_us);
    }
}

pub unsafe fn tracing_controller_update_trace_event_duration_for_cxx(
    i0: usize,
    i1: usize,
    i2: usize,
    i3: usize,
) -> usize {
    TracingController::update_trace_event_duration(
        rt::this(Ptr::new(i0 as *mut TracingController)),
        Ptr::new(i1 as *mut u8),
        Ptr::new(i2 as *mut i8),
        i3 as usize,
    );
    0
}

pub unsafe fn tracing_controller_get_category_group_name_for_cxx(i0: usize) -> usize {
    let r = TracingController::get_category_group_name(Ptr::new(i0 as *mut u8));
    r.raw() as usize
}

impl TracingController {
    pub unsafe fn start_tracing(&self, trace_config: Ptr<TraceConfig>) {
        self.trace_config.reset::<(), (), (), ()>(trace_config);
        AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::store(&self.recording, true, MEMORY_ORDER_RELEASE);
        rt::scoped!(UnorderedSetTraceStateObserver, observers_copy = UnorderedSetTraceStateObserver::new());
        {
            let _lock = rt::scoped(MutexGuard::new(self.mutex.get()));
            self.update_category_group_enabled_flags();
            observers_copy.assign(self.observers.p());
        }
        let begin = observers_copy.begin_mut();
        let end = observers_copy.end_mut();
        while ne_hash_const_iterator(begin, end) {
            let o = *begin.deref();
            ((*o.cast::<Ptr<TraceStateObserverVtable>>()).on_trace_enabled)(o.raw());
            begin.inc();
        }
    }
}

pub unsafe fn tracing_controller_start_tracing_for_cxx(i0: usize, i1: usize) -> usize {
    TracingController::start_tracing(
        rt::this(Ptr::new(i0 as *mut TracingController)),
        Ptr::new(i1 as *mut TraceConfig),
    );
    0
}

impl TracingController {
    pub unsafe fn stop_tracing(&self) {
        let mut expected = true;
        if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::compare_exchange_strong(
            &self.recording,
            expected.p(),
            false,
            MEMORY_ORDER_SEQ_CST,
        ) {
            return;
        }
        self.update_category_group_enabled_flags();
        rt::scoped!(UnorderedSetTraceStateObserver, observers_copy = UnorderedSetTraceStateObserver::new());
        {
            let _lock = rt::scoped(MutexGuard::new(self.mutex.get()));
            observers_copy.assign(self.observers.p());
        }
        let begin = observers_copy.begin_mut();
        let end = observers_copy.end_mut();
        while ne_hash_const_iterator(begin, end) {
            let o = *begin.deref();
            ((*o.cast::<Ptr<TraceStateObserverVtable>>()).on_trace_disabled)(o.raw());
            begin.inc();
        }
        let _lock = rt::scoped(MutexGuard::new(self.mutex.get()));
        let object = self.trace_buffer.arrow();
        ((*object.cast::<Ptr<TraceBufferVtable>>()).flush)(object.raw());
    }
}

pub unsafe fn tracing_controller_stop_tracing_for_cxx(i0: usize) -> usize {
    TracingController::stop_tracing(rt::this(Ptr::new(i0 as *mut TracingController)));
    0
}

pub unsafe fn tracing_controller_update_category_group_enabled_flag_for_cxx(i0: usize, i1: usize) -> usize {
    TracingController::update_category_group_enabled_flag(
        rt::this(Ptr::new(i0 as *mut TracingController)),
        i1 as usize,
    );
    0
}

pub unsafe fn tracing_controller_update_category_group_enabled_flags_for_cxx(i0: usize) -> usize {
    TracingController::update_category_group_enabled_flags(rt::this(Ptr::new(i0 as *mut TracingController)));
    0
}

pub unsafe fn tracing_controller_get_category_group_enabled_for_cxx(i0: usize, i1: usize) -> usize {
    let r = TracingController::get_category_group_enabled(
        rt::this(Ptr::new(i0 as *mut TracingController)),
        Ptr::new(i1 as *mut i8),
    );
    r.raw() as usize
}

impl TracingController {
    pub unsafe fn add_trace_state_observer(&self, observer: Ptr<TraceStateObserver>) {
        {
            let _lock = rt::scoped(MutexGuard::new(self.mutex.get()));
            self.observers.insert_copy(observer.p());
            if !AtomicBaseFalse::<bool, __cxx_atomic_base_impl<bool>>::load(&self.recording, MEMORY_ORDER_ACQUIRE) {
                return;
            }
        }
        // Fire the observer if recording is already in progress.
        ((*observer.cast::<Ptr<TraceStateObserverVtable>>()).on_trace_enabled)(observer.raw());
    }
}

pub unsafe fn tracing_controller_add_trace_state_observer_for_cxx(i0: usize, i1: usize) -> usize {
    TracingController::add_trace_state_observer(
        rt::this(Ptr::new(i0 as *mut TracingController)),
        Ptr::new(i1 as *mut TraceStateObserver),
    );
    0
}

pub unsafe fn tracing_controller_remove_trace_state_observer_for_cxx(i0: usize, i1: usize) -> usize {
    TracingController::remove_trace_state_observer(
        rt::this(Ptr::new(i0 as *mut TracingController)),
        Ptr::new(i1 as *mut TraceStateObserver),
    );
    0
}

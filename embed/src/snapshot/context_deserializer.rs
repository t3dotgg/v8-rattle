// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/context-deserializer.cc, src/snapshot/context-deserializer.h
// What libv8.so has in another form than src/snapshot/context_deserializer.rs, or alone.

use super::*;
use crate::include::v8_platform::TracingControllerVtable;

impl ContextDeserializer {
    pub unsafe fn deserialize_context(
        isolate: *mut Isolate,
        data: *const SnapshotData,
        context_index: usize,
        can_rehash: bool,
        global_proxy: DirectHandle<JSGlobalProxy>,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
    ) -> MaybeDirectHandle<Context> {
        let mut trace_event_unique_category_group_enabled =
            acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC22.p()) as usize as *const u8;
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = ((**(object as *const *const TracingControllerVtable))
                .get_category_group_enabled)(
                object, c"v8".as_ptr()
            );
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC22.p(),
                trace_event_unique_category_group_enabled as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"V8.DeserializeContext".as_ptr(),
                std::ptr::null::<i8>(),
                NO_ID,
                NO_ID,
                0,
            );
            ScopedTracer::initialize(
                &raw mut trace_event_unique_tracer,
                trace_event_unique_category_group_enabled,
                c"V8.DeserializeContext".as_ptr(),
                h,
            );
        }
        let mut timer = ElapsedTimer::new();
        if V8_FLAGS.profile_deserialization.to_bool() {
            ElapsedTimer::start(&raw mut timer);
        }
        rt::object!(
            histogram_timer = NestedTimedHistogramScope::construct(
                Counters::snapshot_deserialize_context(Isolate::counters(isolate)),
                std::ptr::null_mut::<Isolate>()
            )
        );
        rt::object!(d = Self::construct(isolate, data, can_rehash));
        let maybe_result = Self::deserialize(d, isolate, global_proxy, embedder_fields_deserializer);
        if V8_FLAGS.profile_deserialization.to_bool() {
            // ATTENTION: The Memory.json benchmark greps for this exact output. Do not
            // change it without also updating Memory.json.
            let bytes = SnapshotData::raw_data(data).size() as i32;
            let ms = TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            print_f(
                c"[Deserializing context #%zu (%d bytes) took %0.3f ms]\n".as_ptr(),
                rt::va!(context_index, bytes, ms),
            );
        }
        let mut result = DirectHandle::<Object>::new();
        if !maybe_result.to_handle(&raw mut result) {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(cast::<DirectHandle<Object>, DirectHandle<Context>, Context, Object>(
            result,
        ))
    }
}

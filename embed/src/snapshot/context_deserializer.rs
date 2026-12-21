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
        isolate: Ptr<Isolate>,
        data: Ptr<SnapshotData>,
        context_index: usize,
        can_rehash: bool,
        global_proxy: DirectHandle<JSGlobalProxy>,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
    ) -> MaybeDirectHandle<Context> {
        let mut trace_event_unique_category_group_enabled =
            Ptr::new(acquire_load_isize(TRACE_EVENT_UNIQUE_ATOMIC23.p().raw()) as usize as *mut u8);
        if trace_event_unique_category_group_enabled.is_null() {
            let object = TraceEventHelper::get_tracing_controller();
            trace_event_unique_category_group_enabled = Ptr::new(((*object.cast::<Ptr<TracingControllerVtable>>())
                .get_category_group_enabled)(
                object.raw(), c"v8".as_ptr()
            ));
            release_store_isize(
                TRACE_EVENT_UNIQUE_ATOMIC23.p().raw(),
                trace_event_unique_category_group_enabled.raw() as usize as isize,
            );
        }
        rt::scoped!(ScopedTracer, trace_event_unique_tracer = ScopedTracer::new());
        if (relaxed_load_i8(trace_event_unique_category_group_enabled.raw() as *const i8) as i32
            & (ENABLED_FOR_RECORDING_CATEGORY_GROUP_ENABLED_FLAGS as i32
                | ENABLED_FOR_EVENT_CALLBACK_CATEGORY_GROUP_ENABLED_FLAGS as i32))
            != 0
        {
            let h = add_trace_event(
                b'X' as i8,
                trace_event_unique_category_group_enabled,
                c"V8.DeserializeContext".p(),
                Ptr::null(),
                NO_ID,
                NO_ID,
                0,
            );
            trace_event_unique_tracer.initialize(
                trace_event_unique_category_group_enabled,
                c"V8.DeserializeContext".p(),
                h,
            );
        }
        let timer = ElapsedTimer::new();
        if V8_FLAGS.profile_deserialization.to_value() {
            timer.start();
        }
        rt::object!(
            histogram_timer =
                NestedTimedHistogramScope::construct(isolate.counters().snapshot_deserialize_context(), Ptr::null())
        );
        rt::object!(d = Self::construct(isolate, data, can_rehash));
        let maybe_result = d.deserialize(isolate, global_proxy, embedder_fields_deserializer);
        if V8_FLAGS.profile_deserialization.to_value() {
            // ATTENTION: The Memory.json benchmark greps for this exact output. Do not
            // change it without also updating Memory.json.
            let bytes = data.raw_data().size() as i32;
            let ms = timer.elapsed().in_milliseconds_f();
            printf(c"[Deserializing context #%zu (%d bytes) took %0.3f ms]\n".p(), rt::va!(context_index, bytes, ms));
        }
        let mut result = DirectHandle::<Object, Handle<Object>>::new();
        if !maybe_result.to_handle_direct_handle_ptr(result.p()) {
            return MaybeDirectHandle::new();
        }
        MaybeDirectHandle::from_direct_handle(cast::<Context, Object, _, DirectHandle<Context>>(result))
    }
}

impl ContextDeserializer {
    pub unsafe fn deserialize_embedder_fields(
        &self,
        context: DirectHandle<NativeContext>,
        embedder_fields_deserializer: DeserializeEmbedderFieldsCallback,
    ) {
        if !self.source().has_more() || self.source().peek() != SerializerDeserializer::EMBEDDER_FIELDS_DATA {
            return;
        }
        // Consume `EMBEDDER_FIELDS_DATA`.
        self.source().get();
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(self.isolate()));
        rt::object!(no_compile = DisallowCompilation::construct_with_isolate(self.isolate()));
        // Buffer is reused across various deserializations. We always copy N bytes
        // into the backing and pass that N bytes to the embedder via StartupData.
        rt::scoped!(PlainBuffer, buffer = PlainBuffer::new());
        let mut code = self.source().get() as i32;
        while code != SerializerDeserializer::SYNCHRONIZE as i32 {
            {
                let _scope = rt::scoped(HandleScope::new(self.isolate()));
                let heap_object =
                    <DirectHandle<HeapObject>>::from_handle(cast::<HeapObject, HeapObject, _, Handle_2<HeapObject>>(
                        self.get_back_referenced_object(),
                    ));
                let index = self.source().get_uint30() as i32;
                let size = self.source().get_uint30() as i32;
                buffer.ensure_capacity(size as usize);
                self.source().copy_raw(buffer.data().cast(), size as usize);
                if is_js_object_heap_object(heap_object.deref_heap_object()) {
                    let obj = cast::<JSObject, HeapObject, _, DirectHandle<JSObject>>(heap_object);
                    let callback = embedder_fields_deserializer.js_object_callback;
                    rt::known(callback.callback)(
                        rt::same_bytes(Utils::to_local_js_object(obj)),
                        index,
                        rt::same_bytes(StartupData { data: buffer.data(), raw_size: size }),
                        callback.data.raw(),
                    );
                } else {
                    let callback = embedder_fields_deserializer.context_callback;
                    rt::known(callback.callback)(
                        rt::same_bytes(Utils::to_local_native_context(context)),
                        index,
                        rt::same_bytes(StartupData { data: buffer.data(), raw_size: size }),
                        callback.data.raw(),
                    );
                }
            }
            code = self.source().get() as i32;
        }
    }

    pub unsafe fn deserialize_api_wrapper_fields(&self, api_wrapper_callback: Ptr<DeserializeAPIWrapperCallback>) {
        if !self.source().has_more() || self.source().peek() != SerializerDeserializer::API_WRAPPER_FIELDS_DATA {
            return;
        }
        // Consume `API_WRAPPER_FIELDS_DATA`.
        self.source().get();
        rt::object!(no_js = DisallowJavascriptExecution::construct_with_isolate(self.isolate()));
        rt::object!(no_compile = DisallowCompilation::construct_with_isolate(self.isolate()));
        // Buffer is reused across various deserializations. We always copy N bytes
        // into the backing and pass that N bytes to the embedder via StartupData.
        rt::scoped!(PlainBuffer, buffer = PlainBuffer::new());
        // The block for `API_WRAPPER_FIELDS_DATA` consists of consecutive `kNewObject`
        // blocks that are in the end terminated with a `SYNCHRONIZE`.
        let mut code = self.source().get() as i32;
        while code != SerializerDeserializer::SYNCHRONIZE as i32 {
            {
                let _scope = rt::scoped(HandleScope::new(self.isolate()));
                let js_object =
                    <DirectHandle<JSObject>>::from_handle(cast::<JSObject, HeapObject, _, Handle_2<JSObject>>(
                        self.get_back_referenced_object(),
                    ));
                let size = self.source().get_uint30() as i32;
                buffer.ensure_capacity(size as usize);
                self.source().copy_raw(buffer.data().cast(), size as usize);
                rt::known(api_wrapper_callback.callback)(
                    rt::same_bytes(Utils::to_local_js_object(js_object)),
                    rt::same_bytes(StartupData { data: buffer.data(), raw_size: size }),
                    api_wrapper_callback.data.raw(),
                );
            }
            code = self.source().get() as i32;
        }
    }
}

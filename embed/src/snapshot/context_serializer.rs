// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/context-serializer.cc, src/snapshot/context-serializer.h
// What libv8.so has in another form than src/snapshot/context_serializer.rs, or alone.

use super::*;

pub unsafe fn internal_field_serialize_wrapper(
    index: i32,
    field_is_nullptr: bool,
    user_callback: SerializeInternalFieldsCallback,
    api_obj: Local<Object>,
) -> StartupData {
    // If no serializer is provided and the field was empty, we
    // serialize it by default to nullptr.
    if user_callback.callback.is_none() && field_is_nullptr {
        return StartupData { data: Ptr::null(), raw_size: 0 };
    }
    rt::same_bytes(rt::known(user_callback.callback)(rt::same_bytes(api_obj), index, user_callback.data.raw()))
}

pub unsafe fn context_data_serialize_wrapper(
    index: i32,
    field_is_nullptr: bool,
    user_callback: SerializeContextDataCallback,
    api_obj: Local<v8_context::Context>,
) -> StartupData {
    // For compatibility, we do not require all non-null context pointer
    // fields to be serialized by a proper user callback. Instead, if no
    // user callback is provided, we serialize it verbatim, which was
    // the old behavior before we introduce context data callbacks.
    if user_callback.callback.is_none() {
        return StartupData { data: Ptr::null(), raw_size: 0 };
    }
    rt::same_bytes(rt::known(user_callback.callback)(rt::same_bytes(api_obj), index, user_callback.data.raw()))
}

impl ContextSerializer {
    /// For JS API wrapper objects we serialize embedder-controled data for each
    /// object.
    pub unsafe fn serialize_api_wrapper_fields(&self, js_object: DirectHandle<JSObject>) {
        let cpp_heap_pointer = CppHeapObjectWrapper::from_js_object(js_object.deref())
            .get_cpp_heap_wrappable(IsolateForPointerCompression::new(self.isolate()), ANY_CPP_HEAP_POINTER);
        let callback_data = self.serialize_embedder_fields.api_wrapper_callback.p();
        if callback_data.callback.is_none() && cpp_heap_pointer.is_null() {
            // No need to serialize anything as empty handles or handles pointing to
            // null objects will be preserved.
            return;
        }
        let data: StartupData = rt::same_bytes(rt::known(callback_data.callback)(
            rt::same_bytes(Utils::to_local_js_object(js_object)),
            cpp_heap_pointer.raw(),
            callback_data.data.raw(),
        ));
        if data_is_empty(data) {
            return;
        }
        let reference = self.reference_map().lookup_reference(js_object.deref().base);
        self.api_wrapper_sink.put(SerializerDeserializer::NEW_OBJECT, c"api wrapper field holder".p());
        self.api_wrapper_sink.put_uint30(reference.back_ref_index(), c"BackRefIndex".p());
        self.api_wrapper_sink.put_uint30(data.raw_size as u32, c"api wrapper raw field data size".p());
        self.api_wrapper_sink.put_raw(data.data.cast(), data.raw_size as usize, c"api wrapper raw field data".p());
    }
}

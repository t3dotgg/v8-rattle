// Copyright 2016 the V8 project authors. All rights reserved.
// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/snapshot/serializer-inl.h, src/snapshot/serializer.cc, src/snapshot/serializer.h
// What libv8.so has in another form than src/snapshot/serializer.rs, or alone.

use super::*;
use crate::include::v8_primitive::{ExternalOneByteStringResourceVtable, ExternalStringResourceVtable};

impl SerializerObjectSerializer {
    pub unsafe fn serialize_external_string_as_sequential_string(this: *mut Self) {
        // Instead of serializing this as an external string, we serialize
        // an imaginary sequential string with the same content.
        let string = DirectHandle::<ExternalString>::from_handle(cast::<
            Handle<HeapObject>,
            Handle<ExternalString>,
            ExternalString,
            HeapObject,
        >((*this).object));
        let length = String::length(string.arrow().arrow().arrow() as *const String);
        let one_byte = is_external_one_byte_string_heap_object((*this).object.deref_heap_object());
        let content: *const u8 = if one_byte {
            let ext_resource = ExternalOneByteString::resource(
                cast::<
                    DirectHandle<ExternalString>,
                    DirectHandle<ExternalOneByteString>,
                    ExternalOneByteString,
                    ExternalString,
                >(string)
                .arrow()
                .arrow()
                .arrow(),
            );
            let _cmp = cmp_eq_impl_u32(
                length,
                ((**(ext_resource as *const *const ExternalOneByteStringResourceVtable)).length)(ext_resource),
            );
            rt::check!(_cmp, v8_fatal, c"length == ext_resource->length()");
            ((**(ext_resource as *const *const ExternalOneByteStringResourceVtable)).data)(ext_resource) as *const u8
        } else {
            let ext_resource = ExternalTwoByteString::resource(
                cast::<
                    DirectHandle<ExternalString>,
                    DirectHandle<ExternalTwoByteString>,
                    ExternalTwoByteString,
                    ExternalString,
                >(string)
                .arrow()
                .arrow()
                .arrow(),
            );
            let _cmp = cmp_eq_impl_u32(
                length,
                ((**(ext_resource as *const *const ExternalStringResourceVtable)).length)(ext_resource),
            );
            rt::check!(_cmp, v8_fatal, c"length == ext_resource->length()");
            ((**(ext_resource as *const *const ExternalStringResourceVtable)).data)(ext_resource) as *const u8
        };
        Self::serialize_string_as_sequential_string(this, one_byte, length, content);
    }
}

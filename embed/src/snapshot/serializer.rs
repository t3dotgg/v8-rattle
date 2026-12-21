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
    pub unsafe fn serialize_external_string_as_sequential_string(&self) {
        // Instead of serializing this as an external string, we serialize
        // an imaginary sequential string with the same content.
        let string =
            <DirectHandle<ExternalString>>::from_handle(
                cast::<ExternalString, HeapObject, _, Handle_2<ExternalString>>(self.object),
            );
        let length = string.length();
        let one_byte = is_external_one_byte_string_heap_object(self.object.deref_heap_object());
        let content: Ptr<u8> = if one_byte {
            let ext_resource =
                cast::<ExternalOneByteString, ExternalString, _, DirectHandle<ExternalOneByteString>>(string)
                    .resource();
            let _cmp = length as usize
                == ((*ext_resource.cast::<Ptr<ExternalOneByteStringResourceVtable>>()).length)(ext_resource.raw());
            rt::check!(_cmp, v8_fatal, c"length == ext_resource->length()");
            Ptr::new(((*ext_resource.cast::<Ptr<ExternalOneByteStringResourceVtable>>()).data)(ext_resource.raw())
                as *mut u8)
        } else {
            let ext_resource =
                cast::<ExternalTwoByteString, ExternalString, _, DirectHandle<ExternalTwoByteString>>(string)
                    .resource();
            let _cmp = length as usize
                == ((*ext_resource.cast::<Ptr<ExternalStringResourceVtable>>()).length)(ext_resource.raw());
            rt::check!(_cmp, v8_fatal, c"length == ext_resource->length()");
            Ptr::new(((*ext_resource.cast::<Ptr<ExternalStringResourceVtable>>()).data)(ext_resource.raw()) as *mut u8)
        };
        self.serialize_string_as_sequential_string(one_byte, length, content);
    }
}

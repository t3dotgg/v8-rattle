// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/discriminated-union.h

use crate::src::base::template_utils::{
    index_of_type_v_0a18, index_of_type_v_2344, index_of_type_v_cf80, index_of_type_v_d5de, index_of_type_v_e662,
    index_of_type_v_f184, index_of_type_v_ff0f,
};
use crate::src::maglev::maglev_ir::{
    DeoptFrame_BuiltinContinuationFrameData, DeoptFrame_ConstructInvokeStubFrameData, DeoptFrame_FrameType,
    DeoptFrame_InlinedArgumentsFrameData, DeoptFrame_InterpretedFrameData,
};
use crate::src::snapshot::serializer_deserializer::{
    SerializerDeserializer_EncodedCppHeapPointer, SerializerDeserializer_EncodedExternalPointer,
    SerializerDeserializer_EncodedJSDispatchEntry, SerializerDeserializer_ExternalReferenceKind,
};

// A variant-like discriminated union type, which takes a discriminating enum
// and a set of types. The enum must have as many elements as the number of
// types, with each enum value corresponding to one type in the set.
//
// Example usage:
//
//     enum class FooType {
//       kBar,
//       kBaz
//     }
//     class Bar { ... };
//     class Baz { ... };
//
//     // FooType::kBar and FooType::kBaz match Bar and Baz, respectively.
//     DiscriminatedUnion<FooType, Bar, Baz> union;
//
//     switch (union.tag()) {
//       case FooType::kBar:
//         return process_bar(union.get<FooType::kBar>);
//       case FooType::kBaz:
//         return process_baz(union.get<FooType::kBaz>);
//     }
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DiscriminatedUnion_f0d8 {
    pub data_: [i8; 7],
    pub tag_: u8,
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct DiscriminatedUnion_FrameType_93eb {
    pub data_: [i8; 48],
    pub tag_: u8,
}

impl DiscriminatedUnion_f0d8 {
    // Construct with known type.
    #[inline]
    pub unsafe fn ctor_EncodedCppHeapPointer(this: *mut Self, data: SerializerDeserializer_EncodedCppHeapPointer) {
        let index: usize = index_of_type_v_0a18;
        (*this).tag_ = index as u8;
        rt::new_at(&raw mut (*this).data_ as *mut SerializerDeserializer_EncodedCppHeapPointer, data);
    }

    #[inline]
    pub unsafe fn ctor_EncodedExternalPointer(this: *mut Self, data: SerializerDeserializer_EncodedExternalPointer) {
        let index: usize = index_of_type_v_d5de;
        (*this).tag_ = index as u8;
        rt::new_at(&raw mut (*this).data_ as *mut SerializerDeserializer_EncodedExternalPointer, data);
    }

    #[inline]
    pub unsafe fn ctor_EncodedJSDispatchEntry(this: *mut Self, data: SerializerDeserializer_EncodedJSDispatchEntry) {
        let index: usize = index_of_type_v_f184;
        (*this).tag_ = index as u8;
        rt::new_at(&raw mut (*this).data_ as *mut SerializerDeserializer_EncodedJSDispatchEntry, data);
    }
}

impl DiscriminatedUnion_FrameType_93eb {
    #[inline]
    pub unsafe fn ctor_BuiltinContinuationFrameData(
        this: *mut Self,
        data: *mut DeoptFrame_BuiltinContinuationFrameData,
    ) {
        let index: usize = index_of_type_v_e662;
        (*this).tag_ = index as u8;
        rt::new_at(&raw mut (*this).data_ as *mut DeoptFrame_BuiltinContinuationFrameData, *data);
    }

    #[inline]
    pub unsafe fn ctor_ConstructInvokeStubFrameData(
        this: *mut Self,
        data: *mut DeoptFrame_ConstructInvokeStubFrameData,
    ) {
        let index: usize = index_of_type_v_ff0f;
        (*this).tag_ = index as u8;
        rt::new_at(&raw mut (*this).data_ as *mut DeoptFrame_ConstructInvokeStubFrameData, *data);
    }

    #[inline]
    pub unsafe fn ctor_InlinedArgumentsFrameData(this: *mut Self, data: *mut DeoptFrame_InlinedArgumentsFrameData) {
        let index: usize = index_of_type_v_2344;
        (*this).tag_ = index as u8;
        rt::new_at(&raw mut (*this).data_ as *mut DeoptFrame_InlinedArgumentsFrameData, *data);
    }

    #[inline]
    pub unsafe fn ctor_InterpretedFrameData(this: *mut Self, data: *mut DeoptFrame_InterpretedFrameData) {
        let index: usize = index_of_type_v_cf80;
        (*this).tag_ = index as u8;
        rt::new_at(&raw mut (*this).data_ as *mut DeoptFrame_InterpretedFrameData, *data);
    }
}

impl DiscriminatedUnion_f0d8 {
    #[inline]
    pub unsafe fn tag(self) -> SerializerDeserializer_ExternalReferenceKind { self.tag_ }
}

impl DiscriminatedUnion_FrameType_93eb {
    #[inline]
    pub unsafe fn tag(this: *const Self) -> DeoptFrame_FrameType { (*this).tag_ as DeoptFrame_FrameType }
}

impl DiscriminatedUnion_f0d8 {
    // Get union member by tag.
    #[inline]
    pub unsafe fn get_1(this: *mut Self) -> *mut SerializerDeserializer_EncodedCppHeapPointer {
        &raw mut (*this).data_ as *mut SerializerDeserializer_EncodedCppHeapPointer
    }

    #[inline]
    pub unsafe fn get_0(this: *mut Self) -> *mut SerializerDeserializer_EncodedExternalPointer {
        &raw mut (*this).data_ as *mut SerializerDeserializer_EncodedExternalPointer
    }

    #[inline]
    pub unsafe fn get_2(this: *mut Self) -> *mut SerializerDeserializer_EncodedJSDispatchEntry {
        &raw mut (*this).data_ as *mut SerializerDeserializer_EncodedJSDispatchEntry
    }
}

impl DiscriminatedUnion_FrameType_93eb {
    // Get union member by type.
    #[inline]
    pub unsafe fn get_BuiltinContinuationFrameData_const(
        this: *const Self,
    ) -> *const DeoptFrame_BuiltinContinuationFrameData {
        &raw const (*this).data_ as *const DeoptFrame_BuiltinContinuationFrameData
    }

    #[inline]
    pub unsafe fn get_ConstructInvokeStubFrameData_const(
        this: *const Self,
    ) -> *const DeoptFrame_ConstructInvokeStubFrameData {
        &raw const (*this).data_ as *const DeoptFrame_ConstructInvokeStubFrameData
    }

    #[inline]
    pub unsafe fn get_InlinedArgumentsFrameData_const(
        this: *const Self,
    ) -> *const DeoptFrame_InlinedArgumentsFrameData {
        &raw const (*this).data_ as *const DeoptFrame_InlinedArgumentsFrameData
    }

    #[inline]
    pub unsafe fn get_InterpretedFrameData_const(this: *const Self) -> *const DeoptFrame_InterpretedFrameData {
        &raw const (*this).data_ as *const DeoptFrame_InterpretedFrameData
    }

    // Get union member by type.
    #[inline]
    pub unsafe fn get_BuiltinContinuationFrameData(this: *mut Self) -> *mut DeoptFrame_BuiltinContinuationFrameData {
        &raw mut (*this).data_ as *mut DeoptFrame_BuiltinContinuationFrameData
    }

    #[inline]
    pub unsafe fn get_ConstructInvokeStubFrameData(this: *mut Self) -> *mut DeoptFrame_ConstructInvokeStubFrameData {
        &raw mut (*this).data_ as *mut DeoptFrame_ConstructInvokeStubFrameData
    }

    #[inline]
    pub unsafe fn get_InlinedArgumentsFrameData(this: *mut Self) -> *mut DeoptFrame_InlinedArgumentsFrameData {
        &raw mut (*this).data_ as *mut DeoptFrame_InlinedArgumentsFrameData
    }

    #[inline]
    pub unsafe fn get_InterpretedFrameData(this: *mut Self) -> *mut DeoptFrame_InterpretedFrameData {
        &raw mut (*this).data_ as *mut DeoptFrame_InterpretedFrameData
    }
}

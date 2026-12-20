// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/discriminated-union.h

use crate::src::maglev::maglev_ir::DeoptFrame_FrameType;
use crate::src::snapshot::serializer_deserializer::SerializerDeserializer_ExternalReferenceKind;

/// A variant-like discriminated union type, which takes a discriminating enum
/// and a set of types. The enum must have as many elements as the number of
/// types, with each enum value corresponding to one type in the set.
///
/// Example usage:
///
///     enum class FooType {
///       kBar,
///       kBaz
///     }
///     class Bar { ... };
///     class Baz { ... };
///
///     // FooType::kBar and FooType::kBaz match Bar and Baz, respectively.
///     DiscriminatedUnion<FooType, Bar, Baz> union;
///
///     switch (union.tag()) {
///       case FooType::kBar:
///         return process_bar(union.get<FooType::kBar>);
///       case FooType::kBaz:
///         return process_baz(union.get<FooType::kBaz>);
///     }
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
    /// Construct with known type.
    #[inline]
    pub unsafe fn ctor<T: Copy, const N: usize>(this: *mut Self, data: T) {
        let index = N;
        (*this).tag_ = index as u8;
        rt::new_at(&raw mut (*this).data_ as *mut T, data);
    }

    #[inline]
    pub unsafe fn tag(self) -> SerializerDeserializer_ExternalReferenceKind { self.tag_ }

    /// Get union member by tag.
    #[inline]
    pub unsafe fn get<T: Copy>(this: *mut Self) -> *mut T { &raw mut (*this).data_ as *mut T }
}

impl DiscriminatedUnion_FrameType_93eb {
    #[inline]
    pub unsafe fn ctor<T: Copy, const N: usize>(this: *mut Self, data: *mut T) {
        let index = N;
        (*this).tag_ = index as u8;
        rt::new_at(&raw mut (*this).data_ as *mut T, *data);
    }

    #[inline]
    pub unsafe fn tag(this: *const Self) -> DeoptFrame_FrameType { (*this).tag_ as DeoptFrame_FrameType }

    /// Get union member by type.
    #[inline]
    pub unsafe fn get_const<T: Copy>(this: *const Self) -> *const T { &raw const (*this).data_ as *const T }

    /// Get union member by type.
    #[inline]
    pub unsafe fn get<T: Copy>(this: *mut Self) -> *mut T { &raw mut (*this).data_ as *mut T }
}

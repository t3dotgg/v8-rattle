// Copyright 2023 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/base/discriminated-union.h

use crate::src::maglev::maglev_ir::FrameType;
use crate::src::snapshot::serializer_deserializer::ExternalReferenceKind;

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
pub struct DiscriminatedUnionExternalReferenceKind {
    pub data: [i8; 7],
    pub tag: u8,
}

#[repr(C, align(8))]
#[derive(Clone, Copy)]
pub struct DiscriminatedUnionFrameType {
    pub data: [i8; 48],
    pub tag: u8,
}

impl DiscriminatedUnionExternalReferenceKind {
    /// Construct with known type.
    #[inline]
    pub unsafe fn construct<T: Copy, const N: usize>(this: *mut Self, data: T) {
        let index = N;
        (*this).tag = index as u8;
        rt::new_at(&raw mut (*this).data as *mut T, data);
    }

    #[inline]
    pub unsafe fn tag(self) -> ExternalReferenceKind { ExternalReferenceKind::from_raw(self.tag) }

    /// Get union member by tag.
    #[inline]
    // DCHECK_EQ(tag, this->tag());
    pub unsafe fn get<T: Copy>(this: *mut Self) -> *mut T { &raw mut (*this).data as *mut T }
}

impl DiscriminatedUnionFrameType {
    #[inline]
    pub unsafe fn construct<T: Copy, const N: usize>(this: *mut Self, data: *mut T) {
        let index = N;
        (*this).tag = index as u8;
        rt::new_at(&raw mut (*this).data as *mut T, *data);
    }

    #[inline]
    pub unsafe fn tag(this: *const Self) -> FrameType { FrameType::from_raw((*this).tag as i32) }

    /// Get union member by type.
    #[inline]
    // DCHECK_EQ(static_cast<Tag>(index_of_type_v<T, Ts...>), this->tag());
    pub unsafe fn get<T: Copy>(this: *const Self) -> *const T { &raw const (*this).data as *const T }

    /// Get union member by type.
    #[inline]
    // DCHECK_EQ(static_cast<Tag>(index_of_type_v<T, Ts...>), this->tag());
    pub unsafe fn get_mut<T: Copy>(this: *mut Self) -> *mut T { &raw mut (*this).data as *mut T }
}

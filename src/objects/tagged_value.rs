// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged-value-inl.h, src/objects/tagged-value.h

use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::tagged::{TaggedObject, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::MaybeObject;

/// Almost same as Object but this one deals with in-heap and potentially
/// compressed representation of Objects and provide only limited functionality
/// which doesn't require decompression.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongTaggedValue {
    pub base: TaggedImpl<{ HeapObjectReferenceType::STRONG as i32 }, u32>,
}

impl StrongTaggedValue {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, u32>::new() } }
}

/// Almost same as Tagged<MaybeObject> but this one deals with in-heap and
/// potentially compressed representation of Objects and provide only limited
/// functionality which doesn't require decompression.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedValue {
    pub base: TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
}

impl TaggedValue {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::new() } }
}

impl StrongTaggedValue {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn with_o(o: TaggedObject) -> Self {
        Self {
            base: TaggedImpl::<{ HeapObjectReferenceType::STRONG as i32 }, u32>::with_ptr(
                V8HeapCompressionScheme::compress_object(o.base.ptr()),
            ),
        }
    }

    #[inline]
    pub unsafe fn to_object(isolate: *mut Isolate, object: Self) -> TaggedObject {
        TaggedObject::with_o(V8HeapCompressionScheme::decompress_tagged(object.base.ptr()))
    }
}

impl TaggedValue {
    #[inline]
    pub unsafe fn with_o(
        o: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) -> Self {
        Self {
            base: TaggedImpl::<{ HeapObjectReferenceType::WEAK as i32 }, u32>::with_ptr(
                V8HeapCompressionScheme::compress_any(o.base.ptr()),
            ),
        }
    }

    #[inline]
    pub unsafe fn to_maybe_object(
        isolate: *mut Isolate,
        object: Self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::with_ptr(
            V8HeapCompressionScheme::decompress_tagged(object.base.ptr()),
        )
    }
}

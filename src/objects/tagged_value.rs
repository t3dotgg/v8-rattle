// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged-value-inl.h, src/objects/tagged-value.h

use crate::src::common::ptr_compr::{MainCage, V8HeapCompressionSchemeImpl};
use crate::src::execution::isolate::Isolate;
use crate::src::objects::tagged::{Tagged_MaybeObject, Tagged_Object};
use crate::src::objects::tagged_impl::TaggedImpl;

impl StrongTaggedValue {
    // Include the non-inl header before the rest of the headers.

    #[inline]
    pub unsafe fn new_Tagged_Object(o: Tagged_Object) -> Self {
        Self {
            base: TaggedImpl::<1, u32>::new_T(V8HeapCompressionSchemeImpl::<MainCage>::CompressObject(o.base.ptr())),
        }
    }

    #[inline]
    pub unsafe fn ToObject(isolate: *mut Isolate, object: Self) -> Tagged_Object {
        Tagged_Object::new_usize(V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(
            object.base.ptr(),
        ))
    }
}

impl TaggedValue {
    #[inline]
    pub unsafe fn new_Tagged_MaybeObject(o: Tagged_MaybeObject) -> Self {
        Self { base: TaggedImpl::<0, u32>::new_T(V8HeapCompressionSchemeImpl::<MainCage>::CompressAny(o.base.ptr())) }
    }

    #[inline]
    pub unsafe fn ToMaybeObject(isolate: *mut Isolate, object: Self) -> Tagged_MaybeObject {
        Tagged_MaybeObject::internal_new_usize_ac83d(
            V8HeapCompressionSchemeImpl::<MainCage>::internal_DecompressTagged_u32_2e3ea(object.base.ptr()),
        )
    }
}

/// Almost same as Object but this one deals with in-heap and potentially
/// compressed representation of Objects and provide only limited functionality
/// which doesn't require decompression.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongTaggedValue {
    pub base: TaggedImpl<1, u32>,
}

impl StrongTaggedValue {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TaggedImpl::<1, u32>::internal_new_bac49() } }
}

/// Almost same as Tagged<MaybeObject> but this one deals with in-heap and
/// potentially compressed representation of Objects and provide only limited
/// functionality which doesn't require decompression.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedValue {
    pub base: TaggedImpl<0, u32>,
}

impl TaggedValue {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TaggedImpl::<0, u32>::internal_new_bac49() } }
}

// Copyright 2019 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/tagged-value-inl.h, src/objects/tagged-value.h

use crate::src::common::ptr_compr::V8HeapCompressionScheme;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::tagged::{Tagged_MaybeObject, Tagged_Object};
use crate::src::objects::tagged_impl::{TaggedImpl_0_u32, TaggedImpl_1_u32};

impl StrongTaggedValue {
    #[inline]
    pub unsafe fn new_Tagged_Object(o: Tagged_Object) -> Self {
        Self { base: TaggedImpl_1_u32::new_u32(V8HeapCompressionScheme::CompressObject(o.base.ptr())) }
    }

    #[inline]
    pub unsafe fn ToObject(isolate: *mut Isolate, object: Self) -> Tagged_Object {
        Tagged_Object::new_usize(V8HeapCompressionScheme::DecompressTagged(object.base.ptr()))
    }
}

impl TaggedValue {
    #[inline]
    pub unsafe fn new_Tagged_MaybeObject(o: Tagged_MaybeObject) -> Self {
        Self { base: TaggedImpl_0_u32::new_u32(V8HeapCompressionScheme::CompressAny(o.base.ptr())) }
    }

    #[inline]
    pub unsafe fn ToMaybeObject(isolate: *mut Isolate, object: Self) -> Tagged_MaybeObject {
        Tagged_MaybeObject::new_usize(V8HeapCompressionScheme::DecompressTagged(object.base.ptr()))
    }
}

// Almost same as Object but this one deals with in-heap and potentially
// compressed representation of Objects and provide only limited functionality
// which doesn't require decompression.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StrongTaggedValue {
    pub base: TaggedImpl_1_u32,
}

impl StrongTaggedValue {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TaggedImpl_1_u32::new() } }
}

// Almost same as Tagged<MaybeObject> but this one deals with in-heap and
// potentially compressed representation of Objects and provide only limited
// functionality which doesn't require decompression.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedValue {
    pub base: TaggedImpl_0_u32,
}

impl TaggedValue {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: TaggedImpl_0_u32::new() } }
}

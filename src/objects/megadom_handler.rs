// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/megadom-handler-inl.h, src/objects/megadom-handler.h

use crate::src::common::globals::{AcquireLoadTag, ReleaseStoreTag};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::Tagged_MaybeObject;
use crate::src::objects::tagged_field::TaggedMember_MaybeObject;

impl MegaDomHandler {
    #[inline]
    pub unsafe fn accessor(this: *const Self, p1: AcquireLoadTag) -> Tagged_MaybeObject {
        TaggedMember_MaybeObject::Acquire_Load(&raw const (*this).accessor_)
    }

    #[inline]
    pub unsafe fn set_accessor(
        this: *mut Self,
        value: Tagged_MaybeObject,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        TaggedMember_MaybeObject::Release_Store(&raw mut (*this).accessor_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn context(this: *const Self) -> Tagged_MaybeObject { (*this).context_.load() }

    #[inline]
    pub unsafe fn set_context(this: *mut Self, value: Tagged_MaybeObject, mode: WriteBarrierMode) {
        TaggedMember_MaybeObject::store(&raw mut (*this).context_, this as *mut HeapObject, value, mode);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MegaDomHandler {
    pub base: HeapObject,
    pub accessor_: TaggedMember_MaybeObject,
    pub context_: TaggedMember_MaybeObject,
}

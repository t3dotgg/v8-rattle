// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/megadom-handler-inl.h, src/objects/megadom-handler.h

use crate::src::common::globals::{AcquireLoadTag, HeapObjectReferenceType, ReleaseStoreTag};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::TaggedUnion;
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::MaybeObject;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MegaDomHandler {
    pub base: HeapObject,
    pub accessor: TaggedMember<MaybeObject>,
    pub context: TaggedMember<MaybeObject>,
}

impl MegaDomHandler {
    #[inline]
    pub unsafe fn accessor(
        this: *const Self,
        p1: AcquireLoadTag,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        <TaggedMember<MaybeObject>>::acquire_load::<
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        >(&raw const (*this).accessor)
    }

    #[inline]
    pub unsafe fn set_accessor(
        this: *mut Self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<MaybeObject>>::release_store::<
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        >(&raw mut (*this).accessor, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn context(
        this: *const Self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        (*this).context.load_4()
    }

    #[inline]
    pub unsafe fn set_context(
        this: *mut Self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<MaybeObject>>::store_heap_object_ptr_3(
            &raw mut (*this).context,
            this as *mut HeapObject,
            value,
            mode,
        );
    }
}

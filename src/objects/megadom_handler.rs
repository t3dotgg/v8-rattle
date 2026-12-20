// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/megadom-handler-inl.h, src/objects/megadom-handler.h

use crate::src::common::globals::{AcquireLoadTag, ReleaseStoreTag};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::TaggedMaybeObject;
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::union::UnionHeapObject;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MegaDomHandler {
    pub base: HeapObject,
    pub accessor: TaggedMember<UnionHeapObject>,
    pub context: TaggedMember<UnionHeapObject>,
}

impl MegaDomHandler {
    #[inline]
    pub unsafe fn accessor(this: *const Self, p1: AcquireLoadTag) -> TaggedMaybeObject {
        <TaggedMember<UnionHeapObject>>::acquire_load::<TaggedMaybeObject>(&raw const (*this).accessor)
    }

    #[inline]
    pub unsafe fn set_accessor(this: *mut Self, value: TaggedMaybeObject, p2: ReleaseStoreTag, mode: WriteBarrierMode) {
        <TaggedMember<UnionHeapObject>>::release_store::<TaggedMaybeObject>(
            &raw mut (*this).accessor,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn context(this: *const Self) -> TaggedMaybeObject { (*this).context.load_4() }

    #[inline]
    pub unsafe fn set_context(this: *mut Self, value: TaggedMaybeObject, mode: WriteBarrierMode) {
        <TaggedMember<UnionHeapObject>>::store_heap_object_ptr_3(
            &raw mut (*this).context,
            this as *mut HeapObject,
            value,
            mode,
        );
    }
}

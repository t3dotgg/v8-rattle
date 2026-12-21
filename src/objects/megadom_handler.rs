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
use rt::{Place as _, Text as _};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MegaDomHandler {
    pub base: HeapObject,
    pub accessor: TaggedMember<MaybeObject>,
    pub context: TaggedMember<MaybeObject>,
}

rt::derives!(MegaDomHandler, base: HeapObject);

impl MegaDomHandler {
    #[inline]
    pub unsafe fn accessor(
        &self,
        p1: AcquireLoadTag,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        self.accessor
            .acquire_load::<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>()
    }

    #[inline]
    pub unsafe fn set_accessor(
        &self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        self.accessor.release_store(self.p().cast(), value, mode);
    }

    #[inline]
    pub unsafe fn context(
        &self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        self.context.load_4()
    }

    #[inline]
    pub unsafe fn set_context(
        &self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        self.context.store_heap_object_ptr_3(self.p().cast(), value, mode);
    }
}

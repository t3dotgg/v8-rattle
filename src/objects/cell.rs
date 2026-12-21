// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/cell-inl.h, src/objects/cell.h

use crate::src::common::globals::{HeapObjectReferenceType, RELAXED_LOAD, RelaxedLoadTag};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::{TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::MaybeObject;
use rt::{Place as _, Ptr, Text as _};
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged::TaggedClearedWeakValue;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cell {
    pub base: HeapObject,
    pub maybe_value: TaggedMember<MaybeObject>,
}

rt::derives!(Cell, base: HeapObject);

impl Cell {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>) {
        HeapObject::construct(self, witness.roots().cell_map());
        self.maybe_value.construct_from_read_only::<_, TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>(witness.roots().undefined_value());
    }

    #[inline]
    pub unsafe fn construct_with_value(&self, witness: Ptr<AllocationWitness>, value: TaggedSmi) {
        HeapObject::construct(self, witness.roots().cell_map());
        self.maybe_value.construct::<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>(value);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn construct_with_value_cleared_weak_value(
        &self,
        witness: Ptr<AllocationWitness>,
        value: TaggedClearedWeakValue,
    ) {
        HeapObject::construct(self, witness.roots().cell_map());
        self.maybe_value.construct_from_cleared_weak_value(value);
    }

    /// [maybe_value]: field containing a possibly weak reference to an object.
    #[inline]
    pub unsafe fn maybe_value(
        &self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        self.maybe_value.load_4()
    }

    #[inline]
    pub unsafe fn maybe_value_with_relaxed_load_tag(
        &self,
        p1: RelaxedLoadTag,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        self.maybe_value
            .relaxed_load::<TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>>()
    }

    #[inline]
    pub unsafe fn set_maybe_value(
        &self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        self.maybe_value.store_heap_object_ptr_3(self.p().cast(), value, mode);
    }

    /// These strong accessors are for the cases when a Cell is known to contain
    /// only Objects.
    #[inline]
    pub unsafe fn value(&self) -> TaggedObject {
        let v = self.maybe_value();
        // DCHECK(v.is_object());
        v.get_heap_object_or_smi()
    }

    #[inline]
    pub unsafe fn value_with_relaxed_load_tag(&self, p1: RelaxedLoadTag) -> TaggedObject {
        let v = self.maybe_value_with_relaxed_load_tag(RELAXED_LOAD);
        // DCHECK(v.is_object());
        v.get_heap_object_or_smi()
    }

    #[inline]
    pub unsafe fn set_value(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.set_maybe_value(TaggedUnion::from_tagged_object(value), mode);
    }
}

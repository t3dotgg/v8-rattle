// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/cell-inl.h, src/objects/cell.h

use crate::src::common::globals::{HeapObjectReferenceType, RELAXED_LOAD, RelaxedLoadTag};
use crate::src::heap::factory_base::{Construct, ConstructWithIndex};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::tagged::{TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::union::MaybeObject;
#[cfg(not(feature = "libv8.so"))]
use crate::src::objects::tagged::TaggedClearedWeakValue;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cell {
    pub base: HeapObject,
    pub maybe_value: TaggedMember<MaybeObject>,
}

impl Cell {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness) {
        HeapObject::construct(this as *mut HeapObject, AllocationWitness::roots(witness).cell_map());
        <TaggedMember<MaybeObject>>::construct_from_read_only::<
            Undefined,
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        >(&raw mut (*this).maybe_value, AllocationWitness::roots(witness).undefined_value());
    }
}

rt::forward!(Cell as Construct: construct(this: *mut Self, witness: *const AllocationWitness) = Self::construct);

impl Cell {
    #[inline]
    pub unsafe fn construct_with_value(this: *mut Self, witness: *const AllocationWitness, value: TaggedSmi) {
        HeapObject::construct(this as *mut HeapObject, AllocationWitness::roots(witness).cell_map());
        <TaggedMember<MaybeObject>>::construct::<TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>(
            &raw mut (*this).maybe_value,
            value,
        );
    }
}

rt::forward!(Cell as ConstructWithIndex<TaggedSmi>: construct(this: *mut Self, witness: *const AllocationWitness, value: TaggedSmi) = Self::construct_with_value);

impl Cell {
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn construct_with_value_cleared_weak_value(
        this: *mut Self,
        witness: *const AllocationWitness,
        value: TaggedClearedWeakValue,
    ) {
        HeapObject::construct(this as *mut HeapObject, AllocationWitness::roots(witness).cell_map());
        <TaggedMember<MaybeObject>>::construct_from_cleared_weak_value(&raw mut (*this).maybe_value, value);
    }

    /// [maybe_value]: field containing a possibly weak reference to an object.
    #[inline]
    pub unsafe fn maybe_value(
        this: *const Self,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        (*this).maybe_value.load_4()
    }

    #[inline]
    pub unsafe fn maybe_value_with_relaxed_load_tag(
        this: *const Self,
        p1: RelaxedLoadTag,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        <TaggedMember<MaybeObject>>::relaxed_load::<
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        >(&raw const (*this).maybe_value)
    }

    #[inline]
    pub unsafe fn set_maybe_value(
        this: *mut Self,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<MaybeObject>>::store_heap_object_ptr_3(
            &raw mut (*this).maybe_value,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    /// These strong accessors are for the cases when a Cell is known to contain
    /// only Objects.
    #[inline]
    pub unsafe fn value(this: *const Self) -> TaggedObject {
        let v = Self::maybe_value(this);
        v.base.get_heap_object_or_smi_weak()
    }

    #[inline]
    pub unsafe fn value_with_relaxed_load_tag(this: *const Self, p1: RelaxedLoadTag) -> TaggedObject {
        let v = Self::maybe_value_with_relaxed_load_tag(this, RELAXED_LOAD);
        v.base.get_heap_object_or_smi_weak()
    }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        Self::set_maybe_value(
            this,
            TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_object(
                value,
            ),
            mode,
        );
    }
}

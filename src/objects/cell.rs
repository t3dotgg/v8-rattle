// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/cell-inl.h, src/objects/cell.h

use crate::src::common::globals::{RelaxedLoadTag, kRelaxedLoad};
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::objects::WriteBarrierMode;
use crate::src::objects::tagged::{Tagged_ClearedWeakValue, Tagged_MaybeObject, Tagged_Object, Tagged_Smi};
use crate::src::objects::tagged_field::TaggedMember_MaybeObject;

impl Cell {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness) {
        HeapObject::ctor(this as *mut HeapObject, AllocationWitness::roots(witness).cell_map());
        TaggedMember_MaybeObject::ctor_Undefined(
            &raw mut (*this).maybe_value_,
            AllocationWitness::roots(witness).undefined_value(),
        );
    }

    #[inline]
    pub unsafe fn ctor_Tagged_Smi(this: *mut Self, witness: *const AllocationWitness, value: Tagged_Smi) {
        HeapObject::ctor(this as *mut HeapObject, AllocationWitness::roots(witness).cell_map());
        TaggedMember_MaybeObject::ctor(&raw mut (*this).maybe_value_, value);
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn ctor_Tagged_ClearedWeakValue(
        this: *mut Self,
        witness: *const AllocationWitness,
        value: Tagged_ClearedWeakValue,
    ) {
        HeapObject::ctor(this as *mut HeapObject, AllocationWitness::roots(witness).cell_map());
        TaggedMember_MaybeObject::ctor_Tagged_ClearedWeakValue(&raw mut (*this).maybe_value_, value);
    }

    #[inline]
    pub unsafe fn maybe_value(this: *const Self) -> Tagged_MaybeObject { (*this).maybe_value_.load() }

    #[inline]
    pub unsafe fn maybe_value_RelaxedLoadTag(this: *const Self, p1: RelaxedLoadTag) -> Tagged_MaybeObject {
        TaggedMember_MaybeObject::Relaxed_Load(&raw const (*this).maybe_value_)
    }

    #[inline]
    pub unsafe fn set_maybe_value(this: *mut Self, value: Tagged_MaybeObject, mode: WriteBarrierMode) {
        TaggedMember_MaybeObject::store(&raw mut (*this).maybe_value_, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn value(this: *const Self) -> Tagged_Object {
        let v = Self::maybe_value(this);
        v.base.GetHeapObjectOrSmi()
    }

    #[inline]
    pub unsafe fn value_RelaxedLoadTag(this: *const Self, p1: RelaxedLoadTag) -> Tagged_Object {
        let v = Self::maybe_value_RelaxedLoadTag(this, kRelaxedLoad);
        v.base.GetHeapObjectOrSmi()
    }

    #[inline]
    pub unsafe fn set_value(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        Self::set_maybe_value(this, Tagged_MaybeObject::new_Object(value), mode);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Cell {
    pub base: HeapObject,
    pub maybe_value_: TaggedMember_MaybeObject,
}

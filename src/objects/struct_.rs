// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/struct-inl.h, src/objects/struct.h

use crate::src::common::globals::{AcquireLoadTag, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{ACCESSOR_GETTER, AccessorComponent, Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball::Null;
use crate::src::objects::oddball_predicates::IsNull;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged_Object, Tagged_ReadOnly_Map, Tagged_Smi, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::TaggedMember;
use rt::offset_of;

impl Struct {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn ctor(this: *mut Self, map: Tagged_ReadOnly_Map) { HeapObject::ctor(this as *mut HeapObject, map); }
}

impl Tuple2 {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        value1: Tagged_Object,
        value2: Tagged_Object,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).tuple2_map());
        <TaggedMember<Object>>::ctor_AllocationWitness_ref_Tagged_Object(&raw mut (*this).value1_, witness, value1);
        <TaggedMember<Object>>::ctor_AllocationWitness_ref_Tagged_Object(&raw mut (*this).value2_, witness, value2);
    }

    #[inline]
    pub unsafe fn ctor_RelaxedStoreTag(
        this: *mut Self,
        witness: *const AllocationWitness,
        value1: Tagged_Object,
        value2: Tagged_Object,
        tag: RelaxedStoreTag,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).tuple2_map());
        <TaggedMember<Object>>::ctor_AllocationWitness_ref_Tagged_Object_RelaxedStor(
            &raw mut (*this).value1_,
            witness,
            value1,
            tag,
        );
        <TaggedMember<Object>>::ctor_AllocationWitness_ref_Tagged_Object_RelaxedStor(
            &raw mut (*this).value2_,
            witness,
            value2,
            tag,
        );
    }

    #[inline]
    pub unsafe fn value1(this: *const Self) -> Tagged_Object { (*this).value1_.internal_load_const_8fdac() }

    #[inline]
    pub unsafe fn value1_RelaxedLoadTag(this: *const Self, p1: RelaxedLoadTag) -> Tagged_Object {
        <TaggedMember<Object>>::internal_Relaxed_Load_const_40312(&raw const (*this).value1_)
    }

    #[inline]
    pub unsafe fn value1_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> Tagged_Object {
        <TaggedMember<Object>>::internal_Acquire_Load_const_917a3(&raw const (*this).value1_)
    }

    #[inline]
    pub unsafe fn set_value1(this: *mut Self, value: Tagged_Object, p2: ReleaseStoreTag, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::Release_Store_Tagged_Object(
            &raw mut (*this).value1_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn value2(this: *const Self) -> Tagged_Object { (*this).value2_.internal_load_const_8fdac() }

    #[inline]
    pub unsafe fn value2_RelaxedLoadTag(this: *const Self, p1: RelaxedLoadTag) -> Tagged_Object {
        <TaggedMember<Object>>::internal_Relaxed_Load_const_40312(&raw const (*this).value2_)
    }

    #[inline]
    pub unsafe fn set_value2(this: *mut Self, value: Tagged_Object, p2: RelaxedStoreTag, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::Relaxed_Store_Tagged_Object(
            &raw mut (*this).value2_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

impl AccessorPair {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).accessor_pair_map());
        <TaggedMember<Object>>::internal_ctor_T_77_39d19::<Null>(
            &raw mut (*this).getter_,
            AllocationWitness::roots(witness).null_value(),
        );
        <TaggedMember<Object>>::internal_ctor_T_77_39d19::<Null>(
            &raw mut (*this).setter_,
            AllocationWitness::roots(witness).null_value(),
        );
    }

    #[inline]
    pub unsafe fn get(this: *mut Self, component: AccessorComponent) -> Tagged_Object {
        if component == ACCESSOR_GETTER { Self::getter(this) } else { Self::setter(this) }
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, component: AccessorComponent, value: Tagged_Object, tag: ReleaseStoreTag) {
        if component == ACCESSOR_GETTER {
            Self::set_getter_ReleaseStoreTag(this, value, tag, UPDATE_WRITE_BARRIER);
        } else {
            Self::set_setter_ReleaseStoreTag(this, value, tag, UPDATE_WRITE_BARRIER);
        }
    }

    #[inline]
    pub unsafe fn getter(this: *const Self) -> Tagged_Object { (*this).getter_.internal_load_const_8fdac() }

    #[inline]
    pub unsafe fn set_getter(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_Tagged_Object(&raw mut (*this).getter_, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn getter_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> Tagged_Object {
        <TaggedMember<Object>>::internal_Acquire_Load_const_917a3(&raw const (*this).getter_)
    }

    #[inline]
    pub unsafe fn set_getter_ReleaseStoreTag(
        this: *mut Self,
        value: Tagged_Object,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Object>>::Release_Store_Tagged_Object(
            &raw mut (*this).getter_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn setter(this: *const Self) -> Tagged_Object { (*this).setter_.internal_load_const_8fdac() }

    #[inline]
    pub unsafe fn set_setter(this: *mut Self, value: Tagged_Object, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_Tagged_Object(&raw mut (*this).setter_, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn setter_AcquireLoadTag(this: *const Self, p1: AcquireLoadTag) -> Tagged_Object {
        <TaggedMember<Object>>::internal_Acquire_Load_const_917a3(&raw const (*this).setter_)
    }

    #[inline]
    pub unsafe fn set_setter_ReleaseStoreTag(
        this: *mut Self,
        value: Tagged_Object,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Object>>::Release_Store_Tagged_Object(
            &raw mut (*this).setter_,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    /// Set both components, skipping arguments which are a JavaScript null.
    #[inline]
    pub unsafe fn SetComponents(this: *mut Self, getter: Tagged_Object, setter: Tagged_Object) {
        if !IsNull(getter) {
            Self::set_getter(this, getter, UPDATE_WRITE_BARRIER);
        }
        if !IsNull(setter) {
            Self::set_setter(this, setter, UPDATE_WRITE_BARRIER);
        }
    }

    #[inline]
    pub unsafe fn Equals(this: *mut Self, getter_value: Tagged_Object, setter_value: Tagged_Object) -> bool {
        Self::getter(this).base.op_eq::<1>(getter_value.base) && Self::setter(this).base.op_eq::<1>(setter_value.base)
    }
}

impl ClassPositions {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, witness: *const AllocationWitness, start: i32, end: i32) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).class_positions_map());
        <TaggedMember<Smi>>::internal_ctor_Tagged_Smi_daa5d(&raw mut (*this).start_, Smi::FromInt(start));
        <TaggedMember<Smi>>::internal_ctor_Tagged_Smi_daa5d(&raw mut (*this).end_, Smi::FromInt(end));
    }

    #[inline]
    pub unsafe fn start(this: *const Self) -> i32 { (*this).start_.internal_load_const_f32e3().value() }

    #[inline]
    pub unsafe fn end(this: *const Self) -> i32 { (*this).end_.internal_load_const_f32e3().value() }
}

impl ForInEnumeratorHolder {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        witness: *const AllocationWitness,
        enum_cache_map: internal_Tagged_c3d49<Map>,
        named_keys: internal_Tagged_c3d49<FixedArray>,
        elements_length: Tagged_Smi,
        cache_length: Tagged_Smi,
    ) {
        Struct::ctor(this as *mut Struct, AllocationWitness::roots(witness).for_in_enumerator_holder_map());
        <TaggedMember<Map>>::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).enum_cache_map_,
            witness,
            enum_cache_map,
        );
        <TaggedMember<FixedArray>>::internal_ctor_AllocationWitness_ref_T_b078b(
            &raw mut (*this).named_keys_,
            witness,
            named_keys,
        );
        <TaggedMember<Smi>>::internal_ctor_Tagged_Smi_daa5d(&raw mut (*this).elements_length_, elements_length);
        <TaggedMember<Smi>>::internal_ctor_Tagged_Smi_daa5d(&raw mut (*this).cache_length_, cache_length);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Struct {
    pub base: HeapObject,
}

const _: () = assert!(size_of::<Struct>() == size_of::<HeapObject>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tuple2 {
    pub base: Struct,
    pub value1_: TaggedMember<Object>,
    pub value2_: TaggedMember<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorPair {
    pub base: Struct,
    pub getter_: TaggedMember<Object>,
    pub setter_: TaggedMember<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassPositions {
    pub base: Struct,
    pub start_: TaggedMember<Smi>,
    pub end_: TaggedMember<Smi>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInEnumeratorHolder {
    pub base: Struct,
    pub enum_cache_map_: TaggedMember<Map>,
    pub named_keys_: TaggedMember<FixedArray>,
    pub elements_length_: TaggedMember<Smi>,
    pub cache_length_: TaggedMember<Smi>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTraits_ForInEnumeratorHolder {
    pub _empty: u8,
}

impl ObjectTraits_ForInEnumeratorHolder {
    pub const kEnumCacheMapOffset: i32 = offset_of!(ForInEnumeratorHolder, enum_cache_map_) as i32;

    pub const kNamedKeysOffset: i32 = offset_of!(ForInEnumeratorHolder, named_keys_) as i32;

    pub const kElementsLengthOffset: i32 = offset_of!(ForInEnumeratorHolder, elements_length_) as i32;

    pub const kCacheLengthOffset: i32 = offset_of!(ForInEnumeratorHolder, cache_length_) as i32;
}

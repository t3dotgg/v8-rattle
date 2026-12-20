// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/struct-inl.h, src/objects/struct.h

use crate::src::common::globals::{AcquireLoadTag, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag};
use crate::src::objects::{api_callbacks, script};
use crate::src::objects::debug_objects::Construct;
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{AccessorComponent, Object, WriteBarrierMode};
use crate::src::objects::oddball::Null;
use crate::src::objects::oddball_predicates::is_null_object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedMapReadOnly, TaggedObject, TaggedSmi};
use crate::src::objects::tagged_field::TaggedMember;
use rt::offset_of;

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
    pub value1: TaggedMember<Object>,
    pub value2: TaggedMember<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorPair {
    pub base: Struct,
    pub getter: TaggedMember<Object>,
    pub setter: TaggedMember<Object>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassPositions {
    pub base: Struct,
    pub start: TaggedMember<Smi>,
    pub end: TaggedMember<Smi>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInEnumeratorHolder {
    pub base: Struct,
    pub enum_cache_map: TaggedMember<Map>,
    pub named_keys: TaggedMember<FixedArray>,
    pub elements_length: TaggedMember<Smi>,
    pub cache_length: TaggedMember<Smi>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTraitsForInEnumeratorHolder {
    pub _empty: u8,
}

impl ObjectTraitsForInEnumeratorHolder {
    pub const ENUM_CACHE_MAP_OFFSET: i32 = offset_of!(ForInEnumeratorHolder, enum_cache_map) as i32;

    pub const NAMED_KEYS_OFFSET: i32 = offset_of!(ForInEnumeratorHolder, named_keys) as i32;

    pub const ELEMENTS_LENGTH_OFFSET: i32 = offset_of!(ForInEnumeratorHolder, elements_length) as i32;

    pub const CACHE_LENGTH_OFFSET: i32 = offset_of!(ForInEnumeratorHolder, cache_length) as i32;
}

impl Struct {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(this: *mut Self, map: TaggedMapReadOnly) {
        HeapObject::construct(this as *mut HeapObject, map);
    }
}

impl Tuple2 {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        value1: TaggedObject,
        value2: TaggedObject,
    ) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).tuple2_map());
        <TaggedMember<Object>>::construct_with_witness::<TaggedObject>(&raw mut (*this).value1, witness, value1);
        <TaggedMember<Object>>::construct_with_witness::<TaggedObject>(&raw mut (*this).value2, witness, value2);
    }
}

impl Construct<TaggedObject, TaggedObject> for Tuple2 {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        value1: TaggedObject,
        value2: TaggedObject,
    ) {
        Tuple2::construct(this, witness, value1, value2)
    }
}

impl Tuple2 {
    #[inline]
    pub unsafe fn construct_with_tag(
        this: *mut Self,
        witness: *const AllocationWitness,
        value1: TaggedObject,
        value2: TaggedObject,
        tag: RelaxedStoreTag,
    ) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).tuple2_map());
        <TaggedMember<Object>>::construct_with_witness_object(&raw mut (*this).value1, witness, value1, tag);
        <TaggedMember<Object>>::construct_with_witness_object(&raw mut (*this).value2, witness, value2, tag);
    }
}

impl script::Construct<TaggedObject, TaggedObject, RelaxedStoreTag> for Tuple2 {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        value1: TaggedObject,
        value2: TaggedObject,
        tag: RelaxedStoreTag,
    ) {
        Tuple2::construct_with_tag(this, witness, value1, value2, tag)
    }
}

impl Tuple2 {
    #[inline]
    pub unsafe fn value1(this: *const Self) -> TaggedObject { (*this).value1.load_object() }

    #[inline]
    pub unsafe fn value1_with_relaxed_load_tag(this: *const Self, p1: RelaxedLoadTag) -> TaggedObject {
        <TaggedMember<Object>>::relaxed_load::<TaggedObject>(&raw const (*this).value1)
    }

    #[inline]
    pub unsafe fn value1_with_acquire_load_tag(this: *const Self, p1: AcquireLoadTag) -> TaggedObject {
        <TaggedMember<Object>>::acquire_load::<TaggedObject>(&raw const (*this).value1)
    }

    #[inline]
    pub unsafe fn set_value1(this: *mut Self, value: TaggedObject, p2: ReleaseStoreTag, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::release_store::<TaggedObject>(
            &raw mut (*this).value1,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn value2(this: *const Self) -> TaggedObject { (*this).value2.load_object() }

    #[inline]
    pub unsafe fn value2_with_relaxed_load_tag(this: *const Self, p1: RelaxedLoadTag) -> TaggedObject {
        <TaggedMember<Object>>::relaxed_load::<TaggedObject>(&raw const (*this).value2)
    }

    #[inline]
    pub unsafe fn set_value2(this: *mut Self, value: TaggedObject, p2: RelaxedStoreTag, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::relaxed_store::<TaggedObject>(
            &raw mut (*this).value2,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }
}

impl AccessorPair {
    #[inline]
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).accessor_pair_map());
        <TaggedMember<Object>>::construct_from_read_only_2::<Null>(
            &raw mut (*this).getter,
            AllocationWitness::roots(witness).null_value(),
        );
        <TaggedMember<Object>>::construct_from_read_only_2::<Null>(
            &raw mut (*this).setter,
            AllocationWitness::roots(witness).null_value(),
        );
    }
}

impl api_callbacks::Construct for AccessorPair {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, witness: *const AllocationWitness) { AccessorPair::construct(this, witness) }
}

impl AccessorPair {
    #[inline]
    pub unsafe fn get(this: *mut Self, component: AccessorComponent) -> TaggedObject {
        if matches!(component, AccessorComponent::ACCESSOR_GETTER) { Self::getter(this) } else { Self::setter(this) }
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, component: AccessorComponent, value: TaggedObject, tag: ReleaseStoreTag) {
        if matches!(component, AccessorComponent::ACCESSOR_GETTER) {
            Self::set_getter_release_store_tag(this, value, tag, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else {
            Self::set_setter_release_store_tag(this, value, tag, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
    }

    #[inline]
    pub unsafe fn getter(this: *const Self) -> TaggedObject { (*this).getter.load_object() }

    #[inline]
    pub unsafe fn set_getter(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_object(&raw mut (*this).getter, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn getter_with_acquire_load_tag(this: *const Self, p1: AcquireLoadTag) -> TaggedObject {
        <TaggedMember<Object>>::acquire_load::<TaggedObject>(&raw const (*this).getter)
    }

    #[inline]
    pub unsafe fn set_getter_release_store_tag(
        this: *mut Self,
        value: TaggedObject,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Object>>::release_store::<TaggedObject>(
            &raw mut (*this).getter,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn setter(this: *const Self) -> TaggedObject { (*this).setter.load_object() }

    #[inline]
    pub unsafe fn set_setter(this: *mut Self, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::store_object(&raw mut (*this).setter, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn setter_with_acquire_load_tag(this: *const Self, p1: AcquireLoadTag) -> TaggedObject {
        <TaggedMember<Object>>::acquire_load::<TaggedObject>(&raw const (*this).setter)
    }

    #[inline]
    pub unsafe fn set_setter_release_store_tag(
        this: *mut Self,
        value: TaggedObject,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        <TaggedMember<Object>>::release_store::<TaggedObject>(
            &raw mut (*this).setter,
            &raw mut (*this).base.base,
            value,
            mode,
        );
    }

    /// Set both components, skipping arguments which are a JavaScript null.
    #[inline]
    pub unsafe fn set_components(this: *mut Self, getter: TaggedObject, setter: TaggedObject) {
        if !is_null_object(getter) {
            Self::set_getter(this, getter, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        if !is_null_object(setter) {
            Self::set_setter(this, setter, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
    }

    #[inline]
    pub unsafe fn equals(this: *mut Self, getter_value: TaggedObject, setter_value: TaggedObject) -> bool {
        Self::getter(this).base.eq(getter_value.base) && Self::setter(this).base.eq(setter_value.base)
    }
}

impl ClassPositions {
    #[inline]
    pub unsafe fn construct(this: *mut Self, witness: *const AllocationWitness, start: i32, end: i32) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).class_positions_map());
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).start, Smi::from_int(start));
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).end, Smi::from_int(end));
    }

    #[inline]
    pub unsafe fn start(this: *const Self) -> i32 { (*this).start.load_smi().value() }

    #[inline]
    pub unsafe fn end(this: *const Self) -> i32 { (*this).end.load_smi().value() }
}

impl ForInEnumeratorHolder {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        enum_cache_map: Tagged<Map>,
        named_keys: Tagged<FixedArray>,
        elements_length: TaggedSmi,
        cache_length: TaggedSmi,
    ) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).for_in_enumerator_holder_map());
        <TaggedMember<Map>>::construct_with_witness::<Tagged<Map>>(
            &raw mut (*this).enum_cache_map,
            witness,
            enum_cache_map,
        );
        <TaggedMember<FixedArray>>::construct_with_witness::<Tagged<FixedArray>>(
            &raw mut (*this).named_keys,
            witness,
            named_keys,
        );
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).elements_length, elements_length);
        <TaggedMember<Smi>>::construct_from_smi(&raw mut (*this).cache_length, cache_length);
    }
}

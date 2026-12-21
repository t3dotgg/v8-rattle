// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/struct-inl.h, src/objects/struct.h

use crate::src::common::globals::{AcquireLoadTag, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag};
use crate::src::objects::fixed_array::FixedArray;
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
use crate::src::objects::map::Map;
use crate::src::objects::objects::{AccessorComponent, Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::is_null_object;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedObject, TaggedReadOnly, TaggedSmi};
use crate::src::objects::tagged_field::TaggedMember;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Struct {
    pub base: HeapObject,
}

rt::derives!(Struct, base: HeapObject);

const _: () = assert!(size_of::<Struct>() == size_of::<HeapObject>());

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tuple2 {
    pub base: Struct,
    pub value1: TaggedMember<Object>,
    pub value2: TaggedMember<Object>,
}

rt::derives!(Tuple2, base: Struct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccessorPair {
    pub base: Struct,
    pub getter: TaggedMember<Object>,
    pub setter: TaggedMember<Object>,
}

rt::derives!(AccessorPair, base: Struct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassPositions {
    pub base: Struct,
    pub start: TaggedMember<Smi>,
    pub end: TaggedMember<Smi>,
}

rt::derives!(ClassPositions, base: Struct);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInEnumeratorHolder {
    pub base: Struct,
    pub enum_cache_map: TaggedMember<Map>,
    pub named_keys: TaggedMember<FixedArray>,
    pub elements_length: TaggedMember<Smi>,
    pub cache_length: TaggedMember<Smi>,
}

rt::derives!(ForInEnumeratorHolder, base: Struct);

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
    pub unsafe fn construct(&self, map: TaggedReadOnly<ReadOnly<Map>, Tagged<Map>>) {
        HeapObject::construct(self, map);
    }
}

impl Tuple2 {
    #[inline]
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>, value1: TaggedObject, value2: TaggedObject) {
        Struct::construct(self, witness.roots().tuple2_map());
        self.value1.construct_with_witness(witness, value1);
        self.value2.construct_with_witness(witness, value2);
    }

    #[inline]
    pub unsafe fn construct_with_tag(
        &self,
        witness: Ptr<AllocationWitness>,
        value1: TaggedObject,
        value2: TaggedObject,
        tag: RelaxedStoreTag,
    ) {
        Struct::construct(self, witness.roots().tuple2_map());
        self.value1.construct_with_witness_object(witness, value1, tag);
        self.value2.construct_with_witness_object(witness, value2, tag);
    }

    #[inline]
    pub unsafe fn value1(&self) -> TaggedObject { self.value1.load_object() }

    #[inline]
    pub unsafe fn value1_with_relaxed_load_tag(&self, p1: RelaxedLoadTag) -> TaggedObject {
        self.value1.relaxed_load::<TaggedObject>()
    }

    #[inline]
    pub unsafe fn value1_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> TaggedObject {
        self.value1.acquire_load::<TaggedObject>()
    }

    #[inline]
    pub unsafe fn set_value1(&self, value: TaggedObject, p2: ReleaseStoreTag, mode: WriteBarrierMode) {
        self.value1.release_store(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn value2(&self) -> TaggedObject { self.value2.load_object() }

    #[inline]
    pub unsafe fn value2_with_relaxed_load_tag(&self, p1: RelaxedLoadTag) -> TaggedObject {
        self.value2.relaxed_load::<TaggedObject>()
    }

    #[inline]
    pub unsafe fn set_value2(&self, value: TaggedObject, p2: RelaxedStoreTag, mode: WriteBarrierMode) {
        self.value2.relaxed_store(self.base.base.p(), value, mode);
    }
}

impl AccessorPair {
    #[inline]
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>) {
        Struct::construct(self, witness.roots().accessor_pair_map());
        self.getter.construct_from_read_only_2(witness.roots().null_value());
        self.setter.construct_from_read_only_2(witness.roots().null_value());
    }

    #[inline]
    pub unsafe fn get(&self, component: AccessorComponent) -> TaggedObject {
        if matches!(component, AccessorComponent::ACCESSOR_GETTER) { self.getter() } else { self.setter() }
    }

    #[inline]
    pub unsafe fn set(&self, component: AccessorComponent, value: TaggedObject, tag: ReleaseStoreTag) {
        if matches!(component, AccessorComponent::ACCESSOR_GETTER) {
            self.set_getter_release_store_tag(value, tag, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        } else {
            self.set_setter_release_store_tag(value, tag, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
    }

    #[inline]
    pub unsafe fn getter(&self) -> TaggedObject { self.getter.load_object() }

    #[inline]
    pub unsafe fn set_getter(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.getter.store_object(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn getter_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> TaggedObject {
        self.getter.acquire_load::<TaggedObject>()
    }

    #[inline]
    pub unsafe fn set_getter_release_store_tag(
        &self,
        value: TaggedObject,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        self.getter.release_store(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn setter(&self) -> TaggedObject { self.setter.load_object() }

    #[inline]
    pub unsafe fn set_setter(&self, value: TaggedObject, mode: WriteBarrierMode) {
        self.setter.store_object(self.base.base.p(), value, mode);
    }

    #[inline]
    pub unsafe fn setter_with_acquire_load_tag(&self, p1: AcquireLoadTag) -> TaggedObject {
        self.setter.acquire_load::<TaggedObject>()
    }

    #[inline]
    pub unsafe fn set_setter_release_store_tag(
        &self,
        value: TaggedObject,
        p2: ReleaseStoreTag,
        mode: WriteBarrierMode,
    ) {
        self.setter.release_store(self.base.base.p(), value, mode);
    }

    /// Set both components, skipping arguments which are a JavaScript null.
    #[inline]
    pub unsafe fn set_components(&self, getter: TaggedObject, setter: TaggedObject) {
        if !is_null_object(getter) {
            self.set_getter(getter, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
        if !is_null_object(setter) {
            self.set_setter(setter, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        }
    }

    #[inline]
    pub unsafe fn equals(&self, getter_value: TaggedObject, setter_value: TaggedObject) -> bool {
        self.getter().eq(getter_value.base) && self.setter().eq(setter_value.base)
    }
}

impl ClassPositions {
    #[inline]
    pub unsafe fn construct(&self, witness: Ptr<AllocationWitness>, start: i32, end: i32) {
        Struct::construct(self, witness.roots().class_positions_map());
        self.start.construct_from_smi(Smi::from_int(start));
        self.end.construct_from_smi(Smi::from_int(end));
    }

    #[inline]
    pub unsafe fn start(&self) -> i32 { self.start.load_smi().value() }

    #[inline]
    pub unsafe fn end(&self) -> i32 { self.end.load_smi().value() }
}

impl ForInEnumeratorHolder {
    #[inline]
    pub unsafe fn construct(
        &self,
        witness: Ptr<AllocationWitness>,
        enum_cache_map: Tagged<Map>,
        named_keys: Tagged<FixedArray>,
        elements_length: TaggedSmi,
        cache_length: TaggedSmi,
    ) {
        Struct::construct(self, witness.roots().for_in_enumerator_holder_map());
        self.enum_cache_map.construct_with_witness(witness, enum_cache_map);
        self.named_keys.construct_with_witness(witness, named_keys);
        self.elements_length.construct_from_smi(elements_length);
        self.cache_length.construct_from_smi(cache_length);
    }
}

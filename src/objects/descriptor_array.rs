// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/descriptor-array-inl.h, src/objects/descriptor-array.h

use crate::lib::atomic::{
    AtomicBaseTrue, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __atomic_base,
    __cxx_atomic_base_impl, atomic,
};
use crate::src::base::logging::v8_fatal;
use crate::src::common::globals::{
    HeapObjectReferenceType, RELAXED_LOAD, RELAXED_STORE, RelaxedLoadTag, RelaxedStoreTag, ReleaseStoreTag, TAGGED_SIZE,
};
use rt::offset_of;
#[cfg(feature = "metagen")]
use crate::src::objects::lookup_table::LookupTable;
#[cfg(feature = "v8")]
use crate::lib::atomic::AtomicDescriptorArrayFlags;
#[cfg(feature = "v8")]
use crate::src::base::bit_field::BitField;
#[cfg(feature = "v8")]
use crate::src::codegen::code_stub_assembler::OffsetOfDataStart_2;
#[cfg(feature = "v8")]
use crate::src::copies::base::logging::{cmp_eq_impl_internal_index, cmp_lt_impl_lhs_i16};
#[cfg(feature = "v8")]
use crate::src::execution::isolate::Isolate;
#[cfg(feature = "v8")]
use crate::src::heap::factory_base::ConstructWithInternal;
#[cfg(feature = "v8")]
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
#[cfg(feature = "v8")]
use crate::src::objects::casting::{cast, unchecked_cast_union};
#[cfg(feature = "v8")]
use crate::src::objects::compressed_slots::CompressedObjectSlot;
#[cfg(feature = "v8")]
use crate::src::objects::field_type::FieldType;
#[cfg(feature = "v8")]
use crate::src::objects::fixed_array::FixedArray;
#[cfg(feature = "v8")]
use crate::src::objects::heap_object::{AllocationWitness, HeapObject};
#[cfg(feature = "v8")]
use crate::src::objects::internal_index::InternalIndex;
#[cfg(feature = "v8")]
use crate::src::objects::lookup_cache::DescriptorLookupCache;
#[cfg(feature = "v8")]
use crate::src::objects::map::Map;
#[cfg(feature = "v8")]
use crate::src::objects::name::Name;
#[cfg(feature = "v8")]
use crate::src::objects::objects::{Object, WriteBarrierMode};
#[cfg(feature = "v8")]
use crate::src::objects::oddball::Undefined;
#[cfg(feature = "v8")]
use crate::src::objects::oddball_predicates::is_undefined;
#[cfg(feature = "v8")]
use crate::src::objects::property::Descriptor;
#[cfg(feature = "v8")]
use crate::src::objects::property_details::PropertyDetails;
#[cfg(feature = "v8")]
use crate::src::objects::smi::Smi;
#[cfg(feature = "v8")]
use crate::src::objects::struct_::Struct;
#[cfg(feature = "v8")]
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion};
#[cfg(feature = "v8")]
use crate::src::objects::tagged_field::TaggedMember;
#[cfg(feature = "v8")]
use crate::src::objects::tagged_impl::TaggedImpl;
#[cfg(feature = "v8")]
use crate::src::objects::union::{MaybeObject, Union, UnionStringMap};
#[cfg(feature = "v8")]
#[cfg(not(feature = "libv8.so"))]
use crate::src::codegen::code_stub_assembler::ToKeyIndex;

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumCache {
    pub base: Struct,
    pub keys: TaggedMember<FixedArray>,
    pub indices: TaggedMember<FixedArray>,
}

#[cfg(feature = "metagen")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorLookupTable {
    pub base: LookupTable,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArray {
    pub base: HeapObject,
    pub number_of_all_descriptors: atomic<u16, AtomicBaseTrue<u16>>,
    pub number_of_descriptors: atomic<u16, AtomicBaseTrue<u16>>,
    pub flags: AtomicDescriptorArrayFlags,
    pub enum_cache: TaggedMember<EnumCache>,
    pub flexible_array_member_data: [DescriptorArrayEntry; 0],
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FastIterableState {
    /// Descriptors are JSON fast iterable, iff all of the following conditions
    /// are met:
    /// - No key is a symbol.
    /// - All keys are enumberable.
    /// - All keys are one-byte and don't contain any character that requires
    ///   escaping.
    /// - All properties are located in field.
    JsonFast = 0,
    JsonSlow = 1,
    Unknown = 3,
}

#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayFlags {
    pub base: BitFieldGroup<DescriptorArrayFlags, u32>,
}

#[cfg(feature = "v8")]
impl DescriptorArrayFlags {
    #[inline]
    pub unsafe fn fast_iterable(self) -> FastIterableState { self.base.get::<FastIterableState, 0, 2, 0, 0, 0, 0>() }

    #[inline]
    pub unsafe fn with_fast_iterable(self, value: FastIterableState) -> Self {
        self.base.with::<FastIterableState, 0, 2, { <BitField<FastIterableState, 0, 2>>::MASK_FAST_ITERABLE_STATE }, 0, 0, 0, 0>(value)
    }
}

/// A single descriptor tuple (key, details, value). The three fields occupy
/// three adjacent tagged slots, matching the Entry{Key,Details,Value}Offset
/// constants above. `key` and `details` are always strong after
/// initialization but may be `Undefined` in unused / slack entries;
/// `value` may hold a weak reference to a Map. See the custom
/// BodyDescriptor for GC iteration.
#[cfg(feature = "v8")]
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorArrayEntry {
    pub key: TaggedMember<Union<Name, Undefined>>,
    pub details: TaggedMember<Union<Smi, Undefined>>,
    pub value: TaggedMember<UnionStringMap>,
}

#[cfg(feature = "v8")]
impl DescriptorArray {
    /// Do linear search for small arrays, and for searches in the background
    /// thread.
    pub const MAX_ELEMENTS_FOR_LINEAR_SEARCH: i32 = 32;
}

impl FastIterableState {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if !matches!(number, 0..=1 | 3) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[cfg(feature = "v8")]
impl DescriptorArrayFlags {
    #[inline]
    pub unsafe fn from_u32(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: BitFieldGroup::<Self, u32>::new() } }
}

#[cfg(feature = "v8")]
impl DescriptorArray {
    /// Constant for denoting key was not found.
    pub const NOT_FOUND: i32 = -1;

    /// Layout of descriptor.
    /// Naming is consistent with Dictionary classes for easy templating.
    pub const ENTRY_KEY_INDEX: i32 = 0;

    pub const ENTRY_DETAILS_INDEX: i32 = 1;

    pub const ENTRY_VALUE_INDEX: i32 = 2;

    pub const ENTRY_SIZE: i32 = 3;

    pub const ENTRY_KEY_OFFSET: i32 = Self::ENTRY_KEY_INDEX * TAGGED_SIZE;

    pub const ENTRY_DETAILS_OFFSET: i32 = Self::ENTRY_DETAILS_INDEX * TAGGED_SIZE;

    pub const ENTRY_VALUE_OFFSET: i32 = Self::ENTRY_VALUE_INDEX * TAGGED_SIZE;

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn to_details_index(descriptor_number: i32) -> i32 {
        descriptor_number.wrapping_mul(Self::ENTRY_SIZE).wrapping_add(Self::ENTRY_DETAILS_INDEX)
    }

    /// Conversion from descriptor number to array indices.
    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn to_key_index(descriptor_number: i32) -> i32 {
        descriptor_number.wrapping_mul(Self::ENTRY_SIZE) + Self::ENTRY_KEY_INDEX
    }

    #[cfg(feature = "builtins")]
    #[inline]
    pub unsafe fn to_value_index(descriptor_number: i32) -> i32 {
        descriptor_number.wrapping_mul(Self::ENTRY_SIZE).wrapping_add(Self::ENTRY_VALUE_INDEX)
    }

    #[inline]
    pub unsafe fn entries(this: *const Self) -> *const [DescriptorArrayEntry; 0] {
        &raw const (*this).flexible_array_member_data
    }

    #[inline]
    pub unsafe fn entries_mut(this: *mut Self) -> *mut [DescriptorArrayEntry; 0] {
        &raw mut (*this).flexible_array_member_data
    }
}

#[cfg(feature = "v8")]
rt::forward!(DescriptorArrayFlags as New<u32>: new(p1: u32) -> Self = Self::from_u32);
#[cfg(feature = "builtins")]
rt::forward!(DescriptorArray as ToKeyIndex: to_key_index(descriptor_number: i32) -> i32 = Self::to_key_index);
#[cfg(feature = "v8")]
rt::forward!(DescriptorArray as OffsetOfDataStart_2<DescriptorArray>: offset_of_data_start() -> i32 = Self::offset_of_data_start);

#[cfg(feature = "v8")]
const _: () = assert!(size_of::<DescriptorArrayEntry>() == (DescriptorArray::ENTRY_SIZE * TAGGED_SIZE) as usize);

#[cfg(feature = "v8")]
const _: () = assert!(offset_of!(DescriptorArrayEntry, key) == DescriptorArray::ENTRY_KEY_OFFSET as usize);

#[cfg(feature = "v8")]
const _: () = assert!(offset_of!(DescriptorArrayEntry, details) == DescriptorArray::ENTRY_DETAILS_OFFSET as usize);

#[cfg(feature = "v8")]
const _: () = assert!(offset_of!(DescriptorArrayEntry, value) == DescriptorArray::ENTRY_VALUE_OFFSET as usize);

#[cfg(feature = "v8")]
impl DescriptorArray {
    #[cfg(feature = "builtins")]
    pub const HEADER_SIZE: i32 = offset_of!(Self, flexible_array_member_data) as i32;

    #[inline]
    pub unsafe fn size_for(number_of_all_descriptors: i32) -> i32 {
        Self::offset_of_data_start()
            .wrapping_add(number_of_all_descriptors.wrapping_mul(Self::ENTRY_SIZE).wrapping_mul(TAGGED_SIZE))
    }

    #[inline]
    pub unsafe fn offset_of_descriptor_at(descriptor: i32) -> i32 {
        Self::offset_of_data_start().wrapping_add(descriptor.wrapping_mul(Self::ENTRY_SIZE).wrapping_mul(TAGGED_SIZE))
    }
}

#[cfg(feature = "builtins")]
const _: () = assert!((DescriptorArray::HEADER_SIZE & (TAGGED_SIZE - 1)) == 0);

#[cfg(feature = "v8")]
const _: () = assert!(offset_of!(DescriptorArray, number_of_all_descriptors) == size_of::<HeapObject>());

#[cfg(feature = "v8")]
const _: () = assert!(offset_of!(DescriptorArray, number_of_descriptors) == size_of::<HeapObject>() + size_of::<u16>());

#[cfg(feature = "v8")]
const _: () = assert!(offset_of!(DescriptorArray, flags) == size_of::<HeapObject>() + 2 * size_of::<u16>());

#[cfg(feature = "v8")]
impl EnumCache {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        witness: *const AllocationWitness,
        keys: Tagged<FixedArray>,
        indices: Tagged<FixedArray>,
    ) {
        Struct::construct(this as *mut Struct, AllocationWitness::roots(witness).enum_cache_map());
        <TaggedMember<FixedArray>>::construct_with_witness::<Tagged<FixedArray>>(&raw mut (*this).keys, witness, keys);
        <TaggedMember<FixedArray>>::construct_with_witness::<Tagged<FixedArray>>(
            &raw mut (*this).indices,
            witness,
            indices,
        );
    }
}

#[cfg(feature = "v8")]
rt::forward!(EnumCache as ConstructWithInternal<Tagged<FixedArray>, Tagged<FixedArray>>: construct(this: *mut Self, witness: *const AllocationWitness, keys: Tagged<FixedArray>, indices: Tagged<FixedArray>) = Self::construct);

#[cfg(feature = "v8")]
impl EnumCache {
    #[inline]
    pub unsafe fn keys(this: *const Self) -> Tagged<FixedArray> { (*this).keys.load() }

    #[inline]
    pub unsafe fn set_keys(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedMember<FixedArray>>::store(&raw mut (*this).keys, &raw mut (*this).base.base, value, mode);
    }

    #[inline]
    pub unsafe fn indices(this: *const Self) -> Tagged<FixedArray> { (*this).indices.load() }

    #[inline]
    pub unsafe fn set_indices(this: *mut Self, value: Tagged<FixedArray>, mode: WriteBarrierMode) {
        <TaggedMember<FixedArray>>::store(&raw mut (*this).indices, &raw mut (*this).base.base, value, mode);
    }
}

#[cfg(feature = "v8")]
impl DescriptorArray {
    #[inline]
    pub unsafe fn number_of_all_descriptors(this: *const Self) -> i16 {
        __atomic_base::<u16, __cxx_atomic_base_impl<u16>>::load(
            &raw const (*this).number_of_all_descriptors.base.base,
            MEMORY_ORDER_ACQUIRE,
        ) as i16
    }

    #[inline]
    pub unsafe fn set_number_of_all_descriptors(this: *mut Self, value: i16, p2: ReleaseStoreTag) {
        __atomic_base::<u16, __cxx_atomic_base_impl<u16>>::store(
            &raw mut (*this).number_of_all_descriptors.base.base,
            value as u16,
            MEMORY_ORDER_RELEASE,
        );
    }

    #[inline]
    pub unsafe fn number_of_descriptors(this: *const Self) -> i16 {
        __atomic_base::<u16, __cxx_atomic_base_impl<u16>>::load(
            &raw const (*this).number_of_descriptors.base.base,
            MEMORY_ORDER_RELAXED,
        ) as i16
    }

    #[inline]
    pub unsafe fn set_number_of_descriptors(this: *mut Self, value: i16) {
        __atomic_base::<u16, __cxx_atomic_base_impl<u16>>::store(
            &raw mut (*this).number_of_descriptors.base.base,
            value as u16,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn flags(this: *const Self, p1: RelaxedLoadTag) -> DescriptorArrayFlags {
        __atomic_base::<DescriptorArrayFlags, __cxx_atomic_base_impl<DescriptorArrayFlags>>::load(
            &raw const (*this).flags.base,
            MEMORY_ORDER_RELAXED,
        )
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, value: DescriptorArrayFlags, p2: RelaxedStoreTag) {
        __atomic_base::<DescriptorArrayFlags, __cxx_atomic_base_impl<DescriptorArrayFlags>>::store(
            &raw mut (*this).flags.base,
            value,
            MEMORY_ORDER_RELAXED,
        );
    }

    #[inline]
    pub unsafe fn number_of_slack_descriptors(this: *const Self) -> i16 {
        Self::number_of_all_descriptors(this).wrapping_sub(Self::number_of_descriptors(this))
    }

    #[inline]
    pub unsafe fn enum_cache(this: *const Self) -> Tagged<EnumCache> { (*this).enum_cache.load() }

    #[inline]
    pub unsafe fn set_enum_cache(this: *mut Self, value: Tagged<EnumCache>, mode: WriteBarrierMode) {
        <TaggedMember<EnumCache>>::store(&raw mut (*this).enum_cache, this as *mut HeapObject, value, mode);
    }

    #[inline]
    pub unsafe fn fast_iterable(this: *const Self) -> FastIterableState {
        Self::flags(this, RELAXED_LOAD).fast_iterable()
    }

    #[inline]
    pub unsafe fn set_fast_iterable(this: *mut Self, value: FastIterableState) {
        Self::set_flags(this, Self::flags(this, RELAXED_LOAD).with_fast_iterable(value), RELAXED_STORE);
    }

    #[inline]
    pub unsafe fn set_fast_iterable_if(this: *mut Self, new_value: FastIterableState, if_value: FastIterableState) {
        let f = Self::flags(this, RELAXED_LOAD);
        if f.fast_iterable() == if_value {
            Self::set_flags(this, f.with_fast_iterable(new_value), RELAXED_STORE);
        }
    }

    #[inline]
    pub unsafe fn copy_enum_cache_from(this: *mut Self, array: Tagged<Self>) {
        Self::set_enum_cache(this, Self::enum_cache(array.arrow()), WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// Search the instance descriptors for given name. {concurrent_search} signals
    /// if we are doing the search on a background thread. If so, we will sacrifice
    /// speed for thread-safety.
    #[inline(always)]
    pub unsafe fn search(
        this: *mut Self,
        name: Tagged<Name>,
        valid_descriptors: i32,
        concurrent_search: bool,
    ) -> InternalIndex {
        if valid_descriptors == 0 {
            return InternalIndex::not_found();
        }
        if valid_descriptors <= Self::MAX_ELEMENTS_FOR_LINEAR_SEARCH || concurrent_search {
            return Self::linear_search(this, name, valid_descriptors);
        }
        Self::binary_search(this, name, valid_descriptors)
    }

    #[inline(always)]
    pub unsafe fn binary_search(this: *mut Self, name: Tagged<Name>, valid_descriptors: i32) -> InternalIndex {
        // We have to binary search all descriptors, not just valid ones, since the
        // binary search ordering is across all descriptors.
        let end = Self::number_of_descriptors(this) as i32;
        // Binary search must not be used for small number of descriptors since
        // the descriptor array is not sorted yet.
        let hash = Name::hash(name.arrow());
        // Find the first descriptor whose key's hash is greater-than-or-equal-to the
        // search hash.
        let mut low: i32 = 0;
        let mut high = end;
        while low < high {
            let mid = low.wrapping_add(high.wrapping_sub(low) / 2);
            if Name::hash(Self::get_sorted_key(this, mid).arrow()) < hash {
                low = mid.wrapping_add(1);
            } else {
                high = mid;
            }
        }
        let mut number = low;
        // There may have been hash collisions, so search for the name from the first
        // index until the first non-matching hash.
        while number < end {
            let index = InternalIndex::new(Self::get_sorted_key_index(this, number) as usize);
            let entry = Self::get_key(this, index);
            if entry.base.base.eq(name.base.base) {
                // If we found the entry, but it's outside the owned descriptors of the
                // caller, return not found.
                if index.as_int() >= valid_descriptors {
                    return InternalIndex::not_found();
                }
                return index;
            }
            if Name::hash(entry.arrow()) != hash {
                return InternalIndex::not_found();
            }
            number += 1;
        }
        InternalIndex::not_found()
    }

    pub unsafe fn linear_search(this: *mut Self, name: Tagged<Name>, valid_descriptors: i32) -> InternalIndex {
        let (entries, count, key) = (
            (this as usize).wrapping_add(ENTRIES),
            valid_descriptors as usize,
            rt::bit_cast::<Tagged<Name>, usize>(name) as u32,
        );
        let mut number: usize = 0;
        if can_search(entries, count) && count != 0 {
            number = search(entries, count, key);
        } else {
            while number < count && *(entries.wrapping_add(ENTRY.wrapping_mul(number)) as *const u32) != key {
                number = number.wrapping_add(1);
            }
        }
        if number < count { rt::bit_cast::<usize, InternalIndex>(number) } else { InternalIndex::not_found() }
    }

    #[inline(always)]
    pub unsafe fn search_map(
        this: *mut Self,
        name: Tagged<Name>,
        map: Tagged<Map>,
        concurrent_search: bool,
    ) -> InternalIndex {
        let number_of_own_descriptors = Map::number_of_own_descriptors(map.arrow());
        if number_of_own_descriptors == 0 {
            return InternalIndex::not_found();
        }
        Self::search(this, name, number_of_own_descriptors, concurrent_search)
    }

    /// As the above, but uses DescriptorLookupCache and updates it when
    /// necessary.
    #[inline(always)]
    pub unsafe fn search_with_cache(
        this: *mut Self,
        isolate: *mut Isolate,
        name: Tagged<Name>,
        map: Tagged<Map>,
    ) -> InternalIndex {
        let number_of_own_descriptors = Map::number_of_own_descriptors(map.arrow());
        if number_of_own_descriptors == 0 {
            return InternalIndex::not_found();
        }
        let cache = Isolate::descriptor_lookup_cache(isolate);
        let mut number = DescriptorLookupCache::lookup(cache, map, name);
        if number == DescriptorLookupCache::ABSENT {
            let result = Self::search(this, name, number_of_own_descriptors, false);
            number = if result.is_found() { result.as_int() } else { Self::NOT_FOUND };
            DescriptorLookupCache::update(cache, map, name, number);
        }
        if number == Self::NOT_FOUND {
            return InternalIndex::not_found();
        }
        InternalIndex::new(number as usize)
    }

    #[inline]
    pub unsafe fn get_first_pointer_slot(this: *mut Self) -> CompressedObjectSlot {
        CompressedObjectSlot::new(&raw mut (*this).enum_cache as usize)
    }

    #[inline]
    pub unsafe fn get_descriptor_slot(this: *mut Self, descriptor: i32) -> CompressedObjectSlot {
        // Allow descriptor == number_of_all_descriptors() for computing the slot
        // address that comes after the last descriptor (for iterating).
        CompressedObjectSlot::new(
            (Self::entries_mut(this) as *mut DescriptorArrayEntry).offset(descriptor as isize) as usize
        )
    }

    /// Returns true if given entry is already initialized. Useful in cases
    /// when a heap stats collector might see a half-initialized descriptor.
    #[inline]
    pub unsafe fn is_initialized_descriptor(this: *const Self, descriptor_number: InternalIndex) -> bool {
        let entry = (Self::entries(this) as *const DescriptorArrayEntry).offset(descriptor_number.as_int() as isize);
        let is_initialized = !is_undefined(
            <TaggedMember<Union<Name, Undefined>>>::relaxed_load::<TaggedUnion<Union<Name, Undefined>>>(
                &raw const (*entry).key,
            )
            .base,
        );
        is_initialized
    }

    /// Accessors for fetching instance descriptor at descriptor number.
    #[inline]
    pub unsafe fn get_key(this: *const Self, descriptor_number: InternalIndex) -> Tagged<Name> {
        cast::<TaggedUnion<Union<Name, Undefined>>, Tagged<Name>, Name, Union<Name, Undefined>>(<TaggedMember<
            Union<Name, Undefined>,
        >>::relaxed_load::<
            TaggedUnion<Union<Name, Undefined>>,
        >(
            &raw const (*(Self::entries(this) as *const DescriptorArrayEntry)
                .offset(descriptor_number.as_int() as isize))
            .key,
        ))
    }

    #[inline]
    pub unsafe fn set_key(this: *mut Self, descriptor_number: InternalIndex, key: Tagged<Name>) {
        <TaggedMember<Union<Name, Undefined>>>::relaxed_store::<TaggedUnion<Union<Name, Undefined>>>(
            &raw mut (*(Self::entries_mut(this) as *mut DescriptorArrayEntry)
                .offset(descriptor_number.as_int() as isize))
            .key,
            this as *mut HeapObject,
            <TaggedUnion<Union<Name, Undefined>>>::from_tagged::<Name>(key),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Conservatively assume that the new key might break fast iteration.
        // If the key was already known to be slow, it will stay slow.
        Self::set_fast_iterable_if(this, FastIterableState::Unknown, FastIterableState::JsonFast);
    }

    #[inline]
    pub unsafe fn get_sorted_key_index(this: *mut Self, descriptor_number: i32) -> i32 {
        Self::get_details(this, InternalIndex::new(descriptor_number as usize)).pointer()
    }

    #[inline]
    pub unsafe fn get_sorted_key(this: *mut Self, descriptor_number: i32) -> Tagged<Name> {
        Self::get_key(this, InternalIndex::new(Self::get_sorted_key_index(this, descriptor_number) as usize))
    }

    #[inline]
    pub unsafe fn set_sorted_key(this: *mut Self, descriptor_number: i32, pointer: i32) {
        let details = Self::get_details(this, InternalIndex::new(descriptor_number as usize));
        Self::set_details(this, InternalIndex::new(descriptor_number as usize), details.set_pointer(pointer));
    }

    #[inline]
    pub unsafe fn get_strong_value(this: *mut Self, descriptor_number: InternalIndex) -> TaggedObject {
        cast::<
            TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
            TaggedObject,
            Object,
            MaybeObject,
        >(Self::get_value(this, descriptor_number))
    }

    #[inline]
    pub unsafe fn set_value(
        this: *mut Self,
        descriptor_number: InternalIndex,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        <TaggedMember<UnionStringMap>>::relaxed_store::<
            TaggedUnion<UnionStringMap, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        >(
            &raw mut (*(Self::entries_mut(this) as *mut DescriptorArrayEntry)
                .offset(descriptor_number.as_int() as isize))
            .value,
            this as *mut HeapObject,
            unchecked_cast_union::<
                MaybeObject,
                TaggedUnion<UnionStringMap, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
            >(value),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn get_value(
        this: *mut Self,
        descriptor_number: InternalIndex,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        TaggedUnion::<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>::from_tagged_union_3::<
            UnionStringMap,
        >(<TaggedMember<UnionStringMap>>::relaxed_load::<
            TaggedUnion<UnionStringMap, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        >(
            &raw const (*(Self::entries_mut(this) as *mut DescriptorArrayEntry)
                .offset(descriptor_number.as_int() as isize))
            .value,
        ))
    }

    #[inline]
    pub unsafe fn get_details(this: *mut Self, descriptor_number: InternalIndex) -> PropertyDetails {
        PropertyDetails::from_smi(cast::<
            TaggedUnion<Union<Smi, Undefined>, TaggedObject>,
            TaggedSmi,
            Smi,
            Union<Smi, Undefined>,
        >(<TaggedMember<Union<Smi, Undefined>>>::relaxed_load::<
            TaggedUnion<Union<Smi, Undefined>, TaggedObject>,
        >(
            &raw const (*(Self::entries_mut(this) as *mut DescriptorArrayEntry)
                .offset(descriptor_number.as_int() as isize))
            .details,
        )))
    }

    #[inline]
    pub unsafe fn set_details(this: *mut Self, descriptor_number: InternalIndex, details: PropertyDetails) {
        <TaggedMember<Union<Smi, Undefined>>>::relaxed_store::<TaggedUnion<Union<Smi, Undefined>, TaggedObject>>(
            &raw mut (*(Self::entries_mut(this) as *mut DescriptorArrayEntry)
                .offset(descriptor_number.as_int() as isize))
            .details,
            this as *mut HeapObject,
            TaggedUnion::<Union<Smi, Undefined>, TaggedObject>::from_tagged_smi(details.as_smi()),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        // Note: fast_iteration depends on PropertyDetails::location().
        // However we don't reset it here as all path either go through set_key(),
        // which invalidates fast_iteration, or don't change the location
        // (generalize_all_fields()).
    }

    #[inline]
    pub unsafe fn get_offset_in_words(this: *mut Self, descriptor_number: InternalIndex) -> i32 {
        Self::get_details(this, descriptor_number).field_offset() as i32
    }

    #[inline]
    pub unsafe fn get_field_type(this: *mut Self, descriptor_number: InternalIndex) -> Tagged<FieldType, TaggedObject> {
        let wrapped_type = Self::get_value(this, descriptor_number);
        Map::unwrap_field_type(wrapped_type)
    }

    #[inline]
    pub unsafe fn set_name(
        this: *mut Self,
        descriptor_number: InternalIndex,
        key: Tagged<Name>,
        value: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
        details: PropertyDetails,
    ) {
        let _cmp = cmp_lt_impl_lhs_i16(descriptor_number.as_int(), Self::number_of_descriptors(this));
        rt::check!(_cmp, v8_fatal, c"descriptor_number.as_int() < number_of_descriptors()");
        Self::set_key(this, descriptor_number, key);
        Self::set_details(this, descriptor_number, details);
        Self::set_value(this, descriptor_number, value);
        // Resetting the fast iterable state is bottlenecked in set_key().
    }

    /// Accessor for complete descriptor.
    #[inline]
    pub unsafe fn set(this: *mut Self, descriptor_number: InternalIndex, desc: *mut Descriptor) {
        let key = Descriptor::get_key(desc).deref();
        let value = Descriptor::get_value(desc).deref();
        Self::set_name(this, descriptor_number, key, value, Descriptor::get_details(desc));
        // Resetting the fast iterable state is bottlenecked in set_key().
    }

    /// Transfer a complete descriptor from the src descriptor array to this
    /// descriptor array.
    #[inline]
    pub unsafe fn copy_from(this: *mut Self, index: InternalIndex, src: Tagged<Self>) {
        let details = Self::get_details(src.arrow(), index);
        Self::set_name(this, index, Self::get_key(src.arrow(), index), Self::get_value(src.arrow(), index), details);
    }

    /// Append automatically sets the enumeration index. This should only be used
    /// to add descriptors in bulk at the end, followed by sorting the descriptor
    /// array.
    #[inline]
    pub unsafe fn append(this: *mut Self, desc: *mut Descriptor) {
        let descriptor_number = Self::number_of_descriptors(this) as i32;
        let new_number_of_descriptors = descriptor_number + 1;
        Self::set_number_of_descriptors(this, new_number_of_descriptors as i16);
        Self::set(this, InternalIndex::new(descriptor_number as usize), desc);
        // Resetting the fast iterable state is bottlenecked in set_key().
        if new_number_of_descriptors <= Self::MAX_ELEMENTS_FOR_LINEAR_SEARCH {
            // Ensure there are no name collisions.
            let _cmp = cmp_eq_impl_internal_index(
                Self::linear_search(this, Descriptor::get_key(desc).deref(), descriptor_number),
                InternalIndex::not_found(),
            );
            rt::check!(
                _cmp,
                v8_fatal,
                c"LinearSearch(*desc->GetKey(), descriptor_number) == InternalIndex::NotFound()"
            );
            return;
        }
        let desc_hash = Name::hash(Descriptor::get_key(desc).arrow().arrow().arrow());
        if new_number_of_descriptors == Self::MAX_ELEMENTS_FOR_LINEAR_SEARCH + 1 {
            // Sort descriptors as we've just crossed the unsorted-sorted boundary.
            Self::sort_impl(this, new_number_of_descriptors);
            Self::check_name_collision_during_insertion(this, desc, desc_hash, Descriptor::get_sorted_key_index(desc));
            return;
        }
        // Hash value can't be zero, see String::ComputeAndSetHash()
        let mut collision_hash: u32 = 0;
        let mut insertion = descriptor_number;
        while insertion > 0 {
            let key = Self::get_sorted_key(this, insertion - 1);
            collision_hash = Name::hash(key.arrow());
            if collision_hash <= desc_hash {
                break;
            }
            Self::set_sorted_key(this, insertion, Self::get_sorted_key_index(this, insertion - 1));
            insertion -= 1;
        }
        Self::set_sorted_key(this, insertion, descriptor_number);
        if collision_hash != desc_hash {
            return;
        }
        Self::check_name_collision_during_insertion(this, desc, desc_hash, insertion);
    }

    /// Sort the instance descriptors by the hash codes of their keys or build
    /// the lookup table if the descriptor array is bigger than the linear
    /// lookup limit.
    /// TODO(572302954): rename to BuildLookupTable().
    #[inline]
    pub unsafe fn sort(this: *mut Self) {
        let len = Self::number_of_descriptors(this) as i32;
        // Sorting matters only for binary search.
        if len <= Self::MAX_ELEMENTS_FOR_LINEAR_SEARCH {
            return;
        }
        Self::sort_impl(this, len);
    }

    /// Swap first and second descriptor.
    #[inline]
    pub unsafe fn swap_sorted_keys(this: *mut Self, first: i32, second: i32) {
        let first_key = Self::get_sorted_key_index(this, first);
        Self::set_sorted_key(this, first, Self::get_sorted_key_index(this, second));
        Self::set_sorted_key(this, second, first_key);
    }
}

/// The bytes of a descriptor: key, details and value, a word each. An entry of a NameDictionary has as many, but other ones behind the key.
pub const ENTRY: usize = 12;

#[cfg(feature = "v8")]
const ENTRIES: usize = core::mem::offset_of!(DescriptorArray, flexible_array_member_data);

/// Where the key is among the first `count` entries that begin at `entries`, or a number that isn't below `count`. Four entries are three vectors, and their keys fall into four
/// different lanes, so one mask shows them all. This reads up to the end of a group of four.
#[inline(always)]
pub unsafe fn search(entries: usize, count: usize, key: u32) -> usize {
    if cfg!(sanitizer) {
        // What lies behind the array may be another thread's, or have no value yet. That doesn't count here, but it would be told.
        let mut i: usize = 0;
        while i < count && *(entries.wrapping_add(ENTRY.wrapping_mul(i)) as *const u32) != key {
            i = i.wrapping_add(1);
        }
        return i;
    }
    let wanted = rt::x86::_mm_set1_epi32(key as i32);
    let mut i: usize = 0;
    loop {
        let at = entries.wrapping_add(ENTRY.wrapping_mul(i));
        let equal = |offset: usize| {
            rt::x86::_mm_cmpeq_epi32(
                rt::x86::_mm_loadu_si128(at.wrapping_add(offset) as *const rt::x86::__m128i),
                wanted,
            )
        };
        let mut found = rt::x86::_mm_movemask_ps(rt::x86::_mm_castsi128_ps(rt::x86::_mm_or_si128(
            rt::x86::_mm_or_si128(equal(0), equal(16)),
            equal(32),
        ))) as u32;
        // More than one if a value is the key itself, or if what lies behind the array has the same keys.
        while found != 0 {
            // The lane of entry j is 3 * j, modulo 4. And 3 * 3 is 1.
            let entry = i.wrapping_add((found.trailing_zeros() as usize).wrapping_mul(3) & 3);
            if entry < count && *(entries.wrapping_add(ENTRY.wrapping_mul(entry)) as *const u32) == key {
                return entry;
            }
            found &= found.wrapping_sub(1);
        }
        i = i.wrapping_add(4);
        if i >= count {
            return i;
        }
    }
}

/// `search` reads up to 3 entries more than there are. If those begin on the page of 4 KB on which the last one ends, and end there, they exist.
#[inline(always)]
pub fn can_search(entries: usize, count: usize) -> bool {
    entries.wrapping_add(ENTRY.wrapping_mul(count)).wrapping_sub(1) & 4095 < 4096 - 3 * ENTRY
}

// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/ordered-hash-table-inl.h, src/objects/ordered-hash-table.cc, src/objects/ordered-hash-table.h

use std::marker::PhantomData;
use crate::lib::bit::bit_ceil;
use crate::src::api::api::New;
use crate::src::base::logging::check;
use crate::src::base::macros::round_up_i32;
use crate::src::builtins::builtins_collections_gen::{HashTableStartIndex, NumberOfElementsOffset};
use crate::src::builtins::builtins_intl::Deref;
use crate::src::codegen::code_stub_assembler::GetMap;
use crate::src::common::globals::{
    AllocationType, ONE_BYTE_SIZE, SMALL_ORDERED_HASH_MAP_MIN_CAPACITY, SMALL_ORDERED_HASH_SET_MIN_CAPACITY,
    TAGGED_SIZE,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::base::macros::round_up_value_i32;
use crate::src::execution::isolate::{Isolate, throw_new_error_4};
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::heap::local_heap::ToHandle;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::heap_object::{
    HeapObject, is_name, is_ordered_hash_map, is_ordered_hash_set_heap_object, is_small_ordered_hash_map,
    is_small_ordered_hash_set, is_small_ordered_name_dictionary,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::js_collection_iterator::{JSCollectionIterator, OrderedHashTableIterator};
use crate::src::objects::keys::GetKeysConversion;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::number_string_cache::SmiStringCache;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{
    is_hash_table_hole_object, is_the_hole_object, is_the_hole_tagged, is_undefined_object,
};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{PropertyCellType, PropertyDetails};
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedHeapObject, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::{TaggedField, TaggedMember};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable, get_read_only_roots};
#[cfg(feature = "dchecks")]
use crate::{src::objects::heap_object::is_ordered_name_dictionary};

// Has to be the last include (doesn't have include guards):

/// OrderedHashTable is a HashTable with Object keys that preserves
/// insertion order. There are Map and Set interfaces (OrderedHashMap
/// and OrderedHashTable, below). It is meant to be used by JSMap/JSSet.
///
/// Only Object keys are supported, with Object::same_value_zero() used as the
/// equality operator and Object::get_hash() for the hash function.
///
/// Based on the "Deterministic Hash Table" as described by Jason Orendorff at
/// https://wiki.mozilla.org/User:Jorend/Deterministic_hash_tables
/// Originally attributed to Tyler Close.
///
/// Memory layout:
///   [0] : Prefix
///   [PREFIX_SIZE]: element count
///   [PREFIX_SIZE + 1]: deleted element count
///   [PREFIX_SIZE + 2]: bucket count
///   [PREFIX_SIZE + 3..(PREFIX_SIZE + 3 + NumberOfBuckets() - 1)]: "hash table",
///                            where each item is an offset into the
///                            data table (see below) where the first
///                            item in this bucket is stored.
///   [PREFIX_SIZE + 3 + NumberOfBuckets()..length]: "data table", an
///                            array of length Capacity() * ENTRY_SIZE,
///                            where the first entrysize items are
///                            handled by the derived class and the
///                            item at CHAIN_OFFSET is another entry
///                            into the data table indicating the next
///                            entry in this hash bucket.
///
/// When we transition the table to a new version we obsolete it and reuse parts
/// of the memory to store information how to transition an iterator to the new
/// table:
///
/// Memory layout for obsolete table:
///   [0] : Prefix
///   [PREFIX_SIZE + 0]: Next newer table
///   [PREFIX_SIZE + 1]: deleted element count or CLEARED_TABLE_SENTINEL if
///                      the table was cleared
///   [PREFIX_SIZE + 2]: bucket count
///   [PREFIX_SIZE + 3..(PREFIX_SIZE + 3 + NumberOfDeletedElements() - 1)]:
///                      The indexes of the removed holes. This part is only
///                      usable for non-cleared tables, as clearing removes the
///                      deleted elements count.
///   [PREFIX_SIZE + 3 + NumberOfDeletedElements()..length]: Not used
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTable<Derived, const ENTRYSIZE: i32> {
    pub base: FixedArray,
    pub _of: PhantomData<Derived>,
}

impl OrderedHashTable<OrderedHashMap, 2> {
    /// TODO(375937549): Convert return values to uint32_t.
    #[inline]
    pub unsafe fn number_of_elements(this: *const Self) -> i32 {
        Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::number_of_elements_index::<{ OrderedHashMap::PREFIX_SIZE }>() as u32,
        ))
    }

    #[inline]
    pub unsafe fn number_of_deleted_elements(this: *const Self) -> i32 {
        Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::number_of_deleted_elements_index::<{ OrderedHashMap::PREFIX_SIZE }>() as u32,
        ))
    }

    #[inline]
    pub unsafe fn number_of_buckets(this: *const Self) -> i32 {
        Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::number_of_buckets_index::<{ OrderedHashMap::PREFIX_SIZE }>() as u32,
        ))
    }

    /// The extra +1 is for linking the bucket chains together.
    pub const ENTRY_SIZE: i32 = 2 + 1;

    pub const CHAIN_OFFSET: i32 = 2;

    #[inline]
    pub unsafe fn hash_table_start_index() -> i32 {
        Self::number_of_buckets_index::<{ OrderedHashMap::PREFIX_SIZE }>().wrapping_add(1)
    }

    #[inline]
    pub unsafe fn number_of_elements_offset() -> i32 {
        <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(Self::number_of_elements_index::<
            { OrderedHashMap::PREFIX_SIZE },
        >())
    }

    #[inline]
    pub unsafe fn hash_table_start_offset() -> i32 {
        <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(Self::hash_table_start_index())
    }

    /// Returns true if the OrderedHashTable contains the key
    pub unsafe fn has_key(isolate: *mut Isolate, table: Tagged<OrderedHashMap>, key: TaggedObject) -> bool {
        // DCHECK_IMPLIES(entrysize == 1, is_ordered_hash_set(table));
        // DCHECK_IMPLIES(entrysize == 2, is_ordered_hash_map(table));
        let entry =
            Self::find_entry::<{ Self::ENTRY_SIZE }, { Self::CHAIN_OFFSET }>(table.arrow() as *mut Self, isolate, key);
        entry.is_found()
    }
}

impl OrderedHashTable<OrderedHashSet, 1> {
    #[inline]
    pub unsafe fn number_of_elements(this: *const Self) -> i32 {
        Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::number_of_elements_index::<{ OrderedHashSet::PREFIX_SIZE }>() as u32,
        ))
    }

    #[inline]
    pub unsafe fn number_of_deleted_elements(this: *const Self) -> i32 {
        Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::number_of_deleted_elements_index::<{ OrderedHashSet::PREFIX_SIZE }>() as u32,
        ))
    }

    #[inline]
    pub unsafe fn number_of_buckets(this: *const Self) -> i32 {
        Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::number_of_buckets_index::<{ OrderedHashSet::PREFIX_SIZE }>() as u32,
        ))
    }

    pub const ENTRY_SIZE: i32 = 1 + 1;

    pub const CHAIN_OFFSET: i32 = 1;

    #[inline]
    pub unsafe fn hash_table_start_index() -> i32 {
        Self::number_of_buckets_index::<{ OrderedHashSet::PREFIX_SIZE }>().wrapping_add(1)
    }

    pub unsafe fn has_key(isolate: *mut Isolate, table: Tagged<OrderedHashSet>, key: TaggedObject) -> bool {
        // DCHECK_IMPLIES(entrysize == 1, is_ordered_hash_set(table));
        // DCHECK_IMPLIES(entrysize == 2, is_ordered_hash_map(table));
        let entry =
            Self::find_entry::<{ Self::ENTRY_SIZE }, { Self::CHAIN_OFFSET }>(table.arrow() as *mut Self, isolate, key);
        entry.is_found()
    }
}

impl OrderedHashTable<OrderedNameDictionary, 3> {
    #[inline]
    pub unsafe fn number_of_elements(this: *const Self) -> i32 {
        Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::number_of_elements_index::<{ OrderedNameDictionary::PREFIX_SIZE }>() as u32,
        ))
    }

    #[inline]
    pub unsafe fn number_of_deleted_elements(this: *const Self) -> i32 {
        Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::number_of_deleted_elements_index::<{ OrderedNameDictionary::PREFIX_SIZE }>() as u32,
        ))
    }

    #[inline]
    pub unsafe fn number_of_buckets(this: *const Self) -> i32 {
        Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::number_of_buckets_index::<{ OrderedNameDictionary::PREFIX_SIZE }>() as u32,
        ))
    }

    pub const ENTRY_SIZE: i32 = 3 + 1;

    pub const CHAIN_OFFSET: i32 = 3;

    #[inline]
    pub unsafe fn prefix_index() -> i32 { 0 }

    #[inline]
    pub unsafe fn hash_table_start_index() -> i32 {
        Self::number_of_buckets_index::<{ OrderedNameDictionary::PREFIX_SIZE }>().wrapping_add(1)
    }

    pub unsafe fn has_key(isolate: *mut Isolate, table: Tagged<OrderedNameDictionary>, key: TaggedObject) -> bool {
        // DCHECK_IMPLIES(entrysize == 1, is_ordered_hash_set(table));
        // DCHECK_IMPLIES(entrysize == 2, is_ordered_hash_map(table));
        let entry = OrderedNameDictionary::find_entry(table.arrow(), isolate, key);
        entry.is_found()
    }

    pub unsafe fn rehash_with_new_capacity_3_direct_handle(
        isolate: *mut Isolate,
        table: DirectHandle<OrderedNameDictionary>,
        new_capacity: i32,
    ) -> MaybeDirectHandle<OrderedNameDictionary> {
        // DCHECK(!table->is_obsolete());
        let new_table_candidate = MaybeDirectHandle::from_maybe_handle(OrderedNameDictionary::allocate(
            isolate,
            new_capacity,
            if HeapLayout::in_young_generation_heap_object(table.deref().base) {
                AllocationType::Young
            } else {
                AllocationType::Old
            },
        ));
        let mut new_table = DirectHandle::<OrderedNameDictionary>::new();
        if !new_table_candidate.to_handle(&raw mut new_table) {
            return new_table_candidate;
        }
        let mut new_entry: i32 = 0;
        let mut removed_holes_index: i32 = 0;
        let mut range = Self::iterate_entries(table.arrow().arrow().arrow() as *mut Self);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let old_entry = InternalIndex::deref(&raw mut begin);
                let old_entry_raw = old_entry.as_int();
                let key = Self::key_at::<{ Self::ENTRY_SIZE }>(table.arrow().arrow().arrow() as *mut Self, old_entry);
                if is_hash_table_hole_object(key) {
                    Self::set_removed_index_at(
                        table.arrow().arrow().arrow() as *mut Self,
                        removed_holes_index,
                        old_entry_raw,
                    );
                    removed_holes_index = removed_holes_index.wrapping_add(1);
                    break 'next;
                }
                let bucket = Self::hash_to_bucket(
                    new_table.arrow().arrow().arrow() as *mut Self,
                    Smi::to_int(Object::get_hash(key)),
                );
                let chain_entry = <TaggedArrayBase<FixedArray, Object>>::get(
                    new_table.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    Self::hash_table_start_index().wrapping_add(bucket) as u32,
                );
                <TaggedArrayBase<FixedArray, Object>>::set(
                    new_table.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    Self::hash_table_start_index().wrapping_add(bucket) as u32,
                    Smi::from_int(new_entry),
                );
                let new_index = Self::entry_to_index_raw::<{ Self::ENTRY_SIZE }>(
                    new_table.arrow().arrow().arrow() as *mut Self,
                    new_entry,
                );
                let old_index = Self::entry_to_index_raw::<{ Self::ENTRY_SIZE }>(
                    table.arrow().arrow().arrow() as *mut Self,
                    old_entry_raw,
                );
                for i in 0..3i32 {
                    let value = <TaggedArrayBase<FixedArray, Object>>::get(
                        table.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        old_index.wrapping_add(i) as u32,
                    );
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        new_table.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        new_index.wrapping_add(i) as u32,
                        value,
                        DEFAULT_MODE,
                    );
                }
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    new_table.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    new_index.wrapping_add(Self::CHAIN_OFFSET) as u32,
                    chain_entry,
                    DEFAULT_MODE,
                );
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::inc(&raw mut begin);
        }
        // DCHECK_EQ(table->NumberOfDeletedElements(), removed_holes_index);
        Self::set_number_of_elements::<{ OrderedNameDictionary::PREFIX_SIZE }>(
            new_table.arrow().arrow().arrow() as *mut Self,
            Self::number_of_elements(table.arrow().arrow().arrow() as *const Self),
        );
        if Self::number_of_buckets(table.arrow().arrow().arrow() as *const Self) > 0 {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::set_next_table::<{ OrderedNameDictionary::PREFIX_SIZE }>(
                table.arrow().arrow().arrow() as *mut Self,
                new_table.deref(),
            );
        }
        new_table_candidate
    }

    pub unsafe fn rehash_with_new_capacity_3_handle(
        isolate: *mut Isolate,
        table: Handle<OrderedNameDictionary>,
        new_capacity: i32,
    ) -> MaybeHandle<OrderedNameDictionary> {
        // DCHECK(!table->is_obsolete());
        let new_table_candidate = OrderedNameDictionary::allocate(
            isolate,
            new_capacity,
            if HeapLayout::in_young_generation_heap_object(table.deref().base) {
                AllocationType::Young
            } else {
                AllocationType::Old
            },
        );
        let mut new_table = DirectHandle::<OrderedNameDictionary>::new();
        if !new_table_candidate.to_handle_direct_handle(&raw mut new_table) {
            return new_table_candidate;
        }
        let mut new_entry: i32 = 0;
        let mut removed_holes_index: i32 = 0;
        let mut range = Self::iterate_entries(table.arrow().arrow() as *mut Self);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let old_entry = InternalIndex::deref(&raw mut begin);
                let old_entry_raw = old_entry.as_int();
                let key = Self::key_at::<{ Self::ENTRY_SIZE }>(table.arrow().arrow() as *mut Self, old_entry);
                if is_hash_table_hole_object(key) {
                    Self::set_removed_index_at(table.arrow().arrow() as *mut Self, removed_holes_index, old_entry_raw);
                    removed_holes_index = removed_holes_index.wrapping_add(1);
                    break 'next;
                }
                let bucket = Self::hash_to_bucket(
                    new_table.arrow().arrow().arrow() as *mut Self,
                    Smi::to_int(Object::get_hash(key)),
                );
                let chain_entry = <TaggedArrayBase<FixedArray, Object>>::get(
                    new_table.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    Self::hash_table_start_index().wrapping_add(bucket) as u32,
                );
                <TaggedArrayBase<FixedArray, Object>>::set(
                    new_table.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    Self::hash_table_start_index().wrapping_add(bucket) as u32,
                    Smi::from_int(new_entry),
                );
                let new_index = Self::entry_to_index_raw::<{ Self::ENTRY_SIZE }>(
                    new_table.arrow().arrow().arrow() as *mut Self,
                    new_entry,
                );
                let old_index =
                    Self::entry_to_index_raw::<{ Self::ENTRY_SIZE }>(table.arrow().arrow() as *mut Self, old_entry_raw);
                for i in 0..3i32 {
                    let value = <TaggedArrayBase<FixedArray, Object>>::get(
                        table.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        old_index.wrapping_add(i) as u32,
                    );
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        new_table.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        new_index.wrapping_add(i) as u32,
                        value,
                        DEFAULT_MODE,
                    );
                }
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    new_table.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    new_index.wrapping_add(Self::CHAIN_OFFSET) as u32,
                    chain_entry,
                    DEFAULT_MODE,
                );
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::inc(&raw mut begin);
        }
        // DCHECK_EQ(table->NumberOfDeletedElements(), removed_holes_index);
        Self::set_number_of_elements::<{ OrderedNameDictionary::PREFIX_SIZE }>(
            new_table.arrow().arrow().arrow() as *mut Self,
            Self::number_of_elements(table.arrow().arrow() as *const Self),
        );
        if Self::number_of_buckets(table.arrow().arrow() as *const Self) > 0 {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::set_next_table::<{ OrderedNameDictionary::PREFIX_SIZE }>(
                table.arrow().arrow() as *mut Self,
                new_table.deref(),
            );
        }
        new_table_candidate
    }

    /// Returns a true value if the OrderedHashTable contains the key and
    /// the key has been deleted. This does not shrink the table.
    pub unsafe fn delete_ordered_name_dictionary(
        isolate: *mut Isolate,
        table: Tagged<OrderedNameDictionary>,
        key: TaggedObject,
    ) -> bool {
        let entry = OrderedNameDictionary::find_entry(table.arrow(), isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let nof = Self::number_of_elements(table.arrow() as *const Self);
        let nod = Self::number_of_deleted_elements(table.arrow() as *const Self);
        let index = Self::entry_to_index::<{ Self::ENTRY_SIZE }>(table.arrow() as *mut Self, entry);
        let hash_table_hole =
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).hash_table_hole_value().base.base.base);
        for i in 0..3i32 {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                index.wrapping_add(i) as u32,
                hash_table_hole,
                DEFAULT_MODE,
            );
        }
        Self::set_number_of_elements::<{ OrderedNameDictionary::PREFIX_SIZE }>(
            table.arrow() as *mut Self,
            nof.wrapping_sub(1),
        );
        Self::set_number_of_deleted_elements::<{ OrderedNameDictionary::PREFIX_SIZE }>(
            table.arrow() as *mut Self,
            nod.wrapping_add(1),
        );
        true
    }
}

impl<Derived: Copy, const ENTRYSIZE: i32> OrderedHashTable<Derived, ENTRYSIZE> {
    /// Returns the number of contiguous entries in the data table, starting at 0,
    /// that either are real entries or have been deleted.
    #[inline]
    pub unsafe fn used_capacity(this: *const Self) -> i32
    where
        Self: NumberOfElements + NumberOfDeletedElements,
    {
        <Self as NumberOfElements>::number_of_elements(this)
            .wrapping_add(<Self as NumberOfDeletedElements>::number_of_deleted_elements(this))
    }

    #[inline]
    pub unsafe fn capacity(this: *mut Self) -> i32
    where
        Self: NumberOfBuckets,
    {
        <Self as NumberOfBuckets>::number_of_buckets(this).wrapping_mul(LOAD_FACTOR)
    }

    #[inline]
    pub unsafe fn iterate_entries(this: *mut Self) -> InternalIndexRange
    where
        Self: NumberOfElements + NumberOfDeletedElements,
    {
        InternalIndexRange::new(Self::used_capacity(this) as usize)
    }

    /// use is_key to check if this is a deleted entry.
    #[inline]
    // DCHECK_LT(entry.as_int(), this->used_capacity());
    pub unsafe fn key_at<const N: i32>(this: *mut Self, entry: InternalIndex) -> TaggedObject
    where
        Self: HashTableStartIndex + NumberOfBuckets,
    {
        <TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::entry_to_index::<N>(this, entry) as u32,
        )
    }

    #[inline]
    pub unsafe fn is_obsolete<const N: i32>(this: *mut Self) -> bool {
        !HeapObject::is_smi_object(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::next_table_index::<N>() as u32,
        ))
    }

    /// The next newer table. This is only valid if the table is obsolete.
    #[inline]
    pub unsafe fn next_table<const N: i32>(this: *mut Self) -> Tagged<Derived> {
        cast::<Derived, Object, _, _>(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::next_table_index::<N>() as u32,
        ))
    }

    /// When the table is obsolete we store the indexes of the removed holes.
    #[inline]
    pub unsafe fn removed_index_at(this: *mut Self, index: i32) -> i32
    where
        Self: HashTableStartIndex,
    {
        Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::removed_holes_index().wrapping_add(index) as u32,
        ))
    }

    #[inline]
    pub unsafe fn number_of_elements_index<const N: i32>() -> i32 { N }

    /// The next table is stored at the same index as the nof elements.
    #[inline]
    pub unsafe fn next_table_index<const N: i32>() -> i32 { Self::number_of_elements_index::<N>() }

    #[inline]
    pub unsafe fn number_of_deleted_elements_index<const N: i32>() -> i32 {
        Self::number_of_elements_index::<N>().wrapping_add(1)
    }

    #[inline]
    pub unsafe fn number_of_buckets_index<const N: i32>() -> i32 {
        Self::number_of_deleted_elements_index::<N>().wrapping_add(1)
    }

    #[inline]
    pub unsafe fn removed_holes_index() -> i32
    where
        Self: HashTableStartIndex,
    {
        <Self as HashTableStartIndex>::hash_table_start_index()
    }

    #[inline]
    pub unsafe fn next_table_offset<const N: i32>() -> i32 {
        <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(Self::next_table_index::<N>())
    }

    #[inline]
    pub unsafe fn number_of_deleted_elements_offset<const N: i32>() -> i32 {
        <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(Self::number_of_deleted_elements_index::<N>())
    }

    #[inline]
    pub unsafe fn number_of_buckets_offset<const N: i32>() -> i32 {
        <TaggedArrayBase<FixedArray, Object>>::offset_of_element_at(Self::number_of_buckets_index::<N>())
    }

    #[inline]
    pub unsafe fn max_capacity<const N: i32>() -> i32
    where
        Self: HashTableStartIndex,
    {
        // TODO(375937549): Convert to uint32_t.
        (FixedArray::MAX_LENGTH as i32).wrapping_sub(<Self as HashTableStartIndex>::hash_table_start_index())
            / (1 + N * LOAD_FACTOR)
    }

    #[inline]
    pub unsafe fn hash_to_entry_raw(this: *mut Self, hash: i32) -> i32
    where
        Self: NumberOfBuckets + HashTableStartIndex,
    {
        let bucket = Self::hash_to_bucket(this, hash);
        let entry = <TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            <Self as HashTableStartIndex>::hash_table_start_index().wrapping_add(bucket) as u32,
        );
        let entry_int = Smi::to_int(entry);
        // DCHECK(entry_int == kNotFound || entry_int >= 0);
        entry_int
    }

    #[inline]
    pub unsafe fn next_chain_entry_raw<const N: i32, const M: i32>(this: *mut Self, entry: i32) -> i32
    where
        Self: HashTableStartIndex + NumberOfBuckets,
    {
        // DCHECK_LT(entry, this->used_capacity());
        let next_entry = <TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::entry_to_index_raw::<N>(this, entry).wrapping_add(M) as u32,
        );
        let next_entry_int = Smi::to_int(next_entry);
        // DCHECK(next_entry_int == kNotFound || next_entry_int >= 0);
        next_entry_int
    }

    /// Returns an index into |this| for the given entry.
    #[inline]
    pub unsafe fn entry_to_index_raw<const N: i32>(this: *mut Self, entry: i32) -> i32
    where
        Self: HashTableStartIndex + NumberOfBuckets,
    {
        <Self as HashTableStartIndex>::hash_table_start_index()
            .wrapping_add(<Self as NumberOfBuckets>::number_of_buckets(this))
            .wrapping_add(entry.wrapping_mul(N))
    }

    #[inline]
    pub unsafe fn entry_to_index<const N: i32>(this: *mut Self, entry: InternalIndex) -> i32
    where
        Self: HashTableStartIndex + NumberOfBuckets,
    {
        Self::entry_to_index_raw::<N>(this, entry.as_int())
    }

    #[inline]
    pub unsafe fn hash_to_bucket(this: *mut Self, hash: i32) -> i32
    where
        Self: NumberOfBuckets,
    {
        hash & <Self as NumberOfBuckets>::number_of_buckets(this).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn set_number_of_buckets<const N: i32>(this: *mut Self, num: i32) {
        <TaggedArrayBase<FixedArray, Object>>::set(
            &raw mut (*this).base.base,
            Self::number_of_buckets_index::<N>() as u32,
            Smi::from_int(num),
        );
    }

    #[inline]
    pub unsafe fn set_number_of_elements<const N: i32>(this: *mut Self, num: i32) {
        <TaggedArrayBase<FixedArray, Object>>::set(
            &raw mut (*this).base.base,
            Self::number_of_elements_index::<N>() as u32,
            Smi::from_int(num),
        );
    }

    #[inline]
    pub unsafe fn set_number_of_deleted_elements<const N: i32>(this: *mut Self, num: i32) {
        <TaggedArrayBase<FixedArray, Object>>::set(
            &raw mut (*this).base.base,
            Self::number_of_deleted_elements_index::<N>() as u32,
            Smi::from_int(num),
        );
    }

    #[inline]
    pub unsafe fn set_next_table<const N: i32>(this: *mut Self, next_table: Tagged<Derived>) {
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            &raw mut (*this).base.base,
            Self::next_table_index::<N>() as u32,
            TaggedObject::from_tagged_impl(next_table.base.base),
            DEFAULT_MODE,
        );
    }

    #[inline]
    pub unsafe fn set_removed_index_at(this: *mut Self, index: i32, removed_index: i32)
    where
        Self: HashTableStartIndex,
    {
        <TaggedArrayBase<FixedArray, Object>>::set(
            &raw mut (*this).base.base,
            Self::removed_holes_index().wrapping_add(index) as u32,
            Smi::from_int(removed_index),
        );
    }

    /// Returns an OrderedHashTable with a capacity of at least |capacity|.
    pub unsafe fn allocate<const N: i32, const M: i32>(
        isolate: *mut Isolate,
        mut capacity: i32,
        allocation: AllocationType,
    ) -> MaybeHandle<Derived>
    where
        Self: HashTableStartIndex,
        Derived: GetMap,
    {
        // Capacity must be a power of two, since we depend on being able
        // to divide and multiple by 2 (LOAD_FACTOR) to derive capacity
        // from number of buckets. If we decide to change LOAD_FACTOR
        // to something other than 2, capacity should be stored as another
        // field of this object.
        capacity = bit_ceil(INITIAL_CAPACITY.max(capacity) as u32) as i32;
        if capacity > Self::max_capacity::<N>() {
            // Throw range_error with a generic message.
            throw_new_error_4!(
                isolate,
                new_range_error_with_args_internalized_string(
                    MessageTemplate::CollectionGrowFailed,
                    FactoryBase::<Factory>::empty_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>)
                )
            );
        }
        let num_buckets = capacity / LOAD_FACTOR;
        // TODO(375937549): Convert to uint32_t.
        let length = <Self as HashTableStartIndex>::hash_table_start_index()
            .wrapping_add(num_buckets)
            .wrapping_add(capacity.wrapping_mul(N));
        // DCHECK_GE(length, 0);
        let backing_store = FactoryBase::<Factory>::new_fixed_array_with_map::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            DirectHandle::from_handle(<Derived as GetMap>::get_map(Isolate::roots_table(isolate))),
            length as u32,
            allocation,
        );
        let table = cast::<Derived, FixedArray, _, Handle<Derived>>(backing_store);
        let raw_table = table.deref();
        for i in 0..num_buckets {
            <TaggedArrayBase<FixedArray, Object>>::set(
                raw_table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                <Self as HashTableStartIndex>::hash_table_start_index().wrapping_add(i) as u32,
                Smi::from_int(NOT_FOUND),
            );
        }
        Self::set_number_of_buckets::<M>(raw_table.arrow() as *mut Self, num_buckets);
        Self::set_number_of_elements::<M>(raw_table.arrow() as *mut Self, 0);
        Self::set_number_of_deleted_elements::<M>(raw_table.arrow() as *mut Self, 0);
        MaybeHandle::from_handle(table)
    }

    pub unsafe fn allocate_empty<const N: i32>(
        isolate: *mut Isolate,
        allocation: AllocationType,
        root_index: RootIndex,
    ) -> MaybeHandle<Derived>
    where
        Self: HashTableStartIndex,
        Derived: GetMap,
    {
        // This is only supposed to be used to create the canonical empty versions
        // of each ordered structure, and should not be used afterwards.
        // Requires that the map has already been set up in the roots table.
        // DCHECK(!ReadOnlyRoots(isolate).is_initialized(root_index));
        // TODO(375937549): Convert to uint32_t.
        let length = <Self as HashTableStartIndex>::hash_table_start_index();
        // DCHECK_GE(length, 0);
        let backing_store = FactoryBase::<Factory>::new_fixed_array_with_map::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            DirectHandle::from_handle(<Derived as GetMap>::get_map(Isolate::roots_table(isolate))),
            length as u32,
            allocation,
        );
        let table = cast::<Derived, FixedArray, _, Handle<Derived>>(backing_store);
        let raw_table = table.deref();
        Self::set_number_of_buckets::<N>(raw_table.arrow() as *mut Self, 0);
        Self::set_number_of_elements::<N>(raw_table.arrow() as *mut Self, 0);
        Self::set_number_of_deleted_elements::<N>(raw_table.arrow() as *mut Self, 0);
        MaybeHandle::from_handle(table)
    }

    /// Returns an OrderedHashTable (possibly |table|) with enough space
    /// to add at least one new element.
    pub unsafe fn ensure_capacity_for_adding_direct_handle(
        isolate: *mut Isolate,
        table: DirectHandle<Derived>,
    ) -> MaybeDirectHandle<Derived>
    where
        Self: NumberOfElements + NumberOfDeletedElements + NumberOfBuckets,
        Derived: RehashOrderedHashSet<DirectHandle<Derived>, MaybeDirectHandle<Derived>>,
    {
        // DCHECK(!table->is_obsolete());
        let nof = <Self as NumberOfElements>::number_of_elements(table.arrow().arrow().arrow() as *const Self);
        let nod =
            <Self as NumberOfDeletedElements>::number_of_deleted_elements(table.arrow().arrow().arrow() as *const Self);
        let capacity = Self::capacity(table.arrow().arrow().arrow() as *mut Self);
        if nof.wrapping_add(nod) < capacity {
            return MaybeDirectHandle::from_direct_handle(table);
        }
        let new_capacity: i32 = if capacity == 0 {
            // step from empty to minimum proper size
            INITIAL_CAPACITY
        } else if nod >= capacity >> 1 {
            // Don't need to grow if we can simply clear out deleted entries instead.
            // Note that we can't compact in place, though, so we always allocate
            // a new table.
            capacity
        } else {
            capacity << 1
        };
        <Derived as RehashOrderedHashSet<DirectHandle<Derived>, MaybeDirectHandle<Derived>>>::rehash(
            isolate,
            table,
            new_capacity,
        )
    }

    pub unsafe fn ensure_capacity_for_adding(isolate: *mut Isolate, table: Handle<Derived>) -> MaybeHandle<Derived>
    where
        Self: NumberOfElements + NumberOfDeletedElements + NumberOfBuckets,
        Derived: RehashOrderedHashSet<Handle<Derived>, MaybeHandle<Derived>>,
    {
        // DCHECK(!table->is_obsolete());
        let nof = <Self as NumberOfElements>::number_of_elements(table.arrow().arrow() as *const Self);
        let nod = <Self as NumberOfDeletedElements>::number_of_deleted_elements(table.arrow().arrow() as *const Self);
        let capacity = Self::capacity(table.arrow().arrow() as *mut Self);
        if nof.wrapping_add(nod) < capacity {
            return MaybeHandle::from_handle(table);
        }
        let new_capacity: i32 = if capacity == 0 {
            // step from empty to minimum proper size
            INITIAL_CAPACITY
        } else if nod >= capacity >> 1 {
            // Don't need to grow if we can simply clear out deleted entries instead.
            // Note that we can't compact in place, though, so we always allocate
            // a new table.
            capacity
        } else {
            capacity << 1
        };
        <Derived as RehashOrderedHashSet<Handle<Derived>, MaybeHandle<Derived>>>::rehash(isolate, table, new_capacity)
    }

    /// Returns an OrderedHashTable (possibly |table|) that's shrunken
    /// if possible.
    pub unsafe fn shrink_direct_handle(isolate: *mut Isolate, table: DirectHandle<Derived>) -> DirectHandle<Derived>
    where
        Self: NumberOfElements + NumberOfBuckets,
        Derived: RehashOrderedHashSet<DirectHandle<Derived>, MaybeDirectHandle<Derived>>,
    {
        // DCHECK(!table->is_obsolete());
        let nof = <Self as NumberOfElements>::number_of_elements(table.arrow().arrow().arrow() as *const Self);
        let capacity = Self::capacity(table.arrow().arrow().arrow() as *mut Self);
        if nof >= capacity >> 2 {
            return table;
        }
        <Derived as RehashOrderedHashSet<DirectHandle<Derived>, MaybeDirectHandle<Derived>>>::rehash(
            isolate,
            table,
            capacity / 2,
        )
        .to_handle_checked()
    }

    pub unsafe fn shrink(isolate: *mut Isolate, table: Handle<Derived>) -> Handle<Derived>
    where
        Self: NumberOfElements + NumberOfBuckets,
        Derived: RehashOrderedHashSet<Handle<Derived>, MaybeHandle<Derived>>,
    {
        // DCHECK(!table->is_obsolete());
        let nof = <Self as NumberOfElements>::number_of_elements(table.arrow().arrow() as *const Self);
        let capacity = Self::capacity(table.arrow().arrow() as *mut Self);
        if nof >= capacity >> 2 {
            return table;
        }
        <Derived as RehashOrderedHashSet<Handle<Derived>, MaybeHandle<Derived>>>::rehash(isolate, table, capacity / 2)
            .to_handle_checked()
    }

    /// Returns a new empty OrderedHashTable and records the clearing so that
    /// existing iterators can be updated.
    pub unsafe fn clear<const N: i32, const M: i32>(isolate: *mut Isolate, table: Handle<Derived>) -> Handle<Derived>
    where
        Self: HashTableStartIndex + NumberOfBuckets,
        Derived: GetMap,
    {
        // DCHECK(!table->is_obsolete());
        let allocation_type: AllocationType = if HeapLayout::in_young_generation_heap_object(table.deref().base) {
            AllocationType::Young
        } else {
            AllocationType::Old
        };
        let new_table = Self::allocate::<N, M>(isolate, INITIAL_CAPACITY, allocation_type).to_handle_checked();
        if <Self as NumberOfBuckets>::number_of_buckets(table.arrow().arrow() as *const Self) > 0 {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::set_next_table::<M>(table.arrow().arrow() as *mut Self, new_table.deref());
            Self::set_number_of_deleted_elements::<M>(table.arrow().arrow() as *mut Self, CLEARED_TABLE_SENTINEL);
        }
        new_table
    }

    pub unsafe fn find_entry<const N: i32, const M: i32>(
        this: *mut Self,
        isolate: *mut Isolate,
        key: TaggedObject,
    ) -> InternalIndex
    where
        Self: NumberOfElements + NumberOfBuckets + HashTableStartIndex,
    {
        if <Self as NumberOfElements>::number_of_elements(this) == 0 {
            // This is not just an optimization but also ensures that we do the right
            // thing if Capacity() == 0
            return InternalIndex::not_found();
        }
        let hash = Object::get_hash(key);
        // If the object does not have an identity hash, it was never used as a key
        if is_undefined_object(hash) {
            return InternalIndex::not_found();
        }
        // DCHECK(is_smi(hash));
        // Walk the chain in the bucket to find the key.
        let mut raw_entry = Self::hash_to_entry_raw(this, Smi::to_int(hash));
        while raw_entry != NOT_FOUND {
            let candidate_key = Self::key_at::<N>(this, InternalIndex::new(raw_entry as usize));
            if Object::same_value_zero(candidate_key, key) {
                return InternalIndex::new(raw_entry as usize);
            }
            raw_entry = Self::next_chain_entry_raw::<N, M>(this, raw_entry);
        }
        InternalIndex::not_found()
    }

    pub unsafe fn rehash<const N: i32, const M: i32, const K: i32>(
        isolate: *mut Isolate,
        table: DirectHandle<Derived>,
    ) -> MaybeDirectHandle<Derived>
    where
        Derived: Allocate,
        Self: NumberOfElements + NumberOfDeletedElements + HashTableStartIndex + NumberOfBuckets,
    {
        Self::rehash_with_new_capacity::<N, M, K>(
            isolate,
            table,
            Self::capacity(table.arrow().arrow().arrow() as *mut Self),
        )
    }

    pub unsafe fn rehash_handle<const N: i32, const M: i32, const K: i32>(
        isolate: *mut Isolate,
        table: Handle<Derived>,
    ) -> MaybeHandle<Derived>
    where
        Derived: Allocate,
        Self: NumberOfElements + NumberOfDeletedElements + HashTableStartIndex + NumberOfBuckets,
    {
        Self::rehash_with_new_capacity_handle::<N, M, K>(
            isolate,
            table,
            Self::capacity(table.arrow().arrow() as *mut Self),
        )
    }

    pub unsafe fn rehash_with_new_capacity<const N: i32, const M: i32, const K: i32>(
        isolate: *mut Isolate,
        table: DirectHandle<Derived>,
        new_capacity: i32,
    ) -> MaybeDirectHandle<Derived>
    where
        Derived: Allocate,
        Self: NumberOfElements + NumberOfDeletedElements + HashTableStartIndex + NumberOfBuckets,
    {
        // DCHECK(!table->is_obsolete());
        let new_table_candidate = MaybeDirectHandle::from_maybe_handle(<Derived as Allocate>::allocate(
            isolate,
            new_capacity,
            if HeapLayout::in_young_generation_heap_object(table.deref().base) {
                AllocationType::Young
            } else {
                AllocationType::Old
            },
        ));
        let mut new_table = DirectHandle::<Derived>::new();
        if !new_table_candidate.to_handle(&raw mut new_table) {
            return new_table_candidate;
        }
        let mut new_entry: i32 = 0;
        let mut removed_holes_index: i32 = 0;
        let mut range = Self::iterate_entries(table.arrow().arrow().arrow() as *mut Self);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let old_entry = InternalIndex::deref(&raw mut begin);
                let old_entry_raw = old_entry.as_int();
                let key = Self::key_at::<N>(table.arrow().arrow().arrow() as *mut Self, old_entry);
                if is_hash_table_hole_object(key) {
                    Self::set_removed_index_at(
                        table.arrow().arrow().arrow() as *mut Self,
                        removed_holes_index,
                        old_entry_raw,
                    );
                    removed_holes_index = removed_holes_index.wrapping_add(1);
                    break 'next;
                }
                let bucket = Self::hash_to_bucket(
                    new_table.arrow().arrow().arrow() as *mut Self,
                    Smi::to_int(Object::get_hash(key)),
                );
                let chain_entry = <TaggedArrayBase<FixedArray, Object>>::get(
                    new_table.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    <Self as HashTableStartIndex>::hash_table_start_index().wrapping_add(bucket) as u32,
                );
                <TaggedArrayBase<FixedArray, Object>>::set(
                    new_table.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    <Self as HashTableStartIndex>::hash_table_start_index().wrapping_add(bucket) as u32,
                    Smi::from_int(new_entry),
                );
                let new_index =
                    Self::entry_to_index_raw::<N>(new_table.arrow().arrow().arrow() as *mut Self, new_entry);
                let old_index =
                    Self::entry_to_index_raw::<N>(table.arrow().arrow().arrow() as *mut Self, old_entry_raw);
                for i in 0..ENTRYSIZE {
                    let value = <TaggedArrayBase<FixedArray, Object>>::get(
                        table.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        old_index.wrapping_add(i) as u32,
                    );
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        new_table.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        new_index.wrapping_add(i) as u32,
                        value,
                        DEFAULT_MODE,
                    );
                }
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    new_table.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    new_index.wrapping_add(M) as u32,
                    chain_entry,
                    DEFAULT_MODE,
                );
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::inc(&raw mut begin);
        }
        // DCHECK_EQ(table->NumberOfDeletedElements(), removed_holes_index);
        Self::set_number_of_elements::<K>(
            new_table.arrow().arrow().arrow() as *mut Self,
            <Self as NumberOfElements>::number_of_elements(table.arrow().arrow().arrow() as *const Self),
        );
        if <Self as NumberOfBuckets>::number_of_buckets(table.arrow().arrow().arrow() as *const Self) > 0 {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::set_next_table::<K>(table.arrow().arrow().arrow() as *mut Self, new_table.deref());
        }
        new_table_candidate
    }

    pub unsafe fn rehash_with_new_capacity_handle<const N: i32, const M: i32, const K: i32>(
        isolate: *mut Isolate,
        table: Handle<Derived>,
        new_capacity: i32,
    ) -> MaybeHandle<Derived>
    where
        Derived: Allocate,
        Self: NumberOfElements + NumberOfDeletedElements + HashTableStartIndex + NumberOfBuckets,
    {
        // DCHECK(!table->is_obsolete());
        let new_table_candidate = <Derived as Allocate>::allocate(
            isolate,
            new_capacity,
            if HeapLayout::in_young_generation_heap_object(table.deref().base) {
                AllocationType::Young
            } else {
                AllocationType::Old
            },
        );
        let mut new_table = DirectHandle::<Derived>::new();
        if !new_table_candidate.to_handle_direct_handle(&raw mut new_table) {
            return new_table_candidate;
        }
        let mut new_entry: i32 = 0;
        let mut removed_holes_index: i32 = 0;
        let mut range = Self::iterate_entries(table.arrow().arrow() as *mut Self);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let old_entry = InternalIndex::deref(&raw mut begin);
                let old_entry_raw = old_entry.as_int();
                let key = Self::key_at::<N>(table.arrow().arrow() as *mut Self, old_entry);
                if is_hash_table_hole_object(key) {
                    Self::set_removed_index_at(table.arrow().arrow() as *mut Self, removed_holes_index, old_entry_raw);
                    removed_holes_index = removed_holes_index.wrapping_add(1);
                    break 'next;
                }
                let bucket = Self::hash_to_bucket(
                    new_table.arrow().arrow().arrow() as *mut Self,
                    Smi::to_int(Object::get_hash(key)),
                );
                let chain_entry = <TaggedArrayBase<FixedArray, Object>>::get(
                    new_table.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                    <Self as HashTableStartIndex>::hash_table_start_index().wrapping_add(bucket) as u32,
                );
                <TaggedArrayBase<FixedArray, Object>>::set(
                    new_table.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    <Self as HashTableStartIndex>::hash_table_start_index().wrapping_add(bucket) as u32,
                    Smi::from_int(new_entry),
                );
                let new_index =
                    Self::entry_to_index_raw::<N>(new_table.arrow().arrow().arrow() as *mut Self, new_entry);
                let old_index = Self::entry_to_index_raw::<N>(table.arrow().arrow() as *mut Self, old_entry_raw);
                for i in 0..ENTRYSIZE {
                    let value = <TaggedArrayBase<FixedArray, Object>>::get(
                        table.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        old_index.wrapping_add(i) as u32,
                    );
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        new_table.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        new_index.wrapping_add(i) as u32,
                        value,
                        DEFAULT_MODE,
                    );
                }
                <TaggedArrayBase<FixedArray, Object>>::set_value(
                    new_table.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                    new_index.wrapping_add(M) as u32,
                    chain_entry,
                    DEFAULT_MODE,
                );
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::inc(&raw mut begin);
        }
        // DCHECK_EQ(table->NumberOfDeletedElements(), removed_holes_index);
        Self::set_number_of_elements::<K>(
            new_table.arrow().arrow().arrow() as *mut Self,
            <Self as NumberOfElements>::number_of_elements(table.arrow().arrow() as *const Self),
        );
        if <Self as NumberOfBuckets>::number_of_buckets(table.arrow().arrow() as *const Self) > 0 {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::set_next_table::<K>(table.arrow().arrow() as *mut Self, new_table.deref());
        }
        new_table_candidate
    }

    pub unsafe fn delete<const N: i32, const M: i32, const K: i32>(
        isolate: *mut Isolate,
        table: Tagged<Derived>,
        key: TaggedObject,
    ) -> bool
    where
        Self: NumberOfElements + NumberOfBuckets + HashTableStartIndex + NumberOfDeletedElements,
    {
        let entry = Self::find_entry::<N, M>(table.arrow() as *mut Self, isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let nof = <Self as NumberOfElements>::number_of_elements(table.arrow() as *const Self);
        let nod = <Self as NumberOfDeletedElements>::number_of_deleted_elements(table.arrow() as *const Self);
        let index = Self::entry_to_index::<N>(table.arrow() as *mut Self, entry);
        let hash_table_hole =
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).hash_table_hole_value().base.base.base);
        for i in 0..ENTRYSIZE {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                index.wrapping_add(i) as u32,
                hash_table_hole,
                DEFAULT_MODE,
            );
        }
        Self::set_number_of_elements::<K>(table.arrow() as *mut Self, nof.wrapping_sub(1));
        Self::set_number_of_deleted_elements::<K>(table.arrow() as *mut Self, nod.wrapping_add(1));
        true
    }
}

pub const NOT_FOUND: i32 = -1;

/// The minimum capacity. Note that despite this value, 0 is also a permitted
/// capacity, indicating a table without any storage for elements.
pub const INITIAL_CAPACITY: i32 = 4;

pub const LOAD_FACTOR: i32 = 2;

/// NumberOfDeletedElements is set to CLEARED_TABLE_SENTINEL when
/// the table is cleared, which allows iterator transitions to
/// optimize that case.
pub const CLEARED_TABLE_SENTINEL: i32 = -1;

rt::forward!(OrderedHashTable<OrderedHashMap, 2> as NumberOfElements: number_of_elements(this: *const Self) -> i32 = Self::number_of_elements);
rt::forward!(OrderedHashTable<OrderedHashSet, 1> as NumberOfElements: number_of_elements(this: *const Self) -> i32 = Self::number_of_elements);
rt::forward!(OrderedHashTable<OrderedNameDictionary, 3> as NumberOfElements: number_of_elements(this: *const Self) -> i32 = Self::number_of_elements);
rt::forward!(OrderedHashTable<OrderedHashMap, 2> as NumberOfDeletedElements: number_of_deleted_elements(this: *const Self) -> i32 = Self::number_of_deleted_elements);
rt::forward!(OrderedHashTable<OrderedHashSet, 1> as NumberOfDeletedElements: number_of_deleted_elements(this: *const Self) -> i32 = Self::number_of_deleted_elements);
rt::forward!(OrderedHashTable<OrderedNameDictionary, 3> as NumberOfDeletedElements: number_of_deleted_elements(this: *const Self) -> i32 = Self::number_of_deleted_elements);
rt::forward!(OrderedHashTable<OrderedHashMap, 2> as NumberOfBuckets: number_of_buckets(this: *const Self) -> i32 = Self::number_of_buckets);
rt::forward!(OrderedHashTable<OrderedHashSet, 1> as NumberOfBuckets: number_of_buckets(this: *const Self) -> i32 = Self::number_of_buckets);
rt::forward!(OrderedHashTable<OrderedNameDictionary, 3> as NumberOfBuckets: number_of_buckets(this: *const Self) -> i32 = Self::number_of_buckets);
rt::forward!(OrderedHashTable<OrderedHashMap, 2> as HashTableStartIndex: hash_table_start_index() -> i32 = Self::hash_table_start_index);
rt::forward!(OrderedHashTable<OrderedHashSet, 1> as HashTableStartIndex: hash_table_start_index() -> i32 = Self::hash_table_start_index);
rt::forward!(OrderedHashTable<OrderedNameDictionary, 3> as HashTableStartIndex: hash_table_start_index() -> i32 = Self::hash_table_start_index);
rt::forward!(OrderedHashTable<OrderedHashMap, 2> as NumberOfElementsOffset: number_of_elements_offset() -> i32 = Self::number_of_elements_offset);
#[cfg(feature = "builtins")]
rt::forward!(OrderedHashTable<OrderedHashSet, 1> as NumberOfElementsOffset: number_of_elements_offset() -> i32 = Self::number_of_elements_offset);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashSet {
    pub base: OrderedHashTable<OrderedHashSet, 1>,
}

impl OrderedHashSet {
    pub const PREFIX_SIZE: i32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashMap {
    pub base: OrderedHashTable<OrderedHashMap, 2>,
}

impl OrderedHashMap {
    pub const VALUE_OFFSET: i32 = 1;

    pub const PREFIX_SIZE: i32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallOrderedHashTable {
    pub base: HeapObject,
}
const _: () = assert!(SmallOrderedHashTable::MAX_CAPACITY < SmallOrderedHashTable::NOT_FOUND as i32);

impl SmallOrderedHashTable {
    pub const MIN_CAPACITY: i32 = 4;

    pub const NOT_FOUND: u8 = 0xFF;

    /// We use the value 255 to indicate NOT_FOUND for chain and bucket
    /// values, which means that this value can't be used a valid
    /// index.
    pub const MAX_CAPACITY: i32 = 254;

    /// The load factor is used to derive the number of buckets from
    /// capacity during Allocation. We also depend on this to calaculate
    /// the capacity from number of buckets after allocation. If we
    /// decide to change LOAD_FACTOR to something other than 2, capacity
    /// should be stored as another field of this object.
    pub const LOAD_FACTOR: i32 = 2;

    /// Our growth strategy involves doubling the capacity until we reach
    /// MAX_CAPACITY, but since the MAX_CAPACITY is always less than 256,
    /// we will never fully utilize this table. We special case for 256,
    /// by changing the new capacity to be MAX_CAPACITY in
    /// SmallOrderedHashTable::Grow.
    pub const GROWTH_HACK: i32 = 256;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallOrderedHashTableImpl<Derived> {
    pub base: SmallOrderedHashTable,
    pub _of: PhantomData<Derived>,
}

impl<Derived: Copy> SmallOrderedHashTableImpl<Derived> {
    /// Returns total size in bytes required for a table of given
    /// capacity.
    #[inline]
    pub unsafe fn size_for<const N: i32, const M: i32>(capacity: i32) -> i32 {
        // DCHECK_GE(capacity, MIN_CAPACITY);
        // DCHECK_LE(capacity, kMaxCapacity);
        let data_table_size = Self::data_table_size_for::<N>(capacity);
        let hash_table_size = capacity / SmallOrderedHashTable::LOAD_FACTOR;
        let chain_table_size = capacity;
        let total_size = Self::data_table_start_offset::<M>()
            .wrapping_add(data_table_size)
            .wrapping_add(hash_table_size)
            .wrapping_add(chain_table_size);
        round_up_value_i32(total_size, TAGGED_SIZE as isize)
    }

    /// Returns the number elements that can fit into the allocated table.
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> i32
    where
        Self: NumberOfBuckets_2,
    {
        let capacity =
            <Self as NumberOfBuckets_2>::number_of_buckets(this).wrapping_mul(SmallOrderedHashTable::LOAD_FACTOR);
        // DCHECK_GE(capacity, MIN_CAPACITY);
        // DCHECK_LE(capacity, kMaxCapacity);
        capacity
    }

    #[inline]
    pub unsafe fn iterate_entries(this: *mut Self) -> InternalIndexRange
    where
        Self: NumberOfElements_2 + NumberOfDeletedElements_2,
    {
        InternalIndexRange::new(Self::used_capacity(this) as usize)
    }

    /// TODO(gsathya): Calculate all the various possible values for this
    /// at compile time since capacity can only be 4 different values.
    #[inline]
    pub unsafe fn get_buckets_start_offset<const N: i32, const M: i32>(this: *const Self) -> i32
    where
        Self: NumberOfBuckets_2,
    {
        let capacity = Self::capacity(this);
        let data_table_size = Self::data_table_size_for::<N>(capacity);
        Self::data_table_start_offset::<M>().wrapping_add(data_table_size)
    }

    #[inline]
    pub unsafe fn get_hash_table_start_address<const N: i32, const M: i32>(this: *const Self, capacity: i32) -> usize {
        HeapObject::field_address(
            &raw const (*this).base.base,
            Self::data_table_start_offset::<N>().wrapping_add(Self::data_table_size_for::<M>(capacity)) as usize,
        )
    }

    #[inline]
    pub unsafe fn set_first_entry<const N: i32, const M: i32>(this: *mut Self, bucket: i32, value: u8)
    where
        Self: NumberOfBuckets_2,
    {
        // DCHECK_LE(static_cast<unsigned>(bucket), NumberOfBuckets());
        Self::set_byte(this, Self::get_buckets_start_offset::<N, M>(this), bucket, value);
    }

    #[inline]
    // DCHECK_LE(static_cast<unsigned>(bucket), NumberOfBuckets());
    pub unsafe fn get_first_entry<const N: i32, const M: i32>(this: *const Self, bucket: i32) -> i32
    where
        Self: NumberOfBuckets_2,
    {
        Self::get_byte(this, Self::get_buckets_start_offset::<N, M>(this), bucket) as i32
    }

    /// TODO(gsathya): Calculate all the various possible values for this
    /// at compile time since capacity can only be 4 different values.
    #[inline]
    pub unsafe fn get_chain_table_offset<const N: i32, const M: i32>(this: *const Self) -> i32
    where
        Self: NumberOfBuckets_2,
    {
        let nof_buckets = <Self as NumberOfBuckets_2>::number_of_buckets(this);
        let capacity = nof_buckets.wrapping_mul(SmallOrderedHashTable::LOAD_FACTOR);
        // DCHECK_EQ(Capacity(), capacity);
        let data_table_size = Self::data_table_size_for::<N>(capacity);
        let hash_table_size = nof_buckets;
        Self::data_table_start_offset::<M>().wrapping_add(data_table_size).wrapping_add(hash_table_size)
    }

    #[inline]
    pub unsafe fn set_next_entry<const N: i32, const M: i32>(this: *mut Self, entry: i32, next_entry: i32)
    where
        Self: NumberOfBuckets_2,
    {
        // DCHECK_LT(static_cast<unsigned>(entry), Capacity());
        // DCHECK_GE(static_cast<unsigned>(next_entry), 0);
        // DCHECK(next_entry <= Capacity() || next_entry == kNotFound);
        Self::set_byte(this, Self::get_chain_table_offset::<N, M>(this), entry, next_entry as u8);
    }

    #[inline]
    // DCHECK_LT(entry, Capacity());
    pub unsafe fn get_next_entry<const N: i32, const M: i32>(this: *const Self, entry: i32) -> i32
    where
        Self: NumberOfBuckets_2,
    {
        Self::get_byte(this, Self::get_chain_table_offset::<N, M>(this), entry) as i32
    }

    #[inline]
    pub unsafe fn hash_to_bucket(this: *const Self, hash: i32) -> i32
    where
        Self: NumberOfBuckets_2,
    {
        hash & <Self as NumberOfBuckets_2>::number_of_buckets(this).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn hash_to_first_entry<const N: i32, const M: i32>(this: *const Self, hash: i32) -> i32
    where
        Self: NumberOfBuckets_2,
    {
        let bucket = Self::hash_to_bucket(this, hash);
        let entry = Self::get_first_entry::<N, M>(this, bucket);
        // DCHECK(entry < Capacity() || entry == kNotFound);
        entry
    }

    #[inline]
    pub unsafe fn prefix_offset() -> i32 { size_of::<HeapObject>() as i32 }

    #[inline]
    pub unsafe fn number_of_elements_offset<const N: i32>() -> i32 {
        Self::prefix_offset().wrapping_add(N * TAGGED_SIZE)
    }

    #[inline]
    pub unsafe fn number_of_deleted_elements_offset<const N: i32>() -> i32 {
        Self::number_of_elements_offset::<N>().wrapping_add(ONE_BYTE_SIZE)
    }

    #[inline]
    pub unsafe fn number_of_buckets_offset<const N: i32>() -> i32 {
        Self::number_of_deleted_elements_offset::<N>().wrapping_add(ONE_BYTE_SIZE)
    }

    #[inline]
    pub unsafe fn padding_offset<const N: i32>() -> i32 {
        Self::number_of_buckets_offset::<N>().wrapping_add(ONE_BYTE_SIZE)
    }

    #[inline]
    pub unsafe fn padding_size<const N: i32>() -> usize {
        round_up_i32::<4, { -4 }>(Self::padding_offset::<N>()).wrapping_sub(Self::padding_offset::<N>()) as usize
    }

    #[inline]
    pub unsafe fn data_table_start_offset<const N: i32>() -> i32 {
        Self::padding_offset::<N>().wrapping_add(Self::padding_size::<N>() as i32)
    }

    #[inline]
    pub unsafe fn data_table_size_for<const N: i32>(capacity: i32) -> i32 {
        capacity.wrapping_mul(N).wrapping_mul(TAGGED_SIZE)
    }

    /// This is used for accessing the non |DataTable| part of the
    /// structure.
    #[inline]
    // DCHECK(offset < data_table_start_offset() || offset >= get_buckets_start_offset());
    pub unsafe fn get_byte(this: *const Self, offset: i32, index: i32) -> u8 {
        HeapObject::read_field::<u8>(&raw const (*this).base.base, offset.wrapping_add(index * ONE_BYTE_SIZE) as usize)
    }

    #[inline]
    pub unsafe fn set_byte(this: *mut Self, offset: i32, index: i32, value: u8) {
        // DCHECK(offset < data_table_start_offset() || offset >= get_buckets_start_offset());
        HeapObject::write_field(
            &raw const (*this).base.base,
            offset.wrapping_add(index * ONE_BYTE_SIZE) as usize,
            value,
        );
    }

    #[inline]
    pub unsafe fn get_data_entry_offset<const N: i32, const M: i32>(
        this: *const Self,
        entry: i32,
        relative_index: i32,
    ) -> i32 {
        // DCHECK_LT(entry, Capacity());
        let offset_in_datatable = entry.wrapping_mul(N).wrapping_mul(TAGGED_SIZE);
        let offset_in_entry = relative_index.wrapping_mul(TAGGED_SIZE);
        Self::data_table_start_offset::<M>().wrapping_add(offset_in_datatable).wrapping_add(offset_in_entry)
    }

    #[inline]
    pub unsafe fn used_capacity(this: *const Self) -> i32
    where
        Self: NumberOfElements_2 + NumberOfDeletedElements_2,
    {
        let used = <Self as NumberOfElements_2>::number_of_elements(this)
            .wrapping_add(<Self as NumberOfDeletedElements_2>::number_of_deleted_elements(this));
        // DCHECK_LE(used, Capacity());
        used
    }

    #[inline(always)]
    pub unsafe fn key_at<const N: i32, const M: i32, const K: i32>(
        this: *const Self,
        entry: InternalIndex,
    ) -> TaggedObject {
        // DCHECK_LT(entry.as_int(), Capacity());
        let entry_offset = Self::get_data_entry_offset::<N, M>(this, entry.as_int(), K);
        <TaggedField<Object>>::load_2(TaggedHeapObject::from_heap_object(&raw const (*this).base.base), entry_offset)
    }

    #[inline(always)]
    pub unsafe fn get_data_entry<const N: i32, const M: i32>(
        this: *mut Self,
        entry: i32,
        relative_index: i32,
    ) -> TaggedObject {
        // DCHECK_LT(entry, Capacity());
        // DCHECK_LE(static_cast<unsigned>(relative_index), Derived::ENTRY_SIZE);
        let entry_offset = Self::get_data_entry_offset::<N, M>(this, entry, relative_index);
        <TaggedField<Object>>::load_2(TaggedHeapObject::from_heap_object(&raw const (*this).base.base), entry_offset)
    }

    pub unsafe fn set_data_entry<const N: i32, const M: i32>(
        this: *mut Self,
        entry: i32,
        relative_index: i32,
        value: TaggedObject,
    ) {
        // DCHECK_NE(kNotFound, entry);
        let entry_offset = Self::get_data_entry_offset::<N, M>(this, entry, relative_index);
        <TaggedField<Object>>::relaxed_store_i32(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base),
            entry_offset,
            value,
        );
        // DCHECK(TrustedHeapLayout::IsOwnedByAnyHeap(object));
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot_object(
            &raw mut (*this).base.base,
            HeapObject::raw_maybe_weak_field(Tagged::from_ptr(this).arrow() as *const HeapObject, entry_offset),
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn initialize<const N: i32, const M: i32>(this: *mut Self, isolate: *mut Isolate, capacity: i32)
    where
        Self: SetNumberOfBuckets + SetNumberOfElements + SetNumberOfDeletedElements,
    {
        let num_buckets = capacity / SmallOrderedHashTable::LOAD_FACTOR;
        let num_chains = capacity;
        <Self as SetNumberOfBuckets>::set_number_of_buckets(this, num_buckets);
        <Self as SetNumberOfElements>::set_number_of_elements(this, 0);
        <Self as SetNumberOfDeletedElements>::set_number_of_deleted_elements(this, 0);
        rt::memset_inline(
            HeapObject::field_address(&raw const (*this).base.base, Self::padding_offset::<N>() as usize)
                as *mut rt::c_void,
            0i32,
            Self::padding_size::<N>(),
        );
        let hashtable_start = Self::get_hash_table_start_address::<N, M>(this, capacity);
        rt::memset(
            hashtable_start as *mut u8 as *mut rt::c_void,
            SmallOrderedHashTable::NOT_FOUND as i32,
            num_buckets.wrapping_add(num_chains) as usize,
        );
        memset_tagged_slot_base(
            HeapObject::raw_field(&raw const (*this).base.base, Self::data_table_start_offset::<N>()).base,
            TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).the_hole_value()),
            capacity.wrapping_mul(M) as usize,
        );
    }

    /// Returns a true if the OrderedHashTable contains the key
    pub unsafe fn has_key<const N: i32, const M: i32, const K: i32>(
        this: *mut Self,
        isolate: *mut Isolate,
        key: DirectHandle<Object>,
    ) -> bool
    where
        Self: NumberOfBuckets_2,
    {
        Self::find_entry_2::<N, M, K>(this, isolate, key.deref_object()).is_found()
    }

    /// Returns a true value if the table contains the key and
    /// the key has been deleted. This does not shrink the table.
    pub unsafe fn delete<const N: i32, const M: i32>(
        isolate: *mut Isolate,
        table: Tagged<Derived>,
        key: TaggedObject,
    ) -> bool
    where
        Self: FindEntry
            + NumberOfElements_2
            + NumberOfDeletedElements_2
            + SetNumberOfElements
            + SetNumberOfDeletedElements,
    {
        let entry = <Self as FindEntry>::find_entry(table.arrow() as *mut Self, isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let nof = <Self as NumberOfElements_2>::number_of_elements(table.arrow() as *const Self);
        let nod = <Self as NumberOfDeletedElements_2>::number_of_deleted_elements(table.arrow() as *const Self);
        let the_hole =
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).the_hole_value().base.base.base);
        for j in 0..N {
            Self::set_data_entry::<N, M>(table.arrow() as *mut Self, entry.as_int(), j, the_hole);
        }
        <Self as SetNumberOfElements>::set_number_of_elements(table.arrow() as *mut Self, nof.wrapping_sub(1));
        <Self as SetNumberOfDeletedElements>::set_number_of_deleted_elements(
            table.arrow() as *mut Self,
            nod.wrapping_add(1),
        );
        true
    }

    pub unsafe fn rehash<const N: i32, const M: i32, const K: i32>(
        isolate: *mut Isolate,
        table: Handle<Derived>,
        new_capacity: i32,
    ) -> Handle<Derived>
    where
        Self: Allocate_2<Derived>
            + NumberOfElements_2
            + NumberOfDeletedElements_2
            + NumberOfBuckets_2
            + SetNumberOfElements,
    {
        // DCHECK_GE(kMaxCapacity, new_capacity);
        let new_table = <Self as Allocate_2<Derived>>::allocate(
            isolate,
            new_capacity,
            if HeapLayout::in_young_generation_heap_object(table.deref().base) {
                AllocationType::Young
            } else {
                AllocationType::Old
            },
        );
        let mut new_entry: i32 = 0;
        let mut range = Self::iterate_entries(table.arrow().arrow() as *mut Self);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let old_entry = InternalIndex::deref(&raw mut begin);
                let key = Self::key_at::<N, M, K>(table.arrow().arrow() as *const Self, old_entry);
                if is_the_hole_object(key) {
                    break 'next;
                }
                let hash = Smi::to_int(Object::get_hash(key));
                let bucket = Self::hash_to_bucket(new_table.arrow().arrow() as *const Self, hash);
                let chain = Self::get_first_entry::<N, M>(new_table.arrow().arrow() as *const Self, bucket);
                Self::set_first_entry::<N, M>(new_table.arrow().arrow() as *mut Self, bucket, new_entry as u8);
                Self::set_next_entry::<N, M>(new_table.arrow().arrow() as *mut Self, new_entry, chain);
                for i in 0..N {
                    let value = Self::get_data_entry::<N, M>(table.arrow().arrow() as *mut Self, old_entry.as_int(), i);
                    Self::set_data_entry::<N, M>(new_table.arrow().arrow() as *mut Self, new_entry, i, value);
                }
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::inc(&raw mut begin);
        }
        <Self as SetNumberOfElements>::set_number_of_elements(
            new_table.arrow().arrow() as *mut Self,
            <Self as NumberOfElements_2>::number_of_elements(table.arrow().arrow() as *const Self),
        );
        new_table
    }

    pub unsafe fn shrink(isolate: *mut Isolate, table: Handle<Derived>) -> Handle<Derived>
    where
        Self: NumberOfElements_2 + NumberOfBuckets_2,
        Derived: RehashSmallOrderedHashSet,
    {
        let nof = <Self as NumberOfElements_2>::number_of_elements(table.arrow().arrow() as *const Self);
        let capacity = Self::capacity(table.arrow().arrow() as *const Self);
        if nof >= capacity >> 2 {
            return table;
        }
        <Derived as RehashSmallOrderedHashSet>::rehash(isolate, table, capacity / 2)
    }

    /// Returns an SmallOrderedHashTable (possibly |table|) with enough
    /// space to add at least one new element. Returns empty handle if
    /// we've already reached max_capacity.
    pub unsafe fn grow(isolate: *mut Isolate, table: Handle<Derived>) -> MaybeHandle<Derived>
    where
        Self: NumberOfBuckets_2 + NumberOfDeletedElements_2,
        Derived: RehashSmallOrderedHashSet,
    {
        let capacity = Self::capacity(table.arrow().arrow() as *const Self);
        let mut new_capacity = capacity;
        // Don't need to grow if we can simply clear out deleted entries instead.
        // TODO(gsathya): Compact in place, instead of allocating a new table.
        if <Self as NumberOfDeletedElements_2>::number_of_deleted_elements(table.arrow().arrow() as *const Self)
            < capacity >> 1
        {
            new_capacity = capacity << 1;
            // The max capacity of our table is 254. We special case for 256 to
            // account for our growth strategy, otherwise we would only fill up
            // to 128 entries in our table.
            if new_capacity == SmallOrderedHashTable::GROWTH_HACK {
                new_capacity = SmallOrderedHashTable::MAX_CAPACITY;
            }
            // We need to migrate to a bigger hash table.
            if new_capacity > SmallOrderedHashTable::MAX_CAPACITY {
                return MaybeHandle::new();
            }
        }
        MaybeHandle::from_handle(<Derived as RehashSmallOrderedHashSet>::rehash(isolate, table, new_capacity))
    }

    pub unsafe fn find_entry_2<const N: i32, const M: i32, const K: i32>(
        this: *mut Self,
        isolate: *mut Isolate,
        key: TaggedObject,
    ) -> InternalIndex
    where
        Self: NumberOfBuckets_2,
    {
        let hash = Object::get_hash(key);
        if is_undefined_object(hash) {
            return InternalIndex::not_found();
        }
        // Walk the chain in the bucket to find the key.
        let mut raw_entry = Self::hash_to_first_entry::<N, M>(this, Smi::to_int(hash));
        while raw_entry != SmallOrderedHashTable::NOT_FOUND as i32 {
            let entry = InternalIndex::new(raw_entry as usize);
            let candidate_key = Self::key_at::<N, M, K>(this, entry);
            if Object::same_value_zero(candidate_key, key) {
                return entry;
            }
            raw_entry = Self::get_next_entry::<N, M>(this, raw_entry);
        }
        InternalIndex::not_found()
    }
}

impl SmallOrderedHashTableImpl<SmallOrderedHashMap> {
    /// Returns the number elements that are present in the table.
    #[inline]
    pub unsafe fn number_of_elements(this: *const Self) -> i32 {
        let nof_elements = (*(this as *const SmallOrderedHashMap)).number_of_elements as i32;
        // DCHECK_LE(nof_elements, Capacity());
        nof_elements
    }

    #[inline]
    pub unsafe fn number_of_deleted_elements(this: *const Self) -> i32 {
        let nof_deleted_elements = (*(this as *const SmallOrderedHashMap)).number_of_deleted_elements as i32;
        // DCHECK_LE(nof_deleted_elements, Capacity());
        nof_deleted_elements
    }

    #[inline]
    pub unsafe fn number_of_buckets(this: *const Self) -> i32 {
        (*(this as *const SmallOrderedHashMap)).number_of_buckets as i32
    }

    #[inline]
    pub unsafe fn set_number_of_buckets(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedHashMap)).number_of_buckets = num as u8;
    }

    #[inline]
    pub unsafe fn set_number_of_elements(this: *mut Self, num: i32) {
        // DCHECK_LE(static_cast<unsigned>(num), Capacity());
        (*(this as *mut SmallOrderedHashMap)).number_of_elements = num as u8;
    }

    #[inline]
    pub unsafe fn set_number_of_deleted_elements(this: *mut Self, num: i32) {
        // DCHECK_LE(static_cast<unsigned>(num), Capacity());
        (*(this as *mut SmallOrderedHashMap)).number_of_deleted_elements = num as u8;
    }

    pub unsafe fn allocate(
        isolate: *mut Isolate,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle<SmallOrderedHashMap> {
        Factory::new_small_ordered_hash_map(Isolate::factory(isolate), capacity, allocation)
    }
}

impl SmallOrderedHashTableImpl<SmallOrderedHashSet> {
    #[inline]
    pub unsafe fn number_of_elements(this: *const Self) -> i32 {
        let nof_elements = (*(this as *const SmallOrderedHashSet)).number_of_elements as i32;
        // DCHECK_LE(nof_elements, Capacity());
        nof_elements
    }

    #[inline]
    pub unsafe fn number_of_deleted_elements(this: *const Self) -> i32 {
        let nof_deleted_elements = (*(this as *const SmallOrderedHashSet)).number_of_deleted_elements as i32;
        // DCHECK_LE(nof_deleted_elements, Capacity());
        nof_deleted_elements
    }

    #[inline]
    pub unsafe fn number_of_buckets(this: *const Self) -> i32 {
        (*(this as *const SmallOrderedHashSet)).number_of_buckets as i32
    }

    #[inline]
    pub unsafe fn set_number_of_buckets(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedHashSet)).number_of_buckets = num as u8;
    }

    #[inline]
    pub unsafe fn set_number_of_elements(this: *mut Self, num: i32) {
        // DCHECK_LE(static_cast<unsigned>(num), Capacity());
        (*(this as *mut SmallOrderedHashSet)).number_of_elements = num as u8;
    }

    #[inline]
    pub unsafe fn set_number_of_deleted_elements(this: *mut Self, num: i32) {
        // DCHECK_LE(static_cast<unsigned>(num), Capacity());
        (*(this as *mut SmallOrderedHashSet)).number_of_deleted_elements = num as u8;
    }

    pub unsafe fn allocate(
        isolate: *mut Isolate,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle<SmallOrderedHashSet> {
        Factory::new_small_ordered_hash_set(Isolate::factory(isolate), capacity, allocation)
    }
}

impl SmallOrderedHashTableImpl<SmallOrderedNameDictionary> {
    #[inline]
    pub unsafe fn number_of_elements(this: *const Self) -> i32 {
        let nof_elements = (*(this as *const SmallOrderedNameDictionary)).number_of_elements as i32;
        // DCHECK_LE(nof_elements, Capacity());
        nof_elements
    }

    #[inline]
    pub unsafe fn number_of_deleted_elements(this: *const Self) -> i32 {
        let nof_deleted_elements = (*(this as *const SmallOrderedNameDictionary)).number_of_deleted_elements as i32;
        // DCHECK_LE(nof_deleted_elements, Capacity());
        nof_deleted_elements
    }

    #[inline]
    pub unsafe fn number_of_buckets(this: *const Self) -> i32 {
        (*(this as *const SmallOrderedNameDictionary)).number_of_buckets as i32
    }

    #[inline]
    pub unsafe fn set_number_of_buckets(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedNameDictionary)).number_of_buckets = num as u8;
    }

    #[inline]
    pub unsafe fn set_number_of_elements(this: *mut Self, num: i32) {
        // DCHECK_LE(static_cast<unsigned>(num), Capacity());
        (*(this as *mut SmallOrderedNameDictionary)).number_of_elements = num as u8;
    }

    #[inline]
    pub unsafe fn set_number_of_deleted_elements(this: *mut Self, num: i32) {
        // DCHECK_LE(static_cast<unsigned>(num), Capacity());
        (*(this as *mut SmallOrderedNameDictionary)).number_of_deleted_elements = num as u8;
    }

    pub unsafe fn allocate(
        isolate: *mut Isolate,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle<SmallOrderedNameDictionary> {
        Factory::new_small_ordered_name_dictionary(Isolate::factory(isolate), capacity, allocation)
    }

    pub unsafe fn find_entry(this: *mut Self, isolate: *mut Isolate, key: TaggedObject) -> InternalIndex {
        // DCHECK(is_unique_name(key));
        let raw_key = cast::<Name, Object, _, Tagged<Name>>(key);
        let mut raw_entry = Self::hash_to_first_entry::<
            { SmallOrderedNameDictionary::ENTRY_SIZE },
            { SmallOrderedNameDictionary::PREFIX_SIZE },
        >(this, Name::hash(raw_key.arrow()) as i32);
        // Walk the chain in the bucket to find the key.
        while raw_entry != SmallOrderedHashTable::NOT_FOUND as i32 {
            let entry = InternalIndex::new(raw_entry as usize);
            let candidate_key = Self::key_at::<
                { SmallOrderedNameDictionary::ENTRY_SIZE },
                { SmallOrderedNameDictionary::PREFIX_SIZE },
                { SmallOrderedNameDictionary::KEY_INDEX },
            >(this, entry);
            if candidate_key.base.eq(key.base) {
                return entry;
            }
            raw_entry = Self::get_next_entry::<
                { SmallOrderedNameDictionary::ENTRY_SIZE },
                { SmallOrderedNameDictionary::PREFIX_SIZE },
            >(this, raw_entry);
        }
        InternalIndex::not_found()
    }
}

pub trait NumberOfBuckets_2: Sized {
    unsafe fn number_of_buckets(this: *const Self) -> i32;
}

rt::forward!(SmallOrderedHashTableImpl<SmallOrderedHashMap> as NumberOfElements_2: number_of_elements(this: *const Self) -> i32 = Self::number_of_elements);
rt::forward!(SmallOrderedHashTableImpl<SmallOrderedHashSet> as NumberOfElements_2: number_of_elements(this: *const Self) -> i32 = Self::number_of_elements);
rt::forward!(SmallOrderedHashTableImpl<SmallOrderedNameDictionary> as NumberOfElements_2: number_of_elements(this: *const Self) -> i32 = Self::number_of_elements);
rt::forward!(SmallOrderedHashTableImpl<SmallOrderedHashMap> as NumberOfDeletedElements_2: number_of_deleted_elements(this: *const Self) -> i32 = Self::number_of_deleted_elements);
rt::forward!(SmallOrderedHashTableImpl<SmallOrderedHashSet> as NumberOfDeletedElements_2: number_of_deleted_elements(this: *const Self) -> i32 = Self::number_of_deleted_elements);
rt::forward!(SmallOrderedHashTableImpl<SmallOrderedNameDictionary> as NumberOfDeletedElements_2: number_of_deleted_elements(this: *const Self) -> i32 = Self::number_of_deleted_elements);
rt::forward!(SmallOrderedHashTableImpl<SmallOrderedHashMap> as NumberOfBuckets_2: number_of_buckets(this: *const Self) -> i32 = Self::number_of_buckets);
rt::forward!(SmallOrderedHashTableImpl<SmallOrderedHashSet> as NumberOfBuckets_2: number_of_buckets(this: *const Self) -> i32 = Self::number_of_buckets);
rt::forward!(SmallOrderedHashTableImpl<SmallOrderedNameDictionary> as NumberOfBuckets_2: number_of_buckets(this: *const Self) -> i32 = Self::number_of_buckets);
rt::forward!(SmallOrderedHashTableImpl<SmallOrderedHashMap> as SetNumberOfBuckets: set_number_of_buckets(this: *mut Self, num: i32) = Self::set_number_of_buckets);
rt::forward!(SmallOrderedHashTableImpl<SmallOrderedHashSet> as SetNumberOfBuckets: set_number_of_buckets(this: *mut Self, num: i32) = Self::set_number_of_buckets);
rt::forward!(SmallOrderedHashTableImpl<SmallOrderedNameDictionary> as SetNumberOfBuckets: set_number_of_buckets(this: *mut Self, num: i32) = Self::set_number_of_buckets);
rt::forward!(SmallOrderedHashTableImpl<SmallOrderedHashMap> as SetNumberOfElements: set_number_of_elements(this: *mut Self, num: i32) = Self::set_number_of_elements);
rt::forward!(SmallOrderedHashTableImpl<SmallOrderedHashSet> as SetNumberOfElements: set_number_of_elements(this: *mut Self, num: i32) = Self::set_number_of_elements);
rt::forward!(SmallOrderedHashTableImpl<SmallOrderedNameDictionary> as SetNumberOfElements: set_number_of_elements(this: *mut Self, num: i32) = Self::set_number_of_elements);
rt::forward!(SmallOrderedHashTableImpl<SmallOrderedHashMap> as SetNumberOfDeletedElements: set_number_of_deleted_elements(this: *mut Self, num: i32) = Self::set_number_of_deleted_elements);
rt::forward!(SmallOrderedHashTableImpl<SmallOrderedHashSet> as SetNumberOfDeletedElements: set_number_of_deleted_elements(this: *mut Self, num: i32) = Self::set_number_of_deleted_elements);
rt::forward!(SmallOrderedHashTableImpl<SmallOrderedNameDictionary> as SetNumberOfDeletedElements: set_number_of_deleted_elements(this: *mut Self, num: i32) = Self::set_number_of_deleted_elements);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallOrderedHashSet {
    pub base: SmallOrderedHashTableImpl<SmallOrderedHashSet>,
    pub number_of_elements: u8,
    pub number_of_deleted_elements: u8,
    pub number_of_buckets: u8,
    pub padding: [u8; 1],
    pub flexible_array_member_data: [TaggedMember<Object>; 0],
}

impl SmallOrderedHashSet {
    pub const KEY_INDEX: i32 = 0;

    pub const ENTRY_SIZE: i32 = 1;

    pub const PREFIX_SIZE: i32 = 0;
}

const _: () = assert!(SMALL_ORDERED_HASH_SET_MIN_CAPACITY == SmallOrderedHashTable::MIN_CAPACITY);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallOrderedHashMap {
    pub base: SmallOrderedHashTableImpl<SmallOrderedHashMap>,
    pub number_of_elements: u8,
    pub number_of_deleted_elements: u8,
    pub number_of_buckets: u8,
    pub padding: [u8; 1],
    pub flexible_array_member_data: [TaggedMember<Object>; 0],
}

impl SmallOrderedHashMap {
    pub const KEY_INDEX: i32 = 0;

    pub const VALUE_INDEX: i32 = 1;

    pub const ENTRY_SIZE: i32 = 2;

    pub const PREFIX_SIZE: i32 = 0;
}

const _: () = assert!(SMALL_ORDERED_HASH_MAP_MIN_CAPACITY == SmallOrderedHashTable::MIN_CAPACITY);

/// TODO(gsathya): Rename this to OrderedHashTable, after we rename
/// OrderedHashTable to LargeOrderedHashTable. Also set up a
/// OrderedHashSetBase class as a base class for the two tables and use
/// that instead of a HeapObject here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableHandler<SmallTable, LargeTable> {
    pub _empty: u8,
    pub _of: PhantomData<(SmallTable, LargeTable)>,
}

/// TODO(gsathya): Move this to OrderedHashTable
pub const ORDERED_HASH_TABLE_MIN_SIZE: i32 = SmallOrderedHashTable::GROWTH_HACK << 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashMapHandler {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashSetHandler {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedNameDictionary {
    pub base: OrderedHashTable<OrderedNameDictionary, 3>,
}

impl OrderedNameDictionary {
    pub const VALUE_OFFSET: i32 = 1;

    pub const PROPERTY_DETAILS_OFFSET: i32 = 2;

    pub const PREFIX_SIZE: i32 = 1;

    #[inline]
    pub unsafe fn hash_index() -> i32 { OrderedHashTable::<Self, 3>::prefix_index() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedNameDictionaryHandler {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallOrderedNameDictionary {
    pub base: SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
    pub hash: i32,
    pub padding_0: [i8; 0],
    pub number_of_elements: u8,
    pub number_of_deleted_elements: u8,
    pub number_of_buckets: u8,
    pub padding_1: [u8; 1],
    pub flexible_array_member_data: [TaggedMember<Object>; 0],
}

impl SmallOrderedNameDictionary {
    pub const KEY_INDEX: i32 = 0;

    pub const VALUE_INDEX: i32 = 1;

    pub const PROPERTY_DETAILS_INDEX: i32 = 2;

    pub const ENTRY_SIZE: i32 = 3;

    pub const PREFIX_SIZE: i32 = 1;
}

impl OrderedHashSet {
    #[inline]
    pub unsafe fn get_map(roots: *mut RootsTable) -> Handle<Map> {
        Handle::from_handle(RootsTable::ordered_hash_set_map(roots))
    }
}

rt::forward!(OrderedHashSet as GetMap: get_map(roots: *mut RootsTable) -> Handle<Map> = Self::get_map);

impl OrderedHashMap {
    #[inline]
    pub unsafe fn get_map(roots: *mut RootsTable) -> Handle<Map> {
        Handle::from_handle(RootsTable::ordered_hash_map_map(roots))
    }
}

rt::forward!(OrderedHashMap as GetMap: get_map(roots: *mut RootsTable) -> Handle<Map> = Self::get_map);

impl OrderedNameDictionary {
    #[inline]
    pub unsafe fn get_map(roots: *mut RootsTable) -> Handle<Map> {
        Handle::from_handle(RootsTable::ordered_name_dictionary_map(roots))
    }
}

rt::forward!(OrderedNameDictionary as GetMap: get_map(roots: *mut RootsTable) -> Handle<Map> = Self::get_map);

impl OrderedHashMap {
    #[inline]
    // DCHECK_LT(entry.as_int(), used_capacity());
    pub unsafe fn value_at(this: *mut Self, entry: InternalIndex) -> TaggedObject {
        <TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base.base,
            OrderedHashTable::entry_to_index::<{ OrderedHashTable::<Self, 2>::ENTRY_SIZE }>(
                this as *mut OrderedHashTable<Self, 2>,
                entry,
            )
            .wrapping_add(Self::VALUE_OFFSET) as u32,
        )
    }
}

impl OrderedNameDictionary {
    /// Returns the value for entry.
    #[inline]
    // DCHECK_LT(entry.as_int(), used_capacity());
    pub unsafe fn value_at(this: *mut Self, entry: InternalIndex) -> TaggedObject {
        <TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base.base,
            OrderedHashTable::entry_to_index::<{ OrderedHashTable::<Self, 3>::ENTRY_SIZE }>(
                this as *mut OrderedHashTable<Self, 3>,
                entry,
            )
            .wrapping_add(Self::VALUE_OFFSET) as u32,
        )
    }

    /// Set the value for entry.
    #[inline]
    pub unsafe fn value_at_put(this: *mut Self, entry: InternalIndex, value: TaggedObject) {
        // DCHECK_LT(entry.as_int(), used_capacity());
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            &raw mut (*this).base.base.base,
            OrderedHashTable::entry_to_index::<{ OrderedHashTable::<Self, 3>::ENTRY_SIZE }>(
                this as *mut OrderedHashTable<Self, 3>,
                entry,
            )
            .wrapping_add(Self::VALUE_OFFSET) as u32,
            value,
            DEFAULT_MODE,
        );
    }

    /// Returns the property details for the property at entry.
    #[inline]
    pub unsafe fn details_at(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        // DCHECK_LT(entry.as_int(), this->used_capacity());
        // TODO(gsathya): Optimize the cast away.
        PropertyDetails::from_smi(cast::<Smi, Object, _, _>(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base.base,
            OrderedHashTable::entry_to_index::<{ OrderedHashTable::<Self, 3>::ENTRY_SIZE }>(
                this as *mut OrderedHashTable<Self, 3>,
                entry,
            )
            .wrapping_add(Self::PROPERTY_DETAILS_OFFSET) as u32,
        )))
    }

    /// Set the details for entry.
    #[inline]
    pub unsafe fn details_at_put(this: *mut Self, entry: InternalIndex, value: PropertyDetails) {
        // DCHECK_LT(entry.as_int(), this->used_capacity());
        // TODO(gsathya): Optimize the cast away.
        <TaggedArrayBase<FixedArray, Object>>::set(
            &raw mut (*this).base.base.base,
            OrderedHashTable::entry_to_index::<{ OrderedHashTable::<Self, 3>::ENTRY_SIZE }>(
                this as *mut OrderedHashTable<Self, 3>,
                entry,
            )
            .wrapping_add(Self::PROPERTY_DETAILS_OFFSET) as u32,
            value.as_smi(),
        );
    }
}

impl SmallOrderedNameDictionary {
    /// Returns the value for entry.
    #[inline]
    pub unsafe fn value_at(this: *mut Self, entry: InternalIndex) -> TaggedObject {
        SmallOrderedHashTableImpl::get_data_entry::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(
            this as *mut SmallOrderedHashTableImpl<Self>,
            entry.as_int(),
            Self::VALUE_INDEX,
        )
    }

    /// Set the value for entry.
    #[inline]
    pub unsafe fn value_at_put(this: *mut Self, entry: InternalIndex, value: TaggedObject) {
        SmallOrderedHashTableImpl::set_data_entry::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(
            this as *mut SmallOrderedHashTableImpl<Self>,
            entry.as_int(),
            Self::VALUE_INDEX,
            value,
        );
    }

    /// Returns the property details for the property at entry.
    #[inline]
    pub unsafe fn details_at(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        // TODO(gsathya): Optimize the cast away. And store this in the data table.
        PropertyDetails::from_smi(cast::<Smi, Object, _, _>(SmallOrderedHashTableImpl::get_data_entry::<
            { Self::ENTRY_SIZE },
            { Self::PREFIX_SIZE },
        >(
            this as *mut SmallOrderedHashTableImpl<Self>,
            entry.as_int(),
            Self::PROPERTY_DETAILS_INDEX,
        )))
    }

    /// Set the details for entry.
    #[inline]
    pub unsafe fn details_at_put(this: *mut Self, entry: InternalIndex, value: PropertyDetails) {
        // TODO(gsathya): Optimize the cast away. And store this in the data table.
        SmallOrderedHashTableImpl::set_data_entry::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(
            this as *mut SmallOrderedHashTableImpl<Self>,
            entry.as_int(),
            Self::PROPERTY_DETAILS_INDEX,
            TaggedObject::from_tagged_impl(value.as_smi().base),
        );
    }
}

impl OrderedHashSet {
    #[inline]
    pub unsafe fn is(table: DirectHandle<HeapObject>) -> bool {
        is_ordered_hash_set_heap_object(table.deref_heap_object())
    }
}

impl OrderedHashMap {
    #[inline]
    pub unsafe fn is(table: DirectHandle<HeapObject>) -> bool { is_ordered_hash_map(table.deref_heap_object()) }
}

impl SmallOrderedHashSet {
    #[inline]
    pub unsafe fn is(table: DirectHandle<HeapObject>) -> bool { is_small_ordered_hash_set(table.deref_heap_object()) }
}

rt::forward!(SmallOrderedHashSet as Is: is(table: DirectHandle<HeapObject>) -> bool = Self::is);

impl SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn is(table: DirectHandle<HeapObject>) -> bool {
        is_small_ordered_name_dictionary(table.deref_heap_object())
    }
}

rt::forward!(SmallOrderedNameDictionary as Is: is(table: DirectHandle<HeapObject>) -> bool = Self::is);

impl SmallOrderedHashMap {
    #[inline]
    pub unsafe fn is(table: DirectHandle<HeapObject>) -> bool { is_small_ordered_hash_map(table.deref_heap_object()) }
}

rt::forward!(SmallOrderedHashMap as Is: is(table: DirectHandle<HeapObject>) -> bool = Self::is);

impl<Derived: Copy, TableType: Copy> OrderedHashTableIterator<Derived, TableType> {
    /// Returns the current key of the iterator. This should only be called when
    /// |HasMore| returns true.
    #[inline]
    pub unsafe fn current_key<const N: i32, const M: i32>(this: *mut Self) -> TaggedObject
    where
        OrderedHashTable<TableType, N>: HashTableStartIndex + NumberOfBuckets,
    {
        let table = cast::<TableType, Object, _, Tagged<TableType>>(JSCollectionIterator::table(
            this as *const JSCollectionIterator,
        ));
        let index = Smi::to_int(JSCollectionIterator::index(this as *const JSCollectionIterator));
        // DCHECK_LE(0, index);
        let entry = InternalIndex::new(index as usize);
        let key =
            OrderedHashTable::<TableType, N>::key_at::<M>(table.arrow() as *mut OrderedHashTable<TableType, N>, entry);
        // DCHECK(!is_hash_table_hole(key));
        key
    }

    /// Transitions the iterator to the non obsolete backing store. This is a NOP
    /// if the [table] is not obsolete.
    pub unsafe fn transition<const N: i32, const M: i32>(this: *mut Self)
    where
        OrderedHashTable<TableType, N>: NumberOfDeletedElements + HashTableStartIndex,
    {
        let mut table = cast::<TableType, Object, _, Tagged<TableType>>(JSCollectionIterator::table(
            this as *const JSCollectionIterator,
        ));
        if !OrderedHashTable::is_obsolete::<M>(table.arrow() as *mut OrderedHashTable<TableType, N>) {
            return;
        }
        let mut index = Smi::to_int(JSCollectionIterator::index(this as *const JSCollectionIterator));
        // DCHECK_LE(0, index);
        while OrderedHashTable::is_obsolete::<M>(table.arrow() as *mut OrderedHashTable<TableType, N>) {
            let next_table = OrderedHashTable::next_table::<M>(table.arrow() as *mut OrderedHashTable<TableType, N>);
            if index > 0 {
                let nod = <OrderedHashTable<TableType, N> as NumberOfDeletedElements>::number_of_deleted_elements(
                    table.arrow() as *const OrderedHashTable<TableType, N>,
                );
                if nod == CLEARED_TABLE_SENTINEL {
                    index = 0;
                } else {
                    let old_index = index;
                    for i in 0..nod {
                        let removed_index = OrderedHashTable::<TableType, N>::removed_index_at(
                            table.arrow() as *mut OrderedHashTable<TableType, N>,
                            i,
                        );
                        if removed_index >= old_index {
                            break;
                        }
                        index = index.wrapping_sub(1);
                    }
                }
            }
            table = next_table;
        }
        JSCollectionIterator::set_table(
            this as *mut JSCollectionIterator,
            TaggedObject::from_tagged_impl(table.base.base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        JSCollectionIterator::set_index(
            this as *mut JSCollectionIterator,
            TaggedObject::from_tagged_impl(Smi::from_int(index).base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    /// Whether the iterator has more elements. This needs to be called before
    /// calling |current_key| and/or |CurrentValue|.
    pub unsafe fn has_more<const N: i32, const M: i32, const K: i32>(this: *mut Self) -> bool
    where
        OrderedHashTable<TableType, N>:
            NumberOfDeletedElements + HashTableStartIndex + NumberOfElements + NumberOfBuckets,
        TableType: GetEmpty,
    {
        let ro_roots = get_read_only_roots();
        Self::transition::<N, M>(this);
        let table = cast::<TableType, Object, _, Tagged<TableType>>(JSCollectionIterator::table(
            this as *const JSCollectionIterator,
        ));
        let mut index = Smi::to_int(JSCollectionIterator::index(this as *const JSCollectionIterator));
        let used_capacity =
            OrderedHashTable::<TableType, N>::used_capacity(table.arrow() as *const OrderedHashTable<TableType, N>);
        while index < used_capacity
            && is_hash_table_hole_object(OrderedHashTable::<TableType, N>::key_at::<K>(
                table.arrow() as *mut OrderedHashTable<TableType, N>,
                InternalIndex::new(index as usize),
            ))
        {
            index += 1;
        }
        JSCollectionIterator::set_index(
            this as *mut JSCollectionIterator,
            TaggedObject::from_tagged_impl(Smi::from_int(index).base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        if index < used_capacity {
            return true;
        }
        JSCollectionIterator::set_table(
            this as *mut JSCollectionIterator,
            TaggedObject::from_tagged_impl(<TableType as GetEmpty>::get_empty(ro_roots).base),
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
        false
    }
}

impl SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn set_hash(this: *mut Self, hash: i32) {
        // DCHECK(PropertyArray::HashField::is_valid(hash));
        (*this).hash = hash;
    }

    #[inline]
    // DCHECK(PropertyArray::HashField::is_valid(hash));
    pub unsafe fn hash(this: *mut Self) -> i32 { (*this).hash }
}

impl OrderedNameDictionary {
    #[inline]
    pub unsafe fn set_hash(this: *mut Self, hash: i32) {
        // DCHECK(PropertyArray::HashField::is_valid(hash));
        <TaggedArrayBase<FixedArray, Object>>::set(
            &raw mut (*this).base.base.base,
            Self::hash_index() as u32,
            Smi::from_int(hash),
        );
    }

    #[inline]
    pub unsafe fn hash(this: *mut Self) -> i32 {
        let hash_obj =
            <TaggedArrayBase<FixedArray, Object>>::get(&raw const (*this).base.base.base, Self::hash_index() as u32);
        let hash = Smi::to_int(hash_obj);
        // DCHECK(PropertyArray::HashField::is_valid(hash));
        hash
    }
}

pub trait RehashOrderedHashSet<T, U>: Sized {
    unsafe fn rehash(isolate: *mut Isolate, table: T, new_capacity: i32) -> U;
}

pub trait NumberOfElements: Sized {
    unsafe fn number_of_elements(this: *const Self) -> i32;
}

pub trait NumberOfDeletedElements: Sized {
    unsafe fn number_of_deleted_elements(this: *const Self) -> i32;
}

impl<Derived: Copy, const ENTRYSIZE: i32> EnsureCapacityForAdding<DirectHandle<Derived>, MaybeDirectHandle<Derived>>
    for OrderedHashTable<Derived, ENTRYSIZE>
where
    Self: NumberOfElements + NumberOfDeletedElements + NumberOfBuckets,
    Derived: RehashOrderedHashSet<DirectHandle<Derived>, MaybeDirectHandle<Derived>>,
{
    #[inline(always)]
    unsafe fn ensure_capacity_for_adding(
        isolate: *mut Isolate,
        table: DirectHandle<Derived>,
    ) -> MaybeDirectHandle<Derived> {
        OrderedHashTable::<Derived, ENTRYSIZE>::ensure_capacity_for_adding_direct_handle(isolate, table)
    }
}

impl<Derived: Copy, const ENTRYSIZE: i32> EnsureCapacityForAdding<Handle<Derived>, MaybeHandle<Derived>>
    for OrderedHashTable<Derived, ENTRYSIZE>
where
    Self: NumberOfElements + NumberOfDeletedElements + NumberOfBuckets,
    Derived: RehashOrderedHashSet<Handle<Derived>, MaybeHandle<Derived>>,
{
    #[inline(always)]
    unsafe fn ensure_capacity_for_adding(isolate: *mut Isolate, table: Handle<Derived>) -> MaybeHandle<Derived> {
        OrderedHashTable::<Derived, ENTRYSIZE>::ensure_capacity_for_adding(isolate, table)
    }
}

pub trait NumberOfBuckets: Sized {
    unsafe fn number_of_buckets(this: *const Self) -> i32;
}

rt::forward!(OrderedHashTable<OrderedHashMap, 2> as HasKeyWithTable<OrderedHashMap>: has_key(isolate: *mut Isolate, table: Tagged<OrderedHashMap>, key: TaggedObject) -> bool = Self::has_key);
rt::forward!(OrderedHashTable<OrderedHashSet, 1> as HasKeyWithTable<OrderedHashSet>: has_key(isolate: *mut Isolate, table: Tagged<OrderedHashSet>, key: TaggedObject) -> bool = Self::has_key);

pub trait EnsureCapacityForAdding<T, U>: Sized {
    unsafe fn ensure_capacity_for_adding(isolate: *mut Isolate, table: T) -> U;
}

impl OrderedHashSet {
    pub unsafe fn add<T: Copy, U: Copy>(isolate: *mut Isolate, mut table: T, key: DirectHandle<Object>) -> U
    where
        T: Deref<Tagged<Self>>,
        U: New<T, Self> + ToHandle<T, Self>,
        OrderedHashTable<Self, 1>: EnsureCapacityForAdding<T, U>,
    {
        let raw_key = key.deref_object();
        let raw_table = <T as Deref<Tagged<Self>>>::deref(table);
        let hash = Object::get_or_create_hash(raw_key, isolate).value();
        if OrderedHashTable::<Self, 1>::number_of_elements(raw_table.arrow() as *const OrderedHashTable<Self, 1>) > 0 {
            // Walk the chain of the bucket and try finding the key.
            let mut raw_entry =
                OrderedHashTable::hash_to_entry_raw(raw_table.arrow() as *mut OrderedHashTable<Self, 1>, hash);
            while raw_entry != NOT_FOUND {
                let candidate_key = OrderedHashTable::key_at::<{ OrderedHashTable::<Self, 1>::ENTRY_SIZE }>(
                    raw_table.arrow() as *mut OrderedHashTable<Self, 1>,
                    InternalIndex::new(raw_entry as usize),
                );
                // Do not add if we have the key already
                if Object::same_value_zero(candidate_key, raw_key) {
                    return <U as New<T, Self>>::new(table);
                }
                raw_entry = OrderedHashTable::next_chain_entry_raw::<
                    { OrderedHashTable::<Self, 1>::ENTRY_SIZE },
                    { OrderedHashTable::<Self, 1>::CHAIN_OFFSET },
                >(raw_table.arrow() as *mut OrderedHashTable<Self, 1>, raw_entry);
            }
        }
        let table_candidate =
            <OrderedHashTable<Self, 1> as EnsureCapacityForAdding<T, U>>::ensure_capacity_for_adding(isolate, table);
        if !<U as ToHandle<T, Self>>::to_handle(table_candidate, &raw mut table) {
            check!(Isolate::has_exception(isolate), c"isolate->has_exception()");
            return table_candidate;
        }
        let raw_table = <T as Deref<Tagged<Self>>>::deref(table);
        // Read the existing bucket values.
        let bucket = OrderedHashTable::hash_to_bucket(raw_table.arrow() as *mut OrderedHashTable<Self, 1>, hash);
        let previous_entry =
            OrderedHashTable::hash_to_entry_raw(raw_table.arrow() as *mut OrderedHashTable<Self, 1>, hash);
        let nof =
            OrderedHashTable::<Self, 1>::number_of_elements(raw_table.arrow() as *const OrderedHashTable<Self, 1>);
        // Insert a new entry at the end,
        let new_entry = nof.wrapping_add(OrderedHashTable::<Self, 1>::number_of_deleted_elements(
            raw_table.arrow() as *const OrderedHashTable<Self, 1>
        ));
        let new_index = OrderedHashTable::entry_to_index_raw::<{ OrderedHashTable::<Self, 1>::ENTRY_SIZE }>(
            raw_table.arrow() as *mut OrderedHashTable<Self, 1>,
            new_entry,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            raw_table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            new_index as u32,
            key.deref_object(),
            DEFAULT_MODE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set(
            raw_table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            new_index.wrapping_add(OrderedHashTable::<Self, 1>::CHAIN_OFFSET) as u32,
            Smi::from_int(previous_entry),
        );
        // and point the bucket to the new entry.
        <TaggedArrayBase<FixedArray, Object>>::set(
            raw_table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            OrderedHashTable::<Self, 1>::hash_table_start_index().wrapping_add(bucket) as u32,
            Smi::from_int(new_entry),
        );
        OrderedHashTable::set_number_of_elements::<{ Self::PREFIX_SIZE }>(
            raw_table.arrow() as *mut OrderedHashTable<Self, 1>,
            nof.wrapping_add(1),
        );
        <U as New<T, Self>>::new(table)
    }

    pub unsafe fn rehash<T: Copy, U: Copy>(isolate: *mut Isolate, table: T) -> U
    where
        OrderedHashTable<Self, 1>: Rehash<
                T,
                U,
                { OrderedHashTable::<Self, 1>::ENTRY_SIZE },
                { OrderedHashTable::<Self, 1>::CHAIN_OFFSET },
                { Self::PREFIX_SIZE },
            >,
    {
        <OrderedHashTable<Self, 1> as Rehash<
            T,
            U,
            { OrderedHashTable::<Self, 1>::ENTRY_SIZE },
            { OrderedHashTable::<Self, 1>::CHAIN_OFFSET },
            { Self::PREFIX_SIZE },
        >>::rehash(isolate, table)
    }

    pub unsafe fn rehash_with_new_capacity<T: Copy, U: Copy>(isolate: *mut Isolate, table: T, new_capacity: i32) -> U
    where
        OrderedHashTable<Self, 1>: RehashWithNewCapacity<
                T,
                U,
                { OrderedHashTable::<Self, 1>::ENTRY_SIZE },
                { OrderedHashTable::<Self, 1>::CHAIN_OFFSET },
                { Self::PREFIX_SIZE },
            >,
    {
        <OrderedHashTable<Self, 1> as RehashWithNewCapacity<
            T,
            U,
            { OrderedHashTable::<Self, 1>::ENTRY_SIZE },
            { OrderedHashTable::<Self, 1>::CHAIN_OFFSET },
            { Self::PREFIX_SIZE },
        >>::rehash(isolate, table, new_capacity)
    }

    pub unsafe fn convert_to_keys_array(
        isolate: *mut Isolate,
        table: Handle<Self>,
        convert: GetKeysConversion,
    ) -> Handle<FixedArray> {
        let length =
            OrderedHashTable::<Self, 1>::number_of_elements(table.arrow().arrow() as *const OrderedHashTable<Self, 1>)
                as u32;
        let nof_buckets =
            OrderedHashTable::<Self, 1>::number_of_buckets(table.arrow().arrow() as *const OrderedHashTable<Self, 1>);
        // Convert the dictionary to a linear list.
        let result = cast::<FixedArray, Self, _, Handle<FixedArray>>(table);
        // From this point on table is no longer a valid OrderedHashSet.
        HeapObject::set_map(
            result.arrow().arrow() as *mut HeapObject,
            isolate,
            Tagged::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).fixed_array_map()),
        );
        for i in 0..length {
            let index = OrderedHashTable::<Self, 1>::hash_table_start_index()
                .wrapping_add(nof_buckets)
                .wrapping_add((i as i32).wrapping_mul(OrderedHashTable::<Self, 1>::ENTRY_SIZE));
            let mut key = <TaggedArrayBase<FixedArray, Object>>::get(
                table.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                index as u32,
            );
            let mut index_value: u32 = 0;
            if matches!(convert, GetKeysConversion::ConvertToString) {
                if Object::to_array_index(key, &raw mut index_value) {
                    // Avoid trashing the number to string cache with numbers that
                    // are not likely to be needed.
                    let use_cache = i < SmiStringCache::MAX_CAPACITY;
                    TaggedObject::assign(
                        &raw mut key,
                        Factory::uint32_to_string(Isolate::factory(isolate), index_value, use_cache).deref().base.base,
                    );
                } else {
                    check!(is_name(key), c"IsName(key)");
                }
                // DCHECK(!Object::to_array_index(key, &index_value));
            }
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                result.arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                key,
                DEFAULT_MODE,
            );
        }
        FixedArray::right_trim_or_empty_handle(isolate, result, length)
    }

    pub unsafe fn get_empty(ro_roots: ReadOnlyRoots) -> TaggedHeapObject { ro_roots.empty_ordered_hash_set().base.base }
}

rt::forward!(OrderedHashSet as GetEmpty: get_empty(ro_roots: ReadOnlyRoots) -> TaggedHeapObject = Self::get_empty);

impl OrderedHashMap {
    pub unsafe fn get_empty(ro_roots: ReadOnlyRoots) -> TaggedHeapObject { ro_roots.empty_ordered_hash_map().base.base }
}

rt::forward!(OrderedHashMap as GetEmpty: get_empty(ro_roots: ReadOnlyRoots) -> TaggedHeapObject = Self::get_empty);

impl<Derived: Copy, const ENTRYSIZE: i32, const N: i32, const M: i32, const K: i32>
    Rehash<DirectHandle<Derived>, MaybeDirectHandle<Derived>, N, M, K> for OrderedHashTable<Derived, ENTRYSIZE>
where
    Derived: Allocate,
    Self: NumberOfElements + NumberOfDeletedElements + HashTableStartIndex + NumberOfBuckets,
{
    #[inline(always)]
    unsafe fn rehash(isolate: *mut Isolate, table: DirectHandle<Derived>) -> MaybeDirectHandle<Derived> {
        OrderedHashTable::<Derived, ENTRYSIZE>::rehash::<N, M, K>(isolate, table)
    }
}

impl<Derived: Copy, const ENTRYSIZE: i32, const N: i32, const M: i32, const K: i32>
    Rehash<Handle<Derived>, MaybeHandle<Derived>, N, M, K> for OrderedHashTable<Derived, ENTRYSIZE>
where
    Derived: Allocate,
    Self: NumberOfElements + NumberOfDeletedElements + HashTableStartIndex + NumberOfBuckets,
{
    #[inline(always)]
    unsafe fn rehash(isolate: *mut Isolate, table: Handle<Derived>) -> MaybeHandle<Derived> {
        OrderedHashTable::<Derived, ENTRYSIZE>::rehash_handle::<N, M, K>(isolate, table)
    }
}

pub trait Allocate: Sized {
    unsafe fn allocate(isolate: *mut Isolate, capacity: i32, allocation: AllocationType) -> MaybeHandle<Self>;
}

impl<Derived: Copy, const ENTRYSIZE: i32, const N: i32, const M: i32, const K: i32>
    RehashWithNewCapacity<DirectHandle<Derived>, MaybeDirectHandle<Derived>, N, M, K>
    for OrderedHashTable<Derived, ENTRYSIZE>
where
    Derived: Allocate,
    Self: NumberOfElements + NumberOfDeletedElements + HashTableStartIndex + NumberOfBuckets,
{
    #[inline(always)]
    unsafe fn rehash(
        isolate: *mut Isolate,
        table: DirectHandle<Derived>,
        new_capacity: i32,
    ) -> MaybeDirectHandle<Derived> {
        OrderedHashTable::<Derived, ENTRYSIZE>::rehash_with_new_capacity::<N, M, K>(isolate, table, new_capacity)
    }
}

impl<Derived: Copy, const ENTRYSIZE: i32, const N: i32, const M: i32, const K: i32>
    RehashWithNewCapacity<Handle<Derived>, MaybeHandle<Derived>, N, M, K> for OrderedHashTable<Derived, ENTRYSIZE>
where
    Derived: Allocate,
    Self: NumberOfElements + NumberOfDeletedElements + HashTableStartIndex + NumberOfBuckets,
{
    #[inline(always)]
    unsafe fn rehash(isolate: *mut Isolate, table: Handle<Derived>, new_capacity: i32) -> MaybeHandle<Derived> {
        OrderedHashTable::<Derived, ENTRYSIZE>::rehash_with_new_capacity_handle::<N, M, K>(isolate, table, new_capacity)
    }
}

pub trait Rehash<T, U, const N: i32, const M: i32, const K: i32>: Sized {
    unsafe fn rehash(isolate: *mut Isolate, table: T) -> U;
}

pub trait RehashWithNewCapacity<T, U, const N: i32, const M: i32, const K: i32>: Sized {
    unsafe fn rehash(isolate: *mut Isolate, table: T, new_capacity: i32) -> U;
}

impl<T: Copy, U: Copy> RehashOrderedHashSet<T, U> for OrderedHashSet
where
    OrderedHashTable<Self, 1>: RehashWithNewCapacity<
            T,
            U,
            { OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE },
            { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET },
            { OrderedHashSet::PREFIX_SIZE },
        >,
{
    #[inline(always)]
    unsafe fn rehash(isolate: *mut Isolate, table: T, new_capacity: i32) -> U {
        OrderedHashSet::rehash_with_new_capacity::<T, U>(isolate, table, new_capacity)
    }
}

impl OrderedHashMap {
    pub unsafe fn rehash<T: Copy, U: Copy>(isolate: *mut Isolate, table: T) -> U
    where
        OrderedHashTable<Self, 2>: Rehash<
                T,
                U,
                { OrderedHashTable::<Self, 2>::ENTRY_SIZE },
                { OrderedHashTable::<Self, 2>::CHAIN_OFFSET },
                { Self::PREFIX_SIZE },
            >,
    {
        <OrderedHashTable<Self, 2> as Rehash<
            T,
            U,
            { OrderedHashTable::<Self, 2>::ENTRY_SIZE },
            { OrderedHashTable::<Self, 2>::CHAIN_OFFSET },
            { Self::PREFIX_SIZE },
        >>::rehash(isolate, table)
    }

    pub unsafe fn rehash_with_new_capacity<T: Copy, U: Copy>(isolate: *mut Isolate, table: T, new_capacity: i32) -> U
    where
        OrderedHashTable<Self, 2>: RehashWithNewCapacity<
                T,
                U,
                { OrderedHashTable::<Self, 2>::ENTRY_SIZE },
                { OrderedHashTable::<Self, 2>::CHAIN_OFFSET },
                { Self::PREFIX_SIZE },
            >,
    {
        <OrderedHashTable<Self, 2> as RehashWithNewCapacity<
            T,
            U,
            { OrderedHashTable::<Self, 2>::ENTRY_SIZE },
            { OrderedHashTable::<Self, 2>::CHAIN_OFFSET },
            { Self::PREFIX_SIZE },
        >>::rehash(isolate, table, new_capacity)
    }
}

impl<T: Copy, U: Copy> RehashOrderedHashSet<T, U> for OrderedHashMap
where
    OrderedHashTable<Self, 2>: RehashWithNewCapacity<
            T,
            U,
            { OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE },
            { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET },
            { OrderedHashMap::PREFIX_SIZE },
        >,
{
    #[inline(always)]
    unsafe fn rehash(isolate: *mut Isolate, table: T, new_capacity: i32) -> U {
        OrderedHashMap::rehash_with_new_capacity::<T, U>(isolate, table, new_capacity)
    }
}

impl OrderedNameDictionary {
    pub unsafe fn rehash_direct_handle(
        isolate: *mut Isolate,
        table: DirectHandle<Self>,
        new_capacity: i32,
    ) -> MaybeDirectHandle<Self> {
        let new_table_candidate =
            OrderedHashTable::<Self, 3>::rehash_with_new_capacity_3_direct_handle(isolate, table, new_capacity);
        let mut new_table = DirectHandle::<Self>::new();
        if new_table_candidate.to_handle(&raw mut new_table) {
            Self::set_hash(new_table.arrow().arrow().arrow(), Self::hash(table.arrow().arrow().arrow()));
        }
        new_table_candidate
    }

    pub unsafe fn rehash_handle(isolate: *mut Isolate, table: Handle<Self>, new_capacity: i32) -> MaybeHandle<Self> {
        let new_table_candidate =
            OrderedHashTable::<Self, 3>::rehash_with_new_capacity_3_handle(isolate, table, new_capacity);
        let mut new_table = DirectHandle::<Self>::new();
        if new_table_candidate.to_handle_direct_handle(&raw mut new_table) {
            Self::set_hash(new_table.arrow().arrow().arrow(), Self::hash(table.arrow().arrow()));
        }
        new_table_candidate
    }
}

rt::forward!(OrderedNameDictionary as RehashOrderedHashSet<DirectHandle<OrderedNameDictionary>, MaybeDirectHandle<OrderedNameDictionary>>: rehash(isolate: *mut Isolate, table: DirectHandle<OrderedNameDictionary>, new_capacity: i32) -> MaybeDirectHandle<OrderedNameDictionary> = Self::rehash_direct_handle);
rt::forward!(OrderedNameDictionary as RehashOrderedHashSet<Handle<OrderedNameDictionary>, MaybeHandle<OrderedNameDictionary>>: rehash(isolate: *mut Isolate, table: Handle<OrderedNameDictionary>, new_capacity: i32) -> MaybeHandle<OrderedNameDictionary> = Self::rehash_handle);
rt::forward!(OrderedHashTable<OrderedHashMap, 2> as Delete<OrderedHashMap>: delete(isolate: *mut Isolate, table: Tagged<OrderedHashMap>, key: TaggedObject) -> bool = Self::delete::<{ OrderedHashTable::<OrderedHashMap, 2>::ENTRY_SIZE }, { OrderedHashTable::<OrderedHashMap, 2>::CHAIN_OFFSET }, { OrderedHashMap::PREFIX_SIZE }>);
rt::forward!(OrderedHashTable<OrderedHashSet, 1> as Delete<OrderedHashSet>: delete(isolate: *mut Isolate, table: Tagged<OrderedHashSet>, key: TaggedObject) -> bool = Self::delete::<{ OrderedHashTable::<OrderedHashSet, 1>::ENTRY_SIZE }, { OrderedHashTable::<OrderedHashSet, 1>::CHAIN_OFFSET }, { OrderedHashSet::PREFIX_SIZE }>);
rt::forward!(OrderedHashTable<OrderedNameDictionary, 3> as Delete<OrderedNameDictionary>: delete(isolate: *mut Isolate, table: Tagged<OrderedNameDictionary>, key: TaggedObject) -> bool = Self::delete_ordered_name_dictionary);

impl OrderedHashMap {
    /// This takes and returns raw Address values containing tagged Object
    /// pointers because it is called via ExternalReference.
    pub unsafe fn get_hash(isolate: *mut Isolate, raw_key: usize) -> usize {
        let key = TaggedObject::with_usize(raw_key);
        let hash = Object::get_hash(key);
        // If the object does not have an identity hash, it was never used as a key
        if is_undefined_object(hash) {
            return Smi::from_int(-1).base.ptr();
        }
        rt::dcheck!(HeapObject::is_smi_object(hash));
        // DCHECK_GE(Cast<Smi>(hash).value(), 0);
        hash.base.ptr()
    }

    /// Returns a value if the OrderedHashMap contains the key, otherwise
    /// returns undefined.
    pub unsafe fn add(
        isolate: *mut Isolate,
        mut table: Handle<Self>,
        key: DirectHandle<Object>,
        value: DirectHandle<Object>,
    ) -> MaybeHandle<Self> {
        let hash = Object::get_or_create_hash(key.deref_object(), isolate).value();
        if OrderedHashTable::<Self, 2>::number_of_elements(table.arrow().arrow() as *const OrderedHashTable<Self, 2>)
            > 0
        {
            // Walk the chain of the bucket and try finding the key.
            let raw_key = key.deref_object();
            let raw_table = table.deref();
            let mut raw_entry =
                OrderedHashTable::hash_to_entry_raw(raw_table.arrow() as *mut OrderedHashTable<Self, 2>, hash);
            while raw_entry != NOT_FOUND {
                let candidate_key = OrderedHashTable::key_at::<{ OrderedHashTable::<Self, 2>::ENTRY_SIZE }>(
                    raw_table.arrow() as *mut OrderedHashTable<Self, 2>,
                    InternalIndex::new(raw_entry as usize),
                );
                // Do not add if we have the key already
                if Object::same_value_zero(candidate_key, raw_key) {
                    return MaybeHandle::from_handle(table);
                }
                raw_entry = OrderedHashTable::next_chain_entry_raw::<
                    { OrderedHashTable::<Self, 2>::ENTRY_SIZE },
                    { OrderedHashTable::<Self, 2>::CHAIN_OFFSET },
                >(raw_table.arrow() as *mut OrderedHashTable<Self, 2>, raw_entry);
            }
        }
        let table_candidate = OrderedHashTable::<Self, 2>::ensure_capacity_for_adding(isolate, table);
        if !table_candidate.to_handle(&raw mut table) {
            return table_candidate;
        }
        let raw_table = table.deref();
        // Read the existing bucket values.
        let bucket = OrderedHashTable::hash_to_bucket(raw_table.arrow() as *mut OrderedHashTable<Self, 2>, hash);
        let previous_entry =
            OrderedHashTable::hash_to_entry_raw(raw_table.arrow() as *mut OrderedHashTable<Self, 2>, hash);
        let nof =
            OrderedHashTable::<Self, 2>::number_of_elements(raw_table.arrow() as *const OrderedHashTable<Self, 2>);
        // Insert a new entry at the end,
        let new_entry = nof.wrapping_add(OrderedHashTable::<Self, 2>::number_of_deleted_elements(
            raw_table.arrow() as *const OrderedHashTable<Self, 2>
        ));
        let new_index = OrderedHashTable::entry_to_index_raw::<{ OrderedHashTable::<Self, 2>::ENTRY_SIZE }>(
            raw_table.arrow() as *mut OrderedHashTable<Self, 2>,
            new_entry,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            raw_table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            new_index as u32,
            key.deref_object(),
            DEFAULT_MODE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            raw_table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            new_index.wrapping_add(Self::VALUE_OFFSET) as u32,
            value.deref_object(),
            DEFAULT_MODE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set(
            raw_table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            new_index.wrapping_add(OrderedHashTable::<Self, 2>::CHAIN_OFFSET) as u32,
            Smi::from_int(previous_entry),
        );
        // and point the bucket to the new entry.
        <TaggedArrayBase<FixedArray, Object>>::set(
            raw_table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            OrderedHashTable::<Self, 2>::hash_table_start_index().wrapping_add(bucket) as u32,
            Smi::from_int(new_entry),
        );
        OrderedHashTable::set_number_of_elements::<{ Self::PREFIX_SIZE }>(
            raw_table.arrow() as *mut OrderedHashTable<Self, 2>,
            nof.wrapping_add(1),
        );
        MaybeHandle::from_handle(table)
    }

    pub unsafe fn set_entry(this: *mut Self, entry: InternalIndex, key: TaggedObject, value: TaggedObject) {
        let index = OrderedHashTable::entry_to_index::<{ OrderedHashTable::<Self, 2>::ENTRY_SIZE }>(
            this as *mut OrderedHashTable<Self, 2>,
            entry,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            &raw mut (*this).base.base.base,
            index as u32,
            key,
            DEFAULT_MODE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            &raw mut (*this).base.base.base,
            index.wrapping_add(Self::VALUE_OFFSET) as u32,
            value,
            DEFAULT_MODE,
        );
    }
}

impl OrderedNameDictionary {
    pub unsafe fn find_entry<IsolateT: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        key: TaggedObject,
    ) -> InternalIndex {
        // DCHECK(is_unique_name(key));
        let raw_key = cast::<Name, Object, _, Tagged<Name>>(key);
        if OrderedHashTable::<Self, 3>::number_of_elements(this as *const OrderedHashTable<Self, 3>) == 0 {
            // This is not just an optimization but also ensures that we do the right
            // thing if Capacity() == 0
            return InternalIndex::not_found();
        }
        let mut raw_entry = OrderedHashTable::hash_to_entry_raw(
            this as *mut OrderedHashTable<Self, 3>,
            Name::hash(raw_key.arrow()) as i32,
        );
        while raw_entry != NOT_FOUND {
            let entry = InternalIndex::new(raw_entry as usize);
            let candidate_key = OrderedHashTable::key_at::<{ OrderedHashTable::<Self, 3>::ENTRY_SIZE }>(
                this as *mut OrderedHashTable<Self, 3>,
                entry,
            );
            // DCHECK(is_hash_table_hole(candidate_key) || is_unique_name(Cast<Name>(candidate_key)));
            if candidate_key.base.eq(raw_key.base.base) {
                return entry;
            }
            // TODO(gsathya): This is loading the bucket count from the hash
            // table for every iteration. This should be peeled out of the
            // loop.
            raw_entry = OrderedHashTable::next_chain_entry_raw::<
                { OrderedHashTable::<Self, 3>::ENTRY_SIZE },
                { OrderedHashTable::<Self, 3>::CHAIN_OFFSET },
            >(this as *mut OrderedHashTable<Self, 3>, raw_entry);
        }
        InternalIndex::not_found()
    }

    pub unsafe fn add(
        isolate: *mut Isolate,
        mut table: Handle<Self>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
    ) -> MaybeHandle<Self> {
        // DCHECK(is_unique_name(*key));
        // DCHECK(table->FindEntry(isolate, *key).is_not_found());
        let table_candidate = OrderedHashTable::<Self, 3>::ensure_capacity_for_adding(isolate, table);
        if !table_candidate.to_handle(&raw mut table) {
            return table_candidate;
        }
        let raw_table = table.deref();
        // Read the existing bucket values.
        let hash = Name::hash(key.arrow().arrow().arrow()) as i32;
        let bucket = OrderedHashTable::hash_to_bucket(raw_table.arrow() as *mut OrderedHashTable<Self, 3>, hash);
        let previous_entry =
            OrderedHashTable::hash_to_entry_raw(raw_table.arrow() as *mut OrderedHashTable<Self, 3>, hash);
        let nof =
            OrderedHashTable::<Self, 3>::number_of_elements(raw_table.arrow() as *const OrderedHashTable<Self, 3>);
        // Insert a new entry at the end,
        let new_entry = nof.wrapping_add(OrderedHashTable::<Self, 3>::number_of_deleted_elements(
            raw_table.arrow() as *const OrderedHashTable<Self, 3>
        ));
        let new_index = OrderedHashTable::entry_to_index_raw::<{ OrderedHashTable::<Self, 3>::ENTRY_SIZE }>(
            raw_table.arrow() as *mut OrderedHashTable<Self, 3>,
            new_entry,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            raw_table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            new_index as u32,
            TaggedObject::from_tagged_impl(key.deref().base.base),
            DEFAULT_MODE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            raw_table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            new_index.wrapping_add(Self::VALUE_OFFSET) as u32,
            value.deref_object(),
            DEFAULT_MODE,
        );
        // TODO(gsathya): Optimize how PropertyDetails are stored in this
        // dictionary to save memory (by reusing padding?) and performance
        // (by not doing the Smi conversion).
        <TaggedArrayBase<FixedArray, Object>>::set(
            raw_table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            new_index.wrapping_add(Self::PROPERTY_DETAILS_OFFSET) as u32,
            details.as_smi(),
        );
        <TaggedArrayBase<FixedArray, Object>>::set(
            raw_table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            new_index.wrapping_add(OrderedHashTable::<Self, 3>::CHAIN_OFFSET) as u32,
            Smi::from_int(previous_entry),
        );
        // and point the bucket to the new entry.
        <TaggedArrayBase<FixedArray, Object>>::set(
            raw_table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            OrderedHashTable::<Self, 3>::hash_table_start_index().wrapping_add(bucket) as u32,
            Smi::from_int(new_entry),
        );
        OrderedHashTable::set_number_of_elements::<{ Self::PREFIX_SIZE }>(
            raw_table.arrow() as *mut OrderedHashTable<Self, 3>,
            nof.wrapping_add(1),
        );
        MaybeHandle::from_handle(table)
    }

    pub unsafe fn set_entry(
        this: *mut Self,
        entry: InternalIndex,
        key: TaggedObject,
        value: TaggedObject,
        details: PropertyDetails,
    ) {
        rt::dcheck!(is_hash_table_hole_object(key) || is_name(key));
        let index = OrderedHashTable::entry_to_index::<{ OrderedHashTable::<Self, 3>::ENTRY_SIZE }>(
            this as *mut OrderedHashTable<Self, 3>,
            entry,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            &raw mut (*this).base.base.base,
            index as u32,
            key,
            DEFAULT_MODE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            &raw mut (*this).base.base.base,
            index.wrapping_add(Self::VALUE_OFFSET) as u32,
            value,
            DEFAULT_MODE,
        );
        // TODO(gsathya): Optimize how PropertyDetails are stored in this
        // dictionary to save memory (by reusing padding?) and performance
        // (by not doing the Smi conversion).
        <TaggedArrayBase<FixedArray, Object>>::set(
            &raw mut (*this).base.base.base,
            index.wrapping_add(Self::PROPERTY_DETAILS_OFFSET) as u32,
            details.as_smi(),
        );
    }

    pub unsafe fn delete_entry(isolate: *mut Isolate, table: Handle<Self>, entry: InternalIndex) -> Handle<Self> {
        rt::dcheck!(entry.is_found());
        let hash_table_hole =
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).hash_table_hole_value().base.base.base);
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        Self::set_entry(table.arrow().arrow(), entry, hash_table_hole, hash_table_hole, details);
        let nof =
            OrderedHashTable::<Self, 3>::number_of_elements(table.arrow().arrow() as *const OrderedHashTable<Self, 3>);
        OrderedHashTable::set_number_of_elements::<{ Self::PREFIX_SIZE }>(
            table.arrow().arrow() as *mut OrderedHashTable<Self, 3>,
            nof.wrapping_sub(1),
        );
        let nod = OrderedHashTable::<Self, 3>::number_of_deleted_elements(
            table.arrow().arrow() as *const OrderedHashTable<Self, 3>
        );
        OrderedHashTable::set_number_of_deleted_elements::<{ Self::PREFIX_SIZE }>(
            table.arrow().arrow() as *mut OrderedHashTable<Self, 3>,
            nod.wrapping_add(1),
        );
        OrderedHashTable::<Self, 3>::shrink(isolate, table)
    }
}

impl OrderedHashSet {
    pub unsafe fn allocate(isolate: *mut Isolate, capacity: i32, allocation: AllocationType) -> MaybeHandle<Self> {
        OrderedHashTable::<Self, 1>::allocate::<{ OrderedHashTable::<Self, 1>::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(
            isolate, capacity, allocation,
        )
    }
}

rt::forward!(OrderedHashSet as Allocate: allocate(isolate: *mut Isolate, capacity: i32, allocation: AllocationType) -> MaybeHandle<OrderedHashSet> = Self::allocate);

impl OrderedHashMap {
    pub unsafe fn allocate(isolate: *mut Isolate, capacity: i32, allocation: AllocationType) -> MaybeHandle<Self> {
        OrderedHashTable::<Self, 2>::allocate::<{ OrderedHashTable::<Self, 2>::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(
            isolate, capacity, allocation,
        )
    }
}

rt::forward!(OrderedHashMap as Allocate: allocate(isolate: *mut Isolate, capacity: i32, allocation: AllocationType) -> MaybeHandle<OrderedHashMap> = Self::allocate);

impl OrderedNameDictionary {
    pub unsafe fn allocate(isolate: *mut Isolate, capacity: i32, allocation: AllocationType) -> MaybeHandle<Self> {
        let table_candidate = OrderedHashTable::<Self, 3>::allocate::<
            { OrderedHashTable::<Self, 3>::ENTRY_SIZE },
            { Self::PREFIX_SIZE },
        >(isolate, capacity, allocation);
        let mut table = DirectHandle::<Self>::new();
        if table_candidate.to_handle_direct_handle(&raw mut table) {
            Self::set_hash(table.arrow().arrow().arrow(), PropertyArray::NO_HASH_SENTINEL);
        }
        table_candidate
    }
}

impl OrderedHashSet {
    pub unsafe fn allocate_empty(isolate: *mut Isolate, allocation: AllocationType) -> MaybeHandle<Self> {
        let ri = RootIndex::EmptyOrderedHashSet;
        OrderedHashTable::<Self, 1>::allocate_empty::<{ Self::PREFIX_SIZE }>(isolate, allocation, ri)
    }
}

impl OrderedHashMap {
    pub unsafe fn allocate_empty(isolate: *mut Isolate, allocation: AllocationType) -> MaybeHandle<Self> {
        let ri = RootIndex::EmptyOrderedHashMap;
        OrderedHashTable::<Self, 2>::allocate_empty::<{ Self::PREFIX_SIZE }>(isolate, allocation, ri)
    }
}

impl OrderedNameDictionary {
    pub unsafe fn allocate_empty(isolate: *mut Isolate, allocation: AllocationType) -> MaybeHandle<Self> {
        let ri = RootIndex::EmptyOrderedPropertyDictionary;
        let table_candidate =
            OrderedHashTable::<Self, 3>::allocate_empty::<{ Self::PREFIX_SIZE }>(isolate, allocation, ri);
        let mut table = DirectHandle::<Self>::new();
        if table_candidate.to_handle_direct_handle(&raw mut table) {
            Self::set_hash(table.arrow().arrow().arrow(), PropertyArray::NO_HASH_SENTINEL);
        }
        table_candidate
    }
}

rt::forward!(SmallOrderedHashTableImpl<SmallOrderedHashSet> as Allocate_2<SmallOrderedHashSet>: allocate(isolate: *mut Isolate, capacity: i32, allocation: AllocationType) -> Handle<SmallOrderedHashSet> = Self::allocate);
rt::forward!(SmallOrderedHashTableImpl<SmallOrderedHashMap> as Allocate_2<SmallOrderedHashMap>: allocate(isolate: *mut Isolate, capacity: i32, allocation: AllocationType) -> Handle<SmallOrderedHashMap> = Self::allocate);
rt::forward!(SmallOrderedHashTableImpl<SmallOrderedNameDictionary> as Allocate_2<SmallOrderedNameDictionary>: allocate(isolate: *mut Isolate, capacity: i32, allocation: AllocationType) -> Handle<SmallOrderedNameDictionary> = Self::allocate);

pub trait SetNumberOfBuckets: Sized {
    unsafe fn set_number_of_buckets(this: *mut Self, num: i32);
}

pub trait SetNumberOfElements: Sized {
    unsafe fn set_number_of_elements(this: *mut Self, num: i32);
}

pub trait SetNumberOfDeletedElements: Sized {
    unsafe fn set_number_of_deleted_elements(this: *mut Self, num: i32);
}

impl SmallOrderedHashSet {
    pub unsafe fn add(isolate: *mut Isolate, mut table: Handle<Self>, key: DirectHandle<Object>) -> MaybeHandle<Self> {
        if Self::has_key(table.arrow().arrow(), isolate, key) {
            return MaybeHandle::from_handle(table);
        }
        if SmallOrderedHashTableImpl::used_capacity(table.arrow().arrow() as *const SmallOrderedHashTableImpl<Self>)
            >= SmallOrderedHashTableImpl::capacity(table.arrow().arrow() as *const SmallOrderedHashTableImpl<Self>)
        {
            let new_table = SmallOrderedHashTableImpl::grow(isolate, table);
            if !new_table.to_handle(&raw mut table) {
                return MaybeHandle::new();
            }
        }
        let raw_table = table.deref();
        let hash = Object::get_or_create_hash(key.deref_object(), isolate).value();
        let nof = SmallOrderedHashTableImpl::<Self>::number_of_elements(
            raw_table.arrow() as *const SmallOrderedHashTableImpl<Self>
        );
        // Read the existing bucket values.
        let bucket = SmallOrderedHashTableImpl::hash_to_bucket(
            raw_table.arrow() as *const SmallOrderedHashTableImpl<Self>,
            hash,
        );
        let previous_entry = SmallOrderedHashTableImpl::hash_to_first_entry::<
            { Self::ENTRY_SIZE },
            { Self::PREFIX_SIZE },
        >(raw_table.arrow() as *const SmallOrderedHashTableImpl<Self>, hash);
        // Insert a new entry at the end,
        let new_entry = nof.wrapping_add(SmallOrderedHashTableImpl::<Self>::number_of_deleted_elements(
            raw_table.arrow() as *const SmallOrderedHashTableImpl<Self>,
        ));
        SmallOrderedHashTableImpl::set_data_entry::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(
            raw_table.arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            Self::KEY_INDEX,
            key.deref_object(),
        );
        SmallOrderedHashTableImpl::set_first_entry::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(
            raw_table.arrow() as *mut SmallOrderedHashTableImpl<Self>,
            bucket,
            new_entry as u8,
        );
        SmallOrderedHashTableImpl::set_next_entry::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(
            raw_table.arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            previous_entry,
        );
        // and update book keeping.
        SmallOrderedHashTableImpl::<Self>::set_number_of_elements(
            raw_table.arrow() as *mut SmallOrderedHashTableImpl<Self>,
            nof.wrapping_add(1),
        );
        MaybeHandle::from_handle(table)
    }

    pub unsafe fn delete(isolate: *mut Isolate, table: Tagged<Self>, key: TaggedObject) -> bool {
        SmallOrderedHashTableImpl::delete::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(isolate, table, key)
    }
}

rt::forward!(SmallOrderedHashSet as DeleteSmallOrderedHashMap<SmallOrderedHashSet, 0, 0>: delete(isolate: *mut Isolate, table: Tagged<SmallOrderedHashSet>, key: TaggedObject) -> bool = Self::delete);

impl SmallOrderedHashSet {
    pub unsafe fn has_key(this: *mut Self, isolate: *mut Isolate, key: DirectHandle<Object>) -> bool {
        SmallOrderedHashTableImpl::has_key::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }, { Self::KEY_INDEX }>(
            this as *mut SmallOrderedHashTableImpl<Self>,
            isolate,
            key,
        )
    }
}

rt::forward!(SmallOrderedHashSet as HasKey: has_key(this: *mut Self, isolate: *mut Isolate, key: DirectHandle<Object>) -> bool = Self::has_key);

impl SmallOrderedHashMap {
    pub unsafe fn add(
        isolate: *mut Isolate,
        mut table: Handle<Self>,
        key: DirectHandle<Object>,
        value: DirectHandle<Object>,
    ) -> MaybeHandle<Self> {
        if Self::has_key(table.arrow().arrow(), isolate, key) {
            return MaybeHandle::from_handle(table);
        }
        if SmallOrderedHashTableImpl::used_capacity(table.arrow().arrow() as *const SmallOrderedHashTableImpl<Self>)
            >= SmallOrderedHashTableImpl::capacity(table.arrow().arrow() as *const SmallOrderedHashTableImpl<Self>)
        {
            let new_table = SmallOrderedHashTableImpl::grow(isolate, table);
            if !new_table.to_handle(&raw mut table) {
                return MaybeHandle::new();
            }
        }
        let raw_table = table.deref();
        let hash = Object::get_or_create_hash(key.deref_object(), isolate).value();
        let nof = SmallOrderedHashTableImpl::<Self>::number_of_elements(
            raw_table.arrow() as *const SmallOrderedHashTableImpl<Self>
        );
        // Read the existing bucket values.
        let bucket = SmallOrderedHashTableImpl::hash_to_bucket(
            raw_table.arrow() as *const SmallOrderedHashTableImpl<Self>,
            hash,
        );
        let previous_entry = SmallOrderedHashTableImpl::hash_to_first_entry::<
            { Self::ENTRY_SIZE },
            { Self::PREFIX_SIZE },
        >(raw_table.arrow() as *const SmallOrderedHashTableImpl<Self>, hash);
        // Insert a new entry at the end,
        let new_entry = nof.wrapping_add(SmallOrderedHashTableImpl::<Self>::number_of_deleted_elements(
            raw_table.arrow() as *const SmallOrderedHashTableImpl<Self>,
        ));
        SmallOrderedHashTableImpl::set_data_entry::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(
            raw_table.arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            Self::VALUE_INDEX,
            value.deref_object(),
        );
        SmallOrderedHashTableImpl::set_data_entry::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(
            raw_table.arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            Self::KEY_INDEX,
            key.deref_object(),
        );
        SmallOrderedHashTableImpl::set_first_entry::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(
            raw_table.arrow() as *mut SmallOrderedHashTableImpl<Self>,
            bucket,
            new_entry as u8,
        );
        SmallOrderedHashTableImpl::set_next_entry::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(
            raw_table.arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            previous_entry,
        );
        // and update book keeping.
        SmallOrderedHashTableImpl::<Self>::set_number_of_elements(
            raw_table.arrow() as *mut SmallOrderedHashTableImpl<Self>,
            nof.wrapping_add(1),
        );
        MaybeHandle::from_handle(table)
    }

    pub unsafe fn delete(isolate: *mut Isolate, table: Tagged<Self>, key: TaggedObject) -> bool {
        SmallOrderedHashTableImpl::delete::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(isolate, table, key)
    }
}

rt::forward!(SmallOrderedHashMap as DeleteSmallOrderedHashMap<SmallOrderedHashMap, 0, 0>: delete(isolate: *mut Isolate, table: Tagged<SmallOrderedHashMap>, key: TaggedObject) -> bool = Self::delete);

impl SmallOrderedHashMap {
    pub unsafe fn has_key(this: *mut Self, isolate: *mut Isolate, key: DirectHandle<Object>) -> bool {
        SmallOrderedHashTableImpl::has_key::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }, { Self::KEY_INDEX }>(
            this as *mut SmallOrderedHashTableImpl<Self>,
            isolate,
            key,
        )
    }
}

rt::forward!(SmallOrderedHashMap as HasKey: has_key(this: *mut Self, isolate: *mut Isolate, key: DirectHandle<Object>) -> bool = Self::has_key);
rt::forward!(SmallOrderedHashTableImpl<SmallOrderedNameDictionary> as FindEntry: find_entry(this: *mut Self, isolate: *mut Isolate, key: TaggedObject) -> InternalIndex = Self::find_entry);

impl SmallOrderedNameDictionary {
    pub unsafe fn add(
        isolate: *mut Isolate,
        mut table: Handle<Self>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
    ) -> MaybeHandle<Self> {
        // DCHECK(is_unique_name(*key));
        // DCHECK(table->FindEntry(isolate, *key).is_not_found());
        if SmallOrderedHashTableImpl::used_capacity(table.arrow().arrow() as *const SmallOrderedHashTableImpl<Self>)
            >= SmallOrderedHashTableImpl::capacity(table.arrow().arrow() as *const SmallOrderedHashTableImpl<Self>)
        {
            let new_table = SmallOrderedHashTableImpl::grow(isolate, table);
            if !new_table.to_handle(&raw mut table) {
                return MaybeHandle::new();
            }
        }
        let nof = SmallOrderedHashTableImpl::<Self>::number_of_elements(
            table.arrow().arrow() as *const SmallOrderedHashTableImpl<Self>
        );
        // Read the existing bucket values.
        let hash = Name::hash(key.arrow().arrow().arrow()) as i32;
        let bucket = SmallOrderedHashTableImpl::hash_to_bucket(
            table.arrow().arrow() as *const SmallOrderedHashTableImpl<Self>,
            hash,
        );
        let previous_entry = SmallOrderedHashTableImpl::hash_to_first_entry::<
            { Self::ENTRY_SIZE },
            { Self::PREFIX_SIZE },
        >(table.arrow().arrow() as *const SmallOrderedHashTableImpl<Self>, hash);
        // Insert a new entry at the end,
        let new_entry = nof.wrapping_add(SmallOrderedHashTableImpl::<Self>::number_of_deleted_elements(
            table.arrow().arrow() as *const SmallOrderedHashTableImpl<Self>,
        ));
        SmallOrderedHashTableImpl::set_data_entry::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(
            table.arrow().arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            Self::VALUE_INDEX,
            value.deref_object(),
        );
        SmallOrderedHashTableImpl::set_data_entry::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(
            table.arrow().arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            Self::KEY_INDEX,
            TaggedObject::from_tagged_impl(key.deref().base.base),
        );
        // TODO(gsathya): PropertyDetails should be stored as part of the
        // data table to save more memory.
        SmallOrderedHashTableImpl::set_data_entry::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(
            table.arrow().arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            Self::PROPERTY_DETAILS_INDEX,
            TaggedObject::from_tagged_impl(details.as_smi().base),
        );
        SmallOrderedHashTableImpl::set_first_entry::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(
            table.arrow().arrow() as *mut SmallOrderedHashTableImpl<Self>,
            bucket,
            new_entry as u8,
        );
        SmallOrderedHashTableImpl::set_next_entry::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(
            table.arrow().arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            previous_entry,
        );
        // and update book keeping.
        SmallOrderedHashTableImpl::<Self>::set_number_of_elements(
            table.arrow().arrow() as *mut SmallOrderedHashTableImpl<Self>,
            nof.wrapping_add(1),
        );
        MaybeHandle::from_handle(table)
    }

    pub unsafe fn set_entry(
        this: *mut Self,
        entry: InternalIndex,
        key: TaggedObject,
        value: TaggedObject,
        details: PropertyDetails,
    ) {
        let raw_entry = entry.as_int();
        rt::dcheck!(is_the_hole_object(key) || is_name(key));
        SmallOrderedHashTableImpl::set_data_entry::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(
            this as *mut SmallOrderedHashTableImpl<Self>,
            raw_entry,
            Self::VALUE_INDEX,
            value,
        );
        SmallOrderedHashTableImpl::set_data_entry::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(
            this as *mut SmallOrderedHashTableImpl<Self>,
            raw_entry,
            Self::KEY_INDEX,
            key,
        );
        // TODO(gsathya): PropertyDetails should be stored as part of the
        // data table to save more memory.
        SmallOrderedHashTableImpl::set_data_entry::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(
            this as *mut SmallOrderedHashTableImpl<Self>,
            raw_entry,
            Self::PROPERTY_DETAILS_INDEX,
            TaggedObject::from_tagged_impl(details.as_smi().base),
        );
    }
}

pub trait FindEntry: Sized {
    unsafe fn find_entry(this: *mut Self, isolate: *mut Isolate, key: TaggedObject) -> InternalIndex;
}

pub trait NumberOfElements_2: Sized {
    unsafe fn number_of_elements(this: *const Self) -> i32;
}

pub trait NumberOfDeletedElements_2: Sized {
    unsafe fn number_of_deleted_elements(this: *const Self) -> i32;
}

impl<Derived: Copy, const N: i32, const M: i32> DeleteSmallOrderedHashMap<Derived, N, M>
    for SmallOrderedHashTableImpl<Derived>
where
    Self: FindEntry + NumberOfElements_2 + NumberOfDeletedElements_2 + SetNumberOfElements + SetNumberOfDeletedElements,
{
    #[inline(always)]
    unsafe fn delete(isolate: *mut Isolate, table: Tagged<Derived>, key: TaggedObject) -> bool {
        SmallOrderedHashTableImpl::<Derived>::delete::<N, M>(isolate, table, key)
    }
}

impl SmallOrderedNameDictionary {
    pub unsafe fn delete_entry(isolate: *mut Isolate, table: Handle<Self>, entry: InternalIndex) -> Handle<Self> {
        rt::dcheck!(entry.is_found());
        let the_hole =
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).the_hole_value().base.base.base);
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        Self::set_entry(table.arrow().arrow(), entry, the_hole, the_hole, details);
        let nof = SmallOrderedHashTableImpl::<Self>::number_of_elements(
            table.arrow().arrow() as *const SmallOrderedHashTableImpl<Self>
        );
        SmallOrderedHashTableImpl::<Self>::set_number_of_elements(
            table.arrow().arrow() as *mut SmallOrderedHashTableImpl<Self>,
            nof.wrapping_sub(1),
        );
        let nod = SmallOrderedHashTableImpl::<Self>::number_of_deleted_elements(
            table.arrow().arrow() as *const SmallOrderedHashTableImpl<Self>
        );
        SmallOrderedHashTableImpl::<Self>::set_number_of_deleted_elements(
            table.arrow().arrow() as *mut SmallOrderedHashTableImpl<Self>,
            nod.wrapping_add(1),
        );
        SmallOrderedHashTableImpl::shrink(isolate, table)
    }
}

pub trait Allocate_2<Derived>: Sized {
    unsafe fn allocate(isolate: *mut Isolate, capacity: i32, allocation: AllocationType) -> Handle<Derived>;
}

impl SmallOrderedHashSet {
    pub unsafe fn rehash(isolate: *mut Isolate, table: Handle<Self>, new_capacity: i32) -> Handle<Self> {
        SmallOrderedHashTableImpl::rehash::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }, { Self::KEY_INDEX }>(
            isolate,
            table,
            new_capacity,
        )
    }
}

rt::forward!(SmallOrderedHashSet as RehashSmallOrderedHashSet: rehash(isolate: *mut Isolate, table: Handle<SmallOrderedHashSet>, new_capacity: i32) -> Handle<SmallOrderedHashSet> = Self::rehash);

impl SmallOrderedHashMap {
    pub unsafe fn rehash(isolate: *mut Isolate, table: Handle<Self>, new_capacity: i32) -> Handle<Self> {
        SmallOrderedHashTableImpl::rehash::<{ Self::ENTRY_SIZE }, { Self::PREFIX_SIZE }, { Self::KEY_INDEX }>(
            isolate,
            table,
            new_capacity,
        )
    }
}

rt::forward!(SmallOrderedHashMap as RehashSmallOrderedHashSet: rehash(isolate: *mut Isolate, table: Handle<SmallOrderedHashMap>, new_capacity: i32) -> Handle<SmallOrderedHashMap> = Self::rehash);

impl SmallOrderedNameDictionary {
    pub unsafe fn rehash(isolate: *mut Isolate, table: Handle<Self>, new_capacity: i32) -> Handle<Self> {
        let new_table = SmallOrderedHashTableImpl::rehash::<
            { Self::ENTRY_SIZE },
            { Self::PREFIX_SIZE },
            { Self::KEY_INDEX },
        >(isolate, table, new_capacity);
        Self::set_hash(new_table.arrow().arrow(), Self::hash(table.arrow().arrow()));
        new_table
    }
}

rt::forward!(SmallOrderedNameDictionary as RehashSmallOrderedHashSet: rehash(isolate: *mut Isolate, table: Handle<SmallOrderedNameDictionary>, new_capacity: i32) -> Handle<SmallOrderedNameDictionary> = Self::rehash);

pub trait RehashSmallOrderedHashSet: Sized {
    unsafe fn rehash(isolate: *mut Isolate, table: Handle<Self>, new_capacity: i32) -> Handle<Self>;
}

rt::forward!(SmallOrderedHashTableImpl<SmallOrderedHashMap> as FindEntry: find_entry(this: *mut Self, isolate: *mut Isolate, key: TaggedObject) -> InternalIndex = Self::find_entry_2::<{ SmallOrderedHashMap::ENTRY_SIZE }, { SmallOrderedHashMap::PREFIX_SIZE }, { SmallOrderedHashMap::KEY_INDEX }>);
rt::forward!(SmallOrderedHashTableImpl<SmallOrderedHashSet> as FindEntry: find_entry(this: *mut Self, isolate: *mut Isolate, key: TaggedObject) -> InternalIndex = Self::find_entry_2::<{ SmallOrderedHashSet::ENTRY_SIZE }, { SmallOrderedHashSet::PREFIX_SIZE }, { SmallOrderedHashSet::KEY_INDEX }>);

impl<SmallTable: Copy, LargeTable: Copy> OrderedHashTableHandler<SmallTable, LargeTable> {
    pub unsafe fn allocate(isolate: *mut Isolate, capacity: i32) -> MaybeHandle<HeapObject>
    where
        SmallOrderedHashTableImpl<SmallTable>: Allocate_2<SmallTable>,
        LargeTable: Allocate,
    {
        if capacity < SmallOrderedHashTable::MAX_CAPACITY {
            return MaybeHandle::from_handle(
                <SmallOrderedHashTableImpl<SmallTable> as Allocate_2<SmallTable>>::allocate(
                    isolate,
                    capacity,
                    AllocationType::Young,
                ),
            );
        }
        MaybeHandle::from_maybe_handle(<LargeTable as Allocate>::allocate(isolate, capacity, AllocationType::Young))
    }

    pub unsafe fn delete<T: Copy, const N: i32, const M: i32, const K: i32>(
        isolate: *mut Isolate,
        table: Handle<HeapObject>,
        key: DirectHandle<Object>,
    ) -> bool
    where
        SmallTable: Is,
        T: DeleteSmallOrderedHashMap<SmallTable, N, M>,
        OrderedHashTable<LargeTable, K>: Delete<LargeTable>,
    {
        if <SmallTable as Is>::is(DirectHandle::from_handle(table)) {
            return <T as DeleteSmallOrderedHashMap<SmallTable, N, M>>::delete(
                isolate,
                cast::<SmallTable, HeapObject, _, Handle<SmallTable>>(table).deref(),
                key.deref_object(),
            );
        }
        // DCHECK(LargeTable::Is(table));
        // Note: Once we migrate to the a big hash table, we never migrate
        // down to a smaller hash table.
        <OrderedHashTable<LargeTable, K> as Delete<LargeTable>>::delete(
            isolate,
            cast::<LargeTable, HeapObject, _, Handle<LargeTable>>(table).deref(),
            key.deref_object(),
        )
    }

    pub unsafe fn has_key<const N: i32>(isolate: *mut Isolate, table: Handle<HeapObject>, key: Handle<Object>) -> bool
    where
        SmallTable: Is + HasKey,
        OrderedHashTable<LargeTable, N>: HasKeyWithTable<LargeTable>,
    {
        if <SmallTable as Is>::is(DirectHandle::from_handle(table)) {
            return <SmallTable as HasKey>::has_key(
                cast::<SmallTable, HeapObject, _, Handle<SmallTable>>(table).arrow().arrow(),
                isolate,
                DirectHandle::from_handle(key),
            );
        }
        // DCHECK(LargeTable::Is(table));
        <OrderedHashTable<LargeTable, N> as HasKeyWithTable<LargeTable>>::has_key(
            isolate,
            cast::<LargeTable, HeapObject, _, Tagged<LargeTable>>(table.deref_heap_object()),
            key.deref_object(),
        )
    }
}

impl OrderedHashTableHandler<SmallOrderedNameDictionary, OrderedNameDictionary> {
    pub unsafe fn allocate_small_ordered_name_dictionary(
        isolate: *mut Isolate,
        capacity: i32,
    ) -> MaybeHandle<HeapObject> {
        if capacity < SmallOrderedHashTable::MAX_CAPACITY {
            return MaybeHandle::from_handle(SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::allocate(
                isolate,
                capacity,
                AllocationType::Young,
            ));
        }
        MaybeHandle::from_maybe_handle(OrderedNameDictionary::allocate(isolate, capacity, AllocationType::Young))
    }
}

pub trait Is: Sized {
    unsafe fn is(table: DirectHandle<HeapObject>) -> bool;
}

pub trait Delete<Derived>: Sized {
    unsafe fn delete(isolate: *mut Isolate, table: Tagged<Derived>, key: TaggedObject) -> bool;
}

pub trait DeleteSmallOrderedHashMap<T, const N: i32, const M: i32>: Sized {
    unsafe fn delete(isolate: *mut Isolate, table: Tagged<T>, key: TaggedObject) -> bool;
}

pub trait HasKeyWithTable<Derived>: Sized {
    unsafe fn has_key(isolate: *mut Isolate, table: Tagged<Derived>, key: TaggedObject) -> bool;
}

pub trait HasKey: Sized {
    unsafe fn has_key(this: *mut Self, isolate: *mut Isolate, key: DirectHandle<Object>) -> bool;
}

impl OrderedHashMapHandler {
    pub unsafe fn adjust_representation(
        isolate: *mut Isolate,
        table: DirectHandle<SmallOrderedHashMap>,
    ) -> MaybeHandle<OrderedHashMap> {
        let mut new_table_candidate =
            OrderedHashMap::allocate(isolate, ORDERED_HASH_TABLE_MIN_SIZE, AllocationType::Young);
        let mut new_table = Handle::<OrderedHashMap>::new();
        if !new_table_candidate.to_handle(&raw mut new_table) {
            return new_table_candidate;
        }
        // TODO(gsathya): Optimize the lookup to not re calc offsets. Also,
        // unhandlify this code as we preallocate the new backing store with
        // the proper capacity.
        let mut range = SmallOrderedHashTableImpl::iterate_entries(
            table.arrow().arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedHashMap>
        );
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let entry = InternalIndex::deref(&raw mut begin);
                let key = DirectHandle::<Object>::with_object_object(
                    SmallOrderedHashTableImpl::key_at::<
                        { SmallOrderedHashMap::ENTRY_SIZE },
                        { SmallOrderedHashMap::PREFIX_SIZE },
                        { SmallOrderedHashMap::KEY_INDEX },
                    >(
                        table.arrow().arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>, entry
                    ),
                    isolate,
                );
                if is_the_hole_object(key.deref_object()) {
                    break 'next;
                }
                let value = DirectHandle::<Object>::with_object_object(
                    SmallOrderedHashTableImpl::get_data_entry::<
                        { SmallOrderedHashMap::ENTRY_SIZE },
                        { SmallOrderedHashMap::PREFIX_SIZE },
                    >(
                        table.arrow().arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedHashMap>,
                        entry.as_int(),
                        SmallOrderedHashMap::VALUE_INDEX,
                    ),
                    isolate,
                );
                new_table_candidate = OrderedHashMap::add(isolate, new_table, key, value);
                if !new_table_candidate.to_handle(&raw mut new_table) {
                    return new_table_candidate;
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        new_table_candidate
    }
}

impl OrderedHashSetHandler {
    pub unsafe fn adjust_representation(
        isolate: *mut Isolate,
        table: DirectHandle<SmallOrderedHashSet>,
    ) -> MaybeHandle<OrderedHashSet> {
        let mut new_table_candidate =
            OrderedHashSet::allocate(isolate, ORDERED_HASH_TABLE_MIN_SIZE, AllocationType::Young);
        let mut new_table = Handle::<OrderedHashSet>::new();
        if !new_table_candidate.to_handle(&raw mut new_table) {
            return new_table_candidate;
        }
        // TODO(gsathya): Optimize the lookup to not re calc offsets. Also,
        // unhandlify this code as we preallocate the new backing store with
        // the proper capacity.
        let mut range = SmallOrderedHashTableImpl::iterate_entries(
            table.arrow().arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedHashSet>
        );
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let entry = InternalIndex::deref(&raw mut begin);
                let key = DirectHandle::<Object>::with_object_object(
                    SmallOrderedHashTableImpl::key_at::<
                        { SmallOrderedHashSet::ENTRY_SIZE },
                        { SmallOrderedHashSet::PREFIX_SIZE },
                        { SmallOrderedHashSet::KEY_INDEX },
                    >(
                        table.arrow().arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>, entry
                    ),
                    isolate,
                );
                if is_the_hole_object(key.deref_object()) {
                    break 'next;
                }
                new_table_candidate = OrderedHashSet::add::<_, MaybeHandle<OrderedHashSet>>(isolate, new_table, key);
                if !new_table_candidate.to_handle(&raw mut new_table) {
                    return new_table_candidate;
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        new_table_candidate
    }
}

impl OrderedNameDictionaryHandler {
    pub unsafe fn adjust_representation(
        isolate: *mut Isolate,
        table: DirectHandle<SmallOrderedNameDictionary>,
    ) -> MaybeHandle<OrderedNameDictionary> {
        let mut new_table_candidate =
            OrderedNameDictionary::allocate(isolate, ORDERED_HASH_TABLE_MIN_SIZE, AllocationType::Young);
        let mut new_table = Handle::<OrderedNameDictionary>::new();
        if !new_table_candidate.to_handle(&raw mut new_table) {
            return new_table_candidate;
        }
        // TODO(gsathya): Optimize the lookup to not re calc offsets. Also,
        // unhandlify this code as we preallocate the new backing store with
        // the proper capacity.
        let mut range = SmallOrderedHashTableImpl::iterate_entries(
            table.arrow().arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>
        );
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let entry = InternalIndex::deref(&raw mut begin);
                let key = DirectHandle::with_object(
                    cast::<Name, Object, _, Tagged<Name>>(SmallOrderedHashTableImpl::key_at::<
                        { SmallOrderedNameDictionary::ENTRY_SIZE },
                        { SmallOrderedNameDictionary::PREFIX_SIZE },
                        { SmallOrderedNameDictionary::KEY_INDEX },
                    >(
                        table.arrow().arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                        entry,
                    )),
                    isolate,
                );
                if is_the_hole_tagged(key.deref().base) {
                    break 'next;
                }
                let value = DirectHandle::<Object>::with_object_object(
                    SmallOrderedNameDictionary::value_at(table.arrow().arrow().arrow(), entry),
                    isolate,
                );
                let details = SmallOrderedNameDictionary::details_at(table.arrow().arrow().arrow(), entry);
                new_table_candidate = OrderedNameDictionary::add(isolate, new_table, key, value, details);
                if !new_table_candidate.to_handle(&raw mut new_table) {
                    return new_table_candidate;
                }
            }
            InternalIndex::inc(&raw mut begin);
        }
        new_table_candidate
    }
}

impl OrderedHashMapHandler {
    pub unsafe fn add(
        isolate: *mut Isolate,
        mut table: Handle<HeapObject>,
        key: DirectHandle<Object>,
        value: DirectHandle<Object>,
    ) -> MaybeHandle<HeapObject> {
        if is_small_ordered_hash_map(table.deref_heap_object()) {
            let small_map = cast::<SmallOrderedHashMap, HeapObject, _, Handle<SmallOrderedHashMap>>(table);
            let new_map = SmallOrderedHashMap::add(isolate, small_map, key, value);
            if !new_map.base.is_null() {
                return MaybeHandle::from_handle(new_map.to_handle_checked());
            }
            // We couldn't add to the small table, let's migrate to the
            // big table.
            let table_candidate = Self::adjust_representation(isolate, DirectHandle::from_handle(small_map));
            if !table_candidate.to_handle_2(&raw mut table) {
                return MaybeHandle::from_maybe_handle(table_candidate);
            }
        }
        rt::dcheck!(is_ordered_hash_map(table.deref_heap_object()));
        MaybeHandle::from_maybe_handle(OrderedHashMap::add(
            isolate,
            cast::<OrderedHashMap, HeapObject, _, _>(table),
            key,
            value,
        ))
    }
}

impl OrderedHashSetHandler {
    pub unsafe fn add(
        isolate: *mut Isolate,
        mut table: Handle<HeapObject>,
        key: DirectHandle<Object>,
    ) -> MaybeHandle<HeapObject> {
        if is_small_ordered_hash_set(table.deref_heap_object()) {
            let small_set = cast::<SmallOrderedHashSet, HeapObject, _, Handle<SmallOrderedHashSet>>(table);
            let new_set = SmallOrderedHashSet::add(isolate, small_set, key);
            if !new_set.base.is_null() {
                return MaybeHandle::from_handle(new_set.to_handle_checked());
            }
            // We couldn't add to the small table, let's migrate to the
            // big table.
            let table_candidate = Self::adjust_representation(isolate, DirectHandle::from_handle(small_set));
            if !table_candidate.to_handle_2(&raw mut table) {
                return MaybeHandle::from_maybe_handle(table_candidate);
            }
        }
        rt::dcheck!(is_ordered_hash_set_heap_object(table.deref_heap_object()));
        MaybeHandle::from_maybe_handle(OrderedHashSet::add::<_, MaybeHandle<OrderedHashSet>>(
            isolate,
            cast::<OrderedHashSet, HeapObject, _, Handle<OrderedHashSet>>(table),
            key,
        ))
    }
}

impl OrderedNameDictionaryHandler {
    pub unsafe fn add(
        isolate: *mut Isolate,
        mut table: Handle<HeapObject>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
    ) -> MaybeHandle<HeapObject> {
        if is_small_ordered_name_dictionary(table.deref_heap_object()) {
            let small_dict =
                cast::<SmallOrderedNameDictionary, HeapObject, _, Handle<SmallOrderedNameDictionary>>(table);
            let new_dict = SmallOrderedNameDictionary::add(isolate, small_dict, key, value, details);
            if !new_dict.base.is_null() {
                return MaybeHandle::from_handle(new_dict.to_handle_checked());
            }
            // We couldn't add to the small table, let's migrate to the
            // big table.
            let table_candidate = Self::adjust_representation(isolate, DirectHandle::from_handle(small_dict));
            if !table_candidate.to_handle_2(&raw mut table) {
                return MaybeHandle::from_maybe_handle(table_candidate);
            }
        }
        rt::dcheck!(is_ordered_name_dictionary(table.deref_heap_object()));
        MaybeHandle::from_maybe_handle(OrderedNameDictionary::add(
            isolate,
            cast::<OrderedNameDictionary, HeapObject, _, _>(table),
            key,
            value,
            details,
        ))
    }

    pub unsafe fn set_entry(
        table: TaggedHeapObject,
        entry: InternalIndex,
        key: TaggedObject,
        value: TaggedObject,
        details: PropertyDetails,
    ) {
        if is_small_ordered_name_dictionary(table) {
            SmallOrderedNameDictionary::set_entry(
                cast::<SmallOrderedNameDictionary, HeapObject, _, Tagged<SmallOrderedNameDictionary>>(table).arrow(),
                entry,
                key,
                value,
                details,
            );
            return;
        }
        rt::dcheck!(is_ordered_name_dictionary(table));
        OrderedNameDictionary::set_entry(
            cast::<OrderedNameDictionary, HeapObject, _, Tagged<OrderedNameDictionary>>(table).arrow(),
            entry,
            key,
            value,
            details,
        );
    }

    pub unsafe fn find_entry(isolate: *mut Isolate, table: TaggedHeapObject, key: Tagged<Name>) -> InternalIndex {
        if is_small_ordered_name_dictionary(table) {
            return SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                cast::<SmallOrderedNameDictionary, HeapObject, _, Tagged<SmallOrderedNameDictionary>>(table).arrow()
                    as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key.base.base),
            );
        }
        rt::dcheck!(is_ordered_name_dictionary(table));
        OrderedNameDictionary::find_entry(
            cast::<OrderedNameDictionary, HeapObject, _, Tagged<OrderedNameDictionary>>(table).arrow(),
            isolate,
            TaggedObject::from_tagged_impl(key.base.base),
        )
    }

    /// Returns the value for entry.
    pub unsafe fn value_at(table: TaggedHeapObject, entry: InternalIndex) -> TaggedObject {
        if is_small_ordered_name_dictionary(table) {
            return SmallOrderedNameDictionary::value_at(
                cast::<SmallOrderedNameDictionary, HeapObject, _, Tagged<SmallOrderedNameDictionary>>(table).arrow(),
                entry,
            );
        }
        rt::dcheck!(is_ordered_name_dictionary(table));
        OrderedNameDictionary::value_at(
            cast::<OrderedNameDictionary, HeapObject, _, Tagged<OrderedNameDictionary>>(table).arrow(),
            entry,
        )
    }

    /// Set the value for entry.
    pub unsafe fn value_at_put(table: TaggedHeapObject, entry: InternalIndex, value: TaggedObject) {
        if is_small_ordered_name_dictionary(table) {
            SmallOrderedNameDictionary::value_at_put(
                cast::<SmallOrderedNameDictionary, HeapObject, _, Tagged<SmallOrderedNameDictionary>>(table).arrow(),
                entry,
                value,
            );
            return;
        }
        rt::dcheck!(is_ordered_name_dictionary(table));
        OrderedNameDictionary::value_at_put(
            cast::<OrderedNameDictionary, HeapObject, _, Tagged<OrderedNameDictionary>>(table).arrow(),
            entry,
            value,
        );
    }

    /// Returns the property details for the property at entry.
    pub unsafe fn details_at(table: TaggedHeapObject, entry: InternalIndex) -> PropertyDetails {
        if is_small_ordered_name_dictionary(table) {
            return SmallOrderedNameDictionary::details_at(
                cast::<SmallOrderedNameDictionary, HeapObject, _, Tagged<SmallOrderedNameDictionary>>(table).arrow(),
                entry,
            );
        }
        rt::dcheck!(is_ordered_name_dictionary(table));
        OrderedNameDictionary::details_at(
            cast::<OrderedNameDictionary, HeapObject, _, Tagged<OrderedNameDictionary>>(table).arrow(),
            entry,
        )
    }

    /// Set the details for entry.
    pub unsafe fn details_at_put(table: TaggedHeapObject, entry: InternalIndex, details: PropertyDetails) {
        if is_small_ordered_name_dictionary(table) {
            SmallOrderedNameDictionary::details_at_put(
                cast::<SmallOrderedNameDictionary, HeapObject, _, Tagged<SmallOrderedNameDictionary>>(table).arrow(),
                entry,
                details,
            );
            return;
        }
        rt::dcheck!(is_ordered_name_dictionary(table));
        OrderedNameDictionary::details_at_put(
            cast::<OrderedNameDictionary, HeapObject, _, Tagged<OrderedNameDictionary>>(table).arrow(),
            entry,
            details,
        );
    }

    pub unsafe fn hash(table: TaggedHeapObject) -> i32 {
        if is_small_ordered_name_dictionary(table) {
            return SmallOrderedNameDictionary::hash(
                cast::<SmallOrderedNameDictionary, HeapObject, _, Tagged<SmallOrderedNameDictionary>>(table).arrow(),
            );
        }
        rt::dcheck!(is_ordered_name_dictionary(table));
        OrderedNameDictionary::hash(
            cast::<OrderedNameDictionary, HeapObject, _, Tagged<OrderedNameDictionary>>(table).arrow(),
        )
    }

    pub unsafe fn set_hash(table: TaggedHeapObject, hash: i32) {
        if is_small_ordered_name_dictionary(table) {
            SmallOrderedNameDictionary::set_hash(
                cast::<SmallOrderedNameDictionary, HeapObject, _, Tagged<SmallOrderedNameDictionary>>(table).arrow(),
                hash,
            );
            return;
        }
        rt::dcheck!(is_ordered_name_dictionary(table));
        OrderedNameDictionary::set_hash(
            cast::<OrderedNameDictionary, HeapObject, _, Tagged<OrderedNameDictionary>>(table).arrow(),
            hash,
        );
    }

    pub unsafe fn key_at(table: TaggedHeapObject, entry: InternalIndex) -> Tagged<Name> {
        if is_small_ordered_name_dictionary(table) {
            return cast::<Name, Object, _, _>(SmallOrderedHashTableImpl::key_at::<
                { SmallOrderedNameDictionary::ENTRY_SIZE },
                { SmallOrderedNameDictionary::PREFIX_SIZE },
                { SmallOrderedNameDictionary::KEY_INDEX },
            >(
                cast::<SmallOrderedNameDictionary, HeapObject, _, Tagged<SmallOrderedNameDictionary>>(table).arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                entry,
            ));
        }
        cast::<Name, Object, _, _>(OrderedHashTable::key_at::<
            { OrderedHashTable::<OrderedNameDictionary, 3>::ENTRY_SIZE },
        >(
            cast::<OrderedNameDictionary, HeapObject, _, Tagged<OrderedNameDictionary>>(table).arrow()
                as *mut OrderedHashTable<OrderedNameDictionary, 3>,
            entry,
        ))
    }

    pub unsafe fn number_of_elements(table: TaggedHeapObject) -> i32 {
        if is_small_ordered_name_dictionary(table) {
            return SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(
                cast::<SmallOrderedNameDictionary, HeapObject, _, Tagged<SmallOrderedNameDictionary>>(table).arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            );
        }
        OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
            cast::<OrderedNameDictionary, HeapObject, _, Tagged<OrderedNameDictionary>>(table).arrow()
                as *const OrderedHashTable<OrderedNameDictionary, 3>,
        )
    }

    pub unsafe fn capacity(table: TaggedHeapObject) -> i32 {
        if is_small_ordered_name_dictionary(table) {
            return SmallOrderedHashTableImpl::capacity(
                cast::<SmallOrderedNameDictionary, HeapObject, _, Tagged<SmallOrderedNameDictionary>>(table).arrow()
                    as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            );
        }
        OrderedHashTable::capacity(
            cast::<OrderedNameDictionary, HeapObject, _, Tagged<OrderedNameDictionary>>(table).arrow()
                as *mut OrderedHashTable<OrderedNameDictionary, 3>,
        )
    }

    pub unsafe fn shrink(isolate: *mut Isolate, table: Handle<HeapObject>) -> DirectHandle<HeapObject> {
        if is_small_ordered_name_dictionary(table.deref_heap_object()) {
            let small_dict =
                cast::<SmallOrderedNameDictionary, HeapObject, _, Handle<SmallOrderedNameDictionary>>(table);
            return DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(
                SmallOrderedHashTableImpl::shrink(isolate, small_dict),
            );
        }
        let large_dict = cast::<OrderedNameDictionary, HeapObject, _, Handle<OrderedNameDictionary>>(table);
        DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(
            OrderedHashTable::<OrderedNameDictionary, 3>::shrink(isolate, large_dict),
        )
    }

    pub unsafe fn delete_entry(
        isolate: *mut Isolate,
        table: Handle<HeapObject>,
        entry: InternalIndex,
    ) -> DirectHandle<HeapObject> {
        if is_small_ordered_name_dictionary(table.deref_heap_object()) {
            let small_dict =
                cast::<SmallOrderedNameDictionary, HeapObject, _, Handle<SmallOrderedNameDictionary>>(table);
            return DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(
                SmallOrderedNameDictionary::delete_entry(isolate, small_dict, entry),
            );
        }
        let large_dict = cast::<OrderedNameDictionary, HeapObject, _, Handle<OrderedNameDictionary>>(table);
        DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(OrderedNameDictionary::delete_entry(
            isolate, large_dict, entry,
        ))
    }
}

pub trait GetEmpty: Sized {
    unsafe fn get_empty(ro_roots: ReadOnlyRoots) -> TaggedHeapObject;
}

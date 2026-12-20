// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/ordered-hash-table-inl.h, src/objects/ordered-hash-table.cc, src/objects/ordered-hash-table.h

use crate::include::v8_maybe::NULL_MAYBE;
use crate::lib::bit::bit_ceil;
use crate::src::base::logging::check;
use crate::src::base::macros::round_up_i32;
use crate::src::common::globals::{
    AllocationType, ONE_BYTE_SIZE, SMALL_ORDERED_HASH_MAP_MIN_CAPACITY, SMALL_ORDERED_HASH_SET_MIN_CAPACITY,
    TAGGED_SIZE,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::copies::base::macros::round_up_x_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::cast;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::heap_object::{
    HeapObject, is_name, is_ordered_hash_map, is_ordered_hash_set_heap_object, is_small_ordered_hash_map,
    is_small_ordered_hash_set, is_small_ordered_name_dictionary,
};
use crate::src::objects::hole::TheHole;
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
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedHeapObject, TaggedMaybeObject, TaggedObject, TaggedSmi};
use crate::src::objects::tagged_field::{TaggedField, TaggedMember};
use crate::src::roots::roots::{ReadOnlyRoots, RootIndex, RootsTable, get_read_only_roots};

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
    pub _of: std::marker::PhantomData<Derived>,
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
        let entry =
            Self::find_entry::<{ Self::ENTRY_SIZE }, { Self::CHAIN_OFFSET }>(table.arrow() as *mut Self, isolate, key);
        entry.is_found()
    }

    pub unsafe fn rehash_with_new_capacity_ordered_hash_map_direct_handle(
        isolate: *mut Isolate,
        table: DirectHandle<OrderedHashMap>,
        new_capacity: i32,
    ) -> MaybeDirectHandle<OrderedHashMap> {
        let new_table_candidate = MaybeDirectHandle::<OrderedHashMap>::from_maybe_handle(OrderedHashMap::allocate(
            isolate,
            new_capacity,
            if HeapLayout::in_young_generation_heap_object(table.deref().base) {
                AllocationType::Young
            } else {
                AllocationType::Old
            },
        ));
        let mut new_table = DirectHandle::<OrderedHashMap>::new();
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
                for i in 0..2i32 {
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
        Self::set_number_of_elements::<{ OrderedHashMap::PREFIX_SIZE }>(
            new_table.arrow().arrow().arrow() as *mut Self,
            Self::number_of_elements(table.arrow().arrow().arrow() as *const Self),
        );
        if Self::number_of_buckets(table.arrow().arrow().arrow() as *const Self) > 0 {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::set_next_table::<{ OrderedHashMap::PREFIX_SIZE }>(
                table.arrow().arrow().arrow() as *mut Self,
                new_table.deref(),
            );
        }
        new_table_candidate
    }

    pub unsafe fn rehash_with_new_capacity_ordered_hash_map_handle(
        isolate: *mut Isolate,
        table: Handle<OrderedHashMap>,
        new_capacity: i32,
    ) -> MaybeHandle<OrderedHashMap> {
        let new_table_candidate = OrderedHashMap::allocate(
            isolate,
            new_capacity,
            if HeapLayout::in_young_generation_heap_object(table.deref().base) {
                AllocationType::Young
            } else {
                AllocationType::Old
            },
        );
        let mut new_table = DirectHandle::<OrderedHashMap>::new();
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
                for i in 0..2i32 {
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
        Self::set_number_of_elements::<{ OrderedHashMap::PREFIX_SIZE }>(
            new_table.arrow().arrow().arrow() as *mut Self,
            Self::number_of_elements(table.arrow().arrow() as *const Self),
        );
        if Self::number_of_buckets(table.arrow().arrow() as *const Self) > 0 {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::set_next_table::<{ OrderedHashMap::PREFIX_SIZE }>(
                table.arrow().arrow() as *mut Self,
                new_table.deref(),
            );
        }
        new_table_candidate
    }

    /// Returns a true value if the OrderedHashTable contains the key and
    /// the key has been deleted. This does not shrink the table.
    pub unsafe fn delete(isolate: *mut Isolate, table: Tagged<OrderedHashMap>, key: TaggedObject) -> bool {
        let entry =
            Self::find_entry::<{ Self::ENTRY_SIZE }, { Self::CHAIN_OFFSET }>(table.arrow() as *mut Self, isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let nof = Self::number_of_elements(table.arrow() as *const Self);
        let nod = Self::number_of_deleted_elements(table.arrow() as *const Self);
        let index = Self::entry_to_index::<{ Self::ENTRY_SIZE }>(table.arrow() as *mut Self, entry);
        let hash_table_hole =
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).hash_table_hole_value().base.base.base);
        for i in 0..2i32 {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                index.wrapping_add(i) as u32,
                hash_table_hole,
                DEFAULT_MODE,
            );
        }
        Self::set_number_of_elements::<{ OrderedHashMap::PREFIX_SIZE }>(
            table.arrow() as *mut Self,
            nof.wrapping_sub(1),
        );
        Self::set_number_of_deleted_elements::<{ OrderedHashMap::PREFIX_SIZE }>(
            table.arrow() as *mut Self,
            nod.wrapping_add(1),
        );
        true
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
        let entry =
            Self::find_entry::<{ Self::ENTRY_SIZE }, { Self::CHAIN_OFFSET }>(table.arrow() as *mut Self, isolate, key);
        entry.is_found()
    }

    pub unsafe fn rehash_with_new_capacity_ordered_hash_set_direct_handle(
        isolate: *mut Isolate,
        table: DirectHandle<OrderedHashSet>,
        new_capacity: i32,
    ) -> MaybeDirectHandle<OrderedHashSet> {
        let new_table_candidate = MaybeDirectHandle::<OrderedHashSet>::from_maybe_handle(OrderedHashSet::allocate(
            isolate,
            new_capacity,
            if HeapLayout::in_young_generation_heap_object(table.deref().base) {
                AllocationType::Young
            } else {
                AllocationType::Old
            },
        ));
        let mut new_table = DirectHandle::<OrderedHashSet>::new();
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
                for i in 0..1i32 {
                    let value = <TaggedArrayBase<FixedArray, Object>>::get(
                        table.arrow().arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        (old_index + i) as u32,
                    );
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        new_table.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        (new_index + i) as u32,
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
        Self::set_number_of_elements::<{ OrderedHashSet::PREFIX_SIZE }>(
            new_table.arrow().arrow().arrow() as *mut Self,
            Self::number_of_elements(table.arrow().arrow().arrow() as *const Self),
        );
        if Self::number_of_buckets(table.arrow().arrow().arrow() as *const Self) > 0 {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::set_next_table::<{ OrderedHashSet::PREFIX_SIZE }>(
                table.arrow().arrow().arrow() as *mut Self,
                new_table.deref(),
            );
        }
        new_table_candidate
    }

    pub unsafe fn rehash_with_new_capacity_ordered_hash_set_handle(
        isolate: *mut Isolate,
        table: Handle<OrderedHashSet>,
        new_capacity: i32,
    ) -> MaybeHandle<OrderedHashSet> {
        let new_table_candidate = OrderedHashSet::allocate(
            isolate,
            new_capacity,
            if HeapLayout::in_young_generation_heap_object(table.deref().base) {
                AllocationType::Young
            } else {
                AllocationType::Old
            },
        );
        let mut new_table = DirectHandle::<OrderedHashSet>::new();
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
                for i in 0..1i32 {
                    let value = <TaggedArrayBase<FixedArray, Object>>::get(
                        table.arrow().arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        (old_index + i) as u32,
                    );
                    <TaggedArrayBase<FixedArray, Object>>::set_value(
                        new_table.arrow().arrow().arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                        (new_index + i) as u32,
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
        Self::set_number_of_elements::<{ OrderedHashSet::PREFIX_SIZE }>(
            new_table.arrow().arrow().arrow() as *mut Self,
            Self::number_of_elements(table.arrow().arrow() as *const Self),
        );
        if Self::number_of_buckets(table.arrow().arrow() as *const Self) > 0 {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::set_next_table::<{ OrderedHashSet::PREFIX_SIZE }>(
                table.arrow().arrow() as *mut Self,
                new_table.deref(),
            );
        }
        new_table_candidate
    }

    pub unsafe fn delete(isolate: *mut Isolate, table: Tagged<OrderedHashSet>, key: TaggedObject) -> bool {
        let entry =
            Self::find_entry::<{ Self::ENTRY_SIZE }, { Self::CHAIN_OFFSET }>(table.arrow() as *mut Self, isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let nof = Self::number_of_elements(table.arrow() as *const Self);
        let nod = Self::number_of_deleted_elements(table.arrow() as *const Self);
        let index = Self::entry_to_index::<{ Self::ENTRY_SIZE }>(table.arrow() as *mut Self, entry);
        let hash_table_hole =
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).hash_table_hole_value().base.base.base);
        for i in 0..1i32 {
            <TaggedArrayBase<FixedArray, Object>>::set_value(
                table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                (index + i) as u32,
                hash_table_hole,
                DEFAULT_MODE,
            );
        }
        Self::set_number_of_elements::<{ OrderedHashSet::PREFIX_SIZE }>(
            table.arrow() as *mut Self,
            nof.wrapping_sub(1),
        );
        Self::set_number_of_deleted_elements::<{ OrderedHashSet::PREFIX_SIZE }>(
            table.arrow() as *mut Self,
            nod.wrapping_add(1),
        );
        true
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
        let entry = OrderedNameDictionary::find_entry::<Isolate>(table.arrow(), isolate, key);
        entry.is_found()
    }

    pub unsafe fn rehash_with_new_capacity_ordered_name_dictionary_direct_handle(
        isolate: *mut Isolate,
        table: DirectHandle<OrderedNameDictionary>,
        new_capacity: i32,
    ) -> MaybeDirectHandle<OrderedNameDictionary> {
        let new_table_candidate =
            MaybeDirectHandle::<OrderedNameDictionary>::from_maybe_handle(OrderedNameDictionary::allocate(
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

    pub unsafe fn rehash_with_new_capacity_ordered_name_dictionary_handle(
        isolate: *mut Isolate,
        table: Handle<OrderedNameDictionary>,
        new_capacity: i32,
    ) -> MaybeHandle<OrderedNameDictionary> {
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

    pub unsafe fn delete(isolate: *mut Isolate, table: Tagged<OrderedNameDictionary>, key: TaggedObject) -> bool {
        let entry = OrderedNameDictionary::find_entry::<Isolate>(table.arrow(), isolate, key);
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
        cast::<TaggedObject, Tagged<Derived>, Derived, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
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
        entry_int
    }

    #[inline]
    pub unsafe fn next_chain_entry_raw<const N: i32, const M: i32>(this: *mut Self, entry: i32) -> i32
    where
        Self: HashTableStartIndex + NumberOfBuckets,
    {
        let next_entry = <TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::entry_to_index_raw::<N>(this, entry).wrapping_add(M) as u32,
        );
        let next_entry_int = Smi::to_int(next_entry);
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
        capacity = bit_ceil::<u32>(INITIAL_CAPACITY.max(capacity) as u32) as i32;
        if capacity > Self::max_capacity::<N>() {
            // Throw range_error with a generic message.
            Isolate::throw(
                isolate,
                TaggedObject::from_tagged_impl(
                    Factory::new_range_error_with_args_internalized_string(
                        Isolate::factory(isolate),
                        MessageTemplate::CollectionGrowFailed,
                        FactoryBase::<Factory>::empty_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
                    )
                    .deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::from_null_maybe_type(NULL_MAYBE);
        }
        let num_buckets = capacity / LOAD_FACTOR;
        // TODO(375937549): Convert to uint32_t.
        let length = <Self as HashTableStartIndex>::hash_table_start_index()
            .wrapping_add(num_buckets)
            .wrapping_add(capacity.wrapping_mul(N));
        let backing_store = FactoryBase::<Factory>::new_fixed_array_with_map::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            DirectHandle::<Map>::from_handle(<Derived as GetMap>::get_map(Isolate::roots_table(isolate))),
            length as u32,
            allocation,
        );
        let table = cast::<Handle<FixedArray>, Handle<Derived>, Derived, FixedArray>(backing_store);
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
        MaybeHandle::from_handle::<Derived>(table)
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
        // TODO(375937549): Convert to uint32_t.
        let length = <Self as HashTableStartIndex>::hash_table_start_index();
        let backing_store = FactoryBase::<Factory>::new_fixed_array_with_map::<Isolate>(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            DirectHandle::<Map>::from_handle(<Derived as GetMap>::get_map(Isolate::roots_table(isolate))),
            length as u32,
            allocation,
        );
        let table = cast::<Handle<FixedArray>, Handle<Derived>, Derived, FixedArray>(backing_store);
        let raw_table = table.deref();
        Self::set_number_of_buckets::<N>(raw_table.arrow() as *mut Self, 0);
        Self::set_number_of_elements::<N>(raw_table.arrow() as *mut Self, 0);
        Self::set_number_of_deleted_elements::<N>(raw_table.arrow() as *mut Self, 0);
        MaybeHandle::from_handle::<Derived>(table)
    }

    /// Returns an OrderedHashTable (possibly |table|) with enough space
    /// to add at least one new element.
    pub unsafe fn ensure_capacity_for_adding_direct_handle(
        isolate: *mut Isolate,
        table: DirectHandle<Derived>,
    ) -> MaybeDirectHandle<Derived>
    where
        Self: NumberOfElements + NumberOfDeletedElements + NumberOfBuckets,
        Derived: Rehash_2<DirectHandle<Derived>, MaybeDirectHandle<Derived>>,
    {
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
        <Derived as Rehash_2<DirectHandle<Derived>, MaybeDirectHandle<Derived>>>::rehash(isolate, table, new_capacity)
    }

    pub unsafe fn ensure_capacity_for_adding(isolate: *mut Isolate, table: Handle<Derived>) -> MaybeHandle<Derived>
    where
        Self: NumberOfElements + NumberOfDeletedElements + NumberOfBuckets,
        Derived: Rehash_2<Handle<Derived>, MaybeHandle<Derived>>,
    {
        let nof = <Self as NumberOfElements>::number_of_elements(table.arrow().arrow() as *const Self);
        let nod = <Self as NumberOfDeletedElements>::number_of_deleted_elements(table.arrow().arrow() as *const Self);
        let capacity = Self::capacity(table.arrow().arrow() as *mut Self);
        if nof.wrapping_add(nod) < capacity {
            return MaybeHandle::from_handle::<Derived>(table);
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
        <Derived as Rehash_2<Handle<Derived>, MaybeHandle<Derived>>>::rehash(isolate, table, new_capacity)
    }

    /// Returns an OrderedHashTable (possibly |table|) that's shrunken
    /// if possible.
    pub unsafe fn shrink_direct_handle(isolate: *mut Isolate, table: DirectHandle<Derived>) -> DirectHandle<Derived>
    where
        Self: NumberOfElements + NumberOfBuckets,
        Derived: Rehash_2<DirectHandle<Derived>, MaybeDirectHandle<Derived>>,
    {
        let nof = <Self as NumberOfElements>::number_of_elements(table.arrow().arrow().arrow() as *const Self);
        let capacity = Self::capacity(table.arrow().arrow().arrow() as *mut Self);
        if nof >= capacity >> 2 {
            return table;
        }
        <Derived as Rehash_2<DirectHandle<Derived>, MaybeDirectHandle<Derived>>>::rehash(isolate, table, capacity / 2)
            .to_handle_checked()
    }

    pub unsafe fn shrink(isolate: *mut Isolate, table: Handle<Derived>) -> Handle<Derived>
    where
        Self: NumberOfElements + NumberOfBuckets,
        Derived: Rehash_2<Handle<Derived>, MaybeHandle<Derived>>,
    {
        let nof = <Self as NumberOfElements>::number_of_elements(table.arrow().arrow() as *const Self);
        let capacity = Self::capacity(table.arrow().arrow() as *mut Self);
        if nof >= capacity >> 2 {
            return table;
        }
        <Derived as Rehash_2<Handle<Derived>, MaybeHandle<Derived>>>::rehash(isolate, table, capacity / 2)
            .to_handle_checked()
    }

    /// Returns a new empty OrderedHashTable and records the clearing so that
    /// existing iterators can be updated.
    pub unsafe fn clear<const N: i32, const M: i32>(isolate: *mut Isolate, table: Handle<Derived>) -> Handle<Derived>
    where
        Self: HashTableStartIndex + NumberOfBuckets,
        Derived: GetMap,
    {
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

    pub unsafe fn rehash(isolate: *mut Isolate, table: DirectHandle<Derived>) -> MaybeDirectHandle<Derived>
    where
        Self: Rehash<DirectHandle<Derived>, MaybeDirectHandle<Derived>> + NumberOfBuckets,
    {
        <Self as Rehash<DirectHandle<Derived>, MaybeDirectHandle<Derived>>>::rehash(
            isolate,
            table,
            Self::capacity(table.arrow().arrow().arrow() as *mut Self),
        )
    }

    pub unsafe fn rehash_handle(isolate: *mut Isolate, table: Handle<Derived>) -> MaybeHandle<Derived>
    where
        Self: Rehash<Handle<Derived>, MaybeHandle<Derived>> + NumberOfBuckets,
    {
        <Self as Rehash<Handle<Derived>, MaybeHandle<Derived>>>::rehash(
            isolate,
            table,
            Self::capacity(table.arrow().arrow() as *mut Self),
        )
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

pub trait NumberOfElements: Sized {
    unsafe fn number_of_elements(this: *const Self) -> i32;
}

impl NumberOfElements for OrderedHashTable<OrderedHashMap, 2> {
    #[inline(always)]
    unsafe fn number_of_elements(this: *const Self) -> i32 {
        OrderedHashTable::<OrderedHashMap, 2>::number_of_elements(this)
    }
}

impl NumberOfElements for OrderedHashTable<OrderedHashSet, 1> {
    #[inline(always)]
    unsafe fn number_of_elements(this: *const Self) -> i32 {
        OrderedHashTable::<OrderedHashSet, 1>::number_of_elements(this)
    }
}

impl NumberOfElements for OrderedHashTable<OrderedNameDictionary, 3> {
    #[inline(always)]
    unsafe fn number_of_elements(this: *const Self) -> i32 {
        OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(this)
    }
}

pub trait NumberOfDeletedElements: Sized {
    unsafe fn number_of_deleted_elements(this: *const Self) -> i32;
}

impl NumberOfDeletedElements for OrderedHashTable<OrderedHashMap, 2> {
    #[inline(always)]
    unsafe fn number_of_deleted_elements(this: *const Self) -> i32 {
        OrderedHashTable::<OrderedHashMap, 2>::number_of_deleted_elements(this)
    }
}

impl NumberOfDeletedElements for OrderedHashTable<OrderedHashSet, 1> {
    #[inline(always)]
    unsafe fn number_of_deleted_elements(this: *const Self) -> i32 {
        OrderedHashTable::<OrderedHashSet, 1>::number_of_deleted_elements(this)
    }
}

impl NumberOfDeletedElements for OrderedHashTable<OrderedNameDictionary, 3> {
    #[inline(always)]
    unsafe fn number_of_deleted_elements(this: *const Self) -> i32 {
        OrderedHashTable::<OrderedNameDictionary, 3>::number_of_deleted_elements(this)
    }
}

pub trait NumberOfBuckets: Sized {
    unsafe fn number_of_buckets(this: *const Self) -> i32;
}

impl NumberOfBuckets for OrderedHashTable<OrderedHashMap, 2> {
    #[inline(always)]
    unsafe fn number_of_buckets(this: *const Self) -> i32 {
        OrderedHashTable::<OrderedHashMap, 2>::number_of_buckets(this)
    }
}

impl NumberOfBuckets for OrderedHashTable<OrderedHashSet, 1> {
    #[inline(always)]
    unsafe fn number_of_buckets(this: *const Self) -> i32 {
        OrderedHashTable::<OrderedHashSet, 1>::number_of_buckets(this)
    }
}

impl NumberOfBuckets for OrderedHashTable<OrderedNameDictionary, 3> {
    #[inline(always)]
    unsafe fn number_of_buckets(this: *const Self) -> i32 {
        OrderedHashTable::<OrderedNameDictionary, 3>::number_of_buckets(this)
    }
}

pub trait HashTableStartIndex: Sized {
    unsafe fn hash_table_start_index() -> i32;
}

impl HashTableStartIndex for OrderedHashTable<OrderedHashMap, 2> {
    #[inline(always)]
    unsafe fn hash_table_start_index() -> i32 { OrderedHashTable::<OrderedHashMap, 2>::hash_table_start_index() }
}

impl HashTableStartIndex for OrderedHashTable<OrderedHashSet, 1> {
    #[inline(always)]
    unsafe fn hash_table_start_index() -> i32 { OrderedHashTable::<OrderedHashSet, 1>::hash_table_start_index() }
}

impl HashTableStartIndex for OrderedHashTable<OrderedNameDictionary, 3> {
    #[inline(always)]
    unsafe fn hash_table_start_index() -> i32 { OrderedHashTable::<OrderedNameDictionary, 3>::hash_table_start_index() }
}

pub trait NumberOfElementsOffset: Sized {
    unsafe fn number_of_elements_offset() -> i32;
}

impl NumberOfElementsOffset for OrderedHashTable<OrderedHashMap, 2> {
    #[inline(always)]
    unsafe fn number_of_elements_offset() -> i32 { OrderedHashTable::<OrderedHashMap, 2>::number_of_elements_offset() }
}

#[cfg(feature = "builtins")]
impl NumberOfElementsOffset for OrderedHashTable<OrderedHashSet, 1> {
    #[inline(always)]
    unsafe fn number_of_elements_offset() -> i32 { OrderedHashTable::<OrderedHashSet, 1>::number_of_elements_offset() }
}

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
    pub _of: std::marker::PhantomData<Derived>,
}

impl<Derived: Copy> SmallOrderedHashTableImpl<Derived> {
    /// Returns total size in bytes required for a table of given
    /// capacity.
    #[inline]
    pub unsafe fn size_for(capacity: i32) -> i32
    where
        Self: DataTableSizeFor + PaddingOffset,
    {
        let data_table_size = <Self as DataTableSizeFor>::data_table_size_for(capacity);
        let hash_table_size = capacity / SmallOrderedHashTable::LOAD_FACTOR;
        let chain_table_size = capacity;
        let total_size = Self::data_table_start_offset()
            .wrapping_add(data_table_size)
            .wrapping_add(hash_table_size)
            .wrapping_add(chain_table_size);
        round_up_x_i32(total_size, TAGGED_SIZE as isize)
    }

    /// Returns the number elements that can fit into the allocated table.
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> i32
    where
        Self: NumberOfBuckets_2,
    {
        let capacity =
            <Self as NumberOfBuckets_2>::number_of_buckets(this).wrapping_mul(SmallOrderedHashTable::LOAD_FACTOR);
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
    pub unsafe fn get_buckets_start_offset(this: *const Self) -> i32
    where
        Self: NumberOfBuckets_2 + DataTableSizeFor + PaddingOffset,
    {
        let capacity = Self::capacity(this);
        let data_table_size = <Self as DataTableSizeFor>::data_table_size_for(capacity);
        Self::data_table_start_offset().wrapping_add(data_table_size)
    }

    #[inline]
    pub unsafe fn get_hash_table_start_address(this: *const Self, capacity: i32) -> usize
    where
        Self: PaddingOffset + DataTableSizeFor,
    {
        HeapObject::field_address(
            &raw const (*this).base.base,
            Self::data_table_start_offset().wrapping_add(<Self as DataTableSizeFor>::data_table_size_for(capacity))
                as usize,
        )
    }

    #[inline]
    pub unsafe fn set_first_entry(this: *mut Self, bucket: i32, value: u8)
    where
        Self: NumberOfBuckets_2 + DataTableSizeFor + PaddingOffset,
    {
        Self::set_byte(this, Self::get_buckets_start_offset(this), bucket, value);
    }

    #[inline]
    pub unsafe fn get_first_entry(this: *const Self, bucket: i32) -> i32
    where
        Self: NumberOfBuckets_2 + DataTableSizeFor + PaddingOffset,
    {
        Self::get_byte(this, Self::get_buckets_start_offset(this), bucket) as i32
    }

    /// TODO(gsathya): Calculate all the various possible values for this
    /// at compile time since capacity can only be 4 different values.
    #[inline]
    pub unsafe fn get_chain_table_offset(this: *const Self) -> i32
    where
        Self: NumberOfBuckets_2 + DataTableSizeFor + PaddingOffset,
    {
        let nof_buckets = <Self as NumberOfBuckets_2>::number_of_buckets(this);
        let capacity = nof_buckets.wrapping_mul(SmallOrderedHashTable::LOAD_FACTOR);
        let data_table_size = <Self as DataTableSizeFor>::data_table_size_for(capacity);
        let hash_table_size = nof_buckets;
        Self::data_table_start_offset().wrapping_add(data_table_size).wrapping_add(hash_table_size)
    }

    #[inline]
    pub unsafe fn set_next_entry(this: *mut Self, entry: i32, next_entry: i32)
    where
        Self: NumberOfBuckets_2 + DataTableSizeFor + PaddingOffset,
    {
        Self::set_byte(this, Self::get_chain_table_offset(this), entry, next_entry as u8);
    }

    #[inline]
    pub unsafe fn get_next_entry(this: *const Self, entry: i32) -> i32
    where
        Self: NumberOfBuckets_2 + DataTableSizeFor + PaddingOffset,
    {
        Self::get_byte(this, Self::get_chain_table_offset(this), entry) as i32
    }

    #[inline]
    pub unsafe fn hash_to_bucket(this: *const Self, hash: i32) -> i32
    where
        Self: NumberOfBuckets_2,
    {
        hash & <Self as NumberOfBuckets_2>::number_of_buckets(this).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn hash_to_first_entry(this: *const Self, hash: i32) -> i32
    where
        Self: NumberOfBuckets_2 + DataTableSizeFor + PaddingOffset,
    {
        let bucket = Self::hash_to_bucket(this, hash);
        let entry = Self::get_first_entry(this, bucket);
        entry
    }

    #[inline]
    pub unsafe fn prefix_offset() -> i32 { size_of::<HeapObject>() as i32 }

    #[inline]
    pub unsafe fn number_of_elements_offset<const N: i32>() -> i32 { Self::prefix_offset() + N * TAGGED_SIZE }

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
    pub unsafe fn padding_size() -> usize
    where
        Self: PaddingOffset,
    {
        round_up_i32::<{ -4 }, 4>(<Self as PaddingOffset>::padding_offset())
            .wrapping_sub(<Self as PaddingOffset>::padding_offset()) as usize
    }

    #[inline]
    pub unsafe fn data_table_start_offset() -> i32
    where
        Self: PaddingOffset,
    {
        <Self as PaddingOffset>::padding_offset().wrapping_add(Self::padding_size() as i32)
    }

    #[inline]
    pub unsafe fn data_table_size_for<const N: i32>(capacity: i32) -> i32 {
        capacity.wrapping_mul(N).wrapping_mul(TAGGED_SIZE)
    }

    /// This is used for accessing the non |DataTable| part of the
    /// structure.
    #[inline]
    pub unsafe fn get_byte(this: *const Self, offset: i32, index: i32) -> u8 {
        HeapObject::read_field::<u8>(&raw const (*this).base.base, offset.wrapping_add(index * ONE_BYTE_SIZE) as usize)
    }

    #[inline]
    pub unsafe fn set_byte(this: *mut Self, offset: i32, index: i32, value: u8) {
        HeapObject::write_field::<u8>(
            &raw const (*this).base.base,
            offset.wrapping_add(index * ONE_BYTE_SIZE) as usize,
            value,
        );
    }

    #[inline]
    pub unsafe fn get_data_entry_offset<const N: i32>(this: *const Self, entry: i32, relative_index: i32) -> i32
    where
        Self: PaddingOffset,
    {
        let offset_in_datatable = entry.wrapping_mul(N).wrapping_mul(TAGGED_SIZE);
        let offset_in_entry = relative_index.wrapping_mul(TAGGED_SIZE);
        Self::data_table_start_offset().wrapping_add(offset_in_datatable).wrapping_add(offset_in_entry)
    }

    #[inline]
    pub unsafe fn used_capacity(this: *const Self) -> i32
    where
        Self: NumberOfElements_2 + NumberOfDeletedElements_2,
    {
        let used = <Self as NumberOfElements_2>::number_of_elements(this)
            .wrapping_add(<Self as NumberOfDeletedElements_2>::number_of_deleted_elements(this));
        used
    }

    #[inline(always)]
    pub unsafe fn key_at<const N: i32>(this: *const Self, entry: InternalIndex) -> TaggedObject
    where
        Self: GetDataEntryOffset,
    {
        let entry_offset = <Self as GetDataEntryOffset>::get_data_entry_offset(this, entry.as_int(), N);
        <TaggedField<Object>>::load_2::<TaggedObject>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base),
            entry_offset,
        )
    }

    #[inline(always)]
    pub unsafe fn get_data_entry(this: *mut Self, entry: i32, relative_index: i32) -> TaggedObject
    where
        Self: GetDataEntryOffset,
    {
        let entry_offset = <Self as GetDataEntryOffset>::get_data_entry_offset(this, entry, relative_index);
        <TaggedField<Object>>::load_2::<TaggedObject>(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base),
            entry_offset,
        )
    }

    pub unsafe fn set_data_entry(this: *mut Self, entry: i32, relative_index: i32, value: TaggedObject)
    where
        Self: GetDataEntryOffset,
    {
        let entry_offset = <Self as GetDataEntryOffset>::get_data_entry_offset(this, entry, relative_index);
        <TaggedField<Object>>::relaxed_store_i32(
            TaggedHeapObject::from_heap_object(&raw const (*this).base.base),
            entry_offset,
            value,
        );
        WriteBarrier::for_value_ptr_compressed_maybe_object_slot_object(
            &raw mut (*this).base.base,
            HeapObject::raw_maybe_weak_field(
                <Tagged<SmallOrderedHashTableImpl<Derived>>>::from_ptr(this).arrow() as *const HeapObject,
                entry_offset,
            ),
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn initialize<const N: i32>(this: *mut Self, isolate: *mut Isolate, capacity: i32)
    where
        Self: SetNumberOfBuckets + SetNumberOfElements + SetNumberOfDeletedElements + PaddingOffset + DataTableSizeFor,
    {
        let num_buckets = capacity / SmallOrderedHashTable::LOAD_FACTOR;
        let num_chains = capacity;
        <Self as SetNumberOfBuckets>::set_number_of_buckets(this, num_buckets);
        <Self as SetNumberOfElements>::set_number_of_elements(this, 0);
        <Self as SetNumberOfDeletedElements>::set_number_of_deleted_elements(this, 0);
        rt::memset_inline(
            HeapObject::field_address(&raw const (*this).base.base, <Self as PaddingOffset>::padding_offset() as usize)
                as *mut rt::c_void,
            0i32,
            Self::padding_size(),
        );
        let hashtable_start = Self::get_hash_table_start_address(this, capacity);
        rt::memset(
            hashtable_start as *mut u8 as *mut rt::c_void,
            SmallOrderedHashTable::NOT_FOUND as i32,
            num_buckets.wrapping_add(num_chains) as usize,
        );
        memset_tagged_slot_base::<CompressedObjectSlot>(
            HeapObject::raw_field(&raw const (*this).base.base, Self::data_table_start_offset()).base,
            TaggedMaybeObject::from_tagged_read_only::<TheHole>(ReadOnlyRoots::from_isolate(isolate).the_hole_value()),
            capacity.wrapping_mul(N) as usize,
        );
    }

    /// Returns a true if the OrderedHashTable contains the key
    pub unsafe fn has_key<const N: i32>(this: *mut Self, isolate: *mut Isolate, key: DirectHandle<Object>) -> bool
    where
        Self: NumberOfBuckets_2 + DataTableSizeFor + PaddingOffset + GetDataEntryOffset,
    {
        Self::find_entry_2::<N>(this, isolate, key.deref_object()).is_found()
    }

    /// Returns a true value if the table contains the key and
    /// the key has been deleted. This does not shrink the table.
    pub unsafe fn delete<const N: i32>(isolate: *mut Isolate, table: Tagged<Derived>, key: TaggedObject) -> bool
    where
        Self: FindEntry
            + NumberOfElements_2
            + NumberOfDeletedElements_2
            + GetDataEntryOffset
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
            Self::set_data_entry(table.arrow() as *mut Self, entry.as_int(), j, the_hole);
        }
        <Self as SetNumberOfElements>::set_number_of_elements(table.arrow() as *mut Self, nof.wrapping_sub(1));
        <Self as SetNumberOfDeletedElements>::set_number_of_deleted_elements(
            table.arrow() as *mut Self,
            nod.wrapping_add(1),
        );
        true
    }

    pub unsafe fn rehash<const N: i32, const M: i32>(
        isolate: *mut Isolate,
        table: Handle<Derived>,
        new_capacity: i32,
    ) -> Handle<Derived>
    where
        Self: Allocate<Derived>
            + NumberOfElements_2
            + NumberOfDeletedElements_2
            + GetDataEntryOffset
            + NumberOfBuckets_2
            + DataTableSizeFor
            + PaddingOffset
            + SetNumberOfElements,
    {
        let new_table = <Self as Allocate<Derived>>::allocate(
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
                let key = Self::key_at::<N>(table.arrow().arrow() as *const Self, old_entry);
                if is_the_hole_object(key) {
                    break 'next;
                }
                let hash = Smi::to_int(Object::get_hash(key));
                let bucket = Self::hash_to_bucket(new_table.arrow().arrow() as *const Self, hash);
                let chain = Self::get_first_entry(new_table.arrow().arrow() as *const Self, bucket);
                Self::set_first_entry(new_table.arrow().arrow() as *mut Self, bucket, new_entry as u8);
                Self::set_next_entry(new_table.arrow().arrow() as *mut Self, new_entry, chain);
                for i in 0..M {
                    let value = Self::get_data_entry(table.arrow().arrow() as *mut Self, old_entry.as_int(), i);
                    Self::set_data_entry(new_table.arrow().arrow() as *mut Self, new_entry, i, value);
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
        Derived: Rehash_3,
    {
        let nof = <Self as NumberOfElements_2>::number_of_elements(table.arrow().arrow() as *const Self);
        let capacity = Self::capacity(table.arrow().arrow() as *const Self);
        if nof >= capacity >> 2 {
            return table;
        }
        <Derived as Rehash_3>::rehash(isolate, table, capacity / 2)
    }

    /// Returns an SmallOrderedHashTable (possibly |table|) with enough
    /// space to add at least one new element. Returns empty handle if
    /// we've already reached max_capacity.
    pub unsafe fn grow(isolate: *mut Isolate, table: Handle<Derived>) -> MaybeHandle<Derived>
    where
        Self: NumberOfBuckets_2 + NumberOfDeletedElements_2,
        Derived: Rehash_3,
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
        MaybeHandle::from_handle::<Derived>(<Derived as Rehash_3>::rehash(isolate, table, new_capacity))
    }

    pub unsafe fn find_entry_2<const N: i32>(this: *mut Self, isolate: *mut Isolate, key: TaggedObject) -> InternalIndex
    where
        Self: NumberOfBuckets_2 + DataTableSizeFor + PaddingOffset + GetDataEntryOffset,
    {
        let hash = Object::get_hash(key);
        if is_undefined_object(hash) {
            return InternalIndex::not_found();
        }
        // Walk the chain in the bucket to find the key.
        let mut raw_entry = Self::hash_to_first_entry(this, Smi::to_int(hash));
        while raw_entry != SmallOrderedHashTable::NOT_FOUND as i32 {
            let entry = InternalIndex::new(raw_entry as usize);
            let candidate_key = Self::key_at::<N>(this, entry);
            if Object::same_value_zero(candidate_key, key) {
                return entry;
            }
            raw_entry = Self::get_next_entry(this, raw_entry);
        }
        InternalIndex::not_found()
    }
}

impl SmallOrderedHashTableImpl<SmallOrderedHashMap> {
    /// Returns the number elements that are present in the table.
    #[inline]
    pub unsafe fn number_of_elements(this: *const Self) -> i32 {
        let nof_elements = (*(this as *const SmallOrderedHashMap)).number_of_elements as i32;
        nof_elements
    }

    #[inline]
    pub unsafe fn number_of_deleted_elements(this: *const Self) -> i32 {
        let nof_deleted_elements = (*(this as *const SmallOrderedHashMap)).number_of_deleted_elements as i32;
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
        (*(this as *mut SmallOrderedHashMap)).number_of_elements = num as u8;
    }

    #[inline]
    pub unsafe fn set_number_of_deleted_elements(this: *mut Self, num: i32) {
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
        nof_elements
    }

    #[inline]
    pub unsafe fn number_of_deleted_elements(this: *const Self) -> i32 {
        let nof_deleted_elements = (*(this as *const SmallOrderedHashSet)).number_of_deleted_elements as i32;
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
        (*(this as *mut SmallOrderedHashSet)).number_of_elements = num as u8;
    }

    #[inline]
    pub unsafe fn set_number_of_deleted_elements(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedHashSet)).number_of_deleted_elements = num as u8;
    }

    #[inline]
    pub unsafe fn data_table_size_for_small_ordered_hash_set(capacity: i32) -> i32 {
        (capacity * SmallOrderedHashSet::ENTRY_SIZE).wrapping_mul(TAGGED_SIZE)
    }

    #[inline]
    pub unsafe fn get_data_entry_offset_small_ordered_hash_set(
        this: *const Self,
        entry: i32,
        relative_index: i32,
    ) -> i32 {
        let offset_in_datatable = (entry * SmallOrderedHashSet::ENTRY_SIZE).wrapping_mul(TAGGED_SIZE);
        let offset_in_entry = relative_index.wrapping_mul(TAGGED_SIZE);
        Self::data_table_start_offset().wrapping_add(offset_in_datatable).wrapping_add(offset_in_entry)
    }

    pub unsafe fn allocate(
        isolate: *mut Isolate,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle<SmallOrderedHashSet> {
        Factory::new_small_ordered_hash_set(Isolate::factory(isolate), capacity, allocation)
    }

    pub unsafe fn initialize_small_ordered_hash_set(this: *mut Self, isolate: *mut Isolate, capacity: i32) {
        let num_buckets = capacity / SmallOrderedHashTable::LOAD_FACTOR;
        let num_chains = capacity;
        Self::set_number_of_buckets(this, num_buckets);
        Self::set_number_of_elements(this, 0);
        Self::set_number_of_deleted_elements(this, 0);
        rt::memset_inline(
            HeapObject::field_address(
                &raw const (*this).base.base,
                Self::padding_offset::<{ SmallOrderedHashSet::PREFIX_SIZE }>() as usize,
            ) as *mut rt::c_void,
            0i32,
            Self::padding_size(),
        );
        let hashtable_start = Self::get_hash_table_start_address(this, capacity);
        rt::memset(
            hashtable_start as *mut u8 as *mut rt::c_void,
            SmallOrderedHashTable::NOT_FOUND as i32,
            num_buckets.wrapping_add(num_chains) as usize,
        );
        memset_tagged_slot_base::<CompressedObjectSlot>(
            HeapObject::raw_field(&raw const (*this).base.base, Self::data_table_start_offset()).base,
            TaggedMaybeObject::from_tagged_read_only::<TheHole>(ReadOnlyRoots::from_isolate(isolate).the_hole_value()),
            (capacity * SmallOrderedHashSet::ENTRY_SIZE) as usize,
        );
    }
}

impl SmallOrderedHashTableImpl<SmallOrderedNameDictionary> {
    #[inline]
    pub unsafe fn number_of_elements(this: *const Self) -> i32 {
        let nof_elements = (*(this as *const SmallOrderedNameDictionary)).number_of_elements as i32;
        nof_elements
    }

    #[inline]
    pub unsafe fn number_of_deleted_elements(this: *const Self) -> i32 {
        let nof_deleted_elements = (*(this as *const SmallOrderedNameDictionary)).number_of_deleted_elements as i32;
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
        (*(this as *mut SmallOrderedNameDictionary)).number_of_elements = num as u8;
    }

    #[inline]
    pub unsafe fn set_number_of_deleted_elements(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedNameDictionary)).number_of_deleted_elements = num as u8;
    }

    #[inline]
    pub unsafe fn number_of_elements_offset_small_ordered_name_dictionary() -> i32 {
        Self::prefix_offset().wrapping_add(SmallOrderedNameDictionary::PREFIX_SIZE * TAGGED_SIZE)
    }

    #[inline]
    pub unsafe fn number_of_deleted_elements_offset_small_ordered_name_dictionary() -> i32 {
        Self::number_of_elements_offset_small_ordered_name_dictionary().wrapping_add(ONE_BYTE_SIZE)
    }

    #[inline]
    pub unsafe fn number_of_buckets_offset_small_ordered_name_dictionary() -> i32 {
        Self::number_of_deleted_elements_offset_small_ordered_name_dictionary().wrapping_add(ONE_BYTE_SIZE)
    }

    #[inline]
    pub unsafe fn padding_offset_small_ordered_name_dictionary() -> i32 {
        Self::number_of_buckets_offset_small_ordered_name_dictionary().wrapping_add(ONE_BYTE_SIZE)
    }

    pub unsafe fn allocate(
        isolate: *mut Isolate,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle<SmallOrderedNameDictionary> {
        Factory::new_small_ordered_name_dictionary(Isolate::factory(isolate), capacity, allocation)
    }

    pub unsafe fn find_entry(this: *mut Self, isolate: *mut Isolate, key: TaggedObject) -> InternalIndex {
        let raw_key = cast::<TaggedObject, Tagged<Name>, Name, Object>(key);
        let mut raw_entry = Self::hash_to_first_entry(this, Name::hash(raw_key.arrow()) as i32);
        // Walk the chain in the bucket to find the key.
        while raw_entry != SmallOrderedHashTable::NOT_FOUND as i32 {
            let entry = InternalIndex::new(raw_entry as usize);
            let candidate_key = Self::key_at::<{ SmallOrderedNameDictionary::KEY_INDEX }>(this, entry);
            if candidate_key.base.eq(key.base) {
                return entry;
            }
            raw_entry = Self::get_next_entry(this, raw_entry);
        }
        InternalIndex::not_found()
    }
}

pub trait NumberOfElements_2: Sized {
    unsafe fn number_of_elements(this: *const Self) -> i32;
}

impl NumberOfElements_2 for SmallOrderedHashTableImpl<SmallOrderedHashMap> {
    #[inline(always)]
    unsafe fn number_of_elements(this: *const Self) -> i32 {
        SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_elements(this)
    }
}

impl NumberOfElements_2 for SmallOrderedHashTableImpl<SmallOrderedHashSet> {
    #[inline(always)]
    unsafe fn number_of_elements(this: *const Self) -> i32 {
        SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_elements(this)
    }
}

impl NumberOfElements_2 for SmallOrderedHashTableImpl<SmallOrderedNameDictionary> {
    #[inline(always)]
    unsafe fn number_of_elements(this: *const Self) -> i32 {
        SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(this)
    }
}

pub trait NumberOfDeletedElements_2: Sized {
    unsafe fn number_of_deleted_elements(this: *const Self) -> i32;
}

impl NumberOfDeletedElements_2 for SmallOrderedHashTableImpl<SmallOrderedHashMap> {
    #[inline(always)]
    unsafe fn number_of_deleted_elements(this: *const Self) -> i32 {
        SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_deleted_elements(this)
    }
}

impl NumberOfDeletedElements_2 for SmallOrderedHashTableImpl<SmallOrderedHashSet> {
    #[inline(always)]
    unsafe fn number_of_deleted_elements(this: *const Self) -> i32 {
        SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_deleted_elements(this)
    }
}

impl NumberOfDeletedElements_2 for SmallOrderedHashTableImpl<SmallOrderedNameDictionary> {
    #[inline(always)]
    unsafe fn number_of_deleted_elements(this: *const Self) -> i32 {
        SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_deleted_elements(this)
    }
}

pub trait NumberOfBuckets_2: Sized {
    unsafe fn number_of_buckets(this: *const Self) -> i32;
}

impl NumberOfBuckets_2 for SmallOrderedHashTableImpl<SmallOrderedHashMap> {
    #[inline(always)]
    unsafe fn number_of_buckets(this: *const Self) -> i32 {
        SmallOrderedHashTableImpl::<SmallOrderedHashMap>::number_of_buckets(this)
    }
}

impl NumberOfBuckets_2 for SmallOrderedHashTableImpl<SmallOrderedHashSet> {
    #[inline(always)]
    unsafe fn number_of_buckets(this: *const Self) -> i32 {
        SmallOrderedHashTableImpl::<SmallOrderedHashSet>::number_of_buckets(this)
    }
}

impl NumberOfBuckets_2 for SmallOrderedHashTableImpl<SmallOrderedNameDictionary> {
    #[inline(always)]
    unsafe fn number_of_buckets(this: *const Self) -> i32 {
        SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_buckets(this)
    }
}

pub trait SetNumberOfBuckets: Sized {
    unsafe fn set_number_of_buckets(this: *mut Self, num: i32);
}

impl SetNumberOfBuckets for SmallOrderedHashTableImpl<SmallOrderedHashMap> {
    #[inline(always)]
    unsafe fn set_number_of_buckets(this: *mut Self, num: i32) {
        SmallOrderedHashTableImpl::<SmallOrderedHashMap>::set_number_of_buckets(this, num)
    }
}

impl SetNumberOfBuckets for SmallOrderedHashTableImpl<SmallOrderedNameDictionary> {
    #[inline(always)]
    unsafe fn set_number_of_buckets(this: *mut Self, num: i32) {
        SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::set_number_of_buckets(this, num)
    }
}

pub trait SetNumberOfElements: Sized {
    unsafe fn set_number_of_elements(this: *mut Self, num: i32);
}

impl SetNumberOfElements for SmallOrderedHashTableImpl<SmallOrderedHashMap> {
    #[inline(always)]
    unsafe fn set_number_of_elements(this: *mut Self, num: i32) {
        SmallOrderedHashTableImpl::<SmallOrderedHashMap>::set_number_of_elements(this, num)
    }
}

impl SetNumberOfElements for SmallOrderedHashTableImpl<SmallOrderedHashSet> {
    #[inline(always)]
    unsafe fn set_number_of_elements(this: *mut Self, num: i32) {
        SmallOrderedHashTableImpl::<SmallOrderedHashSet>::set_number_of_elements(this, num)
    }
}

impl SetNumberOfElements for SmallOrderedHashTableImpl<SmallOrderedNameDictionary> {
    #[inline(always)]
    unsafe fn set_number_of_elements(this: *mut Self, num: i32) {
        SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::set_number_of_elements(this, num)
    }
}

pub trait SetNumberOfDeletedElements: Sized {
    unsafe fn set_number_of_deleted_elements(this: *mut Self, num: i32);
}

impl SetNumberOfDeletedElements for SmallOrderedHashTableImpl<SmallOrderedHashMap> {
    #[inline(always)]
    unsafe fn set_number_of_deleted_elements(this: *mut Self, num: i32) {
        SmallOrderedHashTableImpl::<SmallOrderedHashMap>::set_number_of_deleted_elements(this, num)
    }
}

impl SetNumberOfDeletedElements for SmallOrderedHashTableImpl<SmallOrderedHashSet> {
    #[inline(always)]
    unsafe fn set_number_of_deleted_elements(this: *mut Self, num: i32) {
        SmallOrderedHashTableImpl::<SmallOrderedHashSet>::set_number_of_deleted_elements(this, num)
    }
}

impl SetNumberOfDeletedElements for SmallOrderedHashTableImpl<SmallOrderedNameDictionary> {
    #[inline(always)]
    unsafe fn set_number_of_deleted_elements(this: *mut Self, num: i32) {
        SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::set_number_of_deleted_elements(this, num)
    }
}

pub trait PaddingOffset: Sized {
    unsafe fn padding_offset() -> i32;
}

impl PaddingOffset for SmallOrderedHashTableImpl<SmallOrderedHashMap> {
    #[inline(always)]
    unsafe fn padding_offset() -> i32 {
        SmallOrderedHashTableImpl::<SmallOrderedHashMap>::padding_offset::<{ SmallOrderedHashMap::PREFIX_SIZE }>()
    }
}

impl PaddingOffset for SmallOrderedHashTableImpl<SmallOrderedHashSet> {
    #[inline(always)]
    unsafe fn padding_offset() -> i32 {
        SmallOrderedHashTableImpl::<SmallOrderedHashSet>::padding_offset::<{ SmallOrderedHashSet::PREFIX_SIZE }>()
    }
}

impl PaddingOffset for SmallOrderedHashTableImpl<SmallOrderedNameDictionary> {
    #[inline(always)]
    unsafe fn padding_offset() -> i32 {
        SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::padding_offset_small_ordered_name_dictionary()
    }
}

pub trait DataTableSizeFor: Sized {
    unsafe fn data_table_size_for(capacity: i32) -> i32;
}

impl DataTableSizeFor for SmallOrderedHashTableImpl<SmallOrderedHashMap> {
    #[inline(always)]
    unsafe fn data_table_size_for(capacity: i32) -> i32 {
        SmallOrderedHashTableImpl::<SmallOrderedHashMap>::data_table_size_for::<{ SmallOrderedHashMap::ENTRY_SIZE }>(
            capacity,
        )
    }
}

impl DataTableSizeFor for SmallOrderedHashTableImpl<SmallOrderedNameDictionary> {
    #[inline(always)]
    unsafe fn data_table_size_for(capacity: i32) -> i32 {
        SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::data_table_size_for::<
            { SmallOrderedNameDictionary::ENTRY_SIZE },
        >(capacity)
    }
}

impl DataTableSizeFor for SmallOrderedHashTableImpl<SmallOrderedHashSet> {
    #[inline(always)]
    unsafe fn data_table_size_for(capacity: i32) -> i32 {
        SmallOrderedHashTableImpl::<SmallOrderedHashSet>::data_table_size_for_small_ordered_hash_set(capacity)
    }
}

pub trait GetDataEntryOffset: Sized {
    unsafe fn get_data_entry_offset(this: *const Self, entry: i32, relative_index: i32) -> i32;
}

impl GetDataEntryOffset for SmallOrderedHashTableImpl<SmallOrderedHashMap> {
    #[inline(always)]
    unsafe fn get_data_entry_offset(this: *const Self, entry: i32, relative_index: i32) -> i32 {
        SmallOrderedHashTableImpl::<SmallOrderedHashMap>::get_data_entry_offset::<{ SmallOrderedHashMap::ENTRY_SIZE }>(
            this,
            entry,
            relative_index,
        )
    }
}

impl GetDataEntryOffset for SmallOrderedHashTableImpl<SmallOrderedNameDictionary> {
    #[inline(always)]
    unsafe fn get_data_entry_offset(this: *const Self, entry: i32, relative_index: i32) -> i32 {
        SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::get_data_entry_offset::<
            { SmallOrderedNameDictionary::ENTRY_SIZE },
        >(this, entry, relative_index)
    }
}

impl GetDataEntryOffset for SmallOrderedHashTableImpl<SmallOrderedHashSet> {
    #[inline(always)]
    unsafe fn get_data_entry_offset(this: *const Self, entry: i32, relative_index: i32) -> i32 {
        SmallOrderedHashTableImpl::<SmallOrderedHashSet>::get_data_entry_offset_small_ordered_hash_set(
            this,
            entry,
            relative_index,
        )
    }
}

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
    pub _of: std::marker::PhantomData<(SmallTable, LargeTable)>,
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

pub trait GetMap: Sized {
    unsafe fn get_map(roots: *mut RootsTable) -> Handle<Map>;
}

impl OrderedHashSet {
    #[inline]
    pub unsafe fn get_map(roots: *mut RootsTable) -> Handle<Map> {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::ordered_hash_set_map(roots))
    }
}

impl GetMap for OrderedHashSet {
    #[inline(always)]
    unsafe fn get_map(roots: *mut RootsTable) -> Handle<Map> { OrderedHashSet::get_map(roots) }
}

impl OrderedHashMap {
    #[inline]
    pub unsafe fn get_map(roots: *mut RootsTable) -> Handle<Map> {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::ordered_hash_map_map(roots))
    }
}

impl GetMap for OrderedHashMap {
    #[inline(always)]
    unsafe fn get_map(roots: *mut RootsTable) -> Handle<Map> { OrderedHashMap::get_map(roots) }
}

impl OrderedNameDictionary {
    #[inline]
    pub unsafe fn get_map(roots: *mut RootsTable) -> Handle<Map> {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::ordered_name_dictionary_map(roots))
    }
}

impl GetMap for OrderedNameDictionary {
    #[inline(always)]
    unsafe fn get_map(roots: *mut RootsTable) -> Handle<Map> { OrderedNameDictionary::get_map(roots) }
}

impl OrderedHashMap {
    #[inline]
    pub unsafe fn value_at(this: *mut Self, entry: InternalIndex) -> TaggedObject {
        <TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base.base,
            OrderedHashTable::<Self, 2>::entry_to_index::<{ OrderedHashTable::<Self, 2>::ENTRY_SIZE }>(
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
    pub unsafe fn value_at(this: *mut Self, entry: InternalIndex) -> TaggedObject {
        <TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base.base,
            OrderedHashTable::<Self, 3>::entry_to_index::<{ OrderedHashTable::<Self, 3>::ENTRY_SIZE }>(
                this as *mut OrderedHashTable<Self, 3>,
                entry,
            )
            .wrapping_add(Self::VALUE_OFFSET) as u32,
        )
    }

    /// Set the value for entry.
    #[inline]
    pub unsafe fn value_at_put(this: *mut Self, entry: InternalIndex, value: TaggedObject) {
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            &raw mut (*this).base.base.base,
            OrderedHashTable::<Self, 3>::entry_to_index::<{ OrderedHashTable::<Self, 3>::ENTRY_SIZE }>(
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
        // TODO(gsathya): Optimize the cast away.
        PropertyDetails::from_smi(cast::<TaggedObject, TaggedSmi, Smi, Object>(
            <TaggedArrayBase<FixedArray, Object>>::get(
                &raw const (*this).base.base.base,
                OrderedHashTable::<Self, 3>::entry_to_index::<{ OrderedHashTable::<Self, 3>::ENTRY_SIZE }>(
                    this as *mut OrderedHashTable<Self, 3>,
                    entry,
                )
                .wrapping_add(Self::PROPERTY_DETAILS_OFFSET) as u32,
            ),
        ))
    }

    /// Set the details for entry.
    #[inline]
    pub unsafe fn details_at_put(this: *mut Self, entry: InternalIndex, value: PropertyDetails) {
        // TODO(gsathya): Optimize the cast away.
        <TaggedArrayBase<FixedArray, Object>>::set(
            &raw mut (*this).base.base.base,
            OrderedHashTable::<Self, 3>::entry_to_index::<{ OrderedHashTable::<Self, 3>::ENTRY_SIZE }>(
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
        SmallOrderedHashTableImpl::<Self>::get_data_entry(
            this as *mut SmallOrderedHashTableImpl<Self>,
            entry.as_int(),
            Self::VALUE_INDEX,
        )
    }

    /// Set the value for entry.
    #[inline]
    pub unsafe fn value_at_put(this: *mut Self, entry: InternalIndex, value: TaggedObject) {
        SmallOrderedHashTableImpl::<Self>::set_data_entry(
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
        PropertyDetails::from_smi(cast::<TaggedObject, TaggedSmi, Smi, Object>(
            SmallOrderedHashTableImpl::<Self>::get_data_entry(
                this as *mut SmallOrderedHashTableImpl<Self>,
                entry.as_int(),
                Self::PROPERTY_DETAILS_INDEX,
            ),
        ))
    }

    /// Set the details for entry.
    #[inline]
    pub unsafe fn details_at_put(this: *mut Self, entry: InternalIndex, value: PropertyDetails) {
        // TODO(gsathya): Optimize the cast away. And store this in the data table.
        SmallOrderedHashTableImpl::<Self>::set_data_entry(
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

pub trait Is: Sized {
    unsafe fn is(table: DirectHandle<HeapObject>) -> bool;
}

impl SmallOrderedHashSet {
    #[inline]
    pub unsafe fn is(table: DirectHandle<HeapObject>) -> bool { is_small_ordered_hash_set(table.deref_heap_object()) }
}

impl Is for SmallOrderedHashSet {
    #[inline(always)]
    unsafe fn is(table: DirectHandle<HeapObject>) -> bool { SmallOrderedHashSet::is(table) }
}

impl SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn is(table: DirectHandle<HeapObject>) -> bool {
        is_small_ordered_name_dictionary(table.deref_heap_object())
    }
}

impl Is for SmallOrderedNameDictionary {
    #[inline(always)]
    unsafe fn is(table: DirectHandle<HeapObject>) -> bool { SmallOrderedNameDictionary::is(table) }
}

impl SmallOrderedHashMap {
    #[inline]
    pub unsafe fn is(table: DirectHandle<HeapObject>) -> bool { is_small_ordered_hash_map(table.deref_heap_object()) }
}

impl Is for SmallOrderedHashMap {
    #[inline(always)]
    unsafe fn is(table: DirectHandle<HeapObject>) -> bool { SmallOrderedHashMap::is(table) }
}

impl<Derived: Copy, TableType: Copy> OrderedHashTableIterator<Derived, TableType> {
    /// Returns the current key of the iterator. This should only be called when
    /// |HasMore| returns true.
    #[inline]
    pub unsafe fn current_key<const N: i32, const M: i32>(this: *mut Self) -> TaggedObject
    where
        OrderedHashTable<TableType, N>: HashTableStartIndex + NumberOfBuckets,
    {
        let table = cast::<TaggedObject, Tagged<TableType>, TableType, Object>(JSCollectionIterator::table(
            this as *const JSCollectionIterator,
        ));
        let index = Smi::to_int(JSCollectionIterator::index(this as *const JSCollectionIterator));
        let entry = InternalIndex::new(index as usize);
        let key =
            OrderedHashTable::<TableType, N>::key_at::<M>(table.arrow() as *mut OrderedHashTable<TableType, N>, entry);
        key
    }

    /// Transitions the iterator to the non obsolete backing store. This is a NOP
    /// if the [table] is not obsolete.
    pub unsafe fn transition<const N: i32, const M: i32>(this: *mut Self)
    where
        OrderedHashTable<TableType, N>: NumberOfDeletedElements + HashTableStartIndex,
    {
        let mut table = cast::<TaggedObject, Tagged<TableType>, TableType, Object>(JSCollectionIterator::table(
            this as *const JSCollectionIterator,
        ));
        if !OrderedHashTable::<TableType, N>::is_obsolete::<M>(table.arrow() as *mut OrderedHashTable<TableType, N>) {
            return;
        }
        let mut index = Smi::to_int(JSCollectionIterator::index(this as *const JSCollectionIterator));
        while OrderedHashTable::<TableType, N>::is_obsolete::<M>(table.arrow() as *mut OrderedHashTable<TableType, N>) {
            let next_table =
                OrderedHashTable::<TableType, N>::next_table::<M>(table.arrow() as *mut OrderedHashTable<TableType, N>);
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
        let table = cast::<TaggedObject, Tagged<TableType>, TableType, Object>(JSCollectionIterator::table(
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
    pub unsafe fn set_hash(this: *mut Self, hash: i32) { (*this).hash = hash; }

    #[inline]
    pub unsafe fn hash(this: *mut Self) -> i32 { (*this).hash }
}

impl OrderedNameDictionary {
    #[inline]
    pub unsafe fn set_hash(this: *mut Self, hash: i32) {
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
        hash
    }
}

pub trait HasKey<Derived>: Sized {
    unsafe fn has_key(isolate: *mut Isolate, table: Tagged<Derived>, key: TaggedObject) -> bool;
}

impl HasKey<OrderedHashMap> for OrderedHashTable<OrderedHashMap, 2> {
    #[inline(always)]
    unsafe fn has_key(isolate: *mut Isolate, table: Tagged<OrderedHashMap>, key: TaggedObject) -> bool {
        OrderedHashTable::<OrderedHashMap, 2>::has_key(isolate, table, key)
    }
}

impl HasKey<OrderedHashSet> for OrderedHashTable<OrderedHashSet, 1> {
    #[inline(always)]
    unsafe fn has_key(isolate: *mut Isolate, table: Tagged<OrderedHashSet>, key: TaggedObject) -> bool {
        OrderedHashTable::<OrderedHashSet, 1>::has_key(isolate, table, key)
    }
}

impl OrderedHashSet {
    pub unsafe fn add_direct_handle(
        isolate: *mut Isolate,
        mut table: DirectHandle<Self>,
        key: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        let raw_key = key.deref_object();
        let raw_table = table.deref();
        let hash = Object::get_or_create_hash(raw_key, isolate).value();
        if OrderedHashTable::<Self, 1>::number_of_elements(raw_table.arrow() as *const OrderedHashTable<Self, 1>) > 0 {
            // Walk the chain of the bucket and try finding the key.
            let mut raw_entry = OrderedHashTable::<Self, 1>::hash_to_entry_raw(
                raw_table.arrow() as *mut OrderedHashTable<Self, 1>,
                hash,
            );
            while raw_entry != NOT_FOUND {
                let candidate_key = OrderedHashTable::<Self, 1>::key_at::<{ OrderedHashTable::<Self, 1>::ENTRY_SIZE }>(
                    raw_table.arrow() as *mut OrderedHashTable<Self, 1>,
                    InternalIndex::new(raw_entry as usize),
                );
                // Do not add if we have the key already
                if Object::same_value_zero(candidate_key, raw_key) {
                    return MaybeDirectHandle::from_direct_handle(table);
                }
                raw_entry = OrderedHashTable::<Self, 1>::next_chain_entry_raw::<
                    { OrderedHashTable::<Self, 1>::ENTRY_SIZE },
                    { OrderedHashTable::<Self, 1>::CHAIN_OFFSET },
                >(raw_table.arrow() as *mut OrderedHashTable<Self, 1>, raw_entry);
            }
        }
        let table_candidate = OrderedHashTable::<Self, 1>::ensure_capacity_for_adding_direct_handle(isolate, table);
        if !table_candidate.to_handle(&raw mut table) {
            check!(Isolate::has_exception(isolate), c"isolate->has_exception()");
            return table_candidate;
        }
        let raw_table = table.deref();
        // Read the existing bucket values.
        let bucket =
            OrderedHashTable::<Self, 1>::hash_to_bucket(raw_table.arrow() as *mut OrderedHashTable<Self, 1>, hash);
        let previous_entry =
            OrderedHashTable::<Self, 1>::hash_to_entry_raw(raw_table.arrow() as *mut OrderedHashTable<Self, 1>, hash);
        let nof =
            OrderedHashTable::<Self, 1>::number_of_elements(raw_table.arrow() as *const OrderedHashTable<Self, 1>);
        // Insert a new entry at the end,
        let new_entry = nof.wrapping_add(OrderedHashTable::<Self, 1>::number_of_deleted_elements(
            raw_table.arrow() as *const OrderedHashTable<Self, 1>
        ));
        let new_index = OrderedHashTable::<Self, 1>::entry_to_index_raw::<{ OrderedHashTable::<Self, 1>::ENTRY_SIZE }>(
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
        OrderedHashTable::<Self, 1>::set_number_of_elements::<{ Self::PREFIX_SIZE }>(
            raw_table.arrow() as *mut OrderedHashTable<Self, 1>,
            nof.wrapping_add(1),
        );
        MaybeDirectHandle::from_direct_handle(table)
    }

    pub unsafe fn add_handle(
        isolate: *mut Isolate,
        mut table: Handle<Self>,
        key: DirectHandle<Object>,
    ) -> MaybeHandle<Self> {
        let raw_key = key.deref_object();
        let raw_table = table.deref();
        let hash = Object::get_or_create_hash(raw_key, isolate).value();
        if OrderedHashTable::<Self, 1>::number_of_elements(raw_table.arrow() as *const OrderedHashTable<Self, 1>) > 0 {
            // Walk the chain of the bucket and try finding the key.
            let mut raw_entry = OrderedHashTable::<Self, 1>::hash_to_entry_raw(
                raw_table.arrow() as *mut OrderedHashTable<Self, 1>,
                hash,
            );
            while raw_entry != NOT_FOUND {
                let candidate_key = OrderedHashTable::<Self, 1>::key_at::<{ OrderedHashTable::<Self, 1>::ENTRY_SIZE }>(
                    raw_table.arrow() as *mut OrderedHashTable<Self, 1>,
                    InternalIndex::new(raw_entry as usize),
                );
                // Do not add if we have the key already
                if Object::same_value_zero(candidate_key, raw_key) {
                    return MaybeHandle::from_handle::<Self>(table);
                }
                raw_entry = OrderedHashTable::<Self, 1>::next_chain_entry_raw::<
                    { OrderedHashTable::<Self, 1>::ENTRY_SIZE },
                    { OrderedHashTable::<Self, 1>::CHAIN_OFFSET },
                >(raw_table.arrow() as *mut OrderedHashTable<Self, 1>, raw_entry);
            }
        }
        let table_candidate = OrderedHashTable::<Self, 1>::ensure_capacity_for_adding(isolate, table);
        if !table_candidate.to_handle(&raw mut table) {
            check!(Isolate::has_exception(isolate), c"isolate->has_exception()");
            return table_candidate;
        }
        let raw_table = table.deref();
        // Read the existing bucket values.
        let bucket =
            OrderedHashTable::<Self, 1>::hash_to_bucket(raw_table.arrow() as *mut OrderedHashTable<Self, 1>, hash);
        let previous_entry =
            OrderedHashTable::<Self, 1>::hash_to_entry_raw(raw_table.arrow() as *mut OrderedHashTable<Self, 1>, hash);
        let nof =
            OrderedHashTable::<Self, 1>::number_of_elements(raw_table.arrow() as *const OrderedHashTable<Self, 1>);
        // Insert a new entry at the end,
        let new_entry = nof.wrapping_add(OrderedHashTable::<Self, 1>::number_of_deleted_elements(
            raw_table.arrow() as *const OrderedHashTable<Self, 1>
        ));
        let new_index = OrderedHashTable::<Self, 1>::entry_to_index_raw::<{ OrderedHashTable::<Self, 1>::ENTRY_SIZE }>(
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
        OrderedHashTable::<Self, 1>::set_number_of_elements::<{ Self::PREFIX_SIZE }>(
            raw_table.arrow() as *mut OrderedHashTable<Self, 1>,
            nof.wrapping_add(1),
        );
        MaybeHandle::from_handle::<Self>(table)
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
        let result = cast::<Handle<Self>, Handle<FixedArray>, FixedArray, Self>(table);
        // From this point on table is no longer a valid OrderedHashSet.
        HeapObject::set_map(
            result.arrow().arrow() as *mut HeapObject,
            isolate,
            <Tagged<Map>>::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).fixed_array_map()),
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
}

pub trait GetEmpty: Sized {
    unsafe fn get_empty(ro_roots: ReadOnlyRoots) -> TaggedHeapObject;
}

impl OrderedHashSet {
    pub unsafe fn get_empty(ro_roots: ReadOnlyRoots) -> TaggedHeapObject { ro_roots.empty_ordered_hash_set().base.base }
}

impl GetEmpty for OrderedHashSet {
    #[inline(always)]
    unsafe fn get_empty(ro_roots: ReadOnlyRoots) -> TaggedHeapObject { OrderedHashSet::get_empty(ro_roots) }
}

impl OrderedHashMap {
    pub unsafe fn get_empty(ro_roots: ReadOnlyRoots) -> TaggedHeapObject { ro_roots.empty_ordered_hash_map().base.base }
}

impl GetEmpty for OrderedHashMap {
    #[inline(always)]
    unsafe fn get_empty(ro_roots: ReadOnlyRoots) -> TaggedHeapObject { OrderedHashMap::get_empty(ro_roots) }
}

pub trait Rehash_4<T, U>: Sized {
    unsafe fn rehash(isolate: *mut Isolate, table: T) -> U;
}

impl<Derived: Copy, const ENTRYSIZE: i32> Rehash_4<DirectHandle<Derived>, MaybeDirectHandle<Derived>>
    for OrderedHashTable<Derived, ENTRYSIZE>
where
    Self: Rehash<DirectHandle<Derived>, MaybeDirectHandle<Derived>> + NumberOfBuckets,
{
    #[inline(always)]
    unsafe fn rehash(isolate: *mut Isolate, table: DirectHandle<Derived>) -> MaybeDirectHandle<Derived> {
        OrderedHashTable::<Derived, ENTRYSIZE>::rehash(isolate, table)
    }
}

impl<Derived: Copy, const ENTRYSIZE: i32> Rehash_4<Handle<Derived>, MaybeHandle<Derived>>
    for OrderedHashTable<Derived, ENTRYSIZE>
where
    Self: Rehash<Handle<Derived>, MaybeHandle<Derived>> + NumberOfBuckets,
{
    #[inline(always)]
    unsafe fn rehash(isolate: *mut Isolate, table: Handle<Derived>) -> MaybeHandle<Derived> {
        OrderedHashTable::<Derived, ENTRYSIZE>::rehash_handle(isolate, table)
    }
}

pub trait Rehash<T, U>: Sized {
    unsafe fn rehash(isolate: *mut Isolate, table: T, new_capacity: i32) -> U;
}

impl Rehash<DirectHandle<OrderedHashMap>, MaybeDirectHandle<OrderedHashMap>> for OrderedHashTable<OrderedHashMap, 2> {
    #[inline(always)]
    unsafe fn rehash(
        isolate: *mut Isolate,
        table: DirectHandle<OrderedHashMap>,
        new_capacity: i32,
    ) -> MaybeDirectHandle<OrderedHashMap> {
        OrderedHashTable::<OrderedHashMap, 2>::rehash_with_new_capacity_ordered_hash_map_direct_handle(
            isolate,
            table,
            new_capacity,
        )
    }
}

impl Rehash<Handle<OrderedHashMap>, MaybeHandle<OrderedHashMap>> for OrderedHashTable<OrderedHashMap, 2> {
    #[inline(always)]
    unsafe fn rehash(
        isolate: *mut Isolate,
        table: Handle<OrderedHashMap>,
        new_capacity: i32,
    ) -> MaybeHandle<OrderedHashMap> {
        OrderedHashTable::<OrderedHashMap, 2>::rehash_with_new_capacity_ordered_hash_map_handle(
            isolate,
            table,
            new_capacity,
        )
    }
}

impl Rehash<DirectHandle<OrderedHashSet>, MaybeDirectHandle<OrderedHashSet>> for OrderedHashTable<OrderedHashSet, 1> {
    #[inline(always)]
    unsafe fn rehash(
        isolate: *mut Isolate,
        table: DirectHandle<OrderedHashSet>,
        new_capacity: i32,
    ) -> MaybeDirectHandle<OrderedHashSet> {
        OrderedHashTable::<OrderedHashSet, 1>::rehash_with_new_capacity_ordered_hash_set_direct_handle(
            isolate,
            table,
            new_capacity,
        )
    }
}

impl Rehash<Handle<OrderedHashSet>, MaybeHandle<OrderedHashSet>> for OrderedHashTable<OrderedHashSet, 1> {
    #[inline(always)]
    unsafe fn rehash(
        isolate: *mut Isolate,
        table: Handle<OrderedHashSet>,
        new_capacity: i32,
    ) -> MaybeHandle<OrderedHashSet> {
        OrderedHashTable::<OrderedHashSet, 1>::rehash_with_new_capacity_ordered_hash_set_handle(
            isolate,
            table,
            new_capacity,
        )
    }
}

impl OrderedHashSet {
    pub unsafe fn rehash<T: Copy, U: Copy>(isolate: *mut Isolate, table: T) -> U
    where
        OrderedHashTable<Self, 1>: Rehash_4<T, U>,
    {
        <OrderedHashTable<Self, 1> as Rehash_4<T, U>>::rehash(isolate, table)
    }

    pub unsafe fn rehash_with_new_capacity<T: Copy, U: Copy>(isolate: *mut Isolate, table: T, new_capacity: i32) -> U
    where
        OrderedHashTable<Self, 1>: Rehash<T, U>,
    {
        <OrderedHashTable<Self, 1> as Rehash<T, U>>::rehash(isolate, table, new_capacity)
    }
}

pub trait Rehash_2<T, U>: Sized {
    unsafe fn rehash(isolate: *mut Isolate, table: T, new_capacity: i32) -> U;
}

impl<T: Copy, U: Copy> Rehash_2<T, U> for OrderedHashSet
where
    OrderedHashTable<Self, 1>: Rehash<T, U>,
{
    #[inline(always)]
    unsafe fn rehash(isolate: *mut Isolate, table: T, new_capacity: i32) -> U {
        OrderedHashSet::rehash_with_new_capacity::<T, U>(isolate, table, new_capacity)
    }
}

impl OrderedHashMap {
    pub unsafe fn rehash<T: Copy, U: Copy>(isolate: *mut Isolate, table: T) -> U
    where
        OrderedHashTable<Self, 2>: Rehash_4<T, U>,
    {
        <OrderedHashTable<Self, 2> as Rehash_4<T, U>>::rehash(isolate, table)
    }

    pub unsafe fn rehash_with_new_capacity<T: Copy, U: Copy>(isolate: *mut Isolate, table: T, new_capacity: i32) -> U
    where
        OrderedHashTable<Self, 2>: Rehash<T, U>,
    {
        <OrderedHashTable<Self, 2> as Rehash<T, U>>::rehash(isolate, table, new_capacity)
    }
}

impl<T: Copy, U: Copy> Rehash_2<T, U> for OrderedHashMap
where
    OrderedHashTable<Self, 2>: Rehash<T, U>,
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
            OrderedHashTable::<Self, 3>::rehash_with_new_capacity_ordered_name_dictionary_direct_handle(
                isolate,
                table,
                new_capacity,
            );
        let mut new_table = DirectHandle::<Self>::new();
        if new_table_candidate.to_handle(&raw mut new_table) {
            Self::set_hash(new_table.arrow().arrow().arrow(), Self::hash(table.arrow().arrow().arrow()));
        }
        new_table_candidate
    }

    pub unsafe fn rehash_handle(isolate: *mut Isolate, table: Handle<Self>, new_capacity: i32) -> MaybeHandle<Self> {
        let new_table_candidate = OrderedHashTable::<Self, 3>::rehash_with_new_capacity_ordered_name_dictionary_handle(
            isolate,
            table,
            new_capacity,
        );
        let mut new_table = DirectHandle::<Self>::new();
        if new_table_candidate.to_handle_direct_handle(&raw mut new_table) {
            Self::set_hash(new_table.arrow().arrow().arrow(), Self::hash(table.arrow().arrow()));
        }
        new_table_candidate
    }
}

impl Rehash_2<DirectHandle<OrderedNameDictionary>, MaybeDirectHandle<OrderedNameDictionary>> for OrderedNameDictionary {
    #[inline(always)]
    unsafe fn rehash(
        isolate: *mut Isolate,
        table: DirectHandle<OrderedNameDictionary>,
        new_capacity: i32,
    ) -> MaybeDirectHandle<OrderedNameDictionary> {
        OrderedNameDictionary::rehash_direct_handle(isolate, table, new_capacity)
    }
}

impl Rehash_2<Handle<OrderedNameDictionary>, MaybeHandle<OrderedNameDictionary>> for OrderedNameDictionary {
    #[inline(always)]
    unsafe fn rehash(
        isolate: *mut Isolate,
        table: Handle<OrderedNameDictionary>,
        new_capacity: i32,
    ) -> MaybeHandle<OrderedNameDictionary> {
        OrderedNameDictionary::rehash_handle(isolate, table, new_capacity)
    }
}

pub trait Delete<Derived>: Sized {
    unsafe fn delete(isolate: *mut Isolate, table: Tagged<Derived>, key: TaggedObject) -> bool;
}

impl Delete<OrderedHashMap> for OrderedHashTable<OrderedHashMap, 2> {
    #[inline(always)]
    unsafe fn delete(isolate: *mut Isolate, table: Tagged<OrderedHashMap>, key: TaggedObject) -> bool {
        OrderedHashTable::<OrderedHashMap, 2>::delete(isolate, table, key)
    }
}

impl Delete<OrderedHashSet> for OrderedHashTable<OrderedHashSet, 1> {
    #[inline(always)]
    unsafe fn delete(isolate: *mut Isolate, table: Tagged<OrderedHashSet>, key: TaggedObject) -> bool {
        OrderedHashTable::<OrderedHashSet, 1>::delete(isolate, table, key)
    }
}

impl Delete<OrderedNameDictionary> for OrderedHashTable<OrderedNameDictionary, 3> {
    #[inline(always)]
    unsafe fn delete(isolate: *mut Isolate, table: Tagged<OrderedNameDictionary>, key: TaggedObject) -> bool {
        OrderedHashTable::<OrderedNameDictionary, 3>::delete(isolate, table, key)
    }
}

impl OrderedHashMap {
    /// This takes and returns raw Address values containing tagged Object
    /// pointers because it is called via ExternalReference.
    pub unsafe fn get_hash(isolate: *mut Isolate, raw_key: usize) -> usize {
        let key = TaggedObject::with_o(raw_key);
        let hash = Object::get_hash(key);
        // If the object does not have an identity hash, it was never used as a key
        if is_undefined_object(hash) {
            return Smi::from_int(-1).base.ptr();
        }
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
            let mut raw_entry = OrderedHashTable::<Self, 2>::hash_to_entry_raw(
                raw_table.arrow() as *mut OrderedHashTable<Self, 2>,
                hash,
            );
            while raw_entry != NOT_FOUND {
                let candidate_key = OrderedHashTable::<Self, 2>::key_at::<{ OrderedHashTable::<Self, 2>::ENTRY_SIZE }>(
                    raw_table.arrow() as *mut OrderedHashTable<Self, 2>,
                    InternalIndex::new(raw_entry as usize),
                );
                // Do not add if we have the key already
                if Object::same_value_zero(candidate_key, raw_key) {
                    return MaybeHandle::from_handle::<Self>(table);
                }
                raw_entry = OrderedHashTable::<Self, 2>::next_chain_entry_raw::<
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
        let bucket =
            OrderedHashTable::<Self, 2>::hash_to_bucket(raw_table.arrow() as *mut OrderedHashTable<Self, 2>, hash);
        let previous_entry =
            OrderedHashTable::<Self, 2>::hash_to_entry_raw(raw_table.arrow() as *mut OrderedHashTable<Self, 2>, hash);
        let nof =
            OrderedHashTable::<Self, 2>::number_of_elements(raw_table.arrow() as *const OrderedHashTable<Self, 2>);
        // Insert a new entry at the end,
        let new_entry = nof.wrapping_add(OrderedHashTable::<Self, 2>::number_of_deleted_elements(
            raw_table.arrow() as *const OrderedHashTable<Self, 2>
        ));
        let new_index = OrderedHashTable::<Self, 2>::entry_to_index_raw::<{ OrderedHashTable::<Self, 2>::ENTRY_SIZE }>(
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
        OrderedHashTable::<Self, 2>::set_number_of_elements::<{ Self::PREFIX_SIZE }>(
            raw_table.arrow() as *mut OrderedHashTable<Self, 2>,
            nof.wrapping_add(1),
        );
        MaybeHandle::from_handle::<Self>(table)
    }

    pub unsafe fn set_entry(this: *mut Self, entry: InternalIndex, key: TaggedObject, value: TaggedObject) {
        let index = OrderedHashTable::<Self, 2>::entry_to_index::<{ OrderedHashTable::<Self, 2>::ENTRY_SIZE }>(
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
        let raw_key = cast::<TaggedObject, Tagged<Name>, Name, Object>(key);
        if OrderedHashTable::<Self, 3>::number_of_elements(this as *const OrderedHashTable<Self, 3>) == 0 {
            // This is not just an optimization but also ensures that we do the right
            // thing if Capacity() == 0
            return InternalIndex::not_found();
        }
        let mut raw_entry = OrderedHashTable::<Self, 3>::hash_to_entry_raw(
            this as *mut OrderedHashTable<Self, 3>,
            Name::hash(raw_key.arrow()) as i32,
        );
        while raw_entry != NOT_FOUND {
            let entry = InternalIndex::new(raw_entry as usize);
            let candidate_key = OrderedHashTable::<Self, 3>::key_at::<{ OrderedHashTable::<Self, 3>::ENTRY_SIZE }>(
                this as *mut OrderedHashTable<Self, 3>,
                entry,
            );
            if candidate_key.base.eq(raw_key.base.base) {
                return entry;
            }
            // TODO(gsathya): This is loading the bucket count from the hash
            // table for every iteration. This should be peeled out of the
            // loop.
            raw_entry = OrderedHashTable::<Self, 3>::next_chain_entry_raw::<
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
        let table_candidate = OrderedHashTable::<Self, 3>::ensure_capacity_for_adding(isolate, table);
        if !table_candidate.to_handle(&raw mut table) {
            return table_candidate;
        }
        let raw_table = table.deref();
        // Read the existing bucket values.
        let hash = Name::hash(key.arrow().arrow().arrow()) as i32;
        let bucket =
            OrderedHashTable::<Self, 3>::hash_to_bucket(raw_table.arrow() as *mut OrderedHashTable<Self, 3>, hash);
        let previous_entry =
            OrderedHashTable::<Self, 3>::hash_to_entry_raw(raw_table.arrow() as *mut OrderedHashTable<Self, 3>, hash);
        let nof =
            OrderedHashTable::<Self, 3>::number_of_elements(raw_table.arrow() as *const OrderedHashTable<Self, 3>);
        // Insert a new entry at the end,
        let new_entry = nof.wrapping_add(OrderedHashTable::<Self, 3>::number_of_deleted_elements(
            raw_table.arrow() as *const OrderedHashTable<Self, 3>
        ));
        let new_index = OrderedHashTable::<Self, 3>::entry_to_index_raw::<{ OrderedHashTable::<Self, 3>::ENTRY_SIZE }>(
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
        OrderedHashTable::<Self, 3>::set_number_of_elements::<{ Self::PREFIX_SIZE }>(
            raw_table.arrow() as *mut OrderedHashTable<Self, 3>,
            nof.wrapping_add(1),
        );
        MaybeHandle::from_handle::<Self>(table)
    }

    pub unsafe fn set_entry(
        this: *mut Self,
        entry: InternalIndex,
        key: TaggedObject,
        value: TaggedObject,
        details: PropertyDetails,
    ) {
        let index = OrderedHashTable::<Self, 3>::entry_to_index::<{ OrderedHashTable::<Self, 3>::ENTRY_SIZE }>(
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
        let hash_table_hole =
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).hash_table_hole_value().base.base.base);
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
        Self::set_entry(table.arrow().arrow(), entry, hash_table_hole, hash_table_hole, details);
        let nof =
            OrderedHashTable::<Self, 3>::number_of_elements(table.arrow().arrow() as *const OrderedHashTable<Self, 3>);
        OrderedHashTable::<Self, 3>::set_number_of_elements::<{ Self::PREFIX_SIZE }>(
            table.arrow().arrow() as *mut OrderedHashTable<Self, 3>,
            nof.wrapping_sub(1),
        );
        let nod = OrderedHashTable::<Self, 3>::number_of_deleted_elements(
            table.arrow().arrow() as *const OrderedHashTable<Self, 3>
        );
        OrderedHashTable::<Self, 3>::set_number_of_deleted_elements::<{ Self::PREFIX_SIZE }>(
            table.arrow().arrow() as *mut OrderedHashTable<Self, 3>,
            nod.wrapping_add(1),
        );
        OrderedHashTable::<Self, 3>::shrink(isolate, table)
    }
}

pub trait Allocate_2: Sized {
    unsafe fn allocate(isolate: *mut Isolate, capacity: i32, allocation: AllocationType) -> MaybeHandle<Self>;
}

impl OrderedHashSet {
    pub unsafe fn allocate(isolate: *mut Isolate, capacity: i32, allocation: AllocationType) -> MaybeHandle<Self> {
        OrderedHashTable::<Self, 1>::allocate::<{ OrderedHashTable::<Self, 1>::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(
            isolate, capacity, allocation,
        )
    }
}

impl Allocate_2 for OrderedHashSet {
    #[inline(always)]
    unsafe fn allocate(
        isolate: *mut Isolate,
        capacity: i32,
        allocation: AllocationType,
    ) -> MaybeHandle<OrderedHashSet> {
        OrderedHashSet::allocate(isolate, capacity, allocation)
    }
}

impl OrderedHashMap {
    pub unsafe fn allocate(isolate: *mut Isolate, capacity: i32, allocation: AllocationType) -> MaybeHandle<Self> {
        OrderedHashTable::<Self, 2>::allocate::<{ OrderedHashTable::<Self, 2>::ENTRY_SIZE }, { Self::PREFIX_SIZE }>(
            isolate, capacity, allocation,
        )
    }
}

impl Allocate_2 for OrderedHashMap {
    #[inline(always)]
    unsafe fn allocate(
        isolate: *mut Isolate,
        capacity: i32,
        allocation: AllocationType,
    ) -> MaybeHandle<OrderedHashMap> {
        OrderedHashMap::allocate(isolate, capacity, allocation)
    }
}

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

pub trait Allocate<Derived>: Sized {
    unsafe fn allocate(isolate: *mut Isolate, capacity: i32, allocation: AllocationType) -> Handle<Derived>;
}

impl Allocate<SmallOrderedHashSet> for SmallOrderedHashTableImpl<SmallOrderedHashSet> {
    #[inline(always)]
    unsafe fn allocate(
        isolate: *mut Isolate,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle<SmallOrderedHashSet> {
        SmallOrderedHashTableImpl::<SmallOrderedHashSet>::allocate(isolate, capacity, allocation)
    }
}

impl Allocate<SmallOrderedHashMap> for SmallOrderedHashTableImpl<SmallOrderedHashMap> {
    #[inline(always)]
    unsafe fn allocate(
        isolate: *mut Isolate,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle<SmallOrderedHashMap> {
        SmallOrderedHashTableImpl::<SmallOrderedHashMap>::allocate(isolate, capacity, allocation)
    }
}

impl Allocate<SmallOrderedNameDictionary> for SmallOrderedHashTableImpl<SmallOrderedNameDictionary> {
    #[inline(always)]
    unsafe fn allocate(
        isolate: *mut Isolate,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle<SmallOrderedNameDictionary> {
        SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::allocate(isolate, capacity, allocation)
    }
}

pub trait Initialize: Sized {
    unsafe fn initialize(this: *mut Self, isolate: *mut Isolate, capacity: i32);
}

impl Initialize for SmallOrderedHashTableImpl<SmallOrderedHashMap> {
    #[inline(always)]
    unsafe fn initialize(this: *mut Self, isolate: *mut Isolate, capacity: i32) {
        SmallOrderedHashTableImpl::<SmallOrderedHashMap>::initialize::<{ SmallOrderedHashMap::ENTRY_SIZE }>(
            this, isolate, capacity,
        )
    }
}

impl Initialize for SmallOrderedHashTableImpl<SmallOrderedNameDictionary> {
    #[inline(always)]
    unsafe fn initialize(this: *mut Self, isolate: *mut Isolate, capacity: i32) {
        SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::initialize::<{ SmallOrderedNameDictionary::ENTRY_SIZE }>(
            this, isolate, capacity,
        )
    }
}

impl Initialize for SmallOrderedHashTableImpl<SmallOrderedHashSet> {
    #[inline(always)]
    unsafe fn initialize(this: *mut Self, isolate: *mut Isolate, capacity: i32) {
        SmallOrderedHashTableImpl::<SmallOrderedHashSet>::initialize_small_ordered_hash_set(this, isolate, capacity)
    }
}

impl SmallOrderedHashSet {
    pub unsafe fn add(isolate: *mut Isolate, mut table: Handle<Self>, key: DirectHandle<Object>) -> MaybeHandle<Self> {
        if Self::has_key(table.arrow().arrow(), isolate, key) {
            return MaybeHandle::from_handle::<Self>(table);
        }
        if SmallOrderedHashTableImpl::<Self>::used_capacity(
            table.arrow().arrow() as *const SmallOrderedHashTableImpl<Self>
        ) >= SmallOrderedHashTableImpl::<Self>::capacity(
            table.arrow().arrow() as *const SmallOrderedHashTableImpl<Self>
        ) {
            let new_table = SmallOrderedHashTableImpl::<Self>::grow(isolate, table);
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
        let bucket = SmallOrderedHashTableImpl::<Self>::hash_to_bucket(
            raw_table.arrow() as *const SmallOrderedHashTableImpl<Self>,
            hash,
        );
        let previous_entry = SmallOrderedHashTableImpl::<Self>::hash_to_first_entry(
            raw_table.arrow() as *const SmallOrderedHashTableImpl<Self>,
            hash,
        );
        // Insert a new entry at the end,
        let new_entry = nof.wrapping_add(SmallOrderedHashTableImpl::<Self>::number_of_deleted_elements(
            raw_table.arrow() as *const SmallOrderedHashTableImpl<Self>,
        ));
        SmallOrderedHashTableImpl::<Self>::set_data_entry(
            raw_table.arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            Self::KEY_INDEX,
            key.deref_object(),
        );
        SmallOrderedHashTableImpl::<Self>::set_first_entry(
            raw_table.arrow() as *mut SmallOrderedHashTableImpl<Self>,
            bucket,
            new_entry as u8,
        );
        SmallOrderedHashTableImpl::<Self>::set_next_entry(
            raw_table.arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            previous_entry,
        );
        // and update book keeping.
        SmallOrderedHashTableImpl::<Self>::set_number_of_elements(
            raw_table.arrow() as *mut SmallOrderedHashTableImpl<Self>,
            nof.wrapping_add(1),
        );
        MaybeHandle::from_handle::<Self>(table)
    }
}

pub trait Delete_2<T, const N: i32>: Sized {
    unsafe fn delete(isolate: *mut Isolate, table: Tagged<T>, key: TaggedObject) -> bool;
}

impl SmallOrderedHashSet {
    pub unsafe fn delete(isolate: *mut Isolate, table: Tagged<Self>, key: TaggedObject) -> bool {
        SmallOrderedHashTableImpl::<Self>::delete::<{ Self::ENTRY_SIZE }>(isolate, table, key)
    }
}

impl Delete_2<SmallOrderedHashSet, 0> for SmallOrderedHashSet {
    #[inline(always)]
    unsafe fn delete(isolate: *mut Isolate, table: Tagged<SmallOrderedHashSet>, key: TaggedObject) -> bool {
        SmallOrderedHashSet::delete(isolate, table, key)
    }
}

pub trait HasKey_2: Sized {
    unsafe fn has_key(this: *mut Self, isolate: *mut Isolate, key: DirectHandle<Object>) -> bool;
}

impl SmallOrderedHashSet {
    pub unsafe fn has_key(this: *mut Self, isolate: *mut Isolate, key: DirectHandle<Object>) -> bool {
        SmallOrderedHashTableImpl::<Self>::has_key::<{ Self::KEY_INDEX }>(
            this as *mut SmallOrderedHashTableImpl<Self>,
            isolate,
            key,
        )
    }
}

impl HasKey_2 for SmallOrderedHashSet {
    #[inline(always)]
    unsafe fn has_key(this: *mut Self, isolate: *mut Isolate, key: DirectHandle<Object>) -> bool {
        SmallOrderedHashSet::has_key(this, isolate, key)
    }
}

impl SmallOrderedHashMap {
    pub unsafe fn add(
        isolate: *mut Isolate,
        mut table: Handle<Self>,
        key: DirectHandle<Object>,
        value: DirectHandle<Object>,
    ) -> MaybeHandle<Self> {
        if Self::has_key(table.arrow().arrow(), isolate, key) {
            return MaybeHandle::from_handle::<Self>(table);
        }
        if SmallOrderedHashTableImpl::<Self>::used_capacity(
            table.arrow().arrow() as *const SmallOrderedHashTableImpl<Self>
        ) >= SmallOrderedHashTableImpl::<Self>::capacity(
            table.arrow().arrow() as *const SmallOrderedHashTableImpl<Self>
        ) {
            let new_table = SmallOrderedHashTableImpl::<Self>::grow(isolate, table);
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
        let bucket = SmallOrderedHashTableImpl::<Self>::hash_to_bucket(
            raw_table.arrow() as *const SmallOrderedHashTableImpl<Self>,
            hash,
        );
        let previous_entry = SmallOrderedHashTableImpl::<Self>::hash_to_first_entry(
            raw_table.arrow() as *const SmallOrderedHashTableImpl<Self>,
            hash,
        );
        // Insert a new entry at the end,
        let new_entry = nof.wrapping_add(SmallOrderedHashTableImpl::<Self>::number_of_deleted_elements(
            raw_table.arrow() as *const SmallOrderedHashTableImpl<Self>,
        ));
        SmallOrderedHashTableImpl::<Self>::set_data_entry(
            raw_table.arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            Self::VALUE_INDEX,
            value.deref_object(),
        );
        SmallOrderedHashTableImpl::<Self>::set_data_entry(
            raw_table.arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            Self::KEY_INDEX,
            key.deref_object(),
        );
        SmallOrderedHashTableImpl::<Self>::set_first_entry(
            raw_table.arrow() as *mut SmallOrderedHashTableImpl<Self>,
            bucket,
            new_entry as u8,
        );
        SmallOrderedHashTableImpl::<Self>::set_next_entry(
            raw_table.arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            previous_entry,
        );
        // and update book keeping.
        SmallOrderedHashTableImpl::<Self>::set_number_of_elements(
            raw_table.arrow() as *mut SmallOrderedHashTableImpl<Self>,
            nof.wrapping_add(1),
        );
        MaybeHandle::from_handle::<Self>(table)
    }

    pub unsafe fn delete(isolate: *mut Isolate, table: Tagged<Self>, key: TaggedObject) -> bool {
        SmallOrderedHashTableImpl::<Self>::delete::<{ Self::ENTRY_SIZE }>(isolate, table, key)
    }
}

impl Delete_2<SmallOrderedHashMap, 0> for SmallOrderedHashMap {
    #[inline(always)]
    unsafe fn delete(isolate: *mut Isolate, table: Tagged<SmallOrderedHashMap>, key: TaggedObject) -> bool {
        SmallOrderedHashMap::delete(isolate, table, key)
    }
}

impl SmallOrderedHashMap {
    pub unsafe fn has_key(this: *mut Self, isolate: *mut Isolate, key: DirectHandle<Object>) -> bool {
        SmallOrderedHashTableImpl::<Self>::has_key::<{ Self::KEY_INDEX }>(
            this as *mut SmallOrderedHashTableImpl<Self>,
            isolate,
            key,
        )
    }
}

impl HasKey_2 for SmallOrderedHashMap {
    #[inline(always)]
    unsafe fn has_key(this: *mut Self, isolate: *mut Isolate, key: DirectHandle<Object>) -> bool {
        SmallOrderedHashMap::has_key(this, isolate, key)
    }
}

pub trait FindEntry: Sized {
    unsafe fn find_entry(this: *mut Self, isolate: *mut Isolate, key: TaggedObject) -> InternalIndex;
}

impl FindEntry for SmallOrderedHashTableImpl<SmallOrderedNameDictionary> {
    #[inline(always)]
    unsafe fn find_entry(this: *mut Self, isolate: *mut Isolate, key: TaggedObject) -> InternalIndex {
        SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(this, isolate, key)
    }
}

impl SmallOrderedNameDictionary {
    pub unsafe fn add(
        isolate: *mut Isolate,
        mut table: Handle<Self>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
    ) -> MaybeHandle<Self> {
        if SmallOrderedHashTableImpl::<Self>::used_capacity(
            table.arrow().arrow() as *const SmallOrderedHashTableImpl<Self>
        ) >= SmallOrderedHashTableImpl::<Self>::capacity(
            table.arrow().arrow() as *const SmallOrderedHashTableImpl<Self>
        ) {
            let new_table = SmallOrderedHashTableImpl::<Self>::grow(isolate, table);
            if !new_table.to_handle(&raw mut table) {
                return MaybeHandle::new();
            }
        }
        let nof = SmallOrderedHashTableImpl::<Self>::number_of_elements(
            table.arrow().arrow() as *const SmallOrderedHashTableImpl<Self>
        );
        // Read the existing bucket values.
        let hash = Name::hash(key.arrow().arrow().arrow()) as i32;
        let bucket = SmallOrderedHashTableImpl::<Self>::hash_to_bucket(
            table.arrow().arrow() as *const SmallOrderedHashTableImpl<Self>,
            hash,
        );
        let previous_entry = SmallOrderedHashTableImpl::<Self>::hash_to_first_entry(
            table.arrow().arrow() as *const SmallOrderedHashTableImpl<Self>,
            hash,
        );
        // Insert a new entry at the end,
        let new_entry = nof.wrapping_add(SmallOrderedHashTableImpl::<Self>::number_of_deleted_elements(
            table.arrow().arrow() as *const SmallOrderedHashTableImpl<Self>,
        ));
        SmallOrderedHashTableImpl::<Self>::set_data_entry(
            table.arrow().arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            Self::VALUE_INDEX,
            value.deref_object(),
        );
        SmallOrderedHashTableImpl::<Self>::set_data_entry(
            table.arrow().arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            Self::KEY_INDEX,
            TaggedObject::from_tagged_impl(key.deref().base.base),
        );
        // TODO(gsathya): PropertyDetails should be stored as part of the
        // data table to save more memory.
        SmallOrderedHashTableImpl::<Self>::set_data_entry(
            table.arrow().arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            Self::PROPERTY_DETAILS_INDEX,
            TaggedObject::from_tagged_impl(details.as_smi().base),
        );
        SmallOrderedHashTableImpl::<Self>::set_first_entry(
            table.arrow().arrow() as *mut SmallOrderedHashTableImpl<Self>,
            bucket,
            new_entry as u8,
        );
        SmallOrderedHashTableImpl::<Self>::set_next_entry(
            table.arrow().arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            previous_entry,
        );
        // and update book keeping.
        SmallOrderedHashTableImpl::<Self>::set_number_of_elements(
            table.arrow().arrow() as *mut SmallOrderedHashTableImpl<Self>,
            nof.wrapping_add(1),
        );
        MaybeHandle::from_handle::<Self>(table)
    }

    pub unsafe fn set_entry(
        this: *mut Self,
        entry: InternalIndex,
        key: TaggedObject,
        value: TaggedObject,
        details: PropertyDetails,
    ) {
        let raw_entry = entry.as_int();
        SmallOrderedHashTableImpl::<Self>::set_data_entry(
            this as *mut SmallOrderedHashTableImpl<Self>,
            raw_entry,
            Self::VALUE_INDEX,
            value,
        );
        SmallOrderedHashTableImpl::<Self>::set_data_entry(
            this as *mut SmallOrderedHashTableImpl<Self>,
            raw_entry,
            Self::KEY_INDEX,
            key,
        );
        // TODO(gsathya): PropertyDetails should be stored as part of the
        // data table to save more memory.
        SmallOrderedHashTableImpl::<Self>::set_data_entry(
            this as *mut SmallOrderedHashTableImpl<Self>,
            raw_entry,
            Self::PROPERTY_DETAILS_INDEX,
            TaggedObject::from_tagged_impl(details.as_smi().base),
        );
    }
}

impl<Derived: Copy, const N: i32> Delete_2<Derived, N> for SmallOrderedHashTableImpl<Derived>
where
    Self: FindEntry
        + NumberOfElements_2
        + NumberOfDeletedElements_2
        + GetDataEntryOffset
        + SetNumberOfElements
        + SetNumberOfDeletedElements,
{
    #[inline(always)]
    unsafe fn delete(isolate: *mut Isolate, table: Tagged<Derived>, key: TaggedObject) -> bool {
        SmallOrderedHashTableImpl::<Derived>::delete::<N>(isolate, table, key)
    }
}

impl SmallOrderedNameDictionary {
    pub unsafe fn delete_entry(isolate: *mut Isolate, table: Handle<Self>, entry: InternalIndex) -> Handle<Self> {
        let the_hole =
            TaggedObject::from_tagged_impl(ReadOnlyRoots::from_isolate(isolate).the_hole_value().base.base.base);
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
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
        SmallOrderedHashTableImpl::<Self>::shrink(isolate, table)
    }
}

pub trait Rehash_3: Sized {
    unsafe fn rehash(isolate: *mut Isolate, table: Handle<Self>, new_capacity: i32) -> Handle<Self>;
}

impl SmallOrderedHashSet {
    pub unsafe fn rehash(isolate: *mut Isolate, table: Handle<Self>, new_capacity: i32) -> Handle<Self> {
        SmallOrderedHashTableImpl::<Self>::rehash::<{ Self::KEY_INDEX }, { Self::ENTRY_SIZE }>(
            isolate,
            table,
            new_capacity,
        )
    }
}

impl Rehash_3 for SmallOrderedHashSet {
    #[inline(always)]
    unsafe fn rehash(
        isolate: *mut Isolate,
        table: Handle<SmallOrderedHashSet>,
        new_capacity: i32,
    ) -> Handle<SmallOrderedHashSet> {
        SmallOrderedHashSet::rehash(isolate, table, new_capacity)
    }
}

impl SmallOrderedHashMap {
    pub unsafe fn rehash(isolate: *mut Isolate, table: Handle<Self>, new_capacity: i32) -> Handle<Self> {
        SmallOrderedHashTableImpl::<Self>::rehash::<{ Self::KEY_INDEX }, { Self::ENTRY_SIZE }>(
            isolate,
            table,
            new_capacity,
        )
    }
}

impl Rehash_3 for SmallOrderedHashMap {
    #[inline(always)]
    unsafe fn rehash(
        isolate: *mut Isolate,
        table: Handle<SmallOrderedHashMap>,
        new_capacity: i32,
    ) -> Handle<SmallOrderedHashMap> {
        SmallOrderedHashMap::rehash(isolate, table, new_capacity)
    }
}

impl SmallOrderedNameDictionary {
    pub unsafe fn rehash(isolate: *mut Isolate, table: Handle<Self>, new_capacity: i32) -> Handle<Self> {
        let new_table = SmallOrderedHashTableImpl::<Self>::rehash::<{ Self::KEY_INDEX }, { Self::ENTRY_SIZE }>(
            isolate,
            table,
            new_capacity,
        );
        Self::set_hash(new_table.arrow().arrow(), Self::hash(table.arrow().arrow()));
        new_table
    }
}

impl Rehash_3 for SmallOrderedNameDictionary {
    #[inline(always)]
    unsafe fn rehash(
        isolate: *mut Isolate,
        table: Handle<SmallOrderedNameDictionary>,
        new_capacity: i32,
    ) -> Handle<SmallOrderedNameDictionary> {
        SmallOrderedNameDictionary::rehash(isolate, table, new_capacity)
    }
}

impl FindEntry for SmallOrderedHashTableImpl<SmallOrderedHashMap> {
    #[inline(always)]
    unsafe fn find_entry(this: *mut Self, isolate: *mut Isolate, key: TaggedObject) -> InternalIndex {
        SmallOrderedHashTableImpl::<SmallOrderedHashMap>::find_entry_2::<{ SmallOrderedHashMap::KEY_INDEX }>(
            this, isolate, key,
        )
    }
}

impl FindEntry for SmallOrderedHashTableImpl<SmallOrderedHashSet> {
    #[inline(always)]
    unsafe fn find_entry(this: *mut Self, isolate: *mut Isolate, key: TaggedObject) -> InternalIndex {
        SmallOrderedHashTableImpl::<SmallOrderedHashSet>::find_entry_2::<{ SmallOrderedHashSet::KEY_INDEX }>(
            this, isolate, key,
        )
    }
}

impl<SmallTable: Copy, LargeTable: Copy> OrderedHashTableHandler<SmallTable, LargeTable> {
    pub unsafe fn allocate(isolate: *mut Isolate, capacity: i32) -> MaybeHandle<HeapObject>
    where
        SmallOrderedHashTableImpl<SmallTable>: Allocate<SmallTable>,
        LargeTable: Allocate_2,
    {
        if capacity < SmallOrderedHashTable::MAX_CAPACITY {
            return MaybeHandle::from_handle::<SmallTable>(<SmallOrderedHashTableImpl<SmallTable> as Allocate<
                SmallTable,
            >>::allocate(
                isolate, capacity, AllocationType::Young
            ));
        }
        MaybeHandle::from_maybe_handle::<LargeTable>(<LargeTable as Allocate_2>::allocate(
            isolate,
            capacity,
            AllocationType::Young,
        ))
    }

    pub unsafe fn delete<T: Copy, const N: i32, const M: i32>(
        isolate: *mut Isolate,
        table: Handle<HeapObject>,
        key: DirectHandle<Object>,
    ) -> bool
    where
        SmallTable: Is,
        T: Delete_2<SmallTable, N>,
        OrderedHashTable<LargeTable, M>: Delete<LargeTable>,
    {
        if <SmallTable as Is>::is(DirectHandle::<HeapObject>::from_handle(table)) {
            return <T as Delete_2<SmallTable, N>>::delete(
                isolate,
                cast::<Handle<HeapObject>, Handle<SmallTable>, SmallTable, HeapObject>(table).deref(),
                key.deref_object(),
            );
        }
        // Note: Once we migrate to the a big hash table, we never migrate
        // down to a smaller hash table.
        <OrderedHashTable<LargeTable, M> as Delete<LargeTable>>::delete(
            isolate,
            cast::<Handle<HeapObject>, Handle<LargeTable>, LargeTable, HeapObject>(table).deref(),
            key.deref_object(),
        )
    }

    pub unsafe fn has_key<const N: i32>(isolate: *mut Isolate, table: Handle<HeapObject>, key: Handle<Object>) -> bool
    where
        SmallTable: Is + HasKey_2,
        OrderedHashTable<LargeTable, N>: HasKey<LargeTable>,
    {
        if <SmallTable as Is>::is(DirectHandle::<HeapObject>::from_handle(table)) {
            return <SmallTable as HasKey_2>::has_key(
                cast::<Handle<HeapObject>, Handle<SmallTable>, SmallTable, HeapObject>(table).arrow().arrow(),
                isolate,
                DirectHandle::<Object>::from_handle(key),
            );
        }
        <OrderedHashTable<LargeTable, N> as HasKey<LargeTable>>::has_key(
            isolate,
            cast::<TaggedHeapObject, Tagged<LargeTable>, LargeTable, HeapObject>(table.deref_heap_object()),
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
            return MaybeHandle::from_handle::<SmallOrderedNameDictionary>(SmallOrderedHashTableImpl::<
                SmallOrderedNameDictionary,
            >::allocate(
                isolate, capacity, AllocationType::Young
            ));
        }
        MaybeHandle::from_maybe_handle::<OrderedNameDictionary>(OrderedNameDictionary::allocate(
            isolate,
            capacity,
            AllocationType::Young,
        ))
    }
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
        let mut range = SmallOrderedHashTableImpl::<SmallOrderedHashMap>::iterate_entries(
            table.arrow().arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedHashMap>,
        );
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let entry = InternalIndex::deref(&raw mut begin);
                let key = DirectHandle::<Object>::with_object_object(
                    SmallOrderedHashTableImpl::<SmallOrderedHashMap>::key_at::<{ SmallOrderedHashMap::KEY_INDEX }>(
                        table.arrow().arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
                        entry,
                    ),
                    isolate,
                );
                if is_the_hole_object(key.deref_object()) {
                    break 'next;
                }
                let value = DirectHandle::<Object>::with_object_object(
                    SmallOrderedHashTableImpl::<SmallOrderedHashMap>::get_data_entry(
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
        let mut range = SmallOrderedHashTableImpl::<SmallOrderedHashSet>::iterate_entries(
            table.arrow().arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedHashSet>,
        );
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let entry = InternalIndex::deref(&raw mut begin);
                let key = DirectHandle::<Object>::with_object_object(
                    SmallOrderedHashTableImpl::<SmallOrderedHashSet>::key_at::<{ SmallOrderedHashSet::KEY_INDEX }>(
                        table.arrow().arrow().arrow() as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
                        entry,
                    ),
                    isolate,
                );
                if is_the_hole_object(key.deref_object()) {
                    break 'next;
                }
                new_table_candidate = OrderedHashSet::add_handle(isolate, new_table, key);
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
        let mut range = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::iterate_entries(
            table.arrow().arrow().arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
        );
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            'next: {
                let entry = InternalIndex::deref(&raw mut begin);
                let key = DirectHandle::<Name>::with_object(
                    cast::<TaggedObject, Tagged<Name>, Name, Object>(SmallOrderedHashTableImpl::<
                        SmallOrderedNameDictionary,
                    >::key_at::<{ SmallOrderedNameDictionary::KEY_INDEX }>(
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
            let small_map =
                cast::<Handle<HeapObject>, Handle<SmallOrderedHashMap>, SmallOrderedHashMap, HeapObject>(table);
            let new_map = SmallOrderedHashMap::add(isolate, small_map, key, value);
            if !new_map.base.is_null() {
                return MaybeHandle::from_handle::<SmallOrderedHashMap>(new_map.to_handle_checked());
            }
            // We couldn't add to the small table, let's migrate to the
            // big table.
            let table_candidate =
                Self::adjust_representation(isolate, DirectHandle::<SmallOrderedHashMap>::from_handle(small_map));
            if !table_candidate.to_handle_2::<HeapObject>(&raw mut table) {
                return MaybeHandle::from_maybe_handle::<OrderedHashMap>(table_candidate);
            }
        }
        MaybeHandle::from_maybe_handle::<OrderedHashMap>(OrderedHashMap::add(
            isolate,
            cast::<Handle<HeapObject>, Handle<OrderedHashMap>, OrderedHashMap, HeapObject>(table),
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
            let small_set =
                cast::<Handle<HeapObject>, Handle<SmallOrderedHashSet>, SmallOrderedHashSet, HeapObject>(table);
            let new_set = SmallOrderedHashSet::add(isolate, small_set, key);
            if !new_set.base.is_null() {
                return MaybeHandle::from_handle::<SmallOrderedHashSet>(new_set.to_handle_checked());
            }
            // We couldn't add to the small table, let's migrate to the
            // big table.
            let table_candidate =
                Self::adjust_representation(isolate, DirectHandle::<SmallOrderedHashSet>::from_handle(small_set));
            if !table_candidate.to_handle_2::<HeapObject>(&raw mut table) {
                return MaybeHandle::from_maybe_handle::<OrderedHashSet>(table_candidate);
            }
        }
        MaybeHandle::from_maybe_handle::<OrderedHashSet>(OrderedHashSet::add_handle(
            isolate,
            cast::<Handle<HeapObject>, Handle<OrderedHashSet>, OrderedHashSet, HeapObject>(table),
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
                cast::<Handle<HeapObject>, Handle<SmallOrderedNameDictionary>, SmallOrderedNameDictionary, HeapObject>(
                    table,
                );
            let new_dict = SmallOrderedNameDictionary::add(isolate, small_dict, key, value, details);
            if !new_dict.base.is_null() {
                return MaybeHandle::from_handle::<SmallOrderedNameDictionary>(new_dict.to_handle_checked());
            }
            // We couldn't add to the small table, let's migrate to the
            // big table.
            let table_candidate = Self::adjust_representation(
                isolate,
                DirectHandle::<SmallOrderedNameDictionary>::from_handle(small_dict),
            );
            if !table_candidate.to_handle_2::<HeapObject>(&raw mut table) {
                return MaybeHandle::from_maybe_handle::<OrderedNameDictionary>(table_candidate);
            }
        }
        MaybeHandle::from_maybe_handle::<OrderedNameDictionary>(OrderedNameDictionary::add(
            isolate,
            cast::<Handle<HeapObject>, Handle<OrderedNameDictionary>, OrderedNameDictionary, HeapObject>(table),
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
                cast::<TaggedHeapObject, Tagged<SmallOrderedNameDictionary>, SmallOrderedNameDictionary, HeapObject>(
                    table,
                )
                .arrow(),
                entry,
                key,
                value,
                details,
            );
            return;
        }
        OrderedNameDictionary::set_entry(
            cast::<TaggedHeapObject, Tagged<OrderedNameDictionary>, OrderedNameDictionary, HeapObject>(table).arrow(),
            entry,
            key,
            value,
            details,
        );
    }

    pub unsafe fn find_entry(isolate: *mut Isolate, table: TaggedHeapObject, key: Tagged<Name>) -> InternalIndex {
        if is_small_ordered_name_dictionary(table) {
            return SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::find_entry(
                cast::<TaggedHeapObject, Tagged<SmallOrderedNameDictionary>, SmallOrderedNameDictionary, HeapObject>(
                    table,
                )
                .arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                isolate,
                TaggedObject::from_tagged_impl(key.base.base),
            );
        }
        OrderedNameDictionary::find_entry::<Isolate>(
            cast::<TaggedHeapObject, Tagged<OrderedNameDictionary>, OrderedNameDictionary, HeapObject>(table).arrow(),
            isolate,
            TaggedObject::from_tagged_impl(key.base.base),
        )
    }

    /// Returns the value for entry.
    pub unsafe fn value_at(table: TaggedHeapObject, entry: InternalIndex) -> TaggedObject {
        if is_small_ordered_name_dictionary(table) {
            return SmallOrderedNameDictionary::value_at(
                cast::<TaggedHeapObject, Tagged<SmallOrderedNameDictionary>, SmallOrderedNameDictionary, HeapObject>(
                    table,
                )
                .arrow(),
                entry,
            );
        }
        OrderedNameDictionary::value_at(
            cast::<TaggedHeapObject, Tagged<OrderedNameDictionary>, OrderedNameDictionary, HeapObject>(table).arrow(),
            entry,
        )
    }

    /// Set the value for entry.
    pub unsafe fn value_at_put(table: TaggedHeapObject, entry: InternalIndex, value: TaggedObject) {
        if is_small_ordered_name_dictionary(table) {
            SmallOrderedNameDictionary::value_at_put(
                cast::<TaggedHeapObject, Tagged<SmallOrderedNameDictionary>, SmallOrderedNameDictionary, HeapObject>(
                    table,
                )
                .arrow(),
                entry,
                value,
            );
            return;
        }
        OrderedNameDictionary::value_at_put(
            cast::<TaggedHeapObject, Tagged<OrderedNameDictionary>, OrderedNameDictionary, HeapObject>(table).arrow(),
            entry,
            value,
        );
    }

    /// Returns the property details for the property at entry.
    pub unsafe fn details_at(table: TaggedHeapObject, entry: InternalIndex) -> PropertyDetails {
        if is_small_ordered_name_dictionary(table) {
            return SmallOrderedNameDictionary::details_at(
                cast::<TaggedHeapObject, Tagged<SmallOrderedNameDictionary>, SmallOrderedNameDictionary, HeapObject>(
                    table,
                )
                .arrow(),
                entry,
            );
        }
        OrderedNameDictionary::details_at(
            cast::<TaggedHeapObject, Tagged<OrderedNameDictionary>, OrderedNameDictionary, HeapObject>(table).arrow(),
            entry,
        )
    }

    /// Set the details for entry.
    pub unsafe fn details_at_put(table: TaggedHeapObject, entry: InternalIndex, details: PropertyDetails) {
        if is_small_ordered_name_dictionary(table) {
            SmallOrderedNameDictionary::details_at_put(
                cast::<TaggedHeapObject, Tagged<SmallOrderedNameDictionary>, SmallOrderedNameDictionary, HeapObject>(
                    table,
                )
                .arrow(),
                entry,
                details,
            );
            return;
        }
        OrderedNameDictionary::details_at_put(
            cast::<TaggedHeapObject, Tagged<OrderedNameDictionary>, OrderedNameDictionary, HeapObject>(table).arrow(),
            entry,
            details,
        );
    }

    pub unsafe fn hash(table: TaggedHeapObject) -> i32 {
        if is_small_ordered_name_dictionary(table) {
            return SmallOrderedNameDictionary::hash(
                cast::<TaggedHeapObject, Tagged<SmallOrderedNameDictionary>, SmallOrderedNameDictionary, HeapObject>(
                    table,
                )
                .arrow(),
            );
        }
        OrderedNameDictionary::hash(
            cast::<TaggedHeapObject, Tagged<OrderedNameDictionary>, OrderedNameDictionary, HeapObject>(table).arrow(),
        )
    }

    pub unsafe fn set_hash(table: TaggedHeapObject, hash: i32) {
        if is_small_ordered_name_dictionary(table) {
            SmallOrderedNameDictionary::set_hash(
                cast::<TaggedHeapObject, Tagged<SmallOrderedNameDictionary>, SmallOrderedNameDictionary, HeapObject>(
                    table,
                )
                .arrow(),
                hash,
            );
            return;
        }
        OrderedNameDictionary::set_hash(
            cast::<TaggedHeapObject, Tagged<OrderedNameDictionary>, OrderedNameDictionary, HeapObject>(table).arrow(),
            hash,
        );
    }

    pub unsafe fn key_at(table: TaggedHeapObject, entry: InternalIndex) -> Tagged<Name> {
        if is_small_ordered_name_dictionary(table) {
            return cast::<TaggedObject, Tagged<Name>, Name, Object>(SmallOrderedHashTableImpl::<
                SmallOrderedNameDictionary,
            >::key_at::<{ SmallOrderedNameDictionary::KEY_INDEX }>(
                cast::<TaggedHeapObject, Tagged<SmallOrderedNameDictionary>, SmallOrderedNameDictionary, HeapObject>(
                    table,
                )
                .arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                entry,
            ));
        }
        cast::<TaggedObject, Tagged<Name>, Name, Object>(OrderedHashTable::<OrderedNameDictionary, 3>::key_at::<
            { OrderedHashTable::<OrderedNameDictionary, 3>::ENTRY_SIZE },
        >(
            cast::<TaggedHeapObject, Tagged<OrderedNameDictionary>, OrderedNameDictionary, HeapObject>(table).arrow()
                as *mut OrderedHashTable<OrderedNameDictionary, 3>,
            entry,
        ))
    }

    pub unsafe fn number_of_elements(table: TaggedHeapObject) -> i32 {
        if is_small_ordered_name_dictionary(table) {
            return SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::number_of_elements(
                cast::<TaggedHeapObject, Tagged<SmallOrderedNameDictionary>, SmallOrderedNameDictionary, HeapObject>(
                    table,
                )
                .arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            );
        }
        OrderedHashTable::<OrderedNameDictionary, 3>::number_of_elements(
            cast::<TaggedHeapObject, Tagged<OrderedNameDictionary>, OrderedNameDictionary, HeapObject>(table).arrow()
                as *const OrderedHashTable<OrderedNameDictionary, 3>,
        )
    }

    pub unsafe fn capacity(table: TaggedHeapObject) -> i32 {
        if is_small_ordered_name_dictionary(table) {
            return SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::capacity(
                cast::<TaggedHeapObject, Tagged<SmallOrderedNameDictionary>, SmallOrderedNameDictionary, HeapObject>(
                    table,
                )
                .arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            );
        }
        OrderedHashTable::<OrderedNameDictionary, 3>::capacity(
            cast::<TaggedHeapObject, Tagged<OrderedNameDictionary>, OrderedNameDictionary, HeapObject>(table).arrow()
                as *mut OrderedHashTable<OrderedNameDictionary, 3>,
        )
    }

    pub unsafe fn shrink(isolate: *mut Isolate, table: Handle<HeapObject>) -> DirectHandle<HeapObject> {
        if is_small_ordered_name_dictionary(table.deref_heap_object()) {
            let small_dict =
                cast::<Handle<HeapObject>, Handle<SmallOrderedNameDictionary>, SmallOrderedNameDictionary, HeapObject>(
                    table,
                );
            return DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(SmallOrderedHashTableImpl::<
                SmallOrderedNameDictionary,
            >::shrink(
                isolate, small_dict
            ));
        }
        let large_dict =
            cast::<Handle<HeapObject>, Handle<OrderedNameDictionary>, OrderedNameDictionary, HeapObject>(table);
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
                cast::<Handle<HeapObject>, Handle<SmallOrderedNameDictionary>, SmallOrderedNameDictionary, HeapObject>(
                    table,
                );
            return DirectHandle::<HeapObject>::from_handle_small_ordered_name_dictionary(
                SmallOrderedNameDictionary::delete_entry(isolate, small_dict, entry),
            );
        }
        let large_dict =
            cast::<Handle<HeapObject>, Handle<OrderedNameDictionary>, OrderedNameDictionary, HeapObject>(table);
        DirectHandle::<HeapObject>::from_handle_ordered_name_dictionary(OrderedNameDictionary::delete_entry(
            isolate, large_dict, entry,
        ))
    }
}

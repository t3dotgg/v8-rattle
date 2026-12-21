// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/swiss-name-dictionary-inl.h, src/objects/swiss-name-dictionary.cc, src/objects/swiss-name-dictionary.h

use std::marker::PhantomData;
use crate::lib::bit::bit_ceil;
use crate::lib::memory::allocator;
use crate::lib::vector::{VectorConstructTransaction, vector};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{AllocationType, ONE_BYTE_SIZE, SWISS_NAME_DICTIONARY_INITIAL_CAPACITY, TAGGED_SIZE};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle, Handle_2, direct_handle_tagged};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::objects::casting::cast;
use crate::src::objects::fixed_array_base::MAX_FIXED_ARRAY_CAPACITY;
use crate::src::objects::fixed_primitive_array::ByteArray;
use crate::src::objects::hash_table::New;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, WriteBarrierMode};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{ENUMERABLE_STRINGS, ONLY_ENUMERABLE, PropertyCellType, PropertyDetails};
use crate::src::objects::slots::memset_tagged_slot_base;
use crate::src::objects::smi::Smi;
use crate::src::objects::swiss_hash_table_helpers::{DELETED, EMPTY, GroupSse2Impl, ProbeSequence, SENTINEL, h1, h2, ne};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::roots::roots::{ReadOnlyRoots, get_read_only_roots};
use crate::src::utils::memcopy::mem_copy;
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{
    src::heap::heap::Heap, src::objects::name::is_unique_name_name,
    src::objects::oddball_predicates::is_the_hole_object, src::objects::tagged::TaggedHeapObject,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionary {
    pub base: HeapObject,
    pub hash: u32,
    pub capacity: u32,
    pub meta_table: TaggedMember<ByteArray>,
    pub flexible_array_member_data: [TaggedMember<Object>; 0],
}

rt::derives!(SwissNameDictionary, base: HeapObject);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IndexIterator {
    pub used_capacity: u32,
    pub enum_index: u32,
    pub dict_bytes: [u8; 8],
}

impl IndexIterator {
    /// This may be an empty handle, but only if the capacity of the table is
    /// 0 and pointer compression is disabled.
    #[inline(always)]
    pub unsafe fn dict(&self) -> Ptr<DirectHandle<SwissNameDictionary>> {
        Ptr::new(&raw const self.dict_bytes as *mut DirectHandle<SwissNameDictionary>)
    }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct IndexIterable {
    pub dict_bytes: [u8; 8],
}

impl IndexIterable {
    /// This may be an empty handle, but only if the capacity of the table is
    /// 0 and pointer compression is disabled.
    #[inline(always)]
    pub unsafe fn dict(&self) -> Ptr<DirectHandle<SwissNameDictionary>> {
        Ptr::new(&raw const self.dict_bytes as *mut DirectHandle<SwissNameDictionary>)
    }
}

impl SwissNameDictionary {
    /// Indicates that iterate_entries() returns entries ordered.
    pub const IS_ORDERED_DICTIONARY_TYPE: bool = true;

    /// Only used in CSA/Torque, where indices are actual integers. In C++,
    /// InternalIndex::not_found() is always used instead.
    pub const NOT_FOUND_SENTINEL: i32 = -1;

    pub const GROUP_WIDTH: u32 = GroupSse2Impl::WIDTH as u32;

    pub const USE_SIMD: bool = Self::GROUP_WIDTH == 16;

    /// Note that 0 is also a valid capacity. Changing this value to a smaller one
    /// may make some padding necessary in the data layout.
    pub const INITIAL_CAPACITY: u32 = SWISS_NAME_DICTIONARY_INITIAL_CAPACITY;

    /// Defines how many TAGGED_SIZE sized values are associcated which each entry
    /// in the data table.
    pub const DATA_TABLE_ENTRY_COUNT: u32 = 2;

    pub const DATA_TABLE_KEY_ENTRY_INDEX: u32 = 0;

    pub const DATA_TABLE_VALUE_ENTRY_INDEX: u32 = Self::DATA_TABLE_KEY_ENTRY_INDEX + 1;

    /// Field indices describing the layout of the meta table: A field index of i
    /// means that the corresponding meta table entry resides at an offset of {i *
    /// sizeof(uintX_t)} bytes from the beginning of the meta table. Here, the X in
    /// uintX_t can be 8, 16, or 32, and depends on the capacity of the overall
    /// SwissNameDictionary. See the section "Meta table" in the comment at the
    /// beginning of the SwissNameDictionary class in this file.
    pub const META_TABLE_ELEMENT_COUNT_FIELD_INDEX: u32 = 0;

    pub const META_TABLE_DELETED_ELEMENT_COUNT_FIELD_INDEX: u32 = 1;

    /// Field index of the first entry of the enumeration table (which is part of
    /// the meta table).
    pub const META_TABLE_ENUMERATION_DATA_START_INDEX: u32 = 2;

    /// The maximum capacity of any SwissNameDictionary whose meta table can use 1
    /// byte per entry.
    pub const MAX1_BYTE_META_TABLE_CAPACITY: u32 = 1 << 8;

    /// The maximum capacity of any SwissNameDictionary whose meta table can use 2
    /// bytes per entry.
    pub const MAX2_BYTE_META_TABLE_CAPACITY: u32 = 1 << 16;

    #[inline]
    pub unsafe fn data_table(&self) -> Ptr<[TaggedMember<Object>; 0]> { self.flexible_array_member_data.p() }

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// Use |set_ctrl| for modifications whenever possible, since that function
    /// correctly maintains the copy of the first group at the end of the ctrl
    /// table.
    #[inline]
    pub unsafe fn ctrl_table(&self) -> Ptr<i8> {
        Ptr::new(self.field_address(Self::ctrl_table_start_offset(self.capacity()) as usize) as *mut i8)
    }

    /// Returns table of byte-encoded PropertyDetails (without enumeration index
    /// stored in PropertyDetails).
    #[inline]
    pub unsafe fn property_details_table(&self) -> Ptr<u8> {
        Ptr::new(self.field_address(Self::property_details_table_start_offset(self.capacity()) as usize) as *mut u8)
    }

    #[inline]
    // DCHECK(IsValidCapacity(capacity));
    pub unsafe fn capacity(&self) -> u32 { self.capacity }

    #[inline]
    pub unsafe fn set_capacity(&self, capacity: u32) {
        // DCHECK(IsValidCapacity(capacity));
        self.m().capacity = capacity;
    }

    #[inline]
    pub unsafe fn number_of_elements(&self) -> u32 {
        self.get_meta_table_field(Self::META_TABLE_ELEMENT_COUNT_FIELD_INDEX)
    }

    #[inline]
    pub unsafe fn number_of_deleted_elements(&self) -> u32 {
        self.get_meta_table_field(Self::META_TABLE_DELETED_ELEMENT_COUNT_FIELD_INDEX)
    }

    #[inline]
    pub unsafe fn set_number_of_elements(&self, elements: u32) {
        self.set_meta_table_field(Self::META_TABLE_ELEMENT_COUNT_FIELD_INDEX, elements);
    }

    #[inline]
    pub unsafe fn set_number_of_deleted_elements(&self, deleted_elements: u32) {
        self.set_meta_table_field(Self::META_TABLE_DELETED_ELEMENT_COUNT_FIELD_INDEX, deleted_elements);
    }

    #[inline]
    pub unsafe fn used_capacity(&self) -> u32 {
        self.number_of_elements().wrapping_add(self.number_of_deleted_elements())
    }

    #[inline]
    pub unsafe fn data_table_size(capacity: u32) -> u32 {
        capacity.wrapping_mul(TAGGED_SIZE as u32).wrapping_mul(Self::DATA_TABLE_ENTRY_COUNT)
    }

    #[inline]
    pub unsafe fn ctrl_table_size(capacity: u32) -> u32 {
        // Doing + |GROUP_WIDTH| due to the copy of first group at the end of control
        // table.
        capacity.wrapping_add(Self::GROUP_WIDTH) * ONE_BYTE_SIZE as u32
    }

    /// Returns total size in bytes required for a table of given capacity.
    #[inline]
    // DCHECK(IsValidCapacity(capacity));
    pub unsafe fn size_for(capacity: u32) -> u32 {
        Self::property_details_table_start_offset(capacity).wrapping_add(capacity)
    }

    /// Given a capacity, how much of it can we fill before resizing?
    /// We use 7/8th as maximum load factor for non-special cases.
    /// For 16-wide groups, that gives an average of two empty slots per group.
    /// Similar to Abseil's capacity_to_growth.
    #[inline]
    pub unsafe fn max_usable_capacity(capacity: u32) -> u32 {
        // DCHECK(IsValidCapacity(capacity));
        if GroupSse2Impl::WIDTH == 8 && capacity == 4 {
            // If the group size is 16 we can fully utilize capacity 4: There will be
            // enough kEmpty entries in the ctrl table.
            return 3;
        }
        capacity.wrapping_sub(capacity / 8)
    }

    /// Returns |at_least_space_for| * 8/7 for non-special cases. Similar to Abseil's
    /// GrowthToLowerboundCapacity.
    #[inline]
    pub unsafe fn capacity_for(at_least_space_for: u32) -> u32 {
        if at_least_space_for <= 4 {
            if at_least_space_for == 0 {
                return 0;
            } else if at_least_space_for < 4 {
                return 4;
            } else if Self::GROUP_WIDTH == 16 {
                rt::dcheck!(4 == at_least_space_for);
                return 4;
            } else if Self::GROUP_WIDTH == 8 {
                rt::dcheck!(4 == at_least_space_for);
                return 8;
            }
        }
        let non_normalized = at_least_space_for.wrapping_add(at_least_space_for / 7);
        bit_ceil(non_normalized)
    }

    /// For the given enumeration index, returns the entry (= bucket of the Swiss
    /// Table) containing the data for the mapping with that enumeration index.
    /// The returned bucket may be deleted.
    #[inline]
    // DCHECK_LT(enumeration_index, used_capacity());
    pub unsafe fn entry_for_enumeration_index(&self, enumeration_index: u32) -> u32 {
        self.get_meta_table_field(Self::META_TABLE_ENUMERATION_DATA_START_INDEX.wrapping_add(enumeration_index))
    }

    /// Sets that the entry with the given |enumeration_index| is stored at the
    /// given bucket of the data table.
    #[inline]
    pub unsafe fn set_entry_for_enumeration_index(&self, enumeration_index: u32, entry: u32) {
        rt::dcheck!(enumeration_index < self.used_capacity());
        rt::dcheck!(entry < self.capacity());
        rt::dcheck!(Self::is_full(self.get_ctrl(entry)));
        self.set_meta_table_field(Self::META_TABLE_ENUMERATION_DATA_START_INDEX.wrapping_add(enumeration_index), entry);
    }

    #[inline]
    pub unsafe fn find_entry(&self, isolate: Ptr<Isolate>, key: TaggedObject) -> InternalIndex {
        let name = cast::<Name, Object, _, Tagged<Name>>(key);
        // DCHECK(is_unique_name(name));
        let hash = name.hash();
        // We probe the hash table in groups of |GROUP_WIDTH| buckets. One bucket
        // corresponds to a 1-byte entry in the control table.
        // Each group can be uniquely identified by the index of its first bucket,
        // which must be a value between 0 (inclusive) and capacity() (exclusive).
        // Note that logically, groups wrap around after index capacity() - 1. This
        // means that probing the group starting at, for example, index capacity() - 1
        // means probing ctrl_table()[capacity() - 1] followed by ctrl_table()[0] to
        // ctrl_table()[6], assuming a group width of 8. However, in memory, this is
        // achieved by maintaining an additional |GROUP_WIDTH| bytes after the first
        // capacity() entries of the control table. These contain a copy of the first
        // max(capacity(), GROUP_WIDTH) entries of the control table. If capacity() <
        // |GROUP_WIDTH|, then the remaining |GROUP_WIDTH| - capacity() control bytes
        // are left as |kEmpty|.
        // This means that actually, probing the group starting
        // at index capacity() - 1 is achieved by probing ctrl_table()[capacity() - 1],
        // followed by ctrl_table()[capacity()] to ctrl_table()[capacity() + 7].

        let ctrl = self.ctrl_table();
        let seq = Self::probe(hash, self.capacity());
        // At this point, seq.offset() denotes the index of the first bucket in the
        // first group to probe. Note that this doesn't have to be divisible by
        // |GROUP_WIDTH|, but can have any value between 0 (inclusive) and capacity()
        // (exclusive).
        loop {
            let g = GroupSse2Impl::new(ctrl.offset(seq.offset() as isize));
            let range = g.match_(h2(hash) as u8);
            let begin = range.begin();
            let end = range.end();
            while ne(begin, end) {
                let i = begin.deref();
                let candidate_entry = seq.offset_with_i32(i);
                let candidate_key = self.key_at(candidate_entry);
                // This key matching is SwissNameDictionary specific!
                if candidate_key.eq(key.base) {
                    return InternalIndex::new(candidate_entry as usize);
                }
                begin.inc();
            }
            if g.match_empty().to_bool() {
                return InternalIndex::not_found();
            }
            // The following selects the next group to probe. Note that seq.offset()
            // always advances by a multiple of |GROUP_WIDTH|, modulo capacity(). This
            // is done in a way such that we visit capacity() / |GROUP_WIDTH|
            // non-overlapping (!) groups before we would visit the same group (or
            // bucket) again.
            seq.next();
            // If the following DCHECK weren't true, we would have probed all capacity()
            // different buckets without finding one containing |kEmpty| (which would
            // haved triggered the g.match_empty() check above). This must not be the
            // case because the maximum load factor of 7/8 guarantees that there must
            // always remain empty buckets.
            //
            // The only exception from this rule are small tables, where 2 * capacity()
            // < |GROUP_WIDTH|, in which case all capacity() entries can be filled
            // without leaving empty buckets. The layout of the control
            // table guarantees that after the first capacity() entries of the control
            // table, the control table contains a copy of those first capacity()
            // entries, followed by GROUP_WIDTH - 2 * capacity() entries containing
            // |kEmpty|. This guarantees that the g.match_empty() check above will
            // always trigger if the element wasn't found, correctly preventing us from
            // probing more than one group in this special case.
            // DCHECK_LT(seq.index(), capacity());
        }
    }

    /// This is to make the interfaces of NameDictionary::FindEntry and
    /// OrderedNameDictionary::FindEntry compatible.
    /// TODO(emrich) clean this up: NameDictionary uses Handle<Object>
    /// for FindEntry keys due to its Key typedef, but that's also used
    /// for adding, where we do need handles.
    #[inline]
    pub unsafe fn find_entry_direct_handle(
        &self,
        isolate: Ptr<Isolate>,
        key: DirectHandle<Object, Handle<Object>>,
    ) -> InternalIndex {
        self.find_entry(isolate, key.deref_object())
    }

    #[inline]
    // DCHECK_LT(entry, capacity());
    pub unsafe fn load_from_data_table(&self, entry: u32, data_offset: u32) -> TaggedObject {
        self.data_table()
            .cast::<TaggedMember<Object>>()
            .offset(entry.wrapping_mul(Self::DATA_TABLE_ENTRY_COUNT).wrapping_add(data_offset) as isize)
            .relaxed_load::<TaggedObject>()
    }

    #[inline]
    pub unsafe fn store_to_data_table(&self, entry: u32, data_offset: u32, data: TaggedObject) {
        rt::dcheck!(entry < self.capacity());
        self.data_table()
            .cast::<TaggedMember<Object>>()
            .offset(entry.wrapping_mul(Self::DATA_TABLE_ENTRY_COUNT).wrapping_add(data_offset) as isize)
            .relaxed_store(self.p().cast(), data, WriteBarrierMode::UPDATE_WRITE_BARRIER);
    }

    /// Sets key and value to the hole for the given entry.
    #[inline]
    pub unsafe fn clear_data_table_entry(&self, isolate: Ptr<Isolate>, entry: u32) {
        let roots = ReadOnlyRoots::from_isolate(isolate);
        self.store_to_data_table(
            entry,
            Self::DATA_TABLE_KEY_ENTRY_INDEX,
            TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
        );
        self.store_to_data_table(
            entry,
            Self::DATA_TABLE_VALUE_ENTRY_INDEX,
            TaggedObject::from_tagged_impl(roots.the_hole_value().base.base.base),
        );
    }

    #[inline]
    pub unsafe fn value_at_put(&self, entry: u32, value: TaggedObject) {
        rt::dcheck!(!is_the_hole_object(value));
        self.store_to_data_table(entry, Self::DATA_TABLE_VALUE_ENTRY_INDEX, value);
    }

    #[inline]
    pub unsafe fn value_at_put_internal_index(&self, entry: InternalIndex, value: TaggedObject) {
        self.value_at_put(entry.as_uint32(), value);
    }

    #[inline]
    pub unsafe fn set_key(&self, entry: u32, key: TaggedObject) {
        rt::dcheck!(!is_the_hole_object(key));
        self.store_to_data_table(entry, Self::DATA_TABLE_KEY_ENTRY_INDEX, key);
    }

    #[inline]
    pub unsafe fn details_at_put(&self, entry: u32, details: PropertyDetails) {
        rt::dcheck!(entry < self.capacity());
        let encoded_details = details.to_byte();
        *self.property_details_table().offset(entry as isize).m() = encoded_details;
    }

    #[inline]
    pub unsafe fn details_at_put_internal_index(&self, entry: InternalIndex, details: PropertyDetails) {
        self.details_at_put(entry.as_uint32(), details);
    }

    #[inline]
    pub unsafe fn key_at(&self, entry: u32) -> TaggedObject {
        self.load_from_data_table(entry, Self::DATA_TABLE_KEY_ENTRY_INDEX)
    }

    #[inline]
    pub unsafe fn key_at_internal_index(&self, entry: InternalIndex) -> TaggedObject { self.key_at(entry.as_uint32()) }

    /// This version can be called on empty buckets.
    #[inline]
    pub unsafe fn value_at_raw(&self, entry: u32) -> TaggedObject {
        self.load_from_data_table(entry, Self::DATA_TABLE_VALUE_ENTRY_INDEX)
    }

    #[inline]
    // DCHECK(is_full(get_ctrl(entry.as_uint32())));
    pub unsafe fn value_at(&self, entry: InternalIndex) -> TaggedObject { self.value_at_raw(entry.as_uint32()) }

    #[inline]
    pub unsafe fn details_at(&self, entry: u32) -> PropertyDetails {
        // get_ctrl(entry) does a bounds check for |entry| value.
        rt::dcheck!(Self::is_full(self.get_ctrl(entry)));
        let encoded_details = *self.property_details_table().offset(entry as isize);
        PropertyDetails::from_byte(encoded_details)
    }

    #[inline]
    pub unsafe fn details_at_internal_index(&self, entry: InternalIndex) -> PropertyDetails {
        self.details_at(entry.as_uint32())
    }

    #[inline]
    pub unsafe fn ensure_growable_direct_handle(
        isolate: Ptr<Isolate>,
        table: DirectHandle<Self>,
    ) -> DirectHandle<Self> {
        let capacity = table.capacity();
        if table.used_capacity() < Self::max_usable_capacity(capacity) {
            // We have room for at least one more entry, nothing to do.
            return table;
        }
        let new_capacity: u32 = if capacity == 0 { Self::INITIAL_CAPACITY } else { capacity.wrapping_mul(2) };
        Self::rehash_with_table_isolate_direct_handle(isolate, table, new_capacity)
    }

    #[inline]
    pub unsafe fn ensure_growable_handle(isolate: Ptr<Isolate>, table: Handle_2<Self>) -> Handle_2<Self> {
        let capacity = table.capacity();
        if table.used_capacity() < Self::max_usable_capacity(capacity) {
            // We have room for at least one more entry, nothing to do.
            return table;
        }
        let new_capacity: u32 = if capacity == 0 { Self::INITIAL_CAPACITY } else { capacity.wrapping_mul(2) };
        Self::rehash_with_table_isolate_handle(isolate, table, new_capacity)
    }

    #[inline]
    // DCHECK_LT(entry, capacity());
    pub unsafe fn get_ctrl(&self, entry: u32) -> i8 { *self.ctrl_table().offset(entry as isize) }

    /// Sets the a control byte, taking the necessary copying of the first group
    /// into account.
    #[inline]
    pub unsafe fn set_ctrl(&self, entry: u32, h: i8) {
        let capacity = self.capacity();
        rt::dcheck!(entry < capacity);
        let ctrl = self.ctrl_table();
        *ctrl.offset(entry as isize).m() = h;
        // The ctrl table contains a copy of the first group (i.e., the group starting
        // at entry 0) after the first |capacity| entries of the ctrl table. This
        // means that the ctrl table always has size |capacity| + |GROUP_WIDTH|.
        // However, note that we may have |capacity| < |GROUP_WIDTH|. For example, if
        // capacity() == 8 and |GROUP_WIDTH| == 16, then ctrl[0] is copied to ctrl[8],
        // ctrl[1] to ctrl[9], etc. In this case, ctrl[16] to ctrl[23] remain unused,
        // which means that their values are always Ctrl::EMPTY.
        // We achieve the necessary copying without branching here using some bit
        // magic: We set {copy_entry = entry} in those cases where we don't actually
        // have to perform a copy (meaning that we just repeat the {ctrl[entry] = h}
        // from above). If we do need to do some actual copying, we set {copy_entry =
        // capacity() + entry}.

        let mask = capacity.wrapping_sub(1);
        let copy_entry = (entry.wrapping_sub(GroupSse2Impl::WIDTH as u32) & mask)
            .wrapping_add(1)
            .wrapping_add((GroupSse2Impl::WIDTH as u32).wrapping_sub(1) & mask);
        rt::dcheck!(!((entry as usize) < GroupSse2Impl::WIDTH) || copy_entry == capacity.wrapping_add(entry));
        rt::dcheck!(!(entry as usize >= GroupSse2Impl::WIDTH) || copy_entry == entry);
        *ctrl.offset(copy_entry as isize).m() = h;
    }

    #[inline]
    pub unsafe fn find_first_empty(&self, hash: u32) -> u32 {
        // See SwissNameDictionary::FindEntry for description of probing algorithm.

        let seq = Self::probe(hash, self.capacity());
        loop {
            let g = GroupSse2Impl::new(self.ctrl_table().offset(seq.offset() as isize));
            let mask = g.match_empty();
            if mask.to_bool() {
                // Note that picking the lowest bit set here means using the leftmost
                // empty bucket in the group. Here, "left" means smaller entry/bucket
                // index.
                return seq.offset_with_i32(mask.lowest_bit_set());
            }
            seq.next();
            // DCHECK_LT(seq.index(), capacity());
        }
    }

    #[inline]
    pub unsafe fn set_meta_table_field(&self, field_index: u32, value: u32) {
        // See the STATIC_ASSERTs on |MAX1_BYTE_META_TABLE_CAPACITY| and
        // |MAX2_BYTE_META_TABLE_CAPACITY| in the .cc file for an explanation of these
        // constants.
        let capacity = self.capacity();
        let meta_table = self.meta_table();
        if capacity <= Self::MAX1_BYTE_META_TABLE_CAPACITY {
            Self::set_meta_table_field_byte_array_u8(meta_table, field_index, value);
        } else if capacity <= Self::MAX2_BYTE_META_TABLE_CAPACITY {
            Self::set_meta_table_field_byte_array_u16(meta_table, field_index, value);
        } else {
            Self::set_meta_table_field_byte_array_u32(meta_table, field_index, value);
        }
    }

    #[inline]
    pub unsafe fn get_meta_table_field(&self, field_index: u32) -> u32 {
        // See the STATIC_ASSERTs on |MAX1_BYTE_META_TABLE_CAPACITY| and
        // |MAX2_BYTE_META_TABLE_CAPACITY| in the .cc file for an explanation of these
        // constants.
        let capacity = self.capacity();
        let meta_table = self.meta_table();
        if capacity <= Self::MAX1_BYTE_META_TABLE_CAPACITY {
            Self::get_meta_table_field_byte_array_u8(meta_table, field_index)
        } else if capacity <= Self::MAX2_BYTE_META_TABLE_CAPACITY {
            Self::get_meta_table_field_byte_array_u16(meta_table, field_index)
        } else {
            Self::get_meta_table_field_byte_array_u32(meta_table, field_index)
        }
    }

    #[inline]
    pub unsafe fn set_meta_table_field_byte_array_u8(meta_table: Tagged<ByteArray>, field_index: u32, value: u32) {
        // DCHECK_LE(value, std::numeric_limits<T>::max());
        // DCHECK_LT(meta_table->begin() + field_index * sizeof(T), meta_table->end());
        let raw_data = meta_table.begin();
        *raw_data.offset(field_index as isize).m() = value as u8;
    }

    #[inline]
    pub unsafe fn set_meta_table_field_byte_array_u32(meta_table: Tagged<ByteArray>, field_index: u32, value: u32) {
        // DCHECK_LE(value, std::numeric_limits<T>::max());
        // DCHECK_LT(meta_table->begin() + field_index * sizeof(T), meta_table->end());
        let raw_data = meta_table.begin().cast::<u32>();
        *raw_data.offset(field_index as isize).m() = value;
    }

    #[inline]
    pub unsafe fn set_meta_table_field_byte_array_u16(meta_table: Tagged<ByteArray>, field_index: u32, value: u32) {
        // DCHECK_LE(value, std::numeric_limits<T>::max());
        // DCHECK_LT(meta_table->begin() + field_index * sizeof(T), meta_table->end());
        let raw_data = meta_table.begin().cast::<u16>();
        *raw_data.offset(field_index as isize).m() = value as u16;
    }

    #[inline]
    pub unsafe fn get_meta_table_field_byte_array_u8(meta_table: Tagged<ByteArray>, field_index: u32) -> u32 {
        // DCHECK_LT(meta_table->begin() + field_index * sizeof(T), meta_table->end());
        let raw_data = meta_table.begin();
        *raw_data.offset(field_index as isize) as u32
    }

    #[inline]
    pub unsafe fn get_meta_table_field_byte_array_u32(meta_table: Tagged<ByteArray>, field_index: u32) -> u32 {
        // DCHECK_LT(meta_table->begin() + field_index * sizeof(T), meta_table->end());
        let raw_data = meta_table.begin().cast::<u32>();
        *raw_data.offset(field_index as isize)
    }

    #[inline]
    pub unsafe fn get_meta_table_field_byte_array_u16(meta_table: Tagged<ByteArray>, field_index: u32) -> u32 {
        // DCHECK_LT(meta_table->begin() + field_index * sizeof(T), meta_table->end());
        let raw_data = meta_table.begin().cast::<u16>();
        *raw_data.offset(field_index as isize) as u32
    }

    #[inline]
    pub unsafe fn meta_table_size_per_entry_for(capacity: u32) -> u32 {
        // DCHECK(IsValidCapacity(capacity));
        // See the STATIC_ASSERTs on |MAX1_BYTE_META_TABLE_CAPACITY| and
        // |MAX2_BYTE_META_TABLE_CAPACITY| in the .cc file for an explanation of these
        // constants.
        if capacity <= Self::MAX1_BYTE_META_TABLE_CAPACITY {
            size_of::<u8>() as u32
        } else if capacity <= Self::MAX2_BYTE_META_TABLE_CAPACITY {
            size_of::<u16>() as u32
        } else {
            size_of::<u32>() as u32
        }
    }

    #[inline]
    pub unsafe fn meta_table_size_for(capacity: u32) -> u32 {
        // DCHECK(IsValidCapacity(capacity));
        let per_entry_size = Self::meta_table_size_per_entry_for(capacity);
        // The enumeration table only needs to have as many slots as there can be
        // present + deleted entries in the hash table (= maximum load factor *
        // capactiy). Two more slots to store the number of present and deleted
        // entries.
        per_entry_size.wrapping_mul(Self::max_usable_capacity(capacity).wrapping_add(2))
    }

    #[inline]
    pub unsafe fn is_key(roots: ReadOnlyRoots, key_candidate: TaggedObject) -> bool {
        key_candidate.ne(roots.the_hole_value().base.base.base)
    }

    #[inline]
    pub unsafe fn to_key(&self, roots: ReadOnlyRoots, entry: u32, out_key: Ptr<TaggedObject>) -> bool {
        let k = self.key_at(entry);
        if !Self::is_key(roots, k) {
            return false;
        }
        *out_key.m() = k;
        true
    }

    #[inline]
    pub unsafe fn to_key_internal_index(
        &self,
        roots: ReadOnlyRoots,
        entry: InternalIndex,
        out_key: Ptr<TaggedObject>,
    ) -> bool {
        self.to_key(roots, entry.as_uint32(), out_key)
    }

    #[inline]
    pub unsafe fn add_direct_handle(
        isolate: Ptr<Isolate>,
        original_table: DirectHandle<Self>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
        entry_out: Ptr<InternalIndex>,
    ) -> DirectHandle<Self> {
        // DCHECK(original_table->FindEntry(isolate, *key).is_not_found());
        let table = Self::ensure_growable_direct_handle(isolate, original_table);
        let raw_table = table.deref();
        let nof = raw_table.number_of_elements();
        let nod = raw_table.number_of_deleted_elements();
        let new_enum_index = nof.wrapping_add(nod);
        let new_entry = raw_table.add_internal(key.deref(), value.deref_object(), details);
        raw_table.set_number_of_elements(nof.wrapping_add(1));
        raw_table.set_entry_for_enumeration_index(new_enum_index, new_entry);
        if !entry_out.is_null() {
            *entry_out.m() = InternalIndex::new(new_entry as usize);
        }
        table
    }

    #[inline]
    pub unsafe fn add_handle(
        isolate: Ptr<Isolate>,
        original_table: Handle_2<Self>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object, Handle<Object>>,
        details: PropertyDetails,
        entry_out: Ptr<InternalIndex>,
    ) -> Handle_2<Self> {
        // DCHECK(original_table->FindEntry(isolate, *key).is_not_found());
        let table = Self::ensure_growable_handle(isolate, original_table);
        let raw_table = table.deref();
        let nof = raw_table.number_of_elements();
        let nod = raw_table.number_of_deleted_elements();
        let new_enum_index = nof.wrapping_add(nod);
        let new_entry = raw_table.add_internal(key.deref(), value.deref_object(), details);
        raw_table.set_number_of_elements(nof.wrapping_add(1));
        raw_table.set_entry_for_enumeration_index(new_enum_index, new_entry);
        if !entry_out.is_null() {
            *entry_out.m() = InternalIndex::new(new_entry as usize);
        }
        table
    }

    /// Adds |key| ->  (|value|, |details|) as a new mapping to the table, which
    /// must have sufficient room. Returns the entry (= bucket) used by the new
    /// mapping. Does not update the number of present entries or the
    /// enumeration table.
    #[inline]
    pub unsafe fn add_internal(&self, key: Tagged<Name>, value: TaggedObject, details: PropertyDetails) -> u32 {
        rt::dcheck!(is_unique_name_name(key));
        rt::dcheck!(self.used_capacity() <= Self::max_usable_capacity(self.capacity()));
        let hash = key.hash();
        // For now we don't reuse deleted buckets (due to enumeration table
        // complications), which is why we only look for empty buckets here, not
        // deleted ones.
        let target = self.find_first_empty(hash);
        self.set_ctrl(target, h2(hash));
        self.set_key(target, TaggedObject::from_tagged_impl(key.base.base));
        self.value_at_put(target, value);
        self.details_at_put(target, details);
        // Note that we do not update the number of elements or the enumeration table
        // in this function.

        target
    }

    pub unsafe fn initialize<IsolateT: Copy>(
        &self,
        isolate: Ptr<IsolateT>,
        meta_table: Tagged<ByteArray>,
        capacity: u32,
    ) where
        ReadOnlyRoots: New<IsolateT>,
    {
        // DCHECK(IsValidCapacity(capacity));
        let roots = <ReadOnlyRoots as New<IsolateT>>::new(isolate);
        self.set_capacity(capacity);
        self.set_hash(PropertyArray::NO_HASH_SENTINEL);
        rt::memset(self.ctrl_table().cast::<rt::c_void>(), EMPTY as i32, Self::ctrl_table_size(capacity) as usize);
        if capacity > 0 {
            memset_tagged_slot_base(
                self.raw_field(Self::data_table_start_offset() as i32).base,
                TaggedUnion::from_tagged_read_only(roots.the_hole_value()),
                capacity.wrapping_mul(Self::DATA_TABLE_ENTRY_COUNT) as usize,
            );
        }
        self.set_meta_table(meta_table, WriteBarrierMode::UPDATE_WRITE_BARRIER);
        self.set_number_of_elements(0);
        self.set_number_of_deleted_elements(0);
        // We leave the enumeration table PropertyDetails table and uninitialized.
    }

    /// TODO(v8::11388) Copying all data into a std::vector and then re-adding into
    /// the table doesn't seem like a good algorithm. Abseil's Swiss Tables come with
    /// a clever algorithm for re-hashing in place: It first changes the control
    /// table, effectively changing the roles of full, empty and deleted buckets. It
    /// then moves each entry to its new bucket by swapping entries (see
    /// drop_deletes_without_resize in Abseil's raw_hash_set.h). This algorithm could
    /// generally adapted to work on our insertion order preserving implementation,
    /// too. However, it would require a mapping from hash table buckets back to
    /// enumeration indices. This could either be be created in this function
    /// (requiring a vector with capacity() entries and a separate pass over the
    /// enumeration table) or by creating this backwards mapping ahead of time and
    /// storing it somewhere in the main table or the meta table, for those
    /// SwissNameDictionaries that we know will be in-place rehashed, most notably
    /// those stored in the snapshot.
    pub unsafe fn rehash<IsolateT: Copy>(&self, isolate: Ptr<IsolateT>)
    where
        VectorConstructTransaction<
            RehashEntry<IsolateT>,
            allocator<RehashEntry<IsolateT>>,
            vector<RehashEntry<IsolateT>, allocator<RehashEntry<IsolateT>>>,
        >: rt::Destroy,
        vector<RehashEntry<IsolateT>, allocator<RehashEntry<IsolateT>>>: rt::Destroy,
        ReadOnlyRoots: New<IsolateT>,
    {
        if self.capacity() == 0 {
            return;
        }
        let dummy = RehashEntry::<IsolateT> {
            key: <Tagged<Name>>::new(),
            value: TaggedObject::new(),
            details: PropertyDetails::empty(PropertyCellType::NO_CELL),
            _of: PhantomData,
        };
        rt::scoped!(
            vector<RehashEntry<IsolateT>, allocator<RehashEntry<IsolateT>>>,
            data = vector::with_n_and_value_3(self.number_of_elements() as usize, dummy.p())
        );
        let roots = <ReadOnlyRoots as New<IsolateT>>::new(isolate);
        let mut data_index: u32 = 0;
        let mut enum_index: u32 = 0;
        while enum_index < self.used_capacity() {
            'next: {
                let entry = self.entry_for_enumeration_index(enum_index);
                let mut key = TaggedObject::new();
                if !self.to_key(roots, entry, key.p()) {
                    break 'next;
                }
                let mut t = RehashEntry::<IsolateT> {
                    key: cast::<Name, Object, _, Tagged<Name>>(key),
                    value: self.value_at_raw(entry),
                    details: self.details_at(entry),
                    _of: PhantomData,
                };
                data.index_mut(data_index as usize).assign_move(t.p());
                data_index = data_index.wrapping_add(1);
            }
            enum_index += 1;
        }
        self.initialize(isolate, self.meta_table(), self.capacity());
        let mut new_enum_index: u32 = 0;
        self.set_number_of_elements(data.size() as u32);
        for e in rt::each(data.begin_mut().__i, data.end_mut().__i) {
            let new_entry = self.add_internal(e.key, e.value, e.details);
            // TODO(v8::11388) Investigate ways of hoisting the branching needed to
            // select the correct meta table entry size (based on the capacity of the
            // table) out of the loop.
            self.set_entry_for_enumeration_index(new_enum_index, new_entry);
            new_enum_index = new_enum_index.wrapping_add(1);
        }
    }
}

impl IndexIterator {
    #[inline]
    pub unsafe fn new(dict: DirectHandle<SwissNameDictionary>, start: u32) -> Self {
        let mut this = Self { used_capacity: 0, enum_index: start, dict_bytes: [0; 8] };
        *this.dict().m() = dict;
        if dict.is_null() {
            this.used_capacity = 0;
        } else {
            this.used_capacity = dict.used_capacity();
        }
        this
    }

    #[inline]
    pub unsafe fn inc(&self) -> Ptr<Self> {
        rt::dcheck!(self.enum_index < self.used_capacity);
        self.m().enum_index = self.enum_index.wrapping_add(1);
        self.p()
    }

    #[inline]
    // DCHECK_LE(enum_index, used_capacity);
    // DCHECK_LE(b.enum_index, used_capacity);
    // DCHECK(dict.equals(b.dict));
    pub unsafe fn eq(self, b: Self) -> bool { self.enum_index == b.enum_index }

    #[inline]
    pub unsafe fn ne(self, b: Self) -> bool { !self.eq(b) }

    #[inline]
    pub unsafe fn deref(&self) -> InternalIndex {
        rt::dcheck!(self.enum_index <= self.used_capacity);
        if self.enum_index == self.used_capacity {
            return InternalIndex::not_found();
        }
        InternalIndex::new(self.dict().entry_for_enumeration_index(self.enum_index) as usize)
    }
}

impl IndexIterable {
    #[inline]
    pub unsafe fn new(dict: DirectHandle<SwissNameDictionary>) -> Self {
        let this = Self { dict_bytes: [0; 8] };
        *this.dict().m() = dict;
        this
    }

    #[inline]
    pub unsafe fn begin(&self) -> IndexIterator { IndexIterator::new(self.dict().read_unaligned(), 0) }

    #[inline]
    pub unsafe fn end(&self) -> IndexIterator {
        if (*self.dict()).is_null() {
            IndexIterator::new(self.dict().read_unaligned(), 0)
        } else {
            IndexIterator::new(self.dict().read_unaligned(), self.dict().used_capacity())
        }
    }
}

impl SwissNameDictionary {
    #[inline]
    pub unsafe fn iterate_entries_ordered(&self) -> IndexIterable {
        // If we are supposed to iterate the empty dictionary (which is non-writable),
        // we have no simple way to get the isolate, which we would need to create a
        // handle.
        // TODO(emrich): Consider always using roots.empty_swiss_dictionary()
        // in the condition once this function gets Isolate as a parameter in order to
        // avoid empty dict checks.
        if self.capacity() == 0 {
            return IndexIterable::new(DirectHandle::null());
        }
        let isolate = Isolate::Current();
        rt::dcheck!(
            isolate == Heap::from_writable_heap_object(TaggedHeapObject::from_heap_object(self.p().cast())).isolate()
        );
        IndexIterable::new(direct_handle_tagged(Tagged::from_ptr(self.p()), isolate))
    }

    #[inline]
    pub unsafe fn iterate_entries(&self) -> IndexIterable { self.iterate_entries_ordered() }

    #[inline]
    pub unsafe fn set_hash(&self, hash: i32) { self.m().hash = hash as u32; }

    #[inline]
    pub unsafe fn hash(&self) -> i32 { self.hash as i32 }

    #[inline]
    pub unsafe fn prefix_offset() -> u32 { size_of::<HeapObject>() as u32 }

    #[inline]
    pub unsafe fn capacity_offset() -> u32 { Self::prefix_offset().wrapping_add(size_of::<u32>() as u32) }

    #[inline]
    pub unsafe fn meta_table_pointer_offset() -> u32 { Self::capacity_offset().wrapping_add(size_of::<u32>() as u32) }

    #[inline]
    pub unsafe fn data_table_start_offset() -> u32 {
        Self::meta_table_pointer_offset().wrapping_add(TAGGED_SIZE as u32)
    }

    #[inline]
    pub unsafe fn data_table_end_offset(capacity: u32) -> u32 { Self::ctrl_table_start_offset(capacity) }

    #[inline]
    pub unsafe fn ctrl_table_start_offset(capacity: u32) -> u32 {
        Self::data_table_start_offset().wrapping_add(Self::data_table_size(capacity))
    }

    #[inline]
    pub unsafe fn property_details_table_start_offset(capacity: u32) -> u32 {
        Self::ctrl_table_start_offset(capacity).wrapping_add(Self::ctrl_table_size(capacity))
    }

    /// The maximum allowed capacity for any SwissNameDictionary.
    #[inline]
    pub unsafe fn max_capacity() -> u32 {
        // Size for present and deleted element count at max capacity:
        // size of data table entries:
        // ctrl table entry size:
        // PropertyDetails table entry size:
        // Enumeration table entry size at maximum capacity:
        let result: u32 = 38347920;
        const {
            assert!(
                Smi::MAX_VALUE as u32
                    >= (MAX_FIXED_ARRAY_CAPACITY * TAGGED_SIZE as u32
                        - ((((size_of::<HeapObject>() as u32 as usize + size_of::<u32>()) as u32 as usize
                            + size_of::<u32>()) as u32
                            + TAGGED_SIZE as u32
                            + offset_of!(ByteArray, flexible_array_member_data) as u32)
                            as usize
                            + 2 * size_of::<u32>()) as u32)
                        / (Self::DATA_TABLE_ENTRY_COUNT * TAGGED_SIZE as u32
                            + ONE_BYTE_SIZE as u32
                            + ONE_BYTE_SIZE as u32)
                            .wrapping_add(size_of::<u32>() as u32)
            )
        };
        result
    }

    #[inline]
    pub unsafe fn is_full(c: i8) -> bool {
        const { assert!((EMPTY as i32) < 0) };
        const { assert!((DELETED as i32) < 0) };
        const { assert!((SENTINEL as i32) < 0) };
        c >= 0
    }

    #[inline]
    pub unsafe fn probe(hash: u32, capacity: u32) -> ProbeSequence {
        // If |capacity| is 0, we must produce 1 here, such that the - 1 below
        // yields 0, which is the correct modulo mask for a table of capacity 0.
        let non_zero_capacity = capacity | (capacity == 0) as u32;
        ProbeSequence::new(h1(hash), non_zero_capacity.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn meta_table(&self) -> Tagged<ByteArray> { self.meta_table.load() }

    #[inline]
    pub unsafe fn set_meta_table(&self, value: Tagged<ByteArray>, mode: WriteBarrierMode) {
        // DCHECK_GE(value->ulength().value(), static_cast<uint32_t>(META_TABLE_ENUMERATION_DATA_START_INDEX));
        self.meta_table.store(self.p().cast(), value, mode);
    }

    // Only including the -inl.h file directly makes the linter complain.

    pub unsafe fn delete_entry_direct_handle(
        isolate: Ptr<Isolate>,
        table: DirectHandle<Self>,
        entry: InternalIndex,
    ) -> DirectHandle<Self> {
        // get_ctrl() does the bounds check.
        // DCHECK(is_full(table->get_ctrl(entry.as_uint32())));
        let i = entry.as_uint32();
        table.set_ctrl(i, DELETED);
        table.clear_data_table_entry(isolate, i);
        // We leave the PropertyDetails unchanged because they are not relevant for
        // GC.

        let nof = table.number_of_elements();
        table.set_number_of_elements(nof.wrapping_sub(1));
        let nod = table.number_of_deleted_elements();
        table.set_number_of_deleted_elements(nod.wrapping_add(1));
        // TODO(v8:11388) Abseil's flat_hash_map doesn't shrink on deletion, but may
        // decide on addition to do an in-place rehash to remove deleted elements. We
        // shrink on deletion here to follow what NameDictionary and
        // OrderedNameDictionary do. We should investigate which approach works
        // better.
        Self::shrink_direct_handle(isolate, table)
    }

    pub unsafe fn delete_entry_handle(
        isolate: Ptr<Isolate>,
        table: Handle_2<Self>,
        entry: InternalIndex,
    ) -> Handle_2<Self> {
        // get_ctrl() does the bounds check.
        // DCHECK(is_full(table->get_ctrl(entry.as_uint32())));
        let i = entry.as_uint32();
        table.set_ctrl(i, DELETED);
        table.clear_data_table_entry(isolate, i);
        // We leave the PropertyDetails unchanged because they are not relevant for
        // GC.

        let nof = table.number_of_elements();
        table.set_number_of_elements(nof.wrapping_sub(1));
        let nod = table.number_of_deleted_elements();
        table.set_number_of_deleted_elements(nod.wrapping_add(1));
        // TODO(v8:11388) Abseil's flat_hash_map doesn't shrink on deletion, but may
        // decide on addition to do an in-place rehash to remove deleted elements. We
        // shrink on deletion here to follow what NameDictionary and
        // OrderedNameDictionary do. We should investigate which approach works
        // better.
        Self::shrink_handle(isolate, table)
    }

    pub unsafe fn rehash_with_table_isolate_direct_handle(
        isolate: Ptr<Isolate>,
        table: DirectHandle<Self>,
        new_capacity: u32,
    ) -> DirectHandle<Self> {
        // DCHECK(IsValidCapacity(new_capacity));
        // DCHECK_LE(table->NumberOfElements(), max_usable_capacity(new_capacity));
        let roots = ReadOnlyRoots::from_isolate(isolate);
        let new_table =
            <DirectHandle<Self>>::from_handle(isolate.factory().new_swiss_name_dictionary_with_capacity::<Isolate>(
                new_capacity,
                if HeapLayout::in_young_generation_heap_object(table.deref().base) {
                    AllocationType::Young
                } else {
                    AllocationType::Old
                },
            ));
        let mut new_enum_index: u32 = 0;
        new_table.set_number_of_elements(table.number_of_elements());
        let mut enum_index: u32 = 0;
        while enum_index < table.used_capacity() {
            let entry = table.entry_for_enumeration_index(enum_index);
            let mut key = TaggedObject::new();
            if table.to_key(roots, entry, key.p()) {
                let value = table.value_at_raw(entry);
                let details = table.details_at(entry);
                let new_entry = new_table.add_internal(cast::<Name, Object, _, _>(key), value, details);
                // TODO(v8::11388) Investigate ways of hoisting the branching needed to
                // select the correct meta table entry size (based on the capacity of the
                // table) out of the loop.
                new_table.set_entry_for_enumeration_index(new_enum_index, new_entry);
                new_enum_index = new_enum_index.wrapping_add(1);
            }
            enum_index += 1;
        }
        new_table.set_hash(table.hash());
        new_table
    }

    pub unsafe fn rehash_with_table_isolate_handle(
        isolate: Ptr<Isolate>,
        table: Handle_2<Self>,
        new_capacity: u32,
    ) -> Handle_2<Self> {
        // DCHECK(IsValidCapacity(new_capacity));
        // DCHECK_LE(table->NumberOfElements(), max_usable_capacity(new_capacity));
        let roots = ReadOnlyRoots::from_isolate(isolate);
        let new_table = isolate.factory().new_swiss_name_dictionary_with_capacity::<Isolate>(
            new_capacity,
            if HeapLayout::in_young_generation_heap_object(table.deref().base) {
                AllocationType::Young
            } else {
                AllocationType::Old
            },
        );
        let mut new_enum_index: u32 = 0;
        new_table.set_number_of_elements(table.number_of_elements());
        let mut enum_index: u32 = 0;
        while enum_index < table.used_capacity() {
            let entry = table.entry_for_enumeration_index(enum_index);
            let mut key = TaggedObject::new();
            if table.to_key(roots, entry, key.p()) {
                let value = table.value_at_raw(entry);
                let details = table.details_at(entry);
                let new_entry = new_table.add_internal(cast::<Name, Object, _, _>(key), value, details);
                // TODO(v8::11388) Investigate ways of hoisting the branching needed to
                // select the correct meta table entry size (based on the capacity of the
                // table) out of the loop.
                new_table.set_entry_for_enumeration_index(new_enum_index, new_entry);
                new_enum_index = new_enum_index.wrapping_add(1);
            }
            enum_index += 1;
        }
        new_table.set_hash(table.hash());
        new_table
    }

    pub unsafe fn rehash_with_table_local_isolate_direct_handle(
        isolate: Ptr<LocalIsolate>,
        table: DirectHandle<Self>,
        new_capacity: u32,
    ) -> DirectHandle<Self> {
        // DCHECK(IsValidCapacity(new_capacity));
        // DCHECK_LE(table->NumberOfElements(), max_usable_capacity(new_capacity));
        let roots = ReadOnlyRoots::from_local_isolate(isolate);
        let new_table = <DirectHandle<Self>>::from_handle(
            isolate.factory().new_swiss_name_dictionary_with_capacity::<LocalIsolate>(
                new_capacity,
                if HeapLayout::in_young_generation_heap_object(table.deref().base) {
                    AllocationType::Young
                } else {
                    AllocationType::Old
                },
            ),
        );
        let mut new_enum_index: u32 = 0;
        new_table.set_number_of_elements(table.number_of_elements());
        let mut enum_index: u32 = 0;
        while enum_index < table.used_capacity() {
            let entry = table.entry_for_enumeration_index(enum_index);
            let mut key = TaggedObject::new();
            if table.to_key(roots, entry, key.p()) {
                let value = table.value_at_raw(entry);
                let details = table.details_at(entry);
                let new_entry = new_table.add_internal(cast::<Name, Object, _, _>(key), value, details);
                // TODO(v8::11388) Investigate ways of hoisting the branching needed to
                // select the correct meta table entry size (based on the capacity of the
                // table) out of the loop.
                new_table.set_entry_for_enumeration_index(new_enum_index, new_entry);
                new_enum_index = new_enum_index.wrapping_add(1);
            }
            enum_index += 1;
        }
        new_table.set_hash(table.hash());
        new_table
    }

    pub unsafe fn rehash_with_table_local_isolate_handle(
        isolate: Ptr<LocalIsolate>,
        table: Handle_2<Self>,
        new_capacity: u32,
    ) -> Handle_2<Self> {
        // DCHECK(IsValidCapacity(new_capacity));
        // DCHECK_LE(table->NumberOfElements(), max_usable_capacity(new_capacity));
        let roots = ReadOnlyRoots::from_local_isolate(isolate);
        let new_table = isolate.factory().new_swiss_name_dictionary_with_capacity::<LocalIsolate>(
            new_capacity,
            if HeapLayout::in_young_generation_heap_object(table.deref().base) {
                AllocationType::Young
            } else {
                AllocationType::Old
            },
        );
        let mut new_enum_index: u32 = 0;
        new_table.set_number_of_elements(table.number_of_elements());
        let mut enum_index: u32 = 0;
        while enum_index < table.used_capacity() {
            let entry = table.entry_for_enumeration_index(enum_index);
            let mut key = TaggedObject::new();
            if table.to_key(roots, entry, key.p()) {
                let value = table.value_at_raw(entry);
                let details = table.details_at(entry);
                let new_entry = new_table.add_internal(cast::<Name, Object, _, _>(key), value, details);
                // TODO(v8::11388) Investigate ways of hoisting the branching needed to
                // select the correct meta table entry size (based on the capacity of the
                // table) out of the loop.
                new_table.set_entry_for_enumeration_index(new_enum_index, new_entry);
                new_enum_index = new_enum_index.wrapping_add(1);
            }
            enum_index += 1;
        }
        new_table.set_hash(table.hash());
        new_table
    }

    /// Strict in the sense that it checks that all used/initialized memory in
    /// |this| and |other| is the same. The only exceptions are the meta table
    /// pointer (which must differ  between the two tables) and PropertyDetails of
    /// deleted entries (which reside in initialized memory, but are not compared).
    pub unsafe fn equals_for_testing(&self, other: Tagged<Self>) -> bool {
        if self.capacity() != other.capacity()
            || self.number_of_elements() != other.number_of_elements()
            || self.number_of_deleted_elements() != other.number_of_deleted_elements()
            || self.hash() != other.hash()
        {
            return false;
        }
        for i in 0..self.capacity().wrapping_add(Self::GROUP_WIDTH) {
            if *self.ctrl_table().offset(i as isize) != *other.ctrl_table().offset(i as isize) {
                return false;
            }
        }
        let mut i: u32 = 0;
        while i < self.capacity() {
            if self.key_at(i).ne(other.key_at(i).base) || self.value_at_raw(i).ne(other.value_at_raw(i).base) {
                return false;
            }
            if Self::is_full(self.get_ctrl(i)) {
                if self.details_at(i).ne(other.details_at(i)) {
                    return false;
                }
            }
            i += 1;
        }
        for i in 0..self.used_capacity() {
            if self.entry_for_enumeration_index(i) != other.entry_for_enumeration_index(i) {
                return false;
            }
        }
        true
    }

    pub unsafe fn shallow_copy(isolate: Ptr<Isolate>, table: DirectHandle<Self>) -> DirectHandle<Self> {
        // TODO(v8:11388) Consider doing some cleanup during copying: For example, we
        // could turn DELETED into kEmpty in certain situations. But this would
        // require tidying up the enumeration table in a similar fashion as would be
        // required when trying to reuse deleted entries.

        if table.capacity() == 0 {
            return table;
        }
        let capacity = table.capacity();
        let used_capacity = table.used_capacity();
        let new_table =
            <DirectHandle<Self>>::from_handle(isolate.factory().new_swiss_name_dictionary_with_capacity::<Isolate>(
                capacity,
                if HeapLayout::in_young_generation_heap_object(table.deref().base) {
                    AllocationType::Young
                } else {
                    AllocationType::Old
                },
            ));
        new_table.set_hash(table.hash());
        let no_gc = DisallowGarbageCollection::new();
        rt::object!(WriteBarrierModeScope, mut mode = new_table.get_write_barrier_mode(no_gc));
        if matches!(mode.deref(), WriteBarrierMode::SKIP_WRITE_BARRIER_SCOPE) {
            // Copy data table and ctrl table, which are stored next to each other.
            let original_start =
                Ptr::new(table.field_address(Self::data_table_start_offset() as usize) as *mut rt::c_void);
            let new_table_start =
                Ptr::new(new_table.field_address(Self::data_table_start_offset() as usize) as *mut rt::c_void);
            let bytes_to_copy = Self::data_table_size(capacity).wrapping_add(Self::ctrl_table_size(capacity)) as usize;
            rt::dcheck!(Self::data_table_end_offset(capacity) == Self::ctrl_table_start_offset(capacity));
            mem_copy(new_table_start, original_start, bytes_to_copy);
        } else {
            rt::dcheck!(matches!(mode.deref(), WriteBarrierMode::UPDATE_WRITE_BARRIER));
            // We may have to trigger write barriers when copying the data table.
            for i in 0..capacity {
                let key = table.key_at(i);
                let value = table.value_at_raw(i);
                // Cannot use SetKey/ValueAtPut because they don't accept the hole as data
                // to store.
                new_table.store_to_data_table(i, Self::DATA_TABLE_KEY_ENTRY_INDEX, key);
                new_table.store_to_data_table(i, Self::DATA_TABLE_VALUE_ENTRY_INDEX, value);
            }
            let original_ctrl_table = table.ctrl_table().cast::<rt::c_void>();
            let new_ctrl_table = new_table.ctrl_table().cast::<rt::c_void>();
            mem_copy(new_ctrl_table, original_ctrl_table, Self::ctrl_table_size(capacity) as usize);
        }
        // PropertyDetails table may contain uninitialized data for unused slots.
        for i in 0..capacity {
            if Self::is_full(table.get_ctrl(i)) {
                new_table.details_at_put(i, table.details_at(i));
            }
        }
        // Meta table is only initialized for the first 2 + used_capacity() entries,
        // where size of each entry depends on table capacity.
        let size_per_meta_table_entry = Self::meta_table_size_per_entry_for(capacity);
        let meta_table_used_bytes: u32 = 2u32.wrapping_add(used_capacity).wrapping_mul(size_per_meta_table_entry);
        mem_copy(
            new_table.meta_table().begin().cast(),
            table.meta_table().begin().cast(),
            meta_table_used_bytes as usize,
        );
        new_table
    }

    pub unsafe fn shrink_direct_handle(isolate: Ptr<Isolate>, table: DirectHandle<Self>) -> DirectHandle<Self> {
        // TODO(v8:11388) We're using the same logic to decide whether or not to
        // shrink as OrderedNameDictionary and NameDictionary here. We should compare
        // this with the logic used by Abseil's flat_hash_map, which has a heuristic
        // for triggering an (in-place) rehash on addition, but never shrinks the
        // table. Abseil's heuristic doesn't take the number of deleted elements into
        // account, because it doesn't track that.

        let nof = table.number_of_elements();
        let capacity = table.capacity();
        if nof >= capacity >> 2 {
            return table;
        }
        let new_capacity = (capacity / 2).max(Self::INITIAL_CAPACITY);
        Self::rehash_with_table_isolate_direct_handle(isolate, table, new_capacity)
    }

    pub unsafe fn shrink_handle(isolate: Ptr<Isolate>, table: Handle_2<Self>) -> Handle_2<Self> {
        // TODO(v8:11388) We're using the same logic to decide whether or not to
        // shrink as OrderedNameDictionary and NameDictionary here. We should compare
        // this with the logic used by Abseil's flat_hash_map, which has a heuristic
        // for triggering an (in-place) rehash on addition, but never shrinks the
        // table. Abseil's heuristic doesn't take the number of deleted elements into
        // account, because it doesn't track that.

        let nof = table.number_of_elements();
        let capacity = table.capacity();
        if nof >= capacity >> 2 {
            return table;
        }
        let new_capacity = (capacity / 2).max(Self::INITIAL_CAPACITY);
        Self::rehash_with_table_isolate_handle(isolate, table, new_capacity)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RehashEntry<IsolateT> {
    pub key: Tagged<Name>,
    pub value: TaggedObject,
    pub details: PropertyDetails,
    pub _of: PhantomData<IsolateT>,
}

impl<IsolateT: Copy> RehashEntry<IsolateT> {
    #[inline]
    pub unsafe fn assign_move(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.m().key = other.key;
        self.m().value = other.value;
        self.m().details = other.details;
        self.p()
    }
}

impl SwissNameDictionary {
    /// TODO(emrich,v8:11388): This is almost an identical copy of
    /// HashTable<..>::number_of_enumerable_properties. Consolidate both versions
    /// elsewhere (e.g., hash-table-utils)?
    pub unsafe fn number_of_enumerable_properties(&self) -> i32 {
        let roots = get_read_only_roots();
        let mut result: i32 = 0;
        let range = self.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let mut k = TaggedObject::new();
                if !self.to_key_internal_index(roots, i, k.p()) {
                    break 'next;
                }
                if Object::filter_key(k, ENUMERABLE_STRINGS) {
                    break 'next;
                }
                let details = self.details_at_internal_index(i);
                let attr = details.attributes();
                if (attr & ONLY_ENUMERABLE) == 0 {
                    result = result.wrapping_add(1);
                }
            }
            begin.inc();
        }
        result
    }

    /// TODO(emrich, v8:11388): This is almost an identical copy of
    /// Dictionary<..>::slow_reverse_lookup. Consolidate both versions elsewhere (e.g.,
    /// hash-table-utils)?
    pub unsafe fn slow_reverse_lookup(&self, isolate: Ptr<Isolate>, value: TaggedObject) -> TaggedObject {
        let roots = ReadOnlyRoots::from_isolate(isolate);
        let range = self.iterate_entries();
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            'next: {
                let i = begin.deref();
                let mut k = TaggedObject::new();
                if !self.to_key_internal_index(roots, i, k.p()) {
                    break 'next;
                }
                let e = self.value_at(i);
                if e.eq(value.base) {
                    return k;
                }
            }
            begin.inc();
        }
        TaggedObject::from_tagged_impl(roots.undefined_value().base.base.base)
    }
}

// The largest value we ever have to store in the enumeration table is
// capacity() - 1. The largest value we ever have to store for the present or
// deleted element count is max_usable_capacity(capacity()). All data in the
// meta table is unsigned. Using this, we verify the values of the constants
// |MAX1_BYTE_META_TABLE_CAPACITY| and |MAX2_BYTE_META_TABLE_CAPACITY|.
const _: () = assert!(SwissNameDictionary::MAX1_BYTE_META_TABLE_CAPACITY - 1 <= u8::MAX as u32);

const _: () = assert!(SwissNameDictionary::MAX2_BYTE_META_TABLE_CAPACITY - 1 <= u16::MAX as u32);

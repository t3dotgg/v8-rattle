// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/swiss-name-dictionary-inl.h, src/objects/swiss-name-dictionary.cc, src/objects/swiss-name-dictionary.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__bit::bit_ceil::bit_ceil_u32;
use crate::lib::__vector::vector::{__Cr_vector_Entry_489b9, __Cr_vector_Entry_ee66f};
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{allocation_type, kOneByteSize, kSwissNameDictionaryInitialCapacity, kTaggedSize};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle, internal_direct_handle_T_Isolate_ptr_140_6c2a3};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::objects::casting::internal_Cast_Tagged_Object_SourceLocation_520_19179;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::fixed_primitive_array::{ByteArray, PrimitiveArrayBase};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER_SCOPE, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{ENUMERABLE_STRINGS, ONLY_ENUMERABLE, PropertyDetails, property_cell_type};
use crate::src::objects::slots::MemsetTagged_T;
use crate::src::objects::swiss_hash_table_helpers::{
    BitMask, GroupSse2Impl, H1, H2, ProbeSequence_16, kDeleted, kEmpty, kSentinel, op_ne,
};
use crate::src::objects::tagged::{Tagged_MaybeObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots};
use crate::src::utils::memcopy::MemCopy;

impl SwissNameDictionary {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    /// Use |set_ctrl| for modifications whenever possible, since that function
    /// correctly maintains the copy of the first group at the end of the ctrl
    /// table.
    #[inline]
    pub unsafe fn CtrlTable(this: *mut Self) -> *mut i8 {
        HeapObject::field_address(this as *const HeapObject, Self::CtrlTableStartOffset(Self::Capacity(this)) as usize)
            as *mut i8
    }

    /// Returns table of byte-encoded PropertyDetails (without enumeration index
    /// stored in PropertyDetails).
    #[inline]
    pub unsafe fn PropertyDetailsTable(this: *mut Self) -> *mut u8 {
        HeapObject::field_address(
            this as *const HeapObject,
            Self::PropertyDetailsTableStartOffset(Self::Capacity(this)) as usize,
        ) as *mut u8
    }

    #[inline]
    pub unsafe fn Capacity(this: *mut Self) -> u32 { (*this).capacity_ }

    #[inline]
    pub unsafe fn SetCapacity(this: *mut Self, capacity: u32) { (*this).capacity_ = capacity; }

    #[inline]
    pub unsafe fn NumberOfElements(this: *mut Self) -> u32 {
        Self::GetMetaTableField(this, Self::kMetaTableElementCountFieldIndex)
    }

    #[inline]
    pub unsafe fn NumberOfDeletedElements(this: *mut Self) -> u32 {
        Self::GetMetaTableField(this, Self::kMetaTableDeletedElementCountFieldIndex)
    }

    #[inline]
    pub unsafe fn SetNumberOfElements(this: *mut Self, elements: u32) {
        Self::SetMetaTableField(this, Self::kMetaTableElementCountFieldIndex, elements);
    }

    #[inline]
    pub unsafe fn SetNumberOfDeletedElements(this: *mut Self, deleted_elements: u32) {
        Self::SetMetaTableField(this, Self::kMetaTableDeletedElementCountFieldIndex, deleted_elements);
    }

    #[inline]
    pub unsafe fn UsedCapacity(this: *mut Self) -> u32 {
        Self::NumberOfElements(this).wrapping_add(Self::NumberOfDeletedElements(this))
    }

    #[inline]
    pub unsafe fn DataTableSize(capacity: u32) -> u32 {
        capacity.wrapping_mul(kTaggedSize as u32).wrapping_mul(Self::kDataTableEntryCount)
    }

    #[inline]
    pub unsafe fn CtrlTableSize(capacity: u32) -> u32 {
        // Doing + |kGroupWidth| due to the copy of first group at the end of control
        // table.
        capacity.wrapping_add(Self::kGroupWidth) * kOneByteSize as u32
    }

    /// Returns total size in bytes required for a table of given capacity.
    #[inline]
    pub unsafe fn SizeFor(capacity: u32) -> u32 {
        Self::PropertyDetailsTableStartOffset(capacity).wrapping_add(capacity)
    }

    /// Given a capacity, how much of it can we fill before resizing?
    /// We use 7/8th as maximum load factor for non-special cases.
    /// For 16-wide groups, that gives an average of two empty slots per group.
    /// Similar to Abseil's CapacityToGrowth.
    /// static
    #[inline]
    pub unsafe fn MaxUsableCapacity(capacity: u32) -> u32 {
        if GroupSse2Impl::kWidth == 8 && capacity == 4 {
            // If the group size is 16 we can fully utilize capacity 4: There will be
            // enough kEmpty entries in the ctrl table.
            return 3;
        }
        capacity.wrapping_sub(capacity / 8)
    }

    /// Returns |at_least_space_for| * 8/7 for non-special cases. Similar to Abseil's
    /// GrowthToLowerboundCapacity.
    /// static
    #[inline]
    pub unsafe fn CapacityFor(at_least_space_for: u32) -> u32 {
        if at_least_space_for <= 4 {
            if at_least_space_for == 0 {
                return 0;
            } else if at_least_space_for < 4 {
                return 4;
            } else if Self::kGroupWidth == 16 {
                return 4;
            } else if Self::kGroupWidth == 8 {
                return 8;
            }
        }
        let non_normalized = at_least_space_for.wrapping_add(at_least_space_for / 7);
        bit_ceil_u32(non_normalized)
    }

    /// For the given enumeration index, returns the entry (= bucket of the Swiss
    /// Table) containing the data for the mapping with that enumeration index.
    /// The returned bucket may be deleted.
    #[inline]
    pub unsafe fn EntryForEnumerationIndex(this: *mut Self, enumeration_index: u32) -> u32 {
        Self::GetMetaTableField(this, Self::kMetaTableEnumerationDataStartIndex.wrapping_add(enumeration_index))
    }

    /// Sets that the entry with the given |enumeration_index| is stored at the
    /// given bucket of the data table.
    #[inline]
    pub unsafe fn SetEntryForEnumerationIndex(this: *mut Self, enumeration_index: u32, entry: u32) {
        Self::SetMetaTableField(this, Self::kMetaTableEnumerationDataStartIndex.wrapping_add(enumeration_index), entry);
    }

    #[inline]
    pub unsafe fn FindEntry_Isolate(this: *mut Self, isolate: *mut Isolate, key: Tagged_Object) -> InternalIndex {
        let name = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(key, SourceLocation::CurrentIfDebug());
        let hash = Name::hash(name.op_arrow());
        // We probe the hash table in groups of |kGroupWidth| buckets. One bucket
        // corresponds to a 1-byte entry in the control table.
        // Each group can be uniquely identified by the index of its first bucket,
        // which must be a value between 0 (inclusive) and Capacity() (exclusive).
        // Note that logically, groups wrap around after index Capacity() - 1. This
        // means that probing the group starting at, for example, index Capacity() - 1
        // means probing CtrlTable()[Capacity() - 1] followed by CtrlTable()[0] to
        // CtrlTable()[6], assuming a group width of 8. However, in memory, this is
        // achieved by maintaining an additional |kGroupWidth| bytes after the first
        // Capacity() entries of the control table. These contain a copy of the first
        // max(Capacity(), kGroupWidth) entries of the control table. If Capacity() <
        // |kGroupWidth|, then the remaining |kGroupWidth| - Capacity() control bytes
        // are left as |kEmpty|.
        // This means that actually, probing the group starting
        // at index Capacity() - 1 is achieved by probing CtrlTable()[Capacity() - 1],
        // followed by CtrlTable()[Capacity()] to CtrlTable()[Capacity() + 7].

        let ctrl = Self::CtrlTable(this);
        let mut seq = Self::probe(hash, Self::Capacity(this));
        // At this point, seq.offset() denotes the index of the first bucket in the
        // first group to probe. Note that this doesn't have to be divisible by
        // |kGroupWidth|, but can have any value between 0 (inclusive) and Capacity()
        // (exclusive).
        loop {
            let g = GroupSse2Impl::new(ctrl.offset(seq.offset() as isize));
            let range_1 = g.Match(H2(hash) as u8);
            let mut begin_1 = range_1.begin();
            let end_1 = range_1.swiss_table_end_const_335d4();
            while op_ne(begin_1, end_1) {
                let i = begin_1.swiss_table_op_deref_const_b9213();
                let candidate_entry = seq.offset_i32(i);
                let candidate_key = Self::KeyAt(this, candidate_entry);
                // This key matching is SwissNameDictionary specific!
                if candidate_key.base.op_eq::<1>(key.base) {
                    return InternalIndex::new(candidate_entry as usize);
                }
                <BitMask<u32, 16>>::swiss_table_op_inc_5c417(&raw mut begin_1);
            }
            if g.MatchEmpty().swiss_table_to_bool_const_34caa() {
                return InternalIndex::NotFound();
            }
            // The following selects the next group to probe. Note that seq.offset()
            // always advances by a multiple of |kGroupWidth|, modulo Capacity(). This
            // is done in a way such that we visit Capacity() / |kGroupWidth|
            // non-overlapping (!) groups before we would visit the same group (or
            // bucket) again.
            ProbeSequence_16::next(&raw mut seq);
            // If the following DCHECK weren't true, we would have probed all Capacity()
            // different buckets without finding one containing |kEmpty| (which would
            // haved triggered the g.MatchEmpty() check above). This must not be the
            // case because the maximum load factor of 7/8 guarantees that there must
            // always remain empty buckets.
            //
            // The only exception from this rule are small tables, where 2 * Capacity()
            // < |kGroupWidth|, in which case all Capacity() entries can be filled
            // without leaving empty buckets. The layout of the control
            // table guarantees that after the first Capacity() entries of the control
            // table, the control table contains a copy of those first Capacity()
            // entries, followed by kGroupWidth - 2 * Capacity() entries containing
            // |kEmpty|. This guarantees that the g.MatchEmpty() check above will
            // always trigger if the element wasn't found, correctly preventing us from
            // probing more than one group in this special case.
        }
    }

    /// This is to make the interfaces of NameDictionary::FindEntry and
    /// OrderedNameDictionary::FindEntry compatible.
    /// TODO(emrich) clean this up: NameDictionary uses Handle<Object>
    /// for FindEntry keys due to its Key typedef, but that's also used
    /// for adding, where we do need handles.
    #[inline]
    pub unsafe fn FindEntry_Isolate_DirectHandle_Object(
        this: *mut Self,
        isolate: *mut Isolate,
        key: DirectHandle<Object>,
    ) -> InternalIndex {
        Self::FindEntry_Isolate(this, isolate, key.internal_op_deref_const_1a7e3())
    }

    #[inline]
    pub unsafe fn LoadFromDataTable(this: *mut Self, entry: u32, data_offset: u32) -> Tagged_Object {
        <TaggedMember<Object>>::internal_Relaxed_Load_const_40312(
            (Self::data_table(this) as *mut TaggedMember<Object>)
                .offset(entry.wrapping_mul(Self::kDataTableEntryCount).wrapping_add(data_offset) as isize),
        )
    }

    #[inline]
    pub unsafe fn StoreToDataTable(this: *mut Self, entry: u32, data_offset: u32, data: Tagged_Object) {
        <TaggedMember<Object>>::Relaxed_Store_Tagged_Object(
            (Self::data_table(this) as *mut TaggedMember<Object>)
                .offset(entry.wrapping_mul(Self::kDataTableEntryCount).wrapping_add(data_offset) as isize),
            this as *mut HeapObject,
            data,
            UPDATE_WRITE_BARRIER,
        );
    }

    /// Sets key and value to the hole for the given entry.
    #[inline]
    pub unsafe fn ClearDataTableEntry(this: *mut Self, isolate: *mut Isolate, entry: u32) {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Self::StoreToDataTable(
            this,
            entry,
            Self::kDataTableKeyEntryIndex,
            Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
        );
        Self::StoreToDataTable(
            this,
            entry,
            Self::kDataTableValueEntryIndex,
            Tagged_Object::new_TaggedImpl_1_usize(roots.the_hole_value().base.base.base),
        );
    }

    #[inline]
    pub unsafe fn ValueAtPut(this: *mut Self, entry: u32, value: Tagged_Object) {
        Self::StoreToDataTable(this, entry, Self::kDataTableValueEntryIndex, value);
    }

    #[inline]
    pub unsafe fn ValueAtPut_InternalIndex(this: *mut Self, entry: InternalIndex, value: Tagged_Object) {
        Self::ValueAtPut(this, entry.as_uint32(), value);
    }

    #[inline]
    pub unsafe fn SetKey(this: *mut Self, entry: u32, key: Tagged_Object) {
        Self::StoreToDataTable(this, entry, Self::kDataTableKeyEntryIndex, key);
    }

    #[inline]
    pub unsafe fn DetailsAtPut(this: *mut Self, entry: u32, mut details: PropertyDetails) {
        let encoded_details = PropertyDetails::ToByte(&raw mut details);
        *Self::PropertyDetailsTable(this).offset(entry as isize) = encoded_details;
    }

    #[inline]
    pub unsafe fn DetailsAtPut_InternalIndex(this: *mut Self, entry: InternalIndex, details: PropertyDetails) {
        Self::DetailsAtPut(this, entry.as_uint32(), details);
    }

    #[inline]
    pub unsafe fn KeyAt(this: *mut Self, entry: u32) -> Tagged_Object {
        Self::LoadFromDataTable(this, entry, Self::kDataTableKeyEntryIndex)
    }

    #[inline]
    pub unsafe fn KeyAt_InternalIndex(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        Self::KeyAt(this, entry.as_uint32())
    }

    /// This version can be called on empty buckets.
    #[inline]
    pub unsafe fn ValueAtRaw(this: *mut Self, entry: u32) -> Tagged_Object {
        Self::LoadFromDataTable(this, entry, Self::kDataTableValueEntryIndex)
    }

    #[inline]
    pub unsafe fn ValueAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        Self::ValueAtRaw(this, entry.as_uint32())
    }

    #[inline]
    pub unsafe fn DetailsAt(this: *mut Self, entry: u32) -> PropertyDetails {
        // GetCtrl(entry) does a bounds check for |entry| value.
        let encoded_details = *Self::PropertyDetailsTable(this).offset(entry as isize);
        PropertyDetails::FromByte(encoded_details)
    }

    #[inline]
    pub unsafe fn DetailsAt_InternalIndex(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        Self::DetailsAt(this, entry.as_uint32())
    }

    #[inline]
    pub unsafe fn EnsureGrowable_Isolate_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle<Self>,
    ) -> DirectHandle<Self> {
        let capacity = Self::Capacity(table.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if Self::UsedCapacity(table.op_arrow().internal_op_arrow_const_e867b().op_arrow())
            < Self::MaxUsableCapacity(capacity)
        {
            // We have room for at least one more entry, nothing to do.
            return table;
        }
        let new_capacity: u32 = if capacity == 0 { Self::kInitialCapacity } else { capacity.wrapping_mul(2) };
        Self::Rehash_Isolate_DirectHandle(isolate, table, new_capacity)
    }

    #[inline]
    pub unsafe fn EnsureGrowable_Isolate_Handle(isolate: *mut Isolate, table: Handle<Self>) -> Handle<Self> {
        let capacity = Self::Capacity(table.internal_op_arrow_const_e867b().op_arrow());
        if Self::UsedCapacity(table.internal_op_arrow_const_e867b().op_arrow()) < Self::MaxUsableCapacity(capacity) {
            // We have room for at least one more entry, nothing to do.
            return table;
        }
        let new_capacity: u32 = if capacity == 0 { Self::kInitialCapacity } else { capacity.wrapping_mul(2) };
        Self::Rehash_Isolate_Handle(isolate, table, new_capacity)
    }

    #[inline]
    pub unsafe fn GetCtrl(this: *mut Self, entry: u32) -> i8 { *Self::CtrlTable(this).offset(entry as isize) }

    /// Sets the a control byte, taking the necessary copying of the first group
    /// into account.
    #[inline]
    pub unsafe fn SetCtrl(this: *mut Self, entry: u32, h: i8) {
        let capacity = Self::Capacity(this);
        let ctrl = Self::CtrlTable(this);
        *ctrl.offset(entry as isize) = h;
        // The ctrl table contains a copy of the first group (i.e., the group starting
        // at entry 0) after the first |capacity| entries of the ctrl table. This
        // means that the ctrl table always has size |capacity| + |kGroupWidth|.
        // However, note that we may have |capacity| < |kGroupWidth|. For example, if
        // Capacity() == 8 and |kGroupWidth| == 16, then ctrl[0] is copied to ctrl[8],
        // ctrl[1] to ctrl[9], etc. In this case, ctrl[16] to ctrl[23] remain unused,
        // which means that their values are always Ctrl::kEmpty.
        // We achieve the necessary copying without branching here using some bit
        // magic: We set {copy_entry = entry} in those cases where we don't actually
        // have to perform a copy (meaning that we just repeat the {ctrl[entry] = h}
        // from above). If we do need to do some actual copying, we set {copy_entry =
        // Capacity() + entry}.

        let mask = capacity.wrapping_sub(1);
        let copy_entry = (entry.wrapping_sub(GroupSse2Impl::kWidth as u32) & mask)
            .wrapping_add(1)
            .wrapping_add((GroupSse2Impl::kWidth as u32).wrapping_sub(1) & mask);
        *ctrl.offset(copy_entry as isize) = h;
    }

    #[inline]
    pub unsafe fn FindFirstEmpty(this: *mut Self, hash: u32) -> u32 {
        // See SwissNameDictionary::FindEntry for description of probing algorithm.

        let mut seq = Self::probe(hash, Self::Capacity(this));
        loop {
            let g = GroupSse2Impl::new(Self::CtrlTable(this).offset(seq.offset() as isize));
            let mask = g.MatchEmpty();
            if mask.swiss_table_to_bool_const_34caa() {
                // Note that picking the lowest bit set here means using the leftmost
                // empty bucket in the group. Here, "left" means smaller entry/bucket
                // index.
                return seq.offset_i32(mask.swiss_table_LowestBitSet_const_2aea7());
            }
            ProbeSequence_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn SetMetaTableField(this: *mut Self, field_index: u32, value: u32) {
        // See the STATIC_ASSERTs on |kMax1ByteMetaTableCapacity| and
        // |kMax2ByteMetaTableCapacity| in the .cc file for an explanation of these
        // constants.
        let capacity = Self::Capacity(this);
        let meta_table = Self::meta_table(this);
        if capacity <= Self::kMax1ByteMetaTableCapacity {
            Self::SetMetaTableField_u8(meta_table, field_index, value);
        } else if capacity <= Self::kMax2ByteMetaTableCapacity {
            Self::SetMetaTableField_u16(meta_table, field_index, value);
        } else {
            Self::SetMetaTableField_u32(meta_table, field_index, value);
        }
    }

    #[inline]
    pub unsafe fn GetMetaTableField(this: *mut Self, field_index: u32) -> u32 {
        // See the STATIC_ASSERTs on |kMax1ByteMetaTableCapacity| and
        // |kMax2ByteMetaTableCapacity| in the .cc file for an explanation of these
        // constants.
        let capacity = Self::Capacity(this);
        let meta_table = Self::meta_table(this);
        if capacity <= Self::kMax1ByteMetaTableCapacity {
            Self::GetMetaTableField_u8(meta_table, field_index)
        } else if capacity <= Self::kMax2ByteMetaTableCapacity {
            Self::GetMetaTableField_u16(meta_table, field_index)
        } else {
            Self::GetMetaTableField_u32(meta_table, field_index)
        }
    }

    #[inline]
    pub unsafe fn SetMetaTableField_u8(meta_table: internal_Tagged_c3d49<ByteArray>, field_index: u32, value: u32) {
        let raw_data = <PrimitiveArrayBase<ByteArray, u8>>::internal_begin_d7ccd(
            meta_table.op_arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
        );
        *raw_data.offset(field_index as isize) = value as u8;
    }

    #[inline]
    pub unsafe fn SetMetaTableField_u32(meta_table: internal_Tagged_c3d49<ByteArray>, field_index: u32, value: u32) {
        let raw_data = <PrimitiveArrayBase<ByteArray, u8>>::internal_begin_d7ccd(
            meta_table.op_arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
        ) as *mut u32;
        *raw_data.offset(field_index as isize) = value;
    }

    #[inline]
    pub unsafe fn SetMetaTableField_u16(meta_table: internal_Tagged_c3d49<ByteArray>, field_index: u32, value: u32) {
        let raw_data = <PrimitiveArrayBase<ByteArray, u8>>::internal_begin_d7ccd(
            meta_table.op_arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
        ) as *mut u16;
        *raw_data.offset(field_index as isize) = value as u16;
    }

    #[inline]
    pub unsafe fn GetMetaTableField_u8(meta_table: internal_Tagged_c3d49<ByteArray>, field_index: u32) -> u32 {
        let raw_data = <PrimitiveArrayBase<ByteArray, u8>>::internal_begin_d7ccd(
            meta_table.op_arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
        );
        *raw_data.offset(field_index as isize) as u32
    }

    #[inline]
    pub unsafe fn GetMetaTableField_u32(meta_table: internal_Tagged_c3d49<ByteArray>, field_index: u32) -> u32 {
        let raw_data = <PrimitiveArrayBase<ByteArray, u8>>::internal_begin_d7ccd(
            meta_table.op_arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
        ) as *mut u32;
        *raw_data.offset(field_index as isize)
    }

    #[inline]
    pub unsafe fn GetMetaTableField_u16(meta_table: internal_Tagged_c3d49<ByteArray>, field_index: u32) -> u32 {
        let raw_data = <PrimitiveArrayBase<ByteArray, u8>>::internal_begin_d7ccd(
            meta_table.op_arrow() as *mut PrimitiveArrayBase<ByteArray, u8>
        ) as *mut u16;
        *raw_data.offset(field_index as isize) as u32
    }

    #[inline]
    pub unsafe fn MetaTableSizePerEntryFor(capacity: u32) -> u32 {
        // See the STATIC_ASSERTs on |kMax1ByteMetaTableCapacity| and
        // |kMax2ByteMetaTableCapacity| in the .cc file for an explanation of these
        // constants.
        if capacity <= Self::kMax1ByteMetaTableCapacity {
            size_of::<u8>() as u32
        } else if capacity <= Self::kMax2ByteMetaTableCapacity {
            size_of::<u16>() as u32
        } else {
            size_of::<u32>() as u32
        }
    }

    #[inline]
    pub unsafe fn MetaTableSizeFor(capacity: u32) -> u32 {
        let per_entry_size = Self::MetaTableSizePerEntryFor(capacity);
        // The enumeration table only needs to have as many slots as there can be
        // present + deleted entries in the hash table (= maximum load factor *
        // capactiy). Two more slots to store the number of present and deleted
        // entries.
        per_entry_size.wrapping_mul(Self::MaxUsableCapacity(capacity).wrapping_add(2))
    }

    #[inline]
    pub unsafe fn IsKey(roots: ReadOnlyRoots, key_candidate: Tagged_Object) -> bool {
        key_candidate.base.op_ne::<1>(roots.the_hole_value().base.base.base)
    }

    #[inline]
    pub unsafe fn ToKey(this: *mut Self, roots: ReadOnlyRoots, entry: u32, out_key: *mut Tagged_Object) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(roots, k) {
            return false;
        }
        *out_key = k;
        true
    }

    #[inline]
    pub unsafe fn ToKey_InternalIndex(
        this: *mut Self,
        roots: ReadOnlyRoots,
        entry: InternalIndex,
        out_key: *mut Tagged_Object,
    ) -> bool {
        Self::ToKey(this, roots, entry.as_uint32(), out_key)
    }

    #[inline]
    pub unsafe fn Add_Isolate_DirectHandle(
        isolate: *mut Isolate,
        original_table: DirectHandle<Self>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> DirectHandle<Self> {
        let table = Self::EnsureGrowable_Isolate_DirectHandle(isolate, original_table);
        let raw_table = table.internal_op_deref_const_6bcd5();
        let nof = Self::NumberOfElements(raw_table.op_arrow());
        let nod = Self::NumberOfDeletedElements(raw_table.op_arrow());
        let new_enum_index = nof.wrapping_add(nod);
        let new_entry = Self::AddInternal(
            raw_table.op_arrow(),
            key.internal_op_deref_const_6bcd5(),
            value.internal_op_deref_const_1a7e3(),
            details,
        );
        Self::SetNumberOfElements(raw_table.op_arrow(), nof.wrapping_add(1));
        Self::SetEntryForEnumerationIndex(raw_table.op_arrow(), new_enum_index, new_entry);
        if !entry_out.is_null() {
            *entry_out = InternalIndex::new(new_entry as usize);
        }
        table
    }

    #[inline]
    pub unsafe fn Add_Isolate_Handle(
        isolate: *mut Isolate,
        original_table: Handle<Self>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> Handle<Self> {
        let table = Self::EnsureGrowable_Isolate_Handle(isolate, original_table);
        let raw_table = table.internal_op_deref_const_a21ff();
        let nof = Self::NumberOfElements(raw_table.op_arrow());
        let nod = Self::NumberOfDeletedElements(raw_table.op_arrow());
        let new_enum_index = nof.wrapping_add(nod);
        let new_entry = Self::AddInternal(
            raw_table.op_arrow(),
            key.internal_op_deref_const_6bcd5(),
            value.internal_op_deref_const_1a7e3(),
            details,
        );
        Self::SetNumberOfElements(raw_table.op_arrow(), nof.wrapping_add(1));
        Self::SetEntryForEnumerationIndex(raw_table.op_arrow(), new_enum_index, new_entry);
        if !entry_out.is_null() {
            *entry_out = InternalIndex::new(new_entry as usize);
        }
        table
    }

    /// Adds |key| ->  (|value|, |details|) as a new mapping to the table, which
    /// must have sufficient room. Returns the entry (= bucket) used by the new
    /// mapping. Does not update the number of present entries or the
    /// enumeration table.
    #[inline]
    pub unsafe fn AddInternal(
        this: *mut Self,
        key: internal_Tagged_c3d49<Name>,
        value: Tagged_Object,
        details: PropertyDetails,
    ) -> u32 {
        let hash = Name::hash(key.op_arrow());
        // For now we don't reuse deleted buckets (due to enumeration table
        // complications), which is why we only look for empty buckets here, not
        // deleted ones.
        let target = Self::FindFirstEmpty(this, hash);
        Self::SetCtrl(this, target, H2(hash));
        Self::SetKey(this, target, Tagged_Object::new_TaggedImpl_1_usize(key.base.base));
        Self::ValueAtPut(this, target, value);
        Self::DetailsAtPut(this, target, details);
        // Note that we do not update the number of elements or the enumeration table
        // in this function.

        target
    }

    pub unsafe fn Initialize_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        meta_table: internal_Tagged_c3d49<ByteArray>,
        capacity: u32,
    ) {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Self::SetCapacity(this, capacity);
        Self::SetHash(this, PropertyArray::kNoHashSentinel);
        rt::memset(Self::CtrlTable(this) as *mut rt::c_void, kEmpty as i32, Self::CtrlTableSize(capacity) as usize);
        if capacity > 0 {
            MemsetTagged_T::<CompressedObjectSlot>(
                HeapObject::RawField(this as *const HeapObject, Self::DataTableStartOffset() as i32).base,
                Tagged_MaybeObject::internal_new_T_674_a92d7::<TheHole>(roots.the_hole_value()),
                capacity.wrapping_mul(Self::kDataTableEntryCount) as usize,
            );
        }
        Self::set_meta_table(this, meta_table, UPDATE_WRITE_BARRIER);
        Self::SetNumberOfElements(this, 0);
        Self::SetNumberOfDeletedElements(this, 0);
        // We leave the enumeration table PropertyDetails table and uninitialized.
    }

    pub unsafe fn Initialize_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        meta_table: internal_Tagged_c3d49<ByteArray>,
        capacity: u32,
    ) {
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        Self::SetCapacity(this, capacity);
        Self::SetHash(this, PropertyArray::kNoHashSentinel);
        rt::memset(Self::CtrlTable(this) as *mut rt::c_void, kEmpty as i32, Self::CtrlTableSize(capacity) as usize);
        if capacity > 0 {
            MemsetTagged_T::<CompressedObjectSlot>(
                HeapObject::RawField(this as *const HeapObject, Self::DataTableStartOffset() as i32).base,
                Tagged_MaybeObject::internal_new_T_674_a92d7::<TheHole>(roots.the_hole_value()),
                capacity.wrapping_mul(Self::kDataTableEntryCount) as usize,
            );
        }
        Self::set_meta_table(this, meta_table, UPDATE_WRITE_BARRIER);
        Self::SetNumberOfElements(this, 0);
        Self::SetNumberOfDeletedElements(this, 0);
        // We leave the enumeration table PropertyDetails table and uninitialized.
    }
}

impl SwissNameDictionary_IndexIterator {
    #[inline]
    pub unsafe fn new(dict: DirectHandle<SwissNameDictionary>, start: u32) -> Self {
        let mut this = Self { used_capacity_: 0, enum_index_: start, dict__bytes: [0; 8] };
        *this.dict_() = dict;
        if dict.is_null() {
            this.used_capacity_ = 0;
        } else {
            this.used_capacity_ =
                SwissNameDictionary::UsedCapacity(dict.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        }
        this
    }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        (*this).enum_index_ = (*this).enum_index_.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn op_eq(self, b: Self) -> bool { self.enum_index_ == b.enum_index_ }

    #[inline]
    pub unsafe fn op_ne(self, b: Self) -> bool { !self.op_eq(b) }

    #[inline]
    pub unsafe fn op_deref(this: *mut Self) -> InternalIndex {
        if (*this).enum_index_ == (*this).used_capacity_ {
            return InternalIndex::NotFound();
        }
        InternalIndex::new(SwissNameDictionary::EntryForEnumerationIndex(
            (*(*this).dict_()).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            (*this).enum_index_,
        ) as usize)
    }
}

impl SwissNameDictionary_IndexIterable {
    #[inline]
    pub unsafe fn new(dict: DirectHandle<SwissNameDictionary>) -> Self {
        let mut this = Self { dict__bytes: [0; 8] };
        *this.dict_() = dict;
        this
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> SwissNameDictionary_IndexIterator {
        SwissNameDictionary_IndexIterator::new((*this).dict_().read_unaligned(), 0)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> SwissNameDictionary_IndexIterator {
        if (*(*this).dict_()).is_null() {
            SwissNameDictionary_IndexIterator::new((*this).dict_().read_unaligned(), 0)
        } else {
            SwissNameDictionary_IndexIterator::new(
                (*this).dict_().read_unaligned(),
                SwissNameDictionary::UsedCapacity(
                    (*(*this).dict_()).op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                ),
            )
        }
    }
}

impl SwissNameDictionary {
    #[inline]
    pub unsafe fn IterateEntriesOrdered(this: *mut Self) -> SwissNameDictionary_IndexIterable {
        // If we are supposed to iterate the empty dictionary (which is non-writable),
        // we have no simple way to get the isolate, which we would need to create a
        // handle.
        // TODO(emrich): Consider always using roots.empty_swiss_dictionary()
        // in the condition once this function gets Isolate as a parameter in order to
        // avoid empty dict checks.
        if Self::Capacity(this) == 0 {
            return SwissNameDictionary_IndexIterable::new(DirectHandle::<Self>::null());
        }
        let isolate = Isolate::Current();
        SwissNameDictionary_IndexIterable::new(internal_direct_handle_T_Isolate_ptr_140_6c2a3::<Self>(
            <internal_Tagged_c3d49<Self>>::new_T(this),
            isolate,
        ))
    }

    #[inline]
    pub unsafe fn IterateEntries(this: *mut Self) -> SwissNameDictionary_IndexIterable {
        Self::IterateEntriesOrdered(this)
    }

    #[inline]
    pub unsafe fn SetHash(this: *mut Self, hash: i32) { (*this).hash_ = hash as u32; }

    #[inline]
    pub unsafe fn Hash(this: *mut Self) -> i32 { (*this).hash_ as i32 }

    #[inline]
    pub unsafe fn PrefixOffset() -> u32 { size_of::<HeapObject>() as u32 }

    #[inline]
    pub unsafe fn CapacityOffset() -> u32 { Self::PrefixOffset().wrapping_add(size_of::<u32>() as u32) }

    #[inline]
    pub unsafe fn MetaTablePointerOffset() -> u32 { Self::CapacityOffset().wrapping_add(size_of::<u32>() as u32) }

    #[inline]
    pub unsafe fn DataTableStartOffset() -> u32 { Self::MetaTablePointerOffset().wrapping_add(kTaggedSize as u32) }

    #[inline]
    pub unsafe fn DataTableEndOffset(capacity: u32) -> u32 { Self::CtrlTableStartOffset(capacity) }

    #[inline]
    pub unsafe fn CtrlTableStartOffset(capacity: u32) -> u32 {
        Self::DataTableStartOffset().wrapping_add(Self::DataTableSize(capacity))
    }

    #[inline]
    pub unsafe fn PropertyDetailsTableStartOffset(capacity: u32) -> u32 {
        Self::CtrlTableStartOffset(capacity).wrapping_add(Self::CtrlTableSize(capacity))
    }

    /// The maximum allowed capacity for any SwissNameDictionary.
    #[inline]
    pub unsafe fn MaxCapacity() -> u32 {
        // Size for present and deleted element count at max capacity:
        // size of data table entries:
        // ctrl table entry size:
        // PropertyDetails table entry size:
        // Enumeration table entry size at maximum capacity:
        let result: u32 = 38347920;
        result
    }

    #[inline]
    pub unsafe fn IsFull(c: i8) -> bool {
        const { assert!((kEmpty as i32) < 0) };
        const { assert!((kDeleted as i32) < 0) };
        const { assert!((kSentinel as i32) < 0) };
        c >= 0
    }

    #[inline]
    pub unsafe fn probe(hash: u32, capacity: u32) -> ProbeSequence_16 {
        // If |capacity| is 0, we must produce 1 here, such that the - 1 below
        // yields 0, which is the correct modulo mask for a table of capacity 0.
        let non_zero_capacity = capacity | (capacity == 0) as u32;
        ProbeSequence_16::new(H1(hash), non_zero_capacity.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn meta_table(this: *const Self) -> internal_Tagged_c3d49<ByteArray> {
        (*this).meta_table_.internal_load_const_2c95f()
    }

    #[inline]
    pub unsafe fn set_meta_table(this: *mut Self, value: internal_Tagged_c3d49<ByteArray>, mode: WriteBarrierMode) {
        <TaggedMember<ByteArray>>::internal_store_HeapObject_ptr_T_WriteBarrierMode_a9ac1(
            &raw mut (*this).meta_table_,
            this as *mut HeapObject,
            value,
            mode,
        );
    }

    // Only including the -inl.h file directly makes the linter complain.

    pub unsafe fn DeleteEntry_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle<Self>,
        entry: InternalIndex,
    ) -> DirectHandle<Self> {
        // GetCtrl() does the bounds check.
        let i = entry.as_uint32();
        Self::SetCtrl(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i, kDeleted);
        Self::ClearDataTableEntry(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), isolate, i);
        // We leave the PropertyDetails unchanged because they are not relevant for
        // GC.

        let nof = Self::NumberOfElements(table.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        Self::SetNumberOfElements(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), nof.wrapping_sub(1));
        let nod = Self::NumberOfDeletedElements(table.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        Self::SetNumberOfDeletedElements(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            nod.wrapping_add(1),
        );
        // TODO(v8:11388) Abseil's flat_hash_map doesn't shrink on deletion, but may
        // decide on addition to do an in-place rehash to remove deleted elements. We
        // shrink on deletion here to follow what NameDictionary and
        // OrderedNameDictionary do. We should investigate which approach works
        // better.
        Self::Shrink_DirectHandle(isolate, table)
    }

    pub unsafe fn DeleteEntry_Handle(isolate: *mut Isolate, table: Handle<Self>, entry: InternalIndex) -> Handle<Self> {
        // GetCtrl() does the bounds check.
        let i = entry.as_uint32();
        Self::SetCtrl(table.internal_op_arrow_const_e867b().op_arrow(), i, kDeleted);
        Self::ClearDataTableEntry(table.internal_op_arrow_const_e867b().op_arrow(), isolate, i);
        // We leave the PropertyDetails unchanged because they are not relevant for
        // GC.

        let nof = Self::NumberOfElements(table.internal_op_arrow_const_e867b().op_arrow());
        Self::SetNumberOfElements(table.internal_op_arrow_const_e867b().op_arrow(), nof.wrapping_sub(1));
        let nod = Self::NumberOfDeletedElements(table.internal_op_arrow_const_e867b().op_arrow());
        Self::SetNumberOfDeletedElements(table.internal_op_arrow_const_e867b().op_arrow(), nod.wrapping_add(1));
        // TODO(v8:11388) Abseil's flat_hash_map doesn't shrink on deletion, but may
        // decide on addition to do an in-place rehash to remove deleted elements. We
        // shrink on deletion here to follow what NameDictionary and
        // OrderedNameDictionary do. We should investigate which approach works
        // better.
        Self::Shrink_Handle(isolate, table)
    }

    pub unsafe fn Rehash_Isolate_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle<Self>,
        new_capacity: u32,
    ) -> DirectHandle<Self> {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let new_table = DirectHandle::<Self>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewSwissNameDictionaryWithCapacity_u32_AllocationType_54199(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                new_capacity,
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.internal_op_deref_const_6bcd5().base) {
                    allocation_type::kYoung
                } else {
                    allocation_type::kOld
                },
            ),
        );
        let mut new_enum_index: u32 = 0;
        Self::SetNumberOfElements(
            new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::NumberOfElements(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        let mut enum_index: u32 = 0;
        while enum_index < Self::UsedCapacity(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            let entry =
                Self::EntryForEnumerationIndex(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), enum_index);
            let mut key = Tagged_Object::new();
            if Self::ToKey(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), roots, entry, &raw mut key) {
                let value = Self::ValueAtRaw(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), entry);
                let details = Self::DetailsAt(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), entry);
                let new_entry = Self::AddInternal(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(key, SourceLocation::CurrentIfDebug()),
                    value,
                    details,
                );
                // TODO(v8::11388) Investigate ways of hoisting the branching needed to
                // select the correct meta table entry size (based on the capacity of the
                // table) out of the loop.
                Self::SetEntryForEnumerationIndex(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    new_enum_index,
                    new_entry,
                );
                new_enum_index = new_enum_index.wrapping_add(1);
            }
            enum_index += 1;
        }
        Self::SetHash(
            new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::Hash(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        new_table
    }

    pub unsafe fn Rehash_Isolate_Handle(isolate: *mut Isolate, table: Handle<Self>, new_capacity: u32) -> Handle<Self> {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let new_table = FactoryBase::<Factory>::internal_NewSwissNameDictionaryWithCapacity_u32_AllocationType_54199(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>,
            new_capacity,
            if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.internal_op_deref_const_a21ff().base) {
                allocation_type::kYoung
            } else {
                allocation_type::kOld
            },
        );
        let mut new_enum_index: u32 = 0;
        Self::SetNumberOfElements(
            new_table.internal_op_arrow_const_e867b().op_arrow(),
            Self::NumberOfElements(table.internal_op_arrow_const_e867b().op_arrow()),
        );
        let mut enum_index: u32 = 0;
        while enum_index < Self::UsedCapacity(table.internal_op_arrow_const_e867b().op_arrow()) {
            let entry = Self::EntryForEnumerationIndex(table.internal_op_arrow_const_e867b().op_arrow(), enum_index);
            let mut key = Tagged_Object::new();
            if Self::ToKey(table.internal_op_arrow_const_e867b().op_arrow(), roots, entry, &raw mut key) {
                let value = Self::ValueAtRaw(table.internal_op_arrow_const_e867b().op_arrow(), entry);
                let details = Self::DetailsAt(table.internal_op_arrow_const_e867b().op_arrow(), entry);
                let new_entry = Self::AddInternal(
                    new_table.internal_op_arrow_const_e867b().op_arrow(),
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(key, SourceLocation::CurrentIfDebug()),
                    value,
                    details,
                );
                // TODO(v8::11388) Investigate ways of hoisting the branching needed to
                // select the correct meta table entry size (based on the capacity of the
                // table) out of the loop.
                Self::SetEntryForEnumerationIndex(
                    new_table.internal_op_arrow_const_e867b().op_arrow(),
                    new_enum_index,
                    new_entry,
                );
                new_enum_index = new_enum_index.wrapping_add(1);
            }
            enum_index += 1;
        }
        Self::SetHash(
            new_table.internal_op_arrow_const_e867b().op_arrow(),
            Self::Hash(table.internal_op_arrow_const_e867b().op_arrow()),
        );
        new_table
    }

    pub unsafe fn Rehash_LocalIsolate_DirectHandle(
        isolate: *mut LocalIsolate,
        table: DirectHandle<Self>,
        new_capacity: u32,
    ) -> DirectHandle<Self> {
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let new_table = DirectHandle::<Self>::internal_new_T_674_f08ef(
            FactoryBase::<LocalFactory>::internal_NewSwissNameDictionaryWithCapacity_u32_AllocationType_46628(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                new_capacity,
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.internal_op_deref_const_6bcd5().base) {
                    allocation_type::kYoung
                } else {
                    allocation_type::kOld
                },
            ),
        );
        let mut new_enum_index: u32 = 0;
        Self::SetNumberOfElements(
            new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::NumberOfElements(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        let mut enum_index: u32 = 0;
        while enum_index < Self::UsedCapacity(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()) {
            let entry =
                Self::EntryForEnumerationIndex(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), enum_index);
            let mut key = Tagged_Object::new();
            if Self::ToKey(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), roots, entry, &raw mut key) {
                let value = Self::ValueAtRaw(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), entry);
                let details = Self::DetailsAt(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), entry);
                let new_entry = Self::AddInternal(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(key, SourceLocation::CurrentIfDebug()),
                    value,
                    details,
                );
                // TODO(v8::11388) Investigate ways of hoisting the branching needed to
                // select the correct meta table entry size (based on the capacity of the
                // table) out of the loop.
                Self::SetEntryForEnumerationIndex(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    new_enum_index,
                    new_entry,
                );
                new_enum_index = new_enum_index.wrapping_add(1);
            }
            enum_index += 1;
        }
        Self::SetHash(
            new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::Hash(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        new_table
    }

    pub unsafe fn Rehash_LocalIsolate_Handle(
        isolate: *mut LocalIsolate,
        table: Handle<Self>,
        new_capacity: u32,
    ) -> Handle<Self> {
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let new_table =
            FactoryBase::<LocalFactory>::internal_NewSwissNameDictionaryWithCapacity_u32_AllocationType_46628(
                LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
                new_capacity,
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.internal_op_deref_const_a21ff().base) {
                    allocation_type::kYoung
                } else {
                    allocation_type::kOld
                },
            );
        let mut new_enum_index: u32 = 0;
        Self::SetNumberOfElements(
            new_table.internal_op_arrow_const_e867b().op_arrow(),
            Self::NumberOfElements(table.internal_op_arrow_const_e867b().op_arrow()),
        );
        let mut enum_index: u32 = 0;
        while enum_index < Self::UsedCapacity(table.internal_op_arrow_const_e867b().op_arrow()) {
            let entry = Self::EntryForEnumerationIndex(table.internal_op_arrow_const_e867b().op_arrow(), enum_index);
            let mut key = Tagged_Object::new();
            if Self::ToKey(table.internal_op_arrow_const_e867b().op_arrow(), roots, entry, &raw mut key) {
                let value = Self::ValueAtRaw(table.internal_op_arrow_const_e867b().op_arrow(), entry);
                let details = Self::DetailsAt(table.internal_op_arrow_const_e867b().op_arrow(), entry);
                let new_entry = Self::AddInternal(
                    new_table.internal_op_arrow_const_e867b().op_arrow(),
                    internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(key, SourceLocation::CurrentIfDebug()),
                    value,
                    details,
                );
                // TODO(v8::11388) Investigate ways of hoisting the branching needed to
                // select the correct meta table entry size (based on the capacity of the
                // table) out of the loop.
                Self::SetEntryForEnumerationIndex(
                    new_table.internal_op_arrow_const_e867b().op_arrow(),
                    new_enum_index,
                    new_entry,
                );
                new_enum_index = new_enum_index.wrapping_add(1);
            }
            enum_index += 1;
        }
        Self::SetHash(
            new_table.internal_op_arrow_const_e867b().op_arrow(),
            Self::Hash(table.internal_op_arrow_const_e867b().op_arrow()),
        );
        new_table
    }

    /// Strict in the sense that it checks that all used/initialized memory in
    /// |this| and |other| is the same. The only exceptions are the meta table
    /// pointer (which must differ  between the two tables) and PropertyDetails of
    /// deleted entries (which reside in initialized memory, but are not compared).
    pub unsafe fn EqualsForTesting(this: *mut Self, other: internal_Tagged_c3d49<Self>) -> bool {
        if Self::Capacity(this) != Self::Capacity(other.op_arrow())
            || Self::NumberOfElements(this) != Self::NumberOfElements(other.op_arrow())
            || Self::NumberOfDeletedElements(this) != Self::NumberOfDeletedElements(other.op_arrow())
            || Self::Hash(this) != Self::Hash(other.op_arrow())
        {
            return false;
        }
        for i in 0..Self::Capacity(this).wrapping_add(Self::kGroupWidth) {
            if *Self::CtrlTable(this).offset(i as isize) != *Self::CtrlTable(other.op_arrow()).offset(i as isize) {
                return false;
            }
        }
        let mut i: u32 = 0;
        while i < Self::Capacity(this) {
            if Self::KeyAt(this, i).base.op_ne::<1>(Self::KeyAt(other.op_arrow(), i).base)
                || Self::ValueAtRaw(this, i).base.op_ne::<1>(Self::ValueAtRaw(other.op_arrow(), i).base)
            {
                return false;
            }
            if Self::IsFull(Self::GetCtrl(this, i)) {
                if Self::DetailsAt(this, i).op_ne(Self::DetailsAt(other.op_arrow(), i)) {
                    return false;
                }
            }
            i += 1;
        }
        for i in 0..Self::UsedCapacity(this) {
            if Self::EntryForEnumerationIndex(this, i) != Self::EntryForEnumerationIndex(other.op_arrow(), i) {
                return false;
            }
        }
        true
    }

    pub unsafe fn ShallowCopy(isolate: *mut Isolate, table: DirectHandle<Self>) -> DirectHandle<Self> {
        // TODO(v8:11388) Consider doing some cleanup during copying: For example, we
        // could turn kDeleted into kEmpty in certain situations. But this would
        // require tidying up the enumeration table in a similar fashion as would be
        // required when trying to reuse deleted entries.

        if Self::Capacity(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()) == 0 {
            return table;
        }
        let capacity = Self::Capacity(table.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let used_capacity = Self::UsedCapacity(table.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let new_table = DirectHandle::<Self>::internal_new_T_674_f08ef(
            FactoryBase::<Factory>::internal_NewSwissNameDictionaryWithCapacity_u32_AllocationType_54199(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                capacity,
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.internal_op_deref_const_6bcd5().base) {
                    allocation_type::kYoung
                } else {
                    allocation_type::kOld
                },
            ),
        );
        Self::SetHash(
            new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            Self::Hash(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(
            &raw mut mode,
            new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
            no_gc,
        );
        let _mode = rt::guard(&raw mut mode);
        if WriteBarrierModeScope::op_deref(&raw mut mode) == SKIP_WRITE_BARRIER_SCOPE {
            // Copy data table and ctrl table, which are stored next to each other.
            let original_start = HeapObject::field_address(
                table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
                Self::DataTableStartOffset() as usize,
            ) as *mut rt::c_void;
            let new_table_start = HeapObject::field_address(
                new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const HeapObject,
                Self::DataTableStartOffset() as usize,
            ) as *mut rt::c_void;
            let bytes_to_copy = Self::DataTableSize(capacity).wrapping_add(Self::CtrlTableSize(capacity)) as usize;
            MemCopy(new_table_start, original_start, bytes_to_copy);
        } else {
            // We may have to trigger write barriers when copying the data table.
            for i in 0..capacity {
                let key = Self::KeyAt(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i);
                let value = Self::ValueAtRaw(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i);
                // Cannot use SetKey/ValueAtPut because they don't accept the hole as data
                // to store.
                Self::StoreToDataTable(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    i,
                    Self::kDataTableKeyEntryIndex,
                    key,
                );
                Self::StoreToDataTable(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    i,
                    Self::kDataTableValueEntryIndex,
                    value,
                );
            }
            let original_ctrl_table =
                Self::CtrlTable(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut rt::c_void;
            let new_ctrl_table =
                Self::CtrlTable(new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as *mut rt::c_void;
            MemCopy(new_ctrl_table, original_ctrl_table, Self::CtrlTableSize(capacity) as usize);
        }
        // PropertyDetails table may contain uninitialized data for unused slots.
        for i in 0..capacity {
            if Self::IsFull(Self::GetCtrl(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i)) {
                Self::DetailsAtPut(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    i,
                    Self::DetailsAt(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), i),
                );
            }
        }
        // Meta table is only initialized for the first 2 + UsedCapacity() entries,
        // where size of each entry depends on table capacity.
        let size_per_meta_table_entry = Self::MetaTableSizePerEntryFor(capacity);
        let meta_table_used_bytes: u32 = 2u32.wrapping_add(used_capacity).wrapping_mul(size_per_meta_table_entry);
        MemCopy(
            <PrimitiveArrayBase<ByteArray, u8>>::internal_begin_d7ccd(
                Self::meta_table(new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                    as *mut PrimitiveArrayBase<ByteArray, u8>,
            ) as *mut rt::c_void,
            <PrimitiveArrayBase<ByteArray, u8>>::internal_begin_d7ccd(
                Self::meta_table(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()).op_arrow()
                    as *mut PrimitiveArrayBase<ByteArray, u8>,
            ) as *const rt::c_void,
            meta_table_used_bytes as usize,
        );
        new_table
    }

    pub unsafe fn Shrink_DirectHandle(isolate: *mut Isolate, table: DirectHandle<Self>) -> DirectHandle<Self> {
        // TODO(v8:11388) We're using the same logic to decide whether or not to
        // shrink as OrderedNameDictionary and NameDictionary here. We should compare
        // this with the logic used by Abseil's flat_hash_map, which has a heuristic
        // for triggering an (in-place) rehash on addition, but never shrinks the
        // table. Abseil's heuristic doesn't take the number of deleted elements into
        // account, because it doesn't track that.

        let nof = Self::NumberOfElements(table.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        let capacity = Self::Capacity(table.op_arrow().internal_op_arrow_const_e867b().op_arrow());
        if nof >= capacity >> 2 {
            return table;
        }
        let new_capacity = (capacity / 2).max(Self::kInitialCapacity);
        Self::Rehash_Isolate_DirectHandle(isolate, table, new_capacity)
    }

    pub unsafe fn Shrink_Handle(isolate: *mut Isolate, table: Handle<Self>) -> Handle<Self> {
        // TODO(v8:11388) We're using the same logic to decide whether or not to
        // shrink as OrderedNameDictionary and NameDictionary here. We should compare
        // this with the logic used by Abseil's flat_hash_map, which has a heuristic
        // for triggering an (in-place) rehash on addition, but never shrinks the
        // table. Abseil's heuristic doesn't take the number of deleted elements into
        // account, because it doesn't track that.

        let nof = Self::NumberOfElements(table.internal_op_arrow_const_e867b().op_arrow());
        let capacity = Self::Capacity(table.internal_op_arrow_const_e867b().op_arrow());
        if nof >= capacity >> 2 {
            return table;
        }
        let new_capacity = (capacity / 2).max(Self::kInitialCapacity);
        Self::Rehash_Isolate_Handle(isolate, table, new_capacity)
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
    /// (requiring a vector with Capacity() entries and a separate pass over the
    /// enumeration table) or by creating this backwards mapping ahead of time and
    /// storing it somewhere in the main table or the meta table, for those
    /// SwissNameDictionaries that we know will be in-place rehashed, most notably
    /// those stored in the snapshot.
    pub unsafe fn Rehash_Isolate(this: *mut Self, isolate: *mut Isolate) {
        if Self::Capacity(this) == 0 {
            return;
        }
        let dummy = SwissNameDictionary_Rehash_Entry::<Isolate> {
            key: <internal_Tagged_c3d49<Name>>::new(),
            value: Tagged_Object::new(),
            details: PropertyDetails::Empty(property_cell_type::kNoCell),
            _of: std::marker::PhantomData,
        };
        rt::local!(data, __Cr_vector_Entry_ee66f);
        __Cr_vector_Entry_ee66f::ctor_usize_Entry_ref(data, Self::NumberOfElements(this) as usize, &raw const dummy);
        let _data = rt::guard(data);
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let mut data_index: u32 = 0;
        let mut enum_index: u32 = 0;
        while enum_index < Self::UsedCapacity(this) {
            'next: {
                let entry = Self::EntryForEnumerationIndex(this, enum_index);
                let mut key = Tagged_Object::new();
                if !Self::ToKey(this, roots, entry, &raw mut key) {
                    break 'next;
                }
                let mut t_2 = SwissNameDictionary_Rehash_Entry::<Isolate> {
                    key: internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(
                        key,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    value: Self::ValueAtRaw(this, entry),
                    details: Self::DetailsAt(this, entry),
                    _of: std::marker::PhantomData,
                };
                SwissNameDictionary_Rehash_Entry::<Isolate>::op_assign(
                    __Cr_vector_Entry_ee66f::op_index(data, data_index as usize),
                    &raw mut t_2,
                );
                data_index = data_index.wrapping_add(1);
            }
            enum_index += 1;
        }
        Self::Initialize_Isolate(this, isolate, Self::meta_table(this), Self::Capacity(this));
        let mut new_enum_index: u32 = 0;
        Self::SetNumberOfElements(this, __Cr_vector_Entry_ee66f::size(data) as u32);
        for e in rt::each(__Cr_vector_Entry_ee66f::begin(data).__i_, __Cr_vector_Entry_ee66f::end(data).__i_) {
            let new_entry = Self::AddInternal(this, (*e).key, (*e).value, (*e).details);
            // TODO(v8::11388) Investigate ways of hoisting the branching needed to
            // select the correct meta table entry size (based on the capacity of the
            // table) out of the loop.
            Self::SetEntryForEnumerationIndex(this, new_enum_index, new_entry);
            new_enum_index = new_enum_index.wrapping_add(1);
        }
    }

    pub unsafe fn Rehash_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate) {
        if Self::Capacity(this) == 0 {
            return;
        }
        let dummy = SwissNameDictionary_Rehash_Entry::<LocalIsolate> {
            key: <internal_Tagged_c3d49<Name>>::new(),
            value: Tagged_Object::new(),
            details: PropertyDetails::Empty(property_cell_type::kNoCell),
            _of: std::marker::PhantomData,
        };
        rt::local!(data, __Cr_vector_Entry_489b9);
        __Cr_vector_Entry_489b9::ctor_usize_Entry_ref(data, Self::NumberOfElements(this) as usize, &raw const dummy);
        let _data = rt::guard(data);
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let mut data_index: u32 = 0;
        let mut enum_index: u32 = 0;
        while enum_index < Self::UsedCapacity(this) {
            'next: {
                let entry = Self::EntryForEnumerationIndex(this, enum_index);
                let mut key = Tagged_Object::new();
                if !Self::ToKey(this, roots, entry, &raw mut key) {
                    break 'next;
                }
                let mut t_2 = SwissNameDictionary_Rehash_Entry::<LocalIsolate> {
                    key: internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(
                        key,
                        SourceLocation::CurrentIfDebug(),
                    ),
                    value: Self::ValueAtRaw(this, entry),
                    details: Self::DetailsAt(this, entry),
                    _of: std::marker::PhantomData,
                };
                SwissNameDictionary_Rehash_Entry::<LocalIsolate>::op_assign(
                    __Cr_vector_Entry_489b9::op_index(data, data_index as usize),
                    &raw mut t_2,
                );
                data_index = data_index.wrapping_add(1);
            }
            enum_index += 1;
        }
        Self::Initialize_LocalIsolate(this, isolate, Self::meta_table(this), Self::Capacity(this));
        let mut new_enum_index: u32 = 0;
        Self::SetNumberOfElements(this, __Cr_vector_Entry_489b9::size(data) as u32);
        for e in rt::each(__Cr_vector_Entry_489b9::begin(data).__i_, __Cr_vector_Entry_489b9::end(data).__i_) {
            let new_entry = Self::AddInternal(this, (*e).key, (*e).value, (*e).details);
            // TODO(v8::11388) Investigate ways of hoisting the branching needed to
            // select the correct meta table entry size (based on the capacity of the
            // table) out of the loop.
            Self::SetEntryForEnumerationIndex(this, new_enum_index, new_entry);
            new_enum_index = new_enum_index.wrapping_add(1);
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionary_Rehash_Entry<IsolateT> {
    pub key: internal_Tagged_c3d49<Name>,
    pub value: Tagged_Object,
    pub details: PropertyDetails,
    pub _of: std::marker::PhantomData<IsolateT>,
}

impl<IsolateT: Copy> SwissNameDictionary_Rehash_Entry<IsolateT> {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).key = (*p1).key;
        (*this).value = (*p1).value;
        (*this).details = (*p1).details;
        this
    }
}

impl SwissNameDictionary {
    /// TODO(emrich,v8:11388): This is almost an identical copy of
    /// HashTable<..>::NumberOfEnumerableProperties. Consolidate both versions
    /// elsewhere (e.g., hash-table-utils)?
    pub unsafe fn NumberOfEnumerableProperties(this: *mut Self) -> i32 {
        let roots = GetReadOnlyRoots();
        let mut result: i32 = 0;
        let mut range_1 = Self::IterateEntries(this);
        let mut begin_1 = SwissNameDictionary_IndexIterable::begin(&raw mut range_1);
        let end_1 = SwissNameDictionary_IndexIterable::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = SwissNameDictionary_IndexIterator::op_deref(&raw mut begin_1);
                let mut k = Tagged_Object::new();
                if !Self::ToKey_InternalIndex(this, roots, i, &raw mut k) {
                    break 'next;
                }
                if Object::FilterKey(k, ENUMERABLE_STRINGS) {
                    break 'next;
                }
                let details = Self::DetailsAt_InternalIndex(this, i);
                let attr = details.attributes();
                if (attr & ONLY_ENUMERABLE) == 0 {
                    result = result.wrapping_add(1);
                }
            }
            SwissNameDictionary_IndexIterator::op_inc(&raw mut begin_1);
        }
        result
    }

    /// TODO(emrich, v8:11388): This is almost an identical copy of
    /// Dictionary<..>::SlowReverseLookup. Consolidate both versions elsewhere (e.g.,
    /// hash-table-utils)?
    pub unsafe fn SlowReverseLookup(this: *mut Self, isolate: *mut Isolate, value: Tagged_Object) -> Tagged_Object {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let mut range_1 = Self::IterateEntries(this);
        let mut begin_1 = SwissNameDictionary_IndexIterable::begin(&raw mut range_1);
        let end_1 = SwissNameDictionary_IndexIterable::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let i = SwissNameDictionary_IndexIterator::op_deref(&raw mut begin_1);
                let mut k = Tagged_Object::new();
                if !Self::ToKey_InternalIndex(this, roots, i, &raw mut k) {
                    break 'next;
                }
                let e = Self::ValueAt(this, i);
                if e.base.op_eq::<1>(value.base) {
                    return k;
                }
            }
            SwissNameDictionary_IndexIterator::op_inc(&raw mut begin_1);
        }
        Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base)
    }
}

// The largest value we ever have to store in the enumeration table is
// Capacity() - 1. The largest value we ever have to store for the present or
// deleted element count is MaxUsableCapacity(Capacity()). All data in the
// meta table is unsigned. Using this, we verify the values of the constants
// |kMax1ByteMetaTableCapacity| and |kMax2ByteMetaTableCapacity|.
const _: () = assert!(SwissNameDictionary::kMax1ByteMetaTableCapacity - 1 <= u8::MAX as u32);

const _: () = assert!(SwissNameDictionary::kMax2ByteMetaTableCapacity - 1 <= u16::MAX as u32);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionary {
    pub base: HeapObject,
    pub hash_: u32,
    pub capacity_: u32,
    pub meta_table_: TaggedMember<ByteArray>,
    pub flexible_array_member_data_: [TaggedMember<Object>; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionary_IndexIterator {
    pub used_capacity_: u32,
    pub enum_index_: u32,
    pub dict__bytes: [u8; 8],
}

impl SwissNameDictionary_IndexIterator {
    /// This may be an empty handle, but only if the capacity of the table is
    /// 0 and pointer compression is disabled.
    #[inline(always)]
    pub unsafe fn dict_(&self) -> *mut DirectHandle<SwissNameDictionary> {
        &raw const self.dict__bytes as *mut DirectHandle<SwissNameDictionary>
    }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct SwissNameDictionary_IndexIterable {
    pub dict__bytes: [u8; 8],
}

impl SwissNameDictionary_IndexIterable {
    /// This may be an empty handle, but only if the capacity of the table is
    /// 0 and pointer compression is disabled.
    #[inline(always)]
    pub unsafe fn dict_(&self) -> *mut DirectHandle<SwissNameDictionary> {
        &raw const self.dict__bytes as *mut DirectHandle<SwissNameDictionary>
    }
}

impl SwissNameDictionary {
    /// Indicates that IterateEntries() returns entries ordered.
    pub const kIsOrderedDictionaryType: bool = true;

    /// Only used in CSA/Torque, where indices are actual integers. In C++,
    /// InternalIndex::NotFound() is always used instead.
    pub const kNotFoundSentinel: i32 = -1;

    pub const kGroupWidth: u32 = GroupSse2Impl::kWidth as u32;

    pub const kUseSIMD: bool = Self::kGroupWidth == 16;

    /// Note that 0 is also a valid capacity. Changing this value to a smaller one
    /// may make some padding necessary in the data layout.
    pub const kInitialCapacity: u32 = kSwissNameDictionaryInitialCapacity;

    /// Defines how many kTaggedSize sized values are associcated which each entry
    /// in the data table.
    pub const kDataTableEntryCount: u32 = 2;

    pub const kDataTableKeyEntryIndex: u32 = 0;

    pub const kDataTableValueEntryIndex: u32 = Self::kDataTableKeyEntryIndex + 1;

    /// Field indices describing the layout of the meta table: A field index of i
    /// means that the corresponding meta table entry resides at an offset of {i *
    /// sizeof(uintX_t)} bytes from the beginning of the meta table. Here, the X in
    /// uintX_t can be 8, 16, or 32, and depends on the capacity of the overall
    /// SwissNameDictionary. See the section "Meta table" in the comment at the
    /// beginning of the SwissNameDictionary class in this file.
    pub const kMetaTableElementCountFieldIndex: u32 = 0;

    pub const kMetaTableDeletedElementCountFieldIndex: u32 = 1;

    /// Field index of the first entry of the enumeration table (which is part of
    /// the meta table).
    pub const kMetaTableEnumerationDataStartIndex: u32 = 2;

    /// The maximum capacity of any SwissNameDictionary whose meta table can use 1
    /// byte per entry.
    pub const kMax1ByteMetaTableCapacity: u32 = 1 << 8;

    /// The maximum capacity of any SwissNameDictionary whose meta table can use 2
    /// bytes per entry.
    pub const kMax2ByteMetaTableCapacity: u32 = 1 << 16;

    #[inline]
    pub unsafe fn data_table(this: *mut Self) -> *mut [TaggedMember<Object>; 0] {
        &raw mut (*this).flexible_array_member_data_
    }
}

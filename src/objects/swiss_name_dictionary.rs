// Copyright 2021 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/swiss-name-dictionary-inl.h, src/objects/swiss-name-dictionary.cc, src/objects/swiss-name-dictionary.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__bit::bit_ceil::bit_ceil_u32;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{allocation_type, kOneByteSize, kSwissNameDictionaryInitialCapacity, kTaggedSize};
use crate::src::copies::lib::__vector::vector::{__Cr_vector_Entry_489b9, __Cr_vector_Entry_ee66f};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle_Name, DirectHandle_Object, DirectHandle_SwissNameDictionary, Handle_SwissNameDictionary,
    direct_handle_SwissNameDictionary,
};
use crate::src::heap::factory_base::{FactoryBase_Factory, FactoryBase_LocalFactory};
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::objects::casting::Cast_Name_Object_Tagged;
use crate::src::objects::fixed_primitive_array::PrimitiveArrayBase_ByteArray_u8;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER_SCOPE, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{
    ENUMERABLE_STRINGS, ONLY_ENUMERABLE, PropertyAttributes, PropertyDetails, property_cell_type,
};
use crate::src::objects::slots::MemsetTagged_CompressedObjectSlot;
use crate::src::objects::swiss_hash_table_helpers::{
    BitMask_u32_16, GroupSse2Impl, H1, H2, ProbeSequence_16, kDeleted, kEmpty, op_ne,
};
use crate::src::objects::tagged::{
    Tagged_ByteArray, Tagged_MaybeObject, Tagged_Name, Tagged_Object, Tagged_SwissNameDictionary,
};
use crate::src::objects::tagged_field::{TaggedMember_ByteArray, TaggedMember_Object};
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots};
use crate::src::utils::memcopy::MemCopy;

impl SwissNameDictionary {
    #[inline]
    pub unsafe fn CtrlTable(this: *mut Self) -> *mut i8 {
        HeapObject::field_address(this as *const HeapObject, Self::CtrlTableStartOffset(Self::Capacity(this)) as usize)
            as *mut i8
    }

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

    // static
    #[inline]
    pub unsafe fn DataTableSize(capacity: u32) -> u32 {
        capacity.wrapping_mul(kTaggedSize as u32).wrapping_mul(Self::kDataTableEntryCount)
    }

    // static
    #[inline]
    pub unsafe fn CtrlTableSize(capacity: u32) -> u32 {
        // Doing + |kGroupWidth| due to the copy of first group at the end of control
        // table.
        capacity.wrapping_add(Self::kGroupWidth).wrapping_mul(kOneByteSize as u32)
    }

    // static
    #[inline]
    pub unsafe fn SizeFor(capacity: u32) -> u32 {
        Self::PropertyDetailsTableStartOffset(capacity).wrapping_add(capacity)
    }

    // We use 7/8th as maximum load factor for non-special cases.
    // For 16-wide groups, that gives an average of two empty slots per group.
    // Similar to Abseil's CapacityToGrowth.
    // static
    #[inline]
    pub unsafe fn MaxUsableCapacity(capacity: u32) -> u32 {
        if GroupSse2Impl::kWidth == 8 && capacity == 4 {
            // If the group size is 16 we can fully utilize capacity 4: There will be
            // enough kEmpty entries in the ctrl table.
            return 3;
        }
        capacity.wrapping_sub(capacity / 8)
    }

    // Returns |at_least_space_for| * 8/7 for non-special cases. Similar to Abseil's
    // GrowthToLowerboundCapacity.
    // static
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
        let non_normalized: u32 = at_least_space_for.wrapping_add(at_least_space_for / 7);
        bit_ceil_u32(non_normalized)
    }

    #[inline]
    pub unsafe fn EntryForEnumerationIndex(this: *mut Self, enumeration_index: u32) -> u32 {
        Self::GetMetaTableField(this, Self::kMetaTableEnumerationDataStartIndex.wrapping_add(enumeration_index))
    }

    #[inline]
    pub unsafe fn SetEntryForEnumerationIndex(this: *mut Self, enumeration_index: u32, entry: u32) {
        Self::SetMetaTableField(this, Self::kMetaTableEnumerationDataStartIndex.wrapping_add(enumeration_index), entry);
    }

    #[inline]
    pub unsafe fn FindEntry_Isolate(this: *mut Self, isolate: *mut Isolate, key: Tagged_Object) -> InternalIndex {
        let name = Cast_Name_Object_Tagged(key, SourceLocation::CurrentIfDebug());
        let hash = Name::hash(name.op_arrow());
        let ctrl = Self::CtrlTable(this);
        let mut seq = Self::probe(hash, Self::Capacity(this));
        // At this point, seq.offset() denotes the index of the first bucket in the
        // first group to probe. Note that this doesn't have to be divisible by
        // |kGroupWidth|, but can have any value between 0 (inclusive) and Capacity()
        // (exclusive).
        loop {
            let g = GroupSse2Impl::new(ctrl.offset(seq.offset() as isize));
            let range_1: BitMask_u32_16 = g.Match(H2(hash) as u8);
            let mut begin_1: BitMask_u32_16 = range_1.begin();
            let end_1: BitMask_u32_16 = range_1.end();
            while op_ne(begin_1, end_1) {
                let i: i32 = begin_1.op_deref();
                let candidate_entry: u32 = seq.offset_i32(i);
                let candidate_key = Self::KeyAt(this, candidate_entry);
                // This key matching is SwissNameDictionary specific!
                if candidate_key.base.op_eq_1_usize(key.base) {
                    return InternalIndex::new(candidate_entry as usize);
                }
                BitMask_u32_16::op_inc(&raw mut begin_1);
            }
            if g.MatchEmpty().to_bool() {
                return InternalIndex::NotFound();
            }
            // The following selects the next group to probe. Note that seq.offset()
            // always advances by a multiple of |kGroupWidth|, modulo Capacity(). This
            // is done in a way such that we visit Capacity() / |kGroupWidth|
            // non-overlapping (!) groups before we would visit the same group (or
            // bucket) again.
            ProbeSequence_16::next(&raw mut seq);
        }
    }

    #[inline]
    pub unsafe fn FindEntry_Isolate_DirectHandle_Object(
        this: *mut Self,
        isolate: *mut Isolate,
        key: DirectHandle_Object,
    ) -> InternalIndex {
        Self::FindEntry_Isolate(this, isolate, key.op_deref())
    }

    #[inline]
    pub unsafe fn LoadFromDataTable(this: *mut Self, entry: u32, data_offset: u32) -> Tagged_Object {
        TaggedMember_Object::Relaxed_Load(
            (Self::data_table(this) as *mut TaggedMember_Object)
                .offset(entry.wrapping_mul(Self::kDataTableEntryCount).wrapping_add(data_offset) as isize),
        )
    }

    #[inline]
    pub unsafe fn StoreToDataTable(this: *mut Self, entry: u32, data_offset: u32, data: Tagged_Object) {
        TaggedMember_Object::Relaxed_Store(
            (Self::data_table(this) as *mut TaggedMember_Object)
                .offset(entry.wrapping_mul(Self::kDataTableEntryCount).wrapping_add(data_offset) as isize),
            this as *mut HeapObject,
            data,
            UPDATE_WRITE_BARRIER,
        );
    }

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

    // This version can be called on empty buckets.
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
        let encoded_details = *Self::PropertyDetailsTable(this).offset(entry as isize);
        PropertyDetails::FromByte(encoded_details)
    }

    #[inline]
    pub unsafe fn DetailsAt_InternalIndex(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        Self::DetailsAt(this, entry.as_uint32())
    }

    // static
    #[inline]
    pub unsafe fn EnsureGrowable_Isolate_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle_SwissNameDictionary,
    ) -> DirectHandle_SwissNameDictionary {
        let capacity = Self::Capacity(table.op_arrow().op_arrow().op_arrow());
        if Self::UsedCapacity(table.op_arrow().op_arrow().op_arrow()) < Self::MaxUsableCapacity(capacity) {
            // We have room for at least one more entry, nothing to do.
            return table;
        }
        let new_capacity: u32 = if capacity == 0 { Self::kInitialCapacity } else { capacity.wrapping_mul(2) };
        Self::Rehash_Isolate_DirectHandle(isolate, table, new_capacity)
    }

    #[inline]
    pub unsafe fn EnsureGrowable_Isolate_Handle(
        isolate: *mut Isolate,
        table: Handle_SwissNameDictionary,
    ) -> Handle_SwissNameDictionary {
        let capacity = Self::Capacity(table.op_arrow().op_arrow());
        if Self::UsedCapacity(table.op_arrow().op_arrow()) < Self::MaxUsableCapacity(capacity) {
            // We have room for at least one more entry, nothing to do.
            return table;
        }
        let new_capacity: u32 = if capacity == 0 { Self::kInitialCapacity } else { capacity.wrapping_mul(2) };
        Self::Rehash_Isolate_Handle(isolate, table, new_capacity)
    }

    #[inline]
    pub unsafe fn GetCtrl(this: *mut Self, entry: u32) -> i8 { *Self::CtrlTable(this).offset(entry as isize) }

    #[inline]
    pub unsafe fn SetCtrl(this: *mut Self, entry: u32, h: i8) {
        let capacity = Self::Capacity(this);
        let ctrl = Self::CtrlTable(this);
        *ctrl.offset(entry as isize) = h;
        let mask: u32 = capacity.wrapping_sub(1);
        let copy_entry: u32 = (entry.wrapping_sub(GroupSse2Impl::kWidth as u32) & mask)
            .wrapping_add(1)
            .wrapping_add((GroupSse2Impl::kWidth - 1) as u32 & mask);
        *ctrl.offset(copy_entry as isize) = h;
    }

    // static
    #[inline]
    pub unsafe fn FindFirstEmpty(this: *mut Self, hash: u32) -> u32 {
        let mut seq = Self::probe(hash, Self::Capacity(this));
        loop {
            let g = GroupSse2Impl::new(Self::CtrlTable(this).offset(seq.offset() as isize));
            let mask: BitMask_u32_16 = g.MatchEmpty();
            if mask.to_bool() {
                // Note that picking the lowest bit set here means using the leftmost
                // empty bucket in the group. Here, "left" means smaller entry/bucket
                // index.
                return seq.offset_i32(mask.LowestBitSet());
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

    // static
    #[inline]
    pub unsafe fn SetMetaTableField_u8(meta_table: Tagged_ByteArray, field_index: u32, value: u32) {
        let raw_data =
            PrimitiveArrayBase_ByteArray_u8::begin(meta_table.op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8);
        *raw_data.offset(field_index as isize) = value as u8;
    }

    #[inline]
    pub unsafe fn SetMetaTableField_u32(meta_table: Tagged_ByteArray, field_index: u32, value: u32) {
        let raw_data =
            PrimitiveArrayBase_ByteArray_u8::begin(meta_table.op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8)
                as *mut u32;
        *raw_data.offset(field_index as isize) = value;
    }

    #[inline]
    pub unsafe fn SetMetaTableField_u16(meta_table: Tagged_ByteArray, field_index: u32, value: u32) {
        let raw_data =
            PrimitiveArrayBase_ByteArray_u8::begin(meta_table.op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8)
                as *mut u16;
        *raw_data.offset(field_index as isize) = value as u16;
    }

    // static
    #[inline]
    pub unsafe fn GetMetaTableField_u8(meta_table: Tagged_ByteArray, field_index: u32) -> u32 {
        let raw_data =
            PrimitiveArrayBase_ByteArray_u8::begin(meta_table.op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8);
        *raw_data.offset(field_index as isize) as u32
    }

    #[inline]
    pub unsafe fn GetMetaTableField_u32(meta_table: Tagged_ByteArray, field_index: u32) -> u32 {
        let raw_data =
            PrimitiveArrayBase_ByteArray_u8::begin(meta_table.op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8)
                as *mut u32;
        *raw_data.offset(field_index as isize)
    }

    #[inline]
    pub unsafe fn GetMetaTableField_u16(meta_table: Tagged_ByteArray, field_index: u32) -> u32 {
        let raw_data =
            PrimitiveArrayBase_ByteArray_u8::begin(meta_table.op_arrow() as *mut PrimitiveArrayBase_ByteArray_u8)
                as *mut u16;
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
        key_candidate.base.op_ne_1_usize(roots.the_hole_value().base.base.base)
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

    // static
    #[inline]
    pub unsafe fn Add_Isolate_DirectHandle(
        isolate: *mut Isolate,
        original_table: DirectHandle_SwissNameDictionary,
        key: DirectHandle_Name,
        value: DirectHandle_Object,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> DirectHandle_SwissNameDictionary {
        let table = Self::EnsureGrowable_Isolate_DirectHandle(isolate, original_table);
        let raw_table: Tagged_SwissNameDictionary = table.op_deref();
        let nof = Self::NumberOfElements(raw_table.op_arrow());
        let nod = Self::NumberOfDeletedElements(raw_table.op_arrow());
        let new_enum_index: u32 = nof.wrapping_add(nod);
        let new_entry = Self::AddInternal(raw_table.op_arrow(), key.op_deref(), value.op_deref(), details);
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
        original_table: Handle_SwissNameDictionary,
        key: DirectHandle_Name,
        value: DirectHandle_Object,
        details: PropertyDetails,
        entry_out: *mut InternalIndex,
    ) -> Handle_SwissNameDictionary {
        let table = Self::EnsureGrowable_Isolate_Handle(isolate, original_table);
        let raw_table: Tagged_SwissNameDictionary = table.op_deref();
        let nof = Self::NumberOfElements(raw_table.op_arrow());
        let nod = Self::NumberOfDeletedElements(raw_table.op_arrow());
        let new_enum_index: u32 = nof.wrapping_add(nod);
        let new_entry = Self::AddInternal(raw_table.op_arrow(), key.op_deref(), value.op_deref(), details);
        Self::SetNumberOfElements(raw_table.op_arrow(), nof.wrapping_add(1));
        Self::SetEntryForEnumerationIndex(raw_table.op_arrow(), new_enum_index, new_entry);
        if !entry_out.is_null() {
            *entry_out = InternalIndex::new(new_entry as usize);
        }
        table
    }

    #[inline]
    pub unsafe fn AddInternal(
        this: *mut Self,
        key: Tagged_Name,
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
        target
    }

    pub unsafe fn Initialize_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        meta_table: Tagged_ByteArray,
        capacity: u32,
    ) {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Self::SetCapacity(this, capacity);
        Self::SetHash(this, PropertyArray::kNoHashSentinel);
        rt::memset(Self::CtrlTable(this) as *mut rt::c_void, kEmpty as i32, Self::CtrlTableSize(capacity) as usize);
        if capacity > 0 {
            MemsetTagged_CompressedObjectSlot(
                HeapObject::RawField(this as *const HeapObject, Self::DataTableStartOffset() as i32).base,
                Tagged_MaybeObject::new_ReadOnly_TheHole(roots.the_hole_value()),
                capacity.wrapping_mul(Self::kDataTableEntryCount) as usize,
            );
        }
        Self::set_meta_table(this, meta_table, UPDATE_WRITE_BARRIER);
        Self::SetNumberOfElements(this, 0);
        Self::SetNumberOfDeletedElements(this, 0);
    }

    pub unsafe fn Initialize_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        meta_table: Tagged_ByteArray,
        capacity: u32,
    ) {
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        Self::SetCapacity(this, capacity);
        Self::SetHash(this, PropertyArray::kNoHashSentinel);
        rt::memset(Self::CtrlTable(this) as *mut rt::c_void, kEmpty as i32, Self::CtrlTableSize(capacity) as usize);
        if capacity > 0 {
            MemsetTagged_CompressedObjectSlot(
                HeapObject::RawField(this as *const HeapObject, Self::DataTableStartOffset() as i32).base,
                Tagged_MaybeObject::new_ReadOnly_TheHole(roots.the_hole_value()),
                capacity.wrapping_mul(Self::kDataTableEntryCount) as usize,
            );
        }
        Self::set_meta_table(this, meta_table, UPDATE_WRITE_BARRIER);
        Self::SetNumberOfElements(this, 0);
        Self::SetNumberOfDeletedElements(this, 0);
    }
}

impl SwissNameDictionary_IndexIterator {
    #[inline]
    pub unsafe fn new(dict: DirectHandle_SwissNameDictionary, start: u32) -> Self {
        let mut this = Self { used_capacity_: 0, enum_index_: start, dict__bytes: [0; 8] };
        *this.dict_() = dict;
        if dict.is_null() {
            this.used_capacity_ = 0;
        } else {
            this.used_capacity_ = SwissNameDictionary::UsedCapacity(dict.op_arrow().op_arrow().op_arrow());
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
            (*(*this).dict_()).op_arrow().op_arrow().op_arrow(),
            (*this).enum_index_,
        ) as usize)
    }
}

impl SwissNameDictionary_IndexIterable {
    #[inline]
    pub unsafe fn new(dict: DirectHandle_SwissNameDictionary) -> Self {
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
                SwissNameDictionary::UsedCapacity((*(*this).dict_()).op_arrow().op_arrow().op_arrow()),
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
            return SwissNameDictionary_IndexIterable::new(DirectHandle_SwissNameDictionary::null());
        }
        let isolate = Isolate::Current();
        SwissNameDictionary_IndexIterable::new(direct_handle_SwissNameDictionary(
            Tagged_SwissNameDictionary::new_SwissNameDictionary_ptr(this),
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

    // static
    #[inline]
    pub unsafe fn PrefixOffset() -> u32 { size_of::<HeapObject>() as u32 }

    // static
    #[inline]
    pub unsafe fn CapacityOffset() -> u32 { Self::PrefixOffset().wrapping_add(size_of::<u32>() as u32) }

    // static
    #[inline]
    pub unsafe fn MetaTablePointerOffset() -> u32 { Self::CapacityOffset().wrapping_add(size_of::<u32>() as u32) }

    // static
    #[inline]
    pub unsafe fn DataTableStartOffset() -> u32 { Self::MetaTablePointerOffset().wrapping_add(kTaggedSize as u32) }

    // static
    #[inline]
    pub unsafe fn DataTableEndOffset(capacity: u32) -> u32 { Self::CtrlTableStartOffset(capacity) }

    // static
    #[inline]
    pub unsafe fn CtrlTableStartOffset(capacity: u32) -> u32 {
        Self::DataTableStartOffset().wrapping_add(Self::DataTableSize(capacity))
    }

    // static
    #[inline]
    pub unsafe fn PropertyDetailsTableStartOffset(capacity: u32) -> u32 {
        Self::CtrlTableStartOffset(capacity).wrapping_add(Self::CtrlTableSize(capacity))
    }

    // static
    #[inline]
    pub unsafe fn MaxCapacity() -> u32 {
        let kPerEntrySize =
            ((Self::kDataTableEntryCount * kTaggedSize as u32 + kOneByteSize as u32 + kOneByteSize as u32) as usize
                + size_of::<u32>()) as u32;
        let result: u32 = 38347920;
        result
    }

    // static
    #[inline]
    pub unsafe fn IsFull(c: i8) -> bool { c >= 0 }

    // static
    #[inline]
    pub unsafe fn probe(hash: u32, capacity: u32) -> ProbeSequence_16 {
        // If |capacity| is 0, we must produce 1 here, such that the - 1 below
        // yields 0, which is the correct modulo mask for a table of capacity 0.
        let non_zero_capacity: u32 = capacity | (capacity == 0) as u32;
        ProbeSequence_16::new(H1(hash), non_zero_capacity.wrapping_sub(1))
    }

    #[inline]
    pub unsafe fn meta_table(this: *const Self) -> Tagged_ByteArray { (*this).meta_table_.load() }

    #[inline]
    pub unsafe fn set_meta_table(this: *mut Self, value: Tagged_ByteArray, mode: WriteBarrierMode) {
        TaggedMember_ByteArray::store(&raw mut (*this).meta_table_, this as *mut HeapObject, value, mode);
    }

    // static
    pub unsafe fn DeleteEntry_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle_SwissNameDictionary,
        entry: InternalIndex,
    ) -> DirectHandle_SwissNameDictionary {
        let i: u32 = entry.as_uint32();
        Self::SetCtrl(table.op_arrow().op_arrow().op_arrow(), i, kDeleted);
        Self::ClearDataTableEntry(table.op_arrow().op_arrow().op_arrow(), isolate, i);
        let nof = Self::NumberOfElements(table.op_arrow().op_arrow().op_arrow());
        Self::SetNumberOfElements(table.op_arrow().op_arrow().op_arrow(), nof.wrapping_sub(1));
        let nod = Self::NumberOfDeletedElements(table.op_arrow().op_arrow().op_arrow());
        Self::SetNumberOfDeletedElements(table.op_arrow().op_arrow().op_arrow(), nod.wrapping_add(1));
        // TODO(v8:11388) Abseil's flat_hash_map doesn't shrink on deletion, but may
        // decide on addition to do an in-place rehash to remove deleted elements. We
        // shrink on deletion here to follow what NameDictionary and
        // OrderedNameDictionary do. We should investigate which approach works
        // better.
        Self::Shrink_DirectHandle(isolate, table)
    }

    pub unsafe fn DeleteEntry_Handle(
        isolate: *mut Isolate,
        table: Handle_SwissNameDictionary,
        entry: InternalIndex,
    ) -> Handle_SwissNameDictionary {
        let i: u32 = entry.as_uint32();
        Self::SetCtrl(table.op_arrow().op_arrow(), i, kDeleted);
        Self::ClearDataTableEntry(table.op_arrow().op_arrow(), isolate, i);
        let nof = Self::NumberOfElements(table.op_arrow().op_arrow());
        Self::SetNumberOfElements(table.op_arrow().op_arrow(), nof.wrapping_sub(1));
        let nod = Self::NumberOfDeletedElements(table.op_arrow().op_arrow());
        Self::SetNumberOfDeletedElements(table.op_arrow().op_arrow(), nod.wrapping_add(1));
        // TODO(v8:11388) Abseil's flat_hash_map doesn't shrink on deletion, but may
        // decide on addition to do an in-place rehash to remove deleted elements. We
        // shrink on deletion here to follow what NameDictionary and
        // OrderedNameDictionary do. We should investigate which approach works
        // better.
        Self::Shrink_Handle(isolate, table)
    }

    // static
    pub unsafe fn Rehash_Isolate_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle_SwissNameDictionary,
        new_capacity: u32,
    ) -> DirectHandle_SwissNameDictionary {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let new_table = DirectHandle_SwissNameDictionary::new_SwissNameDictionary(
            FactoryBase_Factory::NewSwissNameDictionaryWithCapacity(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                new_capacity,
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.op_deref().base) {
                    allocation_type::kYoung
                } else {
                    allocation_type::kOld
                },
            ),
        );
        let mut new_enum_index: u32 = 0;
        Self::SetNumberOfElements(
            new_table.op_arrow().op_arrow().op_arrow(),
            Self::NumberOfElements(table.op_arrow().op_arrow().op_arrow()),
        );
        let mut enum_index: u32 = 0;
        while enum_index < Self::UsedCapacity(table.op_arrow().op_arrow().op_arrow()) {
            let entry = Self::EntryForEnumerationIndex(table.op_arrow().op_arrow().op_arrow(), enum_index);
            let mut key = Tagged_Object::new();
            if Self::ToKey(table.op_arrow().op_arrow().op_arrow(), roots, entry, &raw mut key) {
                let value = Self::ValueAtRaw(table.op_arrow().op_arrow().op_arrow(), entry);
                let details = Self::DetailsAt(table.op_arrow().op_arrow().op_arrow(), entry);
                let new_entry = Self::AddInternal(
                    new_table.op_arrow().op_arrow().op_arrow(),
                    Cast_Name_Object_Tagged(key, SourceLocation::CurrentIfDebug()),
                    value,
                    details,
                );
                // TODO(v8::11388) Investigate ways of hoisting the branching needed to
                // select the correct meta table entry size (based on the capacity of the
                // table) out of the loop.
                Self::SetEntryForEnumerationIndex(
                    new_table.op_arrow().op_arrow().op_arrow(),
                    new_enum_index,
                    new_entry,
                );
                new_enum_index = new_enum_index.wrapping_add(1);
            }
            enum_index = enum_index.wrapping_add(1);
        }
        Self::SetHash(new_table.op_arrow().op_arrow().op_arrow(), Self::Hash(table.op_arrow().op_arrow().op_arrow()));
        new_table
    }

    pub unsafe fn Rehash_Isolate_Handle(
        isolate: *mut Isolate,
        table: Handle_SwissNameDictionary,
        new_capacity: u32,
    ) -> Handle_SwissNameDictionary {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        let new_table = FactoryBase_Factory::NewSwissNameDictionaryWithCapacity(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            new_capacity,
            if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.op_deref().base) {
                allocation_type::kYoung
            } else {
                allocation_type::kOld
            },
        );
        let mut new_enum_index: u32 = 0;
        Self::SetNumberOfElements(new_table.op_arrow().op_arrow(), Self::NumberOfElements(table.op_arrow().op_arrow()));
        let mut enum_index: u32 = 0;
        while enum_index < Self::UsedCapacity(table.op_arrow().op_arrow()) {
            let entry = Self::EntryForEnumerationIndex(table.op_arrow().op_arrow(), enum_index);
            let mut key = Tagged_Object::new();
            if Self::ToKey(table.op_arrow().op_arrow(), roots, entry, &raw mut key) {
                let value = Self::ValueAtRaw(table.op_arrow().op_arrow(), entry);
                let details = Self::DetailsAt(table.op_arrow().op_arrow(), entry);
                let new_entry = Self::AddInternal(
                    new_table.op_arrow().op_arrow(),
                    Cast_Name_Object_Tagged(key, SourceLocation::CurrentIfDebug()),
                    value,
                    details,
                );
                // TODO(v8::11388) Investigate ways of hoisting the branching needed to
                // select the correct meta table entry size (based on the capacity of the
                // table) out of the loop.
                Self::SetEntryForEnumerationIndex(new_table.op_arrow().op_arrow(), new_enum_index, new_entry);
                new_enum_index = new_enum_index.wrapping_add(1);
            }
            enum_index = enum_index.wrapping_add(1);
        }
        Self::SetHash(new_table.op_arrow().op_arrow(), Self::Hash(table.op_arrow().op_arrow()));
        new_table
    }

    pub unsafe fn Rehash_LocalIsolate_DirectHandle(
        isolate: *mut LocalIsolate,
        table: DirectHandle_SwissNameDictionary,
        new_capacity: u32,
    ) -> DirectHandle_SwissNameDictionary {
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let new_table = DirectHandle_SwissNameDictionary::new_SwissNameDictionary(
            FactoryBase_LocalFactory::NewSwissNameDictionaryWithCapacity(
                LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
                new_capacity,
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.op_deref().base) {
                    allocation_type::kYoung
                } else {
                    allocation_type::kOld
                },
            ),
        );
        let mut new_enum_index: u32 = 0;
        Self::SetNumberOfElements(
            new_table.op_arrow().op_arrow().op_arrow(),
            Self::NumberOfElements(table.op_arrow().op_arrow().op_arrow()),
        );
        let mut enum_index: u32 = 0;
        while enum_index < Self::UsedCapacity(table.op_arrow().op_arrow().op_arrow()) {
            let entry = Self::EntryForEnumerationIndex(table.op_arrow().op_arrow().op_arrow(), enum_index);
            let mut key = Tagged_Object::new();
            if Self::ToKey(table.op_arrow().op_arrow().op_arrow(), roots, entry, &raw mut key) {
                let value = Self::ValueAtRaw(table.op_arrow().op_arrow().op_arrow(), entry);
                let details = Self::DetailsAt(table.op_arrow().op_arrow().op_arrow(), entry);
                let new_entry = Self::AddInternal(
                    new_table.op_arrow().op_arrow().op_arrow(),
                    Cast_Name_Object_Tagged(key, SourceLocation::CurrentIfDebug()),
                    value,
                    details,
                );
                // TODO(v8::11388) Investigate ways of hoisting the branching needed to
                // select the correct meta table entry size (based on the capacity of the
                // table) out of the loop.
                Self::SetEntryForEnumerationIndex(
                    new_table.op_arrow().op_arrow().op_arrow(),
                    new_enum_index,
                    new_entry,
                );
                new_enum_index = new_enum_index.wrapping_add(1);
            }
            enum_index = enum_index.wrapping_add(1);
        }
        Self::SetHash(new_table.op_arrow().op_arrow().op_arrow(), Self::Hash(table.op_arrow().op_arrow().op_arrow()));
        new_table
    }

    pub unsafe fn Rehash_LocalIsolate_Handle(
        isolate: *mut LocalIsolate,
        table: Handle_SwissNameDictionary,
        new_capacity: u32,
    ) -> Handle_SwissNameDictionary {
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        let new_table = FactoryBase_LocalFactory::NewSwissNameDictionaryWithCapacity(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            new_capacity,
            if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.op_deref().base) {
                allocation_type::kYoung
            } else {
                allocation_type::kOld
            },
        );
        let mut new_enum_index: u32 = 0;
        Self::SetNumberOfElements(new_table.op_arrow().op_arrow(), Self::NumberOfElements(table.op_arrow().op_arrow()));
        let mut enum_index: u32 = 0;
        while enum_index < Self::UsedCapacity(table.op_arrow().op_arrow()) {
            let entry = Self::EntryForEnumerationIndex(table.op_arrow().op_arrow(), enum_index);
            let mut key = Tagged_Object::new();
            if Self::ToKey(table.op_arrow().op_arrow(), roots, entry, &raw mut key) {
                let value = Self::ValueAtRaw(table.op_arrow().op_arrow(), entry);
                let details = Self::DetailsAt(table.op_arrow().op_arrow(), entry);
                let new_entry = Self::AddInternal(
                    new_table.op_arrow().op_arrow(),
                    Cast_Name_Object_Tagged(key, SourceLocation::CurrentIfDebug()),
                    value,
                    details,
                );
                // TODO(v8::11388) Investigate ways of hoisting the branching needed to
                // select the correct meta table entry size (based on the capacity of the
                // table) out of the loop.
                Self::SetEntryForEnumerationIndex(new_table.op_arrow().op_arrow(), new_enum_index, new_entry);
                new_enum_index = new_enum_index.wrapping_add(1);
            }
            enum_index = enum_index.wrapping_add(1);
        }
        Self::SetHash(new_table.op_arrow().op_arrow(), Self::Hash(table.op_arrow().op_arrow()));
        new_table
    }

    pub unsafe fn EqualsForTesting(this: *mut Self, other: Tagged_SwissNameDictionary) -> bool {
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
            if Self::KeyAt(this, i).base.op_ne_1_usize(Self::KeyAt(other.op_arrow(), i).base)
                || Self::ValueAtRaw(this, i).base.op_ne_1_usize(Self::ValueAtRaw(other.op_arrow(), i).base)
            {
                return false;
            }
            if Self::IsFull(Self::GetCtrl(this, i)) {
                if Self::DetailsAt(this, i).op_ne(Self::DetailsAt(other.op_arrow(), i)) {
                    return false;
                }
            }
            i = i.wrapping_add(1);
        }
        for i in 0..Self::UsedCapacity(this) {
            if Self::EntryForEnumerationIndex(this, i) != Self::EntryForEnumerationIndex(other.op_arrow(), i) {
                return false;
            }
        }
        true
    }

    // static
    pub unsafe fn ShallowCopy(
        isolate: *mut Isolate,
        table: DirectHandle_SwissNameDictionary,
    ) -> DirectHandle_SwissNameDictionary {
        if Self::Capacity(table.op_arrow().op_arrow().op_arrow()) == 0 {
            return table;
        }
        let capacity = Self::Capacity(table.op_arrow().op_arrow().op_arrow());
        let used_capacity = Self::UsedCapacity(table.op_arrow().op_arrow().op_arrow());
        let new_table = DirectHandle_SwissNameDictionary::new_SwissNameDictionary(
            FactoryBase_Factory::NewSwissNameDictionaryWithCapacity(
                Isolate::factory(isolate) as *mut FactoryBase_Factory,
                capacity,
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.op_deref().base) {
                    allocation_type::kYoung
                } else {
                    allocation_type::kOld
                },
            ),
        );
        Self::SetHash(new_table.op_arrow().op_arrow().op_arrow(), Self::Hash(table.op_arrow().op_arrow().op_arrow()));
        let no_gc = DisallowGarbageCollection::new();
        let mut mode = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(
            &raw mut mode,
            new_table.op_arrow().op_arrow().op_arrow() as *mut HeapObject,
            no_gc,
        );
        let _mode = rt::guard(&raw mut mode);
        if WriteBarrierModeScope::op_deref(&raw mut mode) as i32 == SKIP_WRITE_BARRIER_SCOPE as i32 {
            // Copy data table and ctrl table, which are stored next to each other.
            let original_start = HeapObject::field_address(
                table.op_arrow().op_arrow().op_arrow() as *const HeapObject,
                Self::DataTableStartOffset() as usize,
            ) as *mut rt::c_void;
            let new_table_start = HeapObject::field_address(
                new_table.op_arrow().op_arrow().op_arrow() as *const HeapObject,
                Self::DataTableStartOffset() as usize,
            ) as *mut rt::c_void;
            let bytes_to_copy = Self::DataTableSize(capacity).wrapping_add(Self::CtrlTableSize(capacity)) as usize;
            MemCopy(new_table_start, original_start, bytes_to_copy);
        } else {
            // We may have to trigger write barriers when copying the data table.
            for i in 0..capacity {
                let key = Self::KeyAt(table.op_arrow().op_arrow().op_arrow(), i);
                let value = Self::ValueAtRaw(table.op_arrow().op_arrow().op_arrow(), i);
                // Cannot use SetKey/ValueAtPut because they don't accept the hole as data
                // to store.
                Self::StoreToDataTable(
                    new_table.op_arrow().op_arrow().op_arrow(),
                    i,
                    Self::kDataTableKeyEntryIndex,
                    key,
                );
                Self::StoreToDataTable(
                    new_table.op_arrow().op_arrow().op_arrow(),
                    i,
                    Self::kDataTableValueEntryIndex,
                    value,
                );
            }
            let original_ctrl_table = Self::CtrlTable(table.op_arrow().op_arrow().op_arrow()) as *mut rt::c_void;
            let new_ctrl_table = Self::CtrlTable(new_table.op_arrow().op_arrow().op_arrow()) as *mut rt::c_void;
            MemCopy(new_ctrl_table, original_ctrl_table, Self::CtrlTableSize(capacity) as usize);
        }
        // PropertyDetails table may contain uninitialized data for unused slots.
        for i in 0..capacity {
            if Self::IsFull(Self::GetCtrl(table.op_arrow().op_arrow().op_arrow(), i)) {
                Self::DetailsAtPut(
                    new_table.op_arrow().op_arrow().op_arrow(),
                    i,
                    Self::DetailsAt(table.op_arrow().op_arrow().op_arrow(), i),
                );
            }
        }
        // Meta table is only initialized for the first 2 + UsedCapacity() entries,
        // where size of each entry depends on table capacity.
        let size_per_meta_table_entry = Self::MetaTableSizePerEntryFor(capacity);
        let meta_table_used_bytes: u32 = 2u32.wrapping_add(used_capacity).wrapping_mul(size_per_meta_table_entry);
        MemCopy(
            PrimitiveArrayBase_ByteArray_u8::begin(
                Self::meta_table(new_table.op_arrow().op_arrow().op_arrow()).op_arrow()
                    as *mut PrimitiveArrayBase_ByteArray_u8,
            ) as *mut rt::c_void,
            PrimitiveArrayBase_ByteArray_u8::begin(Self::meta_table(table.op_arrow().op_arrow().op_arrow()).op_arrow()
                as *mut PrimitiveArrayBase_ByteArray_u8) as *const rt::c_void,
            meta_table_used_bytes as usize,
        );
        new_table
    }

    // static
    pub unsafe fn Shrink_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle_SwissNameDictionary,
    ) -> DirectHandle_SwissNameDictionary {
        let nof = Self::NumberOfElements(table.op_arrow().op_arrow().op_arrow());
        let capacity = Self::Capacity(table.op_arrow().op_arrow().op_arrow());
        if nof >= capacity >> 2 {
            return table;
        }
        let new_capacity: u32 = (capacity / 2).max(Self::kInitialCapacity);
        Self::Rehash_Isolate_DirectHandle(isolate, table, new_capacity)
    }

    pub unsafe fn Shrink_Handle(
        isolate: *mut Isolate,
        table: Handle_SwissNameDictionary,
    ) -> Handle_SwissNameDictionary {
        let nof = Self::NumberOfElements(table.op_arrow().op_arrow());
        let capacity = Self::Capacity(table.op_arrow().op_arrow());
        if nof >= capacity >> 2 {
            return table;
        }
        let new_capacity: u32 = (capacity / 2).max(Self::kInitialCapacity);
        Self::Rehash_Isolate_Handle(isolate, table, new_capacity)
    }

    // TODO(v8::11388) Copying all data into a std::vector and then re-adding into
    // the table doesn't seem like a good algorithm. Abseil's Swiss Tables come with
    // a clever algorithm for re-hashing in place: It first changes the control
    // table, effectively changing the roles of full, empty and deleted buckets. It
    // then moves each entry to its new bucket by swapping entries (see
    // drop_deletes_without_resize in Abseil's raw_hash_set.h). This algorithm could
    // generally adapted to work on our insertion order preserving implementation,
    // too. However, it would require a mapping from hash table buckets back to
    // enumeration indices. This could either be be created in this function
    // (requiring a vector with Capacity() entries and a separate pass over the
    // enumeration table) or by creating this backwards mapping ahead of time and
    // storing it somewhere in the main table or the meta table, for those
    // SwissNameDictionaries that we know will be in-place rehashed, most notably
    // those stored in the snapshot.
    pub unsafe fn Rehash_Isolate(this: *mut Self, isolate: *mut Isolate) {
        if Self::Capacity(this) == 0 {
            return;
        }
        let dummy = SwissNameDictionary_Rehash_Isolate_Entry {
            key: Tagged_Name::new(),
            value: Tagged_Object::new(),
            details: PropertyDetails::Empty(property_cell_type::kNoCell),
        };
        let mut data = rt::room!(__Cr_vector_Entry_ee66f);
        __Cr_vector_Entry_ee66f::ctor(&raw mut data, Self::NumberOfElements(this) as usize, &raw const dummy);
        let _data = rt::guard(&raw mut data);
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
                let mut t_2: SwissNameDictionary_Rehash_Isolate_Entry = SwissNameDictionary_Rehash_Isolate_Entry {
                    key: Cast_Name_Object_Tagged(key, SourceLocation::CurrentIfDebug()),
                    value: Self::ValueAtRaw(this, entry),
                    details: Self::DetailsAt(this, entry),
                };
                SwissNameDictionary_Rehash_Isolate_Entry::op_assign(
                    __Cr_vector_Entry_ee66f::op_index(&raw mut data, data_index as usize),
                    &raw mut t_2,
                );
                data_index = data_index.wrapping_add(1);
            }
            enum_index = enum_index.wrapping_add(1);
        }
        Self::Initialize_Isolate(this, isolate, Self::meta_table(this), Self::Capacity(this));
        let mut new_enum_index: u32 = 0;
        Self::SetNumberOfElements(this, __Cr_vector_Entry_ee66f::size(&raw const data) as u32);
        for e in rt::each(
            __Cr_vector_Entry_ee66f::begin(&raw mut data).__i_,
            __Cr_vector_Entry_ee66f::end(&raw mut data).__i_,
        ) {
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
        let dummy = SwissNameDictionary_Rehash_LocalIsolate_Entry {
            key: Tagged_Name::new(),
            value: Tagged_Object::new(),
            details: PropertyDetails::Empty(property_cell_type::kNoCell),
        };
        let mut data = rt::room!(__Cr_vector_Entry_489b9);
        __Cr_vector_Entry_489b9::ctor(&raw mut data, Self::NumberOfElements(this) as usize, &raw const dummy);
        let _data = rt::guard(&raw mut data);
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
                let mut t_2: SwissNameDictionary_Rehash_LocalIsolate_Entry =
                    SwissNameDictionary_Rehash_LocalIsolate_Entry {
                        key: Cast_Name_Object_Tagged(key, SourceLocation::CurrentIfDebug()),
                        value: Self::ValueAtRaw(this, entry),
                        details: Self::DetailsAt(this, entry),
                    };
                SwissNameDictionary_Rehash_LocalIsolate_Entry::op_assign(
                    __Cr_vector_Entry_489b9::op_index(&raw mut data, data_index as usize),
                    &raw mut t_2,
                );
                data_index = data_index.wrapping_add(1);
            }
            enum_index = enum_index.wrapping_add(1);
        }
        Self::Initialize_LocalIsolate(this, isolate, Self::meta_table(this), Self::Capacity(this));
        let mut new_enum_index: u32 = 0;
        Self::SetNumberOfElements(this, __Cr_vector_Entry_489b9::size(&raw const data) as u32);
        for e in rt::each(
            __Cr_vector_Entry_489b9::begin(&raw mut data).__i_,
            __Cr_vector_Entry_489b9::end(&raw mut data).__i_,
        ) {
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
pub struct SwissNameDictionary_Rehash_LocalIsolate_Entry {
    pub key: Tagged_Name,
    pub value: Tagged_Object,
    pub details: PropertyDetails,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionary_Rehash_Isolate_Entry {
    pub key: Tagged_Name,
    pub value: Tagged_Object,
    pub details: PropertyDetails,
}

impl SwissNameDictionary_Rehash_Isolate_Entry {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).key = (*p1).key;
        (*this).value = (*p1).value;
        (*this).details = (*p1).details;
        this
    }
}

impl SwissNameDictionary_Rehash_LocalIsolate_Entry {
    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *mut Self) -> *mut Self {
        (*this).key = (*p1).key;
        (*this).value = (*p1).value;
        (*this).details = (*p1).details;
        this
    }
}

impl SwissNameDictionary {
    // TODO(emrich,v8:11388): This is almost an identical copy of
    // HashTable<..>::NumberOfEnumerableProperties. Consolidate both versions
    // elsewhere (e.g., hash-table-utils)?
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
                let attr: PropertyAttributes = details.attributes();
                if (attr as i32 & ONLY_ENUMERABLE as i32) == 0 {
                    result = result.wrapping_add(1);
                }
            }
            SwissNameDictionary_IndexIterator::op_inc(&raw mut begin_1);
        }
        result
    }

    // TODO(emrich, v8:11388): This is almost an identical copy of
    // Dictionary<..>::SlowReverseLookup. Consolidate both versions elsewhere (e.g.,
    // hash-table-utils)?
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
                if e.base.op_eq_1_usize(value.base) {
                    return k;
                }
            }
            SwissNameDictionary_IndexIterator::op_inc(&raw mut begin_1);
        }
        Tagged_Object::new_TaggedImpl_1_usize(roots.undefined_value().base.base.base)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionary {
    pub base: HeapObject,
    pub hash_: u32,
    pub capacity_: u32,
    pub meta_table_: TaggedMember_ByteArray,
    pub flexible_array_member_data_: [TaggedMember_Object; 0],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwissNameDictionary_IndexIterator {
    pub used_capacity_: u32,
    pub enum_index_: u32,
    pub dict__bytes: [u8; 8],
}

impl SwissNameDictionary_IndexIterator {
    // This may be an empty handle, but only if the capacity of the table is
    // 0 and pointer compression is disabled.
    #[inline(always)]
    pub unsafe fn dict_(&self) -> *mut DirectHandle_SwissNameDictionary {
        (&raw const *self as *mut u8).add(8) as *mut DirectHandle_SwissNameDictionary
    }
}

#[repr(C, align(4))]
#[derive(Clone, Copy)]
pub struct SwissNameDictionary_IndexIterable {
    pub dict__bytes: [u8; 8],
}

impl SwissNameDictionary_IndexIterable {
    // This may be an empty handle, but only if the capacity of the table is
    // 0 and pointer compression is disabled.
    #[inline(always)]
    pub unsafe fn dict_(&self) -> *mut DirectHandle_SwissNameDictionary {
        &raw const *self as *mut DirectHandle_SwissNameDictionary
    }
}

impl SwissNameDictionary {
    // Indicates that IterateEntries() returns entries ordered.
    pub const kIsOrderedDictionaryType: bool = true;

    // Only used in CSA/Torque, where indices are actual integers. In C++,
    // InternalIndex::NotFound() is always used instead.
    pub const kNotFoundSentinel: i32 = -1;

    pub const kGroupWidth: u32 = GroupSse2Impl::kWidth as u32;

    pub const kUseSIMD: bool = Self::kGroupWidth == 16;

    // Note that 0 is also a valid capacity. Changing this value to a smaller one
    // may make some padding necessary in the data layout.
    pub const kInitialCapacity: u32 = kSwissNameDictionaryInitialCapacity;

    // Defines how many kTaggedSize sized values are associcated which each entry
    // in the data table.
    pub const kDataTableEntryCount: u32 = 2;

    pub const kDataTableKeyEntryIndex: u32 = 0;

    pub const kDataTableValueEntryIndex: u32 = Self::kDataTableKeyEntryIndex + 1;

    // Field indices describing the layout of the meta table: A field index of i
    // means that the corresponding meta table entry resides at an offset of {i *
    // sizeof(uintX_t)} bytes from the beginning of the meta table. Here, the X in
    // uintX_t can be 8, 16, or 32, and depends on the capacity of the overall
    // SwissNameDictionary. See the section "Meta table" in the comment at the
    // beginning of the SwissNameDictionary class in this file.
    pub const kMetaTableElementCountFieldIndex: u32 = 0;

    pub const kMetaTableDeletedElementCountFieldIndex: u32 = 1;

    // Field index of the first entry of the enumeration table (which is part of
    // the meta table).
    pub const kMetaTableEnumerationDataStartIndex: u32 = 2;

    // The maximum capacity of any SwissNameDictionary whose meta table can use 1
    // byte per entry.
    pub const kMax1ByteMetaTableCapacity: u32 = 1 << 8;

    // The maximum capacity of any SwissNameDictionary whose meta table can use 2
    // bytes per entry.
    pub const kMax2ByteMetaTableCapacity: u32 = 1 << 16;

    #[inline]
    pub unsafe fn data_table(this: *mut Self) -> *mut [TaggedMember_Object; 0] {
        &raw mut (*this).flexible_array_member_data_
    }
}

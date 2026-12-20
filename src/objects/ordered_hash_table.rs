// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/ordered-hash-table-inl.h, src/objects/ordered-hash-table.cc, src/objects/ordered-hash-table.h

use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__bit::bit_ceil::bit_ceil_u32;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::macros::RoundUp;
use crate::src::common::globals::{
    AllocationType, allocation_type, kOneByteSize, kSmallOrderedHashMapMinCapacity, kSmallOrderedHashSetMinCapacity,
    kTaggedSize,
};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::macros::RoundUp_i32;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::handles::maybe_handles::{MaybeDirectHandle, MaybeHandle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::{
    Cast_Smi_Object_Tagged, internal_Cast_T_SourceLocation_520_d4b93,
    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15, internal_Cast_Tagged_Object_SourceLocation_520_19179,
};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, kDefaultMode};
use crate::src::objects::heap_object::{
    HeapObject, IsName, IsOrderedHashMap, IsOrderedHashSet_Tagged_HeapObject, IsSmallOrderedHashMap,
    IsSmallOrderedHashSet, IsSmallOrderedNameDictionary,
};
use crate::src::objects::hole::TheHole;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_collection::{JSMapIterator, JSSetIterator};
use crate::src::objects::js_collection_iterator::{JSCollectionIterator, OrderedHashTableIterator};
use crate::src::objects::keys::{GetKeysConversion, get_keys_conversion};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::number_string_cache::SmiStringCache;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{IsHashTableHole, IsTheHole, IsTheHole_Tagged_HeapObject, IsUndefined};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{PropertyDetails, property_cell_type};
use crate::src::objects::slots::MemsetTagged_T;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::InternalizedString;
use crate::src::objects::tagged::{ReadOnly, Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::{TaggedField, TaggedMember};
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots, RootIndex, RootsTable, root_index};

impl SmallOrderedHashTableImpl<SmallOrderedHashMap> {
    #[inline(always)]
    pub unsafe fn internal_KeyAt_InternalIndex_const_071b5(this: *const Self, entry: InternalIndex) -> Tagged_Object {
        let entry_offset =
            Self::internal_GetDataEntryOffset_i32_i32_const_efe27(this, entry.as_int(), SmallOrderedHashMap::kKeyIndex);
        <TaggedField<Object>>::internal_load_Tagged_HeapObject_i32_07ce6(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            entry_offset,
        )
    }

    #[inline(always)]
    pub unsafe fn internal_GetDataEntry_i32_i32_94c28(
        this: *mut Self,
        entry: i32,
        relative_index: i32,
    ) -> Tagged_Object {
        let entry_offset = Self::internal_GetDataEntryOffset_i32_i32_const_efe27(this, entry, relative_index);
        <TaggedField<Object>>::internal_load_Tagged_HeapObject_i32_07ce6(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            entry_offset,
        )
    }

    pub unsafe fn internal_SetDataEntry_i32_i32_Tagged_Object_b05cc(
        this: *mut Self,
        entry: i32,
        relative_index: i32,
        value: Tagged_Object,
    ) {
        let entry_offset = Self::internal_GetDataEntryOffset_i32_i32_const_efe27(this, entry, relative_index);
        <TaggedField<Object>>::Relaxed_Store_Tagged_HeapObject_i32_Tagged_Object(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            entry_offset,
            value,
        );
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base,
            HeapObject::RawMaybeWeakField(
                <internal_Tagged_c3d49<SmallOrderedHashTableImpl<SmallOrderedHashMap>>>::new_T(this).op_arrow()
                    as *const HeapObject,
                entry_offset,
            ),
            value,
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn internal_Allocate_Isolate_ptr_i32_AllocationType_cfee1(
        isolate: *mut Isolate,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle<SmallOrderedHashMap> {
        Factory::NewSmallOrderedHashMap(Isolate::factory(isolate), capacity, allocation)
    }

    pub unsafe fn internal_Initialize_Isolate_ptr_i32_67921(this: *mut Self, isolate: *mut Isolate, capacity: i32) {
        let num_buckets = capacity / SmallOrderedHashTable::kLoadFactor;
        let num_chains = capacity;
        Self::internal_SetNumberOfBuckets_i32_02400(this, num_buckets);
        Self::internal_SetNumberOfElements_i32_eb953(this, 0);
        Self::internal_SetNumberOfDeletedElements_i32_474d1(this, 0);
        rt::memset_inline(
            HeapObject::field_address(
                &raw const (*this).base.base,
                Self::internal_PaddingOffset_acab3::<{ SmallOrderedHashMap::kPrefixSize }>() as usize,
            ) as *mut rt::c_void,
            0i32,
            Self::internal_PaddingSize_f3695::<{ SmallOrderedHashMap::kPrefixSize }>(),
        );
        let hashtable_start = Self::internal_GetHashTableStartAddress_i32_const_c8930(this, capacity);
        rt::memset(
            hashtable_start as *mut u8 as *mut rt::c_void,
            SmallOrderedHashTable::kNotFound as i32,
            num_buckets.wrapping_add(num_chains) as usize,
        );
        MemsetTagged_T::<CompressedObjectSlot>(
            HeapObject::RawField(
                &raw const (*this).base.base,
                Self::internal_DataTableStartOffset_01423::<{ SmallOrderedHashMap::kPrefixSize }>(),
            )
            .base,
            Tagged_MaybeObject::internal_new_T_674_a92d7::<TheHole>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value(),
            ),
            capacity.wrapping_mul(SmallOrderedHashMap::kEntrySize) as usize,
        );
    }

    /// Returns a true if the OrderedHashTable contains the key
    pub unsafe fn internal_HasKey_Isolate_ptr_DirectHandle_Object_26584(
        this: *mut Self,
        isolate: *mut Isolate,
        key: DirectHandle<Object>,
    ) -> bool {
        Self::internal_FindEntry_Isolate_ptr_Tagged_Object_510ba(this, isolate, key.internal_op_deref_const_1a7e3())
            .is_found()
    }

    /// Returns a true value if the table contains the key and
    /// the key has been deleted. This does not shrink the table.
    pub unsafe fn Delete(
        isolate: *mut Isolate,
        table: internal_Tagged_c3d49<SmallOrderedHashMap>,
        key: Tagged_Object,
    ) -> bool {
        let entry =
            Self::internal_FindEntry_Isolate_ptr_Tagged_Object_510ba(table.op_arrow() as *mut Self, isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let nof = Self::internal_NumberOfElements_const_3321b(table.op_arrow() as *const Self);
        let nod = Self::internal_NumberOfDeletedElements_const_2bb3c(table.op_arrow() as *const Self);
        let the_hole = Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value().base.base.base,
        );
        for j in 0..SmallOrderedHashMap::kEntrySize {
            Self::internal_SetDataEntry_i32_i32_Tagged_Object_b05cc(
                table.op_arrow() as *mut Self,
                entry.as_int(),
                j,
                the_hole,
            );
        }
        Self::internal_SetNumberOfElements_i32_eb953(table.op_arrow() as *mut Self, nof.wrapping_sub(1));
        Self::internal_SetNumberOfDeletedElements_i32_474d1(table.op_arrow() as *mut Self, nod.wrapping_add(1));
        true
    }

    pub unsafe fn Rehash(
        isolate: *mut Isolate,
        table: Handle<SmallOrderedHashMap>,
        new_capacity: i32,
    ) -> Handle<SmallOrderedHashMap> {
        let new_table = Self::internal_Allocate_Isolate_ptr_i32_AllocationType_cfee1(
            isolate,
            new_capacity,
            if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.internal_op_deref_const_a21ff().base) {
                allocation_type::kYoung
            } else {
                allocation_type::kOld
            },
        );
        let mut new_entry: i32 = 0;
        let mut range_1 =
            Self::internal_IterateEntries_21ac6(table.internal_op_arrow_const_e867b().op_arrow() as *mut Self);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let old_entry = InternalIndex::op_deref(&raw mut begin_1);
                let key = Self::internal_KeyAt_InternalIndex_const_071b5(
                    table.internal_op_arrow_const_e867b().op_arrow() as *const Self,
                    old_entry,
                );
                if IsTheHole(key) {
                    break 'next;
                }
                let hash = Smi::ToInt(Object::GetHash(key));
                let bucket = Self::internal_HashToBucket_i32_const_6da4c(
                    new_table.internal_op_arrow_const_e867b().op_arrow() as *const Self,
                    hash,
                );
                let chain = Self::internal_GetFirstEntry_i32_const_029af(
                    new_table.internal_op_arrow_const_e867b().op_arrow() as *const Self,
                    bucket,
                );
                Self::internal_SetFirstEntry_i32_u8_844ba(
                    new_table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                    bucket,
                    new_entry as u8,
                );
                Self::internal_SetNextEntry_i32_i32_90e9b(
                    new_table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                    new_entry,
                    chain,
                );
                for i in 0..SmallOrderedHashMap::kEntrySize {
                    let value = Self::internal_GetDataEntry_i32_i32_94c28(
                        table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                        old_entry.as_int(),
                        i,
                    );
                    Self::internal_SetDataEntry_i32_i32_Tagged_Object_b05cc(
                        new_table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                        new_entry,
                        i,
                        value,
                    );
                }
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::internal_SetNumberOfElements_i32_eb953(
            new_table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
            Self::internal_NumberOfElements_const_3321b(table.internal_op_arrow_const_e867b().op_arrow() as *const Self),
        );
        new_table
    }

    pub unsafe fn Shrink(isolate: *mut Isolate, table: Handle<SmallOrderedHashMap>) -> Handle<SmallOrderedHashMap> {
        let nof = Self::internal_NumberOfElements_const_3321b(
            table.internal_op_arrow_const_e867b().op_arrow() as *const Self
        );
        let capacity =
            Self::internal_Capacity_const_62cd9(table.internal_op_arrow_const_e867b().op_arrow() as *const Self);
        if nof >= capacity >> 2 {
            return table;
        }
        SmallOrderedHashMap::Rehash(isolate, table, capacity / 2)
    }

    /// Returns an SmallOrderedHashTable (possibly |table|) with enough
    /// space to add at least one new element. Returns empty handle if
    /// we've already reached MaxCapacity.
    pub unsafe fn Grow(isolate: *mut Isolate, table: Handle<SmallOrderedHashMap>) -> MaybeHandle<SmallOrderedHashMap> {
        let capacity =
            Self::internal_Capacity_const_62cd9(table.internal_op_arrow_const_e867b().op_arrow() as *const Self);
        let mut new_capacity = capacity;
        // Don't need to grow if we can simply clear out deleted entries instead.
        // TODO(gsathya): Compact in place, instead of allocating a new table.
        if Self::internal_NumberOfDeletedElements_const_2bb3c(
            table.internal_op_arrow_const_e867b().op_arrow() as *const Self
        ) < capacity >> 1
        {
            new_capacity = capacity << 1;
            // The max capacity of our table is 254. We special case for 256 to
            // account for our growth strategy, otherwise we would only fill up
            // to 128 entries in our table.
            if new_capacity == SmallOrderedHashTable::kGrowthHack {
                new_capacity = SmallOrderedHashTable::kMaxCapacity;
            }
            // We need to migrate to a bigger hash table.
            if new_capacity > SmallOrderedHashTable::kMaxCapacity {
                return MaybeHandle::<SmallOrderedHashMap>::new();
            }
        }
        MaybeHandle::<SmallOrderedHashMap>::new_T_39::<SmallOrderedHashMap>(SmallOrderedHashMap::Rehash(
            isolate,
            table,
            new_capacity,
        ))
    }

    pub unsafe fn internal_FindEntry_Isolate_ptr_Tagged_Object_510ba(
        this: *mut Self,
        isolate: *mut Isolate,
        key: Tagged_Object,
    ) -> InternalIndex {
        let hash = Object::GetHash(key);
        if IsUndefined(hash) {
            return InternalIndex::NotFound();
        }
        // Walk the chain in the bucket to find the key.
        let mut raw_entry = Self::internal_HashToFirstEntry_i32_const_21a33(this, Smi::ToInt(hash));
        while raw_entry != SmallOrderedHashTable::kNotFound as i32 {
            let entry = InternalIndex::new(raw_entry as usize);
            let candidate_key = Self::internal_KeyAt_InternalIndex_const_071b5(this, entry);
            if Object::SameValueZero(candidate_key, key) {
                return entry;
            }
            raw_entry = Self::internal_GetNextEntry_i32_const_ca647(this, raw_entry);
        }
        InternalIndex::NotFound()
    }

    /// Returns total size in bytes required for a table of given
    /// capacity.
    #[inline]
    pub unsafe fn internal_SizeFor_i32_688d9(capacity: i32) -> i32 {
        let data_table_size =
            Self::internal_DataTableSizeFor_i32_0f87d::<{ SmallOrderedHashMap::kEntrySize }>(capacity);
        let hash_table_size = capacity / SmallOrderedHashTable::kLoadFactor;
        let chain_table_size = capacity;
        let total_size = Self::internal_DataTableStartOffset_01423::<{ SmallOrderedHashMap::kPrefixSize }>()
            .wrapping_add(data_table_size)
            .wrapping_add(hash_table_size)
            .wrapping_add(chain_table_size);
        RoundUp_i32(total_size, kTaggedSize as isize)
    }

    /// Returns the number elements that can fit into the allocated table.
    #[inline]
    pub unsafe fn internal_Capacity_const_62cd9(this: *const Self) -> i32 {
        let capacity =
            Self::internal_NumberOfBuckets_const_06f7f(this).wrapping_mul(SmallOrderedHashTable::kLoadFactor);
        capacity
    }

    /// Returns the number elements that are present in the table.
    #[inline]
    pub unsafe fn internal_NumberOfElements_const_3321b(this: *const Self) -> i32 {
        let nof_elements = (*(this as *const SmallOrderedHashMap)).number_of_elements_ as i32;
        nof_elements
    }

    #[inline]
    pub unsafe fn internal_NumberOfDeletedElements_const_2bb3c(this: *const Self) -> i32 {
        let nof_deleted_elements = (*(this as *const SmallOrderedHashMap)).number_of_deleted_elements_ as i32;
        nof_deleted_elements
    }

    #[inline]
    pub unsafe fn internal_NumberOfBuckets_const_06f7f(this: *const Self) -> i32 {
        (*(this as *const SmallOrderedHashMap)).number_of_buckets_ as i32
    }

    #[inline]
    pub unsafe fn internal_IterateEntries_21ac6(this: *mut Self) -> InternalIndex_Range {
        InternalIndex_Range::new(Self::internal_UsedCapacity_const_b6342(this) as usize)
    }

    /// TODO(gsathya): Calculate all the various possible values for this
    /// at compile time since capacity can only be 4 different values.
    #[inline]
    pub unsafe fn internal_GetBucketsStartOffset_const_7b342(this: *const Self) -> i32 {
        let capacity = Self::internal_Capacity_const_62cd9(this);
        let data_table_size =
            Self::internal_DataTableSizeFor_i32_0f87d::<{ SmallOrderedHashMap::kEntrySize }>(capacity);
        Self::internal_DataTableStartOffset_01423::<{ SmallOrderedHashMap::kPrefixSize }>()
            .wrapping_add(data_table_size)
    }

    #[inline]
    pub unsafe fn internal_GetHashTableStartAddress_i32_const_c8930(this: *const Self, capacity: i32) -> usize {
        HeapObject::field_address(
            &raw const (*this).base.base,
            Self::internal_DataTableStartOffset_01423::<{ SmallOrderedHashMap::kPrefixSize }>().wrapping_add(
                Self::internal_DataTableSizeFor_i32_0f87d::<{ SmallOrderedHashMap::kEntrySize }>(capacity),
            ) as usize,
        )
    }

    #[inline]
    pub unsafe fn internal_SetFirstEntry_i32_u8_844ba(this: *mut Self, bucket: i32, value: u8) {
        Self::setByte(this, Self::internal_GetBucketsStartOffset_const_7b342(this), bucket, value);
    }

    #[inline]
    pub unsafe fn internal_GetFirstEntry_i32_const_029af(this: *const Self, bucket: i32) -> i32 {
        Self::getByte(this, Self::internal_GetBucketsStartOffset_const_7b342(this), bucket) as i32
    }

    /// TODO(gsathya): Calculate all the various possible values for this
    /// at compile time since capacity can only be 4 different values.
    #[inline]
    pub unsafe fn internal_GetChainTableOffset_const_86669(this: *const Self) -> i32 {
        let nof_buckets = Self::internal_NumberOfBuckets_const_06f7f(this);
        let capacity = nof_buckets.wrapping_mul(SmallOrderedHashTable::kLoadFactor);
        let data_table_size =
            Self::internal_DataTableSizeFor_i32_0f87d::<{ SmallOrderedHashMap::kEntrySize }>(capacity);
        let hash_table_size = nof_buckets;
        Self::internal_DataTableStartOffset_01423::<{ SmallOrderedHashMap::kPrefixSize }>()
            .wrapping_add(data_table_size)
            .wrapping_add(hash_table_size)
    }

    #[inline]
    pub unsafe fn internal_SetNextEntry_i32_i32_90e9b(this: *mut Self, entry: i32, next_entry: i32) {
        Self::setByte(this, Self::internal_GetChainTableOffset_const_86669(this), entry, next_entry as u8);
    }

    #[inline]
    pub unsafe fn internal_GetNextEntry_i32_const_ca647(this: *const Self, entry: i32) -> i32 {
        Self::getByte(this, Self::internal_GetChainTableOffset_const_86669(this), entry) as i32
    }

    #[inline]
    pub unsafe fn internal_HashToBucket_i32_const_6da4c(this: *const Self, hash: i32) -> i32 {
        hash & Self::internal_NumberOfBuckets_const_06f7f(this).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn internal_HashToFirstEntry_i32_const_21a33(this: *const Self, hash: i32) -> i32 {
        let bucket = Self::internal_HashToBucket_i32_const_6da4c(this, hash);
        let entry = Self::internal_GetFirstEntry_i32_const_029af(this, bucket);
        entry
    }

    #[inline]
    pub unsafe fn internal_SetNumberOfBuckets_i32_02400(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedHashMap)).number_of_buckets_ = num as u8;
    }

    #[inline]
    pub unsafe fn internal_SetNumberOfElements_i32_eb953(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedHashMap)).number_of_elements_ = num as u8;
    }

    #[inline]
    pub unsafe fn internal_SetNumberOfDeletedElements_i32_474d1(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedHashMap)).number_of_deleted_elements_ = num as u8;
    }

    #[inline]
    pub unsafe fn internal_GetDataEntryOffset_i32_i32_const_efe27(
        this: *const Self,
        entry: i32,
        relative_index: i32,
    ) -> i32 {
        let offset_in_datatable = entry.wrapping_mul(SmallOrderedHashMap::kEntrySize).wrapping_mul(kTaggedSize);
        let offset_in_entry = relative_index.wrapping_mul(kTaggedSize);
        Self::internal_DataTableStartOffset_01423::<{ SmallOrderedHashMap::kPrefixSize }>()
            .wrapping_add(offset_in_datatable)
            .wrapping_add(offset_in_entry)
    }

    #[inline]
    pub unsafe fn internal_UsedCapacity_const_b6342(this: *const Self) -> i32 {
        let used = Self::internal_NumberOfElements_const_3321b(this)
            .wrapping_add(Self::internal_NumberOfDeletedElements_const_2bb3c(this));
        used
    }
}

impl SmallOrderedHashTableImpl<SmallOrderedHashSet> {
    #[inline(always)]
    pub unsafe fn internal_KeyAt_InternalIndex_const_1a3f1(this: *const Self, entry: InternalIndex) -> Tagged_Object {
        let entry_offset =
            Self::internal_GetDataEntryOffset_i32_i32_const_bf87c(this, entry.as_int(), SmallOrderedHashSet::kKeyIndex);
        <TaggedField<Object>>::internal_load_Tagged_HeapObject_i32_07ce6(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            entry_offset,
        )
    }

    #[inline(always)]
    pub unsafe fn internal_GetDataEntry_i32_i32_8862e(
        this: *mut Self,
        entry: i32,
        relative_index: i32,
    ) -> Tagged_Object {
        let entry_offset = Self::internal_GetDataEntryOffset_i32_i32_const_bf87c(this, entry, relative_index);
        <TaggedField<Object>>::internal_load_Tagged_HeapObject_i32_07ce6(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            entry_offset,
        )
    }

    pub unsafe fn internal_SetDataEntry_i32_i32_Tagged_Object_1f93f(
        this: *mut Self,
        entry: i32,
        relative_index: i32,
        value: Tagged_Object,
    ) {
        let entry_offset = Self::internal_GetDataEntryOffset_i32_i32_const_bf87c(this, entry, relative_index);
        <TaggedField<Object>>::Relaxed_Store_Tagged_HeapObject_i32_Tagged_Object(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            entry_offset,
            value,
        );
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base,
            HeapObject::RawMaybeWeakField(
                <internal_Tagged_c3d49<SmallOrderedHashTableImpl<SmallOrderedHashSet>>>::new_T(this).op_arrow()
                    as *const HeapObject,
                entry_offset,
            ),
            value,
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn internal_Allocate_Isolate_ptr_i32_AllocationType_dec7f(
        isolate: *mut Isolate,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle<SmallOrderedHashSet> {
        Factory::NewSmallOrderedHashSet(Isolate::factory(isolate), capacity, allocation)
    }

    pub unsafe fn internal_Initialize_Isolate_ptr_i32_ccc2b(this: *mut Self, isolate: *mut Isolate, capacity: i32) {
        let num_buckets = capacity / SmallOrderedHashTable::kLoadFactor;
        let num_chains = capacity;
        Self::internal_SetNumberOfBuckets_i32_8cc82(this, num_buckets);
        Self::internal_SetNumberOfElements_i32_3b9de(this, 0);
        Self::internal_SetNumberOfDeletedElements_i32_12565(this, 0);
        rt::memset_inline(
            HeapObject::field_address(
                &raw const (*this).base.base,
                Self::internal_PaddingOffset_acab3::<{ SmallOrderedHashSet::kPrefixSize }>() as usize,
            ) as *mut rt::c_void,
            0i32,
            Self::internal_PaddingSize_f3695::<{ SmallOrderedHashSet::kPrefixSize }>(),
        );
        let hashtable_start = Self::internal_GetHashTableStartAddress_i32_const_76d69(this, capacity);
        rt::memset(
            hashtable_start as *mut u8 as *mut rt::c_void,
            SmallOrderedHashTable::kNotFound as i32,
            num_buckets.wrapping_add(num_chains) as usize,
        );
        MemsetTagged_T::<CompressedObjectSlot>(
            HeapObject::RawField(
                &raw const (*this).base.base,
                Self::internal_DataTableStartOffset_01423::<{ SmallOrderedHashSet::kPrefixSize }>(),
            )
            .base,
            Tagged_MaybeObject::internal_new_T_674_a92d7::<TheHole>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value(),
            ),
            (capacity * SmallOrderedHashSet::kEntrySize) as usize,
        );
    }

    pub unsafe fn internal_HasKey_Isolate_ptr_DirectHandle_Object_a6946(
        this: *mut Self,
        isolate: *mut Isolate,
        key: DirectHandle<Object>,
    ) -> bool {
        Self::internal_FindEntry_Isolate_ptr_Tagged_Object_9c139(this, isolate, key.internal_op_deref_const_1a7e3())
            .is_found()
    }

    pub unsafe fn Delete_Tagged_SmallOrderedHashSet(
        isolate: *mut Isolate,
        table: internal_Tagged_c3d49<SmallOrderedHashSet>,
        key: Tagged_Object,
    ) -> bool {
        let entry =
            Self::internal_FindEntry_Isolate_ptr_Tagged_Object_9c139(table.op_arrow() as *mut Self, isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let nof = Self::internal_NumberOfElements_const_f1675(table.op_arrow() as *const Self);
        let nod = Self::internal_NumberOfDeletedElements_const_06b4b(table.op_arrow() as *const Self);
        let the_hole = Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value().base.base.base,
        );
        for j in 0..SmallOrderedHashSet::kEntrySize {
            Self::internal_SetDataEntry_i32_i32_Tagged_Object_1f93f(
                table.op_arrow() as *mut Self,
                entry.as_int(),
                j,
                the_hole,
            );
        }
        Self::internal_SetNumberOfElements_i32_3b9de(table.op_arrow() as *mut Self, nof.wrapping_sub(1));
        Self::internal_SetNumberOfDeletedElements_i32_12565(table.op_arrow() as *mut Self, nod.wrapping_add(1));
        true
    }

    pub unsafe fn Rehash_Handle_SmallOrderedHashSet(
        isolate: *mut Isolate,
        table: Handle<SmallOrderedHashSet>,
        new_capacity: i32,
    ) -> Handle<SmallOrderedHashSet> {
        let new_table = Self::internal_Allocate_Isolate_ptr_i32_AllocationType_dec7f(
            isolate,
            new_capacity,
            if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.internal_op_deref_const_a21ff().base) {
                allocation_type::kYoung
            } else {
                allocation_type::kOld
            },
        );
        let mut new_entry: i32 = 0;
        let mut range_1 =
            Self::internal_IterateEntries_15a95(table.internal_op_arrow_const_e867b().op_arrow() as *mut Self);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let old_entry = InternalIndex::op_deref(&raw mut begin_1);
                let key = Self::internal_KeyAt_InternalIndex_const_1a3f1(
                    table.internal_op_arrow_const_e867b().op_arrow() as *const Self,
                    old_entry,
                );
                if IsTheHole(key) {
                    break 'next;
                }
                let hash = Smi::ToInt(Object::GetHash(key));
                let bucket = Self::internal_HashToBucket_i32_const_e693a(
                    new_table.internal_op_arrow_const_e867b().op_arrow() as *const Self,
                    hash,
                );
                let chain = Self::internal_GetFirstEntry_i32_const_a09aa(
                    new_table.internal_op_arrow_const_e867b().op_arrow() as *const Self,
                    bucket,
                );
                Self::internal_SetFirstEntry_i32_u8_56338(
                    new_table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                    bucket,
                    new_entry as u8,
                );
                Self::internal_SetNextEntry_i32_i32_e6ce6(
                    new_table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                    new_entry,
                    chain,
                );
                for i in 0..SmallOrderedHashSet::kEntrySize {
                    let value = Self::internal_GetDataEntry_i32_i32_8862e(
                        table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                        old_entry.as_int(),
                        i,
                    );
                    Self::internal_SetDataEntry_i32_i32_Tagged_Object_1f93f(
                        new_table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                        new_entry,
                        i,
                        value,
                    );
                }
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::internal_SetNumberOfElements_i32_3b9de(
            new_table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
            Self::internal_NumberOfElements_const_f1675(table.internal_op_arrow_const_e867b().op_arrow() as *const Self),
        );
        new_table
    }

    pub unsafe fn Shrink_Handle_SmallOrderedHashSet(
        isolate: *mut Isolate,
        table: Handle<SmallOrderedHashSet>,
    ) -> Handle<SmallOrderedHashSet> {
        let nof = Self::internal_NumberOfElements_const_f1675(
            table.internal_op_arrow_const_e867b().op_arrow() as *const Self
        );
        let capacity =
            Self::internal_Capacity_const_5a193(table.internal_op_arrow_const_e867b().op_arrow() as *const Self);
        if nof >= capacity >> 2 {
            return table;
        }
        SmallOrderedHashSet::Rehash(isolate, table, capacity / 2)
    }

    pub unsafe fn Grow_Handle_SmallOrderedHashSet(
        isolate: *mut Isolate,
        table: Handle<SmallOrderedHashSet>,
    ) -> MaybeHandle<SmallOrderedHashSet> {
        let capacity =
            Self::internal_Capacity_const_5a193(table.internal_op_arrow_const_e867b().op_arrow() as *const Self);
        let mut new_capacity = capacity;
        // Don't need to grow if we can simply clear out deleted entries instead.
        // TODO(gsathya): Compact in place, instead of allocating a new table.
        if Self::internal_NumberOfDeletedElements_const_06b4b(
            table.internal_op_arrow_const_e867b().op_arrow() as *const Self
        ) < capacity >> 1
        {
            new_capacity = capacity << 1;
            // The max capacity of our table is 254. We special case for 256 to
            // account for our growth strategy, otherwise we would only fill up
            // to 128 entries in our table.
            if new_capacity == SmallOrderedHashTable::kGrowthHack {
                new_capacity = SmallOrderedHashTable::kMaxCapacity;
            }
            // We need to migrate to a bigger hash table.
            if new_capacity > SmallOrderedHashTable::kMaxCapacity {
                return MaybeHandle::<SmallOrderedHashSet>::new();
            }
        }
        MaybeHandle::<SmallOrderedHashSet>::new_T_39::<SmallOrderedHashSet>(SmallOrderedHashSet::Rehash(
            isolate,
            table,
            new_capacity,
        ))
    }

    pub unsafe fn internal_FindEntry_Isolate_ptr_Tagged_Object_9c139(
        this: *mut Self,
        isolate: *mut Isolate,
        key: Tagged_Object,
    ) -> InternalIndex {
        let hash = Object::GetHash(key);
        if IsUndefined(hash) {
            return InternalIndex::NotFound();
        }
        // Walk the chain in the bucket to find the key.
        let mut raw_entry = Self::internal_HashToFirstEntry_i32_const_5ddd7(this, Smi::ToInt(hash));
        while raw_entry != SmallOrderedHashTable::kNotFound as i32 {
            let entry = InternalIndex::new(raw_entry as usize);
            let candidate_key = Self::internal_KeyAt_InternalIndex_const_1a3f1(this, entry);
            if Object::SameValueZero(candidate_key, key) {
                return entry;
            }
            raw_entry = Self::internal_GetNextEntry_i32_const_14b5d(this, raw_entry);
        }
        InternalIndex::NotFound()
    }

    #[inline]
    pub unsafe fn internal_SizeFor_i32_77b74(capacity: i32) -> i32 {
        let data_table_size = Self::internal_DataTableSizeFor_i32_8e13e(capacity);
        let hash_table_size = capacity / SmallOrderedHashTable::kLoadFactor;
        let chain_table_size = capacity;
        let total_size = Self::internal_DataTableStartOffset_01423::<{ SmallOrderedHashSet::kPrefixSize }>()
            .wrapping_add(data_table_size)
            .wrapping_add(hash_table_size)
            .wrapping_add(chain_table_size);
        RoundUp_i32(total_size, kTaggedSize as isize)
    }

    #[inline]
    pub unsafe fn internal_Capacity_const_5a193(this: *const Self) -> i32 {
        let capacity =
            Self::internal_NumberOfBuckets_const_6c81c(this).wrapping_mul(SmallOrderedHashTable::kLoadFactor);
        capacity
    }

    #[inline]
    pub unsafe fn internal_NumberOfElements_const_f1675(this: *const Self) -> i32 {
        let nof_elements = (*(this as *const SmallOrderedHashSet)).number_of_elements_ as i32;
        nof_elements
    }

    #[inline]
    pub unsafe fn internal_NumberOfDeletedElements_const_06b4b(this: *const Self) -> i32 {
        let nof_deleted_elements = (*(this as *const SmallOrderedHashSet)).number_of_deleted_elements_ as i32;
        nof_deleted_elements
    }

    #[inline]
    pub unsafe fn internal_NumberOfBuckets_const_6c81c(this: *const Self) -> i32 {
        (*(this as *const SmallOrderedHashSet)).number_of_buckets_ as i32
    }

    #[inline]
    pub unsafe fn internal_IterateEntries_15a95(this: *mut Self) -> InternalIndex_Range {
        InternalIndex_Range::new(Self::internal_UsedCapacity_const_9e103(this) as usize)
    }

    #[inline]
    pub unsafe fn internal_GetBucketsStartOffset_const_0dc3c(this: *const Self) -> i32 {
        let capacity = Self::internal_Capacity_const_5a193(this);
        let data_table_size = Self::internal_DataTableSizeFor_i32_8e13e(capacity);
        Self::internal_DataTableStartOffset_01423::<{ SmallOrderedHashSet::kPrefixSize }>()
            .wrapping_add(data_table_size)
    }

    #[inline]
    pub unsafe fn internal_GetHashTableStartAddress_i32_const_76d69(this: *const Self, capacity: i32) -> usize {
        HeapObject::field_address(
            &raw const (*this).base.base,
            Self::internal_DataTableStartOffset_01423::<{ SmallOrderedHashSet::kPrefixSize }>()
                .wrapping_add(Self::internal_DataTableSizeFor_i32_8e13e(capacity)) as usize,
        )
    }

    #[inline]
    pub unsafe fn internal_SetFirstEntry_i32_u8_56338(this: *mut Self, bucket: i32, value: u8) {
        Self::setByte(this, Self::internal_GetBucketsStartOffset_const_0dc3c(this), bucket, value);
    }

    #[inline]
    pub unsafe fn internal_GetFirstEntry_i32_const_a09aa(this: *const Self, bucket: i32) -> i32 {
        Self::getByte(this, Self::internal_GetBucketsStartOffset_const_0dc3c(this), bucket) as i32
    }

    #[inline]
    pub unsafe fn internal_GetChainTableOffset_const_09974(this: *const Self) -> i32 {
        let nof_buckets = Self::internal_NumberOfBuckets_const_6c81c(this);
        let capacity = nof_buckets.wrapping_mul(SmallOrderedHashTable::kLoadFactor);
        let data_table_size = Self::internal_DataTableSizeFor_i32_8e13e(capacity);
        let hash_table_size = nof_buckets;
        Self::internal_DataTableStartOffset_01423::<{ SmallOrderedHashSet::kPrefixSize }>()
            .wrapping_add(data_table_size)
            .wrapping_add(hash_table_size)
    }

    #[inline]
    pub unsafe fn internal_SetNextEntry_i32_i32_e6ce6(this: *mut Self, entry: i32, next_entry: i32) {
        Self::setByte(this, Self::internal_GetChainTableOffset_const_09974(this), entry, next_entry as u8);
    }

    #[inline]
    pub unsafe fn internal_GetNextEntry_i32_const_14b5d(this: *const Self, entry: i32) -> i32 {
        Self::getByte(this, Self::internal_GetChainTableOffset_const_09974(this), entry) as i32
    }

    #[inline]
    pub unsafe fn internal_HashToBucket_i32_const_e693a(this: *const Self, hash: i32) -> i32 {
        hash & Self::internal_NumberOfBuckets_const_6c81c(this).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn internal_HashToFirstEntry_i32_const_5ddd7(this: *const Self, hash: i32) -> i32 {
        let bucket = Self::internal_HashToBucket_i32_const_e693a(this, hash);
        let entry = Self::internal_GetFirstEntry_i32_const_a09aa(this, bucket);
        entry
    }

    #[inline]
    pub unsafe fn internal_SetNumberOfBuckets_i32_8cc82(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedHashSet)).number_of_buckets_ = num as u8;
    }

    #[inline]
    pub unsafe fn internal_SetNumberOfElements_i32_3b9de(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedHashSet)).number_of_elements_ = num as u8;
    }

    #[inline]
    pub unsafe fn internal_SetNumberOfDeletedElements_i32_12565(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedHashSet)).number_of_deleted_elements_ = num as u8;
    }

    #[inline]
    pub unsafe fn internal_DataTableSizeFor_i32_8e13e(capacity: i32) -> i32 {
        (capacity * SmallOrderedHashSet::kEntrySize).wrapping_mul(kTaggedSize)
    }

    #[inline]
    pub unsafe fn internal_GetDataEntryOffset_i32_i32_const_bf87c(
        this: *const Self,
        entry: i32,
        relative_index: i32,
    ) -> i32 {
        let offset_in_datatable = (entry * SmallOrderedHashSet::kEntrySize).wrapping_mul(kTaggedSize);
        let offset_in_entry = relative_index.wrapping_mul(kTaggedSize);
        Self::internal_DataTableStartOffset_01423::<{ SmallOrderedHashSet::kPrefixSize }>()
            .wrapping_add(offset_in_datatable)
            .wrapping_add(offset_in_entry)
    }

    #[inline]
    pub unsafe fn internal_UsedCapacity_const_9e103(this: *const Self) -> i32 {
        let used = Self::internal_NumberOfElements_const_f1675(this)
            .wrapping_add(Self::internal_NumberOfDeletedElements_const_06b4b(this));
        used
    }
}

impl SmallOrderedHashTableImpl<SmallOrderedNameDictionary> {
    #[inline(always)]
    pub unsafe fn internal_KeyAt_InternalIndex_const_e897a(this: *const Self, entry: InternalIndex) -> Tagged_Object {
        let entry_offset = Self::internal_GetDataEntryOffset_i32_i32_const_892ce(
            this,
            entry.as_int(),
            SmallOrderedNameDictionary::kKeyIndex,
        );
        <TaggedField<Object>>::internal_load_Tagged_HeapObject_i32_07ce6(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            entry_offset,
        )
    }

    #[inline(always)]
    pub unsafe fn internal_GetDataEntry_i32_i32_7cfdf(
        this: *mut Self,
        entry: i32,
        relative_index: i32,
    ) -> Tagged_Object {
        let entry_offset = Self::internal_GetDataEntryOffset_i32_i32_const_892ce(this, entry, relative_index);
        <TaggedField<Object>>::internal_load_Tagged_HeapObject_i32_07ce6(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            entry_offset,
        )
    }

    pub unsafe fn internal_SetDataEntry_i32_i32_Tagged_Object_62c1e(
        this: *mut Self,
        entry: i32,
        relative_index: i32,
        value: Tagged_Object,
    ) {
        let entry_offset = Self::internal_GetDataEntryOffset_i32_i32_const_892ce(this, entry, relative_index);
        <TaggedField<Object>>::Relaxed_Store_Tagged_HeapObject_i32_Tagged_Object(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            entry_offset,
            value,
        );
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base,
            HeapObject::RawMaybeWeakField(
                <internal_Tagged_c3d49<SmallOrderedHashTableImpl<SmallOrderedNameDictionary>>>::new_T(this).op_arrow()
                    as *const HeapObject,
                entry_offset,
            ),
            value,
            UPDATE_WRITE_BARRIER,
        );
    }

    pub unsafe fn internal_Allocate_Isolate_ptr_i32_AllocationType_f7bbc(
        isolate: *mut Isolate,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle<SmallOrderedNameDictionary> {
        Factory::NewSmallOrderedNameDictionary(Isolate::factory(isolate), capacity, allocation)
    }

    pub unsafe fn internal_Initialize_Isolate_ptr_i32_5eab0(this: *mut Self, isolate: *mut Isolate, capacity: i32) {
        let num_buckets = capacity / SmallOrderedHashTable::kLoadFactor;
        let num_chains = capacity;
        Self::internal_SetNumberOfBuckets_i32_bb392(this, num_buckets);
        Self::internal_SetNumberOfElements_i32_9f616(this, 0);
        Self::internal_SetNumberOfDeletedElements_i32_a6fa2(this, 0);
        rt::memset_inline(
            HeapObject::field_address(&raw const (*this).base.base, Self::internal_PaddingOffset_f6901() as usize)
                as *mut rt::c_void,
            0i32,
            Self::internal_PaddingSize_dac3f(),
        );
        let hashtable_start = Self::internal_GetHashTableStartAddress_i32_const_15ac3(this, capacity);
        rt::memset(
            hashtable_start as *mut u8 as *mut rt::c_void,
            SmallOrderedHashTable::kNotFound as i32,
            num_buckets.wrapping_add(num_chains) as usize,
        );
        MemsetTagged_T::<CompressedObjectSlot>(
            HeapObject::RawField(&raw const (*this).base.base, Self::internal_DataTableStartOffset_157c1()).base,
            Tagged_MaybeObject::internal_new_T_674_a92d7::<TheHole>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value(),
            ),
            capacity.wrapping_mul(SmallOrderedNameDictionary::kEntrySize) as usize,
        );
    }

    pub unsafe fn internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(
        this: *mut Self,
        isolate: *mut Isolate,
        key: Tagged_Object,
    ) -> InternalIndex {
        let raw_key =
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(key, SourceLocation::CurrentIfDebug());
        let mut raw_entry =
            Self::internal_HashToFirstEntry_i32_const_5daed(this, Name::hash(raw_key.op_arrow()) as i32);
        // Walk the chain in the bucket to find the key.
        while raw_entry != SmallOrderedHashTable::kNotFound as i32 {
            let entry = InternalIndex::new(raw_entry as usize);
            let candidate_key = Self::internal_KeyAt_InternalIndex_const_e897a(this, entry);
            if candidate_key.base.op_eq::<1>(key.base) {
                return entry;
            }
            raw_entry = Self::internal_GetNextEntry_i32_const_01894(this, raw_entry);
        }
        InternalIndex::NotFound()
    }

    pub unsafe fn Delete_Tagged_SmallOrderedNameDictionary(
        isolate: *mut Isolate,
        table: internal_Tagged_c3d49<SmallOrderedNameDictionary>,
        key: Tagged_Object,
    ) -> bool {
        let entry =
            Self::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(table.op_arrow() as *mut Self, isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let nof = Self::internal_NumberOfElements_const_3f986(table.op_arrow() as *const Self);
        let nod = Self::internal_NumberOfDeletedElements_const_ef9a9(table.op_arrow() as *const Self);
        let the_hole = Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value().base.base.base,
        );
        for j in 0..SmallOrderedNameDictionary::kEntrySize {
            Self::internal_SetDataEntry_i32_i32_Tagged_Object_62c1e(
                table.op_arrow() as *mut Self,
                entry.as_int(),
                j,
                the_hole,
            );
        }
        Self::internal_SetNumberOfElements_i32_9f616(table.op_arrow() as *mut Self, nof.wrapping_sub(1));
        Self::internal_SetNumberOfDeletedElements_i32_a6fa2(table.op_arrow() as *mut Self, nod.wrapping_add(1));
        true
    }

    pub unsafe fn Rehash_Handle_SmallOrderedNameDictionary(
        isolate: *mut Isolate,
        table: Handle<SmallOrderedNameDictionary>,
        new_capacity: i32,
    ) -> Handle<SmallOrderedNameDictionary> {
        let new_table = Self::internal_Allocate_Isolate_ptr_i32_AllocationType_f7bbc(
            isolate,
            new_capacity,
            if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.internal_op_deref_const_a21ff().base) {
                allocation_type::kYoung
            } else {
                allocation_type::kOld
            },
        );
        let mut new_entry: i32 = 0;
        let mut range_1 =
            Self::internal_IterateEntries_f19ce(table.internal_op_arrow_const_e867b().op_arrow() as *mut Self);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let old_entry = InternalIndex::op_deref(&raw mut begin_1);
                let key = Self::internal_KeyAt_InternalIndex_const_e897a(
                    table.internal_op_arrow_const_e867b().op_arrow() as *const Self,
                    old_entry,
                );
                if IsTheHole(key) {
                    break 'next;
                }
                let hash = Smi::ToInt(Object::GetHash(key));
                let bucket = Self::internal_HashToBucket_i32_const_ac7d4(
                    new_table.internal_op_arrow_const_e867b().op_arrow() as *const Self,
                    hash,
                );
                let chain = Self::internal_GetFirstEntry_i32_const_91059(
                    new_table.internal_op_arrow_const_e867b().op_arrow() as *const Self,
                    bucket,
                );
                Self::internal_SetFirstEntry_i32_u8_7a251(
                    new_table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                    bucket,
                    new_entry as u8,
                );
                Self::internal_SetNextEntry_i32_i32_83c3a(
                    new_table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                    new_entry,
                    chain,
                );
                for i in 0..SmallOrderedNameDictionary::kEntrySize {
                    let value = Self::internal_GetDataEntry_i32_i32_7cfdf(
                        table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                        old_entry.as_int(),
                        i,
                    );
                    Self::internal_SetDataEntry_i32_i32_Tagged_Object_62c1e(
                        new_table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                        new_entry,
                        i,
                        value,
                    );
                }
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::internal_SetNumberOfElements_i32_9f616(
            new_table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
            Self::internal_NumberOfElements_const_3f986(table.internal_op_arrow_const_e867b().op_arrow() as *const Self),
        );
        new_table
    }

    pub unsafe fn Shrink_Handle_SmallOrderedNameDictionary(
        isolate: *mut Isolate,
        table: Handle<SmallOrderedNameDictionary>,
    ) -> Handle<SmallOrderedNameDictionary> {
        let nof = Self::internal_NumberOfElements_const_3f986(
            table.internal_op_arrow_const_e867b().op_arrow() as *const Self
        );
        let capacity =
            Self::internal_Capacity_const_55fd3(table.internal_op_arrow_const_e867b().op_arrow() as *const Self);
        if nof >= capacity >> 2 {
            return table;
        }
        SmallOrderedNameDictionary::Rehash(isolate, table, capacity / 2)
    }

    pub unsafe fn Grow_Handle_SmallOrderedNameDictionary(
        isolate: *mut Isolate,
        table: Handle<SmallOrderedNameDictionary>,
    ) -> MaybeHandle<SmallOrderedNameDictionary> {
        let capacity =
            Self::internal_Capacity_const_55fd3(table.internal_op_arrow_const_e867b().op_arrow() as *const Self);
        let mut new_capacity = capacity;
        // Don't need to grow if we can simply clear out deleted entries instead.
        // TODO(gsathya): Compact in place, instead of allocating a new table.
        if Self::internal_NumberOfDeletedElements_const_ef9a9(
            table.internal_op_arrow_const_e867b().op_arrow() as *const Self
        ) < capacity >> 1
        {
            new_capacity = capacity << 1;
            // The max capacity of our table is 254. We special case for 256 to
            // account for our growth strategy, otherwise we would only fill up
            // to 128 entries in our table.
            if new_capacity == SmallOrderedHashTable::kGrowthHack {
                new_capacity = SmallOrderedHashTable::kMaxCapacity;
            }
            // We need to migrate to a bigger hash table.
            if new_capacity > SmallOrderedHashTable::kMaxCapacity {
                return MaybeHandle::<SmallOrderedNameDictionary>::new();
            }
        }
        MaybeHandle::<SmallOrderedNameDictionary>::new_T_39::<SmallOrderedNameDictionary>(
            SmallOrderedNameDictionary::Rehash(isolate, table, new_capacity),
        )
    }

    #[inline]
    pub unsafe fn internal_SizeFor_i32_d615d(capacity: i32) -> i32 {
        let data_table_size =
            Self::internal_DataTableSizeFor_i32_0f87d::<{ SmallOrderedNameDictionary::kEntrySize }>(capacity);
        let hash_table_size = capacity / SmallOrderedHashTable::kLoadFactor;
        let chain_table_size = capacity;
        let total_size = Self::internal_DataTableStartOffset_157c1()
            .wrapping_add(data_table_size)
            .wrapping_add(hash_table_size)
            .wrapping_add(chain_table_size);
        RoundUp_i32(total_size, kTaggedSize as isize)
    }

    #[inline]
    pub unsafe fn internal_Capacity_const_55fd3(this: *const Self) -> i32 {
        let capacity =
            Self::internal_NumberOfBuckets_const_7c365(this).wrapping_mul(SmallOrderedHashTable::kLoadFactor);
        capacity
    }

    #[inline]
    pub unsafe fn internal_NumberOfElements_const_3f986(this: *const Self) -> i32 {
        let nof_elements = (*(this as *const SmallOrderedNameDictionary)).number_of_elements_ as i32;
        nof_elements
    }

    #[inline]
    pub unsafe fn internal_NumberOfDeletedElements_const_ef9a9(this: *const Self) -> i32 {
        let nof_deleted_elements = (*(this as *const SmallOrderedNameDictionary)).number_of_deleted_elements_ as i32;
        nof_deleted_elements
    }

    #[inline]
    pub unsafe fn internal_NumberOfBuckets_const_7c365(this: *const Self) -> i32 {
        (*(this as *const SmallOrderedNameDictionary)).number_of_buckets_ as i32
    }

    #[inline]
    pub unsafe fn internal_IterateEntries_f19ce(this: *mut Self) -> InternalIndex_Range {
        InternalIndex_Range::new(Self::internal_UsedCapacity_const_47291(this) as usize)
    }

    #[inline]
    pub unsafe fn internal_GetBucketsStartOffset_const_f2121(this: *const Self) -> i32 {
        let capacity = Self::internal_Capacity_const_55fd3(this);
        let data_table_size =
            Self::internal_DataTableSizeFor_i32_0f87d::<{ SmallOrderedNameDictionary::kEntrySize }>(capacity);
        Self::internal_DataTableStartOffset_157c1().wrapping_add(data_table_size)
    }

    #[inline]
    pub unsafe fn internal_GetHashTableStartAddress_i32_const_15ac3(this: *const Self, capacity: i32) -> usize {
        HeapObject::field_address(
            &raw const (*this).base.base,
            Self::internal_DataTableStartOffset_157c1().wrapping_add(Self::internal_DataTableSizeFor_i32_0f87d::<
                { SmallOrderedNameDictionary::kEntrySize },
            >(capacity)) as usize,
        )
    }

    #[inline]
    pub unsafe fn internal_SetFirstEntry_i32_u8_7a251(this: *mut Self, bucket: i32, value: u8) {
        Self::setByte(this, Self::internal_GetBucketsStartOffset_const_f2121(this), bucket, value);
    }

    #[inline]
    pub unsafe fn internal_GetFirstEntry_i32_const_91059(this: *const Self, bucket: i32) -> i32 {
        Self::getByte(this, Self::internal_GetBucketsStartOffset_const_f2121(this), bucket) as i32
    }

    #[inline]
    pub unsafe fn internal_GetChainTableOffset_const_6d2a1(this: *const Self) -> i32 {
        let nof_buckets = Self::internal_NumberOfBuckets_const_7c365(this);
        let capacity = nof_buckets.wrapping_mul(SmallOrderedHashTable::kLoadFactor);
        let data_table_size =
            Self::internal_DataTableSizeFor_i32_0f87d::<{ SmallOrderedNameDictionary::kEntrySize }>(capacity);
        let hash_table_size = nof_buckets;
        Self::internal_DataTableStartOffset_157c1().wrapping_add(data_table_size).wrapping_add(hash_table_size)
    }

    #[inline]
    pub unsafe fn internal_SetNextEntry_i32_i32_83c3a(this: *mut Self, entry: i32, next_entry: i32) {
        Self::setByte(this, Self::internal_GetChainTableOffset_const_6d2a1(this), entry, next_entry as u8);
    }

    #[inline]
    pub unsafe fn internal_GetNextEntry_i32_const_01894(this: *const Self, entry: i32) -> i32 {
        Self::getByte(this, Self::internal_GetChainTableOffset_const_6d2a1(this), entry) as i32
    }

    #[inline]
    pub unsafe fn internal_HashToBucket_i32_const_ac7d4(this: *const Self, hash: i32) -> i32 {
        hash & Self::internal_NumberOfBuckets_const_7c365(this).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn internal_HashToFirstEntry_i32_const_5daed(this: *const Self, hash: i32) -> i32 {
        let bucket = Self::internal_HashToBucket_i32_const_ac7d4(this, hash);
        let entry = Self::internal_GetFirstEntry_i32_const_91059(this, bucket);
        entry
    }

    #[inline]
    pub unsafe fn internal_SetNumberOfBuckets_i32_bb392(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedNameDictionary)).number_of_buckets_ = num as u8;
    }

    #[inline]
    pub unsafe fn internal_SetNumberOfElements_i32_9f616(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedNameDictionary)).number_of_elements_ = num as u8;
    }

    #[inline]
    pub unsafe fn internal_SetNumberOfDeletedElements_i32_a6fa2(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedNameDictionary)).number_of_deleted_elements_ = num as u8;
    }

    #[inline]
    pub unsafe fn internal_NumberOfElementsOffset_67653() -> i32 {
        Self::PrefixOffset().wrapping_add(SmallOrderedNameDictionary::kPrefixSize * kTaggedSize)
    }

    #[inline]
    pub unsafe fn internal_NumberOfDeletedElementsOffset_7ebc0() -> i32 {
        Self::internal_NumberOfElementsOffset_67653().wrapping_add(kOneByteSize)
    }

    #[inline]
    pub unsafe fn internal_NumberOfBucketsOffset_fd210() -> i32 {
        Self::internal_NumberOfDeletedElementsOffset_7ebc0().wrapping_add(kOneByteSize)
    }

    #[inline]
    pub unsafe fn internal_PaddingOffset_f6901() -> i32 {
        Self::internal_NumberOfBucketsOffset_fd210().wrapping_add(kOneByteSize)
    }

    #[inline]
    pub unsafe fn internal_PaddingSize_dac3f() -> usize {
        RoundUp::<{ -4 }, 4>(Self::internal_PaddingOffset_f6901()).wrapping_sub(Self::internal_PaddingOffset_f6901())
            as usize
    }

    #[inline]
    pub unsafe fn internal_DataTableStartOffset_157c1() -> i32 {
        Self::internal_PaddingOffset_f6901().wrapping_add(Self::internal_PaddingSize_dac3f() as i32)
    }

    #[inline]
    pub unsafe fn internal_GetDataEntryOffset_i32_i32_const_892ce(
        this: *const Self,
        entry: i32,
        relative_index: i32,
    ) -> i32 {
        let offset_in_datatable = entry.wrapping_mul(SmallOrderedNameDictionary::kEntrySize).wrapping_mul(kTaggedSize);
        let offset_in_entry = relative_index.wrapping_mul(kTaggedSize);
        Self::internal_DataTableStartOffset_157c1().wrapping_add(offset_in_datatable).wrapping_add(offset_in_entry)
    }

    #[inline]
    pub unsafe fn internal_UsedCapacity_const_47291(this: *const Self) -> i32 {
        let used = Self::internal_NumberOfElements_const_3f986(this)
            .wrapping_add(Self::internal_NumberOfDeletedElements_const_ef9a9(this));
        used
    }
}

impl OrderedHashSet {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> Handle<Map> {
        Handle::<Map>::new_T_172::<ReadOnly<Map>>(RootsTable::ordered_hash_set_map(roots))
    }
}

impl OrderedHashMap {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> Handle<Map> {
        Handle::<Map>::new_T_172::<ReadOnly<Map>>(RootsTable::ordered_hash_map_map(roots))
    }
}

impl OrderedNameDictionary {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> Handle<Map> {
        Handle::<Map>::new_T_172::<ReadOnly<Map>>(RootsTable::ordered_name_dictionary_map(roots))
    }
}

impl OrderedHashMap {
    #[inline]
    pub unsafe fn ValueAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            &raw const (*this).base.base.base,
            OrderedHashTable::<Self, 2>::EntryToIndex::<
                { Self::kPrefixSize },
                { OrderedHashTable::<Self, 2>::internal_kEntrySize_46205 },
            >(this as *mut OrderedHashTable<Self, 2>, entry)
            .wrapping_add(Self::kValueOffset) as u32,
        )
    }
}

impl OrderedNameDictionary {
    /// Returns the value for entry.
    #[inline]
    pub unsafe fn ValueAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            &raw const (*this).base.base.base,
            OrderedHashTable::<Self, 3>::EntryToIndex::<
                { Self::kPrefixSize },
                { OrderedHashTable::<Self, 3>::internal_kEntrySize_140aa },
            >(this as *mut OrderedHashTable<Self, 3>, entry)
            .wrapping_add(Self::kValueOffset) as u32,
        )
    }

    /// Set the value for entry.
    #[inline]
    pub unsafe fn ValueAtPut(this: *mut Self, entry: InternalIndex, value: Tagged_Object) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base.base,
            OrderedHashTable::<Self, 3>::EntryToIndex::<
                { Self::kPrefixSize },
                { OrderedHashTable::<Self, 3>::internal_kEntrySize_140aa },
            >(this as *mut OrderedHashTable<Self, 3>, entry)
            .wrapping_add(Self::kValueOffset) as u32,
            value,
            kDefaultMode,
        );
    }

    /// Returns the property details for the property at entry.
    #[inline]
    pub unsafe fn DetailsAt(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        // TODO(gsathya): Optimize the cast away.
        PropertyDetails::new_Tagged_Smi(Cast_Smi_Object_Tagged(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                &raw const (*this).base.base.base,
                OrderedHashTable::<Self, 3>::EntryToIndex::<
                    { Self::kPrefixSize },
                    { OrderedHashTable::<Self, 3>::internal_kEntrySize_140aa },
                >(this as *mut OrderedHashTable<Self, 3>, entry)
                .wrapping_add(Self::kPropertyDetailsOffset) as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    /// Set the details for entry.
    #[inline]
    pub unsafe fn DetailsAtPut(this: *mut Self, entry: InternalIndex, value: PropertyDetails) {
        // TODO(gsathya): Optimize the cast away.
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            &raw mut (*this).base.base.base,
            OrderedHashTable::<Self, 3>::EntryToIndex::<
                { Self::kPrefixSize },
                { OrderedHashTable::<Self, 3>::internal_kEntrySize_140aa },
            >(this as *mut OrderedHashTable<Self, 3>, entry)
            .wrapping_add(Self::kPropertyDetailsOffset) as u32,
            value.AsSmi(),
        );
    }
}

impl SmallOrderedNameDictionary {
    /// Returns the value for entry.
    #[inline]
    pub unsafe fn ValueAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        SmallOrderedHashTableImpl::<Self>::internal_GetDataEntry_i32_i32_7cfdf(
            this as *mut SmallOrderedHashTableImpl<Self>,
            entry.as_int(),
            Self::kValueIndex,
        )
    }

    /// Set the value for entry.
    #[inline]
    pub unsafe fn ValueAtPut(this: *mut Self, entry: InternalIndex, value: Tagged_Object) {
        SmallOrderedHashTableImpl::<Self>::internal_SetDataEntry_i32_i32_Tagged_Object_62c1e(
            this as *mut SmallOrderedHashTableImpl<Self>,
            entry.as_int(),
            Self::kValueIndex,
            value,
        );
    }

    /// Returns the property details for the property at entry.
    #[inline]
    pub unsafe fn DetailsAt(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        // TODO(gsathya): Optimize the cast away. And store this in the data table.
        PropertyDetails::new_Tagged_Smi(Cast_Smi_Object_Tagged(
            SmallOrderedHashTableImpl::<Self>::internal_GetDataEntry_i32_i32_7cfdf(
                this as *mut SmallOrderedHashTableImpl<Self>,
                entry.as_int(),
                Self::kPropertyDetailsIndex,
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    /// Set the details for entry.
    #[inline]
    pub unsafe fn DetailsAtPut(this: *mut Self, entry: InternalIndex, value: PropertyDetails) {
        // TODO(gsathya): Optimize the cast away. And store this in the data table.
        SmallOrderedHashTableImpl::<Self>::internal_SetDataEntry_i32_i32_Tagged_Object_62c1e(
            this as *mut SmallOrderedHashTableImpl<Self>,
            entry.as_int(),
            Self::kPropertyDetailsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(value.AsSmi().base),
        );
    }
}

impl OrderedHashSet {
    #[inline]
    pub unsafe fn Is(table: DirectHandle<HeapObject>) -> bool {
        IsOrderedHashSet_Tagged_HeapObject(table.internal_op_deref_const_e170f())
    }
}

impl OrderedHashMap {
    #[inline]
    pub unsafe fn Is(table: DirectHandle<HeapObject>) -> bool {
        IsOrderedHashMap(table.internal_op_deref_const_e170f())
    }
}

impl SmallOrderedHashSet {
    #[inline]
    pub unsafe fn Is(table: DirectHandle<HeapObject>) -> bool {
        IsSmallOrderedHashSet(table.internal_op_deref_const_e170f())
    }
}

impl SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn Is(table: DirectHandle<HeapObject>) -> bool {
        IsSmallOrderedNameDictionary(table.internal_op_deref_const_e170f())
    }
}

impl SmallOrderedHashMap {
    #[inline]
    pub unsafe fn Is(table: DirectHandle<HeapObject>) -> bool {
        IsSmallOrderedHashMap(table.internal_op_deref_const_e170f())
    }
}

impl<Derived: Copy, TableType: Copy> OrderedHashTableIterator<Derived, TableType> {
    /// Returns the current key of the iterator. This should only be called when
    /// |HasMore| returns true.
    #[inline]
    pub unsafe fn CurrentKey<const N: i32, const M: i32, const K: i32>(this: *mut Self) -> Tagged_Object {
        let table = internal_Cast_Tagged_Object_SourceLocation_520_19179::<TableType>(
            JSCollectionIterator::table(this as *const JSCollectionIterator),
            SourceLocation::CurrentIfDebug(),
        );
        let index = Smi::ToInt(JSCollectionIterator::index(this as *const JSCollectionIterator));
        let entry = InternalIndex::new(index as usize);
        let key = OrderedHashTable::<TableType, N>::KeyAt::<M, K>(
            table.op_arrow() as *mut OrderedHashTable<TableType, N>,
            entry,
        );
        key
    }

    /// Transitions the iterator to the non obsolete backing store. This is a NOP
    /// if the [table] is not obsolete.
    pub unsafe fn Transition<const N: i32, const M: i32>(this: *mut Self) {
        let mut table = internal_Cast_Tagged_Object_SourceLocation_520_19179::<TableType>(
            JSCollectionIterator::table(this as *const JSCollectionIterator),
            SourceLocation::CurrentIfDebug(),
        );
        if !OrderedHashTable::<TableType, N>::IsObsolete::<M>(table.op_arrow() as *mut OrderedHashTable<TableType, N>) {
            return;
        }
        let mut index = Smi::ToInt(JSCollectionIterator::index(this as *const JSCollectionIterator));
        while OrderedHashTable::<TableType, N>::IsObsolete::<M>(table.op_arrow() as *mut OrderedHashTable<TableType, N>)
        {
            let next_table = OrderedHashTable::<TableType, N>::NextTable::<M>(
                table.op_arrow() as *mut OrderedHashTable<TableType, N>
            );
            if index > 0 {
                let nod = OrderedHashTable::<TableType, N>::NumberOfDeletedElements::<M>(
                    table.op_arrow() as *const OrderedHashTable<TableType, N>
                );
                if nod == kClearedTableSentinel {
                    index = 0;
                } else {
                    let old_index = index;
                    for i in 0..nod {
                        let removed_index = OrderedHashTable::<TableType, N>::RemovedIndexAt::<M>(
                            table.op_arrow() as *mut OrderedHashTable<TableType, N>,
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
            Tagged_Object::new_TaggedImpl_1_usize(table.base.base),
            UPDATE_WRITE_BARRIER,
        );
        JSCollectionIterator::set_index(
            this as *mut JSCollectionIterator,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(index).base),
            UPDATE_WRITE_BARRIER,
        );
    }
}

impl SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn SetHash(this: *mut Self, hash: i32) { (*this).hash_ = hash; }

    #[inline]
    pub unsafe fn Hash(this: *mut Self) -> i32 { (*this).hash_ }
}

impl OrderedNameDictionary {
    #[inline]
    pub unsafe fn SetHash(this: *mut Self, hash: i32) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            &raw mut (*this).base.base.base,
            Self::HashIndex() as u32,
            Smi::FromInt(hash),
        );
    }

    #[inline]
    pub unsafe fn Hash(this: *mut Self) -> i32 {
        let hash_obj = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            &raw const (*this).base.base.base,
            Self::HashIndex() as u32,
        );
        let hash = Smi::ToInt(hash_obj);
        hash
    }
}

impl OrderedHashTable<OrderedHashMap, 2> {
    /// Returns an OrderedHashTable with a capacity of at least |capacity|.
    pub unsafe fn internal_Allocate_Isolate_ptr_i32_AllocationType_64e3b(
        isolate: *mut Isolate,
        mut capacity: i32,
        allocation: AllocationType,
    ) -> MaybeHandle<OrderedHashMap> {
        // Capacity must be a power of two, since we depend on being able
        // to divide and multiple by 2 (kLoadFactor) to derive capacity
        // from number of buckets. If we decide to change kLoadFactor
        // to something other than 2, capacity should be stored as another
        // field of this object.
        capacity = bit_ceil_u32(kInitialCapacity.max(capacity) as u32) as i32;
        if capacity > Self::MaxCapacity::<{ OrderedHashMap::kPrefixSize }, { Self::internal_kEntrySize_46205 }>() {
            // Throw RangeError with a generic message.
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<InternalizedString>(
                        Isolate::factory(isolate),
                        message_template::kCollectionGrowFailed,
                        FactoryBase::<Factory>::internal_empty_string_2ea47(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::<OrderedHashMap>::new_NullMaybeType(kNullMaybe);
        }
        let num_buckets = capacity / kLoadFactor;
        // TODO(375937549): Convert to uint32_t.
        let length = Self::HashTableStartIndex::<{ OrderedHashMap::kPrefixSize }>()
            .wrapping_add(num_buckets)
            .wrapping_add(capacity.wrapping_mul(Self::internal_kEntrySize_46205));
        let backing_store =
            FactoryBase::<Factory>::internal_NewFixedArrayWithMap_DirectHandle_Map_u32_AllocationType_844d4(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                DirectHandle::<Map>::internal_new_T_674_f08ef(OrderedHashMap::GetMap(Isolate::roots_table(isolate))),
                length as u32,
                allocation,
            );
        let table = internal_Cast_T_SourceLocation_520_d4b93::<FixedArray, OrderedHashMap>(
            backing_store,
            SourceLocation::CurrentIfDebug(),
        );
        let raw_table = table.internal_op_deref_const_a21ff();
        for i in 0..num_buckets {
            <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                raw_table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                Self::HashTableStartIndex::<{ OrderedHashMap::kPrefixSize }>().wrapping_add(i) as u32,
                Smi::FromInt(kNotFound),
            );
        }
        Self::SetNumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(raw_table.op_arrow() as *mut Self, num_buckets);
        Self::SetNumberOfElements::<{ OrderedHashMap::kPrefixSize }>(raw_table.op_arrow() as *mut Self, 0);
        Self::SetNumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(raw_table.op_arrow() as *mut Self, 0);
        MaybeHandle::<OrderedHashMap>::new_T_39::<OrderedHashMap>(table)
    }

    pub unsafe fn internal_AllocateEmpty_Isolate_ptr_AllocationType_RootIndex_7c70a(
        isolate: *mut Isolate,
        allocation: AllocationType,
        root_index: RootIndex,
    ) -> MaybeHandle<OrderedHashMap> {
        // This is only supposed to be used to create the canonical empty versions
        // of each ordered structure, and should not be used afterwards.
        // Requires that the map has already been set up in the roots table.
        // TODO(375937549): Convert to uint32_t.
        let length = Self::HashTableStartIndex::<{ OrderedHashMap::kPrefixSize }>();
        let backing_store =
            FactoryBase::<Factory>::internal_NewFixedArrayWithMap_DirectHandle_Map_u32_AllocationType_844d4(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                DirectHandle::<Map>::internal_new_T_674_f08ef(OrderedHashMap::GetMap(Isolate::roots_table(isolate))),
                length as u32,
                allocation,
            );
        let table = internal_Cast_T_SourceLocation_520_d4b93::<FixedArray, OrderedHashMap>(
            backing_store,
            SourceLocation::CurrentIfDebug(),
        );
        let raw_table = table.internal_op_deref_const_a21ff();
        Self::SetNumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(raw_table.op_arrow() as *mut Self, 0);
        Self::SetNumberOfElements::<{ OrderedHashMap::kPrefixSize }>(raw_table.op_arrow() as *mut Self, 0);
        Self::SetNumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(raw_table.op_arrow() as *mut Self, 0);
        MaybeHandle::<OrderedHashMap>::new_T_39::<OrderedHashMap>(table)
    }

    /// Returns an OrderedHashTable (possibly |table|) with enough space
    /// to add at least one new element.
    pub unsafe fn EnsureCapacityForAdding_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle<OrderedHashMap>,
    ) -> MaybeDirectHandle<OrderedHashMap> {
        let nof = Self::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self,
        );
        let nod = Self::NumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self,
        );
        let capacity = Self::Capacity::<{ OrderedHashMap::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
        );
        if nof.wrapping_add(nod) < capacity {
            return MaybeDirectHandle::<OrderedHashMap>::new_T_259::<OrderedHashMap>(table);
        }
        let new_capacity: i32 = if capacity == 0 {
            // step from empty to minimum proper size
            kInitialCapacity
        } else if nod >= capacity >> 1 {
            // Don't need to grow if we can simply clear out deleted entries instead.
            // Note that we can't compact in place, though, so we always allocate
            // a new table.
            capacity
        } else {
            capacity << 1
        };
        OrderedHashMap::Rehash_DirectHandle_i32(isolate, table, new_capacity)
    }

    pub unsafe fn EnsureCapacityForAdding_Handle(
        isolate: *mut Isolate,
        table: Handle<OrderedHashMap>,
    ) -> MaybeHandle<OrderedHashMap> {
        let nof = Self::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const Self,
        );
        let nod = Self::NumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const Self,
        );
        let capacity = Self::Capacity::<{ OrderedHashMap::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
        );
        if nof.wrapping_add(nod) < capacity {
            return MaybeHandle::<OrderedHashMap>::new_T_39::<OrderedHashMap>(table);
        }
        let new_capacity: i32 = if capacity == 0 {
            // step from empty to minimum proper size
            kInitialCapacity
        } else if nod >= capacity >> 1 {
            // Don't need to grow if we can simply clear out deleted entries instead.
            // Note that we can't compact in place, though, so we always allocate
            // a new table.
            capacity
        } else {
            capacity << 1
        };
        OrderedHashMap::Rehash_Handle_i32(isolate, table, new_capacity)
    }

    /// Returns an OrderedHashTable (possibly |table|) that's shrunken
    /// if possible.
    pub unsafe fn Shrink_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle<OrderedHashMap>,
    ) -> DirectHandle<OrderedHashMap> {
        let nof = Self::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self,
        );
        let capacity = Self::Capacity::<{ OrderedHashMap::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
        );
        if nof >= capacity >> 2 {
            return table;
        }
        OrderedHashMap::Rehash_DirectHandle_i32(isolate, table, capacity / 2).ToHandleChecked()
    }

    pub unsafe fn Shrink_Handle(isolate: *mut Isolate, table: Handle<OrderedHashMap>) -> Handle<OrderedHashMap> {
        let nof = Self::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const Self,
        );
        let capacity = Self::Capacity::<{ OrderedHashMap::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
        );
        if nof >= capacity >> 2 {
            return table;
        }
        OrderedHashMap::Rehash_Handle_i32(isolate, table, capacity / 2).ToHandleChecked()
    }

    /// Returns a new empty OrderedHashTable and records the clearing so that
    /// existing iterators can be updated.
    pub unsafe fn Clear(isolate: *mut Isolate, table: Handle<OrderedHashMap>) -> Handle<OrderedHashMap> {
        let allocation_type: AllocationType =
            if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.internal_op_deref_const_a21ff().base) {
                allocation_type::kYoung
            } else {
                allocation_type::kOld
            };
        let new_table =
            Self::internal_Allocate_Isolate_ptr_i32_AllocationType_64e3b(isolate, kInitialCapacity, allocation_type)
                .ToHandleChecked();
        if Self::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const Self
        ) > 0
        {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::SetNextTable::<{ OrderedHashMap::kPrefixSize }>(
                table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                new_table.internal_op_deref_const_a21ff(),
            );
            Self::SetNumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(
                table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                kClearedTableSentinel,
            );
        }
        new_table
    }

    pub unsafe fn Rehash_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle<OrderedHashMap>,
    ) -> MaybeDirectHandle<OrderedHashMap> {
        Self::Rehash_DirectHandle_i32(
            isolate,
            table,
            Self::Capacity::<{ OrderedHashMap::kPrefixSize }>(
                table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
            ),
        )
    }

    pub unsafe fn Rehash_Handle(isolate: *mut Isolate, table: Handle<OrderedHashMap>) -> MaybeHandle<OrderedHashMap> {
        Self::Rehash_Handle_i32(
            isolate,
            table,
            Self::Capacity::<{ OrderedHashMap::kPrefixSize }>(
                table.internal_op_arrow_const_e867b().op_arrow() as *mut Self
            ),
        )
    }

    pub unsafe fn Rehash_DirectHandle_i32(
        isolate: *mut Isolate,
        table: DirectHandle<OrderedHashMap>,
        new_capacity: i32,
    ) -> MaybeDirectHandle<OrderedHashMap> {
        let new_table_candidate =
            MaybeDirectHandle::<OrderedHashMap>::internal_new_T_271_1b3f5(OrderedHashMap::Allocate_Isolate(
                isolate,
                new_capacity,
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.internal_op_deref_const_6bcd5().base) {
                    allocation_type::kYoung
                } else {
                    allocation_type::kOld
                },
            ));
        let mut new_table = DirectHandle::<OrderedHashMap>::new();
        if !new_table_candidate.internal_ToHandle_T_const_282_87837(&raw mut new_table) {
            return new_table_candidate;
        }
        let mut new_entry: i32 = 0;
        let mut removed_holes_index: i32 = 0;
        let mut range_1 = Self::IterateEntries::<{ OrderedHashMap::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
        );
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let old_entry = InternalIndex::op_deref(&raw mut begin_1);
                let old_entry_raw = old_entry.as_int();
                let key = Self::KeyAt::<{ OrderedHashMap::kPrefixSize }, { Self::internal_kEntrySize_46205 }>(
                    table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                    old_entry,
                );
                if IsHashTableHole(key) {
                    Self::SetRemovedIndexAt::<{ OrderedHashMap::kPrefixSize }>(
                        table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                        removed_holes_index,
                        old_entry_raw,
                    );
                    removed_holes_index = removed_holes_index.wrapping_add(1);
                    break 'next;
                }
                let bucket = Self::HashToBucket::<{ OrderedHashMap::kPrefixSize }>(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                    Smi::ToInt(Object::GetHash(key)),
                );
                let chain_entry = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    Self::HashTableStartIndex::<{ OrderedHashMap::kPrefixSize }>().wrapping_add(bucket) as u32,
                );
                <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    Self::HashTableStartIndex::<{ OrderedHashMap::kPrefixSize }>().wrapping_add(bucket) as u32,
                    Smi::FromInt(new_entry),
                );
                let new_index =
                    Self::EntryToIndexRaw::<{ OrderedHashMap::kPrefixSize }, { Self::internal_kEntrySize_46205 }>(
                        new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                        new_entry,
                    );
                let old_index =
                    Self::EntryToIndexRaw::<{ OrderedHashMap::kPrefixSize }, { Self::internal_kEntrySize_46205 }>(
                        table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                        old_entry_raw,
                    );
                for i in 0..2i32 {
                    let value = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                        table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase<FixedArray, Object>,
                        old_index.wrapping_add(i) as u32,
                    );
                    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut TaggedArrayBase<FixedArray, Object>,
                        new_index.wrapping_add(i) as u32,
                        value,
                        kDefaultMode,
                    );
                }
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    new_index.wrapping_add(Self::internal_kChainOffset_4683c) as u32,
                    chain_entry,
                    kDefaultMode,
                );
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::SetNumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
            new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
            Self::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self,
            ),
        );
        if Self::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self,
        ) > 0
        {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::SetNextTable::<{ OrderedHashMap::kPrefixSize }>(
                table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                new_table.internal_op_deref_const_6bcd5(),
            );
        }
        new_table_candidate
    }

    pub unsafe fn Rehash_Handle_i32(
        isolate: *mut Isolate,
        table: Handle<OrderedHashMap>,
        new_capacity: i32,
    ) -> MaybeHandle<OrderedHashMap> {
        let new_table_candidate = OrderedHashMap::Allocate_Isolate(
            isolate,
            new_capacity,
            if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.internal_op_deref_const_a21ff().base) {
                allocation_type::kYoung
            } else {
                allocation_type::kOld
            },
        );
        let mut new_table = DirectHandle::<OrderedHashMap>::new();
        if !new_table_candidate.internal_ToHandle_T_const_35_257d1(&raw mut new_table) {
            return new_table_candidate;
        }
        let mut new_entry: i32 = 0;
        let mut removed_holes_index: i32 = 0;
        let mut range_1 = Self::IterateEntries::<{ OrderedHashMap::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
        );
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let old_entry = InternalIndex::op_deref(&raw mut begin_1);
                let old_entry_raw = old_entry.as_int();
                let key = Self::KeyAt::<{ OrderedHashMap::kPrefixSize }, { Self::internal_kEntrySize_46205 }>(
                    table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                    old_entry,
                );
                if IsHashTableHole(key) {
                    Self::SetRemovedIndexAt::<{ OrderedHashMap::kPrefixSize }>(
                        table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                        removed_holes_index,
                        old_entry_raw,
                    );
                    removed_holes_index = removed_holes_index.wrapping_add(1);
                    break 'next;
                }
                let bucket = Self::HashToBucket::<{ OrderedHashMap::kPrefixSize }>(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                    Smi::ToInt(Object::GetHash(key)),
                );
                let chain_entry = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    Self::HashTableStartIndex::<{ OrderedHashMap::kPrefixSize }>().wrapping_add(bucket) as u32,
                );
                <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    Self::HashTableStartIndex::<{ OrderedHashMap::kPrefixSize }>().wrapping_add(bucket) as u32,
                    Smi::FromInt(new_entry),
                );
                let new_index =
                    Self::EntryToIndexRaw::<{ OrderedHashMap::kPrefixSize }, { Self::internal_kEntrySize_46205 }>(
                        new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                        new_entry,
                    );
                let old_index =
                    Self::EntryToIndexRaw::<{ OrderedHashMap::kPrefixSize }, { Self::internal_kEntrySize_46205 }>(
                        table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                        old_entry_raw,
                    );
                for i in 0..2i32 {
                    let value = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                        table.internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        old_index.wrapping_add(i) as u32,
                    );
                    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut TaggedArrayBase<FixedArray, Object>,
                        new_index.wrapping_add(i) as u32,
                        value,
                        kDefaultMode,
                    );
                }
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    new_index.wrapping_add(Self::internal_kChainOffset_4683c) as u32,
                    chain_entry,
                    kDefaultMode,
                );
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::SetNumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
            new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
            Self::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
                table.internal_op_arrow_const_e867b().op_arrow() as *const Self
            ),
        );
        if Self::NumberOfBuckets::<{ OrderedHashMap::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const Self
        ) > 0
        {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::SetNextTable::<{ OrderedHashMap::kPrefixSize }>(
                table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                new_table.internal_op_deref_const_6bcd5(),
            );
        }
        new_table_candidate
    }

    /// Returns a true value if the OrderedHashTable contains the key and
    /// the key has been deleted. This does not shrink the table.
    pub unsafe fn Delete(
        isolate: *mut Isolate,
        table: internal_Tagged_c3d49<OrderedHashMap>,
        key: Tagged_Object,
    ) -> bool {
        let entry = Self::FindEntry::<
            { OrderedHashMap::kPrefixSize },
            { Self::internal_kChainOffset_4683c },
            { Self::internal_kEntrySize_46205 },
        >(table.op_arrow() as *mut Self, isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let nof = Self::NumberOfElements::<{ OrderedHashMap::kPrefixSize }>(table.op_arrow() as *const Self);
        let nod = Self::NumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(table.op_arrow() as *const Self);
        let index = Self::EntryToIndex::<{ OrderedHashMap::kPrefixSize }, { Self::internal_kEntrySize_46205 }>(
            table.op_arrow() as *mut Self,
            entry,
        );
        let hash_table_hole = Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).hash_table_hole_value().base.base.base,
        );
        for i in 0..2i32 {
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                index.wrapping_add(i) as u32,
                hash_table_hole,
                kDefaultMode,
            );
        }
        Self::SetNumberOfElements::<{ OrderedHashMap::kPrefixSize }>(
            table.op_arrow() as *mut Self,
            nof.wrapping_sub(1),
        );
        Self::SetNumberOfDeletedElements::<{ OrderedHashMap::kPrefixSize }>(
            table.op_arrow() as *mut Self,
            nod.wrapping_add(1),
        );
        true
    }

    /// The extra +1 is for linking the bucket chains together.
    pub const internal_kEntrySize_46205: i32 = 2 + 1;

    pub const internal_kChainOffset_4683c: i32 = 2;

    #[inline]
    pub unsafe fn HashTableStartOffset() -> i32 {
        <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(Self::HashTableStartIndex::<
            { OrderedHashMap::kPrefixSize },
        >())
    }
}

impl OrderedHashTable<OrderedHashSet, 1> {
    pub unsafe fn internal_Allocate_Isolate_ptr_i32_AllocationType_98062(
        isolate: *mut Isolate,
        mut capacity: i32,
        allocation: AllocationType,
    ) -> MaybeHandle<OrderedHashSet> {
        // Capacity must be a power of two, since we depend on being able
        // to divide and multiple by 2 (kLoadFactor) to derive capacity
        // from number of buckets. If we decide to change kLoadFactor
        // to something other than 2, capacity should be stored as another
        // field of this object.
        capacity = bit_ceil_u32(kInitialCapacity.max(capacity) as u32) as i32;
        if capacity > Self::MaxCapacity::<{ OrderedHashSet::kPrefixSize }, { Self::internal_kEntrySize_730b9 }>() {
            // Throw RangeError with a generic message.
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<InternalizedString>(
                        Isolate::factory(isolate),
                        message_template::kCollectionGrowFailed,
                        FactoryBase::<Factory>::internal_empty_string_2ea47(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::<OrderedHashSet>::new_NullMaybeType(kNullMaybe);
        }
        let num_buckets = capacity / kLoadFactor;
        // TODO(375937549): Convert to uint32_t.
        let length = Self::HashTableStartIndex::<{ OrderedHashSet::kPrefixSize }>()
            .wrapping_add(num_buckets)
            .wrapping_add(capacity.wrapping_mul(Self::internal_kEntrySize_730b9));
        let backing_store =
            FactoryBase::<Factory>::internal_NewFixedArrayWithMap_DirectHandle_Map_u32_AllocationType_844d4(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                DirectHandle::<Map>::internal_new_T_674_f08ef(OrderedHashSet::GetMap(Isolate::roots_table(isolate))),
                length as u32,
                allocation,
            );
        let table = internal_Cast_T_SourceLocation_520_d4b93::<FixedArray, OrderedHashSet>(
            backing_store,
            SourceLocation::CurrentIfDebug(),
        );
        let raw_table = table.internal_op_deref_const_a21ff();
        for i in 0..num_buckets {
            <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                raw_table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                Self::HashTableStartIndex::<{ OrderedHashSet::kPrefixSize }>().wrapping_add(i) as u32,
                Smi::FromInt(kNotFound),
            );
        }
        Self::SetNumberOfBuckets::<{ OrderedHashSet::kPrefixSize }>(raw_table.op_arrow() as *mut Self, num_buckets);
        Self::SetNumberOfElements::<{ OrderedHashSet::kPrefixSize }>(raw_table.op_arrow() as *mut Self, 0);
        Self::SetNumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(raw_table.op_arrow() as *mut Self, 0);
        MaybeHandle::<OrderedHashSet>::new_T_39::<OrderedHashSet>(table)
    }

    pub unsafe fn internal_AllocateEmpty_Isolate_ptr_AllocationType_RootIndex_b0e87(
        isolate: *mut Isolate,
        allocation: AllocationType,
        root_index: RootIndex,
    ) -> MaybeHandle<OrderedHashSet> {
        // This is only supposed to be used to create the canonical empty versions
        // of each ordered structure, and should not be used afterwards.
        // Requires that the map has already been set up in the roots table.
        // TODO(375937549): Convert to uint32_t.
        let length = Self::HashTableStartIndex::<{ OrderedHashSet::kPrefixSize }>();
        let backing_store =
            FactoryBase::<Factory>::internal_NewFixedArrayWithMap_DirectHandle_Map_u32_AllocationType_844d4(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                DirectHandle::<Map>::internal_new_T_674_f08ef(OrderedHashSet::GetMap(Isolate::roots_table(isolate))),
                length as u32,
                allocation,
            );
        let table = internal_Cast_T_SourceLocation_520_d4b93::<FixedArray, OrderedHashSet>(
            backing_store,
            SourceLocation::CurrentIfDebug(),
        );
        let raw_table = table.internal_op_deref_const_a21ff();
        Self::SetNumberOfBuckets::<{ OrderedHashSet::kPrefixSize }>(raw_table.op_arrow() as *mut Self, 0);
        Self::SetNumberOfElements::<{ OrderedHashSet::kPrefixSize }>(raw_table.op_arrow() as *mut Self, 0);
        Self::SetNumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(raw_table.op_arrow() as *mut Self, 0);
        MaybeHandle::<OrderedHashSet>::new_T_39::<OrderedHashSet>(table)
    }

    pub unsafe fn EnsureCapacityForAdding_DirectHandle_DirectHandle_OrderedHashSet(
        isolate: *mut Isolate,
        table: DirectHandle<OrderedHashSet>,
    ) -> MaybeDirectHandle<OrderedHashSet> {
        let nof = Self::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self,
        );
        let nod = Self::NumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self,
        );
        let capacity = Self::Capacity::<{ OrderedHashSet::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
        );
        if nof.wrapping_add(nod) < capacity {
            return MaybeDirectHandle::<OrderedHashSet>::new_T_259::<OrderedHashSet>(table);
        }
        let new_capacity: i32 = if capacity == 0 {
            // step from empty to minimum proper size
            kInitialCapacity
        } else if nod >= capacity >> 1 {
            // Don't need to grow if we can simply clear out deleted entries instead.
            // Note that we can't compact in place, though, so we always allocate
            // a new table.
            capacity
        } else {
            capacity << 1
        };
        OrderedHashSet::Rehash_DirectHandle_i32(isolate, table, new_capacity)
    }

    pub unsafe fn EnsureCapacityForAdding_Handle_Handle_OrderedHashSet(
        isolate: *mut Isolate,
        table: Handle<OrderedHashSet>,
    ) -> MaybeHandle<OrderedHashSet> {
        let nof = Self::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const Self,
        );
        let nod = Self::NumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const Self,
        );
        let capacity = Self::Capacity::<{ OrderedHashSet::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
        );
        if nof.wrapping_add(nod) < capacity {
            return MaybeHandle::<OrderedHashSet>::new_T_39::<OrderedHashSet>(table);
        }
        let new_capacity: i32 = if capacity == 0 {
            // step from empty to minimum proper size
            kInitialCapacity
        } else if nod >= capacity >> 1 {
            // Don't need to grow if we can simply clear out deleted entries instead.
            // Note that we can't compact in place, though, so we always allocate
            // a new table.
            capacity
        } else {
            capacity << 1
        };
        OrderedHashSet::Rehash_Handle_i32(isolate, table, new_capacity)
    }

    pub unsafe fn Shrink_DirectHandle_DirectHandle_OrderedHashSet(
        isolate: *mut Isolate,
        table: DirectHandle<OrderedHashSet>,
    ) -> DirectHandle<OrderedHashSet> {
        let nof = Self::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self,
        );
        let capacity = Self::Capacity::<{ OrderedHashSet::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
        );
        if nof >= capacity >> 2 {
            return table;
        }
        OrderedHashSet::Rehash_DirectHandle_i32(isolate, table, capacity / 2).ToHandleChecked()
    }

    pub unsafe fn Shrink_Handle_Handle_OrderedHashSet(
        isolate: *mut Isolate,
        table: Handle<OrderedHashSet>,
    ) -> Handle<OrderedHashSet> {
        let nof = Self::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const Self,
        );
        let capacity = Self::Capacity::<{ OrderedHashSet::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
        );
        if nof >= capacity >> 2 {
            return table;
        }
        OrderedHashSet::Rehash_Handle_i32(isolate, table, capacity / 2).ToHandleChecked()
    }

    pub unsafe fn Clear_Handle_OrderedHashSet(
        isolate: *mut Isolate,
        table: Handle<OrderedHashSet>,
    ) -> Handle<OrderedHashSet> {
        let allocation_type: AllocationType =
            if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.internal_op_deref_const_a21ff().base) {
                allocation_type::kYoung
            } else {
                allocation_type::kOld
            };
        let new_table =
            Self::internal_Allocate_Isolate_ptr_i32_AllocationType_98062(isolate, kInitialCapacity, allocation_type)
                .ToHandleChecked();
        if Self::NumberOfBuckets::<{ OrderedHashSet::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const Self
        ) > 0
        {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::SetNextTable::<{ OrderedHashSet::kPrefixSize }>(
                table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                new_table.internal_op_deref_const_a21ff(),
            );
            Self::SetNumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(
                table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                kClearedTableSentinel,
            );
        }
        new_table
    }

    pub unsafe fn Rehash_DirectHandle_Isolate_ptr_DirectHandle_OrderedHashSet_274(
        isolate: *mut Isolate,
        table: DirectHandle<OrderedHashSet>,
    ) -> MaybeDirectHandle<OrderedHashSet> {
        Self::Rehash_DirectHandle_Isolate_ptr_DirectHandle_OrderedHashSet_i32_283(
            isolate,
            table,
            Self::Capacity::<{ OrderedHashSet::kPrefixSize }>(
                table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
            ),
        )
    }

    pub unsafe fn Rehash_Handle_Isolate_ptr_Handle_OrderedHashSet_274(
        isolate: *mut Isolate,
        table: Handle<OrderedHashSet>,
    ) -> MaybeHandle<OrderedHashSet> {
        Self::Rehash_Handle_Isolate_ptr_Handle_OrderedHashSet_i32_283(
            isolate,
            table,
            Self::Capacity::<{ OrderedHashSet::kPrefixSize }>(
                table.internal_op_arrow_const_e867b().op_arrow() as *mut Self
            ),
        )
    }

    pub unsafe fn Rehash_DirectHandle_Isolate_ptr_DirectHandle_OrderedHashSet_i32_283(
        isolate: *mut Isolate,
        table: DirectHandle<OrderedHashSet>,
        new_capacity: i32,
    ) -> MaybeDirectHandle<OrderedHashSet> {
        let new_table_candidate =
            MaybeDirectHandle::<OrderedHashSet>::internal_new_T_271_1b3f5(OrderedHashSet::Allocate_Isolate(
                isolate,
                new_capacity,
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.internal_op_deref_const_6bcd5().base) {
                    allocation_type::kYoung
                } else {
                    allocation_type::kOld
                },
            ));
        let mut new_table = DirectHandle::<OrderedHashSet>::new();
        if !new_table_candidate.internal_ToHandle_T_const_282_87837(&raw mut new_table) {
            return new_table_candidate;
        }
        let mut new_entry: i32 = 0;
        let mut removed_holes_index: i32 = 0;
        let mut range_1 = Self::IterateEntries::<{ OrderedHashSet::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
        );
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let old_entry = InternalIndex::op_deref(&raw mut begin_1);
                let old_entry_raw = old_entry.as_int();
                let key = Self::KeyAt::<{ OrderedHashSet::kPrefixSize }, { Self::internal_kEntrySize_730b9 }>(
                    table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                    old_entry,
                );
                if IsHashTableHole(key) {
                    Self::SetRemovedIndexAt::<{ OrderedHashSet::kPrefixSize }>(
                        table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                        removed_holes_index,
                        old_entry_raw,
                    );
                    removed_holes_index = removed_holes_index.wrapping_add(1);
                    break 'next;
                }
                let bucket = Self::HashToBucket::<{ OrderedHashSet::kPrefixSize }>(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                    Smi::ToInt(Object::GetHash(key)),
                );
                let chain_entry = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    Self::HashTableStartIndex::<{ OrderedHashSet::kPrefixSize }>().wrapping_add(bucket) as u32,
                );
                <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    Self::HashTableStartIndex::<{ OrderedHashSet::kPrefixSize }>().wrapping_add(bucket) as u32,
                    Smi::FromInt(new_entry),
                );
                let new_index =
                    Self::EntryToIndexRaw::<{ OrderedHashSet::kPrefixSize }, { Self::internal_kEntrySize_730b9 }>(
                        new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                        new_entry,
                    );
                let old_index =
                    Self::EntryToIndexRaw::<{ OrderedHashSet::kPrefixSize }, { Self::internal_kEntrySize_730b9 }>(
                        table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                        old_entry_raw,
                    );
                for i in 0..1i32 {
                    let value = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                        table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase<FixedArray, Object>,
                        (old_index + i) as u32,
                    );
                    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut TaggedArrayBase<FixedArray, Object>,
                        (new_index + i) as u32,
                        value,
                        kDefaultMode,
                    );
                }
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    new_index.wrapping_add(Self::internal_kChainOffset_5f96b) as u32,
                    chain_entry,
                    kDefaultMode,
                );
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::SetNumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
            new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
            Self::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
                table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self,
            ),
        );
        if Self::NumberOfBuckets::<{ OrderedHashSet::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self,
        ) > 0
        {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::SetNextTable::<{ OrderedHashSet::kPrefixSize }>(
                table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                new_table.internal_op_deref_const_6bcd5(),
            );
        }
        new_table_candidate
    }

    pub unsafe fn Rehash_Handle_Isolate_ptr_Handle_OrderedHashSet_i32_283(
        isolate: *mut Isolate,
        table: Handle<OrderedHashSet>,
        new_capacity: i32,
    ) -> MaybeHandle<OrderedHashSet> {
        let new_table_candidate = OrderedHashSet::Allocate_Isolate(
            isolate,
            new_capacity,
            if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.internal_op_deref_const_a21ff().base) {
                allocation_type::kYoung
            } else {
                allocation_type::kOld
            },
        );
        let mut new_table = DirectHandle::<OrderedHashSet>::new();
        if !new_table_candidate.internal_ToHandle_T_const_35_257d1(&raw mut new_table) {
            return new_table_candidate;
        }
        let mut new_entry: i32 = 0;
        let mut removed_holes_index: i32 = 0;
        let mut range_1 = Self::IterateEntries::<{ OrderedHashSet::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
        );
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let old_entry = InternalIndex::op_deref(&raw mut begin_1);
                let old_entry_raw = old_entry.as_int();
                let key = Self::KeyAt::<{ OrderedHashSet::kPrefixSize }, { Self::internal_kEntrySize_730b9 }>(
                    table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                    old_entry,
                );
                if IsHashTableHole(key) {
                    Self::SetRemovedIndexAt::<{ OrderedHashSet::kPrefixSize }>(
                        table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                        removed_holes_index,
                        old_entry_raw,
                    );
                    removed_holes_index = removed_holes_index.wrapping_add(1);
                    break 'next;
                }
                let bucket = Self::HashToBucket::<{ OrderedHashSet::kPrefixSize }>(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                    Smi::ToInt(Object::GetHash(key)),
                );
                let chain_entry = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    Self::HashTableStartIndex::<{ OrderedHashSet::kPrefixSize }>().wrapping_add(bucket) as u32,
                );
                <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    Self::HashTableStartIndex::<{ OrderedHashSet::kPrefixSize }>().wrapping_add(bucket) as u32,
                    Smi::FromInt(new_entry),
                );
                let new_index =
                    Self::EntryToIndexRaw::<{ OrderedHashSet::kPrefixSize }, { Self::internal_kEntrySize_730b9 }>(
                        new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                        new_entry,
                    );
                let old_index =
                    Self::EntryToIndexRaw::<{ OrderedHashSet::kPrefixSize }, { Self::internal_kEntrySize_730b9 }>(
                        table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                        old_entry_raw,
                    );
                for i in 0..1i32 {
                    let value = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                        table.internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        (old_index + i) as u32,
                    );
                    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut TaggedArrayBase<FixedArray, Object>,
                        (new_index + i) as u32,
                        value,
                        kDefaultMode,
                    );
                }
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    new_index.wrapping_add(Self::internal_kChainOffset_5f96b) as u32,
                    chain_entry,
                    kDefaultMode,
                );
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::SetNumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
            new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
            Self::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
                table.internal_op_arrow_const_e867b().op_arrow() as *const Self
            ),
        );
        if Self::NumberOfBuckets::<{ OrderedHashSet::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const Self
        ) > 0
        {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::SetNextTable::<{ OrderedHashSet::kPrefixSize }>(
                table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                new_table.internal_op_deref_const_6bcd5(),
            );
        }
        new_table_candidate
    }

    pub unsafe fn Delete_Tagged_OrderedHashSet(
        isolate: *mut Isolate,
        table: internal_Tagged_c3d49<OrderedHashSet>,
        key: Tagged_Object,
    ) -> bool {
        let entry = Self::FindEntry::<
            { OrderedHashSet::kPrefixSize },
            { Self::internal_kChainOffset_5f96b },
            { Self::internal_kEntrySize_730b9 },
        >(table.op_arrow() as *mut Self, isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let nof = Self::NumberOfElements::<{ OrderedHashSet::kPrefixSize }>(table.op_arrow() as *const Self);
        let nod = Self::NumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(table.op_arrow() as *const Self);
        let index = Self::EntryToIndex::<{ OrderedHashSet::kPrefixSize }, { Self::internal_kEntrySize_730b9 }>(
            table.op_arrow() as *mut Self,
            entry,
        );
        let hash_table_hole = Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).hash_table_hole_value().base.base.base,
        );
        for i in 0..1i32 {
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                (index + i) as u32,
                hash_table_hole,
                kDefaultMode,
            );
        }
        Self::SetNumberOfElements::<{ OrderedHashSet::kPrefixSize }>(
            table.op_arrow() as *mut Self,
            nof.wrapping_sub(1),
        );
        Self::SetNumberOfDeletedElements::<{ OrderedHashSet::kPrefixSize }>(
            table.op_arrow() as *mut Self,
            nod.wrapping_add(1),
        );
        true
    }

    pub const internal_kEntrySize_730b9: i32 = 1 + 1;

    pub const internal_kChainOffset_5f96b: i32 = 1;
}

impl OrderedHashTable<OrderedNameDictionary, 3> {
    pub unsafe fn internal_Allocate_Isolate_ptr_i32_AllocationType_d4279(
        isolate: *mut Isolate,
        mut capacity: i32,
        allocation: AllocationType,
    ) -> MaybeHandle<OrderedNameDictionary> {
        // Capacity must be a power of two, since we depend on being able
        // to divide and multiple by 2 (kLoadFactor) to derive capacity
        // from number of buckets. If we decide to change kLoadFactor
        // to something other than 2, capacity should be stored as another
        // field of this object.
        capacity = bit_ceil_u32(kInitialCapacity.max(capacity) as u32) as i32;
        if capacity > Self::MaxCapacity::<{ OrderedNameDictionary::kPrefixSize }, { Self::internal_kEntrySize_140aa }>()
        {
            // Throw RangeError with a generic message.
            Isolate::Throw(
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::internal_NewRangeError_MessageTemplate_T_1090_54cc1::<InternalizedString>(
                        Isolate::factory(isolate),
                        message_template::kCollectionGrowFailed,
                        FactoryBase::<Factory>::internal_empty_string_2ea47(
                            Isolate::factory(isolate) as *mut FactoryBase<Factory>
                        ),
                    )
                    .internal_op_deref_const_a21ff()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle::<OrderedNameDictionary>::new_NullMaybeType(kNullMaybe);
        }
        let num_buckets = capacity / kLoadFactor;
        // TODO(375937549): Convert to uint32_t.
        let length = Self::HashTableStartIndex::<{ OrderedNameDictionary::kPrefixSize }>()
            .wrapping_add(num_buckets)
            .wrapping_add(capacity.wrapping_mul(Self::internal_kEntrySize_140aa));
        let backing_store =
            FactoryBase::<Factory>::internal_NewFixedArrayWithMap_DirectHandle_Map_u32_AllocationType_844d4(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                DirectHandle::<Map>::internal_new_T_674_f08ef(OrderedNameDictionary::GetMap(Isolate::roots_table(
                    isolate,
                ))),
                length as u32,
                allocation,
            );
        let table = internal_Cast_T_SourceLocation_520_d4b93::<FixedArray, OrderedNameDictionary>(
            backing_store,
            SourceLocation::CurrentIfDebug(),
        );
        let raw_table = table.internal_op_deref_const_a21ff();
        for i in 0..num_buckets {
            <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                raw_table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                Self::HashTableStartIndex::<{ OrderedNameDictionary::kPrefixSize }>().wrapping_add(i) as u32,
                Smi::FromInt(kNotFound),
            );
        }
        Self::SetNumberOfBuckets::<{ OrderedNameDictionary::kPrefixSize }>(
            raw_table.op_arrow() as *mut Self,
            num_buckets,
        );
        Self::SetNumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(raw_table.op_arrow() as *mut Self, 0);
        Self::SetNumberOfDeletedElements::<{ OrderedNameDictionary::kPrefixSize }>(
            raw_table.op_arrow() as *mut Self,
            0,
        );
        MaybeHandle::<OrderedNameDictionary>::new_T_39::<OrderedNameDictionary>(table)
    }

    pub unsafe fn internal_AllocateEmpty_Isolate_ptr_AllocationType_RootIndex_50962(
        isolate: *mut Isolate,
        allocation: AllocationType,
        root_index: RootIndex,
    ) -> MaybeHandle<OrderedNameDictionary> {
        // This is only supposed to be used to create the canonical empty versions
        // of each ordered structure, and should not be used afterwards.
        // Requires that the map has already been set up in the roots table.
        // TODO(375937549): Convert to uint32_t.
        let length = Self::HashTableStartIndex::<{ OrderedNameDictionary::kPrefixSize }>();
        let backing_store =
            FactoryBase::<Factory>::internal_NewFixedArrayWithMap_DirectHandle_Map_u32_AllocationType_844d4(
                Isolate::factory(isolate) as *mut FactoryBase<Factory>,
                DirectHandle::<Map>::internal_new_T_674_f08ef(OrderedNameDictionary::GetMap(Isolate::roots_table(
                    isolate,
                ))),
                length as u32,
                allocation,
            );
        let table = internal_Cast_T_SourceLocation_520_d4b93::<FixedArray, OrderedNameDictionary>(
            backing_store,
            SourceLocation::CurrentIfDebug(),
        );
        let raw_table = table.internal_op_deref_const_a21ff();
        Self::SetNumberOfBuckets::<{ OrderedNameDictionary::kPrefixSize }>(raw_table.op_arrow() as *mut Self, 0);
        Self::SetNumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(raw_table.op_arrow() as *mut Self, 0);
        Self::SetNumberOfDeletedElements::<{ OrderedNameDictionary::kPrefixSize }>(
            raw_table.op_arrow() as *mut Self,
            0,
        );
        MaybeHandle::<OrderedNameDictionary>::new_T_39::<OrderedNameDictionary>(table)
    }

    pub unsafe fn EnsureCapacityForAdding_DirectHandle_DirectHandle_OrderedNameDictionary(
        isolate: *mut Isolate,
        table: DirectHandle<OrderedNameDictionary>,
    ) -> MaybeDirectHandle<OrderedNameDictionary> {
        let nof = Self::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self,
        );
        let nod = Self::NumberOfDeletedElements::<{ OrderedNameDictionary::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self,
        );
        let capacity = Self::Capacity::<{ OrderedNameDictionary::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
        );
        if nof.wrapping_add(nod) < capacity {
            return MaybeDirectHandle::<OrderedNameDictionary>::new_T_259::<OrderedNameDictionary>(table);
        }
        let new_capacity: i32 = if capacity == 0 {
            // step from empty to minimum proper size
            kInitialCapacity
        } else if nod >= capacity >> 1 {
            // Don't need to grow if we can simply clear out deleted entries instead.
            // Note that we can't compact in place, though, so we always allocate
            // a new table.
            capacity
        } else {
            capacity << 1
        };
        OrderedNameDictionary::Rehash_DirectHandle(isolate, table, new_capacity)
    }

    pub unsafe fn EnsureCapacityForAdding_Handle_Handle_OrderedNameDictionary(
        isolate: *mut Isolate,
        table: Handle<OrderedNameDictionary>,
    ) -> MaybeHandle<OrderedNameDictionary> {
        let nof = Self::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const Self,
        );
        let nod = Self::NumberOfDeletedElements::<{ OrderedNameDictionary::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const Self,
        );
        let capacity = Self::Capacity::<{ OrderedNameDictionary::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
        );
        if nof.wrapping_add(nod) < capacity {
            return MaybeHandle::<OrderedNameDictionary>::new_T_39::<OrderedNameDictionary>(table);
        }
        let new_capacity: i32 = if capacity == 0 {
            // step from empty to minimum proper size
            kInitialCapacity
        } else if nod >= capacity >> 1 {
            // Don't need to grow if we can simply clear out deleted entries instead.
            // Note that we can't compact in place, though, so we always allocate
            // a new table.
            capacity
        } else {
            capacity << 1
        };
        OrderedNameDictionary::Rehash_Handle(isolate, table, new_capacity)
    }

    pub unsafe fn Shrink_DirectHandle_DirectHandle_OrderedNameDictionary(
        isolate: *mut Isolate,
        table: DirectHandle<OrderedNameDictionary>,
    ) -> DirectHandle<OrderedNameDictionary> {
        let nof = Self::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self,
        );
        let capacity = Self::Capacity::<{ OrderedNameDictionary::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
        );
        if nof >= capacity >> 2 {
            return table;
        }
        OrderedNameDictionary::Rehash_DirectHandle(isolate, table, capacity / 2).ToHandleChecked()
    }

    pub unsafe fn Shrink_Handle_Handle_OrderedNameDictionary(
        isolate: *mut Isolate,
        table: Handle<OrderedNameDictionary>,
    ) -> Handle<OrderedNameDictionary> {
        let nof = Self::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const Self,
        );
        let capacity = Self::Capacity::<{ OrderedNameDictionary::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
        );
        if nof >= capacity >> 2 {
            return table;
        }
        OrderedNameDictionary::Rehash_Handle(isolate, table, capacity / 2).ToHandleChecked()
    }

    pub unsafe fn Clear_Handle_OrderedNameDictionary(
        isolate: *mut Isolate,
        table: Handle<OrderedNameDictionary>,
    ) -> Handle<OrderedNameDictionary> {
        let allocation_type: AllocationType =
            if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.internal_op_deref_const_a21ff().base) {
                allocation_type::kYoung
            } else {
                allocation_type::kOld
            };
        let new_table =
            Self::internal_Allocate_Isolate_ptr_i32_AllocationType_d4279(isolate, kInitialCapacity, allocation_type)
                .ToHandleChecked();
        if Self::NumberOfBuckets::<{ OrderedNameDictionary::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const Self,
        ) > 0
        {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::SetNextTable::<{ OrderedNameDictionary::kPrefixSize }>(
                table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                new_table.internal_op_deref_const_a21ff(),
            );
            Self::SetNumberOfDeletedElements::<{ OrderedNameDictionary::kPrefixSize }>(
                table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                kClearedTableSentinel,
            );
        }
        new_table
    }

    /// Returns true if the OrderedHashTable contains the key
    pub unsafe fn HasKey_Tagged_OrderedNameDictionary(
        isolate: *mut Isolate,
        table: internal_Tagged_c3d49<OrderedNameDictionary>,
        key: Tagged_Object,
    ) -> bool {
        let entry = OrderedNameDictionary::FindEntry::<Isolate>(table.op_arrow(), isolate, key);
        entry.is_found()
    }

    pub unsafe fn Rehash_DirectHandle_DirectHandle_OrderedNameDictionary(
        isolate: *mut Isolate,
        table: DirectHandle<OrderedNameDictionary>,
        new_capacity: i32,
    ) -> MaybeDirectHandle<OrderedNameDictionary> {
        let new_table_candidate =
            MaybeDirectHandle::<OrderedNameDictionary>::internal_new_T_271_1b3f5(OrderedNameDictionary::Allocate(
                isolate,
                new_capacity,
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.internal_op_deref_const_6bcd5().base) {
                    allocation_type::kYoung
                } else {
                    allocation_type::kOld
                },
            ));
        let mut new_table = DirectHandle::<OrderedNameDictionary>::new();
        if !new_table_candidate.internal_ToHandle_T_const_282_87837(&raw mut new_table) {
            return new_table_candidate;
        }
        let mut new_entry: i32 = 0;
        let mut removed_holes_index: i32 = 0;
        let mut range_1 = Self::IterateEntries::<{ OrderedNameDictionary::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
        );
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let old_entry = InternalIndex::op_deref(&raw mut begin_1);
                let old_entry_raw = old_entry.as_int();
                let key = Self::KeyAt::<{ OrderedNameDictionary::kPrefixSize }, { Self::internal_kEntrySize_140aa }>(
                    table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                    old_entry,
                );
                if IsHashTableHole(key) {
                    Self::SetRemovedIndexAt::<{ OrderedNameDictionary::kPrefixSize }>(
                        table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                        removed_holes_index,
                        old_entry_raw,
                    );
                    removed_holes_index = removed_holes_index.wrapping_add(1);
                    break 'next;
                }
                let bucket = Self::HashToBucket::<{ OrderedNameDictionary::kPrefixSize }>(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                    Smi::ToInt(Object::GetHash(key)),
                );
                let chain_entry = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    Self::HashTableStartIndex::<{ OrderedNameDictionary::kPrefixSize }>().wrapping_add(bucket) as u32,
                );
                <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    Self::HashTableStartIndex::<{ OrderedNameDictionary::kPrefixSize }>().wrapping_add(bucket) as u32,
                    Smi::FromInt(new_entry),
                );
                let new_index = Self::EntryToIndexRaw::<
                    { OrderedNameDictionary::kPrefixSize },
                    { Self::internal_kEntrySize_140aa },
                >(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                    new_entry,
                );
                let old_index = Self::EntryToIndexRaw::<
                    { OrderedNameDictionary::kPrefixSize },
                    { Self::internal_kEntrySize_140aa },
                >(
                    table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                    old_entry_raw,
                );
                for i in 0..3i32 {
                    let value = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                        table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const TaggedArrayBase<FixedArray, Object>,
                        old_index.wrapping_add(i) as u32,
                    );
                    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut TaggedArrayBase<FixedArray, Object>,
                        new_index.wrapping_add(i) as u32,
                        value,
                        kDefaultMode,
                    );
                }
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    new_index.wrapping_add(Self::internal_kChainOffset_21e6a) as u32,
                    chain_entry,
                    kDefaultMode,
                );
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::SetNumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
            new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
            Self::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self,
            ),
        );
        if Self::NumberOfBuckets::<{ OrderedNameDictionary::kPrefixSize }>(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const Self,
        ) > 0
        {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::SetNextTable::<{ OrderedNameDictionary::kPrefixSize }>(
                table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                new_table.internal_op_deref_const_6bcd5(),
            );
        }
        new_table_candidate
    }

    pub unsafe fn Rehash_Handle_Handle_OrderedNameDictionary(
        isolate: *mut Isolate,
        table: Handle<OrderedNameDictionary>,
        new_capacity: i32,
    ) -> MaybeHandle<OrderedNameDictionary> {
        let new_table_candidate = OrderedNameDictionary::Allocate(
            isolate,
            new_capacity,
            if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.internal_op_deref_const_a21ff().base) {
                allocation_type::kYoung
            } else {
                allocation_type::kOld
            },
        );
        let mut new_table = DirectHandle::<OrderedNameDictionary>::new();
        if !new_table_candidate.internal_ToHandle_T_const_35_257d1(&raw mut new_table) {
            return new_table_candidate;
        }
        let mut new_entry: i32 = 0;
        let mut removed_holes_index: i32 = 0;
        let mut range_1 = Self::IterateEntries::<{ OrderedNameDictionary::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
        );
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let old_entry = InternalIndex::op_deref(&raw mut begin_1);
                let old_entry_raw = old_entry.as_int();
                let key = Self::KeyAt::<{ OrderedNameDictionary::kPrefixSize }, { Self::internal_kEntrySize_140aa }>(
                    table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                    old_entry,
                );
                if IsHashTableHole(key) {
                    Self::SetRemovedIndexAt::<{ OrderedNameDictionary::kPrefixSize }>(
                        table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                        removed_holes_index,
                        old_entry_raw,
                    );
                    removed_holes_index = removed_holes_index.wrapping_add(1);
                    break 'next;
                }
                let bucket = Self::HashToBucket::<{ OrderedNameDictionary::kPrefixSize }>(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                    Smi::ToInt(Object::GetHash(key)),
                );
                let chain_entry = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *const TaggedArrayBase<FixedArray, Object>,
                    Self::HashTableStartIndex::<{ OrderedNameDictionary::kPrefixSize }>().wrapping_add(bucket) as u32,
                );
                <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    Self::HashTableStartIndex::<{ OrderedNameDictionary::kPrefixSize }>().wrapping_add(bucket) as u32,
                    Smi::FromInt(new_entry),
                );
                let new_index = Self::EntryToIndexRaw::<
                    { OrderedNameDictionary::kPrefixSize },
                    { Self::internal_kEntrySize_140aa },
                >(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                    new_entry,
                );
                let old_index = Self::EntryToIndexRaw::<
                    { OrderedNameDictionary::kPrefixSize },
                    { Self::internal_kEntrySize_140aa },
                >(
                    table.internal_op_arrow_const_e867b().op_arrow() as *mut Self, old_entry_raw
                );
                for i in 0..3i32 {
                    let value = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                        table.internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                        old_index.wrapping_add(i) as u32,
                    );
                    <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                        new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut TaggedArrayBase<FixedArray, Object>,
                        new_index.wrapping_add(i) as u32,
                        value,
                        kDefaultMode,
                    );
                }
                <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                    new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                        as *mut TaggedArrayBase<FixedArray, Object>,
                    new_index.wrapping_add(Self::internal_kChainOffset_21e6a) as u32,
                    chain_entry,
                    kDefaultMode,
                );
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::SetNumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
            new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Self,
            Self::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
                table.internal_op_arrow_const_e867b().op_arrow() as *const Self,
            ),
        );
        if Self::NumberOfBuckets::<{ OrderedNameDictionary::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const Self,
        ) > 0
        {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::SetNextTable::<{ OrderedNameDictionary::kPrefixSize }>(
                table.internal_op_arrow_const_e867b().op_arrow() as *mut Self,
                new_table.internal_op_deref_const_6bcd5(),
            );
        }
        new_table_candidate
    }

    pub unsafe fn Delete_Tagged_OrderedNameDictionary(
        isolate: *mut Isolate,
        table: internal_Tagged_c3d49<OrderedNameDictionary>,
        key: Tagged_Object,
    ) -> bool {
        let entry = OrderedNameDictionary::FindEntry::<Isolate>(table.op_arrow(), isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let nof = Self::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(table.op_arrow() as *const Self);
        let nod =
            Self::NumberOfDeletedElements::<{ OrderedNameDictionary::kPrefixSize }>(table.op_arrow() as *const Self);
        let index = Self::EntryToIndex::<{ OrderedNameDictionary::kPrefixSize }, { Self::internal_kEntrySize_140aa }>(
            table.op_arrow() as *mut Self,
            entry,
        );
        let hash_table_hole = Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).hash_table_hole_value().base.base.base,
        );
        for i in 0..3i32 {
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                index.wrapping_add(i) as u32,
                hash_table_hole,
                kDefaultMode,
            );
        }
        Self::SetNumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
            table.op_arrow() as *mut Self,
            nof.wrapping_sub(1),
        );
        Self::SetNumberOfDeletedElements::<{ OrderedNameDictionary::kPrefixSize }>(
            table.op_arrow() as *mut Self,
            nod.wrapping_add(1),
        );
        true
    }

    pub const internal_kEntrySize_140aa: i32 = 3 + 1;

    pub const internal_kChainOffset_21e6a: i32 = 3;

    #[inline]
    pub unsafe fn PrefixIndex() -> i32 { 0 }
}

impl<Derived: Copy, const ENTRYSIZE: i32> OrderedHashTable<Derived, ENTRYSIZE> {
    pub unsafe fn HasKey<const N: i32, const M: i32, const K: i32>(
        isolate: *mut Isolate,
        table: internal_Tagged_c3d49<Derived>,
        key: Tagged_Object,
    ) -> bool {
        let entry = Self::FindEntry::<N, M, K>(table.op_arrow() as *mut Self, isolate, key);
        entry.is_found()
    }

    pub unsafe fn FindEntry<const N: i32, const M: i32, const K: i32>(
        this: *mut Self,
        isolate: *mut Isolate,
        key: Tagged_Object,
    ) -> InternalIndex {
        if Self::NumberOfElements::<N>(this) == 0 {
            // This is not just an optimization but also ensures that we do the right
            // thing if Capacity() == 0
            return InternalIndex::NotFound();
        }
        let hash = Object::GetHash(key);
        // If the object does not have an identity hash, it was never used as a key
        if IsUndefined(hash) {
            return InternalIndex::NotFound();
        }
        // Walk the chain in the bucket to find the key.
        let mut raw_entry = Self::HashToEntryRaw::<N>(this, Smi::ToInt(hash));
        while raw_entry != kNotFound {
            let candidate_key = Self::KeyAt::<N, K>(this, InternalIndex::new(raw_entry as usize));
            if Object::SameValueZero(candidate_key, key) {
                return InternalIndex::new(raw_entry as usize);
            }
            raw_entry = Self::NextChainEntryRaw::<M, N, K>(this, raw_entry);
        }
        InternalIndex::NotFound()
    }

    /// TODO(375937549): Convert return values to uint32_t.
    #[inline]
    pub unsafe fn NumberOfElements<const N: i32>(this: *const Self) -> i32 {
        Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            &raw const (*this).base.base,
            Self::NumberOfElementsIndex::<N>() as u32,
        ))
    }

    #[inline]
    pub unsafe fn NumberOfDeletedElements<const N: i32>(this: *const Self) -> i32 {
        Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            &raw const (*this).base.base,
            Self::NumberOfDeletedElementsIndex::<N>() as u32,
        ))
    }

    /// Returns the number of contiguous entries in the data table, starting at 0,
    /// that either are real entries or have been deleted.
    #[inline]
    pub unsafe fn UsedCapacity<const N: i32>(this: *const Self) -> i32 {
        Self::NumberOfElements::<N>(this).wrapping_add(Self::NumberOfDeletedElements::<N>(this))
    }

    #[inline]
    pub unsafe fn Capacity<const N: i32>(this: *mut Self) -> i32 {
        Self::NumberOfBuckets::<N>(this).wrapping_mul(kLoadFactor)
    }

    #[inline]
    pub unsafe fn NumberOfBuckets<const N: i32>(this: *const Self) -> i32 {
        Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            &raw const (*this).base.base,
            Self::NumberOfBucketsIndex::<N>() as u32,
        ))
    }

    #[inline]
    pub unsafe fn IterateEntries<const N: i32>(this: *mut Self) -> InternalIndex_Range {
        InternalIndex_Range::new(Self::UsedCapacity::<N>(this) as usize)
    }

    /// use IsKey to check if this is a deleted entry.
    #[inline]
    pub unsafe fn KeyAt<const N: i32, const M: i32>(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            &raw const (*this).base.base,
            Self::EntryToIndex::<N, M>(this, entry) as u32,
        )
    }

    #[inline]
    pub unsafe fn IsObsolete<const N: i32>(this: *mut Self) -> bool {
        !HeapObject::IsSmi_Object(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            &raw const (*this).base.base,
            Self::NextTableIndex::<N>() as u32,
        ))
    }

    /// The next newer table. This is only valid if the table is obsolete.
    #[inline]
    pub unsafe fn NextTable<const N: i32>(this: *mut Self) -> internal_Tagged_c3d49<Derived> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Derived>(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                &raw const (*this).base.base,
                Self::NextTableIndex::<N>() as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    /// When the table is obsolete we store the indexes of the removed holes.
    #[inline]
    pub unsafe fn RemovedIndexAt<const N: i32>(this: *mut Self, index: i32) -> i32 {
        Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            &raw const (*this).base.base,
            Self::RemovedHolesIndex::<N>().wrapping_add(index) as u32,
        ))
    }

    #[inline]
    pub unsafe fn NumberOfElementsIndex<const N: i32>() -> i32 { N }

    /// The next table is stored at the same index as the nof elements.
    #[inline]
    pub unsafe fn NextTableIndex<const N: i32>() -> i32 { Self::NumberOfElementsIndex::<N>() }

    #[inline]
    pub unsafe fn NumberOfDeletedElementsIndex<const N: i32>() -> i32 {
        Self::NumberOfElementsIndex::<N>().wrapping_add(1)
    }

    #[inline]
    pub unsafe fn NumberOfBucketsIndex<const N: i32>() -> i32 {
        Self::NumberOfDeletedElementsIndex::<N>().wrapping_add(1)
    }

    #[inline]
    pub unsafe fn HashTableStartIndex<const N: i32>() -> i32 { Self::NumberOfBucketsIndex::<N>().wrapping_add(1) }

    #[inline]
    pub unsafe fn RemovedHolesIndex<const N: i32>() -> i32 { Self::HashTableStartIndex::<N>() }

    #[inline]
    pub unsafe fn NumberOfElementsOffset<const N: i32>() -> i32 {
        <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(Self::NumberOfElementsIndex::<N>())
    }

    #[inline]
    pub unsafe fn NextTableOffset<const N: i32>() -> i32 {
        <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(Self::NextTableIndex::<N>())
    }

    #[inline]
    pub unsafe fn NumberOfDeletedElementsOffset<const N: i32>() -> i32 {
        <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(
            Self::NumberOfDeletedElementsIndex::<N>(),
        )
    }

    #[inline]
    pub unsafe fn NumberOfBucketsOffset<const N: i32>() -> i32 {
        <TaggedArrayBase<FixedArray, Object>>::internal_OffsetOfElementAt_i32_c9049(Self::NumberOfBucketsIndex::<N>())
    }

    #[inline]
    pub unsafe fn MaxCapacity<const N: i32, const M: i32>() -> i32 {
        // TODO(375937549): Convert to uint32_t.
        (FixedArray::kMaxLength as i32).wrapping_sub(Self::HashTableStartIndex::<N>()) / (1 + M * kLoadFactor)
    }

    #[inline]
    pub unsafe fn HashToEntryRaw<const N: i32>(this: *mut Self, hash: i32) -> i32 {
        let bucket = Self::HashToBucket::<N>(this, hash);
        let entry = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            &raw const (*this).base.base,
            Self::HashTableStartIndex::<N>().wrapping_add(bucket) as u32,
        );
        let entry_int = Smi::ToInt(entry);
        entry_int
    }

    #[inline]
    pub unsafe fn NextChainEntryRaw<const N: i32, const M: i32, const K: i32>(this: *mut Self, entry: i32) -> i32 {
        let next_entry = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            &raw const (*this).base.base,
            Self::EntryToIndexRaw::<M, K>(this, entry).wrapping_add(N) as u32,
        );
        let next_entry_int = Smi::ToInt(next_entry);
        next_entry_int
    }

    /// Returns an index into |this| for the given entry.
    #[inline]
    pub unsafe fn EntryToIndexRaw<const N: i32, const M: i32>(this: *mut Self, entry: i32) -> i32 {
        Self::HashTableStartIndex::<N>()
            .wrapping_add(Self::NumberOfBuckets::<N>(this))
            .wrapping_add(entry.wrapping_mul(M))
    }

    #[inline]
    pub unsafe fn EntryToIndex<const N: i32, const M: i32>(this: *mut Self, entry: InternalIndex) -> i32 {
        Self::EntryToIndexRaw::<N, M>(this, entry.as_int())
    }

    #[inline]
    pub unsafe fn HashToBucket<const N: i32>(this: *mut Self, hash: i32) -> i32 {
        hash & Self::NumberOfBuckets::<N>(this).wrapping_sub(1)
    }

    #[inline]
    pub unsafe fn SetNumberOfBuckets<const N: i32>(this: *mut Self, num: i32) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            &raw mut (*this).base.base,
            Self::NumberOfBucketsIndex::<N>() as u32,
            Smi::FromInt(num),
        );
    }

    #[inline]
    pub unsafe fn SetNumberOfElements<const N: i32>(this: *mut Self, num: i32) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            &raw mut (*this).base.base,
            Self::NumberOfElementsIndex::<N>() as u32,
            Smi::FromInt(num),
        );
    }

    #[inline]
    pub unsafe fn SetNumberOfDeletedElements<const N: i32>(this: *mut Self, num: i32) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            &raw mut (*this).base.base,
            Self::NumberOfDeletedElementsIndex::<N>() as u32,
            Smi::FromInt(num),
        );
    }

    #[inline]
    pub unsafe fn SetNextTable<const N: i32>(this: *mut Self, next_table: internal_Tagged_c3d49<Derived>) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base,
            Self::NextTableIndex::<N>() as u32,
            Tagged_Object::new_TaggedImpl_1_usize(next_table.base.base),
            kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn SetRemovedIndexAt<const N: i32>(this: *mut Self, index: i32, removed_index: i32) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            &raw mut (*this).base.base,
            Self::RemovedHolesIndex::<N>().wrapping_add(index) as u32,
            Smi::FromInt(removed_index),
        );
    }
}

impl OrderedHashSet {
    pub unsafe fn Add_DirectHandle(
        isolate: *mut Isolate,
        mut table: DirectHandle<Self>,
        key: DirectHandle<Object>,
    ) -> MaybeDirectHandle<Self> {
        let raw_key = key.internal_op_deref_const_1a7e3();
        let raw_table = table.internal_op_deref_const_6bcd5();
        let hash = Object::GetOrCreateHash(raw_key, isolate).value();
        if OrderedHashTable::<Self, 1>::NumberOfElements::<{ Self::kPrefixSize }>(
            raw_table.op_arrow() as *const OrderedHashTable<Self, 1>
        ) > 0
        {
            // Walk the chain of the bucket and try finding the key.
            let mut raw_entry = OrderedHashTable::<Self, 1>::HashToEntryRaw::<{ Self::kPrefixSize }>(
                raw_table.op_arrow() as *mut OrderedHashTable<Self, 1>,
                hash,
            );
            while raw_entry != kNotFound {
                let candidate_key = OrderedHashTable::<Self, 1>::KeyAt::<
                    { Self::kPrefixSize },
                    { OrderedHashTable::<Self, 1>::internal_kEntrySize_730b9 },
                >(
                    raw_table.op_arrow() as *mut OrderedHashTable<Self, 1>,
                    InternalIndex::new(raw_entry as usize),
                );
                // Do not add if we have the key already
                if Object::SameValueZero(candidate_key, raw_key) {
                    return MaybeDirectHandle::<Self>::new_T_259::<Self>(table);
                }
                raw_entry = OrderedHashTable::<Self, 1>::NextChainEntryRaw::<
                    { OrderedHashTable::<Self, 1>::internal_kChainOffset_5f96b },
                    { Self::kPrefixSize },
                    { OrderedHashTable::<Self, 1>::internal_kEntrySize_730b9 },
                >(raw_table.op_arrow() as *mut OrderedHashTable<Self, 1>, raw_entry);
            }
        }
        let table_candidate =
            OrderedHashTable::<Self, 1>::EnsureCapacityForAdding_DirectHandle_DirectHandle_OrderedHashSet(
                isolate, table,
            );
        if !table_candidate.internal_ToHandle_T_const_282_87837(&raw mut table) {
            rt::check!(Isolate::has_exception(isolate), V8_Fatal, c"isolate->has_exception()");
            return table_candidate;
        }
        let raw_table = table.internal_op_deref_const_6bcd5();
        // Read the existing bucket values.
        let bucket = OrderedHashTable::<Self, 1>::HashToBucket::<{ Self::kPrefixSize }>(
            raw_table.op_arrow() as *mut OrderedHashTable<Self, 1>,
            hash,
        );
        let previous_entry = OrderedHashTable::<Self, 1>::HashToEntryRaw::<{ Self::kPrefixSize }>(
            raw_table.op_arrow() as *mut OrderedHashTable<Self, 1>,
            hash,
        );
        let nof = OrderedHashTable::<Self, 1>::NumberOfElements::<{ Self::kPrefixSize }>(
            raw_table.op_arrow() as *const OrderedHashTable<Self, 1>
        );
        // Insert a new entry at the end,
        let new_entry =
            nof.wrapping_add(OrderedHashTable::<Self, 1>::NumberOfDeletedElements::<{ Self::kPrefixSize }>(
                raw_table.op_arrow() as *const OrderedHashTable<Self, 1>,
            ));
        let new_index = OrderedHashTable::<Self, 1>::EntryToIndexRaw::<
            { Self::kPrefixSize },
            { OrderedHashTable::<Self, 1>::internal_kEntrySize_730b9 },
        >(raw_table.op_arrow() as *mut OrderedHashTable<Self, 1>, new_entry);
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            raw_table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            new_index as u32,
            key.internal_op_deref_const_1a7e3(),
            kDefaultMode,
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            raw_table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            new_index.wrapping_add(OrderedHashTable::<Self, 1>::internal_kChainOffset_5f96b) as u32,
            Smi::FromInt(previous_entry),
        );
        // and point the bucket to the new entry.
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            raw_table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            OrderedHashTable::<Self, 1>::HashTableStartIndex::<{ Self::kPrefixSize }>().wrapping_add(bucket) as u32,
            Smi::FromInt(new_entry),
        );
        OrderedHashTable::<Self, 1>::SetNumberOfElements::<{ Self::kPrefixSize }>(
            raw_table.op_arrow() as *mut OrderedHashTable<Self, 1>,
            nof.wrapping_add(1),
        );
        MaybeDirectHandle::<Self>::new_T_259::<Self>(table)
    }

    pub unsafe fn Add_Handle(
        isolate: *mut Isolate,
        mut table: Handle<Self>,
        key: DirectHandle<Object>,
    ) -> MaybeHandle<Self> {
        let raw_key = key.internal_op_deref_const_1a7e3();
        let raw_table = table.internal_op_deref_const_a21ff();
        let hash = Object::GetOrCreateHash(raw_key, isolate).value();
        if OrderedHashTable::<Self, 1>::NumberOfElements::<{ Self::kPrefixSize }>(
            raw_table.op_arrow() as *const OrderedHashTable<Self, 1>
        ) > 0
        {
            // Walk the chain of the bucket and try finding the key.
            let mut raw_entry = OrderedHashTable::<Self, 1>::HashToEntryRaw::<{ Self::kPrefixSize }>(
                raw_table.op_arrow() as *mut OrderedHashTable<Self, 1>,
                hash,
            );
            while raw_entry != kNotFound {
                let candidate_key = OrderedHashTable::<Self, 1>::KeyAt::<
                    { Self::kPrefixSize },
                    { OrderedHashTable::<Self, 1>::internal_kEntrySize_730b9 },
                >(
                    raw_table.op_arrow() as *mut OrderedHashTable<Self, 1>,
                    InternalIndex::new(raw_entry as usize),
                );
                // Do not add if we have the key already
                if Object::SameValueZero(candidate_key, raw_key) {
                    return MaybeHandle::<Self>::new_T_39::<Self>(table);
                }
                raw_entry = OrderedHashTable::<Self, 1>::NextChainEntryRaw::<
                    { OrderedHashTable::<Self, 1>::internal_kChainOffset_5f96b },
                    { Self::kPrefixSize },
                    { OrderedHashTable::<Self, 1>::internal_kEntrySize_730b9 },
                >(raw_table.op_arrow() as *mut OrderedHashTable<Self, 1>, raw_entry);
            }
        }
        let table_candidate =
            OrderedHashTable::<Self, 1>::EnsureCapacityForAdding_Handle_Handle_OrderedHashSet(isolate, table);
        if !table_candidate.internal_ToHandle_T_const_64_1503d(&raw mut table) {
            rt::check!(Isolate::has_exception(isolate), V8_Fatal, c"isolate->has_exception()");
            return table_candidate;
        }
        let raw_table = table.internal_op_deref_const_a21ff();
        // Read the existing bucket values.
        let bucket = OrderedHashTable::<Self, 1>::HashToBucket::<{ Self::kPrefixSize }>(
            raw_table.op_arrow() as *mut OrderedHashTable<Self, 1>,
            hash,
        );
        let previous_entry = OrderedHashTable::<Self, 1>::HashToEntryRaw::<{ Self::kPrefixSize }>(
            raw_table.op_arrow() as *mut OrderedHashTable<Self, 1>,
            hash,
        );
        let nof = OrderedHashTable::<Self, 1>::NumberOfElements::<{ Self::kPrefixSize }>(
            raw_table.op_arrow() as *const OrderedHashTable<Self, 1>
        );
        // Insert a new entry at the end,
        let new_entry =
            nof.wrapping_add(OrderedHashTable::<Self, 1>::NumberOfDeletedElements::<{ Self::kPrefixSize }>(
                raw_table.op_arrow() as *const OrderedHashTable<Self, 1>,
            ));
        let new_index = OrderedHashTable::<Self, 1>::EntryToIndexRaw::<
            { Self::kPrefixSize },
            { OrderedHashTable::<Self, 1>::internal_kEntrySize_730b9 },
        >(raw_table.op_arrow() as *mut OrderedHashTable<Self, 1>, new_entry);
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            raw_table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            new_index as u32,
            key.internal_op_deref_const_1a7e3(),
            kDefaultMode,
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            raw_table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            new_index.wrapping_add(OrderedHashTable::<Self, 1>::internal_kChainOffset_5f96b) as u32,
            Smi::FromInt(previous_entry),
        );
        // and point the bucket to the new entry.
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            raw_table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            OrderedHashTable::<Self, 1>::HashTableStartIndex::<{ Self::kPrefixSize }>().wrapping_add(bucket) as u32,
            Smi::FromInt(new_entry),
        );
        OrderedHashTable::<Self, 1>::SetNumberOfElements::<{ Self::kPrefixSize }>(
            raw_table.op_arrow() as *mut OrderedHashTable<Self, 1>,
            nof.wrapping_add(1),
        );
        MaybeHandle::<Self>::new_T_39::<Self>(table)
    }

    pub unsafe fn ConvertToKeysArray(
        isolate: *mut Isolate,
        table: Handle<Self>,
        convert: GetKeysConversion,
    ) -> Handle<FixedArray> {
        let length = OrderedHashTable::<Self, 1>::NumberOfElements::<{ Self::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<Self, 1>,
        ) as u32;
        let nof_buckets = OrderedHashTable::<Self, 1>::NumberOfBuckets::<{ Self::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<Self, 1>,
        );
        // Convert the dictionary to a linear list.
        let result =
            internal_Cast_T_SourceLocation_520_d4b93::<Self, FixedArray>(table, SourceLocation::CurrentIfDebug());
        // From this point on table is no longer a valid OrderedHashSet.
        HeapObject::set_map(
            result.internal_op_arrow_const_e867b().op_arrow() as *mut HeapObject,
            isolate,
            <internal_Tagged_c3d49<Map>>::internal_new_T_768_ad19d::<Map>(
                ReadOnlyRoots::new_Isolate_ptr(isolate).fixed_array_map(),
            ),
        );
        for i in 0..length {
            let index = OrderedHashTable::<Self, 1>::HashTableStartIndex::<{ Self::kPrefixSize }>()
                .wrapping_add(nof_buckets)
                .wrapping_add((i as i32).wrapping_mul(OrderedHashTable::<Self, 1>::internal_kEntrySize_730b9));
            let mut key = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                table.internal_op_arrow_const_e867b().op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                index as u32,
            );
            let mut index_value: u32 = 0;
            if convert == get_keys_conversion::kConvertToString {
                if Object::ToArrayIndex(key, &raw mut index_value) {
                    // Avoid trashing the number to string cache with numbers that
                    // are not likely to be needed.
                    let use_cache = i < SmiStringCache::kMaxCapacity;
                    Tagged_Object::op_assign(
                        &raw mut key,
                        Factory::Uint32ToString(Isolate::factory(isolate), index_value, use_cache)
                            .internal_op_deref_const_6bcd5()
                            .base
                            .base,
                    );
                } else {
                    rt::check!(IsName(key), V8_Fatal, c"IsName(key)");
                }
            }
            <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
                result.internal_op_arrow_const_e867b().op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
                i,
                key,
                kDefaultMode,
            );
        }
        FixedArray::RightTrimOrEmpty_Handle(isolate, result, length)
    }

    pub unsafe fn GetEmpty(ro_roots: ReadOnlyRoots) -> Tagged_HeapObject { ro_roots.empty_ordered_hash_set().base.base }
}

impl OrderedHashMap {
    pub unsafe fn GetEmpty(ro_roots: ReadOnlyRoots) -> Tagged_HeapObject { ro_roots.empty_ordered_hash_map().base.base }
}

impl OrderedHashSet {
    pub unsafe fn Rehash_DirectHandle(isolate: *mut Isolate, table: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        OrderedHashTable::<Self, 1>::Rehash_DirectHandle_Isolate_ptr_DirectHandle_OrderedHashSet_274(isolate, table)
    }

    pub unsafe fn Rehash_Handle(isolate: *mut Isolate, table: Handle<Self>) -> MaybeHandle<Self> {
        OrderedHashTable::<Self, 1>::Rehash_Handle_Isolate_ptr_Handle_OrderedHashSet_274(isolate, table)
    }

    pub unsafe fn Rehash_DirectHandle_i32(
        isolate: *mut Isolate,
        table: DirectHandle<Self>,
        new_capacity: i32,
    ) -> MaybeDirectHandle<Self> {
        OrderedHashTable::<Self, 1>::Rehash_DirectHandle_Isolate_ptr_DirectHandle_OrderedHashSet_i32_283(
            isolate,
            table,
            new_capacity,
        )
    }

    pub unsafe fn Rehash_Handle_i32(
        isolate: *mut Isolate,
        table: Handle<Self>,
        new_capacity: i32,
    ) -> MaybeHandle<Self> {
        OrderedHashTable::<Self, 1>::Rehash_Handle_Isolate_ptr_Handle_OrderedHashSet_i32_283(
            isolate,
            table,
            new_capacity,
        )
    }
}

impl OrderedHashMap {
    pub unsafe fn Rehash_DirectHandle(isolate: *mut Isolate, table: DirectHandle<Self>) -> MaybeDirectHandle<Self> {
        OrderedHashTable::<Self, 2>::Rehash_DirectHandle(isolate, table)
    }

    pub unsafe fn Rehash_Handle(isolate: *mut Isolate, table: Handle<Self>) -> MaybeHandle<Self> {
        OrderedHashTable::<Self, 2>::Rehash_Handle(isolate, table)
    }

    pub unsafe fn Rehash_DirectHandle_i32(
        isolate: *mut Isolate,
        table: DirectHandle<Self>,
        new_capacity: i32,
    ) -> MaybeDirectHandle<Self> {
        OrderedHashTable::<Self, 2>::Rehash_DirectHandle_i32(isolate, table, new_capacity)
    }

    pub unsafe fn Rehash_Handle_i32(
        isolate: *mut Isolate,
        table: Handle<Self>,
        new_capacity: i32,
    ) -> MaybeHandle<Self> {
        OrderedHashTable::<Self, 2>::Rehash_Handle_i32(isolate, table, new_capacity)
    }
}

impl OrderedNameDictionary {
    pub unsafe fn Rehash_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle<Self>,
        new_capacity: i32,
    ) -> MaybeDirectHandle<Self> {
        let new_table_candidate = OrderedHashTable::<Self, 3>::Rehash_DirectHandle_DirectHandle_OrderedNameDictionary(
            isolate,
            table,
            new_capacity,
        );
        let mut new_table = DirectHandle::<Self>::new();
        if new_table_candidate.internal_ToHandle_T_const_282_87837(&raw mut new_table) {
            Self::SetHash(
                new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Self::Hash(table.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
            );
        }
        new_table_candidate
    }

    pub unsafe fn Rehash_Handle(isolate: *mut Isolate, table: Handle<Self>, new_capacity: i32) -> MaybeHandle<Self> {
        let new_table_candidate =
            OrderedHashTable::<Self, 3>::Rehash_Handle_Handle_OrderedNameDictionary(isolate, table, new_capacity);
        let mut new_table = DirectHandle::<Self>::new();
        if new_table_candidate.internal_ToHandle_T_const_35_257d1(&raw mut new_table) {
            Self::SetHash(
                new_table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                Self::Hash(table.internal_op_arrow_const_e867b().op_arrow()),
            );
        }
        new_table_candidate
    }
}

impl OrderedHashMap {
    /// This takes and returns raw Address values containing tagged Object
    /// pointers because it is called via ExternalReference.
    pub unsafe fn GetHash(isolate: *mut Isolate, raw_key: usize) -> usize {
        let key = Tagged_Object::new_usize(raw_key);
        let hash = Object::GetHash(key);
        // If the object does not have an identity hash, it was never used as a key
        if IsUndefined(hash) {
            return Smi::FromInt(-1).base.ptr();
        }
        hash.base.ptr()
    }

    /// Returns a value if the OrderedHashMap contains the key, otherwise
    /// returns undefined.
    pub unsafe fn Add(
        isolate: *mut Isolate,
        mut table: Handle<Self>,
        key: DirectHandle<Object>,
        value: DirectHandle<Object>,
    ) -> MaybeHandle<Self> {
        let hash = Object::GetOrCreateHash(key.internal_op_deref_const_1a7e3(), isolate).value();
        if OrderedHashTable::<Self, 2>::NumberOfElements::<{ Self::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<Self, 2>,
        ) > 0
        {
            // Walk the chain of the bucket and try finding the key.
            let raw_key = key.internal_op_deref_const_1a7e3();
            let raw_table = table.internal_op_deref_const_a21ff();
            let mut raw_entry = OrderedHashTable::<Self, 2>::HashToEntryRaw::<{ Self::kPrefixSize }>(
                raw_table.op_arrow() as *mut OrderedHashTable<Self, 2>,
                hash,
            );
            while raw_entry != kNotFound {
                let candidate_key = OrderedHashTable::<Self, 2>::KeyAt::<
                    { Self::kPrefixSize },
                    { OrderedHashTable::<Self, 2>::internal_kEntrySize_46205 },
                >(
                    raw_table.op_arrow() as *mut OrderedHashTable<Self, 2>,
                    InternalIndex::new(raw_entry as usize),
                );
                // Do not add if we have the key already
                if Object::SameValueZero(candidate_key, raw_key) {
                    return MaybeHandle::<Self>::new_T_39::<Self>(table);
                }
                raw_entry = OrderedHashTable::<Self, 2>::NextChainEntryRaw::<
                    { OrderedHashTable::<Self, 2>::internal_kChainOffset_4683c },
                    { Self::kPrefixSize },
                    { OrderedHashTable::<Self, 2>::internal_kEntrySize_46205 },
                >(raw_table.op_arrow() as *mut OrderedHashTable<Self, 2>, raw_entry);
            }
        }
        let table_candidate = OrderedHashTable::<Self, 2>::EnsureCapacityForAdding_Handle(isolate, table);
        if !table_candidate.internal_ToHandle_T_const_64_1503d(&raw mut table) {
            return table_candidate;
        }
        let raw_table = table.internal_op_deref_const_a21ff();
        // Read the existing bucket values.
        let bucket = OrderedHashTable::<Self, 2>::HashToBucket::<{ Self::kPrefixSize }>(
            raw_table.op_arrow() as *mut OrderedHashTable<Self, 2>,
            hash,
        );
        let previous_entry = OrderedHashTable::<Self, 2>::HashToEntryRaw::<{ Self::kPrefixSize }>(
            raw_table.op_arrow() as *mut OrderedHashTable<Self, 2>,
            hash,
        );
        let nof = OrderedHashTable::<Self, 2>::NumberOfElements::<{ Self::kPrefixSize }>(
            raw_table.op_arrow() as *const OrderedHashTable<Self, 2>
        );
        // Insert a new entry at the end,
        let new_entry =
            nof.wrapping_add(OrderedHashTable::<Self, 2>::NumberOfDeletedElements::<{ Self::kPrefixSize }>(
                raw_table.op_arrow() as *const OrderedHashTable<Self, 2>,
            ));
        let new_index = OrderedHashTable::<Self, 2>::EntryToIndexRaw::<
            { Self::kPrefixSize },
            { OrderedHashTable::<Self, 2>::internal_kEntrySize_46205 },
        >(raw_table.op_arrow() as *mut OrderedHashTable<Self, 2>, new_entry);
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            raw_table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            new_index as u32,
            key.internal_op_deref_const_1a7e3(),
            kDefaultMode,
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            raw_table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            new_index.wrapping_add(Self::kValueOffset) as u32,
            value.internal_op_deref_const_1a7e3(),
            kDefaultMode,
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            raw_table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            new_index.wrapping_add(OrderedHashTable::<Self, 2>::internal_kChainOffset_4683c) as u32,
            Smi::FromInt(previous_entry),
        );
        // and point the bucket to the new entry.
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            raw_table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            OrderedHashTable::<Self, 2>::HashTableStartIndex::<{ Self::kPrefixSize }>().wrapping_add(bucket) as u32,
            Smi::FromInt(new_entry),
        );
        OrderedHashTable::<Self, 2>::SetNumberOfElements::<{ Self::kPrefixSize }>(
            raw_table.op_arrow() as *mut OrderedHashTable<Self, 2>,
            nof.wrapping_add(1),
        );
        MaybeHandle::<Self>::new_T_39::<Self>(table)
    }

    pub unsafe fn SetEntry(this: *mut Self, entry: InternalIndex, key: Tagged_Object, value: Tagged_Object) {
        let index = OrderedHashTable::<Self, 2>::EntryToIndex::<
            { Self::kPrefixSize },
            { OrderedHashTable::<Self, 2>::internal_kEntrySize_46205 },
        >(this as *mut OrderedHashTable<Self, 2>, entry);
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base.base,
            index as u32,
            key,
            kDefaultMode,
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base.base,
            index.wrapping_add(Self::kValueOffset) as u32,
            value,
            kDefaultMode,
        );
    }
}

impl OrderedNameDictionary {
    pub unsafe fn FindEntry<IsolateT: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        key: Tagged_Object,
    ) -> InternalIndex {
        let raw_key =
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(key, SourceLocation::CurrentIfDebug());
        if OrderedHashTable::<Self, 3>::NumberOfElements::<{ Self::kPrefixSize }>(
            this as *const OrderedHashTable<Self, 3>,
        ) == 0
        {
            // This is not just an optimization but also ensures that we do the right
            // thing if Capacity() == 0
            return InternalIndex::NotFound();
        }
        let mut raw_entry = OrderedHashTable::<Self, 3>::HashToEntryRaw::<{ Self::kPrefixSize }>(
            this as *mut OrderedHashTable<Self, 3>,
            Name::hash(raw_key.op_arrow()) as i32,
        );
        while raw_entry != kNotFound {
            let entry = InternalIndex::new(raw_entry as usize);
            let candidate_key = OrderedHashTable::<Self, 3>::KeyAt::<
                { Self::kPrefixSize },
                { OrderedHashTable::<Self, 3>::internal_kEntrySize_140aa },
            >(this as *mut OrderedHashTable<Self, 3>, entry);
            if candidate_key.base.op_eq::<1>(raw_key.base.base) {
                return entry;
            }
            // TODO(gsathya): This is loading the bucket count from the hash
            // table for every iteration. This should be peeled out of the
            // loop.
            raw_entry = OrderedHashTable::<Self, 3>::NextChainEntryRaw::<
                { OrderedHashTable::<Self, 3>::internal_kChainOffset_21e6a },
                { Self::kPrefixSize },
                { OrderedHashTable::<Self, 3>::internal_kEntrySize_140aa },
            >(this as *mut OrderedHashTable<Self, 3>, raw_entry);
        }
        InternalIndex::NotFound()
    }

    pub unsafe fn Add(
        isolate: *mut Isolate,
        mut table: Handle<Self>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
    ) -> MaybeHandle<Self> {
        let table_candidate =
            OrderedHashTable::<Self, 3>::EnsureCapacityForAdding_Handle_Handle_OrderedNameDictionary(isolate, table);
        if !table_candidate.internal_ToHandle_T_const_64_1503d(&raw mut table) {
            return table_candidate;
        }
        let raw_table = table.internal_op_deref_const_a21ff();
        // Read the existing bucket values.
        let hash = Name::hash(key.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32;
        let bucket = OrderedHashTable::<Self, 3>::HashToBucket::<{ Self::kPrefixSize }>(
            raw_table.op_arrow() as *mut OrderedHashTable<Self, 3>,
            hash,
        );
        let previous_entry = OrderedHashTable::<Self, 3>::HashToEntryRaw::<{ Self::kPrefixSize }>(
            raw_table.op_arrow() as *mut OrderedHashTable<Self, 3>,
            hash,
        );
        let nof = OrderedHashTable::<Self, 3>::NumberOfElements::<{ Self::kPrefixSize }>(
            raw_table.op_arrow() as *const OrderedHashTable<Self, 3>
        );
        // Insert a new entry at the end,
        let new_entry =
            nof.wrapping_add(OrderedHashTable::<Self, 3>::NumberOfDeletedElements::<{ Self::kPrefixSize }>(
                raw_table.op_arrow() as *const OrderedHashTable<Self, 3>,
            ));
        let new_index = OrderedHashTable::<Self, 3>::EntryToIndexRaw::<
            { Self::kPrefixSize },
            { OrderedHashTable::<Self, 3>::internal_kEntrySize_140aa },
        >(raw_table.op_arrow() as *mut OrderedHashTable<Self, 3>, new_entry);
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            raw_table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            new_index as u32,
            Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            raw_table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            new_index.wrapping_add(Self::kValueOffset) as u32,
            value.internal_op_deref_const_1a7e3(),
            kDefaultMode,
        );
        // TODO(gsathya): Optimize how PropertyDetails are stored in this
        // dictionary to save memory (by reusing padding?) and performance
        // (by not doing the Smi conversion).
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            raw_table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            new_index.wrapping_add(Self::kPropertyDetailsOffset) as u32,
            details.AsSmi(),
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            raw_table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            new_index.wrapping_add(OrderedHashTable::<Self, 3>::internal_kChainOffset_21e6a) as u32,
            Smi::FromInt(previous_entry),
        );
        // and point the bucket to the new entry.
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            raw_table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            OrderedHashTable::<Self, 3>::HashTableStartIndex::<{ Self::kPrefixSize }>().wrapping_add(bucket) as u32,
            Smi::FromInt(new_entry),
        );
        OrderedHashTable::<Self, 3>::SetNumberOfElements::<{ Self::kPrefixSize }>(
            raw_table.op_arrow() as *mut OrderedHashTable<Self, 3>,
            nof.wrapping_add(1),
        );
        MaybeHandle::<Self>::new_T_39::<Self>(table)
    }

    pub unsafe fn SetEntry(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
    ) {
        let index = OrderedHashTable::<Self, 3>::EntryToIndex::<
            { Self::kPrefixSize },
            { OrderedHashTable::<Self, 3>::internal_kEntrySize_140aa },
        >(this as *mut OrderedHashTable<Self, 3>, entry);
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base.base,
            index as u32,
            key,
            kDefaultMode,
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base.base,
            index.wrapping_add(Self::kValueOffset) as u32,
            value,
            kDefaultMode,
        );
        // TODO(gsathya): Optimize how PropertyDetails are stored in this
        // dictionary to save memory (by reusing padding?) and performance
        // (by not doing the Smi conversion).
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            &raw mut (*this).base.base.base,
            index.wrapping_add(Self::kPropertyDetailsOffset) as u32,
            details.AsSmi(),
        );
    }

    pub unsafe fn DeleteEntry(isolate: *mut Isolate, table: Handle<Self>, entry: InternalIndex) -> Handle<Self> {
        let hash_table_hole = Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).hash_table_hole_value().base.base.base,
        );
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        Self::SetEntry(
            table.internal_op_arrow_const_e867b().op_arrow(),
            entry,
            hash_table_hole,
            hash_table_hole,
            details,
        );
        let nof = OrderedHashTable::<Self, 3>::NumberOfElements::<{ Self::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<Self, 3>,
        );
        OrderedHashTable::<Self, 3>::SetNumberOfElements::<{ Self::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *mut OrderedHashTable<Self, 3>,
            nof.wrapping_sub(1),
        );
        let nod = OrderedHashTable::<Self, 3>::NumberOfDeletedElements::<{ Self::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *const OrderedHashTable<Self, 3>,
        );
        OrderedHashTable::<Self, 3>::SetNumberOfDeletedElements::<{ Self::kPrefixSize }>(
            table.internal_op_arrow_const_e867b().op_arrow() as *mut OrderedHashTable<Self, 3>,
            nod.wrapping_add(1),
        );
        OrderedHashTable::<Self, 3>::Shrink_Handle_Handle_OrderedNameDictionary(isolate, table)
    }
}

impl OrderedHashSet {
    pub unsafe fn Allocate_Isolate(
        isolate: *mut Isolate,
        capacity: i32,
        allocation: AllocationType,
    ) -> MaybeHandle<Self> {
        OrderedHashTable::<Self, 1>::internal_Allocate_Isolate_ptr_i32_AllocationType_98062(
            isolate, capacity, allocation,
        )
    }
}

impl OrderedHashMap {
    pub unsafe fn Allocate_Isolate(
        isolate: *mut Isolate,
        capacity: i32,
        allocation: AllocationType,
    ) -> MaybeHandle<Self> {
        OrderedHashTable::<Self, 2>::internal_Allocate_Isolate_ptr_i32_AllocationType_64e3b(
            isolate, capacity, allocation,
        )
    }
}

impl OrderedNameDictionary {
    pub unsafe fn Allocate(isolate: *mut Isolate, capacity: i32, allocation: AllocationType) -> MaybeHandle<Self> {
        let table_candidate = OrderedHashTable::<Self, 3>::internal_Allocate_Isolate_ptr_i32_AllocationType_d4279(
            isolate, capacity, allocation,
        );
        let mut table = DirectHandle::<Self>::new();
        if table_candidate.internal_ToHandle_T_const_35_257d1(&raw mut table) {
            Self::SetHash(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), PropertyArray::kNoHashSentinel);
        }
        table_candidate
    }
}

impl OrderedHashSet {
    pub unsafe fn AllocateEmpty(isolate: *mut Isolate, allocation: AllocationType) -> MaybeHandle<Self> {
        let ri = root_index::kEmptyOrderedHashSet;
        OrderedHashTable::<Self, 1>::internal_AllocateEmpty_Isolate_ptr_AllocationType_RootIndex_b0e87(
            isolate, allocation, ri,
        )
    }
}

impl OrderedHashMap {
    pub unsafe fn AllocateEmpty(isolate: *mut Isolate, allocation: AllocationType) -> MaybeHandle<Self> {
        let ri = root_index::kEmptyOrderedHashMap;
        OrderedHashTable::<Self, 2>::internal_AllocateEmpty_Isolate_ptr_AllocationType_RootIndex_7c70a(
            isolate, allocation, ri,
        )
    }
}

impl OrderedNameDictionary {
    pub unsafe fn AllocateEmpty(isolate: *mut Isolate, allocation: AllocationType) -> MaybeHandle<Self> {
        let ri = root_index::kEmptyOrderedPropertyDictionary;
        let table_candidate =
            OrderedHashTable::<Self, 3>::internal_AllocateEmpty_Isolate_ptr_AllocationType_RootIndex_50962(
                isolate, allocation, ri,
            );
        let mut table = DirectHandle::<Self>::new();
        if table_candidate.internal_ToHandle_T_const_35_257d1(&raw mut table) {
            Self::SetHash(table.op_arrow().internal_op_arrow_const_e867b().op_arrow(), PropertyArray::kNoHashSentinel);
        }
        table_candidate
    }
}

impl SmallOrderedHashSet {
    pub unsafe fn Add(isolate: *mut Isolate, mut table: Handle<Self>, key: DirectHandle<Object>) -> MaybeHandle<Self> {
        if Self::HasKey(table.internal_op_arrow_const_e867b().op_arrow(), isolate, key) {
            return MaybeHandle::<Self>::new_T_39::<Self>(table);
        }
        if SmallOrderedHashTableImpl::<Self>::internal_UsedCapacity_const_9e103(
            table.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<Self>,
        ) >= SmallOrderedHashTableImpl::<Self>::internal_Capacity_const_5a193(
            table.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<Self>,
        ) {
            let new_table = SmallOrderedHashTableImpl::<Self>::Grow_Handle_SmallOrderedHashSet(isolate, table);
            if !new_table.internal_ToHandle_T_const_64_1503d(&raw mut table) {
                return MaybeHandle::<Self>::new();
            }
        }
        let raw_table = table.internal_op_deref_const_a21ff();
        let hash = Object::GetOrCreateHash(key.internal_op_deref_const_1a7e3(), isolate).value();
        let nof = SmallOrderedHashTableImpl::<Self>::internal_NumberOfElements_const_f1675(
            raw_table.op_arrow() as *const SmallOrderedHashTableImpl<Self>
        );
        // Read the existing bucket values.
        let bucket = SmallOrderedHashTableImpl::<Self>::internal_HashToBucket_i32_const_e693a(
            raw_table.op_arrow() as *const SmallOrderedHashTableImpl<Self>,
            hash,
        );
        let previous_entry = SmallOrderedHashTableImpl::<Self>::internal_HashToFirstEntry_i32_const_5ddd7(
            raw_table.op_arrow() as *const SmallOrderedHashTableImpl<Self>,
            hash,
        );
        // Insert a new entry at the end,
        let new_entry =
            nof.wrapping_add(SmallOrderedHashTableImpl::<Self>::internal_NumberOfDeletedElements_const_06b4b(
                raw_table.op_arrow() as *const SmallOrderedHashTableImpl<Self>,
            ));
        SmallOrderedHashTableImpl::<Self>::internal_SetDataEntry_i32_i32_Tagged_Object_1f93f(
            raw_table.op_arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            Self::kKeyIndex,
            key.internal_op_deref_const_1a7e3(),
        );
        SmallOrderedHashTableImpl::<Self>::internal_SetFirstEntry_i32_u8_56338(
            raw_table.op_arrow() as *mut SmallOrderedHashTableImpl<Self>,
            bucket,
            new_entry as u8,
        );
        SmallOrderedHashTableImpl::<Self>::internal_SetNextEntry_i32_i32_e6ce6(
            raw_table.op_arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            previous_entry,
        );
        // and update book keeping.
        SmallOrderedHashTableImpl::<Self>::internal_SetNumberOfElements_i32_3b9de(
            raw_table.op_arrow() as *mut SmallOrderedHashTableImpl<Self>,
            nof.wrapping_add(1),
        );
        MaybeHandle::<Self>::new_T_39::<Self>(table)
    }

    pub unsafe fn Delete(isolate: *mut Isolate, table: internal_Tagged_c3d49<Self>, key: Tagged_Object) -> bool {
        SmallOrderedHashTableImpl::<Self>::Delete_Tagged_SmallOrderedHashSet(isolate, table, key)
    }

    pub unsafe fn HasKey(this: *mut Self, isolate: *mut Isolate, key: DirectHandle<Object>) -> bool {
        SmallOrderedHashTableImpl::<Self>::internal_HasKey_Isolate_ptr_DirectHandle_Object_a6946(
            this as *mut SmallOrderedHashTableImpl<Self>,
            isolate,
            key,
        )
    }
}

impl SmallOrderedHashMap {
    pub unsafe fn Add(
        isolate: *mut Isolate,
        mut table: Handle<Self>,
        key: DirectHandle<Object>,
        value: DirectHandle<Object>,
    ) -> MaybeHandle<Self> {
        if Self::HasKey(table.internal_op_arrow_const_e867b().op_arrow(), isolate, key) {
            return MaybeHandle::<Self>::new_T_39::<Self>(table);
        }
        if SmallOrderedHashTableImpl::<Self>::internal_UsedCapacity_const_b6342(
            table.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<Self>,
        ) >= SmallOrderedHashTableImpl::<Self>::internal_Capacity_const_62cd9(
            table.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<Self>,
        ) {
            let new_table = SmallOrderedHashTableImpl::<Self>::Grow(isolate, table);
            if !new_table.internal_ToHandle_T_const_64_1503d(&raw mut table) {
                return MaybeHandle::<Self>::new();
            }
        }
        let raw_table = table.internal_op_deref_const_a21ff();
        let hash = Object::GetOrCreateHash(key.internal_op_deref_const_1a7e3(), isolate).value();
        let nof = SmallOrderedHashTableImpl::<Self>::internal_NumberOfElements_const_3321b(
            raw_table.op_arrow() as *const SmallOrderedHashTableImpl<Self>
        );
        // Read the existing bucket values.
        let bucket = SmallOrderedHashTableImpl::<Self>::internal_HashToBucket_i32_const_6da4c(
            raw_table.op_arrow() as *const SmallOrderedHashTableImpl<Self>,
            hash,
        );
        let previous_entry = SmallOrderedHashTableImpl::<Self>::internal_HashToFirstEntry_i32_const_21a33(
            raw_table.op_arrow() as *const SmallOrderedHashTableImpl<Self>,
            hash,
        );
        // Insert a new entry at the end,
        let new_entry =
            nof.wrapping_add(SmallOrderedHashTableImpl::<Self>::internal_NumberOfDeletedElements_const_2bb3c(
                raw_table.op_arrow() as *const SmallOrderedHashTableImpl<Self>,
            ));
        SmallOrderedHashTableImpl::<Self>::internal_SetDataEntry_i32_i32_Tagged_Object_b05cc(
            raw_table.op_arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            Self::kValueIndex,
            value.internal_op_deref_const_1a7e3(),
        );
        SmallOrderedHashTableImpl::<Self>::internal_SetDataEntry_i32_i32_Tagged_Object_b05cc(
            raw_table.op_arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            Self::kKeyIndex,
            key.internal_op_deref_const_1a7e3(),
        );
        SmallOrderedHashTableImpl::<Self>::internal_SetFirstEntry_i32_u8_844ba(
            raw_table.op_arrow() as *mut SmallOrderedHashTableImpl<Self>,
            bucket,
            new_entry as u8,
        );
        SmallOrderedHashTableImpl::<Self>::internal_SetNextEntry_i32_i32_90e9b(
            raw_table.op_arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            previous_entry,
        );
        // and update book keeping.
        SmallOrderedHashTableImpl::<Self>::internal_SetNumberOfElements_i32_eb953(
            raw_table.op_arrow() as *mut SmallOrderedHashTableImpl<Self>,
            nof.wrapping_add(1),
        );
        MaybeHandle::<Self>::new_T_39::<Self>(table)
    }

    pub unsafe fn Delete(isolate: *mut Isolate, table: internal_Tagged_c3d49<Self>, key: Tagged_Object) -> bool {
        SmallOrderedHashTableImpl::<Self>::Delete(isolate, table, key)
    }

    pub unsafe fn HasKey(this: *mut Self, isolate: *mut Isolate, key: DirectHandle<Object>) -> bool {
        SmallOrderedHashTableImpl::<Self>::internal_HasKey_Isolate_ptr_DirectHandle_Object_26584(
            this as *mut SmallOrderedHashTableImpl<Self>,
            isolate,
            key,
        )
    }
}

impl SmallOrderedNameDictionary {
    pub unsafe fn Add(
        isolate: *mut Isolate,
        mut table: Handle<Self>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
    ) -> MaybeHandle<Self> {
        if SmallOrderedHashTableImpl::<Self>::internal_UsedCapacity_const_47291(
            table.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<Self>,
        ) >= SmallOrderedHashTableImpl::<Self>::internal_Capacity_const_55fd3(
            table.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<Self>,
        ) {
            let new_table = SmallOrderedHashTableImpl::<Self>::Grow_Handle_SmallOrderedNameDictionary(isolate, table);
            if !new_table.internal_ToHandle_T_const_64_1503d(&raw mut table) {
                return MaybeHandle::<Self>::new();
            }
        }
        let nof = SmallOrderedHashTableImpl::<Self>::internal_NumberOfElements_const_3f986(
            table.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<Self>,
        );
        // Read the existing bucket values.
        let hash = Name::hash(key.op_arrow().internal_op_arrow_const_e867b().op_arrow()) as i32;
        let bucket = SmallOrderedHashTableImpl::<Self>::internal_HashToBucket_i32_const_ac7d4(
            table.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<Self>,
            hash,
        );
        let previous_entry = SmallOrderedHashTableImpl::<Self>::internal_HashToFirstEntry_i32_const_5daed(
            table.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<Self>,
            hash,
        );
        // Insert a new entry at the end,
        let new_entry =
            nof.wrapping_add(SmallOrderedHashTableImpl::<Self>::internal_NumberOfDeletedElements_const_ef9a9(
                table.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<Self>,
            ));
        SmallOrderedHashTableImpl::<Self>::internal_SetDataEntry_i32_i32_Tagged_Object_62c1e(
            table.internal_op_arrow_const_e867b().op_arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            Self::kValueIndex,
            value.internal_op_deref_const_1a7e3(),
        );
        SmallOrderedHashTableImpl::<Self>::internal_SetDataEntry_i32_i32_Tagged_Object_62c1e(
            table.internal_op_arrow_const_e867b().op_arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            Self::kKeyIndex,
            Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base),
        );
        // TODO(gsathya): PropertyDetails should be stored as part of the
        // data table to save more memory.
        SmallOrderedHashTableImpl::<Self>::internal_SetDataEntry_i32_i32_Tagged_Object_62c1e(
            table.internal_op_arrow_const_e867b().op_arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            Self::kPropertyDetailsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(details.AsSmi().base),
        );
        SmallOrderedHashTableImpl::<Self>::internal_SetFirstEntry_i32_u8_7a251(
            table.internal_op_arrow_const_e867b().op_arrow() as *mut SmallOrderedHashTableImpl<Self>,
            bucket,
            new_entry as u8,
        );
        SmallOrderedHashTableImpl::<Self>::internal_SetNextEntry_i32_i32_83c3a(
            table.internal_op_arrow_const_e867b().op_arrow() as *mut SmallOrderedHashTableImpl<Self>,
            new_entry,
            previous_entry,
        );
        // and update book keeping.
        SmallOrderedHashTableImpl::<Self>::internal_SetNumberOfElements_i32_9f616(
            table.internal_op_arrow_const_e867b().op_arrow() as *mut SmallOrderedHashTableImpl<Self>,
            nof.wrapping_add(1),
        );
        MaybeHandle::<Self>::new_T_39::<Self>(table)
    }

    pub unsafe fn SetEntry(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
    ) {
        let raw_entry = entry.as_int();
        SmallOrderedHashTableImpl::<Self>::internal_SetDataEntry_i32_i32_Tagged_Object_62c1e(
            this as *mut SmallOrderedHashTableImpl<Self>,
            raw_entry,
            Self::kValueIndex,
            value,
        );
        SmallOrderedHashTableImpl::<Self>::internal_SetDataEntry_i32_i32_Tagged_Object_62c1e(
            this as *mut SmallOrderedHashTableImpl<Self>,
            raw_entry,
            Self::kKeyIndex,
            key,
        );
        // TODO(gsathya): PropertyDetails should be stored as part of the
        // data table to save more memory.
        SmallOrderedHashTableImpl::<Self>::internal_SetDataEntry_i32_i32_Tagged_Object_62c1e(
            this as *mut SmallOrderedHashTableImpl<Self>,
            raw_entry,
            Self::kPropertyDetailsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(details.AsSmi().base),
        );
    }

    pub unsafe fn DeleteEntry(isolate: *mut Isolate, table: Handle<Self>, entry: InternalIndex) -> Handle<Self> {
        let the_hole = Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value().base.base.base,
        );
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        Self::SetEntry(table.internal_op_arrow_const_e867b().op_arrow(), entry, the_hole, the_hole, details);
        let nof = SmallOrderedHashTableImpl::<Self>::internal_NumberOfElements_const_3f986(
            table.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<Self>,
        );
        SmallOrderedHashTableImpl::<Self>::internal_SetNumberOfElements_i32_9f616(
            table.internal_op_arrow_const_e867b().op_arrow() as *mut SmallOrderedHashTableImpl<Self>,
            nof.wrapping_sub(1),
        );
        let nod = SmallOrderedHashTableImpl::<Self>::internal_NumberOfDeletedElements_const_ef9a9(
            table.internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<Self>,
        );
        SmallOrderedHashTableImpl::<Self>::internal_SetNumberOfDeletedElements_i32_a6fa2(
            table.internal_op_arrow_const_e867b().op_arrow() as *mut SmallOrderedHashTableImpl<Self>,
            nod.wrapping_add(1),
        );
        SmallOrderedHashTableImpl::<Self>::Shrink_Handle_SmallOrderedNameDictionary(isolate, table)
    }
}

impl SmallOrderedHashSet {
    pub unsafe fn Rehash(isolate: *mut Isolate, table: Handle<Self>, new_capacity: i32) -> Handle<Self> {
        SmallOrderedHashTableImpl::<Self>::Rehash_Handle_SmallOrderedHashSet(isolate, table, new_capacity)
    }
}

impl SmallOrderedHashMap {
    pub unsafe fn Rehash(isolate: *mut Isolate, table: Handle<Self>, new_capacity: i32) -> Handle<Self> {
        SmallOrderedHashTableImpl::<Self>::Rehash(isolate, table, new_capacity)
    }
}

impl SmallOrderedNameDictionary {
    pub unsafe fn Rehash(isolate: *mut Isolate, table: Handle<Self>, new_capacity: i32) -> Handle<Self> {
        let new_table =
            SmallOrderedHashTableImpl::<Self>::Rehash_Handle_SmallOrderedNameDictionary(isolate, table, new_capacity);
        Self::SetHash(
            new_table.internal_op_arrow_const_e867b().op_arrow(),
            Self::Hash(table.internal_op_arrow_const_e867b().op_arrow()),
        );
        new_table
    }
}

impl OrderedHashTableHandler<SmallOrderedHashMap, OrderedHashMap> {
    pub unsafe fn internal_Allocate_Isolate_ptr_i32_b021e(
        isolate: *mut Isolate,
        capacity: i32,
    ) -> MaybeHandle<HeapObject> {
        if capacity < SmallOrderedHashTable::kMaxCapacity {
            return MaybeHandle::<HeapObject>::new_T_39::<SmallOrderedHashMap>(SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_Allocate_Isolate_ptr_i32_AllocationType_cfee1(isolate, capacity, allocation_type::kYoung));
        }
        MaybeHandle::<HeapObject>::new_T_47::<OrderedHashMap>(OrderedHashMap::Allocate_Isolate(
            isolate,
            capacity,
            allocation_type::kYoung,
        ))
    }

    pub unsafe fn internal_Delete_Isolate_ptr_Handle_HeapObject_DirectHandle_Obje_4652b(
        isolate: *mut Isolate,
        table: Handle<HeapObject>,
        key: DirectHandle<Object>,
    ) -> bool {
        if SmallOrderedHashMap::Is(DirectHandle::<HeapObject>::internal_new_T_674_f08ef(table)) {
            return SmallOrderedHashMap::Delete(
                isolate,
                internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, SmallOrderedHashMap>(
                    table,
                    SourceLocation::CurrentIfDebug(),
                )
                .internal_op_deref_const_a21ff(),
                key.internal_op_deref_const_1a7e3(),
            );
        }
        // Note: Once we migrate to the a big hash table, we never migrate
        // down to a smaller hash table.
        OrderedHashTable::<OrderedHashMap, 2>::Delete(
            isolate,
            internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, OrderedHashMap>(
                table,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_deref_const_a21ff(),
            key.internal_op_deref_const_1a7e3(),
        )
    }

    pub unsafe fn internal_HasKey_Isolate_ptr_Handle_HeapObject_Handle_Object_5565a(
        isolate: *mut Isolate,
        table: Handle<HeapObject>,
        key: Handle<Object>,
    ) -> bool {
        if SmallOrderedHashMap::Is(DirectHandle::<HeapObject>::internal_new_T_674_f08ef(table)) {
            return SmallOrderedHashMap::HasKey(
                internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, SmallOrderedHashMap>(
                    table,
                    SourceLocation::CurrentIfDebug(),
                )
                .internal_op_arrow_const_e867b()
                .op_arrow(),
                isolate,
                DirectHandle::<Object>::internal_new_T_674_f08ef(key),
            );
        }
        OrderedHashTable::<OrderedHashMap, 2>::HasKey::<
            { OrderedHashMap::kPrefixSize },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kChainOffset_4683c },
            { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
        >(
            isolate,
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<OrderedHashMap>(
                table.internal_op_deref_const_34859(),
                SourceLocation::CurrentIfDebug(),
            ),
            key.internal_op_deref_const_2e33d(),
        )
    }
}

impl OrderedHashTableHandler<SmallOrderedHashSet, OrderedHashSet> {
    pub unsafe fn internal_Allocate_Isolate_ptr_i32_c8459(
        isolate: *mut Isolate,
        capacity: i32,
    ) -> MaybeHandle<HeapObject> {
        if capacity < SmallOrderedHashTable::kMaxCapacity {
            return MaybeHandle::<HeapObject>::new_T_39::<SmallOrderedHashSet>(SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_Allocate_Isolate_ptr_i32_AllocationType_dec7f(isolate, capacity, allocation_type::kYoung));
        }
        MaybeHandle::<HeapObject>::new_T_47::<OrderedHashSet>(OrderedHashSet::Allocate_Isolate(
            isolate,
            capacity,
            allocation_type::kYoung,
        ))
    }

    pub unsafe fn internal_Delete_Isolate_ptr_Handle_HeapObject_DirectHandle_Obje_e94a9(
        isolate: *mut Isolate,
        table: Handle<HeapObject>,
        key: DirectHandle<Object>,
    ) -> bool {
        if SmallOrderedHashSet::Is(DirectHandle::<HeapObject>::internal_new_T_674_f08ef(table)) {
            return SmallOrderedHashSet::Delete(
                isolate,
                internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, SmallOrderedHashSet>(
                    table,
                    SourceLocation::CurrentIfDebug(),
                )
                .internal_op_deref_const_a21ff(),
                key.internal_op_deref_const_1a7e3(),
            );
        }
        // Note: Once we migrate to the a big hash table, we never migrate
        // down to a smaller hash table.
        OrderedHashTable::<OrderedHashSet, 1>::Delete_Tagged_OrderedHashSet(
            isolate,
            internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, OrderedHashSet>(
                table,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_deref_const_a21ff(),
            key.internal_op_deref_const_1a7e3(),
        )
    }

    pub unsafe fn internal_HasKey_Isolate_ptr_Handle_HeapObject_Handle_Object_15d95(
        isolate: *mut Isolate,
        table: Handle<HeapObject>,
        key: Handle<Object>,
    ) -> bool {
        if SmallOrderedHashSet::Is(DirectHandle::<HeapObject>::internal_new_T_674_f08ef(table)) {
            return SmallOrderedHashSet::HasKey(
                internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, SmallOrderedHashSet>(
                    table,
                    SourceLocation::CurrentIfDebug(),
                )
                .internal_op_arrow_const_e867b()
                .op_arrow(),
                isolate,
                DirectHandle::<Object>::internal_new_T_674_f08ef(key),
            );
        }
        OrderedHashTable::<OrderedHashSet, 1>::HasKey::<
            { OrderedHashSet::kPrefixSize },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kChainOffset_5f96b },
            { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
        >(
            isolate,
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<OrderedHashSet>(
                table.internal_op_deref_const_34859(),
                SourceLocation::CurrentIfDebug(),
            ),
            key.internal_op_deref_const_2e33d(),
        )
    }
}

impl OrderedHashTableHandler<SmallOrderedNameDictionary, OrderedNameDictionary> {
    pub unsafe fn internal_Allocate_Isolate_ptr_i32_c1ae2(
        isolate: *mut Isolate,
        capacity: i32,
    ) -> MaybeHandle<HeapObject> {
        if capacity < SmallOrderedHashTable::kMaxCapacity {
            return MaybeHandle::<HeapObject>::new_T_39::<SmallOrderedNameDictionary>(SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_Allocate_Isolate_ptr_i32_AllocationType_f7bbc(isolate, capacity, allocation_type::kYoung));
        }
        MaybeHandle::<HeapObject>::new_T_47::<OrderedNameDictionary>(OrderedNameDictionary::Allocate(
            isolate,
            capacity,
            allocation_type::kYoung,
        ))
    }

    pub unsafe fn internal_Delete_Isolate_ptr_Handle_HeapObject_DirectHandle_Obje_4bb19(
        isolate: *mut Isolate,
        table: Handle<HeapObject>,
        key: DirectHandle<Object>,
    ) -> bool {
        if SmallOrderedNameDictionary::Is(DirectHandle::<HeapObject>::internal_new_T_674_f08ef(table)) {
            return SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::Delete_Tagged_SmallOrderedNameDictionary(
                isolate,
                internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, SmallOrderedNameDictionary>(
                    table,
                    SourceLocation::CurrentIfDebug(),
                )
                .internal_op_deref_const_a21ff(),
                key.internal_op_deref_const_1a7e3(),
            );
        }
        // Note: Once we migrate to the a big hash table, we never migrate
        // down to a smaller hash table.
        OrderedHashTable::<OrderedNameDictionary, 3>::Delete_Tagged_OrderedNameDictionary(
            isolate,
            internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, OrderedNameDictionary>(
                table,
                SourceLocation::CurrentIfDebug(),
            )
            .internal_op_deref_const_a21ff(),
            key.internal_op_deref_const_1a7e3(),
        )
    }
}

impl OrderedHashMapHandler {
    pub unsafe fn AdjustRepresentation(
        isolate: *mut Isolate,
        table: DirectHandle<SmallOrderedHashMap>,
    ) -> MaybeHandle<OrderedHashMap> {
        let mut new_table_candidate =
            OrderedHashMap::Allocate_Isolate(isolate, OrderedHashTableMinSize, allocation_type::kYoung);
        let mut new_table = Handle::<OrderedHashMap>::new();
        if !new_table_candidate.internal_ToHandle_T_const_64_1503d(&raw mut new_table) {
            return new_table_candidate;
        }
        // TODO(gsathya): Optimize the lookup to not re calc offsets. Also,
        // unhandlify this code as we preallocate the new backing store with
        // the proper capacity.
        let mut range_1 = SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_IterateEntries_21ac6(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut SmallOrderedHashTableImpl<SmallOrderedHashMap>,
        );
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let entry = InternalIndex::op_deref(&raw mut begin_1);
                let key = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                    SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_KeyAt_InternalIndex_const_071b5(
                        table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const SmallOrderedHashTableImpl<SmallOrderedHashMap>,
                        entry,
                    ),
                    isolate,
                );
                if IsTheHole(key.internal_op_deref_const_1a7e3()) {
                    break 'next;
                }
                let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                    SmallOrderedHashTableImpl::<SmallOrderedHashMap>::internal_GetDataEntry_i32_i32_94c28(
                        table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *mut SmallOrderedHashTableImpl<SmallOrderedHashMap>,
                        entry.as_int(),
                        SmallOrderedHashMap::kValueIndex,
                    ),
                    isolate,
                );
                new_table_candidate = OrderedHashMap::Add(isolate, new_table, key, value);
                if !new_table_candidate.internal_ToHandle_T_const_64_1503d(&raw mut new_table) {
                    return new_table_candidate;
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        new_table_candidate
    }
}

impl OrderedHashSetHandler {
    pub unsafe fn AdjustRepresentation(
        isolate: *mut Isolate,
        table: DirectHandle<SmallOrderedHashSet>,
    ) -> MaybeHandle<OrderedHashSet> {
        let mut new_table_candidate =
            OrderedHashSet::Allocate_Isolate(isolate, OrderedHashTableMinSize, allocation_type::kYoung);
        let mut new_table = Handle::<OrderedHashSet>::new();
        if !new_table_candidate.internal_ToHandle_T_const_64_1503d(&raw mut new_table) {
            return new_table_candidate;
        }
        // TODO(gsathya): Optimize the lookup to not re calc offsets. Also,
        // unhandlify this code as we preallocate the new backing store with
        // the proper capacity.
        let mut range_1 = SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_IterateEntries_15a95(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut SmallOrderedHashTableImpl<SmallOrderedHashSet>,
        );
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let entry = InternalIndex::op_deref(&raw mut begin_1);
                let key = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                    SmallOrderedHashTableImpl::<SmallOrderedHashSet>::internal_KeyAt_InternalIndex_const_1a3f1(
                        table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                            as *const SmallOrderedHashTableImpl<SmallOrderedHashSet>,
                        entry,
                    ),
                    isolate,
                );
                if IsTheHole(key.internal_op_deref_const_1a7e3()) {
                    break 'next;
                }
                new_table_candidate = OrderedHashSet::Add_Handle(isolate, new_table, key);
                if !new_table_candidate.internal_ToHandle_T_const_64_1503d(&raw mut new_table) {
                    return new_table_candidate;
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        new_table_candidate
    }
}

impl OrderedNameDictionaryHandler {
    pub unsafe fn AdjustRepresentation(
        isolate: *mut Isolate,
        table: DirectHandle<SmallOrderedNameDictionary>,
    ) -> MaybeHandle<OrderedNameDictionary> {
        let mut new_table_candidate =
            OrderedNameDictionary::Allocate(isolate, OrderedHashTableMinSize, allocation_type::kYoung);
        let mut new_table = Handle::<OrderedNameDictionary>::new();
        if !new_table_candidate.internal_ToHandle_T_const_64_1503d(&raw mut new_table) {
            return new_table_candidate;
        }
        // TODO(gsathya): Optimize the lookup to not re calc offsets. Also,
        // unhandlify this code as we preallocate the new backing store with
        // the proper capacity.
        let mut range_1 = SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_IterateEntries_f19ce(
            table.op_arrow().internal_op_arrow_const_e867b().op_arrow()
                as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
        );
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let entry = InternalIndex::op_deref(&raw mut begin_1);
                let key = DirectHandle::<Name>::internal_new_T_Isolate_ptr_439a9(internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_KeyAt_InternalIndex_const_e897a(table.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>, entry), SourceLocation::CurrentIfDebug()), isolate);
                if IsTheHole_Tagged_HeapObject(key.internal_op_deref_const_6bcd5().base) {
                    break 'next;
                }
                let value = DirectHandle::<Object>::new_Tagged_Object_Isolate_ptr(
                    SmallOrderedNameDictionary::ValueAt(
                        table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                        entry,
                    ),
                    isolate,
                );
                let details = SmallOrderedNameDictionary::DetailsAt(
                    table.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
                    entry,
                );
                new_table_candidate = OrderedNameDictionary::Add(isolate, new_table, key, value, details);
                if !new_table_candidate.internal_ToHandle_T_const_64_1503d(&raw mut new_table) {
                    return new_table_candidate;
                }
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        new_table_candidate
    }
}

impl OrderedHashMapHandler {
    pub unsafe fn Add(
        isolate: *mut Isolate,
        mut table: Handle<HeapObject>,
        key: DirectHandle<Object>,
        value: DirectHandle<Object>,
    ) -> MaybeHandle<HeapObject> {
        if IsSmallOrderedHashMap(table.internal_op_deref_const_34859()) {
            let small_map = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, SmallOrderedHashMap>(
                table,
                SourceLocation::CurrentIfDebug(),
            );
            let new_map = SmallOrderedHashMap::Add(isolate, small_map, key, value);
            if !new_map.base.is_null() {
                return MaybeHandle::<HeapObject>::new_T_39::<SmallOrderedHashMap>(new_map.ToHandleChecked());
            }
            // We couldn't add to the small table, let's migrate to the
            // big table.
            let table_candidate = Self::AdjustRepresentation(
                isolate,
                DirectHandle::<SmallOrderedHashMap>::internal_new_T_674_f08ef(small_map),
            );
            if !table_candidate.internal_ToHandle_T_const_64_87d7b::<HeapObject>(&raw mut table) {
                return MaybeHandle::<HeapObject>::new_T_47::<OrderedHashMap>(table_candidate);
            }
        }
        MaybeHandle::<HeapObject>::new_T_47::<OrderedHashMap>(OrderedHashMap::Add(
            isolate,
            internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, OrderedHashMap>(
                table,
                SourceLocation::CurrentIfDebug(),
            ),
            key,
            value,
        ))
    }
}

impl OrderedHashSetHandler {
    pub unsafe fn Add(
        isolate: *mut Isolate,
        mut table: Handle<HeapObject>,
        key: DirectHandle<Object>,
    ) -> MaybeHandle<HeapObject> {
        if IsSmallOrderedHashSet(table.internal_op_deref_const_34859()) {
            let small_set = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, SmallOrderedHashSet>(
                table,
                SourceLocation::CurrentIfDebug(),
            );
            let new_set = SmallOrderedHashSet::Add(isolate, small_set, key);
            if !new_set.base.is_null() {
                return MaybeHandle::<HeapObject>::new_T_39::<SmallOrderedHashSet>(new_set.ToHandleChecked());
            }
            // We couldn't add to the small table, let's migrate to the
            // big table.
            let table_candidate = Self::AdjustRepresentation(
                isolate,
                DirectHandle::<SmallOrderedHashSet>::internal_new_T_674_f08ef(small_set),
            );
            if !table_candidate.internal_ToHandle_T_const_64_87d7b::<HeapObject>(&raw mut table) {
                return MaybeHandle::<HeapObject>::new_T_47::<OrderedHashSet>(table_candidate);
            }
        }
        MaybeHandle::<HeapObject>::new_T_47::<OrderedHashSet>(OrderedHashSet::Add_Handle(
            isolate,
            internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, OrderedHashSet>(
                table,
                SourceLocation::CurrentIfDebug(),
            ),
            key,
        ))
    }
}

impl OrderedNameDictionaryHandler {
    pub unsafe fn Add(
        isolate: *mut Isolate,
        mut table: Handle<HeapObject>,
        key: DirectHandle<Name>,
        value: DirectHandle<Object>,
        details: PropertyDetails,
    ) -> MaybeHandle<HeapObject> {
        if IsSmallOrderedNameDictionary(table.internal_op_deref_const_34859()) {
            let small_dict = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, SmallOrderedNameDictionary>(
                table,
                SourceLocation::CurrentIfDebug(),
            );
            let new_dict = SmallOrderedNameDictionary::Add(isolate, small_dict, key, value, details);
            if !new_dict.base.is_null() {
                return MaybeHandle::<HeapObject>::new_T_39::<SmallOrderedNameDictionary>(new_dict.ToHandleChecked());
            }
            // We couldn't add to the small table, let's migrate to the
            // big table.
            let table_candidate = Self::AdjustRepresentation(
                isolate,
                DirectHandle::<SmallOrderedNameDictionary>::internal_new_T_674_f08ef(small_dict),
            );
            if !table_candidate.internal_ToHandle_T_const_64_87d7b::<HeapObject>(&raw mut table) {
                return MaybeHandle::<HeapObject>::new_T_47::<OrderedNameDictionary>(table_candidate);
            }
        }
        MaybeHandle::<HeapObject>::new_T_47::<OrderedNameDictionary>(OrderedNameDictionary::Add(
            isolate,
            internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, OrderedNameDictionary>(
                table,
                SourceLocation::CurrentIfDebug(),
            ),
            key,
            value,
            details,
        ))
    }

    pub unsafe fn SetEntry(
        table: Tagged_HeapObject,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
    ) {
        if IsSmallOrderedNameDictionary(table) {
            SmallOrderedNameDictionary::SetEntry(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedNameDictionary>(
                    table,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                entry,
                key,
                value,
                details,
            );
            return;
        }
        OrderedNameDictionary::SetEntry(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<OrderedNameDictionary>(
                table,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            entry,
            key,
            value,
            details,
        );
    }

    pub unsafe fn FindEntry(
        isolate: *mut Isolate,
        table: Tagged_HeapObject,
        key: internal_Tagged_c3d49<Name>,
    ) -> InternalIndex {
        if IsSmallOrderedNameDictionary(table) {
            return SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_FindEntry_Isolate_ptr_Tagged_Object_1cb79(internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedNameDictionary>(table, SourceLocation::CurrentIfDebug()).op_arrow() as *mut SmallOrderedHashTableImpl<SmallOrderedNameDictionary>, isolate, Tagged_Object::new_TaggedImpl_1_usize(key.base.base));
        }
        OrderedNameDictionary::FindEntry::<Isolate>(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<OrderedNameDictionary>(
                table,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key.base.base),
        )
    }

    /// Returns the value for entry.
    pub unsafe fn ValueAt(table: Tagged_HeapObject, entry: InternalIndex) -> Tagged_Object {
        if IsSmallOrderedNameDictionary(table) {
            return SmallOrderedNameDictionary::ValueAt(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedNameDictionary>(
                    table,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                entry,
            );
        }
        OrderedNameDictionary::ValueAt(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<OrderedNameDictionary>(
                table,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            entry,
        )
    }

    /// Set the value for entry.
    pub unsafe fn ValueAtPut(table: Tagged_HeapObject, entry: InternalIndex, value: Tagged_Object) {
        if IsSmallOrderedNameDictionary(table) {
            SmallOrderedNameDictionary::ValueAtPut(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedNameDictionary>(
                    table,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                entry,
                value,
            );
            return;
        }
        OrderedNameDictionary::ValueAtPut(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<OrderedNameDictionary>(
                table,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            entry,
            value,
        );
    }

    /// Returns the property details for the property at entry.
    pub unsafe fn DetailsAt(table: Tagged_HeapObject, entry: InternalIndex) -> PropertyDetails {
        if IsSmallOrderedNameDictionary(table) {
            return SmallOrderedNameDictionary::DetailsAt(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedNameDictionary>(
                    table,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                entry,
            );
        }
        OrderedNameDictionary::DetailsAt(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<OrderedNameDictionary>(
                table,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            entry,
        )
    }

    /// Set the details for entry.
    pub unsafe fn DetailsAtPut(table: Tagged_HeapObject, entry: InternalIndex, details: PropertyDetails) {
        if IsSmallOrderedNameDictionary(table) {
            SmallOrderedNameDictionary::DetailsAtPut(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedNameDictionary>(
                    table,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                entry,
                details,
            );
            return;
        }
        OrderedNameDictionary::DetailsAtPut(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<OrderedNameDictionary>(
                table,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            entry,
            details,
        );
    }

    pub unsafe fn Hash(table: Tagged_HeapObject) -> i32 {
        if IsSmallOrderedNameDictionary(table) {
            return SmallOrderedNameDictionary::Hash(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedNameDictionary>(
                    table,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            );
        }
        OrderedNameDictionary::Hash(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<OrderedNameDictionary>(
                table,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
        )
    }

    pub unsafe fn SetHash(table: Tagged_HeapObject, hash: i32) {
        if IsSmallOrderedNameDictionary(table) {
            SmallOrderedNameDictionary::SetHash(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedNameDictionary>(
                    table,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
                hash,
            );
            return;
        }
        OrderedNameDictionary::SetHash(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<OrderedNameDictionary>(
                table,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            hash,
        );
    }

    pub unsafe fn KeyAt(table: Tagged_HeapObject, entry: InternalIndex) -> internal_Tagged_c3d49<Name> {
        if IsSmallOrderedNameDictionary(table) {
            return internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(
                SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_KeyAt_InternalIndex_const_e897a(
                    internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedNameDictionary>(
                        table,
                        SourceLocation::CurrentIfDebug(),
                    )
                    .op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
                    entry,
                ),
                SourceLocation::CurrentIfDebug(),
            );
        }
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(
            OrderedHashTable::<OrderedNameDictionary, 3>::KeyAt::<
                { OrderedNameDictionary::kPrefixSize },
                { OrderedHashTable::<OrderedNameDictionary, 3>::internal_kEntrySize_140aa },
            >(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<OrderedNameDictionary>(
                    table,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *mut OrderedHashTable<OrderedNameDictionary, 3>,
                entry,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn NumberOfElements(table: Tagged_HeapObject) -> i32 {
        if IsSmallOrderedNameDictionary(table) {
            return SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_NumberOfElements_const_3f986(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedNameDictionary>(
                    table,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            );
        }
        OrderedHashTable::<OrderedNameDictionary, 3>::NumberOfElements::<{ OrderedNameDictionary::kPrefixSize }>(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<OrderedNameDictionary>(
                table,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *const OrderedHashTable<OrderedNameDictionary, 3>,
        )
    }

    pub unsafe fn Capacity(table: Tagged_HeapObject) -> i32 {
        if IsSmallOrderedNameDictionary(table) {
            return SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::internal_Capacity_const_55fd3(
                internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<SmallOrderedNameDictionary>(
                    table,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow() as *const SmallOrderedHashTableImpl<SmallOrderedNameDictionary>,
            );
        }
        OrderedHashTable::<OrderedNameDictionary, 3>::Capacity::<{ OrderedNameDictionary::kPrefixSize }>(
            internal_Cast_Tagged_HeapObject_SourceLocation_520_92b15::<OrderedNameDictionary>(
                table,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *mut OrderedHashTable<OrderedNameDictionary, 3>,
        )
    }

    pub unsafe fn Shrink(isolate: *mut Isolate, table: Handle<HeapObject>) -> DirectHandle<HeapObject> {
        if IsSmallOrderedNameDictionary(table.internal_op_deref_const_34859()) {
            let small_dict = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, SmallOrderedNameDictionary>(
                table,
                SourceLocation::CurrentIfDebug(),
            );
            return DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedNameDictionary>(
                SmallOrderedHashTableImpl::<SmallOrderedNameDictionary>::Shrink_Handle_SmallOrderedNameDictionary(
                    isolate, small_dict,
                ),
            );
        }
        let large_dict = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, OrderedNameDictionary>(
            table,
            SourceLocation::CurrentIfDebug(),
        );
        DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(
            OrderedHashTable::<OrderedNameDictionary, 3>::Shrink_Handle_Handle_OrderedNameDictionary(
                isolate, large_dict,
            ),
        )
    }

    pub unsafe fn DeleteEntry(
        isolate: *mut Isolate,
        table: Handle<HeapObject>,
        entry: InternalIndex,
    ) -> DirectHandle<HeapObject> {
        if IsSmallOrderedNameDictionary(table.internal_op_deref_const_34859()) {
            let small_dict = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, SmallOrderedNameDictionary>(
                table,
                SourceLocation::CurrentIfDebug(),
            );
            return DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<SmallOrderedNameDictionary>(
                SmallOrderedNameDictionary::DeleteEntry(isolate, small_dict, entry),
            );
        }
        let large_dict = internal_Cast_T_SourceLocation_520_d4b93::<HeapObject, OrderedNameDictionary>(
            table,
            SourceLocation::CurrentIfDebug(),
        );
        DirectHandle::<HeapObject>::internal_new_T_674_84c5b::<OrderedNameDictionary>(
            OrderedNameDictionary::DeleteEntry(isolate, large_dict, entry),
        )
    }
}

impl OrderedHashTableIterator<JSMapIterator, OrderedHashMap> {
    /// Whether the iterator has more elements. This needs to be called before
    /// calling |CurrentKey| and/or |CurrentValue|.
    pub unsafe fn internal_HasMore_ca3ce(this: *mut Self) -> bool {
        let ro_roots = GetReadOnlyRoots();
        Self::Transition::<2, { OrderedHashMap::kPrefixSize }>(this);
        let table = internal_Cast_Tagged_Object_SourceLocation_520_19179::<OrderedHashMap>(
            JSCollectionIterator::table(this as *const JSCollectionIterator),
            SourceLocation::CurrentIfDebug(),
        );
        let mut index = Smi::ToInt(JSCollectionIterator::index(this as *const JSCollectionIterator));
        let used_capacity = OrderedHashTable::<OrderedHashMap, 2>::UsedCapacity::<{ OrderedHashMap::kPrefixSize }>(
            table.op_arrow() as *const OrderedHashTable<OrderedHashMap, 2>,
        );
        while index < used_capacity
            && IsHashTableHole(OrderedHashTable::<OrderedHashMap, 2>::KeyAt::<
                { OrderedHashMap::kPrefixSize },
                { OrderedHashTable::<OrderedHashMap, 2>::internal_kEntrySize_46205 },
            >(
                table.op_arrow() as *mut OrderedHashTable<OrderedHashMap, 2>,
                InternalIndex::new(index as usize),
            ))
        {
            index += 1;
        }
        JSCollectionIterator::set_index(
            this as *mut JSCollectionIterator,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(index).base),
            UPDATE_WRITE_BARRIER,
        );
        if index < used_capacity {
            return true;
        }
        JSCollectionIterator::set_table(
            this as *mut JSCollectionIterator,
            Tagged_Object::new_TaggedImpl_1_usize(OrderedHashMap::GetEmpty(ro_roots).base),
            UPDATE_WRITE_BARRIER,
        );
        false
    }
}

impl OrderedHashTableIterator<JSSetIterator, OrderedHashSet> {
    pub unsafe fn internal_HasMore_6730f(this: *mut Self) -> bool {
        let ro_roots = GetReadOnlyRoots();
        Self::Transition::<1, { OrderedHashSet::kPrefixSize }>(this);
        let table = internal_Cast_Tagged_Object_SourceLocation_520_19179::<OrderedHashSet>(
            JSCollectionIterator::table(this as *const JSCollectionIterator),
            SourceLocation::CurrentIfDebug(),
        );
        let mut index = Smi::ToInt(JSCollectionIterator::index(this as *const JSCollectionIterator));
        let used_capacity = OrderedHashTable::<OrderedHashSet, 1>::UsedCapacity::<{ OrderedHashSet::kPrefixSize }>(
            table.op_arrow() as *const OrderedHashTable<OrderedHashSet, 1>,
        );
        while index < used_capacity
            && IsHashTableHole(OrderedHashTable::<OrderedHashSet, 1>::KeyAt::<
                { OrderedHashSet::kPrefixSize },
                { OrderedHashTable::<OrderedHashSet, 1>::internal_kEntrySize_730b9 },
            >(
                table.op_arrow() as *mut OrderedHashTable<OrderedHashSet, 1>,
                InternalIndex::new(index as usize),
            ))
        {
            index += 1;
        }
        JSCollectionIterator::set_index(
            this as *mut JSCollectionIterator,
            Tagged_Object::new_TaggedImpl_1_usize(Smi::FromInt(index).base),
            UPDATE_WRITE_BARRIER,
        );
        if index < used_capacity {
            return true;
        }
        JSCollectionIterator::set_table(
            this as *mut JSCollectionIterator,
            Tagged_Object::new_TaggedImpl_1_usize(OrderedHashSet::GetEmpty(ro_roots).base),
            UPDATE_WRITE_BARRIER,
        );
        false
    }
}

// Has to be the last include (doesn't have include guards):

/// OrderedHashTable is a HashTable with Object keys that preserves
/// insertion order. There are Map and Set interfaces (OrderedHashMap
/// and OrderedHashTable, below). It is meant to be used by JSMap/JSSet.
///
/// Only Object keys are supported, with Object::SameValueZero() used as the
/// equality operator and Object::GetHash() for the hash function.
///
/// Based on the "Deterministic Hash Table" as described by Jason Orendorff at
/// https://wiki.mozilla.org/User:Jorend/Deterministic_hash_tables
/// Originally attributed to Tyler Close.
///
/// Memory layout:
///   [0] : Prefix
///   [kPrefixSize]: element count
///   [kPrefixSize + 1]: deleted element count
///   [kPrefixSize + 2]: bucket count
///   [kPrefixSize + 3..(kPrefixSize + 3 + NumberOfBuckets() - 1)]: "hash table",
///                            where each item is an offset into the
///                            data table (see below) where the first
///                            item in this bucket is stored.
///   [kPrefixSize + 3 + NumberOfBuckets()..length]: "data table", an
///                            array of length Capacity() * kEntrySize,
///                            where the first entrysize items are
///                            handled by the derived class and the
///                            item at kChainOffset is another entry
///                            into the data table indicating the next
///                            entry in this hash bucket.
///
/// When we transition the table to a new version we obsolete it and reuse parts
/// of the memory to store information how to transition an iterator to the new
/// table:
///
/// Memory layout for obsolete table:
///   [0] : Prefix
///   [kPrefixSize + 0]: Next newer table
///   [kPrefixSize + 1]: deleted element count or kClearedTableSentinel if
///                      the table was cleared
///   [kPrefixSize + 2]: bucket count
///   [kPrefixSize + 3..(kPrefixSize + 3 + NumberOfDeletedElements() - 1)]:
///                      The indexes of the removed holes. This part is only
///                      usable for non-cleared tables, as clearing removes the
///                      deleted elements count.
///   [kPrefixSize + 3 + NumberOfDeletedElements()..length]: Not used
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTable<Derived, const ENTRYSIZE: i32> {
    pub base: FixedArray,
    pub _of: std::marker::PhantomData<Derived>,
}

pub const kNotFound: i32 = -1;

/// The minimum capacity. Note that despite this value, 0 is also a permitted
/// capacity, indicating a table without any storage for elements.
pub const kInitialCapacity: i32 = 4;

pub const kLoadFactor: i32 = 2;

/// NumberOfDeletedElements is set to kClearedTableSentinel when
/// the table is cleared, which allows iterator transitions to
/// optimize that case.
pub const kClearedTableSentinel: i32 = -1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashSet {
    pub base: OrderedHashTable<OrderedHashSet, 1>,
}

impl OrderedHashSet {
    pub const kPrefixSize: i32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashMap {
    pub base: OrderedHashTable<OrderedHashMap, 2>,
}

impl OrderedHashMap {
    pub const kValueOffset: i32 = 1;

    pub const kPrefixSize: i32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallOrderedHashTable {
    pub base: HeapObject,
}
const _: () = assert!(SmallOrderedHashTable::kMaxCapacity < SmallOrderedHashTable::kNotFound as i32);

impl SmallOrderedHashTable {
    pub const kMinCapacity: i32 = 4;

    pub const kNotFound: u8 = 0xFF;

    /// We use the value 255 to indicate kNotFound for chain and bucket
    /// values, which means that this value can't be used a valid
    /// index.
    pub const kMaxCapacity: i32 = 254;

    /// The load factor is used to derive the number of buckets from
    /// capacity during Allocation. We also depend on this to calaculate
    /// the capacity from number of buckets after allocation. If we
    /// decide to change kLoadFactor to something other than 2, capacity
    /// should be stored as another field of this object.
    pub const kLoadFactor: i32 = 2;

    /// Our growth strategy involves doubling the capacity until we reach
    /// kMaxCapacity, but since the kMaxCapacity is always less than 256,
    /// we will never fully utilize this table. We special case for 256,
    /// by changing the new capacity to be kMaxCapacity in
    /// SmallOrderedHashTable::Grow.
    pub const kGrowthHack: i32 = 256;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallOrderedHashTableImpl<Derived> {
    pub base: SmallOrderedHashTable,
    pub _of: std::marker::PhantomData<Derived>,
}

impl<Derived: Copy> SmallOrderedHashTableImpl<Derived> {
    #[inline]
    pub unsafe fn PrefixOffset() -> i32 { size_of::<HeapObject>() as i32 }

    #[inline]
    pub unsafe fn internal_NumberOfElementsOffset_5e959<const N: i32>() -> i32 {
        Self::PrefixOffset() + N * kTaggedSize
    }

    #[inline]
    pub unsafe fn internal_NumberOfDeletedElementsOffset_de6f9<const N: i32>() -> i32 {
        Self::internal_NumberOfElementsOffset_5e959::<N>().wrapping_add(kOneByteSize)
    }

    #[inline]
    pub unsafe fn internal_NumberOfBucketsOffset_3563b<const N: i32>() -> i32 {
        Self::internal_NumberOfDeletedElementsOffset_de6f9::<N>().wrapping_add(kOneByteSize)
    }

    #[inline]
    pub unsafe fn internal_PaddingOffset_acab3<const N: i32>() -> i32 {
        Self::internal_NumberOfBucketsOffset_3563b::<N>().wrapping_add(kOneByteSize)
    }

    #[inline]
    pub unsafe fn internal_PaddingSize_f3695<const N: i32>() -> usize {
        RoundUp::<{ -4 }, 4>(Self::internal_PaddingOffset_acab3::<N>())
            .wrapping_sub(Self::internal_PaddingOffset_acab3::<N>()) as usize
    }

    #[inline]
    pub unsafe fn internal_DataTableStartOffset_01423<const N: i32>() -> i32 {
        Self::internal_PaddingOffset_acab3::<N>().wrapping_add(Self::internal_PaddingSize_f3695::<N>() as i32)
    }

    #[inline]
    pub unsafe fn internal_DataTableSizeFor_i32_0f87d<const N: i32>(capacity: i32) -> i32 {
        capacity.wrapping_mul(N).wrapping_mul(kTaggedSize)
    }

    /// This is used for accessing the non |DataTable| part of the
    /// structure.
    #[inline]
    pub unsafe fn getByte(this: *const Self, offset: i32, index: i32) -> u8 {
        HeapObject::ReadField::<u8>(&raw const (*this).base.base, offset.wrapping_add(index * kOneByteSize) as usize)
    }

    #[inline]
    pub unsafe fn setByte(this: *mut Self, offset: i32, index: i32, value: u8) {
        HeapObject::WriteField::<u8>(
            &raw const (*this).base.base,
            offset.wrapping_add(index * kOneByteSize) as usize,
            value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallOrderedHashSet {
    pub base: SmallOrderedHashTableImpl<SmallOrderedHashSet>,
    pub number_of_elements_: u8,
    pub number_of_deleted_elements_: u8,
    pub number_of_buckets_: u8,
    pub padding_: [u8; 1],
    pub flexible_array_member_data_: [TaggedMember<Object>; 0],
}

impl SmallOrderedHashSet {
    pub const kKeyIndex: i32 = 0;

    pub const kEntrySize: i32 = 1;

    pub const kPrefixSize: i32 = 0;
}

const _: () = assert!(kSmallOrderedHashSetMinCapacity == SmallOrderedHashTable::kMinCapacity);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallOrderedHashMap {
    pub base: SmallOrderedHashTableImpl<SmallOrderedHashMap>,
    pub number_of_elements_: u8,
    pub number_of_deleted_elements_: u8,
    pub number_of_buckets_: u8,
    pub padding_: [u8; 1],
    pub flexible_array_member_data_: [TaggedMember<Object>; 0],
}

impl SmallOrderedHashMap {
    pub const kKeyIndex: i32 = 0;

    pub const kValueIndex: i32 = 1;

    pub const kEntrySize: i32 = 2;

    pub const kPrefixSize: i32 = 0;
}

const _: () = assert!(kSmallOrderedHashMapMinCapacity == SmallOrderedHashTable::kMinCapacity);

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
pub const OrderedHashTableMinSize: i32 = SmallOrderedHashTable::kGrowthHack << 1;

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
    pub const kValueOffset: i32 = 1;

    pub const kPropertyDetailsOffset: i32 = 2;

    pub const kPrefixSize: i32 = 1;

    #[inline]
    pub unsafe fn HashIndex() -> i32 { OrderedHashTable::<Self, 3>::PrefixIndex() }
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
    pub hash_: i32,
    pub padding_0_: [i8; 0],
    pub number_of_elements_: u8,
    pub number_of_deleted_elements_: u8,
    pub number_of_buckets_: u8,
    pub padding_1_: [u8; 1],
    pub flexible_array_member_data_: [TaggedMember<Object>; 0],
}

impl SmallOrderedNameDictionary {
    pub const kKeyIndex: i32 = 0;

    pub const kValueIndex: i32 = 1;

    pub const kPropertyDetailsIndex: i32 = 2;

    pub const kEntrySize: i32 = 3;

    pub const kPrefixSize: i32 = 1;
}

// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/ordered-hash-table-inl.h, src/objects/ordered-hash-table.cc, src/objects/ordered-hash-table.h

use crate::include::v8_maybe::kNullMaybe;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::__bit::bit_ceil::bit_ceil_u32;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::{AllocationType, allocation_type, kOneByteSize, kTaggedSize};
use crate::src::common::message_template::message_template;
use crate::src::copies::base::macros::{RoundUp_4_i32, RoundUp_i32};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::execution::messages::MessageLocation;
use crate::src::handles::handles::{
    DirectHandle_HeapObject, DirectHandle_Map, DirectHandle_Name, DirectHandle_Object, DirectHandle_OrderedHashMap,
    DirectHandle_OrderedHashSet, DirectHandle_OrderedNameDictionary, DirectHandle_SmallOrderedHashMap,
    DirectHandle_SmallOrderedHashSet, DirectHandle_SmallOrderedNameDictionary, Handle_FixedArray, Handle_HeapObject,
    Handle_Map, Handle_Object, Handle_OrderedHashMap, Handle_OrderedHashSet, Handle_OrderedNameDictionary,
    Handle_SmallOrderedHashMap, Handle_SmallOrderedHashSet, Handle_SmallOrderedNameDictionary,
};
use crate::src::handles::maybe_handles::{
    MaybeDirectHandle_OrderedHashMap, MaybeDirectHandle_OrderedHashSet, MaybeDirectHandle_OrderedNameDictionary,
    MaybeHandle_HeapObject, MaybeHandle_OrderedHashMap, MaybeHandle_OrderedHashSet, MaybeHandle_OrderedNameDictionary,
    MaybeHandle_SmallOrderedHashMap, MaybeHandle_SmallOrderedHashSet, MaybeHandle_SmallOrderedNameDictionary,
};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase_Factory;
use crate::src::heap::heap_layout::HeapLayout;
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::{
    Cast_0967, Cast_34d1, Cast_929b, Cast_FixedArray_OrderedHashSet_Handle, Cast_Name_Object_Tagged,
    Cast_OrderedHashMap_FixedArray_Handle, Cast_OrderedHashMap_HeapObject_Handle,
    Cast_OrderedHashMap_HeapObject_Tagged, Cast_OrderedHashMap_Object_Tagged, Cast_OrderedHashSet_FixedArray_Handle,
    Cast_OrderedHashSet_HeapObject_Handle, Cast_OrderedHashSet_HeapObject_Tagged, Cast_OrderedHashSet_Object_Tagged,
    Cast_Smi_Object_Tagged, Cast_a416, Cast_bc93, Cast_cbb2, Cast_cc8d,
};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::heap_object::{
    HeapObject, IsName, IsOrderedHashMap, IsOrderedHashSet_Tagged_HeapObject, IsSmallOrderedHashMap,
    IsSmallOrderedHashSet, IsSmallOrderedNameDictionary,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::js_collection_iterator::{
    JSCollectionIterator, OrderedHashTableIterator_JSMapIterator_OrderedHashMap,
    OrderedHashTableIterator_JSSetIterator_OrderedHashSet,
};
use crate::src::objects::keys::{GetKeysConversion, get_keys_conversion};
use crate::src::objects::name::Name;
use crate::src::objects::number_string_cache::SmiStringCache;
use crate::src::objects::objects::{Object, UPDATE_WRITE_BARRIER};
use crate::src::objects::oddball_predicates::{IsHashTableHole, IsTheHole, IsTheHole_Tagged_HeapObject, IsUndefined};
use crate::src::objects::property_array::PropertyArray;
use crate::src::objects::property_details::{PropertyDetails, property_cell_type};
use crate::src::objects::slots::MemsetTagged_CompressedObjectSlot;
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_4012, Tagged_69de, Tagged_HeapObject, Tagged_Map, Tagged_MaybeObject, Tagged_Name, Tagged_Object,
    Tagged_OrderedHashMap, Tagged_OrderedHashSet, Tagged_OrderedNameDictionary, Tagged_SmallOrderedHashMap,
    Tagged_SmallOrderedHashSet, Tagged_SmallOrderedNameDictionary, Tagged_d1dd,
};
use crate::src::objects::tagged_field::{TaggedField_Object, TaggedMember_Object};
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots, RootIndex, RootsTable, root_index};

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline(always)]
    pub unsafe fn KeyAt(this: *const Self, entry: InternalIndex) -> Tagged_Object {
        let entry_offset = Self::GetDataEntryOffset(this, entry.as_int(), SmallOrderedHashMap::kKeyIndex);
        TaggedField_Object::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base), entry_offset)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline(always)]
    pub unsafe fn KeyAt(this: *const Self, entry: InternalIndex) -> Tagged_Object {
        let entry_offset = Self::GetDataEntryOffset(this, entry.as_int(), SmallOrderedHashSet::kKeyIndex);
        TaggedField_Object::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base), entry_offset)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn KeyAt(this: *const Self, entry: InternalIndex) -> Tagged_Object {
        let entry_offset = Self::GetDataEntryOffset(this, entry.as_int(), SmallOrderedNameDictionary::kKeyIndex);
        TaggedField_Object::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base), entry_offset)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline(always)]
    pub unsafe fn GetDataEntry(this: *mut Self, entry: i32, relative_index: i32) -> Tagged_Object {
        let entry_offset = Self::GetDataEntryOffset(this, entry, relative_index);
        TaggedField_Object::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base), entry_offset)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline(always)]
    pub unsafe fn GetDataEntry(this: *mut Self, entry: i32, relative_index: i32) -> Tagged_Object {
        let entry_offset = Self::GetDataEntryOffset(this, entry, relative_index);
        TaggedField_Object::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base), entry_offset)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline(always)]
    pub unsafe fn GetDataEntry(this: *mut Self, entry: i32, relative_index: i32) -> Tagged_Object {
        let entry_offset = Self::GetDataEntryOffset(this, entry, relative_index);
        TaggedField_Object::load(Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base), entry_offset)
    }
}

impl OrderedHashSet {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::ordered_hash_set_map(roots))
    }
}

impl OrderedHashMap {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::ordered_hash_map_map(roots))
    }
}

impl OrderedNameDictionary {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::ordered_name_dictionary_map(roots))
    }
}

impl OrderedHashMap {
    #[inline]
    pub unsafe fn ValueAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base,
            OrderedHashTable_OrderedHashMap_2::EntryToIndex(this as *mut OrderedHashTable_OrderedHashMap_2, entry)
                .wrapping_add(Self::kValueOffset) as u32,
        )
    }
}

impl OrderedNameDictionary {
    #[inline]
    pub unsafe fn ValueAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base,
            OrderedHashTable_OrderedNameDictionary_3::EntryToIndex(
                this as *mut OrderedHashTable_OrderedNameDictionary_3,
                entry,
            )
            .wrapping_add(Self::kValueOffset) as u32,
        )
    }

    // Set the value for entry.
    #[inline]
    pub unsafe fn ValueAtPut(this: *mut Self, entry: InternalIndex, value: Tagged_Object) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base,
            OrderedHashTable_OrderedNameDictionary_3::EntryToIndex(
                this as *mut OrderedHashTable_OrderedNameDictionary_3,
                entry,
            )
            .wrapping_add(Self::kValueOffset) as u32,
            value,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }

    // Returns the property details for the property at entry.
    #[inline]
    pub unsafe fn DetailsAt(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        // TODO(gsathya): Optimize the cast away.
        PropertyDetails::new_Tagged_Smi(Cast_Smi_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                &raw const (*this).base.base.base,
                OrderedHashTable_OrderedNameDictionary_3::EntryToIndex(
                    this as *mut OrderedHashTable_OrderedNameDictionary_3,
                    entry,
                )
                .wrapping_add(Self::kPropertyDetailsOffset) as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn DetailsAtPut(this: *mut Self, entry: InternalIndex, value: PropertyDetails) {
        // TODO(gsathya): Optimize the cast away.
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base.base,
            OrderedHashTable_OrderedNameDictionary_3::EntryToIndex(
                this as *mut OrderedHashTable_OrderedNameDictionary_3,
                entry,
            )
            .wrapping_add(Self::kPropertyDetailsOffset) as u32,
            value.AsSmi(),
        );
    }
}

impl SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn ValueAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        SmallOrderedHashTableImpl_SmallOrderedNameDictionary::GetDataEntry(
            this as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            entry.as_int(),
            Self::kValueIndex,
        )
    }

    // Set the value for entry.
    #[inline]
    pub unsafe fn ValueAtPut(this: *mut Self, entry: InternalIndex, value: Tagged_Object) {
        SmallOrderedHashTableImpl_SmallOrderedNameDictionary::SetDataEntry(
            this as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            entry.as_int(),
            Self::kValueIndex,
            value,
        );
    }

    // Returns the property details for the property at entry.
    #[inline]
    pub unsafe fn DetailsAt(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        // TODO(gsathya): Optimize the cast away. And store this in the data table.
        PropertyDetails::new_Tagged_Smi(Cast_Smi_Object_Tagged(
            SmallOrderedHashTableImpl_SmallOrderedNameDictionary::GetDataEntry(
                this as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                entry.as_int(),
                Self::kPropertyDetailsIndex,
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    // Set the details for entry.
    #[inline]
    pub unsafe fn DetailsAtPut(this: *mut Self, entry: InternalIndex, value: PropertyDetails) {
        // TODO(gsathya): Optimize the cast away. And store this in the data table.
        SmallOrderedHashTableImpl_SmallOrderedNameDictionary::SetDataEntry(
            this as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            entry.as_int(),
            Self::kPropertyDetailsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(value.AsSmi().base),
        );
    }
}

impl OrderedHashSet {
    #[inline]
    pub unsafe fn Is(table: DirectHandle_HeapObject) -> bool { IsOrderedHashSet_Tagged_HeapObject(table.op_deref()) }
}

impl OrderedHashMap {
    #[inline]
    pub unsafe fn Is(table: DirectHandle_HeapObject) -> bool { IsOrderedHashMap(table.op_deref()) }
}

impl SmallOrderedHashSet {
    #[inline]
    pub unsafe fn Is(table: DirectHandle_HeapObject) -> bool { IsSmallOrderedHashSet(table.op_deref()) }
}

impl SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn Is(table: DirectHandle_HeapObject) -> bool { IsSmallOrderedNameDictionary(table.op_deref()) }
}

impl SmallOrderedHashMap {
    #[inline]
    pub unsafe fn Is(table: DirectHandle_HeapObject) -> bool { IsSmallOrderedHashMap(table.op_deref()) }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    pub unsafe fn SetDataEntry(this: *mut Self, entry: i32, relative_index: i32, value: Tagged_Object) {
        let entry_offset = Self::GetDataEntryOffset(this, entry, relative_index);
        TaggedField_Object::Relaxed_Store(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            entry_offset,
            value,
        );
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base,
            HeapObject::RawMaybeWeakField(&raw const (*Tagged_d1dd::new(this).op_arrow()).base.base, entry_offset),
            value,
            UPDATE_WRITE_BARRIER,
        );
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    pub unsafe fn SetDataEntry(this: *mut Self, entry: i32, relative_index: i32, value: Tagged_Object) {
        let entry_offset = Self::GetDataEntryOffset(this, entry, relative_index);
        TaggedField_Object::Relaxed_Store(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            entry_offset,
            value,
        );
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base,
            HeapObject::RawMaybeWeakField(&raw const (*Tagged_4012::new(this).op_arrow()).base.base, entry_offset),
            value,
            UPDATE_WRITE_BARRIER,
        );
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    pub unsafe fn SetDataEntry(this: *mut Self, entry: i32, relative_index: i32, value: Tagged_Object) {
        let entry_offset = Self::GetDataEntryOffset(this, entry, relative_index);
        TaggedField_Object::Relaxed_Store(
            Tagged_HeapObject::new_HeapObject_ptr(&raw const (*this).base.base),
            entry_offset,
            value,
        );
        WriteBarrier::ForValue_Object_CompressedMaybeObjectSlot(
            &raw mut (*this).base.base,
            HeapObject::RawMaybeWeakField(&raw const (*Tagged_69de::new(this).op_arrow()).base.base, entry_offset),
            value,
            UPDATE_WRITE_BARRIER,
        );
    }
}

impl OrderedHashTableIterator_JSMapIterator_OrderedHashMap {
    #[inline]
    pub unsafe fn CurrentKey(this: *mut Self) -> Tagged_Object {
        let table = Cast_OrderedHashMap_Object_Tagged(
            JSCollectionIterator::table(this as *const JSCollectionIterator),
            SourceLocation::CurrentIfDebug(),
        );
        let index = Smi::ToInt(JSCollectionIterator::index(this as *const JSCollectionIterator));
        let entry = InternalIndex::new(index as usize);
        let key =
            OrderedHashTable_OrderedHashMap_2::KeyAt(table.op_arrow() as *mut OrderedHashTable_OrderedHashMap_2, entry);
        key
    }
}

impl OrderedHashTableIterator_JSSetIterator_OrderedHashSet {
    #[inline]
    pub unsafe fn CurrentKey(this: *mut Self) -> Tagged_Object {
        let table = Cast_OrderedHashSet_Object_Tagged(
            JSCollectionIterator::table(this as *const JSCollectionIterator),
            SourceLocation::CurrentIfDebug(),
        );
        let index = Smi::ToInt(JSCollectionIterator::index(this as *const JSCollectionIterator));
        let entry = InternalIndex::new(index as usize);
        let key =
            OrderedHashTable_OrderedHashSet_1::KeyAt(table.op_arrow() as *mut OrderedHashTable_OrderedHashSet_1, entry);
        key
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
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base.base,
            Self::HashIndex() as u32,
            Smi::FromInt(hash),
        );
    }

    #[inline]
    pub unsafe fn Hash(this: *mut Self) -> i32 {
        let hash_obj =
            TaggedArrayBase_FixedArray_Object::get(&raw const (*this).base.base.base, Self::HashIndex() as u32);
        let hash = Smi::ToInt(hash_obj);
        hash
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    pub unsafe fn Allocate(
        isolate: *mut Isolate,
        mut capacity: i32,
        allocation: AllocationType,
    ) -> MaybeHandle_OrderedHashMap {
        // Capacity must be a power of two, since we depend on being able
        // to divide and multiple by 2 (kLoadFactor) to derive capacity
        // from number of buckets. If we decide to change kLoadFactor
        // to something other than 2, capacity should be stored as another
        // field of this object.
        capacity = bit_ceil_u32(Self::kInitialCapacity.max(capacity) as u32) as i32;
        if capacity > Self::MaxCapacity() {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_InternalizedString(
                        Isolate::factory(isolate__),
                        message_template::kCollectionGrowFailed,
                        FactoryBase_Factory::empty_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle_OrderedHashMap::new_NullMaybeType(kNullMaybe);
        }
        let num_buckets: i32 = capacity / Self::kLoadFactor;
        // TODO(375937549): Convert to uint32_t.
        let length: i32 =
            Self::HashTableStartIndex().wrapping_add(num_buckets).wrapping_add(capacity.wrapping_mul(Self::kEntrySize));
        let backing_store = FactoryBase_Factory::NewFixedArrayWithMap(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            DirectHandle_Map::new_Map(OrderedHashMap::GetMap(Isolate::roots_table(isolate))),
            length as u32,
            allocation,
        );
        let table = Cast_OrderedHashMap_FixedArray_Handle(backing_store, SourceLocation::CurrentIfDebug());
        let raw_table: Tagged_OrderedHashMap = table.op_deref();
        for i in 0..num_buckets {
            TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                &raw mut (*raw_table.op_arrow()).base.base.base,
                Self::HashTableStartIndex().wrapping_add(i) as u32,
                Smi::FromInt(Self::kNotFound),
            );
        }
        Self::SetNumberOfBuckets(raw_table.op_arrow() as *mut Self, num_buckets);
        Self::SetNumberOfElements(raw_table.op_arrow() as *mut Self, 0);
        Self::SetNumberOfDeletedElements(raw_table.op_arrow() as *mut Self, 0);
        MaybeHandle_OrderedHashMap::new_OrderedHashMap(table)
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    pub unsafe fn Allocate(
        isolate: *mut Isolate,
        mut capacity: i32,
        allocation: AllocationType,
    ) -> MaybeHandle_OrderedHashSet {
        // Capacity must be a power of two, since we depend on being able
        // to divide and multiple by 2 (kLoadFactor) to derive capacity
        // from number of buckets. If we decide to change kLoadFactor
        // to something other than 2, capacity should be stored as another
        // field of this object.
        capacity = bit_ceil_u32(Self::kInitialCapacity.max(capacity) as u32) as i32;
        if capacity > Self::MaxCapacity() {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_InternalizedString(
                        Isolate::factory(isolate__),
                        message_template::kCollectionGrowFailed,
                        FactoryBase_Factory::empty_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle_OrderedHashSet::new_NullMaybeType(kNullMaybe);
        }
        let num_buckets: i32 = capacity / Self::kLoadFactor;
        // TODO(375937549): Convert to uint32_t.
        let length: i32 =
            Self::HashTableStartIndex().wrapping_add(num_buckets).wrapping_add(capacity.wrapping_mul(Self::kEntrySize));
        let backing_store = FactoryBase_Factory::NewFixedArrayWithMap(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            DirectHandle_Map::new_Map(OrderedHashSet::GetMap(Isolate::roots_table(isolate))),
            length as u32,
            allocation,
        );
        let table = Cast_OrderedHashSet_FixedArray_Handle(backing_store, SourceLocation::CurrentIfDebug());
        let raw_table: Tagged_OrderedHashSet = table.op_deref();
        for i in 0..num_buckets {
            TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                &raw mut (*raw_table.op_arrow()).base.base.base,
                Self::HashTableStartIndex().wrapping_add(i) as u32,
                Smi::FromInt(Self::kNotFound),
            );
        }
        Self::SetNumberOfBuckets(raw_table.op_arrow() as *mut Self, num_buckets);
        Self::SetNumberOfElements(raw_table.op_arrow() as *mut Self, 0);
        Self::SetNumberOfDeletedElements(raw_table.op_arrow() as *mut Self, 0);
        MaybeHandle_OrderedHashSet::new_OrderedHashSet(table)
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    pub unsafe fn Allocate(
        isolate: *mut Isolate,
        mut capacity: i32,
        allocation: AllocationType,
    ) -> MaybeHandle_OrderedNameDictionary {
        // Capacity must be a power of two, since we depend on being able
        // to divide and multiple by 2 (kLoadFactor) to derive capacity
        // from number of buckets. If we decide to change kLoadFactor
        // to something other than 2, capacity should be stored as another
        // field of this object.
        capacity = bit_ceil_u32(Self::kInitialCapacity.max(capacity) as u32) as i32;
        if capacity > Self::MaxCapacity() {
            let isolate__ = isolate;
            Isolate::Throw(
                isolate__,
                Tagged_Object::new_TaggedImpl_1_usize(
                    Factory::NewRangeError_Handle_InternalizedString(
                        Isolate::factory(isolate__),
                        message_template::kCollectionGrowFailed,
                        FactoryBase_Factory::empty_string(Isolate::factory(isolate) as *mut FactoryBase_Factory),
                    )
                    .op_deref()
                    .base
                    .base,
                ),
                std::ptr::null_mut::<MessageLocation>(),
                false,
            );
            return MaybeHandle_OrderedNameDictionary::new_NullMaybeType(kNullMaybe);
        }
        let num_buckets: i32 = capacity / Self::kLoadFactor;
        // TODO(375937549): Convert to uint32_t.
        let length: i32 =
            Self::HashTableStartIndex().wrapping_add(num_buckets).wrapping_add(capacity.wrapping_mul(Self::kEntrySize));
        let backing_store = FactoryBase_Factory::NewFixedArrayWithMap(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            DirectHandle_Map::new_Map(OrderedNameDictionary::GetMap(Isolate::roots_table(isolate))),
            length as u32,
            allocation,
        );
        let table = Cast_929b(backing_store, SourceLocation::CurrentIfDebug());
        let raw_table: Tagged_OrderedNameDictionary = table.op_deref();
        for i in 0..num_buckets {
            TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                &raw mut (*raw_table.op_arrow()).base.base.base,
                Self::HashTableStartIndex().wrapping_add(i) as u32,
                Smi::FromInt(Self::kNotFound),
            );
        }
        Self::SetNumberOfBuckets(raw_table.op_arrow() as *mut Self, num_buckets);
        Self::SetNumberOfElements(raw_table.op_arrow() as *mut Self, 0);
        Self::SetNumberOfDeletedElements(raw_table.op_arrow() as *mut Self, 0);
        MaybeHandle_OrderedNameDictionary::new_OrderedNameDictionary(table)
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    pub unsafe fn AllocateEmpty(
        isolate: *mut Isolate,
        allocation: AllocationType,
        root_index: RootIndex,
    ) -> MaybeHandle_OrderedHashMap {
        // TODO(375937549): Convert to uint32_t.
        let length = Self::HashTableStartIndex();
        let backing_store = FactoryBase_Factory::NewFixedArrayWithMap(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            DirectHandle_Map::new_Map(OrderedHashMap::GetMap(Isolate::roots_table(isolate))),
            length as u32,
            allocation,
        );
        let table = Cast_OrderedHashMap_FixedArray_Handle(backing_store, SourceLocation::CurrentIfDebug());
        let raw_table: Tagged_OrderedHashMap = table.op_deref();
        Self::SetNumberOfBuckets(raw_table.op_arrow() as *mut Self, 0);
        Self::SetNumberOfElements(raw_table.op_arrow() as *mut Self, 0);
        Self::SetNumberOfDeletedElements(raw_table.op_arrow() as *mut Self, 0);
        MaybeHandle_OrderedHashMap::new_OrderedHashMap(table)
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    pub unsafe fn AllocateEmpty(
        isolate: *mut Isolate,
        allocation: AllocationType,
        root_index: RootIndex,
    ) -> MaybeHandle_OrderedHashSet {
        // TODO(375937549): Convert to uint32_t.
        let length = Self::HashTableStartIndex();
        let backing_store = FactoryBase_Factory::NewFixedArrayWithMap(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            DirectHandle_Map::new_Map(OrderedHashSet::GetMap(Isolate::roots_table(isolate))),
            length as u32,
            allocation,
        );
        let table = Cast_OrderedHashSet_FixedArray_Handle(backing_store, SourceLocation::CurrentIfDebug());
        let raw_table: Tagged_OrderedHashSet = table.op_deref();
        Self::SetNumberOfBuckets(raw_table.op_arrow() as *mut Self, 0);
        Self::SetNumberOfElements(raw_table.op_arrow() as *mut Self, 0);
        Self::SetNumberOfDeletedElements(raw_table.op_arrow() as *mut Self, 0);
        MaybeHandle_OrderedHashSet::new_OrderedHashSet(table)
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    pub unsafe fn AllocateEmpty(
        isolate: *mut Isolate,
        allocation: AllocationType,
        root_index: RootIndex,
    ) -> MaybeHandle_OrderedNameDictionary {
        // TODO(375937549): Convert to uint32_t.
        let length = Self::HashTableStartIndex();
        let backing_store = FactoryBase_Factory::NewFixedArrayWithMap(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            DirectHandle_Map::new_Map(OrderedNameDictionary::GetMap(Isolate::roots_table(isolate))),
            length as u32,
            allocation,
        );
        let table = Cast_929b(backing_store, SourceLocation::CurrentIfDebug());
        let raw_table: Tagged_OrderedNameDictionary = table.op_deref();
        Self::SetNumberOfBuckets(raw_table.op_arrow() as *mut Self, 0);
        Self::SetNumberOfElements(raw_table.op_arrow() as *mut Self, 0);
        Self::SetNumberOfDeletedElements(raw_table.op_arrow() as *mut Self, 0);
        MaybeHandle_OrderedNameDictionary::new_OrderedNameDictionary(table)
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    pub unsafe fn EnsureCapacityForAdding_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle_OrderedHashMap,
    ) -> MaybeDirectHandle_OrderedHashMap {
        let nof = Self::NumberOfElements(table.op_arrow().op_arrow().op_arrow() as *const Self);
        let nod = Self::NumberOfDeletedElements(table.op_arrow().op_arrow().op_arrow() as *const Self);
        let capacity = Self::Capacity(table.op_arrow().op_arrow().op_arrow() as *mut Self);
        if nof.wrapping_add(nod) < capacity {
            return MaybeDirectHandle_OrderedHashMap::new_OrderedHashMap_DirectHandle_OrderedHashMap(table);
        }
        let new_capacity: i32 = if capacity == 0 {
            // step from empty to minimum proper size
            Self::kInitialCapacity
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
        table: Handle_OrderedHashMap,
    ) -> MaybeHandle_OrderedHashMap {
        let nof = Self::NumberOfElements(table.op_arrow().op_arrow() as *const Self);
        let nod = Self::NumberOfDeletedElements(table.op_arrow().op_arrow() as *const Self);
        let capacity = Self::Capacity(table.op_arrow().op_arrow() as *mut Self);
        if nof.wrapping_add(nod) < capacity {
            return MaybeHandle_OrderedHashMap::new_OrderedHashMap(table);
        }
        let new_capacity: i32 = if capacity == 0 {
            // step from empty to minimum proper size
            Self::kInitialCapacity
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
}

impl OrderedHashTable_OrderedHashSet_1 {
    pub unsafe fn EnsureCapacityForAdding_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle_OrderedHashSet,
    ) -> MaybeDirectHandle_OrderedHashSet {
        let nof = Self::NumberOfElements(table.op_arrow().op_arrow().op_arrow() as *const Self);
        let nod = Self::NumberOfDeletedElements(table.op_arrow().op_arrow().op_arrow() as *const Self);
        let capacity = Self::Capacity(table.op_arrow().op_arrow().op_arrow() as *mut Self);
        if nof.wrapping_add(nod) < capacity {
            return MaybeDirectHandle_OrderedHashSet::new_OrderedHashSet_DirectHandle_OrderedHashSet(table);
        }
        let new_capacity: i32 = if capacity == 0 {
            // step from empty to minimum proper size
            Self::kInitialCapacity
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

    pub unsafe fn EnsureCapacityForAdding_Handle(
        isolate: *mut Isolate,
        table: Handle_OrderedHashSet,
    ) -> MaybeHandle_OrderedHashSet {
        let nof = Self::NumberOfElements(table.op_arrow().op_arrow() as *const Self);
        let nod = Self::NumberOfDeletedElements(table.op_arrow().op_arrow() as *const Self);
        let capacity = Self::Capacity(table.op_arrow().op_arrow() as *mut Self);
        if nof.wrapping_add(nod) < capacity {
            return MaybeHandle_OrderedHashSet::new_OrderedHashSet(table);
        }
        let new_capacity: i32 = if capacity == 0 {
            // step from empty to minimum proper size
            Self::kInitialCapacity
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
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    pub unsafe fn EnsureCapacityForAdding_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle_OrderedNameDictionary,
    ) -> MaybeDirectHandle_OrderedNameDictionary {
        let nof = Self::NumberOfElements(table.op_arrow().op_arrow().op_arrow() as *const Self);
        let nod = Self::NumberOfDeletedElements(table.op_arrow().op_arrow().op_arrow() as *const Self);
        let capacity = Self::Capacity(table.op_arrow().op_arrow().op_arrow() as *mut Self);
        if nof.wrapping_add(nod) < capacity {
            return MaybeDirectHandle_OrderedNameDictionary::new_OrderedNameDictionary_DirectHandle_OrderedNameDictionary(table);
        }
        let new_capacity: i32 = if capacity == 0 {
            // step from empty to minimum proper size
            Self::kInitialCapacity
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

    pub unsafe fn EnsureCapacityForAdding_Handle(
        isolate: *mut Isolate,
        table: Handle_OrderedNameDictionary,
    ) -> MaybeHandle_OrderedNameDictionary {
        let nof = Self::NumberOfElements(table.op_arrow().op_arrow() as *const Self);
        let nod = Self::NumberOfDeletedElements(table.op_arrow().op_arrow() as *const Self);
        let capacity = Self::Capacity(table.op_arrow().op_arrow() as *mut Self);
        if nof.wrapping_add(nod) < capacity {
            return MaybeHandle_OrderedNameDictionary::new_OrderedNameDictionary(table);
        }
        let new_capacity: i32 = if capacity == 0 {
            // step from empty to minimum proper size
            Self::kInitialCapacity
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
}

impl OrderedHashTable_OrderedHashMap_2 {
    pub unsafe fn Shrink_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle_OrderedHashMap,
    ) -> DirectHandle_OrderedHashMap {
        let nof = Self::NumberOfElements(table.op_arrow().op_arrow().op_arrow() as *const Self);
        let capacity = Self::Capacity(table.op_arrow().op_arrow().op_arrow() as *mut Self);
        if nof >= capacity >> 2 {
            return table;
        }
        OrderedHashMap::Rehash_DirectHandle_i32(isolate, table, capacity / 2).ToHandleChecked()
    }

    pub unsafe fn Shrink_Handle(isolate: *mut Isolate, table: Handle_OrderedHashMap) -> Handle_OrderedHashMap {
        let nof = Self::NumberOfElements(table.op_arrow().op_arrow() as *const Self);
        let capacity = Self::Capacity(table.op_arrow().op_arrow() as *mut Self);
        if nof >= capacity >> 2 {
            return table;
        }
        OrderedHashMap::Rehash_Handle_i32(isolate, table, capacity / 2).ToHandleChecked()
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    pub unsafe fn Shrink_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle_OrderedHashSet,
    ) -> DirectHandle_OrderedHashSet {
        let nof = Self::NumberOfElements(table.op_arrow().op_arrow().op_arrow() as *const Self);
        let capacity = Self::Capacity(table.op_arrow().op_arrow().op_arrow() as *mut Self);
        if nof >= capacity >> 2 {
            return table;
        }
        OrderedHashSet::Rehash_DirectHandle_i32(isolate, table, capacity / 2).ToHandleChecked()
    }

    pub unsafe fn Shrink_Handle(isolate: *mut Isolate, table: Handle_OrderedHashSet) -> Handle_OrderedHashSet {
        let nof = Self::NumberOfElements(table.op_arrow().op_arrow() as *const Self);
        let capacity = Self::Capacity(table.op_arrow().op_arrow() as *mut Self);
        if nof >= capacity >> 2 {
            return table;
        }
        OrderedHashSet::Rehash_Handle_i32(isolate, table, capacity / 2).ToHandleChecked()
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    pub unsafe fn Shrink_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle_OrderedNameDictionary,
    ) -> DirectHandle_OrderedNameDictionary {
        let nof = Self::NumberOfElements(table.op_arrow().op_arrow().op_arrow() as *const Self);
        let capacity = Self::Capacity(table.op_arrow().op_arrow().op_arrow() as *mut Self);
        if nof >= capacity >> 2 {
            return table;
        }
        OrderedNameDictionary::Rehash_DirectHandle(isolate, table, capacity / 2).ToHandleChecked()
    }

    pub unsafe fn Shrink_Handle(
        isolate: *mut Isolate,
        table: Handle_OrderedNameDictionary,
    ) -> Handle_OrderedNameDictionary {
        let nof = Self::NumberOfElements(table.op_arrow().op_arrow() as *const Self);
        let capacity = Self::Capacity(table.op_arrow().op_arrow() as *mut Self);
        if nof >= capacity >> 2 {
            return table;
        }
        OrderedNameDictionary::Rehash_Handle(isolate, table, capacity / 2).ToHandleChecked()
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    pub unsafe fn Clear(isolate: *mut Isolate, table: Handle_OrderedHashMap) -> Handle_OrderedHashMap {
        let allocation_type: AllocationType = if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.op_deref().base)
        {
            allocation_type::kYoung
        } else {
            allocation_type::kOld
        };
        let new_table: Handle_OrderedHashMap =
            Self::Allocate(isolate, Self::kInitialCapacity, allocation_type).ToHandleChecked();
        if Self::NumberOfBuckets(table.op_arrow().op_arrow() as *const Self) > 0 {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::SetNextTable(table.op_arrow().op_arrow() as *mut Self, new_table.op_deref());
            Self::SetNumberOfDeletedElements(table.op_arrow().op_arrow() as *mut Self, Self::kClearedTableSentinel);
        }
        new_table
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    pub unsafe fn Clear(isolate: *mut Isolate, table: Handle_OrderedHashSet) -> Handle_OrderedHashSet {
        let allocation_type: AllocationType = if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.op_deref().base)
        {
            allocation_type::kYoung
        } else {
            allocation_type::kOld
        };
        let new_table: Handle_OrderedHashSet =
            Self::Allocate(isolate, Self::kInitialCapacity, allocation_type).ToHandleChecked();
        if Self::NumberOfBuckets(table.op_arrow().op_arrow() as *const Self) > 0 {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::SetNextTable(table.op_arrow().op_arrow() as *mut Self, new_table.op_deref());
            Self::SetNumberOfDeletedElements(table.op_arrow().op_arrow() as *mut Self, Self::kClearedTableSentinel);
        }
        new_table
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    pub unsafe fn Clear(isolate: *mut Isolate, table: Handle_OrderedNameDictionary) -> Handle_OrderedNameDictionary {
        let allocation_type: AllocationType = if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.op_deref().base)
        {
            allocation_type::kYoung
        } else {
            allocation_type::kOld
        };
        let new_table: Handle_OrderedNameDictionary =
            Self::Allocate(isolate, Self::kInitialCapacity, allocation_type).ToHandleChecked();
        if Self::NumberOfBuckets(table.op_arrow().op_arrow() as *const Self) > 0 {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::SetNextTable(table.op_arrow().op_arrow() as *mut Self, new_table.op_deref());
            Self::SetNumberOfDeletedElements(table.op_arrow().op_arrow() as *mut Self, Self::kClearedTableSentinel);
        }
        new_table
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    pub unsafe fn HasKey(isolate: *mut Isolate, table: Tagged_OrderedHashMap, key: Tagged_Object) -> bool {
        let entry = Self::FindEntry(table.op_arrow() as *mut Self, isolate, key);
        entry.is_found()
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    pub unsafe fn HasKey(isolate: *mut Isolate, table: Tagged_OrderedHashSet, key: Tagged_Object) -> bool {
        let entry = Self::FindEntry(table.op_arrow() as *mut Self, isolate, key);
        entry.is_found()
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    pub unsafe fn HasKey(isolate: *mut Isolate, table: Tagged_OrderedNameDictionary, key: Tagged_Object) -> bool {
        let entry = OrderedNameDictionary::FindEntry_Isolate(table.op_arrow(), isolate, key);
        entry.is_found()
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    pub unsafe fn FindEntry(this: *mut Self, isolate: *mut Isolate, key: Tagged_Object) -> InternalIndex {
        if Self::NumberOfElements(this) == 0 {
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
        let mut raw_entry = Self::HashToEntryRaw(this, Smi::ToInt(hash));
        while raw_entry != Self::kNotFound {
            let candidate_key = Self::KeyAt(this, InternalIndex::new(raw_entry as usize));
            if Object::SameValueZero(candidate_key, key) {
                return InternalIndex::new(raw_entry as usize);
            }
            raw_entry = Self::NextChainEntryRaw(this, raw_entry);
        }
        InternalIndex::NotFound()
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    pub unsafe fn FindEntry(this: *mut Self, isolate: *mut Isolate, key: Tagged_Object) -> InternalIndex {
        if Self::NumberOfElements(this) == 0 {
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
        let mut raw_entry = Self::HashToEntryRaw(this, Smi::ToInt(hash));
        while raw_entry != Self::kNotFound {
            let candidate_key = Self::KeyAt(this, InternalIndex::new(raw_entry as usize));
            if Object::SameValueZero(candidate_key, key) {
                return InternalIndex::new(raw_entry as usize);
            }
            raw_entry = Self::NextChainEntryRaw(this, raw_entry);
        }
        InternalIndex::NotFound()
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    pub unsafe fn FindEntry(this: *mut Self, isolate: *mut Isolate, key: Tagged_Object) -> InternalIndex {
        if Self::NumberOfElements(this) == 0 {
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
        let mut raw_entry = Self::HashToEntryRaw(this, Smi::ToInt(hash));
        while raw_entry != Self::kNotFound {
            let candidate_key = Self::KeyAt(this, InternalIndex::new(raw_entry as usize));
            if Object::SameValueZero(candidate_key, key) {
                return InternalIndex::new(raw_entry as usize);
            }
            raw_entry = Self::NextChainEntryRaw(this, raw_entry);
        }
        InternalIndex::NotFound()
    }
}

impl OrderedHashSet {
    pub unsafe fn Add_DirectHandle(
        isolate: *mut Isolate,
        mut table: DirectHandle_OrderedHashSet,
        key: DirectHandle_Object,
    ) -> MaybeDirectHandle_OrderedHashSet {
        let raw_key: Tagged_Object = key.op_deref();
        let raw_table: Tagged_OrderedHashSet = table.op_deref();
        let hash: i32 = Object::GetOrCreateHash(raw_key, isolate).value();
        if OrderedHashTable_OrderedHashSet_1::NumberOfElements(
            raw_table.op_arrow() as *const OrderedHashTable_OrderedHashSet_1
        ) > 0
        {
            // Walk the chain of the bucket and try finding the key.
            let mut raw_entry = OrderedHashTable_OrderedHashSet_1::HashToEntryRaw(
                raw_table.op_arrow() as *mut OrderedHashTable_OrderedHashSet_1,
                hash,
            );
            while raw_entry != OrderedHashTable_OrderedHashSet_1::kNotFound {
                let candidate_key = OrderedHashTable_OrderedHashSet_1::KeyAt(
                    raw_table.op_arrow() as *mut OrderedHashTable_OrderedHashSet_1,
                    InternalIndex::new(raw_entry as usize),
                );
                // Do not add if we have the key already
                if Object::SameValueZero(candidate_key, raw_key) {
                    return MaybeDirectHandle_OrderedHashSet::new_OrderedHashSet_DirectHandle_OrderedHashSet(table);
                }
                raw_entry = OrderedHashTable_OrderedHashSet_1::NextChainEntryRaw(
                    raw_table.op_arrow() as *mut OrderedHashTable_OrderedHashSet_1,
                    raw_entry,
                );
            }
        }
        let table_candidate = OrderedHashTable_OrderedHashSet_1::EnsureCapacityForAdding_DirectHandle(isolate, table);
        if !table_candidate.ToHandle_OrderedHashSet(&raw mut table) {
            rt::check!(Isolate::has_exception(isolate), V8_Fatal, c"isolate->has_exception()");
            return table_candidate;
        }
        let raw_table: Tagged_OrderedHashSet = table.op_deref();
        // Read the existing bucket values.
        let bucket = OrderedHashTable_OrderedHashSet_1::HashToBucket(
            raw_table.op_arrow() as *mut OrderedHashTable_OrderedHashSet_1,
            hash,
        );
        let previous_entry = OrderedHashTable_OrderedHashSet_1::HashToEntryRaw(
            raw_table.op_arrow() as *mut OrderedHashTable_OrderedHashSet_1,
            hash,
        );
        let nof = OrderedHashTable_OrderedHashSet_1::NumberOfElements(
            raw_table.op_arrow() as *const OrderedHashTable_OrderedHashSet_1
        );
        // Insert a new entry at the end,
        let new_entry: i32 = nof.wrapping_add(OrderedHashTable_OrderedHashSet_1::NumberOfDeletedElements(
            raw_table.op_arrow() as *const OrderedHashTable_OrderedHashSet_1,
        ));
        let new_index = OrderedHashTable_OrderedHashSet_1::EntryToIndexRaw(
            raw_table.op_arrow() as *mut OrderedHashTable_OrderedHashSet_1,
            new_entry,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*raw_table.op_arrow()).base.base.base,
            new_index as u32,
            key.op_deref(),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*raw_table.op_arrow()).base.base.base,
            new_index.wrapping_add(OrderedHashTable_OrderedHashSet_1::kChainOffset) as u32,
            Smi::FromInt(previous_entry),
        );
        // and point the bucket to the new entry.
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*raw_table.op_arrow()).base.base.base,
            OrderedHashTable_OrderedHashSet_1::HashTableStartIndex().wrapping_add(bucket) as u32,
            Smi::FromInt(new_entry),
        );
        OrderedHashTable_OrderedHashSet_1::SetNumberOfElements(
            raw_table.op_arrow() as *mut OrderedHashTable_OrderedHashSet_1,
            nof.wrapping_add(1),
        );
        MaybeDirectHandle_OrderedHashSet::new_OrderedHashSet_DirectHandle_OrderedHashSet(table)
    }

    pub unsafe fn Add_Handle(
        isolate: *mut Isolate,
        mut table: Handle_OrderedHashSet,
        key: DirectHandle_Object,
    ) -> MaybeHandle_OrderedHashSet {
        let raw_key: Tagged_Object = key.op_deref();
        let raw_table: Tagged_OrderedHashSet = table.op_deref();
        let hash: i32 = Object::GetOrCreateHash(raw_key, isolate).value();
        if OrderedHashTable_OrderedHashSet_1::NumberOfElements(
            raw_table.op_arrow() as *const OrderedHashTable_OrderedHashSet_1
        ) > 0
        {
            // Walk the chain of the bucket and try finding the key.
            let mut raw_entry = OrderedHashTable_OrderedHashSet_1::HashToEntryRaw(
                raw_table.op_arrow() as *mut OrderedHashTable_OrderedHashSet_1,
                hash,
            );
            while raw_entry != OrderedHashTable_OrderedHashSet_1::kNotFound {
                let candidate_key = OrderedHashTable_OrderedHashSet_1::KeyAt(
                    raw_table.op_arrow() as *mut OrderedHashTable_OrderedHashSet_1,
                    InternalIndex::new(raw_entry as usize),
                );
                // Do not add if we have the key already
                if Object::SameValueZero(candidate_key, raw_key) {
                    return MaybeHandle_OrderedHashSet::new_OrderedHashSet(table);
                }
                raw_entry = OrderedHashTable_OrderedHashSet_1::NextChainEntryRaw(
                    raw_table.op_arrow() as *mut OrderedHashTable_OrderedHashSet_1,
                    raw_entry,
                );
            }
        }
        let table_candidate = OrderedHashTable_OrderedHashSet_1::EnsureCapacityForAdding_Handle(isolate, table);
        if !table_candidate.ToHandle_OrderedHashSet(&raw mut table) {
            rt::check!(Isolate::has_exception(isolate), V8_Fatal, c"isolate->has_exception()");
            return table_candidate;
        }
        let raw_table: Tagged_OrderedHashSet = table.op_deref();
        // Read the existing bucket values.
        let bucket = OrderedHashTable_OrderedHashSet_1::HashToBucket(
            raw_table.op_arrow() as *mut OrderedHashTable_OrderedHashSet_1,
            hash,
        );
        let previous_entry = OrderedHashTable_OrderedHashSet_1::HashToEntryRaw(
            raw_table.op_arrow() as *mut OrderedHashTable_OrderedHashSet_1,
            hash,
        );
        let nof = OrderedHashTable_OrderedHashSet_1::NumberOfElements(
            raw_table.op_arrow() as *const OrderedHashTable_OrderedHashSet_1
        );
        // Insert a new entry at the end,
        let new_entry: i32 = nof.wrapping_add(OrderedHashTable_OrderedHashSet_1::NumberOfDeletedElements(
            raw_table.op_arrow() as *const OrderedHashTable_OrderedHashSet_1,
        ));
        let new_index = OrderedHashTable_OrderedHashSet_1::EntryToIndexRaw(
            raw_table.op_arrow() as *mut OrderedHashTable_OrderedHashSet_1,
            new_entry,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*raw_table.op_arrow()).base.base.base,
            new_index as u32,
            key.op_deref(),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*raw_table.op_arrow()).base.base.base,
            new_index.wrapping_add(OrderedHashTable_OrderedHashSet_1::kChainOffset) as u32,
            Smi::FromInt(previous_entry),
        );
        // and point the bucket to the new entry.
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*raw_table.op_arrow()).base.base.base,
            OrderedHashTable_OrderedHashSet_1::HashTableStartIndex().wrapping_add(bucket) as u32,
            Smi::FromInt(new_entry),
        );
        OrderedHashTable_OrderedHashSet_1::SetNumberOfElements(
            raw_table.op_arrow() as *mut OrderedHashTable_OrderedHashSet_1,
            nof.wrapping_add(1),
        );
        MaybeHandle_OrderedHashSet::new_OrderedHashSet(table)
    }

    pub unsafe fn ConvertToKeysArray(
        isolate: *mut Isolate,
        table: Handle_OrderedHashSet,
        convert: GetKeysConversion,
    ) -> Handle_FixedArray {
        let length = OrderedHashTable_OrderedHashSet_1::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
        ) as u32;
        let nof_buckets = OrderedHashTable_OrderedHashSet_1::NumberOfBuckets(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashSet_1
        );
        // Convert the dictionary to a linear list.
        let result = Cast_FixedArray_OrderedHashSet_Handle(table, SourceLocation::CurrentIfDebug());
        // From this point on table is no longer a valid OrderedHashSet.
        HeapObject::set_map(
            &raw mut (*result.op_arrow().op_arrow()).base.base.base,
            isolate,
            Tagged_Map::new_ReadOnly_Map(ReadOnlyRoots::new_Isolate_ptr(isolate).fixed_array_map()),
        );
        for i in 0..length {
            let index = (OrderedHashTable_OrderedHashSet_1::HashTableStartIndex().wrapping_add(nof_buckets) as u32)
                .wrapping_add(i.wrapping_mul(OrderedHashTable_OrderedHashSet_1::kEntrySize as u32))
                as i32;
            let mut key = TaggedArrayBase_FixedArray_Object::get(
                &raw const (*table.op_arrow().op_arrow()).base.base.base,
                index as u32,
            );
            let mut index_value: u32 = 0;
            if convert == get_keys_conversion::kConvertToString {
                if Object::ToArrayIndex(key, &raw mut index_value) {
                    // Avoid trashing the number to string cache with numbers that
                    // are not likely to be needed.
                    let use_cache: bool = i < SmiStringCache::kMaxCapacity;
                    Tagged_Object::op_assign(
                        &raw mut key,
                        Factory::Uint32ToString(Isolate::factory(isolate), index_value, use_cache).op_deref().base.base,
                    );
                } else {
                    rt::check!(IsName(key), V8_Fatal, c"IsName(key)");
                }
            }
            TaggedArrayBase_FixedArray_Object::set(
                result.op_arrow().op_arrow() as *mut TaggedArrayBase_FixedArray_Object,
                i,
                key,
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        FixedArray::RightTrimOrEmpty_Handle(isolate, result, length)
    }

    pub unsafe fn GetEmpty(ro_roots: ReadOnlyRoots) -> Tagged_HeapObject { ro_roots.empty_ordered_hash_set().base.base }
}

impl OrderedHashMap {
    pub unsafe fn GetEmpty(ro_roots: ReadOnlyRoots) -> Tagged_HeapObject { ro_roots.empty_ordered_hash_map().base.base }
}

impl OrderedHashTable_OrderedHashMap_2 {
    pub unsafe fn Rehash_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle_OrderedHashMap,
    ) -> MaybeDirectHandle_OrderedHashMap {
        Self::Rehash_DirectHandle_i32(
            isolate,
            table,
            Self::Capacity(table.op_arrow().op_arrow().op_arrow() as *mut Self),
        )
    }

    pub unsafe fn Rehash_Handle(isolate: *mut Isolate, table: Handle_OrderedHashMap) -> MaybeHandle_OrderedHashMap {
        Self::Rehash_Handle_i32(isolate, table, Self::Capacity(table.op_arrow().op_arrow() as *mut Self))
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    pub unsafe fn Rehash_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle_OrderedHashSet,
    ) -> MaybeDirectHandle_OrderedHashSet {
        Self::Rehash_DirectHandle_i32(
            isolate,
            table,
            Self::Capacity(table.op_arrow().op_arrow().op_arrow() as *mut Self),
        )
    }

    pub unsafe fn Rehash_Handle(isolate: *mut Isolate, table: Handle_OrderedHashSet) -> MaybeHandle_OrderedHashSet {
        Self::Rehash_Handle_i32(isolate, table, Self::Capacity(table.op_arrow().op_arrow() as *mut Self))
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    pub unsafe fn Rehash_DirectHandle_i32(
        isolate: *mut Isolate,
        table: DirectHandle_OrderedHashMap,
        new_capacity: i32,
    ) -> MaybeDirectHandle_OrderedHashMap {
        let new_table_candidate =
            MaybeDirectHandle_OrderedHashMap::new_OrderedHashMap(OrderedHashMap::Allocate_Isolate(
                isolate,
                new_capacity,
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.op_deref().base) {
                    allocation_type::kYoung
                } else {
                    allocation_type::kOld
                },
            ));
        let mut new_table = DirectHandle_OrderedHashMap::new();
        if !new_table_candidate.ToHandle_OrderedHashMap(&raw mut new_table) {
            return new_table_candidate;
        }
        let mut new_entry: i32 = 0;
        let mut removed_holes_index: i32 = 0;
        let mut range_1 = Self::IterateEntries(table.op_arrow().op_arrow().op_arrow() as *mut Self);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let old_entry = InternalIndex::op_deref(&raw mut begin_1);
                let old_entry_raw: i32 = old_entry.as_int();
                let key = Self::KeyAt(table.op_arrow().op_arrow().op_arrow() as *mut Self, old_entry);
                if IsHashTableHole(key) {
                    Self::SetRemovedIndexAt(
                        table.op_arrow().op_arrow().op_arrow() as *mut Self,
                        removed_holes_index,
                        old_entry_raw,
                    );
                    removed_holes_index = removed_holes_index.wrapping_add(1);
                    break 'next;
                }
                let bucket = Self::HashToBucket(
                    new_table.op_arrow().op_arrow().op_arrow() as *mut Self,
                    Smi::ToInt(Object::GetHash(key)),
                );
                let chain_entry = TaggedArrayBase_FixedArray_Object::get(
                    &raw const (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                    Self::HashTableStartIndex().wrapping_add(bucket) as u32,
                );
                TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                    &raw mut (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                    Self::HashTableStartIndex().wrapping_add(bucket) as u32,
                    Smi::FromInt(new_entry),
                );
                let new_index =
                    Self::EntryToIndexRaw(new_table.op_arrow().op_arrow().op_arrow() as *mut Self, new_entry);
                let old_index =
                    Self::EntryToIndexRaw(table.op_arrow().op_arrow().op_arrow() as *mut Self, old_entry_raw);
                for i in 0..2i32 {
                    let value = TaggedArrayBase_FixedArray_Object::get(
                        &raw const (*table.op_arrow().op_arrow().op_arrow()).base.base.base,
                        old_index.wrapping_add(i) as u32,
                    );
                    TaggedArrayBase_FixedArray_Object::set(
                        &raw mut (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                        new_index.wrapping_add(i) as u32,
                        value,
                        TaggedArrayBase_FixedArray_Object::kDefaultMode,
                    );
                }
                TaggedArrayBase_FixedArray_Object::set(
                    &raw mut (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                    new_index.wrapping_add(Self::kChainOffset) as u32,
                    chain_entry,
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::SetNumberOfElements(
            new_table.op_arrow().op_arrow().op_arrow() as *mut Self,
            Self::NumberOfElements(table.op_arrow().op_arrow().op_arrow() as *const Self),
        );
        if Self::NumberOfBuckets(table.op_arrow().op_arrow().op_arrow() as *const Self) > 0 {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::SetNextTable(table.op_arrow().op_arrow().op_arrow() as *mut Self, new_table.op_deref());
        }
        new_table_candidate
    }

    pub unsafe fn Rehash_Handle_i32(
        isolate: *mut Isolate,
        table: Handle_OrderedHashMap,
        new_capacity: i32,
    ) -> MaybeHandle_OrderedHashMap {
        let new_table_candidate = OrderedHashMap::Allocate_Isolate(
            isolate,
            new_capacity,
            if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.op_deref().base) {
                allocation_type::kYoung
            } else {
                allocation_type::kOld
            },
        );
        let mut new_table = DirectHandle_OrderedHashMap::new();
        if !new_table_candidate.ToHandle_OrderedHashMap_DirectHandle_OrderedHashMap_ptr(&raw mut new_table) {
            return new_table_candidate;
        }
        let mut new_entry: i32 = 0;
        let mut removed_holes_index: i32 = 0;
        let mut range_1 = Self::IterateEntries(table.op_arrow().op_arrow() as *mut Self);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let old_entry = InternalIndex::op_deref(&raw mut begin_1);
                let old_entry_raw: i32 = old_entry.as_int();
                let key = Self::KeyAt(table.op_arrow().op_arrow() as *mut Self, old_entry);
                if IsHashTableHole(key) {
                    Self::SetRemovedIndexAt(
                        table.op_arrow().op_arrow() as *mut Self,
                        removed_holes_index,
                        old_entry_raw,
                    );
                    removed_holes_index = removed_holes_index.wrapping_add(1);
                    break 'next;
                }
                let bucket = Self::HashToBucket(
                    new_table.op_arrow().op_arrow().op_arrow() as *mut Self,
                    Smi::ToInt(Object::GetHash(key)),
                );
                let chain_entry = TaggedArrayBase_FixedArray_Object::get(
                    &raw const (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                    Self::HashTableStartIndex().wrapping_add(bucket) as u32,
                );
                TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                    &raw mut (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                    Self::HashTableStartIndex().wrapping_add(bucket) as u32,
                    Smi::FromInt(new_entry),
                );
                let new_index =
                    Self::EntryToIndexRaw(new_table.op_arrow().op_arrow().op_arrow() as *mut Self, new_entry);
                let old_index = Self::EntryToIndexRaw(table.op_arrow().op_arrow() as *mut Self, old_entry_raw);
                for i in 0..2i32 {
                    let value = TaggedArrayBase_FixedArray_Object::get(
                        &raw const (*table.op_arrow().op_arrow()).base.base.base,
                        old_index.wrapping_add(i) as u32,
                    );
                    TaggedArrayBase_FixedArray_Object::set(
                        &raw mut (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                        new_index.wrapping_add(i) as u32,
                        value,
                        TaggedArrayBase_FixedArray_Object::kDefaultMode,
                    );
                }
                TaggedArrayBase_FixedArray_Object::set(
                    &raw mut (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                    new_index.wrapping_add(Self::kChainOffset) as u32,
                    chain_entry,
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::SetNumberOfElements(
            new_table.op_arrow().op_arrow().op_arrow() as *mut Self,
            Self::NumberOfElements(table.op_arrow().op_arrow() as *const Self),
        );
        if Self::NumberOfBuckets(table.op_arrow().op_arrow() as *const Self) > 0 {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::SetNextTable(table.op_arrow().op_arrow() as *mut Self, new_table.op_deref());
        }
        new_table_candidate
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    pub unsafe fn Rehash_DirectHandle_i32(
        isolate: *mut Isolate,
        table: DirectHandle_OrderedHashSet,
        new_capacity: i32,
    ) -> MaybeDirectHandle_OrderedHashSet {
        let new_table_candidate =
            MaybeDirectHandle_OrderedHashSet::new_OrderedHashSet(OrderedHashSet::Allocate_Isolate(
                isolate,
                new_capacity,
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.op_deref().base) {
                    allocation_type::kYoung
                } else {
                    allocation_type::kOld
                },
            ));
        let mut new_table = DirectHandle_OrderedHashSet::new();
        if !new_table_candidate.ToHandle_OrderedHashSet(&raw mut new_table) {
            return new_table_candidate;
        }
        let mut new_entry: i32 = 0;
        let mut removed_holes_index: i32 = 0;
        let mut range_1 = Self::IterateEntries(table.op_arrow().op_arrow().op_arrow() as *mut Self);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let old_entry = InternalIndex::op_deref(&raw mut begin_1);
                let old_entry_raw: i32 = old_entry.as_int();
                let key = Self::KeyAt(table.op_arrow().op_arrow().op_arrow() as *mut Self, old_entry);
                if IsHashTableHole(key) {
                    Self::SetRemovedIndexAt(
                        table.op_arrow().op_arrow().op_arrow() as *mut Self,
                        removed_holes_index,
                        old_entry_raw,
                    );
                    removed_holes_index = removed_holes_index.wrapping_add(1);
                    break 'next;
                }
                let bucket = Self::HashToBucket(
                    new_table.op_arrow().op_arrow().op_arrow() as *mut Self,
                    Smi::ToInt(Object::GetHash(key)),
                );
                let chain_entry = TaggedArrayBase_FixedArray_Object::get(
                    &raw const (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                    Self::HashTableStartIndex().wrapping_add(bucket) as u32,
                );
                TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                    &raw mut (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                    Self::HashTableStartIndex().wrapping_add(bucket) as u32,
                    Smi::FromInt(new_entry),
                );
                let new_index =
                    Self::EntryToIndexRaw(new_table.op_arrow().op_arrow().op_arrow() as *mut Self, new_entry);
                let old_index =
                    Self::EntryToIndexRaw(table.op_arrow().op_arrow().op_arrow() as *mut Self, old_entry_raw);
                for i in 0..1i32 {
                    let value = TaggedArrayBase_FixedArray_Object::get(
                        &raw const (*table.op_arrow().op_arrow().op_arrow()).base.base.base,
                        old_index.wrapping_add(i) as u32,
                    );
                    TaggedArrayBase_FixedArray_Object::set(
                        &raw mut (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                        new_index.wrapping_add(i) as u32,
                        value,
                        TaggedArrayBase_FixedArray_Object::kDefaultMode,
                    );
                }
                TaggedArrayBase_FixedArray_Object::set(
                    &raw mut (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                    new_index.wrapping_add(Self::kChainOffset) as u32,
                    chain_entry,
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::SetNumberOfElements(
            new_table.op_arrow().op_arrow().op_arrow() as *mut Self,
            Self::NumberOfElements(table.op_arrow().op_arrow().op_arrow() as *const Self),
        );
        if Self::NumberOfBuckets(table.op_arrow().op_arrow().op_arrow() as *const Self) > 0 {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::SetNextTable(table.op_arrow().op_arrow().op_arrow() as *mut Self, new_table.op_deref());
        }
        new_table_candidate
    }

    pub unsafe fn Rehash_Handle_i32(
        isolate: *mut Isolate,
        table: Handle_OrderedHashSet,
        new_capacity: i32,
    ) -> MaybeHandle_OrderedHashSet {
        let new_table_candidate = OrderedHashSet::Allocate_Isolate(
            isolate,
            new_capacity,
            if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.op_deref().base) {
                allocation_type::kYoung
            } else {
                allocation_type::kOld
            },
        );
        let mut new_table = DirectHandle_OrderedHashSet::new();
        if !new_table_candidate.ToHandle_OrderedHashSet_DirectHandle_OrderedHashSet_ptr(&raw mut new_table) {
            return new_table_candidate;
        }
        let mut new_entry: i32 = 0;
        let mut removed_holes_index: i32 = 0;
        let mut range_1 = Self::IterateEntries(table.op_arrow().op_arrow() as *mut Self);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let old_entry = InternalIndex::op_deref(&raw mut begin_1);
                let old_entry_raw: i32 = old_entry.as_int();
                let key = Self::KeyAt(table.op_arrow().op_arrow() as *mut Self, old_entry);
                if IsHashTableHole(key) {
                    Self::SetRemovedIndexAt(
                        table.op_arrow().op_arrow() as *mut Self,
                        removed_holes_index,
                        old_entry_raw,
                    );
                    removed_holes_index = removed_holes_index.wrapping_add(1);
                    break 'next;
                }
                let bucket = Self::HashToBucket(
                    new_table.op_arrow().op_arrow().op_arrow() as *mut Self,
                    Smi::ToInt(Object::GetHash(key)),
                );
                let chain_entry = TaggedArrayBase_FixedArray_Object::get(
                    &raw const (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                    Self::HashTableStartIndex().wrapping_add(bucket) as u32,
                );
                TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                    &raw mut (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                    Self::HashTableStartIndex().wrapping_add(bucket) as u32,
                    Smi::FromInt(new_entry),
                );
                let new_index =
                    Self::EntryToIndexRaw(new_table.op_arrow().op_arrow().op_arrow() as *mut Self, new_entry);
                let old_index = Self::EntryToIndexRaw(table.op_arrow().op_arrow() as *mut Self, old_entry_raw);
                for i in 0..1i32 {
                    let value = TaggedArrayBase_FixedArray_Object::get(
                        &raw const (*table.op_arrow().op_arrow()).base.base.base,
                        old_index.wrapping_add(i) as u32,
                    );
                    TaggedArrayBase_FixedArray_Object::set(
                        &raw mut (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                        new_index.wrapping_add(i) as u32,
                        value,
                        TaggedArrayBase_FixedArray_Object::kDefaultMode,
                    );
                }
                TaggedArrayBase_FixedArray_Object::set(
                    &raw mut (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                    new_index.wrapping_add(Self::kChainOffset) as u32,
                    chain_entry,
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::SetNumberOfElements(
            new_table.op_arrow().op_arrow().op_arrow() as *mut Self,
            Self::NumberOfElements(table.op_arrow().op_arrow() as *const Self),
        );
        if Self::NumberOfBuckets(table.op_arrow().op_arrow() as *const Self) > 0 {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::SetNextTable(table.op_arrow().op_arrow() as *mut Self, new_table.op_deref());
        }
        new_table_candidate
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    pub unsafe fn Rehash_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle_OrderedNameDictionary,
        new_capacity: i32,
    ) -> MaybeDirectHandle_OrderedNameDictionary {
        let new_table_candidate =
            MaybeDirectHandle_OrderedNameDictionary::new_OrderedNameDictionary(OrderedNameDictionary::Allocate(
                isolate,
                new_capacity,
                if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.op_deref().base) {
                    allocation_type::kYoung
                } else {
                    allocation_type::kOld
                },
            ));
        let mut new_table = DirectHandle_OrderedNameDictionary::new();
        if !new_table_candidate.ToHandle_OrderedNameDictionary(&raw mut new_table) {
            return new_table_candidate;
        }
        let mut new_entry: i32 = 0;
        let mut removed_holes_index: i32 = 0;
        let mut range_1 = Self::IterateEntries(table.op_arrow().op_arrow().op_arrow() as *mut Self);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let old_entry = InternalIndex::op_deref(&raw mut begin_1);
                let old_entry_raw: i32 = old_entry.as_int();
                let key = Self::KeyAt(table.op_arrow().op_arrow().op_arrow() as *mut Self, old_entry);
                if IsHashTableHole(key) {
                    Self::SetRemovedIndexAt(
                        table.op_arrow().op_arrow().op_arrow() as *mut Self,
                        removed_holes_index,
                        old_entry_raw,
                    );
                    removed_holes_index = removed_holes_index.wrapping_add(1);
                    break 'next;
                }
                let bucket = Self::HashToBucket(
                    new_table.op_arrow().op_arrow().op_arrow() as *mut Self,
                    Smi::ToInt(Object::GetHash(key)),
                );
                let chain_entry = TaggedArrayBase_FixedArray_Object::get(
                    &raw const (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                    Self::HashTableStartIndex().wrapping_add(bucket) as u32,
                );
                TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                    &raw mut (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                    Self::HashTableStartIndex().wrapping_add(bucket) as u32,
                    Smi::FromInt(new_entry),
                );
                let new_index =
                    Self::EntryToIndexRaw(new_table.op_arrow().op_arrow().op_arrow() as *mut Self, new_entry);
                let old_index =
                    Self::EntryToIndexRaw(table.op_arrow().op_arrow().op_arrow() as *mut Self, old_entry_raw);
                for i in 0..3i32 {
                    let value = TaggedArrayBase_FixedArray_Object::get(
                        &raw const (*table.op_arrow().op_arrow().op_arrow()).base.base.base,
                        old_index.wrapping_add(i) as u32,
                    );
                    TaggedArrayBase_FixedArray_Object::set(
                        &raw mut (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                        new_index.wrapping_add(i) as u32,
                        value,
                        TaggedArrayBase_FixedArray_Object::kDefaultMode,
                    );
                }
                TaggedArrayBase_FixedArray_Object::set(
                    &raw mut (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                    new_index.wrapping_add(Self::kChainOffset) as u32,
                    chain_entry,
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::SetNumberOfElements(
            new_table.op_arrow().op_arrow().op_arrow() as *mut Self,
            Self::NumberOfElements(table.op_arrow().op_arrow().op_arrow() as *const Self),
        );
        if Self::NumberOfBuckets(table.op_arrow().op_arrow().op_arrow() as *const Self) > 0 {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::SetNextTable(table.op_arrow().op_arrow().op_arrow() as *mut Self, new_table.op_deref());
        }
        new_table_candidate
    }

    pub unsafe fn Rehash_Handle(
        isolate: *mut Isolate,
        table: Handle_OrderedNameDictionary,
        new_capacity: i32,
    ) -> MaybeHandle_OrderedNameDictionary {
        let new_table_candidate = OrderedNameDictionary::Allocate(
            isolate,
            new_capacity,
            if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.op_deref().base) {
                allocation_type::kYoung
            } else {
                allocation_type::kOld
            },
        );
        let mut new_table = DirectHandle_OrderedNameDictionary::new();
        if !new_table_candidate
            .ToHandle_OrderedNameDictionary_DirectHandle_OrderedNameDictionary_ptr(&raw mut new_table)
        {
            return new_table_candidate;
        }
        let mut new_entry: i32 = 0;
        let mut removed_holes_index: i32 = 0;
        let mut range_1 = Self::IterateEntries(table.op_arrow().op_arrow() as *mut Self);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let old_entry = InternalIndex::op_deref(&raw mut begin_1);
                let old_entry_raw: i32 = old_entry.as_int();
                let key = Self::KeyAt(table.op_arrow().op_arrow() as *mut Self, old_entry);
                if IsHashTableHole(key) {
                    Self::SetRemovedIndexAt(
                        table.op_arrow().op_arrow() as *mut Self,
                        removed_holes_index,
                        old_entry_raw,
                    );
                    removed_holes_index = removed_holes_index.wrapping_add(1);
                    break 'next;
                }
                let bucket = Self::HashToBucket(
                    new_table.op_arrow().op_arrow().op_arrow() as *mut Self,
                    Smi::ToInt(Object::GetHash(key)),
                );
                let chain_entry = TaggedArrayBase_FixedArray_Object::get(
                    &raw const (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                    Self::HashTableStartIndex().wrapping_add(bucket) as u32,
                );
                TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
                    &raw mut (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                    Self::HashTableStartIndex().wrapping_add(bucket) as u32,
                    Smi::FromInt(new_entry),
                );
                let new_index =
                    Self::EntryToIndexRaw(new_table.op_arrow().op_arrow().op_arrow() as *mut Self, new_entry);
                let old_index = Self::EntryToIndexRaw(table.op_arrow().op_arrow() as *mut Self, old_entry_raw);
                for i in 0..3i32 {
                    let value = TaggedArrayBase_FixedArray_Object::get(
                        &raw const (*table.op_arrow().op_arrow()).base.base.base,
                        old_index.wrapping_add(i) as u32,
                    );
                    TaggedArrayBase_FixedArray_Object::set(
                        &raw mut (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                        new_index.wrapping_add(i) as u32,
                        value,
                        TaggedArrayBase_FixedArray_Object::kDefaultMode,
                    );
                }
                TaggedArrayBase_FixedArray_Object::set(
                    &raw mut (*new_table.op_arrow().op_arrow().op_arrow()).base.base.base,
                    new_index.wrapping_add(Self::kChainOffset) as u32,
                    chain_entry,
                    TaggedArrayBase_FixedArray_Object::kDefaultMode,
                );
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::SetNumberOfElements(
            new_table.op_arrow().op_arrow().op_arrow() as *mut Self,
            Self::NumberOfElements(table.op_arrow().op_arrow() as *const Self),
        );
        if Self::NumberOfBuckets(table.op_arrow().op_arrow() as *const Self) > 0 {
            // Don't try to modify the empty canonical table which lives in RO space.
            Self::SetNextTable(table.op_arrow().op_arrow() as *mut Self, new_table.op_deref());
        }
        new_table_candidate
    }
}

impl OrderedHashSet {
    pub unsafe fn Rehash_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle_OrderedHashSet,
    ) -> MaybeDirectHandle_OrderedHashSet {
        OrderedHashTable_OrderedHashSet_1::Rehash_DirectHandle(isolate, table)
    }

    pub unsafe fn Rehash_Handle(isolate: *mut Isolate, table: Handle_OrderedHashSet) -> MaybeHandle_OrderedHashSet {
        OrderedHashTable_OrderedHashSet_1::Rehash_Handle(isolate, table)
    }

    pub unsafe fn Rehash_DirectHandle_i32(
        isolate: *mut Isolate,
        table: DirectHandle_OrderedHashSet,
        new_capacity: i32,
    ) -> MaybeDirectHandle_OrderedHashSet {
        OrderedHashTable_OrderedHashSet_1::Rehash_DirectHandle_i32(isolate, table, new_capacity)
    }

    pub unsafe fn Rehash_Handle_i32(
        isolate: *mut Isolate,
        table: Handle_OrderedHashSet,
        new_capacity: i32,
    ) -> MaybeHandle_OrderedHashSet {
        OrderedHashTable_OrderedHashSet_1::Rehash_Handle_i32(isolate, table, new_capacity)
    }
}

impl OrderedHashMap {
    pub unsafe fn Rehash_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle_OrderedHashMap,
    ) -> MaybeDirectHandle_OrderedHashMap {
        OrderedHashTable_OrderedHashMap_2::Rehash_DirectHandle(isolate, table)
    }

    pub unsafe fn Rehash_Handle(isolate: *mut Isolate, table: Handle_OrderedHashMap) -> MaybeHandle_OrderedHashMap {
        OrderedHashTable_OrderedHashMap_2::Rehash_Handle(isolate, table)
    }

    pub unsafe fn Rehash_DirectHandle_i32(
        isolate: *mut Isolate,
        table: DirectHandle_OrderedHashMap,
        new_capacity: i32,
    ) -> MaybeDirectHandle_OrderedHashMap {
        OrderedHashTable_OrderedHashMap_2::Rehash_DirectHandle_i32(isolate, table, new_capacity)
    }

    pub unsafe fn Rehash_Handle_i32(
        isolate: *mut Isolate,
        table: Handle_OrderedHashMap,
        new_capacity: i32,
    ) -> MaybeHandle_OrderedHashMap {
        OrderedHashTable_OrderedHashMap_2::Rehash_Handle_i32(isolate, table, new_capacity)
    }
}

impl OrderedNameDictionary {
    pub unsafe fn Rehash_DirectHandle(
        isolate: *mut Isolate,
        table: DirectHandle_OrderedNameDictionary,
        new_capacity: i32,
    ) -> MaybeDirectHandle_OrderedNameDictionary {
        let new_table_candidate =
            OrderedHashTable_OrderedNameDictionary_3::Rehash_DirectHandle(isolate, table, new_capacity);
        let mut new_table = DirectHandle_OrderedNameDictionary::new();
        if new_table_candidate.ToHandle_OrderedNameDictionary(&raw mut new_table) {
            Self::SetHash(
                new_table.op_arrow().op_arrow().op_arrow(),
                Self::Hash(table.op_arrow().op_arrow().op_arrow()),
            );
        }
        new_table_candidate
    }

    pub unsafe fn Rehash_Handle(
        isolate: *mut Isolate,
        table: Handle_OrderedNameDictionary,
        new_capacity: i32,
    ) -> MaybeHandle_OrderedNameDictionary {
        let new_table_candidate = OrderedHashTable_OrderedNameDictionary_3::Rehash_Handle(isolate, table, new_capacity);
        let mut new_table = DirectHandle_OrderedNameDictionary::new();
        if new_table_candidate.ToHandle_OrderedNameDictionary_DirectHandle_OrderedNameDictionary_ptr(&raw mut new_table)
        {
            Self::SetHash(new_table.op_arrow().op_arrow().op_arrow(), Self::Hash(table.op_arrow().op_arrow()));
        }
        new_table_candidate
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    pub unsafe fn Delete(isolate: *mut Isolate, table: Tagged_OrderedHashMap, key: Tagged_Object) -> bool {
        let entry = Self::FindEntry(table.op_arrow() as *mut Self, isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let nof = Self::NumberOfElements(table.op_arrow() as *const Self);
        let nod = Self::NumberOfDeletedElements(table.op_arrow() as *const Self);
        let index = Self::EntryToIndex(table.op_arrow() as *mut Self, entry);
        let hash_table_hole = Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).hash_table_hole_value().base.base.base,
        );
        for i in 0..2i32 {
            TaggedArrayBase_FixedArray_Object::set(
                &raw mut (*table.op_arrow()).base.base.base,
                index.wrapping_add(i) as u32,
                hash_table_hole,
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        Self::SetNumberOfElements(table.op_arrow() as *mut Self, nof.wrapping_sub(1));
        Self::SetNumberOfDeletedElements(table.op_arrow() as *mut Self, nod.wrapping_add(1));
        true
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    pub unsafe fn Delete(isolate: *mut Isolate, table: Tagged_OrderedHashSet, key: Tagged_Object) -> bool {
        let entry = Self::FindEntry(table.op_arrow() as *mut Self, isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let nof = Self::NumberOfElements(table.op_arrow() as *const Self);
        let nod = Self::NumberOfDeletedElements(table.op_arrow() as *const Self);
        let index = Self::EntryToIndex(table.op_arrow() as *mut Self, entry);
        let hash_table_hole = Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).hash_table_hole_value().base.base.base,
        );
        for i in 0..1i32 {
            TaggedArrayBase_FixedArray_Object::set(
                &raw mut (*table.op_arrow()).base.base.base,
                index.wrapping_add(i) as u32,
                hash_table_hole,
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        Self::SetNumberOfElements(table.op_arrow() as *mut Self, nof.wrapping_sub(1));
        Self::SetNumberOfDeletedElements(table.op_arrow() as *mut Self, nod.wrapping_add(1));
        true
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    pub unsafe fn Delete(isolate: *mut Isolate, table: Tagged_OrderedNameDictionary, key: Tagged_Object) -> bool {
        let entry = OrderedNameDictionary::FindEntry_Isolate(table.op_arrow(), isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let nof = Self::NumberOfElements(table.op_arrow() as *const Self);
        let nod = Self::NumberOfDeletedElements(table.op_arrow() as *const Self);
        let index = Self::EntryToIndex(table.op_arrow() as *mut Self, entry);
        let hash_table_hole = Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).hash_table_hole_value().base.base.base,
        );
        for i in 0..3i32 {
            TaggedArrayBase_FixedArray_Object::set(
                &raw mut (*table.op_arrow()).base.base.base,
                index.wrapping_add(i) as u32,
                hash_table_hole,
                TaggedArrayBase_FixedArray_Object::kDefaultMode,
            );
        }
        Self::SetNumberOfElements(table.op_arrow() as *mut Self, nof.wrapping_sub(1));
        Self::SetNumberOfDeletedElements(table.op_arrow() as *mut Self, nod.wrapping_add(1));
        true
    }
}

impl OrderedHashMap {
    pub unsafe fn GetHash(isolate: *mut Isolate, raw_key: usize) -> usize {
        let key = Tagged_Object::new_usize(raw_key);
        let hash = Object::GetHash(key);
        // If the object does not have an identity hash, it was never used as a key
        if IsUndefined(hash) {
            return Smi::FromInt(-1).base.ptr();
        }
        hash.base.ptr()
    }

    pub unsafe fn Add(
        isolate: *mut Isolate,
        mut table: Handle_OrderedHashMap,
        key: DirectHandle_Object,
        value: DirectHandle_Object,
    ) -> MaybeHandle_OrderedHashMap {
        let hash: i32 = Object::GetOrCreateHash(key.op_deref(), isolate).value();
        if OrderedHashTable_OrderedHashMap_2::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedHashMap_2
        ) > 0
        {
            // Walk the chain of the bucket and try finding the key.
            let raw_key: Tagged_Object = key.op_deref();
            let raw_table: Tagged_OrderedHashMap = table.op_deref();
            let mut raw_entry = OrderedHashTable_OrderedHashMap_2::HashToEntryRaw(
                raw_table.op_arrow() as *mut OrderedHashTable_OrderedHashMap_2,
                hash,
            );
            while raw_entry != OrderedHashTable_OrderedHashMap_2::kNotFound {
                let candidate_key = OrderedHashTable_OrderedHashMap_2::KeyAt(
                    raw_table.op_arrow() as *mut OrderedHashTable_OrderedHashMap_2,
                    InternalIndex::new(raw_entry as usize),
                );
                // Do not add if we have the key already
                if Object::SameValueZero(candidate_key, raw_key) {
                    return MaybeHandle_OrderedHashMap::new_OrderedHashMap(table);
                }
                raw_entry = OrderedHashTable_OrderedHashMap_2::NextChainEntryRaw(
                    raw_table.op_arrow() as *mut OrderedHashTable_OrderedHashMap_2,
                    raw_entry,
                );
            }
        }
        let table_candidate = OrderedHashTable_OrderedHashMap_2::EnsureCapacityForAdding_Handle(isolate, table);
        if !table_candidate.ToHandle_OrderedHashMap(&raw mut table) {
            return table_candidate;
        }
        let raw_table: Tagged_OrderedHashMap = table.op_deref();
        // Read the existing bucket values.
        let bucket = OrderedHashTable_OrderedHashMap_2::HashToBucket(
            raw_table.op_arrow() as *mut OrderedHashTable_OrderedHashMap_2,
            hash,
        );
        let previous_entry = OrderedHashTable_OrderedHashMap_2::HashToEntryRaw(
            raw_table.op_arrow() as *mut OrderedHashTable_OrderedHashMap_2,
            hash,
        );
        let nof = OrderedHashTable_OrderedHashMap_2::NumberOfElements(
            raw_table.op_arrow() as *const OrderedHashTable_OrderedHashMap_2
        );
        // Insert a new entry at the end,
        let new_entry: i32 = nof.wrapping_add(OrderedHashTable_OrderedHashMap_2::NumberOfDeletedElements(
            raw_table.op_arrow() as *const OrderedHashTable_OrderedHashMap_2,
        ));
        let new_index = OrderedHashTable_OrderedHashMap_2::EntryToIndexRaw(
            raw_table.op_arrow() as *mut OrderedHashTable_OrderedHashMap_2,
            new_entry,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*raw_table.op_arrow()).base.base.base,
            new_index as u32,
            key.op_deref(),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*raw_table.op_arrow()).base.base.base,
            new_index.wrapping_add(Self::kValueOffset) as u32,
            value.op_deref(),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*raw_table.op_arrow()).base.base.base,
            new_index.wrapping_add(OrderedHashTable_OrderedHashMap_2::kChainOffset) as u32,
            Smi::FromInt(previous_entry),
        );
        // and point the bucket to the new entry.
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*raw_table.op_arrow()).base.base.base,
            OrderedHashTable_OrderedHashMap_2::HashTableStartIndex().wrapping_add(bucket) as u32,
            Smi::FromInt(new_entry),
        );
        OrderedHashTable_OrderedHashMap_2::SetNumberOfElements(
            raw_table.op_arrow() as *mut OrderedHashTable_OrderedHashMap_2,
            nof.wrapping_add(1),
        );
        MaybeHandle_OrderedHashMap::new_OrderedHashMap(table)
    }

    pub unsafe fn SetEntry(this: *mut Self, entry: InternalIndex, key: Tagged_Object, value: Tagged_Object) {
        let index =
            OrderedHashTable_OrderedHashMap_2::EntryToIndex(this as *mut OrderedHashTable_OrderedHashMap_2, entry);
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base,
            index as u32,
            key,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base,
            index.wrapping_add(Self::kValueOffset) as u32,
            value,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
}

impl OrderedNameDictionary {
    pub unsafe fn FindEntry_Isolate(this: *mut Self, isolate: *mut Isolate, key: Tagged_Object) -> InternalIndex {
        let raw_key = Cast_Name_Object_Tagged(key, SourceLocation::CurrentIfDebug());
        if OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
            this as *const OrderedHashTable_OrderedNameDictionary_3,
        ) == 0
        {
            // This is not just an optimization but also ensures that we do the right
            // thing if Capacity() == 0
            return InternalIndex::NotFound();
        }
        let mut raw_entry = OrderedHashTable_OrderedNameDictionary_3::HashToEntryRaw(
            this as *mut OrderedHashTable_OrderedNameDictionary_3,
            Name::hash(raw_key.op_arrow()) as i32,
        );
        while raw_entry != OrderedHashTable_OrderedNameDictionary_3::kNotFound {
            let entry = InternalIndex::new(raw_entry as usize);
            let candidate_key = OrderedHashTable_OrderedNameDictionary_3::KeyAt(
                this as *mut OrderedHashTable_OrderedNameDictionary_3,
                entry,
            );
            if candidate_key.base.op_eq_1_usize(raw_key.base.base) {
                return entry;
            }
            // TODO(gsathya): This is loading the bucket count from the hash
            // table for every iteration. This should be peeled out of the
            // loop.
            raw_entry = OrderedHashTable_OrderedNameDictionary_3::NextChainEntryRaw(
                this as *mut OrderedHashTable_OrderedNameDictionary_3,
                raw_entry,
            );
        }
        InternalIndex::NotFound()
    }

    pub unsafe fn FindEntry_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        key: Tagged_Object,
    ) -> InternalIndex {
        let raw_key = Cast_Name_Object_Tagged(key, SourceLocation::CurrentIfDebug());
        if OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
            this as *const OrderedHashTable_OrderedNameDictionary_3,
        ) == 0
        {
            // This is not just an optimization but also ensures that we do the right
            // thing if Capacity() == 0
            return InternalIndex::NotFound();
        }
        let mut raw_entry = OrderedHashTable_OrderedNameDictionary_3::HashToEntryRaw(
            this as *mut OrderedHashTable_OrderedNameDictionary_3,
            Name::hash(raw_key.op_arrow()) as i32,
        );
        while raw_entry != OrderedHashTable_OrderedNameDictionary_3::kNotFound {
            let entry = InternalIndex::new(raw_entry as usize);
            let candidate_key = OrderedHashTable_OrderedNameDictionary_3::KeyAt(
                this as *mut OrderedHashTable_OrderedNameDictionary_3,
                entry,
            );
            if candidate_key.base.op_eq_1_usize(raw_key.base.base) {
                return entry;
            }
            // TODO(gsathya): This is loading the bucket count from the hash
            // table for every iteration. This should be peeled out of the
            // loop.
            raw_entry = OrderedHashTable_OrderedNameDictionary_3::NextChainEntryRaw(
                this as *mut OrderedHashTable_OrderedNameDictionary_3,
                raw_entry,
            );
        }
        InternalIndex::NotFound()
    }

    pub unsafe fn Add(
        isolate: *mut Isolate,
        mut table: Handle_OrderedNameDictionary,
        key: DirectHandle_Name,
        value: DirectHandle_Object,
        details: PropertyDetails,
    ) -> MaybeHandle_OrderedNameDictionary {
        let table_candidate = OrderedHashTable_OrderedNameDictionary_3::EnsureCapacityForAdding_Handle(isolate, table);
        if !table_candidate.ToHandle_OrderedNameDictionary(&raw mut table) {
            return table_candidate;
        }
        let raw_table: Tagged_OrderedNameDictionary = table.op_deref();
        // Read the existing bucket values.
        let hash = Name::hash(key.op_arrow().op_arrow().op_arrow()) as i32;
        let bucket = OrderedHashTable_OrderedNameDictionary_3::HashToBucket(
            raw_table.op_arrow() as *mut OrderedHashTable_OrderedNameDictionary_3,
            hash,
        );
        let previous_entry = OrderedHashTable_OrderedNameDictionary_3::HashToEntryRaw(
            raw_table.op_arrow() as *mut OrderedHashTable_OrderedNameDictionary_3,
            hash,
        );
        let nof = OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
            raw_table.op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
        );
        // Insert a new entry at the end,
        let new_entry: i32 = nof.wrapping_add(OrderedHashTable_OrderedNameDictionary_3::NumberOfDeletedElements(
            raw_table.op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3,
        ));
        let new_index = OrderedHashTable_OrderedNameDictionary_3::EntryToIndexRaw(
            raw_table.op_arrow() as *mut OrderedHashTable_OrderedNameDictionary_3,
            new_entry,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*raw_table.op_arrow()).base.base.base,
            new_index as u32,
            Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*raw_table.op_arrow()).base.base.base,
            new_index.wrapping_add(Self::kValueOffset) as u32,
            value.op_deref(),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        // TODO(gsathya): Optimize how PropertyDetails are stored in this
        // dictionary to save memory (by reusing padding?) and performance
        // (by not doing the Smi conversion).
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*raw_table.op_arrow()).base.base.base,
            new_index.wrapping_add(Self::kPropertyDetailsOffset) as u32,
            details.AsSmi(),
        );
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*raw_table.op_arrow()).base.base.base,
            new_index.wrapping_add(OrderedHashTable_OrderedNameDictionary_3::kChainOffset) as u32,
            Smi::FromInt(previous_entry),
        );
        // and point the bucket to the new entry.
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*raw_table.op_arrow()).base.base.base,
            OrderedHashTable_OrderedNameDictionary_3::HashTableStartIndex().wrapping_add(bucket) as u32,
            Smi::FromInt(new_entry),
        );
        OrderedHashTable_OrderedNameDictionary_3::SetNumberOfElements(
            raw_table.op_arrow() as *mut OrderedHashTable_OrderedNameDictionary_3,
            nof.wrapping_add(1),
        );
        MaybeHandle_OrderedNameDictionary::new_OrderedNameDictionary(table)
    }

    pub unsafe fn SetEntry(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
    ) {
        let index = OrderedHashTable_OrderedNameDictionary_3::EntryToIndex(
            this as *mut OrderedHashTable_OrderedNameDictionary_3,
            entry,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base,
            index as u32,
            key,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base,
            index.wrapping_add(Self::kValueOffset) as u32,
            value,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        // TODO(gsathya): Optimize how PropertyDetails are stored in this
        // dictionary to save memory (by reusing padding?) and performance
        // (by not doing the Smi conversion).
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base.base,
            index.wrapping_add(Self::kPropertyDetailsOffset) as u32,
            details.AsSmi(),
        );
    }

    pub unsafe fn DeleteEntry(
        isolate: *mut Isolate,
        table: Handle_OrderedNameDictionary,
        entry: InternalIndex,
    ) -> Handle_OrderedNameDictionary {
        let hash_table_hole = Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).hash_table_hole_value().base.base.base,
        );
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        Self::SetEntry(table.op_arrow().op_arrow(), entry, hash_table_hole, hash_table_hole, details);
        let nof = OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
        );
        OrderedHashTable_OrderedNameDictionary_3::SetNumberOfElements(
            table.op_arrow().op_arrow() as *mut OrderedHashTable_OrderedNameDictionary_3,
            nof.wrapping_sub(1),
        );
        let nod = OrderedHashTable_OrderedNameDictionary_3::NumberOfDeletedElements(
            table.op_arrow().op_arrow() as *const OrderedHashTable_OrderedNameDictionary_3
        );
        OrderedHashTable_OrderedNameDictionary_3::SetNumberOfDeletedElements(
            table.op_arrow().op_arrow() as *mut OrderedHashTable_OrderedNameDictionary_3,
            nod.wrapping_add(1),
        );
        OrderedHashTable_OrderedNameDictionary_3::Shrink_Handle(isolate, table)
    }
}

impl OrderedHashSet {
    pub unsafe fn Allocate_Isolate(
        isolate: *mut Isolate,
        capacity: i32,
        allocation: AllocationType,
    ) -> MaybeHandle_OrderedHashSet {
        OrderedHashTable_OrderedHashSet_1::Allocate(isolate, capacity, allocation)
    }
}

impl OrderedHashMap {
    pub unsafe fn Allocate_Isolate(
        isolate: *mut Isolate,
        capacity: i32,
        allocation: AllocationType,
    ) -> MaybeHandle_OrderedHashMap {
        OrderedHashTable_OrderedHashMap_2::Allocate(isolate, capacity, allocation)
    }
}

impl OrderedNameDictionary {
    pub unsafe fn Allocate(
        isolate: *mut Isolate,
        capacity: i32,
        allocation: AllocationType,
    ) -> MaybeHandle_OrderedNameDictionary {
        let table_candidate = OrderedHashTable_OrderedNameDictionary_3::Allocate(isolate, capacity, allocation);
        let mut table = DirectHandle_OrderedNameDictionary::new();
        if table_candidate.ToHandle_OrderedNameDictionary_DirectHandle_OrderedNameDictionary_ptr(&raw mut table) {
            Self::SetHash(table.op_arrow().op_arrow().op_arrow(), PropertyArray::kNoHashSentinel);
        }
        table_candidate
    }
}

impl OrderedHashSet {
    pub unsafe fn AllocateEmpty(isolate: *mut Isolate, allocation: AllocationType) -> MaybeHandle_OrderedHashSet {
        let ri: RootIndex = root_index::kEmptyOrderedHashSet;
        OrderedHashTable_OrderedHashSet_1::AllocateEmpty(isolate, allocation, ri)
    }
}

impl OrderedHashMap {
    pub unsafe fn AllocateEmpty(isolate: *mut Isolate, allocation: AllocationType) -> MaybeHandle_OrderedHashMap {
        let ri: RootIndex = root_index::kEmptyOrderedHashMap;
        OrderedHashTable_OrderedHashMap_2::AllocateEmpty(isolate, allocation, ri)
    }
}

impl OrderedNameDictionary {
    pub unsafe fn AllocateEmpty(
        isolate: *mut Isolate,
        allocation: AllocationType,
    ) -> MaybeHandle_OrderedNameDictionary {
        let ri: RootIndex = root_index::kEmptyOrderedPropertyDictionary;
        let table_candidate = OrderedHashTable_OrderedNameDictionary_3::AllocateEmpty(isolate, allocation, ri);
        let mut table = DirectHandle_OrderedNameDictionary::new();
        if table_candidate.ToHandle_OrderedNameDictionary_DirectHandle_OrderedNameDictionary_ptr(&raw mut table) {
            Self::SetHash(table.op_arrow().op_arrow().op_arrow(), PropertyArray::kNoHashSentinel);
        }
        table_candidate
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    pub unsafe fn Allocate(
        isolate: *mut Isolate,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle_SmallOrderedHashSet {
        Factory::NewSmallOrderedHashSet(Isolate::factory(isolate), capacity, allocation)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    pub unsafe fn Allocate(
        isolate: *mut Isolate,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle_SmallOrderedHashMap {
        Factory::NewSmallOrderedHashMap(Isolate::factory(isolate), capacity, allocation)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    pub unsafe fn Allocate(
        isolate: *mut Isolate,
        capacity: i32,
        allocation: AllocationType,
    ) -> Handle_SmallOrderedNameDictionary {
        Factory::NewSmallOrderedNameDictionary(Isolate::factory(isolate), capacity, allocation)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    pub unsafe fn Initialize(this: *mut Self, isolate: *mut Isolate, capacity: i32) {
        let num_buckets: i32 = capacity / SmallOrderedHashTable::kLoadFactor;
        let num_chains = capacity;
        Self::SetNumberOfBuckets(this, num_buckets);
        Self::SetNumberOfElements(this, 0);
        Self::SetNumberOfDeletedElements(this, 0);
        rt::memset_inline(
            HeapObject::field_address(&raw const (*this).base.base, Self::PaddingOffset() as usize) as *mut rt::c_void,
            0i32,
            Self::PaddingSize(),
        );
        let hashtable_start = Self::GetHashTableStartAddress(this, capacity);
        rt::memset(
            hashtable_start as *mut u8 as *mut rt::c_void,
            SmallOrderedHashTable::kNotFound as i32,
            num_buckets.wrapping_add(num_chains) as usize,
        );
        MemsetTagged_CompressedObjectSlot(
            HeapObject::RawField(&raw const (*this).base.base, Self::DataTableStartOffset()).base,
            Tagged_MaybeObject::new_ReadOnly_TheHole(ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value()),
            capacity.wrapping_mul(SmallOrderedHashMap::kEntrySize) as usize,
        );
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    pub unsafe fn Initialize(this: *mut Self, isolate: *mut Isolate, capacity: i32) {
        let num_buckets: i32 = capacity / SmallOrderedHashTable::kLoadFactor;
        let num_chains = capacity;
        Self::SetNumberOfBuckets(this, num_buckets);
        Self::SetNumberOfElements(this, 0);
        Self::SetNumberOfDeletedElements(this, 0);
        rt::memset_inline(
            HeapObject::field_address(&raw const (*this).base.base, Self::PaddingOffset() as usize) as *mut rt::c_void,
            0i32,
            Self::PaddingSize(),
        );
        let hashtable_start = Self::GetHashTableStartAddress(this, capacity);
        rt::memset(
            hashtable_start as *mut u8 as *mut rt::c_void,
            SmallOrderedHashTable::kNotFound as i32,
            num_buckets.wrapping_add(num_chains) as usize,
        );
        MemsetTagged_CompressedObjectSlot(
            HeapObject::RawField(&raw const (*this).base.base, Self::DataTableStartOffset()).base,
            Tagged_MaybeObject::new_ReadOnly_TheHole(ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value()),
            capacity.wrapping_mul(SmallOrderedHashSet::kEntrySize) as usize,
        );
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    pub unsafe fn Initialize(this: *mut Self, isolate: *mut Isolate, capacity: i32) {
        let num_buckets: i32 = capacity / SmallOrderedHashTable::kLoadFactor;
        let num_chains = capacity;
        Self::SetNumberOfBuckets(this, num_buckets);
        Self::SetNumberOfElements(this, 0);
        Self::SetNumberOfDeletedElements(this, 0);
        rt::memset_inline(
            HeapObject::field_address(&raw const (*this).base.base, Self::PaddingOffset() as usize) as *mut rt::c_void,
            0i32,
            Self::PaddingSize(),
        );
        let hashtable_start = Self::GetHashTableStartAddress(this, capacity);
        rt::memset(
            hashtable_start as *mut u8 as *mut rt::c_void,
            SmallOrderedHashTable::kNotFound as i32,
            num_buckets.wrapping_add(num_chains) as usize,
        );
        MemsetTagged_CompressedObjectSlot(
            HeapObject::RawField(&raw const (*this).base.base, Self::DataTableStartOffset()).base,
            Tagged_MaybeObject::new_ReadOnly_TheHole(ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value()),
            capacity.wrapping_mul(SmallOrderedNameDictionary::kEntrySize) as usize,
        );
    }
}

impl SmallOrderedHashSet {
    pub unsafe fn Add(
        isolate: *mut Isolate,
        mut table: Handle_SmallOrderedHashSet,
        key: DirectHandle_Object,
    ) -> MaybeHandle_SmallOrderedHashSet {
        if Self::HasKey(table.op_arrow().op_arrow(), isolate, key) {
            return MaybeHandle_SmallOrderedHashSet::new_SmallOrderedHashSet(table);
        }
        if SmallOrderedHashTableImpl_SmallOrderedHashSet::UsedCapacity(
            table.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
        ) >= SmallOrderedHashTableImpl_SmallOrderedHashSet::Capacity(
            table.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
        ) {
            let new_table = SmallOrderedHashTableImpl_SmallOrderedHashSet::Grow(isolate, table);
            if !new_table.ToHandle_SmallOrderedHashSet(&raw mut table) {
                return MaybeHandle_SmallOrderedHashSet::new();
            }
        }
        let raw_table: Tagged_SmallOrderedHashSet = table.op_deref();
        let hash: i32 = Object::GetOrCreateHash(key.op_deref(), isolate).value();
        let nof = SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfElements(
            raw_table.op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet
        );
        // Read the existing bucket values.
        let bucket = SmallOrderedHashTableImpl_SmallOrderedHashSet::HashToBucket(
            raw_table.op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet,
            hash,
        );
        let previous_entry = SmallOrderedHashTableImpl_SmallOrderedHashSet::HashToFirstEntry(
            raw_table.op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet,
            hash,
        );
        // Insert a new entry at the end,
        let new_entry: i32 = nof.wrapping_add(SmallOrderedHashTableImpl_SmallOrderedHashSet::NumberOfDeletedElements(
            raw_table.op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet,
        ));
        SmallOrderedHashTableImpl_SmallOrderedHashSet::SetDataEntry(
            raw_table.op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedHashSet,
            new_entry,
            Self::kKeyIndex,
            key.op_deref(),
        );
        SmallOrderedHashTableImpl_SmallOrderedHashSet::SetFirstEntry(
            raw_table.op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedHashSet,
            bucket,
            new_entry as u8,
        );
        SmallOrderedHashTableImpl_SmallOrderedHashSet::SetNextEntry(
            raw_table.op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedHashSet,
            new_entry,
            previous_entry,
        );
        // and update book keeping.
        SmallOrderedHashTableImpl_SmallOrderedHashSet::SetNumberOfElements(
            raw_table.op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedHashSet,
            nof.wrapping_add(1),
        );
        MaybeHandle_SmallOrderedHashSet::new_SmallOrderedHashSet(table)
    }

    pub unsafe fn Delete(isolate: *mut Isolate, table: Tagged_SmallOrderedHashSet, key: Tagged_Object) -> bool {
        SmallOrderedHashTableImpl_SmallOrderedHashSet::Delete(isolate, table, key)
    }

    pub unsafe fn HasKey(this: *mut Self, isolate: *mut Isolate, key: DirectHandle_Object) -> bool {
        SmallOrderedHashTableImpl_SmallOrderedHashSet::HasKey(
            this as *mut SmallOrderedHashTableImpl_SmallOrderedHashSet,
            isolate,
            key,
        )
    }
}

impl SmallOrderedHashMap {
    pub unsafe fn Add(
        isolate: *mut Isolate,
        mut table: Handle_SmallOrderedHashMap,
        key: DirectHandle_Object,
        value: DirectHandle_Object,
    ) -> MaybeHandle_SmallOrderedHashMap {
        if Self::HasKey(table.op_arrow().op_arrow(), isolate, key) {
            return MaybeHandle_SmallOrderedHashMap::new_SmallOrderedHashMap(table);
        }
        if SmallOrderedHashTableImpl_SmallOrderedHashMap::UsedCapacity(
            table.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
        ) >= SmallOrderedHashTableImpl_SmallOrderedHashMap::Capacity(
            table.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
        ) {
            let new_table = SmallOrderedHashTableImpl_SmallOrderedHashMap::Grow(isolate, table);
            if !new_table.ToHandle_SmallOrderedHashMap(&raw mut table) {
                return MaybeHandle_SmallOrderedHashMap::new();
            }
        }
        let raw_table: Tagged_SmallOrderedHashMap = table.op_deref();
        let hash: i32 = Object::GetOrCreateHash(key.op_deref(), isolate).value();
        let nof = SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfElements(
            raw_table.op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap
        );
        // Read the existing bucket values.
        let bucket = SmallOrderedHashTableImpl_SmallOrderedHashMap::HashToBucket(
            raw_table.op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap,
            hash,
        );
        let previous_entry = SmallOrderedHashTableImpl_SmallOrderedHashMap::HashToFirstEntry(
            raw_table.op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap,
            hash,
        );
        // Insert a new entry at the end,
        let new_entry: i32 = nof.wrapping_add(SmallOrderedHashTableImpl_SmallOrderedHashMap::NumberOfDeletedElements(
            raw_table.op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap,
        ));
        SmallOrderedHashTableImpl_SmallOrderedHashMap::SetDataEntry(
            raw_table.op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedHashMap,
            new_entry,
            Self::kValueIndex,
            value.op_deref(),
        );
        SmallOrderedHashTableImpl_SmallOrderedHashMap::SetDataEntry(
            raw_table.op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedHashMap,
            new_entry,
            Self::kKeyIndex,
            key.op_deref(),
        );
        SmallOrderedHashTableImpl_SmallOrderedHashMap::SetFirstEntry(
            raw_table.op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedHashMap,
            bucket,
            new_entry as u8,
        );
        SmallOrderedHashTableImpl_SmallOrderedHashMap::SetNextEntry(
            raw_table.op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedHashMap,
            new_entry,
            previous_entry,
        );
        // and update book keeping.
        SmallOrderedHashTableImpl_SmallOrderedHashMap::SetNumberOfElements(
            raw_table.op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedHashMap,
            nof.wrapping_add(1),
        );
        MaybeHandle_SmallOrderedHashMap::new_SmallOrderedHashMap(table)
    }

    pub unsafe fn Delete(isolate: *mut Isolate, table: Tagged_SmallOrderedHashMap, key: Tagged_Object) -> bool {
        SmallOrderedHashTableImpl_SmallOrderedHashMap::Delete(isolate, table, key)
    }

    pub unsafe fn HasKey(this: *mut Self, isolate: *mut Isolate, key: DirectHandle_Object) -> bool {
        SmallOrderedHashTableImpl_SmallOrderedHashMap::HasKey(
            this as *mut SmallOrderedHashTableImpl_SmallOrderedHashMap,
            isolate,
            key,
        )
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    pub unsafe fn FindEntry(this: *mut Self, isolate: *mut Isolate, key: Tagged_Object) -> InternalIndex {
        let raw_key = Cast_Name_Object_Tagged(key, SourceLocation::CurrentIfDebug());
        let mut raw_entry = Self::HashToFirstEntry(this, Name::hash(raw_key.op_arrow()) as i32);
        // Walk the chain in the bucket to find the key.
        while raw_entry != SmallOrderedHashTable::kNotFound as i32 {
            let entry = InternalIndex::new(raw_entry as usize);
            let candidate_key = Self::KeyAt(this, entry);
            if candidate_key.base.op_eq_1_usize(key.base) {
                return entry;
            }
            raw_entry = Self::GetNextEntry(this, raw_entry);
        }
        InternalIndex::NotFound()
    }
}

impl SmallOrderedNameDictionary {
    pub unsafe fn Add(
        isolate: *mut Isolate,
        mut table: Handle_SmallOrderedNameDictionary,
        key: DirectHandle_Name,
        value: DirectHandle_Object,
        details: PropertyDetails,
    ) -> MaybeHandle_SmallOrderedNameDictionary {
        if SmallOrderedHashTableImpl_SmallOrderedNameDictionary::UsedCapacity(
            table.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
        ) >= SmallOrderedHashTableImpl_SmallOrderedNameDictionary::Capacity(
            table.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
        ) {
            let new_table = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::Grow(isolate, table);
            if !new_table.ToHandle_SmallOrderedNameDictionary(&raw mut table) {
                return MaybeHandle_SmallOrderedNameDictionary::new();
            }
        }
        let nof = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfElements(
            table.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
        );
        // Read the existing bucket values.
        let hash = Name::hash(key.op_arrow().op_arrow().op_arrow()) as i32;
        let bucket = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::HashToBucket(
            table.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            hash,
        );
        let previous_entry = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::HashToFirstEntry(
            table.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            hash,
        );
        // Insert a new entry at the end,
        let new_entry: i32 =
            nof.wrapping_add(SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfDeletedElements(
                table.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            ));
        SmallOrderedHashTableImpl_SmallOrderedNameDictionary::SetDataEntry(
            table.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            new_entry,
            Self::kValueIndex,
            value.op_deref(),
        );
        SmallOrderedHashTableImpl_SmallOrderedNameDictionary::SetDataEntry(
            table.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            new_entry,
            Self::kKeyIndex,
            Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base),
        );
        // TODO(gsathya): PropertyDetails should be stored as part of the
        // data table to save more memory.
        SmallOrderedHashTableImpl_SmallOrderedNameDictionary::SetDataEntry(
            table.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            new_entry,
            Self::kPropertyDetailsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(details.AsSmi().base),
        );
        SmallOrderedHashTableImpl_SmallOrderedNameDictionary::SetFirstEntry(
            table.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            bucket,
            new_entry as u8,
        );
        SmallOrderedHashTableImpl_SmallOrderedNameDictionary::SetNextEntry(
            table.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            new_entry,
            previous_entry,
        );
        // and update book keeping.
        SmallOrderedHashTableImpl_SmallOrderedNameDictionary::SetNumberOfElements(
            table.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            nof.wrapping_add(1),
        );
        MaybeHandle_SmallOrderedNameDictionary::new_SmallOrderedNameDictionary(table)
    }

    pub unsafe fn SetEntry(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
    ) {
        let raw_entry: i32 = entry.as_int();
        SmallOrderedHashTableImpl_SmallOrderedNameDictionary::SetDataEntry(
            this as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            raw_entry,
            Self::kValueIndex,
            value,
        );
        SmallOrderedHashTableImpl_SmallOrderedNameDictionary::SetDataEntry(
            this as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            raw_entry,
            Self::kKeyIndex,
            key,
        );
        // TODO(gsathya): PropertyDetails should be stored as part of the
        // data table to save more memory.
        SmallOrderedHashTableImpl_SmallOrderedNameDictionary::SetDataEntry(
            this as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            raw_entry,
            Self::kPropertyDetailsIndex,
            Tagged_Object::new_TaggedImpl_1_usize(details.AsSmi().base),
        );
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    pub unsafe fn HasKey(this: *mut Self, isolate: *mut Isolate, key: DirectHandle_Object) -> bool {
        Self::FindEntry(this, isolate, key.op_deref()).is_found()
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    pub unsafe fn HasKey(this: *mut Self, isolate: *mut Isolate, key: DirectHandle_Object) -> bool {
        Self::FindEntry(this, isolate, key.op_deref()).is_found()
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    pub unsafe fn Delete(isolate: *mut Isolate, table: Tagged_SmallOrderedHashMap, key: Tagged_Object) -> bool {
        let entry = Self::FindEntry(table.op_arrow() as *mut Self, isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let nof = Self::NumberOfElements(table.op_arrow() as *const Self);
        let nod = Self::NumberOfDeletedElements(table.op_arrow() as *const Self);
        let the_hole = Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value().base.base.base,
        );
        for j in 0..SmallOrderedHashMap::kEntrySize {
            Self::SetDataEntry(table.op_arrow() as *mut Self, entry.as_int(), j, the_hole);
        }
        Self::SetNumberOfElements(table.op_arrow() as *mut Self, nof.wrapping_sub(1));
        Self::SetNumberOfDeletedElements(table.op_arrow() as *mut Self, nod.wrapping_add(1));
        true
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    pub unsafe fn Delete(isolate: *mut Isolate, table: Tagged_SmallOrderedHashSet, key: Tagged_Object) -> bool {
        let entry = Self::FindEntry(table.op_arrow() as *mut Self, isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let nof = Self::NumberOfElements(table.op_arrow() as *const Self);
        let nod = Self::NumberOfDeletedElements(table.op_arrow() as *const Self);
        let the_hole = Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value().base.base.base,
        );
        for j in 0..SmallOrderedHashSet::kEntrySize {
            Self::SetDataEntry(table.op_arrow() as *mut Self, entry.as_int(), j, the_hole);
        }
        Self::SetNumberOfElements(table.op_arrow() as *mut Self, nof.wrapping_sub(1));
        Self::SetNumberOfDeletedElements(table.op_arrow() as *mut Self, nod.wrapping_add(1));
        true
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    pub unsafe fn Delete(isolate: *mut Isolate, table: Tagged_SmallOrderedNameDictionary, key: Tagged_Object) -> bool {
        let entry = Self::FindEntry(table.op_arrow() as *mut Self, isolate, key);
        if entry.is_not_found() {
            return false;
        }
        let nof = Self::NumberOfElements(table.op_arrow() as *const Self);
        let nod = Self::NumberOfDeletedElements(table.op_arrow() as *const Self);
        let the_hole = Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value().base.base.base,
        );
        for j in 0..SmallOrderedNameDictionary::kEntrySize {
            Self::SetDataEntry(table.op_arrow() as *mut Self, entry.as_int(), j, the_hole);
        }
        Self::SetNumberOfElements(table.op_arrow() as *mut Self, nof.wrapping_sub(1));
        Self::SetNumberOfDeletedElements(table.op_arrow() as *mut Self, nod.wrapping_add(1));
        true
    }
}

impl SmallOrderedNameDictionary {
    pub unsafe fn DeleteEntry(
        isolate: *mut Isolate,
        table: Handle_SmallOrderedNameDictionary,
        entry: InternalIndex,
    ) -> Handle_SmallOrderedNameDictionary {
        let the_hole = Tagged_Object::new_TaggedImpl_1_usize(
            ReadOnlyRoots::new_Isolate_ptr(isolate).the_hole_value().base.base.base,
        );
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        Self::SetEntry(table.op_arrow().op_arrow(), entry, the_hole, the_hole, details);
        let nof = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfElements(
            table.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary
        );
        SmallOrderedHashTableImpl_SmallOrderedNameDictionary::SetNumberOfElements(
            table.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            nof.wrapping_sub(1),
        );
        let nod = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfDeletedElements(
            table.op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
        );
        SmallOrderedHashTableImpl_SmallOrderedNameDictionary::SetNumberOfDeletedElements(
            table.op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            nod.wrapping_add(1),
        );
        SmallOrderedHashTableImpl_SmallOrderedNameDictionary::Shrink(isolate, table)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    pub unsafe fn Rehash(
        isolate: *mut Isolate,
        table: Handle_SmallOrderedHashMap,
        new_capacity: i32,
    ) -> Handle_SmallOrderedHashMap {
        let new_table = Self::Allocate(
            isolate,
            new_capacity,
            if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.op_deref().base) {
                allocation_type::kYoung
            } else {
                allocation_type::kOld
            },
        );
        let mut new_entry: i32 = 0;
        let mut range_1 = Self::IterateEntries(table.op_arrow().op_arrow() as *mut Self);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let old_entry = InternalIndex::op_deref(&raw mut begin_1);
                let key = Self::KeyAt(table.op_arrow().op_arrow() as *const Self, old_entry);
                if IsTheHole(key) {
                    break 'next;
                }
                let hash = Smi::ToInt(Object::GetHash(key));
                let bucket = Self::HashToBucket(new_table.op_arrow().op_arrow() as *const Self, hash);
                let chain = Self::GetFirstEntry(new_table.op_arrow().op_arrow() as *const Self, bucket);
                Self::SetFirstEntry(new_table.op_arrow().op_arrow() as *mut Self, bucket, new_entry as u8);
                Self::SetNextEntry(new_table.op_arrow().op_arrow() as *mut Self, new_entry, chain);
                for i in 0..SmallOrderedHashMap::kEntrySize {
                    let value = Self::GetDataEntry(table.op_arrow().op_arrow() as *mut Self, old_entry.as_int(), i);
                    Self::SetDataEntry(new_table.op_arrow().op_arrow() as *mut Self, new_entry, i, value);
                }
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::SetNumberOfElements(
            new_table.op_arrow().op_arrow() as *mut Self,
            Self::NumberOfElements(table.op_arrow().op_arrow() as *const Self),
        );
        new_table
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    pub unsafe fn Rehash(
        isolate: *mut Isolate,
        table: Handle_SmallOrderedHashSet,
        new_capacity: i32,
    ) -> Handle_SmallOrderedHashSet {
        let new_table = Self::Allocate(
            isolate,
            new_capacity,
            if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.op_deref().base) {
                allocation_type::kYoung
            } else {
                allocation_type::kOld
            },
        );
        let mut new_entry: i32 = 0;
        let mut range_1 = Self::IterateEntries(table.op_arrow().op_arrow() as *mut Self);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let old_entry = InternalIndex::op_deref(&raw mut begin_1);
                let key = Self::KeyAt(table.op_arrow().op_arrow() as *const Self, old_entry);
                if IsTheHole(key) {
                    break 'next;
                }
                let hash = Smi::ToInt(Object::GetHash(key));
                let bucket = Self::HashToBucket(new_table.op_arrow().op_arrow() as *const Self, hash);
                let chain = Self::GetFirstEntry(new_table.op_arrow().op_arrow() as *const Self, bucket);
                Self::SetFirstEntry(new_table.op_arrow().op_arrow() as *mut Self, bucket, new_entry as u8);
                Self::SetNextEntry(new_table.op_arrow().op_arrow() as *mut Self, new_entry, chain);
                for i in 0..SmallOrderedHashSet::kEntrySize {
                    let value = Self::GetDataEntry(table.op_arrow().op_arrow() as *mut Self, old_entry.as_int(), i);
                    Self::SetDataEntry(new_table.op_arrow().op_arrow() as *mut Self, new_entry, i, value);
                }
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::SetNumberOfElements(
            new_table.op_arrow().op_arrow() as *mut Self,
            Self::NumberOfElements(table.op_arrow().op_arrow() as *const Self),
        );
        new_table
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    pub unsafe fn Rehash(
        isolate: *mut Isolate,
        table: Handle_SmallOrderedNameDictionary,
        new_capacity: i32,
    ) -> Handle_SmallOrderedNameDictionary {
        let new_table = Self::Allocate(
            isolate,
            new_capacity,
            if HeapLayout::InYoungGeneration_Tagged_HeapObject(table.op_deref().base) {
                allocation_type::kYoung
            } else {
                allocation_type::kOld
            },
        );
        let mut new_entry: i32 = 0;
        let mut range_1 = Self::IterateEntries(table.op_arrow().op_arrow() as *mut Self);
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let old_entry = InternalIndex::op_deref(&raw mut begin_1);
                let key = Self::KeyAt(table.op_arrow().op_arrow() as *const Self, old_entry);
                if IsTheHole(key) {
                    break 'next;
                }
                let hash = Smi::ToInt(Object::GetHash(key));
                let bucket = Self::HashToBucket(new_table.op_arrow().op_arrow() as *const Self, hash);
                let chain = Self::GetFirstEntry(new_table.op_arrow().op_arrow() as *const Self, bucket);
                Self::SetFirstEntry(new_table.op_arrow().op_arrow() as *mut Self, bucket, new_entry as u8);
                Self::SetNextEntry(new_table.op_arrow().op_arrow() as *mut Self, new_entry, chain);
                for i in 0..SmallOrderedNameDictionary::kEntrySize {
                    let value = Self::GetDataEntry(table.op_arrow().op_arrow() as *mut Self, old_entry.as_int(), i);
                    Self::SetDataEntry(new_table.op_arrow().op_arrow() as *mut Self, new_entry, i, value);
                }
                new_entry = new_entry.wrapping_add(1);
            }
            InternalIndex::op_inc(&raw mut begin_1);
        }
        Self::SetNumberOfElements(
            new_table.op_arrow().op_arrow() as *mut Self,
            Self::NumberOfElements(table.op_arrow().op_arrow() as *const Self),
        );
        new_table
    }
}

impl SmallOrderedHashSet {
    pub unsafe fn Rehash(
        isolate: *mut Isolate,
        table: Handle_SmallOrderedHashSet,
        new_capacity: i32,
    ) -> Handle_SmallOrderedHashSet {
        SmallOrderedHashTableImpl_SmallOrderedHashSet::Rehash(isolate, table, new_capacity)
    }
}

impl SmallOrderedHashMap {
    pub unsafe fn Rehash(
        isolate: *mut Isolate,
        table: Handle_SmallOrderedHashMap,
        new_capacity: i32,
    ) -> Handle_SmallOrderedHashMap {
        SmallOrderedHashTableImpl_SmallOrderedHashMap::Rehash(isolate, table, new_capacity)
    }
}

impl SmallOrderedNameDictionary {
    pub unsafe fn Rehash(
        isolate: *mut Isolate,
        table: Handle_SmallOrderedNameDictionary,
        new_capacity: i32,
    ) -> Handle_SmallOrderedNameDictionary {
        let new_table = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::Rehash(isolate, table, new_capacity);
        Self::SetHash(new_table.op_arrow().op_arrow(), Self::Hash(table.op_arrow().op_arrow()));
        new_table
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    pub unsafe fn Shrink(isolate: *mut Isolate, table: Handle_SmallOrderedHashMap) -> Handle_SmallOrderedHashMap {
        let nof = Self::NumberOfElements(table.op_arrow().op_arrow() as *const Self);
        let capacity = Self::Capacity(table.op_arrow().op_arrow() as *const Self);
        if nof >= capacity >> 2 {
            return table;
        }
        SmallOrderedHashMap::Rehash(isolate, table, capacity / 2)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    pub unsafe fn Shrink(isolate: *mut Isolate, table: Handle_SmallOrderedHashSet) -> Handle_SmallOrderedHashSet {
        let nof = Self::NumberOfElements(table.op_arrow().op_arrow() as *const Self);
        let capacity = Self::Capacity(table.op_arrow().op_arrow() as *const Self);
        if nof >= capacity >> 2 {
            return table;
        }
        SmallOrderedHashSet::Rehash(isolate, table, capacity / 2)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    pub unsafe fn Shrink(
        isolate: *mut Isolate,
        table: Handle_SmallOrderedNameDictionary,
    ) -> Handle_SmallOrderedNameDictionary {
        let nof = Self::NumberOfElements(table.op_arrow().op_arrow() as *const Self);
        let capacity = Self::Capacity(table.op_arrow().op_arrow() as *const Self);
        if nof >= capacity >> 2 {
            return table;
        }
        SmallOrderedNameDictionary::Rehash(isolate, table, capacity / 2)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    pub unsafe fn Grow(isolate: *mut Isolate, table: Handle_SmallOrderedHashMap) -> MaybeHandle_SmallOrderedHashMap {
        let capacity = Self::Capacity(table.op_arrow().op_arrow() as *const Self);
        let mut new_capacity = capacity;
        // Don't need to grow if we can simply clear out deleted entries instead.
        // TODO(gsathya): Compact in place, instead of allocating a new table.
        if Self::NumberOfDeletedElements(table.op_arrow().op_arrow() as *const Self) < capacity >> 1 {
            new_capacity = capacity << 1;
            // The max capacity of our table is 254. We special case for 256 to
            // account for our growth strategy, otherwise we would only fill up
            // to 128 entries in our table.
            if new_capacity == SmallOrderedHashTable::kGrowthHack {
                new_capacity = SmallOrderedHashTable::kMaxCapacity;
            }
            // We need to migrate to a bigger hash table.
            if new_capacity > SmallOrderedHashTable::kMaxCapacity {
                return MaybeHandle_SmallOrderedHashMap::new();
            }
        }
        MaybeHandle_SmallOrderedHashMap::new_SmallOrderedHashMap(SmallOrderedHashMap::Rehash(
            isolate,
            table,
            new_capacity,
        ))
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    pub unsafe fn Grow(isolate: *mut Isolate, table: Handle_SmallOrderedHashSet) -> MaybeHandle_SmallOrderedHashSet {
        let capacity = Self::Capacity(table.op_arrow().op_arrow() as *const Self);
        let mut new_capacity = capacity;
        // Don't need to grow if we can simply clear out deleted entries instead.
        // TODO(gsathya): Compact in place, instead of allocating a new table.
        if Self::NumberOfDeletedElements(table.op_arrow().op_arrow() as *const Self) < capacity >> 1 {
            new_capacity = capacity << 1;
            // The max capacity of our table is 254. We special case for 256 to
            // account for our growth strategy, otherwise we would only fill up
            // to 128 entries in our table.
            if new_capacity == SmallOrderedHashTable::kGrowthHack {
                new_capacity = SmallOrderedHashTable::kMaxCapacity;
            }
            // We need to migrate to a bigger hash table.
            if new_capacity > SmallOrderedHashTable::kMaxCapacity {
                return MaybeHandle_SmallOrderedHashSet::new();
            }
        }
        MaybeHandle_SmallOrderedHashSet::new_SmallOrderedHashSet(SmallOrderedHashSet::Rehash(
            isolate,
            table,
            new_capacity,
        ))
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    pub unsafe fn Grow(
        isolate: *mut Isolate,
        table: Handle_SmallOrderedNameDictionary,
    ) -> MaybeHandle_SmallOrderedNameDictionary {
        let capacity = Self::Capacity(table.op_arrow().op_arrow() as *const Self);
        let mut new_capacity = capacity;
        // Don't need to grow if we can simply clear out deleted entries instead.
        // TODO(gsathya): Compact in place, instead of allocating a new table.
        if Self::NumberOfDeletedElements(table.op_arrow().op_arrow() as *const Self) < capacity >> 1 {
            new_capacity = capacity << 1;
            // The max capacity of our table is 254. We special case for 256 to
            // account for our growth strategy, otherwise we would only fill up
            // to 128 entries in our table.
            if new_capacity == SmallOrderedHashTable::kGrowthHack {
                new_capacity = SmallOrderedHashTable::kMaxCapacity;
            }
            // We need to migrate to a bigger hash table.
            if new_capacity > SmallOrderedHashTable::kMaxCapacity {
                return MaybeHandle_SmallOrderedNameDictionary::new();
            }
        }
        MaybeHandle_SmallOrderedNameDictionary::new_SmallOrderedNameDictionary(SmallOrderedNameDictionary::Rehash(
            isolate,
            table,
            new_capacity,
        ))
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    pub unsafe fn FindEntry(this: *mut Self, isolate: *mut Isolate, key: Tagged_Object) -> InternalIndex {
        let hash = Object::GetHash(key);
        if IsUndefined(hash) {
            return InternalIndex::NotFound();
        }
        // Walk the chain in the bucket to find the key.
        let mut raw_entry = Self::HashToFirstEntry(this, Smi::ToInt(hash));
        while raw_entry != SmallOrderedHashTable::kNotFound as i32 {
            let entry = InternalIndex::new(raw_entry as usize);
            let candidate_key = Self::KeyAt(this, entry);
            if Object::SameValueZero(candidate_key, key) {
                return entry;
            }
            raw_entry = Self::GetNextEntry(this, raw_entry);
        }
        InternalIndex::NotFound()
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    pub unsafe fn FindEntry(this: *mut Self, isolate: *mut Isolate, key: Tagged_Object) -> InternalIndex {
        let hash = Object::GetHash(key);
        if IsUndefined(hash) {
            return InternalIndex::NotFound();
        }
        // Walk the chain in the bucket to find the key.
        let mut raw_entry = Self::HashToFirstEntry(this, Smi::ToInt(hash));
        while raw_entry != SmallOrderedHashTable::kNotFound as i32 {
            let entry = InternalIndex::new(raw_entry as usize);
            let candidate_key = Self::KeyAt(this, entry);
            if Object::SameValueZero(candidate_key, key) {
                return entry;
            }
            raw_entry = Self::GetNextEntry(this, raw_entry);
        }
        InternalIndex::NotFound()
    }
}

impl OrderedHashTableHandler_ed51 {
    pub unsafe fn Allocate(isolate: *mut Isolate, capacity: i32) -> MaybeHandle_HeapObject {
        if capacity < SmallOrderedHashTable::kMaxCapacity {
            return MaybeHandle_HeapObject::new_SmallOrderedHashMap(
                SmallOrderedHashTableImpl_SmallOrderedHashMap::Allocate(isolate, capacity, allocation_type::kYoung),
            );
        }
        MaybeHandle_HeapObject::new_OrderedHashMap(OrderedHashMap::Allocate_Isolate(
            isolate,
            capacity,
            allocation_type::kYoung,
        ))
    }
}

impl OrderedHashTableHandler_0c82 {
    pub unsafe fn Allocate(isolate: *mut Isolate, capacity: i32) -> MaybeHandle_HeapObject {
        if capacity < SmallOrderedHashTable::kMaxCapacity {
            return MaybeHandle_HeapObject::new_SmallOrderedHashSet(
                SmallOrderedHashTableImpl_SmallOrderedHashSet::Allocate(isolate, capacity, allocation_type::kYoung),
            );
        }
        MaybeHandle_HeapObject::new_OrderedHashSet(OrderedHashSet::Allocate_Isolate(
            isolate,
            capacity,
            allocation_type::kYoung,
        ))
    }
}

impl OrderedHashTableHandler_ec30 {
    pub unsafe fn Allocate(isolate: *mut Isolate, capacity: i32) -> MaybeHandle_HeapObject {
        if capacity < SmallOrderedHashTable::kMaxCapacity {
            return MaybeHandle_HeapObject::new_SmallOrderedNameDictionary(
                SmallOrderedHashTableImpl_SmallOrderedNameDictionary::Allocate(
                    isolate,
                    capacity,
                    allocation_type::kYoung,
                ),
            );
        }
        MaybeHandle_HeapObject::new_OrderedNameDictionary(OrderedNameDictionary::Allocate(
            isolate,
            capacity,
            allocation_type::kYoung,
        ))
    }
}

impl OrderedHashTableHandler_ed51 {
    pub unsafe fn Delete(isolate: *mut Isolate, table: Handle_HeapObject, key: DirectHandle_Object) -> bool {
        if SmallOrderedHashMap::Is(DirectHandle_HeapObject::new_HeapObject(table)) {
            return SmallOrderedHashMap::Delete(
                isolate,
                Cast_cbb2(table, SourceLocation::CurrentIfDebug()).op_deref(),
                key.op_deref(),
            );
        }
        // Note: Once we migrate to the a big hash table, we never migrate
        // down to a smaller hash table.
        OrderedHashTable_OrderedHashMap_2::Delete(
            isolate,
            Cast_OrderedHashMap_HeapObject_Handle(table, SourceLocation::CurrentIfDebug()).op_deref(),
            key.op_deref(),
        )
    }
}

impl OrderedHashTableHandler_0c82 {
    pub unsafe fn Delete(isolate: *mut Isolate, table: Handle_HeapObject, key: DirectHandle_Object) -> bool {
        if SmallOrderedHashSet::Is(DirectHandle_HeapObject::new_HeapObject(table)) {
            return SmallOrderedHashSet::Delete(
                isolate,
                Cast_cc8d(table, SourceLocation::CurrentIfDebug()).op_deref(),
                key.op_deref(),
            );
        }
        // Note: Once we migrate to the a big hash table, we never migrate
        // down to a smaller hash table.
        OrderedHashTable_OrderedHashSet_1::Delete(
            isolate,
            Cast_OrderedHashSet_HeapObject_Handle(table, SourceLocation::CurrentIfDebug()).op_deref(),
            key.op_deref(),
        )
    }
}

impl OrderedHashTableHandler_ec30 {
    pub unsafe fn Delete(isolate: *mut Isolate, table: Handle_HeapObject, key: DirectHandle_Object) -> bool {
        if SmallOrderedNameDictionary::Is(DirectHandle_HeapObject::new_HeapObject(table)) {
            return SmallOrderedHashTableImpl_SmallOrderedNameDictionary::Delete(
                isolate,
                Cast_34d1(table, SourceLocation::CurrentIfDebug()).op_deref(),
                key.op_deref(),
            );
        }
        // Note: Once we migrate to the a big hash table, we never migrate
        // down to a smaller hash table.
        OrderedHashTable_OrderedNameDictionary_3::Delete(
            isolate,
            Cast_bc93(table, SourceLocation::CurrentIfDebug()).op_deref(),
            key.op_deref(),
        )
    }
}

impl OrderedHashTableHandler_ed51 {
    pub unsafe fn HasKey(isolate: *mut Isolate, table: Handle_HeapObject, key: Handle_Object) -> bool {
        if SmallOrderedHashMap::Is(DirectHandle_HeapObject::new_HeapObject(table)) {
            return SmallOrderedHashMap::HasKey(
                Cast_cbb2(table, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Object(key),
            );
        }
        OrderedHashTable_OrderedHashMap_2::HasKey(
            isolate,
            Cast_OrderedHashMap_HeapObject_Tagged(table.op_deref(), SourceLocation::CurrentIfDebug()),
            key.op_deref(),
        )
    }
}

impl OrderedHashTableHandler_0c82 {
    pub unsafe fn HasKey(isolate: *mut Isolate, table: Handle_HeapObject, key: Handle_Object) -> bool {
        if SmallOrderedHashSet::Is(DirectHandle_HeapObject::new_HeapObject(table)) {
            return SmallOrderedHashSet::HasKey(
                Cast_cc8d(table, SourceLocation::CurrentIfDebug()).op_arrow().op_arrow(),
                isolate,
                DirectHandle_Object::new_Object(key),
            );
        }
        OrderedHashTable_OrderedHashSet_1::HasKey(
            isolate,
            Cast_OrderedHashSet_HeapObject_Tagged(table.op_deref(), SourceLocation::CurrentIfDebug()),
            key.op_deref(),
        )
    }
}

impl OrderedHashMapHandler {
    pub unsafe fn AdjustRepresentation(
        isolate: *mut Isolate,
        table: DirectHandle_SmallOrderedHashMap,
    ) -> MaybeHandle_OrderedHashMap {
        let mut new_table_candidate = OrderedHashMap::Allocate_Isolate(
            isolate,
            OrderedHashTableHandler_ed51::OrderedHashTableMinSize,
            allocation_type::kYoung,
        );
        let mut new_table = Handle_OrderedHashMap::new();
        if !new_table_candidate.ToHandle_OrderedHashMap(&raw mut new_table) {
            return new_table_candidate;
        }
        // TODO(gsathya): Optimize the lookup to not re calc offsets. Also,
        // unhandlify this code as we preallocate the new backing store with
        // the proper capacity.
        let mut range_1 = SmallOrderedHashTableImpl_SmallOrderedHashMap::IterateEntries(
            table.op_arrow().op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedHashMap,
        );
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let entry = InternalIndex::op_deref(&raw mut begin_1);
                let key = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                    SmallOrderedHashTableImpl_SmallOrderedHashMap::KeyAt(
                        table.op_arrow().op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashMap,
                        entry,
                    ),
                    isolate,
                );
                if IsTheHole(key.op_deref()) {
                    break 'next;
                }
                let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                    SmallOrderedHashTableImpl_SmallOrderedHashMap::GetDataEntry(
                        table.op_arrow().op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedHashMap,
                        entry.as_int(),
                        SmallOrderedHashMap::kValueIndex,
                    ),
                    isolate,
                );
                new_table_candidate = OrderedHashMap::Add(isolate, new_table, key, value);
                if !new_table_candidate.ToHandle_OrderedHashMap(&raw mut new_table) {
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
        table: DirectHandle_SmallOrderedHashSet,
    ) -> MaybeHandle_OrderedHashSet {
        let mut new_table_candidate = OrderedHashSet::Allocate_Isolate(
            isolate,
            OrderedHashTableHandler_0c82::OrderedHashTableMinSize,
            allocation_type::kYoung,
        );
        let mut new_table = Handle_OrderedHashSet::new();
        if !new_table_candidate.ToHandle_OrderedHashSet(&raw mut new_table) {
            return new_table_candidate;
        }
        // TODO(gsathya): Optimize the lookup to not re calc offsets. Also,
        // unhandlify this code as we preallocate the new backing store with
        // the proper capacity.
        let mut range_1 = SmallOrderedHashTableImpl_SmallOrderedHashSet::IterateEntries(
            table.op_arrow().op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedHashSet,
        );
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let entry = InternalIndex::op_deref(&raw mut begin_1);
                let key = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                    SmallOrderedHashTableImpl_SmallOrderedHashSet::KeyAt(
                        table.op_arrow().op_arrow().op_arrow() as *const SmallOrderedHashTableImpl_SmallOrderedHashSet,
                        entry,
                    ),
                    isolate,
                );
                if IsTheHole(key.op_deref()) {
                    break 'next;
                }
                new_table_candidate = OrderedHashSet::Add_Handle(isolate, new_table, key);
                if !new_table_candidate.ToHandle_OrderedHashSet(&raw mut new_table) {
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
        table: DirectHandle_SmallOrderedNameDictionary,
    ) -> MaybeHandle_OrderedNameDictionary {
        let mut new_table_candidate = OrderedNameDictionary::Allocate(
            isolate,
            OrderedHashTableHandler_ec30::OrderedHashTableMinSize,
            allocation_type::kYoung,
        );
        let mut new_table = Handle_OrderedNameDictionary::new();
        if !new_table_candidate.ToHandle_OrderedNameDictionary(&raw mut new_table) {
            return new_table_candidate;
        }
        // TODO(gsathya): Optimize the lookup to not re calc offsets. Also,
        // unhandlify this code as we preallocate the new backing store with
        // the proper capacity.
        let mut range_1 = SmallOrderedHashTableImpl_SmallOrderedNameDictionary::IterateEntries(
            table.op_arrow().op_arrow().op_arrow() as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
        );
        let mut begin_1 = InternalIndex_Range::begin(&raw mut range_1);
        let end_1 = InternalIndex_Range::end(&raw mut range_1);
        while begin_1.op_ne(end_1) {
            'next: {
                let entry = InternalIndex::op_deref(&raw mut begin_1);
                let key = DirectHandle_Name::new_Tagged_Name_Isolate_ptr(
                    Cast_Name_Object_Tagged(
                        SmallOrderedHashTableImpl_SmallOrderedNameDictionary::KeyAt(
                            table.op_arrow().op_arrow().op_arrow()
                                as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                            entry,
                        ),
                        SourceLocation::CurrentIfDebug(),
                    ),
                    isolate,
                );
                if IsTheHole_Tagged_HeapObject(key.op_deref().base) {
                    break 'next;
                }
                let value = DirectHandle_Object::new_Tagged_Object_Isolate_ptr(
                    SmallOrderedNameDictionary::ValueAt(table.op_arrow().op_arrow().op_arrow(), entry),
                    isolate,
                );
                let details = SmallOrderedNameDictionary::DetailsAt(table.op_arrow().op_arrow().op_arrow(), entry);
                new_table_candidate = OrderedNameDictionary::Add(isolate, new_table, key, value, details);
                if !new_table_candidate.ToHandle_OrderedNameDictionary(&raw mut new_table) {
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
        mut table: Handle_HeapObject,
        key: DirectHandle_Object,
        value: DirectHandle_Object,
    ) -> MaybeHandle_HeapObject {
        if IsSmallOrderedHashMap(table.op_deref()) {
            let small_map = Cast_cbb2(table, SourceLocation::CurrentIfDebug());
            let new_map = SmallOrderedHashMap::Add(isolate, small_map, key, value);
            if !new_map.base.is_null() {
                return MaybeHandle_HeapObject::new_SmallOrderedHashMap(new_map.ToHandleChecked());
            }
            // We couldn't add to the small table, let's migrate to the
            // big table.
            let table_candidate = Self::AdjustRepresentation(
                isolate,
                DirectHandle_SmallOrderedHashMap::new_SmallOrderedHashMap(small_map),
            );
            if !table_candidate.ToHandle_HeapObject(&raw mut table) {
                return MaybeHandle_HeapObject::new_OrderedHashMap(table_candidate);
            }
        }
        MaybeHandle_HeapObject::new_OrderedHashMap(OrderedHashMap::Add(
            isolate,
            Cast_OrderedHashMap_HeapObject_Handle(table, SourceLocation::CurrentIfDebug()),
            key,
            value,
        ))
    }
}

impl OrderedHashSetHandler {
    pub unsafe fn Add(
        isolate: *mut Isolate,
        mut table: Handle_HeapObject,
        key: DirectHandle_Object,
    ) -> MaybeHandle_HeapObject {
        if IsSmallOrderedHashSet(table.op_deref()) {
            let small_set = Cast_cc8d(table, SourceLocation::CurrentIfDebug());
            let new_set = SmallOrderedHashSet::Add(isolate, small_set, key);
            if !new_set.base.is_null() {
                return MaybeHandle_HeapObject::new_SmallOrderedHashSet(new_set.ToHandleChecked());
            }
            // We couldn't add to the small table, let's migrate to the
            // big table.
            let table_candidate = Self::AdjustRepresentation(
                isolate,
                DirectHandle_SmallOrderedHashSet::new_SmallOrderedHashSet(small_set),
            );
            if !table_candidate.ToHandle_HeapObject(&raw mut table) {
                return MaybeHandle_HeapObject::new_OrderedHashSet(table_candidate);
            }
        }
        MaybeHandle_HeapObject::new_OrderedHashSet(OrderedHashSet::Add_Handle(
            isolate,
            Cast_OrderedHashSet_HeapObject_Handle(table, SourceLocation::CurrentIfDebug()),
            key,
        ))
    }
}

impl OrderedNameDictionaryHandler {
    pub unsafe fn Add(
        isolate: *mut Isolate,
        mut table: Handle_HeapObject,
        key: DirectHandle_Name,
        value: DirectHandle_Object,
        details: PropertyDetails,
    ) -> MaybeHandle_HeapObject {
        if IsSmallOrderedNameDictionary(table.op_deref()) {
            let small_dict = Cast_34d1(table, SourceLocation::CurrentIfDebug());
            let new_dict = SmallOrderedNameDictionary::Add(isolate, small_dict, key, value, details);
            if !new_dict.base.is_null() {
                return MaybeHandle_HeapObject::new_SmallOrderedNameDictionary(new_dict.ToHandleChecked());
            }
            // We couldn't add to the small table, let's migrate to the
            // big table.
            let table_candidate = Self::AdjustRepresentation(
                isolate,
                DirectHandle_SmallOrderedNameDictionary::new_SmallOrderedNameDictionary(small_dict),
            );
            if !table_candidate.ToHandle_HeapObject(&raw mut table) {
                return MaybeHandle_HeapObject::new_OrderedNameDictionary(table_candidate);
            }
        }
        MaybeHandle_HeapObject::new_OrderedNameDictionary(OrderedNameDictionary::Add(
            isolate,
            Cast_bc93(table, SourceLocation::CurrentIfDebug()),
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
                Cast_a416(table, SourceLocation::CurrentIfDebug()).op_arrow(),
                entry,
                key,
                value,
                details,
            );
            return;
        }
        OrderedNameDictionary::SetEntry(
            Cast_0967(table, SourceLocation::CurrentIfDebug()).op_arrow(),
            entry,
            key,
            value,
            details,
        );
    }

    pub unsafe fn FindEntry(isolate: *mut Isolate, table: Tagged_HeapObject, key: Tagged_Name) -> InternalIndex {
        if IsSmallOrderedNameDictionary(table) {
            return SmallOrderedHashTableImpl_SmallOrderedNameDictionary::FindEntry(
                Cast_a416(table, SourceLocation::CurrentIfDebug()).op_arrow()
                    as *mut SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                isolate,
                Tagged_Object::new_TaggedImpl_1_usize(key.base.base),
            );
        }
        OrderedNameDictionary::FindEntry_Isolate(
            Cast_0967(table, SourceLocation::CurrentIfDebug()).op_arrow(),
            isolate,
            Tagged_Object::new_TaggedImpl_1_usize(key.base.base),
        )
    }

    pub unsafe fn ValueAt(table: Tagged_HeapObject, entry: InternalIndex) -> Tagged_Object {
        if IsSmallOrderedNameDictionary(table) {
            return SmallOrderedNameDictionary::ValueAt(
                Cast_a416(table, SourceLocation::CurrentIfDebug()).op_arrow(),
                entry,
            );
        }
        OrderedNameDictionary::ValueAt(Cast_0967(table, SourceLocation::CurrentIfDebug()).op_arrow(), entry)
    }

    pub unsafe fn ValueAtPut(table: Tagged_HeapObject, entry: InternalIndex, value: Tagged_Object) {
        if IsSmallOrderedNameDictionary(table) {
            SmallOrderedNameDictionary::ValueAtPut(
                Cast_a416(table, SourceLocation::CurrentIfDebug()).op_arrow(),
                entry,
                value,
            );
            return;
        }
        OrderedNameDictionary::ValueAtPut(Cast_0967(table, SourceLocation::CurrentIfDebug()).op_arrow(), entry, value);
    }

    pub unsafe fn DetailsAt(table: Tagged_HeapObject, entry: InternalIndex) -> PropertyDetails {
        if IsSmallOrderedNameDictionary(table) {
            return SmallOrderedNameDictionary::DetailsAt(
                Cast_a416(table, SourceLocation::CurrentIfDebug()).op_arrow(),
                entry,
            );
        }
        OrderedNameDictionary::DetailsAt(Cast_0967(table, SourceLocation::CurrentIfDebug()).op_arrow(), entry)
    }

    pub unsafe fn DetailsAtPut(table: Tagged_HeapObject, entry: InternalIndex, details: PropertyDetails) {
        if IsSmallOrderedNameDictionary(table) {
            SmallOrderedNameDictionary::DetailsAtPut(
                Cast_a416(table, SourceLocation::CurrentIfDebug()).op_arrow(),
                entry,
                details,
            );
            return;
        }
        OrderedNameDictionary::DetailsAtPut(
            Cast_0967(table, SourceLocation::CurrentIfDebug()).op_arrow(),
            entry,
            details,
        );
    }

    pub unsafe fn Hash(table: Tagged_HeapObject) -> i32 {
        if IsSmallOrderedNameDictionary(table) {
            return SmallOrderedNameDictionary::Hash(Cast_a416(table, SourceLocation::CurrentIfDebug()).op_arrow());
        }
        OrderedNameDictionary::Hash(Cast_0967(table, SourceLocation::CurrentIfDebug()).op_arrow())
    }

    pub unsafe fn SetHash(table: Tagged_HeapObject, hash: i32) {
        if IsSmallOrderedNameDictionary(table) {
            SmallOrderedNameDictionary::SetHash(Cast_a416(table, SourceLocation::CurrentIfDebug()).op_arrow(), hash);
            return;
        }
        OrderedNameDictionary::SetHash(Cast_0967(table, SourceLocation::CurrentIfDebug()).op_arrow(), hash);
    }

    pub unsafe fn KeyAt(table: Tagged_HeapObject, entry: InternalIndex) -> Tagged_Name {
        if IsSmallOrderedNameDictionary(table) {
            return Cast_Name_Object_Tagged(
                SmallOrderedHashTableImpl_SmallOrderedNameDictionary::KeyAt(
                    Cast_a416(table, SourceLocation::CurrentIfDebug()).op_arrow()
                        as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
                    entry,
                ),
                SourceLocation::CurrentIfDebug(),
            );
        }
        Cast_Name_Object_Tagged(
            OrderedHashTable_OrderedNameDictionary_3::KeyAt(
                Cast_0967(table, SourceLocation::CurrentIfDebug()).op_arrow()
                    as *mut OrderedHashTable_OrderedNameDictionary_3,
                entry,
            ),
            SourceLocation::CurrentIfDebug(),
        )
    }

    pub unsafe fn NumberOfElements(table: Tagged_HeapObject) -> i32 {
        if IsSmallOrderedNameDictionary(table) {
            return SmallOrderedHashTableImpl_SmallOrderedNameDictionary::NumberOfElements(
                Cast_a416(table, SourceLocation::CurrentIfDebug()).op_arrow()
                    as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            );
        }
        OrderedHashTable_OrderedNameDictionary_3::NumberOfElements(
            Cast_0967(table, SourceLocation::CurrentIfDebug()).op_arrow()
                as *const OrderedHashTable_OrderedNameDictionary_3,
        )
    }

    pub unsafe fn Capacity(table: Tagged_HeapObject) -> i32 {
        if IsSmallOrderedNameDictionary(table) {
            return SmallOrderedHashTableImpl_SmallOrderedNameDictionary::Capacity(
                Cast_a416(table, SourceLocation::CurrentIfDebug()).op_arrow()
                    as *const SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
            );
        }
        OrderedHashTable_OrderedNameDictionary_3::Capacity(
            Cast_0967(table, SourceLocation::CurrentIfDebug()).op_arrow()
                as *mut OrderedHashTable_OrderedNameDictionary_3,
        )
    }

    pub unsafe fn Shrink(isolate: *mut Isolate, table: Handle_HeapObject) -> DirectHandle_HeapObject {
        if IsSmallOrderedNameDictionary(table.op_deref()) {
            let small_dict = Cast_34d1(table, SourceLocation::CurrentIfDebug());
            return DirectHandle_HeapObject::new_SmallOrderedNameDictionary(
                SmallOrderedHashTableImpl_SmallOrderedNameDictionary::Shrink(isolate, small_dict),
            );
        }
        let large_dict = Cast_bc93(table, SourceLocation::CurrentIfDebug());
        DirectHandle_HeapObject::new_OrderedNameDictionary(OrderedHashTable_OrderedNameDictionary_3::Shrink_Handle(
            isolate, large_dict,
        ))
    }

    pub unsafe fn DeleteEntry(
        isolate: *mut Isolate,
        table: Handle_HeapObject,
        entry: InternalIndex,
    ) -> DirectHandle_HeapObject {
        if IsSmallOrderedNameDictionary(table.op_deref()) {
            let small_dict = Cast_34d1(table, SourceLocation::CurrentIfDebug());
            return DirectHandle_HeapObject::new_SmallOrderedNameDictionary(SmallOrderedNameDictionary::DeleteEntry(
                isolate, small_dict, entry,
            ));
        }
        let large_dict = Cast_bc93(table, SourceLocation::CurrentIfDebug());
        DirectHandle_HeapObject::new_OrderedNameDictionary(OrderedNameDictionary::DeleteEntry(
            isolate, large_dict, entry,
        ))
    }
}

impl OrderedHashTableIterator_JSMapIterator_OrderedHashMap {
    pub unsafe fn Transition(this: *mut Self) {
        let mut table = Cast_OrderedHashMap_Object_Tagged(
            JSCollectionIterator::table(this as *const JSCollectionIterator),
            SourceLocation::CurrentIfDebug(),
        );
        if !OrderedHashTable_OrderedHashMap_2::IsObsolete(table.op_arrow() as *mut OrderedHashTable_OrderedHashMap_2) {
            return;
        }
        let mut index = Smi::ToInt(JSCollectionIterator::index(this as *const JSCollectionIterator));
        while OrderedHashTable_OrderedHashMap_2::IsObsolete(table.op_arrow() as *mut OrderedHashTable_OrderedHashMap_2)
        {
            let next_table = OrderedHashTable_OrderedHashMap_2::NextTable(
                table.op_arrow() as *mut OrderedHashTable_OrderedHashMap_2
            );
            if index > 0 {
                let nod = OrderedHashTable_OrderedHashMap_2::NumberOfDeletedElements(
                    table.op_arrow() as *const OrderedHashTable_OrderedHashMap_2
                );
                if nod == OrderedHashTable_OrderedHashMap_2::kClearedTableSentinel {
                    index = 0;
                } else {
                    let old_index = index;
                    for i in 0..nod {
                        let removed_index = OrderedHashTable_OrderedHashMap_2::RemovedIndexAt(
                            table.op_arrow() as *mut OrderedHashTable_OrderedHashMap_2,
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

impl OrderedHashTableIterator_JSSetIterator_OrderedHashSet {
    pub unsafe fn Transition(this: *mut Self) {
        let mut table = Cast_OrderedHashSet_Object_Tagged(
            JSCollectionIterator::table(this as *const JSCollectionIterator),
            SourceLocation::CurrentIfDebug(),
        );
        if !OrderedHashTable_OrderedHashSet_1::IsObsolete(table.op_arrow() as *mut OrderedHashTable_OrderedHashSet_1) {
            return;
        }
        let mut index = Smi::ToInt(JSCollectionIterator::index(this as *const JSCollectionIterator));
        while OrderedHashTable_OrderedHashSet_1::IsObsolete(table.op_arrow() as *mut OrderedHashTable_OrderedHashSet_1)
        {
            let next_table = OrderedHashTable_OrderedHashSet_1::NextTable(
                table.op_arrow() as *mut OrderedHashTable_OrderedHashSet_1
            );
            if index > 0 {
                let nod = OrderedHashTable_OrderedHashSet_1::NumberOfDeletedElements(
                    table.op_arrow() as *const OrderedHashTable_OrderedHashSet_1
                );
                if nod == OrderedHashTable_OrderedHashSet_1::kClearedTableSentinel {
                    index = 0;
                } else {
                    let old_index = index;
                    for i in 0..nod {
                        let removed_index = OrderedHashTable_OrderedHashSet_1::RemovedIndexAt(
                            table.op_arrow() as *mut OrderedHashTable_OrderedHashSet_1,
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

impl OrderedHashTableIterator_JSMapIterator_OrderedHashMap {
    pub unsafe fn HasMore(this: *mut Self) -> bool {
        let ro_roots = GetReadOnlyRoots();
        Self::Transition(this);
        let table = Cast_OrderedHashMap_Object_Tagged(
            JSCollectionIterator::table(this as *const JSCollectionIterator),
            SourceLocation::CurrentIfDebug(),
        );
        let mut index = Smi::ToInt(JSCollectionIterator::index(this as *const JSCollectionIterator));
        let used_capacity = OrderedHashTable_OrderedHashMap_2::UsedCapacity(
            table.op_arrow() as *const OrderedHashTable_OrderedHashMap_2
        );
        while index < used_capacity
            && IsHashTableHole(OrderedHashTable_OrderedHashMap_2::KeyAt(
                table.op_arrow() as *mut OrderedHashTable_OrderedHashMap_2,
                InternalIndex::new(index as usize),
            ))
        {
            index = index.wrapping_add(1);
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

impl OrderedHashTableIterator_JSSetIterator_OrderedHashSet {
    pub unsafe fn HasMore(this: *mut Self) -> bool {
        let ro_roots = GetReadOnlyRoots();
        Self::Transition(this);
        let table = Cast_OrderedHashSet_Object_Tagged(
            JSCollectionIterator::table(this as *const JSCollectionIterator),
            SourceLocation::CurrentIfDebug(),
        );
        let mut index = Smi::ToInt(JSCollectionIterator::index(this as *const JSCollectionIterator));
        let used_capacity = OrderedHashTable_OrderedHashSet_1::UsedCapacity(
            table.op_arrow() as *const OrderedHashTable_OrderedHashSet_1
        );
        while index < used_capacity
            && IsHashTableHole(OrderedHashTable_OrderedHashSet_1::KeyAt(
                table.op_arrow() as *mut OrderedHashTable_OrderedHashSet_1,
                InternalIndex::new(index as usize),
            ))
        {
            index = index.wrapping_add(1);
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

// OrderedHashTable is a HashTable with Object keys that preserves
// insertion order. There are Map and Set interfaces (OrderedHashMap
// and OrderedHashTable, below). It is meant to be used by JSMap/JSSet.
//
// Only Object keys are supported, with Object::SameValueZero() used as the
// equality operator and Object::GetHash() for the hash function.
//
// Based on the "Deterministic Hash Table" as described by Jason Orendorff at
// https://wiki.mozilla.org/User:Jorend/Deterministic_hash_tables
// Originally attributed to Tyler Close.
//
// Memory layout:
//   [0] : Prefix
//   [kPrefixSize]: element count
//   [kPrefixSize + 1]: deleted element count
//   [kPrefixSize + 2]: bucket count
//   [kPrefixSize + 3..(kPrefixSize + 3 + NumberOfBuckets() - 1)]: "hash table",
//                            where each item is an offset into the
//                            data table (see below) where the first
//                            item in this bucket is stored.
//   [kPrefixSize + 3 + NumberOfBuckets()..length]: "data table", an
//                            array of length Capacity() * kEntrySize,
//                            where the first entrysize items are
//                            handled by the derived class and the
//                            item at kChainOffset is another entry
//                            into the data table indicating the next
//                            entry in this hash bucket.
//
// When we transition the table to a new version we obsolete it and reuse parts
// of the memory to store information how to transition an iterator to the new
// table:
//
// Memory layout for obsolete table:
//   [0] : Prefix
//   [kPrefixSize + 0]: Next newer table
//   [kPrefixSize + 1]: deleted element count or kClearedTableSentinel if
//                      the table was cleared
//   [kPrefixSize + 2]: bucket count
//   [kPrefixSize + 3..(kPrefixSize + 3 + NumberOfDeletedElements() - 1)]:
//                      The indexes of the removed holes. This part is only
//                      usable for non-cleared tables, as clearing removes the
//                      deleted elements count.
//   [kPrefixSize + 3 + NumberOfDeletedElements()..length]: Not used
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTable_OrderedHashMap_2 {
    pub base: FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTable_OrderedHashSet_1 {
    pub base: FixedArray,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTable_OrderedNameDictionary_3 {
    pub base: FixedArray,
}

impl OrderedHashTable_OrderedHashMap_2 {
    // TODO(375937549): Convert return values to uint32_t.
    #[inline]
    pub unsafe fn NumberOfElements(this: *const Self) -> i32 {
        Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base,
            Self::NumberOfElementsIndex() as u32,
        ))
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn NumberOfElements(this: *const Self) -> i32 {
        Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base,
            Self::NumberOfElementsIndex() as u32,
        ))
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn NumberOfElements(this: *const Self) -> i32 {
        Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base,
            Self::NumberOfElementsIndex() as u32,
        ))
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    #[inline]
    pub unsafe fn NumberOfDeletedElements(this: *const Self) -> i32 {
        Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base,
            Self::NumberOfDeletedElementsIndex() as u32,
        ))
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn NumberOfDeletedElements(this: *const Self) -> i32 {
        Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base,
            Self::NumberOfDeletedElementsIndex() as u32,
        ))
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn NumberOfDeletedElements(this: *const Self) -> i32 {
        Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base,
            Self::NumberOfDeletedElementsIndex() as u32,
        ))
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    // Returns the number of contiguous entries in the data table, starting at 0,
    // that either are real entries or have been deleted.
    #[inline]
    pub unsafe fn UsedCapacity(this: *const Self) -> i32 {
        Self::NumberOfElements(this).wrapping_add(Self::NumberOfDeletedElements(this))
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn UsedCapacity(this: *const Self) -> i32 {
        Self::NumberOfElements(this).wrapping_add(Self::NumberOfDeletedElements(this))
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn UsedCapacity(this: *const Self) -> i32 {
        Self::NumberOfElements(this).wrapping_add(Self::NumberOfDeletedElements(this))
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    #[inline]
    pub unsafe fn Capacity(this: *mut Self) -> i32 { Self::NumberOfBuckets(this).wrapping_mul(Self::kLoadFactor) }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn Capacity(this: *mut Self) -> i32 { Self::NumberOfBuckets(this).wrapping_mul(Self::kLoadFactor) }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn Capacity(this: *mut Self) -> i32 { Self::NumberOfBuckets(this).wrapping_mul(Self::kLoadFactor) }
}

impl OrderedHashTable_OrderedHashMap_2 {
    #[inline]
    pub unsafe fn NumberOfBuckets(this: *const Self) -> i32 {
        Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base,
            Self::NumberOfBucketsIndex() as u32,
        ))
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn NumberOfBuckets(this: *const Self) -> i32 {
        Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base,
            Self::NumberOfBucketsIndex() as u32,
        ))
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn NumberOfBuckets(this: *const Self) -> i32 {
        Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base,
            Self::NumberOfBucketsIndex() as u32,
        ))
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    #[inline]
    pub unsafe fn IterateEntries(this: *mut Self) -> InternalIndex_Range {
        InternalIndex_Range::new(Self::UsedCapacity(this) as usize)
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn IterateEntries(this: *mut Self) -> InternalIndex_Range {
        InternalIndex_Range::new(Self::UsedCapacity(this) as usize)
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn IterateEntries(this: *mut Self) -> InternalIndex_Range {
        InternalIndex_Range::new(Self::UsedCapacity(this) as usize)
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    // use IsKey to check if this is a deleted entry.
    #[inline]
    pub unsafe fn KeyAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(&raw const (*this).base.base, Self::EntryToIndex(this, entry) as u32)
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn KeyAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(&raw const (*this).base.base, Self::EntryToIndex(this, entry) as u32)
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn KeyAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(&raw const (*this).base.base, Self::EntryToIndex(this, entry) as u32)
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    #[inline]
    pub unsafe fn IsObsolete(this: *mut Self) -> bool {
        !HeapObject::IsSmi_Object(TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base,
            Self::NextTableIndex() as u32,
        ))
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn IsObsolete(this: *mut Self) -> bool {
        !HeapObject::IsSmi_Object(TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base,
            Self::NextTableIndex() as u32,
        ))
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    // The next newer table. This is only valid if the table is obsolete.
    #[inline]
    pub unsafe fn NextTable(this: *mut Self) -> Tagged_OrderedHashMap {
        Cast_OrderedHashMap_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(&raw const (*this).base.base, Self::NextTableIndex() as u32),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn NextTable(this: *mut Self) -> Tagged_OrderedHashSet {
        Cast_OrderedHashSet_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(&raw const (*this).base.base, Self::NextTableIndex() as u32),
            SourceLocation::CurrentIfDebug(),
        )
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    // When the table is obsolete we store the indexes of the removed holes.
    #[inline]
    pub unsafe fn RemovedIndexAt(this: *mut Self, index: i32) -> i32 {
        Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base,
            Self::RemovedHolesIndex().wrapping_add(index) as u32,
        ))
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn RemovedIndexAt(this: *mut Self, index: i32) -> i32 {
        Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base,
            Self::RemovedHolesIndex().wrapping_add(index) as u32,
        ))
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    // The extra +1 is for linking the bucket chains together.
    pub const kEntrySize: i32 = 2 + 1;
}

impl OrderedHashTable_OrderedHashSet_1 {
    pub const kEntrySize: i32 = 1 + 1;
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    pub const kEntrySize: i32 = 3 + 1;
}

impl OrderedHashTable_OrderedHashMap_2 {
    pub const kChainOffset: i32 = 2;
}

impl OrderedHashTable_OrderedHashSet_1 {
    pub const kChainOffset: i32 = 1;
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    pub const kChainOffset: i32 = 3;
}

impl OrderedHashTable_OrderedHashMap_2 {
    pub const kNotFound: i32 = -1;
}

impl OrderedHashTable_OrderedHashSet_1 {
    pub const kNotFound: i32 = -1;
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    pub const kNotFound: i32 = -1;
}

impl OrderedHashTable_OrderedHashMap_2 {
    // The minimum capacity. Note that despite this value, 0 is also a permitted
    // capacity, indicating a table without any storage for elements.
    pub const kInitialCapacity: i32 = 4;
}

impl OrderedHashTable_OrderedHashSet_1 {
    pub const kInitialCapacity: i32 = 4;
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    pub const kInitialCapacity: i32 = 4;

    #[inline]
    pub unsafe fn PrefixIndex() -> i32 { 0 }
}

impl OrderedHashTable_OrderedHashMap_2 {
    #[inline]
    pub unsafe fn NumberOfElementsIndex() -> i32 { OrderedHashMap::kPrefixSize }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn NumberOfElementsIndex() -> i32 { OrderedHashSet::kPrefixSize }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn NumberOfElementsIndex() -> i32 { OrderedNameDictionary::kPrefixSize }
}

impl OrderedHashTable_OrderedHashMap_2 {
    // The next table is stored at the same index as the nof elements.
    #[inline]
    pub unsafe fn NextTableIndex() -> i32 { Self::NumberOfElementsIndex() }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn NextTableIndex() -> i32 { Self::NumberOfElementsIndex() }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn NextTableIndex() -> i32 { Self::NumberOfElementsIndex() }
}

impl OrderedHashTable_OrderedHashMap_2 {
    #[inline]
    pub unsafe fn NumberOfDeletedElementsIndex() -> i32 { Self::NumberOfElementsIndex().wrapping_add(1) }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn NumberOfDeletedElementsIndex() -> i32 { Self::NumberOfElementsIndex().wrapping_add(1) }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn NumberOfDeletedElementsIndex() -> i32 { Self::NumberOfElementsIndex().wrapping_add(1) }
}

impl OrderedHashTable_OrderedHashMap_2 {
    #[inline]
    pub unsafe fn NumberOfBucketsIndex() -> i32 { Self::NumberOfDeletedElementsIndex().wrapping_add(1) }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn NumberOfBucketsIndex() -> i32 { Self::NumberOfDeletedElementsIndex().wrapping_add(1) }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn NumberOfBucketsIndex() -> i32 { Self::NumberOfDeletedElementsIndex().wrapping_add(1) }
}

impl OrderedHashTable_OrderedHashMap_2 {
    #[inline]
    pub unsafe fn HashTableStartIndex() -> i32 { Self::NumberOfBucketsIndex().wrapping_add(1) }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn HashTableStartIndex() -> i32 { Self::NumberOfBucketsIndex().wrapping_add(1) }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn HashTableStartIndex() -> i32 { Self::NumberOfBucketsIndex().wrapping_add(1) }
}

impl OrderedHashTable_OrderedHashMap_2 {
    #[inline]
    pub unsafe fn RemovedHolesIndex() -> i32 { Self::HashTableStartIndex() }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn RemovedHolesIndex() -> i32 { Self::HashTableStartIndex() }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn RemovedHolesIndex() -> i32 { Self::HashTableStartIndex() }
}

impl OrderedHashTable_OrderedHashMap_2 {
    #[inline]
    pub unsafe fn NumberOfElementsOffset() -> i32 {
        TaggedArrayBase_FixedArray_Object::OffsetOfElementAt(Self::NumberOfElementsIndex())
    }

    #[inline]
    pub unsafe fn NextTableOffset() -> i32 {
        TaggedArrayBase_FixedArray_Object::OffsetOfElementAt(Self::NextTableIndex())
    }

    #[inline]
    pub unsafe fn NumberOfDeletedElementsOffset() -> i32 {
        TaggedArrayBase_FixedArray_Object::OffsetOfElementAt(Self::NumberOfDeletedElementsIndex())
    }

    #[inline]
    pub unsafe fn NumberOfBucketsOffset() -> i32 {
        TaggedArrayBase_FixedArray_Object::OffsetOfElementAt(Self::NumberOfBucketsIndex())
    }

    #[inline]
    pub unsafe fn HashTableStartOffset() -> i32 {
        TaggedArrayBase_FixedArray_Object::OffsetOfElementAt(Self::HashTableStartIndex())
    }

    pub const kLoadFactor: i32 = 2;
}

impl OrderedHashTable_OrderedHashSet_1 {
    pub const kLoadFactor: i32 = 2;
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    pub const kLoadFactor: i32 = 2;
}

impl OrderedHashTable_OrderedHashMap_2 {
    // NumberOfDeletedElements is set to kClearedTableSentinel when
    // the table is cleared, which allows iterator transitions to
    // optimize that case.
    pub const kClearedTableSentinel: i32 = -1;
}

impl OrderedHashTable_OrderedHashSet_1 {
    pub const kClearedTableSentinel: i32 = -1;
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    pub const kClearedTableSentinel: i32 = -1;
}

impl OrderedHashTable_OrderedHashMap_2 {
    #[inline]
    pub unsafe fn MaxCapacity() -> i32 {
        // TODO(375937549): Convert to uint32_t.
        (FixedArray::kMaxLength as i32).wrapping_sub(Self::HashTableStartIndex())
            / (1 + Self::kEntrySize * Self::kLoadFactor)
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn MaxCapacity() -> i32 {
        // TODO(375937549): Convert to uint32_t.
        (FixedArray::kMaxLength as i32).wrapping_sub(Self::HashTableStartIndex())
            / (1 + Self::kEntrySize * Self::kLoadFactor)
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn MaxCapacity() -> i32 {
        // TODO(375937549): Convert to uint32_t.
        (FixedArray::kMaxLength as i32).wrapping_sub(Self::HashTableStartIndex())
            / (1 + Self::kEntrySize * Self::kLoadFactor)
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    #[inline]
    pub unsafe fn HashToEntryRaw(this: *mut Self, hash: i32) -> i32 {
        let bucket = Self::HashToBucket(this, hash);
        let entry = TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base,
            Self::HashTableStartIndex().wrapping_add(bucket) as u32,
        );
        let entry_int = Smi::ToInt(entry);
        entry_int
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn HashToEntryRaw(this: *mut Self, hash: i32) -> i32 {
        let bucket = Self::HashToBucket(this, hash);
        let entry = TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base,
            Self::HashTableStartIndex().wrapping_add(bucket) as u32,
        );
        let entry_int = Smi::ToInt(entry);
        entry_int
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn HashToEntryRaw(this: *mut Self, hash: i32) -> i32 {
        let bucket = Self::HashToBucket(this, hash);
        let entry = TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base,
            Self::HashTableStartIndex().wrapping_add(bucket) as u32,
        );
        let entry_int = Smi::ToInt(entry);
        entry_int
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    #[inline]
    pub unsafe fn NextChainEntryRaw(this: *mut Self, entry: i32) -> i32 {
        let next_entry = TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base,
            Self::EntryToIndexRaw(this, entry).wrapping_add(Self::kChainOffset) as u32,
        );
        let next_entry_int = Smi::ToInt(next_entry);
        next_entry_int
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn NextChainEntryRaw(this: *mut Self, entry: i32) -> i32 {
        let next_entry = TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base,
            Self::EntryToIndexRaw(this, entry).wrapping_add(Self::kChainOffset) as u32,
        );
        let next_entry_int = Smi::ToInt(next_entry);
        next_entry_int
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn NextChainEntryRaw(this: *mut Self, entry: i32) -> i32 {
        let next_entry = TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base,
            Self::EntryToIndexRaw(this, entry).wrapping_add(Self::kChainOffset) as u32,
        );
        let next_entry_int = Smi::ToInt(next_entry);
        next_entry_int
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    // Returns an index into |this| for the given entry.
    #[inline]
    pub unsafe fn EntryToIndexRaw(this: *mut Self, entry: i32) -> i32 {
        Self::HashTableStartIndex()
            .wrapping_add(Self::NumberOfBuckets(this))
            .wrapping_add(entry.wrapping_mul(Self::kEntrySize))
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn EntryToIndexRaw(this: *mut Self, entry: i32) -> i32 {
        Self::HashTableStartIndex()
            .wrapping_add(Self::NumberOfBuckets(this))
            .wrapping_add(entry.wrapping_mul(Self::kEntrySize))
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn EntryToIndexRaw(this: *mut Self, entry: i32) -> i32 {
        Self::HashTableStartIndex()
            .wrapping_add(Self::NumberOfBuckets(this))
            .wrapping_add(entry.wrapping_mul(Self::kEntrySize))
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    #[inline]
    pub unsafe fn EntryToIndex(this: *mut Self, entry: InternalIndex) -> i32 {
        Self::EntryToIndexRaw(this, entry.as_int())
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn EntryToIndex(this: *mut Self, entry: InternalIndex) -> i32 {
        Self::EntryToIndexRaw(this, entry.as_int())
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn EntryToIndex(this: *mut Self, entry: InternalIndex) -> i32 {
        Self::EntryToIndexRaw(this, entry.as_int())
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    #[inline]
    pub unsafe fn HashToBucket(this: *mut Self, hash: i32) -> i32 { hash & Self::NumberOfBuckets(this).wrapping_sub(1) }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn HashToBucket(this: *mut Self, hash: i32) -> i32 { hash & Self::NumberOfBuckets(this).wrapping_sub(1) }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn HashToBucket(this: *mut Self, hash: i32) -> i32 { hash & Self::NumberOfBuckets(this).wrapping_sub(1) }
}

impl OrderedHashTable_OrderedHashMap_2 {
    #[inline]
    pub unsafe fn SetNumberOfBuckets(this: *mut Self, num: i32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base,
            Self::NumberOfBucketsIndex() as u32,
            Smi::FromInt(num),
        );
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn SetNumberOfBuckets(this: *mut Self, num: i32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base,
            Self::NumberOfBucketsIndex() as u32,
            Smi::FromInt(num),
        );
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn SetNumberOfBuckets(this: *mut Self, num: i32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base,
            Self::NumberOfBucketsIndex() as u32,
            Smi::FromInt(num),
        );
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    #[inline]
    pub unsafe fn SetNumberOfElements(this: *mut Self, num: i32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base,
            Self::NumberOfElementsIndex() as u32,
            Smi::FromInt(num),
        );
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn SetNumberOfElements(this: *mut Self, num: i32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base,
            Self::NumberOfElementsIndex() as u32,
            Smi::FromInt(num),
        );
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn SetNumberOfElements(this: *mut Self, num: i32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base,
            Self::NumberOfElementsIndex() as u32,
            Smi::FromInt(num),
        );
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    #[inline]
    pub unsafe fn SetNumberOfDeletedElements(this: *mut Self, num: i32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base,
            Self::NumberOfDeletedElementsIndex() as u32,
            Smi::FromInt(num),
        );
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn SetNumberOfDeletedElements(this: *mut Self, num: i32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base,
            Self::NumberOfDeletedElementsIndex() as u32,
            Smi::FromInt(num),
        );
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn SetNumberOfDeletedElements(this: *mut Self, num: i32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base,
            Self::NumberOfDeletedElementsIndex() as u32,
            Smi::FromInt(num),
        );
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    #[inline]
    pub unsafe fn SetNextTable(this: *mut Self, next_table: Tagged_OrderedHashMap) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base,
            Self::NextTableIndex() as u32,
            Tagged_Object::new_TaggedImpl_1_usize(next_table.base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn SetNextTable(this: *mut Self, next_table: Tagged_OrderedHashSet) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base,
            Self::NextTableIndex() as u32,
            Tagged_Object::new_TaggedImpl_1_usize(next_table.base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn SetNextTable(this: *mut Self, next_table: Tagged_OrderedNameDictionary) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base,
            Self::NextTableIndex() as u32,
            Tagged_Object::new_TaggedImpl_1_usize(next_table.base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
}

impl OrderedHashTable_OrderedHashMap_2 {
    #[inline]
    pub unsafe fn SetRemovedIndexAt(this: *mut Self, index: i32, removed_index: i32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base,
            Self::RemovedHolesIndex().wrapping_add(index) as u32,
            Smi::FromInt(removed_index),
        );
    }
}

impl OrderedHashTable_OrderedHashSet_1 {
    #[inline]
    pub unsafe fn SetRemovedIndexAt(this: *mut Self, index: i32, removed_index: i32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base,
            Self::RemovedHolesIndex().wrapping_add(index) as u32,
            Smi::FromInt(removed_index),
        );
    }
}

impl OrderedHashTable_OrderedNameDictionary_3 {
    #[inline]
    pub unsafe fn SetRemovedIndexAt(this: *mut Self, index: i32, removed_index: i32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base,
            Self::RemovedHolesIndex().wrapping_add(index) as u32,
            Smi::FromInt(removed_index),
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashSet {
    pub base: OrderedHashTable_OrderedHashSet_1,
}

impl OrderedHashSet {
    pub const kPrefixSize: i32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashMap {
    pub base: OrderedHashTable_OrderedHashMap_2,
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

impl SmallOrderedHashTable {
    pub const kMinCapacity: i32 = 4;

    pub const kNotFound: u8 = 0xFF;

    // We use the value 255 to indicate kNotFound for chain and bucket
    // values, which means that this value can't be used a valid
    // index.
    pub const kMaxCapacity: i32 = 254;

    // The load factor is used to derive the number of buckets from
    // capacity during Allocation. We also depend on this to calaculate
    // the capacity from number of buckets after allocation. If we
    // decide to change kLoadFactor to something other than 2, capacity
    // should be stored as another field of this object.
    pub const kLoadFactor: i32 = 2;

    // Our growth strategy involves doubling the capacity until we reach
    // kMaxCapacity, but since the kMaxCapacity is always less than 256,
    // we will never fully utilize this table. We special case for 256,
    // by changing the new capacity to be kMaxCapacity in
    // SmallOrderedHashTable::Grow.
    pub const kGrowthHack: i32 = 256;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallOrderedHashTableImpl_SmallOrderedHashMap {
    pub base: SmallOrderedHashTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallOrderedHashTableImpl_SmallOrderedHashSet {
    pub base: SmallOrderedHashTable,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    pub base: SmallOrderedHashTable,
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    // Returns total size in bytes required for a table of given
    // capacity.
    #[inline]
    pub unsafe fn SizeFor(capacity: i32) -> i32 {
        let data_table_size = Self::DataTableSizeFor(capacity);
        let hash_table_size: i32 = capacity / SmallOrderedHashTable::kLoadFactor;
        let chain_table_size = capacity;
        let total_size: i32 = Self::DataTableStartOffset()
            .wrapping_add(data_table_size)
            .wrapping_add(hash_table_size)
            .wrapping_add(chain_table_size);
        RoundUp_i32(total_size, kTaggedSize as isize)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn SizeFor(capacity: i32) -> i32 {
        let data_table_size = Self::DataTableSizeFor(capacity);
        let hash_table_size: i32 = capacity / SmallOrderedHashTable::kLoadFactor;
        let chain_table_size = capacity;
        let total_size: i32 = Self::DataTableStartOffset()
            .wrapping_add(data_table_size)
            .wrapping_add(hash_table_size)
            .wrapping_add(chain_table_size);
        RoundUp_i32(total_size, kTaggedSize as isize)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn SizeFor(capacity: i32) -> i32 {
        let data_table_size = Self::DataTableSizeFor(capacity);
        let hash_table_size: i32 = capacity / SmallOrderedHashTable::kLoadFactor;
        let chain_table_size = capacity;
        let total_size: i32 = Self::DataTableStartOffset()
            .wrapping_add(data_table_size)
            .wrapping_add(hash_table_size)
            .wrapping_add(chain_table_size);
        RoundUp_i32(total_size, kTaggedSize as isize)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    // Returns the number elements that can fit into the allocated table.
    #[inline]
    pub unsafe fn Capacity(this: *const Self) -> i32 {
        let capacity: i32 = Self::NumberOfBuckets(this).wrapping_mul(SmallOrderedHashTable::kLoadFactor);
        capacity
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn Capacity(this: *const Self) -> i32 {
        let capacity: i32 = Self::NumberOfBuckets(this).wrapping_mul(SmallOrderedHashTable::kLoadFactor);
        capacity
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn Capacity(this: *const Self) -> i32 {
        let capacity: i32 = Self::NumberOfBuckets(this).wrapping_mul(SmallOrderedHashTable::kLoadFactor);
        capacity
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    // Returns the number elements that are present in the table.
    #[inline]
    pub unsafe fn NumberOfElements(this: *const Self) -> i32 {
        let nof_elements = (*(this as *const SmallOrderedHashMap)).number_of_elements_ as i32;
        nof_elements
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn NumberOfElements(this: *const Self) -> i32 {
        let nof_elements = (*(this as *const SmallOrderedHashSet)).number_of_elements_ as i32;
        nof_elements
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn NumberOfElements(this: *const Self) -> i32 {
        let nof_elements = (*(this as *const SmallOrderedNameDictionary)).number_of_elements_ as i32;
        nof_elements
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn NumberOfDeletedElements(this: *const Self) -> i32 {
        let nof_deleted_elements = (*(this as *const SmallOrderedHashMap)).number_of_deleted_elements_ as i32;
        nof_deleted_elements
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn NumberOfDeletedElements(this: *const Self) -> i32 {
        let nof_deleted_elements = (*(this as *const SmallOrderedHashSet)).number_of_deleted_elements_ as i32;
        nof_deleted_elements
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn NumberOfDeletedElements(this: *const Self) -> i32 {
        let nof_deleted_elements = (*(this as *const SmallOrderedNameDictionary)).number_of_deleted_elements_ as i32;
        nof_deleted_elements
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn NumberOfBuckets(this: *const Self) -> i32 {
        (*(this as *const SmallOrderedHashMap)).number_of_buckets_ as i32
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn NumberOfBuckets(this: *const Self) -> i32 {
        (*(this as *const SmallOrderedHashSet)).number_of_buckets_ as i32
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn NumberOfBuckets(this: *const Self) -> i32 {
        (*(this as *const SmallOrderedNameDictionary)).number_of_buckets_ as i32
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn IterateEntries(this: *mut Self) -> InternalIndex_Range {
        InternalIndex_Range::new(Self::UsedCapacity(this) as usize)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn IterateEntries(this: *mut Self) -> InternalIndex_Range {
        InternalIndex_Range::new(Self::UsedCapacity(this) as usize)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn IterateEntries(this: *mut Self) -> InternalIndex_Range {
        InternalIndex_Range::new(Self::UsedCapacity(this) as usize)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    // TODO(gsathya): Calculate all the various possible values for this
    // at compile time since capacity can only be 4 different values.
    #[inline]
    pub unsafe fn GetBucketsStartOffset(this: *const Self) -> i32 {
        let capacity = Self::Capacity(this);
        let data_table_size = Self::DataTableSizeFor(capacity);
        Self::DataTableStartOffset().wrapping_add(data_table_size)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn GetBucketsStartOffset(this: *const Self) -> i32 {
        let capacity = Self::Capacity(this);
        let data_table_size = Self::DataTableSizeFor(capacity);
        Self::DataTableStartOffset().wrapping_add(data_table_size)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn GetBucketsStartOffset(this: *const Self) -> i32 {
        let capacity = Self::Capacity(this);
        let data_table_size = Self::DataTableSizeFor(capacity);
        Self::DataTableStartOffset().wrapping_add(data_table_size)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn GetHashTableStartAddress(this: *const Self, capacity: i32) -> usize {
        HeapObject::field_address(
            &raw const (*this).base.base,
            Self::DataTableStartOffset().wrapping_add(Self::DataTableSizeFor(capacity)) as usize,
        )
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn GetHashTableStartAddress(this: *const Self, capacity: i32) -> usize {
        HeapObject::field_address(
            &raw const (*this).base.base,
            Self::DataTableStartOffset().wrapping_add(Self::DataTableSizeFor(capacity)) as usize,
        )
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn GetHashTableStartAddress(this: *const Self, capacity: i32) -> usize {
        HeapObject::field_address(
            &raw const (*this).base.base,
            Self::DataTableStartOffset().wrapping_add(Self::DataTableSizeFor(capacity)) as usize,
        )
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn SetFirstEntry(this: *mut Self, bucket: i32, value: u8) {
        Self::setByte(this, Self::GetBucketsStartOffset(this), bucket, value);
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn SetFirstEntry(this: *mut Self, bucket: i32, value: u8) {
        Self::setByte(this, Self::GetBucketsStartOffset(this), bucket, value);
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn SetFirstEntry(this: *mut Self, bucket: i32, value: u8) {
        Self::setByte(this, Self::GetBucketsStartOffset(this), bucket, value);
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn GetFirstEntry(this: *const Self, bucket: i32) -> i32 {
        Self::getByte(this, Self::GetBucketsStartOffset(this), bucket) as i32
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn GetFirstEntry(this: *const Self, bucket: i32) -> i32 {
        Self::getByte(this, Self::GetBucketsStartOffset(this), bucket) as i32
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn GetFirstEntry(this: *const Self, bucket: i32) -> i32 {
        Self::getByte(this, Self::GetBucketsStartOffset(this), bucket) as i32
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    // TODO(gsathya): Calculate all the various possible values for this
    // at compile time since capacity can only be 4 different values.
    #[inline]
    pub unsafe fn GetChainTableOffset(this: *const Self) -> i32 {
        let nof_buckets = Self::NumberOfBuckets(this);
        let capacity: i32 = nof_buckets.wrapping_mul(SmallOrderedHashTable::kLoadFactor);
        let data_table_size = Self::DataTableSizeFor(capacity);
        let hash_table_size = nof_buckets;
        Self::DataTableStartOffset().wrapping_add(data_table_size).wrapping_add(hash_table_size)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn GetChainTableOffset(this: *const Self) -> i32 {
        let nof_buckets = Self::NumberOfBuckets(this);
        let capacity: i32 = nof_buckets.wrapping_mul(SmallOrderedHashTable::kLoadFactor);
        let data_table_size = Self::DataTableSizeFor(capacity);
        let hash_table_size = nof_buckets;
        Self::DataTableStartOffset().wrapping_add(data_table_size).wrapping_add(hash_table_size)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn GetChainTableOffset(this: *const Self) -> i32 {
        let nof_buckets = Self::NumberOfBuckets(this);
        let capacity: i32 = nof_buckets.wrapping_mul(SmallOrderedHashTable::kLoadFactor);
        let data_table_size = Self::DataTableSizeFor(capacity);
        let hash_table_size = nof_buckets;
        Self::DataTableStartOffset().wrapping_add(data_table_size).wrapping_add(hash_table_size)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn SetNextEntry(this: *mut Self, entry: i32, next_entry: i32) {
        Self::setByte(this, Self::GetChainTableOffset(this), entry, next_entry as u8);
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn SetNextEntry(this: *mut Self, entry: i32, next_entry: i32) {
        Self::setByte(this, Self::GetChainTableOffset(this), entry, next_entry as u8);
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn SetNextEntry(this: *mut Self, entry: i32, next_entry: i32) {
        Self::setByte(this, Self::GetChainTableOffset(this), entry, next_entry as u8);
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn GetNextEntry(this: *const Self, entry: i32) -> i32 {
        Self::getByte(this, Self::GetChainTableOffset(this), entry) as i32
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn GetNextEntry(this: *const Self, entry: i32) -> i32 {
        Self::getByte(this, Self::GetChainTableOffset(this), entry) as i32
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn GetNextEntry(this: *const Self, entry: i32) -> i32 {
        Self::getByte(this, Self::GetChainTableOffset(this), entry) as i32
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn HashToBucket(this: *const Self, hash: i32) -> i32 {
        hash & Self::NumberOfBuckets(this).wrapping_sub(1)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn HashToBucket(this: *const Self, hash: i32) -> i32 {
        hash & Self::NumberOfBuckets(this).wrapping_sub(1)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn HashToBucket(this: *const Self, hash: i32) -> i32 {
        hash & Self::NumberOfBuckets(this).wrapping_sub(1)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn HashToFirstEntry(this: *const Self, hash: i32) -> i32 {
        let bucket = Self::HashToBucket(this, hash);
        let entry = Self::GetFirstEntry(this, bucket);
        entry
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn HashToFirstEntry(this: *const Self, hash: i32) -> i32 {
        let bucket = Self::HashToBucket(this, hash);
        let entry = Self::GetFirstEntry(this, bucket);
        entry
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn HashToFirstEntry(this: *const Self, hash: i32) -> i32 {
        let bucket = Self::HashToBucket(this, hash);
        let entry = Self::GetFirstEntry(this, bucket);
        entry
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn SetNumberOfBuckets(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedHashMap)).number_of_buckets_ = num as u8;
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn SetNumberOfBuckets(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedHashSet)).number_of_buckets_ = num as u8;
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn SetNumberOfBuckets(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedNameDictionary)).number_of_buckets_ = num as u8;
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn SetNumberOfElements(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedHashMap)).number_of_elements_ = num as u8;
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn SetNumberOfElements(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedHashSet)).number_of_elements_ = num as u8;
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn SetNumberOfElements(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedNameDictionary)).number_of_elements_ = num as u8;
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn SetNumberOfDeletedElements(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedHashMap)).number_of_deleted_elements_ = num as u8;
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn SetNumberOfDeletedElements(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedHashSet)).number_of_deleted_elements_ = num as u8;
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn SetNumberOfDeletedElements(this: *mut Self, num: i32) {
        (*(this as *mut SmallOrderedNameDictionary)).number_of_deleted_elements_ = num as u8;
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn PrefixOffset() -> i32 { size_of::<HeapObject>() as i32 }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn PrefixOffset() -> i32 { size_of::<HeapObject>() as i32 }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn PrefixOffset() -> i32 { size_of::<HeapObject>() as i32 }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn NumberOfElementsOffset() -> i32 {
        Self::PrefixOffset().wrapping_add(SmallOrderedHashMap::kPrefixSize * kTaggedSize)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn NumberOfElementsOffset() -> i32 {
        Self::PrefixOffset().wrapping_add(SmallOrderedHashSet::kPrefixSize * kTaggedSize)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn NumberOfElementsOffset() -> i32 {
        Self::PrefixOffset().wrapping_add(SmallOrderedNameDictionary::kPrefixSize * kTaggedSize)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn NumberOfDeletedElementsOffset() -> i32 { Self::NumberOfElementsOffset().wrapping_add(kOneByteSize) }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn NumberOfDeletedElementsOffset() -> i32 { Self::NumberOfElementsOffset().wrapping_add(kOneByteSize) }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn NumberOfDeletedElementsOffset() -> i32 { Self::NumberOfElementsOffset().wrapping_add(kOneByteSize) }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn NumberOfBucketsOffset() -> i32 { Self::NumberOfDeletedElementsOffset().wrapping_add(kOneByteSize) }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn NumberOfBucketsOffset() -> i32 { Self::NumberOfDeletedElementsOffset().wrapping_add(kOneByteSize) }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn NumberOfBucketsOffset() -> i32 { Self::NumberOfDeletedElementsOffset().wrapping_add(kOneByteSize) }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn PaddingOffset() -> i32 { Self::NumberOfBucketsOffset().wrapping_add(kOneByteSize) }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn PaddingOffset() -> i32 { Self::NumberOfBucketsOffset().wrapping_add(kOneByteSize) }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn PaddingOffset() -> i32 { Self::NumberOfBucketsOffset().wrapping_add(kOneByteSize) }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn PaddingSize() -> usize {
        RoundUp_4_i32(Self::PaddingOffset()).wrapping_sub(Self::PaddingOffset()) as usize
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn PaddingSize() -> usize {
        RoundUp_4_i32(Self::PaddingOffset()).wrapping_sub(Self::PaddingOffset()) as usize
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn PaddingSize() -> usize {
        RoundUp_4_i32(Self::PaddingOffset()).wrapping_sub(Self::PaddingOffset()) as usize
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn DataTableStartOffset() -> i32 { Self::PaddingOffset().wrapping_add(Self::PaddingSize() as i32) }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn DataTableStartOffset() -> i32 { Self::PaddingOffset().wrapping_add(Self::PaddingSize() as i32) }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn DataTableStartOffset() -> i32 { Self::PaddingOffset().wrapping_add(Self::PaddingSize() as i32) }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn DataTableSizeFor(capacity: i32) -> i32 {
        capacity.wrapping_mul(SmallOrderedHashMap::kEntrySize).wrapping_mul(kTaggedSize)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn DataTableSizeFor(capacity: i32) -> i32 {
        capacity.wrapping_mul(SmallOrderedHashSet::kEntrySize).wrapping_mul(kTaggedSize)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn DataTableSizeFor(capacity: i32) -> i32 {
        capacity.wrapping_mul(SmallOrderedNameDictionary::kEntrySize).wrapping_mul(kTaggedSize)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    // This is used for accessing the non |DataTable| part of the
    // structure.
    #[inline]
    pub unsafe fn getByte(this: *const Self, offset: i32, index: i32) -> u8 {
        HeapObject::ReadField_u8(
            &raw const (*this).base.base,
            offset.wrapping_add(index.wrapping_mul(kOneByteSize)) as usize,
        )
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn getByte(this: *const Self, offset: i32, index: i32) -> u8 {
        HeapObject::ReadField_u8(
            &raw const (*this).base.base,
            offset.wrapping_add(index.wrapping_mul(kOneByteSize)) as usize,
        )
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn getByte(this: *const Self, offset: i32, index: i32) -> u8 {
        HeapObject::ReadField_u8(
            &raw const (*this).base.base,
            offset.wrapping_add(index.wrapping_mul(kOneByteSize)) as usize,
        )
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn setByte(this: *mut Self, offset: i32, index: i32, value: u8) {
        HeapObject::WriteField_u8(
            &raw const (*this).base.base,
            offset.wrapping_add(index.wrapping_mul(kOneByteSize)) as usize,
            value,
        );
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn setByte(this: *mut Self, offset: i32, index: i32, value: u8) {
        HeapObject::WriteField_u8(
            &raw const (*this).base.base,
            offset.wrapping_add(index.wrapping_mul(kOneByteSize)) as usize,
            value,
        );
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn setByte(this: *mut Self, offset: i32, index: i32, value: u8) {
        HeapObject::WriteField_u8(
            &raw const (*this).base.base,
            offset.wrapping_add(index.wrapping_mul(kOneByteSize)) as usize,
            value,
        );
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn GetDataEntryOffset(this: *const Self, entry: i32, relative_index: i32) -> i32 {
        let offset_in_datatable: i32 = entry.wrapping_mul(SmallOrderedHashMap::kEntrySize).wrapping_mul(kTaggedSize);
        let offset_in_entry: i32 = relative_index.wrapping_mul(kTaggedSize);
        Self::DataTableStartOffset().wrapping_add(offset_in_datatable).wrapping_add(offset_in_entry)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn GetDataEntryOffset(this: *const Self, entry: i32, relative_index: i32) -> i32 {
        let offset_in_datatable: i32 = entry.wrapping_mul(SmallOrderedHashSet::kEntrySize).wrapping_mul(kTaggedSize);
        let offset_in_entry: i32 = relative_index.wrapping_mul(kTaggedSize);
        Self::DataTableStartOffset().wrapping_add(offset_in_datatable).wrapping_add(offset_in_entry)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn GetDataEntryOffset(this: *const Self, entry: i32, relative_index: i32) -> i32 {
        let offset_in_datatable: i32 =
            entry.wrapping_mul(SmallOrderedNameDictionary::kEntrySize).wrapping_mul(kTaggedSize);
        let offset_in_entry: i32 = relative_index.wrapping_mul(kTaggedSize);
        Self::DataTableStartOffset().wrapping_add(offset_in_datatable).wrapping_add(offset_in_entry)
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashMap {
    #[inline]
    pub unsafe fn UsedCapacity(this: *const Self) -> i32 {
        let used: i32 = Self::NumberOfElements(this).wrapping_add(Self::NumberOfDeletedElements(this));
        used
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedHashSet {
    #[inline]
    pub unsafe fn UsedCapacity(this: *const Self) -> i32 {
        let used: i32 = Self::NumberOfElements(this).wrapping_add(Self::NumberOfDeletedElements(this));
        used
    }
}

impl SmallOrderedHashTableImpl_SmallOrderedNameDictionary {
    #[inline]
    pub unsafe fn UsedCapacity(this: *const Self) -> i32 {
        let used: i32 = Self::NumberOfElements(this).wrapping_add(Self::NumberOfDeletedElements(this));
        used
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallOrderedHashSet {
    pub base: SmallOrderedHashTableImpl_SmallOrderedHashSet,
    pub number_of_elements_: u8,
    pub number_of_deleted_elements_: u8,
    pub number_of_buckets_: u8,
    pub padding_: [u8; 1],
    pub flexible_array_member_data_: [TaggedMember_Object; 0],
}

impl SmallOrderedHashSet {
    pub const kKeyIndex: i32 = 0;

    pub const kEntrySize: i32 = 1;

    pub const kPrefixSize: i32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallOrderedHashMap {
    pub base: SmallOrderedHashTableImpl_SmallOrderedHashMap,
    pub number_of_elements_: u8,
    pub number_of_deleted_elements_: u8,
    pub number_of_buckets_: u8,
    pub padding_: [u8; 1],
    pub flexible_array_member_data_: [TaggedMember_Object; 0],
}

impl SmallOrderedHashMap {
    pub const kKeyIndex: i32 = 0;

    pub const kValueIndex: i32 = 1;

    pub const kEntrySize: i32 = 2;

    pub const kPrefixSize: i32 = 0;
}

// TODO(gsathya): Rename this to OrderedHashTable, after we rename
// OrderedHashTable to LargeOrderedHashTable. Also set up a
// OrderedHashSetBase class as a base class for the two tables and use
// that instead of a HeapObject here.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableHandler_ed51 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableHandler_0c82 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedHashTableHandler_ec30 {
    pub _empty: u8,
}

impl OrderedHashTableHandler_ed51 {
    // TODO(gsathya): Move this to OrderedHashTable
    pub const OrderedHashTableMinSize: i32 = SmallOrderedHashTable::kGrowthHack << 1;
}

impl OrderedHashTableHandler_0c82 {
    pub const OrderedHashTableMinSize: i32 = SmallOrderedHashTable::kGrowthHack << 1;
}

impl OrderedHashTableHandler_ec30 {
    pub const OrderedHashTableMinSize: i32 = SmallOrderedHashTable::kGrowthHack << 1;
}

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
    pub base: OrderedHashTable_OrderedNameDictionary_3,
}

impl OrderedNameDictionary {
    pub const kValueOffset: i32 = 1;

    pub const kPropertyDetailsOffset: i32 = 2;

    pub const kPrefixSize: i32 = 1;

    #[inline]
    pub unsafe fn HashIndex() -> i32 { OrderedHashTable_OrderedNameDictionary_3::PrefixIndex() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OrderedNameDictionaryHandler {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SmallOrderedNameDictionary {
    pub base: SmallOrderedHashTableImpl_SmallOrderedNameDictionary,
    pub hash_: i32,
    pub padding_0_: [i8; 0],
    pub number_of_elements_: u8,
    pub number_of_deleted_elements_: u8,
    pub number_of_buckets_: u8,
    pub padding_1_: [u8; 1],
    pub flexible_array_member_data_: [TaggedMember_Object; 0],
}

impl SmallOrderedNameDictionary {
    pub const kKeyIndex: i32 = 0;

    pub const kValueIndex: i32 = 1;

    pub const kPropertyDetailsIndex: i32 = 2;

    pub const kEntrySize: i32 = 3;

    pub const kPrefixSize: i32 = 1;
}

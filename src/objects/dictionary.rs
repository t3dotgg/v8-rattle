// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/dictionary-inl.h, src/objects/dictionary.h

use crate::include::v8_source_location::SourceLocation;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::SafeHeapObjectSize;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::copies::lib::__optional::optional::optional_Tagged_Object;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{
    DirectHandle_GlobalDictionary, DirectHandle_Map, DirectHandle_Name, DirectHandle_NameDictionary,
    DirectHandle_NumberDictionary, DirectHandle_Object, DirectHandle_SimpleNameDictionary,
    DirectHandle_SimpleNumberDictionary, Handle_GlobalDictionary, Handle_NameDictionary, Handle_NumberDictionary,
    Handle_SimpleNameDictionary, Handle_SimpleNumberDictionary,
};
use crate::src::heap::factory_base::{FactoryBase_Factory, FactoryBase_LocalFactory};
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::bit_field_group::internal_BitFieldGroup_Flags_u32_fa82f;
use crate::src::objects::casting::{
    Cast_GlobalDictionary_fcb1, Cast_NameDictionary_f268, Cast_Name_Object_Tagged, Cast_NumberDictionary_8590,
    Cast_Number_Object_Tagged, Cast_PropertyCell_Object_Tagged, Cast_Smi_Object_Tagged, Cast_aa71, Cast_d8bd,
};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::fixed_array::TaggedArrayBase_FixedArray_Object;
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{
    HashTableBase, HashTable_83f8, HashTable_GlobalDictionary_a754, HashTable_NameDictionary_bcd9,
    HashTable_NumberDictionary_b611, HashTable_ae69,
};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{PropertyDetails, property_cell_type};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged_GlobalDictionary, Tagged_Name, Tagged_NameDictionary, Tagged_NumberDictionary, Tagged_Object,
    Tagged_PropertyCell, Tagged_SimpleNameDictionary, Tagged_SimpleNumberDictionary, Tagged_Smi, Tagged_TheHole,
};
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots, RootsTable};
use crate::src::utils::utils::ComputeSeededHash;

impl Dictionary_GlobalDictionary_84a6 {
    #[inline]
    pub unsafe fn ValueAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base.base,
            HashTable_GlobalDictionary_a754::EntryToIndex(entry)
                .wrapping_add(BaseNameDictionary_GlobalDictionary_1cb1::kEntryValueIndex) as u32,
        )
    }
}

impl Dictionary_NameDictionary_67b6 {
    #[inline]
    pub unsafe fn ValueAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base.base,
            HashTable_NameDictionary_bcd9::EntryToIndex(entry).wrapping_add(NameDictionary::kEntryValueIndex) as u32,
        )
    }
}

impl Dictionary_NumberDictionary_34b2 {
    #[inline]
    pub unsafe fn ValueAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base.base,
            HashTable_NumberDictionary_b611::EntryToIndex(entry).wrapping_add(NumberDictionary::kEntryValueIndex)
                as u32,
        )
    }
}

impl Dictionary_0d07 {
    #[inline]
    pub unsafe fn ValueAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base.base,
            HashTable_83f8::EntryToIndex(entry).wrapping_add(SimpleNameDictionary::kEntryValueIndex) as u32,
        )
    }
}

impl Dictionary_ffec {
    #[inline]
    pub unsafe fn ValueAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base.base,
            HashTable_ae69::EntryToIndex(entry).wrapping_add(SimpleNumberDictionary::kEntryValueIndex) as u32,
        )
    }
}

impl Dictionary_GlobalDictionary_84a6 {
    #[inline]
    pub unsafe fn TryValueAt(this: *mut Self, entry: InternalIndex) -> optional_Tagged_Object {
        // We can read length() in a non-atomic way since we are reading an
        // initialized object which is not pending allocation.
        if HashTable_GlobalDictionary_a754::EntryToIndex(entry)
            .wrapping_add(BaseNameDictionary_GlobalDictionary_1cb1::kEntryValueIndex) as u32
            >= *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*this).base.base.base.base.base,
            ))
        {
            return optional_Tagged_Object::new();
        }
        optional_Tagged_Object::new_Tagged_Object_0(Self::ValueAt(this, entry))
    }
}

impl Dictionary_NameDictionary_67b6 {
    #[inline]
    pub unsafe fn TryValueAt(this: *mut Self, entry: InternalIndex) -> optional_Tagged_Object {
        // We can read length() in a non-atomic way since we are reading an
        // initialized object which is not pending allocation.
        if HashTable_NameDictionary_bcd9::EntryToIndex(entry).wrapping_add(NameDictionary::kEntryValueIndex) as u32
            >= *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*this).base.base.base.base.base,
            ))
        {
            return optional_Tagged_Object::new();
        }
        optional_Tagged_Object::new_Tagged_Object_0(Self::ValueAt(this, entry))
    }
}

impl Dictionary_NumberDictionary_34b2 {
    #[inline]
    pub unsafe fn TryValueAt(this: *mut Self, entry: InternalIndex) -> optional_Tagged_Object {
        // We can read length() in a non-atomic way since we are reading an
        // initialized object which is not pending allocation.
        if HashTable_NumberDictionary_b611::EntryToIndex(entry).wrapping_add(NumberDictionary::kEntryValueIndex) as u32
            >= *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*this).base.base.base.base.base,
            ))
        {
            return optional_Tagged_Object::new();
        }
        optional_Tagged_Object::new_Tagged_Object_0(Self::ValueAt(this, entry))
    }
}

impl Dictionary_0d07 {
    #[inline]
    pub unsafe fn TryValueAt(this: *mut Self, entry: InternalIndex) -> optional_Tagged_Object {
        // We can read length() in a non-atomic way since we are reading an
        // initialized object which is not pending allocation.
        if HashTable_83f8::EntryToIndex(entry).wrapping_add(SimpleNameDictionary::kEntryValueIndex) as u32
            >= *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*this).base.base.base.base.base,
            ))
        {
            return optional_Tagged_Object::new();
        }
        optional_Tagged_Object::new_Tagged_Object_0(Self::ValueAt(this, entry))
    }
}

impl Dictionary_ffec {
    #[inline]
    pub unsafe fn TryValueAt(this: *mut Self, entry: InternalIndex) -> optional_Tagged_Object {
        // We can read length() in a non-atomic way since we are reading an
        // initialized object which is not pending allocation.
        if HashTable_ae69::EntryToIndex(entry).wrapping_add(SimpleNumberDictionary::kEntryValueIndex) as u32
            >= *SafeHeapObjectSize::base_value_a903e(&mut FixedArrayBase::ulength(
                &raw const (*this).base.base.base.base.base,
            ))
        {
            return optional_Tagged_Object::new();
        }
        optional_Tagged_Object::new_Tagged_Object_0(Self::ValueAt(this, entry))
    }
}

impl Dictionary_GlobalDictionary_84a6 {
    #[inline]
    pub unsafe fn ValueAtPut(
        this: *mut Self,
        entry: InternalIndex,
        value: Tagged_Object,
        write_barrier_mode: WriteBarrierMode,
    ) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base.base,
            HashTable_GlobalDictionary_a754::EntryToIndex(entry)
                .wrapping_add(BaseNameDictionary_GlobalDictionary_1cb1::kEntryValueIndex) as u32,
            value,
            write_barrier_mode,
        );
    }
}

impl Dictionary_NameDictionary_67b6 {
    #[inline]
    pub unsafe fn ValueAtPut(
        this: *mut Self,
        entry: InternalIndex,
        value: Tagged_Object,
        write_barrier_mode: WriteBarrierMode,
    ) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base.base,
            HashTable_NameDictionary_bcd9::EntryToIndex(entry).wrapping_add(NameDictionary::kEntryValueIndex) as u32,
            value,
            write_barrier_mode,
        );
    }
}

impl Dictionary_NumberDictionary_34b2 {
    #[inline]
    pub unsafe fn ValueAtPut(
        this: *mut Self,
        entry: InternalIndex,
        value: Tagged_Object,
        write_barrier_mode: WriteBarrierMode,
    ) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base.base,
            HashTable_NumberDictionary_b611::EntryToIndex(entry).wrapping_add(NumberDictionary::kEntryValueIndex)
                as u32,
            value,
            write_barrier_mode,
        );
    }
}

impl Dictionary_0d07 {
    #[inline]
    pub unsafe fn ValueAtPut(
        this: *mut Self,
        entry: InternalIndex,
        value: Tagged_Object,
        write_barrier_mode: WriteBarrierMode,
    ) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base.base,
            HashTable_83f8::EntryToIndex(entry).wrapping_add(SimpleNameDictionary::kEntryValueIndex) as u32,
            value,
            write_barrier_mode,
        );
    }
}

impl Dictionary_ffec {
    #[inline]
    pub unsafe fn ValueAtPut(
        this: *mut Self,
        entry: InternalIndex,
        value: Tagged_Object,
        write_barrier_mode: WriteBarrierMode,
    ) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base.base,
            HashTable_ae69::EntryToIndex(entry).wrapping_add(SimpleNumberDictionary::kEntryValueIndex) as u32,
            value,
            write_barrier_mode,
        );
    }
}

impl Dictionary_GlobalDictionary_84a6 {
    #[inline]
    pub unsafe fn DetailsAt(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        GlobalDictionaryShape::DetailsAt_GlobalDictionary(
            Cast_GlobalDictionary_fcb1(this, SourceLocation::CurrentIfDebug()),
            entry,
        )
    }
}

impl Dictionary_NameDictionary_67b6 {
    #[inline]
    pub unsafe fn DetailsAt(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        BaseDictionaryShape_DirectHandle_Name::DetailsAt_NameDictionary(
            Cast_NameDictionary_f268(this, SourceLocation::CurrentIfDebug()),
            entry,
        )
    }
}

impl Dictionary_NumberDictionary_34b2 {
    #[inline]
    pub unsafe fn DetailsAt(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        BaseDictionaryShape_u32::DetailsAt_NumberDictionary(
            Cast_NumberDictionary_8590(this, SourceLocation::CurrentIfDebug()),
            entry,
        )
    }
}

impl Dictionary_0d07 {
    #[inline]
    pub unsafe fn DetailsAt(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        SimpleNameDictionaryShape::DetailsAt_SimpleNameDictionary(
            Cast_d8bd(this, SourceLocation::CurrentIfDebug()),
            entry,
        )
    }
}

impl Dictionary_ffec {
    #[inline]
    pub unsafe fn DetailsAt(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        SimpleNumberDictionaryShape::DetailsAt_SimpleNumberDictionary(
            Cast_aa71(this, SourceLocation::CurrentIfDebug()),
            entry,
        )
    }
}

impl Dictionary_GlobalDictionary_84a6 {
    #[inline]
    pub unsafe fn DetailsAtPut(this: *mut Self, entry: InternalIndex, value: PropertyDetails) {
        GlobalDictionaryShape::DetailsAtPut_GlobalDictionary(
            Cast_GlobalDictionary_fcb1(this, SourceLocation::CurrentIfDebug()),
            entry,
            value,
        );
    }
}

impl Dictionary_NameDictionary_67b6 {
    #[inline]
    pub unsafe fn DetailsAtPut(this: *mut Self, entry: InternalIndex, value: PropertyDetails) {
        BaseDictionaryShape_DirectHandle_Name::DetailsAtPut_NameDictionary(
            Cast_NameDictionary_f268(this, SourceLocation::CurrentIfDebug()),
            entry,
            value,
        );
    }
}

impl Dictionary_NumberDictionary_34b2 {
    #[inline]
    pub unsafe fn DetailsAtPut(this: *mut Self, entry: InternalIndex, value: PropertyDetails) {
        BaseDictionaryShape_u32::DetailsAtPut_NumberDictionary(
            Cast_NumberDictionary_8590(this, SourceLocation::CurrentIfDebug()),
            entry,
            value,
        );
    }
}

impl Dictionary_0d07 {
    #[inline]
    pub unsafe fn DetailsAtPut(this: *mut Self, entry: InternalIndex, value: PropertyDetails) {
        SimpleNameDictionaryShape::DetailsAtPut_SimpleNameDictionary(
            Cast_d8bd(this, SourceLocation::CurrentIfDebug()),
            entry,
            value,
        );
    }
}

impl Dictionary_ffec {
    #[inline]
    pub unsafe fn DetailsAtPut(this: *mut Self, entry: InternalIndex, value: PropertyDetails) {
        SimpleNumberDictionaryShape::DetailsAtPut_SimpleNumberDictionary(
            Cast_aa71(this, SourceLocation::CurrentIfDebug()),
            entry,
            value,
        );
    }
}

impl BaseNameDictionary_GlobalDictionary_1cb1 {
    #[inline]
    pub unsafe fn set_next_enumeration_index(this: *mut Self, index: i32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base.base.base.base,
            Self::kNextEnumerationIndexIndex as u32,
            Smi::FromInt(index),
        );
    }
}

impl BaseNameDictionary_NameDictionary_b017 {
    #[inline]
    pub unsafe fn set_next_enumeration_index(this: *mut Self, index: i32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base.base.base.base,
            Self::kNextEnumerationIndexIndex as u32,
            Smi::FromInt(index),
        );
    }
}

impl BaseNameDictionary_GlobalDictionary_1cb1 {
    #[inline]
    pub unsafe fn next_enumeration_index(this: *mut Self) -> i32 {
        Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base.base.base,
            Self::kNextEnumerationIndexIndex as u32,
        ))
    }
}

impl BaseNameDictionary_NameDictionary_b017 {
    #[inline]
    pub unsafe fn next_enumeration_index(this: *mut Self) -> i32 {
        Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base.base.base,
            Self::kNextEnumerationIndexIndex as u32,
        ))
    }
}

impl BaseNameDictionary_GlobalDictionary_1cb1 {
    #[inline]
    pub unsafe fn SetHash(this: *mut Self, hash: i32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base.base.base.base,
            Self::kObjectHashIndex as u32,
            Smi::FromInt(hash),
        );
    }
}

impl BaseNameDictionary_NameDictionary_b017 {
    #[inline]
    pub unsafe fn SetHash(this: *mut Self, hash: i32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base.base.base.base,
            Self::kObjectHashIndex as u32,
            Smi::FromInt(hash),
        );
    }
}

impl BaseNameDictionary_GlobalDictionary_1cb1 {
    #[inline]
    pub unsafe fn Hash(this: *const Self) -> i32 {
        let hash_obj = TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base.base.base,
            Self::kObjectHashIndex as u32,
        );
        let hash = Smi::ToInt(hash_obj);
        hash
    }
}

impl BaseNameDictionary_NameDictionary_b017 {
    #[inline]
    pub unsafe fn Hash(this: *const Self) -> i32 {
        let hash_obj = TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base.base.base,
            Self::kObjectHashIndex as u32,
        );
        let hash = Smi::ToInt(hash_obj);
        hash
    }
}

impl NumberDictionary {
    #[inline]
    pub unsafe fn requires_slow_elements(this: *mut Self) -> bool {
        let max_index_object = TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base.base.base,
            Self::kMaxNumberKeyIndex as u32,
        );
        if !HeapObject::IsSmi_Object(max_index_object) {
            return false;
        }
        0 != (Smi::ToUInt(max_index_object) & Self::kRequiresSlowElementsMask as u32)
    }

    #[inline]
    pub unsafe fn max_number_key(this: *mut Self) -> u32 {
        let max_index_object = TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base.base.base,
            Self::kMaxNumberKeyIndex as u32,
        );
        if !HeapObject::IsSmi_Object(max_index_object) {
            return 0;
        }
        let value = Smi::ToUInt(max_index_object);
        value.wrapping_shr(Self::kRequiresSlowElementsTagSize as u32)
    }

    #[inline]
    pub unsafe fn set_requires_slow_elements(this: *mut Self) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base.base.base.base,
            Self::kMaxNumberKeyIndex as u32,
            Smi::FromInt(Self::kRequiresSlowElementsMask),
        );
    }
}

impl Dictionary_GlobalDictionary_84a6 {
    #[inline]
    pub unsafe fn ClearEntry(this: *mut Self, entry: InternalIndex) {
        let no_gc = DisallowGarbageCollection::new();
        let the_hole = Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().the_hole_value().base.base.base);
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        GlobalDictionary::SetEntry_WriteBarrierMode(
            Cast_GlobalDictionary_fcb1(this, SourceLocation::CurrentIfDebug()).op_arrow(),
            entry,
            the_hole,
            the_hole,
            details,
            SKIP_WRITE_BARRIER,
            no_gc,
        );
    }
}

impl Dictionary_NameDictionary_67b6 {
    #[inline]
    pub unsafe fn ClearEntry(this: *mut Self, entry: InternalIndex) {
        let no_gc = DisallowGarbageCollection::new();
        let the_hole = Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().the_hole_value().base.base.base);
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        Self::SetEntry_WriteBarrierMode(
            &raw mut (*Cast_NameDictionary_f268(this, SourceLocation::CurrentIfDebug()).op_arrow()).base.base,
            entry,
            the_hole,
            the_hole,
            details,
            SKIP_WRITE_BARRIER,
            no_gc,
        );
    }
}

impl Dictionary_NumberDictionary_34b2 {
    #[inline]
    pub unsafe fn ClearEntry(this: *mut Self, entry: InternalIndex) {
        let no_gc = DisallowGarbageCollection::new();
        let the_hole = Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().the_hole_value().base.base.base);
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        Self::SetEntry_WriteBarrierMode(
            Cast_NumberDictionary_8590(this, SourceLocation::CurrentIfDebug()).op_arrow() as *mut Self,
            entry,
            the_hole,
            the_hole,
            details,
            SKIP_WRITE_BARRIER,
            no_gc,
        );
    }
}

impl Dictionary_0d07 {
    #[inline]
    pub unsafe fn ClearEntry(this: *mut Self, entry: InternalIndex) {
        let no_gc = DisallowGarbageCollection::new();
        let the_hole = Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().the_hole_value().base.base.base);
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        Self::SetEntry_WriteBarrierMode(
            Cast_d8bd(this, SourceLocation::CurrentIfDebug()).op_arrow() as *mut Self,
            entry,
            the_hole,
            the_hole,
            details,
            SKIP_WRITE_BARRIER,
            no_gc,
        );
    }
}

impl Dictionary_ffec {
    #[inline]
    pub unsafe fn ClearEntry(this: *mut Self, entry: InternalIndex) {
        let no_gc = DisallowGarbageCollection::new();
        let the_hole = Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().the_hole_value().base.base.base);
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        Self::SetEntry_WriteBarrierMode(
            Cast_aa71(this, SourceLocation::CurrentIfDebug()).op_arrow() as *mut Self,
            entry,
            the_hole,
            the_hole,
            details,
            SKIP_WRITE_BARRIER,
            no_gc,
        );
    }
}

impl Dictionary_GlobalDictionary_84a6 {
    #[inline]
    pub unsafe fn SetEntry(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
    ) {
        let no_gc = DisallowGarbageCollection::new();
        let mut write_barrier_scope = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(
            &raw mut write_barrier_scope,
            &raw mut (*this).base.base.base.base.base.base,
            no_gc,
        );
        let _write_barrier_scope = rt::guard(&raw mut write_barrier_scope);
        GlobalDictionary::SetEntry_WriteBarrierMode(
            Cast_GlobalDictionary_fcb1(this, SourceLocation::CurrentIfDebug()).op_arrow(),
            entry,
            key,
            value,
            details,
            WriteBarrierModeScope::op_deref(&raw mut write_barrier_scope),
            no_gc,
        );
    }
}

impl Dictionary_NameDictionary_67b6 {
    #[inline]
    pub unsafe fn SetEntry(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
    ) {
        let no_gc = DisallowGarbageCollection::new();
        let mut write_barrier_scope = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(
            &raw mut write_barrier_scope,
            &raw mut (*this).base.base.base.base.base.base,
            no_gc,
        );
        let _write_barrier_scope = rt::guard(&raw mut write_barrier_scope);
        Self::SetEntry_WriteBarrierMode(
            &raw mut (*Cast_NameDictionary_f268(this, SourceLocation::CurrentIfDebug()).op_arrow()).base.base,
            entry,
            key,
            value,
            details,
            WriteBarrierModeScope::op_deref(&raw mut write_barrier_scope),
            no_gc,
        );
    }
}

impl Dictionary_NumberDictionary_34b2 {
    #[inline]
    pub unsafe fn SetEntry(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
    ) {
        let no_gc = DisallowGarbageCollection::new();
        let mut write_barrier_scope = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(
            &raw mut write_barrier_scope,
            &raw mut (*this).base.base.base.base.base.base,
            no_gc,
        );
        let _write_barrier_scope = rt::guard(&raw mut write_barrier_scope);
        Self::SetEntry_WriteBarrierMode(
            Cast_NumberDictionary_8590(this, SourceLocation::CurrentIfDebug()).op_arrow() as *mut Self,
            entry,
            key,
            value,
            details,
            WriteBarrierModeScope::op_deref(&raw mut write_barrier_scope),
            no_gc,
        );
    }
}

impl Dictionary_0d07 {
    #[inline]
    pub unsafe fn SetEntry(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
    ) {
        let no_gc = DisallowGarbageCollection::new();
        let mut write_barrier_scope = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(
            &raw mut write_barrier_scope,
            &raw mut (*this).base.base.base.base.base.base,
            no_gc,
        );
        let _write_barrier_scope = rt::guard(&raw mut write_barrier_scope);
        Self::SetEntry_WriteBarrierMode(
            Cast_d8bd(this, SourceLocation::CurrentIfDebug()).op_arrow() as *mut Self,
            entry,
            key,
            value,
            details,
            WriteBarrierModeScope::op_deref(&raw mut write_barrier_scope),
            no_gc,
        );
    }
}

impl Dictionary_ffec {
    #[inline]
    pub unsafe fn SetEntry(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
    ) {
        let no_gc = DisallowGarbageCollection::new();
        let mut write_barrier_scope = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(
            &raw mut write_barrier_scope,
            &raw mut (*this).base.base.base.base.base.base,
            no_gc,
        );
        let _write_barrier_scope = rt::guard(&raw mut write_barrier_scope);
        Self::SetEntry_WriteBarrierMode(
            Cast_aa71(this, SourceLocation::CurrentIfDebug()).op_arrow() as *mut Self,
            entry,
            key,
            value,
            details,
            WriteBarrierModeScope::op_deref(&raw mut write_barrier_scope),
            no_gc,
        );
    }
}

impl Dictionary_GlobalDictionary_84a6 {
    #[inline]
    pub unsafe fn SetEntry_WriteBarrierMode(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
        mode: WriteBarrierMode,
        no_gc: DisallowGarbageCollection,
    ) {
        let index = HashTable_GlobalDictionary_a754::EntryToIndex(entry);
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base.base,
            index.wrapping_add(HashTable_GlobalDictionary_a754::kEntryKeyIndex) as u32,
            key,
            mode,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base.base,
            index.wrapping_add(BaseNameDictionary_GlobalDictionary_1cb1::kEntryValueIndex) as u32,
            value,
            mode,
        );
        if BaseDictionaryShape_DirectHandle_Name::kHasDetails {
            Self::DetailsAtPut(this, entry, details);
        }
    }
}

impl Dictionary_NameDictionary_67b6 {
    #[inline]
    pub unsafe fn SetEntry_WriteBarrierMode(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
        mode: WriteBarrierMode,
        no_gc: DisallowGarbageCollection,
    ) {
        let index = HashTable_NameDictionary_bcd9::EntryToIndex(entry);
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base.base,
            index.wrapping_add(HashTable_NameDictionary_bcd9::kEntryKeyIndex) as u32,
            key,
            mode,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base.base,
            index.wrapping_add(NameDictionary::kEntryValueIndex) as u32,
            value,
            mode,
        );
        if BaseDictionaryShape_DirectHandle_Name::kHasDetails {
            Self::DetailsAtPut(this, entry, details);
        }
    }
}

impl Dictionary_NumberDictionary_34b2 {
    #[inline]
    pub unsafe fn SetEntry_WriteBarrierMode(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
        mode: WriteBarrierMode,
        no_gc: DisallowGarbageCollection,
    ) {
        let index = HashTable_NumberDictionary_b611::EntryToIndex(entry);
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base.base,
            index.wrapping_add(HashTable_NumberDictionary_b611::kEntryKeyIndex) as u32,
            key,
            mode,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base.base,
            index.wrapping_add(NumberDictionary::kEntryValueIndex) as u32,
            value,
            mode,
        );
        if BaseDictionaryShape_u32::kHasDetails {
            Self::DetailsAtPut(this, entry, details);
        }
    }
}

impl Dictionary_0d07 {
    #[inline]
    pub unsafe fn SetEntry_WriteBarrierMode(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
        mode: WriteBarrierMode,
        no_gc: DisallowGarbageCollection,
    ) {
        let index = HashTable_83f8::EntryToIndex(entry);
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base.base,
            index.wrapping_add(HashTable_83f8::kEntryKeyIndex) as u32,
            key,
            mode,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base.base,
            index.wrapping_add(SimpleNameDictionary::kEntryValueIndex) as u32,
            value,
            mode,
        );
        if SimpleNameDictionaryShape::kHasDetails {
            Self::DetailsAtPut(this, entry, details);
        }
    }
}

impl Dictionary_ffec {
    #[inline]
    pub unsafe fn SetEntry_WriteBarrierMode(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
        mode: WriteBarrierMode,
        no_gc: DisallowGarbageCollection,
    ) {
        let index = HashTable_ae69::EntryToIndex(entry);
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base.base,
            index.wrapping_add(HashTable_ae69::kEntryKeyIndex) as u32,
            key,
            mode,
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base.base,
            index.wrapping_add(SimpleNumberDictionary::kEntryValueIndex) as u32,
            value,
            mode,
        );
        if SimpleNumberDictionaryShape::kHasDetails {
            Self::DetailsAtPut(this, entry, details);
        }
    }
}

impl Dictionary_GlobalDictionary_84a6 {
    #[inline]
    pub unsafe fn RawFieldOfValueAt(this: *mut Self, entry: InternalIndex) -> CompressedObjectSlot {
        TaggedArrayBase_FixedArray_Object::RawFieldOfElementAt(
            &raw const (*this).base.base.base.base,
            HashTable_GlobalDictionary_a754::EntryToIndex(entry)
                .wrapping_add(BaseNameDictionary_GlobalDictionary_1cb1::kEntryValueIndex) as u32,
        )
    }
}

impl Dictionary_NameDictionary_67b6 {
    #[inline]
    pub unsafe fn RawFieldOfValueAt(this: *mut Self, entry: InternalIndex) -> CompressedObjectSlot {
        TaggedArrayBase_FixedArray_Object::RawFieldOfElementAt(
            &raw const (*this).base.base.base.base,
            HashTable_NameDictionary_bcd9::EntryToIndex(entry).wrapping_add(NameDictionary::kEntryValueIndex) as u32,
        )
    }
}

impl Dictionary_NumberDictionary_34b2 {
    #[inline]
    pub unsafe fn RawFieldOfValueAt(this: *mut Self, entry: InternalIndex) -> CompressedObjectSlot {
        TaggedArrayBase_FixedArray_Object::RawFieldOfElementAt(
            &raw const (*this).base.base.base.base,
            HashTable_NumberDictionary_b611::EntryToIndex(entry).wrapping_add(NumberDictionary::kEntryValueIndex)
                as u32,
        )
    }
}

impl Dictionary_0d07 {
    #[inline]
    pub unsafe fn RawFieldOfValueAt(this: *mut Self, entry: InternalIndex) -> CompressedObjectSlot {
        TaggedArrayBase_FixedArray_Object::RawFieldOfElementAt(
            &raw const (*this).base.base.base.base,
            HashTable_83f8::EntryToIndex(entry).wrapping_add(SimpleNameDictionary::kEntryValueIndex) as u32,
        )
    }
}

impl Dictionary_ffec {
    #[inline]
    pub unsafe fn RawFieldOfValueAt(this: *mut Self, entry: InternalIndex) -> CompressedObjectSlot {
        TaggedArrayBase_FixedArray_Object::RawFieldOfElementAt(
            &raw const (*this).base.base.base.base,
            HashTable_ae69::EntryToIndex(entry).wrapping_add(SimpleNumberDictionary::kEntryValueIndex) as u32,
        )
    }
}

impl BaseDictionaryShape_u32 {
    #[inline]
    pub unsafe fn DetailsAt_NumberDictionary(dict: Tagged_NumberDictionary, entry: InternalIndex) -> PropertyDetails {
        PropertyDetails::new_Tagged_Smi(Cast_Smi_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                &raw const (*dict.op_arrow()).base.base.base.base.base,
                HashTable_NumberDictionary_b611::EntryToIndex(entry).wrapping_add(NumberDictionary::kEntryDetailsIndex)
                    as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl BaseDictionaryShape_DirectHandle_Name {
    #[inline]
    pub unsafe fn DetailsAt_NameDictionary(dict: Tagged_NameDictionary, entry: InternalIndex) -> PropertyDetails {
        PropertyDetails::new_Tagged_Smi(Cast_Smi_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                &raw const (*dict.op_arrow()).base.base.base.base.base.base,
                HashTable_NameDictionary_bcd9::EntryToIndex(entry).wrapping_add(NameDictionary::kEntryDetailsIndex)
                    as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }
}

impl BaseDictionaryShape_u32 {
    #[inline]
    pub unsafe fn DetailsAtPut_NumberDictionary(
        dict: Tagged_NumberDictionary,
        entry: InternalIndex,
        value: PropertyDetails,
    ) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*dict.op_arrow()).base.base.base.base.base,
            HashTable_NumberDictionary_b611::EntryToIndex(entry).wrapping_add(NumberDictionary::kEntryDetailsIndex)
                as u32,
            value.AsSmi(),
        );
    }
}

impl BaseDictionaryShape_DirectHandle_Name {
    #[inline]
    pub unsafe fn DetailsAtPut_NameDictionary(
        dict: Tagged_NameDictionary,
        entry: InternalIndex,
        value: PropertyDetails,
    ) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*dict.op_arrow()).base.base.base.base.base.base,
            HashTable_NameDictionary_bcd9::EntryToIndex(entry).wrapping_add(NameDictionary::kEntryDetailsIndex) as u32,
            value.AsSmi(),
        );
    }
}

impl GlobalDictionaryShape {
    #[inline]
    pub unsafe fn Unwrap(object: Tagged_Object) -> Tagged_Object {
        Tagged_Object::new_TaggedImpl_1_usize(
            PropertyCell::name(Cast_PropertyCell_Object_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow())
                .base
                .base,
        )
    }
}

impl GlobalDictionary {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle_Map {
        DirectHandle_Map::new_ReadOnly_Map(RootsTable::global_dictionary_map(roots))
    }
}

impl NameDictionary {
    #[inline]
    pub unsafe fn NameAt(this: *mut Self, entry: InternalIndex) -> Tagged_Name {
        Cast_Name_Object_Tagged(
            HashTable_NameDictionary_bcd9::KeyAt(&raw mut (*this).base.base.base, entry),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle_Map {
        DirectHandle_Map::new_ReadOnly_Map(RootsTable::name_dictionary_map(roots))
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> NameDictionary_Flags {
        NameDictionary_Flags::new(Smi::ToInt(TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base.base.base.base,
            Self::kFlagsIndex as u32,
        )) as u32)
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, flags: NameDictionary_Flags) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base.base.base.base.base,
            Self::kFlagsIndex as u32,
            Smi::FromInt(flags.base.value() as i32),
        );
    }

    #[inline]
    pub unsafe fn set_may_have_interesting_properties(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).base.with_BitField_bool_0_1(value));
    }
}

impl GlobalDictionary {
    #[inline]
    pub unsafe fn CellAt(this: *mut Self, entry: InternalIndex) -> Tagged_PropertyCell {
        Cast_PropertyCell_Object_Tagged(
            HashTable_GlobalDictionary_a754::KeyAt(&raw mut (*this).base.base.base, entry),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn NameAt(this: *mut Self, entry: InternalIndex) -> Tagged_Name {
        PropertyCell::name(Self::CellAt(this, entry).op_arrow())
    }

    #[inline]
    pub unsafe fn ValueAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        PropertyCell::value(Self::CellAt(this, entry).op_arrow())
    }

    #[inline]
    pub unsafe fn SetEntry(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
    ) {
        let no_gc = DisallowGarbageCollection::new();
        Self::SetEntry_WriteBarrierMode(this, entry, key, value, details, UPDATE_WRITE_BARRIER, no_gc);
    }

    #[inline]
    pub unsafe fn SetEntry_WriteBarrierMode(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
        mode: WriteBarrierMode,
        no_gc: DisallowGarbageCollection,
    ) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base.base.base.base,
            HashTable_GlobalDictionary_a754::EntryToIndex(entry)
                .wrapping_add(HashTable_GlobalDictionary_a754::kEntryKeyIndex) as u32,
            value,
            mode,
        );
        Dictionary_GlobalDictionary_84a6::DetailsAtPut(&raw mut (*this).base.base, entry, details);
    }

    #[inline]
    pub unsafe fn ClearEntry(this: *mut Self, entry: InternalIndex) {
        let the_hole = Tagged_TheHole::new_ReadOnly_TheHole(GetReadOnlyRoots().the_hole_value());
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base.base.base.base,
            HashTable_GlobalDictionary_a754::EntryToIndex(entry)
                .wrapping_add(HashTable_GlobalDictionary_a754::kEntryKeyIndex) as u32,
            Tagged_Object::new_TaggedImpl_1_usize(the_hole.base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn ValueAtPut(this: *mut Self, entry: InternalIndex, value: Tagged_Object) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base.base.base.base.base,
            HashTable_GlobalDictionary_a754::EntryToIndex(entry) as u32,
            value,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
}

impl NumberDictionaryBaseShape {
    #[inline]
    pub unsafe fn IsMatch(key: u32, other: Tagged_Object) -> bool {
        key == rt::f64_to_u32(Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
            other,
            SourceLocation::CurrentIfDebug(),
        )))
    }

    #[inline]
    pub unsafe fn Hash(roots: ReadOnlyRoots, key: u32) -> u32 {
        ComputeSeededHash(key, HashSeed::new_ReadOnlyRoots(roots).seed())
    }

    #[inline]
    pub unsafe fn HashForObject(roots: ReadOnlyRoots, other: Tagged_Object) -> u32 {
        ComputeSeededHash(
            rt::f64_to_u32(Object::NumberValue_Tagged_Number(Cast_Number_Object_Tagged(
                other,
                SourceLocation::CurrentIfDebug(),
            ))),
            HashSeed::new_ReadOnlyRoots(roots).seed(),
        )
    }

    #[inline]
    pub unsafe fn AsHandle(isolate: *mut Isolate, key: u32) -> DirectHandle_Object {
        DirectHandle_Object::new_Number(FactoryBase_Factory::NewNumberFromUint_0(
            Isolate::factory(isolate) as *mut FactoryBase_Factory,
            key,
        ))
    }

    #[inline]
    pub unsafe fn AsHandle_LocalIsolate_ptr(isolate: *mut LocalIsolate, key: u32) -> DirectHandle_Object {
        DirectHandle_Object::new_Number(FactoryBase_LocalFactory::NewNumberFromUint_1(
            LocalIsolate::factory(isolate) as *mut FactoryBase_LocalFactory,
            key,
        ))
    }
}

impl NumberDictionary {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle_Map {
        DirectHandle_Map::new_ReadOnly_Map(RootsTable::number_dictionary_map(roots))
    }
}

impl SimpleNameDictionary {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle_Map {
        DirectHandle_Map::new_ReadOnly_Map(RootsTable::simple_name_dictionary_map(roots))
    }
}

impl SimpleNumberDictionary {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle_Map {
        DirectHandle_Map::new_ReadOnly_Map(RootsTable::simple_number_dictionary_map(roots))
    }
}

impl BaseNameDictionaryShape {
    #[inline]
    pub unsafe fn IsMatch(key: DirectHandle_Name, other: Tagged_Object) -> bool {
        key.op_deref().base.base.op_eq_1_usize(other.base)
    }

    #[inline]
    pub unsafe fn Hash(roots: ReadOnlyRoots, key: DirectHandle_Name) -> u32 {
        Name::hash(key.op_arrow().op_arrow().op_arrow())
    }

    #[inline]
    pub unsafe fn HashForObject(roots: ReadOnlyRoots, other: Tagged_Object) -> u32 {
        Name::hash(Cast_Name_Object_Tagged(other, SourceLocation::CurrentIfDebug()).op_arrow())
    }
}

impl GlobalDictionaryShape {
    #[inline]
    pub unsafe fn IsMatch(key: DirectHandle_Name, other: Tagged_Object) -> bool {
        key.op_deref().base.base.op_eq_1_usize(
            PropertyCell::name(Cast_PropertyCell_Object_Tagged(other, SourceLocation::CurrentIfDebug()).op_arrow())
                .base
                .base,
        )
    }

    #[inline]
    pub unsafe fn HashForObject(roots: ReadOnlyRoots, other: Tagged_Object) -> u32 {
        Name::hash(
            PropertyCell::name(Cast_PropertyCell_Object_Tagged(other, SourceLocation::CurrentIfDebug()).op_arrow())
                .op_arrow(),
        )
    }
}

impl BaseNameDictionaryShape {
    #[inline]
    pub unsafe fn AsHandle(isolate: *mut Isolate, key: DirectHandle_Name) -> DirectHandle_Object {
        DirectHandle_Object::new_Name_DirectHandle_Name(key)
    }

    #[inline]
    pub unsafe fn AsHandle_LocalIsolate_ptr(isolate: *mut LocalIsolate, key: DirectHandle_Name) -> DirectHandle_Object {
        DirectHandle_Object::new_Name_DirectHandle_Name(key)
    }
}

impl GlobalDictionaryShape {
    #[inline]
    pub unsafe fn DetailsAt_GlobalDictionary(dict: Tagged_GlobalDictionary, entry: InternalIndex) -> PropertyDetails {
        PropertyCell::property_details(GlobalDictionary::CellAt(dict.op_arrow(), entry).op_arrow())
    }

    #[inline]
    pub unsafe fn DetailsAtPut_GlobalDictionary(
        dict: Tagged_GlobalDictionary,
        entry: InternalIndex,
        value: PropertyDetails,
    ) {
        PropertyCell::UpdatePropertyDetailsExceptCellType(
            GlobalDictionary::CellAt(dict.op_arrow(), entry).op_arrow(),
            value,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dictionary_GlobalDictionary_84a6 {
    pub base: HashTable_GlobalDictionary_a754,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dictionary_NameDictionary_67b6 {
    pub base: HashTable_NameDictionary_bcd9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dictionary_NumberDictionary_34b2 {
    pub base: HashTable_NumberDictionary_b611,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dictionary_0d07 {
    pub base: HashTable_83f8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dictionary_ffec {
    pub base: HashTable_ae69,
}

impl Dictionary_GlobalDictionary_84a6 {
    pub const kIsOrderedDictionaryType: bool = false;
}

impl Dictionary_NameDictionary_67b6 {
    pub const kIsOrderedDictionaryType: bool = false;
}

impl Dictionary_NumberDictionary_34b2 {
    pub const kIsOrderedDictionaryType: bool = false;
}

impl Dictionary_GlobalDictionary_84a6 {
    // Attempt to shrink the dictionary after deletion of key.
    #[inline]
    pub unsafe fn Shrink_DirectHandle(
        isolate: *mut Isolate,
        dictionary: DirectHandle_GlobalDictionary,
    ) -> DirectHandle_GlobalDictionary {
        HashTable_GlobalDictionary_a754::Shrink_DirectHandle(isolate, dictionary, 0)
    }

    #[inline]
    pub unsafe fn Shrink_Handle(isolate: *mut Isolate, dictionary: Handle_GlobalDictionary) -> Handle_GlobalDictionary {
        HashTable_GlobalDictionary_a754::Shrink_Handle(isolate, dictionary, 0)
    }
}

impl Dictionary_NameDictionary_67b6 {
    #[inline]
    pub unsafe fn Shrink_DirectHandle(
        isolate: *mut Isolate,
        dictionary: DirectHandle_NameDictionary,
    ) -> DirectHandle_NameDictionary {
        HashTable_NameDictionary_bcd9::Shrink_DirectHandle(isolate, dictionary, 0)
    }

    #[inline]
    pub unsafe fn Shrink_Handle(isolate: *mut Isolate, dictionary: Handle_NameDictionary) -> Handle_NameDictionary {
        HashTable_NameDictionary_bcd9::Shrink_Handle(isolate, dictionary, 0)
    }
}

impl Dictionary_NumberDictionary_34b2 {
    #[inline]
    pub unsafe fn Shrink_DirectHandle(
        isolate: *mut Isolate,
        dictionary: DirectHandle_NumberDictionary,
    ) -> DirectHandle_NumberDictionary {
        HashTable_NumberDictionary_b611::Shrink_DirectHandle(isolate, dictionary, 0)
    }

    #[inline]
    pub unsafe fn Shrink_Handle(isolate: *mut Isolate, dictionary: Handle_NumberDictionary) -> Handle_NumberDictionary {
        HashTable_NumberDictionary_b611::Shrink_Handle(isolate, dictionary, 0)
    }
}

impl Dictionary_0d07 {
    #[inline]
    pub unsafe fn Shrink_DirectHandle(
        isolate: *mut Isolate,
        dictionary: DirectHandle_SimpleNameDictionary,
    ) -> DirectHandle_SimpleNameDictionary {
        HashTable_83f8::Shrink_DirectHandle(isolate, dictionary, 0)
    }

    #[inline]
    pub unsafe fn Shrink_Handle(
        isolate: *mut Isolate,
        dictionary: Handle_SimpleNameDictionary,
    ) -> Handle_SimpleNameDictionary {
        HashTable_83f8::Shrink_Handle(isolate, dictionary, 0)
    }
}

impl Dictionary_ffec {
    #[inline]
    pub unsafe fn Shrink_DirectHandle(
        isolate: *mut Isolate,
        dictionary: DirectHandle_SimpleNumberDictionary,
    ) -> DirectHandle_SimpleNumberDictionary {
        HashTable_ae69::Shrink_DirectHandle(isolate, dictionary, 0)
    }

    #[inline]
    pub unsafe fn Shrink_Handle(
        isolate: *mut Isolate,
        dictionary: Handle_SimpleNumberDictionary,
    ) -> Handle_SimpleNumberDictionary {
        HashTable_ae69::Shrink_Handle(isolate, dictionary, 0)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseDictionaryShape_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseDictionaryShape_DirectHandle_Name {
    pub _empty: u8,
}

impl BaseDictionaryShape_u32 {
    pub const kHasDetails: bool = true;
}

impl BaseDictionaryShape_DirectHandle_Name {
    pub const kHasDetails: bool = true;
}

impl BaseDictionaryShape_u32 {
    pub const kDoHashSpreading: bool = false;
}

impl BaseDictionaryShape_DirectHandle_Name {
    pub const kDoHashSpreading: bool = false;
}

impl BaseDictionaryShape_u32 {
    pub const kHashBits: u32 = 0;
}

impl BaseDictionaryShape_DirectHandle_Name {
    pub const kHashBits: u32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseNameDictionaryShape {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameDictionaryShape {
    pub _empty: u8,
}

impl NameDictionaryShape {
    pub const kPrefixSize: i32 = 3;

    pub const kEntrySize: i32 = 3;

    pub const kMatchNeedsHoleCheck: bool = false;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseNameDictionary_GlobalDictionary_1cb1 {
    pub base: Dictionary_GlobalDictionary_84a6,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseNameDictionary_NameDictionary_b017 {
    pub base: Dictionary_NameDictionary_67b6,
}

impl BaseNameDictionary_GlobalDictionary_1cb1 {
    pub const kNextEnumerationIndexIndex: i32 = HashTableBase::kPrefixStartIndex;
}

impl BaseNameDictionary_NameDictionary_b017 {
    pub const kNextEnumerationIndexIndex: i32 = HashTableBase::kPrefixStartIndex;
}

impl BaseNameDictionary_GlobalDictionary_1cb1 {
    pub const kObjectHashIndex: i32 = Self::kNextEnumerationIndexIndex + 1;
}

impl BaseNameDictionary_NameDictionary_b017 {
    pub const kObjectHashIndex: i32 = Self::kNextEnumerationIndexIndex + 1;
}

impl BaseNameDictionary_GlobalDictionary_1cb1 {
    pub const kEntryValueIndex: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleNameDictionaryShape {
    pub _empty: u8,
}

impl SimpleNameDictionaryShape {
    pub const kHasDetails: bool = false;

    pub const kMatchNeedsHoleCheck: bool = false;

    pub const kPrefixSize: i32 = 0;

    pub const kEntrySize: i32 = 2;

    #[inline]
    pub unsafe fn DetailsAt_SimpleNameDictionary(
        dict: Tagged_SimpleNameDictionary,
        entry: InternalIndex,
    ) -> PropertyDetails {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn DetailsAtPut_SimpleNameDictionary(
        dict: Tagged_SimpleNameDictionary,
        entry: InternalIndex,
        value: PropertyDetails,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleNameDictionary {
    pub base: Dictionary_0d07,
}

impl SimpleNameDictionary {
    pub const kEntryValueIndex: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameDictionary {
    pub base: BaseNameDictionary_NameDictionary_b017,
}

impl NameDictionary {
    pub const kFlagsIndex: i32 = BaseNameDictionary_NameDictionary_b017::kObjectHashIndex + 1;

    pub const kEntryValueIndex: i32 = 1;

    pub const kEntryDetailsIndex: i32 = 2;

    pub const kInitialCapacity: i32 = 2;
}

// Note: Flags are stored as smi, so only 31 bits are usable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameDictionary_Flags {
    pub base: internal_BitFieldGroup_Flags_u32_fa82f,
}

impl NameDictionary_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: internal_BitFieldGroup_Flags_u32_fa82f::new(p1) } }
}

impl NameDictionary {
    pub const kFlagsDefault: i32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalDictionaryShape {
    pub _empty: u8,
}

impl GlobalDictionaryShape {
    pub const kMatchNeedsHoleCheck: bool = true;

    pub const kPrefixSize: i32 = 2;

    pub const kEntrySize: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalDictionary {
    pub base: BaseNameDictionary_GlobalDictionary_1cb1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberDictionaryBaseShape {
    pub _empty: u8,
}

impl NumberDictionaryBaseShape {
    pub const kMatchNeedsHoleCheck: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberDictionaryShape {
    pub _empty: u8,
}

impl NumberDictionaryShape {
    pub const kPrefixSize: i32 = 1;

    pub const kEntrySize: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleNumberDictionaryShape {
    pub _empty: u8,
}

impl SimpleNumberDictionaryShape {
    pub const kHasDetails: bool = false;

    pub const kPrefixSize: i32 = 0;

    pub const kEntrySize: i32 = 2;

    #[inline]
    pub unsafe fn DetailsAt_SimpleNumberDictionary(
        dict: Tagged_SimpleNumberDictionary,
        entry: InternalIndex,
    ) -> PropertyDetails {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn DetailsAtPut_SimpleNumberDictionary(
        dict: Tagged_SimpleNumberDictionary,
        entry: InternalIndex,
        value: PropertyDetails,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleNumberDictionary {
    pub base: Dictionary_ffec,
}

impl SimpleNumberDictionary {
    pub const kEntryValueIndex: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberDictionary {
    pub base: Dictionary_NumberDictionary_34b2,
}

impl NumberDictionary {
    pub const kMaxNumberKeyIndex: i32 = HashTableBase::kPrefixStartIndex;

    pub const kEntryValueIndex: i32 = 1;

    pub const kEntryDetailsIndex: i32 = 2;

    // Bit masks.
    pub const kRequiresSlowElementsMask: i32 = 1;

    pub const kRequiresSlowElementsTagSize: i32 = 1;

    pub const kRequiresSlowElementsLimit: u32 = (1 << 29) - 1;

    // JSObjects prefer dictionary elements if the dictionary saves this much
    // memory compared to a fast elements backing store.
    pub const kPreferFastElementsSizeFactor: u32 = 3;
}

// The comparator is passed two indices |a| and |b|, and it returns < 0 when the
// property at index |a| comes before the property at index |b| in the
// enumeration order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumIndexComparator_GlobalDictionary {
    pub dict: Tagged_GlobalDictionary,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumIndexComparator_NameDictionary {
    pub dict: Tagged_NameDictionary,
}

impl EnumIndexComparator_GlobalDictionary {
    #[inline]
    pub unsafe fn new(dict: Tagged_GlobalDictionary) -> Self { Self { dict } }
}

impl EnumIndexComparator_NameDictionary {
    #[inline]
    pub unsafe fn new(dict: Tagged_NameDictionary) -> Self { Self { dict } }
}

impl EnumIndexComparator_GlobalDictionary {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: u32, b: u32) -> bool {
        let details_a = Dictionary_GlobalDictionary_84a6::DetailsAt(
            &raw mut (*(*this).dict.op_arrow()).base.base,
            InternalIndex::new(Tagged_Smi::new_usize(a as usize).value() as usize),
        );
        let details_b = Dictionary_GlobalDictionary_84a6::DetailsAt(
            &raw mut (*(*this).dict.op_arrow()).base.base,
            InternalIndex::new(Tagged_Smi::new_usize(b as usize).value() as usize),
        );
        details_a.dictionary_index() < details_b.dictionary_index()
    }
}

impl EnumIndexComparator_NameDictionary {
    #[inline]
    pub unsafe fn call(this: *mut Self, a: u32, b: u32) -> bool {
        let details_a = Dictionary_NameDictionary_67b6::DetailsAt(
            &raw mut (*(*this).dict.op_arrow()).base.base,
            InternalIndex::new(Tagged_Smi::new_usize(a as usize).value() as usize),
        );
        let details_b = Dictionary_NameDictionary_67b6::DetailsAt(
            &raw mut (*(*this).dict.op_arrow()).base.base,
            InternalIndex::new(Tagged_Smi::new_usize(b as usize).value() as usize),
        );
        details_a.dictionary_index() < details_b.dictionary_index()
    }
}

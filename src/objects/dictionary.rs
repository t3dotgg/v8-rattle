// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/dictionary-inl.h, src/objects/dictionary.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::{
    Cast_569, Cast_Smi_Object_Tagged, internal_Cast_Tagged_Object_SourceLocation_520_19179,
    internal_Cast_Tagged_Object_SourceLocation_520_4a3b5,
};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, kDefaultMode};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{HashTable, HashTableBase, kEntryKeyIndex};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, SKIP_WRITE_BARRIER, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{PropertyDetails, property_cell_type};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{ReadOnly, Tagged_Object, Tagged_Smi, internal_Tagged_c3d49};
use crate::src::objects::union::internal_Union_e13b5;
use crate::src::roots::roots::{GetReadOnlyRoots, ReadOnlyRoots, RootsTable};
use crate::src::utils::utils::ComputeSeededHash;

impl Dictionary<GlobalDictionary, GlobalDictionaryShape> {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn internal_ValueAt_InternalIndex_c65aa(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            &raw const (*this).base.base.base.base,
            HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_EntryToIndex_InternalIndex_74eb3::<
                { HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_kEntrySize_99153 },
                { HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_kElementsStartIndex_1c5bf },
            >(entry)
            .wrapping_add(BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::kEntryValueIndex)
                as u32,
        )
    }

    /// Returns {} if we would be reading out of the bounds of the object.
    #[inline]
    pub unsafe fn internal_TryValueAt_InternalIndex_fc187(
        this: *mut Self,
        entry: InternalIndex,
    ) -> __Cr_optional_15d95<Tagged_Object> {
        // We can read length() in a non-atomic way since we are reading an
        // initialized object which is not pending allocation.
        if HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_EntryToIndex_InternalIndex_74eb3::<
            { HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_kEntrySize_99153 },
            { HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_kElementsStartIndex_1c5bf },
        >(entry)
        .wrapping_add(BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::kEntryValueIndex) as u32
            >= *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                &raw const (*this).base.base.base.base.base,
            ))
        {
            return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
        }
        __Cr_optional_15d95::<Tagged_Object>::__Cr_new_T_389_124fd(Self::internal_ValueAt_InternalIndex_c65aa(
            this, entry,
        ))
    }

    /// Set the value for entry.
    #[inline]
    pub unsafe fn internal_ValueAtPut_InternalIndex_Tagged_Object_WriteBarrierMode_de97a(
        this: *mut Self,
        entry: InternalIndex,
        value: Tagged_Object,
        write_barrier_mode: WriteBarrierMode,
    ) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base.base.base,
            HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_EntryToIndex_InternalIndex_74eb3::<
                { HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_kEntrySize_99153 },
                { HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_kElementsStartIndex_1c5bf },
            >(entry)
            .wrapping_add(BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::kEntryValueIndex)
                as u32,
            value,
            write_barrier_mode,
        );
    }

    /// Returns the property details for the property at entry.
    #[inline]
    pub unsafe fn internal_DetailsAt_InternalIndex_8087a(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        GlobalDictionaryShape::DetailsAt_GlobalDictionary(
            Cast_569::<Dictionary<GlobalDictionary, GlobalDictionaryShape>, GlobalDictionary>(
                this,
                SourceLocation::CurrentIfDebug(),
            ),
            entry,
        )
    }

    /// Set the details for entry.
    #[inline]
    pub unsafe fn internal_DetailsAtPut_InternalIndex_PropertyDetails_26c50(
        this: *mut Self,
        entry: InternalIndex,
        value: PropertyDetails,
    ) {
        GlobalDictionaryShape::DetailsAtPut_GlobalDictionary(
            Cast_569::<Dictionary<GlobalDictionary, GlobalDictionaryShape>, GlobalDictionary>(
                this,
                SourceLocation::CurrentIfDebug(),
            ),
            entry,
            value,
        );
    }

    #[inline]
    pub unsafe fn internal_ClearEntry_InternalIndex_ed135(this: *mut Self, entry: InternalIndex) {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let the_hole = Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().the_hole_value().base.base.base);
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        GlobalDictionary::SetEntry_WriteBarrierMode(
            Cast_569::<Dictionary<GlobalDictionary, GlobalDictionaryShape>, GlobalDictionary>(
                this,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            entry,
            the_hole,
            the_hole,
            details,
            SKIP_WRITE_BARRIER,
            no_gc,
        );
    }

    /// Sets the entry to (key, value) pair.
    #[inline]
    pub unsafe fn internal_SetEntry_InternalIndex_Tagged_Object_Tagged_Object_Prope_d3493(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
    ) {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut write_barrier_scope = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(
            &raw mut write_barrier_scope,
            &raw mut (*this).base.base.base.base.base.base,
            no_gc,
        );
        let _write_barrier_scope = rt::guard(&raw mut write_barrier_scope);
        GlobalDictionary::SetEntry_WriteBarrierMode(
            Cast_569::<Dictionary<GlobalDictionary, GlobalDictionaryShape>, GlobalDictionary>(
                this,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow(),
            entry,
            key,
            value,
            details,
            WriteBarrierModeScope::op_deref(&raw mut write_barrier_scope),
            no_gc,
        );
    }

    #[inline]
    pub unsafe fn internal_SetEntry_InternalIndex_Tagged_Object_Tagged_Object_Prope_abb84(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
        mode: WriteBarrierMode,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        let index = HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_EntryToIndex_InternalIndex_74eb3::<
            { HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_kEntrySize_99153 },
            { HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_kElementsStartIndex_1c5bf },
        >(entry);
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base.base.base,
            (index + kEntryKeyIndex) as u32,
            key,
            mode,
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base.base.base,
            index.wrapping_add(BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::kEntryValueIndex) as u32,
            value,
            mode,
        );
        if kHasDetails {
            Self::internal_DetailsAtPut_InternalIndex_PropertyDetails_26c50(this, entry, details);
        }
    }

    /// Garbage collection support.
    #[inline]
    pub unsafe fn internal_RawFieldOfValueAt_InternalIndex_02e49(
        this: *mut Self,
        entry: InternalIndex,
    ) -> CompressedObjectSlot {
        <TaggedArrayBase<FixedArray, Object>>::internal_RawFieldOfElementAt_u32_const_0861e(
            &raw const (*this).base.base.base.base,
            HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_EntryToIndex_InternalIndex_74eb3::<
                { HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_kEntrySize_99153 },
                { HashTable::<GlobalDictionary, GlobalDictionaryShape>::internal_kElementsStartIndex_1c5bf },
            >(entry)
            .wrapping_add(BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::kEntryValueIndex)
                as u32,
        )
    }

    /// Attempt to shrink the dictionary after deletion of key.
    #[inline]
    pub unsafe fn Shrink_DirectHandle_DirectHandle_GlobalDictionary(
        isolate: *mut Isolate,
        dictionary: DirectHandle<GlobalDictionary>,
    ) -> DirectHandle<GlobalDictionary> {
        HashTable::<GlobalDictionary, GlobalDictionaryShape>::Shrink_DirectHandle_DirectHandle_GlobalDictionary(
            isolate, dictionary, 0,
        )
    }

    #[inline]
    pub unsafe fn Shrink_Handle_Handle_GlobalDictionary(
        isolate: *mut Isolate,
        dictionary: Handle<GlobalDictionary>,
    ) -> Handle<GlobalDictionary> {
        HashTable::<GlobalDictionary, GlobalDictionaryShape>::Shrink_Handle_Handle_GlobalDictionary(
            isolate, dictionary, 0,
        )
    }
}

impl<Derived: Copy, Shape: Copy> Dictionary<Derived, Shape> {
    #[inline]
    pub unsafe fn internal_ValueAt_InternalIndex_cb55b<const N: i32, const M: i32, const K: i32>(
        this: *mut Self,
        entry: InternalIndex,
    ) -> Tagged_Object {
        <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            &raw const (*this).base.base.base.base,
            HashTable::<Derived, Shape>::internal_EntryToIndex_InternalIndex_1ad61::<M, K>(entry).wrapping_add(N)
                as u32,
        )
    }

    #[inline]
    pub unsafe fn internal_TryValueAt_InternalIndex_41c8d<const N: i32, const M: i32, const K: i32>(
        this: *mut Self,
        entry: InternalIndex,
    ) -> __Cr_optional_15d95<Tagged_Object> {
        // We can read length() in a non-atomic way since we are reading an
        // initialized object which is not pending allocation.
        if HashTable::<Derived, Shape>::internal_EntryToIndex_InternalIndex_1ad61::<M, K>(entry).wrapping_add(N) as u32
            >= *StrongAlias::<HeapObjectSizeTag, u32>::base_value_c69e5(&mut FixedArrayBase::ulength(
                &raw const (*this).base.base.base.base.base,
            ))
        {
            return __Cr_optional_15d95::<Tagged_Object>::__Cr_new_0c043();
        }
        __Cr_optional_15d95::<Tagged_Object>::__Cr_new_T_389_124fd(
            Self::internal_ValueAt_InternalIndex_cb55b::<N, M, K>(this, entry),
        )
    }

    #[inline]
    pub unsafe fn internal_ValueAtPut_InternalIndex_Tagged_Object_WriteBarrierMode_61805<
        const N: i32,
        const M: i32,
        const K: i32,
    >(
        this: *mut Self,
        entry: InternalIndex,
        value: Tagged_Object,
        write_barrier_mode: WriteBarrierMode,
    ) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base.base.base,
            HashTable::<Derived, Shape>::internal_EntryToIndex_InternalIndex_1ad61::<M, K>(entry).wrapping_add(N)
                as u32,
            value,
            write_barrier_mode,
        );
    }

    #[inline]
    pub unsafe fn internal_DetailsAt_InternalIndex_247d1<T: Copy, const N: i32, const M: i32, const K: i32>(
        this: *mut Self,
        entry: InternalIndex,
    ) -> PropertyDetails {
        BaseDictionaryShape::<T>::DetailsAt::<Derived, Shape, N, M, K>(
            Cast_569::<Dictionary<Derived, Shape>, Derived>(this, SourceLocation::CurrentIfDebug()),
            entry,
        )
    }

    #[inline]
    pub unsafe fn internal_DetailsAtPut_InternalIndex_PropertyDetails_24077<
        T: Copy,
        const N: i32,
        const M: i32,
        const K: i32,
    >(
        this: *mut Self,
        entry: InternalIndex,
        value: PropertyDetails,
    ) {
        BaseDictionaryShape::<T>::DetailsAtPut::<Derived, Shape, N, M, K>(
            Cast_569::<Dictionary<Derived, Shape>, Derived>(this, SourceLocation::CurrentIfDebug()),
            entry,
            value,
        );
    }

    #[inline]
    pub unsafe fn internal_ClearEntry_InternalIndex_b579d<
        const N: i32,
        T: Copy,
        const M: i32,
        const K: i32,
        const L: i32,
    >(
        this: *mut Self,
        entry: InternalIndex,
    ) {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let the_hole = Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().the_hole_value().base.base.base);
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        Self::internal_SetEntry_InternalIndex_Tagged_Object_Tagged_Object_Prope_55e53::<N, T, M, K, L>(
            Cast_569::<Dictionary<Derived, Shape>, Derived>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                as *mut Self,
            entry,
            the_hole,
            the_hole,
            details,
            SKIP_WRITE_BARRIER,
            no_gc,
        );
    }

    #[inline]
    pub unsafe fn internal_SetEntry_InternalIndex_Tagged_Object_Tagged_Object_Prope_14abb<
        const N: i32,
        T: Copy,
        const M: i32,
        const K: i32,
        const L: i32,
    >(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
    ) {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut write_barrier_scope = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(
            &raw mut write_barrier_scope,
            &raw mut (*this).base.base.base.base.base.base,
            no_gc,
        );
        let _write_barrier_scope = rt::guard(&raw mut write_barrier_scope);
        Self::internal_SetEntry_InternalIndex_Tagged_Object_Tagged_Object_Prope_55e53::<N, T, M, K, L>(
            Cast_569::<Dictionary<Derived, Shape>, Derived>(this, SourceLocation::CurrentIfDebug()).op_arrow()
                as *mut Self,
            entry,
            key,
            value,
            details,
            WriteBarrierModeScope::op_deref(&raw mut write_barrier_scope),
            no_gc,
        );
    }

    #[inline]
    pub unsafe fn internal_SetEntry_InternalIndex_Tagged_Object_Tagged_Object_Prope_55e53<
        const N: i32,
        T: Copy,
        const M: i32,
        const K: i32,
        const L: i32,
    >(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
        mode: WriteBarrierMode,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        let index = HashTable::<Derived, Shape>::internal_EntryToIndex_InternalIndex_1ad61::<K, L>(entry);
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base.base.base,
            (index + kEntryKeyIndex) as u32,
            key,
            mode,
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base.base.base,
            index.wrapping_add(N) as u32,
            value,
            mode,
        );
        if kHasDetails {
            Self::internal_DetailsAtPut_InternalIndex_PropertyDetails_24077::<T, M, K, L>(this, entry, details);
        }
    }

    #[inline]
    pub unsafe fn internal_RawFieldOfValueAt_InternalIndex_70cb7<const N: i32, const M: i32, const K: i32>(
        this: *mut Self,
        entry: InternalIndex,
    ) -> CompressedObjectSlot {
        <TaggedArrayBase<FixedArray, Object>>::internal_RawFieldOfElementAt_u32_const_0861e(
            &raw const (*this).base.base.base.base,
            HashTable::<Derived, Shape>::internal_EntryToIndex_InternalIndex_1ad61::<M, K>(entry).wrapping_add(N)
                as u32,
        )
    }
}

impl Dictionary<SimpleNameDictionary, SimpleNameDictionaryShape> {
    #[inline]
    pub unsafe fn internal_DetailsAt_InternalIndex_96133(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        SimpleNameDictionaryShape::DetailsAt_SimpleNameDictionary(
            Cast_569::<Dictionary<SimpleNameDictionary, SimpleNameDictionaryShape>, SimpleNameDictionary>(
                this,
                SourceLocation::CurrentIfDebug(),
            ),
            entry,
        )
    }

    #[inline]
    pub unsafe fn internal_DetailsAtPut_InternalIndex_PropertyDetails_28bac(
        this: *mut Self,
        entry: InternalIndex,
        value: PropertyDetails,
    ) {
        SimpleNameDictionaryShape::DetailsAtPut_SimpleNameDictionary(
            Cast_569::<Dictionary<SimpleNameDictionary, SimpleNameDictionaryShape>, SimpleNameDictionary>(
                this,
                SourceLocation::CurrentIfDebug(),
            ),
            entry,
            value,
        );
    }

    #[inline]
    pub unsafe fn internal_ClearEntry_InternalIndex_29a91(this: *mut Self, entry: InternalIndex) {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let the_hole = Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().the_hole_value().base.base.base);
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        Self::internal_SetEntry_InternalIndex_Tagged_Object_Tagged_Object_Prope_ce68a(
            Cast_569::<Dictionary<SimpleNameDictionary, SimpleNameDictionaryShape>, SimpleNameDictionary>(
                this,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *mut Self,
            entry,
            the_hole,
            the_hole,
            details,
            SKIP_WRITE_BARRIER,
            no_gc,
        );
    }

    #[inline]
    pub unsafe fn internal_SetEntry_InternalIndex_Tagged_Object_Tagged_Object_Prope_e70f4(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
    ) {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut write_barrier_scope = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(
            &raw mut write_barrier_scope,
            &raw mut (*this).base.base.base.base.base.base,
            no_gc,
        );
        let _write_barrier_scope = rt::guard(&raw mut write_barrier_scope);
        Self::internal_SetEntry_InternalIndex_Tagged_Object_Tagged_Object_Prope_ce68a(
            Cast_569::<Dictionary<SimpleNameDictionary, SimpleNameDictionaryShape>, SimpleNameDictionary>(
                this,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *mut Self,
            entry,
            key,
            value,
            details,
            WriteBarrierModeScope::op_deref(&raw mut write_barrier_scope),
            no_gc,
        );
    }

    #[inline]
    pub unsafe fn internal_SetEntry_InternalIndex_Tagged_Object_Tagged_Object_Prope_ce68a(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
        mode: WriteBarrierMode,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        let index =
            HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::internal_EntryToIndex_InternalIndex_1ad61::<
                { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::internal_kEntrySize_ee09f },
                { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::internal_kElementsStartIndex_862f2 },
            >(entry);
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base.base.base,
            (index + kEntryKeyIndex) as u32,
            key,
            mode,
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base.base.base,
            index.wrapping_add(SimpleNameDictionary::kEntryValueIndex) as u32,
            value,
            mode,
        );
        if SimpleNameDictionaryShape::kHasDetails {
            Self::internal_DetailsAtPut_InternalIndex_PropertyDetails_28bac(this, entry, details);
        }
    }

    #[inline]
    pub unsafe fn Shrink_DirectHandle_DirectHandle_SimpleNameDictionary(
        isolate: *mut Isolate,
        dictionary: DirectHandle<SimpleNameDictionary>,
    ) -> DirectHandle<SimpleNameDictionary> {
        HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::Shrink_DirectHandle_DirectHandle_SimpleNameDictionary(isolate, dictionary, 0)
    }

    #[inline]
    pub unsafe fn Shrink_Handle_Handle_SimpleNameDictionary(
        isolate: *mut Isolate,
        dictionary: Handle<SimpleNameDictionary>,
    ) -> Handle<SimpleNameDictionary> {
        HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::Shrink_Handle_Handle_SimpleNameDictionary(
            isolate, dictionary, 0,
        )
    }
}

impl Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape> {
    #[inline]
    pub unsafe fn internal_DetailsAt_InternalIndex_dd2e0(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        SimpleNumberDictionaryShape::DetailsAt_SimpleNumberDictionary(
            Cast_569::<Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>, SimpleNumberDictionary>(
                this,
                SourceLocation::CurrentIfDebug(),
            ),
            entry,
        )
    }

    #[inline]
    pub unsafe fn internal_DetailsAtPut_InternalIndex_PropertyDetails_35665(
        this: *mut Self,
        entry: InternalIndex,
        value: PropertyDetails,
    ) {
        SimpleNumberDictionaryShape::DetailsAtPut_SimpleNumberDictionary(
            Cast_569::<Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>, SimpleNumberDictionary>(
                this,
                SourceLocation::CurrentIfDebug(),
            ),
            entry,
            value,
        );
    }

    #[inline]
    pub unsafe fn internal_ClearEntry_InternalIndex_9d655(this: *mut Self, entry: InternalIndex) {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let the_hole = Tagged_Object::new_TaggedImpl_1_usize(GetReadOnlyRoots().the_hole_value().base.base.base);
        let details = PropertyDetails::Empty(property_cell_type::kNoCell);
        Self::internal_SetEntry_InternalIndex_Tagged_Object_Tagged_Object_Prope_e925e(
            Cast_569::<Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>, SimpleNumberDictionary>(
                this,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *mut Self,
            entry,
            the_hole,
            the_hole,
            details,
            SKIP_WRITE_BARRIER,
            no_gc,
        );
    }

    #[inline]
    pub unsafe fn internal_SetEntry_InternalIndex_Tagged_Object_Tagged_Object_Prope_79642(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
    ) {
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let mut write_barrier_scope = rt::room!(WriteBarrierModeScope);
        HeapObject::GetWriteBarrierMode(
            &raw mut write_barrier_scope,
            &raw mut (*this).base.base.base.base.base.base,
            no_gc,
        );
        let _write_barrier_scope = rt::guard(&raw mut write_barrier_scope);
        Self::internal_SetEntry_InternalIndex_Tagged_Object_Tagged_Object_Prope_e925e(
            Cast_569::<Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>, SimpleNumberDictionary>(
                this,
                SourceLocation::CurrentIfDebug(),
            )
            .op_arrow() as *mut Self,
            entry,
            key,
            value,
            details,
            WriteBarrierModeScope::op_deref(&raw mut write_barrier_scope),
            no_gc,
        );
    }

    #[inline]
    pub unsafe fn internal_SetEntry_InternalIndex_Tagged_Object_Tagged_Object_Prope_e925e(
        this: *mut Self,
        entry: InternalIndex,
        key: Tagged_Object,
        value: Tagged_Object,
        details: PropertyDetails,
        mode: WriteBarrierMode,
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        let index =
            HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_EntryToIndex_InternalIndex_1ad61::<
                { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kEntrySize_2c7a7 },
                {
                    HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::internal_kElementsStartIndex_5cd57
                },
            >(entry);
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base.base.base,
            (index + kEntryKeyIndex) as u32,
            key,
            mode,
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base.base.base,
            index.wrapping_add(SimpleNumberDictionary::kEntryValueIndex) as u32,
            value,
            mode,
        );
        if SimpleNumberDictionaryShape::kHasDetails {
            Self::internal_DetailsAtPut_InternalIndex_PropertyDetails_35665(this, entry, details);
        }
    }

    #[inline]
    pub unsafe fn Shrink_DirectHandle_DirectHandle_SimpleNumberDictionary(
        isolate: *mut Isolate,
        dictionary: DirectHandle<SimpleNumberDictionary>,
    ) -> DirectHandle<SimpleNumberDictionary> {
        HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::Shrink_DirectHandle_DirectHandle_SimpleNumberDictionary(isolate, dictionary, 0)
    }

    #[inline]
    pub unsafe fn Shrink_Handle_Handle_SimpleNumberDictionary(
        isolate: *mut Isolate,
        dictionary: Handle<SimpleNumberDictionary>,
    ) -> Handle<SimpleNumberDictionary> {
        HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::Shrink_Handle_Handle_SimpleNumberDictionary(
            isolate, dictionary, 0,
        )
    }
}

impl<Derived: Copy, Shape: Copy> BaseNameDictionary<Derived, Shape> {
    #[inline]
    pub unsafe fn set_next_enumeration_index(this: *mut Self, index: i32) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            &raw mut (*this).base.base.base.base.base,
            kNextEnumerationIndexIndex as u32,
            Smi::FromInt(index),
        );
    }

    /// Accessors for next enumeration index.
    #[inline]
    pub unsafe fn next_enumeration_index(this: *mut Self) -> i32 {
        Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            &raw const (*this).base.base.base.base.base,
            kNextEnumerationIndexIndex as u32,
        ))
    }

    #[inline]
    pub unsafe fn SetHash<const N: i32>(this: *mut Self, hash: i32) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            &raw mut (*this).base.base.base.base.base,
            N as u32,
            Smi::FromInt(hash),
        );
    }

    #[inline]
    pub unsafe fn Hash<const N: i32>(this: *const Self) -> i32 {
        let hash_obj = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            &raw const (*this).base.base.base.base.base,
            N as u32,
        );
        let hash = Smi::ToInt(hash_obj);
        hash
    }
}

impl NumberDictionary {
    /// If slow elements are required we will never go back to fast-case
    /// for the elements kept in this dictionary.  We require slow
    /// elements if an element has been added at an index larger than
    /// kRequiresSlowElementsLimit or set_requires_slow_elements() has been called
    /// when defining a getter or setter with a number key.
    #[inline]
    pub unsafe fn requires_slow_elements(this: *mut Self) -> bool {
        let max_index_object = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            &raw const (*this).base.base.base.base.base,
            Self::kMaxNumberKeyIndex as u32,
        );
        if !HeapObject::IsSmi_Object(max_index_object) {
            return false;
        }
        0 != (Smi::ToUInt(max_index_object) & Self::kRequiresSlowElementsMask as u32)
    }

    /// Get the value of the max number key that has been added to this
    /// dictionary.  max_number_key can only be called if
    /// requires_slow_elements returns false.
    #[inline]
    pub unsafe fn max_number_key(this: *mut Self) -> u32 {
        let max_index_object = <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            &raw const (*this).base.base.base.base.base,
            Self::kMaxNumberKeyIndex as u32,
        );
        if !HeapObject::IsSmi_Object(max_index_object) {
            return 0;
        }
        let value = Smi::ToUInt(max_index_object);
        value >> Self::kRequiresSlowElementsTagSize
    }

    #[inline]
    pub unsafe fn set_requires_slow_elements(this: *mut Self) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            &raw mut (*this).base.base.base.base.base,
            Self::kMaxNumberKeyIndex as u32,
            Smi::FromInt(Self::kRequiresSlowElementsMask),
        );
    }
}

impl<Key: Copy> BaseDictionaryShape<Key> {
    #[inline]
    pub unsafe fn DetailsAt<Dictionary: Copy, T: Copy, const N: i32, const M: i32, const K: i32>(
        dict: internal_Tagged_c3d49<Dictionary>,
        entry: InternalIndex,
    ) -> PropertyDetails {
        PropertyDetails::new_Tagged_Smi(Cast_Smi_Object_Tagged(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                dict.op_arrow() as *const TaggedArrayBase<FixedArray, Object>,
                HashTable::<Dictionary, T>::internal_EntryToIndex_InternalIndex_1ad61::<M, K>(entry).wrapping_add(N)
                    as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        ))
    }

    #[inline]
    pub unsafe fn DetailsAtPut<Dictionary: Copy, T: Copy, const N: i32, const M: i32, const K: i32>(
        dict: internal_Tagged_c3d49<Dictionary>,
        entry: InternalIndex,
        value: PropertyDetails,
    ) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            dict.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            HashTable::<Dictionary, T>::internal_EntryToIndex_InternalIndex_1ad61::<M, K>(entry).wrapping_add(N) as u32,
            value.AsSmi(),
        );
    }
}

impl GlobalDictionaryShape {
    #[inline]
    pub unsafe fn Unwrap(object: Tagged_Object) -> Tagged_Object {
        Tagged_Object::new_TaggedImpl_1_usize(
            PropertyCell::name(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
                    object,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
            .base
            .base,
        )
    }
}

impl GlobalDictionary {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle<Map> {
        DirectHandle::<Map>::internal_new_T_674_84c5b::<ReadOnly<Map>>(RootsTable::global_dictionary_map(roots))
    }
}

impl NameDictionary {
    #[inline]
    pub unsafe fn NameAt(this: *mut Self, entry: InternalIndex) -> internal_Tagged_c3d49<Name> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(
            HashTable::<Self, NameDictionaryShape>::internal_KeyAt_InternalIndex_11b59::<
                { HashTable::<Self, NameDictionaryShape>::internal_kEntrySize_247f6 },
                { HashTable::<Self, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
            >(&raw mut (*this).base.base.base, entry),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle<Map> {
        DirectHandle::<Map>::internal_new_T_674_84c5b::<ReadOnly<Map>>(RootsTable::name_dictionary_map(roots))
    }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> NameDictionary_Flags {
        NameDictionary_Flags::new(Smi::ToInt(<TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            &raw const (*this).base.base.base.base.base.base,
            Self::kFlagsIndex as u32,
        )) as u32)
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, flags: NameDictionary_Flags) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            &raw mut (*this).base.base.base.base.base.base,
            Self::kFlagsIndex as u32,
            Smi::FromInt(flags.base.value() as i32),
        );
    }

    #[inline]
    pub unsafe fn set_may_have_interesting_properties(this: *mut Self, value: bool) {
        Self::set_flags(this, Self::flags(this).base.internal_with_BitField_bool_0_1_bool_const_70_8f23c(value));
    }
}

impl GlobalDictionary {
    #[inline]
    pub unsafe fn CellAt(this: *mut Self, entry: InternalIndex) -> internal_Tagged_c3d49<PropertyCell> {
        internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
            HashTable::<Self, GlobalDictionaryShape>::internal_KeyAt_InternalIndex_a94f5::<
                { HashTable::<Self, GlobalDictionaryShape>::internal_kEntrySize_99153 },
                { HashTable::<Self, GlobalDictionaryShape>::internal_kElementsStartIndex_1c5bf },
            >(&raw mut (*this).base.base.base, entry),
            SourceLocation::CurrentIfDebug(),
        )
    }

    #[inline]
    pub unsafe fn NameAt(this: *mut Self, entry: InternalIndex) -> internal_Tagged_c3d49<Name> {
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
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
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
        no_gc: internal_PerThreadAssertScopeEmpty_a2f5d<false>,
    ) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base.base.base.base.base,
            (HashTable::<Self, GlobalDictionaryShape>::internal_EntryToIndex_InternalIndex_74eb3::<
                { HashTable::<Self, GlobalDictionaryShape>::internal_kEntrySize_99153 },
                { HashTable::<Self, GlobalDictionaryShape>::internal_kElementsStartIndex_1c5bf },
            >(entry)
                + kEntryKeyIndex) as u32,
            value,
            mode,
        );
        Dictionary::<Self, GlobalDictionaryShape>::internal_DetailsAtPut_InternalIndex_PropertyDetails_26c50(
            &raw mut (*this).base.base,
            entry,
            details,
        );
    }

    #[inline]
    pub unsafe fn ClearEntry(this: *mut Self, entry: InternalIndex) {
        let the_hole =
            <internal_Tagged_c3d49<TheHole>>::internal_new_T_768_ad19d::<TheHole>(GetReadOnlyRoots().the_hole_value());
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base.base.base.base.base,
            (HashTable::<Self, GlobalDictionaryShape>::internal_EntryToIndex_InternalIndex_74eb3::<
                { HashTable::<Self, GlobalDictionaryShape>::internal_kEntrySize_99153 },
                { HashTable::<Self, GlobalDictionaryShape>::internal_kElementsStartIndex_1c5bf },
            >(entry)
                + kEntryKeyIndex) as u32,
            Tagged_Object::new_TaggedImpl_1_usize(the_hole.base.base),
            kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn ValueAtPut(this: *mut Self, entry: InternalIndex, value: Tagged_Object) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base.base.base.base.base,
            HashTable::<Self, GlobalDictionaryShape>::internal_EntryToIndex_InternalIndex_74eb3::<
                { HashTable::<Self, GlobalDictionaryShape>::internal_kEntrySize_99153 },
                { HashTable::<Self, GlobalDictionaryShape>::internal_kElementsStartIndex_1c5bf },
            >(entry) as u32,
            value,
            kDefaultMode,
        );
    }
}

impl NumberDictionaryBaseShape {
    #[inline]
    pub unsafe fn IsMatch(key: u32, other: Tagged_Object) -> bool {
        key == rt::f64_to_u32(Object::NumberValue_Tagged_Number(
            internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<internal_Union_e13b5<Smi, HeapNumber>>(
                other,
                SourceLocation::CurrentIfDebug(),
            ),
        ))
    }

    #[inline]
    pub unsafe fn Hash(roots: ReadOnlyRoots, key: u32) -> u32 {
        ComputeSeededHash(key, HashSeed::new_ReadOnlyRoots(roots).seed())
    }

    #[inline]
    pub unsafe fn HashForObject(roots: ReadOnlyRoots, other: Tagged_Object) -> u32 {
        ComputeSeededHash(
            rt::f64_to_u32(Object::NumberValue_Tagged_Number(internal_Cast_Tagged_Object_SourceLocation_520_4a3b5::<
                internal_Union_e13b5<Smi, HeapNumber>,
            >(other, SourceLocation::CurrentIfDebug()))),
            HashSeed::new_ReadOnlyRoots(roots).seed(),
        )
    }

    #[inline]
    pub unsafe fn AsHandle(isolate: *mut Isolate, key: u32) -> DirectHandle<Object> {
        DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(
            FactoryBase::<Factory>::NewNumberFromUint::<0>(Isolate::factory(isolate) as *mut FactoryBase<Factory>, key),
        )
    }

    #[inline]
    pub unsafe fn AsHandle_LocalIsolate_ptr(isolate: *mut LocalIsolate, key: u32) -> DirectHandle<Object> {
        DirectHandle::<Object>::internal_new_T_674_84c5b::<internal_Union_e13b5<Smi, HeapNumber>>(FactoryBase::<
            LocalFactory,
        >::NewNumberFromUint_1(
            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            key,
        ))
    }
}

impl NumberDictionary {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle<Map> {
        DirectHandle::<Map>::internal_new_T_674_84c5b::<ReadOnly<Map>>(RootsTable::number_dictionary_map(roots))
    }
}

impl SimpleNameDictionary {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle<Map> {
        DirectHandle::<Map>::internal_new_T_674_84c5b::<ReadOnly<Map>>(RootsTable::simple_name_dictionary_map(roots))
    }
}

impl SimpleNumberDictionary {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle<Map> {
        DirectHandle::<Map>::internal_new_T_674_84c5b::<ReadOnly<Map>>(RootsTable::simple_number_dictionary_map(roots))
    }
}

impl BaseNameDictionaryShape {
    #[inline]
    pub unsafe fn IsMatch(key: DirectHandle<Name>, other: Tagged_Object) -> bool {
        key.internal_op_deref_const_6bcd5().base.base.op_eq::<1>(other.base)
    }

    #[inline]
    pub unsafe fn Hash(roots: ReadOnlyRoots, key: DirectHandle<Name>) -> u32 {
        Name::hash(key.op_arrow().internal_op_arrow_const_e867b().op_arrow())
    }

    #[inline]
    pub unsafe fn HashForObject(roots: ReadOnlyRoots, other: Tagged_Object) -> u32 {
        Name::hash(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(other, SourceLocation::CurrentIfDebug())
                .op_arrow(),
        )
    }
}

impl GlobalDictionaryShape {
    #[inline]
    pub unsafe fn IsMatch(key: DirectHandle<Name>, other: Tagged_Object) -> bool {
        key.internal_op_deref_const_6bcd5().base.base.op_eq::<1>(
            PropertyCell::name(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
                    other,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
            .base
            .base,
        )
    }

    #[inline]
    pub unsafe fn HashForObject(roots: ReadOnlyRoots, other: Tagged_Object) -> u32 {
        Name::hash(
            PropertyCell::name(
                internal_Cast_Tagged_Object_SourceLocation_520_19179::<PropertyCell>(
                    other,
                    SourceLocation::CurrentIfDebug(),
                )
                .op_arrow(),
            )
            .op_arrow(),
        )
    }
}

impl BaseNameDictionaryShape {
    #[inline]
    pub unsafe fn AsHandle(isolate: *mut Isolate, key: DirectHandle<Name>) -> DirectHandle<Object> {
        DirectHandle::<Object>::new_T_669::<Name>(key)
    }

    #[inline]
    pub unsafe fn AsHandle_LocalIsolate_ptr(
        isolate: *mut LocalIsolate,
        key: DirectHandle<Name>,
    ) -> DirectHandle<Object> {
        DirectHandle::<Object>::new_T_669::<Name>(key)
    }
}

impl GlobalDictionaryShape {
    #[inline]
    pub unsafe fn DetailsAt_GlobalDictionary(
        dict: internal_Tagged_c3d49<GlobalDictionary>,
        entry: InternalIndex,
    ) -> PropertyDetails {
        PropertyCell::property_details(GlobalDictionary::CellAt(dict.op_arrow(), entry).op_arrow())
    }

    #[inline]
    pub unsafe fn DetailsAtPut_GlobalDictionary(
        dict: internal_Tagged_c3d49<GlobalDictionary>,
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
pub struct Dictionary<Derived, Shape> {
    pub base: HashTable<Derived, Shape>,
    pub _of: std::marker::PhantomData<(Derived, Shape)>,
}

pub const kIsOrderedDictionaryType: bool = false;

impl Dictionary<NameDictionary, NameDictionaryShape> {
    #[inline]
    pub unsafe fn Shrink_DirectHandle(
        isolate: *mut Isolate,
        dictionary: DirectHandle<NameDictionary>,
    ) -> DirectHandle<NameDictionary> {
        HashTable::<NameDictionary, NameDictionaryShape>::Shrink_DirectHandle_DirectHandle_NameDictionary(
            isolate, dictionary, 0,
        )
    }

    #[inline]
    pub unsafe fn Shrink_Handle(isolate: *mut Isolate, dictionary: Handle<NameDictionary>) -> Handle<NameDictionary> {
        HashTable::<NameDictionary, NameDictionaryShape>::Shrink_Handle_Handle_NameDictionary(isolate, dictionary, 0)
    }
}

impl Dictionary<NumberDictionary, NumberDictionaryShape> {
    #[inline]
    pub unsafe fn Shrink_DirectHandle_DirectHandle_NumberDictionary(
        isolate: *mut Isolate,
        dictionary: DirectHandle<NumberDictionary>,
    ) -> DirectHandle<NumberDictionary> {
        HashTable::<NumberDictionary, NumberDictionaryShape>::Shrink_DirectHandle_DirectHandle_NumberDictionary(
            isolate, dictionary, 0,
        )
    }

    #[inline]
    pub unsafe fn Shrink_Handle_Handle_NumberDictionary(
        isolate: *mut Isolate,
        dictionary: Handle<NumberDictionary>,
    ) -> Handle<NumberDictionary> {
        HashTable::<NumberDictionary, NumberDictionaryShape>::Shrink_Handle_Handle_NumberDictionary(
            isolate, dictionary, 0,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseDictionaryShape<Key> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Key>,
}

pub const kHasDetails: bool = true;

pub const kDoHashSpreading: bool = false;

pub const kHashBits: u32 = 0;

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
pub struct BaseNameDictionary<Derived, Shape> {
    pub base: Dictionary<Derived, Shape>,
    pub _of: std::marker::PhantomData<(Derived, Shape)>,
}

pub const kNextEnumerationIndexIndex: i32 = HashTableBase::kPrefixStartIndex;

impl BaseNameDictionary<GlobalDictionary, GlobalDictionaryShape> {
    pub const internal_kObjectHashIndex_ebc33: i32 = kNextEnumerationIndexIndex + 1;

    pub const kEntryValueIndex: i32 = 1;
}

impl BaseNameDictionary<NameDictionary, NameDictionaryShape> {
    pub const internal_kObjectHashIndex_7dd9c: i32 = kNextEnumerationIndexIndex + 1;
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
        dict: internal_Tagged_c3d49<SimpleNameDictionary>,
        entry: InternalIndex,
    ) -> PropertyDetails {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn DetailsAtPut_SimpleNameDictionary(
        dict: internal_Tagged_c3d49<SimpleNameDictionary>,
        entry: InternalIndex,
        value: PropertyDetails,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleNameDictionary {
    pub base: Dictionary<SimpleNameDictionary, SimpleNameDictionaryShape>,
}

impl SimpleNameDictionary {
    pub const kEntryValueIndex: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameDictionary {
    pub base: BaseNameDictionary<NameDictionary, NameDictionaryShape>,
}

impl NameDictionary {
    pub const kFlagsIndex: i32 = BaseNameDictionary::<Self, NameDictionaryShape>::internal_kObjectHashIndex_7dd9c + 1;

    pub const kEntryValueIndex: i32 = 1;

    pub const kEntryDetailsIndex: i32 = 2;

    pub const kInitialCapacity: i32 = 2;
}

/// Note: Flags are stored as smi, so only 31 bits are usable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameDictionary_Flags {
    pub base: BitFieldGroup<NameDictionary_Flags, u32>,
}

impl NameDictionary_Flags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::new_T(p1) } }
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
    pub base: BaseNameDictionary<GlobalDictionary, GlobalDictionaryShape>,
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
        dict: internal_Tagged_c3d49<SimpleNumberDictionary>,
        entry: InternalIndex,
    ) -> PropertyDetails {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn DetailsAtPut_SimpleNumberDictionary(
        dict: internal_Tagged_c3d49<SimpleNumberDictionary>,
        entry: InternalIndex,
        value: PropertyDetails,
    ) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleNumberDictionary {
    pub base: Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
}

impl SimpleNumberDictionary {
    pub const kEntryValueIndex: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberDictionary {
    pub base: Dictionary<NumberDictionary, NumberDictionaryShape>,
}

impl NumberDictionary {
    pub const kMaxNumberKeyIndex: i32 = HashTableBase::kPrefixStartIndex;

    pub const kEntryValueIndex: i32 = 1;

    pub const kEntryDetailsIndex: i32 = 2;

    /// Bit masks.
    pub const kRequiresSlowElementsMask: i32 = 1;

    pub const kRequiresSlowElementsTagSize: i32 = 1;

    pub const kRequiresSlowElementsLimit: u32 = (1 << 29) - 1;

    /// JSObjects prefer dictionary elements if the dictionary saves this much
    /// memory compared to a fast elements backing store.
    pub const kPreferFastElementsSizeFactor: u32 = 3;
}

/// The comparator is passed two indices |a| and |b|, and it returns < 0 when the
/// property at index |a| comes before the property at index |b| in the
/// enumeration order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumIndexComparator<Dictionary> {
    pub dict: internal_Tagged_c3d49<Dictionary>,
    pub _of: std::marker::PhantomData<Dictionary>,
}

impl<Dictionary: Copy> EnumIndexComparator<Dictionary> {
    #[inline]
    pub unsafe fn new(dict: internal_Tagged_c3d49<Dictionary>) -> Self { Self { dict, _of: std::marker::PhantomData } }
}

impl EnumIndexComparator<GlobalDictionary> {
    #[inline]
    pub unsafe fn internal_call_u32_u32_6691e(this: *mut Self, a: u32, b: u32) -> bool {
        let details_a = Dictionary::<GlobalDictionary, GlobalDictionaryShape>::internal_DetailsAt_InternalIndex_8087a(
            (*this).dict.op_arrow() as *mut Dictionary<GlobalDictionary, GlobalDictionaryShape>,
            InternalIndex::new(Tagged_Smi::new_usize(a as usize).value() as usize),
        );
        let details_b = Dictionary::<GlobalDictionary, GlobalDictionaryShape>::internal_DetailsAt_InternalIndex_8087a(
            (*this).dict.op_arrow() as *mut Dictionary<GlobalDictionary, GlobalDictionaryShape>,
            InternalIndex::new(Tagged_Smi::new_usize(b as usize).value() as usize),
        );
        details_a.dictionary_index() < details_b.dictionary_index()
    }
}

impl EnumIndexComparator<NameDictionary> {
    #[inline]
    pub unsafe fn internal_call_u32_u32_9a3f6(this: *mut Self, a: u32, b: u32) -> bool {
        let details_a = Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<
            DirectHandle<Name>,
            { NameDictionary::kEntryDetailsIndex },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
        >(
            (*this).dict.op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
            InternalIndex::new(Tagged_Smi::new_usize(a as usize).value() as usize),
        );
        let details_b = Dictionary::<NameDictionary, NameDictionaryShape>::internal_DetailsAt_InternalIndex_247d1::<
            DirectHandle<Name>,
            { NameDictionary::kEntryDetailsIndex },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kEntrySize_247f6 },
            { HashTable::<NameDictionary, NameDictionaryShape>::internal_kElementsStartIndex_b4dfd },
        >(
            (*this).dict.op_arrow() as *mut Dictionary<NameDictionary, NameDictionaryShape>,
            InternalIndex::new(Tagged_Smi::new_usize(b as usize).value() as usize),
        );
        details_a.dictionary_index() < details_b.dictionary_index()
    }
}

// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/hash-table-inl.h, src/objects/hash-table.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__bit::bit_ceil::bit_ceil_u32;
use crate::src::common::globals::{RelaxedLoadTag, allocation_type, kMaxRegularHeapObjectSize, kTaggedSize};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::{Cast_Smi_Object_Tagged, internal_Cast_Tagged_Object_SourceLocation_520_19179};
use crate::src::objects::compilation_cache_table::{CompilationCacheShape, CompilationCacheTable};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::dictionary::{
    BaseNameDictionaryShape, GlobalDictionary, GlobalDictionaryShape, NameDictionary, NameDictionaryShape,
    NumberDictionary, NumberDictionaryBaseShape, NumberDictionaryShape, SimpleNameDictionary,
    SimpleNameDictionaryShape, SimpleNumberDictionary, SimpleNumberDictionaryShape, kDoHashSpreading, kHashBits,
};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase, kDefaultMode};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{EphemeronHashTableShape_kHashBits, Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{
    IsTheHole, IsTheHole_EarlyReadOnlyRoots, IsUndefined, IsUndefined_EarlyReadOnlyRoots,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::string_set::{StringSet, StringSetShape};
use crate::src::objects::tagged::{ReadOnly, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::roots::roots::{EarlyReadOnlyRoots, GetReadOnlyRoots, ReadOnlyRoots, RootsTable};

impl EphemeronHashTable {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn set_key(this: *mut Self, index: i32, value: Tagged_Object) {
        <TaggedMember<Object>>::Relaxed_Store_no_write_barrier_Tagged_Object(
            (FixedArray::objects(&raw mut (*this).base.base.base.base) as *mut TaggedMember<Object>)
                .offset(index as isize),
            value,
        );
        WriteBarrier::ForEphemeronHashTable(
            <internal_Tagged_c3d49<Self>>::new_T(this),
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                (FixedArray::objects(&raw mut (*this).base.base.base.base) as *mut TaggedMember<Object>)
                    .offset(index as isize) as *const TaggedImpl<0, u32>,
            ),
            value,
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_key_WriteBarrierMode(this: *mut Self, index: i32, value: Tagged_Object, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::Relaxed_Store_no_write_barrier_Tagged_Object(
            (FixedArray::objects(&raw mut (*this).base.base.base.base) as *mut TaggedMember<Object>)
                .offset(index as isize),
            value,
        );
        WriteBarrier::ForEphemeronHashTable(
            <internal_Tagged_c3d49<Self>>::new_T(this),
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                (FixedArray::objects(&raw mut (*this).base.base.base.base) as *mut TaggedMember<Object>)
                    .offset(index as isize) as *const TaggedImpl<0, u32>,
            ),
            value,
            mode,
        );
    }
}

impl HashTableBase {
    /// Returns the number of elements in the hash table.
    #[inline]
    pub unsafe fn NumberOfElements(this: *const Self) -> u32 {
        Cast_Smi_Object_Tagged(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                &raw const (*this).base.base,
                Self::kNumberOfElementsIndex as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
        .value() as u32
    }

    /// Returns the number of deleted elements in the hash table.
    #[inline]
    pub unsafe fn NumberOfDeletedElements(this: *const Self) -> u32 {
        Cast_Smi_Object_Tagged(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                &raw const (*this).base.base,
                Self::kNumberOfDeletedElementsIndex as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
        .value() as u32
    }

    /// Returns the capacity of the hash table.
    #[inline]
    pub unsafe fn Capacity(this: *const Self) -> u32 {
        Cast_Smi_Object_Tagged(
            <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
                &raw const (*this).base.base,
                Self::kCapacityIndex as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
        .value() as u32
    }

    #[inline]
    pub unsafe fn IterateEntries(this: *const Self) -> InternalIndex_Range {
        InternalIndex_Range::new(Self::Capacity(this) as usize)
    }

    /// ElementAdded should be called whenever an element is added to a
    /// hash table.
    #[inline]
    pub unsafe fn ElementAdded(this: *mut Self) {
        Self::SetNumberOfElements(this, Self::NumberOfElements(this).wrapping_add(1) as i32);
    }

    /// ElementRemoved should be called whenever an element is removed from
    /// a hash table.
    #[inline]
    pub unsafe fn ElementRemoved(this: *mut Self) {
        Self::SetNumberOfElements(this, Self::NumberOfElements(this).wrapping_sub(1) as i32);
        Self::SetNumberOfDeletedElements(this, Self::NumberOfDeletedElements(this).wrapping_add(1) as i32);
    }

    #[inline]
    pub unsafe fn ElementsRemoved(this: *mut Self, n: i32) {
        Self::SetNumberOfElements(this, (Self::NumberOfElements(this) as i32).wrapping_sub(n));
        Self::SetNumberOfDeletedElements(this, (Self::NumberOfDeletedElements(this) as i32).wrapping_add(n));
    }

    /// Computes the required capacity for a table holding the given
    /// number of elements. May be more than HashTable::kMaxCapacity.
    #[inline]
    pub unsafe fn ComputeCapacity(at_least_space_for: u32) -> u32 {
        // Add 50% slack to make slot collisions sufficiently unlikely.
        // See matching computation in HashTable::HasSufficientCapacityToAdd().
        // Must be kept in sync with CodeStubAssembler::HashTableComputeCapacity().
        let raw_cap = at_least_space_for.wrapping_add(at_least_space_for >> 1);
        let capacity = bit_ceil_u32(raw_cap);
        capacity.max(Self::kMinCapacity)
    }

    /// Set the number of elements in the hash table after a bulk of elements was
    /// added.
    #[inline]
    pub unsafe fn SetInitialNumberOfElements(this: *mut Self, nof: i32) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            &raw mut (*this).base.base,
            Self::kNumberOfElementsIndex as u32,
            Smi::FromInt(nof),
        );
    }

    /// Update the number of elements in the hash table.
    #[inline]
    pub unsafe fn SetNumberOfElements(this: *mut Self, nof: i32) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            &raw mut (*this).base.base,
            Self::kNumberOfElementsIndex as u32,
            Smi::FromInt(nof),
        );
    }

    /// Update the number of deleted elements in the hash table.
    #[inline]
    pub unsafe fn SetNumberOfDeletedElements(this: *mut Self, nod: i32) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            &raw mut (*this).base.base,
            Self::kNumberOfDeletedElementsIndex as u32,
            Smi::FromInt(nod),
        );
    }
}

impl<Derived: Copy, ShapeT: Copy> HashTable<Derived, ShapeT> {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle<Map> {
        DirectHandle::<Map>::internal_new_T_674_84c5b::<ReadOnly<Map>>(RootsTable::hash_table_map(roots))
    }

    #[inline]
    pub unsafe fn FindEntry_DirectHandle_Name<const N: bool, const M: i32, const K: i32>(
        this: *mut Self,
        isolate: *mut Isolate,
        key: DirectHandle<Name>,
    ) -> InternalIndex {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Self::internal_FindEntry_ReadOnlyRoots_DirectHandle_Name_i32_6d681::<N, M, K>(
            this,
            roots,
            key,
            BaseNameDictionaryShape::Hash(roots, key) as i32,
        )
    }

    #[inline]
    pub unsafe fn FindEntry<const N: i32, const M: i32>(
        this: *mut Self,
        isolate: *mut Isolate,
        key: u32,
    ) -> InternalIndex {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Self::FindEntry_ReadOnlyRoots_u32_i32::<N, M>(
            this,
            roots,
            key,
            NumberDictionaryBaseShape::Hash(roots, key) as i32,
        )
    }

    /// Find entry for key otherwise return kNotFound.
    #[inline]
    pub unsafe fn internal_FindEntry_ReadOnlyRoots_DirectHandle_Name_i32_6d681<
        const N: bool,
        const M: i32,
        const K: i32,
    >(
        this: *mut Self,
        roots: ReadOnlyRoots,
        key: DirectHandle<Name>,
        hash: i32,
    ) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry =
            Self::internal_FirstProbe_u32_u32_60065::<{ kDoHashSpreading }, { kHashBits }>(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::internal_KeyAt_InternalIndex_11b59::<M, K>(this, entry);
                // Empty entry. Uses raw unchecked accessors because it is called by the
                // string table during bootstrapping.
                if IsUndefined(element) {
                    return InternalIndex::NotFound();
                }
                if N && IsTheHole(element) {
                    break 'next;
                }
                if BaseNameDictionaryShape::IsMatch(key, element) {
                    return entry;
                }
            }
            entry = HashTableBase::NextProbe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn FindEntry_ReadOnlyRoots_u32_i32<const N: i32, const M: i32>(
        this: *mut Self,
        roots: ReadOnlyRoots,
        key: u32,
        hash: i32,
    ) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry =
            Self::internal_FirstProbe_u32_u32_60065::<{ kDoHashSpreading }, { kHashBits }>(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::internal_KeyAt_InternalIndex_11b59::<N, M>(this, entry);
                // Empty entry. Uses raw unchecked accessors because it is called by the
                // string table during bootstrapping.
                if IsUndefined(element) {
                    return InternalIndex::NotFound();
                }
                if NumberDictionaryBaseShape::kMatchNeedsHoleCheck && IsTheHole(element) {
                    break 'next;
                }
                if NumberDictionaryBaseShape::IsMatch(key, element) {
                    return entry;
                }
            }
            entry = HashTableBase::NextProbe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn internal_FindEntry_ReadOnlyRoots_DirectHandle_Object_i32_c708b<const N: i32>(
        this: *mut Self,
        roots: ReadOnlyRoots,
        key: DirectHandle<Object>,
        hash: i32,
    ) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry = Self::internal_FirstProbe_u32_u32_60065::<
            { ObjectHashTableShape::kDoHashSpreading },
            { ObjectHashTableShape::kHashBits },
        >(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::internal_KeyAt_InternalIndex_11b59::<N, { kElementsStartIndex }>(this, entry);
                // Empty entry. Uses raw unchecked accessors because it is called by the
                // string table during bootstrapping.
                if IsUndefined(element) {
                    return InternalIndex::NotFound();
                }
                if ObjectHashTableShapeBase::kMatchNeedsHoleCheck && IsTheHole(element) {
                    break 'next;
                }
                if ObjectHashTableShapeBase::IsMatch(key, element) {
                    return entry;
                }
            }
            entry = HashTableBase::NextProbe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }

    pub unsafe fn internal_FindInsertionEntry_Isolate_ptr_u32_171_35ba7<
        const N: bool,
        const M: u32,
        const K: i32,
        const L: i32,
    >(
        this: *mut Self,
        isolate: *mut Isolate,
        hash: u32,
    ) -> InternalIndex {
        Self::internal_FindInsertionEntry_ReadOnlyRoots_u32_d1f91::<N, M, K, L>(
            this,
            ReadOnlyRoots::new_Isolate_ptr(isolate),
            hash,
        )
    }

    pub unsafe fn internal_FindInsertionEntry_Isolate_ptr_u32_171_97c5f<
        const N: bool,
        const M: u32,
        const K: i32,
        const L: i32,
    >(
        this: *mut Self,
        isolate: *mut Isolate,
        hash: u32,
    ) -> InternalIndex {
        Self::internal_FindInsertionEntry_ReadOnlyRoots_u32_cec1d::<N, M, K, L>(
            this,
            ReadOnlyRoots::new_Isolate_ptr(isolate),
            hash,
        )
    }

    /// Returns whether k is a real key.  The hole and undefined are not allowed as
    /// keys and can be used to indicate missing or deleted elements.
    #[inline]
    pub unsafe fn IsKey(roots: ReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined(k) && !IsTheHole(k)
    }

    #[inline]
    pub unsafe fn IsKey_EarlyReadOnlyRoots(roots: EarlyReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined_EarlyReadOnlyRoots(k, roots) && !IsTheHole_EarlyReadOnlyRoots(k, roots)
    }

    #[inline]
    pub unsafe fn internal_ToKey_ReadOnlyRoots_InternalIndex_Tagged_Object_ptr_2025b<
        T: Copy,
        const N: i32,
        const M: i32,
    >(
        this: *mut Self,
        roots: ReadOnlyRoots,
        entry: InternalIndex,
        out_k: *mut Tagged_Object,
    ) -> bool {
        let k = Self::internal_KeyAt_InternalIndex_11b59::<N, M>(this, entry);
        if !Self::IsKey(roots, k) {
            return false;
        }
        *out_k = BaseShape::<T>::Unwrap(k);
        true
    }

    #[inline]
    pub unsafe fn internal_ToKey_ReadOnlyRoots_InternalIndex_Tagged_Object_ptr_41877<
        T: Copy,
        const N: i32,
        const M: i32,
    >(
        this: *mut Self,
        roots: ReadOnlyRoots,
        entry: InternalIndex,
        out_k: *mut Tagged_Object,
    ) -> bool {
        let k = Self::internal_KeyAt_InternalIndex_a94f5::<N, M>(this, entry);
        if !Self::IsKey(roots, k) {
            return false;
        }
        *out_k = BaseShape::<T>::Unwrap(k);
        true
    }

    #[inline]
    pub unsafe fn internal_ToKey_InternalIndex_Tagged_Object_ptr_e859f<T: Copy, const N: i32, const M: i32>(
        this: *mut Self,
        entry: InternalIndex,
        out_k: *mut Tagged_Object,
    ) -> bool {
        let k = Self::internal_KeyAt_InternalIndex_11b59::<N, M>(this, entry);
        if !Self::IsKey(GetReadOnlyRoots(), k) {
            return false;
        }
        *out_k = BaseShape::<T>::Unwrap(k);
        true
    }

    #[inline]
    pub unsafe fn internal_ToKey_InternalIndex_Tagged_Object_ptr_b5049<T: Copy, const N: i32, const M: i32>(
        this: *mut Self,
        entry: InternalIndex,
        out_k: *mut Tagged_Object,
    ) -> bool {
        let k = Self::internal_KeyAt_InternalIndex_a94f5::<N, M>(this, entry);
        if !Self::IsKey(GetReadOnlyRoots(), k) {
            return false;
        }
        *out_k = BaseShape::<T>::Unwrap(k);
        true
    }

    /// Returns the key at entry.
    #[inline]
    pub unsafe fn internal_KeyAt_InternalIndex_11b59<const N: i32, const M: i32>(
        this: *mut Self,
        entry: InternalIndex,
    ) -> Tagged_Object {
        <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            &raw const (*this).base.base.base,
            (Self::internal_EntryToIndex_InternalIndex_1ad61::<N, M>(entry) + kEntryKeyIndex) as u32,
        )
    }

    #[inline]
    pub unsafe fn internal_KeyAt_InternalIndex_a94f5<const N: i32, const M: i32>(
        this: *mut Self,
        entry: InternalIndex,
    ) -> Tagged_Object {
        <TaggedArrayBase<FixedArray, Object>>::internal_get_u32_const_e54c5(
            &raw const (*this).base.base.base,
            (Self::internal_EntryToIndex_InternalIndex_74eb3::<N, M>(entry) + kEntryKeyIndex) as u32,
        )
    }

    #[inline]
    pub unsafe fn internal_KeyAt_InternalIndex_RelaxedLoadTag_4f901<const N: i32, const M: i32>(
        this: *mut Self,
        entry: InternalIndex,
        tag: RelaxedLoadTag,
    ) -> Tagged_Object {
        <TaggedArrayBase<FixedArray, Object>>::get_RelaxedLoadTag(
            &raw const (*this).base.base.base,
            (Self::internal_EntryToIndex_InternalIndex_1ad61::<N, M>(entry) + kEntryKeyIndex) as u32,
            tag,
        )
    }

    #[inline]
    pub unsafe fn internal_KeyAt_InternalIndex_RelaxedLoadTag_813ab<const N: i32, const M: i32>(
        this: *mut Self,
        entry: InternalIndex,
        tag: RelaxedLoadTag,
    ) -> Tagged_Object {
        <TaggedArrayBase<FixedArray, Object>>::get_RelaxedLoadTag(
            &raw const (*this).base.base.base,
            (Self::internal_EntryToIndex_InternalIndex_74eb3::<N, M>(entry) + kEntryKeyIndex) as u32,
            tag,
        )
    }

    #[inline]
    pub unsafe fn internal_SetKeyAt_InternalIndex_Tagged_Object_WriteBarrierMode_1f6db<const N: i32, const M: i32>(
        this: *mut Self,
        entry: InternalIndex,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) {
        Self::set_key_WriteBarrierMode(
            this,
            Self::internal_EntryToIndex_InternalIndex_1ad61::<N, M>(entry),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn internal_SetKeyAt_InternalIndex_Tagged_Object_WriteBarrierMode_17235<const N: i32, const M: i32>(
        this: *mut Self,
        entry: InternalIndex,
        value: Tagged_Object,
        mode: WriteBarrierMode,
    ) {
        Self::set_key_WriteBarrierMode(
            this,
            Self::internal_EntryToIndex_InternalIndex_74eb3::<N, M>(entry),
            value,
            mode,
        );
    }

    #[inline]
    pub unsafe fn set_key(this: *mut Self, index: i32, value: Tagged_Object) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base as *mut TaggedArrayBase<FixedArray, Object>,
            index as u32,
            value,
            kDefaultMode,
        );
    }

    #[inline]
    pub unsafe fn set_key_WriteBarrierMode(this: *mut Self, index: i32, value: Tagged_Object, mode: WriteBarrierMode) {
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            &raw mut (*this).base.base as *mut TaggedArrayBase<FixedArray, Object>,
            index as u32,
            value,
            mode,
        );
    }

    /// Sets the capacity of the hash table.
    #[inline]
    pub unsafe fn SetCapacity(this: *mut Self, capacity: u32) {
        // To scale a computed hash code to fit within the hash table, we
        // use bit-wise AND with a mask, so the capacity must be positive
        // and non-zero.
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            &raw mut (*this).base.base.base,
            HashTableBase::kCapacityIndex as u32,
            Smi::FromInt(capacity as i32),
        );
    }

    /// Returns probe entry.
    #[inline]
    pub unsafe fn internal_FirstProbe_u32_u32_60065<const N: bool, const M: u32>(
        hash: u32,
        size: u32,
    ) -> InternalIndex {
        if !N || size <= 1 << M {
            return InternalIndex::new((hash & size.wrapping_sub(1)) as usize);
        }
        // If the hash only has N bits and size is large, the hashes will all be
        // clustered at the beginning of the hash table. This distributes the
        // items more evenly and makes the lookup chains shorter.
        let coefficient = size >> M;
        InternalIndex::new((hash.wrapping_mul(coefficient) & (size - 1)) as usize)
    }

    /// Returns the index for an entry (of the key)
    #[inline]
    pub unsafe fn internal_EntryToIndex_InternalIndex_1ad61<const N: i32, const M: i32>(entry: InternalIndex) -> i32 {
        entry.as_int().wrapping_mul(N).wrapping_add(M)
    }

    #[inline]
    pub unsafe fn internal_EntryToIndex_InternalIndex_74eb3<const N: i32, const M: i32>(entry: InternalIndex) -> i32 {
        (entry.as_int() * N).wrapping_add(M)
    }

    /// Returns the entry for an index (of the key)
    #[inline]
    pub unsafe fn internal_IndexToEntry_i32_d6ab1<const N: i32, const M: i32>(index: i32) -> InternalIndex {
        InternalIndex::new((index.wrapping_sub(N) / M) as usize)
    }

    #[inline]
    pub unsafe fn internal_IndexToEntry_i32_722b3<const N: i32>(index: i32) -> InternalIndex {
        InternalIndex::new(index.wrapping_sub(N) as usize)
    }

    /// Returns the index for a slot address in the object.
    #[inline]
    pub unsafe fn SlotToIndex(object: usize, slot: usize) -> i32 {
        (slot.wrapping_sub(object).wrapping_sub(size_of::<HashTableBase>()) / kTaggedSize as usize) as i32
    }
}

impl NameToIndexHashTable {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle<Map> {
        DirectHandle::<Map>::internal_new_T_674_84c5b::<ReadOnly<Map>>(RootsTable::name_to_index_hash_table_map(roots))
    }
}

impl RegisteredSymbolTable {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle<Map> {
        DirectHandle::<Map>::internal_new_T_674_84c5b::<ReadOnly<Map>>(RootsTable::registered_symbol_table_map(roots))
    }
}

impl EphemeronHashTable {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> Handle<Map> {
        Handle::<Map>::new_T_172::<ReadOnly<Map>>(RootsTable::ephemeron_hash_table_map(roots))
    }
}

impl HashTable<CompilationCacheTable, CompilationCacheShape> {
    #[inline]
    pub unsafe fn FindEntry_Isolate_HashTableKey_ptr(
        this: *mut Self,
        isolate: *mut Isolate,
        key: *mut HashTableKey,
    ) -> InternalIndex {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Self::FindEntry_ReadOnlyRoots_HashTableKey_ptr_i32(
            this,
            roots,
            key,
            CompilationCacheShape::Hash(roots, key) as i32,
        )
    }

    #[inline]
    pub unsafe fn FindEntry_ReadOnlyRoots_HashTableKey_ptr_i32(
        this: *mut Self,
        roots: ReadOnlyRoots,
        key: *mut HashTableKey,
        hash: i32,
    ) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry = Self::internal_FirstProbe_u32_u32_60065::<
            { CompilationCacheShape::kDoHashSpreading },
            { CompilationCacheShape::kHashBits },
        >(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::internal_KeyAt_InternalIndex_11b59::<
                    { Self::internal_kEntrySize_faf8b },
                    { Self::internal_kElementsStartIndex_ba28f },
                >(this, entry);
                // Empty entry. Uses raw unchecked accessors because it is called by the
                // string table during bootstrapping.
                if IsUndefined(element) {
                    return InternalIndex::NotFound();
                }
                if CompilationCacheShape::kMatchNeedsHoleCheck && IsTheHole(element) {
                    break 'next;
                }
                if CompilationCacheShape::IsMatch(key, element) {
                    return entry;
                }
            }
            entry = HashTableBase::NextProbe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }

    pub const internal_kElementsStartIndex_ba28f: i32 =
        HashTableBase::kPrefixStartIndex + CompilationCacheShape::kPrefixSize;

    pub const internal_kEntrySize_faf8b: i32 = CompilationCacheShape::kEntrySize;
}

impl HashTable<GlobalDictionary, GlobalDictionaryShape> {
    #[inline]
    pub unsafe fn FindEntry_Isolate_DirectHandle_Name(
        this: *mut Self,
        isolate: *mut Isolate,
        key: DirectHandle<Name>,
    ) -> InternalIndex {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Self::internal_FindEntry_ReadOnlyRoots_DirectHandle_Name_i32_f81c2(
            this,
            roots,
            key,
            BaseNameDictionaryShape::Hash(roots, key) as i32,
        )
    }

    #[inline]
    pub unsafe fn internal_FindEntry_ReadOnlyRoots_DirectHandle_Name_i32_f81c2(
        this: *mut Self,
        roots: ReadOnlyRoots,
        key: DirectHandle<Name>,
        hash: i32,
    ) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry =
            Self::internal_FirstProbe_u32_u32_60065::<{ kDoHashSpreading }, { kHashBits }>(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::internal_KeyAt_InternalIndex_a94f5::<
                    { Self::internal_kEntrySize_99153 },
                    { Self::internal_kElementsStartIndex_1c5bf },
                >(this, entry);
                // Empty entry. Uses raw unchecked accessors because it is called by the
                // string table during bootstrapping.
                if IsUndefined(element) {
                    return InternalIndex::NotFound();
                }
                if GlobalDictionaryShape::kMatchNeedsHoleCheck && IsTheHole(element) {
                    break 'next;
                }
                if GlobalDictionaryShape::IsMatch(key, element) {
                    return entry;
                }
            }
            entry = HashTableBase::NextProbe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn internal_ToKey_ReadOnlyRoots_InternalIndex_Tagged_Object_ptr_636b0(
        this: *mut Self,
        roots: ReadOnlyRoots,
        entry: InternalIndex,
        out_k: *mut Tagged_Object,
    ) -> bool {
        let k = Self::internal_KeyAt_InternalIndex_a94f5::<
            { Self::internal_kEntrySize_99153 },
            { Self::internal_kElementsStartIndex_1c5bf },
        >(this, entry);
        if !Self::IsKey(roots, k) {
            return false;
        }
        *out_k = GlobalDictionaryShape::Unwrap(k);
        true
    }

    #[inline]
    pub unsafe fn internal_ToKey_InternalIndex_Tagged_Object_ptr_ed610(
        this: *mut Self,
        entry: InternalIndex,
        out_k: *mut Tagged_Object,
    ) -> bool {
        let k = Self::internal_KeyAt_InternalIndex_a94f5::<
            { Self::internal_kEntrySize_99153 },
            { Self::internal_kElementsStartIndex_1c5bf },
        >(this, entry);
        if !Self::IsKey(GetReadOnlyRoots(), k) {
            return false;
        }
        *out_k = GlobalDictionaryShape::Unwrap(k);
        true
    }

    pub const internal_kElementsStartIndex_1c5bf: i32 =
        HashTableBase::kPrefixStartIndex + GlobalDictionaryShape::kPrefixSize;

    pub const internal_kEntrySize_99153: i32 = GlobalDictionaryShape::kEntrySize;

    pub const internal_kElementsStartOffset_217ea: i32 = 28;
}

impl HashTable<NameDictionary, NameDictionaryShape> {
    #[inline]
    pub unsafe fn FindEntry_LocalIsolate_DirectHandle_Name(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        key: DirectHandle<Name>,
    ) -> InternalIndex {
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        Self::internal_FindEntry_ReadOnlyRoots_DirectHandle_Name_i32_6d681::<
            { NameDictionaryShape::kMatchNeedsHoleCheck },
            { Self::internal_kEntrySize_247f6 },
            { Self::internal_kElementsStartIndex_b4dfd },
        >(this, roots, key, BaseNameDictionaryShape::Hash(roots, key) as i32)
    }

    pub const internal_kElementsStartIndex_b4dfd: i32 =
        HashTableBase::kPrefixStartIndex + NameDictionaryShape::kPrefixSize;

    pub const internal_kEntrySize_247f6: i32 = NameDictionaryShape::kEntrySize;

    pub const internal_kElementsStartOffset_aff25: i32 = 32;

    pub const kMaxRegularCapacity: i32 = kMaxRegularHeapObjectSize / 32;
}

impl HashTable<NumberDictionary, NumberDictionaryShape> {
    #[inline]
    pub unsafe fn FindEntry_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate, key: u32) -> InternalIndex {
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        Self::FindEntry_ReadOnlyRoots_u32_i32::<
            { Self::internal_kEntrySize_55820 },
            { Self::internal_kElementsStartIndex_d9bd7 },
        >(this, roots, key, NumberDictionaryBaseShape::Hash(roots, key) as i32)
    }

    pub const internal_kElementsStartIndex_d9bd7: i32 =
        HashTableBase::kPrefixStartIndex + NumberDictionaryShape::kPrefixSize;

    pub const internal_kEntrySize_55820: i32 = NumberDictionaryShape::kEntrySize;

    pub const internal_kElementsStartOffset_c9058: i32 = 24;
}

impl HashTable<RegisteredSymbolTable, RegisteredSymbolTableShape> {
    #[inline]
    pub unsafe fn FindEntry_Isolate_DirectHandle_String_(
        this: *mut Self,
        isolate: *mut Isolate,
        key: DirectHandle<String_>,
    ) -> InternalIndex {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Self::FindEntry_ReadOnlyRoots_DirectHandle_String__i32(
            this,
            roots,
            key,
            RegisteredSymbolTableShape::Hash(roots, key) as i32,
        )
    }

    #[inline]
    pub unsafe fn FindEntry_ReadOnlyRoots_DirectHandle_String__i32(
        this: *mut Self,
        roots: ReadOnlyRoots,
        key: DirectHandle<String_>,
        hash: i32,
    ) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry = Self::internal_FirstProbe_u32_u32_60065::<
            { RegisteredSymbolTableShape::kDoHashSpreading },
            { RegisteredSymbolTableShape::kHashBits },
        >(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::internal_KeyAt_InternalIndex_11b59::<
                    { Self::internal_kEntrySize_28394 },
                    { Self::internal_kElementsStartIndex_cb8d6 },
                >(this, entry);
                // Empty entry. Uses raw unchecked accessors because it is called by the
                // string table during bootstrapping.
                if IsUndefined(element) {
                    return InternalIndex::NotFound();
                }
                if RegisteredSymbolTableShape::kMatchNeedsHoleCheck && IsTheHole(element) {
                    break 'next;
                }
                if RegisteredSymbolTableShape::IsMatch(key, element) {
                    return entry;
                }
            }
            entry = HashTableBase::NextProbe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }

    pub const internal_kElementsStartIndex_cb8d6: i32 =
        HashTableBase::kPrefixStartIndex + RegisteredSymbolTableShape::kPrefixSize;

    pub const internal_kEntrySize_28394: i32 = RegisteredSymbolTableShape::kEntrySize;
}

impl HashTable<StringSet, StringSetShape> {
    #[inline]
    pub unsafe fn FindEntry_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        key: internal_Tagged_c3d49<String_>,
    ) -> InternalIndex {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Self::FindEntry_ReadOnlyRoots_Tagged_String__i32(this, roots, key, StringSetShape::Hash(roots, key) as i32)
    }

    #[inline]
    pub unsafe fn FindEntry_ReadOnlyRoots_Tagged_String__i32(
        this: *mut Self,
        roots: ReadOnlyRoots,
        key: internal_Tagged_c3d49<String_>,
        hash: i32,
    ) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry = Self::internal_FirstProbe_u32_u32_60065::<
            { StringSetShape::kDoHashSpreading },
            { StringSetShape::kHashBits },
        >(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::internal_KeyAt_InternalIndex_a94f5::<
                    { Self::internal_kEntrySize_30037 },
                    { Self::internal_kElementsStartIndex_24ae1 },
                >(this, entry);
                // Empty entry. Uses raw unchecked accessors because it is called by the
                // string table during bootstrapping.
                if IsUndefined(element) {
                    return InternalIndex::NotFound();
                }
                if StringSetShape::kMatchNeedsHoleCheck && IsTheHole(element) {
                    break 'next;
                }
                if StringSetShape::IsMatch(key, element) {
                    return entry;
                }
            }
            entry = HashTableBase::NextProbe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }

    pub const internal_kElementsStartIndex_24ae1: i32 = HashTableBase::kPrefixStartIndex + StringSetShape::kPrefixSize;

    pub const internal_kEntrySize_30037: i32 = StringSetShape::kEntrySize;
}

impl HashTable<EphemeronHashTable, EphemeronHashTableShape> {
    #[inline]
    pub unsafe fn internal_FindEntry_ReadOnlyRoots_DirectHandle_Object_i32_eba04(
        this: *mut Self,
        roots: ReadOnlyRoots,
        key: DirectHandle<Object>,
        hash: i32,
    ) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry = Self::internal_FirstProbe_u32_u32_b7059(hash as u32, capacity);
        loop {
            'next: {
                let element =
                    Self::internal_KeyAt_InternalIndex_11b59::<{ kEntrySize }, { kElementsStartIndex }>(this, entry);
                // Empty entry. Uses raw unchecked accessors because it is called by the
                // string table during bootstrapping.
                if IsUndefined(element) {
                    return InternalIndex::NotFound();
                }
                if ObjectHashTableShapeBase::kMatchNeedsHoleCheck && IsTheHole(element) {
                    break 'next;
                }
                if ObjectHashTableShapeBase::IsMatch(key, element) {
                    return entry;
                }
            }
            entry = HashTableBase::NextProbe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }

    pub unsafe fn FindInsertionEntry_Isolate(this: *mut Self, isolate: *mut Isolate, hash: u32) -> InternalIndex {
        Self::internal_FindInsertionEntry_ReadOnlyRoots_u32_286d0(this, ReadOnlyRoots::new_Isolate_ptr(isolate), hash)
    }

    #[inline]
    pub unsafe fn internal_FirstProbe_u32_u32_b7059(hash: u32, size: u32) -> InternalIndex {
        if !EphemeronHashTableShape::kDoHashSpreading || size <= 1 << *EphemeronHashTableShape_kHashBits.p() {
            return InternalIndex::new((hash & size.wrapping_sub(1)) as usize);
        }
        // If the hash only has N bits and size is large, the hashes will all be
        // clustered at the beginning of the hash table. This distributes the
        // items more evenly and makes the lookup chains shorter.
        let coefficient = size >> *EphemeronHashTableShape_kHashBits.p();
        InternalIndex::new((hash.wrapping_mul(coefficient) & (size - 1)) as usize)
    }
}

impl HashTable<NameToIndexHashTable, NameToIndexShape> {
    #[inline]
    pub unsafe fn FindEntry_ReadOnlyRoots_Tagged_Name_i32(
        this: *mut Self,
        roots: ReadOnlyRoots,
        key: internal_Tagged_c3d49<Name>,
        hash: i32,
    ) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry = Self::internal_FirstProbe_u32_u32_60065::<
            { NameToIndexShape::kDoHashSpreading },
            { NameToIndexShape::kHashBits },
        >(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::internal_KeyAt_InternalIndex_11b59::<
                    { Self::internal_kEntrySize_e199b },
                    { Self::internal_kElementsStartIndex_6ed33 },
                >(this, entry);
                // Empty entry. Uses raw unchecked accessors because it is called by the
                // string table during bootstrapping.
                if IsUndefined(element) {
                    return InternalIndex::NotFound();
                }
                if NameToIndexShape::kMatchNeedsHoleCheck && IsTheHole(element) {
                    break 'next;
                }
                if NameToIndexShape::IsMatch(key, element) {
                    return entry;
                }
            }
            entry = HashTableBase::NextProbe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }

    pub unsafe fn FindInsertionEntry_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        hash: u32,
    ) -> InternalIndex {
        Self::internal_FindInsertionEntry_ReadOnlyRoots_u32_d1f91::<
            { NameToIndexShape::kDoHashSpreading },
            { NameToIndexShape::kHashBits },
            { Self::internal_kEntrySize_e199b },
            { Self::internal_kElementsStartIndex_6ed33 },
        >(this, ReadOnlyRoots::new_LocalIsolate_ptr(isolate), hash)
    }

    pub const internal_kElementsStartIndex_6ed33: i32 =
        HashTableBase::kPrefixStartIndex + NameToIndexShape::kPrefixSize;

    pub const internal_kEntrySize_e199b: i32 = NameToIndexShape::kEntrySize;
}

impl HashTable<ObjectHashSet, ObjectHashSetShape> {
    #[inline]
    pub unsafe fn internal_FindEntry_ReadOnlyRoots_DirectHandle_Object_i32_5abd0(
        this: *mut Self,
        roots: ReadOnlyRoots,
        key: DirectHandle<Object>,
        hash: i32,
    ) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry = Self::internal_FirstProbe_u32_u32_60065::<
            { ObjectHashTableShape::kDoHashSpreading },
            { ObjectHashTableShape::kHashBits },
        >(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::internal_KeyAt_InternalIndex_a94f5::<
                    { Self::internal_kEntrySize_12a2c },
                    { Self::internal_kElementsStartIndex_d7850 },
                >(this, entry);
                // Empty entry. Uses raw unchecked accessors because it is called by the
                // string table during bootstrapping.
                if IsUndefined(element) {
                    return InternalIndex::NotFound();
                }
                if ObjectHashTableShapeBase::kMatchNeedsHoleCheck && IsTheHole(element) {
                    break 'next;
                }
                if ObjectHashTableShapeBase::IsMatch(key, element) {
                    return entry;
                }
            }
            entry = HashTableBase::NextProbe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }

    pub const internal_kElementsStartIndex_d7850: i32 =
        HashTableBase::kPrefixStartIndex + ObjectHashSetShape::kPrefixSize;

    pub const internal_kEntrySize_12a2c: i32 = ObjectHashSetShape::kEntrySize;
}

impl ObjectHashSet {
    #[inline]
    pub unsafe fn Has_i32(this: *mut Self, isolate: *mut Isolate, key: DirectHandle<Object>, hash: i32) -> bool {
        HashTable::<Self, ObjectHashSetShape>::internal_FindEntry_ReadOnlyRoots_DirectHandle_Object_i32_5abd0(
            this as *mut HashTable<Self, ObjectHashSetShape>,
            ReadOnlyRoots::new_Isolate_ptr(isolate),
            key,
            hash,
        )
        .is_found()
    }

    #[inline]
    pub unsafe fn Has(this: *mut Self, isolate: *mut Isolate, key: DirectHandle<Object>) -> bool {
        let hash = Object::GetHash(key.internal_op_deref_const_1a7e3());
        if !HeapObject::IsSmi_Object(hash) {
            return false;
        }
        HashTable::<Self, ObjectHashSetShape>::internal_FindEntry_ReadOnlyRoots_DirectHandle_Object_i32_5abd0(
            this as *mut HashTable<Self, ObjectHashSetShape>,
            ReadOnlyRoots::new_Isolate_ptr(isolate),
            key,
            Smi::ToInt(hash),
        )
        .is_found()
    }
}

impl ObjectHashTableShapeBase {
    #[inline]
    pub unsafe fn IsMatch(key: DirectHandle<Object>, other: Tagged_Object) -> bool {
        Object::SameValue(key.internal_op_deref_const_1a7e3(), other)
    }
}

impl RegisteredSymbolTableShape {
    #[inline]
    pub unsafe fn IsMatch(key: DirectHandle<String_>, value: Tagged_Object) -> bool {
        String_::Equals(
            key.op_arrow().internal_op_arrow_const_e867b().op_arrow(),
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(value, SourceLocation::CurrentIfDebug()),
        )
    }

    #[inline]
    pub unsafe fn Hash(roots: ReadOnlyRoots, key: DirectHandle<String_>) -> u32 {
        Name::EnsureHash(key.op_arrow().internal_op_arrow_const_e867b().op_arrow() as *mut Name)
    }

    #[inline]
    pub unsafe fn HashForObject(roots: ReadOnlyRoots, object: Tagged_Object) -> u32 {
        Name::EnsureHash(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<String_>(object, SourceLocation::CurrentIfDebug())
                .op_arrow() as *mut Name,
        )
    }
}

impl NameToIndexShape {
    #[inline]
    pub unsafe fn IsMatch(key: internal_Tagged_c3d49<Name>, other: Tagged_Object) -> bool {
        key.base.base.op_eq::<1>(other.base)
    }

    #[inline]
    pub unsafe fn HashForObject(roots: ReadOnlyRoots, other: Tagged_Object) -> u32 {
        Name::hash(
            internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(other, SourceLocation::CurrentIfDebug())
                .op_arrow(),
        )
    }

    #[inline]
    pub unsafe fn Hash(roots: ReadOnlyRoots, key: internal_Tagged_c3d49<Name>) -> u32 { Name::hash(key.op_arrow()) }
}

impl ObjectHashTableShapeBase {
    #[inline]
    pub unsafe fn Hash(roots: ReadOnlyRoots, key: DirectHandle<Object>) -> u32 {
        Smi::ToInt(Object::GetHash(key.internal_op_deref_const_1a7e3())) as u32
    }

    #[inline]
    pub unsafe fn HashForObject(roots: ReadOnlyRoots, other: Tagged_Object) -> u32 {
        Smi::ToInt(Object::GetHash(other)) as u32
    }
}

impl NameToIndexHashTable {
    pub unsafe fn Add_Isolate(
        isolate: *mut Isolate,
        mut table: Handle<Self>,
        key: DirectHandle<Name>,
        index: i32,
    ) -> Handle<Self> {
        // Validate that the key is absent.
        // Check whether the dictionary should be extended.
        table = HashTable::<Self, NameToIndexShape>::EnsureCapacity_Isolate_Handle_Handle_NameToIndexHashTable(
            isolate,
            table,
            1,
            allocation_type::kYoung,
        );
        let raw_table = table.internal_op_deref_const_a21ff();
        // Compute the key object.
        let entry = HashTable::<Self, NameToIndexShape>::internal_FindInsertionEntry_Isolate_ptr_u32_171_35ba7::<
            { NameToIndexShape::kDoHashSpreading },
            { NameToIndexShape::kHashBits },
            { HashTable::<Self, NameToIndexShape>::internal_kEntrySize_e199b },
            { HashTable::<Self, NameToIndexShape>::internal_kElementsStartIndex_6ed33 },
        >(
            raw_table.op_arrow() as *mut HashTable<Self, NameToIndexShape>,
            isolate,
            Name::hash(key.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            raw_table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            HashTable::<Self, NameToIndexShape>::internal_EntryToIndex_InternalIndex_1ad61::<
                { HashTable::<Self, NameToIndexShape>::internal_kEntrySize_e199b },
                { HashTable::<Self, NameToIndexShape>::internal_kElementsStartIndex_6ed33 },
            >(entry) as u32,
            Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            raw_table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            Self::EntryToValueIndex(entry) as u32,
            Smi::FromInt(index),
        );
        HashTableBase::ElementAdded(raw_table.op_arrow() as *mut HashTableBase);
        table
    }

    pub unsafe fn Add_LocalIsolate(
        isolate: *mut LocalIsolate,
        mut table: Handle<Self>,
        key: DirectHandle<Name>,
        index: i32,
    ) -> Handle<Self> {
        // Validate that the key is absent.
        // Check whether the dictionary should be extended.
        table = HashTable::<Self, NameToIndexShape>::EnsureCapacity_LocalIsolate_Handle_Handle_NameToIndexHashTable(
            isolate,
            table,
            1,
            allocation_type::kYoung,
        );
        let raw_table = table.internal_op_deref_const_a21ff();
        // Compute the key object.
        let entry = HashTable::<Self, NameToIndexShape>::FindInsertionEntry_LocalIsolate(
            raw_table.op_arrow() as *mut HashTable<Self, NameToIndexShape>,
            isolate,
            Name::hash(key.op_arrow().internal_op_arrow_const_e867b().op_arrow()),
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_u32_Tagged_Object_WriteBarrierMode_46ff0(
            raw_table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            HashTable::<Self, NameToIndexShape>::internal_EntryToIndex_InternalIndex_1ad61::<
                { HashTable::<Self, NameToIndexShape>::internal_kEntrySize_e199b },
                { HashTable::<Self, NameToIndexShape>::internal_kElementsStartIndex_6ed33 },
            >(entry) as u32,
            Tagged_Object::new_TaggedImpl_1_usize(key.internal_op_deref_const_6bcd5().base.base),
            kDefaultMode,
        );
        <TaggedArrayBase<FixedArray, Object>>::internal_set_Object_enable_if_0_u32_Tagged_Smi_81_a8ca6(
            raw_table.op_arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            Self::EntryToValueIndex(entry) as u32,
            Smi::FromInt(index),
        );
        HashTableBase::ElementAdded(raw_table.op_arrow() as *mut HashTableBase);
        table
    }
}

// Has to be the last include (doesn't have include guards):

// HashTable is a subclass of FixedArray that implements a hash table
// that uses open addressing and quadratic probing.
//
// In order for the quadratic probing to work, elements that have not
// yet been used and elements that have been deleted are
// distinguished.  Probing continues when deleted elements are
// encountered and stops when unused elements are encountered.
//
// - Elements with key == undefined have not been used yet.
// - Elements with key == the_hole have been deleted.
//
// The hash table class is parameterized with a Shape.
// Shape must be a class with the following interface:
//   class ExampleShape {
//    public:
//     // Tells whether key matches other.
//     static bool IsMatch(Key key, Tagged<Object> other);
//     // Returns the hash value for key.
//     static uint32_t Hash(ReadOnlyRoots roots, Key key);
//     // Returns the hash value for object.
//     static uint32_t HashForObject(ReadOnlyRoots roots,
//                                   Tagged<Object> object);
//     // Convert key to an object.
//     static inline DirectHandle<Object> AsHandle(Isolate* isolate, Key key);
//     // The prefix size indicates number of elements in the beginning
//     // of the backing storage.
//     static const int kPrefixSize = ..;
//     // The Element size indicates number of elements per entry.
//     static const int kEntrySize = ..;
//     // Indicates whether IsMatch can deal with other being the_hole (a
//     // deleted entry).
//     static const bool kMatchNeedsHoleCheck = ..;
//   };
// The prefix size indicates an amount of memory in the
// beginning of the backing storage that can be used for non-element
// information by subclasses.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseShape<KeyT> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<KeyT>,
}

impl<KeyT: Copy> BaseShape<KeyT> {
    #[inline]
    pub unsafe fn Unwrap(key: Tagged_Object) -> Tagged_Object { key }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableBase {
    pub base: FixedArray,
}

impl HashTableBase {
    /// Note: these are currently Smi fields but treated as uint32_t.
    /// TODO(saelo): these really should be raw uint32_t fields and not Smis. This
    /// requires deriving from TaggedArrayBase instead of FixedArray (see also the
    /// TODO in HashTable below), then adding custom fields to the ShapeT, and
    /// finally providing a custom BodyDescriptor that skips over these fields.
    pub const kNumberOfElementsIndex: i32 = 0;

    pub const kNumberOfDeletedElementsIndex: i32 = 1;

    pub const kCapacityIndex: i32 = 2;

    pub const kPrefixStartIndex: i32 = 3;

    /// Minimum capacity for newly created hash tables.
    pub const kMinCapacity: u32 = 4;

    #[inline]
    pub unsafe fn NextProbe(last: InternalIndex, number: u32, size: u32) -> InternalIndex {
        InternalIndex::new((last.as_uint32().wrapping_add(number) & size.wrapping_sub(1)) as usize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTable<Derived, ShapeT> {
    pub base: HashTableBase,
    pub _of: std::marker::PhantomData<(Derived, ShapeT)>,
}

pub const kElementsStartIndex: i32 = HashTableBase::kPrefixStartIndex + ObjectHashTableShapeBase::kPrefixSize;

impl HashTable<SimpleNameDictionary, SimpleNameDictionaryShape> {
    pub const internal_kElementsStartIndex_862f2: i32 =
        HashTableBase::kPrefixStartIndex + SimpleNameDictionaryShape::kPrefixSize;

    pub const internal_kEntrySize_ee09f: i32 = SimpleNameDictionaryShape::kEntrySize;
}

impl HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape> {
    pub const internal_kElementsStartIndex_5cd57: i32 =
        HashTableBase::kPrefixStartIndex + SimpleNumberDictionaryShape::kPrefixSize;

    pub const internal_kEntrySize_2c7a7: i32 = SimpleNumberDictionaryShape::kEntrySize;
}

pub const kEntrySize: i32 = ObjectHashTableShapeBase::kEntrySize;

impl HashTable<ObjectTwoHashTable, ObjectMultiHashTableShape_2> {
    pub const internal_kEntrySize_36f10: i32 = ObjectMultiHashTableShape_2::kEntrySize;
}

const _: () = assert!(HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape_2>::internal_kEntrySize_36f10 > 0);

const _: () = assert!(HashTable::<NameToIndexHashTable, NameToIndexShape>::internal_kEntrySize_e199b > 0);

const _: () = assert!(HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::internal_kEntrySize_28394 > 0);

pub const kEntryKeyIndex: i32 = 0;

pub const kElementsStartOffset: i32 = 20;

pub static HashTable_0777_kElementsStartOffset_: rt::Const<i32> = rt::Const::new(kElementsStartOffset);

/// Maximal capacity of HashTable. Based on maximal length of underlying
/// FixedArray. Staying below kMaxCapacity also ensures that EntryToIndex
/// cannot overflow.
pub const internal_kMaxCapacity_4b0f4: u32 = 33554432;

pub const internal_kMaxCapacity_f9eeb: u32 = 67108864;

/// Don't shrink a HashTable below this capacity.
pub const kMinShrinkCapacity: i32 = 16;

/// Keep already-old hashtables in old space when growing above this capacity.
pub const kMinCapacityForOldGrowth: i32 = 256;

/// HashTableKey is an abstract superclass for virtual key behavior.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableKey_vtable {
    pub IsMatch: unsafe fn(*mut HashTableKey, usize) -> bool,
    pub destroy: unsafe fn(*mut HashTableKey),
    pub delete: unsafe fn(*mut HashTableKey),
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableKey {
    pub vptr: *const rt::Table,
    pub hash_: u32,
}

pub static HashTableKey_VTABLE: rt::Const<(rt::VTable<HashTableKey_vtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashTableKey_vtable {
        IsMatch: |p0, p1| rt::pure_virtual(),
        destroy: HashTableKey::dtor,
        delete: |p0| unsafe {
            HashTableKey::dtor(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

impl HashTableKey {
    #[inline]
    pub unsafe fn new(hash: u32) -> Self {
        Self { vptr: &raw const HashTableKey_VTABLE.0.0.slots as *const rt::Table, hash_: hash }
    }

    /// Returns the hash value for this key.
    /// Required.
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {}

    #[inline]
    pub unsafe fn Hash(this: *const Self) -> u32 { (*this).hash_ }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectHashTableShapeBase {
    pub _empty: u8,
}

impl ObjectHashTableShapeBase {
    pub const kPrefixSize: i32 = 0;

    pub const kEntryValueIndex: i32 = 1;

    pub const kEntrySize: i32 = 2;

    pub const kMatchNeedsHoleCheck: bool = false;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectHashTableShape {
    pub _empty: u8,
}

impl ObjectHashTableShape {
    /// TODO(marja): Investigate whether adding hash spreading here would help
    /// other use cases.
    pub const kDoHashSpreading: bool = false;

    pub const kHashBits: u32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronHashTableShape {
    pub _empty: u8,
}

impl EphemeronHashTableShape {
    /// To support large WeakMaps, spread the probes more evenly if the hash table
    /// is big and we don't have enough hash bits to cover it all. This needs to be
    /// in sync with code generated by WeakCollectionsBuiltinsAssembler.
    pub const kDoHashSpreading: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectHashTableBase<Derived, Shape> {
    pub base: HashTable<Derived, Shape>,
    pub _of: std::marker::PhantomData<(Derived, Shape)>,
}

impl<Derived: Copy, Shape: Copy> ObjectHashTableBase<Derived, Shape> {
    /// Returns the index to the value of an entry.
    #[inline]
    pub unsafe fn EntryToValueIndex(entry: InternalIndex) -> i32 {
        HashTable::<Derived, Shape>::internal_EntryToIndex_InternalIndex_1ad61::<{ kEntrySize }, { kElementsStartIndex }>(entry).wrapping_add(ObjectHashTableShapeBase::kEntryValueIndex)
    }
}

/// ObjectHashTable maps keys that are arbitrary objects to object values by
/// using the identity hash of the key for hashing purposes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectHashTable {
    pub base: ObjectHashTableBase<ObjectHashTable, ObjectHashTableShape>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronHashTable {
    pub base: ObjectHashTableBase<EphemeronHashTable, EphemeronHashTableShape>,
}

/// ObjectMultihashTable is a hash table that maps Object keys to N Object
/// values. The Object values are stored inline in the underlying FixedArray.
///
/// This is not a generic multimap where each key can map to a variable number of
/// values. Each key always maps to exactly N values.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectMultiHashTableShape_2 {
    pub _empty: u8,
}

impl ObjectMultiHashTableShape_2 {
    pub const kEntrySize: i32 = 1 + 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectMultiHashTableBase_ObjectTwoHashTable_2 {
    pub base: HashTable<ObjectTwoHashTable, ObjectMultiHashTableShape_2>,
}

impl ObjectMultiHashTableBase_ObjectTwoHashTable_2 {
    #[inline]
    pub unsafe fn EntryToValueIndexStart(entry: InternalIndex) -> i32 {
        HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape_2>::internal_EntryToIndex_InternalIndex_1ad61::<
            { HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape_2>::internal_kEntrySize_36f10 },
            { kElementsStartIndex },
        >(entry)
        .wrapping_add(ObjectHashTableShapeBase::kEntryValueIndex)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTwoHashTable {
    pub base: ObjectMultiHashTableBase_ObjectTwoHashTable_2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectHashSetShape {
    pub _empty: u8,
}

impl ObjectHashSetShape {
    pub const kPrefixSize: i32 = 0;

    pub const kEntrySize: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectHashSet {
    pub base: HashTable<ObjectHashSet, ObjectHashSetShape>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameToIndexShape {
    pub _empty: u8,
}

impl NameToIndexShape {
    pub const kPrefixSize: i32 = 0;

    pub const kEntryValueIndex: i32 = 1;

    pub const kEntrySize: i32 = 2;

    pub const kMatchNeedsHoleCheck: bool = false;

    pub const kDoHashSpreading: bool = false;

    pub const kHashBits: u32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameToIndexHashTable {
    pub base: HashTable<NameToIndexHashTable, NameToIndexShape>,
}

impl NameToIndexHashTable {
    pub const kEntryValueIndex: i32 = NameToIndexShape::kEntryValueIndex;

    #[inline]
    pub unsafe fn EntryToValueIndex(entry: InternalIndex) -> i32 {
        HashTable::<Self, NameToIndexShape>::internal_EntryToIndex_InternalIndex_1ad61::<
            { HashTable::<Self, NameToIndexShape>::internal_kEntrySize_e199b },
            { HashTable::<Self, NameToIndexShape>::internal_kElementsStartIndex_6ed33 },
        >(entry)
        .wrapping_add(NameToIndexShape::kEntryValueIndex)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisteredSymbolTableShape {
    pub _empty: u8,
}

impl RegisteredSymbolTableShape {
    pub const kPrefixSize: i32 = 0;

    pub const kEntryValueIndex: i32 = 1;

    pub const kEntrySize: i32 = 2;

    pub const kMatchNeedsHoleCheck: bool = false;

    pub const kDoHashSpreading: bool = false;

    pub const kHashBits: u32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisteredSymbolTable {
    pub base: HashTable<RegisteredSymbolTable, RegisteredSymbolTableShape>,
}

impl RegisteredSymbolTable {
    #[inline]
    pub unsafe fn EntryToValueIndex(entry: InternalIndex) -> i32 {
        HashTable::<Self, RegisteredSymbolTableShape>::internal_EntryToIndex_InternalIndex_1ad61::<
            { HashTable::<Self, RegisteredSymbolTableShape>::internal_kEntrySize_28394 },
            { HashTable::<Self, RegisteredSymbolTableShape>::internal_kElementsStartIndex_cb8d6 },
        >(entry)
        .wrapping_add(RegisteredSymbolTableShape::kEntryValueIndex)
    }
}

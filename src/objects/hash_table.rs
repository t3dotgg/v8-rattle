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
use crate::src::handles::handles::{
    DirectHandle_Map, DirectHandle_Name, DirectHandle_Object, DirectHandle_String_, Handle_Map,
    Handle_NameToIndexHashTable,
};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::casting::{Cast_Name_Object_Tagged, Cast_Smi_Object_Tagged, Cast_String__Object_Tagged};
use crate::src::objects::compilation_cache_table::CompilationCacheShape;
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::dictionary::{
    BaseDictionaryShape_DirectHandle_Name, BaseDictionaryShape_u32, BaseNameDictionaryShape, GlobalDictionaryShape,
    NameDictionaryShape, NumberDictionaryBaseShape, NumberDictionaryShape, SimpleNameDictionaryShape,
    SimpleNumberDictionaryShape,
};
use crate::src::objects::fixed_array::{FixedArray, TaggedArrayBase_FixedArray_Object};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::{InternalIndex, InternalIndex_Range};
use crate::src::objects::name::Name;
use crate::src::objects::objects::{EphemeronHashTableShape_kHashBits, Object, UPDATE_WRITE_BARRIER, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{
    IsTheHole, IsTheHole_EarlyReadOnlyRoots, IsUndefined, IsUndefined_EarlyReadOnlyRoots,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String_;
use crate::src::objects::string_set::StringSetShape;
use crate::src::objects::tagged::{
    Tagged_EphemeronHashTable, Tagged_Name, Tagged_NameToIndexHashTable, Tagged_Object, Tagged_String_,
};
use crate::src::objects::tagged_field::TaggedMember_Object;
use crate::src::objects::tagged_impl::TaggedImpl_0_u32;
use crate::src::roots::roots::{EarlyReadOnlyRoots, GetReadOnlyRoots, ReadOnlyRoots, RootsTable};

impl EphemeronHashTable {
    #[inline]
    pub unsafe fn set_key(this: *mut Self, index: i32, value: Tagged_Object) {
        TaggedMember_Object::Relaxed_Store_no_write_barrier(
            (FixedArray::objects(&raw mut (*this).base.base.base.base) as *mut TaggedMember_Object)
                .offset(index as isize),
            value,
        );
        WriteBarrier::ForEphemeronHashTable(
            Tagged_EphemeronHashTable::new_EphemeronHashTable_ptr(this),
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                (FixedArray::objects(&raw mut (*this).base.base.base.base) as *mut TaggedMember_Object)
                    .offset(index as isize) as *const TaggedImpl_0_u32,
            ),
            value,
            UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_key_WriteBarrierMode(this: *mut Self, index: i32, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedMember_Object::Relaxed_Store_no_write_barrier(
            (FixedArray::objects(&raw mut (*this).base.base.base.base) as *mut TaggedMember_Object)
                .offset(index as isize),
            value,
        );
        WriteBarrier::ForEphemeronHashTable(
            Tagged_EphemeronHashTable::new_EphemeronHashTable_ptr(this),
            CompressedObjectSlot::new_TaggedImpl_0_u32_ptr(
                (FixedArray::objects(&raw mut (*this).base.base.base.base) as *mut TaggedMember_Object)
                    .offset(index as isize) as *const TaggedImpl_0_u32,
            ),
            value,
            mode,
        );
    }
}

impl HashTableBase {
    #[inline]
    pub unsafe fn NumberOfElements(this: *const Self) -> u32 {
        Cast_Smi_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(&raw const (*this).base.base, Self::kNumberOfElementsIndex as u32),
            SourceLocation::CurrentIfDebug(),
        )
        .value() as u32
    }

    #[inline]
    pub unsafe fn NumberOfDeletedElements(this: *const Self) -> u32 {
        Cast_Smi_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(
                &raw const (*this).base.base,
                Self::kNumberOfDeletedElementsIndex as u32,
            ),
            SourceLocation::CurrentIfDebug(),
        )
        .value() as u32
    }

    #[inline]
    pub unsafe fn Capacity(this: *const Self) -> u32 {
        Cast_Smi_Object_Tagged(
            TaggedArrayBase_FixedArray_Object::get(&raw const (*this).base.base, Self::kCapacityIndex as u32),
            SourceLocation::CurrentIfDebug(),
        )
        .value() as u32
    }

    #[inline]
    pub unsafe fn IterateEntries(this: *const Self) -> InternalIndex_Range {
        InternalIndex_Range::new(Self::Capacity(this) as usize)
    }

    #[inline]
    pub unsafe fn ElementAdded(this: *mut Self) {
        Self::SetNumberOfElements(this, Self::NumberOfElements(this).wrapping_add(1) as i32);
    }

    #[inline]
    pub unsafe fn ElementRemoved(this: *mut Self) {
        Self::SetNumberOfElements(this, Self::NumberOfElements(this).wrapping_sub(1) as i32);
        Self::SetNumberOfDeletedElements(this, Self::NumberOfDeletedElements(this).wrapping_add(1) as i32);
    }

    #[inline]
    pub unsafe fn ElementsRemoved(this: *mut Self, n: i32) {
        Self::SetNumberOfElements(this, Self::NumberOfElements(this).wrapping_sub(n as u32) as i32);
        Self::SetNumberOfDeletedElements(this, Self::NumberOfDeletedElements(this).wrapping_add(n as u32) as i32);
    }

    // static
    #[inline]
    pub unsafe fn ComputeCapacity(at_least_space_for: u32) -> u32 {
        // Add 50% slack to make slot collisions sufficiently unlikely.
        // See matching computation in HashTable::HasSufficientCapacityToAdd().
        // Must be kept in sync with CodeStubAssembler::HashTableComputeCapacity().
        let raw_cap: u32 = at_least_space_for.wrapping_add(at_least_space_for >> 1);
        let capacity = bit_ceil_u32(raw_cap);
        capacity.max(Self::kMinCapacity)
    }

    #[inline]
    pub unsafe fn SetInitialNumberOfElements(this: *mut Self, nof: i32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base,
            Self::kNumberOfElementsIndex as u32,
            Smi::FromInt(nof),
        );
    }

    #[inline]
    pub unsafe fn SetNumberOfElements(this: *mut Self, nof: i32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base,
            Self::kNumberOfElementsIndex as u32,
            Smi::FromInt(nof),
        );
    }

    #[inline]
    pub unsafe fn SetNumberOfDeletedElements(this: *mut Self, nod: i32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base,
            Self::kNumberOfDeletedElementsIndex as u32,
            Smi::FromInt(nod),
        );
    }
}

impl HashTable_88c7 {
    // static
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle_Map {
        DirectHandle_Map::new_ReadOnly_Map(RootsTable::hash_table_map(roots))
    }
}

impl HashTable_0777 {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle_Map {
        DirectHandle_Map::new_ReadOnly_Map(RootsTable::hash_table_map(roots))
    }
}

impl HashTable_GlobalDictionary_a754 {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle_Map {
        DirectHandle_Map::new_ReadOnly_Map(RootsTable::hash_table_map(roots))
    }
}

impl HashTable_NameDictionary_bcd9 {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle_Map {
        DirectHandle_Map::new_ReadOnly_Map(RootsTable::hash_table_map(roots))
    }
}

impl HashTable_3975 {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle_Map {
        DirectHandle_Map::new_ReadOnly_Map(RootsTable::hash_table_map(roots))
    }
}

impl HashTable_NumberDictionary_b611 {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle_Map {
        DirectHandle_Map::new_ReadOnly_Map(RootsTable::hash_table_map(roots))
    }
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle_Map {
        DirectHandle_Map::new_ReadOnly_Map(RootsTable::hash_table_map(roots))
    }
}

impl HashTable_ObjectHashTable_132a {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle_Map {
        DirectHandle_Map::new_ReadOnly_Map(RootsTable::hash_table_map(roots))
    }
}

impl HashTable_5234 {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle_Map {
        DirectHandle_Map::new_ReadOnly_Map(RootsTable::hash_table_map(roots))
    }
}

impl HashTable_c424 {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle_Map {
        DirectHandle_Map::new_ReadOnly_Map(RootsTable::hash_table_map(roots))
    }
}

impl HashTable_83f8 {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle_Map {
        DirectHandle_Map::new_ReadOnly_Map(RootsTable::hash_table_map(roots))
    }
}

impl HashTable_ae69 {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle_Map {
        DirectHandle_Map::new_ReadOnly_Map(RootsTable::hash_table_map(roots))
    }
}

impl HashTable_StringSet_StringSetShape {
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle_Map {
        DirectHandle_Map::new_ReadOnly_Map(RootsTable::hash_table_map(roots))
    }
}

impl NameToIndexHashTable {
    // static
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle_Map {
        DirectHandle_Map::new_ReadOnly_Map(RootsTable::name_to_index_hash_table_map(roots))
    }
}

impl RegisteredSymbolTable {
    // static
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> DirectHandle_Map {
        DirectHandle_Map::new_ReadOnly_Map(RootsTable::registered_symbol_table_map(roots))
    }
}

impl EphemeronHashTable {
    // static
    #[inline]
    pub unsafe fn GetMap(roots: *mut RootsTable) -> Handle_Map {
        Handle_Map::new_ReadOnly_Map(RootsTable::ephemeron_hash_table_map(roots))
    }
}

impl HashTable_88c7 {
    #[inline]
    pub unsafe fn FindEntry_Isolate(this: *mut Self, isolate: *mut Isolate, key: *mut HashTableKey) -> InternalIndex {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Self::FindEntry(this, roots, key, CompilationCacheShape::Hash(roots, key) as i32)
    }
}

impl HashTable_GlobalDictionary_a754 {
    #[inline]
    pub unsafe fn FindEntry_Isolate(this: *mut Self, isolate: *mut Isolate, key: DirectHandle_Name) -> InternalIndex {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Self::FindEntry(this, roots, key, BaseNameDictionaryShape::Hash(roots, key) as i32)
    }
}

impl HashTable_NameDictionary_bcd9 {
    #[inline]
    pub unsafe fn FindEntry_Isolate(this: *mut Self, isolate: *mut Isolate, key: DirectHandle_Name) -> InternalIndex {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Self::FindEntry(this, roots, key, BaseNameDictionaryShape::Hash(roots, key) as i32)
    }

    #[inline]
    pub unsafe fn FindEntry_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        key: DirectHandle_Name,
    ) -> InternalIndex {
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        Self::FindEntry(this, roots, key, BaseNameDictionaryShape::Hash(roots, key) as i32)
    }
}

impl HashTable_NumberDictionary_b611 {
    #[inline]
    pub unsafe fn FindEntry_Isolate(this: *mut Self, isolate: *mut Isolate, key: u32) -> InternalIndex {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Self::FindEntry(this, roots, key, NumberDictionaryBaseShape::Hash(roots, key) as i32)
    }

    #[inline]
    pub unsafe fn FindEntry_LocalIsolate(this: *mut Self, isolate: *mut LocalIsolate, key: u32) -> InternalIndex {
        let roots = ReadOnlyRoots::new_LocalIsolate_ptr(isolate);
        Self::FindEntry(this, roots, key, NumberDictionaryBaseShape::Hash(roots, key) as i32)
    }
}

impl HashTable_c424 {
    #[inline]
    pub unsafe fn FindEntry_Isolate(
        this: *mut Self,
        isolate: *mut Isolate,
        key: DirectHandle_String_,
    ) -> InternalIndex {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Self::FindEntry(this, roots, key, RegisteredSymbolTableShape::Hash(roots, key) as i32)
    }
}

impl HashTable_83f8 {
    #[inline]
    pub unsafe fn FindEntry_Isolate(this: *mut Self, isolate: *mut Isolate, key: DirectHandle_Name) -> InternalIndex {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Self::FindEntry(this, roots, key, BaseNameDictionaryShape::Hash(roots, key) as i32)
    }
}

impl HashTable_ae69 {
    #[inline]
    pub unsafe fn FindEntry_Isolate(this: *mut Self, isolate: *mut Isolate, key: u32) -> InternalIndex {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Self::FindEntry(this, roots, key, NumberDictionaryBaseShape::Hash(roots, key) as i32)
    }
}

impl HashTable_StringSet_StringSetShape {
    #[inline]
    pub unsafe fn FindEntry_Isolate(this: *mut Self, isolate: *mut Isolate, key: Tagged_String_) -> InternalIndex {
        let roots = ReadOnlyRoots::new_Isolate_ptr(isolate);
        Self::FindEntry(this, roots, key, StringSetShape::Hash(roots, key) as i32)
    }
}

impl HashTable_88c7 {
    // Find entry for key otherwise return kNotFound.
    #[inline]
    pub unsafe fn FindEntry(this: *mut Self, roots: ReadOnlyRoots, key: *mut HashTableKey, hash: i32) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry = Self::FirstProbe(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::KeyAt(this, entry);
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
}

impl HashTable_0777 {
    #[inline]
    pub unsafe fn FindEntry(
        this: *mut Self,
        roots: ReadOnlyRoots,
        key: DirectHandle_Object,
        hash: i32,
    ) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry = Self::FirstProbe(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::KeyAt(this, entry);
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
}

impl HashTable_GlobalDictionary_a754 {
    #[inline]
    pub unsafe fn FindEntry(this: *mut Self, roots: ReadOnlyRoots, key: DirectHandle_Name, hash: i32) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry = Self::FirstProbe(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::KeyAt(this, entry);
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
}

impl HashTable_NameDictionary_bcd9 {
    #[inline]
    pub unsafe fn FindEntry(this: *mut Self, roots: ReadOnlyRoots, key: DirectHandle_Name, hash: i32) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry = Self::FirstProbe(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::KeyAt(this, entry);
                // Empty entry. Uses raw unchecked accessors because it is called by the
                // string table during bootstrapping.
                if IsUndefined(element) {
                    return InternalIndex::NotFound();
                }
                if NameDictionaryShape::kMatchNeedsHoleCheck && IsTheHole(element) {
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
}

impl HashTable_3975 {
    #[inline]
    pub unsafe fn FindEntry(this: *mut Self, roots: ReadOnlyRoots, key: Tagged_Name, hash: i32) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry = Self::FirstProbe(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::KeyAt(this, entry);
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
}

impl HashTable_NumberDictionary_b611 {
    #[inline]
    pub unsafe fn FindEntry(this: *mut Self, roots: ReadOnlyRoots, key: u32, hash: i32) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry = Self::FirstProbe(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::KeyAt(this, entry);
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
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    #[inline]
    pub unsafe fn FindEntry(
        this: *mut Self,
        roots: ReadOnlyRoots,
        key: DirectHandle_Object,
        hash: i32,
    ) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry = Self::FirstProbe(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::KeyAt(this, entry);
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
}

impl HashTable_ObjectHashTable_132a {
    #[inline]
    pub unsafe fn FindEntry(
        this: *mut Self,
        roots: ReadOnlyRoots,
        key: DirectHandle_Object,
        hash: i32,
    ) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry = Self::FirstProbe(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::KeyAt(this, entry);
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
}

impl HashTable_5234 {
    #[inline]
    pub unsafe fn FindEntry(
        this: *mut Self,
        roots: ReadOnlyRoots,
        key: DirectHandle_Object,
        hash: i32,
    ) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry = Self::FirstProbe(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::KeyAt(this, entry);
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
}

impl HashTable_c424 {
    #[inline]
    pub unsafe fn FindEntry(
        this: *mut Self,
        roots: ReadOnlyRoots,
        key: DirectHandle_String_,
        hash: i32,
    ) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry = Self::FirstProbe(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::KeyAt(this, entry);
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
}

impl HashTable_83f8 {
    #[inline]
    pub unsafe fn FindEntry(this: *mut Self, roots: ReadOnlyRoots, key: DirectHandle_Name, hash: i32) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry = Self::FirstProbe(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::KeyAt(this, entry);
                // Empty entry. Uses raw unchecked accessors because it is called by the
                // string table during bootstrapping.
                if IsUndefined(element) {
                    return InternalIndex::NotFound();
                }
                if SimpleNameDictionaryShape::kMatchNeedsHoleCheck && IsTheHole(element) {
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
}

impl HashTable_ae69 {
    #[inline]
    pub unsafe fn FindEntry(this: *mut Self, roots: ReadOnlyRoots, key: u32, hash: i32) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry = Self::FirstProbe(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::KeyAt(this, entry);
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
}

impl HashTable_StringSet_StringSetShape {
    #[inline]
    pub unsafe fn FindEntry(this: *mut Self, roots: ReadOnlyRoots, key: Tagged_String_, hash: i32) -> InternalIndex {
        let capacity = HashTableBase::Capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // EnsureCapacity will guarantee the hash table is never full.
        let mut entry = Self::FirstProbe(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::KeyAt(this, entry);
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
}

impl HashTable_88c7 {
    pub unsafe fn FindInsertionEntry_Isolate(this: *mut Self, isolate: *mut Isolate, hash: u32) -> InternalIndex {
        Self::FindInsertionEntry(this, ReadOnlyRoots::new_Isolate_ptr(isolate), hash)
    }
}

impl HashTable_0777 {
    pub unsafe fn FindInsertionEntry_Isolate(this: *mut Self, isolate: *mut Isolate, hash: u32) -> InternalIndex {
        Self::FindInsertionEntry(this, ReadOnlyRoots::new_Isolate_ptr(isolate), hash)
    }
}

impl HashTable_3975 {
    pub unsafe fn FindInsertionEntry_Isolate(this: *mut Self, isolate: *mut Isolate, hash: u32) -> InternalIndex {
        Self::FindInsertionEntry(this, ReadOnlyRoots::new_Isolate_ptr(isolate), hash)
    }

    pub unsafe fn FindInsertionEntry_LocalIsolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        hash: u32,
    ) -> InternalIndex {
        Self::FindInsertionEntry(this, ReadOnlyRoots::new_LocalIsolate_ptr(isolate), hash)
    }
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    pub unsafe fn FindInsertionEntry_Isolate(this: *mut Self, isolate: *mut Isolate, hash: u32) -> InternalIndex {
        Self::FindInsertionEntry(this, ReadOnlyRoots::new_Isolate_ptr(isolate), hash)
    }
}

impl HashTable_ObjectHashTable_132a {
    pub unsafe fn FindInsertionEntry_Isolate(this: *mut Self, isolate: *mut Isolate, hash: u32) -> InternalIndex {
        Self::FindInsertionEntry(this, ReadOnlyRoots::new_Isolate_ptr(isolate), hash)
    }
}

impl HashTable_5234 {
    pub unsafe fn FindInsertionEntry_Isolate(this: *mut Self, isolate: *mut Isolate, hash: u32) -> InternalIndex {
        Self::FindInsertionEntry(this, ReadOnlyRoots::new_Isolate_ptr(isolate), hash)
    }
}

impl HashTable_c424 {
    pub unsafe fn FindInsertionEntry_Isolate(this: *mut Self, isolate: *mut Isolate, hash: u32) -> InternalIndex {
        Self::FindInsertionEntry(this, ReadOnlyRoots::new_Isolate_ptr(isolate), hash)
    }
}

impl HashTable_StringSet_StringSetShape {
    pub unsafe fn FindInsertionEntry_Isolate(this: *mut Self, isolate: *mut Isolate, hash: u32) -> InternalIndex {
        Self::FindInsertionEntry(this, ReadOnlyRoots::new_Isolate_ptr(isolate), hash)
    }
}

impl HashTable_88c7 {
    // static
    #[inline]
    pub unsafe fn IsKey(roots: ReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined(k) && !IsTheHole(k)
    }
}

impl HashTable_0777 {
    #[inline]
    pub unsafe fn IsKey(roots: ReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined(k) && !IsTheHole(k)
    }
}

impl HashTable_GlobalDictionary_a754 {
    #[inline]
    pub unsafe fn IsKey(roots: ReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined(k) && !IsTheHole(k)
    }
}

impl HashTable_NameDictionary_bcd9 {
    #[inline]
    pub unsafe fn IsKey(roots: ReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined(k) && !IsTheHole(k)
    }
}

impl HashTable_3975 {
    #[inline]
    pub unsafe fn IsKey(roots: ReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined(k) && !IsTheHole(k)
    }
}

impl HashTable_NumberDictionary_b611 {
    #[inline]
    pub unsafe fn IsKey(roots: ReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined(k) && !IsTheHole(k)
    }
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    #[inline]
    pub unsafe fn IsKey(roots: ReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined(k) && !IsTheHole(k)
    }
}

impl HashTable_ObjectHashTable_132a {
    #[inline]
    pub unsafe fn IsKey(roots: ReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined(k) && !IsTheHole(k)
    }
}

impl HashTable_5234 {
    #[inline]
    pub unsafe fn IsKey(roots: ReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined(k) && !IsTheHole(k)
    }
}

impl HashTable_c424 {
    #[inline]
    pub unsafe fn IsKey(roots: ReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined(k) && !IsTheHole(k)
    }
}

impl HashTable_83f8 {
    #[inline]
    pub unsafe fn IsKey(roots: ReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined(k) && !IsTheHole(k)
    }
}

impl HashTable_ae69 {
    #[inline]
    pub unsafe fn IsKey(roots: ReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined(k) && !IsTheHole(k)
    }
}

impl HashTable_StringSet_StringSetShape {
    #[inline]
    pub unsafe fn IsKey(roots: ReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined(k) && !IsTheHole(k)
    }
}

impl HashTable_88c7 {
    // static
    #[inline]
    pub unsafe fn IsKey_EarlyReadOnlyRoots(roots: EarlyReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined_EarlyReadOnlyRoots(k, roots) && !IsTheHole_EarlyReadOnlyRoots(k, roots)
    }
}

impl HashTable_0777 {
    #[inline]
    pub unsafe fn IsKey_EarlyReadOnlyRoots(roots: EarlyReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined_EarlyReadOnlyRoots(k, roots) && !IsTheHole_EarlyReadOnlyRoots(k, roots)
    }
}

impl HashTable_GlobalDictionary_a754 {
    #[inline]
    pub unsafe fn IsKey_EarlyReadOnlyRoots(roots: EarlyReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined_EarlyReadOnlyRoots(k, roots) && !IsTheHole_EarlyReadOnlyRoots(k, roots)
    }
}

impl HashTable_NameDictionary_bcd9 {
    #[inline]
    pub unsafe fn IsKey_EarlyReadOnlyRoots(roots: EarlyReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined_EarlyReadOnlyRoots(k, roots) && !IsTheHole_EarlyReadOnlyRoots(k, roots)
    }
}

impl HashTable_3975 {
    #[inline]
    pub unsafe fn IsKey_EarlyReadOnlyRoots(roots: EarlyReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined_EarlyReadOnlyRoots(k, roots) && !IsTheHole_EarlyReadOnlyRoots(k, roots)
    }
}

impl HashTable_NumberDictionary_b611 {
    #[inline]
    pub unsafe fn IsKey_EarlyReadOnlyRoots(roots: EarlyReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined_EarlyReadOnlyRoots(k, roots) && !IsTheHole_EarlyReadOnlyRoots(k, roots)
    }
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    #[inline]
    pub unsafe fn IsKey_EarlyReadOnlyRoots(roots: EarlyReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined_EarlyReadOnlyRoots(k, roots) && !IsTheHole_EarlyReadOnlyRoots(k, roots)
    }
}

impl HashTable_ObjectHashTable_132a {
    #[inline]
    pub unsafe fn IsKey_EarlyReadOnlyRoots(roots: EarlyReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined_EarlyReadOnlyRoots(k, roots) && !IsTheHole_EarlyReadOnlyRoots(k, roots)
    }
}

impl HashTable_5234 {
    #[inline]
    pub unsafe fn IsKey_EarlyReadOnlyRoots(roots: EarlyReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined_EarlyReadOnlyRoots(k, roots) && !IsTheHole_EarlyReadOnlyRoots(k, roots)
    }
}

impl HashTable_c424 {
    #[inline]
    pub unsafe fn IsKey_EarlyReadOnlyRoots(roots: EarlyReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined_EarlyReadOnlyRoots(k, roots) && !IsTheHole_EarlyReadOnlyRoots(k, roots)
    }
}

impl HashTable_83f8 {
    #[inline]
    pub unsafe fn IsKey_EarlyReadOnlyRoots(roots: EarlyReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined_EarlyReadOnlyRoots(k, roots) && !IsTheHole_EarlyReadOnlyRoots(k, roots)
    }
}

impl HashTable_ae69 {
    #[inline]
    pub unsafe fn IsKey_EarlyReadOnlyRoots(roots: EarlyReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined_EarlyReadOnlyRoots(k, roots) && !IsTheHole_EarlyReadOnlyRoots(k, roots)
    }
}

impl HashTable_StringSet_StringSetShape {
    #[inline]
    pub unsafe fn IsKey_EarlyReadOnlyRoots(roots: EarlyReadOnlyRoots, k: Tagged_Object) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !IsUndefined_EarlyReadOnlyRoots(k, roots) && !IsTheHole_EarlyReadOnlyRoots(k, roots)
    }
}

impl HashTable_88c7 {
    #[inline]
    pub unsafe fn ToKey_ReadOnlyRoots(
        this: *mut Self,
        roots: ReadOnlyRoots,
        entry: InternalIndex,
        out_k: *mut Tagged_Object,
    ) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(roots, k) {
            return false;
        }
        *out_k = BaseShape_HashTableKey_ptr::Unwrap(k);
        true
    }
}

impl HashTable_0777 {
    #[inline]
    pub unsafe fn ToKey_ReadOnlyRoots(
        this: *mut Self,
        roots: ReadOnlyRoots,
        entry: InternalIndex,
        out_k: *mut Tagged_Object,
    ) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(roots, k) {
            return false;
        }
        *out_k = BaseShape_DirectHandle_Object::Unwrap(k);
        true
    }
}

impl HashTable_GlobalDictionary_a754 {
    #[inline]
    pub unsafe fn ToKey_ReadOnlyRoots(
        this: *mut Self,
        roots: ReadOnlyRoots,
        entry: InternalIndex,
        out_k: *mut Tagged_Object,
    ) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(roots, k) {
            return false;
        }
        *out_k = GlobalDictionaryShape::Unwrap(k);
        true
    }
}

impl HashTable_NameDictionary_bcd9 {
    #[inline]
    pub unsafe fn ToKey_ReadOnlyRoots(
        this: *mut Self,
        roots: ReadOnlyRoots,
        entry: InternalIndex,
        out_k: *mut Tagged_Object,
    ) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(roots, k) {
            return false;
        }
        *out_k = BaseShape_DirectHandle_Name::Unwrap(k);
        true
    }
}

impl HashTable_3975 {
    #[inline]
    pub unsafe fn ToKey_ReadOnlyRoots(
        this: *mut Self,
        roots: ReadOnlyRoots,
        entry: InternalIndex,
        out_k: *mut Tagged_Object,
    ) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(roots, k) {
            return false;
        }
        *out_k = BaseShape_Tagged_Name::Unwrap(k);
        true
    }
}

impl HashTable_NumberDictionary_b611 {
    #[inline]
    pub unsafe fn ToKey_ReadOnlyRoots(
        this: *mut Self,
        roots: ReadOnlyRoots,
        entry: InternalIndex,
        out_k: *mut Tagged_Object,
    ) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(roots, k) {
            return false;
        }
        *out_k = BaseShape_u32::Unwrap(k);
        true
    }
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    #[inline]
    pub unsafe fn ToKey_ReadOnlyRoots(
        this: *mut Self,
        roots: ReadOnlyRoots,
        entry: InternalIndex,
        out_k: *mut Tagged_Object,
    ) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(roots, k) {
            return false;
        }
        *out_k = BaseShape_DirectHandle_Object::Unwrap(k);
        true
    }
}

impl HashTable_ObjectHashTable_132a {
    #[inline]
    pub unsafe fn ToKey_ReadOnlyRoots(
        this: *mut Self,
        roots: ReadOnlyRoots,
        entry: InternalIndex,
        out_k: *mut Tagged_Object,
    ) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(roots, k) {
            return false;
        }
        *out_k = BaseShape_DirectHandle_Object::Unwrap(k);
        true
    }
}

impl HashTable_5234 {
    #[inline]
    pub unsafe fn ToKey_ReadOnlyRoots(
        this: *mut Self,
        roots: ReadOnlyRoots,
        entry: InternalIndex,
        out_k: *mut Tagged_Object,
    ) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(roots, k) {
            return false;
        }
        *out_k = BaseShape_DirectHandle_Object::Unwrap(k);
        true
    }
}

impl HashTable_c424 {
    #[inline]
    pub unsafe fn ToKey_ReadOnlyRoots(
        this: *mut Self,
        roots: ReadOnlyRoots,
        entry: InternalIndex,
        out_k: *mut Tagged_Object,
    ) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(roots, k) {
            return false;
        }
        *out_k = BaseShape_DirectHandle_String_::Unwrap(k);
        true
    }
}

impl HashTable_83f8 {
    #[inline]
    pub unsafe fn ToKey_ReadOnlyRoots(
        this: *mut Self,
        roots: ReadOnlyRoots,
        entry: InternalIndex,
        out_k: *mut Tagged_Object,
    ) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(roots, k) {
            return false;
        }
        *out_k = BaseShape_DirectHandle_Name::Unwrap(k);
        true
    }
}

impl HashTable_ae69 {
    #[inline]
    pub unsafe fn ToKey_ReadOnlyRoots(
        this: *mut Self,
        roots: ReadOnlyRoots,
        entry: InternalIndex,
        out_k: *mut Tagged_Object,
    ) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(roots, k) {
            return false;
        }
        *out_k = BaseShape_u32::Unwrap(k);
        true
    }
}

impl HashTable_StringSet_StringSetShape {
    #[inline]
    pub unsafe fn ToKey_ReadOnlyRoots(
        this: *mut Self,
        roots: ReadOnlyRoots,
        entry: InternalIndex,
        out_k: *mut Tagged_Object,
    ) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(roots, k) {
            return false;
        }
        *out_k = BaseShape_Tagged_String_::Unwrap(k);
        true
    }
}

impl HashTable_88c7 {
    #[inline]
    pub unsafe fn ToKey(this: *mut Self, entry: InternalIndex, out_k: *mut Tagged_Object) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(GetReadOnlyRoots(), k) {
            return false;
        }
        *out_k = BaseShape_HashTableKey_ptr::Unwrap(k);
        true
    }
}

impl HashTable_0777 {
    #[inline]
    pub unsafe fn ToKey(this: *mut Self, entry: InternalIndex, out_k: *mut Tagged_Object) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(GetReadOnlyRoots(), k) {
            return false;
        }
        *out_k = BaseShape_DirectHandle_Object::Unwrap(k);
        true
    }
}

impl HashTable_GlobalDictionary_a754 {
    #[inline]
    pub unsafe fn ToKey(this: *mut Self, entry: InternalIndex, out_k: *mut Tagged_Object) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(GetReadOnlyRoots(), k) {
            return false;
        }
        *out_k = GlobalDictionaryShape::Unwrap(k);
        true
    }
}

impl HashTable_NameDictionary_bcd9 {
    #[inline]
    pub unsafe fn ToKey(this: *mut Self, entry: InternalIndex, out_k: *mut Tagged_Object) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(GetReadOnlyRoots(), k) {
            return false;
        }
        *out_k = BaseShape_DirectHandle_Name::Unwrap(k);
        true
    }
}

impl HashTable_3975 {
    #[inline]
    pub unsafe fn ToKey(this: *mut Self, entry: InternalIndex, out_k: *mut Tagged_Object) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(GetReadOnlyRoots(), k) {
            return false;
        }
        *out_k = BaseShape_Tagged_Name::Unwrap(k);
        true
    }
}

impl HashTable_NumberDictionary_b611 {
    #[inline]
    pub unsafe fn ToKey(this: *mut Self, entry: InternalIndex, out_k: *mut Tagged_Object) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(GetReadOnlyRoots(), k) {
            return false;
        }
        *out_k = BaseShape_u32::Unwrap(k);
        true
    }
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    #[inline]
    pub unsafe fn ToKey(this: *mut Self, entry: InternalIndex, out_k: *mut Tagged_Object) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(GetReadOnlyRoots(), k) {
            return false;
        }
        *out_k = BaseShape_DirectHandle_Object::Unwrap(k);
        true
    }
}

impl HashTable_ObjectHashTable_132a {
    #[inline]
    pub unsafe fn ToKey(this: *mut Self, entry: InternalIndex, out_k: *mut Tagged_Object) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(GetReadOnlyRoots(), k) {
            return false;
        }
        *out_k = BaseShape_DirectHandle_Object::Unwrap(k);
        true
    }
}

impl HashTable_5234 {
    #[inline]
    pub unsafe fn ToKey(this: *mut Self, entry: InternalIndex, out_k: *mut Tagged_Object) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(GetReadOnlyRoots(), k) {
            return false;
        }
        *out_k = BaseShape_DirectHandle_Object::Unwrap(k);
        true
    }
}

impl HashTable_c424 {
    #[inline]
    pub unsafe fn ToKey(this: *mut Self, entry: InternalIndex, out_k: *mut Tagged_Object) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(GetReadOnlyRoots(), k) {
            return false;
        }
        *out_k = BaseShape_DirectHandle_String_::Unwrap(k);
        true
    }
}

impl HashTable_83f8 {
    #[inline]
    pub unsafe fn ToKey(this: *mut Self, entry: InternalIndex, out_k: *mut Tagged_Object) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(GetReadOnlyRoots(), k) {
            return false;
        }
        *out_k = BaseShape_DirectHandle_Name::Unwrap(k);
        true
    }
}

impl HashTable_ae69 {
    #[inline]
    pub unsafe fn ToKey(this: *mut Self, entry: InternalIndex, out_k: *mut Tagged_Object) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(GetReadOnlyRoots(), k) {
            return false;
        }
        *out_k = BaseShape_u32::Unwrap(k);
        true
    }
}

impl HashTable_StringSet_StringSetShape {
    #[inline]
    pub unsafe fn ToKey(this: *mut Self, entry: InternalIndex, out_k: *mut Tagged_Object) -> bool {
        let k = Self::KeyAt(this, entry);
        if !Self::IsKey(GetReadOnlyRoots(), k) {
            return false;
        }
        *out_k = BaseShape_Tagged_String_::Unwrap(k);
        true
    }
}

impl HashTable_88c7 {
    #[inline]
    pub unsafe fn KeyAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
        )
    }
}

impl HashTable_0777 {
    #[inline]
    pub unsafe fn KeyAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
        )
    }
}

impl HashTable_GlobalDictionary_a754 {
    #[inline]
    pub unsafe fn KeyAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
        )
    }
}

impl HashTable_NameDictionary_bcd9 {
    #[inline]
    pub unsafe fn KeyAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
        )
    }
}

impl HashTable_3975 {
    #[inline]
    pub unsafe fn KeyAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
        )
    }
}

impl HashTable_NumberDictionary_b611 {
    #[inline]
    pub unsafe fn KeyAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
        )
    }
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    #[inline]
    pub unsafe fn KeyAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
        )
    }
}

impl HashTable_ObjectHashTable_132a {
    #[inline]
    pub unsafe fn KeyAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
        )
    }
}

impl HashTable_5234 {
    #[inline]
    pub unsafe fn KeyAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
        )
    }
}

impl HashTable_c424 {
    #[inline]
    pub unsafe fn KeyAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
        )
    }
}

impl HashTable_83f8 {
    #[inline]
    pub unsafe fn KeyAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
        )
    }
}

impl HashTable_ae69 {
    #[inline]
    pub unsafe fn KeyAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
        )
    }
}

impl HashTable_StringSet_StringSetShape {
    #[inline]
    pub unsafe fn KeyAt(this: *mut Self, entry: InternalIndex) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
        )
    }
}

impl HashTable_88c7 {
    #[inline]
    pub unsafe fn KeyAt_RelaxedLoadTag(this: *mut Self, entry: InternalIndex, tag: RelaxedLoadTag) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get_RelaxedLoadTag(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
            tag,
        )
    }
}

impl HashTable_0777 {
    #[inline]
    pub unsafe fn KeyAt_RelaxedLoadTag(this: *mut Self, entry: InternalIndex, tag: RelaxedLoadTag) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get_RelaxedLoadTag(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
            tag,
        )
    }
}

impl HashTable_GlobalDictionary_a754 {
    #[inline]
    pub unsafe fn KeyAt_RelaxedLoadTag(this: *mut Self, entry: InternalIndex, tag: RelaxedLoadTag) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get_RelaxedLoadTag(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
            tag,
        )
    }
}

impl HashTable_NameDictionary_bcd9 {
    #[inline]
    pub unsafe fn KeyAt_RelaxedLoadTag(this: *mut Self, entry: InternalIndex, tag: RelaxedLoadTag) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get_RelaxedLoadTag(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
            tag,
        )
    }
}

impl HashTable_3975 {
    #[inline]
    pub unsafe fn KeyAt_RelaxedLoadTag(this: *mut Self, entry: InternalIndex, tag: RelaxedLoadTag) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get_RelaxedLoadTag(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
            tag,
        )
    }
}

impl HashTable_NumberDictionary_b611 {
    #[inline]
    pub unsafe fn KeyAt_RelaxedLoadTag(this: *mut Self, entry: InternalIndex, tag: RelaxedLoadTag) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get_RelaxedLoadTag(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
            tag,
        )
    }
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    #[inline]
    pub unsafe fn KeyAt_RelaxedLoadTag(this: *mut Self, entry: InternalIndex, tag: RelaxedLoadTag) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get_RelaxedLoadTag(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
            tag,
        )
    }
}

impl HashTable_ObjectHashTable_132a {
    #[inline]
    pub unsafe fn KeyAt_RelaxedLoadTag(this: *mut Self, entry: InternalIndex, tag: RelaxedLoadTag) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get_RelaxedLoadTag(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
            tag,
        )
    }
}

impl HashTable_5234 {
    #[inline]
    pub unsafe fn KeyAt_RelaxedLoadTag(this: *mut Self, entry: InternalIndex, tag: RelaxedLoadTag) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get_RelaxedLoadTag(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
            tag,
        )
    }
}

impl HashTable_c424 {
    #[inline]
    pub unsafe fn KeyAt_RelaxedLoadTag(this: *mut Self, entry: InternalIndex, tag: RelaxedLoadTag) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get_RelaxedLoadTag(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
            tag,
        )
    }
}

impl HashTable_83f8 {
    #[inline]
    pub unsafe fn KeyAt_RelaxedLoadTag(this: *mut Self, entry: InternalIndex, tag: RelaxedLoadTag) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get_RelaxedLoadTag(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
            tag,
        )
    }
}

impl HashTable_ae69 {
    #[inline]
    pub unsafe fn KeyAt_RelaxedLoadTag(this: *mut Self, entry: InternalIndex, tag: RelaxedLoadTag) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get_RelaxedLoadTag(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
            tag,
        )
    }
}

impl HashTable_StringSet_StringSetShape {
    #[inline]
    pub unsafe fn KeyAt_RelaxedLoadTag(this: *mut Self, entry: InternalIndex, tag: RelaxedLoadTag) -> Tagged_Object {
        TaggedArrayBase_FixedArray_Object::get_RelaxedLoadTag(
            &raw const (*this).base.base.base,
            Self::EntryToIndex(entry).wrapping_add(Self::kEntryKeyIndex) as u32,
            tag,
        )
    }
}

impl HashTable_88c7 {
    #[inline]
    pub unsafe fn SetKeyAt(this: *mut Self, entry: InternalIndex, value: Tagged_Object, mode: WriteBarrierMode) {
        Self::set_key_WriteBarrierMode(this, Self::EntryToIndex(entry), value, mode);
    }
}

impl HashTable_0777 {
    #[inline]
    pub unsafe fn SetKeyAt(this: *mut Self, entry: InternalIndex, value: Tagged_Object, mode: WriteBarrierMode) {
        Self::set_key_WriteBarrierMode(this, Self::EntryToIndex(entry), value, mode);
    }
}

impl HashTable_GlobalDictionary_a754 {
    #[inline]
    pub unsafe fn SetKeyAt(this: *mut Self, entry: InternalIndex, value: Tagged_Object, mode: WriteBarrierMode) {
        Self::set_key_WriteBarrierMode(this, Self::EntryToIndex(entry), value, mode);
    }
}

impl HashTable_NameDictionary_bcd9 {
    #[inline]
    pub unsafe fn SetKeyAt(this: *mut Self, entry: InternalIndex, value: Tagged_Object, mode: WriteBarrierMode) {
        Self::set_key_WriteBarrierMode(this, Self::EntryToIndex(entry), value, mode);
    }
}

impl HashTable_3975 {
    #[inline]
    pub unsafe fn SetKeyAt(this: *mut Self, entry: InternalIndex, value: Tagged_Object, mode: WriteBarrierMode) {
        Self::set_key_WriteBarrierMode(this, Self::EntryToIndex(entry), value, mode);
    }
}

impl HashTable_NumberDictionary_b611 {
    #[inline]
    pub unsafe fn SetKeyAt(this: *mut Self, entry: InternalIndex, value: Tagged_Object, mode: WriteBarrierMode) {
        Self::set_key_WriteBarrierMode(this, Self::EntryToIndex(entry), value, mode);
    }
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    #[inline]
    pub unsafe fn SetKeyAt(this: *mut Self, entry: InternalIndex, value: Tagged_Object, mode: WriteBarrierMode) {
        Self::set_key_WriteBarrierMode(this, Self::EntryToIndex(entry), value, mode);
    }
}

impl HashTable_ObjectHashTable_132a {
    #[inline]
    pub unsafe fn SetKeyAt(this: *mut Self, entry: InternalIndex, value: Tagged_Object, mode: WriteBarrierMode) {
        Self::set_key_WriteBarrierMode(this, Self::EntryToIndex(entry), value, mode);
    }
}

impl HashTable_5234 {
    #[inline]
    pub unsafe fn SetKeyAt(this: *mut Self, entry: InternalIndex, value: Tagged_Object, mode: WriteBarrierMode) {
        Self::set_key_WriteBarrierMode(this, Self::EntryToIndex(entry), value, mode);
    }
}

impl HashTable_c424 {
    #[inline]
    pub unsafe fn SetKeyAt(this: *mut Self, entry: InternalIndex, value: Tagged_Object, mode: WriteBarrierMode) {
        Self::set_key_WriteBarrierMode(this, Self::EntryToIndex(entry), value, mode);
    }
}

impl HashTable_83f8 {
    #[inline]
    pub unsafe fn SetKeyAt(this: *mut Self, entry: InternalIndex, value: Tagged_Object, mode: WriteBarrierMode) {
        Self::set_key_WriteBarrierMode(this, Self::EntryToIndex(entry), value, mode);
    }
}

impl HashTable_ae69 {
    #[inline]
    pub unsafe fn SetKeyAt(this: *mut Self, entry: InternalIndex, value: Tagged_Object, mode: WriteBarrierMode) {
        Self::set_key_WriteBarrierMode(this, Self::EntryToIndex(entry), value, mode);
    }
}

impl HashTable_StringSet_StringSetShape {
    #[inline]
    pub unsafe fn SetKeyAt(this: *mut Self, entry: InternalIndex, value: Tagged_Object, mode: WriteBarrierMode) {
        Self::set_key_WriteBarrierMode(this, Self::EntryToIndex(entry), value, mode);
    }
}

impl HashTable_88c7 {
    #[inline]
    pub unsafe fn set_key(this: *mut Self, index: i32, value: Tagged_Object) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
}

impl HashTable_0777 {
    #[inline]
    pub unsafe fn set_key(this: *mut Self, index: i32, value: Tagged_Object) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
}

impl HashTable_GlobalDictionary_a754 {
    #[inline]
    pub unsafe fn set_key(this: *mut Self, index: i32, value: Tagged_Object) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
}

impl HashTable_NameDictionary_bcd9 {
    #[inline]
    pub unsafe fn set_key(this: *mut Self, index: i32, value: Tagged_Object) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
}

impl HashTable_3975 {
    #[inline]
    pub unsafe fn set_key(this: *mut Self, index: i32, value: Tagged_Object) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
}

impl HashTable_NumberDictionary_b611 {
    #[inline]
    pub unsafe fn set_key(this: *mut Self, index: i32, value: Tagged_Object) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    #[inline]
    pub unsafe fn set_key(this: *mut Self, index: i32, value: Tagged_Object) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
}

impl HashTable_ObjectHashTable_132a {
    #[inline]
    pub unsafe fn set_key(this: *mut Self, index: i32, value: Tagged_Object) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
}

impl HashTable_5234 {
    #[inline]
    pub unsafe fn set_key(this: *mut Self, index: i32, value: Tagged_Object) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
}

impl HashTable_c424 {
    #[inline]
    pub unsafe fn set_key(this: *mut Self, index: i32, value: Tagged_Object) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
}

impl HashTable_83f8 {
    #[inline]
    pub unsafe fn set_key(this: *mut Self, index: i32, value: Tagged_Object) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
}

impl HashTable_ae69 {
    #[inline]
    pub unsafe fn set_key(this: *mut Self, index: i32, value: Tagged_Object) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
}

impl HashTable_StringSet_StringSetShape {
    #[inline]
    pub unsafe fn set_key(this: *mut Self, index: i32, value: Tagged_Object) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
    }
}

impl HashTable_88c7 {
    #[inline]
    pub unsafe fn set_key_WriteBarrierMode(this: *mut Self, index: i32, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            mode,
        );
    }
}

impl HashTable_0777 {
    #[inline]
    pub unsafe fn set_key_WriteBarrierMode(this: *mut Self, index: i32, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            mode,
        );
    }
}

impl HashTable_GlobalDictionary_a754 {
    #[inline]
    pub unsafe fn set_key_WriteBarrierMode(this: *mut Self, index: i32, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            mode,
        );
    }
}

impl HashTable_NameDictionary_bcd9 {
    #[inline]
    pub unsafe fn set_key_WriteBarrierMode(this: *mut Self, index: i32, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            mode,
        );
    }
}

impl HashTable_3975 {
    #[inline]
    pub unsafe fn set_key_WriteBarrierMode(this: *mut Self, index: i32, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            mode,
        );
    }
}

impl HashTable_NumberDictionary_b611 {
    #[inline]
    pub unsafe fn set_key_WriteBarrierMode(this: *mut Self, index: i32, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            mode,
        );
    }
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    #[inline]
    pub unsafe fn set_key_WriteBarrierMode(this: *mut Self, index: i32, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            mode,
        );
    }
}

impl HashTable_ObjectHashTable_132a {
    #[inline]
    pub unsafe fn set_key_WriteBarrierMode(this: *mut Self, index: i32, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            mode,
        );
    }
}

impl HashTable_5234 {
    #[inline]
    pub unsafe fn set_key_WriteBarrierMode(this: *mut Self, index: i32, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            mode,
        );
    }
}

impl HashTable_c424 {
    #[inline]
    pub unsafe fn set_key_WriteBarrierMode(this: *mut Self, index: i32, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            mode,
        );
    }
}

impl HashTable_83f8 {
    #[inline]
    pub unsafe fn set_key_WriteBarrierMode(this: *mut Self, index: i32, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            mode,
        );
    }
}

impl HashTable_ae69 {
    #[inline]
    pub unsafe fn set_key_WriteBarrierMode(this: *mut Self, index: i32, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            mode,
        );
    }
}

impl HashTable_StringSet_StringSetShape {
    #[inline]
    pub unsafe fn set_key_WriteBarrierMode(this: *mut Self, index: i32, value: Tagged_Object, mode: WriteBarrierMode) {
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*this).base.base as *mut TaggedArrayBase_FixedArray_Object,
            index as u32,
            value,
            mode,
        );
    }
}

impl HashTable_88c7 {
    #[inline]
    pub unsafe fn SetCapacity(this: *mut Self, capacity: u32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base.base,
            HashTableBase::kCapacityIndex as u32,
            Smi::FromInt(capacity as i32),
        );
    }
}

impl HashTable_0777 {
    #[inline]
    pub unsafe fn SetCapacity(this: *mut Self, capacity: u32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base.base,
            HashTableBase::kCapacityIndex as u32,
            Smi::FromInt(capacity as i32),
        );
    }
}

impl HashTable_GlobalDictionary_a754 {
    #[inline]
    pub unsafe fn SetCapacity(this: *mut Self, capacity: u32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base.base,
            HashTableBase::kCapacityIndex as u32,
            Smi::FromInt(capacity as i32),
        );
    }
}

impl HashTable_NameDictionary_bcd9 {
    #[inline]
    pub unsafe fn SetCapacity(this: *mut Self, capacity: u32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base.base,
            HashTableBase::kCapacityIndex as u32,
            Smi::FromInt(capacity as i32),
        );
    }
}

impl HashTable_3975 {
    #[inline]
    pub unsafe fn SetCapacity(this: *mut Self, capacity: u32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base.base,
            HashTableBase::kCapacityIndex as u32,
            Smi::FromInt(capacity as i32),
        );
    }
}

impl HashTable_NumberDictionary_b611 {
    #[inline]
    pub unsafe fn SetCapacity(this: *mut Self, capacity: u32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base.base,
            HashTableBase::kCapacityIndex as u32,
            Smi::FromInt(capacity as i32),
        );
    }
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    #[inline]
    pub unsafe fn SetCapacity(this: *mut Self, capacity: u32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base.base,
            HashTableBase::kCapacityIndex as u32,
            Smi::FromInt(capacity as i32),
        );
    }
}

impl HashTable_ObjectHashTable_132a {
    #[inline]
    pub unsafe fn SetCapacity(this: *mut Self, capacity: u32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base.base,
            HashTableBase::kCapacityIndex as u32,
            Smi::FromInt(capacity as i32),
        );
    }
}

impl HashTable_5234 {
    #[inline]
    pub unsafe fn SetCapacity(this: *mut Self, capacity: u32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base.base,
            HashTableBase::kCapacityIndex as u32,
            Smi::FromInt(capacity as i32),
        );
    }
}

impl HashTable_c424 {
    #[inline]
    pub unsafe fn SetCapacity(this: *mut Self, capacity: u32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base.base,
            HashTableBase::kCapacityIndex as u32,
            Smi::FromInt(capacity as i32),
        );
    }
}

impl HashTable_83f8 {
    #[inline]
    pub unsafe fn SetCapacity(this: *mut Self, capacity: u32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base.base,
            HashTableBase::kCapacityIndex as u32,
            Smi::FromInt(capacity as i32),
        );
    }
}

impl HashTable_ae69 {
    #[inline]
    pub unsafe fn SetCapacity(this: *mut Self, capacity: u32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base.base,
            HashTableBase::kCapacityIndex as u32,
            Smi::FromInt(capacity as i32),
        );
    }
}

impl HashTable_StringSet_StringSetShape {
    #[inline]
    pub unsafe fn SetCapacity(this: *mut Self, capacity: u32) {
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*this).base.base.base,
            HashTableBase::kCapacityIndex as u32,
            Smi::FromInt(capacity as i32),
        );
    }
}

impl ObjectHashSet {
    #[inline]
    pub unsafe fn Has_i32(this: *mut Self, isolate: *mut Isolate, key: DirectHandle_Object, hash: i32) -> bool {
        HashTable_ObjectHashSet_ObjectHashSetShape::FindEntry(
            this as *mut HashTable_ObjectHashSet_ObjectHashSetShape,
            ReadOnlyRoots::new_Isolate_ptr(isolate),
            key,
            hash,
        )
        .is_found()
    }

    #[inline]
    pub unsafe fn Has(this: *mut Self, isolate: *mut Isolate, key: DirectHandle_Object) -> bool {
        let hash = Object::GetHash(key.op_deref());
        if !HeapObject::IsSmi_Object(hash) {
            return false;
        }
        HashTable_ObjectHashSet_ObjectHashSetShape::FindEntry(
            this as *mut HashTable_ObjectHashSet_ObjectHashSetShape,
            ReadOnlyRoots::new_Isolate_ptr(isolate),
            key,
            Smi::ToInt(hash),
        )
        .is_found()
    }
}

impl ObjectHashTableShapeBase {
    #[inline]
    pub unsafe fn IsMatch(key: DirectHandle_Object, other: Tagged_Object) -> bool {
        Object::SameValue(key.op_deref(), other)
    }
}

impl RegisteredSymbolTableShape {
    #[inline]
    pub unsafe fn IsMatch(key: DirectHandle_String_, value: Tagged_Object) -> bool {
        String_::Equals(
            key.op_arrow().op_arrow().op_arrow(),
            Cast_String__Object_Tagged(value, SourceLocation::CurrentIfDebug()),
        )
    }

    #[inline]
    pub unsafe fn Hash(roots: ReadOnlyRoots, key: DirectHandle_String_) -> u32 {
        Name::EnsureHash(key.op_arrow().op_arrow().op_arrow() as *mut Name)
    }

    #[inline]
    pub unsafe fn HashForObject(roots: ReadOnlyRoots, object: Tagged_Object) -> u32 {
        Name::EnsureHash(Cast_String__Object_Tagged(object, SourceLocation::CurrentIfDebug()).op_arrow() as *mut Name)
    }
}

impl NameToIndexShape {
    #[inline]
    pub unsafe fn IsMatch(key: Tagged_Name, other: Tagged_Object) -> bool { key.base.base.op_eq_1_usize(other.base) }

    #[inline]
    pub unsafe fn HashForObject(roots: ReadOnlyRoots, other: Tagged_Object) -> u32 {
        Name::hash(Cast_Name_Object_Tagged(other, SourceLocation::CurrentIfDebug()).op_arrow())
    }

    #[inline]
    pub unsafe fn Hash(roots: ReadOnlyRoots, key: Tagged_Name) -> u32 { Name::hash(key.op_arrow()) }
}

impl ObjectHashTableShapeBase {
    #[inline]
    pub unsafe fn Hash(roots: ReadOnlyRoots, key: DirectHandle_Object) -> u32 {
        Smi::ToInt(Object::GetHash(key.op_deref())) as u32
    }

    #[inline]
    pub unsafe fn HashForObject(roots: ReadOnlyRoots, other: Tagged_Object) -> u32 {
        Smi::ToInt(Object::GetHash(other)) as u32
    }
}

impl NameToIndexHashTable {
    pub unsafe fn Add_Isolate(
        isolate: *mut Isolate,
        mut table: Handle_NameToIndexHashTable,
        key: DirectHandle_Name,
        index: i32,
    ) -> Handle_NameToIndexHashTable {
        // Check whether the dictionary should be extended.
        table = HashTable_3975::EnsureCapacity_Isolate_Handle(isolate, table, 1, allocation_type::kYoung);
        let raw_table: Tagged_NameToIndexHashTable = table.op_deref();
        // Compute the key object.
        let entry = HashTable_3975::FindInsertionEntry_Isolate(
            raw_table.op_arrow() as *mut HashTable_3975,
            isolate,
            Name::hash(key.op_arrow().op_arrow().op_arrow()),
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*raw_table.op_arrow()).base.base.base.base,
            HashTable_3975::EntryToIndex(entry) as u32,
            Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*raw_table.op_arrow()).base.base.base.base,
            Self::EntryToValueIndex(entry) as u32,
            Smi::FromInt(index),
        );
        HashTableBase::ElementAdded(&raw mut (*raw_table.op_arrow()).base.base);
        table
    }

    pub unsafe fn Add_LocalIsolate(
        isolate: *mut LocalIsolate,
        mut table: Handle_NameToIndexHashTable,
        key: DirectHandle_Name,
        index: i32,
    ) -> Handle_NameToIndexHashTable {
        // Check whether the dictionary should be extended.
        table = HashTable_3975::EnsureCapacity_LocalIsolate_Handle(isolate, table, 1, allocation_type::kYoung);
        let raw_table: Tagged_NameToIndexHashTable = table.op_deref();
        // Compute the key object.
        let entry = HashTable_3975::FindInsertionEntry_LocalIsolate(
            raw_table.op_arrow() as *mut HashTable_3975,
            isolate,
            Name::hash(key.op_arrow().op_arrow().op_arrow()),
        );
        TaggedArrayBase_FixedArray_Object::set(
            &raw mut (*raw_table.op_arrow()).base.base.base.base,
            HashTable_3975::EntryToIndex(entry) as u32,
            Tagged_Object::new_TaggedImpl_1_usize(key.op_deref().base.base),
            TaggedArrayBase_FixedArray_Object::kDefaultMode,
        );
        TaggedArrayBase_FixedArray_Object::set_Object_enable_if_0(
            &raw mut (*raw_table.op_arrow()).base.base.base.base,
            Self::EntryToValueIndex(entry) as u32,
            Smi::FromInt(index),
        );
        HashTableBase::ElementAdded(&raw mut (*raw_table.op_arrow()).base.base);
        table
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseShape_u32 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseShape_DirectHandle_Name {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseShape_DirectHandle_Object {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseShape_DirectHandle_String_ {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseShape_HashTableKey_ptr {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseShape_Tagged_Name {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseShape_Tagged_String_ {
    pub _empty: u8,
}

impl BaseShape_u32 {
    #[inline]
    pub unsafe fn Unwrap(key: Tagged_Object) -> Tagged_Object { key }
}

impl BaseShape_DirectHandle_Name {
    #[inline]
    pub unsafe fn Unwrap(key: Tagged_Object) -> Tagged_Object { key }
}

impl BaseShape_DirectHandle_Object {
    #[inline]
    pub unsafe fn Unwrap(key: Tagged_Object) -> Tagged_Object { key }
}

impl BaseShape_DirectHandle_String_ {
    #[inline]
    pub unsafe fn Unwrap(key: Tagged_Object) -> Tagged_Object { key }
}

impl BaseShape_HashTableKey_ptr {
    #[inline]
    pub unsafe fn Unwrap(key: Tagged_Object) -> Tagged_Object { key }
}

impl BaseShape_Tagged_Name {
    #[inline]
    pub unsafe fn Unwrap(key: Tagged_Object) -> Tagged_Object { key }
}

impl BaseShape_Tagged_String_ {
    #[inline]
    pub unsafe fn Unwrap(key: Tagged_Object) -> Tagged_Object { key }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableBase {
    pub base: FixedArray,
}

impl HashTableBase {
    // Note: these are currently Smi fields but treated as uint32_t.
    // TODO(saelo): these really should be raw uint32_t fields and not Smis. This
    // requires deriving from TaggedArrayBase instead of FixedArray (see also the
    // TODO in HashTable below), then adding custom fields to the ShapeT, and
    // finally providing a custom BodyDescriptor that skips over these fields.
    pub const kNumberOfElementsIndex: i32 = 0;

    pub const kNumberOfDeletedElementsIndex: i32 = 1;

    pub const kCapacityIndex: i32 = 2;

    pub const kPrefixStartIndex: i32 = 3;

    // Minimum capacity for newly created hash tables.
    pub const kMinCapacity: u32 = 4;

    #[inline]
    pub unsafe fn NextProbe(last: InternalIndex, number: u32, size: u32) -> InternalIndex {
        InternalIndex::new((last.as_uint32().wrapping_add(number) & size.wrapping_sub(1)) as usize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTable_88c7 {
    pub base: HashTableBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTable_0777 {
    pub base: HashTableBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTable_GlobalDictionary_a754 {
    pub base: HashTableBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTable_NameDictionary_bcd9 {
    pub base: HashTableBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTable_3975 {
    pub base: HashTableBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTable_NumberDictionary_b611 {
    pub base: HashTableBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTable_ObjectHashSet_ObjectHashSetShape {
    pub base: HashTableBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTable_ObjectHashTable_132a {
    pub base: HashTableBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTable_5234 {
    pub base: HashTableBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTable_c424 {
    pub base: HashTableBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTable_83f8 {
    pub base: HashTableBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTable_ae69 {
    pub base: HashTableBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTable_StringSet_StringSetShape {
    pub base: HashTableBase,
}

impl HashTable_88c7 {
    // Returns probe entry.
    #[inline]
    pub unsafe fn FirstProbe(hash: u32, size: u32) -> InternalIndex {
        if !CompilationCacheShape::kDoHashSpreading || size <= 1 << CompilationCacheShape::kHashBits {
            return InternalIndex::new((hash & size.wrapping_sub(1)) as usize);
        }
        let coefficient: u32 = size.wrapping_shr(CompilationCacheShape::kHashBits);
        InternalIndex::new((hash.wrapping_mul(coefficient) & size.wrapping_sub(1)) as usize)
    }
}

impl HashTable_0777 {
    #[inline]
    pub unsafe fn FirstProbe(hash: u32, size: u32) -> InternalIndex {
        if !EphemeronHashTableShape::kDoHashSpreading
            || size <= 1u32.wrapping_shl(*EphemeronHashTableShape_kHashBits.p())
        {
            return InternalIndex::new((hash & size.wrapping_sub(1)) as usize);
        }
        let coefficient: u32 = size.wrapping_shr(*EphemeronHashTableShape_kHashBits.p());
        InternalIndex::new((hash.wrapping_mul(coefficient) & size.wrapping_sub(1)) as usize)
    }
}

impl HashTable_GlobalDictionary_a754 {
    #[inline]
    pub unsafe fn FirstProbe(hash: u32, size: u32) -> InternalIndex {
        if !BaseDictionaryShape_DirectHandle_Name::kDoHashSpreading
            || size <= 1 << BaseDictionaryShape_DirectHandle_Name::kHashBits
        {
            return InternalIndex::new((hash & size.wrapping_sub(1)) as usize);
        }
        let coefficient: u32 = size.wrapping_shr(BaseDictionaryShape_DirectHandle_Name::kHashBits);
        InternalIndex::new((hash.wrapping_mul(coefficient) & size.wrapping_sub(1)) as usize)
    }
}

impl HashTable_NameDictionary_bcd9 {
    #[inline]
    pub unsafe fn FirstProbe(hash: u32, size: u32) -> InternalIndex {
        if !BaseDictionaryShape_DirectHandle_Name::kDoHashSpreading
            || size <= 1 << BaseDictionaryShape_DirectHandle_Name::kHashBits
        {
            return InternalIndex::new((hash & size.wrapping_sub(1)) as usize);
        }
        let coefficient: u32 = size.wrapping_shr(BaseDictionaryShape_DirectHandle_Name::kHashBits);
        InternalIndex::new((hash.wrapping_mul(coefficient) & size.wrapping_sub(1)) as usize)
    }
}

impl HashTable_3975 {
    #[inline]
    pub unsafe fn FirstProbe(hash: u32, size: u32) -> InternalIndex {
        if !NameToIndexShape::kDoHashSpreading || size <= 1 << NameToIndexShape::kHashBits {
            return InternalIndex::new((hash & size.wrapping_sub(1)) as usize);
        }
        let coefficient: u32 = size.wrapping_shr(NameToIndexShape::kHashBits);
        InternalIndex::new((hash.wrapping_mul(coefficient) & size.wrapping_sub(1)) as usize)
    }
}

impl HashTable_NumberDictionary_b611 {
    #[inline]
    pub unsafe fn FirstProbe(hash: u32, size: u32) -> InternalIndex {
        if !BaseDictionaryShape_u32::kDoHashSpreading || size <= 1 << BaseDictionaryShape_u32::kHashBits {
            return InternalIndex::new((hash & size.wrapping_sub(1)) as usize);
        }
        let coefficient: u32 = size.wrapping_shr(BaseDictionaryShape_u32::kHashBits);
        InternalIndex::new((hash.wrapping_mul(coefficient) & size.wrapping_sub(1)) as usize)
    }
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    #[inline]
    pub unsafe fn FirstProbe(hash: u32, size: u32) -> InternalIndex {
        if !ObjectHashTableShape::kDoHashSpreading || size <= 1 << ObjectHashTableShape::kHashBits {
            return InternalIndex::new((hash & size.wrapping_sub(1)) as usize);
        }
        let coefficient: u32 = size.wrapping_shr(ObjectHashTableShape::kHashBits);
        InternalIndex::new((hash.wrapping_mul(coefficient) & size.wrapping_sub(1)) as usize)
    }
}

impl HashTable_ObjectHashTable_132a {
    #[inline]
    pub unsafe fn FirstProbe(hash: u32, size: u32) -> InternalIndex {
        if !ObjectHashTableShape::kDoHashSpreading || size <= 1 << ObjectHashTableShape::kHashBits {
            return InternalIndex::new((hash & size.wrapping_sub(1)) as usize);
        }
        let coefficient: u32 = size.wrapping_shr(ObjectHashTableShape::kHashBits);
        InternalIndex::new((hash.wrapping_mul(coefficient) & size.wrapping_sub(1)) as usize)
    }
}

impl HashTable_5234 {
    #[inline]
    pub unsafe fn FirstProbe(hash: u32, size: u32) -> InternalIndex {
        if !ObjectHashTableShape::kDoHashSpreading || size <= 1 << ObjectHashTableShape::kHashBits {
            return InternalIndex::new((hash & size.wrapping_sub(1)) as usize);
        }
        let coefficient: u32 = size.wrapping_shr(ObjectHashTableShape::kHashBits);
        InternalIndex::new((hash.wrapping_mul(coefficient) & size.wrapping_sub(1)) as usize)
    }
}

impl HashTable_c424 {
    #[inline]
    pub unsafe fn FirstProbe(hash: u32, size: u32) -> InternalIndex {
        if !RegisteredSymbolTableShape::kDoHashSpreading || size <= 1 << RegisteredSymbolTableShape::kHashBits {
            return InternalIndex::new((hash & size.wrapping_sub(1)) as usize);
        }
        let coefficient: u32 = size.wrapping_shr(RegisteredSymbolTableShape::kHashBits);
        InternalIndex::new((hash.wrapping_mul(coefficient) & size.wrapping_sub(1)) as usize)
    }
}

impl HashTable_83f8 {
    #[inline]
    pub unsafe fn FirstProbe(hash: u32, size: u32) -> InternalIndex {
        if !BaseDictionaryShape_DirectHandle_Name::kDoHashSpreading
            || size <= 1 << BaseDictionaryShape_DirectHandle_Name::kHashBits
        {
            return InternalIndex::new((hash & size.wrapping_sub(1)) as usize);
        }
        let coefficient: u32 = size.wrapping_shr(BaseDictionaryShape_DirectHandle_Name::kHashBits);
        InternalIndex::new((hash.wrapping_mul(coefficient) & size.wrapping_sub(1)) as usize)
    }
}

impl HashTable_ae69 {
    #[inline]
    pub unsafe fn FirstProbe(hash: u32, size: u32) -> InternalIndex {
        if !BaseDictionaryShape_u32::kDoHashSpreading || size <= 1 << BaseDictionaryShape_u32::kHashBits {
            return InternalIndex::new((hash & size.wrapping_sub(1)) as usize);
        }
        let coefficient: u32 = size.wrapping_shr(BaseDictionaryShape_u32::kHashBits);
        InternalIndex::new((hash.wrapping_mul(coefficient) & size.wrapping_sub(1)) as usize)
    }
}

impl HashTable_StringSet_StringSetShape {
    #[inline]
    pub unsafe fn FirstProbe(hash: u32, size: u32) -> InternalIndex {
        if !StringSetShape::kDoHashSpreading || size <= 1 << StringSetShape::kHashBits {
            return InternalIndex::new((hash & size.wrapping_sub(1)) as usize);
        }
        let coefficient: u32 = size.wrapping_shr(StringSetShape::kHashBits);
        InternalIndex::new((hash.wrapping_mul(coefficient) & size.wrapping_sub(1)) as usize)
    }
}

impl HashTable_88c7 {
    pub const kElementsStartIndex: i32 = HashTableBase::kPrefixStartIndex + CompilationCacheShape::kPrefixSize;
}

impl HashTable_0777 {
    pub const kElementsStartIndex: i32 = HashTableBase::kPrefixStartIndex + ObjectHashTableShapeBase::kPrefixSize;
}

impl HashTable_GlobalDictionary_a754 {
    pub const kElementsStartIndex: i32 = HashTableBase::kPrefixStartIndex + GlobalDictionaryShape::kPrefixSize;
}

impl HashTable_NameDictionary_bcd9 {
    pub const kElementsStartIndex: i32 = HashTableBase::kPrefixStartIndex + NameDictionaryShape::kPrefixSize;
}

impl HashTable_3975 {
    pub const kElementsStartIndex: i32 = HashTableBase::kPrefixStartIndex + NameToIndexShape::kPrefixSize;
}

impl HashTable_NumberDictionary_b611 {
    pub const kElementsStartIndex: i32 = HashTableBase::kPrefixStartIndex + NumberDictionaryShape::kPrefixSize;
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    pub const kElementsStartIndex: i32 = HashTableBase::kPrefixStartIndex + ObjectHashSetShape::kPrefixSize;
}

impl HashTable_ObjectHashTable_132a {
    pub const kElementsStartIndex: i32 = HashTableBase::kPrefixStartIndex + ObjectHashTableShapeBase::kPrefixSize;
}

impl HashTable_5234 {
    pub const kElementsStartIndex: i32 = HashTableBase::kPrefixStartIndex + ObjectHashTableShapeBase::kPrefixSize;
}

impl HashTable_c424 {
    pub const kElementsStartIndex: i32 = HashTableBase::kPrefixStartIndex + RegisteredSymbolTableShape::kPrefixSize;
}

impl HashTable_83f8 {
    pub const kElementsStartIndex: i32 = HashTableBase::kPrefixStartIndex + SimpleNameDictionaryShape::kPrefixSize;
}

impl HashTable_ae69 {
    pub const kElementsStartIndex: i32 = HashTableBase::kPrefixStartIndex + SimpleNumberDictionaryShape::kPrefixSize;
}

impl HashTable_StringSet_StringSetShape {
    pub const kElementsStartIndex: i32 = HashTableBase::kPrefixStartIndex + StringSetShape::kPrefixSize;
}

impl HashTable_88c7 {
    pub const kEntrySize: i32 = CompilationCacheShape::kEntrySize;
}

impl HashTable_0777 {
    pub const kEntrySize: i32 = ObjectHashTableShapeBase::kEntrySize;
}

impl HashTable_GlobalDictionary_a754 {
    pub const kEntrySize: i32 = GlobalDictionaryShape::kEntrySize;
}

impl HashTable_NameDictionary_bcd9 {
    pub const kEntrySize: i32 = NameDictionaryShape::kEntrySize;
}

impl HashTable_3975 {
    pub const kEntrySize: i32 = NameToIndexShape::kEntrySize;
}

impl HashTable_NumberDictionary_b611 {
    pub const kEntrySize: i32 = NumberDictionaryShape::kEntrySize;
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    pub const kEntrySize: i32 = ObjectHashSetShape::kEntrySize;
}

impl HashTable_ObjectHashTable_132a {
    pub const kEntrySize: i32 = ObjectHashTableShapeBase::kEntrySize;
}

impl HashTable_5234 {
    pub const kEntrySize: i32 = ObjectMultiHashTableShape_2::kEntrySize;
}

impl HashTable_c424 {
    pub const kEntrySize: i32 = RegisteredSymbolTableShape::kEntrySize;
}

impl HashTable_83f8 {
    pub const kEntrySize: i32 = SimpleNameDictionaryShape::kEntrySize;
}

impl HashTable_ae69 {
    pub const kEntrySize: i32 = SimpleNumberDictionaryShape::kEntrySize;
}

impl HashTable_StringSet_StringSetShape {
    pub const kEntrySize: i32 = StringSetShape::kEntrySize;
}

impl HashTable_88c7 {
    pub const kEntryKeyIndex: i32 = 0;
}

impl HashTable_0777 {
    pub const kEntryKeyIndex: i32 = 0;
}

impl HashTable_GlobalDictionary_a754 {
    pub const kEntryKeyIndex: i32 = 0;
}

impl HashTable_NameDictionary_bcd9 {
    pub const kEntryKeyIndex: i32 = 0;
}

impl HashTable_3975 {
    pub const kEntryKeyIndex: i32 = 0;
}

impl HashTable_NumberDictionary_b611 {
    pub const kEntryKeyIndex: i32 = 0;
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    pub const kEntryKeyIndex: i32 = 0;
}

impl HashTable_ObjectHashTable_132a {
    pub const kEntryKeyIndex: i32 = 0;
}

impl HashTable_5234 {
    pub const kEntryKeyIndex: i32 = 0;
}

impl HashTable_c424 {
    pub const kEntryKeyIndex: i32 = 0;
}

impl HashTable_83f8 {
    pub const kEntryKeyIndex: i32 = 0;
}

impl HashTable_ae69 {
    pub const kEntryKeyIndex: i32 = 0;
}

impl HashTable_StringSet_StringSetShape {
    pub const kEntryKeyIndex: i32 = 0;
}

impl HashTable_88c7 {
    pub const kElementsStartOffset: i32 = 20;
}

impl HashTable_0777 {
    pub const kElementsStartOffset: i32 = 20;
}

pub static HashTable_0777_kElementsStartOffset_: rt::Const<i32> = rt::Const::new(HashTable_0777::kElementsStartOffset);

impl HashTable_GlobalDictionary_a754 {
    pub const kElementsStartOffset: i32 = 28;
}

impl HashTable_NameDictionary_bcd9 {
    pub const kElementsStartOffset: i32 = 32;
}

impl HashTable_3975 {
    pub const kElementsStartOffset: i32 = 20;
}

impl HashTable_NumberDictionary_b611 {
    pub const kElementsStartOffset: i32 = 24;
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    pub const kElementsStartOffset: i32 = 20;
}

impl HashTable_ObjectHashTable_132a {
    pub const kElementsStartOffset: i32 = 20;
}

impl HashTable_5234 {
    pub const kElementsStartOffset: i32 = 20;
}

impl HashTable_c424 {
    pub const kElementsStartOffset: i32 = 20;
}

impl HashTable_83f8 {
    pub const kElementsStartOffset: i32 = 20;
}

impl HashTable_ae69 {
    pub const kElementsStartOffset: i32 = 20;
}

impl HashTable_StringSet_StringSetShape {
    pub const kElementsStartOffset: i32 = 20;
}

impl HashTable_88c7 {
    // Maximal capacity of HashTable. Based on maximal length of underlying
    // FixedArray. Staying below kMaxCapacity also ensures that EntryToIndex
    // cannot overflow.
    pub const kMaxCapacity: u32 = 33554432;
}

impl HashTable_0777 {
    pub const kMaxCapacity: u32 = 33554432;
}

impl HashTable_GlobalDictionary_a754 {
    pub const kMaxCapacity: u32 = 67108864;
}

impl HashTable_NameDictionary_bcd9 {
    pub const kMaxCapacity: u32 = 33554432;
}

impl HashTable_3975 {
    pub const kMaxCapacity: u32 = 33554432;
}

impl HashTable_NumberDictionary_b611 {
    pub const kMaxCapacity: u32 = 33554432;
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    pub const kMaxCapacity: u32 = 67108864;
}

impl HashTable_ObjectHashTable_132a {
    pub const kMaxCapacity: u32 = 33554432;
}

impl HashTable_5234 {
    pub const kMaxCapacity: u32 = 33554432;
}

impl HashTable_c424 {
    pub const kMaxCapacity: u32 = 33554432;
}

impl HashTable_83f8 {
    pub const kMaxCapacity: u32 = 33554432;
}

impl HashTable_ae69 {
    pub const kMaxCapacity: u32 = 33554432;
}

impl HashTable_StringSet_StringSetShape {
    pub const kMaxCapacity: u32 = 67108864;
}

impl HashTable_88c7 {
    // Don't shrink a HashTable below this capacity.
    pub const kMinShrinkCapacity: i32 = 16;
}

impl HashTable_0777 {
    pub const kMinShrinkCapacity: i32 = 16;
}

impl HashTable_GlobalDictionary_a754 {
    pub const kMinShrinkCapacity: i32 = 16;
}

impl HashTable_NameDictionary_bcd9 {
    pub const kMinShrinkCapacity: i32 = 16;
}

impl HashTable_3975 {
    pub const kMinShrinkCapacity: i32 = 16;
}

impl HashTable_NumberDictionary_b611 {
    pub const kMinShrinkCapacity: i32 = 16;
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    pub const kMinShrinkCapacity: i32 = 16;
}

impl HashTable_ObjectHashTable_132a {
    pub const kMinShrinkCapacity: i32 = 16;
}

impl HashTable_5234 {
    pub const kMinShrinkCapacity: i32 = 16;
}

impl HashTable_c424 {
    pub const kMinShrinkCapacity: i32 = 16;
}

impl HashTable_83f8 {
    pub const kMinShrinkCapacity: i32 = 16;
}

impl HashTable_ae69 {
    pub const kMinShrinkCapacity: i32 = 16;
}

impl HashTable_StringSet_StringSetShape {
    pub const kMinShrinkCapacity: i32 = 16;
}

impl HashTable_88c7 {
    // Keep already-old hashtables in old space when growing above this capacity.
    pub const kMinCapacityForOldGrowth: i32 = 256;
}

impl HashTable_0777 {
    pub const kMinCapacityForOldGrowth: i32 = 256;
}

impl HashTable_GlobalDictionary_a754 {
    pub const kMinCapacityForOldGrowth: i32 = 256;
}

impl HashTable_NameDictionary_bcd9 {
    pub const kMinCapacityForOldGrowth: i32 = 256;
}

impl HashTable_3975 {
    pub const kMinCapacityForOldGrowth: i32 = 256;
}

impl HashTable_NumberDictionary_b611 {
    pub const kMinCapacityForOldGrowth: i32 = 256;
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    pub const kMinCapacityForOldGrowth: i32 = 256;
}

impl HashTable_ObjectHashTable_132a {
    pub const kMinCapacityForOldGrowth: i32 = 256;
}

impl HashTable_5234 {
    pub const kMinCapacityForOldGrowth: i32 = 256;
}

impl HashTable_c424 {
    pub const kMinCapacityForOldGrowth: i32 = 256;
}

impl HashTable_83f8 {
    pub const kMinCapacityForOldGrowth: i32 = 256;
}

impl HashTable_ae69 {
    pub const kMinCapacityForOldGrowth: i32 = 256;
}

impl HashTable_StringSet_StringSetShape {
    pub const kMinCapacityForOldGrowth: i32 = 256;
}

impl HashTable_NameDictionary_bcd9 {
    pub const kMaxRegularCapacity: i32 = kMaxRegularHeapObjectSize / 32;
}

impl HashTable_88c7 {
    // Returns the index for an entry (of the key)
    #[inline]
    pub unsafe fn EntryToIndex(entry: InternalIndex) -> i32 {
        entry.as_int().wrapping_mul(Self::kEntrySize).wrapping_add(Self::kElementsStartIndex)
    }
}

impl HashTable_0777 {
    #[inline]
    pub unsafe fn EntryToIndex(entry: InternalIndex) -> i32 {
        entry.as_int().wrapping_mul(Self::kEntrySize).wrapping_add(Self::kElementsStartIndex)
    }
}

impl HashTable_GlobalDictionary_a754 {
    #[inline]
    pub unsafe fn EntryToIndex(entry: InternalIndex) -> i32 {
        entry.as_int().wrapping_mul(Self::kEntrySize).wrapping_add(Self::kElementsStartIndex)
    }
}

impl HashTable_NameDictionary_bcd9 {
    #[inline]
    pub unsafe fn EntryToIndex(entry: InternalIndex) -> i32 {
        entry.as_int().wrapping_mul(Self::kEntrySize).wrapping_add(Self::kElementsStartIndex)
    }
}

impl HashTable_3975 {
    #[inline]
    pub unsafe fn EntryToIndex(entry: InternalIndex) -> i32 {
        entry.as_int().wrapping_mul(Self::kEntrySize).wrapping_add(Self::kElementsStartIndex)
    }
}

impl HashTable_NumberDictionary_b611 {
    #[inline]
    pub unsafe fn EntryToIndex(entry: InternalIndex) -> i32 {
        entry.as_int().wrapping_mul(Self::kEntrySize).wrapping_add(Self::kElementsStartIndex)
    }
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    #[inline]
    pub unsafe fn EntryToIndex(entry: InternalIndex) -> i32 {
        entry.as_int().wrapping_mul(Self::kEntrySize).wrapping_add(Self::kElementsStartIndex)
    }
}

impl HashTable_ObjectHashTable_132a {
    #[inline]
    pub unsafe fn EntryToIndex(entry: InternalIndex) -> i32 {
        entry.as_int().wrapping_mul(Self::kEntrySize).wrapping_add(Self::kElementsStartIndex)
    }
}

impl HashTable_5234 {
    #[inline]
    pub unsafe fn EntryToIndex(entry: InternalIndex) -> i32 {
        entry.as_int().wrapping_mul(Self::kEntrySize).wrapping_add(Self::kElementsStartIndex)
    }
}

impl HashTable_c424 {
    #[inline]
    pub unsafe fn EntryToIndex(entry: InternalIndex) -> i32 {
        entry.as_int().wrapping_mul(Self::kEntrySize).wrapping_add(Self::kElementsStartIndex)
    }
}

impl HashTable_83f8 {
    #[inline]
    pub unsafe fn EntryToIndex(entry: InternalIndex) -> i32 {
        entry.as_int().wrapping_mul(Self::kEntrySize).wrapping_add(Self::kElementsStartIndex)
    }
}

impl HashTable_ae69 {
    #[inline]
    pub unsafe fn EntryToIndex(entry: InternalIndex) -> i32 {
        entry.as_int().wrapping_mul(Self::kEntrySize).wrapping_add(Self::kElementsStartIndex)
    }
}

impl HashTable_StringSet_StringSetShape {
    #[inline]
    pub unsafe fn EntryToIndex(entry: InternalIndex) -> i32 {
        entry.as_int().wrapping_mul(Self::kEntrySize).wrapping_add(Self::kElementsStartIndex)
    }
}

impl HashTable_88c7 {
    // Returns the entry for an index (of the key)
    #[inline]
    pub unsafe fn IndexToEntry(index: i32) -> InternalIndex {
        InternalIndex::new((index.wrapping_sub(Self::kElementsStartIndex) / Self::kEntrySize) as usize)
    }
}

impl HashTable_0777 {
    #[inline]
    pub unsafe fn IndexToEntry(index: i32) -> InternalIndex {
        InternalIndex::new((index.wrapping_sub(Self::kElementsStartIndex) / Self::kEntrySize) as usize)
    }
}

impl HashTable_GlobalDictionary_a754 {
    #[inline]
    pub unsafe fn IndexToEntry(index: i32) -> InternalIndex {
        InternalIndex::new(index.wrapping_sub(Self::kElementsStartIndex) as usize)
    }
}

impl HashTable_NameDictionary_bcd9 {
    #[inline]
    pub unsafe fn IndexToEntry(index: i32) -> InternalIndex {
        InternalIndex::new((index.wrapping_sub(Self::kElementsStartIndex) / Self::kEntrySize) as usize)
    }
}

impl HashTable_3975 {
    #[inline]
    pub unsafe fn IndexToEntry(index: i32) -> InternalIndex {
        InternalIndex::new((index.wrapping_sub(Self::kElementsStartIndex) / Self::kEntrySize) as usize)
    }
}

impl HashTable_NumberDictionary_b611 {
    #[inline]
    pub unsafe fn IndexToEntry(index: i32) -> InternalIndex {
        InternalIndex::new((index.wrapping_sub(Self::kElementsStartIndex) / Self::kEntrySize) as usize)
    }
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    #[inline]
    pub unsafe fn IndexToEntry(index: i32) -> InternalIndex {
        InternalIndex::new(index.wrapping_sub(Self::kElementsStartIndex) as usize)
    }
}

impl HashTable_ObjectHashTable_132a {
    #[inline]
    pub unsafe fn IndexToEntry(index: i32) -> InternalIndex {
        InternalIndex::new((index.wrapping_sub(Self::kElementsStartIndex) / Self::kEntrySize) as usize)
    }
}

impl HashTable_5234 {
    #[inline]
    pub unsafe fn IndexToEntry(index: i32) -> InternalIndex {
        InternalIndex::new((index.wrapping_sub(Self::kElementsStartIndex) / Self::kEntrySize) as usize)
    }
}

impl HashTable_c424 {
    #[inline]
    pub unsafe fn IndexToEntry(index: i32) -> InternalIndex {
        InternalIndex::new((index.wrapping_sub(Self::kElementsStartIndex) / Self::kEntrySize) as usize)
    }
}

impl HashTable_83f8 {
    #[inline]
    pub unsafe fn IndexToEntry(index: i32) -> InternalIndex {
        InternalIndex::new((index.wrapping_sub(Self::kElementsStartIndex) / Self::kEntrySize) as usize)
    }
}

impl HashTable_ae69 {
    #[inline]
    pub unsafe fn IndexToEntry(index: i32) -> InternalIndex {
        InternalIndex::new((index.wrapping_sub(Self::kElementsStartIndex) / Self::kEntrySize) as usize)
    }
}

impl HashTable_StringSet_StringSetShape {
    #[inline]
    pub unsafe fn IndexToEntry(index: i32) -> InternalIndex {
        InternalIndex::new(index.wrapping_sub(Self::kElementsStartIndex) as usize)
    }
}

impl HashTable_88c7 {
    // Returns the index for a slot address in the object.
    #[inline]
    pub unsafe fn SlotToIndex(object: usize, slot: usize) -> i32 {
        (slot.wrapping_sub(object).wrapping_sub(size_of::<HashTableBase>()) / kTaggedSize as usize) as i32
    }
}

impl HashTable_0777 {
    #[inline]
    pub unsafe fn SlotToIndex(object: usize, slot: usize) -> i32 {
        (slot.wrapping_sub(object).wrapping_sub(size_of::<HashTableBase>()) / kTaggedSize as usize) as i32
    }
}

impl HashTable_GlobalDictionary_a754 {
    #[inline]
    pub unsafe fn SlotToIndex(object: usize, slot: usize) -> i32 {
        (slot.wrapping_sub(object).wrapping_sub(size_of::<HashTableBase>()) / kTaggedSize as usize) as i32
    }
}

impl HashTable_NameDictionary_bcd9 {
    #[inline]
    pub unsafe fn SlotToIndex(object: usize, slot: usize) -> i32 {
        (slot.wrapping_sub(object).wrapping_sub(size_of::<HashTableBase>()) / kTaggedSize as usize) as i32
    }
}

impl HashTable_3975 {
    #[inline]
    pub unsafe fn SlotToIndex(object: usize, slot: usize) -> i32 {
        (slot.wrapping_sub(object).wrapping_sub(size_of::<HashTableBase>()) / kTaggedSize as usize) as i32
    }
}

impl HashTable_NumberDictionary_b611 {
    #[inline]
    pub unsafe fn SlotToIndex(object: usize, slot: usize) -> i32 {
        (slot.wrapping_sub(object).wrapping_sub(size_of::<HashTableBase>()) / kTaggedSize as usize) as i32
    }
}

impl HashTable_ObjectHashSet_ObjectHashSetShape {
    #[inline]
    pub unsafe fn SlotToIndex(object: usize, slot: usize) -> i32 {
        (slot.wrapping_sub(object).wrapping_sub(size_of::<HashTableBase>()) / kTaggedSize as usize) as i32
    }
}

impl HashTable_ObjectHashTable_132a {
    #[inline]
    pub unsafe fn SlotToIndex(object: usize, slot: usize) -> i32 {
        (slot.wrapping_sub(object).wrapping_sub(size_of::<HashTableBase>()) / kTaggedSize as usize) as i32
    }
}

impl HashTable_5234 {
    #[inline]
    pub unsafe fn SlotToIndex(object: usize, slot: usize) -> i32 {
        (slot.wrapping_sub(object).wrapping_sub(size_of::<HashTableBase>()) / kTaggedSize as usize) as i32
    }
}

impl HashTable_c424 {
    #[inline]
    pub unsafe fn SlotToIndex(object: usize, slot: usize) -> i32 {
        (slot.wrapping_sub(object).wrapping_sub(size_of::<HashTableBase>()) / kTaggedSize as usize) as i32
    }
}

impl HashTable_83f8 {
    #[inline]
    pub unsafe fn SlotToIndex(object: usize, slot: usize) -> i32 {
        (slot.wrapping_sub(object).wrapping_sub(size_of::<HashTableBase>()) / kTaggedSize as usize) as i32
    }
}

impl HashTable_ae69 {
    #[inline]
    pub unsafe fn SlotToIndex(object: usize, slot: usize) -> i32 {
        (slot.wrapping_sub(object).wrapping_sub(size_of::<HashTableBase>()) / kTaggedSize as usize) as i32
    }
}

impl HashTable_StringSet_StringSetShape {
    #[inline]
    pub unsafe fn SlotToIndex(object: usize, slot: usize) -> i32 {
        (slot.wrapping_sub(object).wrapping_sub(size_of::<HashTableBase>()) / kTaggedSize as usize) as i32
    }
}

// HashTableKey is an abstract superclass for virtual key behavior.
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

    // Returns the hash value for this key.
    // Required.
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
    // TODO(marja): Investigate whether adding hash spreading here would help
    // other use cases.
    pub const kDoHashSpreading: bool = false;

    pub const kHashBits: u32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronHashTableShape {
    pub _empty: u8,
}

impl EphemeronHashTableShape {
    // To support large WeakMaps, spread the probes more evenly if the hash table
    // is big and we don't have enough hash bits to cover it all. This needs to be
    // in sync with code generated by WeakCollectionsBuiltinsAssembler.
    pub const kDoHashSpreading: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectHashTableBase_9f5f {
    pub base: HashTable_0777,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectHashTableBase_ObjectHashTable_cadf {
    pub base: HashTable_ObjectHashTable_132a,
}

impl ObjectHashTableBase_9f5f {
    // Returns the index to the value of an entry.
    #[inline]
    pub unsafe fn EntryToValueIndex(entry: InternalIndex) -> i32 {
        HashTable_0777::EntryToIndex(entry).wrapping_add(ObjectHashTableShapeBase::kEntryValueIndex)
    }
}

impl ObjectHashTableBase_ObjectHashTable_cadf {
    #[inline]
    pub unsafe fn EntryToValueIndex(entry: InternalIndex) -> i32 {
        HashTable_ObjectHashTable_132a::EntryToIndex(entry).wrapping_add(ObjectHashTableShapeBase::kEntryValueIndex)
    }
}

// ObjectHashTable maps keys that are arbitrary objects to object values by
// using the identity hash of the key for hashing purposes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectHashTable {
    pub base: ObjectHashTableBase_ObjectHashTable_cadf,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EphemeronHashTable {
    pub base: ObjectHashTableBase_9f5f,
}

// ObjectMultihashTable is a hash table that maps Object keys to N Object
// values. The Object values are stored inline in the underlying FixedArray.
//
// This is not a generic multimap where each key can map to a variable number of
// values. Each key always maps to exactly N values.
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
    pub base: HashTable_5234,
}

impl ObjectMultiHashTableBase_ObjectTwoHashTable_2 {
    #[inline]
    pub unsafe fn EntryToValueIndexStart(entry: InternalIndex) -> i32 {
        HashTable_5234::EntryToIndex(entry).wrapping_add(ObjectHashTableShapeBase::kEntryValueIndex)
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
    pub base: HashTable_ObjectHashSet_ObjectHashSetShape,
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
    pub base: HashTable_3975,
}

impl NameToIndexHashTable {
    pub const kEntryValueIndex: i32 = NameToIndexShape::kEntryValueIndex;

    #[inline]
    pub unsafe fn EntryToValueIndex(entry: InternalIndex) -> i32 {
        HashTable_3975::EntryToIndex(entry).wrapping_add(NameToIndexShape::kEntryValueIndex)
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
    pub base: HashTable_c424,
}

impl RegisteredSymbolTable {
    #[inline]
    pub unsafe fn EntryToValueIndex(entry: InternalIndex) -> i32 {
        HashTable_c424::EntryToIndex(entry).wrapping_add(RegisteredSymbolTableShape::kEntryValueIndex)
    }
}

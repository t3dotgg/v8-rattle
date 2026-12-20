// Copyright 2017 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/hash-table-inl.h, src/objects/hash-table.h

use crate::lib::bit::bit_ceil;
use crate::src::common::globals::{
    AllocationType, HeapObjectReferenceType, MAX_REGULAR_HEAP_OBJECT_SIZE, RelaxedLoadTag, TAGGED_SIZE,
};
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::heap_write_barrier::WriteBarrier;
use crate::src::objects::dictionary;
use crate::src::objects::casting::cast;
use crate::src::objects::compilation_cache_table::{
    CompilationCacheShape, CompilationCacheTable, Hash, HashForObject, IsMatch,
};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::dictionary::{
    DO_HASH_SPREADING, GetMap, GlobalDictionary, GlobalDictionaryShape, NameDictionary, NameDictionaryShape,
    NumberDictionary, NumberDictionaryShape, SimpleNameDictionary, SimpleNameDictionaryShape, SimpleNumberDictionary,
    SimpleNumberDictionaryShape, Unwrap,
};
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{HASH_BITS, Make, Object, WriteBarrierMode};
use crate::src::objects::oddball_predicates::{
    is_the_hole_object, is_the_hole_object_with_roots, is_undefined_object, is_undefined_object_with_roots,
};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::String;
use crate::src::objects::string_set::{StringSet, StringSetShape};
use crate::src::objects::tagged::{ReadOnly, Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::tagged_field::TaggedMember;
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::roots::roots::{EarlyReadOnlyRoots, ReadOnlyRoots, RootsTable, get_read_only_roots};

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
//     static const int PREFIX_SIZE = ..;
//     // The Element size indicates number of elements per entry.
//     static const int ENTRY_SIZE = ..;
//     // Indicates whether IsMatch can deal with other being the_hole (a
//     // deleted entry).
//     static const bool MATCH_NEEDS_HOLE_CHECK = ..;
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
    pub unsafe fn unwrap(key: TaggedObject) -> TaggedObject { key }
}

impl<KeyT: Copy> Unwrap for BaseShape<KeyT> {
    #[inline(always)]
    unsafe fn unwrap(key: TaggedObject) -> TaggedObject { BaseShape::<KeyT>::unwrap(key) }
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
    pub const NUMBER_OF_ELEMENTS_INDEX: i32 = 0;

    pub const NUMBER_OF_DELETED_ELEMENTS_INDEX: i32 = 1;

    pub const CAPACITY_INDEX: i32 = 2;

    pub const PREFIX_START_INDEX: i32 = 3;

    /// Minimum capacity for newly created hash tables.
    pub const MIN_CAPACITY: u32 = 4;

    #[inline]
    pub unsafe fn next_probe(last: InternalIndex, number: u32, size: u32) -> InternalIndex {
        InternalIndex::new((last.as_uint32().wrapping_add(number) & size.wrapping_sub(1)) as usize)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTable<Derived, ShapeT> {
    pub base: HashTableBase,
    pub _of: std::marker::PhantomData<(Derived, ShapeT)>,
}

impl<Derived: Copy, ShapeT: Copy> HashTable<Derived, ShapeT> {
    /// Returns probe entry.
    #[inline]
    pub unsafe fn first_probe<const N: bool, const M: u32>(hash: u32, size: u32) -> InternalIndex {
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
    pub unsafe fn entry_to_index<const N: i32, const M: i32>(entry: InternalIndex) -> i32 {
        entry.as_int().wrapping_mul(N).wrapping_add(M)
    }

    #[inline]
    pub unsafe fn entry_to_index_2<const N: i32, const M: i32>(entry: InternalIndex) -> i32 {
        (entry.as_int() * N).wrapping_add(M)
    }

    /// Returns the entry for an index (of the key)
    #[inline]
    pub unsafe fn index_to_entry<const N: i32, const M: i32>(index: i32) -> InternalIndex {
        InternalIndex::new((index.wrapping_sub(N) / M) as usize)
    }

    #[inline]
    pub unsafe fn index_to_entry_2<const N: i32>(index: i32) -> InternalIndex {
        InternalIndex::new(index.wrapping_sub(N) as usize)
    }

    /// Returns the index for a slot address in the object.
    #[inline]
    pub unsafe fn slot_to_index(object: usize, slot: usize) -> i32 {
        (slot.wrapping_sub(object).wrapping_sub(size_of::<HashTableBase>()) / TAGGED_SIZE as usize) as i32
    }

    #[inline]
    pub unsafe fn get_map(roots: *mut RootsTable) -> DirectHandle<Map> {
        DirectHandle::<Map>::from_handle_read_only(RootsTable::hash_table_map(roots))
    }

    #[inline]
    pub unsafe fn find_entry<T: Copy, const N: bool, U: Copy, V: Copy>(
        this: *mut Self,
        isolate: *mut Isolate,
        key: T,
    ) -> InternalIndex
    where
        Self: FirstProbe + EntryToIndex,
        U: IsMatch<T>,
        V: Hash<T>,
    {
        let roots = ReadOnlyRoots::from_isolate(isolate);
        Self::find_entry_read_only_roots::<T, N, U>(this, roots, key, <V as Hash<T>>::hash(roots, key) as i32)
    }

    #[inline]
    pub unsafe fn find_entry_local_isolate<T: Copy, const N: bool, U: Copy>(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        key: T,
    ) -> InternalIndex
    where
        Self: FirstProbe + EntryToIndex,
        U: IsMatch<T> + Hash<T>,
    {
        let roots = ReadOnlyRoots::from_local_isolate(isolate);
        Self::find_entry_read_only_roots::<T, N, U>(this, roots, key, <U as Hash<T>>::hash(roots, key) as i32)
    }

    /// Find entry for key otherwise return kNotFound.
    #[inline]
    pub unsafe fn find_entry_read_only_roots<T: Copy, const N: bool, U: Copy>(
        this: *mut Self,
        roots: ReadOnlyRoots,
        key: T,
        hash: i32,
    ) -> InternalIndex
    where
        Self: FirstProbe + EntryToIndex,
        U: IsMatch<T>,
    {
        let capacity = HashTableBase::capacity(this as *const HashTableBase);
        let mut count: u32 = 1;
        // ensure_capacity will guarantee the hash table is never full.
        let mut entry = <Self as FirstProbe>::first_probe(hash as u32, capacity);
        loop {
            'next: {
                let element = Self::key_at(this, entry);
                // Empty entry. Uses raw unchecked accessors because it is called by the
                // string table during bootstrapping.
                if is_undefined_object(element) {
                    return InternalIndex::not_found();
                }
                if N && is_the_hole_object(element) {
                    break 'next;
                }
                if <U as IsMatch<T>>::is_match(key, element) {
                    return entry;
                }
            }
            entry = HashTableBase::next_probe(entry, count, capacity);
            count = count.wrapping_add(1);
        }
    }

    pub unsafe fn find_insertion_entry(this: *mut Self, isolate: *mut Isolate, hash: u32) -> InternalIndex
    where
        Self: FirstProbe + EntryToIndex,
    {
        Self::find_insertion_entry_read_only_roots(this, ReadOnlyRoots::from_isolate(isolate), hash)
    }

    /// Returns whether k is a real key.  The hole and undefined are not allowed as
    /// keys and can be used to indicate missing or deleted elements.
    #[inline]
    pub unsafe fn is_key(roots: ReadOnlyRoots, k: TaggedObject) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !is_undefined_object(k) && !is_the_hole_object(k)
    }

    #[inline]
    pub unsafe fn is_key_early_read_only_roots(roots: EarlyReadOnlyRoots, k: TaggedObject) -> bool {
        // TODO(leszeks): Dictionaries that don't delete could skip the hole check.
        !is_undefined_object_with_roots(k, roots) && !is_the_hole_object_with_roots(k, roots)
    }

    #[inline]
    pub unsafe fn to_key_read_only_roots<T: Copy>(
        this: *mut Self,
        roots: ReadOnlyRoots,
        entry: InternalIndex,
        out_k: *mut TaggedObject,
    ) -> bool
    where
        Self: EntryToIndex,
        T: Unwrap,
    {
        let k = Self::key_at(this, entry);
        if !Self::is_key(roots, k) {
            return false;
        }
        *out_k = <T as Unwrap>::unwrap(k);
        true
    }

    #[inline]
    pub unsafe fn to_key<T: Copy>(this: *mut Self, entry: InternalIndex, out_k: *mut TaggedObject) -> bool
    where
        Self: EntryToIndex,
        T: Unwrap,
    {
        let k = Self::key_at(this, entry);
        if !Self::is_key(get_read_only_roots(), k) {
            return false;
        }
        *out_k = <T as Unwrap>::unwrap(k);
        true
    }

    /// Returns the key at entry.
    #[inline]
    pub unsafe fn key_at(this: *mut Self, entry: InternalIndex) -> TaggedObject
    where
        Self: EntryToIndex,
    {
        <TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base.base,
            (<Self as EntryToIndex>::entry_to_index(entry) + ENTRY_KEY_INDEX) as u32,
        )
    }

    #[inline]
    pub unsafe fn key_at_with_tag(this: *mut Self, entry: InternalIndex, tag: RelaxedLoadTag) -> TaggedObject
    where
        Self: EntryToIndex,
    {
        <TaggedArrayBase<FixedArray, Object>>::get_with_relaxed_load_tag(
            &raw const (*this).base.base.base,
            (<Self as EntryToIndex>::entry_to_index(entry) + ENTRY_KEY_INDEX) as u32,
            tag,
        )
    }

    #[inline]
    pub unsafe fn set_key_at(this: *mut Self, entry: InternalIndex, value: TaggedObject, mode: WriteBarrierMode)
    where
        Self: EntryToIndex,
    {
        Self::set_key_with_mode(this, <Self as EntryToIndex>::entry_to_index(entry), value, mode);
    }

    #[inline]
    pub unsafe fn set_key(this: *mut Self, index: i32, value: TaggedObject) {
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            &raw mut (*this).base.base as *mut TaggedArrayBase<FixedArray, Object>,
            index as u32,
            value,
            DEFAULT_MODE,
        );
    }

    #[inline]
    pub unsafe fn set_key_with_mode(this: *mut Self, index: i32, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            &raw mut (*this).base.base as *mut TaggedArrayBase<FixedArray, Object>,
            index as u32,
            value,
            mode,
        );
    }

    /// Sets the capacity of the hash table.
    #[inline]
    pub unsafe fn set_capacity(this: *mut Self, capacity: u32) {
        // To scale a computed hash code to fit within the hash table, we
        // use bit-wise AND with a mask, so the capacity must be positive
        // and non-zero.
        <TaggedArrayBase<FixedArray, Object>>::set(
            &raw mut (*this).base.base.base,
            HashTableBase::CAPACITY_INDEX as u32,
            Smi::from_int(capacity as i32),
        );
    }
}

impl HashTable<EphemeronHashTable, EphemeronHashTableShape> {
    #[inline]
    pub unsafe fn first_probe_ephemeron_hash_table(hash: u32, size: u32) -> InternalIndex {
        if !EphemeronHashTableShape::DO_HASH_SPREADING || size <= 1 << *HASH_BITS.p() {
            return InternalIndex::new((hash & size.wrapping_sub(1)) as usize);
        }
        // If the hash only has N bits and size is large, the hashes will all be
        // clustered at the beginning of the hash table. This distributes the
        // items more evenly and makes the lookup chains shorter.
        let coefficient = size >> *HASH_BITS.p();
        InternalIndex::new((hash.wrapping_mul(coefficient) & (size - 1)) as usize)
    }
}

impl HashTable<CompilationCacheTable, CompilationCacheShape> {
    pub const ELEMENTS_START_INDEX: i32 = HashTableBase::PREFIX_START_INDEX + CompilationCacheShape::PREFIX_SIZE;

    pub const ENTRY_SIZE: i32 = CompilationCacheShape::ENTRY_SIZE;
}

pub const ELEMENTS_START_INDEX: i32 = HashTableBase::PREFIX_START_INDEX + ObjectHashTableShapeBase::PREFIX_SIZE;

impl HashTable<GlobalDictionary, GlobalDictionaryShape> {
    pub const ELEMENTS_START_INDEX: i32 = HashTableBase::PREFIX_START_INDEX + GlobalDictionaryShape::PREFIX_SIZE;

    pub const ENTRY_SIZE: i32 = GlobalDictionaryShape::ENTRY_SIZE;

    pub const ELEMENTS_START_OFFSET: i32 = 28;
}

impl HashTable<NameDictionary, NameDictionaryShape> {
    pub const ELEMENTS_START_INDEX: i32 = HashTableBase::PREFIX_START_INDEX + NameDictionaryShape::PREFIX_SIZE;

    pub const ENTRY_SIZE: i32 = NameDictionaryShape::ENTRY_SIZE;

    pub const ELEMENTS_START_OFFSET: i32 = 32;

    pub const MAX_REGULAR_CAPACITY: i32 = MAX_REGULAR_HEAP_OBJECT_SIZE / 32;
}

impl HashTable<NameToIndexHashTable, NameToIndexShape> {
    pub const ELEMENTS_START_INDEX: i32 = HashTableBase::PREFIX_START_INDEX + NameToIndexShape::PREFIX_SIZE;

    pub const ENTRY_SIZE: i32 = NameToIndexShape::ENTRY_SIZE;

    pub unsafe fn find_insertion_entry_local_isolate(
        this: *mut Self,
        isolate: *mut LocalIsolate,
        hash: u32,
    ) -> InternalIndex {
        Self::find_insertion_entry_read_only_roots(this, ReadOnlyRoots::from_local_isolate(isolate), hash)
    }
}

impl HashTable<NumberDictionary, NumberDictionaryShape> {
    pub const ELEMENTS_START_INDEX: i32 = HashTableBase::PREFIX_START_INDEX + NumberDictionaryShape::PREFIX_SIZE;

    pub const ENTRY_SIZE: i32 = NumberDictionaryShape::ENTRY_SIZE;

    pub const ELEMENTS_START_OFFSET: i32 = 24;
}

impl HashTable<ObjectHashSet, ObjectHashSetShape> {
    pub const ELEMENTS_START_INDEX: i32 = HashTableBase::PREFIX_START_INDEX + ObjectHashSetShape::PREFIX_SIZE;

    pub const ENTRY_SIZE: i32 = ObjectHashSetShape::ENTRY_SIZE;
}

impl HashTable<RegisteredSymbolTable, RegisteredSymbolTableShape> {
    pub const ELEMENTS_START_INDEX: i32 = HashTableBase::PREFIX_START_INDEX + RegisteredSymbolTableShape::PREFIX_SIZE;

    pub const ENTRY_SIZE: i32 = RegisteredSymbolTableShape::ENTRY_SIZE;
}

impl HashTable<SimpleNameDictionary, SimpleNameDictionaryShape> {
    pub const ELEMENTS_START_INDEX: i32 = HashTableBase::PREFIX_START_INDEX + SimpleNameDictionaryShape::PREFIX_SIZE;

    pub const ENTRY_SIZE: i32 = SimpleNameDictionaryShape::ENTRY_SIZE;
}

impl HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape> {
    pub const ELEMENTS_START_INDEX: i32 = HashTableBase::PREFIX_START_INDEX + SimpleNumberDictionaryShape::PREFIX_SIZE;

    pub const ENTRY_SIZE: i32 = SimpleNumberDictionaryShape::ENTRY_SIZE;
}

impl HashTable<StringSet, StringSetShape> {
    pub const ELEMENTS_START_INDEX: i32 = HashTableBase::PREFIX_START_INDEX + StringSetShape::PREFIX_SIZE;

    pub const ENTRY_SIZE: i32 = StringSetShape::ENTRY_SIZE;
}

pub const ENTRY_SIZE: i32 = ObjectHashTableShapeBase::ENTRY_SIZE;

impl HashTable<ObjectTwoHashTable, ObjectMultiHashTableShape> {
    pub const ENTRY_SIZE: i32 = ObjectMultiHashTableShape::ENTRY_SIZE;
}

pub const ENTRY_KEY_INDEX: i32 = 0;

pub const ELEMENTS_START_OFFSET: i32 = 20;

pub static ELEMENTS_START_OFFSET_STATIC: rt::Const<i32> = rt::Const::new(ELEMENTS_START_OFFSET);

/// Maximal capacity of HashTable. Based on maximal length of underlying
/// FixedArray. Staying below kMaxCapacity also ensures that EntryToIndex
/// cannot overflow.
pub const MAX_CAPACITY: u32 = 33554432;

pub const MAX_CAPACITY_2: u32 = 67108864;

/// Don't shrink a HashTable below this capacity.
pub const MIN_SHRINK_CAPACITY: i32 = 16;

/// Keep already-old hashtables in old space when growing above this capacity.
pub const MIN_CAPACITY_FOR_OLD_GROWTH: i32 = 256;

pub trait FirstProbe: Sized {
    unsafe fn first_probe(hash: u32, size: u32) -> InternalIndex;
}

impl FirstProbe for HashTable<CompilationCacheTable, CompilationCacheShape> {
    #[inline(always)]
    unsafe fn first_probe(hash: u32, size: u32) -> InternalIndex {
        HashTable::<CompilationCacheTable, CompilationCacheShape>::first_probe::<
            { CompilationCacheShape::DO_HASH_SPREADING },
            { CompilationCacheShape::HASH_BITS },
        >(hash, size)
    }
}

impl FirstProbe for HashTable<GlobalDictionary, GlobalDictionaryShape> {
    #[inline(always)]
    unsafe fn first_probe(hash: u32, size: u32) -> InternalIndex {
        HashTable::<GlobalDictionary, GlobalDictionaryShape>::first_probe::<
            { DO_HASH_SPREADING },
            { dictionary::HASH_BITS },
        >(hash, size)
    }
}

impl FirstProbe for HashTable<NameDictionary, NameDictionaryShape> {
    #[inline(always)]
    unsafe fn first_probe(hash: u32, size: u32) -> InternalIndex {
        HashTable::<NameDictionary, NameDictionaryShape>::first_probe::<{ DO_HASH_SPREADING }, { dictionary::HASH_BITS }>(
            hash, size,
        )
    }
}

impl FirstProbe for HashTable<NameToIndexHashTable, NameToIndexShape> {
    #[inline(always)]
    unsafe fn first_probe(hash: u32, size: u32) -> InternalIndex {
        HashTable::<NameToIndexHashTable, NameToIndexShape>::first_probe::<
            { NameToIndexShape::DO_HASH_SPREADING },
            { NameToIndexShape::HASH_BITS },
        >(hash, size)
    }
}

impl FirstProbe for HashTable<NumberDictionary, NumberDictionaryShape> {
    #[inline(always)]
    unsafe fn first_probe(hash: u32, size: u32) -> InternalIndex {
        HashTable::<NumberDictionary, NumberDictionaryShape>::first_probe::<
            { DO_HASH_SPREADING },
            { dictionary::HASH_BITS },
        >(hash, size)
    }
}

impl FirstProbe for HashTable<ObjectHashSet, ObjectHashSetShape> {
    #[inline(always)]
    unsafe fn first_probe(hash: u32, size: u32) -> InternalIndex {
        HashTable::<ObjectHashSet, ObjectHashSetShape>::first_probe::<
            { ObjectHashTableShape::DO_HASH_SPREADING },
            { ObjectHashTableShape::HASH_BITS },
        >(hash, size)
    }
}

impl FirstProbe for HashTable<ObjectHashTable, ObjectHashTableShape> {
    #[inline(always)]
    unsafe fn first_probe(hash: u32, size: u32) -> InternalIndex {
        HashTable::<ObjectHashTable, ObjectHashTableShape>::first_probe::<
            { ObjectHashTableShape::DO_HASH_SPREADING },
            { ObjectHashTableShape::HASH_BITS },
        >(hash, size)
    }
}

impl FirstProbe for HashTable<ObjectTwoHashTable, ObjectMultiHashTableShape> {
    #[inline(always)]
    unsafe fn first_probe(hash: u32, size: u32) -> InternalIndex {
        HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::first_probe::<
            { ObjectHashTableShape::DO_HASH_SPREADING },
            { ObjectHashTableShape::HASH_BITS },
        >(hash, size)
    }
}

impl FirstProbe for HashTable<RegisteredSymbolTable, RegisteredSymbolTableShape> {
    #[inline(always)]
    unsafe fn first_probe(hash: u32, size: u32) -> InternalIndex {
        HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::first_probe::<
            { RegisteredSymbolTableShape::DO_HASH_SPREADING },
            { RegisteredSymbolTableShape::HASH_BITS },
        >(hash, size)
    }
}

impl FirstProbe for HashTable<SimpleNameDictionary, SimpleNameDictionaryShape> {
    #[inline(always)]
    unsafe fn first_probe(hash: u32, size: u32) -> InternalIndex {
        HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::first_probe::<
            { DO_HASH_SPREADING },
            { dictionary::HASH_BITS },
        >(hash, size)
    }
}

impl FirstProbe for HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape> {
    #[inline(always)]
    unsafe fn first_probe(hash: u32, size: u32) -> InternalIndex {
        HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::first_probe::<
            { DO_HASH_SPREADING },
            { dictionary::HASH_BITS },
        >(hash, size)
    }
}

impl FirstProbe for HashTable<StringSet, StringSetShape> {
    #[inline(always)]
    unsafe fn first_probe(hash: u32, size: u32) -> InternalIndex {
        HashTable::<StringSet, StringSetShape>::first_probe::<
            { StringSetShape::DO_HASH_SPREADING },
            { StringSetShape::HASH_BITS },
        >(hash, size)
    }
}

impl FirstProbe for HashTable<EphemeronHashTable, EphemeronHashTableShape> {
    #[inline(always)]
    unsafe fn first_probe(hash: u32, size: u32) -> InternalIndex {
        HashTable::<EphemeronHashTable, EphemeronHashTableShape>::first_probe_ephemeron_hash_table(hash, size)
    }
}

const _: () = assert!(HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::ENTRY_SIZE > 0);

const _: () = assert!(HashTable::<NameToIndexHashTable, NameToIndexShape>::ENTRY_SIZE > 0);

const _: () = assert!(HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::ENTRY_SIZE > 0);

pub trait EntryToIndex: Sized {
    unsafe fn entry_to_index(entry: InternalIndex) -> i32;
}

impl EntryToIndex for HashTable<CompilationCacheTable, CompilationCacheShape> {
    #[inline(always)]
    unsafe fn entry_to_index(entry: InternalIndex) -> i32 {
        HashTable::<CompilationCacheTable, CompilationCacheShape>::entry_to_index::<
            { HashTable::<CompilationCacheTable, CompilationCacheShape>::ENTRY_SIZE },
            { HashTable::<CompilationCacheTable, CompilationCacheShape>::ELEMENTS_START_INDEX },
        >(entry)
    }
}

impl EntryToIndex for HashTable<EphemeronHashTable, EphemeronHashTableShape> {
    #[inline(always)]
    unsafe fn entry_to_index(entry: InternalIndex) -> i32 {
        HashTable::<EphemeronHashTable, EphemeronHashTableShape>::entry_to_index::<
            { ENTRY_SIZE },
            { ELEMENTS_START_INDEX },
        >(entry)
    }
}

impl EntryToIndex for HashTable<NameDictionary, NameDictionaryShape> {
    #[inline(always)]
    unsafe fn entry_to_index(entry: InternalIndex) -> i32 {
        HashTable::<NameDictionary, NameDictionaryShape>::entry_to_index::<
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
        >(entry)
    }
}

impl EntryToIndex for HashTable<NameToIndexHashTable, NameToIndexShape> {
    #[inline(always)]
    unsafe fn entry_to_index(entry: InternalIndex) -> i32 {
        HashTable::<NameToIndexHashTable, NameToIndexShape>::entry_to_index::<
            { HashTable::<NameToIndexHashTable, NameToIndexShape>::ENTRY_SIZE },
            { HashTable::<NameToIndexHashTable, NameToIndexShape>::ELEMENTS_START_INDEX },
        >(entry)
    }
}

impl EntryToIndex for HashTable<NumberDictionary, NumberDictionaryShape> {
    #[inline(always)]
    unsafe fn entry_to_index(entry: InternalIndex) -> i32 {
        HashTable::<NumberDictionary, NumberDictionaryShape>::entry_to_index::<
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
        >(entry)
    }
}

impl EntryToIndex for HashTable<ObjectHashTable, ObjectHashTableShape> {
    #[inline(always)]
    unsafe fn entry_to_index(entry: InternalIndex) -> i32 {
        HashTable::<ObjectHashTable, ObjectHashTableShape>::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(
            entry,
        )
    }
}

impl EntryToIndex for HashTable<ObjectTwoHashTable, ObjectMultiHashTableShape> {
    #[inline(always)]
    unsafe fn entry_to_index(entry: InternalIndex) -> i32 {
        HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::entry_to_index::<
            { HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::ENTRY_SIZE },
            { ELEMENTS_START_INDEX },
        >(entry)
    }
}

impl EntryToIndex for HashTable<RegisteredSymbolTable, RegisteredSymbolTableShape> {
    #[inline(always)]
    unsafe fn entry_to_index(entry: InternalIndex) -> i32 {
        HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::entry_to_index::<
            { HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::ENTRY_SIZE },
            { HashTable::<RegisteredSymbolTable, RegisteredSymbolTableShape>::ELEMENTS_START_INDEX },
        >(entry)
    }
}

impl EntryToIndex for HashTable<SimpleNameDictionary, SimpleNameDictionaryShape> {
    #[inline(always)]
    unsafe fn entry_to_index(entry: InternalIndex) -> i32 {
        HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::entry_to_index::<
            { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ELEMENTS_START_INDEX },
        >(entry)
    }
}

impl EntryToIndex for HashTable<SimpleNumberDictionary, SimpleNumberDictionaryShape> {
    #[inline(always)]
    unsafe fn entry_to_index(entry: InternalIndex) -> i32 {
        HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::entry_to_index::<
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX },
        >(entry)
    }
}

impl EntryToIndex for HashTable<GlobalDictionary, GlobalDictionaryShape> {
    #[inline(always)]
    unsafe fn entry_to_index(entry: InternalIndex) -> i32 {
        HashTable::<GlobalDictionary, GlobalDictionaryShape>::entry_to_index_2::<
            { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE },
            { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
        >(entry)
    }
}

impl EntryToIndex for HashTable<ObjectHashSet, ObjectHashSetShape> {
    #[inline(always)]
    unsafe fn entry_to_index(entry: InternalIndex) -> i32 {
        HashTable::<ObjectHashSet, ObjectHashSetShape>::entry_to_index_2::<
            { HashTable::<ObjectHashSet, ObjectHashSetShape>::ENTRY_SIZE },
            { HashTable::<ObjectHashSet, ObjectHashSetShape>::ELEMENTS_START_INDEX },
        >(entry)
    }
}

impl EntryToIndex for HashTable<StringSet, StringSetShape> {
    #[inline(always)]
    unsafe fn entry_to_index(entry: InternalIndex) -> i32 {
        HashTable::<StringSet, StringSetShape>::entry_to_index_2::<
            { HashTable::<StringSet, StringSetShape>::ENTRY_SIZE },
            { HashTable::<StringSet, StringSetShape>::ELEMENTS_START_INDEX },
        >(entry)
    }
}

/// HashTableKey is an abstract superclass for virtual key behavior.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableKey {
    pub vptr: *const rt::Table,
    pub hash: u32,
}

impl HashTableKey {
    #[inline]
    pub unsafe fn new(hash: u32) -> Self {
        Self { vptr: &raw const HASH_TABLE_KEY_VTABLE.0.0.slots as *const rt::Table, hash }
    }

    /// Returns the hash value for this key.
    /// Required.
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn hash(this: *const Self) -> u32 { (*this).hash }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct HashTableKeyVtable {
    pub is_match: unsafe fn(*mut HashTableKey, usize) -> bool,
    pub destroy: unsafe fn(*mut HashTableKey),
    pub delete: unsafe fn(*mut HashTableKey),
}

pub static HASH_TABLE_KEY_VTABLE: rt::Const<(rt::VTable<HashTableKeyVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: std::ptr::null(),
    slots: HashTableKeyVtable {
        is_match: |p0, p1| rt::pure_virtual(),
        destroy: HashTableKey::destroy,
        delete: |p0| unsafe {
            HashTableKey::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
    },
},));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectHashTableShapeBase {
    pub _empty: u8,
}

impl ObjectHashTableShapeBase {
    pub const PREFIX_SIZE: i32 = 0;

    pub const ENTRY_VALUE_INDEX: i32 = 1;

    pub const ENTRY_SIZE: i32 = 2;

    pub const MATCH_NEEDS_HOLE_CHECK: bool = false;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectHashTableShape {
    pub _empty: u8,
}

impl ObjectHashTableShape {
    /// TODO(marja): Investigate whether adding hash spreading here would help
    /// other use cases.
    pub const DO_HASH_SPREADING: bool = false;

    pub const HASH_BITS: u32 = 0;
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
    pub const DO_HASH_SPREADING: bool = true;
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
    pub unsafe fn entry_to_value_index(entry: InternalIndex) -> i32 {
        HashTable::<Derived, Shape>::entry_to_index::<{ ENTRY_SIZE }, { ELEMENTS_START_INDEX }>(entry)
            .wrapping_add(ObjectHashTableShapeBase::ENTRY_VALUE_INDEX)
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
pub struct ObjectMultiHashTableShape {
    pub _empty: u8,
}

impl ObjectMultiHashTableShape {
    pub const ENTRY_SIZE: i32 = 1 + 2;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectMultiHashTableBase {
    pub base: HashTable<ObjectTwoHashTable, ObjectMultiHashTableShape>,
}

impl ObjectMultiHashTableBase {
    #[inline]
    pub unsafe fn entry_to_value_index_start(entry: InternalIndex) -> i32 {
        HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::entry_to_index::<
            { HashTable::<ObjectTwoHashTable, ObjectMultiHashTableShape>::ENTRY_SIZE },
            { ELEMENTS_START_INDEX },
        >(entry)
        .wrapping_add(ObjectHashTableShapeBase::ENTRY_VALUE_INDEX)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectTwoHashTable {
    pub base: ObjectMultiHashTableBase,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectHashSetShape {
    pub _empty: u8,
}

impl ObjectHashSetShape {
    pub const PREFIX_SIZE: i32 = 0;

    pub const ENTRY_SIZE: i32 = 1;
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
    pub const PREFIX_SIZE: i32 = 0;

    pub const ENTRY_VALUE_INDEX: i32 = 1;

    pub const ENTRY_SIZE: i32 = 2;

    pub const MATCH_NEEDS_HOLE_CHECK: bool = false;

    pub const DO_HASH_SPREADING: bool = false;

    pub const HASH_BITS: u32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameToIndexHashTable {
    pub base: HashTable<NameToIndexHashTable, NameToIndexShape>,
}

impl NameToIndexHashTable {
    pub const ENTRY_VALUE_INDEX: i32 = NameToIndexShape::ENTRY_VALUE_INDEX;

    #[inline]
    pub unsafe fn entry_to_value_index(entry: InternalIndex) -> i32 {
        HashTable::<Self, NameToIndexShape>::entry_to_index::<
            { HashTable::<Self, NameToIndexShape>::ENTRY_SIZE },
            { HashTable::<Self, NameToIndexShape>::ELEMENTS_START_INDEX },
        >(entry)
        .wrapping_add(NameToIndexShape::ENTRY_VALUE_INDEX)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisteredSymbolTableShape {
    pub _empty: u8,
}

impl RegisteredSymbolTableShape {
    pub const PREFIX_SIZE: i32 = 0;

    pub const ENTRY_VALUE_INDEX: i32 = 1;

    pub const ENTRY_SIZE: i32 = 2;

    pub const MATCH_NEEDS_HOLE_CHECK: bool = false;

    pub const DO_HASH_SPREADING: bool = false;

    pub const HASH_BITS: u32 = 0;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegisteredSymbolTable {
    pub base: HashTable<RegisteredSymbolTable, RegisteredSymbolTableShape>,
}

impl RegisteredSymbolTable {
    #[inline]
    pub unsafe fn entry_to_value_index(entry: InternalIndex) -> i32 {
        HashTable::<Self, RegisteredSymbolTableShape>::entry_to_index::<
            { HashTable::<Self, RegisteredSymbolTableShape>::ENTRY_SIZE },
            { HashTable::<Self, RegisteredSymbolTableShape>::ELEMENTS_START_INDEX },
        >(entry)
        .wrapping_add(RegisteredSymbolTableShape::ENTRY_VALUE_INDEX)
    }
}

impl EphemeronHashTable {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn set_key(this: *mut Self, index: i32, value: TaggedObject) {
        <TaggedMember<Object>>::relaxed_store_no_write_barrier_object(
            (FixedArray::objects(&raw mut (*this).base.base.base.base) as *mut TaggedMember<Object>)
                .offset(index as isize),
            value,
        );
        WriteBarrier::for_ephemeron_hash_table(
            <Tagged<Self>>::from_ptr(this),
            CompressedObjectSlot::from_tagged_impl(
                (FixedArray::objects(&raw mut (*this).base.base.base.base) as *mut TaggedMember<Object>)
                    .offset(index as isize)
                    as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
            value,
            WriteBarrierMode::UPDATE_WRITE_BARRIER,
        );
    }

    #[inline]
    pub unsafe fn set_key_with_mode(this: *mut Self, index: i32, value: TaggedObject, mode: WriteBarrierMode) {
        <TaggedMember<Object>>::relaxed_store_no_write_barrier_object(
            (FixedArray::objects(&raw mut (*this).base.base.base.base) as *mut TaggedMember<Object>)
                .offset(index as isize),
            value,
        );
        WriteBarrier::for_ephemeron_hash_table(
            <Tagged<Self>>::from_ptr(this),
            CompressedObjectSlot::from_tagged_impl(
                (FixedArray::objects(&raw mut (*this).base.base.base.base) as *mut TaggedMember<Object>)
                    .offset(index as isize)
                    as *const TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, u32>,
            ),
            value,
            mode,
        );
    }
}

impl HashTableBase {
    /// Returns the number of elements in the hash table.
    #[inline]
    pub unsafe fn number_of_elements(this: *const Self) -> u32 {
        cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::NUMBER_OF_ELEMENTS_INDEX as u32,
        ))
        .value() as u32
    }

    /// Returns the number of deleted elements in the hash table.
    #[inline]
    pub unsafe fn number_of_deleted_elements(this: *const Self) -> u32 {
        cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::NUMBER_OF_DELETED_ELEMENTS_INDEX as u32,
        ))
        .value() as u32
    }

    /// Returns the capacity of the hash table.
    #[inline]
    pub unsafe fn capacity(this: *const Self) -> u32 {
        cast::<TaggedObject, TaggedSmi, Smi, Object>(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base,
            Self::CAPACITY_INDEX as u32,
        ))
        .value() as u32
    }

    #[inline]
    pub unsafe fn iterate_entries(this: *const Self) -> InternalIndexRange {
        InternalIndexRange::new(Self::capacity(this) as usize)
    }

    /// element_added should be called whenever an element is added to a
    /// hash table.
    #[inline]
    pub unsafe fn element_added(this: *mut Self) {
        Self::set_number_of_elements(this, Self::number_of_elements(this).wrapping_add(1) as i32);
    }

    /// element_removed should be called whenever an element is removed from
    /// a hash table.
    #[inline]
    pub unsafe fn element_removed(this: *mut Self) {
        Self::set_number_of_elements(this, Self::number_of_elements(this).wrapping_sub(1) as i32);
        Self::set_number_of_deleted_elements(this, Self::number_of_deleted_elements(this).wrapping_add(1) as i32);
    }

    #[inline]
    pub unsafe fn elements_removed(this: *mut Self, n: i32) {
        Self::set_number_of_elements(this, (Self::number_of_elements(this) as i32).wrapping_sub(n));
        Self::set_number_of_deleted_elements(this, (Self::number_of_deleted_elements(this) as i32).wrapping_add(n));
    }

    /// Computes the required capacity for a table holding the given
    /// number of elements. May be more than HashTable::MAX_CAPACITY_2.
    #[inline]
    pub unsafe fn compute_capacity(at_least_space_for: u32) -> u32 {
        // Add 50% slack to make slot collisions sufficiently unlikely.
        // See matching computation in HashTable::has_sufficient_capacity_to_add().
        // Must be kept in sync with CodeStubAssembler::hash_table_compute_capacity().
        let raw_cap = at_least_space_for.wrapping_add(at_least_space_for >> 1);
        let capacity = bit_ceil::<u32>(raw_cap);
        capacity.max(Self::MIN_CAPACITY)
    }

    /// Set the number of elements in the hash table after a bulk of elements was
    /// added.
    #[inline]
    pub unsafe fn set_initial_number_of_elements(this: *mut Self, nof: i32) {
        <TaggedArrayBase<FixedArray, Object>>::set(
            &raw mut (*this).base.base,
            Self::NUMBER_OF_ELEMENTS_INDEX as u32,
            Smi::from_int(nof),
        );
    }

    /// Update the number of elements in the hash table.
    #[inline]
    pub unsafe fn set_number_of_elements(this: *mut Self, nof: i32) {
        <TaggedArrayBase<FixedArray, Object>>::set(
            &raw mut (*this).base.base,
            Self::NUMBER_OF_ELEMENTS_INDEX as u32,
            Smi::from_int(nof),
        );
    }

    /// Update the number of deleted elements in the hash table.
    #[inline]
    pub unsafe fn set_number_of_deleted_elements(this: *mut Self, nod: i32) {
        <TaggedArrayBase<FixedArray, Object>>::set(
            &raw mut (*this).base.base,
            Self::NUMBER_OF_DELETED_ELEMENTS_INDEX as u32,
            Smi::from_int(nod),
        );
    }
}

impl<Derived: Copy, ShapeT: Copy> GetMap for HashTable<Derived, ShapeT> {
    #[inline(always)]
    unsafe fn get_map(roots: *mut RootsTable) -> DirectHandle<Map> { HashTable::<Derived, ShapeT>::get_map(roots) }
}

impl NameToIndexHashTable {
    #[inline]
    pub unsafe fn get_map(roots: *mut RootsTable) -> DirectHandle<Map> {
        DirectHandle::<Map>::from_handle_read_only(RootsTable::name_to_index_hash_table_map(roots))
    }
}

impl GetMap for NameToIndexHashTable {
    #[inline(always)]
    unsafe fn get_map(roots: *mut RootsTable) -> DirectHandle<Map> { NameToIndexHashTable::get_map(roots) }
}

impl RegisteredSymbolTable {
    #[inline]
    pub unsafe fn get_map(roots: *mut RootsTable) -> DirectHandle<Map> {
        DirectHandle::<Map>::from_handle_read_only(RootsTable::registered_symbol_table_map(roots))
    }
}

impl GetMap for RegisteredSymbolTable {
    #[inline(always)]
    unsafe fn get_map(roots: *mut RootsTable) -> DirectHandle<Map> { RegisteredSymbolTable::get_map(roots) }
}

impl EphemeronHashTable {
    #[inline]
    pub unsafe fn get_map(roots: *mut RootsTable) -> Handle<Map> {
        Handle::<Map>::from_handle::<ReadOnly<Map>>(RootsTable::ephemeron_hash_table_map(roots))
    }
}

pub trait FindEntry<IsolateT, T, const N: bool, U, V>: Sized {
    unsafe fn find_entry(this: *mut Self, isolate: *mut IsolateT, key: T) -> InternalIndex;
}

impl<T: Copy, Derived: Copy, ShapeT: Copy, const N: bool, U: Copy, V: Copy> FindEntry<Isolate, T, N, U, V>
    for HashTable<Derived, ShapeT>
where
    Self: FirstProbe + EntryToIndex,
    U: IsMatch<T>,
    V: Hash<T>,
{
    #[inline(always)]
    unsafe fn find_entry(this: *mut Self, isolate: *mut Isolate, key: T) -> InternalIndex {
        HashTable::<Derived, ShapeT>::find_entry::<T, N, U, V>(this, isolate, key)
    }
}

impl<T: Copy, Derived: Copy, ShapeT: Copy, const N: bool, U: Copy> FindEntry<LocalIsolate, T, N, U, ()>
    for HashTable<Derived, ShapeT>
where
    Self: FirstProbe + EntryToIndex,
    U: IsMatch<T> + Hash<T>,
{
    #[inline(always)]
    unsafe fn find_entry(this: *mut Self, isolate: *mut LocalIsolate, key: T) -> InternalIndex {
        HashTable::<Derived, ShapeT>::find_entry_local_isolate::<T, N, U>(this, isolate, key)
    }
}

pub trait FindInsertionEntry<IsolateT>: Sized {
    unsafe fn find_insertion_entry(this: *mut Self, isolate: *mut IsolateT, hash: u32) -> InternalIndex;
}

impl<Derived: Copy, ShapeT: Copy> FindInsertionEntry<Isolate> for HashTable<Derived, ShapeT>
where
    Self: FirstProbe + EntryToIndex,
{
    #[inline(always)]
    unsafe fn find_insertion_entry(this: *mut Self, isolate: *mut Isolate, hash: u32) -> InternalIndex {
        HashTable::<Derived, ShapeT>::find_insertion_entry(this, isolate, hash)
    }
}

impl FindInsertionEntry<LocalIsolate> for HashTable<NameToIndexHashTable, NameToIndexShape> {
    #[inline(always)]
    unsafe fn find_insertion_entry(this: *mut Self, isolate: *mut LocalIsolate, hash: u32) -> InternalIndex {
        HashTable::<NameToIndexHashTable, NameToIndexShape>::find_insertion_entry_local_isolate(this, isolate, hash)
    }
}

impl ObjectHashSet {
    #[inline]
    pub unsafe fn has_with_hash(this: *mut Self, isolate: *mut Isolate, key: DirectHandle<Object>, hash: i32) -> bool {
        HashTable::<Self, ObjectHashSetShape>::find_entry_read_only_roots::<
            DirectHandle<Object>,
            { ObjectHashTableShapeBase::MATCH_NEEDS_HOLE_CHECK },
            ObjectHashTableShapeBase,
        >(this as *mut HashTable<Self, ObjectHashSetShape>, ReadOnlyRoots::from_isolate(isolate), key, hash)
        .is_found()
    }

    #[inline]
    pub unsafe fn has(this: *mut Self, isolate: *mut Isolate, key: DirectHandle<Object>) -> bool {
        let hash = Object::get_hash(key.deref_object());
        if !HeapObject::is_smi_object(hash) {
            return false;
        }
        HashTable::<Self, ObjectHashSetShape>::find_entry_read_only_roots::<
            DirectHandle<Object>,
            { ObjectHashTableShapeBase::MATCH_NEEDS_HOLE_CHECK },
            ObjectHashTableShapeBase,
        >(
            this as *mut HashTable<Self, ObjectHashSetShape>,
            ReadOnlyRoots::from_isolate(isolate),
            key,
            Smi::to_int(hash),
        )
        .is_found()
    }
}

impl ObjectHashTableShapeBase {
    #[inline]
    pub unsafe fn is_match(key: DirectHandle<Object>, other: TaggedObject) -> bool {
        Object::same_value(key.deref_object(), other)
    }
}

impl IsMatch<DirectHandle<Object>> for ObjectHashTableShapeBase {
    #[inline(always)]
    unsafe fn is_match(key: DirectHandle<Object>, other: TaggedObject) -> bool {
        ObjectHashTableShapeBase::is_match(key, other)
    }
}

impl RegisteredSymbolTableShape {
    #[inline]
    pub unsafe fn is_match(key: DirectHandle<String>, value: TaggedObject) -> bool {
        String::equals(key.arrow().arrow().arrow(), cast::<TaggedObject, Tagged<String>, String, Object>(value))
    }
}

impl IsMatch<DirectHandle<String>> for RegisteredSymbolTableShape {
    #[inline(always)]
    unsafe fn is_match(key: DirectHandle<String>, value: TaggedObject) -> bool {
        RegisteredSymbolTableShape::is_match(key, value)
    }
}

impl RegisteredSymbolTableShape {
    #[inline]
    pub unsafe fn hash(roots: ReadOnlyRoots, key: DirectHandle<String>) -> u32 {
        Name::ensure_hash(key.arrow().arrow().arrow() as *mut Name)
    }
}

impl Hash<DirectHandle<String>> for RegisteredSymbolTableShape {
    #[inline(always)]
    unsafe fn hash(roots: ReadOnlyRoots, key: DirectHandle<String>) -> u32 {
        RegisteredSymbolTableShape::hash(roots, key)
    }
}

impl RegisteredSymbolTableShape {
    #[inline]
    pub unsafe fn hash_for_object(roots: ReadOnlyRoots, object: TaggedObject) -> u32 {
        Name::ensure_hash(cast::<TaggedObject, Tagged<String>, String, Object>(object).arrow() as *mut Name)
    }
}

impl HashForObject for RegisteredSymbolTableShape {
    #[inline(always)]
    unsafe fn hash_for_object(roots: ReadOnlyRoots, object: TaggedObject) -> u32 {
        RegisteredSymbolTableShape::hash_for_object(roots, object)
    }
}

impl NameToIndexShape {
    #[inline]
    pub unsafe fn is_match(key: Tagged<Name>, other: TaggedObject) -> bool { key.base.base.eq(other.base) }
}

impl IsMatch<Tagged<Name>> for NameToIndexShape {
    #[inline(always)]
    unsafe fn is_match(key: Tagged<Name>, other: TaggedObject) -> bool { NameToIndexShape::is_match(key, other) }
}

impl NameToIndexShape {
    #[inline]
    pub unsafe fn hash_for_object(roots: ReadOnlyRoots, other: TaggedObject) -> u32 {
        Name::hash(cast::<TaggedObject, Tagged<Name>, Name, Object>(other).arrow())
    }
}

impl HashForObject for NameToIndexShape {
    #[inline(always)]
    unsafe fn hash_for_object(roots: ReadOnlyRoots, other: TaggedObject) -> u32 {
        NameToIndexShape::hash_for_object(roots, other)
    }
}

impl NameToIndexShape {
    #[inline]
    pub unsafe fn hash(roots: ReadOnlyRoots, key: Tagged<Name>) -> u32 { Name::hash(key.arrow()) }
}

impl ObjectHashTableShapeBase {
    #[inline]
    pub unsafe fn hash(roots: ReadOnlyRoots, key: DirectHandle<Object>) -> u32 {
        Smi::to_int(Object::get_hash(key.deref_object())) as u32
    }
}

impl Hash<DirectHandle<Object>> for ObjectHashTableShapeBase {
    #[inline(always)]
    unsafe fn hash(roots: ReadOnlyRoots, key: DirectHandle<Object>) -> u32 {
        ObjectHashTableShapeBase::hash(roots, key)
    }
}

impl ObjectHashTableShapeBase {
    #[inline]
    pub unsafe fn hash_for_object(roots: ReadOnlyRoots, other: TaggedObject) -> u32 {
        Smi::to_int(Object::get_hash(other)) as u32
    }
}

impl HashForObject for ObjectHashTableShapeBase {
    #[inline(always)]
    unsafe fn hash_for_object(roots: ReadOnlyRoots, other: TaggedObject) -> u32 {
        ObjectHashTableShapeBase::hash_for_object(roots, other)
    }
}

impl NameToIndexHashTable {
    pub unsafe fn add<IsolateT: Copy>(
        isolate: *mut IsolateT,
        mut table: Handle<Self>,
        key: DirectHandle<Name>,
        index: i32,
    ) -> Handle<Self>
    where
        HashTable<Self, NameToIndexShape>: Make<IsolateT, Self> + FindInsertionEntry<IsolateT>,
    {
        // Validate that the key is absent.
        // Check whether the dictionary should be extended.
        table =
            HashTable::<Self, NameToIndexShape>::ensure_capacity::<IsolateT>(isolate, table, 1, AllocationType::Young);
        let raw_table = table.deref();
        // Compute the key object.
        let entry = <HashTable<Self, NameToIndexShape> as FindInsertionEntry<IsolateT>>::find_insertion_entry(
            raw_table.arrow() as *mut HashTable<Self, NameToIndexShape>,
            isolate,
            Name::hash(key.arrow().arrow().arrow()),
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            raw_table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            HashTable::<Self, NameToIndexShape>::entry_to_index::<
                { HashTable::<Self, NameToIndexShape>::ENTRY_SIZE },
                { HashTable::<Self, NameToIndexShape>::ELEMENTS_START_INDEX },
            >(entry) as u32,
            TaggedObject::from_tagged_impl(key.deref().base.base),
            DEFAULT_MODE,
        );
        <TaggedArrayBase<FixedArray, Object>>::set(
            raw_table.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            Self::entry_to_value_index(entry) as u32,
            Smi::from_int(index),
        );
        HashTableBase::element_added(raw_table.arrow() as *mut HashTableBase);
        table
    }
}

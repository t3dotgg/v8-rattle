// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-table-inl.h, src/objects/string-table.cc, src/objects/string-table.h

use std::ptr;
use crate::imports::stdout;
use crate::lib::atomic::{AtomicPtr, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE};
use crate::lib::fwd::DYNAMIC_EXTENT;
use crate::lib::memory::{CallI8, DefaultDeleteArray, UniquePtrArray, default_delete, make_unique_with_n, unique_ptr};
use crate::lib::optional::{NULLOPT, optional_2, optional_3};
use crate::lib::ostream::print_str;
use crate::lib::span::span;
use crate::src::base::bit_field::{BIT_FIELD_MASK_2, BIT_FIELD_MASK_4, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_4, BitField};
use crate::src::base::logging::unreachable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::vector::Vector;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationType, NOT_FOUND, PtrComprCageBase, RELEASE_STORE, SYSTEM_POINTER_SIZE,
    StringTransitionStrategy, UINT32_SIZE, UINT64_SIZE, UNSUPPORTED,
};
use crate::src::copies::lib::ostream::endl_plain;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{DirectHandle, Handle_2, direct_handle_tagged, indirect_handle_with_isolate};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::CopyChars;
use crate::src::heap::factory_base::{DirectHandleAbstractCode, LookupKey};
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::off_heap_hash_table;
use crate::src::objects::casting::{cast, is_2, try_cast_direct_handle_2};
use crate::src::objects::fixed_array::DEFAULT_MODE;
use crate::src::objects::heap_object::{
    CastTraitsInternalizedString, CastTraitsThinString, is_cons_string, is_internalized_string_heap_object,
    is_sliced_string_heap_object, is_thin_string_heap_object,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Brief, Object, print_brief};
use crate::src::objects::off_heap_hash_table::{KeyIsMatch, OffHeapHashTableBase};
use crate::src::objects::slots::relaxed_memset_tagged_compressed_object_slot;
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    Call, CompareCharsEqual, ConsString, EqualityType, ExternalOneByteString, ExternalTwoByteString, FlatContent,
    GetDirectStringChars, InternalizedString, IsEqualTo, SeqOneByteString, SeqSubStringKey, SequentialStringKey,
    SharedStringAccessGuardIfNeeded, SlicedString, String, StringShape, StringWriteToFlatClosure, ThinString,
};
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi, TaggedUnion};
use crate::src::objects::visitors::{Root, RootVisitor};
use crate::src::roots::roots::ReadOnlyRoots;
use crate::src::snapshot::deserializer::StringTableInsertionKey;
use crate::src::strings::string_hasher::{
    GetRapidHash, StringHasher, TryParseArrayIndex, TryParseIntegerIndex, is_only8_bit,
};
use crate::src::utils::memcopy::mem_copy;
use crate::src::utils::ostreams::OFStream;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::heap::heap::HeapState, src::objects::heap_object::is_string};

// Has to be the last include (doesn't have include guards):

/// A generic key for lookups into the string table, which allows heteromorphic
/// lookup and on-demand creation of new strings.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableKey {
    pub vptr: Ptr<rt::Table>,
    pub raw_hash_field: u32,
    pub length: u32,
}

impl StringTableKey {
    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    // DCHECK_NE(0, raw_hash_field);
    pub unsafe fn raw_hash_field(&self) -> u32 { self.raw_hash_field }

    #[inline]
    pub unsafe fn length(&self) -> u32 { self.length }

    #[inline]
    pub unsafe fn is_thin_string(&self) -> bool { false }

    #[inline]
    pub unsafe fn unwrap_thin_string(&self) -> Tagged<InternalizedString> { unreachable!() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableKeyVtable {
    pub destroy: unsafe fn(*mut StringTableKey),
    pub delete: unsafe fn(*mut StringTableKey),
    pub is_thin_string: unsafe fn(*mut StringTableKey) -> bool,
    pub unwrap_thin_string: unsafe fn(*mut StringTableKey) -> Tagged<InternalizedString>,
}

pub static STRING_TABLE_KEY_VTABLE: rt::Const<(rt::VTable<StringTableKeyVtable>,)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: ptr::null(),
    slots: StringTableKeyVtable {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        is_thin_string: |p0| unsafe { (*p0).is_thin_string() },
        unwrap_thin_string: |p0| unsafe { (*p0).unwrap_thin_string() },
    },
},));

#[cfg(not(feature = "libv8.so"))]
/// StringTable, for internalizing strings. The Lookup methods are designed to be
/// thread-safe, in combination with GC safepoints.
///
/// The string table layout is defined by its Data implementation class, see
/// StringTable::Data for details.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTable {
    pub data: AtomicPtr<Ptr<StringTableData>>,
    /// Write mutex is mutable so that readers of concurrently mutated values (e.g.
    /// NumberOfElements) are allowed to lock it while staying const.
    pub write_mutex: Mutex,
    pub isolate: Ptr<Isolate>,
}

impl StringTable {
    #[inline]
    pub unsafe fn deleted_element() -> TaggedSmi { Smi::from_int(1) }

    pub unsafe fn lookup_string_raw(
        p0: *mut Self,
        p1: *mut Isolate,
        p2: DirectHandle<String>,
    ) -> DirectHandle<InternalizedString> {
        (*p0).lookup_string(Ptr::new(p1), p2)
    }

    pub unsafe fn try_string_to_index_or_lookup_existing_plain(p0: *mut Isolate, p1: usize) -> usize {
        Self::try_string_to_index_or_lookup_existing(Ptr::new(p0), p1)
    }

    pub unsafe fn lookup_existing_plain(p0: *mut Isolate, p1: usize) -> usize {
        Self::lookup_existing(Ptr::new(p0), p1)
    }
}

/// A direct-mapped cache of short internalized one-byte strings, by content.
/// Whoever needs the internalized version of a string can look here before the
/// StringTable: programs cut the same few property names and Map keys out of
/// longer strings again and again. An entry is a part of the hash, as a Smi, and
/// the string; both are undefined if it is empty.
/// CodeStubAssembler::try_lookup_short_string_cache reads it, too.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShortStringCache {
    pub _empty: u8,
}

impl ShortStringCache {
    /// Builtins compare eight characters at once.
    pub const ENABLED: bool = SYSTEM_POINTER_SIZE == UINT64_SIZE;

    pub const SIZE_LOG2: i32 = 11;

    pub const ENTRY_SIZE: i32 = 2;

    pub const HASH_INDEX: i32 = 0;

    pub const STRING_INDEX: i32 = 1;

    pub const LENGTH: i32 = if Self::ENABLED { (1 << Self::SIZE_LOG2) * Self::ENTRY_SIZE } else { 0 };

    pub const MAX_STRING_LENGTH: u32 = (2 * UINT64_SIZE) as u32;

    pub const HASH_MULTIPLIER: usize = 0x9E3779B97F4A7C15;

    /// The upper bits of the hash, which also have the index of the entry.
    pub const HASH_BITS: i32 = 30;
}

impl StringTableKey {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn new(raw_hash_field: u32, length: u32) -> Self {
        Self { vptr: Ptr::new(rt::table!(STRING_TABLE_KEY_VTABLE)), raw_hash_field, length }
    }

    #[inline]
    pub unsafe fn set_raw_hash_field(&self, raw_hash_field: u32) { self.m().raw_hash_field = raw_hash_field; }

    #[inline]
    pub unsafe fn hash(&self) -> u32 {
        BitField::<u32, 2, 30, u32>::decode::<{ BIT_FIELD_MASK_2 }, { BIT_FIELD_SHIFT_2 }>(self.raw_hash_field)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffHeapStringHashSet {
    pub base: OffHeapHashTableBase,
}

rt::derives!(OffHeapStringHashSet, base: OffHeapHashTableBase);

impl OffHeapStringHashSet {
    pub const ENTRY_SIZE: i32 = 1;

    pub const MAX_EMPTY_FACTOR: i32 = 4;

    pub const MIN_CAPACITY: i32 = 2048;

    #[inline]
    pub unsafe fn construct(&self, capacity: i32) { OffHeapHashTableBase::construct(self, capacity); }

    #[inline]
    pub unsafe fn hash(p1: PtrComprCageBase, key: TaggedObject) -> u32 {
        cast::<String, Object, _, Tagged<String>>(key).hash()
    }

    #[inline]
    pub unsafe fn key_is_match_internalized_string_key(
        isolate: Ptr<Isolate>,
        key: Ptr<InternalizedStringKey>,
        obj: TaggedObject,
    ) -> bool {
        let string = cast::<String, Object, _, Tagged<String>>(obj);
        if string.hash() != key.hash() {
            return false;
        }
        if string.length() != key.length() {
            return false;
        }
        key.is_match(isolate, string)
    }

    #[inline]
    pub unsafe fn key_is_match_seq_sub_string_key<T: Copy>(
        isolate: Ptr<Isolate>,
        key: Ptr<SeqSubStringKey<T>>,
        obj: TaggedObject,
    ) -> bool
    where
        SeqSubStringKey<T>: IsMatch,
    {
        let string = cast::<String, Object, _, Tagged<String>>(obj);
        if string.hash() != key.hash() {
            return false;
        }
        if string.length() != key.length() {
            return false;
        }
        <SeqSubStringKey<T> as IsMatch>::is_match(&key, isolate, string)
    }

    #[inline]
    pub unsafe fn key_is_match<IsolateT: Copy, T: Copy>(
        isolate: Ptr<IsolateT>,
        key: Ptr<SequentialStringKey<T>>,
        obj: TaggedObject,
    ) -> bool
    where
        String: IsEqualTo<T, IsolateT, { EqualityType::NoLengthCheck as i32 }>,
    {
        let string = cast::<String, Object, _, Tagged<String>>(obj);
        if string.hash() != key.hash() {
            return false;
        }
        if string.length() != key.length() {
            return false;
        }
        key.is_match::<IsolateT>(isolate, string)
    }

    #[inline]
    pub unsafe fn key_is_match_string_table_insertion_key<IsolateT: Copy>(
        isolate: Ptr<IsolateT>,
        key: Ptr<StringTableInsertionKey>,
        obj: TaggedObject,
    ) -> bool
    where
        StringTableInsertionKey: IsMatch_2<IsolateT>,
    {
        let string = cast::<String, Object, _, Tagged<String>>(obj);
        if string.hash() != key.hash() {
            return false;
        }
        if string.length() != key.length() {
            return false;
        }
        <StringTableInsertionKey as IsMatch_2<IsolateT>>::is_match(&key, isolate, string)
    }

    #[inline]
    pub unsafe fn get_key(&self, cage_base: PtrComprCageBase, index: InternalIndex) -> TaggedObject {
        self.slot(index, 0).base.acquire_load_with_cage_base(cage_base)
    }

    #[inline]
    pub unsafe fn set_key(&self, index: InternalIndex, key: TaggedObject) {
        rt::dcheck!(is_string(key));
        self.slot(index, 0).base.release_store(key);
    }

    #[inline]
    pub unsafe fn set(&self, index: InternalIndex, key: Tagged<String>) {
        self.set_key(index, TaggedObject::from_tagged_impl(key.base.base));
    }
}

pub trait IsMatch: Sized {
    unsafe fn is_match(&self, isolate: Ptr<Isolate>, string: Tagged<String>) -> bool;
}

pub trait IsMatch_2<IsolateT>: Sized {
    unsafe fn is_match(&self, isolate: Ptr<IsolateT>, string: Tagged<String>) -> bool;
}

rt::forward!(OffHeapStringHashSet as KeyIsMatch<Isolate, InternalizedStringKey>: key_is_match(isolate: Ptr<Isolate>, key: Ptr<InternalizedStringKey>, obj: TaggedObject) -> bool = Self::key_is_match_internalized_string_key);

impl<T: Copy> KeyIsMatch<Isolate, SeqSubStringKey<T>> for OffHeapStringHashSet
where
    SeqSubStringKey<T>: IsMatch,
{
    #[inline(always)]
    unsafe fn key_is_match(isolate: Ptr<Isolate>, key: Ptr<SeqSubStringKey<T>>, obj: TaggedObject) -> bool {
        OffHeapStringHashSet::key_is_match_seq_sub_string_key::<T>(isolate, key, obj)
    }
}

impl<IsolateT: Copy, T: Copy> KeyIsMatch<IsolateT, SequentialStringKey<T>> for OffHeapStringHashSet
where
    String: IsEqualTo<T, IsolateT, { EqualityType::NoLengthCheck as i32 }>,
{
    #[inline(always)]
    unsafe fn key_is_match(isolate: Ptr<IsolateT>, key: Ptr<SequentialStringKey<T>>, obj: TaggedObject) -> bool {
        OffHeapStringHashSet::key_is_match::<IsolateT, T>(isolate, key, obj)
    }
}

impl<IsolateT: Copy> KeyIsMatch<IsolateT, StringTableInsertionKey> for OffHeapStringHashSet
where
    StringTableInsertionKey: IsMatch_2<IsolateT>,
{
    #[inline(always)]
    unsafe fn key_is_match(isolate: Ptr<IsolateT>, key: Ptr<StringTableInsertionKey>, obj: TaggedObject) -> bool {
        OffHeapStringHashSet::key_is_match_string_table_insertion_key::<IsolateT>(isolate, key, obj)
    }
}

/// Data holds the actual data of the string table, including capacity and number
/// of elements.
///
/// It is a variable sized structure, with a "header" followed directly in memory
/// by the elements themselves. These are accessed as offsets from the elements
/// field, which itself provides storage for the first element.
///
/// The elements themselves are stored as an open-addressed hash table, with
/// quadratic probing and Smi 0 and Smi 1 as the empty and deleted sentinels,
/// respectively.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableData {
    pub previous_data: unique_ptr<StringTableData, default_delete<StringTableData>>,
    pub table: OffHeapStringHashSet,
}

impl StringTableData {
    #[inline]
    pub unsafe fn destroy(&self) { self.previous_data.destroy::<(), (), (), ()>(); }

    #[inline]
    pub unsafe fn table(&self) -> Ptr<OffHeapStringHashSet> { self.table.p() }

    #[inline]
    pub unsafe fn iterate_elements(&self, visitor: Ptr<RootVisitor>) {
        self.table.iterate_elements(Root::StringTable, visitor);
    }

    #[inline]
    pub unsafe fn iterate_elements_range(&self, visitor: Ptr<RootVisitor>, start: i32, end: i32) {
        self.table.iterate_elements_range(Root::StringTable, visitor, start, end);
    }

    #[inline]
    pub unsafe fn drop_previous_data(&self) { self.previous_data.reset::<(), (), (), ()>(Ptr::null()); }

    #[inline]
    pub unsafe fn construct(&self, capacity: i32) {
        self.m().previous_data = unique_ptr::<Self, default_delete<Self>>::new();
        self.table.construct(capacity);
    }

    pub unsafe fn operator_new(size: usize, capacity: i32) -> Ptr<rt::c_void> {
        // Make sure the size given is the size of the Data structure.
        rt::dcheck!(size == size_of::<Self>());
        OffHeapHashTableBase::allocate(capacity)
    }

    pub unsafe fn operator_delete(table: Ptr<rt::c_void>) { OffHeapHashTableBase::free(table); }

    pub unsafe fn get_current_memory_usage(&self) -> usize {
        let mut usage: usize = size_of::<Self>().wrapping_add(self.table.get_size_excluding_header());
        if self.previous_data.to_bool() {
            usage = usage.wrapping_add(self.previous_data.get_current_memory_usage());
        }
        usage
    }

    pub unsafe fn make(capacity: i32) -> unique_ptr<Self, default_delete<Self>> {
        let p = Self::operator_new(size_of::<Self>(), capacity).cast::<Self>();
        p.construct(capacity);
        unique_ptr::with_ptr(p)
    }

    pub unsafe fn resize(
        cage_base: PtrComprCageBase,
        mut data: unique_ptr<Self, default_delete<Self>>,
        capacity: i32,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let _data = rt::guard(data.p());
        let p = Self::operator_new(size_of::<Self>(), capacity).cast::<Self>();
        p.construct(capacity);
        let mut new_data = unique_ptr::<Self, default_delete<Self>>::with_ptr(p);
        let _new_data = rt::guard(new_data.p());
        data.table.rehash_into(cage_base, new_data.table.p());
        new_data.previous_data.assign_move::<(), (), ()>(data.p());
        core::mem::forget(_new_data);
        new_data
    }

    pub unsafe fn print(&self, cage_base: PtrComprCageBase) {
        rt::object!(os = OFStream::construct(*stdout.p()));
        print_str(os.cast(), c"StringTable {".p()).shl(Some(endl_plain));
        let range = InternalIndexRange::new(self.table.capacity() as usize);
        let begin = range.begin();
        let end = range.end();
        while begin.ne(end) {
            let i = begin.deref();
            print_brief(
                print_str(print_str(os.cast(), c"  ".p()).shl_u32(i.as_uint32()), c": ".p()),
                Ptr::to(&mut Brief::new(self.table.get_key(cage_base, i).base)),
            )
            .shl(Some(endl_plain));
            begin.inc();
        }
        print_str(os.cast(), c"}".p()).shl(Some(endl_plain));
    }
}

impl StringTable {
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().data = {
            AtomicPtr::from_value(
                Ptr::to(&mut rt::scoped(StringTableData::make(OffHeapStringHashSet::MIN_CAPACITY)).0).release(),
            )
        };
        self.write_mutex.construct();
        self.m().isolate = isolate;
        // DCHECK_EQ(empty_element(), OffHeapStringHashSet::empty_element());
        // DCHECK_EQ(deleted_element(), OffHeapStringHashSet::deleted_element());
    }

    pub unsafe fn destroy(&self) {
        let p = self.data.to_value();
        if !p.is_null() {
            p.destroy();
            StringTableData::operator_delete(p.cast());
        }
        self.write_mutex.destroy();
    }

    pub unsafe fn capacity(&self) -> i32 { self.data.load(MEMORY_ORDER_ACQUIRE).table().capacity() }

    pub unsafe fn number_of_elements(&self) -> i32 {
        let _table_write_guard = rt::scoped(MutexGuard::new(self.write_mutex.p()));
        self.data.load(MEMORY_ORDER_RELAXED).table().number_of_elements()
    }
}

/// InternalizedStringKey carries a string/internalized-string object as key.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalizedStringKey {
    pub base: StringTableKey,
    pub string: DirectHandle<String>,
    /// Copy of the string to be internalized (only set if the string is not
    /// in-place internalizable). We can't override the original string, as
    /// internalized external strings don't set the resource directly (deferred to
    /// make_thin to ensure unique ownership of the resource), and thus would break
    /// equality checks in case of hash collisions.
    pub internalized_string: MaybeDirectHandle<InternalizedString>,
    pub maybe_internalized_map: MaybeDirectHandle<Map>,
    pub encoding: InternalizedStringKeyEncoding,
}

rt::derives!(InternalizedStringKey, base: StringTableKey);

impl InternalizedStringKey {
    #[inline]
    pub unsafe fn destroy(&self) { StringTableKey::destroy(self); }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum InternalizedStringKeyEncoding {
    Unknown,
    OneByte,
    TwoByte,
}

impl InternalizedStringKey {
    /// `encoding` is set to `OneByte` or `kTwoByte` by callers that just hashed
    /// `string` and observed via the hasher whether the content fits in one byte.
    /// If `encoding` is `kUnknown` (e.g., `string` was already hashed prior to
    /// lookup_string), PrepareForInsertion will inspect the string on a table miss
    /// to ensure strings with one-byte content are always internalized as
    /// one-byte.
    #[inline]
    pub unsafe fn new(string: DirectHandle<String>, hash: u32, encoding: InternalizedStringKeyEncoding) -> Self {
        let mut this = Self {
            base: StringTableKey::new(hash, string.length()),
            string,
            internalized_string: MaybeDirectHandle::new(),
            maybe_internalized_map: MaybeDirectHandle::new(),
            encoding,
        };
        this.vptr = Ptr::new(rt::table!(INTERNALIZED_STRING_KEY_VTABLE));
        rt::dcheck!(0 != StringTableKey::length(&this));
        // When sharing the string table, it's possible that another thread already
        // internalized the key, in which case StringTable::LookupKey will perform a
        // redundant lookup and return the already internalized copy.
        // DCHECK_IMPLIES(!v8_flags.shared_string_table, !is_internalized_string(*string));
        // DCHECK(string->is_flat());
        rt::dcheck!(Name::is_hash_field_computed(hash));
        this
    }

    #[inline]
    // DCHECK(!SharedStringAccessGuardIfNeeded::is_needed(string));
    pub unsafe fn is_match(&self, isolate: Ptr<Isolate>, string: Tagged<String>) -> bool {
        self.string.slow_equals_non_thin_same_length(self.length(), string)
    }

    #[inline]
    pub unsafe fn prepare_for_insertion(&self, isolate: Ptr<Isolate>) {
        let known_one_byte_content = self.is_one_byte(isolate);
        let strategy = isolate.factory().compute_internalization_strategy_for_string(
            self.string,
            self.maybe_internalized_map.p(),
            known_one_byte_content,
        );
        match strategy {
            StringTransitionStrategy::Copy => {}
            StringTransitionStrategy::InPlace => {
                // In-place transition will be done in get_handle_for_insertion, when we
                // are sure that we are going to insert the string into the table.
                return;
            }
            StringTransitionStrategy::AlreadyTransitioned => {
                // We can see already internalized strings here only when sharing the
                // string table and allowing concurrent internalization.
                // DCHECK(v8_flags.shared_string_table);
                self.m().internalized_string = MaybeDirectHandle::from_direct_handle(cast::<
                    InternalizedString,
                    String,
                    _,
                    DirectHandle<InternalizedString>,
                >(self.string));
                return;
            }
        }
        // Copying the string here is always threadsafe, as no instance type
        // requiring a copy can transition any further.
        let shape = StringShape::new(self.string.deref());
        // External strings get special treatment, to avoid copying their
        // contents as long as they are not uncached, the string table is not
        // shared, and we are not executing an API interrupt (where make_thin is
        // skipped).
        // If the string table is shared, another thread could lookup a string with
        // the same content before this thread completes make_thin (which sets the
        // resource), resulting in a string table hit returning the string we just
        // created that is not correctly initialized.
        let can_move_resource = !FlagValues::SHARED_STRING_TABLE.to_value()
            && !shape.is_uncached_external()
            && !isolate.is_executing_api_interrupt();
        if can_move_resource && shape.is_external_one_byte() {
            // Shared external strings are always in-place internalizable.
            // If this assumption is invalidated in the future, make sure that we
            // fully initialize (copy contents) for shared external strings, as the
            // original string is not transitioned to a ThinString (setting the
            // resource) immediately.
            rt::dcheck!(!shape.is_shared());
            self.m().internalized_string = MaybeDirectHandle::from_direct_handle(
                isolate.factory().internalize_external_string::<ExternalOneByteString>(self.string),
            );
        } else if can_move_resource && shape.is_external_two_byte() && !known_one_byte_content {
            // Shared external strings are always in-place internalizable.
            // If this assumption is invalidated in the future, make sure that we
            // fully initialize (copy contents) for shared external strings, as the
            // original string is not transitioned to a ThinString (setting the
            // resource) immediately.
            // External two-byte strings whose content fits in one byte fall through
            // to new_internalized_string_impl below, which allocates a SeqOneByteString.
            // The original external resource stays alive on the source string until
            // it is migrated by make_thin.
            rt::dcheck!(!shape.is_shared());
            self.m().internalized_string = MaybeDirectHandle::from_direct_handle(
                isolate.factory().internalize_external_string::<ExternalTwoByteString>(self.string),
            );
        } else {
            // Otherwise allocate a new internalized string.
            self.m().internalized_string =
                MaybeDirectHandle::from_direct_handle(isolate.factory().new_internalized_string_impl(
                    self.string,
                    self.length() as i32,
                    self.raw_hash_field(),
                    known_one_byte_content,
                ));
        }
    }

    #[inline]
    pub unsafe fn get_handle_for_insertion(&self, isolate: Ptr<Isolate>) -> DirectHandle<InternalizedString> {
        let mut internalized_map = <DirectHandle<Map>>::new();
        // When preparing the string, the strategy was to in-place migrate it.
        if self.maybe_internalized_map.to_handle(internalized_map.p()) {
            // It is always safe to overwrite the map. The only transition possible
            // is another thread migrated the string to internalized already.
            // Migrations to thin are impossible, as we only call this method on table
            // misses inside the critical section.
            self.string.set_map_safe_transition_no_write_barrier(isolate, internalized_map.deref());
            return cast::<InternalizedString, String, _, _>(self.string);
        }
        // We prepared an internalized copy for the string or the string was already
        // internalized.
        // In theory we could have created a copy of a SeqString in young generation
        // that has been promoted to old space by now. In that case we could
        // in-place migrate the original string instead of internalizing the copy
        // and migrating the original string to a ThinString. This scenario doesn't
        // seem to be common enough to justify re-computing the strategy here.
        self.internalized_string.to_handle_checked()
    }

    #[inline]
    pub unsafe fn is_thin_string(&self) -> bool {
        is_2::<ThinString, _, _, CastTraitsThinString, _>(self.string.deref())
    }

    #[inline]
    pub unsafe fn unwrap_thin_string(&self) -> Tagged<InternalizedString> {
        cast::<ThinString, String, _, Tagged<ThinString>>(self.string.deref()).actual()
    }

    #[inline]
    pub unsafe fn is_one_byte(&self, isolate: Ptr<Isolate>) -> bool {
        match self.encoding {
            InternalizedStringKeyEncoding::OneByte => true,
            InternalizedStringKeyEncoding::TwoByte => false,
            InternalizedStringKeyEncoding::Unknown => {
                if self.string.is_one_byte_representation() || Name::is_integer_index(self.raw_hash_field()) {
                    self.m().encoding = InternalizedStringKeyEncoding::OneByte;
                    return true;
                }
                let no_gc = DisallowGarbageCollection::new();
                rt::scoped!(
                    SharedStringAccessGuardIfNeeded,
                    access_guard = SharedStringAccessGuardIfNeeded::with_isolate(isolate)
                );
                rt::local!(FlatContent, mut flat = self.string.get_flat_content_with_access_guard(no_gc.p(), access_guard.p()));
                rt::dcheck!(flat.is_flat());
                let is_one_byte = flat.is_one_byte() || is_only8_bit(flat.to_uc16_vector().begin(), self.length());
                self.m().encoding = if is_one_byte {
                    InternalizedStringKeyEncoding::OneByte
                } else {
                    InternalizedStringKeyEncoding::TwoByte
                };
                is_one_byte
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct InternalizedStringKeyVtable {
    pub destroy: unsafe fn(*mut InternalizedStringKey),
    pub delete: unsafe fn(*mut InternalizedStringKey),
    pub is_thin_string: unsafe fn(*mut InternalizedStringKey) -> bool,
    pub unwrap_thin_string: unsafe fn(*mut InternalizedStringKey) -> Tagged<InternalizedString>,
}

pub static INTERNALIZED_STRING_KEY_VTABLE: rt::Const<(rt::VTable<InternalizedStringKeyVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: ptr::null(),
        slots: InternalizedStringKeyVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            is_thin_string: |p0| unsafe { (*p0).is_thin_string() },
            unwrap_thin_string: |p0| unsafe { (*p0).unwrap_thin_string() },
        },
    },));

pub unsafe fn set_internalized_reference(
    isolate: Ptr<Isolate>,
    string: Tagged<String>,
    internalized: Tagged<InternalizedString>,
) {
    rt::dcheck!(!is_thin_string_heap_object(string.base));
    rt::dcheck!(!is_internalized_string_heap_object(string.base));
    rt::dcheck!(is_internalized_string_heap_object(internalized.base));
    // DCHECK(!internalized->HasInternalizedForwardingIndex(ACQUIRE_LOAD));
    if string.is_shared() || FlagValues::ALWAYS_USE_STRING_FORWARDING_TABLE.to_value() {
        if !FlagValues::SHARED_STRING_TABLE.to_value() {
            // Shared Strings without a shared string table can't transition
            // to a ThinString. We do nothing here.
            return;
        }
        let mut field = string.raw_hash_field_with_acquire_load_tag(ACQUIRE_LOAD);
        // Don't use the forwarding table for strings that have an integer index.
        // Using the hash field for the integer index is more beneficial than
        // using it to store the forwarding index to the internalized string.
        if Name::is_integer_index(field) {
            return;
        }
        // Check one last time if we already have an internalized forwarding index
        // to prevent too many copies of the string in the forwarding table.
        if Name::is_internalized_forwarding_index(field) {
            return;
        }
        // If we already have an entry for an external resource in the table, update
        // the entry instead of creating a new one. There is no guarantee that we
        // will always update existing records instead of creating new ones, but
        // races should be rare.
        if Name::is_forwarding_index(field) {
            let forwarding_index =
                BitField::<u32, 4, 28, u32>::decode::<{ BIT_FIELD_MASK_4 }, { BIT_FIELD_SHIFT_4 }>(field) as i32;
            isolate.string_forwarding_table().update_forward_string(forwarding_index, internalized);
            // Update the forwarding index type to include internalized.
            field = <BitField<bool, 2, 1>>::update::<{ <BitField<bool, 2, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_2 }>(
                field, true,
            );
            string.set_raw_hash_field_with_release_store_tag(field, RELEASE_STORE);
        } else {
            let forwarding_index = isolate.string_forwarding_table().add_forward_string(string, internalized);
            string.set_raw_hash_field_with_release_store_tag(
                Name::create_internalized_forwarding_index(forwarding_index as u32),
                RELEASE_STORE,
            );
        }
    } else if !isolate.is_executing_api_interrupt() {
        // Skip transitioning strings to ThinStrings during API interrupts. make_thin
        // shrinks SeqStrings in-place and releases ExternalString resources, which
        // would invalidate cached string_prepare_for_get_code_unit pointers in compiled
        // Wasm loops.
        // DCHECK(!string->HasForwardingIndex(ACQUIRE_LOAD));
        string.make_thin_isolate(isolate, internalized);
    }
}

impl StringTable {
    /// Find string in the string table. If it is not there yet, it is
    /// added. The return value is the string found.
    pub unsafe fn lookup_string(
        &self,
        isolate: Ptr<Isolate>,
        string: DirectHandle<String>,
    ) -> DirectHandle<InternalizedString> {
        // When sharing the string table, internalization is allowed to be concurrent
        // from multiple Isolates, assuming that:
        //
        //  - All in-place internalizable strings (i.e. old-generation flat strings)
        //    and internalized strings are in the shared heap.
        //  - LookupKey supports concurrent access (see comment below).
        //
        // These assumptions guarantee the following properties:
        //
        //  - String::flatten is not threadsafe but is only called on non-shared
        //    strings, since non-flat strings are not shared.
        //
        //  - String::compute_and_set_raw_hash is threadsafe on flat strings. This is safe
        //    because the characters are immutable and the same hash will be
        //    computed. The hash field is set with relaxed memory order. A thread that
        //    doesn't see the hash may do redundant work but will not be incorrect.
        //
        //  - In-place internalizable strings do not incur a copy regardless of string
        //    table sharing. The map mutation is threadsafe even with relaxed memory
        //    order, because for concurrent table lookups, the "losing" thread will be
        //    correctly ordered by LookupKey's write mutex and see the updated map
        //    during the re-lookup.
        //
        // For lookup misses, the internalized string map is the same map in RO space
        // regardless of which thread is doing the lookup.
        //
        // For lookup hits, we use the StringForwardingTable for shared strings to
        // delay the transition into a ThinString to the next stop-the-world GC.
        let mut result = <DirectHandle<InternalizedString>>::new();
        let flat_string = <DirectHandle<String>>::from_handle(String::flatten_isolate_string_handle(
            isolate,
            indirect_handle_with_isolate(string, isolate),
            AllocationType::Young,
        ));
        if !try_cast_direct_handle_2::<_, _, CastTraitsInternalizedString>(flat_string, result.p()) {
            let mut raw_hash_field = flat_string.raw_hash_field_with_acquire_load_tag(ACQUIRE_LOAD);
            if Name::is_internalized_forwarding_index(raw_hash_field) {
                let index =
                    BitField::<u32, 4, 28, u32>::decode::<{ BIT_FIELD_MASK_4 }, { BIT_FIELD_SHIFT_4 }>(raw_hash_field)
                        as i32;
                result = direct_handle_tagged::<InternalizedString, _, Handle_2<InternalizedString>>(
                    isolate
                        .string_forwarding_table()
                        .get_forward_string(PtrComprCageBase::from_isolate(isolate), index),
                    isolate,
                );
            } else {
                // Capture whether the hasher's is_only8_bit pass observed all-one-byte
                // content, so the table key can ask for a canonicalized one-byte
                // internalized copy without a second scan. If the hash was already
                // computed or ensure_raw_hash did not scan the content, the encoding stays
                // kUnknown and PrepareForInsertion will inspect the string on a miss.
                let mut encoding = InternalizedStringKeyEncoding::Unknown;
                if !Name::is_hash_field_computed(raw_hash_field) {
                    let mut one_byte_content = optional_2::<bool>::new();
                    raw_hash_field = flat_string.ensure_raw_hash_with_out_one_byte_content(one_byte_content.p());
                    if one_byte_content.has_value() {
                        encoding = if *one_byte_content.deref_mut() {
                            InternalizedStringKeyEncoding::OneByte
                        } else {
                            InternalizedStringKeyEncoding::TwoByte
                        };
                    }
                }
                let mut key = InternalizedStringKey::new(flat_string, raw_hash_field, encoding);
                result = self.lookup_key_internalized_string_key(isolate, key.p());
            }
        }
        if string.deref().base.base.ne(result.deref().base.base) && !is_thin_string_heap_object(string.deref().base) {
            set_internalized_reference(isolate, string.deref(), result.deref());
        }
        result
    }

    /// Returns true if the string is already in the string table.
    pub unsafe fn has_string(&self, isolate: Ptr<Isolate>, string: DirectHandle<String>) -> bool {
        let mut result = <DirectHandle<InternalizedString>>::new();
        let flat_string = <DirectHandle<String>>::from_handle(String::flatten_isolate_string_handle(
            isolate,
            indirect_handle_with_isolate(string, isolate),
            AllocationType::Young,
        ));
        if try_cast_direct_handle_2::<_, _, CastTraitsInternalizedString>(flat_string, result.p()) {
            return true;
        }
        let mut raw_hash_field = flat_string.raw_hash_field_with_acquire_load_tag(ACQUIRE_LOAD);
        if Name::is_internalized_forwarding_index(raw_hash_field) {
            return true;
        }
        if !Name::is_hash_field_computed(raw_hash_field) {
            raw_hash_field = flat_string.ensure_raw_hash();
        }
        let mut key = InternalizedStringKey::new(flat_string, raw_hash_field, InternalizedStringKeyEncoding::Unknown);
        self.try_lookup_key(isolate, key.p()).base.base.base.base.base.has_value()
    }

    /// Try to find a string in the string table using the given key, without
    /// inserting it if not found. This is a lock-free, read-only probe.
    pub unsafe fn try_lookup_key<StringTableKey: Copy, IsolateT: Copy>(
        &self,
        isolate: Ptr<IsolateT>,
        key: Ptr<StringTableKey>,
    ) -> optional_3<DirectHandle<InternalizedString>>
    where
        PtrComprCageBase: off_heap_hash_table::New<IsolateT>,
        OffHeapStringHashSet: KeyIsMatch<IsolateT, StringTableKey>,
        Tagged<InternalizedString>:
            DirectHandleAbstractCode<IsolateT, InternalizedString, Handle_2<InternalizedString>>,
    {
        // See LookupKey for the concurrency safety argument.
        let current_data = self.data.load(MEMORY_ORDER_ACQUIRE);
        let current_table = current_data.table();
        let entry = current_table.find_entry::<IsolateT, StringTableKey>(
            isolate,
            key,
            key.cast::<self::StringTableKey>().hash(),
        );
        if entry.is_not_found() {
            return optional_3::from_nullopt_t(NULLOPT);
        }
        optional_3::from_value(<Tagged<InternalizedString> as DirectHandleAbstractCode<
            IsolateT,
            InternalizedString,
            Handle_2<InternalizedString>,
        >>::direct_handle(
            cast::<InternalizedString, Object, _, Tagged<InternalizedString>>(
                current_table.get_key(<PtrComprCageBase as off_heap_hash_table::New<IsolateT>>::new(isolate), entry),
            ),
            isolate,
        ))
    }

    /// Find string in the string table, using the given key. If the string is not
    /// there yet, it is created (by the key) and added. The return value is the
    /// string found.
    pub unsafe fn lookup_key_seq_sub_string_key<T: Copy>(
        &self,
        isolate: Ptr<Isolate>,
        key: Ptr<SeqSubStringKey<T>>,
    ) -> DirectHandle<InternalizedString>
    where
        SeqSubStringKey<T>: IsMatch + PrepareForInsertion_2,
    {
        // String table lookups are allowed to be concurrent, assuming that:
        //
        //   - The Heap access is allowed to be concurrent (using LocalHeap or
        //     similar),
        //   - All writes to the string table are guarded by the Isolate string table
        //     mutex,
        //   - Resizes of the string table first copies the old contents to the new
        //     table, and only then sets the new string table pointer to the new
        //     table,
        //   - Only GCs can remove elements from the string table.
        //
        // These assumptions allow us to make the following statement:
        //
        //   "Reads are allowed when not holding the lock, as long as false negatives
        //    (misses) are ok. We will never get a false positive (hit of an entry no
        //    longer in the table)"
        //
        // This is because we _know_ that if we find an entry in the string table, any
        // entry will also be in all reallocations of that tables. This is required
        // for strong consistency of internalized string equality implying reference
        // equality.
        //
        // We therefore try to optimistically read from the string table without
        // taking the lock (both here and in the NoAllocate version of the lookup),
        // and on a miss we take the lock and try to write the entry, with a second
        // read lookup in case the non-locked read missed a write.
        //
        // One complication is allocation -- we don't want to allocate while holding
        // the string table lock. This applies to both allocation of new strings, and
        // re-allocation of the string table on resize. So, we optimistically allocate
        // (without copying values) outside the lock, and potentially discard the
        // allocation if another write also did an allocation. This assumes that
        // writes are rarer than reads.

        // First try to find the string in the table. This is safe to do even if the
        // table is now reallocated; we won't find a stale entry in the old table
        // because the new table won't delete it's corresponding entry until the
        // string is dead, in which case it will die in this table too and worst
        // case we'll have a false miss.
        let result = self.try_lookup_key(isolate, key);
        if result.to_bool() {
            // DCHECK_IMPLIES(v8_flags.shared_string_table, HeapLayout::in_any_shared_space(*result.value()));
            return *result.value_mut();
        }
        // No entry found, so adding new string.
        <SeqSubStringKey<T> as PrepareForInsertion_2>::prepare_for_insertion(&key, isolate);
        let _table_write_guard = rt::scoped(MutexGuard::new(self.write_mutex.p()));
        let data = self.ensure_capacity(PtrComprCageBase::from_isolate(isolate), 1);
        let table = data.table();
        // Don't allow allocations anymore until the string is internalized.
        // Allocations above could have turned key into a ThinString in case of
        // SharedHeap with SharedStrings. If so, we can simply deref it here to find
        // the internalized string. Otherwise it's not a ThinString and we can
        // continue inserting.
        if key.is_thin_string() {
            return direct_handle_tagged(key.unwrap_thin_string(), isolate);
        }
        // Check one last time if the key is present in the table, in case it was
        // added after the check.
        let entry = table.find_entry_or_insertion_entry::<Isolate, SeqSubStringKey<T>>(isolate, key, key.hash());
        let element = table.get_key(PtrComprCageBase::from_isolate(isolate), entry);
        if element.eq(OffHeapHashTableBase::empty_element().base) {
            // This entry is empty, so write it and register that we added an
            // element.
            let new_string = key.get_handle_for_insertion(self.isolate);
            // DCHECK_IMPLIES(v8_flags.shared_string_table, new_string->is_shared());
            table.add_at_internalized_string(PtrComprCageBase::from_isolate(isolate), entry, new_string.deref());
            new_string
        } else if element.eq(OffHeapHashTableBase::deleted_element().base) {
            // This entry was deleted, so overwrite it and register that we
            // overwrote a deleted element.
            let new_string = key.get_handle_for_insertion(self.isolate);
            // DCHECK_IMPLIES(v8_flags.shared_string_table, new_string->is_shared());
            table.overwrite_deleted_at(PtrComprCageBase::from_isolate(isolate), entry, new_string.deref());
            new_string
        } else {
            // Return the existing string as a handle.
            direct_handle_tagged::<InternalizedString, _, Handle_2<InternalizedString>>(
                cast::<InternalizedString, Object, _, Tagged<InternalizedString>>(element),
                isolate,
            )
        }
    }

    pub unsafe fn lookup_key<IsolateT: Copy, T: Copy>(
        &self,
        isolate: Ptr<IsolateT>,
        key: Ptr<SequentialStringKey<T>>,
    ) -> DirectHandle<InternalizedString>
    where
        PtrComprCageBase: off_heap_hash_table::New<IsolateT>,
        String: IsEqualTo<T, IsolateT, { EqualityType::NoLengthCheck as i32 }>,
        Tagged<InternalizedString>:
            DirectHandleAbstractCode<IsolateT, InternalizedString, Handle_2<InternalizedString>>,
        SequentialStringKey<T>: PrepareForInsertion<IsolateT>,
    {
        // String table lookups are allowed to be concurrent, assuming that:
        //
        //   - The Heap access is allowed to be concurrent (using LocalHeap or
        //     similar),
        //   - All writes to the string table are guarded by the Isolate string table
        //     mutex,
        //   - Resizes of the string table first copies the old contents to the new
        //     table, and only then sets the new string table pointer to the new
        //     table,
        //   - Only GCs can remove elements from the string table.
        //
        // These assumptions allow us to make the following statement:
        //
        //   "Reads are allowed when not holding the lock, as long as false negatives
        //    (misses) are ok. We will never get a false positive (hit of an entry no
        //    longer in the table)"
        //
        // This is because we _know_ that if we find an entry in the string table, any
        // entry will also be in all reallocations of that tables. This is required
        // for strong consistency of internalized string equality implying reference
        // equality.
        //
        // We therefore try to optimistically read from the string table without
        // taking the lock (both here and in the NoAllocate version of the lookup),
        // and on a miss we take the lock and try to write the entry, with a second
        // read lookup in case the non-locked read missed a write.
        //
        // One complication is allocation -- we don't want to allocate while holding
        // the string table lock. This applies to both allocation of new strings, and
        // re-allocation of the string table on resize. So, we optimistically allocate
        // (without copying values) outside the lock, and potentially discard the
        // allocation if another write also did an allocation. This assumes that
        // writes are rarer than reads.

        // First try to find the string in the table. This is safe to do even if the
        // table is now reallocated; we won't find a stale entry in the old table
        // because the new table won't delete it's corresponding entry until the
        // string is dead, in which case it will die in this table too and worst
        // case we'll have a false miss.
        let result = self.try_lookup_key(isolate, key);
        if result.to_bool() {
            // DCHECK_IMPLIES(v8_flags.shared_string_table, HeapLayout::in_any_shared_space(*result.value()));
            return *result.value_mut();
        }
        // No entry found, so adding new string.
        <SequentialStringKey<T> as PrepareForInsertion<IsolateT>>::prepare_for_insertion(&key, isolate);
        let _table_write_guard = rt::scoped(MutexGuard::new(self.write_mutex.p()));
        let data = self.ensure_capacity(<PtrComprCageBase as off_heap_hash_table::New<IsolateT>>::new(isolate), 1);
        let table = data.table();
        // Don't allow allocations anymore until the string is internalized.
        // Allocations above could have turned key into a ThinString in case of
        // SharedHeap with SharedStrings. If so, we can simply deref it here to find
        // the internalized string. Otherwise it's not a ThinString and we can
        // continue inserting.
        if key.is_thin_string() {
            return <Tagged<InternalizedString> as DirectHandleAbstractCode<
                IsolateT,
                InternalizedString,
                Handle_2<InternalizedString>,
            >>::direct_handle(key.unwrap_thin_string(), isolate);
        }
        // Check one last time if the key is present in the table, in case it was
        // added after the check.
        let entry = table.find_entry_or_insertion_entry::<IsolateT, SequentialStringKey<T>>(isolate, key, key.hash());
        let element = table.get_key(<PtrComprCageBase as off_heap_hash_table::New<IsolateT>>::new(isolate), entry);
        if element.eq(OffHeapHashTableBase::empty_element().base) {
            // This entry is empty, so write it and register that we added an
            // element.
            let new_string = key.get_handle_for_insertion(self.isolate);
            // DCHECK_IMPLIES(v8_flags.shared_string_table, new_string->is_shared());
            table.add_at_internalized_string(
                <PtrComprCageBase as off_heap_hash_table::New<IsolateT>>::new(isolate),
                entry,
                new_string.deref(),
            );
            new_string
        } else if element.eq(OffHeapHashTableBase::deleted_element().base) {
            // This entry was deleted, so overwrite it and register that we
            // overwrote a deleted element.
            let new_string = key.get_handle_for_insertion(self.isolate);
            // DCHECK_IMPLIES(v8_flags.shared_string_table, new_string->is_shared());
            table.overwrite_deleted_at(
                <PtrComprCageBase as off_heap_hash_table::New<IsolateT>>::new(isolate),
                entry,
                new_string.deref(),
            );
            new_string
        } else {
            // Return the existing string as a handle.
            <Tagged<InternalizedString> as DirectHandleAbstractCode<
                IsolateT,
                InternalizedString,
                Handle_2<InternalizedString>,
            >>::direct_handle(
                cast::<InternalizedString, Object, _, Tagged<InternalizedString>>(element), isolate
            )
        }
    }

    pub unsafe fn lookup_key_string_table_insertion_key<IsolateT: Copy>(
        &self,
        isolate: Ptr<IsolateT>,
        key: Ptr<StringTableInsertionKey>,
    ) -> DirectHandle<InternalizedString>
    where
        PtrComprCageBase: off_heap_hash_table::New<IsolateT>,
        StringTableInsertionKey: IsMatch_2<IsolateT>,
        Tagged<InternalizedString>:
            DirectHandleAbstractCode<IsolateT, InternalizedString, Handle_2<InternalizedString>>,
    {
        // String table lookups are allowed to be concurrent, assuming that:
        //
        //   - The Heap access is allowed to be concurrent (using LocalHeap or
        //     similar),
        //   - All writes to the string table are guarded by the Isolate string table
        //     mutex,
        //   - Resizes of the string table first copies the old contents to the new
        //     table, and only then sets the new string table pointer to the new
        //     table,
        //   - Only GCs can remove elements from the string table.
        //
        // These assumptions allow us to make the following statement:
        //
        //   "Reads are allowed when not holding the lock, as long as false negatives
        //    (misses) are ok. We will never get a false positive (hit of an entry no
        //    longer in the table)"
        //
        // This is because we _know_ that if we find an entry in the string table, any
        // entry will also be in all reallocations of that tables. This is required
        // for strong consistency of internalized string equality implying reference
        // equality.
        //
        // We therefore try to optimistically read from the string table without
        // taking the lock (both here and in the NoAllocate version of the lookup),
        // and on a miss we take the lock and try to write the entry, with a second
        // read lookup in case the non-locked read missed a write.
        //
        // One complication is allocation -- we don't want to allocate while holding
        // the string table lock. This applies to both allocation of new strings, and
        // re-allocation of the string table on resize. So, we optimistically allocate
        // (without copying values) outside the lock, and potentially discard the
        // allocation if another write also did an allocation. This assumes that
        // writes are rarer than reads.

        // First try to find the string in the table. This is safe to do even if the
        // table is now reallocated; we won't find a stale entry in the old table
        // because the new table won't delete it's corresponding entry until the
        // string is dead, in which case it will die in this table too and worst
        // case we'll have a false miss.
        let result = self.try_lookup_key(isolate, key);
        if result.to_bool() {
            // DCHECK_IMPLIES(v8_flags.shared_string_table, HeapLayout::in_any_shared_space(*result.value()));
            return *result.value_mut();
        }
        // No entry found, so adding new string.
        let _table_write_guard = rt::scoped(MutexGuard::new(self.write_mutex.p()));
        let data = self.ensure_capacity(<PtrComprCageBase as off_heap_hash_table::New<IsolateT>>::new(isolate), 1);
        let table = data.table();
        // Don't allow allocations anymore until the string is internalized.
        // Allocations above could have turned key into a ThinString in case of
        // SharedHeap with SharedStrings. If so, we can simply deref it here to find
        // the internalized string. Otherwise it's not a ThinString and we can
        // continue inserting.
        if key.is_thin_string() {
            return <Tagged<InternalizedString> as DirectHandleAbstractCode<
                IsolateT,
                InternalizedString,
                Handle_2<InternalizedString>,
            >>::direct_handle(key.unwrap_thin_string(), isolate);
        }
        // Check one last time if the key is present in the table, in case it was
        // added after the check.
        let entry = table.find_entry_or_insertion_entry::<IsolateT, StringTableInsertionKey>(isolate, key, key.hash());
        let element = table.get_key(<PtrComprCageBase as off_heap_hash_table::New<IsolateT>>::new(isolate), entry);
        if element.eq(OffHeapHashTableBase::empty_element().base) {
            // This entry is empty, so write it and register that we added an
            // element.
            let new_string = key.get_handle_for_insertion(self.isolate);
            // DCHECK_IMPLIES(v8_flags.shared_string_table, new_string->is_shared());
            table.add_at_internalized_string(
                <PtrComprCageBase as off_heap_hash_table::New<IsolateT>>::new(isolate),
                entry,
                new_string.deref(),
            );
            new_string
        } else if element.eq(OffHeapHashTableBase::deleted_element().base) {
            // This entry was deleted, so overwrite it and register that we
            // overwrote a deleted element.
            let new_string = key.get_handle_for_insertion(self.isolate);
            // DCHECK_IMPLIES(v8_flags.shared_string_table, new_string->is_shared());
            table.overwrite_deleted_at(
                <PtrComprCageBase as off_heap_hash_table::New<IsolateT>>::new(isolate),
                entry,
                new_string.deref(),
            );
            new_string
        } else {
            // Return the existing string as a handle.
            <Tagged<InternalizedString> as DirectHandleAbstractCode<
                IsolateT,
                InternalizedString,
                Handle_2<InternalizedString>,
            >>::direct_handle(
                cast::<InternalizedString, Object, _, Tagged<InternalizedString>>(element), isolate
            )
        }
    }
}

pub trait PrepareForInsertion<IsolateT>: Sized {
    unsafe fn prepare_for_insertion(&self, isolate: Ptr<IsolateT>);
}

pub trait PrepareForInsertion_2: Sized {
    unsafe fn prepare_for_insertion(&self, isolate: Ptr<Isolate>);
}

impl StringTable {
    pub unsafe fn lookup_key_internalized_string_key(
        &self,
        isolate: Ptr<Isolate>,
        key: Ptr<InternalizedStringKey>,
    ) -> DirectHandle<InternalizedString> {
        // String table lookups are allowed to be concurrent, assuming that:
        //
        //   - The Heap access is allowed to be concurrent (using LocalHeap or
        //     similar),
        //   - All writes to the string table are guarded by the Isolate string table
        //     mutex,
        //   - Resizes of the string table first copies the old contents to the new
        //     table, and only then sets the new string table pointer to the new
        //     table,
        //   - Only GCs can remove elements from the string table.
        //
        // These assumptions allow us to make the following statement:
        //
        //   "Reads are allowed when not holding the lock, as long as false negatives
        //    (misses) are ok. We will never get a false positive (hit of an entry no
        //    longer in the table)"
        //
        // This is because we _know_ that if we find an entry in the string table, any
        // entry will also be in all reallocations of that tables. This is required
        // for strong consistency of internalized string equality implying reference
        // equality.
        //
        // We therefore try to optimistically read from the string table without
        // taking the lock (both here and in the NoAllocate version of the lookup),
        // and on a miss we take the lock and try to write the entry, with a second
        // read lookup in case the non-locked read missed a write.
        //
        // One complication is allocation -- we don't want to allocate while holding
        // the string table lock. This applies to both allocation of new strings, and
        // re-allocation of the string table on resize. So, we optimistically allocate
        // (without copying values) outside the lock, and potentially discard the
        // allocation if another write also did an allocation. This assumes that
        // writes are rarer than reads.

        // First try to find the string in the table. This is safe to do even if the
        // table is now reallocated; we won't find a stale entry in the old table
        // because the new table won't delete it's corresponding entry until the
        // string is dead, in which case it will die in this table too and worst
        // case we'll have a false miss.
        let result = self.try_lookup_key(isolate, key);
        if result.to_bool() {
            // DCHECK_IMPLIES(v8_flags.shared_string_table, HeapLayout::in_any_shared_space(*result.value()));
            return *result.value_mut();
        }
        // No entry found, so adding new string.
        key.prepare_for_insertion(isolate);
        let _table_write_guard = rt::scoped(MutexGuard::new(self.write_mutex.p()));
        let data = self.ensure_capacity(PtrComprCageBase::from_isolate(isolate), 1);
        let table = data.table();
        // Don't allow allocations anymore until the string is internalized.
        // Allocations above could have turned key into a ThinString in case of
        // SharedHeap with SharedStrings. If so, we can simply deref it here to find
        // the internalized string. Otherwise it's not a ThinString and we can
        // continue inserting.
        if key.is_thin_string() {
            return direct_handle_tagged(key.unwrap_thin_string(), isolate);
        }
        // Check one last time if the key is present in the table, in case it was
        // added after the check.
        let entry = table.find_entry_or_insertion_entry::<Isolate, InternalizedStringKey>(isolate, key, key.hash());
        let element = table.get_key(PtrComprCageBase::from_isolate(isolate), entry);
        if element.eq(OffHeapHashTableBase::empty_element().base) {
            // This entry is empty, so write it and register that we added an
            // element.
            let new_string = key.get_handle_for_insertion(self.isolate);
            // DCHECK_IMPLIES(v8_flags.shared_string_table, new_string->is_shared());
            table.add_at_internalized_string(PtrComprCageBase::from_isolate(isolate), entry, new_string.deref());
            new_string
        } else if element.eq(OffHeapHashTableBase::deleted_element().base) {
            // This entry was deleted, so overwrite it and register that we
            // overwrote a deleted element.
            let new_string = key.get_handle_for_insertion(self.isolate);
            // DCHECK_IMPLIES(v8_flags.shared_string_table, new_string->is_shared());
            table.overwrite_deleted_at(PtrComprCageBase::from_isolate(isolate), entry, new_string.deref());
            new_string
        } else {
            // Return the existing string as a handle.
            direct_handle_tagged::<InternalizedString, _, Handle_2<InternalizedString>>(
                cast::<InternalizedString, Object, _, Tagged<InternalizedString>>(element),
                isolate,
            )
        }
    }
}

impl<T: Copy> LookupKey<Isolate, SeqSubStringKey<T>> for StringTable
where
    SeqSubStringKey<T>: IsMatch + PrepareForInsertion_2,
{
    #[inline(always)]
    unsafe fn lookup_key(
        &self,
        isolate: Ptr<Isolate>,
        key: Ptr<SeqSubStringKey<T>>,
    ) -> DirectHandle<InternalizedString> {
        StringTable::lookup_key_seq_sub_string_key::<T>(self, isolate, key)
    }
}

impl<IsolateT: Copy, T: Copy> LookupKey<IsolateT, SequentialStringKey<T>> for StringTable
where
    PtrComprCageBase: off_heap_hash_table::New<IsolateT>,
    String: IsEqualTo<T, IsolateT, { EqualityType::NoLengthCheck as i32 }>,
    Tagged<InternalizedString>: DirectHandleAbstractCode<IsolateT, InternalizedString, Handle_2<InternalizedString>>,
    SequentialStringKey<T>: PrepareForInsertion<IsolateT>,
{
    #[inline(always)]
    unsafe fn lookup_key(
        &self,
        isolate: Ptr<IsolateT>,
        key: Ptr<SequentialStringKey<T>>,
    ) -> DirectHandle<InternalizedString> {
        StringTable::lookup_key::<IsolateT, T>(self, isolate, key)
    }
}

impl StringTable {
    pub unsafe fn ensure_capacity(
        &self,
        cage_base: PtrComprCageBase,
        additional_elements: i32,
    ) -> Ptr<StringTableData> {
        // This call is only allowed while the write mutex is held.
        // This load can be relaxed as the table pointer can only be modified while
        // the lock is held.
        let mut data = self.data.load(MEMORY_ORDER_RELAXED);
        let mut new_capacity: i32 = 0;
        if data.table().should_resize_to_add(additional_elements, new_capacity.p()) {
            rt::scoped!(unique_ptr<StringTableData, default_delete<StringTableData>>, new_data = StringTableData::resize(cage_base, unique_ptr::with_ptr(data), new_capacity));
            // `new_data` is the new owner of `data`.
            // DCHECK_EQ(new_data->PreviousData(), data);
            // Release-store the new data pointer as `data`, so that it can be
            // acquire-loaded by other threads. This string table becomes the owner of
            // the pointer.
            data = new_data.release();
            self.data.store(data, MEMORY_ORDER_RELEASE);
        }
        data
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharBuffer<Char> {
    pub inlined: [Char; INLINED_BUFFER_SIZE],
    pub outofline: UniquePtrArray<DefaultDeleteArray<[Char; 0]>, Char>,
}

impl<Char: Copy> CharBuffer<Char> {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().outofline = UniquePtrArray::<DefaultDeleteArray<[Char; 0]>, Char>::new();
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        DefaultDeleteArray<[Char; 0]>: CallI8<Char>,
    {
        self.outofline.destroy();
    }

    #[inline]
    pub unsafe fn reset(&self, length: usize) -> span<Char>
    where
        UniquePtrArray<DefaultDeleteArray<[Char; 0]>, Char>: rt::Destroy,
        DefaultDeleteArray<[Char; 0]>: CallI8<Char>,
    {
        if length >= INLINED_BUFFER_SIZE {
            self.outofline.assign_move(Ptr::to(&mut rt::scoped(make_unique_with_n::<Char>(length)).0));
            return span::with_first(self.outofline.get(), length);
        }
        span::with_first(self.inlined.p().cast(), length)
    }
}

pub const INLINED_BUFFER_SIZE: usize = 256;

impl<Char: Copy> rt::Destroy for CharBuffer<Char>
where
    DefaultDeleteArray<[Char; 0]>: CallI8<Char>,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut CharBuffer<Char>) { CharBuffer::<Char>::destroy(&*this) }
}

/// Copies `sink.size()` characters of the direct string `str`, whose shape is
/// `shape`, into `sink`.
#[inline(always)]
pub unsafe fn copy_direct_string_chars<Char: Copy>(
    sink: span<Char>,
    str_: Tagged<String>,
    shape: StringShape,
    no_gc: DisallowGarbageCollection,
    access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
) where
    *mut Char: CopyChars<u8> + CopyChars<u16>,
{
    // Even if `sizeof(Char) == 1`, we must check `shape.is_one_byte()` here
    // because in-sandbox corruption can attach a two-byte child to a one-byte
    // ConsString, and calling `GetDirectStringChars<uint8_t>` on a two-byte
    // ExternalString would cause type confusion on the ExternalStringResource.
    if shape.is_one_byte() {
        <*mut Char as CopyChars<u8>>::copy_chars(
            sink.data().raw(),
            str_.get_direct_string_chars_string_shape_u8(shape, no_gc, access_guard).raw(),
            sink.size(),
        );
    } else {
        <*mut Char as CopyChars<u16>>::copy_chars(
            sink.data().raw(),
            str_.get_direct_string_chars_string_shape_u16(shape, no_gc, access_guard).raw(),
            sink.size(),
        );
    }
}

#[inline(always)]
pub unsafe fn try_copy_cons_string_direct<Char: Copy>(
    cons: Tagged<ConsString>,
    sink: span<Char>,
    no_gc: Ptr<DisallowGarbageCollection>,
    access_guard: Ptr<SharedStringAccessGuardIfNeeded>,
) -> bool
where
    *mut Char: CopyChars<u8> + CopyChars<u16>,
{
    let first = cons.first();
    let second = cons.second();
    let first_shape = StringShape::new(first);
    let second_shape = StringShape::new(second);
    if !first_shape.is_direct() || !second_shape.is_direct() {
        return false;
    }
    let first_length = first.length();
    // DCHECK_EQ(sink.size(), first_length + second->length());
    copy_direct_string_chars(sink.first(first_length as usize), first, first_shape, *no_gc, access_guard);
    copy_direct_string_chars(
        sink.subspan(first_length as usize, DYNAMIC_EXTENT),
        second,
        second_shape,
        *no_gc,
        access_guard,
    );
    true
}

pub trait New<Char>: Sized {
    unsafe fn new(raw_hash_field: i32, chars: Vector<Char>, convert: bool) -> Self;
}

impl StringTableData {
    pub unsafe fn lookup_existing_string<Char: Copy>(
        isolate: Ptr<Isolate>,
        string: Tagged<String>,
        source: Tagged<String>,
        start: usize,
    ) -> usize
    where
        UniquePtrArray<DefaultDeleteArray<[Char; 0]>, Char>: rt::Destroy,
        CharBuffer<Char>: rt::Destroy,
        DefaultDeleteArray<[Char; 0]>: CallI8<Char>,
        *mut Char: CopyChars<u8> + CopyChars<u16>,
        StringWriteToFlatClosure<Char>: Call,
        String: GetDirectStringChars<Char>,
        Ptr<Char>: TryParseArrayIndex + TryParseIntegerIndex + GetRapidHash,
        SequentialStringKey<Char>: New<Char>,
        Ptr<u8>: CompareCharsEqual<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        // TODO(leszeks): This method doesn't really belong on StringTable::Data.
        // Ideally it would be a free function in an anonymous namespace, but that
        // causes issues around method and class visibility.

        let no_gc = DisallowGarbageCollection::new();
        let length = string.length();
        // The source hash is usable if it is not from a sliced string.
        // For sliced strings we need to recalculate the hash from the given offset
        // with the correct length.
        let is_source_hash_usable = start == 0 && length == source.length();
        // First check if the string constains a forwarding index.
        let mut raw_hash_field = source.raw_hash_field_with_acquire_load_tag(ACQUIRE_LOAD);
        if Name::is_internalized_forwarding_index(raw_hash_field) && is_source_hash_usable {
            let index =
                BitField::<u32, 4, 28, u32>::decode::<{ BIT_FIELD_MASK_4 }, { BIT_FIELD_SHIFT_4 }>(raw_hash_field)
                    as i32;
            let internalized = <Tagged<String>>::from_tagged(
                isolate.string_forwarding_table().get_forward_string(PtrComprCageBase::from_isolate(isolate), index),
            );
            return internalized.base.base.ptr();
        }
        let seed = HashSeed::from_isolate(isolate);
        rt::object!(buffer = CharBuffer::<Char>::construct());
        rt::scoped!(
            SharedStringAccessGuardIfNeeded,
            access_guard = SharedStringAccessGuardIfNeeded::with_isolate(isolate)
        );
        let chars: Ptr<Char> = if is_cons_string(source.base) {
            // DCHECK(!source->is_flat());
            // DCHECK_EQ(start, 0u);
            // DCHECK_EQ(length, source->length());
            let dest = buffer.reset(length as usize);
            if !try_copy_cons_string_direct(cast::<ConsString, String, _, _>(source), dest, no_gc.p(), access_guard.p())
            {
                String::write_to_flat_with_access_guard(source, dest.data(), 0, length, access_guard.p());
            }
            dest.data()
        } else {
            source.get_direct_string_chars::<Char>(no_gc.p(), access_guard.p()).add(start)
        };
        if !Name::is_hash_field_computed(raw_hash_field) || !is_source_hash_usable {
            raw_hash_field = StringHasher::hash_sequential_string(chars, length, seed, Ptr::null());
        }
        // Note: this is a lookup-only function. When `Char` is uint16_t but the
        // content is all-ASCII, lookups still hit existing one-byte entries via
        // cross-encoding equality in SequentialStringKey::IsMatch. On a miss we
        // return NOT_FOUND; the caller falls back to StringTable::lookup_string,
        // which threads the hasher's is_only8_bit answer down to
        // new_internalized_string_impl so the new entry is allocated as a one-byte
        // internalized string when the content fits.
        let mut key = <SequentialStringKey<Char> as New<Char>>::new(
            raw_hash_field as i32,
            Vector::with_data(chars, length as usize),
            false,
        );
        // String could be an array index.
        let string_table_data = isolate.string_table().data.load(MEMORY_ORDER_ACQUIRE);
        let entry =
            string_table_data.table().find_entry::<Isolate, SequentialStringKey<Char>>(isolate, key.p(), key.hash());
        // With its hash, the next lookup knows that {string} was here before. And in
        // a ThinString, builtins look only there for an array index.
        if (entry.is_not_found() || Name::is_integer_index(raw_hash_field))
            && string.raw_hash_field() == Name::EMPTY_HASH_FIELD as u32
        {
            string.set_raw_hash_field_if_empty(raw_hash_field);
        }
        if entry.is_not_found() {
            // A string that's not an array index, and not in the string table,
            // cannot have been used as a property name before.
            return Smi::from_int(NOT_FOUND).ptr();
        }
        let internalized = cast::<InternalizedString, Object, _, Tagged<InternalizedString>>(
            string_table_data.table().get_key(PtrComprCageBase::from_isolate(isolate), entry),
        );
        // string can be internalized here, if another thread internalized it.
        // If we found and entry in the string table and string is not internalized,
        // there is no way that it can transition to internalized later on. So a last
        // check here is sufficient.
        if !is_internalized_string_heap_object(string.base) {
            set_internalized_reference(isolate, string, internalized);
            // DCHECK(v8_flags.shared_string_table);
        }
        ShortStringCache::add(isolate, internalized);
        internalized.base.base.ptr()
    }

    pub unsafe fn lookup_existing_string_return_index<Char: Copy>(
        isolate: Ptr<Isolate>,
        string: Tagged<String>,
        source: Tagged<String>,
        start: usize,
    ) -> usize
    where
        UniquePtrArray<DefaultDeleteArray<[Char; 0]>, Char>: rt::Destroy,
        CharBuffer<Char>: rt::Destroy,
        DefaultDeleteArray<[Char; 0]>: CallI8<Char>,
        *mut Char: CopyChars<u8> + CopyChars<u16>,
        StringWriteToFlatClosure<Char>: Call,
        String: GetDirectStringChars<Char>,
        Ptr<Char>: TryParseArrayIndex + TryParseIntegerIndex + GetRapidHash,
        SequentialStringKey<Char>: New<Char>,
        Ptr<u8>: CompareCharsEqual<Char>,
        Ptr<u16>: CompareCharsEqual<Char>,
    {
        // TODO(leszeks): This method doesn't really belong on StringTable::Data.
        // Ideally it would be a free function in an anonymous namespace, but that
        // causes issues around method and class visibility.

        let no_gc = DisallowGarbageCollection::new();
        let length = string.length();
        // The source hash is usable if it is not from a sliced string.
        // For sliced strings we need to recalculate the hash from the given offset
        // with the correct length.
        let is_source_hash_usable = start == 0 && length == source.length();
        // First check if the string constains a forwarding index.
        let mut raw_hash_field = source.raw_hash_field_with_acquire_load_tag(ACQUIRE_LOAD);
        if Name::is_internalized_forwarding_index(raw_hash_field) && is_source_hash_usable {
            let index =
                BitField::<u32, 4, 28, u32>::decode::<{ BIT_FIELD_MASK_4 }, { BIT_FIELD_SHIFT_4 }>(raw_hash_field)
                    as i32;
            let internalized = <Tagged<String>>::from_tagged(
                isolate.string_forwarding_table().get_forward_string(PtrComprCageBase::from_isolate(isolate), index),
            );
            return internalized.base.base.ptr();
        }
        let seed = HashSeed::from_isolate(isolate);
        rt::object!(buffer = CharBuffer::<Char>::construct());
        rt::scoped!(
            SharedStringAccessGuardIfNeeded,
            access_guard = SharedStringAccessGuardIfNeeded::with_isolate(isolate)
        );
        let chars: Ptr<Char> = if is_cons_string(source.base) {
            // DCHECK(!source->is_flat());
            // DCHECK_EQ(start, 0u);
            // DCHECK_EQ(length, source->length());
            let dest = buffer.reset(length as usize);
            if !try_copy_cons_string_direct(cast::<ConsString, String, _, _>(source), dest, no_gc.p(), access_guard.p())
            {
                String::write_to_flat_with_access_guard(source, dest.data(), 0, length, access_guard.p());
            }
            dest.data()
        } else {
            source.get_direct_string_chars::<Char>(no_gc.p(), access_guard.p()).add(start)
        };
        if !Name::is_hash_field_computed(raw_hash_field) || !is_source_hash_usable {
            raw_hash_field = StringHasher::hash_sequential_string(chars, length, seed, Ptr::null());
        }
        // Note: this is a lookup-only function. When `Char` is uint16_t but the
        // content is all-ASCII, lookups still hit existing one-byte entries via
        // cross-encoding equality in SequentialStringKey::IsMatch. On a miss we
        // return NOT_FOUND; the caller falls back to StringTable::lookup_string,
        // which threads the hasher's is_only8_bit answer down to
        // new_internalized_string_impl so the new entry is allocated as a one-byte
        // internalized string when the content fits.
        let mut key = <SequentialStringKey<Char> as New<Char>>::new(
            raw_hash_field as i32,
            Vector::with_data(chars, length as usize),
            false,
        );
        // String could be an array index.
        if Name::contains_cached_array_index(raw_hash_field) {
            return Smi::from_int(
                StringHasher::decode_array_index_from_hash_field_with_seed(raw_hash_field, seed) as i32
            )
            .ptr();
        }
        if Name::is_integer_index(raw_hash_field) {
            // It is an index, but it's not cached.
            return Smi::from_int(UNSUPPORTED).ptr();
        }
        let string_table_data = isolate.string_table().data.load(MEMORY_ORDER_ACQUIRE);
        let entry =
            string_table_data.table().find_entry::<Isolate, SequentialStringKey<Char>>(isolate, key.p(), key.hash());
        // With its hash, the next lookup knows that {string} was here before. And in
        // a ThinString, builtins look only there for an array index.
        if (entry.is_not_found() || Name::is_integer_index(raw_hash_field))
            && string.raw_hash_field() == Name::EMPTY_HASH_FIELD as u32
        {
            string.set_raw_hash_field_if_empty(raw_hash_field);
        }
        if entry.is_not_found() {
            // A string that's not an array index, and not in the string table,
            // cannot have been used as a property name before.
            return Smi::from_int(NOT_FOUND).ptr();
        }
        let internalized = cast::<InternalizedString, Object, _, Tagged<InternalizedString>>(
            string_table_data.table().get_key(PtrComprCageBase::from_isolate(isolate), entry),
        );
        // string can be internalized here, if another thread internalized it.
        // If we found and entry in the string table and string is not internalized,
        // there is no way that it can transition to internalized later on. So a last
        // check here is sufficient.
        if !is_internalized_string_heap_object(string.base) {
            set_internalized_reference(isolate, string, internalized);
            // DCHECK(v8_flags.shared_string_table);
        }
        ShortStringCache::add(isolate, internalized);
        internalized.base.base.ptr()
    }

    /// Helper methods for StringTable::try_string_to_index_or_lookup_existing and
    /// StringTable::LookupExisting.
    pub unsafe fn lookup_existing<const RETURN_INDEX: bool>(isolate: Ptr<Isolate>, raw_string: usize) -> usize
    where
        Self: LookupExisting<u8, RETURN_INDEX> + LookupExisting<u16, RETURN_INDEX>,
    {
        let string = cast::<String, Object, _, Tagged<String>>(TaggedObject::with_usize(raw_string));
        if is_internalized_string_heap_object(string.base) {
            // string could be internalized, if the string table is shared and another
            // thread internalized it.
            // DCHECK(v8_flags.shared_string_table);
            return raw_string;
        }
        // Valid array indices are >= 0, so they cannot be mixed up with any of
        // the result sentinels, which are negative.
        let mut start: usize = 0;
        let mut source = string;
        if is_sliced_string_heap_object(source.base) {
            let sliced = cast::<SlicedString, String, _, Tagged<SlicedString>>(source);
            start = (*sliced.arrow()).offset() as usize;
            source = sliced.parent();
        } else if is_cons_string(source.base) && source.is_flat() {
            source = cast::<ConsString, String, _, Tagged<ConsString>>(source).first();
        }
        if is_thin_string_heap_object(source.base) {
            source.assign::<InternalizedString, _>(cast::<ThinString, String, _, Tagged<ThinString>>(source).actual());
            if string.length() == source.length() {
                return source.base.base.ptr();
            }
        }
        if source.is_one_byte_representation() {
            return <Self as LookupExisting<u8, RETURN_INDEX>>::lookup_existing(isolate, string, source, start);
        }
        <Self as LookupExisting<u16, RETURN_INDEX>>::lookup_existing(isolate, string, source, start)
    }
}

impl<Char: Copy> LookupExisting<Char, false> for StringTableData
where
    UniquePtrArray<DefaultDeleteArray<[Char; 0]>, Char>: rt::Destroy,
    CharBuffer<Char>: rt::Destroy,
    DefaultDeleteArray<[Char; 0]>: CallI8<Char>,
    *mut Char: CopyChars<u8> + CopyChars<u16>,
    StringWriteToFlatClosure<Char>: Call,
    String: GetDirectStringChars<Char>,
    Ptr<Char>: TryParseArrayIndex + TryParseIntegerIndex + GetRapidHash,
    SequentialStringKey<Char>: New<Char>,
    Ptr<u8>: CompareCharsEqual<Char>,
    Ptr<u16>: CompareCharsEqual<Char>,
{
    #[inline(always)]
    unsafe fn lookup_existing(
        isolate: Ptr<Isolate>,
        string: Tagged<String>,
        source: Tagged<String>,
        start: usize,
    ) -> usize {
        StringTableData::lookup_existing_string::<Char>(isolate, string, source, start)
    }
}

impl<Char: Copy> LookupExisting<Char, true> for StringTableData
where
    UniquePtrArray<DefaultDeleteArray<[Char; 0]>, Char>: rt::Destroy,
    CharBuffer<Char>: rt::Destroy,
    DefaultDeleteArray<[Char; 0]>: CallI8<Char>,
    *mut Char: CopyChars<u8> + CopyChars<u16>,
    StringWriteToFlatClosure<Char>: Call,
    String: GetDirectStringChars<Char>,
    Ptr<Char>: TryParseArrayIndex + TryParseIntegerIndex + GetRapidHash,
    SequentialStringKey<Char>: New<Char>,
    Ptr<u8>: CompareCharsEqual<Char>,
    Ptr<u16>: CompareCharsEqual<Char>,
{
    #[inline(always)]
    unsafe fn lookup_existing(
        isolate: Ptr<Isolate>,
        string: Tagged<String>,
        source: Tagged<String>,
        start: usize,
    ) -> usize {
        StringTableData::lookup_existing_string_return_index::<Char>(isolate, string, source, start)
    }
}

pub trait LookupExisting<Char, const RETURN_INDEX: bool>: Sized {
    unsafe fn lookup_existing(
        isolate: Ptr<Isolate>,
        string: Tagged<String>,
        source: Tagged<String>,
        start: usize,
    ) -> usize;
}

impl StringTable {
    /// {raw_string} must be a tagged String pointer.
    /// Returns a tagged pointer: either a Smi if the string is an array index, an
    /// internalized string, or a Smi sentinel.
    pub unsafe fn try_string_to_index_or_lookup_existing(isolate: Ptr<Isolate>, raw_string: usize) -> usize {
        StringTableData::lookup_existing::<true>(isolate, raw_string)
    }

    /// The same for callers to whom an array index is a string like all others:
    /// returns an internalized string, or the Smi ResultSentinel::NOT_FOUND.
    pub unsafe fn lookup_existing(isolate: Ptr<Isolate>, raw_string: usize) -> usize {
        StringTableData::lookup_existing::<false>(isolate, raw_string)
    }
}

/// Up to 16 characters as two words, which overlap if there are less than 16.
/// Up to 8 characters are only in {last}.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ShortStringCacheKey {
    pub first: usize,
    pub last: usize,
    pub hash: usize,
}

impl ShortStringCacheKey {
    #[inline]
    pub unsafe fn construct(&self, chars: Ptr<u8>, length: u32) {
        self.m().first = 0;
        self.m().last = 0;
        rt::dcheck!(length <= ShortStringCache::MAX_STRING_LENGTH);
        if length > UINT64_SIZE as u32 {
            mem_copy(self.first.p().cast(), chars.cast(), UINT64_SIZE as usize);
            mem_copy(
                self.last.p().cast(),
                chars.offset(length as isize).offset((UINT64_SIZE as isize).wrapping_neg()).cast(),
                UINT64_SIZE as usize,
            );
        } else if length >= UINT32_SIZE as u32 {
            let mut low: u32 = 0;
            let mut high: u32 = 0;
            mem_copy(low.p().cast(), chars.cast(), UINT32_SIZE as usize);
            mem_copy(
                high.p().cast(),
                chars.offset(length as isize).offset((UINT32_SIZE as isize).wrapping_neg()).cast(),
                UINT32_SIZE as usize,
            );
            self.m().last = low as usize | (high as usize).wrapping_shl(8 * (length - UINT32_SIZE as u32));
        } else if length > 0 {
            self.m().last = *chars.add(0) as usize
                | (*chars.offset((length / 2) as isize) as usize).wrapping_shl(8 * (length / 2))
                | (*chars.offset((length - 1) as isize) as usize).wrapping_shl(8 * (length - 1));
        }
        self.m().hash = (self.first.wrapping_mul(ShortStringCache::HASH_MULTIPLIER) ^ self.last)
            .wrapping_mul(ShortStringCache::HASH_MULTIPLIER);
    }

    #[inline]
    pub unsafe fn entry(&self) -> i32 {
        self.hash.wrapping_shr((64 - ShortStringCache::SIZE_LOG2) as u32) as i32 * ShortStringCache::ENTRY_SIZE
    }

    #[inline]
    pub unsafe fn hash_bits(&self) -> TaggedSmi {
        Smi::from_int(self.hash.wrapping_shr((64 - ShortStringCache::HASH_BITS) as u32) as i32)
    }
}

impl ShortStringCache {
    /// Adds {string} if it is short enough and has one-byte characters.
    pub unsafe fn add(isolate: Ptr<Isolate>, string: Tagged<InternalizedString>) {
        let length = string.length();
        if !Self::ENABLED || length > Self::MAX_STRING_LENGTH {
            return;
        }
        // Only sequential strings, so that readers can compare the characters.
        if string.map().base.base.ne(ReadOnlyRoots::from_isolate(isolate)
            .internalized_one_byte_string_map()
            .base
            .base
            .base)
        {
            return;
        }
        let no_gc = DisallowGarbageCollection::new();
        rt::local!(
            key = ShortStringCacheKey::construct(
                cast::<SeqOneByteString, InternalizedString, _, Tagged<SeqOneByteString>>(string).get_chars(no_gc),
                length
            )
        );
        let cache = isolate.heap_mut().short_string_cache();
        cache.set((key.entry() + Self::HASH_INDEX) as u32, key.hash_bits());
        cache.set_value(
            key.entry().wrapping_add(Self::STRING_INDEX) as u32,
            TaggedObject::from_tagged_impl(string.base.base),
            DEFAULT_MODE,
        );
    }

    pub unsafe fn lookup(isolate: Ptr<Isolate>, chars: Vector<u8>) -> optional_3<Tagged<InternalizedString>> {
        let length = chars.size() as u32;
        if !Self::ENABLED || length > Self::MAX_STRING_LENGTH {
            return optional_3::new();
        }
        rt::local!(key = ShortStringCacheKey::construct(chars.begin(), length));
        let cache = isolate.heap_mut().short_string_cache();
        if cache.get((key.entry() + Self::HASH_INDEX) as u32).ne(key.hash_bits().base) {
            return optional_3::new();
        }
        let string = cast::<InternalizedString, Object, _, Tagged<InternalizedString>>(
            cache.get(key.entry().wrapping_add(Self::STRING_INDEX) as u32),
        );
        // The string may have become an external one.
        if string.map().base.base.ne(ReadOnlyRoots::from_isolate(isolate)
            .internalized_one_byte_string_map()
            .base
            .base
            .base)
            || string.length() != length
        {
            return optional_3::new();
        }
        let no_gc = DisallowGarbageCollection::new();
        rt::local!(
            found = ShortStringCacheKey::construct(
                cast::<SeqOneByteString, InternalizedString, _, Tagged<SeqOneByteString>>(string).get_chars(no_gc),
                length
            )
        );
        if found.first != key.first || found.last != key.last {
            return optional_3::new();
        }
        optional_3::from_value(string)
    }

    pub unsafe fn clear(isolate: Ptr<Isolate>) {
        let cache = isolate.heap_mut().short_string_cache();
        relaxed_memset_tagged_compressed_object_slot(
            cache.raw_field_of_first_element().base,
            TaggedUnion::from_tagged_read_only(ReadOnlyRoots::from_isolate(isolate).undefined_value()),
            Self::LENGTH as usize,
        );
    }
}

impl StringTable {
    /// Insert a range of strings. Only for use during isolate deserialization.
    pub unsafe fn insert_for_isolate_deserialization(
        &self,
        isolate: Ptr<Isolate>,
        strings: Ptr<Vector<DirectHandle<InternalizedString>>>,
    ) {
        rt::dcheck!(self.number_of_elements() == 0);
        let length = strings.size() as i32;
        let _table_write_guard = rt::scoped(MutexGuard::new(self.write_mutex.p()));
        let data = self.ensure_capacity(PtrComprCageBase::from_isolate(isolate), length);
        for s in rt::each(strings.begin(), strings.end()) {
            let entry = data.table().find_insertion_entry(PtrComprCageBase::from_isolate(isolate), s.ensure_hash());
            // DCHECK_IMPLIES(v8_flags.shared_string_table, s->is_shared());
            data.table().add_at_internalized_string(PtrComprCageBase::from_isolate(isolate), entry, (*s).deref());
        }
    }

    /// Insert the single empty string. Only for use during heap bootstrapping.
    pub unsafe fn insert_empty_string_for_bootstrapping(&self, isolate: Ptr<Isolate>) {
        rt::dcheck!(self.number_of_elements() == 0);
        let _table_write_guard = rt::scoped(MutexGuard::new(self.write_mutex.p()));
        let data = self.ensure_capacity(PtrComprCageBase::from_isolate(isolate), 1);
        let empty_string = <DirectHandle<String>>::from_handle_internalized_string(isolate.factory().empty_string());
        let hash = empty_string.ensure_hash();
        let entry = data.table().find_insertion_entry(PtrComprCageBase::from_isolate(isolate), hash);
        // DCHECK_IMPLIES(v8_flags.shared_string_table, empty_string->is_shared());
        data.table().add_at_string(PtrComprCageBase::from_isolate(isolate), entry, empty_string.deref());
    }

    pub unsafe fn print(&self, cage_base: PtrComprCageBase) { self.data.load(MEMORY_ORDER_ACQUIRE).print(cage_base); }

    pub unsafe fn get_current_memory_usage(&self) -> usize {
        size_of::<Self>().wrapping_add(self.data.load(MEMORY_ORDER_ACQUIRE).get_current_memory_usage())
    }

    /// The following methods must be called either while holding the write lock,
    /// or while in a Heap safepoint.
    pub unsafe fn iterate_elements(&self, visitor: Ptr<RootVisitor>) {
        // This should only happen during garbage collection when background threads
        // are paused, so the load can be relaxed.
        self.data.load(MEMORY_ORDER_RELAXED).iterate_elements(visitor);
    }

    pub unsafe fn iterate_elements_range(&self, visitor: Ptr<RootVisitor>, start: i32, end: i32) {
        // This should only happen during garbage collection when background threads
        // are paused, so the load can be relaxed.
        self.data.load(MEMORY_ORDER_RELAXED).iterate_elements_range(visitor, start, end);
    }

    pub unsafe fn drop_old_data(&self) {
        // This should only happen during garbage collection when background threads
        // are paused, so the load can be relaxed.
        rt::dcheck!(!matches!(self.isolate.heap_mut().gc_state(), HeapState::NOT_IN_GC));
        self.data.load(MEMORY_ORDER_RELAXED).drop_previous_data();
    }

    pub unsafe fn notify_elements_removed(&self, count: i32) {
        // This should only happen during garbage collection when background threads
        // are paused, so the load can be relaxed.
        rt::dcheck!(!matches!(self.isolate.heap_mut().gc_state(), HeapState::NOT_IN_GC));
        self.data.load(MEMORY_ORDER_RELAXED).table().elements_removed(count);
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/objects/string_table.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;

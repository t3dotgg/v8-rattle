// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Copyright 2020 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/string-table-inl.h, src/objects/string-table.cc, src/objects/string-table.h

use std::ptr;
use crate::imports::stdout;
use crate::include::v8_maybe::Dtor;
use crate::lib::atomic::{
    AtomicPtr, MEMORY_ORDER_ACQUIRE, MEMORY_ORDER_RELAXED, MEMORY_ORDER_RELEASE, __atomic_base, __cxx_atomic_base_impl,
};
use crate::lib::fwd::DYNAMIC_EXTENT;
use crate::lib::memory::{
    ConstructWithIsolate, Destroy, OperatorDelete_2, UniquePtrArray_2, default_delete, make_unique_with_n, unique_ptr,
};
use crate::lib::optional::{NULLOPT, optional};
use crate::lib::ostream::{ostream, print_str};
use crate::lib::span::span;
use crate::src::ast::ast;
use crate::src::base::bit_field::{BIT_FIELD_MASK_2, BIT_FIELD_MASK_4, BIT_FIELD_SHIFT_2, BIT_FIELD_SHIFT_4, BitField};
use crate::src::base::logging::unreachable;
use crate::src::base::platform::mutex::{Mutex, MutexGuard};
use crate::src::base::vector::{ConstVector, Vector};
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    ACQUIRE_LOAD, AllocationType, NOT_FOUND, PtrComprCageBase, RELEASE_STORE, StringTransitionStrategy, UNSUPPORTED,
};
use crate::src::copies::lib::ostream::endl;
use crate::src::execution::isolate::Isolate;
use crate::src::flags::flags::FlagValues;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged, indirect_handle_with_isolate};
use crate::src::handles::maybe_handles::MaybeDirectHandle;
use crate::src::heap::factory::{CopyChars, Factory};
use crate::src::heap::factory_base::{FactoryBase, LookupKey};
use crate::src::json::json_stringifier;
use crate::src::json::json_parser::GetChars;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::{off_heap_hash_table, string};
use crate::src::objects::casting::{cast, is_2, try_cast_direct_handle_2};
use crate::src::objects::heap_object::{
    CastTraitsInternalizedString, CastTraitsThinString, HeapObject, is_cons_string, is_internalized_string_heap_object,
    is_sliced_string_heap_object, is_thin_string_heap_object,
};
use crate::src::objects::internal_index::{InternalIndex, InternalIndexRange};
use crate::src::objects::intl_objects::IsEqualTo;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Brief, Object, print_brief};
use crate::src::objects::off_heap_hash_table::{KeyIsMatch, OffHeapHashTableBase};
use crate::src::objects::smi::Smi;
use crate::src::objects::string::{
    Call, CompareCharsEqual, ConsString, EqualityType, ExternalOneByteString, ExternalTwoByteString, FlatContent,
    InternalizedString, SeqOneByteString, SeqSubStringKey, SeqTwoByteString, SequentialStringKey,
    SharedStringAccessGuardIfNeeded, SlicedString, String, StringShape, StringWriteToFlatClosure, ThinString,
};
use crate::src::objects::string_forwarding_table::StringForwardingTable;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::visitors::{Root, RootVisitor};
use crate::src::snapshot::deserializer::StringTableInsertionKey;
use crate::src::strings::string_hasher::{
    GetRapidHash, StringHasher, TryParseArrayIndex, TryParseIntegerIndex, is_only8_bit,
};
use crate::src::utils::ostreams::OFStream;
#[cfg(feature = "dchecks")]
use crate::{src::heap::heap::Heap, src::heap::heap::HeapState, src::objects::heap_object::is_string};

// Has to be the last include (doesn't have include guards):

/// A generic key for lookups into the string table, which allows heteromorphic
/// lookup and on-demand creation of new strings.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringTableKey {
    pub vptr: *const rt::Table,
    pub raw_hash_field: u32,
    pub length: u32,
}

impl StringTableKey {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    // DCHECK_NE(0, raw_hash_field);
    pub unsafe fn raw_hash_field(this: *const Self) -> u32 { (*this).raw_hash_field }

    #[inline]
    pub unsafe fn length(this: *const Self) -> u32 { (*this).length }

    #[inline]
    pub unsafe fn is_thin_string(this: *mut Self) -> bool { false }

    #[inline]
    pub unsafe fn unwrap_thin_string(this: *mut Self) -> Tagged<InternalizedString> { unreachable!() }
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
        destroy: StringTableKey::destroy,
        delete: |p0| unsafe {
            StringTableKey::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        is_thin_string: StringTableKey::is_thin_string,
        unwrap_thin_string: StringTableKey::unwrap_thin_string,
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
    pub data: AtomicPtr<*mut StringTableData>,
    /// Write mutex is mutable so that readers of concurrently mutated values (e.g.
    /// NumberOfElements) are allowed to lock it while staying const.
    pub write_mutex: Mutex,
    pub isolate: *mut Isolate,
}

impl StringTable {
    #[inline]
    pub unsafe fn deleted_element() -> TaggedSmi { Smi::from_int(1) }
}

impl StringTableKey {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn new(raw_hash_field: u32, length: u32) -> Self {
        Self { vptr: rt::table!(STRING_TABLE_KEY_VTABLE), raw_hash_field, length }
    }

    #[inline]
    pub unsafe fn set_raw_hash_field(this: *mut Self, raw_hash_field: u32) { (*this).raw_hash_field = raw_hash_field; }

    #[inline]
    pub unsafe fn hash(this: *const Self) -> u32 {
        BitField::<u32, 2, 30, u32>::decode::<{ BIT_FIELD_MASK_2 }, { BIT_FIELD_SHIFT_2 }>((*this).raw_hash_field)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct OffHeapStringHashSet {
    pub base: OffHeapHashTableBase,
}

impl OffHeapStringHashSet {
    pub const ENTRY_SIZE: i32 = 1;

    pub const MAX_EMPTY_FACTOR: i32 = 4;

    pub const MIN_CAPACITY: i32 = 2048;

    #[inline]
    pub unsafe fn construct(this: *mut Self, capacity: i32) {
        OffHeapHashTableBase::construct(this as *mut OffHeapHashTableBase, capacity);
    }

    #[inline]
    pub unsafe fn hash(p1: PtrComprCageBase, key: TaggedObject) -> u32 {
        Name::hash(cast::<String, Object, _, Tagged<String>>(key).arrow() as *const Name)
    }

    #[inline]
    pub unsafe fn key_is_match_isolate<StringTableKey: Copy, T: Copy>(
        isolate: *mut Isolate,
        key: *mut StringTableKey,
        obj: TaggedObject,
    ) -> bool
    where
        StringTableKey: IsMatchWithString<T>,
    {
        let string = cast::<String, Object, _, Tagged<String>>(obj);
        if Name::hash(string.arrow() as *const Name) != self::StringTableKey::hash(key as *const self::StringTableKey) {
            return false;
        }
        if String::length(string.arrow()) != self::StringTableKey::length(key as *const self::StringTableKey) {
            return false;
        }
        <StringTableKey as IsMatchWithString<T>>::is_match(key, isolate, string)
    }

    #[inline]
    pub unsafe fn key_is_match<IsolateT: Copy, StringTableKey: Copy>(
        isolate: *mut IsolateT,
        key: *mut StringTableKey,
        obj: TaggedObject,
    ) -> bool
    where
        StringTableKey: IsMatch<IsolateT>,
    {
        let string = cast::<String, Object, _, Tagged<String>>(obj);
        if Name::hash(string.arrow() as *const Name) != self::StringTableKey::hash(key as *const self::StringTableKey) {
            return false;
        }
        if String::length(string.arrow()) != self::StringTableKey::length(key as *const self::StringTableKey) {
            return false;
        }
        <StringTableKey as IsMatch<IsolateT>>::is_match(key, isolate, string)
    }

    #[inline]
    pub unsafe fn get_key(this: *const Self, cage_base: PtrComprCageBase, index: InternalIndex) -> TaggedObject {
        OffHeapHashTableBase::slot(this as *const OffHeapHashTableBase, index, 0)
            .base
            .acquire_load_with_cage_base(cage_base)
    }

    #[inline]
    pub unsafe fn set_key(this: *mut Self, index: InternalIndex, key: TaggedObject) {
        rt::dcheck!(is_string(key));
        OffHeapHashTableBase::slot(this as *const OffHeapHashTableBase, index, 0).base.release_store(key);
    }

    #[inline]
    pub unsafe fn set(this: *mut Self, index: InternalIndex, key: Tagged<String>) {
        Self::set_key(this, index, TaggedObject::from_tagged_impl(key.base.base));
    }
}

pub trait IsMatch<T>: Sized {
    unsafe fn is_match(this: *mut Self, isolate: *mut T, s: Tagged<String>) -> bool;
}

pub trait IsMatchWithString<T>: Sized {
    unsafe fn is_match(this: *mut Self, isolate: *mut Isolate, string: Tagged<String>) -> bool;
}

rt::forward!(OffHeapStringHashSet as KeyIsMatch<Isolate, InternalizedStringKey, ()>: key_is_match(isolate: *mut Isolate, key: *mut InternalizedStringKey, obj: TaggedObject) -> bool = Self::key_is_match_isolate::<InternalizedStringKey, ()>);

impl<T: Copy, U: Copy> KeyIsMatch<Isolate, SeqSubStringKey<T>, U> for OffHeapStringHashSet
where
    *const u8: CompareCharsEqual<U>,
    *const u16: CompareCharsEqual<U>,
    T: GetChars<U>,
{
    #[inline(always)]
    unsafe fn key_is_match(isolate: *mut Isolate, key: *mut SeqSubStringKey<T>, obj: TaggedObject) -> bool {
        OffHeapStringHashSet::key_is_match_isolate::<SeqSubStringKey<T>, U>(isolate, key, obj)
    }
}

impl<T: Copy, U: Copy> KeyIsMatch<T, SequentialStringKey<U>, ()> for OffHeapStringHashSet
where
    String: IsEqualTo<U, T, { EqualityType::NoLengthCheck as i32 }>,
{
    #[inline(always)]
    unsafe fn key_is_match(isolate: *mut T, key: *mut SequentialStringKey<U>, obj: TaggedObject) -> bool {
        OffHeapStringHashSet::key_is_match::<T, SequentialStringKey<U>>(isolate, key, obj)
    }
}

impl<T: Copy> KeyIsMatch<T, StringTableInsertionKey, ()> for OffHeapStringHashSet
where
    StringTableInsertionKey: IsMatch<T>,
{
    #[inline(always)]
    unsafe fn key_is_match(isolate: *mut T, key: *mut StringTableInsertionKey, obj: TaggedObject) -> bool {
        OffHeapStringHashSet::key_is_match::<T, StringTableInsertionKey>(isolate, key, obj)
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
    pub unsafe fn destroy(this: *mut Self) { unique_ptr::destroy_6::<Self>(&raw mut (*this).previous_data); }
}

rt::forward!(StringTableData as Destroy: destroy(this: *mut Self) = Self::destroy);

impl StringTableData {
    #[inline]
    pub unsafe fn table(this: *mut Self) -> *mut OffHeapStringHashSet { &raw mut (*this).table }

    #[inline]
    pub unsafe fn iterate_elements(this: *mut Self, visitor: *mut RootVisitor) {
        OffHeapHashTableBase::iterate_elements(&raw mut (*this).table.base, Root::StringTable, visitor);
    }

    #[inline]
    pub unsafe fn iterate_elements_range(this: *mut Self, visitor: *mut RootVisitor, start: i32, end: i32) {
        OffHeapHashTableBase::iterate_elements_range(
            &raw mut (*this).table.base,
            Root::StringTable,
            visitor,
            start,
            end,
        );
    }

    #[inline]
    pub unsafe fn drop_previous_data(this: *mut Self) {
        unique_ptr::reset_ptr_3::<Self>(&raw mut (*this).previous_data, ptr::null_mut());
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, capacity: i32) {
        (*this).previous_data = unique_ptr::new();
        OffHeapStringHashSet::construct(&raw mut (*this).table, capacity);
    }

    pub unsafe fn operator_new(size: usize, capacity: i32) -> *mut rt::c_void {
        // Make sure the size given is the size of the Data structure.
        rt::dcheck!(size == size_of::<Self>());
        OffHeapHashTableBase::allocate(capacity)
    }

    pub unsafe fn operator_delete(table: *mut rt::c_void) { OffHeapHashTableBase::free(table); }
}

rt::forward!(StringTableData as OperatorDelete_2: operator_delete(table: *mut rt::c_void) = Self::operator_delete);

impl StringTableData {
    pub unsafe fn get_current_memory_usage(this: *const Self) -> usize {
        let mut usage: usize = size_of::<Self>().wrapping_add((*this).table.base.get_size_excluding_header());
        if (*this).previous_data.to_bool() {
            usage = usage.wrapping_add(Self::get_current_memory_usage((*this).previous_data.arrow()));
        }
        usage
    }

    pub unsafe fn make(capacity: i32) -> unique_ptr<Self, default_delete<Self>> {
        let p = Self::operator_new(size_of::<Self>(), capacity) as *mut Self;
        Self::construct(p, capacity);
        unique_ptr::with_ptr(p)
    }

    pub unsafe fn resize(
        cage_base: PtrComprCageBase,
        mut data: unique_ptr<Self, default_delete<Self>>,
        capacity: i32,
    ) -> unique_ptr<Self, default_delete<Self>> {
        let _data = rt::guard(&raw mut data);
        let p = Self::operator_new(size_of::<Self>(), capacity) as *mut Self;
        Self::construct(p, capacity);
        let mut new_data = unique_ptr::<Self, default_delete<Self>>::with_ptr(p);
        let _new_data = rt::guard(&raw mut new_data);
        OffHeapHashTableBase::rehash_into(
            &raw mut (*data.arrow()).table.base,
            cage_base,
            &raw mut (*new_data.arrow()).table,
        );
        unique_ptr::assign_move_unique_ptr_4::<Self>(&raw mut (*new_data.arrow()).previous_data, &raw mut data);
        core::mem::forget(_new_data);
        new_data
    }

    pub unsafe fn print(this: *const Self, cage_base: PtrComprCageBase) {
        rt::object!(os = OFStream::construct(*stdout.p()));
        ostream::shl(print_str(os as *mut ostream, c"StringTable {".as_ptr()), Some(endl));
        let mut range = InternalIndexRange::new((*this).table.base.capacity() as usize);
        let mut begin = InternalIndexRange::begin(&raw mut range);
        let end = InternalIndexRange::end(&raw mut range);
        while begin.ne(end) {
            let i = InternalIndex::deref(&raw mut begin);
            ostream::shl(
                print_brief(
                    print_str(
                        ostream::shl_u32(print_str(os as *mut ostream, c"  ".as_ptr()), i.as_uint32()),
                        c": ".as_ptr(),
                    ),
                    &Brief::new(OffHeapStringHashSet::get_key(&raw const (*this).table, cage_base, i).base),
                ),
                Some(endl),
            );
            InternalIndex::inc(&raw mut begin);
        }
        ostream::shl(print_str(os as *mut ostream, c"}".as_ptr()), Some(endl));
    }
}

impl StringTable {
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        (*this).data = {
            AtomicPtr::from_value(unique_ptr::release(
                &mut rt::scoped(StringTableData::make(OffHeapStringHashSet::MIN_CAPACITY)).0,
            ))
        };
        Mutex::construct(&raw mut (*this).write_mutex);
        (*this).isolate = isolate;
        // DCHECK_EQ(empty_element(), OffHeapStringHashSet::empty_element());
        // DCHECK_EQ(deleted_element(), OffHeapStringHashSet::deleted_element());
    }
}

rt::forward!(StringTable as ConstructWithIsolate<Isolate>: construct(this: *mut Self, isolate: *mut Isolate) = Self::construct);

impl StringTable {
    pub unsafe fn destroy(this: *mut Self) {
        let p = __atomic_base::to_value(&raw const (*this).data.base);
        if !p.is_null() {
            StringTableData::destroy(p);
            StringTableData::operator_delete(p as *mut rt::c_void);
        }
        Mutex::destroy(&raw mut (*this).write_mutex);
    }
}

rt::forward!(StringTable as Dtor<(), (), (), 0, 0, 0>: dtor(this: *mut Self) = Self::destroy);

impl StringTable {
    pub unsafe fn capacity(this: *const Self) -> i32 {
        (*StringTableData::table(
            __atomic_base::<*mut StringTableData, __cxx_atomic_base_impl<*mut StringTableData>>::load(
                &raw const (*this).data.base,
                MEMORY_ORDER_ACQUIRE,
            ),
        ))
        .base
        .capacity()
    }

    pub unsafe fn number_of_elements(this: *const Self) -> i32 {
        let _table_write_guard = rt::scoped(MutexGuard::new(&raw mut (*(this as *mut Self)).write_mutex));
        (*StringTableData::table(
            __atomic_base::<*mut StringTableData, __cxx_atomic_base_impl<*mut StringTableData>>::load(
                &raw const (*this).data.base,
                MEMORY_ORDER_RELAXED,
            ),
        ))
        .base
        .number_of_elements()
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
    /// MakeThin to ensure unique ownership of the resource), and thus would break
    /// equality checks in case of hash collisions.
    pub internalized_string: MaybeDirectHandle<InternalizedString>,
    pub maybe_internalized_map: MaybeDirectHandle<Map>,
    pub encoding: InternalizedStringKeyEncoding,
}

impl InternalizedStringKey {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { StringTableKey::destroy(this as *mut StringTableKey); }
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
            base: StringTableKey::new(hash, String::length(string.arrow().arrow().arrow())),
            string,
            internalized_string: MaybeDirectHandle::new(),
            maybe_internalized_map: MaybeDirectHandle::new(),
            encoding,
        };
        this.base.vptr = rt::table!(INTERNALIZED_STRING_KEY_VTABLE);
        rt::dcheck!(0 != StringTableKey::length(&raw mut this as *const StringTableKey));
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
    pub unsafe fn is_match(this: *mut Self, isolate: *mut Isolate, string: Tagged<String>) -> bool {
        String::slow_equals_non_thin_same_length(
            (*this).string.arrow().arrow().arrow(),
            StringTableKey::length(this as *const StringTableKey),
            string,
        )
    }

    #[inline]
    pub unsafe fn prepare_for_insertion(this: *mut Self, isolate: *mut Isolate) {
        let known_one_byte_content = Self::is_one_byte(this, isolate);
        let strategy = Factory::compute_internalization_strategy_for_string(
            Isolate::factory(isolate),
            (*this).string,
            &raw mut (*this).maybe_internalized_map,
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
                (*this).internalized_string = MaybeDirectHandle::from_direct_handle(cast::<
                    InternalizedString,
                    String,
                    _,
                    DirectHandle<InternalizedString>,
                >((*this).string));
                return;
            }
        }
        // Copying the string here is always threadsafe, as no instance type
        // requiring a copy can transition any further.
        let shape = StringShape::new((*this).string.deref());
        // External strings get special treatment, to avoid copying their
        // contents as long as they are not uncached, the string table is not
        // shared, and we are not executing an API interrupt (where MakeThin is
        // skipped).
        // If the string table is shared, another thread could lookup a string with
        // the same content before this thread completes MakeThin (which sets the
        // resource), resulting in a string table hit returning the string we just
        // created that is not correctly initialized.
        let can_move_resource = !FlagValues::SHARED_STRING_TABLE.to_value()
            && !shape.is_uncached_external()
            && !Isolate::is_executing_api_interrupt(isolate);
        if can_move_resource && shape.is_external_one_byte() {
            // Shared external strings are always in-place internalizable.
            // If this assumption is invalidated in the future, make sure that we
            // fully initialize (copy contents) for shared external strings, as the
            // original string is not transitioned to a ThinString (setting the
            // resource) immediately.
            rt::dcheck!(!shape.is_shared());
            (*this).internalized_string =
                MaybeDirectHandle::from_direct_handle(Factory::internalize_external_string::<ExternalOneByteString>(
                    Isolate::factory(isolate),
                    (*this).string,
                ));
        } else if can_move_resource && shape.is_external_two_byte() && !known_one_byte_content {
            // Shared external strings are always in-place internalizable.
            // If this assumption is invalidated in the future, make sure that we
            // fully initialize (copy contents) for shared external strings, as the
            // original string is not transitioned to a ThinString (setting the
            // resource) immediately.
            // External two-byte strings whose content fits in one byte fall through
            // to new_internalized_string_impl below, which allocates a SeqOneByteString.
            // The original external resource stays alive on the source string until
            // it is migrated by MakeThin.
            rt::dcheck!(!shape.is_shared());
            (*this).internalized_string =
                MaybeDirectHandle::from_direct_handle(Factory::internalize_external_string::<ExternalTwoByteString>(
                    Isolate::factory(isolate),
                    (*this).string,
                ));
        } else {
            // Otherwise allocate a new internalized string.
            (*this).internalized_string = MaybeDirectHandle::from_direct_handle(Factory::new_internalized_string_impl(
                Isolate::factory(isolate),
                (*this).string,
                StringTableKey::length(this as *const StringTableKey) as i32,
                StringTableKey::raw_hash_field(this as *const StringTableKey),
                known_one_byte_content,
            ));
        }
    }

    #[inline]
    pub unsafe fn get_handle_for_insertion(this: *mut Self, isolate: *mut Isolate) -> DirectHandle<InternalizedString> {
        let mut internalized_map = DirectHandle::<Map>::new();
        // When preparing the string, the strategy was to in-place migrate it.
        if (*this).maybe_internalized_map.to_handle(&raw mut internalized_map) {
            // It is always safe to overwrite the map. The only transition possible
            // is another thread migrated the string to internalized already.
            // Migrations to thin are impossible, as we only call this method on table
            // misses inside the critical section.
            HeapObject::set_map_safe_transition_no_write_barrier(
                (*this).string.arrow().arrow().arrow() as *mut HeapObject,
                isolate,
                internalized_map.deref(),
            );
            return cast::<InternalizedString, String, _, _>((*this).string);
        }
        // We prepared an internalized copy for the string or the string was already
        // internalized.
        // In theory we could have created a copy of a SeqString in young generation
        // that has been promoted to old space by now. In that case we could
        // in-place migrate the original string instead of internalizing the copy
        // and migrating the original string to a ThinString. This scenario doesn't
        // seem to be common enough to justify re-computing the strategy here.
        (*this).internalized_string.to_handle_checked()
    }

    #[inline]
    pub unsafe fn is_thin_string(this: *mut Self) -> bool {
        is_2::<ThinString, _, _, CastTraitsThinString, _>((*this).string.deref())
    }

    #[inline]
    pub unsafe fn unwrap_thin_string(this: *mut Self) -> Tagged<InternalizedString> {
        ThinString::actual(cast::<ThinString, String, _, Tagged<ThinString>>((*this).string.deref()).arrow())
    }

    #[inline]
    pub unsafe fn is_one_byte(this: *mut Self, isolate: *mut Isolate) -> bool {
        match (*this).encoding {
            InternalizedStringKeyEncoding::OneByte => true,
            InternalizedStringKeyEncoding::TwoByte => false,
            InternalizedStringKeyEncoding::Unknown => {
                if String::is_one_byte_representation((*this).string.arrow().arrow().arrow())
                    || Name::is_integer_index(StringTableKey::raw_hash_field(this as *const StringTableKey))
                {
                    (*this).encoding = InternalizedStringKeyEncoding::OneByte;
                    return true;
                }
                let no_gc = DisallowGarbageCollection::new();
                rt::scoped!(
                    SharedStringAccessGuardIfNeeded,
                    access_guard = SharedStringAccessGuardIfNeeded::with_isolate(isolate)
                );
                let mut flat = rt::room!(FlatContent);
                String::get_flat_content_with_access_guard(
                    &raw mut flat,
                    (*this).string.arrow().arrow().arrow(),
                    &raw const no_gc,
                    &raw const access_guard,
                );
                // DCHECK(flat.is_flat());
                let is_one_byte = FlatContent::is_one_byte(&raw const flat)
                    || is_only8_bit(
                        FlatContent::to_uc16_vector(&raw const flat).begin(),
                        StringTableKey::length(this as *const StringTableKey),
                    );
                (*this).encoding = if is_one_byte {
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
            destroy: InternalizedStringKey::destroy,
            delete: |p0| unsafe {
                InternalizedStringKey::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            is_thin_string: InternalizedStringKey::is_thin_string,
            unwrap_thin_string: InternalizedStringKey::unwrap_thin_string,
        },
    },));

rt::forward!(InternalizedStringKey as IsMatchWithString<()>: is_match(this: *mut Self, isolate: *mut Isolate, string: Tagged<String>) -> bool = Self::is_match);

pub unsafe fn set_internalized_reference(
    isolate: *mut Isolate,
    string: Tagged<String>,
    internalized: Tagged<InternalizedString>,
) {
    rt::dcheck!(!is_thin_string_heap_object(string.base));
    rt::dcheck!(!is_internalized_string_heap_object(string.base));
    rt::dcheck!(is_internalized_string_heap_object(internalized.base));
    // DCHECK(!internalized->HasInternalizedForwardingIndex(ACQUIRE_LOAD));
    if String::is_shared(string.arrow()) || FlagValues::ALWAYS_USE_STRING_FORWARDING_TABLE.to_value() {
        if !FlagValues::SHARED_STRING_TABLE.to_value() {
            // Shared Strings without a shared string table can't transition
            // to a ThinString. We do nothing here.
            return;
        }
        let mut field = Name::raw_hash_field_with_acquire_load_tag(string.arrow() as *const Name, ACQUIRE_LOAD);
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
            StringForwardingTable::update_forward_string(
                Isolate::string_forwarding_table(isolate),
                forwarding_index,
                internalized,
            );
            // Update the forwarding index type to include internalized.
            field = <BitField<bool, 2, 1>>::update::<{ <BitField<bool, 2, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_2 }, 0>(
                field, true,
            );
            Name::set_raw_hash_field_with_release_store_tag(string.arrow() as *mut Name, field, RELEASE_STORE);
        } else {
            let forwarding_index = StringForwardingTable::add_forward_string(
                Isolate::string_forwarding_table(isolate),
                string,
                internalized,
            );
            Name::set_raw_hash_field_with_release_store_tag(
                string.arrow() as *mut Name,
                Name::create_internalized_forwarding_index(forwarding_index as u32),
                RELEASE_STORE,
            );
        }
    } else if !Isolate::is_executing_api_interrupt(isolate) {
        // Skip transitioning strings to ThinStrings during API interrupts. MakeThin
        // shrinks SeqStrings in-place and releases ExternalString resources, which
        // would invalidate cached string_prepare_for_get_code_unit pointers in compiled
        // Wasm loops.
        // DCHECK(!string->HasForwardingIndex(ACQUIRE_LOAD));
        String::make_thin_isolate(string.arrow(), isolate, internalized);
    }
}

impl StringTable {
    /// Find string in the string table. If it is not there yet, it is
    /// added. The return value is the string found.
    pub unsafe fn lookup_string(
        this: *mut Self,
        isolate: *mut Isolate,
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
        let mut result = DirectHandle::<InternalizedString>::new();
        let flat_string = DirectHandle::from_handle(String::flatten_isolate::<_, Handle<ConsString>>(
            isolate,
            indirect_handle_with_isolate(string, isolate),
            AllocationType::Young,
        ));
        if !try_cast_direct_handle_2::<_, _, CastTraitsInternalizedString>(flat_string, &raw mut result) {
            let mut raw_hash_field = Name::raw_hash_field_with_acquire_load_tag(
                flat_string.arrow().arrow().arrow() as *const Name,
                ACQUIRE_LOAD,
            );
            if Name::is_internalized_forwarding_index(raw_hash_field) {
                let index =
                    BitField::<u32, 4, 28, u32>::decode::<{ BIT_FIELD_MASK_4 }, { BIT_FIELD_SHIFT_4 }>(raw_hash_field)
                        as i32;
                result = direct_handle_tagged::<InternalizedString, Tagged<InternalizedString>>(
                    StringForwardingTable::get_forward_string(
                        Isolate::string_forwarding_table(isolate),
                        PtrComprCageBase::from_isolate(isolate),
                        index,
                    ),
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
                    let mut one_byte_content = optional::<bool>::new_bool();
                    raw_hash_field = Name::ensure_raw_hash_with_out_one_byte_content(
                        flat_string.arrow().arrow().arrow() as *mut Name,
                        &raw mut one_byte_content,
                    );
                    if one_byte_content.base.base.base.base.base.has_value() {
                        encoding = if *optional::deref_mut(&raw mut one_byte_content) {
                            InternalizedStringKeyEncoding::OneByte
                        } else {
                            InternalizedStringKeyEncoding::TwoByte
                        };
                    }
                }
                let mut key = InternalizedStringKey::new(flat_string, raw_hash_field, encoding);
                result = Self::lookup_key_internalized_string_key(this, isolate, &raw mut key);
            }
        }
        if string.deref().base.base.ne(result.deref().base.base) && !is_thin_string_heap_object(string.deref().base) {
            set_internalized_reference(isolate, string.deref(), result.deref());
        }
        result
    }

    /// Returns true if the string is already in the string table.
    pub unsafe fn has_string(this: *mut Self, isolate: *mut Isolate, string: DirectHandle<String>) -> bool {
        let mut result = DirectHandle::<InternalizedString>::new();
        let flat_string = DirectHandle::from_handle(String::flatten_isolate::<_, Handle<ConsString>>(
            isolate,
            indirect_handle_with_isolate(string, isolate),
            AllocationType::Young,
        ));
        if try_cast_direct_handle_2::<_, _, CastTraitsInternalizedString>(flat_string, &raw mut result) {
            return true;
        }
        let mut raw_hash_field = Name::raw_hash_field_with_acquire_load_tag(
            flat_string.arrow().arrow().arrow() as *const Name,
            ACQUIRE_LOAD,
        );
        if Name::is_internalized_forwarding_index(raw_hash_field) {
            return true;
        }
        if !Name::is_hash_field_computed(raw_hash_field) {
            raw_hash_field = Name::ensure_raw_hash(flat_string.arrow().arrow().arrow() as *mut Name);
        }
        let mut key = InternalizedStringKey::new(flat_string, raw_hash_field, InternalizedStringKeyEncoding::Unknown);
        Self::try_lookup_key::<InternalizedStringKey, Isolate, ()>(this, isolate, &raw mut key)
            .base
            .base
            .base
            .base
            .base
            .has_value()
    }

    /// Try to find a string in the string table using the given key, without
    /// inserting it if not found. This is a lock-free, read-only probe.
    pub unsafe fn try_lookup_key<StringTableKey: Copy, IsolateT: Copy, T: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        key: *mut StringTableKey,
    ) -> optional<DirectHandle<InternalizedString>>
    where
        PtrComprCageBase: off_heap_hash_table::New<IsolateT>,
        OffHeapStringHashSet: KeyIsMatch<IsolateT, StringTableKey, T>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
    {
        // See LookupKey for the concurrency safety argument.
        let current_data = __atomic_base::load(&raw const (*this).data.base, MEMORY_ORDER_ACQUIRE);
        let current_table = StringTableData::table(current_data);
        let entry = OffHeapHashTableBase::find_entry::<_, _, T>(
            current_table as *const OffHeapHashTableBase,
            isolate,
            key,
            self::StringTableKey::hash(key as *const self::StringTableKey),
        );
        if entry.is_not_found() {
            return optional::from_nullopt_t(NULLOPT);
        }
        optional::from_value(
            <Tagged<InternalizedString> as ast::DirectHandle<IsolateT, InternalizedString>>::direct_handle(
                cast::<InternalizedString, Object, _, Tagged<InternalizedString>>(OffHeapStringHashSet::get_key(
                    current_table,
                    <PtrComprCageBase as off_heap_hash_table::New<IsolateT>>::new(isolate),
                    entry,
                )),
                isolate,
            ),
        )
    }

    /// Find string in the string table, using the given key. If the string is not
    /// there yet, it is created (by the key) and added. The return value is the
    /// string found.
    pub unsafe fn lookup_key_seq_sub_string_key<T: Copy, U: Copy>(
        this: *mut Self,
        isolate: *mut Isolate,
        key: *mut SeqSubStringKey<T>,
    ) -> DirectHandle<InternalizedString>
    where
        *const u8: CompareCharsEqual<U>,
        *const u16: CompareCharsEqual<U>,
        T: GetChars<U>,
        SeqSubStringKey<T>: PrepareForInsertion,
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
        let mut result = Self::try_lookup_key::<SeqSubStringKey<T>, Isolate, U>(this, isolate, key);
        if result.to_bool() {
            // DCHECK_IMPLIES(v8_flags.shared_string_table, HeapLayout::in_any_shared_space(*result.value()));
            return *optional::value_mut(&raw mut result);
        }
        // No entry found, so adding new string.
        <SeqSubStringKey<T> as PrepareForInsertion>::prepare_for_insertion(key, isolate);
        {
            let _table_write_guard = rt::scoped(MutexGuard::new(&raw mut (*this).write_mutex));
            let data = Self::ensure_capacity(this, PtrComprCageBase::from_isolate(isolate), 1);
            let table = StringTableData::table(data);
            // Don't allow allocations anymore until the string is internalized.
            // Allocations above could have turned key into a ThinString in case of
            // SharedHeap with SharedStrings. If so, we can simply deref it here to find
            // the internalized string. Otherwise it's not a ThinString and we can
            // continue inserting.
            if StringTableKey::is_thin_string(key as *mut StringTableKey) {
                return direct_handle_tagged::<InternalizedString, Tagged<InternalizedString>>(
                    StringTableKey::unwrap_thin_string(key as *mut StringTableKey),
                    isolate,
                );
            }
            // Check one last time if the key is present in the table, in case it was
            // added after the check.
            let entry = OffHeapHashTableBase::find_entry_or_insertion_entry::<_, _, U>(
                table as *const OffHeapHashTableBase,
                isolate,
                key,
                StringTableKey::hash(key as *const StringTableKey),
            );
            let element = OffHeapStringHashSet::get_key(table, PtrComprCageBase::from_isolate(isolate), entry);
            if element.base.eq(OffHeapHashTableBase::empty_element().base) {
                // This entry is empty, so write it and register that we added an
                // element.
                let new_string = SeqSubStringKey::get_handle_for_insertion(key, (*this).isolate);
                // DCHECK_IMPLIES(v8_flags.shared_string_table, new_string->is_shared());
                OffHeapHashTableBase::add_at_internalized_string(
                    table as *mut OffHeapHashTableBase,
                    PtrComprCageBase::from_isolate(isolate),
                    entry,
                    new_string.deref(),
                );
                new_string
            } else if element.base.eq(OffHeapHashTableBase::deleted_element().base) {
                // This entry was deleted, so overwrite it and register that we
                // overwrote a deleted element.
                let new_string = SeqSubStringKey::get_handle_for_insertion(key, (*this).isolate);
                // DCHECK_IMPLIES(v8_flags.shared_string_table, new_string->is_shared());
                OffHeapHashTableBase::overwrite_deleted_at(
                    table as *mut OffHeapHashTableBase,
                    PtrComprCageBase::from_isolate(isolate),
                    entry,
                    new_string.deref(),
                );
                new_string
            } else {
                // Return the existing string as a handle.
                direct_handle_tagged::<InternalizedString, Tagged<InternalizedString>>(
                    cast::<InternalizedString, Object, _, Tagged<InternalizedString>>(element),
                    isolate,
                )
            }
        }
    }

    pub unsafe fn lookup_key<IsolateT: Copy, T: Copy, U: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        key: *mut SequentialStringKey<T>,
    ) -> DirectHandle<InternalizedString>
    where
        PtrComprCageBase: off_heap_hash_table::New<IsolateT>,
        String: IsEqualTo<T, IsolateT, { EqualityType::NoLengthCheck as i32 }>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
        SequentialStringKey<T>: PrepareForInsertion_2<IsolateT, U>,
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
        let mut result = Self::try_lookup_key::<SequentialStringKey<T>, IsolateT, ()>(this, isolate, key);
        if result.to_bool() {
            // DCHECK_IMPLIES(v8_flags.shared_string_table, HeapLayout::in_any_shared_space(*result.value()));
            return *optional::value_mut(&raw mut result);
        }
        // No entry found, so adding new string.
        <SequentialStringKey<T> as PrepareForInsertion_2<IsolateT, U>>::prepare_for_insertion(key, isolate);
        {
            let _table_write_guard = rt::scoped(MutexGuard::new(&raw mut (*this).write_mutex));
            let data =
                Self::ensure_capacity(this, <PtrComprCageBase as off_heap_hash_table::New<IsolateT>>::new(isolate), 1);
            let table = StringTableData::table(data);
            // Don't allow allocations anymore until the string is internalized.
            // Allocations above could have turned key into a ThinString in case of
            // SharedHeap with SharedStrings. If so, we can simply deref it here to find
            // the internalized string. Otherwise it's not a ThinString and we can
            // continue inserting.
            if StringTableKey::is_thin_string(key as *mut StringTableKey) {
                return <Tagged<InternalizedString> as ast::DirectHandle<IsolateT, InternalizedString>>::direct_handle(
                    StringTableKey::unwrap_thin_string(key as *mut StringTableKey),
                    isolate,
                );
            }
            // Check one last time if the key is present in the table, in case it was
            // added after the check.
            let entry = OffHeapHashTableBase::find_entry_or_insertion_entry(
                table as *const OffHeapHashTableBase,
                isolate,
                key,
                StringTableKey::hash(key as *const StringTableKey),
            );
            let element = OffHeapStringHashSet::get_key(
                table,
                <PtrComprCageBase as off_heap_hash_table::New<IsolateT>>::new(isolate),
                entry,
            );
            if element.base.eq(OffHeapHashTableBase::empty_element().base) {
                // This entry is empty, so write it and register that we added an
                // element.
                let new_string = SequentialStringKey::get_handle_for_insertion(key, (*this).isolate);
                // DCHECK_IMPLIES(v8_flags.shared_string_table, new_string->is_shared());
                OffHeapHashTableBase::add_at_internalized_string(
                    table as *mut OffHeapHashTableBase,
                    <PtrComprCageBase as off_heap_hash_table::New<IsolateT>>::new(isolate),
                    entry,
                    new_string.deref(),
                );
                new_string
            } else if element.base.eq(OffHeapHashTableBase::deleted_element().base) {
                // This entry was deleted, so overwrite it and register that we
                // overwrote a deleted element.
                let new_string = SequentialStringKey::get_handle_for_insertion(key, (*this).isolate);
                // DCHECK_IMPLIES(v8_flags.shared_string_table, new_string->is_shared());
                OffHeapHashTableBase::overwrite_deleted_at(
                    table as *mut OffHeapHashTableBase,
                    <PtrComprCageBase as off_heap_hash_table::New<IsolateT>>::new(isolate),
                    entry,
                    new_string.deref(),
                );
                new_string
            } else {
                // Return the existing string as a handle.
                <Tagged<InternalizedString> as ast::DirectHandle<IsolateT, InternalizedString>>::direct_handle(
                    cast::<InternalizedString, Object, _, Tagged<InternalizedString>>(element),
                    isolate,
                )
            }
        }
    }

    pub unsafe fn lookup_key_string_table_insertion_key<IsolateT: Copy>(
        this: *mut Self,
        isolate: *mut IsolateT,
        key: *mut StringTableInsertionKey,
    ) -> DirectHandle<InternalizedString>
    where
        PtrComprCageBase: off_heap_hash_table::New<IsolateT>,
        StringTableInsertionKey: IsMatch<IsolateT>,
        Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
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
        let mut result = Self::try_lookup_key::<StringTableInsertionKey, IsolateT, ()>(this, isolate, key);
        if result.to_bool() {
            // DCHECK_IMPLIES(v8_flags.shared_string_table, HeapLayout::in_any_shared_space(*result.value()));
            return *optional::value_mut(&raw mut result);
        }
        // No entry found, so adding new string.
        {
            let _table_write_guard = rt::scoped(MutexGuard::new(&raw mut (*this).write_mutex));
            let data =
                Self::ensure_capacity(this, <PtrComprCageBase as off_heap_hash_table::New<IsolateT>>::new(isolate), 1);
            let table = StringTableData::table(data);
            // Don't allow allocations anymore until the string is internalized.
            // Allocations above could have turned key into a ThinString in case of
            // SharedHeap with SharedStrings. If so, we can simply deref it here to find
            // the internalized string. Otherwise it's not a ThinString and we can
            // continue inserting.
            if StringTableKey::is_thin_string(key as *mut StringTableKey) {
                return <Tagged<InternalizedString> as ast::DirectHandle<IsolateT, InternalizedString>>::direct_handle(
                    StringTableKey::unwrap_thin_string(key as *mut StringTableKey),
                    isolate,
                );
            }
            // Check one last time if the key is present in the table, in case it was
            // added after the check.
            let entry = OffHeapHashTableBase::find_entry_or_insertion_entry(
                table as *const OffHeapHashTableBase,
                isolate,
                key,
                StringTableKey::hash(key as *const StringTableKey),
            );
            let element = OffHeapStringHashSet::get_key(
                table,
                <PtrComprCageBase as off_heap_hash_table::New<IsolateT>>::new(isolate),
                entry,
            );
            if element.base.eq(OffHeapHashTableBase::empty_element().base) {
                // This entry is empty, so write it and register that we added an
                // element.
                let new_string = StringTableInsertionKey::get_handle_for_insertion(key, (*this).isolate);
                // DCHECK_IMPLIES(v8_flags.shared_string_table, new_string->is_shared());
                OffHeapHashTableBase::add_at_internalized_string(
                    table as *mut OffHeapHashTableBase,
                    <PtrComprCageBase as off_heap_hash_table::New<IsolateT>>::new(isolate),
                    entry,
                    new_string.deref(),
                );
                new_string
            } else if element.base.eq(OffHeapHashTableBase::deleted_element().base) {
                // This entry was deleted, so overwrite it and register that we
                // overwrote a deleted element.
                let new_string = StringTableInsertionKey::get_handle_for_insertion(key, (*this).isolate);
                // DCHECK_IMPLIES(v8_flags.shared_string_table, new_string->is_shared());
                OffHeapHashTableBase::overwrite_deleted_at(
                    table as *mut OffHeapHashTableBase,
                    <PtrComprCageBase as off_heap_hash_table::New<IsolateT>>::new(isolate),
                    entry,
                    new_string.deref(),
                );
                new_string
            } else {
                // Return the existing string as a handle.
                <Tagged<InternalizedString> as ast::DirectHandle<IsolateT, InternalizedString>>::direct_handle(
                    cast::<InternalizedString, Object, _, Tagged<InternalizedString>>(element),
                    isolate,
                )
            }
        }
    }
}

pub trait PrepareForInsertion_2<IsolateT, T>: Sized {
    unsafe fn prepare_for_insertion(this: *mut Self, isolate: *mut IsolateT);
}

pub trait PrepareForInsertion: Sized {
    unsafe fn prepare_for_insertion(this: *mut Self, isolate: *mut Isolate);
}

impl StringTable {
    pub unsafe fn lookup_key_internalized_string_key(
        this: *mut Self,
        isolate: *mut Isolate,
        key: *mut InternalizedStringKey,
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
        let mut result = Self::try_lookup_key::<InternalizedStringKey, Isolate, ()>(this, isolate, key);
        if result.to_bool() {
            // DCHECK_IMPLIES(v8_flags.shared_string_table, HeapLayout::in_any_shared_space(*result.value()));
            return *optional::value_mut(&raw mut result);
        }
        // No entry found, so adding new string.
        InternalizedStringKey::prepare_for_insertion(key, isolate);
        {
            let _table_write_guard = rt::scoped(MutexGuard::new(&raw mut (*this).write_mutex));
            let data = Self::ensure_capacity(this, PtrComprCageBase::from_isolate(isolate), 1);
            let table = StringTableData::table(data);
            // Don't allow allocations anymore until the string is internalized.
            // Allocations above could have turned key into a ThinString in case of
            // SharedHeap with SharedStrings. If so, we can simply deref it here to find
            // the internalized string. Otherwise it's not a ThinString and we can
            // continue inserting.
            if InternalizedStringKey::is_thin_string(key) {
                return direct_handle_tagged::<InternalizedString, Tagged<InternalizedString>>(
                    InternalizedStringKey::unwrap_thin_string(key),
                    isolate,
                );
            }
            // Check one last time if the key is present in the table, in case it was
            // added after the check.
            let entry = OffHeapHashTableBase::find_entry_or_insertion_entry(
                table as *const OffHeapHashTableBase,
                isolate,
                key,
                StringTableKey::hash(key as *const StringTableKey),
            );
            let element = OffHeapStringHashSet::get_key(table, PtrComprCageBase::from_isolate(isolate), entry);
            if element.base.eq(OffHeapHashTableBase::empty_element().base) {
                // This entry is empty, so write it and register that we added an
                // element.
                let new_string = InternalizedStringKey::get_handle_for_insertion(key, (*this).isolate);
                // DCHECK_IMPLIES(v8_flags.shared_string_table, new_string->is_shared());
                OffHeapHashTableBase::add_at_internalized_string(
                    table as *mut OffHeapHashTableBase,
                    PtrComprCageBase::from_isolate(isolate),
                    entry,
                    new_string.deref(),
                );
                new_string
            } else if element.base.eq(OffHeapHashTableBase::deleted_element().base) {
                // This entry was deleted, so overwrite it and register that we
                // overwrote a deleted element.
                let new_string = InternalizedStringKey::get_handle_for_insertion(key, (*this).isolate);
                // DCHECK_IMPLIES(v8_flags.shared_string_table, new_string->is_shared());
                OffHeapHashTableBase::overwrite_deleted_at(
                    table as *mut OffHeapHashTableBase,
                    PtrComprCageBase::from_isolate(isolate),
                    entry,
                    new_string.deref(),
                );
                new_string
            } else {
                // Return the existing string as a handle.
                direct_handle_tagged::<InternalizedString, Tagged<InternalizedString>>(
                    cast::<InternalizedString, Object, _, Tagged<InternalizedString>>(element),
                    isolate,
                )
            }
        }
    }
}

impl<T: Copy, U: Copy> LookupKey<Isolate, SeqSubStringKey<T>, U> for StringTable
where
    *const u8: CompareCharsEqual<U>,
    *const u16: CompareCharsEqual<U>,
    T: GetChars<U>,
    SeqSubStringKey<T>: PrepareForInsertion,
{
    #[inline(always)]
    unsafe fn lookup_key(
        this: *mut Self,
        isolate: *mut Isolate,
        key: *mut SeqSubStringKey<T>,
    ) -> DirectHandle<InternalizedString> {
        StringTable::lookup_key_seq_sub_string_key::<T, U>(this, isolate, key)
    }
}

impl<IsolateT: Copy, T: Copy, U: Copy> LookupKey<IsolateT, SequentialStringKey<T>, U> for StringTable
where
    PtrComprCageBase: off_heap_hash_table::New<IsolateT>,
    String: IsEqualTo<T, IsolateT, { EqualityType::NoLengthCheck as i32 }>,
    Tagged<InternalizedString>: ast::DirectHandle<IsolateT, InternalizedString>,
    SequentialStringKey<T>: PrepareForInsertion_2<IsolateT, U>,
{
    #[inline(always)]
    unsafe fn lookup_key(
        this: *mut Self,
        isolate: *mut IsolateT,
        key: *mut SequentialStringKey<T>,
    ) -> DirectHandle<InternalizedString> {
        StringTable::lookup_key::<IsolateT, T, U>(this, isolate, key)
    }
}

impl StringTable {
    pub unsafe fn ensure_capacity(
        this: *mut Self,
        cage_base: PtrComprCageBase,
        additional_elements: i32,
    ) -> *mut StringTableData {
        // This call is only allowed while the write mutex is held.
        // This load can be relaxed as the table pointer can only be modified while
        // the lock is held.
        let mut data = __atomic_base::load(&raw const (*this).data.base, MEMORY_ORDER_RELAXED);
        let mut new_capacity: i32 = 0;
        if OffHeapHashTableBase::should_resize_to_add(
            StringTableData::table(data) as *mut OffHeapHashTableBase,
            additional_elements,
            &raw mut new_capacity,
        ) {
            rt::scoped!(unique_ptr<StringTableData, default_delete<StringTableData>>, new_data = StringTableData::resize(cage_base, unique_ptr::with_ptr(data), new_capacity));
            // `new_data` is the new owner of `data`.
            // DCHECK_EQ(new_data->PreviousData(), data);
            // Release-store the new data pointer as `data`, so that it can be
            // acquire-loaded by other threads. This string table becomes the owner of
            // the pointer.
            data = unique_ptr::release(&raw mut new_data);
            __atomic_base::store(&raw mut (*this).data.base, data, MEMORY_ORDER_RELEASE);
        }
        data
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CharBuffer<Char> {
    pub inlined: [Char; INLINED_BUFFER_SIZE],
    pub outofline: UniquePtrArray_2<[Char; 0], *mut Char>,
}

impl<Char: Copy> CharBuffer<Char> {
    #[inline]
    pub unsafe fn construct(this: *mut Self) { (*this).outofline = UniquePtrArray_2::<[Char; 0], *mut Char>::new(); }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UniquePtrArray_2::destroy(&raw mut (*this).outofline); }

    #[inline]
    pub unsafe fn reset(this: *mut Self, length: usize) -> span<Char>
    where
        UniquePtrArray_2<[Char; 0], *mut Char>: rt::Destroy,
    {
        if length >= INLINED_BUFFER_SIZE {
            UniquePtrArray_2::assign_move(
                &raw mut (*this).outofline,
                &mut rt::scoped(make_unique_with_n::<Char>(length)).0,
            );
            return <span<Char>>::with_first((*this).outofline.get(), length);
        }
        <span<Char>>::with_first(&raw mut (*this).inlined as *mut Char, length)
    }
}

pub const INLINED_BUFFER_SIZE: usize = 256;

impl<Char: Copy> rt::Destroy for CharBuffer<Char> {
    #[inline(always)]
    unsafe fn destroy(this: *mut CharBuffer<Char>) { CharBuffer::destroy(this) }
}

/// Copies `sink.size()` characters of the direct string `str`, whose shape is
/// `shape`, into `sink`.
#[inline(always)]
pub unsafe fn copy_direct_string_chars<Char: Copy>(
    sink: span<Char>,
    str_: Tagged<String>,
    shape: StringShape,
    no_gc: DisallowGarbageCollection,
    access_guard: *const SharedStringAccessGuardIfNeeded,
) where
    *mut Char: CopyChars<u8> + CopyChars<u16>,
{
    // Even if `sizeof(Char) == 1`, we must check `shape.is_one_byte()` here
    // because in-sandbox corruption can attach a two-byte child to a one-byte
    // ConsString, and calling `get_direct_string_chars<uint8_t>` on a two-byte
    // ExternalString would cause type confusion on the ExternalStringResource.
    if shape.is_one_byte() {
        <*mut Char as CopyChars<u8>>::copy_chars(
            sink.data(),
            String::get_direct_string_chars_string_shape::<u8, ExternalOneByteString, SeqOneByteString>(
                str_.arrow(),
                shape,
                no_gc,
                access_guard,
            ),
            sink.size(),
        );
    } else {
        <*mut Char as CopyChars<u16>>::copy_chars(
            sink.data(),
            String::get_direct_string_chars_string_shape::<u16, ExternalTwoByteString, SeqTwoByteString>(
                str_.arrow(),
                shape,
                no_gc,
                access_guard,
            ),
            sink.size(),
        );
    }
}

#[inline(always)]
pub unsafe fn try_copy_cons_string_direct<Char: Copy>(
    cons: Tagged<ConsString>,
    sink: span<Char>,
    no_gc: *const DisallowGarbageCollection,
    access_guard: *const SharedStringAccessGuardIfNeeded,
) -> bool
where
    *mut Char: CopyChars<u8> + CopyChars<u16>,
{
    let first = ConsString::first(cons.arrow());
    let second = ConsString::second(cons.arrow());
    let first_shape = StringShape::new(first);
    let second_shape = StringShape::new(second);
    if !first_shape.is_direct() || !second_shape.is_direct() {
        return false;
    }
    let first_length = String::length(first.arrow());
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
    unsafe fn new(raw_hash_field: i32, chars: ConstVector<Char>, convert: bool) -> Self;
}

impl StringTableData {
    /// Helper method for StringTable::try_string_to_index_or_lookup_existing.
    pub unsafe fn try_string_to_index_or_lookup_existing<Char: Copy, T: Copy, U: Copy>(
        isolate: *mut Isolate,
        string: Tagged<String>,
        source: Tagged<String>,
        start: usize,
    ) -> usize
    where
        UniquePtrArray_2<[Char; 0], *mut Char>: rt::Destroy,
        *mut Char: CopyChars<u8> + CopyChars<u16>,
        StringWriteToFlatClosure<Char>: Call,
        T: json_stringifier::GetChars<Char>,
        U: string::GetChars<Char>,
        *const Char: TryParseArrayIndex + TryParseIntegerIndex + GetRapidHash,
        SequentialStringKey<Char>: New<Char>,
        *const u8: CompareCharsEqual<Char>,
        *const u16: CompareCharsEqual<Char>,
    {
        // TODO(leszeks): This method doesn't really belong on StringTable::Data.
        // Ideally it would be a free function in an anonymous namespace, but that
        // causes issues around method and class visibility.

        let no_gc = DisallowGarbageCollection::new();
        let length = String::length(string.arrow());
        // The source hash is usable if it is not from a sliced string.
        // For sliced strings we need to recalculate the hash from the given offset
        // with the correct length.
        let is_source_hash_usable = start == 0 && length == String::length(source.arrow());
        // First check if the string constains a forwarding index.
        let mut raw_hash_field =
            Name::raw_hash_field_with_acquire_load_tag(source.arrow() as *const Name, ACQUIRE_LOAD);
        if Name::is_internalized_forwarding_index(raw_hash_field) && is_source_hash_usable {
            let index =
                BitField::<u32, 4, 28, u32>::decode::<{ BIT_FIELD_MASK_4 }, { BIT_FIELD_SHIFT_4 }>(raw_hash_field)
                    as i32;
            let internalized = <Tagged<String>>::from_tagged(StringForwardingTable::get_forward_string(
                Isolate::string_forwarding_table(isolate),
                PtrComprCageBase::from_isolate(isolate),
                index,
            ));
            return internalized.base.base.ptr();
        }
        let seed = HashSeed::from_isolate(isolate);
        rt::object!(buffer = CharBuffer::<Char>::construct());
        rt::scoped!(
            SharedStringAccessGuardIfNeeded,
            access_guard = SharedStringAccessGuardIfNeeded::with_isolate(isolate)
        );
        let chars: *const Char = if is_cons_string(source.base) {
            // DCHECK(!source->is_flat());
            // DCHECK_EQ(start, 0u);
            // DCHECK_EQ(length, source->length());
            let dest = CharBuffer::reset(buffer, length as usize);
            if !try_copy_cons_string_direct(
                cast::<ConsString, String, _, _>(source),
                dest,
                &raw const no_gc,
                &raw const access_guard,
            ) {
                String::write_to_flat_with_access_guard(source, dest.data(), 0, length, &raw const access_guard);
            }
            dest.data()
        } else {
            String::get_direct_string_chars::<Char, T, U>(source.arrow(), &raw const no_gc, &raw const access_guard)
                .add(start)
        };
        if !Name::is_hash_field_computed(raw_hash_field) || !is_source_hash_usable {
            raw_hash_field = StringHasher::hash_sequential_string(chars, length, seed, ptr::null_mut());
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
            ConstVector::with_data(chars, length as usize),
            false,
        );
        // String could be an array index.
        if Name::contains_cached_array_index(raw_hash_field) {
            return Smi::from_int(
                StringHasher::decode_array_index_from_hash_field_with_seed(raw_hash_field, seed) as i32
            )
            .base
            .ptr();
        }
        if Name::is_integer_index(raw_hash_field) {
            // It is an index, but it's not cached.
            return Smi::from_int(UNSUPPORTED).base.ptr();
        }
        let string_table_data =
            __atomic_base::load(&raw const (*Isolate::string_table(isolate)).data.base, MEMORY_ORDER_ACQUIRE);
        let entry = OffHeapHashTableBase::find_entry(
            Self::table(string_table_data) as *const OffHeapHashTableBase,
            isolate,
            &raw mut key,
            StringTableKey::hash(&raw const key.base),
        );
        if entry.is_not_found() {
            // A string that's not an array index, and not in the string table,
            // cannot have been used as a property name before.
            return Smi::from_int(NOT_FOUND).base.ptr();
        }
        let internalized =
            cast::<InternalizedString, Object, _, Tagged<InternalizedString>>(OffHeapStringHashSet::get_key(
                Self::table(string_table_data),
                PtrComprCageBase::from_isolate(isolate),
                entry,
            ));
        // string can be internalized here, if another thread internalized it.
        // If we found and entry in the string table and string is not internalized,
        // there is no way that it can transition to internalized later on. So a last
        // check here is sufficient.
        if !is_internalized_string_heap_object(string.base) {
            set_internalized_reference(isolate, string, internalized);
            // DCHECK(v8_flags.shared_string_table);
        }
        internalized.base.base.ptr()
    }
}

impl StringTable {
    /// {raw_string} must be a tagged String pointer.
    /// Returns a tagged pointer: either a Smi if the string is an array index, an
    /// internalized string, or a Smi sentinel.
    pub unsafe fn try_string_to_index_or_lookup_existing(isolate: *mut Isolate, raw_string: usize) -> usize {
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
            start = SlicedString::offset(sliced.arrow()) as usize;
            source = SlicedString::parent(sliced.arrow());
        } else if is_cons_string(source.base) && String::is_flat(source.arrow()) {
            source = ConsString::first(cast::<ConsString, String, _, Tagged<ConsString>>(source).arrow());
        }
        if is_thin_string_heap_object(source.base) {
            Tagged::assign::<InternalizedString, _>(
                &raw mut source,
                ThinString::actual(cast::<ThinString, String, _, Tagged<ThinString>>(source).arrow()),
            );
            if String::length(string.arrow()) == String::length(source.arrow()) {
                return source.base.base.ptr();
            }
        }
        if String::is_one_byte_representation(source.arrow()) {
            return StringTableData::try_string_to_index_or_lookup_existing::<
                u8,
                ExternalOneByteString,
                SeqOneByteString,
            >(isolate, string, source, start);
        }
        StringTableData::try_string_to_index_or_lookup_existing::<u16, ExternalTwoByteString, SeqTwoByteString>(
            isolate, string, source, start,
        )
    }

    /// Insert a range of strings. Only for use during isolate deserialization.
    pub unsafe fn insert_for_isolate_deserialization(
        this: *mut Self,
        isolate: *mut Isolate,
        strings: *const Vector<DirectHandle<InternalizedString>>,
    ) {
        rt::dcheck!(Self::number_of_elements(this) == 0);
        let length = (*strings).size() as i32;
        {
            let _table_write_guard = rt::scoped(MutexGuard::new(&raw mut (*this).write_mutex));
            let data = Self::ensure_capacity(this, PtrComprCageBase::from_isolate(isolate), length);
            for s in rt::each((*strings).begin(), (*strings).end()) {
                let entry = OffHeapHashTableBase::find_insertion_entry(
                    StringTableData::table(data) as *const OffHeapHashTableBase,
                    PtrComprCageBase::from_isolate(isolate),
                    Name::ensure_hash((*s).arrow().arrow().arrow() as *mut Name),
                );
                // DCHECK_IMPLIES(v8_flags.shared_string_table, s->is_shared());
                OffHeapHashTableBase::add_at_internalized_string(
                    StringTableData::table(data) as *mut OffHeapHashTableBase,
                    PtrComprCageBase::from_isolate(isolate),
                    entry,
                    (*s).deref(),
                );
            }
        }
        rt::dcheck!(Self::number_of_elements(this) == length);
    }

    /// Insert the single empty string. Only for use during heap bootstrapping.
    pub unsafe fn insert_empty_string_for_bootstrapping(this: *mut Self, isolate: *mut Isolate) {
        rt::dcheck!(Self::number_of_elements(this) == 0);
        {
            let _table_write_guard = rt::scoped(MutexGuard::new(&raw mut (*this).write_mutex));
            let data = Self::ensure_capacity(this, PtrComprCageBase::from_isolate(isolate), 1);
            let empty_string = DirectHandle::<String>::from_handle_internalized_string(
                FactoryBase::<Factory>::empty_string(Isolate::factory(isolate) as *mut FactoryBase<Factory>),
            );
            let hash = Name::ensure_hash(empty_string.arrow().arrow().arrow() as *mut Name);
            let entry = OffHeapHashTableBase::find_insertion_entry(
                StringTableData::table(data) as *const OffHeapHashTableBase,
                PtrComprCageBase::from_isolate(isolate),
                hash,
            );
            // DCHECK_IMPLIES(v8_flags.shared_string_table, empty_string->is_shared());
            OffHeapHashTableBase::add_at_string(
                StringTableData::table(data) as *mut OffHeapHashTableBase,
                PtrComprCageBase::from_isolate(isolate),
                entry,
                empty_string.deref(),
            );
        }
        rt::dcheck!(Self::number_of_elements(this) == 1);
    }

    pub unsafe fn print(this: *const Self, cage_base: PtrComprCageBase) {
        StringTableData::print(
            __atomic_base::<*mut StringTableData, __cxx_atomic_base_impl<*mut StringTableData>>::load(
                &raw const (*this).data.base,
                MEMORY_ORDER_ACQUIRE,
            ),
            cage_base,
        );
    }

    pub unsafe fn get_current_memory_usage(this: *const Self) -> usize {
        size_of::<Self>().wrapping_add(StringTableData::get_current_memory_usage(__atomic_base::<
            *mut StringTableData,
            __cxx_atomic_base_impl<*mut StringTableData>,
        >::load(
            &raw const (*this).data.base,
            MEMORY_ORDER_ACQUIRE,
        )))
    }

    /// The following methods must be called either while holding the write lock,
    /// or while in a Heap safepoint.
    pub unsafe fn iterate_elements(this: *mut Self, visitor: *mut RootVisitor) {
        // This should only happen during garbage collection when background threads
        // are paused, so the load can be relaxed.
        StringTableData::iterate_elements(
            __atomic_base::<*mut StringTableData, __cxx_atomic_base_impl<*mut StringTableData>>::load(
                &raw const (*this).data.base,
                MEMORY_ORDER_RELAXED,
            ),
            visitor,
        );
    }

    pub unsafe fn iterate_elements_range(this: *mut Self, visitor: *mut RootVisitor, start: i32, end: i32) {
        // This should only happen during garbage collection when background threads
        // are paused, so the load can be relaxed.
        StringTableData::iterate_elements_range(
            __atomic_base::<*mut StringTableData, __cxx_atomic_base_impl<*mut StringTableData>>::load(
                &raw const (*this).data.base,
                MEMORY_ORDER_RELAXED,
            ),
            visitor,
            start,
            end,
        );
    }

    pub unsafe fn drop_old_data(this: *mut Self) {
        // This should only happen during garbage collection when background threads
        // are paused, so the load can be relaxed.
        rt::dcheck!(!matches!(Heap::gc_state(Isolate::heap_mut((*this).isolate)), HeapState::NOT_IN_GC));
        StringTableData::drop_previous_data(__atomic_base::<
            *mut StringTableData,
            __cxx_atomic_base_impl<*mut StringTableData>,
        >::load(&raw const (*this).data.base, MEMORY_ORDER_RELAXED));
    }

    pub unsafe fn notify_elements_removed(this: *mut Self, count: i32) {
        // This should only happen during garbage collection when background threads
        // are paused, so the load can be relaxed.
        rt::dcheck!(!matches!(Heap::gc_state(Isolate::heap_mut((*this).isolate)), HeapState::NOT_IN_GC));
        OffHeapHashTableBase::elements_removed(
            StringTableData::table(
                __atomic_base::<*mut StringTableData, __cxx_atomic_base_impl<*mut StringTableData>>::load(
                    &raw const (*this).data.base,
                    MEMORY_ORDER_RELAXED,
                ),
            ) as *mut OffHeapHashTableBase,
            count,
        );
    }
}

#[cfg(feature = "libv8.so")]
#[path = "../../embed/src/objects/string_table.rs"]
mod of_library;
#[cfg(feature = "libv8.so")]
pub use of_library::*;

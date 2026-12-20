// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/dictionary-inl.h, src/objects/dictionary.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::optional::optional;
use crate::opaque::HeapObjectSizeTag;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BitFieldBool0U32};
use crate::src::base::logging::unreachable;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::common::assert_scope::PerThreadAssertScopeEmpty;
use crate::src::common::globals::AllocationType;
use crate::src::common::ptr_compr::MainCage;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::DirectHandle;
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::FactoryBase;
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::heap::local_factory::LocalFactory;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::api_callbacks::New;
use crate::src::objects::bit_field_group::BitFieldGroup;
use crate::src::objects::casting::{cast, cast_ptr};
use crate::src::objects::compilation_cache_table::{Hash, HashForObject, IsMatch};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::fixed_array_base::FixedArrayBase;
use crate::src::objects::hash_table::{ENTRY_KEY_INDEX, EntryToIndex, HashTable, HashTableBase};
use crate::src::objects::heap_number::HeapNumber;
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::hole::TheHole;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{Object, Shrink, WriteBarrierMode};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{PropertyCellType, PropertyDetails};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{
    Tagged, TaggedGlobalDictionary, TaggedNameDictionaryDictionary, TaggedNumber, TaggedNumberDictionaryDictionary,
    TaggedObject, TaggedSmi,
};
use crate::src::objects::union::Union;
use crate::src::roots::roots::{ReadOnlyRoots, RootsTable, get_read_only_roots};
use crate::src::utils::utils::compute_seeded_hash;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dictionary<Derived, Shape> {
    pub base: HashTable<Derived, Shape>,
    pub _of: std::marker::PhantomData<(Derived, Shape)>,
}

pub const IS_ORDERED_DICTIONARY_TYPE: bool = false;

impl<Derived: Copy, Shape: Copy> Dictionary<Derived, Shape> {
    /// Attempt to shrink the dictionary after deletion of key.
    #[inline]
    pub unsafe fn shrink<T: Copy>(isolate: *mut Isolate, dictionary: T) -> T
    where
        HashTable<Derived, Shape>: Shrink<T>,
    {
        <HashTable<Derived, Shape> as Shrink<T>>::shrink(isolate, dictionary, 0)
    }

    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn value_at<const N: i32>(this: *mut Self, entry: InternalIndex) -> TaggedObject
    where
        HashTable<Derived, Shape>: EntryToIndex,
    {
        <TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base.base.base,
            <HashTable<Derived, Shape> as EntryToIndex>::entry_to_index(entry).wrapping_add(N) as u32,
        )
    }

    /// Returns {} if we would be reading out of the bounds of the object.
    #[inline]
    pub unsafe fn try_value_at<const N: i32>(this: *mut Self, entry: InternalIndex) -> optional<TaggedObject>
    where
        HashTable<Derived, Shape>: EntryToIndex,
    {
        // We can read length() in a non-atomic way since we are reading an
        // initialized object which is not pending allocation.
        if <HashTable<Derived, Shape> as EntryToIndex>::entry_to_index(entry).wrapping_add(N) as u32
            >= *StrongAlias::<HeapObjectSizeTag, u32>::value_2(&mut FixedArrayBase::ulength(
                &raw const (*this).base.base.base.base.base,
            ))
        {
            return optional::new();
        }
        optional::from_v(Self::value_at::<N>(this, entry))
    }

    /// Set the value for entry.
    #[inline]
    pub unsafe fn value_at_put<const N: i32>(
        this: *mut Self,
        entry: InternalIndex,
        value: TaggedObject,
        write_barrier_mode: WriteBarrierMode,
    ) where
        HashTable<Derived, Shape>: EntryToIndex,
    {
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            &raw mut (*this).base.base.base.base,
            <HashTable<Derived, Shape> as EntryToIndex>::entry_to_index(entry).wrapping_add(N) as u32,
            value,
            write_barrier_mode,
        );
    }

    /// Returns the property details for the property at entry.
    #[inline]
    pub unsafe fn details_at(this: *mut Self, entry: InternalIndex) -> PropertyDetails
    where
        Shape: DetailsAt_2<Derived>,
    {
        <Shape as DetailsAt_2<Derived>>::details_at(
            cast_ptr::<Dictionary<Derived, Shape>, Derived, Tagged<Dictionary<Derived, Shape>>>(
                this,
                SourceLocation::current_if_debug(),
            ),
            entry,
        )
    }

    /// Set the details for entry.
    #[inline]
    pub unsafe fn details_at_put<T: Copy, U: Copy, const N: i32, const M: i32, const K: i32>(
        this: *mut Self,
        entry: InternalIndex,
        value: PropertyDetails,
    ) where
        T: DetailsAtPut<Derived, U, N, M, K>,
    {
        <T as DetailsAtPut<Derived, U, N, M, K>>::details_at_put(
            cast_ptr::<Dictionary<Derived, Shape>, Derived, Tagged<Dictionary<Derived, Shape>>>(
                this,
                SourceLocation::current_if_debug(),
            ),
            entry,
            value,
        );
    }

    #[inline]
    pub unsafe fn clear_entry<
        const N: i32,
        const M: bool,
        T: Copy,
        U: Copy,
        const K: i32,
        const L: i32,
        const N2: i32,
    >(
        this: *mut Self,
        entry: InternalIndex,
    ) where
        HashTable<Derived, Shape>: EntryToIndex,
        T: DetailsAtPut<Derived, U, K, L, N2>,
    {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let the_hole = TaggedObject::from_tagged_impl(get_read_only_roots().the_hole_value().base.base.base);
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
        Self::set_entry_with_mode::<N, M, T, U, K, L, N2>(
            cast_ptr::<Dictionary<Derived, Shape>, Derived, Tagged<Dictionary<Derived, Shape>>>(
                this,
                SourceLocation::current_if_debug(),
            )
            .arrow() as *mut Self,
            entry,
            the_hole,
            the_hole,
            details,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            no_gc,
        );
    }

    /// Sets the entry to (key, value) pair.
    #[inline]
    pub unsafe fn set_entry<const N: i32, const M: bool, T: Copy, U: Copy, const K: i32, const L: i32, const N2: i32>(
        this: *mut Self,
        entry: InternalIndex,
        key: TaggedObject,
        value: TaggedObject,
        details: PropertyDetails,
    ) where
        HashTable<Derived, Shape>: EntryToIndex,
        T: DetailsAtPut<Derived, U, K, L, N2>,
    {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut write_barrier_scope = rt::room!(WriteBarrierModeScope);
        HeapObject::get_write_barrier_mode(
            &raw mut write_barrier_scope,
            &raw mut (*this).base.base.base.base.base.base,
            no_gc,
        );
        let _write_barrier_scope = rt::guard(&raw mut write_barrier_scope);
        Self::set_entry_with_mode::<N, M, T, U, K, L, N2>(
            cast_ptr::<Dictionary<Derived, Shape>, Derived, Tagged<Dictionary<Derived, Shape>>>(
                this,
                SourceLocation::current_if_debug(),
            )
            .arrow() as *mut Self,
            entry,
            key,
            value,
            details,
            WriteBarrierModeScope::deref(&raw mut write_barrier_scope),
            no_gc,
        );
    }

    #[inline]
    pub unsafe fn set_entry_with_mode<
        const N: i32,
        const M: bool,
        T: Copy,
        U: Copy,
        const K: i32,
        const L: i32,
        const N2: i32,
    >(
        this: *mut Self,
        entry: InternalIndex,
        key: TaggedObject,
        value: TaggedObject,
        details: PropertyDetails,
        mode: WriteBarrierMode,
        no_gc: PerThreadAssertScopeEmpty<false>,
    ) where
        HashTable<Derived, Shape>: EntryToIndex,
        T: DetailsAtPut<Derived, U, K, L, N2>,
    {
        let index = <HashTable<Derived, Shape> as EntryToIndex>::entry_to_index(entry);
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            &raw mut (*this).base.base.base.base,
            (index + ENTRY_KEY_INDEX) as u32,
            key,
            mode,
        );
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            &raw mut (*this).base.base.base.base,
            index.wrapping_add(N) as u32,
            value,
            mode,
        );
        if M {
            Self::details_at_put::<T, U, K, L, N2>(this, entry, details);
        }
    }

    /// Garbage collection support.
    #[inline]
    pub unsafe fn raw_field_of_value_at<const N: i32>(this: *mut Self, entry: InternalIndex) -> CompressedObjectSlot
    where
        HashTable<Derived, Shape>: EntryToIndex,
    {
        <TaggedArrayBase<FixedArray, Object>>::raw_field_of_element_at::<CompressedObjectSlot, MainCage>(
            &raw const (*this).base.base.base.base,
            <HashTable<Derived, Shape> as EntryToIndex>::entry_to_index(entry).wrapping_add(N) as u32,
        )
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseDictionaryShape<Key> {
    pub _empty: u8,
    pub _of: std::marker::PhantomData<Key>,
}

pub const HAS_DETAILS: bool = true;

pub const DO_HASH_SPREADING: bool = false;

pub const HASH_BITS: u32 = 0;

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
    pub const PREFIX_SIZE: i32 = 3;

    pub const ENTRY_SIZE: i32 = 3;

    pub const MATCH_NEEDS_HOLE_CHECK: bool = false;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseNameDictionary<Derived, Shape> {
    pub base: Dictionary<Derived, Shape>,
    pub _of: std::marker::PhantomData<(Derived, Shape)>,
}

pub const NEXT_ENUMERATION_INDEX_INDEX: i32 = HashTableBase::PREFIX_START_INDEX;

impl BaseNameDictionary<GlobalDictionary, GlobalDictionaryShape> {
    pub const OBJECT_HASH_INDEX: i32 = NEXT_ENUMERATION_INDEX_INDEX + 1;

    pub const ENTRY_VALUE_INDEX: i32 = 1;
}

impl BaseNameDictionary<NameDictionary, NameDictionaryShape> {
    pub const OBJECT_HASH_INDEX: i32 = NEXT_ENUMERATION_INDEX_INDEX + 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleNameDictionaryShape {
    pub _empty: u8,
}

impl SimpleNameDictionaryShape {
    pub const HAS_DETAILS: bool = false;

    pub const MATCH_NEEDS_HOLE_CHECK: bool = false;

    pub const PREFIX_SIZE: i32 = 0;

    pub const ENTRY_SIZE: i32 = 2;

    #[inline]
    pub unsafe fn details_at(dict: Tagged<SimpleNameDictionary>, entry: InternalIndex) -> PropertyDetails {
        unreachable!()
    }

    #[inline]
    pub unsafe fn details_at_put(dict: Tagged<SimpleNameDictionary>, entry: InternalIndex, value: PropertyDetails) {
        unreachable!()
    }
}

impl DetailsAt_2<SimpleNameDictionary> for SimpleNameDictionaryShape {
    #[inline(always)]
    unsafe fn details_at(dict: Tagged<SimpleNameDictionary>, entry: InternalIndex) -> PropertyDetails {
        SimpleNameDictionaryShape::details_at(dict, entry)
    }
}

impl DetailsAtPut<SimpleNameDictionary, (), 0, 0, 0> for SimpleNameDictionaryShape {
    #[inline(always)]
    unsafe fn details_at_put(dict: Tagged<SimpleNameDictionary>, entry: InternalIndex, value: PropertyDetails) {
        SimpleNameDictionaryShape::details_at_put(dict, entry, value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleNameDictionary {
    pub base: Dictionary<SimpleNameDictionary, SimpleNameDictionaryShape>,
}

impl SimpleNameDictionary {
    pub const ENTRY_VALUE_INDEX: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameDictionary {
    pub base: BaseNameDictionary<NameDictionary, NameDictionaryShape>,
}

/// Note: Flags are stored as smi, so only 31 bits are usable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameDictionaryFlags {
    pub base: BitFieldGroup<NameDictionaryFlags, u32>,
}

impl NameDictionary {
    pub const FLAGS_INDEX: i32 = BaseNameDictionary::<Self, NameDictionaryShape>::OBJECT_HASH_INDEX + 1;

    pub const ENTRY_VALUE_INDEX: i32 = 1;

    pub const ENTRY_DETAILS_INDEX: i32 = 2;

    pub const INITIAL_CAPACITY: i32 = 2;
}

impl NameDictionaryFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::<Self, u32>::from_value(p1) } }
}

impl NameDictionary {
    pub const FLAGS_DEFAULT: i32 = 0;
}

impl New<u32> for NameDictionaryFlags {
    #[inline(always)]
    unsafe fn new(p1: u32) -> Self { NameDictionaryFlags::new(p1) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct GlobalDictionaryShape {
    pub _empty: u8,
}

impl GlobalDictionaryShape {
    pub const MATCH_NEEDS_HOLE_CHECK: bool = true;

    pub const PREFIX_SIZE: i32 = 2;

    pub const ENTRY_SIZE: i32 = 1;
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
    pub const MATCH_NEEDS_HOLE_CHECK: bool = true;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberDictionaryShape {
    pub _empty: u8,
}

impl NumberDictionaryShape {
    pub const PREFIX_SIZE: i32 = 1;

    pub const ENTRY_SIZE: i32 = 3;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleNumberDictionaryShape {
    pub _empty: u8,
}

impl SimpleNumberDictionaryShape {
    pub const HAS_DETAILS: bool = false;

    pub const PREFIX_SIZE: i32 = 0;

    pub const ENTRY_SIZE: i32 = 2;

    #[inline]
    pub unsafe fn details_at(dict: Tagged<SimpleNumberDictionary>, entry: InternalIndex) -> PropertyDetails {
        unreachable!()
    }

    #[inline]
    pub unsafe fn details_at_put(dict: Tagged<SimpleNumberDictionary>, entry: InternalIndex, value: PropertyDetails) {
        unreachable!()
    }
}

impl DetailsAt_2<SimpleNumberDictionary> for SimpleNumberDictionaryShape {
    #[inline(always)]
    unsafe fn details_at(dict: Tagged<SimpleNumberDictionary>, entry: InternalIndex) -> PropertyDetails {
        SimpleNumberDictionaryShape::details_at(dict, entry)
    }
}

impl DetailsAtPut<SimpleNumberDictionary, (), 0, 0, 0> for SimpleNumberDictionaryShape {
    #[inline(always)]
    unsafe fn details_at_put(dict: Tagged<SimpleNumberDictionary>, entry: InternalIndex, value: PropertyDetails) {
        SimpleNumberDictionaryShape::details_at_put(dict, entry, value)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleNumberDictionary {
    pub base: Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
}

impl SimpleNumberDictionary {
    pub const ENTRY_VALUE_INDEX: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberDictionary {
    pub base: Dictionary<NumberDictionary, NumberDictionaryShape>,
}

impl NumberDictionary {
    pub const MAX_NUMBER_KEY_INDEX: i32 = HashTableBase::PREFIX_START_INDEX;

    pub const ENTRY_VALUE_INDEX: i32 = 1;

    pub const ENTRY_DETAILS_INDEX: i32 = 2;

    /// Bit masks.
    pub const REQUIRES_SLOW_ELEMENTS_MASK: i32 = 1;

    pub const REQUIRES_SLOW_ELEMENTS_TAG_SIZE: i32 = 1;

    pub const REQUIRES_SLOW_ELEMENTS_LIMIT: u32 = (1 << 29) - 1;

    /// JSObjects prefer dictionary elements if the dictionary saves this much
    /// memory compared to a fast elements backing store.
    pub const PREFER_FAST_ELEMENTS_SIZE_FACTOR: u32 = 3;
}

/// The comparator is passed two indices |a| and |b|, and it returns < 0 when the
/// property at index |a| comes before the property at index |b| in the
/// enumeration order.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumIndexComparator<Dictionary> {
    pub dict: Tagged<Dictionary>,
    pub _of: std::marker::PhantomData<Dictionary>,
}

impl<Dictionary: Copy> EnumIndexComparator<Dictionary> {
    #[inline]
    pub unsafe fn new(dict: Tagged<Dictionary>) -> Self { Self { dict, _of: std::marker::PhantomData } }

    #[inline]
    pub unsafe fn call<T: Copy>(this: *mut Self, a: u32, b: u32) -> bool
    where
        self::Dictionary<Dictionary, T>: DetailsAt,
    {
        let details_a = <self::Dictionary<Dictionary, T> as DetailsAt>::details_at(
            (*this).dict.arrow() as *mut self::Dictionary<Dictionary, T>,
            InternalIndex::new(TaggedSmi::with_ptr(a as usize).value() as usize),
        );
        let details_b = <self::Dictionary<Dictionary, T> as DetailsAt>::details_at(
            (*this).dict.arrow() as *mut self::Dictionary<Dictionary, T>,
            InternalIndex::new(TaggedSmi::with_ptr(b as usize).value() as usize),
        );
        details_a.dictionary_index() < details_b.dictionary_index()
    }
}

pub trait DetailsAt: Sized {
    unsafe fn details_at(this: *mut Self, entry: InternalIndex) -> PropertyDetails;
}

impl Dictionary<NameDictionary, NameDictionaryShape> {
    #[inline]
    pub unsafe fn details_at_name_dictionary(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        BaseDictionaryShape::<DirectHandle<Name>>::details_at::<
            NameDictionary,
            NameDictionaryShape,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_DETAILS_INDEX },
        >(
            cast_ptr::<Dictionary<NameDictionary, NameDictionaryShape>, NameDictionary, TaggedNameDictionaryDictionary>(
                this,
                SourceLocation::current_if_debug(),
            ),
            entry,
        )
    }
}

impl Dictionary<NumberDictionary, NumberDictionaryShape> {
    #[inline]
    pub unsafe fn details_at_number_dictionary(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        BaseDictionaryShape::<u32>::details_at::<
            NumberDictionary,
            NumberDictionaryShape,
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            { NumberDictionary::ENTRY_DETAILS_INDEX },
        >(
            cast_ptr::<
                Dictionary<NumberDictionary, NumberDictionaryShape>,
                NumberDictionary,
                TaggedNumberDictionaryDictionary,
            >(this, SourceLocation::current_if_debug()),
            entry,
        )
    }
}

impl DetailsAt for Dictionary<GlobalDictionary, GlobalDictionaryShape> {
    #[inline(always)]
    unsafe fn details_at(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        Dictionary::<GlobalDictionary, GlobalDictionaryShape>::details_at(this, entry)
    }
}

impl DetailsAt for Dictionary<SimpleNameDictionary, SimpleNameDictionaryShape> {
    #[inline(always)]
    unsafe fn details_at(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        Dictionary::<SimpleNameDictionary, SimpleNameDictionaryShape>::details_at(this, entry)
    }
}

impl DetailsAt for Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape> {
    #[inline(always)]
    unsafe fn details_at(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        Dictionary::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::details_at(this, entry)
    }
}

impl DetailsAt for Dictionary<NameDictionary, NameDictionaryShape> {
    #[inline(always)]
    unsafe fn details_at(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        Dictionary::<NameDictionary, NameDictionaryShape>::details_at_name_dictionary(this, entry)
    }
}

impl DetailsAt for Dictionary<NumberDictionary, NumberDictionaryShape> {
    #[inline(always)]
    unsafe fn details_at(this: *mut Self, entry: InternalIndex) -> PropertyDetails {
        Dictionary::<NumberDictionary, NumberDictionaryShape>::details_at_number_dictionary(this, entry)
    }
}

impl<Derived: Copy, Shape: Copy> BaseNameDictionary<Derived, Shape> {
    #[inline]
    pub unsafe fn set_next_enumeration_index(this: *mut Self, index: i32) {
        <TaggedArrayBase<FixedArray, Object>>::set(
            &raw mut (*this).base.base.base.base.base,
            NEXT_ENUMERATION_INDEX_INDEX as u32,
            Smi::from_int(index),
        );
    }

    /// Accessors for next enumeration index.
    #[inline]
    pub unsafe fn next_enumeration_index(this: *mut Self) -> i32 {
        Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base.base.base.base,
            NEXT_ENUMERATION_INDEX_INDEX as u32,
        ))
    }

    #[inline]
    pub unsafe fn set_hash<const N: i32>(this: *mut Self, hash: i32) {
        <TaggedArrayBase<FixedArray, Object>>::set(
            &raw mut (*this).base.base.base.base.base,
            N as u32,
            Smi::from_int(hash),
        );
    }

    #[inline]
    pub unsafe fn hash<const N: i32>(this: *const Self) -> i32 {
        let hash_obj =
            <TaggedArrayBase<FixedArray, Object>>::get(&raw const (*this).base.base.base.base.base, N as u32);
        let hash = Smi::to_int(hash_obj);
        hash
    }
}

impl NumberDictionary {
    /// If slow elements are required we will never go back to fast-case
    /// for the elements kept in this dictionary.  We require slow
    /// elements if an element has been added at an index larger than
    /// REQUIRES_SLOW_ELEMENTS_LIMIT or set_requires_slow_elements() has been called
    /// when defining a getter or setter with a number key.
    #[inline]
    pub unsafe fn requires_slow_elements(this: *mut Self) -> bool {
        let max_index_object = <TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base.base.base.base,
            Self::MAX_NUMBER_KEY_INDEX as u32,
        );
        if !HeapObject::is_smi_object(max_index_object) {
            return false;
        }
        0 != (Smi::to_uint(max_index_object) & Self::REQUIRES_SLOW_ELEMENTS_MASK as u32)
    }

    /// Get the value of the max number key that has been added to this
    /// dictionary.  max_number_key can only be called if
    /// requires_slow_elements returns false.
    #[inline]
    pub unsafe fn max_number_key(this: *mut Self) -> u32 {
        let max_index_object = <TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base.base.base.base,
            Self::MAX_NUMBER_KEY_INDEX as u32,
        );
        if !HeapObject::is_smi_object(max_index_object) {
            return 0;
        }
        let value = Smi::to_uint(max_index_object);
        value >> Self::REQUIRES_SLOW_ELEMENTS_TAG_SIZE
    }

    #[inline]
    pub unsafe fn set_requires_slow_elements(this: *mut Self) {
        <TaggedArrayBase<FixedArray, Object>>::set(
            &raw mut (*this).base.base.base.base.base,
            Self::MAX_NUMBER_KEY_INDEX as u32,
            Smi::from_int(Self::REQUIRES_SLOW_ELEMENTS_MASK),
        );
    }
}

impl Dictionary<GlobalDictionary, GlobalDictionaryShape> {
    #[inline]
    pub unsafe fn clear_entry_global_dictionary(this: *mut Self, entry: InternalIndex) {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let the_hole = TaggedObject::from_tagged_impl(get_read_only_roots().the_hole_value().base.base.base);
        let details = PropertyDetails::empty(PropertyCellType::NoCell);
        GlobalDictionary::set_entry_with_mode(
            cast_ptr::<Dictionary<GlobalDictionary, GlobalDictionaryShape>, GlobalDictionary, TaggedGlobalDictionary>(
                this,
                SourceLocation::current_if_debug(),
            )
            .arrow(),
            entry,
            the_hole,
            the_hole,
            details,
            WriteBarrierMode::SKIP_WRITE_BARRIER,
            no_gc,
        );
    }

    #[inline]
    pub unsafe fn set_entry_global_dictionary(
        this: *mut Self,
        entry: InternalIndex,
        key: TaggedObject,
        value: TaggedObject,
        details: PropertyDetails,
    ) {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        let mut write_barrier_scope = rt::room!(WriteBarrierModeScope);
        HeapObject::get_write_barrier_mode(
            &raw mut write_barrier_scope,
            &raw mut (*this).base.base.base.base.base.base,
            no_gc,
        );
        let _write_barrier_scope = rt::guard(&raw mut write_barrier_scope);
        GlobalDictionary::set_entry_with_mode(
            cast_ptr::<Dictionary<GlobalDictionary, GlobalDictionaryShape>, GlobalDictionary, TaggedGlobalDictionary>(
                this,
                SourceLocation::current_if_debug(),
            )
            .arrow(),
            entry,
            key,
            value,
            details,
            WriteBarrierModeScope::deref(&raw mut write_barrier_scope),
            no_gc,
        );
    }
}

impl<Key: Copy> BaseDictionaryShape<Key> {
    #[inline]
    pub unsafe fn details_at<Dictionary: Copy, T: Copy, const N: i32, const M: i32, const K: i32>(
        dict: Tagged<Dictionary>,
        entry: InternalIndex,
    ) -> PropertyDetails {
        PropertyDetails::from_smi(cast::<TaggedObject, TaggedSmi, Smi, Object>(
            <TaggedArrayBase<FixedArray, Object>>::get(
                dict.arrow() as *const TaggedArrayBase<FixedArray, Object>,
                HashTable::<Dictionary, T>::entry_to_index::<N, M>(entry).wrapping_add(K) as u32,
            ),
        ))
    }

    #[inline]
    pub unsafe fn details_at_put<Dictionary: Copy, T: Copy, const N: i32, const M: i32, const K: i32>(
        dict: Tagged<Dictionary>,
        entry: InternalIndex,
        value: PropertyDetails,
    ) {
        <TaggedArrayBase<FixedArray, Object>>::set(
            dict.arrow() as *mut TaggedArrayBase<FixedArray, Object>,
            HashTable::<Dictionary, T>::entry_to_index::<N, M>(entry).wrapping_add(K) as u32,
            value.as_smi(),
        );
    }
}

pub trait DetailsAtPut<T, U, const N: i32, const M: i32, const K: i32>: Sized {
    unsafe fn details_at_put(dict: Tagged<T>, entry: InternalIndex, value: PropertyDetails);
}

impl<Dictionary: Copy, Key: Copy, T: Copy, const N: i32, const M: i32, const K: i32>
    DetailsAtPut<Dictionary, T, N, M, K> for BaseDictionaryShape<Key>
{
    #[inline(always)]
    unsafe fn details_at_put(dict: Tagged<Dictionary>, entry: InternalIndex, value: PropertyDetails) {
        BaseDictionaryShape::<Key>::details_at_put::<Dictionary, T, N, M, K>(dict, entry, value)
    }
}

pub trait Unwrap: Sized {
    unsafe fn unwrap(key: TaggedObject) -> TaggedObject;
}

impl GlobalDictionaryShape {
    #[inline]
    pub unsafe fn unwrap(object: TaggedObject) -> TaggedObject {
        TaggedObject::from_tagged_impl(
            PropertyCell::name(cast::<TaggedObject, Tagged<PropertyCell>, PropertyCell, Object>(object).arrow())
                .base
                .base,
        )
    }
}

impl Unwrap for GlobalDictionaryShape {
    #[inline(always)]
    unsafe fn unwrap(object: TaggedObject) -> TaggedObject { GlobalDictionaryShape::unwrap(object) }
}

pub trait GetMap: Sized {
    unsafe fn get_map(roots: *mut RootsTable) -> DirectHandle<Map>;
}

impl GlobalDictionary {
    #[inline]
    pub unsafe fn get_map(roots: *mut RootsTable) -> DirectHandle<Map> {
        DirectHandle::<Map>::from_handle_read_only(RootsTable::global_dictionary_map(roots))
    }
}

impl GetMap for GlobalDictionary {
    #[inline(always)]
    unsafe fn get_map(roots: *mut RootsTable) -> DirectHandle<Map> { GlobalDictionary::get_map(roots) }
}

pub trait NameAt: Sized {
    unsafe fn name_at(this: *mut Self, entry: InternalIndex) -> Tagged<Name>;
}

impl NameDictionary {
    #[inline]
    pub unsafe fn name_at(this: *mut Self, entry: InternalIndex) -> Tagged<Name> {
        cast::<TaggedObject, Tagged<Name>, Name, Object>(HashTable::<Self, NameDictionaryShape>::key_at(
            &raw mut (*this).base.base.base,
            entry,
        ))
    }
}

impl NameAt for NameDictionary {
    #[inline(always)]
    unsafe fn name_at(this: *mut Self, entry: InternalIndex) -> Tagged<Name> { NameDictionary::name_at(this, entry) }
}

impl NameDictionary {
    #[inline]
    pub unsafe fn get_map(roots: *mut RootsTable) -> DirectHandle<Map> {
        DirectHandle::<Map>::from_handle_read_only(RootsTable::name_dictionary_map(roots))
    }
}

impl GetMap for NameDictionary {
    #[inline(always)]
    unsafe fn get_map(roots: *mut RootsTable) -> DirectHandle<Map> { NameDictionary::get_map(roots) }
}

impl NameDictionary {
    #[inline]
    pub unsafe fn flags(this: *const Self) -> NameDictionaryFlags {
        NameDictionaryFlags::new(Smi::to_int(<TaggedArrayBase<FixedArray, Object>>::get(
            &raw const (*this).base.base.base.base.base.base,
            Self::FLAGS_INDEX as u32,
        )) as u32)
    }

    #[inline]
    pub unsafe fn set_flags(this: *mut Self, flags: NameDictionaryFlags) {
        <TaggedArrayBase<FixedArray, Object>>::set(
            &raw mut (*this).base.base.base.base.base.base,
            Self::FLAGS_INDEX as u32,
            Smi::from_int(flags.base.value() as i32),
        );
    }

    #[inline]
    pub unsafe fn set_may_have_interesting_properties(this: *mut Self, value: bool) {
        Self::set_flags(
            this,
            Self::flags(this)
                .base
                .with::<bool, 0, 1, { BitFieldBool0U32::MASK_BOOL }, { BIT_FIELD_SHIFT_0 }, 0, 0, 0>(value),
        );
    }
}

impl GlobalDictionary {
    #[inline]
    pub unsafe fn cell_at(this: *mut Self, entry: InternalIndex) -> Tagged<PropertyCell> {
        cast::<TaggedObject, Tagged<PropertyCell>, PropertyCell, Object>(
            HashTable::<Self, GlobalDictionaryShape>::key_at(&raw mut (*this).base.base.base, entry),
        )
    }

    #[inline]
    pub unsafe fn name_at(this: *mut Self, entry: InternalIndex) -> Tagged<Name> {
        PropertyCell::name(Self::cell_at(this, entry).arrow())
    }
}

impl NameAt for GlobalDictionary {
    #[inline(always)]
    unsafe fn name_at(this: *mut Self, entry: InternalIndex) -> Tagged<Name> { GlobalDictionary::name_at(this, entry) }
}

impl GlobalDictionary {
    #[inline]
    pub unsafe fn value_at(this: *mut Self, entry: InternalIndex) -> TaggedObject {
        PropertyCell::value(Self::cell_at(this, entry).arrow())
    }

    #[inline]
    pub unsafe fn set_entry(
        this: *mut Self,
        entry: InternalIndex,
        key: TaggedObject,
        value: TaggedObject,
        details: PropertyDetails,
    ) {
        let no_gc = PerThreadAssertScopeEmpty::<false>::new();
        Self::set_entry_with_mode(this, entry, key, value, details, WriteBarrierMode::UPDATE_WRITE_BARRIER, no_gc);
    }

    #[inline]
    pub unsafe fn set_entry_with_mode(
        this: *mut Self,
        entry: InternalIndex,
        key: TaggedObject,
        value: TaggedObject,
        details: PropertyDetails,
        mode: WriteBarrierMode,
        no_gc: PerThreadAssertScopeEmpty<false>,
    ) {
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            &raw mut (*this).base.base.base.base.base.base,
            (HashTable::<Self, GlobalDictionaryShape>::entry_to_index_2::<
                { HashTable::<Self, GlobalDictionaryShape>::ENTRY_SIZE },
                { HashTable::<Self, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
            >(entry)
                + ENTRY_KEY_INDEX) as u32,
            value,
            mode,
        );
        Dictionary::<Self, GlobalDictionaryShape>::details_at_put::<GlobalDictionaryShape, (), 0, 0, 0>(
            &raw mut (*this).base.base,
            entry,
            details,
        );
    }

    #[inline]
    pub unsafe fn clear_entry(this: *mut Self, entry: InternalIndex) {
        let the_hole = <Tagged<TheHole>>::from_tagged_read_only(get_read_only_roots().the_hole_value());
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            &raw mut (*this).base.base.base.base.base.base,
            (HashTable::<Self, GlobalDictionaryShape>::entry_to_index_2::<
                { HashTable::<Self, GlobalDictionaryShape>::ENTRY_SIZE },
                { HashTable::<Self, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
            >(entry)
                + ENTRY_KEY_INDEX) as u32,
            TaggedObject::from_tagged_impl(the_hole.base.base),
            DEFAULT_MODE,
        );
    }

    #[inline]
    pub unsafe fn value_at_put(this: *mut Self, entry: InternalIndex, value: TaggedObject) {
        <TaggedArrayBase<FixedArray, Object>>::set_value(
            &raw mut (*this).base.base.base.base.base.base,
            HashTable::<Self, GlobalDictionaryShape>::entry_to_index_2::<
                { HashTable::<Self, GlobalDictionaryShape>::ENTRY_SIZE },
                { HashTable::<Self, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
            >(entry) as u32,
            value,
            DEFAULT_MODE,
        );
    }
}

impl NumberDictionaryBaseShape {
    #[inline]
    pub unsafe fn is_match(key: u32, other: TaggedObject) -> bool {
        key == rt::f64_to_u32(Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(
            other,
        )))
    }
}

impl IsMatch<u32> for NumberDictionaryBaseShape {
    #[inline(always)]
    unsafe fn is_match(key: u32, other: TaggedObject) -> bool { NumberDictionaryBaseShape::is_match(key, other) }
}

impl NumberDictionaryBaseShape {
    #[inline]
    pub unsafe fn hash(roots: ReadOnlyRoots, key: u32) -> u32 {
        compute_seeded_hash(key, HashSeed::from_read_only_roots(roots).seed())
    }
}

impl Hash<u32> for NumberDictionaryBaseShape {
    #[inline(always)]
    unsafe fn hash(roots: ReadOnlyRoots, key: u32) -> u32 { NumberDictionaryBaseShape::hash(roots, key) }
}

impl NumberDictionaryBaseShape {
    #[inline]
    pub unsafe fn hash_for_object(roots: ReadOnlyRoots, other: TaggedObject) -> u32 {
        compute_seeded_hash(
            rt::f64_to_u32(Object::number_value(cast::<TaggedObject, TaggedNumber, Union<Smi, HeapNumber>, Object>(
                other,
            ))),
            HashSeed::from_read_only_roots(roots).seed(),
        )
    }
}

impl HashForObject for NumberDictionaryBaseShape {
    #[inline(always)]
    unsafe fn hash_for_object(roots: ReadOnlyRoots, other: TaggedObject) -> u32 {
        NumberDictionaryBaseShape::hash_for_object(roots, other)
    }
}

pub trait AsHandle<T>: Sized {
    unsafe fn as_handle(isolate: *mut Isolate, key: T) -> DirectHandle<Object>;
}

impl NumberDictionaryBaseShape {
    #[inline]
    pub unsafe fn as_handle(isolate: *mut Isolate, key: u32) -> DirectHandle<Object> {
        DirectHandle::<Object>::from_handle_number(FactoryBase::<Factory>::new_number_from_uint::<
            Isolate,
            { AllocationType::Young as u8 },
        >(
            Isolate::factory(isolate) as *mut FactoryBase<Factory>, key
        ))
    }
}

impl AsHandle<u32> for NumberDictionaryBaseShape {
    #[inline(always)]
    unsafe fn as_handle(isolate: *mut Isolate, key: u32) -> DirectHandle<Object> {
        NumberDictionaryBaseShape::as_handle(isolate, key)
    }
}

pub trait AsHandle_2<T>: Sized {
    unsafe fn as_handle(isolate: *mut LocalIsolate, key: T) -> DirectHandle<Object>;
}

impl NumberDictionaryBaseShape {
    #[inline]
    pub unsafe fn as_handle_local_isolate(isolate: *mut LocalIsolate, key: u32) -> DirectHandle<Object> {
        DirectHandle::<Object>::from_handle_number(FactoryBase::<LocalFactory>::new_number_from_uint::<
            LocalIsolate,
            { AllocationType::Old as u8 },
        >(
            LocalIsolate::factory(isolate) as *mut FactoryBase<LocalFactory>,
            key,
        ))
    }
}

impl AsHandle_2<u32> for NumberDictionaryBaseShape {
    #[inline(always)]
    unsafe fn as_handle(isolate: *mut LocalIsolate, key: u32) -> DirectHandle<Object> {
        NumberDictionaryBaseShape::as_handle_local_isolate(isolate, key)
    }
}

impl NumberDictionary {
    #[inline]
    pub unsafe fn get_map(roots: *mut RootsTable) -> DirectHandle<Map> {
        DirectHandle::<Map>::from_handle_read_only(RootsTable::number_dictionary_map(roots))
    }
}

impl GetMap for NumberDictionary {
    #[inline(always)]
    unsafe fn get_map(roots: *mut RootsTable) -> DirectHandle<Map> { NumberDictionary::get_map(roots) }
}

impl SimpleNameDictionary {
    #[inline]
    pub unsafe fn get_map(roots: *mut RootsTable) -> DirectHandle<Map> {
        DirectHandle::<Map>::from_handle_read_only(RootsTable::simple_name_dictionary_map(roots))
    }
}

impl GetMap for SimpleNameDictionary {
    #[inline(always)]
    unsafe fn get_map(roots: *mut RootsTable) -> DirectHandle<Map> { SimpleNameDictionary::get_map(roots) }
}

impl SimpleNumberDictionary {
    #[inline]
    pub unsafe fn get_map(roots: *mut RootsTable) -> DirectHandle<Map> {
        DirectHandle::<Map>::from_handle_read_only(RootsTable::simple_number_dictionary_map(roots))
    }
}

impl GetMap for SimpleNumberDictionary {
    #[inline(always)]
    unsafe fn get_map(roots: *mut RootsTable) -> DirectHandle<Map> { SimpleNumberDictionary::get_map(roots) }
}

impl BaseNameDictionaryShape {
    #[inline]
    pub unsafe fn is_match(key: DirectHandle<Name>, other: TaggedObject) -> bool {
        key.deref().base.base.eq(other.base)
    }
}

impl IsMatch<DirectHandle<Name>> for BaseNameDictionaryShape {
    #[inline(always)]
    unsafe fn is_match(key: DirectHandle<Name>, other: TaggedObject) -> bool {
        BaseNameDictionaryShape::is_match(key, other)
    }
}

impl BaseNameDictionaryShape {
    #[inline]
    pub unsafe fn hash(roots: ReadOnlyRoots, key: DirectHandle<Name>) -> u32 { Name::hash(key.arrow().arrow().arrow()) }
}

impl Hash<DirectHandle<Name>> for BaseNameDictionaryShape {
    #[inline(always)]
    unsafe fn hash(roots: ReadOnlyRoots, key: DirectHandle<Name>) -> u32 { BaseNameDictionaryShape::hash(roots, key) }
}

impl BaseNameDictionaryShape {
    #[inline]
    pub unsafe fn hash_for_object(roots: ReadOnlyRoots, other: TaggedObject) -> u32 {
        Name::hash(cast::<TaggedObject, Tagged<Name>, Name, Object>(other).arrow())
    }
}

impl HashForObject for BaseNameDictionaryShape {
    #[inline(always)]
    unsafe fn hash_for_object(roots: ReadOnlyRoots, other: TaggedObject) -> u32 {
        BaseNameDictionaryShape::hash_for_object(roots, other)
    }
}

impl GlobalDictionaryShape {
    #[inline]
    pub unsafe fn is_match(key: DirectHandle<Name>, other: TaggedObject) -> bool {
        key.deref().base.base.eq(PropertyCell::name(
            cast::<TaggedObject, Tagged<PropertyCell>, PropertyCell, Object>(other).arrow(),
        )
        .base
        .base)
    }
}

impl IsMatch<DirectHandle<Name>> for GlobalDictionaryShape {
    #[inline(always)]
    unsafe fn is_match(key: DirectHandle<Name>, other: TaggedObject) -> bool {
        GlobalDictionaryShape::is_match(key, other)
    }
}

impl GlobalDictionaryShape {
    #[inline]
    pub unsafe fn hash_for_object(roots: ReadOnlyRoots, other: TaggedObject) -> u32 {
        Name::hash(
            PropertyCell::name(cast::<TaggedObject, Tagged<PropertyCell>, PropertyCell, Object>(other).arrow()).arrow(),
        )
    }
}

impl HashForObject for GlobalDictionaryShape {
    #[inline(always)]
    unsafe fn hash_for_object(roots: ReadOnlyRoots, other: TaggedObject) -> u32 {
        GlobalDictionaryShape::hash_for_object(roots, other)
    }
}

impl BaseNameDictionaryShape {
    #[inline]
    pub unsafe fn as_handle(isolate: *mut Isolate, key: DirectHandle<Name>) -> DirectHandle<Object> {
        DirectHandle::<Object>::from_direct_handle_name(key)
    }
}

impl AsHandle<DirectHandle<Name>> for BaseNameDictionaryShape {
    #[inline(always)]
    unsafe fn as_handle(isolate: *mut Isolate, key: DirectHandle<Name>) -> DirectHandle<Object> {
        BaseNameDictionaryShape::as_handle(isolate, key)
    }
}

impl BaseNameDictionaryShape {
    #[inline]
    pub unsafe fn as_handle_local_isolate(isolate: *mut LocalIsolate, key: DirectHandle<Name>) -> DirectHandle<Object> {
        DirectHandle::<Object>::from_direct_handle_name(key)
    }
}

impl AsHandle_2<DirectHandle<Name>> for BaseNameDictionaryShape {
    #[inline(always)]
    unsafe fn as_handle(isolate: *mut LocalIsolate, key: DirectHandle<Name>) -> DirectHandle<Object> {
        BaseNameDictionaryShape::as_handle_local_isolate(isolate, key)
    }
}

pub trait DetailsAt_2<Dictionary>: Sized {
    unsafe fn details_at(dict: Tagged<Dictionary>, entry: InternalIndex) -> PropertyDetails;
}

impl GlobalDictionaryShape {
    #[inline]
    pub unsafe fn details_at(dict: Tagged<GlobalDictionary>, entry: InternalIndex) -> PropertyDetails {
        PropertyCell::property_details(GlobalDictionary::cell_at(dict.arrow(), entry).arrow())
    }
}

impl DetailsAt_2<GlobalDictionary> for GlobalDictionaryShape {
    #[inline(always)]
    unsafe fn details_at(dict: Tagged<GlobalDictionary>, entry: InternalIndex) -> PropertyDetails {
        GlobalDictionaryShape::details_at(dict, entry)
    }
}

impl GlobalDictionaryShape {
    #[inline]
    pub unsafe fn details_at_put(dict: Tagged<GlobalDictionary>, entry: InternalIndex, value: PropertyDetails) {
        PropertyCell::update_property_details_except_cell_type(
            GlobalDictionary::cell_at(dict.arrow(), entry).arrow(),
            value,
        );
    }
}

impl DetailsAtPut<GlobalDictionary, (), 0, 0, 0> for GlobalDictionaryShape {
    #[inline(always)]
    unsafe fn details_at_put(dict: Tagged<GlobalDictionary>, entry: InternalIndex, value: PropertyDetails) {
        GlobalDictionaryShape::details_at_put(dict, entry, value)
    }
}

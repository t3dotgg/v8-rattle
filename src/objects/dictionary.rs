// Copyright 2017 the V8 project authors. All rights reserved.
// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/dictionary-inl.h, src/objects/dictionary.h

use std::marker::PhantomData;
use crate::include::v8_source_location::SourceLocation;
use crate::lib::optional::optional_3;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_0, BitField};
use crate::src::base::logging::unreachable;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::local_isolate::LocalIsolate;
use crate::src::handles::handles::{DirectHandle, Handle};
use crate::src::heap::heap_write_barrier::WriteBarrierModeScope;
use crate::src::numbers::hash_seed::HashSeed;
use crate::src::objects::bit_field_group::{BitFieldGroup, New};
use crate::src::objects::casting::{cast, cast_ptr};
use crate::src::objects::compressed_slots::CompressedObjectSlot;
use crate::src::objects::fixed_array::{DEFAULT_MODE, FixedArray, TaggedArrayBase};
use crate::src::objects::hash_table::{ENTRY_KEY_INDEX, Hash, HashTable, HashTableBase, IsMatch, Unwrap};
use crate::src::objects::heap_object::HeapObject;
use crate::src::objects::internal_index::InternalIndex;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::{AsHandle, GetMap, HashForObject, Object, WriteBarrierMode};
use crate::src::objects::property_cell::PropertyCell;
use crate::src::objects::property_details::{PropertyCellType, PropertyDetails};
use crate::src::objects::smi::Smi;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedSmi};
use crate::src::objects::union::Number;
use crate::src::roots::roots::{ReadOnlyRoots, RootsTable, get_read_only_roots};
use crate::src::utils::utils::compute_seeded_hash;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Dictionary<Derived, Shape> {
    pub base: HashTable<Derived, Shape>,
    pub _of: PhantomData<(Derived, Shape)>,
}

rt::derives!([Derived: Copy, Shape: Copy] Dictionary<Derived, Shape>, base: HashTable<Derived, Shape>);

pub const IS_ORDERED_DICTIONARY_TYPE: bool = false;

impl<Derived: Copy, Shape: Copy> Dictionary<Derived, Shape> {
    /// Attempt to shrink the dictionary after deletion of key.
    #[inline]
    pub unsafe fn shrink<T: Copy>(isolate: Ptr<Isolate>, dictionary: T) -> T
    where
        HashTable<Derived, Shape>: Shrink<T>,
    {
        <HashTable<Derived, Shape> as Shrink<T>>::shrink(isolate, dictionary, 0)
    }

    /// Returns {} if we would be reading out of the bounds of the object.
    #[inline]
    pub unsafe fn try_value_at<const N: i32, const M: i32, const K: i32>(
        &self,
        entry: InternalIndex,
    ) -> optional_3<TaggedObject>
    where
        Self: ValueAt,
    {
        // We can read length() in a non-atomic way since we are reading an
        // initialized object which is not pending allocation.
        if HashTable::<Derived, Shape>::entry_to_index::<N, M>(entry).wrapping_add(K) as u32
            >= *Ptr::to(&mut self.ulength()).value_move()
        {
            return optional_3::new();
        }
        optional_3::from_value(<Self as ValueAt>::value_at(self, entry))
    }

    /// Set the value for entry.
    #[inline]
    pub unsafe fn value_at_put<const N: i32, const M: i32, const K: i32>(
        &self,
        entry: InternalIndex,
        value: TaggedObject,
        write_barrier_mode: WriteBarrierMode,
    ) {
        self.set_value(
            HashTable::<Derived, Shape>::entry_to_index::<N, M>(entry).wrapping_add(K) as u32,
            value,
            write_barrier_mode,
        );
    }

    /// Returns the property details for the property at entry.
    #[inline]
    pub unsafe fn details_at(&self, entry: InternalIndex) -> PropertyDetails
    where
        Shape: DetailsAtWithDict<Derived>,
    {
        <Shape as DetailsAtWithDict<Derived>>::details_at(
            cast_ptr::<Derived, _, Tagged<Dictionary<Derived, Shape>>>(self.p(), SourceLocation::current_if_debug()),
            entry,
        )
    }

    /// Set the details for entry.
    #[inline]
    pub unsafe fn details_at_put<T: Copy, U: Copy, const N: i32, const M: i32, const K: i32>(
        &self,
        entry: InternalIndex,
        value: PropertyDetails,
    ) where
        T: DetailsAtPut<Derived, U, N, M, K>,
    {
        <T as DetailsAtPut<Derived, U, N, M, K>>::details_at_put(
            cast_ptr::<Derived, _, Tagged<Dictionary<Derived, Shape>>>(self.p(), SourceLocation::current_if_debug()),
            entry,
            value,
        );
    }

    #[inline]
    pub unsafe fn clear_entry<
        const N: i32,
        const M: i32,
        const K: i32,
        const L: bool,
        T: Copy,
        U: Copy,
        const N2: i32,
        const N2_2: i32,
        const N2_3: i32,
    >(
        &self,
        entry: InternalIndex,
    ) where
        T: DetailsAtPut<Derived, U, N2, N2_2, N2_3>,
    {
        let no_gc = DisallowGarbageCollection::new();
        let the_hole = TaggedObject::from_tagged_impl(get_read_only_roots().the_hole_value().base.base.base);
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        cast_ptr::<Derived, _, Tagged<Dictionary<Derived, Shape>>>(self.p(), SourceLocation::current_if_debug())
            .arrow()
            .cast::<Self>()
            .set_entry_with_mode::<N, M, K, L, T, U, N2, N2_2, N2_3>(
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
    pub unsafe fn set_entry<
        const N: i32,
        const M: i32,
        const K: i32,
        const L: bool,
        T: Copy,
        U: Copy,
        const N2: i32,
        const N2_2: i32,
        const N2_3: i32,
    >(
        &self,
        entry: InternalIndex,
        key: TaggedObject,
        value: TaggedObject,
        details: PropertyDetails,
    ) where
        T: DetailsAtPut<Derived, U, N2, N2_2, N2_3>,
    {
        let no_gc = DisallowGarbageCollection::new();
        rt::object!(WriteBarrierModeScope, mut write_barrier_scope = self.get_write_barrier_mode(no_gc));
        cast_ptr::<Derived, _, Tagged<Dictionary<Derived, Shape>>>(self.p(), SourceLocation::current_if_debug())
            .arrow()
            .cast::<Self>()
            .set_entry_with_mode::<N, M, K, L, T, U, N2, N2_2, N2_3>(
                entry,
                key,
                value,
                details,
                write_barrier_scope.deref(),
                no_gc,
            );
    }

    #[inline]
    pub unsafe fn set_entry_with_mode<
        const N: i32,
        const M: i32,
        const K: i32,
        const L: bool,
        T: Copy,
        U: Copy,
        const N2: i32,
        const N2_2: i32,
        const N2_3: i32,
    >(
        &self,
        entry: InternalIndex,
        key: TaggedObject,
        value: TaggedObject,
        details: PropertyDetails,
        mode: WriteBarrierMode,
        no_gc: DisallowGarbageCollection,
    ) where
        T: DetailsAtPut<Derived, U, N2, N2_2, N2_3>,
    {
        // DCHECK(Dictionary::ENTRY_SIZE == 2 || Dictionary::ENTRY_SIZE == 3);
        // DCHECK(!is_name(key) || details.dictionary_index() > 0 || !Shape::HAS_DETAILS);
        let index = HashTable::<Derived, Shape>::entry_to_index::<N, M>(entry);
        self.set_value(index.wrapping_add(ENTRY_KEY_INDEX) as u32, key, mode);
        self.set_value(index.wrapping_add(K) as u32, value, mode);
        if L {
            self.details_at_put::<T, U, N2, N2_2, N2_3>(entry, details);
        }
    }

    /// Garbage collection support.
    #[inline]
    pub unsafe fn raw_field_of_value_at<const N: i32, const M: i32, const K: i32>(
        &self,
        entry: InternalIndex,
    ) -> CompressedObjectSlot {
        self.raw_field_of_element_at(HashTable::<Derived, Shape>::entry_to_index::<N, M>(entry).wrapping_add(K) as u32)
    }
}

pub trait Shrink<T>: Sized {
    unsafe fn shrink(isolate: Ptr<Isolate>, table: T, additional_capacity: i32) -> T;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BaseDictionaryShape<Key> {
    pub _empty: u8,
    pub _of: PhantomData<Key>,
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
    pub _of: PhantomData<(Derived, Shape)>,
}

rt::derives!([Derived: Copy, Shape: Copy] BaseNameDictionary<Derived, Shape>, base: Dictionary<Derived, Shape>);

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

rt::forward!(SimpleNameDictionaryShape as DetailsAtWithDict<SimpleNameDictionary>: details_at(dict: Tagged<SimpleNameDictionary>, entry: InternalIndex) -> PropertyDetails = Self::details_at);
rt::forward!(SimpleNameDictionaryShape as DetailsAtPut<SimpleNameDictionary, (), 0, 0, 0>: details_at_put(dict: Tagged<SimpleNameDictionary>, entry: InternalIndex, value: PropertyDetails) = Self::details_at_put);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleNameDictionary {
    pub base: Dictionary<SimpleNameDictionary, SimpleNameDictionaryShape>,
}

rt::derives!(SimpleNameDictionary, base: Dictionary<SimpleNameDictionary, SimpleNameDictionaryShape>);

impl SimpleNameDictionary {
    pub const ENTRY_VALUE_INDEX: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameDictionary {
    pub base: BaseNameDictionary<NameDictionary, NameDictionaryShape>,
}

rt::derives!(NameDictionary, base: BaseNameDictionary<NameDictionary, NameDictionaryShape>);

/// Note: Flags are stored as smi, so only 31 bits are usable.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NameDictionaryFlags {
    pub base: BitFieldGroup<NameDictionaryFlags, u32>,
}

rt::derives!(NameDictionaryFlags, base: BitFieldGroup<NameDictionaryFlags, u32>);

impl NameDictionary {
    pub const FLAGS_INDEX: i32 = BaseNameDictionary::<Self, NameDictionaryShape>::OBJECT_HASH_INDEX + 1;

    pub const ENTRY_VALUE_INDEX: i32 = 1;

    pub const ENTRY_DETAILS_INDEX: i32 = 2;

    pub const INITIAL_CAPACITY: i32 = 2;
}

impl NameDictionaryFlags {
    #[inline]
    pub unsafe fn new(p1: u32) -> Self { Self { base: BitFieldGroup::from_value(p1) } }
}

impl NameDictionary {
    pub const FLAGS_DEFAULT: i32 = 0;
}

rt::forward!(NameDictionaryFlags as New<u32>: new(p1: u32) -> Self = Self::new);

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

rt::derives!(GlobalDictionary, base: BaseNameDictionary<GlobalDictionary, GlobalDictionaryShape>);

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

rt::forward!(SimpleNumberDictionaryShape as DetailsAtWithDict<SimpleNumberDictionary>: details_at(dict: Tagged<SimpleNumberDictionary>, entry: InternalIndex) -> PropertyDetails = Self::details_at);
rt::forward!(SimpleNumberDictionaryShape as DetailsAtPut<SimpleNumberDictionary, (), 0, 0, 0>: details_at_put(dict: Tagged<SimpleNumberDictionary>, entry: InternalIndex, value: PropertyDetails) = Self::details_at_put);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SimpleNumberDictionary {
    pub base: Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>,
}

rt::derives!(SimpleNumberDictionary, base: Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape>);

impl SimpleNumberDictionary {
    pub const ENTRY_VALUE_INDEX: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumberDictionary {
    pub base: Dictionary<NumberDictionary, NumberDictionaryShape>,
}

rt::derives!(NumberDictionary, base: Dictionary<NumberDictionary, NumberDictionaryShape>);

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
    pub _of: PhantomData<Dictionary>,
}

impl<Dictionary: Copy> EnumIndexComparator<Dictionary> {
    #[inline]
    pub unsafe fn new(dict: Tagged<Dictionary>) -> Self { Self { dict, _of: PhantomData } }

    #[inline]
    pub unsafe fn call<T: Copy>(&self, a: u32, b: u32) -> bool
    where
        self::Dictionary<Dictionary, T>: DetailsAt,
    {
        let details_a = <self::Dictionary<Dictionary, T> as DetailsAt>::details_at(
            &self.dict.arrow().cast::<self::Dictionary<Dictionary, T>>(),
            InternalIndex::new(TaggedSmi::with_ptr(a as usize).value() as usize),
        );
        let details_b = <self::Dictionary<Dictionary, T> as DetailsAt>::details_at(
            &self.dict.arrow().cast::<self::Dictionary<Dictionary, T>>(),
            InternalIndex::new(TaggedSmi::with_ptr(b as usize).value() as usize),
        );
        details_a.dictionary_index() < details_b.dictionary_index()
    }
}

pub trait DetailsAt: Sized {
    unsafe fn details_at(&self, entry: InternalIndex) -> PropertyDetails;
}

impl Dictionary<GlobalDictionary, GlobalDictionaryShape> {
    // Include the non-inl header before the rest of the headers.

    // Has to be the last include (doesn't have include guards):

    #[inline]
    pub unsafe fn value_at(&self, entry: InternalIndex) -> TaggedObject {
        self.get(
            HashTable::<GlobalDictionary, GlobalDictionaryShape>::entry_to_index::<
                { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_SIZE },
                { HashTable::<GlobalDictionary, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
            >(entry)
            .wrapping_add(BaseNameDictionary::<GlobalDictionary, GlobalDictionaryShape>::ENTRY_VALUE_INDEX)
                as u32,
        )
    }

    #[inline]
    pub unsafe fn clear_entry_global_dictionary(&self, entry: InternalIndex) {
        let no_gc = DisallowGarbageCollection::new();
        let the_hole = TaggedObject::from_tagged_impl(get_read_only_roots().the_hole_value().base.base.base);
        let details = PropertyDetails::empty(PropertyCellType::NO_CELL);
        cast_ptr::<GlobalDictionary, _, Tagged<Dictionary<GlobalDictionary, GlobalDictionaryShape>>>(
            self.p(),
            SourceLocation::current_if_debug(),
        )
        .set_entry_with_mode(entry, the_hole, the_hole, details, WriteBarrierMode::SKIP_WRITE_BARRIER, no_gc);
    }

    #[inline]
    pub unsafe fn set_entry_global_dictionary(
        &self,
        entry: InternalIndex,
        key: TaggedObject,
        value: TaggedObject,
        details: PropertyDetails,
    ) {
        let no_gc = DisallowGarbageCollection::new();
        rt::object!(WriteBarrierModeScope, mut write_barrier_scope = self.get_write_barrier_mode(no_gc));
        cast_ptr::<GlobalDictionary, _, Tagged<Dictionary<GlobalDictionary, GlobalDictionaryShape>>>(
            self.p(),
            SourceLocation::current_if_debug(),
        )
        .set_entry_with_mode(entry, key, value, details, write_barrier_scope.deref(), no_gc);
    }
}

impl Dictionary<NameDictionary, NameDictionaryShape> {
    #[inline]
    pub unsafe fn value_at(&self, entry: InternalIndex) -> TaggedObject {
        self.get(
            HashTable::<NameDictionary, NameDictionaryShape>::entry_to_index::<
                { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            >(entry)
            .wrapping_add(NameDictionary::ENTRY_VALUE_INDEX) as u32,
        )
    }

    #[inline]
    pub unsafe fn details_at_name_dictionary(&self, entry: InternalIndex) -> PropertyDetails {
        BaseDictionaryShape::<DirectHandle<Name>>::details_at::<
            _,
            NameDictionaryShape,
            { HashTable::<NameDictionary, NameDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NameDictionary, NameDictionaryShape>::ELEMENTS_START_INDEX },
            { NameDictionary::ENTRY_DETAILS_INDEX },
        >(
            cast_ptr::<NameDictionary, _, Tagged<Dictionary<NameDictionary, NameDictionaryShape>>>(
                self.p(),
                SourceLocation::current_if_debug(),
            ),
            entry,
        )
    }
}

impl Dictionary<NumberDictionary, NumberDictionaryShape> {
    #[inline]
    pub unsafe fn value_at(&self, entry: InternalIndex) -> TaggedObject {
        self.get(
            HashTable::<NumberDictionary, NumberDictionaryShape>::entry_to_index::<
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
                { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            >(entry)
            .wrapping_add(NumberDictionary::ENTRY_VALUE_INDEX) as u32,
        )
    }

    #[inline]
    pub unsafe fn details_at_number_dictionary(&self, entry: InternalIndex) -> PropertyDetails {
        BaseDictionaryShape::<u32>::details_at::<
            _,
            NumberDictionaryShape,
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ENTRY_SIZE },
            { HashTable::<NumberDictionary, NumberDictionaryShape>::ELEMENTS_START_INDEX },
            { NumberDictionary::ENTRY_DETAILS_INDEX },
        >(
            cast_ptr::<NumberDictionary, _, Tagged<Dictionary<NumberDictionary, NumberDictionaryShape>>>(
                self.p(),
                SourceLocation::current_if_debug(),
            ),
            entry,
        )
    }
}

impl Dictionary<SimpleNameDictionary, SimpleNameDictionaryShape> {
    #[inline]
    pub unsafe fn value_at(&self, entry: InternalIndex) -> TaggedObject {
        self.get(
            HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::entry_to_index::<
                { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ENTRY_SIZE },
                { HashTable::<SimpleNameDictionary, SimpleNameDictionaryShape>::ELEMENTS_START_INDEX },
            >(entry)
            .wrapping_add(SimpleNameDictionary::ENTRY_VALUE_INDEX) as u32,
        )
    }
}

impl Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape> {
    #[inline]
    pub unsafe fn value_at(&self, entry: InternalIndex) -> TaggedObject {
        self.get(
            HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::entry_to_index::<
                { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ENTRY_SIZE },
                { HashTable::<SimpleNumberDictionary, SimpleNumberDictionaryShape>::ELEMENTS_START_INDEX },
            >(entry)
            .wrapping_add(SimpleNumberDictionary::ENTRY_VALUE_INDEX) as u32,
        )
    }
}

rt::forward!(Dictionary<GlobalDictionary, GlobalDictionaryShape> as ValueAt: value_at(&self, entry: InternalIndex) -> TaggedObject = Self::value_at);
rt::forward!(Dictionary<NameDictionary, NameDictionaryShape> as ValueAt: value_at(&self, entry: InternalIndex) -> TaggedObject = Self::value_at);
rt::forward!(Dictionary<NumberDictionary, NumberDictionaryShape> as ValueAt: value_at(&self, entry: InternalIndex) -> TaggedObject = Self::value_at);
rt::forward!(Dictionary<SimpleNameDictionary, SimpleNameDictionaryShape> as ValueAt: value_at(&self, entry: InternalIndex) -> TaggedObject = Self::value_at);
rt::forward!(Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape> as ValueAt: value_at(&self, entry: InternalIndex) -> TaggedObject = Self::value_at);

pub trait ValueAt: Sized {
    unsafe fn value_at(&self, entry: InternalIndex) -> TaggedObject;
}

pub trait DetailsAtWithDict<Dictionary>: Sized {
    unsafe fn details_at(dict: Tagged<Dictionary>, entry: InternalIndex) -> PropertyDetails;
}

rt::forward!(Dictionary<GlobalDictionary, GlobalDictionaryShape> as DetailsAt: details_at(&self, entry: InternalIndex) -> PropertyDetails = Self::details_at);
rt::forward!(Dictionary<SimpleNameDictionary, SimpleNameDictionaryShape> as DetailsAt: details_at(&self, entry: InternalIndex) -> PropertyDetails = Self::details_at);
rt::forward!(Dictionary<SimpleNumberDictionary, SimpleNumberDictionaryShape> as DetailsAt: details_at(&self, entry: InternalIndex) -> PropertyDetails = Self::details_at);
rt::forward!(Dictionary<NameDictionary, NameDictionaryShape> as DetailsAt: details_at(&self, entry: InternalIndex) -> PropertyDetails = Self::details_at_name_dictionary);
rt::forward!(Dictionary<NumberDictionary, NumberDictionaryShape> as DetailsAt: details_at(&self, entry: InternalIndex) -> PropertyDetails = Self::details_at_number_dictionary);

pub trait DetailsAtPut<T, U, const N: i32, const M: i32, const K: i32>: Sized {
    unsafe fn details_at_put(dict: Tagged<T>, entry: InternalIndex, value: PropertyDetails);
}

impl<Derived: Copy, Shape: Copy> BaseNameDictionary<Derived, Shape> {
    #[inline]
    pub unsafe fn set_next_enumeration_index(&self, index: i32) {
        // DCHECK_LT(0, index);
        self.set(NEXT_ENUMERATION_INDEX_INDEX as u32, Smi::from_int(index));
    }

    /// Accessors for next enumeration index.
    #[inline]
    pub unsafe fn next_enumeration_index(&self) -> i32 { Smi::to_int(self.get(NEXT_ENUMERATION_INDEX_INDEX as u32)) }

    #[inline]
    pub unsafe fn set_hash<const N: i32>(&self, hash: i32) {
        // DCHECK(PropertyArray::HashField::is_valid(hash));
        self.set(N as u32, Smi::from_int(hash));
    }

    #[inline]
    pub unsafe fn hash<const N: i32>(&self) -> i32 {
        let hash_obj = self.get(N as u32);
        let hash = Smi::to_int(hash_obj);
        // DCHECK(PropertyArray::HashField::is_valid(hash));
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
    pub unsafe fn requires_slow_elements(&self) -> bool {
        let max_index_object = self.get(Self::MAX_NUMBER_KEY_INDEX as u32);
        if !HeapObject::is_smi_object(max_index_object) {
            return false;
        }
        0 != (Smi::to_uint(max_index_object) & Self::REQUIRES_SLOW_ELEMENTS_MASK as u32)
    }

    /// Get the value of the max number key that has been added to this
    /// dictionary.  max_number_key can only be called if
    /// requires_slow_elements returns false.
    #[inline]
    pub unsafe fn max_number_key(&self) -> u32 {
        rt::dcheck!(!self.requires_slow_elements());
        let max_index_object = self.get(Self::MAX_NUMBER_KEY_INDEX as u32);
        if !HeapObject::is_smi_object(max_index_object) {
            return 0;
        }
        let value = Smi::to_uint(max_index_object);
        value >> Self::REQUIRES_SLOW_ELEMENTS_TAG_SIZE
    }

    #[inline]
    pub unsafe fn set_requires_slow_elements(&self) {
        <TaggedArrayBase<FixedArray, Object>>::set(
            self,
            Self::MAX_NUMBER_KEY_INDEX as u32,
            Smi::from_int(Self::REQUIRES_SLOW_ELEMENTS_MASK),
        );
    }
}

impl<Key: Copy> BaseDictionaryShape<Key> {
    #[inline]
    // DCHECK(entry.is_found());
    pub unsafe fn details_at<Dictionary: Copy, T: Copy, const N: i32, const M: i32, const K: i32>(
        dict: Tagged<Dictionary>,
        entry: InternalIndex,
    ) -> PropertyDetails {
        PropertyDetails::from_smi(cast::<Smi, Object, _, _>(
            dict.arrow()
                .cast::<TaggedArrayBase<FixedArray, Object>>()
                .get(HashTable::<Dictionary, T>::entry_to_index::<N, M>(entry).wrapping_add(K) as u32),
        ))
    }

    #[inline]
    pub unsafe fn details_at_put<Dictionary: Copy, T: Copy, const N: i32, const M: i32, const K: i32>(
        dict: Tagged<Dictionary>,
        entry: InternalIndex,
        value: PropertyDetails,
    ) {
        dict.arrow()
            .cast::<TaggedArrayBase<FixedArray, Object>>()
            .set(HashTable::<Dictionary, T>::entry_to_index::<N, M>(entry).wrapping_add(K) as u32, value.as_smi());
    }
}

impl<Dictionary: Copy, Key: Copy, T: Copy, const N: i32, const M: i32, const K: i32>
    DetailsAtPut<Dictionary, T, N, M, K> for BaseDictionaryShape<Key>
{
    #[inline(always)]
    unsafe fn details_at_put(dict: Tagged<Dictionary>, entry: InternalIndex, value: PropertyDetails) {
        BaseDictionaryShape::<Key>::details_at_put::<Dictionary, T, N, M, K>(dict, entry, value)
    }
}

impl GlobalDictionaryShape {
    #[inline]
    pub unsafe fn unwrap(object: TaggedObject) -> TaggedObject {
        TaggedObject::from_tagged_impl(cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(object).name().base.base)
    }
}

rt::forward!(GlobalDictionaryShape as Unwrap: unwrap(object: TaggedObject) -> TaggedObject = Self::unwrap);

impl GlobalDictionary {
    #[inline]
    pub unsafe fn get_map(roots: Ptr<RootsTable>) -> DirectHandle<Map> {
        DirectHandle::from_handle_read_only(roots.global_dictionary_map())
    }
}

rt::forward!(GlobalDictionary as GetMap: get_map(roots: Ptr<RootsTable>) -> DirectHandle<Map> = Self::get_map);

impl NameDictionary {
    #[inline]
    pub unsafe fn name_at(&self, entry: InternalIndex) -> Tagged<Name> {
        cast::<Name, Object, _, _>(self.key_at::<{ HashTable::<Self, NameDictionaryShape>::ENTRY_SIZE }, { HashTable::<Self, NameDictionaryShape>::ELEMENTS_START_INDEX }>(entry))
    }

    #[inline]
    pub unsafe fn get_map(roots: Ptr<RootsTable>) -> DirectHandle<Map> {
        DirectHandle::from_handle_read_only(roots.name_dictionary_map())
    }
}

rt::forward!(NameDictionary as GetMap: get_map(roots: Ptr<RootsTable>) -> DirectHandle<Map> = Self::get_map);

impl NameDictionary {
    #[inline]
    pub unsafe fn flags(&self) -> NameDictionaryFlags {
        NameDictionaryFlags::new(Smi::to_int(self.get(Self::FLAGS_INDEX as u32)) as u32)
    }

    #[inline]
    pub unsafe fn set_flags(&self, flags: NameDictionaryFlags) {
        self.set(Self::FLAGS_INDEX as u32, Smi::from_int(flags.value() as i32));
    }

    #[inline]
    pub unsafe fn set_may_have_interesting_properties(&self, value: bool) {
        self.set_flags(
            self.flags()
                .with::<bool, 0, 1, { <BitField<bool, 0, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_0 }, 0, 0>(value),
        );
    }
}

impl GlobalDictionary {
    #[inline]
    // DCHECK(is_property_cell(KeyAt(entry)));
    pub unsafe fn cell_at(&self, entry: InternalIndex) -> Tagged<PropertyCell> {
        cast::<PropertyCell, Object, _, _>(self.key_at::<{ HashTable::<Self, GlobalDictionaryShape>::ENTRY_SIZE }, { HashTable::<Self, GlobalDictionaryShape>::ELEMENTS_START_INDEX }>(entry))
    }

    #[inline]
    pub unsafe fn name_at(&self, entry: InternalIndex) -> Tagged<Name> { self.cell_at(entry).name() }

    #[inline]
    pub unsafe fn value_at(&self, entry: InternalIndex) -> TaggedObject { self.cell_at(entry).value() }

    #[inline]
    pub unsafe fn set_entry(
        &self,
        entry: InternalIndex,
        key: TaggedObject,
        value: TaggedObject,
        details: PropertyDetails,
    ) {
        let no_gc = DisallowGarbageCollection::new();
        self.set_entry_with_mode(entry, key, value, details, WriteBarrierMode::UPDATE_WRITE_BARRIER, no_gc);
    }

    #[inline]
    pub unsafe fn set_entry_with_mode(
        &self,
        entry: InternalIndex,
        key: TaggedObject,
        value: TaggedObject,
        details: PropertyDetails,
        mode: WriteBarrierMode,
        no_gc: DisallowGarbageCollection,
    ) {
        // DCHECK_EQ(key, Cast<PropertyCell>(value)->name());
        self.set_value(
            (HashTable::<Self, GlobalDictionaryShape>::entry_to_index::<
                { HashTable::<Self, GlobalDictionaryShape>::ENTRY_SIZE },
                { HashTable::<Self, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
            >(entry)
                + ENTRY_KEY_INDEX) as u32,
            value,
            mode,
        );
        self.details_at_put::<GlobalDictionaryShape, (), 0, 0, 0>(entry, details);
    }

    #[inline]
    pub unsafe fn clear_entry(&self, entry: InternalIndex) {
        let the_hole = Tagged::from_tagged_read_only(get_read_only_roots().the_hole_value());
        self.set_value(
            (HashTable::<Self, GlobalDictionaryShape>::entry_to_index::<
                { HashTable::<Self, GlobalDictionaryShape>::ENTRY_SIZE },
                { HashTable::<Self, GlobalDictionaryShape>::ELEMENTS_START_INDEX },
            >(entry)
                + ENTRY_KEY_INDEX) as u32,
            TaggedObject::from_tagged_impl(the_hole.base.base),
            DEFAULT_MODE,
        );
    }

    #[inline]
    pub unsafe fn value_at_put(&self, entry: InternalIndex, value: TaggedObject) {
        self.set_value(
            HashTable::<Self, GlobalDictionaryShape>::entry_to_index::<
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
        key == rt::f64_to_u32(Object::number_value(cast::<Number, Object, _, _>(other)))
    }
}

rt::forward!(NumberDictionaryBaseShape as IsMatch<u32>: is_match(key: u32, other: TaggedObject) -> bool = Self::is_match);

impl NumberDictionaryBaseShape {
    #[inline]
    pub unsafe fn hash(roots: ReadOnlyRoots, key: u32) -> u32 {
        compute_seeded_hash(key, HashSeed::from_read_only_roots(roots).seed())
    }
}

rt::forward!(NumberDictionaryBaseShape as Hash<u32>: hash(roots: ReadOnlyRoots, key: u32) -> u32 = Self::hash);

impl NumberDictionaryBaseShape {
    #[inline]
    // DCHECK(IsNumber(other));
    pub unsafe fn hash_for_object(roots: ReadOnlyRoots, other: TaggedObject) -> u32 {
        compute_seeded_hash(
            rt::f64_to_u32(Object::number_value(cast::<Number, Object, _, _>(other))),
            HashSeed::from_read_only_roots(roots).seed(),
        )
    }
}

rt::forward!(NumberDictionaryBaseShape as HashForObject: hash_for_object(roots: ReadOnlyRoots, other: TaggedObject) -> u32 = Self::hash_for_object);

impl NumberDictionaryBaseShape {
    #[inline]
    pub unsafe fn as_handle(isolate: Ptr<Isolate>, key: u32) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::from_handle_number(isolate.factory().new_number_from_uint_young(key))
    }
}

rt::forward!(NumberDictionaryBaseShape as AsHandle<Isolate, u32>: as_handle(isolate: Ptr<Isolate>, key: u32) -> DirectHandle<Object, Handle<Object>> = Self::as_handle);

impl NumberDictionaryBaseShape {
    #[inline]
    pub unsafe fn as_handle_local_isolate(
        isolate: Ptr<LocalIsolate>,
        key: u32,
    ) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::from_handle_number(isolate.factory().new_number_from_uint_old(key))
    }
}

rt::forward!(NumberDictionaryBaseShape as AsHandle<LocalIsolate, u32>: as_handle(isolate: Ptr<LocalIsolate>, key: u32) -> DirectHandle<Object, Handle<Object>> = Self::as_handle_local_isolate);

impl NumberDictionary {
    #[inline]
    pub unsafe fn get_map(roots: Ptr<RootsTable>) -> DirectHandle<Map> {
        DirectHandle::from_handle_read_only(roots.number_dictionary_map())
    }
}

rt::forward!(NumberDictionary as GetMap: get_map(roots: Ptr<RootsTable>) -> DirectHandle<Map> = Self::get_map);

impl SimpleNameDictionary {
    #[inline]
    pub unsafe fn get_map(roots: Ptr<RootsTable>) -> DirectHandle<Map> {
        DirectHandle::from_handle_read_only(roots.simple_name_dictionary_map())
    }
}

rt::forward!(SimpleNameDictionary as GetMap: get_map(roots: Ptr<RootsTable>) -> DirectHandle<Map> = Self::get_map);

impl SimpleNumberDictionary {
    #[inline]
    pub unsafe fn get_map(roots: Ptr<RootsTable>) -> DirectHandle<Map> {
        DirectHandle::from_handle_read_only(roots.simple_number_dictionary_map())
    }
}

rt::forward!(SimpleNumberDictionary as GetMap: get_map(roots: Ptr<RootsTable>) -> DirectHandle<Map> = Self::get_map);

impl BaseNameDictionaryShape {
    #[inline]
    // DCHECK(is_the_hole(other) || is_unique_name(Cast<Name>(other)));
    // DCHECK(is_unique_name(*key));
    pub unsafe fn is_match(key: DirectHandle<Name>, other: TaggedObject) -> bool {
        key.deref().base.base.eq(other.base)
    }
}

rt::forward!(BaseNameDictionaryShape as IsMatch<DirectHandle<Name>>: is_match(key: DirectHandle<Name>, other: TaggedObject) -> bool = Self::is_match);

impl BaseNameDictionaryShape {
    #[inline]
    // DCHECK(is_unique_name(*key));
    pub unsafe fn hash(roots: ReadOnlyRoots, key: DirectHandle<Name>) -> u32 { key.hash() }
}

rt::forward!(BaseNameDictionaryShape as Hash<DirectHandle<Name>>: hash(roots: ReadOnlyRoots, key: DirectHandle<Name>) -> u32 = Self::hash);

impl BaseNameDictionaryShape {
    #[inline]
    // DCHECK(is_unique_name(other));
    pub unsafe fn hash_for_object(roots: ReadOnlyRoots, other: TaggedObject) -> u32 {
        cast::<Name, Object, _, Tagged<Name>>(other).hash()
    }
}

rt::forward!(BaseNameDictionaryShape as HashForObject: hash_for_object(roots: ReadOnlyRoots, other: TaggedObject) -> u32 = Self::hash_for_object);

impl GlobalDictionaryShape {
    #[inline]
    // DCHECK(is_unique_name(*key));
    // DCHECK(is_unique_name(Cast<PropertyCell>(other)->name()));
    pub unsafe fn is_match(key: DirectHandle<Name>, other: TaggedObject) -> bool {
        key.deref().base.base.eq(cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(other).name().base.base)
    }
}

rt::forward!(GlobalDictionaryShape as IsMatch<DirectHandle<Name>>: is_match(key: DirectHandle<Name>, other: TaggedObject) -> bool = Self::is_match);

impl GlobalDictionaryShape {
    #[inline]
    pub unsafe fn hash_for_object(roots: ReadOnlyRoots, other: TaggedObject) -> u32 {
        cast::<PropertyCell, Object, _, Tagged<PropertyCell>>(other).name().hash()
    }
}

rt::forward!(GlobalDictionaryShape as HashForObject: hash_for_object(roots: ReadOnlyRoots, other: TaggedObject) -> u32 = Self::hash_for_object);

impl BaseNameDictionaryShape {
    #[inline]
    // DCHECK(is_unique_name(*key));
    pub unsafe fn as_handle(isolate: Ptr<Isolate>, key: DirectHandle<Name>) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::from_direct_handle_name(key)
    }
}

rt::forward!(BaseNameDictionaryShape as AsHandle<Isolate, DirectHandle<Name>>: as_handle(isolate: Ptr<Isolate>, key: DirectHandle<Name>) -> DirectHandle<Object, Handle<Object>> = Self::as_handle);

impl BaseNameDictionaryShape {
    #[inline]
    // DCHECK(is_unique_name(*key));
    pub unsafe fn as_handle_local_isolate(
        isolate: Ptr<LocalIsolate>,
        key: DirectHandle<Name>,
    ) -> DirectHandle<Object, Handle<Object>> {
        DirectHandle::from_direct_handle_name(key)
    }
}

rt::forward!(BaseNameDictionaryShape as AsHandle<LocalIsolate, DirectHandle<Name>>: as_handle(isolate: Ptr<LocalIsolate>, key: DirectHandle<Name>) -> DirectHandle<Object, Handle<Object>> = Self::as_handle_local_isolate);

impl GlobalDictionaryShape {
    #[inline]
    // DCHECK(entry.is_found());
    pub unsafe fn details_at(dict: Tagged<GlobalDictionary>, entry: InternalIndex) -> PropertyDetails {
        dict.cell_at(entry).property_details()
    }
}

rt::forward!(GlobalDictionaryShape as DetailsAtWithDict<GlobalDictionary>: details_at(dict: Tagged<GlobalDictionary>, entry: InternalIndex) -> PropertyDetails = Self::details_at);

impl GlobalDictionaryShape {
    #[inline]
    pub unsafe fn details_at_put(dict: Tagged<GlobalDictionary>, entry: InternalIndex, value: PropertyDetails) {
        // DCHECK(entry.is_found());
        dict.cell_at(entry).update_property_details_except_cell_type(value);
    }
}

rt::forward!(GlobalDictionaryShape as DetailsAtPut<GlobalDictionary, (), 0, 0, 0>: details_at_put(dict: Tagged<GlobalDictionary>, entry: InternalIndex, value: PropertyDetails) = Self::details_at_put);

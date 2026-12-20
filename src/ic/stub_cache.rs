// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/stub-cache.cc, src/ic/stub-cache.h

use crate::lib::algorithm::FILL;
use crate::src::base::bit_field::BIT_FIELD_SHIFT_2;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::execution::isolate::Isolate;
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::objects::casting::cast;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::tagged_value::{StrongTaggedValue, TaggedValue};
use crate::src::objects::union::MaybeObject;

// The stub cache is used for megamorphic property accesses.
// It maps (map, name, type) to property access handlers. The cache does not
// need explicit invalidation when a prototype chain is modified, since the
// handlers verify the chain.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SCTableReference {
    pub address: usize,
}

impl SCTableReference {
    #[inline]
    pub unsafe fn address(self) -> usize { self.address }

    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { address } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StubCache {
    pub primary: [StubCacheEntry; StubCache::PRIMARY_TABLE_SIZE as usize],
    pub secondary: [StubCacheEntry; StubCache::SECONDARY_TABLE_SIZE as usize],
    pub isolate: *mut Isolate,
}
const _: () = assert!(
    StubCache::PRIMARY_TABLE_SIZE > 0 && (StubCache::PRIMARY_TABLE_SIZE & (StubCache::PRIMARY_TABLE_SIZE - 1)) == 0
);
const _: () = assert!(
    StubCache::SECONDARY_TABLE_SIZE > 0
        && (StubCache::SECONDARY_TABLE_SIZE & (StubCache::SECONDARY_TABLE_SIZE - 1)) == 0
);

/// An entry is either empty (all fields zero, i.e. Smi::zero()) or holds a
/// valid name, handler and map. Generated code and Get() only read {value}
/// after both {key} and {map} matched, which never happens for an empty
/// entry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StubCacheEntry {
    /// {key} is a tagged Name pointer.
    pub key: StrongTaggedValue,
    /// {value} is a tagged heap object reference (weak or strong), equivalent
    /// to a Tagged<MaybeObject>'s payload.
    pub value: TaggedValue,
    /// {map} is a tagged Map pointer.
    pub map: StrongTaggedValue,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum StubCacheTable {
    Primary,
    Secondary,
}

impl StubCacheEntry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { key: StrongTaggedValue::new(), value: TaggedValue::new(), map: StrongTaggedValue::new() }
    }
}

impl StubCacheTable {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::Secondary as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl StubCache {
    #[inline]
    pub unsafe fn key_reference(this: *mut Self, table: StubCacheTable) -> SCTableReference {
        SCTableReference::new(&raw mut (*Self::first_entry(this, table)).key as usize)
    }

    #[inline]
    pub unsafe fn map_reference(this: *mut Self, table: StubCacheTable) -> SCTableReference {
        SCTableReference::new(&raw mut (*Self::first_entry(this, table)).map as usize)
    }

    #[inline]
    pub unsafe fn value_reference(this: *mut Self, table: StubCacheTable) -> SCTableReference {
        SCTableReference::new(&raw mut (*Self::first_entry(this, table)).value as usize)
    }

    #[inline]
    pub unsafe fn first_entry(this: *mut Self, table: StubCacheTable) -> *mut StubCacheEntry {
        match table {
            StubCacheTable::Primary => &raw mut (*this).primary as *mut StubCacheEntry,
            StubCacheTable::Secondary => &raw mut (*this).secondary as *mut StubCacheEntry,
        }
    }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate }

    /// Setting CACHE_INDEX_SHIFT to Name::HashBits::kShift is convenient because it
    /// causes the bit field inside the hash field to get shifted out implicitly.
    /// Note that CACHE_INDEX_SHIFT must not get too large, because
    /// sizeof(Entry) needs to be a multiple of 1 << CACHE_INDEX_SHIFT (see
    /// the static_assert below, in {entry(...)}).
    pub const CACHE_INDEX_SHIFT: i32 = BIT_FIELD_SHIFT_2;

    pub const PRIMARY_TABLE_BITS: i32 = 12;

    pub const PRIMARY_TABLE_SIZE: i32 = 1 << Self::PRIMARY_TABLE_BITS;

    pub const SECONDARY_TABLE_BITS: i32 = 10;

    pub const SECONDARY_TABLE_SIZE: i32 = 1 << Self::SECONDARY_TABLE_BITS;

    /// Compute the entry for a given offset in exactly the same way as
    /// we do in generated code.  We generate an hash code that already
    /// ends in Name::HashBits::kShift 0s.  Then we multiply it so it is a multiple
    /// of sizeof(Entry).  This makes it easier to avoid making mistakes
    /// in the hashed offset computations.
    #[inline]
    pub unsafe fn entry(table: *mut StubCacheEntry, offset: i32) -> *mut StubCacheEntry {
        // The size of {Entry} must be a multiple of 1 << CACHE_INDEX_SHIFT.
        const {
            assert!(
                (size_of::<StubCacheEntry>() >> Self::CACHE_INDEX_SHIFT) << Self::CACHE_INDEX_SHIFT
                    == size_of::<StubCacheEntry>()
            )
        };
        let multiplier = (size_of::<StubCacheEntry>() >> Self::CACHE_INDEX_SHIFT) as i32;
        (table as usize).wrapping_add(offset.wrapping_mul(multiplier) as usize) as *mut StubCacheEntry
    }

    /// The constructor is made public only for the purposes of testing.
    pub unsafe fn construct(this: *mut Self, isolate: *mut Isolate) {
        rt::construct_array(
            &raw mut (*this).primary as *mut StubCacheEntry,
            rt::len(&raw const (*this).primary),
            |e_1| *e_1 = StubCacheEntry::new(),
        );
        rt::construct_array(
            &raw mut (*this).secondary as *mut StubCacheEntry,
            rt::len(&raw const (*this).secondary),
            |e_2| *e_2 = StubCacheEntry::new(),
        );
        (*this).isolate = isolate;
        // Ensure the nullptr (aka Smi::zero()) which StubCache::Get() returns
        // when the entry is not found is not considered as a handler.
        // DCHECK(!IC::is_handler(Tagged<MaybeObject>()));
    }

    // The stub cache has a primary and secondary level.  The two levels have
    // different hashing algorithms in order to avoid simultaneous collisions
    // in both caches.  Unlike a probing strategy (quadratic or otherwise) the
    // update strategy on updates is fairly clear and simple:  Any existing entry
    // in the primary cache is moved to the secondary cache, and secondary cache
    // entries are overwritten.

    /// Hash algorithm for the primary table.  This algorithm is replicated in
    /// assembler for every architecture.  Returns an index into the table that
    /// is scaled by 1 << CACHE_INDEX_SHIFT.
    /// Hash algorithm for the primary table. This algorithm is replicated in
    /// the AccessorAssembler.  Returns an index into the table that
    /// is scaled by 1 << CACHE_INDEX_SHIFT.
    pub unsafe fn primary_offset(name: Tagged<Name>, map: Tagged<Map>) -> i32 {
        // Compute the hash of the name (use entire hash field).
        let field = Name::raw_hash(name.arrow());
        rt::dcheck!(Name::is_hash_field_computed(field));
        // Using only the low bits in 64-bit mode is unlikely to increase the
        // risk of collision even if the heap is spread over an area larger than
        // 4Gb (and not at all if it isn't).
        let map_low32bits = (map.base.base.ptr() ^ (map.base.base.ptr() >> Self::PRIMARY_TABLE_BITS)) as u32;
        // Base the offset on a simple combination of name and map.
        let key = map_low32bits.wrapping_add(field);
        key as i32 & ((Self::PRIMARY_TABLE_SIZE - 1) << Self::CACHE_INDEX_SHIFT)
    }

    /// Hash algorithm for the secondary table.  This algorithm is replicated in
    /// assembler for every architecture.  Returns an index into the table that
    /// is scaled by 1 << CACHE_INDEX_SHIFT.
    /// Hash algorithm for the secondary table.  This algorithm is replicated in
    /// assembler. This hash should be sufficiently different from the primary one
    /// in order to avoid collisions for minified code with short names.
    /// Returns an index into the table that is scaled by 1 << CACHE_INDEX_SHIFT.
    pub unsafe fn secondary_offset(name: Tagged<Name>, old_map: Tagged<Map>) -> i32 {
        let name_low32bits = name.base.base.ptr() as u32;
        let map_low32bits = old_map.base.base.ptr() as u32;
        let mut key = map_low32bits.wrapping_add(name_low32bits);
        key = key.wrapping_add(key >> Self::SECONDARY_TABLE_BITS);
        key as i32 & ((Self::SECONDARY_TABLE_SIZE - 1) << Self::CACHE_INDEX_SHIFT)
    }

    pub unsafe fn primary_offset_for_testing(name: Tagged<Name>, map: Tagged<Map>) -> i32 {
        Self::primary_offset(name, map)
    }

    pub unsafe fn secondary_offset_for_testing(name: Tagged<Name>, map: Tagged<Map>) -> i32 {
        Self::secondary_offset(name, map)
    }

    /// Access cache for entry hash(name, map).
    pub unsafe fn set(
        this: *mut Self,
        name: Tagged<Name>,
        map: Tagged<Map>,
        handler: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        // DCHECK(CommonStubCacheChecks(this, name, map, handler));
        // Compute the primary entry.
        let primary_offset = Self::primary_offset(name, map);
        let primary = Self::entry(&raw mut (*this).primary as *mut StubCacheEntry, primary_offset);
        // If the primary entry has useful data in it, we retire it to the
        // secondary cache before overwriting it.
        if !(*primary).map.base.is_smi() {
            let old_map =
                cast::<Map, Object, _, Tagged<Map>>(StrongTaggedValue::to_object(Self::isolate(this), (*primary).map));
            let old_name = cast::<Name, Object, _, Tagged<Name>>(StrongTaggedValue::to_object(
                Self::isolate(this),
                (*primary).key,
            ));
            let secondary_offset = Self::secondary_offset(old_name, old_map);
            let secondary = Self::entry(&raw mut (*this).secondary as *mut StubCacheEntry, secondary_offset);
            *secondary = *primary;
        }
        // Update primary cache.
        (*primary).key = StrongTaggedValue::with_object(TaggedObject::from_tagged_impl(name.base.base));
        (*primary).value = TaggedValue::with_maybe_object(handler);
        (*primary).map = StrongTaggedValue::with_object(TaggedObject::from_tagged_impl(map.base.base));
        StatsCounter::increment(Counters::megamorphic_stub_cache_updates(Isolate::counters(Self::isolate(this))), 1);
    }

    pub unsafe fn get(
        this: *mut Self,
        name: Tagged<Name>,
        map: Tagged<Map>,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        // DCHECK(CommonStubCacheChecks(this, name, map, Tagged<MaybeObject>()));
        let primary_offset = Self::primary_offset(name, map);
        let primary = Self::entry(&raw mut (*this).primary as *mut StubCacheEntry, primary_offset);
        if (*primary).key.base.eq(name.base.base) && (*primary).map.base.eq(map.base.base) {
            return TaggedValue::to_maybe_object(Self::isolate(this), (*primary).value);
        }
        let secondary_offset = Self::secondary_offset(name, map);
        let secondary = Self::entry(&raw mut (*this).secondary as *mut StubCacheEntry, secondary_offset);
        if (*secondary).key.base.eq(name.base.base) && (*secondary).map.base.eq(map.base.base) {
            return TaggedValue::to_maybe_object(Self::isolate(this), (*secondary).value);
        }
        TaggedUnion::new()
    }

    /// Clear the lookup table (@ mark compact collection).
    pub unsafe fn clear(this: *mut Self) {
        FILL.call(
            &raw mut (*this).primary,
            &StubCacheEntry { key: StrongTaggedValue::new(), value: TaggedValue::new(), map: StrongTaggedValue::new() },
        );
        FILL.call(
            &raw mut (*this).secondary,
            &StubCacheEntry { key: StrongTaggedValue::new(), value: TaggedValue::new(), map: StrongTaggedValue::new() },
        );
    }
}

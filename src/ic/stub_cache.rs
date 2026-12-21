// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/stub-cache.cc, src/ic/stub-cache.h

use crate::lib::algorithm::fill_n;
use crate::lib::memory::UniquePtrArray;
use crate::src::base::bit_field::BIT_FIELD_SHIFT_2;
use crate::src::base::free_deleter::FreeDeleter;
use crate::src::common::globals::HeapObjectReferenceType;
use crate::src::execution::isolate::Isolate;
use crate::src::objects::casting::cast;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::objects::Object;
use crate::src::objects::tagged::{Tagged, TaggedObject, TaggedUnion};
use crate::src::objects::tagged_impl::TaggedImpl;
use crate::src::objects::tagged_value::{StrongTaggedValue, TaggedValue};
use crate::src::objects::union::MaybeObject;
use crate::src::utils::allocation::alloc_zero_filled;
use rt::{Place as _, Ptr, Text as _};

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
    /// Both tables, in memory that came zero-filled: most programs use only a part
    /// of them, and some of the caches not at all.
    pub entries: UniquePtrArray<FreeDeleter, StubCacheEntry>,
    pub primary: Ptr<StubCacheEntry>,
    pub secondary: Ptr<StubCacheEntry>,
    pub isolate: Ptr<Isolate>,
    /// Whether Set() has written nothing since the last Clear().
    pub is_empty: bool,
}
const _: () = assert!(
    StubCache::PRIMARY_TABLE_SIZE > 0 && (StubCache::PRIMARY_TABLE_SIZE & (StubCache::PRIMARY_TABLE_SIZE - 1)) == 0
);
const _: () = assert!(
    StubCache::SECONDARY_TABLE_SIZE > 0
        && (StubCache::SECONDARY_TABLE_SIZE & (StubCache::SECONDARY_TABLE_SIZE - 1)) == 0
);

impl StubCache {
    #[inline]
    pub unsafe fn destroy(&self) { self.entries.destroy(); }
}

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
    pub unsafe fn key_reference(&self, table: StubCacheTable) -> SCTableReference {
        SCTableReference::new(self.first_entry(table).key.p().raw() as usize)
    }

    #[inline]
    pub unsafe fn map_reference(&self, table: StubCacheTable) -> SCTableReference {
        SCTableReference::new(self.first_entry(table).map.p().raw() as usize)
    }

    #[inline]
    pub unsafe fn value_reference(&self, table: StubCacheTable) -> SCTableReference {
        SCTableReference::new(self.first_entry(table).value.p().raw() as usize)
    }

    #[inline]
    pub unsafe fn first_entry(&self, table: StubCacheTable) -> Ptr<StubCacheEntry> {
        match table {
            StubCacheTable::Primary => self.primary,
            StubCacheTable::Secondary => self.secondary,
        }
    }

    #[inline]
    pub unsafe fn isolate(&self) -> Ptr<Isolate> { self.isolate }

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
    pub unsafe fn entry(table: Ptr<StubCacheEntry>, offset: i32) -> Ptr<StubCacheEntry> {
        // The size of {Entry} must be a multiple of 1 << CACHE_INDEX_SHIFT.
        const {
            assert!(
                (size_of::<StubCacheEntry>() >> Self::CACHE_INDEX_SHIFT) << Self::CACHE_INDEX_SHIFT
                    == size_of::<StubCacheEntry>()
            )
        };
        let multiplier = (size_of::<StubCacheEntry>() >> Self::CACHE_INDEX_SHIFT) as i32;
        Ptr::new((table.raw() as usize).wrapping_add(offset.wrapping_mul(multiplier) as usize) as *mut StubCacheEntry)
    }
}

impl rt::Destroy for StubCache {
    #[inline(always)]
    unsafe fn destroy(this: *mut StubCache) { StubCache::destroy(&*this) }
}

impl StubCache {
    /// The constructor is made public only for the purposes of testing.
    pub unsafe fn construct(&self, isolate: Ptr<Isolate>) {
        self.m().entries = UniquePtrArray::<FreeDeleter, StubCacheEntry>::with_ptr(
            alloc_zero_filled(
                (Self::PRIMARY_TABLE_SIZE + Self::SECONDARY_TABLE_SIZE) as usize * size_of::<StubCacheEntry>(),
            )
            .cast(),
        );
        self.m().primary = self.entries.get();
        self.m().secondary = self.primary.offset(Self::PRIMARY_TABLE_SIZE as isize);
        self.m().isolate = isolate;
        self.m().is_empty = true;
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
        let field = name.raw_hash();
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
        &self,
        name: Tagged<Name>,
        map: Tagged<Map>,
        handler: TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>>,
    ) {
        // DCHECK(CommonStubCacheChecks(this, name, map, handler));
        self.m().is_empty = false;
        // Compute the primary entry.
        let primary_offset = Self::primary_offset(name, map);
        let primary = Self::entry(self.primary, primary_offset);
        // If the primary entry has useful data in it, we retire it to the
        // secondary cache before overwriting it.
        if !primary.map.is_smi() {
            let old_map =
                cast::<Map, Object, _, Tagged<Map>>(StrongTaggedValue::to_object(self.isolate(), primary.map));
            let old_name =
                cast::<Name, Object, _, Tagged<Name>>(StrongTaggedValue::to_object(self.isolate(), primary.key));
            let secondary_offset = Self::secondary_offset(old_name, old_map);
            let secondary = Self::entry(self.secondary, secondary_offset);
            *secondary.m() = *primary;
        }
        // Update primary cache.
        primary.m().key = StrongTaggedValue::with_object(TaggedObject::from_tagged_impl(name.base.base));
        primary.m().value = TaggedValue::with_maybe_object(handler);
        primary.m().map = StrongTaggedValue::with_object(TaggedObject::from_tagged_impl(map.base.base));
        self.isolate().counters().megamorphic_stub_cache_updates().increment(1);
    }

    pub unsafe fn get(
        &self,
        name: Tagged<Name>,
        map: Tagged<Map>,
    ) -> TaggedUnion<MaybeObject, TaggedImpl<{ HeapObjectReferenceType::WEAK as i32 }, usize>> {
        // DCHECK(CommonStubCacheChecks(this, name, map, Tagged<MaybeObject>()));
        let primary_offset = Self::primary_offset(name, map);
        let primary = Self::entry(self.primary, primary_offset);
        if primary.key.eq(name.base.base) && primary.map.eq(map.base.base) {
            return TaggedValue::to_maybe_object(self.isolate(), primary.value);
        }
        let secondary_offset = Self::secondary_offset(name, map);
        let secondary = Self::entry(self.secondary, secondary_offset);
        if secondary.key.eq(name.base.base) && secondary.map.eq(map.base.base) {
            return TaggedValue::to_maybe_object(self.isolate(), secondary.value);
        }
        TaggedUnion::new()
    }

    /// Clear the lookup table (@ mark compact collection).
    pub unsafe fn clear(&self) {
        // Builtins write into the cache for loads, too, and don't tell
        // (AccessorAssembler::update_stub_cache_for_field).
        if self.is_empty && self.p() != self.isolate.load_stub_cache() {
            return;
        }
        fill_n(
            self.entries.get(),
            Self::PRIMARY_TABLE_SIZE + Self::SECONDARY_TABLE_SIZE,
            Ptr::to(&mut StubCacheEntry {
                key: StrongTaggedValue::new(),
                value: TaggedValue::new(),
                map: StrongTaggedValue::new(),
            }),
        );
        self.m().is_empty = true;
    }
}

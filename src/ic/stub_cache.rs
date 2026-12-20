// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ic/stub-cache.cc, src/ic/stub-cache.h

use crate::include::v8_source_location::SourceLocation;
use crate::lib::__algorithm::ranges_fill::fill;
use crate::src::base::bit_field::base_kShift_e82a8;
use crate::src::base::logging::V8_Fatal;
use crate::src::execution::isolate::Isolate;
use crate::src::logging::counters::{Counters, StatsCounter};
use crate::src::objects::casting::internal_Cast_Tagged_Object_SourceLocation_520_19179;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::tagged::{Tagged_HeapObject, Tagged_MaybeObject, Tagged_Object, internal_Tagged_c3d49};
use crate::src::objects::tagged_value::{StrongTaggedValue, TaggedValue};

impl StubCache {
    /// The constructor is made public only for the purposes of testing.
    pub unsafe fn ctor(this: *mut Self, isolate: *mut Isolate) {
        rt::construct_array(
            &raw mut (*this).primary_ as *mut StubCache_Entry,
            rt::len(&raw const (*this).primary_),
            |e_1| *e_1 = StubCache_Entry::new(),
        );
        rt::construct_array(
            &raw mut (*this).secondary_ as *mut StubCache_Entry,
            rt::len(&raw const (*this).secondary_),
            |e_2| *e_2 = StubCache_Entry::new(),
        );
        (*this).isolate_ = isolate;
        // Ensure the nullptr (aka Smi::zero()) which StubCache::Get() returns
        // when the entry is not found is not considered as a handler.
    }

    // The stub cache has a primary and secondary level.  The two levels have
    // different hashing algorithms in order to avoid simultaneous collisions
    // in both caches.  Unlike a probing strategy (quadratic or otherwise) the
    // update strategy on updates is fairly clear and simple:  Any existing entry
    // in the primary cache is moved to the secondary cache, and secondary cache
    // entries are overwritten.

    /// Hash algorithm for the primary table.  This algorithm is replicated in
    /// assembler for every architecture.  Returns an index into the table that
    /// is scaled by 1 << kCacheIndexShift.
    /// Hash algorithm for the primary table. This algorithm is replicated in
    /// the AccessorAssembler.  Returns an index into the table that
    /// is scaled by 1 << kCacheIndexShift.
    pub unsafe fn PrimaryOffset(
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) -> i32 {
        // Compute the hash of the name (use entire hash field).
        let field = Name::RawHash(name.op_arrow());
        // Using only the low bits in 64-bit mode is unlikely to increase the
        // risk of collision even if the heap is spread over an area larger than
        // 4Gb (and not at all if it isn't).
        let map_low32bits =
            (map.base.base.ptr() ^ map.base.base.ptr().wrapping_shr(Self::kPrimaryTableBits as u32)) as u32;
        // Base the offset on a simple combination of name and map.
        let key = map_low32bits.wrapping_add(field);
        key as i32 & ((Self::kPrimaryTableSize - 1) << Self::kCacheIndexShift)
    }

    /// Hash algorithm for the secondary table.  This algorithm is replicated in
    /// assembler for every architecture.  Returns an index into the table that
    /// is scaled by 1 << kCacheIndexShift.
    /// Hash algorithm for the secondary table.  This algorithm is replicated in
    /// assembler. This hash should be sufficiently different from the primary one
    /// in order to avoid collisions for minified code with short names.
    /// Returns an index into the table that is scaled by 1 << kCacheIndexShift.
    pub unsafe fn SecondaryOffset(
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        old_map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) -> i32 {
        let name_low32bits = name.base.base.ptr() as u32;
        let map_low32bits = old_map.base.base.ptr() as u32;
        let mut key = map_low32bits.wrapping_add(name_low32bits);
        key = key.wrapping_add(key.wrapping_shr(Self::kSecondaryTableBits as u32));
        key as i32 & ((Self::kSecondaryTableSize - 1) << Self::kCacheIndexShift)
    }

    pub unsafe fn PrimaryOffsetForTesting(
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) -> i32 {
        Self::PrimaryOffset(name, map)
    }

    pub unsafe fn SecondaryOffsetForTesting(
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) -> i32 {
        Self::SecondaryOffset(name, map)
    }

    /// Access cache for entry hash(name, map).
    pub unsafe fn Set(
        this: *mut Self,
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        handler: Tagged_MaybeObject,
    ) {
        // Compute the primary entry.
        let primary_offset = Self::PrimaryOffset(name, map);
        let primary = Self::entry(&raw mut (*this).primary_ as *mut StubCache_Entry, primary_offset);
        // If the primary entry has useful data in it, we retire it to the
        // secondary cache before overwriting it.
        if !(*primary).map.base.internal_IsSmi_const_59ac9() {
            let old_map = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Map>(
                StrongTaggedValue::ToObject(Self::isolate(this), (*primary).map),
                SourceLocation::CurrentIfDebug(),
            );
            let old_name = internal_Cast_Tagged_Object_SourceLocation_520_19179::<Name>(
                StrongTaggedValue::ToObject(Self::isolate(this), (*primary).key),
                SourceLocation::CurrentIfDebug(),
            );
            let secondary_offset = Self::SecondaryOffset(old_name, old_map);
            let secondary = Self::entry(&raw mut (*this).secondary_ as *mut StubCache_Entry, secondary_offset);
            *secondary = *primary;
        }
        // Update primary cache.
        (*primary).key = StrongTaggedValue::new_Tagged_Object(Tagged_Object::new_TaggedImpl_1_usize(name.base.base));
        (*primary).value = TaggedValue::new_Tagged_MaybeObject(handler);
        (*primary).map = StrongTaggedValue::new_Tagged_Object(Tagged_Object::new_TaggedImpl_1_usize(map.base.base));
        StatsCounter::Increment(Counters::megamorphic_stub_cache_updates(Isolate::counters(Self::isolate(this))), 1);
    }

    pub unsafe fn Get(
        this: *mut Self,
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        map: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    ) -> Tagged_MaybeObject {
        let primary_offset = Self::PrimaryOffset(name, map);
        let primary = Self::entry(&raw mut (*this).primary_ as *mut StubCache_Entry, primary_offset);
        if (*primary).key.base.op_eq_1_usize(name.base.base) && (*primary).map.base.op_eq_1_usize(map.base.base) {
            return TaggedValue::ToMaybeObject(Self::isolate(this), (*primary).value);
        }
        let secondary_offset = Self::SecondaryOffset(name, map);
        let secondary = Self::entry(&raw mut (*this).secondary_ as *mut StubCache_Entry, secondary_offset);
        if (*secondary).key.base.op_eq_1_usize(name.base.base) && (*secondary).map.base.op_eq_1_usize(map.base.base) {
            return TaggedValue::ToMaybeObject(Self::isolate(this), (*secondary).value);
        }
        Tagged_MaybeObject::internal_new_50c0a()
    }

    /// Clear the lookup table (@ mark compact collection).
    pub unsafe fn Clear(this: *mut Self) {
        fill.call::<4096>(
            &raw mut (*this).primary_,
            &StubCache_Entry {
                key: StrongTaggedValue::new(),
                value: TaggedValue::new(),
                map: StrongTaggedValue::new(),
            },
        );
        fill.call::<1024>(
            &raw mut (*this).secondary_,
            &StubCache_Entry {
                key: StrongTaggedValue::new(),
                value: TaggedValue::new(),
                map: StrongTaggedValue::new(),
            },
        );
    }
}

// The stub cache is used for megamorphic property accesses.
// It maps (map, name, type) to property access handlers. The cache does not
// need explicit invalidation when a prototype chain is modified, since the
// handlers verify the chain.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SCTableReference {
    pub address_: usize,
}

impl SCTableReference {
    #[inline]
    pub unsafe fn address(self) -> usize { self.address_ }

    #[inline]
    pub unsafe fn new(address: usize) -> Self { Self { address_: address } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StubCache {
    pub primary_: [StubCache_Entry; StubCache::kPrimaryTableSize as usize],
    pub secondary_: [StubCache_Entry; StubCache::kSecondaryTableSize as usize],
    pub isolate_: *mut Isolate,
}

/// An entry is either empty (all fields zero, i.e. Smi::zero()) or holds a
/// valid name, handler and map. Generated code and Get() only read {value}
/// after both {key} and {map} matched, which never happens for an empty
/// entry.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct StubCache_Entry {
    /// {key} is a tagged Name pointer.
    pub key: StrongTaggedValue,
    /// {value} is a tagged heap object reference (weak or strong), equivalent
    /// to a Tagged<MaybeObject>'s payload.
    pub value: TaggedValue,
    /// {map} is a tagged Map pointer.
    pub map: StrongTaggedValue,
}

impl StubCache_Entry {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { key: StrongTaggedValue::new(), value: TaggedValue::new(), map: StrongTaggedValue::new() }
    }
}

pub type StubCache_Table = u32;
impl StubCache {
    pub const kPrimary: StubCache_Table = 0;
    pub const kSecondary: StubCache_Table = 1;

    #[inline]
    pub unsafe fn key_reference(this: *mut Self, table: StubCache_Table) -> SCTableReference {
        SCTableReference::new(&raw mut (*Self::first_entry(this, table)).key as usize)
    }

    #[inline]
    pub unsafe fn map_reference(this: *mut Self, table: StubCache_Table) -> SCTableReference {
        SCTableReference::new(&raw mut (*Self::first_entry(this, table)).map as usize)
    }

    #[inline]
    pub unsafe fn value_reference(this: *mut Self, table: StubCache_Table) -> SCTableReference {
        SCTableReference::new(&raw mut (*Self::first_entry(this, table)).value as usize)
    }

    #[inline]
    pub unsafe fn first_entry(this: *mut Self, table: StubCache_Table) -> *mut StubCache_Entry {
        match table {
            Self::kPrimary => return &raw mut (*this).primary_ as *mut StubCache_Entry,
            Self::kSecondary => return &raw mut (*this).secondary_ as *mut StubCache_Entry,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn isolate(this: *mut Self) -> *mut Isolate { (*this).isolate_ }

    /// Setting kCacheIndexShift to Name::HashBits::kShift is convenient because it
    /// causes the bit field inside the hash field to get shifted out implicitly.
    /// Note that kCacheIndexShift must not get too large, because
    /// sizeof(Entry) needs to be a multiple of 1 << kCacheIndexShift (see
    /// the static_assert below, in {entry(...)}).
    pub const kCacheIndexShift: i32 = base_kShift_e82a8;

    pub const kPrimaryTableBits: i32 = 12;

    pub const kPrimaryTableSize: i32 = 1 << Self::kPrimaryTableBits;

    pub const kSecondaryTableBits: i32 = 10;

    pub const kSecondaryTableSize: i32 = 1 << Self::kSecondaryTableBits;

    /// Compute the entry for a given offset in exactly the same way as
    /// we do in generated code.  We generate an hash code that already
    /// ends in Name::HashBits::kShift 0s.  Then we multiply it so it is a multiple
    /// of sizeof(Entry).  This makes it easier to avoid making mistakes
    /// in the hashed offset computations.
    #[inline]
    pub unsafe fn entry(table: *mut StubCache_Entry, offset: i32) -> *mut StubCache_Entry {
        // The size of {Entry} must be a multiple of 1 << kCacheIndexShift.
        let multiplier = (size_of::<StubCache_Entry>() >> Self::kCacheIndexShift) as i32;
        (table as usize).wrapping_add(offset.wrapping_mul(multiplier) as usize) as *mut StubCache_Entry
    }
}

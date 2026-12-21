// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/lookup-cache-inl.h, src/objects/lookup-cache.cc, src/objects/lookup-cache.h

use crate::include::v8_internal::NULL_ADDRESS;
use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::tagged::Tagged;
use rt::{Place as _, Text as _, offset_of};
#[cfg(not(feature = "libv8.so"))]
use rt::Ptr;

/// Cache for mapping (map, property name) into descriptor index.
/// The cache contains both positive and negative results.
/// Descriptor index equals kNotFound means the property is absent.
/// Cleared at startup and prior to any gc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorLookupCache {
    pub entries: [DescriptorLookupCacheEntry; DescriptorLookupCache::LENGTH as usize],
}
const _: () = assert!(
    DescriptorLookupCache::LENGTH > 0 && (DescriptorLookupCache::LENGTH & (DescriptorLookupCache::LENGTH - 1)) == 0
);

/// CodeStubAssembler::cached_descriptor_lookup reads and writes the entries,
/// too.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorLookupCacheEntry {
    /// The GC doesn't visit these fields, it clears the cache instead.
    pub source: u32,
    pub name: u32,
    pub result: i32,
}

impl DescriptorLookupCache {
    pub const ABSENT: i32 = -2;

    pub const LENGTH: i32 = 4096;

    #[inline]
    pub unsafe fn entries_address(&self) -> usize { self.entries[0].p().raw() as usize }

    #[inline]
    pub unsafe fn construct(&self) { self.clear(); }

    /// Every unique name knows its hash, so nothing has to be called here. The caller, a loop without calls, needs that.
    #[inline(always)]
    pub unsafe fn hash(source: Tagged<Map>, name: Tagged<Name>) -> i32 {
        let (source, name) =
            (rt::bit_cast::<Tagged<Map>, usize>(source) as u32, rt::bit_cast::<Tagged<Name>, usize>(name));
        let field = *(name.wrapping_add(const { core::mem::offset_of!(Name, raw_hash_field) } - TAG) as *const u32);
        ((source >> 2 ^ field >> 2) & (Self::LENGTH as u32).wrapping_sub(1)) as i32
    }

    /// Lookup descriptor index for (map, name).
    /// If absent, ABSENT is returned.
    #[inline]
    pub unsafe fn lookup(&self, source: Tagged<Map>, name: Tagged<Name>) -> i32 {
        let entry = self.entries.p().cast::<DescriptorLookupCacheEntry>().offset(Self::hash(source, name) as isize);
        if entry.source == source.base.base.ptr() as u32 && entry.name == name.base.base.ptr() as u32 {
            return entry.result;
        }
        Self::ABSENT
    }

    pub unsafe fn lookup_raw(p0: *mut Self, p1: Tagged<Map>, p2: Tagged<Name>) -> i32 { (*p0).lookup(p1, p2) }

    /// Update an element in the cache.
    #[inline]
    pub unsafe fn update(&self, source: Tagged<Map>, name: Tagged<Name>, result: i32) {
        rt::dcheck!(result != Self::ABSENT);
        *self.entries.p().cast::<DescriptorLookupCacheEntry>().offset(Self::hash(source, name) as isize).m() =
            DescriptorLookupCacheEntry {
                source: source.base.base.ptr() as u32,
                name: name.base.base.ptr() as u32,
                result,
            };
    }

    pub unsafe fn update_raw(p0: *mut Self, p1: Tagged<Map>, p2: Tagged<Name>, p3: i32) { (*p0).update(p1, p2, p3) }

    pub unsafe fn clear(&self) {
        // No map has the address zero.
        for entry in rt::each_in(self.entries.p()) {
            entry.m().source = NULL_ADDRESS as u32;
        }
    }
}

const TAG: usize = 1;

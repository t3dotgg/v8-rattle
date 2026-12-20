// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/refs-map.cc, src/compiler/refs-map.h

use crate::src::base::hashing::hash64;
use crate::src::base::hashmap::{Call, TemplateHashMapImplAddressMatcher};
use crate::src::base::hashmap_entry::TemplateHashMapEntry;
use crate::src::compiler::heap_refs::ObjectData;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressMatcher {
    pub _empty: u8,
}

impl AddressMatcher {
    #[inline]
    pub unsafe fn call(self, hash1: u32, hash2: u32, key1: usize, key2: usize) -> bool { key1 == key2 }
}

rt::forward!(AddressMatcher as Call<usize>: call(this: Self, hash1: u32, hash2: u32, key1: usize, key2: usize) -> bool = Self::call);

/// This class employs our own implementation of hash map for the purpose of
/// storing the mapping between canonical Addresses and allocated ObjectData.
/// It's used as the refs map in JSHeapBroker and as the snapshot in
/// PerIsolateCompilerCache, as we need a cheap copy between the two and
/// std::unordered_map doesn't satisfy this requirement, as it rehashes the
/// whole map and copies all entries one by one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefsMap {
    pub base: TemplateHashMapImplAddressMatcher,
}

impl RefsMap {
    pub unsafe fn construct_with_capacity(this: *mut Self, capacity: u32, match_: AddressMatcher, zone: *mut Zone) {
        TemplateHashMapImplAddressMatcher::construct_with_initial_capacity(
            this as *mut TemplateHashMapImplAddressMatcher,
            capacity,
            match_,
            ZoneAllocationPolicy::with_zone(zone),
        );
    }

    pub unsafe fn construct(this: *mut Self, other: *const Self, zone: *mut Zone) {
        TemplateHashMapImplAddressMatcher::construct(
            this as *mut TemplateHashMapImplAddressMatcher,
            other as *const TemplateHashMapImplAddressMatcher,
            ZoneAllocationPolicy::with_zone(zone),
        );
    }

    /// Wrappers around methods from UnderlyingMap
    pub unsafe fn lookup(this: *const Self, key: *const usize) -> *mut TemplateHashMapEntry<usize, *mut ObjectData> {
        TemplateHashMapImplAddressMatcher::lookup(
            this as *const TemplateHashMapImplAddressMatcher,
            key,
            Self::hash(*key),
        )
    }

    pub unsafe fn insert_new(this: *mut Self, key: *const usize) -> *mut TemplateHashMapEntry<usize, *mut ObjectData> {
        TemplateHashMapImplAddressMatcher::insert_new(
            this as *mut TemplateHashMapImplAddressMatcher,
            key,
            Self::hash(*key),
        )
    }

    pub unsafe fn remove(this: *mut Self, key: *const usize) -> *mut ObjectData {
        TemplateHashMapImplAddressMatcher::remove_key(
            this as *mut TemplateHashMapImplAddressMatcher,
            key,
            Self::hash(*key),
        )
    }

    pub unsafe fn hash(addr: usize) -> u32 {
        // Don't use a plain cast: keys are handle locations, which are
        // pointer-aligned and consecutive within a handle block, so they would
        // fill every eighth bucket in a contiguous run and linear probing would
        // degrade to a scan.
        hash64(addr) as u32
    }
}

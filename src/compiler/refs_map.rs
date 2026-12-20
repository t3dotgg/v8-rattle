// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/compiler/refs-map.cc, src/compiler/refs-map.h

use crate::src::base::hashing::hash64;
use crate::src::base::hashmap::TemplateHashMapImpl_usize_3d41;
use crate::src::base::hashmap_entry::TemplateHashMapEntry;
use crate::src::compiler::heap_refs::ObjectData;
use crate::src::zone::zone::{Zone, ZoneAllocationPolicy};

impl RefsMap {
    pub unsafe fn ctor_u32(this: *mut Self, capacity: u32, match_: AddressMatcher, zone: *mut Zone) {
        TemplateHashMapImpl_usize_3d41::ctor_u32_T_ZoneAllocationPolicy(
            this as *mut TemplateHashMapImpl_usize_3d41,
            capacity,
            match_,
            ZoneAllocationPolicy::new_Zone_ptr(zone),
        );
    }

    pub unsafe fn ctor(this: *mut Self, other: *const Self, zone: *mut Zone) {
        TemplateHashMapImpl_usize_3d41::ctor(
            this as *mut TemplateHashMapImpl_usize_3d41,
            other as *const TemplateHashMapImpl_usize_3d41,
            ZoneAllocationPolicy::new_Zone_ptr(zone),
        );
    }

    /// Wrappers around methods from UnderlyingMap
    pub unsafe fn Lookup(this: *const Self, key: *const usize) -> *mut TemplateHashMapEntry<usize, *mut ObjectData> {
        TemplateHashMapImpl_usize_3d41::base_Lookup_usize_ref_u32_const_91f85(
            this as *const TemplateHashMapImpl_usize_3d41,
            key,
            Self::Hash(*key),
        )
    }

    pub unsafe fn InsertNew(this: *mut Self, key: *const usize) -> *mut TemplateHashMapEntry<usize, *mut ObjectData> {
        TemplateHashMapImpl_usize_3d41::InsertNew(this as *mut TemplateHashMapImpl_usize_3d41, key, Self::Hash(*key))
    }

    pub unsafe fn Remove(this: *mut Self, key: *const usize) -> *mut ObjectData {
        TemplateHashMapImpl_usize_3d41::Remove_usize_ref(
            this as *mut TemplateHashMapImpl_usize_3d41,
            key,
            Self::Hash(*key),
        )
    }

    pub unsafe fn Hash(addr: usize) -> u32 {
        // Don't use a plain cast: keys are handle locations, which are
        // pointer-aligned and consecutive within a handle block, so they would
        // fill every eighth bucket in a contiguous run and linear probing would
        // degrade to a scan.
        hash64(addr) as u32
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AddressMatcher {
    pub _empty: u8,
}

impl AddressMatcher {
    #[inline]
    pub unsafe fn call(self, hash1: u32, hash2: u32, key1: usize, key2: usize) -> bool { key1 == key2 }
}

/// This class employs our own implementation of hash map for the purpose of
/// storing the mapping between canonical Addresses and allocated ObjectData.
/// It's used as the refs map in JSHeapBroker and as the snapshot in
/// PerIsolateCompilerCache, as we need a cheap copy between the two and
/// std::unordered_map doesn't satisfy this requirement, as it rehashes the
/// whole map and copies all entries one by one.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct RefsMap {
    pub base: TemplateHashMapImpl_usize_3d41,
}

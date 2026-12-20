// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/lookup-cache-inl.h, src/objects/lookup-cache.cc, src/objects/lookup-cache.h

use crate::src::common::globals::kTaggedSizeLog2;
use crate::src::objects::name::Name;
use crate::src::objects::tagged::{Tagged_Map, Tagged_Name};

impl DescriptorLookupCache {
    // static
    #[inline]
    pub unsafe fn Hash(source: Tagged_Map, name: Tagged_Name) -> i32 {
        // Uses only lower 32 bits if pointers are larger.
        let source_hash: u32 = (source.base.base.ptr() as u32).wrapping_shr(kTaggedSizeLog2 as u32);
        let name_hash = Name::hash(name.op_arrow());
        ((source_hash ^ name_hash) % Self::kLength as u32) as i32
    }

    #[inline]
    pub unsafe fn Lookup(this: *mut Self, source: Tagged_Map, name: Tagged_Name) -> i32 {
        let index = Self::Hash(source, name);
        let key: *mut DescriptorLookupCache_Key =
            (&raw mut (*this).keys_ as *mut DescriptorLookupCache_Key).offset(index as isize);
        // Pointers in the table might be stale, so use SafeEquals.
        if (*key).source.base.base.SafeEquals_1(source.base.base) && (*key).name.base.base.SafeEquals_1(name.base.base)
        {
            return *(&raw mut (*this).results_ as *mut i32).offset(index as isize);
        }
        Self::kAbsent
    }

    #[inline]
    pub unsafe fn Update(this: *mut Self, source: Tagged_Map, name: Tagged_Name, result: i32) {
        let index = Self::Hash(source, name);
        let key: *mut DescriptorLookupCache_Key =
            (&raw mut (*this).keys_ as *mut DescriptorLookupCache_Key).offset(index as isize);
        (*key).source = source;
        (*key).name = name;
        *(&raw mut (*this).results_ as *mut i32).offset(index as isize) = result;
    }

    pub unsafe fn Clear(this: *mut Self) {
        for index in 0..Self::kLength {
            (*(&raw mut (*this).keys_ as *mut DescriptorLookupCache_Key).offset(index as isize)).source =
                Tagged_Map::new();
        }
    }
}

// Cache for mapping (map, property name) into descriptor index.
// The cache contains both positive and negative results.
// Descriptor index equals kNotFound means the property is absent.
// Cleared at startup and prior to any gc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorLookupCache {
    pub keys_: [DescriptorLookupCache_Key; 64],
    pub results_: [i32; 64],
}

impl DescriptorLookupCache {
    pub const kAbsent: i32 = -2;

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(&raw mut (*this).keys_ as *mut DescriptorLookupCache_Key, 64usize, |e_1| {
            *e_1 = DescriptorLookupCache_Key::new()
        });
        for i in 0..Self::kLength {
            (*(&raw mut (*this).keys_ as *mut DescriptorLookupCache_Key).offset(i as isize)).source = Tagged_Map::new();
            (*(&raw mut (*this).keys_ as *mut DescriptorLookupCache_Key).offset(i as isize)).name = Tagged_Name::new();
            *(&raw mut (*this).results_ as *mut i32).offset(i as isize) = Self::kAbsent;
        }
    }

    pub const kLength: i32 = 64;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorLookupCache_Key {
    pub source: Tagged_Map,
    pub name: Tagged_Name,
}

impl DescriptorLookupCache_Key {
    #[inline]
    pub unsafe fn new() -> Self { Self { source: Tagged_Map::new(), name: Tagged_Name::new() } }
}

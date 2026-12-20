// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/lookup-cache-inl.h, src/objects/lookup-cache.cc, src/objects/lookup-cache.h

use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::tagged::{Tagged_HeapObject, internal_Tagged_c3d49};
use rt::offset_of;

impl DescriptorLookupCache {
    /// Every unique name knows its hash, so nothing has to be called here. The caller, a loop without calls, needs that.
    #[inline(always)]
    pub unsafe fn Hash(
        source: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
    ) -> i32 {
        let (source, name) = (
            rt::bit_cast::<internal_Tagged_c3d49<Map, Tagged_HeapObject>, usize>(source) as u32,
            rt::bit_cast::<internal_Tagged_c3d49<Name, Tagged_HeapObject>, usize>(name),
        );
        let field = *(name.wrapping_add(const { core::mem::offset_of!(Name, raw_hash_field_) } - TAG) as *const u32);
        ((source >> 2 ^ field >> 2) & (Self::kLength as u32).wrapping_sub(1)) as i32
    }

    /// Lookup descriptor index for (map, name).
    /// If absent, kAbsent is returned.
    #[inline]
    pub unsafe fn Lookup(
        this: *mut Self,
        source: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
    ) -> i32 {
        let index = Self::Hash(source, name);
        let key = (&raw mut (*this).keys_ as *mut DescriptorLookupCache_Key).offset(index as isize);
        // Pointers in the table might be stale, so use SafeEquals.
        if (*key).source.base.base.SafeEquals_1(source.base.base) && (*key).name.base.base.SafeEquals_1(name.base.base)
        {
            return *(&raw mut (*this).results_ as *mut i32).offset(index as isize);
        }
        Self::kAbsent
    }

    /// Update an element in the cache.
    #[inline]
    pub unsafe fn Update(
        this: *mut Self,
        source: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
        name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
        result: i32,
    ) {
        let index = Self::Hash(source, name);
        let key = (&raw mut (*this).keys_ as *mut DescriptorLookupCache_Key).offset(index as isize);
        (*key).source = source;
        (*key).name = name;
        *(&raw mut (*this).results_ as *mut i32).offset(index as isize) = result;
    }

    pub unsafe fn Clear(this: *mut Self) {
        for index in 0..Self::kLength {
            (*(&raw mut (*this).keys_ as *mut DescriptorLookupCache_Key).offset(index as isize)).source =
                internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
        }
    }
}

/// Cache for mapping (map, property name) into descriptor index.
/// The cache contains both positive and negative results.
/// Descriptor index equals kNotFound means the property is absent.
/// Cleared at startup and prior to any gc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorLookupCache {
    pub keys_: [DescriptorLookupCache_Key; DescriptorLookupCache::kLength as usize],
    pub results_: [i32; DescriptorLookupCache::kLength as usize],
}

impl DescriptorLookupCache {
    pub const kAbsent: i32 = -2;

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).keys_ as *mut DescriptorLookupCache_Key,
            rt::len(&raw const (*this).keys_),
            |e_1| *e_1 = DescriptorLookupCache_Key::new(),
        );
        for i in 0..Self::kLength {
            (*(&raw mut (*this).keys_ as *mut DescriptorLookupCache_Key).offset(i as isize)).source =
                internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new();
            (*(&raw mut (*this).keys_ as *mut DescriptorLookupCache_Key).offset(i as isize)).name =
                internal_Tagged_c3d49::<Name, Tagged_HeapObject>::new();
            *(&raw mut (*this).results_ as *mut i32).offset(i as isize) = Self::kAbsent;
        }
    }

    pub const kLength: i32 = 64;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorLookupCache_Key {
    pub source: internal_Tagged_c3d49<Map, Tagged_HeapObject>,
    pub name: internal_Tagged_c3d49<Name, Tagged_HeapObject>,
}

impl DescriptorLookupCache_Key {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            source: internal_Tagged_c3d49::<Map, Tagged_HeapObject>::new(),
            name: internal_Tagged_c3d49::<Name, Tagged_HeapObject>::new(),
        }
    }
}

const TAG: usize = 1;

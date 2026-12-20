// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/objects/lookup-cache-inl.h, src/objects/lookup-cache.cc, src/objects/lookup-cache.h

use crate::src::objects::map::Map;
use crate::src::objects::name::Name;
use crate::src::objects::tagged::Tagged;
use rt::offset_of;

/// Cache for mapping (map, property name) into descriptor index.
/// The cache contains both positive and negative results.
/// Descriptor index equals kNotFound means the property is absent.
/// Cleared at startup and prior to any gc.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorLookupCache {
    pub keys: [DescriptorLookupCacheKey; DescriptorLookupCache::LENGTH as usize],
    pub results: [i32; DescriptorLookupCache::LENGTH as usize],
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DescriptorLookupCacheKey {
    pub source: Tagged<Map>,
    pub name: Tagged<Name>,
}

impl DescriptorLookupCache {
    pub const ABSENT: i32 = -2;

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        rt::construct_array(
            &raw mut (*this).keys as *mut DescriptorLookupCacheKey,
            rt::len(&raw const (*this).keys),
            |e_1| *e_1 = DescriptorLookupCacheKey::new(),
        );
        for i in 0..Self::LENGTH {
            (*(&raw mut (*this).keys as *mut DescriptorLookupCacheKey).offset(i as isize)).source =
                <Tagged<Map>>::new();
            (*(&raw mut (*this).keys as *mut DescriptorLookupCacheKey).offset(i as isize)).name = <Tagged<Name>>::new();
            *(&raw mut (*this).results as *mut i32).offset(i as isize) = Self::ABSENT;
        }
    }

    pub const LENGTH: i32 = 64;
}

impl DescriptorLookupCacheKey {
    #[inline]
    pub unsafe fn new() -> Self { Self { source: <Tagged<Map>>::new(), name: <Tagged<Name>>::new() } }
}

impl DescriptorLookupCache {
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
    pub unsafe fn lookup(this: *mut Self, source: Tagged<Map>, name: Tagged<Name>) -> i32 {
        let index = Self::hash(source, name);
        let key = (&raw mut (*this).keys as *mut DescriptorLookupCacheKey).offset(index as isize);
        // Pointers in the table might be stale, so use safe_equals.
        if (*key).source.base.base.safe_equals(source.base.base) && (*key).name.base.base.safe_equals(name.base.base) {
            return *(&raw mut (*this).results as *mut i32).offset(index as isize);
        }
        Self::ABSENT
    }

    /// Update an element in the cache.
    #[inline]
    pub unsafe fn update(this: *mut Self, source: Tagged<Map>, name: Tagged<Name>, result: i32) {
        let index = Self::hash(source, name);
        let key = (&raw mut (*this).keys as *mut DescriptorLookupCacheKey).offset(index as isize);
        (*key).source = source;
        (*key).name = name;
        *(&raw mut (*this).results as *mut i32).offset(index as isize) = result;
    }

    pub unsafe fn clear(this: *mut Self) {
        for index in 0..Self::LENGTH {
            (*(&raw mut (*this).keys as *mut DescriptorLookupCacheKey).offset(index as isize)).source =
                <Tagged<Map>>::new();
        }
    }
}

const TAG: usize = 1;

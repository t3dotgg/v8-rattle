// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/cached-unordered-map.h

use crate::lib::memory::{UniquePtrTypedSlots, allocator};
use crate::lib::utility::pair;
use crate::src::base::hashing::hash;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::mutable_page::{HashMutablePage, MutablePage};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapIsizeBasePage, FlatHashMapPolicy, flat_hash_map,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEqEq;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_2;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    GetDtorPolicy, RawHashSetBasePage, RawHashSetIteratorBasePage, RawHashSetIteratorMutablePage,
    RawHashSetMutablePage, eq_2, raw_hash_set_3,
};

/// A cached map that speeds up `operator[]` if used in LRU fashion.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachedUnorderedMap<_Key, _Value, _Hash = hash<_Key>> {
    pub last_key: _Key,
    pub last_mapped: *mut _Value,
    pub map: flat_hash_map<
        _Key,
        _Value,
        _Hash,
        HashEqEq<_Key>,
        allocator<pair<_Key, _Value>>,
        raw_hash_map_2<FlatHashMapPolicy<_Key, _Value>, _Hash>,
    >,
    pub _of: std::marker::PhantomData<_Hash>,
}

impl<T: Copy, _Value: Copy, _Hash: Copy> CachedUnorderedMap<*mut T, _Value, _Hash> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            last_key: std::ptr::null_mut::<T>(),
            last_mapped: std::ptr::null_mut::<_Value>(),
            map: flat_hash_map::<
                *mut T,
                _Value,
                _Hash,
                HashEqEq<*mut T>,
                allocator<pair<*mut T, _Value>>,
                raw_hash_map_2<FlatHashMapPolicy<*mut T, _Value>, _Hash>,
            >::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        raw_hash_set_3<FlatHashMapPolicy<*mut T, _Value>, _Hash>: GetDtorPolicy,
    {
        flat_hash_map::<
            *mut T,
            _Value,
            _Hash,
            HashEqEq<*mut T>,
            allocator<pair<*mut T, _Value>>,
            raw_hash_map_2<FlatHashMapPolicy<*mut T, _Value>, _Hash>,
        >::destroy::<0>(&raw mut (*this).map);
    }
}

pub type CachedUnorderedMapMutablePage = CachedUnorderedMap<*mut MutablePage, UniquePtrTypedSlots, HashMutablePage>;

impl CachedUnorderedMap<*mut BasePage, isize> {
    #[inline]
    pub unsafe fn index(this: *mut Self, key: *const *mut BasePage) -> *mut isize {
        // nullptr value is used to indicate absence of a last key.
        if *key == (*this).last_key {
            return (*this).last_mapped;
        }
        let mut it = RawHashSetBasePage::find(&raw mut (*this).map.base.base, key);
        if eq_2::<FlatHashMapPolicy<*mut BasePage, isize>, hash<*mut BasePage>, map_slot_type<*mut BasePage, isize>>(
            &raw const it,
            &RawHashSetBasePage::end::<map_slot_type<*mut BasePage, isize>>(&raw mut (*this).map.base.base),
        ) {
            let result = RawHashSetBasePage::emplace(&raw mut (*this).map.base.base, key, &mut 0);
            it = result.first;
        }
        (*this).last_key = *key;
        (*this).last_mapped =
            &raw mut (*RawHashSetIteratorBasePage::arrow::<*mut pair<*mut BasePage, isize>>(&raw const it)).second;
        &raw mut (*RawHashSetIteratorBasePage::arrow::<*mut pair<*mut BasePage, isize>>(&raw const it)).second
    }

    #[inline]
    pub unsafe fn take(ret: *mut FlatHashMapIsizeBasePage, this: *mut Self) {
        (*this).last_key = std::ptr::null_mut::<BasePage>();
        (*this).last_mapped = std::ptr::null_mut::<isize>();
        *ret = FlatHashMapIsizeBasePage::new_move::<false, (), ()>(&raw mut (*this).map);
        let _tmp = rt::guard(ret);
        RawHashSetBasePage::clear(&raw mut (*this).map.base.base);
        core::mem::forget(_tmp);
    }
}

impl CachedUnorderedMapMutablePage {
    #[inline]
    pub unsafe fn index(this: *mut Self, key: *const *mut MutablePage) -> *mut UniquePtrTypedSlots {
        // nullptr value is used to indicate absence of a last key.
        if *key == (*this).last_key {
            return (*this).last_mapped;
        }
        let mut it = RawHashSetMutablePage::find(&raw mut (*this).map.base.base, key);
        if eq_2::<
            FlatHashMapPolicy<*mut MutablePage, UniquePtrTypedSlots>,
            HashMutablePage,
            map_slot_type<*mut MutablePage, UniquePtrTypedSlots>,
        >(
            &raw const it,
            &RawHashSetMutablePage::end::<map_slot_type<*mut MutablePage, UniquePtrTypedSlots>>(
                &raw mut (*this).map.base.base,
            ),
        ) {
            let result = RawHashSetMutablePage::emplace(
                &raw mut (*this).map.base.base,
                key,
                &mut rt::scoped(UniquePtrTypedSlots::new()).0,
            );
            it = result.first;
        }
        (*this).last_key = *key;
        (*this).last_mapped = &raw mut (*RawHashSetIteratorMutablePage::arrow::<
            *mut pair<*mut MutablePage, UniquePtrTypedSlots>,
        >(&raw const it))
        .second;
        &raw mut (*RawHashSetIteratorMutablePage::arrow::<*mut pair<*mut MutablePage, UniquePtrTypedSlots>>(
            &raw const it,
        ))
        .second
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> RawHashSetIteratorMutablePage {
        RawHashSetMutablePage::begin(&raw mut (*this).map.base.base)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> RawHashSetIteratorMutablePage {
        RawHashSetMutablePage::end::<map_slot_type<*mut MutablePage, UniquePtrTypedSlots>>(
            &raw mut (*this).map.base.base,
        )
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        (*this).last_key = std::ptr::null_mut::<MutablePage>();
        (*this).last_mapped = std::ptr::null_mut::<UniquePtrTypedSlots>();
        RawHashSetMutablePage::clear(&raw mut (*this).map.base.base);
    }
}

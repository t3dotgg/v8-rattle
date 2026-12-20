// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/cached-unordered-map.h

use std::marker::PhantomData;
use std::ptr;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::utility::{PairMutablePage, pair};
use crate::src::base::hashing::hash;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::mutable_page::{HashMutablePage, MutablePage};
use crate::src::heap::slot_set::TypedSlots;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapIsizeBasePage, FlatHashMapPolicy, FlatHashMapPolicyTypedSlots, flat_hash_map,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::{MapSlotTypeTypedSlots, map_slot_type};
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEqEq;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    GetDtorPolicy, RawHashSetBasePage, RawHashSetHash, RawHashSetIteratorBasePage, RawHashSetIteratorHash, eq_3,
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
        RawHashSetHash<FlatHashMapPolicy<_Key, _Value>, _Hash>,
    >,
    pub _of: PhantomData<_Hash>,
}

impl<T: Copy, _Value: Copy, _Hash: Copy> CachedUnorderedMap<*mut T, _Value, _Hash> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { last_key: ptr::null_mut(), last_mapped: ptr::null_mut(), map: flat_hash_map::new(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        RawHashSetHash<FlatHashMapPolicy<*mut T, _Value>, _Hash>: GetDtorPolicy,
    {
        flat_hash_map::destroy::<0>(&raw mut (*this).map);
    }
}

pub type CachedUnorderedMapMutablePage =
    CachedUnorderedMap<*mut MutablePage, unique_ptr<TypedSlots, default_delete<TypedSlots>>, HashMutablePage>;

impl CachedUnorderedMap<*mut BasePage, isize> {
    #[inline]
    pub unsafe fn index(this: *mut Self, key: *const *mut BasePage) -> *mut isize {
        // nullptr value is used to indicate absence of a last key.
        // DCHECK_NOT_NULL(key);
        if *key == (*this).last_key {
            return (*this).last_mapped;
        }
        let mut it = RawHashSetBasePage::find(&raw mut (*this).map.base.base, key);
        if eq_3(
            &raw const it,
            &RawHashSetBasePage::end::<map_slot_type<*mut BasePage, isize>>(&raw mut (*this).map.base.base),
        ) {
            let result = RawHashSetBasePage::emplace(&raw mut (*this).map.base.base, key, &mut 0);
            // DCHECK(result.second);
            it = result.first;
        }
        (*this).last_key = *key;
        (*this).last_mapped = &raw mut (*RawHashSetIteratorBasePage::arrow::<
            *mut pair<*mut BasePage, isize>,
            FlatHashMapPolicy<*mut BasePage, isize>,
        >(&raw const it))
        .second;
        &raw mut (*RawHashSetIteratorBasePage::arrow::<
            *mut pair<*mut BasePage, isize>,
            FlatHashMapPolicy<*mut BasePage, isize>,
        >(&raw const it))
        .second
    }

    #[inline]
    pub unsafe fn take(ret: *mut FlatHashMapIsizeBasePage, this: *mut Self) {
        (*this).last_key = ptr::null_mut();
        (*this).last_mapped = ptr::null_mut();
        *ret = FlatHashMapIsizeBasePage::new_move::<false, (), (), ()>(&raw mut (*this).map);
        let _tmp = rt::guard(ret);
        RawHashSetBasePage::clear(&raw mut (*this).map.base.base);
        core::mem::forget(_tmp);
    }
}

impl CachedUnorderedMapMutablePage {
    #[inline]
    pub unsafe fn index(
        this: *mut Self,
        key: *const *mut MutablePage,
    ) -> *mut unique_ptr<TypedSlots, default_delete<TypedSlots>> {
        // nullptr value is used to indicate absence of a last key.
        // DCHECK_NOT_NULL(key);
        if *key == (*this).last_key {
            return (*this).last_mapped;
        }
        let mut it =
            RawHashSetHash::<FlatHashMapPolicyTypedSlots, HashMutablePage>::find(&raw mut (*this).map.base.base, key);
        if eq_3(&raw const it, &RawHashSetHash::end::<MapSlotTypeTypedSlots>(&raw mut (*this).map.base.base)) {
            let result = RawHashSetHash::<FlatHashMapPolicyTypedSlots, HashMutablePage>::emplace(
                &raw mut (*this).map.base.base,
                key,
                &mut rt::scoped(unique_ptr::<TypedSlots, default_delete<TypedSlots>>::new()).0,
            );
            // DCHECK(result.second);
            it = result.first;
        }
        (*this).last_key = *key;
        (*this).last_mapped = &raw mut (*RawHashSetIteratorHash::arrow::<
            *mut PairMutablePage,
            FlatHashMapPolicyTypedSlots,
        >(&raw const it))
        .second;
        &raw mut (*RawHashSetIteratorHash::arrow::<*mut PairMutablePage, FlatHashMapPolicyTypedSlots>(&raw const it))
            .second
    }

    #[inline]
    pub unsafe fn begin(
        this: *mut Self,
    ) -> RawHashSetIteratorHash<FlatHashMapPolicyTypedSlots, HashMutablePage, MapSlotTypeTypedSlots> {
        RawHashSetHash::begin(&raw mut (*this).map.base.base)
    }

    #[inline]
    pub unsafe fn end(
        this: *mut Self,
    ) -> RawHashSetIteratorHash<FlatHashMapPolicyTypedSlots, HashMutablePage, MapSlotTypeTypedSlots> {
        RawHashSetHash::end(&raw mut (*this).map.base.base)
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        (*this).last_key = ptr::null_mut();
        (*this).last_mapped = ptr::null_mut();
        RawHashSetHash::clear(&raw mut (*this).map.base.base);
    }
}

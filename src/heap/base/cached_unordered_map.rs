// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/cached-unordered-map.h

use std::marker::PhantomData;
use crate::lib::memory::{allocator, default_delete, unique_ptr};
use crate::lib::utility::pair;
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
    GetDtorPolicy, RawHashSetBasePage, RawHashSetHash, RawHashSetIteratorHash, eq_3,
};
use rt::{Place as _, Ptr, Text as _};

/// A cached map that speeds up `operator[]` if used in LRU fashion.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachedUnorderedMap<_Key, _Value, _Hash = hash<_Key>> {
    pub last_key: _Key,
    pub last_mapped: Ptr<_Value>,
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

impl<T: Copy, _Value: Copy, _Hash: Copy> CachedUnorderedMap<Ptr<T>, _Value, _Hash> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { last_key: Ptr::null(), last_mapped: Ptr::null(), map: flat_hash_map::new(), _of: PhantomData }
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        RawHashSetHash<FlatHashMapPolicy<Ptr<T>, _Value>, _Hash>: GetDtorPolicy,
    {
        self.map.destroy::<0>();
    }
}

pub type CachedUnorderedMapMutablePage =
    CachedUnorderedMap<Ptr<MutablePage>, unique_ptr<TypedSlots, default_delete<TypedSlots>>, HashMutablePage>;

impl CachedUnorderedMap<Ptr<BasePage>, isize> {
    #[inline]
    pub unsafe fn index(&self, key: Ptr<Ptr<BasePage>>) -> Ptr<isize> {
        // nullptr value is used to indicate absence of a last key.
        // DCHECK_NOT_NULL(key);
        if *key == self.last_key {
            return self.last_mapped;
        }
        let mut it = RawHashSetBasePage::find(&self.map, key);
        if eq_3(it.p(), Ptr::to(&mut RawHashSetBasePage::end::<map_slot_type<Ptr<BasePage>, isize>>(&self.map))) {
            let result = RawHashSetBasePage::emplace(&self.map, key, Ptr::to(&mut 0));
            // DCHECK(result.second);
            it = result.first;
        }
        self.m().last_key = *key;
        self.m().last_mapped =
            it.arrow::<pair<Ptr<BasePage>, isize>, FlatHashMapPolicy<Ptr<BasePage>, isize>>().second.p();
        it.arrow::<pair<Ptr<BasePage>, isize>, FlatHashMapPolicy<Ptr<BasePage>, isize>>().second.p()
    }

    #[inline]
    pub unsafe fn take(&self, ret: Ptr<FlatHashMapIsizeBasePage>) {
        self.m().last_key = Ptr::null();
        self.m().last_mapped = Ptr::null();
        *ret.m() = FlatHashMapIsizeBasePage::new_move::<false, (), (), ()>(self.map.p());
        let _tmp = rt::guard(ret);
        RawHashSetBasePage::clear(&self.map);
        core::mem::forget(_tmp);
    }
}

impl CachedUnorderedMapMutablePage {
    #[inline]
    pub unsafe fn index(&self, key: Ptr<Ptr<MutablePage>>) -> Ptr<unique_ptr<TypedSlots, default_delete<TypedSlots>>> {
        // nullptr value is used to indicate absence of a last key.
        // DCHECK_NOT_NULL(key);
        if *key == self.last_key {
            return self.last_mapped;
        }
        let mut it = RawHashSetHash::<FlatHashMapPolicyTypedSlots, HashMutablePage>::find(&self.map, key);
        if eq_3(
            it.p(),
            Ptr::to(&mut RawHashSetHash::<FlatHashMapPolicyTypedSlots, HashMutablePage>::end::<MapSlotTypeTypedSlots>(
                &self.map,
            )),
        ) {
            let result = RawHashSetHash::<FlatHashMapPolicyTypedSlots, HashMutablePage>::emplace(
                &self.map,
                key,
                Ptr::to(&mut rt::scoped(unique_ptr::<TypedSlots, default_delete<TypedSlots>>::new()).0),
            );
            // DCHECK(result.second);
            it = result.first;
        }
        self.m().last_key = *key;
        self.m().last_mapped = it.second.p();
        it.second.p()
    }

    #[inline]
    pub unsafe fn begin(
        &self,
    ) -> RawHashSetIteratorHash<FlatHashMapPolicyTypedSlots, HashMutablePage, MapSlotTypeTypedSlots> {
        RawHashSetHash::<FlatHashMapPolicyTypedSlots, HashMutablePage>::begin(&self.map)
    }

    #[inline]
    pub unsafe fn end(
        &self,
    ) -> RawHashSetIteratorHash<FlatHashMapPolicyTypedSlots, HashMutablePage, MapSlotTypeTypedSlots> {
        RawHashSetHash::<FlatHashMapPolicyTypedSlots, HashMutablePage>::end::<MapSlotTypeTypedSlots>(&self.map)
    }

    #[inline]
    pub unsafe fn clear(&self) {
        self.m().last_key = Ptr::null();
        self.m().last_mapped = Ptr::null();
        RawHashSetHash::<FlatHashMapPolicyTypedSlots, HashMutablePage>::clear(&self.map);
    }
}

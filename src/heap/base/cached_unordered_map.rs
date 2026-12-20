// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/cached-unordered-map.h

use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::unique_ptr_TypedSlots;
use crate::lib::__utility::pair::pair;
use crate::src::base::hashing::hash;
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::mutable_page::{MutablePage, hash_MutablePage_ptr};
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    FlatHashMapPolicy, flat_hash_map, flat_hash_map_BasePage_ptr_6c47, flat_hash_map_MutablePage_ptr_70d8,
};
use crate::third_party::abseil_cpp::absl::container::internal::container_memory::map_slot_type;
use crate::third_party::abseil_cpp::absl::container::internal::hash_function_defaults::HashEq_Eq;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::container_internal_raw_hash_map_e1163;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_iterator_ref_iterator_ref_09931, raw_hash_set_1302, raw_hash_set_1302_iterator,
    raw_hash_set_2e8c, raw_hash_set_2e8c_iterator,
};

/// A cached map that speeds up `operator[]` if used in LRU fashion.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachedUnorderedMap<_Key, _Value, _Hash> {
    pub last_key_: _Key,
    pub last_mapped_: *mut _Value,
    pub map_: flat_hash_map<
        _Key,
        _Value,
        _Hash,
        HashEq_Eq<_Key>,
        allocator<pair<_Key, _Value>>,
        container_internal_raw_hash_map_e1163<FlatHashMapPolicy<_Key, _Value>, _Hash>,
    >,
    pub _of: std::marker::PhantomData<_Hash>,
}

pub type CachedUnorderedMap_BasePage_ptr_isize = CachedUnorderedMap<*mut BasePage, isize, hash<*mut BasePage>>;

impl<T: Copy, _Value: Copy, _Hash: Copy> CachedUnorderedMap<*mut T, _Value, _Hash> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            last_key_: std::ptr::null_mut::<T>(),
            last_mapped_: std::ptr::null_mut::<_Value>(),
            map_: flat_hash_map::<
                *mut T,
                _Value,
                _Hash,
                HashEq_Eq<*mut T>,
                allocator<pair<*mut T, _Value>>,
                container_internal_raw_hash_map_e1163<FlatHashMapPolicy<*mut T, _Value>, _Hash>,
            >::absl_new_b3b2b(),
            _of: std::marker::PhantomData,
        }
    }
}

impl CachedUnorderedMap_BasePage_ptr_isize {
    #[inline]
    pub unsafe fn base_dtor_7684f(this: *mut Self) {
        flat_hash_map_BasePage_ptr_6c47::absl_dtor_d13ec(&raw mut (*this).map_);
    }

    #[inline]
    pub unsafe fn op_index(this: *mut Self, key: *const *mut BasePage) -> *mut isize {
        // nullptr value is used to indicate absence of a last key.
        if *key == (*this).last_key_ {
            return (*this).last_mapped_;
        }
        let mut it = raw_hash_set_1302::find_BasePage_ptr(&raw mut (*this).map_.base.base, key);
        if container_internal_op_eq_iterator_ref_iterator_ref_09931::<
            FlatHashMapPolicy<*mut BasePage, isize>,
            hash<*mut BasePage>,
            map_slot_type<*mut BasePage, isize>,
        >(
            &raw const it,
            &raw_hash_set_1302::end::<map_slot_type<*mut BasePage, isize>>(&raw mut (*this).map_.base.base),
        ) {
            let result =
                raw_hash_set_1302::emplace_BasePage_ptr_ref_isize_0(&raw mut (*this).map_.base.base, key, &mut 0);
            it = result.first;
        }
        (*this).last_key_ = *key;
        (*this).last_mapped_ =
            &raw mut (*raw_hash_set_1302_iterator::container_internal_op_arrow_const_9df9f(&raw const it)).second;
        &raw mut (*raw_hash_set_1302_iterator::container_internal_op_arrow_const_9df9f(&raw const it)).second
    }

    #[inline]
    pub unsafe fn Take(ret: *mut flat_hash_map_BasePage_ptr_6c47, this: *mut Self) {
        (*this).last_key_ = std::ptr::null_mut::<BasePage>();
        (*this).last_mapped_ = std::ptr::null_mut::<isize>();
        *ret = flat_hash_map_BasePage_ptr_6c47::new_flat_hash_map_BasePage_ptr_6c47_ref(&raw mut (*this).map_);
        let _tmp = rt::guard(ret);
        raw_hash_set_1302::container_internal_clear_cea12(&raw mut (*this).map_.base.base);
        core::mem::forget(_tmp);
    }
}

pub type CachedUnorderedMap_MutablePage_ptr_1ffc =
    CachedUnorderedMap<*mut MutablePage, unique_ptr_TypedSlots, hash_MutablePage_ptr>;

impl CachedUnorderedMap_MutablePage_ptr_1ffc {
    #[inline]
    pub unsafe fn base_dtor_e9ad1(this: *mut Self) {
        flat_hash_map_MutablePage_ptr_70d8::absl_dtor_4b9df(&raw mut (*this).map_);
    }

    #[inline]
    pub unsafe fn op_index_MutablePage_ptr_ref(
        this: *mut Self,
        key: *const *mut MutablePage,
    ) -> *mut unique_ptr_TypedSlots {
        // nullptr value is used to indicate absence of a last key.
        if *key == (*this).last_key_ {
            return (*this).last_mapped_;
        }
        let mut it = raw_hash_set_2e8c::find_MutablePage_ptr(&raw mut (*this).map_.base.base, key);
        if container_internal_op_eq_iterator_ref_iterator_ref_09931::<
            FlatHashMapPolicy<*mut MutablePage, unique_ptr_TypedSlots>,
            hash_MutablePage_ptr,
            map_slot_type<*mut MutablePage, unique_ptr_TypedSlots>,
        >(
            &raw const it,
            &raw_hash_set_2e8c::end::<map_slot_type<*mut MutablePage, unique_ptr_TypedSlots>>(
                &raw mut (*this).map_.base.base,
            ),
        ) {
            let result = raw_hash_set_2e8c::emplace_139d(
                &raw mut (*this).map_.base.base,
                key,
                &mut rt::scoped(unique_ptr_TypedSlots::new_157()).0,
            );
            it = result.first;
        }
        (*this).last_key_ = *key;
        (*this).last_mapped_ =
            &raw mut (*raw_hash_set_2e8c_iterator::container_internal_op_arrow_const_9df9f(&raw const it)).second;
        &raw mut (*raw_hash_set_2e8c_iterator::container_internal_op_arrow_const_9df9f(&raw const it)).second
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> raw_hash_set_2e8c_iterator {
        raw_hash_set_2e8c::begin(&raw mut (*this).map_.base.base)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_2e8c_iterator {
        raw_hash_set_2e8c::end::<map_slot_type<*mut MutablePage, unique_ptr_TypedSlots>>(
            &raw mut (*this).map_.base.base,
        )
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        (*this).last_key_ = std::ptr::null_mut::<MutablePage>();
        (*this).last_mapped_ = std::ptr::null_mut::<unique_ptr_TypedSlots>();
        raw_hash_set_2e8c::container_internal_clear_601f8(&raw mut (*this).map_.base.base);
    }
}

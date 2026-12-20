// Copyright 2024 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/heap/base/cached-unordered-map.h

use crate::src::copies::lib::__memory::unique_ptr::unique_ptr_TypedSlots;
use crate::src::copies::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    container_internal_op_eq_iterator_ref_iterator_ref_55cb5, container_internal_op_eq_iterator_ref_iterator_ref_cea87,
    raw_hash_set_1302, raw_hash_set_1302_iterator, raw_hash_set_2e8c, raw_hash_set_2e8c_iterator,
};
use crate::src::heap::cppgc_internal::heap_page::BasePage;
use crate::src::heap::mutable_page::MutablePage;
use crate::third_party::abseil_cpp::absl::container::flat_hash_map::{
    flat_hash_map_BasePage_ptr_6c47, flat_hash_map_MutablePage_ptr_70d8,
};

// A cached map that speeds up `operator[]` if used in LRU fashion.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachedUnorderedMap_BasePage_ptr_isize {
    pub last_key_: *mut BasePage,
    pub last_mapped_: *mut isize,
    pub map_: flat_hash_map_BasePage_ptr_6c47,
}

impl CachedUnorderedMap_BasePage_ptr_isize {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            last_key_: std::ptr::null_mut::<BasePage>(),
            last_mapped_: std::ptr::null_mut::<isize>(),
            map_: flat_hash_map_BasePage_ptr_6c47::new(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { flat_hash_map_BasePage_ptr_6c47::dtor(&raw mut (*this).map_); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CachedUnorderedMap_MutablePage_ptr_1ffc {
    pub last_key_: *mut MutablePage,
    pub last_mapped_: *mut unique_ptr_TypedSlots,
    pub map_: flat_hash_map_MutablePage_ptr_70d8,
}

impl CachedUnorderedMap_MutablePage_ptr_1ffc {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            last_key_: std::ptr::null_mut::<MutablePage>(),
            last_mapped_: std::ptr::null_mut::<unique_ptr_TypedSlots>(),
            map_: flat_hash_map_MutablePage_ptr_70d8::new(),
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { flat_hash_map_MutablePage_ptr_70d8::dtor(&raw mut (*this).map_); }
}

impl CachedUnorderedMap_BasePage_ptr_isize {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, key: *const *mut BasePage) -> *mut isize {
        if *key == (*this).last_key_ {
            return (*this).last_mapped_;
        }
        let mut it = raw_hash_set_1302::find_BasePage_ptr(&raw mut (*this).map_.base.base, key);
        if container_internal_op_eq_iterator_ref_iterator_ref_55cb5(
            &raw const it,
            &raw_hash_set_1302::end(&raw mut (*this).map_.base.base),
        ) {
            let result =
                raw_hash_set_1302::emplace_BasePage_ptr_ref_isize_0(&raw mut (*this).map_.base.base, key, &mut 0);
            it = result.first;
        }
        (*this).last_key_ = *key;
        (*this).last_mapped_ = &raw mut (*raw_hash_set_1302_iterator::op_arrow(&raw const it)).second;
        &raw mut (*raw_hash_set_1302_iterator::op_arrow(&raw const it)).second
    }
}

impl CachedUnorderedMap_MutablePage_ptr_1ffc {
    #[inline]
    pub unsafe fn op_index(this: *mut Self, key: *const *mut MutablePage) -> *mut unique_ptr_TypedSlots {
        if *key == (*this).last_key_ {
            return (*this).last_mapped_;
        }
        let mut it = raw_hash_set_2e8c::find_MutablePage_ptr(&raw mut (*this).map_.base.base, key);
        if container_internal_op_eq_iterator_ref_iterator_ref_cea87(
            &raw const it,
            &raw_hash_set_2e8c::end(&raw mut (*this).map_.base.base),
        ) {
            let result = raw_hash_set_2e8c::emplace_139d(
                &raw mut (*this).map_.base.base,
                key,
                &mut rt::scoped(unique_ptr_TypedSlots::new_default_delete_TypedSlots_0()).0,
            );
            it = result.first;
        }
        (*this).last_key_ = *key;
        (*this).last_mapped_ = &raw mut (*raw_hash_set_2e8c_iterator::op_arrow(&raw const it)).second;
        &raw mut (*raw_hash_set_2e8c_iterator::op_arrow(&raw const it)).second
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> raw_hash_set_2e8c_iterator {
        raw_hash_set_2e8c::begin(&raw mut (*this).map_.base.base)
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> raw_hash_set_2e8c_iterator {
        raw_hash_set_2e8c::end(&raw mut (*this).map_.base.base)
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        (*this).last_key_ = std::ptr::null_mut::<MutablePage>();
        (*this).last_mapped_ = std::ptr::null_mut::<unique_ptr_TypedSlots>();
        raw_hash_set_2e8c::clear(&raw mut (*this).map_.base.base);
    }
}

impl CachedUnorderedMap_BasePage_ptr_isize {
    #[inline]
    pub unsafe fn Take(ret: *mut flat_hash_map_BasePage_ptr_6c47, this: *mut Self) {
        (*this).last_key_ = std::ptr::null_mut::<BasePage>();
        (*this).last_mapped_ = std::ptr::null_mut::<isize>();
        *ret = flat_hash_map_BasePage_ptr_6c47::new_flat_hash_map_BasePage_ptr_6c47_ref(&raw mut (*this).map_);
        let _tmp = rt::guard(ret);
        raw_hash_set_1302::clear(&raw mut (*this).map_.base.base);
        _tmp.forget();
    }
}

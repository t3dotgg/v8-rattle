// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_set

use crate::src::d8::copies::lib::__hash_table::{
    __hash_const_iterator_07e7, __hash_const_iterator_9eb6, __hash_table_6f07, __hash_table_d8ad,
};
use crate::src::d8::copies::lib::__memory::shared_ptr::shared_ptr_Worker;
use crate::src::d8::copies::lib::__utility::pair::{pair_40f7, pair_8543};
use crate::src::d8::d8::DynamicImportData;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_shared_ptr_Worker {
    pub __table_: __hash_table_6f07,
}

impl rt::Destroy for unordered_set_shared_ptr_Worker {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_shared_ptr_Worker) { unordered_set_shared_ptr_Worker::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_DynamicImportData_ptr {
    pub __table_: __hash_table_d8ad,
}

impl unordered_set_shared_ptr_Worker {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_6f07::new() } }
}

impl unordered_set_DynamicImportData_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_d8ad::new() } }
}

impl unordered_set_shared_ptr_Worker {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_6f07::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_DynamicImportData_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_d8ad::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_shared_ptr_Worker {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator_9eb6 {
        __hash_const_iterator_9eb6::new(__hash_table_6f07::begin(&raw mut (*this).__table_))
    }
}

impl unordered_set_DynamicImportData_ptr {
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator_07e7 {
        __hash_const_iterator_07e7::new(__hash_table_d8ad::begin(&raw mut (*this).__table_))
    }
}

impl unordered_set_shared_ptr_Worker {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_9eb6 {
        __hash_const_iterator_9eb6::new(__hash_table_6f07::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_DynamicImportData_ptr {
    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator_07e7 {
        __hash_const_iterator_07e7::new(__hash_table_d8ad::end(&raw mut (*this).__table_))
    }
}

impl unordered_set_shared_ptr_Worker {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const shared_ptr_Worker) -> pair_8543 {
        pair_8543::new_39dd(__hash_table_6f07::__emplace_unique_shared_ptr_Worker_ref(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_DynamicImportData_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const *mut DynamicImportData) -> pair_40f7 {
        pair_40f7::new_4663(__hash_table_d8ad::__emplace_unique_DynamicImportData_ptr_ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_shared_ptr_Worker {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const shared_ptr_Worker) -> usize {
        __hash_table_6f07::__erase_unique_shared_ptr_Worker(&raw mut (*this).__table_, __k)
    }
}

impl unordered_set_DynamicImportData_ptr {
    #[inline]
    pub unsafe fn erase(this: *mut Self, __k: *const *mut DynamicImportData) -> usize {
        __hash_table_d8ad::__erase_unique_DynamicImportData_ptr(&raw mut (*this).__table_, __k)
    }
}

impl unordered_set_shared_ptr_Worker {
    #[inline]
    pub unsafe fn swap(this: *mut Self, __u: *mut Self) {
        __hash_table_6f07::swap(&raw mut (*this).__table_, &raw mut (*__u).__table_);
    }
}

impl unordered_set_DynamicImportData_ptr {
    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const *mut DynamicImportData) -> __hash_const_iterator_07e7 {
        __hash_const_iterator_07e7::new(__hash_table_d8ad::find_DynamicImportData_ptr(&raw mut (*this).__table_, __k))
    }
}

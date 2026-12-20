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

use crate::lib::__hash_table::{__hash_const_iterator___hash_node_string_void_ptr_ptr, __hash_table_string_e946};
use crate::lib::__utility::pair::pair_9f05;
use crate::lib::string::string;
use crate::lib::unordered_set::unordered_set_string;

impl unordered_set_string {
    #[inline]
    pub unsafe fn __Cr_dtor_61bfd(this: *mut Self) {
        __hash_table_string_e946::__Cr_dtor_03512(&raw mut (*this).__table_);
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, __u: *mut Self) -> *mut Self {
        __hash_table_string_e946::op_assign(&raw mut (*this).__table_, &raw mut (*__u).__table_);
        this
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator___hash_node_string_void_ptr_ptr {
        __hash_const_iterator___hash_node_string_void_ptr_ptr::__Cr_new___hash_iterator___hash_node_string_void_ptr_ptr_a4696(__hash_table_string_e946::begin(&raw mut (*this).__table_))
    }

    #[inline]
    pub unsafe fn __Cr_end_const_e4a23(this: *const Self) -> __hash_const_iterator___hash_node_string_void_ptr_ptr {
        __hash_table_string_e946::__Cr_end_const_32f98(&raw const (*this).__table_)
    }

    #[inline]
    pub unsafe fn __Cr_insert_string_ref_c04a6(this: *mut Self, __x: *mut string) -> pair_9f05 {
        pair_9f05::new_0071(__hash_table_string_e946::__emplace_unique_string(&raw mut (*this).__table_, __x))
    }

    #[inline]
    pub unsafe fn insert___hash_const_iterator___hash_node_string_void_ptr_ptr(
        this: *mut Self,
        p1: __hash_const_iterator___hash_node_string_void_ptr_ptr,
        __x: *mut string,
    ) -> __hash_const_iterator___hash_node_string_void_ptr_ptr {
        Self::__Cr_insert_string_ref_c04a6(this, __x).first
    }

    #[inline]
    pub unsafe fn __Cr_find_string_ref_const_8771b(
        this: *const Self,
        __k: *const string,
    ) -> __hash_const_iterator___hash_node_string_void_ptr_ptr {
        __hash_table_string_e946::__Cr_find_string_string_ref_const_1813_216f4(&raw const (*this).__table_, __k)
    }
}

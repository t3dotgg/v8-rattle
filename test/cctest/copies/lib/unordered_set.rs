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

use crate::lib::__hash_table::{
    __hash_const_iterator___hash_node_isize_void_ptr_ptr, __hash_const_iterator___hash_node_u32_void_ptr_ptr,
    __hash_table_isize_hash_isize_63fe, __hash_table_u32_hash_u32_9f31,
};
use crate::lib::__utility::pair::pair;
use crate::lib::unordered_set::{unordered_set_isize, unordered_set_u32};

impl rt::Destroy for unordered_set_isize {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_isize) { unordered_set_isize::__Cr_dtor_eee2f(this) }
}

impl unordered_set_isize {
    #[inline]
    pub unsafe fn insert_isize_ref(
        this: *mut Self,
        __x: *mut isize,
    ) -> pair<__hash_const_iterator___hash_node_isize_void_ptr_ptr, bool> {
        pair::<__hash_const_iterator___hash_node_isize_void_ptr_ptr, bool>::__Cr_new_T_185_0b785(
            __hash_table_isize_hash_isize_63fe::__emplace_unique_isize(&raw mut (*this).__table_, __x),
        )
    }
}

impl unordered_set_u32 {
    #[inline]
    pub unsafe fn insert_u32_ref(
        this: *mut Self,
        __x: *const u32,
    ) -> pair<__hash_const_iterator___hash_node_u32_void_ptr_ptr, bool> {
        pair::<__hash_const_iterator___hash_node_u32_void_ptr_ptr, bool>::__Cr_new_T_185_0b785(
            __hash_table_u32_hash_u32_9f31::__emplace_unique_u32_ref_u32_ref_790(&raw mut (*this).__table_, __x),
        )
    }

    #[inline]
    pub unsafe fn count_u32_ref(this: *const Self, __k: *const u32) -> usize {
        __hash_table_u32_hash_u32_9f31::__count_unique_u32(&raw const (*this).__table_, __k)
    }
}

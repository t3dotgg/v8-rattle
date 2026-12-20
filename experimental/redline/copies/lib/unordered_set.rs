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

use crate::experimental::redline::fast::ast::Identifier;
use crate::lib::__hash_table::__hash_table_fb29;
use crate::lib::unordered_set::{
    unordered_set_Statement_ptr, unordered_set_const_Identifier_ptr, unordered_set_vector_Statement_ptr_ptr,
};

impl rt::Destroy for unordered_set_const_Identifier_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_const_Identifier_ptr) {
        unordered_set_const_Identifier_ptr::__Cr_dtor_eee2f(this)
    }
}

impl rt::Destroy for unordered_set_Statement_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_Statement_ptr) { unordered_set_Statement_ptr::__Cr_dtor_eee2f(this) }
}

impl rt::Destroy for unordered_set_vector_Statement_ptr_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_vector_Statement_ptr_ptr) {
        unordered_set_vector_Statement_ptr_ptr::__Cr_dtor_eee2f(this)
    }
}

impl unordered_set_const_Identifier_ptr {
    #[inline]
    pub unsafe fn count_Identifier_ptr_ref(this: *const Self, __k: *const *const Identifier) -> usize {
        __hash_table_fb29::__count_unique_const_Identifier_ptr(&raw const (*this).__table_, __k)
    }
}

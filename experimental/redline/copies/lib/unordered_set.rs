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

use crate::experimental::redline::copies::lib::__hash_table::{
    __hash_table_Statement_ptr_1078, __hash_table_ecbd, __hash_table_fb29,
};
use crate::experimental::redline::copies::lib::__utility::pair::{pair_13b4, pair_d110, pair_f1f1};
use crate::experimental::redline::copies::lib::__vector::vector::vector_Statement_ptr;
use crate::experimental::redline::fast::ast::{Identifier, Statement};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_const_Identifier_ptr {
    pub __table_: __hash_table_fb29,
}

impl rt::Destroy for unordered_set_const_Identifier_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_const_Identifier_ptr) { unordered_set_const_Identifier_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_Statement_ptr {
    pub __table_: __hash_table_Statement_ptr_1078,
}

impl rt::Destroy for unordered_set_Statement_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_Statement_ptr) { unordered_set_Statement_ptr::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_vector_Statement_ptr_ptr {
    pub __table_: __hash_table_ecbd,
}

impl rt::Destroy for unordered_set_vector_Statement_ptr_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_vector_Statement_ptr_ptr) {
        unordered_set_vector_Statement_ptr_ptr::dtor(this)
    }
}

impl unordered_set_const_Identifier_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_fb29::new() } }
}

impl unordered_set_Statement_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_Statement_ptr_1078::new() } }
}

impl unordered_set_vector_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_ecbd::new() } }
}

impl unordered_set_const_Identifier_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_fb29::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_Statement_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_Statement_ptr_1078::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_vector_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_ecbd::dtor(&raw mut (*this).__table_); }
}

impl unordered_set_const_Identifier_ptr {
    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool { __hash_table_fb29::size_const(&raw const (*this).__table_) == 0 }

    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const *const Identifier) -> pair_13b4 {
        pair_13b4::new_8cca(__hash_table_fb29::__emplace_unique_Identifier_ptr_ref(&raw mut (*this).__table_, __x))
    }
}

impl unordered_set_Statement_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const *mut Statement) -> pair_d110 {
        pair_d110::new_ccb1(__hash_table_Statement_ptr_1078::__emplace_unique_Statement_ptr_ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_vector_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *const *mut vector_Statement_ptr) -> pair_f1f1 {
        pair_f1f1::new_c600(__hash_table_ecbd::__emplace_unique_vector_Statement_ptr_ptr_ref(
            &raw mut (*this).__table_,
            __x,
        ))
    }
}

impl unordered_set_const_Identifier_ptr {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const *const Identifier) -> usize {
        __hash_table_fb29::__count_unique_const_Identifier_ptr(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_Statement_ptr {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const *mut Statement) -> usize {
        __hash_table_Statement_ptr_1078::__count_unique_Statement_ptr(&raw const (*this).__table_, __k)
    }
}

impl unordered_set_vector_Statement_ptr_ptr {
    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const *mut vector_Statement_ptr) -> usize {
        __hash_table_ecbd::__count_unique_vector_Statement_ptr_ptr(&raw const (*this).__table_, __k)
    }
}

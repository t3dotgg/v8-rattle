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
    __hash_const_iterator___hash_node_usize_void_ptr_ptr, __hash_table_string_e946, __hash_table_usize_hash_usize_091a,
};
use crate::lib::__iterator::wrap_iter::{__wrap_iter_usize_ptr, op_eq};
use crate::lib::__utility::pair::pair_69c6;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_string {
    pub __table_: __hash_table_string_e946,
}

impl rt::Destroy for unordered_set_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_string) { unordered_set_string::__Cr_dtor_00d49(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_set_usize {
    pub __table_: __hash_table_usize_hash_usize_091a,
}

impl rt::Destroy for unordered_set_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_set_usize) { unordered_set_usize::dtor(this) }
}

impl unordered_set_usize {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_usize_hash_usize_091a::new() } }
}

impl unordered_set_string {
    #[inline]
    pub unsafe fn __Cr_dtor_00d49(this: *mut Self) {
        __hash_table_string_e946::__Cr_dtor_4b3ed(&raw mut (*this).__table_);
    }
}

impl unordered_set_usize {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_usize_hash_usize_091a::dtor(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __hash_table_usize_hash_usize_091a::size_const(&raw const (*this).__table_)
    }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_const_iterator___hash_node_usize_void_ptr_ptr {
        __hash_const_iterator___hash_node_usize_void_ptr_ptr::new(__hash_table_usize_hash_usize_091a::begin(
            &raw mut (*this).__table_,
        ))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_const_iterator___hash_node_usize_void_ptr_ptr {
        __hash_const_iterator___hash_node_usize_void_ptr_ptr::new(__hash_table_usize_hash_usize_091a::end(
            &raw mut (*this).__table_,
        ))
    }

    #[inline]
    pub unsafe fn __Cr_insert_usize_ref_a9a43(this: *mut Self, __x: *const usize) -> pair_69c6 {
        pair_69c6::new_62f1(__hash_table_usize_hash_usize_091a::__Cr___emplace_unique_usize_ref_usize_ref_790_322a0(
            &raw mut (*this).__table_,
            __x,
        ))
    }

    #[inline]
    pub unsafe fn count(this: *const Self, __k: *const usize) -> usize {
        __hash_table_usize_hash_usize_091a::__count_unique_usize(&raw const (*this).__table_, __k)
    }

    pub unsafe fn ctor___wrap_iter_usize_ptr(
        this: *mut Self,
        __first: __wrap_iter_usize_ptr,
        __last: __wrap_iter_usize_ptr,
    ) {
        (*this).__table_ = __hash_table_usize_hash_usize_091a::new();
        Self::insert___wrap_iter_usize_ptr(this, __first, __last);
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_usize_ptr(
        this: *mut Self,
        mut __first: __wrap_iter_usize_ptr,
        __last: __wrap_iter_usize_ptr,
    ) {
        while !op_eq(__first, __last) {
            __hash_table_usize_hash_usize_091a::__Cr___emplace_unique_usize_ref_usize_ref_790_686ce(
                &raw mut (*this).__table_,
                __first.__Cr_op_deref_const_74620(),
            );
            __wrap_iter_usize_ptr::__Cr_op_inc_53a73(&raw mut __first);
        }
    }
}

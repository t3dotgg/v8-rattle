// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/unordered_map

use crate::lib::__functional::hash::__hash_impl_usize;
use crate::lib::__functional::operations::equal_to_usize;
use crate::lib::__hash_table::{
    __hash_const_iterator_d6d5, __hash_iterator_3a45, __hash_table_67aa, __hash_table_9907, __hash_table_c4d3,
};
use crate::lib::__memory::pointer_traits::pointer_traits_pair_const_usize_usize_ptr;
use crate::lib::__utility::pair::{pair_c7ea, pair_const_usize_usize};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_string_aebe {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_string_3c4e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_usize_4400 {
    pub _empty: u8,
}

impl __unordered_map_hasher_usize_4400 {
    #[inline]
    pub unsafe fn __Cr_new_bca92() -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn __Cr_call_usize_ref_const_cc655(mut self, __x: usize) -> usize {
        (*(&raw mut self as *const __hash_impl_usize)).__Cr_call_usize_const_9a2ca(__x)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_string_4cc3 {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_string_e87e {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_usize_b1d6 {
    pub _empty: u8,
}

impl __unordered_map_equal_usize_b1d6 {
    #[inline]
    pub unsafe fn __Cr_new_966de() -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn __Cr_call_pair_const_usize_usize_ref_usize_ref_const_91d0d(
        mut self,
        __x: pair_const_usize_usize,
        __y: usize,
    ) -> bool {
        (*(&raw mut self as *const equal_to_usize)).__Cr_call_usize_ref_usize_ref_const_38365(__x.first, __y)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_6810 {
    pub __i_: __hash_iterator_3a45,
}

impl __hash_map_iterator_6810 {
    #[inline]
    pub unsafe fn __Cr_new___hash_iterator_3a45_30532(__i: __hash_iterator_3a45) -> Self { Self { __i_: __i } }

    #[inline]
    pub unsafe fn __Cr_op_arrow_const_83c75(self) -> *mut pair_const_usize_usize {
        pointer_traits_pair_const_usize_usize_ptr::__Cr_pointer_to_pair_const_usize_usize_ref_d5aa8(
            self.__i_.__Cr_op_deref_const_763de(),
        )
    }
}

#[inline]
pub unsafe fn op_eq(__x: __hash_map_iterator_6810, __y: __hash_map_iterator_6810) -> bool {
    crate::lib::__hash_table::op_eq(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_1177 {
    pub __i_: __hash_const_iterator_d6d5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_string_string {
    pub __table_: __hash_table_67aa,
}

impl rt::Destroy for unordered_map_string_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_string_string) { unordered_map_string_string::dtor(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_string_usize {
    pub __table_: __hash_table_9907,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_usize_usize {
    pub __table_: __hash_table_c4d3,
}

impl rt::Destroy for unordered_map_usize_usize {
    #[inline(always)]
    unsafe fn destroy(this: *mut unordered_map_usize_usize) { unordered_map_usize_usize::__Cr_dtor_d93fe(this) }
}

impl unordered_map_usize_usize {
    #[inline]
    pub unsafe fn __Cr_new_d8524() -> Self { Self { __table_: __hash_table_c4d3::__Cr_new_3fdf3() } }
}

impl unordered_map_string_string {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_67aa::dtor(&raw mut (*this).__table_); }
}

impl unordered_map_usize_usize {
    #[inline]
    pub unsafe fn __Cr_dtor_dd96a(this: *mut Self) { __hash_table_c4d3::__Cr_dtor_1c522(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn __Cr_dtor_d93fe(this: *mut Self) { __hash_table_c4d3::__Cr_dtor_3b488(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn __Cr_end_a0cdf(this: *mut Self) -> __hash_map_iterator_6810 {
        __hash_map_iterator_6810::__Cr_new___hash_iterator_3a45_30532(__hash_table_c4d3::__Cr_end_b6bb2(
            &raw mut (*this).__table_,
        ))
    }

    #[inline]
    pub unsafe fn insert(this: *mut Self, __x: *mut pair_const_usize_usize) -> pair_c7ea {
        pair_c7ea::new_5702(__hash_table_c4d3::__emplace_unique_pair_const_usize_usize(&raw mut (*this).__table_, __x))
    }

    #[inline]
    pub unsafe fn erase(this: *mut Self, __p: __hash_map_iterator_6810) -> __hash_map_iterator_6810 {
        __hash_map_iterator_6810::__Cr_new___hash_iterator_3a45_30532(__hash_table_c4d3::erase(
            &raw mut (*this).__table_,
            __hash_const_iterator_d6d5::__Cr_new___hash_iterator_3a45_ref_75cd9(__p.__i_),
        ))
    }

    #[inline]
    pub unsafe fn __Cr_find_usize_ref_a2ddc(this: *mut Self, __k: *const usize) -> __hash_map_iterator_6810 {
        __hash_map_iterator_6810::__Cr_new___hash_iterator_3a45_30532(
            __hash_table_c4d3::__Cr_find_usize_usize_ref_1792_300df(&raw mut (*this).__table_, __k),
        )
    }
}

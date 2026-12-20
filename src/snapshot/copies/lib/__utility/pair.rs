//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/pair.h

use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::__utility::integer_sequence::{__integer_sequence_usize, __integer_sequence_usize_0};
use crate::lib::__utility::pair::{__get_pair_0, __get_pair_1};
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::tuple;
use crate::src::copies::lib::__utility::pair::{pair_const_i8_ptr_i32, pair_const_string_i32};
use crate::src::copies::lib::tuple::{__Cr_get_0_u32_ref_tuple_u32_ref_ref_1086_6bccf, __Cr_tuple_u32_ref_08377};
use crate::src::snapshot::copies::lib::__tree::__tree_iterator_d758;
use crate::src::snapshot::copies::lib::list::list_RootIndex;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_const_u32_list_RootIndex {
    pub first: u32,
    pub second: list_RootIndex,
}

impl pair_const_u32_list_RootIndex {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { list_RootIndex::dtor(&raw mut (*this).second); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct pair_702d {
    pub first: __tree_iterator_d758,
    pub second: bool,
}

impl pair_const_string_i32 {
    #[inline]
    pub unsafe fn ctor_i8_ptr_ref_i32_0(this: *mut Self, __u1: *const i8, __u2: *mut i32) {
        string::ctor_0(&raw mut (*this).first, __u1, rt::zeroed!(allocator_i8));
        (*this).second = *__u2;
    }
}

impl pair_702d {
    #[inline]
    pub unsafe fn new_6c89(__u1: __tree_iterator_d758, __u2: bool) -> Self { Self { first: __u1, second: __u2 } }
}

impl pair_const_string_i32 {
    #[inline]
    pub unsafe fn ctor_const_i8_ptr_i32_0(this: *mut Self, __p: *mut pair_const_i8_ptr_i32) {
        string::ctor_0(&raw mut (*this).first, (*__p).first, rt::zeroed!(allocator_i8));
        (*this).second = (*__p).second;
    }
}

impl pair_const_u32_list_RootIndex {
    #[inline]
    pub unsafe fn ctor_u32_ref(
        this: *mut Self,
        __pc: piecewise_construct_t,
        mut __first_args: __Cr_tuple_u32_ref_08377,
        __second_args: tuple,
    ) {
        Self::ctor_u32_ref_0(
            this,
            __pc,
            &raw mut __first_args,
            __second_args,
            rt::zeroed!(__integer_sequence_usize_0),
            rt::zeroed!(__integer_sequence_usize),
        );
    }

    #[inline]
    pub unsafe fn ctor_u32_ref_0(
        this: *mut Self,
        p1: piecewise_construct_t,
        __first_args: *mut __Cr_tuple_u32_ref_08377,
        __second_args: tuple,
        p4: __integer_sequence_usize_0,
        p5: __integer_sequence_usize,
    ) {
        (*this).first = *__Cr_get_0_u32_ref_tuple_u32_ref_ref_1086_6bccf(__first_args);
        list_RootIndex::ctor(&raw mut (*this).second);
    }
}

#[inline]
pub unsafe fn make_pair_i8_ptr_ref_i32_ref(__t1: *const i8, __t2: i32) -> pair_const_i8_ptr_i32 {
    pair_const_i8_ptr_i32::new_i8_ptr_ref_i32_ref_0(__t1, __t2)
}

impl __get_pair_0 {
    #[inline]
    pub unsafe fn get_const_u32_list_RootIndex(__p: *const pair_const_u32_list_RootIndex) -> *const u32 {
        &raw const (*__p).first
    }
}

impl __get_pair_1 {
    #[inline]
    pub unsafe fn get_const_u32_list_RootIndex(__p: *const pair_const_u32_list_RootIndex) -> *const list_RootIndex {
        &raw const (*__p).second
    }
}

#[inline]
pub unsafe fn get_0_const_u32_list_RootIndex(__p: *const pair_const_u32_list_RootIndex) -> *const u32 {
    __get_pair_0::get_const_u32_list_RootIndex(__p)
}

#[inline]
pub unsafe fn get_1_const_u32_list_RootIndex(__p: *const pair_const_u32_list_RootIndex) -> *const list_RootIndex {
    __get_pair_1::get_const_u32_list_RootIndex(__p)
}

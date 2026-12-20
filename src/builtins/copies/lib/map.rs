// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/map

use crate::lib::__functional::operations::{less, less_string};
use crate::src::builtins::copies::lib::__tree::{__tree_dd3b, __tree_iterator_8f1b, __tree_iterator_988f};
use crate::src::builtins::copies::lib::__utility::pair::{pair_0a8f, pair_pair_usize_usize_bool};
use crate::src::copies::lib::__functional::operations::less_pair_usize_usize;
use crate::src::copies::lib::__tree::__tree_4a9c;
use crate::src::copies::lib::map::{__map_value_compare_pair_usize_usize_4e11, map_pair_usize_usize_bool};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_9b2f {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_value_compare_string_e15c {
    pub _empty: u8,
}

impl __map_value_compare_string_e15c {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_pair_usize_usize_4e11 {
    #[inline]
    pub unsafe fn new(__c: less_pair_usize_usize) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_9b2f {
    #[inline]
    pub unsafe fn new(__c: less_string) -> Self { Self { _empty: 0 } }
}

impl __map_value_compare_string_e15c {
    #[inline]
    pub unsafe fn key_comp(this: *const Self) -> *const less { this as *const less }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_6dd2 {
    pub __i_: __tree_iterator_8f1b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __map_iterator_c531 {
    pub __i_: __tree_iterator_988f,
}

impl __map_iterator_6dd2 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_8f1b) -> Self { Self { __i_: __i } }
}

impl __map_iterator_c531 {
    #[inline]
    pub unsafe fn new(__i: __tree_iterator_988f) -> Self { Self { __i_: __i } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct map_string_i32 {
    pub __tree_: __tree_dd3b,
}

impl map_pair_usize_usize_bool {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_4a9c::ctor(
            &raw mut (*this).__tree_,
            __map_value_compare_pair_usize_usize_4e11::new(rt::zeroed!(less_pair_usize_usize)),
        );
    }
}

impl map_string_i32 {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        __tree_dd3b::ctor(&raw mut (*this).__tree_, __map_value_compare_string_9b2f::new(rt::zeroed!(less_string)));
    }
}

impl map_pair_usize_usize_bool {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_4a9c::dtor(&raw mut (*this).__tree_); }
}

impl map_string_i32 {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __tree_dd3b::dtor(&raw mut (*this).__tree_); }
}

impl map_pair_usize_usize_bool {
    #[inline]
    pub unsafe fn insert_pair_pair_usize_usize_bool_0(
        this: *mut Self,
        __p: *mut pair_pair_usize_usize_bool,
    ) -> pair_0a8f {
        pair_0a8f::new_ba28(__tree_4a9c::__emplace_unique_pair_pair_usize_usize_bool(&raw mut (*this).__tree_, __p))
    }
}

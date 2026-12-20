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

use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::stdexcept::__Cr___throw_out_of_range_i8_ptr_e8486;
use crate::lib::string::string;
use crate::lib::tuple::forward_as_tuple;
use crate::src::roots::roots::RootIndex;
use crate::src::snapshot::copies::lib::__functional::hash::__hash_impl_RootIndex;
use crate::src::snapshot::copies::lib::__functional::operations::equal_to_RootIndex;
use crate::src::snapshot::copies::lib::__hash_table::{__hash_iterator_a1c9, __hash_table_fc11};
use crate::src::snapshot::copies::lib::__memory::pointer_traits::pointer_traits_pair_const_RootIndex_string_ptr;
use crate::src::snapshot::copies::lib::__utility::pair::pair_const_RootIndex_string;
use crate::src::snapshot::copies::lib::tuple::forward_as_tuple_RootIndex;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_RootIndex_4534 {
    pub _empty: u8,
}

impl __unordered_map_hasher_RootIndex_4534 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn call(mut self, __x: RootIndex) -> usize {
        (*(&raw mut self as *const __hash_impl_RootIndex)).call(__x)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_RootIndex_e97c {
    pub _empty: u8,
}

impl __unordered_map_equal_RootIndex_e97c {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_RootIndex_string, __y: RootIndex) -> bool {
        (*(&raw mut self as *const equal_to_RootIndex)).call((*__x).first, __y)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_ed93 {
    pub __i_: __hash_iterator_a1c9,
}

impl __hash_map_iterator_ed93 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_a1c9) -> Self { Self { __i_: __i } }

    #[inline]
    pub unsafe fn op_arrow(self) -> *mut pair_const_RootIndex_string {
        pointer_traits_pair_const_RootIndex_string_ptr::pointer_to(self.__i_.op_deref())
    }
}

#[inline]
pub unsafe fn op_eq(__x: __hash_map_iterator_ed93, __y: __hash_map_iterator_ed93) -> bool {
    crate::src::snapshot::copies::lib::__hash_table::op_eq(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_RootIndex_string {
    pub __table_: __hash_table_fc11,
}

impl unordered_map_RootIndex_string {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_fc11::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __hash_table_fc11::dtor(&raw mut (*this).__table_); }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_ed93 {
        __hash_map_iterator_ed93::new(__hash_table_fc11::end(&raw mut (*this).__table_))
    }

    #[inline]
    pub unsafe fn find(this: *mut Self, __k: *const RootIndex) -> __hash_map_iterator_ed93 {
        __hash_map_iterator_ed93::new(__hash_table_fc11::find_RootIndex(&raw mut (*this).__table_, __k))
    }

    pub unsafe fn op_index(this: *mut Self, __k: *mut RootIndex) -> *mut string {
        &raw mut (*__hash_table_fc11::__emplace_unique_a9ff(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_RootIndex(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }

    pub unsafe fn at(this: *mut Self, __k: *const RootIndex) -> *mut string {
        let i = Self::find(this, __k);
        if op_eq(i, Self::end(this)) {
            __Cr___throw_out_of_range_i8_ptr_e8486(c"unordered_map::at: key not found".as_ptr());
        }
        &raw mut (*i.op_arrow()).second
    }
}

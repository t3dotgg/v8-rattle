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

use crate::lib::__functional::operations::equal_to_string;
use crate::lib::__hash_table::__hash_table_c4d3;
use crate::lib::__utility::pair::pair_c7ea;
use crate::lib::__utility::piecewise_construct::piecewise_construct_;
use crate::lib::string::{__string_hash_i8_allocator_i8, string};
use crate::lib::tuple::forward_as_tuple;
use crate::lib::unordered_map::unordered_map_usize_usize;
use crate::src::builtins::copies::lib::__hash_table::{
    __hash_const_iterator_eeb8, __hash_iterator_97db, __hash_table_e7d0, op_eq___hash_const_iterator_eeb8_ref,
};
use crate::src::builtins::copies::lib::__memory::pointer_traits::pointer_traits_126a;
use crate::src::builtins::copies::lib::__utility::pair::pair_const_string_757d;
use crate::src::builtins::profile_data_reader::ProfileDataFromFileInternal;
use crate::src::copies::lib::tuple::forward_as_tuple_string_ref;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_hasher_string_9ce4 {
    pub _empty: u8,
}

impl __unordered_map_hasher_string_9ce4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn call(mut self, __x: *const string) -> usize {
        (*(&raw mut self as *const __string_hash_i8_allocator_i8)).call(__x)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __unordered_map_equal_string_29d0 {
    pub _empty: u8,
}

impl __unordered_map_equal_string_29d0 {
    #[inline]
    pub unsafe fn new() -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn call(mut self, __x: *const pair_const_string_757d, __y: *const string) -> bool {
        (*(&raw mut self as *const equal_to_string))
            .__Cr_call_string_ref_string_ref_const_d583a(&raw const (*__x).first, __y)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_iterator_b413 {
    pub __i_: __hash_iterator_97db,
}

impl __hash_map_iterator_b413 {
    #[inline]
    pub unsafe fn new(__i: __hash_iterator_97db) -> Self { Self { __i_: __i } }

    #[inline]
    pub unsafe fn op_deref(self) -> *mut pair_const_string_757d { self.__i_.op_deref() }

    #[inline]
    pub unsafe fn op_inc(this: *mut Self) -> *mut Self {
        __hash_iterator_97db::op_inc(&raw mut (*this).__i_);
        this
    }
}

#[inline]
pub unsafe fn op_eq(__x: __hash_map_iterator_b413, __y: __hash_map_iterator_b413) -> bool {
    crate::src::builtins::copies::lib::__hash_table::op_eq(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct __hash_map_const_iterator_9f10 {
    pub __i_: __hash_const_iterator_eeb8,
}

impl __hash_map_const_iterator_9f10 {
    #[inline]
    pub unsafe fn new(__i: __hash_const_iterator_eeb8) -> Self { Self { __i_: __i } }

    #[inline]
    pub unsafe fn op_arrow(self) -> *const pair_const_string_757d {
        pointer_traits_126a::pointer_to(self.__i_.op_deref())
    }
}

#[inline]
pub unsafe fn op_eq___hash_map_const_iterator_9f10_ref(
    __x: __hash_map_const_iterator_9f10,
    __y: __hash_map_const_iterator_9f10,
) -> bool {
    op_eq___hash_const_iterator_eeb8_ref(__x.__i_, __y.__i_)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct unordered_map_string_41e4 {
    pub __table_: __hash_table_e7d0,
}

impl unordered_map_string_41e4 {
    #[inline]
    pub unsafe fn new() -> Self { Self { __table_: __hash_table_e7d0::new() } }

    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __hash_map_iterator_b413 {
        __hash_map_iterator_b413::new(__hash_table_e7d0::begin(&raw mut (*this).__table_))
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __hash_map_iterator_b413 {
        __hash_map_iterator_b413::new(__hash_table_e7d0::end(&raw mut (*this).__table_))
    }

    #[inline]
    pub unsafe fn end_const(this: *const Self) -> __hash_map_const_iterator_9f10 {
        __hash_map_const_iterator_9f10::new(__hash_table_e7d0::end_const(&raw const (*this).__table_))
    }
}

impl unordered_map_usize_usize {
    #[inline]
    pub unsafe fn emplace_usize_ref_usize_ref(this: *mut Self, __args: *mut usize, __args_2: *mut usize) -> pair_c7ea {
        pair_c7ea::new_5702(__hash_table_c4d3::__emplace_unique_usize_ref_usize_ref(
            &raw mut (*this).__table_,
            __args,
            __args_2,
        ))
    }
}

impl unordered_map_string_41e4 {
    #[inline]
    pub unsafe fn find(this: *const Self, __k: *const string) -> __hash_map_const_iterator_9f10 {
        __hash_map_const_iterator_9f10::new(__hash_table_e7d0::find_string(&raw const (*this).__table_, __k))
    }

    pub unsafe fn op_index(this: *mut Self, __k: *const string) -> *mut ProfileDataFromFileInternal {
        &raw mut (*__hash_table_e7d0::__emplace_unique_4d26(
            &raw mut (*this).__table_,
            piecewise_construct_.p(),
            &mut forward_as_tuple_string_ref(__k),
            &mut forward_as_tuple(),
        )
        .first
        .op_arrow())
        .second
    }
}

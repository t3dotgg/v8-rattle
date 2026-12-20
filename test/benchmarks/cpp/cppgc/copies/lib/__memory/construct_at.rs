// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/construct_at.h

use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::tuple::{__Cr_tuple_string_ref_7c4f5, tuple};
use crate::test_::benchmarks::cpp::copies::lib::__memory::allocator::allocator_2dd9;
use crate::test_::benchmarks::cpp::copies::lib::__tree::__tree_node_8d61;
use crate::test_::benchmarks::cpp::copies::lib::__utility::pair::pair_const_string_Counter;

#[inline]
pub unsafe fn construct_at_5145(
    __location: *mut __tree_node_8d61,
    __args: allocator_2dd9,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_7c4f5,
    __args_5: tuple,
) -> *mut __tree_node_8d61 {
    __tree_node_8d61::ctor_38bf(__location, __args, __args_3, __args_4, __args_5);
    __location
}

#[inline]
pub unsafe fn construct_at_8e6e(
    __location: *mut pair_const_string_Counter,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple,
) -> *mut pair_const_string_Counter {
    pair_const_string_Counter::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_4196f(
        __location, __args, __args_3, __args_4,
    );
    __location
}

#[inline]
pub unsafe fn __construct_at_5a06(
    __location: *mut __tree_node_8d61,
    __args: allocator_2dd9,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_string_ref_7c4f5,
    __args_5: tuple,
) -> *mut __tree_node_8d61 {
    construct_at_5145(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_b7d3(
    __location: *mut pair_const_string_Counter,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_string_ref_7c4f5,
    __args_4: tuple,
) -> *mut pair_const_string_Counter {
    construct_at_8e6e(__location, __args, __args_3, __args_4)
}

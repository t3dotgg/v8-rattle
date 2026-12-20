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

use crate::lib::__memory::allocator::allocator;
use crate::lib::__tree::__tree_node_8d61;
use crate::lib::__utility::pair::pair;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::third_party::google_benchmark_chrome::src::include::benchmark::counter::Counter;

// construct_at

#[inline]
pub unsafe fn construct_at_1266(
    __location: *mut __tree_node_8d61,
    __na: allocator<__tree_node_8d61>,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut string>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __tree_node_8d61 {
    __tree_node_8d61::ctor_38bf(__location, __na, __args, __args_2, __args_3);
    __location
}

#[inline]
pub unsafe fn construct_at_3ba7(
    __location: *mut pair<string, Counter>,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*mut string>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair<string, Counter> {
    pair::<string, Counter>::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_4196f(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn __construct_at_5a06(
    __location: *mut __tree_node_8d61,
    __args: allocator<__tree_node_8d61>,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut string>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __tree_node_8d61 {
    construct_at_1266(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_b7d3(
    __location: *mut pair<string, Counter>,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut string>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair<string, Counter> {
    construct_at_3ba7(__location, __args, __args_3, __args_4)
}

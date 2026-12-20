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

use crate::lib::__memory::allocator::allocator_2dd9;
use crate::lib::__tree::__Cr___tree_node_c55ed;
use crate::lib::__utility::pair::pair_const_string_Counter;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::opaque::__value_type_string_Counter;

// construct_at

#[inline]
pub unsafe fn construct_at_1266(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
    __na: allocator_2dd9,
    __args: piecewise_construct_t,
    __args_2: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_3: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter> {
    __Cr___tree_node_c55ed::<__value_type_string_Counter, pair_const_string_Counter>::ctor_38bf(
        __location, __na, __args, __args_2, __args_3,
    );
    __location
}

#[inline]
pub unsafe fn construct_at_3ba7(
    __location: *mut pair_const_string_Counter,
    __pc: piecewise_construct_t,
    __first_args: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __second_args: __Cr_tuple_ae173,
) -> *mut pair_const_string_Counter {
    pair_const_string_Counter::__Cr_ctor_string_ref_piecewise_construct_t_tuple_string_ref_tuple_21_4196f(
        __location,
        __pc,
        __first_args,
        __second_args,
    );
    __location
}

#[inline]
pub unsafe fn __construct_at_5a06(
    __location: *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter>,
    __args: allocator_2dd9,
    __args_3: piecewise_construct_t,
    __args_4: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_5: __Cr_tuple_ae173,
) -> *mut __Cr___tree_node_c55ed<__value_type_string_Counter, pair_const_string_Counter> {
    construct_at_1266(__location, __args, __args_3, __args_4, __args_5)
}

#[inline]
pub unsafe fn __construct_at_b7d3(
    __location: *mut pair_const_string_Counter,
    __args: piecewise_construct_t,
    __args_3: __Cr_tuple_39ed7<*mut basic_string<i8>>,
    __args_4: __Cr_tuple_ae173,
) -> *mut pair_const_string_Counter {
    construct_at_3ba7(__location, __args, __args_3, __args_4)
}

// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/allocator_traits.h

use crate::lib::__memory::allocator::allocator_2dd9;
use crate::lib::__memory::allocator_traits::allocator_traits;
use crate::lib::__utility::pair::pair_const_string_Counter;
use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::string::basic_string;
use crate::lib::tuple::{__Cr_tuple_39ed7, __Cr_tuple_ae173};
use crate::test_::benchmarks::cpp::cppgc::copies::lib::__memory::construct_at::__construct_at_b7d3;

impl allocator_traits<allocator_2dd9> {
    #[inline]
    pub unsafe fn construct_69c7(
        p1: allocator_2dd9,
        __p: *mut pair_const_string_Counter,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_39ed7<*mut basic_string<i8>>,
        __args_5: __Cr_tuple_ae173,
    ) {
        __construct_at_b7d3(__p, __args, __args_4, __args_5);
    }
}

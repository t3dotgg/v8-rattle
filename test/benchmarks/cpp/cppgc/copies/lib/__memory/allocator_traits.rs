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

use crate::lib::__utility::piecewise_construct::piecewise_construct_t;
use crate::lib::tuple::{__Cr_tuple_string_ref_7c4f5, tuple};
use crate::test_::benchmarks::cpp::copies::lib::__memory::allocator::allocator_2dd9;
use crate::test_::benchmarks::cpp::copies::lib::__memory::allocator_traits::allocator_traits_bfc0;
use crate::test_::benchmarks::cpp::copies::lib::__utility::pair::pair_const_string_Counter;
use crate::test_::benchmarks::cpp::cppgc::copies::lib::__memory::construct_at::__construct_at_b7d3;

impl allocator_traits_bfc0 {
    #[inline]
    pub unsafe fn construct_69c7(
        p1: allocator_2dd9,
        __p: *mut pair_const_string_Counter,
        __args: piecewise_construct_t,
        __args_4: __Cr_tuple_string_ref_7c4f5,
        __args_5: tuple,
    ) {
        __construct_at_b7d3(__p, __args, __args_4, __args_5);
    }
}

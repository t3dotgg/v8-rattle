// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/data.h

use crate::lib::array::__Cr_array_389e5;
use crate::test_::unittests::base::small_vector_unittest::NonTrivial_i32;

#[inline]
pub unsafe fn data_array_NonTrivial_i32_0(__c: *mut __Cr_array_389e5<NonTrivial_i32, 8>) -> *mut NonTrivial_i32 {
    __Cr_array_389e5::<NonTrivial_i32, 8>::data(__c)
}

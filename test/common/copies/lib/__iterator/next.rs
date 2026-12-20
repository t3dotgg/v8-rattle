// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/next.h

use crate::test_::common::copies::lib::__iterator::advance::advance_31ac;
use crate::test_::common::copies::lib::__iterator::wrap_iter::__wrap_iter_TestInfo_ptr_ptr;

#[inline]
pub unsafe fn next___wrap_iter_TestInfo_ptr_ptr_0(
    mut __x: __wrap_iter_TestInfo_ptr_ptr,
    __n: isize,
) -> __wrap_iter_TestInfo_ptr_ptr {
    advance_31ac(&raw mut __x, __n);
    __x
}

// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/advance.h

use crate::lib::__iterator::iterator_traits::random_access_iterator_tag;
use crate::lib::__utility::convert_to_integral::__Cr___convert_to_integral_isize_0cb1d;
use crate::test_::common::copies::lib::__iterator::wrap_iter::__wrap_iter_TestInfo_ptr_ptr;

#[inline]
pub unsafe fn __advance___wrap_iter_TestInfo_ptr_ptr(
    __i: *mut __wrap_iter_TestInfo_ptr_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_TestInfo_ptr_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn advance_31ac(__i: *mut __wrap_iter_TestInfo_ptr_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_0cb1d(__orig_n);
    __advance___wrap_iter_TestInfo_ptr_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/distance.h

use crate::lib::__iterator::move_iterator::move_iterator_string_ptr;
use crate::src::copies::lib::map::__map_iterator_51cf;
use crate::test_::common::copies::lib::__iterator::move_iterator::{
    move_iterator_TestSuite_ptr_ptr, op_sub_e1ab, op_sub_string_ptr_string_ptr,
};
use crate::test_::common::copies::lib::__iterator::wrap_iter::{__wrap_iter_TestInfo_ptr_ptr, op_sub_TestInfo_ptr_ptr};
use crate::test_::common::copies::lib::map::op_ne___map_iterator_51cf_ref;

#[inline]
pub unsafe fn __distance_const_i8_ptr_ptr_0(__first: *const *const i8, __last: *const *const i8) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_TestInfo_ptr_ptr_0(
    __first: __wrap_iter_TestInfo_ptr_ptr,
    __last: __wrap_iter_TestInfo_ptr_ptr,
) -> isize {
    op_sub_TestInfo_ptr_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_string_ptr_0(
    __first: move_iterator_string_ptr,
    __last: move_iterator_string_ptr,
) -> isize {
    op_sub_string_ptr_string_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_6e89(
    __first: move_iterator_TestSuite_ptr_ptr,
    __last: move_iterator_TestSuite_ptr_ptr,
) -> isize {
    op_sub_e1ab(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_b6e8(mut __first: __map_iterator_51cf, __last: __map_iterator_51cf) -> isize {
    let mut r: isize = 0;
    while op_ne___map_iterator_51cf_ref(__first, __last) {
        r = r.wrapping_add(1);
        __map_iterator_51cf::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn distance_const_i8_ptr_ptr(__first: *const *const i8, __last: *const *const i8) -> isize {
    __distance_const_i8_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_1190(__first: __map_iterator_51cf, __last: __map_iterator_51cf) -> isize {
    __distance_b6e8(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_TestInfo_ptr_ptr(
    __first: __wrap_iter_TestInfo_ptr_ptr,
    __last: __wrap_iter_TestInfo_ptr_ptr,
) -> isize {
    __distance___wrap_iter_TestInfo_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_string_ptr(
    __first: move_iterator_string_ptr,
    __last: move_iterator_string_ptr,
) -> isize {
    __distance_move_iterator_string_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_TestSuite_ptr_ptr(
    __first: move_iterator_TestSuite_ptr_ptr,
    __last: move_iterator_TestSuite_ptr_ptr,
) -> isize {
    __distance_6e89(__first, __last)
}

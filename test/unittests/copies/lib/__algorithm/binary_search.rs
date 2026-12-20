//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/binary_search.h

use crate::lib::__algorithm::comp::__less;
use crate::test_::unittests::copies::lib::__algorithm::lower_bound::lower_bound_i32_ptr_ptr_i32_ptr___less_ref;

#[inline]
pub unsafe fn binary_search_i32_ptr_ptr_i32_ptr___less(
    mut __first: *mut *mut i32,
    __last: *mut *mut i32,
    __value: *const *mut i32,
    mut __comp: __less,
) -> bool {
    __first = lower_bound_i32_ptr_ptr_i32_ptr___less_ref(__first, __last, __value, &raw mut __comp);
    __first != __last && !__comp.call_i32_ptr_i32_ptr(*__value, *__first)
}

#[inline]
pub unsafe fn binary_search_i32_ptr_ptr_i32_ptr(
    __first: *mut *mut i32,
    __last: *mut *mut i32,
    __value: *const *mut i32,
) -> bool {
    binary_search_i32_ptr_ptr_i32_ptr___less(__first, __last, __value, rt::zeroed!(__less))
}

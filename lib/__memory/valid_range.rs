//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/valid_range.h

use crate::lib::__algorithm::comp::__less;
use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::lib::__memory::pointer_traits::__to_address___wrap_iter_const_i8_ptr_0;

// This function attempts to detect invalid ranges as defined above. Specifically, it checks bullet (2). This also means
// that it doesn't return whether a range is actually valid, but only whether a range is definitely not valid.
// The checks may be extended in the future.
#[inline]
pub unsafe fn __is_valid_range_i8(__first: *const i8, __last: *const i8) -> bool {
    !rt::zeroed!(__less).__Cr_call_const_i8_ptr_const_i8_ptr_i8_ptr_ref_i8_ptr_ref_const_42_9c704(__last, __first)
}

#[inline]
pub unsafe fn __is_valid_range_i32(__first: *const i32, __last: *const i32) -> bool {
    !rt::zeroed!(__less).call_const_i32_ptr_const_i32_ptr(__last, __first)
}

// This function allows the compiler to assume that [__first, __last) is a valid range as defined above.
//
// In practice, we only add explicit assumptions for bullets (1) and (3). These assumptions allow (currently only
// clang-based compilers) to auto-vectorize algorithms that contain early returns.
#[inline]
pub unsafe fn __assume_valid_range_750e(__first: *mut __wrap_iter_const_i8_ptr, __last: *mut __wrap_iter_const_i8_ptr) {
    std::convert::identity(__to_address___wrap_iter_const_i8_ptr_0(*__first));
    std::convert::identity(__to_address___wrap_iter_const_i8_ptr_0(*__last));
}

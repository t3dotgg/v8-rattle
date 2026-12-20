//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/is_pointer_in_range.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__algorithm::comp::__less;
use crate::lib::__memory::valid_range::{__is_valid_range_i32, __is_valid_range_i8};

#[inline]
pub unsafe fn __is_pointer_in_range_i8_i8_0(__begin: *const i8, __end: *const i8, __ptr: *const i8) -> bool {
    rt::check!(__is_valid_range_i8(__begin, __end), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"is_pointer_in_range.h:38: libc++ Hardening assertion std::__is_valid_range(__begin, __end) failed: [__begin, __end) is not a valid range\n".as_ptr()));
    !rt::zeroed!(__less).__Cr_call_const_i8_ptr_const_i8_ptr_i8_ptr_ref_i8_ptr_ref_const_42_9c704(__ptr, __begin)
        && rt::zeroed!(__less).__Cr_call_const_i8_ptr_const_i8_ptr_i8_ptr_ref_i8_ptr_ref_const_42_9c704(__ptr, __end)
}

#[inline]
pub unsafe fn __is_pointer_in_range_i32_i32_0(__begin: *const i32, __end: *const i32, __ptr: *const i32) -> bool {
    rt::check!(__is_valid_range_i32(__begin, __end), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"is_pointer_in_range.h:38: libc++ Hardening assertion std::__is_valid_range(__begin, __end) failed: [__begin, __end) is not a valid range\n".as_ptr()));
    !rt::zeroed!(__less).call_const_i32_ptr_const_i32_ptr(__ptr, __begin)
        && rt::zeroed!(__less).call_const_i32_ptr_const_i32_ptr(__ptr, __end)
}

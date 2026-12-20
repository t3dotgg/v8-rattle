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
use crate::lib::__algorithm::comp::__Cr___less_9257e;
use crate::lib::__memory::valid_range::__is_valid_range;

#[inline]
pub unsafe fn __is_pointer_in_range<_Tp: Copy>(__begin: *const _Tp, __end: *const _Tp, __ptr: *const _Tp) -> bool {
    rt::check!(__is_valid_range::<_Tp>(__begin, __end), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"is_pointer_in_range.h:38: libc++ Hardening assertion std::__is_valid_range(__begin, __end) failed: [__begin, __end) is not a valid range\n".as_ptr()));
    !rt::zeroed!(__Cr___less_9257e).__Cr_call_T_T_const_42_094b9::<_Tp>(__ptr, __begin)
        && rt::zeroed!(__Cr___less_9257e).__Cr_call_T_T_const_42_094b9::<_Tp>(__ptr, __end)
}

#[inline]
pub unsafe fn __is_pointer_in_range_i8_ptr<_Up: Copy>(__begin: *const i8, __end: *const i8, __ptr: *const _Up) -> bool {
    __begin <= __ptr as *const i8 && (__ptr as *const i8) < __end
}

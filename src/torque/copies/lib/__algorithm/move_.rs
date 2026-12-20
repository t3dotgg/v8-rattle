//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/move.h

use crate::lib::__algorithm::in_out_result::{
    __in_out_result_6296, __in_out_result_ae76, __in_out_result_ed49, __in_out_result_string_ptr_string_ptr,
};
use crate::lib::__iterator::reverse_iterator::reverse_iterator;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::string::basic_string;
use crate::src::torque::copies::lib::__algorithm::copy_move_common::{
    __copy_move_unwrap_iters_0c7f, __copy_move_unwrap_iters_39aa, __copy_move_unwrap_iters_5877,
    __copy_move_unwrap_iters_a47b,
};
use crate::src::torque::declarable::ExternMacro;

#[inline]
pub unsafe fn __move_3c3c(
    __first: *mut *const ExternMacro,
    __last: *mut *const ExternMacro,
    __result: __wrap_iter<*mut *const ExternMacro>,
) -> __in_out_result_6296 {
    __copy_move_unwrap_iters_39aa(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_d43c(
    __first: __wrap_iter<*mut *const ExternMacro>,
    __last: __wrap_iter<*mut *const ExternMacro>,
    __result: __wrap_iter<*mut *const ExternMacro>,
) -> __in_out_result_ae76 {
    __copy_move_unwrap_iters_5877(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_7c98(
    __first: reverse_iterator<*mut *const ExternMacro>,
    __last: reverse_iterator<*mut *const ExternMacro>,
    __result: reverse_iterator<__wrap_iter<*mut *const ExternMacro>>,
) -> __in_out_result_ed49 {
    __copy_move_unwrap_iters_0c7f(__first, __last, __result)
}

#[inline]
pub unsafe fn __move_467d(
    __first: *mut basic_string<i8>,
    __last: *mut basic_string<i8>,
    __result: *mut basic_string<i8>,
) -> __in_out_result_string_ptr_string_ptr {
    __copy_move_unwrap_iters_a47b(__first, __last, __result)
}

#[inline]
pub unsafe fn move__string_ptr_string_ptr(
    __first: *mut basic_string<i8>,
    __last: *mut basic_string<i8>,
    __result: *mut basic_string<i8>,
) -> *mut basic_string<i8> {
    __move_467d(__first, __last, __result).__out_
}

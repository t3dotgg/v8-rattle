//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_n.h

use crate::lib::__algorithm::copy_n::{__Cr___copy_n_T_isize_T_35_0f65d, __Cr___copy_n_T_isize_T_35_9d6fd};
use crate::lib::__iterator::wrap_iter::__wrap_iter;

#[inline]
pub unsafe fn copy_n_i8_ptr_usize_i8_ptr_0(__first: *mut i8, __n: usize, __result: *mut i8) -> *mut i8 {
    let converted = __n;
    __Cr___copy_n_T_isize_T_35_9d6fd::<i8>(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_7aba(__first: __wrap_iter<*const i8>, __n: isize, __result: *mut i8) -> *mut i8 {
    let converted = __n;
    __Cr___copy_n_T_isize_T_35_0f65d::<i8>(__first, converted, __result).__out_
}

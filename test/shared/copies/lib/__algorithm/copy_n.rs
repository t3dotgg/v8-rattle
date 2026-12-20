//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_n.h

use crate::lib::__iterator::wrap_iter::__wrap_iter_const_i8_ptr;
use crate::src::copies::lib::__algorithm::copy_n::__copy_n_2a6e;
use crate::src::copies::lib::__algorithm::in_out_result::__in_out_result_i8_ptr_i8_ptr;
use crate::test_::shared::copies::lib::__algorithm::copy::{__copy_b39d, __copy_i8_ptr_i8_ptr_i8_ptr};
use crate::test_::shared::copies::lib::__algorithm::in_out_result::__in_out_result___wrap_iter_const_i8_ptr_i8_ptr;

#[inline]
pub unsafe fn __copy_n_0ebd(__first: *mut i8, __n: isize, __result: *mut i8) -> __in_out_result_i8_ptr_i8_ptr {
    if __n <= 0 {
        return __in_out_result_i8_ptr_i8_ptr { __in_: __first, __out_: __result };
    }
    __copy_i8_ptr_i8_ptr_i8_ptr(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_4377(
    __first: __wrap_iter_const_i8_ptr,
    __n: isize,
    __result: *mut i8,
) -> __in_out_result___wrap_iter_const_i8_ptr_i8_ptr {
    if __n <= 0 {
        return __in_out_result___wrap_iter_const_i8_ptr_i8_ptr { __in_: __first, __out_: __result };
    }
    __copy_b39d(__first, __first.op_add(__n), __result)
}

#[inline]
pub unsafe fn copy_n_i8_ptr_usize_i8_ptr_0(__first: *mut i8, __n: usize, __result: *mut i8) -> *mut i8 {
    let converted = __n;
    __copy_n_0ebd(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_const_i8_ptr_usize_i8_ptr_0(__first: *const i8, __n: usize, __result: *mut i8) -> *mut i8 {
    let converted = __n;
    __copy_n_2a6e(__first, converted as isize, __result).__out_
}

#[inline]
pub unsafe fn copy_n_7aba(__first: __wrap_iter_const_i8_ptr, __n: isize, __result: *mut i8) -> *mut i8 {
    let converted = __n;
    __copy_n_4377(__first, converted, __result).__out_
}

//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/transform.h

use crate::lib::__iterator::wrap_iter::__wrap_iter_i8_ptr;
use crate::src::copies::lib::__iterator::wrap_iter::op_eq___wrap_iter_i8_ptr_ref;

#[inline]
pub unsafe fn transform_i8_ptr_i8_ptr_fn(
    mut __first: *mut i8,
    __last: *mut i8,
    mut __result: *mut i8,
    __op: Option<unsafe fn(i8) -> i8>,
) -> *mut i8 {
    while __first != __last {
        *__result = rt::known(__op)(*__first);
        __first = __first.add(1);
        __result = __result.add(1);
    }
    __result
}

#[inline]
pub unsafe fn transform___wrap_iter_i8_ptr_i8_ptr_fn(
    mut __first: __wrap_iter_i8_ptr,
    __last: __wrap_iter_i8_ptr,
    mut __result: *mut i8,
    __op: Option<unsafe fn(i8) -> i8>,
) -> *mut i8 {
    while !op_eq___wrap_iter_i8_ptr_ref(__first, __last) {
        *__result = rt::known(__op)(*__first.__Cr_op_deref_const_31ed8());
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __first);
        __result = __result.add(1);
    }
    __result
}

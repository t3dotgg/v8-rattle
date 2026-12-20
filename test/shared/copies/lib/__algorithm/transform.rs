//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/transform.h

use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};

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
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __result: *mut i8,
    __op: Option<unsafe fn(i8) -> i8>,
) -> *mut i8 {
    while !__Cr_op_eq_T_T_bc68b::<i8>(__first, __last) {
        *__result = rt::known(__op)(*__first.op_deref());
        __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __first);
        __result = __result.add(1);
    }
    __result
}

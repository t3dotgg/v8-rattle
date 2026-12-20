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
use crate::third_party::google_benchmark_chrome::src::src::commandlineflags::IsTruthyFlagValue_Lambda;

#[inline]
pub unsafe fn transform_575f(
    mut __first: __wrap_iter_i8_ptr,
    __last: __wrap_iter_i8_ptr,
    mut __result: __wrap_iter_i8_ptr,
    __op: IsTruthyFlagValue_Lambda,
) -> __wrap_iter_i8_ptr {
    while !op_eq___wrap_iter_i8_ptr_ref(__first, __last) {
        *__result.__Cr_op_deref_const_31ed8() =
            IsTruthyFlagValue_Lambda::call(&raw const __op, *__first.__Cr_op_deref_const_31ed8());
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __first);
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __result);
    }
    __result
}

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
use crate::third_party::google_benchmark_chrome::src::src::commandlineflags::IsTruthyFlagValue_Lambda;

#[inline]
pub unsafe fn transform_575f(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    mut __result: __wrap_iter<*mut i8>,
    __op: IsTruthyFlagValue_Lambda,
) -> __wrap_iter<*mut i8> {
    while !__Cr_op_eq_T_T_bc68b::<i8>(__first, __last) {
        *__result.op_deref() = IsTruthyFlagValue_Lambda::call(&raw const __op, *__first.op_deref());
        __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __first);
        __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __result);
    }
    __result
}

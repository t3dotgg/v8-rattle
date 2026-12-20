//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/remove.h

use crate::include::v8_context::Context;
use crate::include::v8_local_handle::Local;
use crate::include::v8_persistent_handle::{Global, PersistentBase};
use crate::lib::__algorithm::find::__Cr_find_T_T_T_232_bfb45;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};

#[inline]
pub unsafe fn remove_3722(
    mut __first: __wrap_iter<*mut Global<Context>>,
    __last: __wrap_iter<*mut Global<Context>>,
    __value: *const Local<Context>,
) -> __wrap_iter<*mut Global<Context>> {
    __first = __Cr_find_T_T_T_232_bfb45::<Context>(__first, __last, __value);
    if !__Cr_op_eq_T_T_bc68b::<Global<Context>>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 = __wrap_iter::<*mut Global<Context>>::__Cr_op_inc_0be8d(&raw mut i)
                as *const __wrap_iter<*mut Global<Context>>;
            __Cr_op_eq_T_T_bc68b::<Global<Context>>(*p_1, __last)
        } {
            if !PersistentBase::<Context>::op_eq_125(i.op_deref() as *const PersistentBase<Context>, __value) {
                Global::<Context>::op_assign(__first.op_deref(), i.op_deref());
                __wrap_iter::<*mut Global<Context>>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

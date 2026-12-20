//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/remove_if.h

use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::src::torque::cfg::{Block, CfgAssembler_OptimizeCfg_Lambda};
use crate::src::torque::copies::lib::__algorithm::find_if::find_if_da8a;

#[inline]
pub unsafe fn remove_if___wrap_iter_Block_ptr_ptr_Lambda(
    mut __first: __wrap_iter<*mut *mut Block>,
    __last: __wrap_iter<*mut *mut Block>,
    mut __pred: CfgAssembler_OptimizeCfg_Lambda,
) -> __wrap_iter<*mut *mut Block> {
    __first = find_if_da8a(__first, __last, &raw mut __pred);
    if !__Cr_op_eq_T_T_bc68b::<*mut Block>(__first, __last) {
        let mut i = __first;
        while !{
            let p_1 =
                __wrap_iter::<*mut *mut Block>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut *mut Block>;
            __Cr_op_eq_T_T_bc68b::<*mut Block>(*p_1, __last)
        } {
            if !CfgAssembler_OptimizeCfg_Lambda::call(&raw const __pred, *i.op_deref()) {
                *__first.op_deref() = *i.op_deref();
                __wrap_iter::<*mut *mut Block>::__Cr_op_inc_0be8d(&raw mut __first);
            }
        }
    }
    __first
}

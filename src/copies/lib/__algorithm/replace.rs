//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/replace.h

use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::src::maglev::maglev_basic_block::BasicBlock;

#[inline]
pub unsafe fn replace_ba9c(
    mut __first: __wrap_iter<*mut *mut BasicBlock>,
    __last: __wrap_iter<*mut *mut BasicBlock>,
    __old_value: *const *mut BasicBlock,
    __new_value: *const *mut BasicBlock,
) {
    while !__Cr_op_eq_T_T_bc68b::<*mut BasicBlock>(__first, __last) {
        if *__first.op_deref() == *__old_value {
            *__first.op_deref() = *__new_value;
        }
        __wrap_iter::<*mut *mut BasicBlock>::__Cr_op_inc_0be8d(&raw mut __first);
    }
}

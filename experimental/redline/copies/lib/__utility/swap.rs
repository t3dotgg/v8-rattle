//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/swap.h

use crate::experimental::redline::core_::builder::Variable;

#[inline]
pub unsafe fn swap_Variable(__x: *mut Variable, __y: *mut Variable) {
    let mut t = *__x;
    Variable::op_assign(__x, __y);
    Variable::op_assign(__y, &raw mut t);
}

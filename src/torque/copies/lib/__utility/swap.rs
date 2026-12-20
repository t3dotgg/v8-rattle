//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__utility/swap.h

use crate::src::torque::types::Type;
use crate::src::torque::utils::Stack;

#[inline]
pub unsafe fn swap_Stack_const_Type_ptr(__x: *mut Stack<*const Type>, __y: *mut Stack<*const Type>) {
    let mut t: Stack<*const Type> = Stack::<*const Type>::new_T(__x);
    let ___t = rt::guard(&raw mut t);
    Stack::<*const Type>::op_assign_Stack_const_Type_ptr_ref(__x, __y);
    Stack::<*const Type>::op_assign_Stack_const_Type_ptr_ref(__y, &raw mut t);
}

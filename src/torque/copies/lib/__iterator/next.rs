// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/next.h

use crate::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_string_ptr;
use crate::src::torque::copies::lib::__iterator::advance::{
    advance_03f7, advance_28c4, advance_4fda, advance_6426, advance_696b, advance_75c5, advance_fa04,
};
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Declaration_ptr_ptr, __wrap_iter_ExternMacro_ptr_ptr, __wrap_iter_Instruction_ptr,
    __wrap_iter_TypeChecker_ptr, __wrap_iter_VisitResult_ptr, __wrap_iter_const_Field_ptr,
};

#[inline]
pub unsafe fn next_95b3(mut __x: __wrap_iter_ExternMacro_ptr_ptr, __n: isize) -> __wrap_iter_ExternMacro_ptr_ptr {
    advance_696b(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_const_Field_ptr_0(
    mut __x: __wrap_iter_const_Field_ptr,
    __n: isize,
) -> __wrap_iter_const_Field_ptr {
    advance_4fda(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_383e(mut __x: __wrap_iter_Declaration_ptr_ptr, __n: isize) -> __wrap_iter_Declaration_ptr_ptr {
    advance_28c4(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_Instruction_ptr_0(
    mut __x: __wrap_iter_Instruction_ptr,
    __n: isize,
) -> __wrap_iter_Instruction_ptr {
    advance_fa04(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_TypeChecker_ptr_0(
    mut __x: __wrap_iter_TypeChecker_ptr,
    __n: isize,
) -> __wrap_iter_TypeChecker_ptr {
    advance_03f7(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next___wrap_iter_VisitResult_ptr_0(
    mut __x: __wrap_iter_VisitResult_ptr,
    __n: isize,
) -> __wrap_iter_VisitResult_ptr {
    advance_75c5(&raw mut __x, __n);
    __x
}

#[inline]
pub unsafe fn next_0099(
    mut __x: reverse_iterator___wrap_iter_string_ptr,
    __n: isize,
) -> reverse_iterator___wrap_iter_string_ptr {
    advance_6426(&raw mut __x, __n);
    __x
}

// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/advance.h

use crate::lib::__iterator::iterator_traits::random_access_iterator_tag;
use crate::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_string_ptr;
use crate::lib::__utility::convert_to_integral::__Cr___convert_to_integral_isize_86b98;
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Declaration_ptr_ptr, __wrap_iter_ExternMacro_ptr_ptr, __wrap_iter_Instruction_ptr,
    __wrap_iter_TypeChecker_ptr, __wrap_iter_VisitResult_ptr, __wrap_iter_const_Field_ptr,
};

#[inline]
pub unsafe fn __advance___wrap_iter_ExternMacro_ptr_ptr(
    __i: *mut __wrap_iter_ExternMacro_ptr_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_ExternMacro_ptr_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_const_Field_ptr(
    __i: *mut __wrap_iter_const_Field_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_const_Field_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_Declaration_ptr_ptr(
    __i: *mut __wrap_iter_Declaration_ptr_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_Declaration_ptr_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_Instruction_ptr(
    __i: *mut __wrap_iter_Instruction_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_Instruction_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_TypeChecker_ptr(
    __i: *mut __wrap_iter_TypeChecker_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_TypeChecker_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance___wrap_iter_VisitResult_ptr(
    __i: *mut __wrap_iter_VisitResult_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    __wrap_iter_VisitResult_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn __advance_d744(
    __i: *mut reverse_iterator___wrap_iter_string_ptr,
    __n: isize,
    p3: random_access_iterator_tag,
) {
    reverse_iterator___wrap_iter_string_ptr::op_add_assign(__i, __n);
}

#[inline]
pub unsafe fn advance_696b(__i: *mut __wrap_iter_ExternMacro_ptr_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_86b98(__orig_n);
    __advance___wrap_iter_ExternMacro_ptr_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_4fda(__i: *mut __wrap_iter_const_Field_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_86b98(__orig_n);
    __advance___wrap_iter_const_Field_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_28c4(__i: *mut __wrap_iter_Declaration_ptr_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_86b98(__orig_n);
    __advance___wrap_iter_Declaration_ptr_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_fa04(__i: *mut __wrap_iter_Instruction_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_86b98(__orig_n);
    __advance___wrap_iter_Instruction_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_03f7(__i: *mut __wrap_iter_TypeChecker_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_86b98(__orig_n);
    __advance___wrap_iter_TypeChecker_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_75c5(__i: *mut __wrap_iter_VisitResult_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_86b98(__orig_n);
    __advance___wrap_iter_VisitResult_ptr(__i, n, rt::zeroed!(random_access_iterator_tag));
}

#[inline]
pub unsafe fn advance_6426(__i: *mut reverse_iterator___wrap_iter_string_ptr, __orig_n: isize) {
    let n = __Cr___convert_to_integral_isize_86b98(__orig_n);
    __advance_d744(__i, n, rt::zeroed!(random_access_iterator_tag));
}

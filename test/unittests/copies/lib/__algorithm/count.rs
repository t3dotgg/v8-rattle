// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/count.h

use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::__wrap_iter_i8_ptr;
use crate::src::compiler::backend::instruction::InstructionOperand;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_i32_ptr, __wrap_iter_void_ptr_ptr, op_eq___wrap_iter_i32_ptr_ref, op_eq___wrap_iter_i8_ptr_ref,
};
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_ec429, __invoke___identity_ref_i8_ref,
};
use crate::src::copies::lib::deque::{__deque_iterator_i32_i32_ptr_4e4a, op_eq___deque_iterator_i32_i32_ptr_4e4a_ref};
use crate::test_::unittests::copies::lib::__iterator::wrap_iter::op_eq___wrap_iter_void_ptr_ptr_ref;
use crate::test_::unittests::copies::lib::__type_traits::invoke::{
    __Cr___invoke___identity_ref_void_ptr_ref___identity_ref_void_ptr_ref_88_eba8c, __invoke___identity_ref_59de,
};

// generic implementation
#[inline]
pub unsafe fn __count_3504(
    mut __first: *const InstructionOperand,
    __last: *const InstructionOperand,
    __value: *const InstructionOperand,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while __first != __last {
        if InstructionOperand::op_eq(__invoke___identity_ref_59de(__proj, __first), __value) {
            r = r.wrapping_add(1);
        }
        __first = __first.add(1);
    }
    r
}

#[inline]
pub unsafe fn __count_8ca1(
    mut __first: __deque_iterator_i32_i32_ptr_4e4a,
    __last: __deque_iterator_i32_i32_ptr_4e4a,
    __value: *const i32,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while !op_eq___deque_iterator_i32_i32_ptr_4e4a_ref(__first, __last) {
        if *__Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_ec429(__proj, __first.op_deref()) == *__value
        {
            r = r.wrapping_add(1);
        }
        __deque_iterator_i32_i32_ptr_4e4a::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __count_40e0(
    mut __first: __wrap_iter_i8_ptr,
    __last: __wrap_iter_i8_ptr,
    __value: *const i8,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while !op_eq___wrap_iter_i8_ptr_ref(__first, __last) {
        if *__invoke___identity_ref_i8_ref(__proj, __first.__Cr_op_deref_const_31ed8()) == *__value {
            r = r.wrapping_add(1);
        }
        __wrap_iter_i8_ptr::__Cr_op_inc_da4c3(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __count_20d2(
    mut __first: __wrap_iter_i32_ptr,
    __last: __wrap_iter_i32_ptr,
    __value: *const i32,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while !op_eq___wrap_iter_i32_ptr_ref(__first, __last) {
        if *__Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_ec429(__proj, __first.op_deref()) == *__value
        {
            r = r.wrapping_add(1);
        }
        __wrap_iter_i32_ptr::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __count_5df5(
    mut __first: __wrap_iter_void_ptr_ptr,
    __last: __wrap_iter_void_ptr_ptr,
    __value: *const *mut rt::c_void,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while !op_eq___wrap_iter_void_ptr_ptr_ref(__first, __last) {
        if *__Cr___invoke___identity_ref_void_ptr_ref___identity_ref_void_ptr_ref_88_eba8c(__proj, __first.op_deref())
            == *__value
        {
            r = r.wrapping_add(1);
        }
        __wrap_iter_void_ptr_ptr::op_inc(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn count_efdd(
    __first: *const InstructionOperand,
    __last: *const InstructionOperand,
    __value: *const InstructionOperand,
) -> isize {
    let proj = rt::room!(__identity);
    __count_3504(__first, __last, __value, proj)
}

#[inline]
pub unsafe fn count_7b96(
    __first: __deque_iterator_i32_i32_ptr_4e4a,
    __last: __deque_iterator_i32_i32_ptr_4e4a,
    __value: *const i32,
) -> isize {
    let proj = rt::room!(__identity);
    __count_8ca1(__first, __last, __value, proj)
}

#[inline]
pub unsafe fn count___wrap_iter_i8_ptr_i8(
    __first: __wrap_iter_i8_ptr,
    __last: __wrap_iter_i8_ptr,
    __value: *const i8,
) -> isize {
    let proj = rt::room!(__identity);
    __count_40e0(__first, __last, __value, proj)
}

#[inline]
pub unsafe fn count___wrap_iter_i32_ptr_i32(
    __first: __wrap_iter_i32_ptr,
    __last: __wrap_iter_i32_ptr,
    __value: *const i32,
) -> isize {
    let proj = rt::room!(__identity);
    __count_20d2(__first, __last, __value, proj)
}

#[inline]
pub unsafe fn count_e374(
    __first: __wrap_iter_void_ptr_ptr,
    __last: __wrap_iter_void_ptr_ptr,
    __value: *const *mut rt::c_void,
) -> isize {
    let proj = rt::room!(__identity);
    __count_5df5(__first, __last, __value, proj)
}

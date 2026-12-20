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
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__type_traits::invoke::__invoke___identity_ref;
use crate::lib::deque::{__Cr_op_eq_T_T_4611b, __deque_iterator_i32_i32_ptr_4e4a};
use crate::src::compiler::backend::instruction::InstructionOperand;

/// generic implementation
#[inline]
pub unsafe fn __count_3504(
    mut __first: *const InstructionOperand,
    __last: *const InstructionOperand,
    __value: *const InstructionOperand,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while __first != __last {
        if InstructionOperand::op_eq(__invoke___identity_ref::<*const InstructionOperand>(__proj, __first), __value) {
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
    while !__Cr_op_eq_T_T_4611b::<i32>(__first, __last) {
        if *__invoke___identity_ref::<*mut i32>(__proj, __first.op_deref()) == *__value {
            r = r.wrapping_add(1);
        }
        __deque_iterator_i32_i32_ptr_4e4a::__Cr_op_inc_f0405::<128>(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __count_40e0(
    mut __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __value: *const i8,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while !__Cr_op_eq_T_T_bc68b::<i8>(__first, __last) {
        if *__invoke___identity_ref::<*mut i8>(__proj, __first.op_deref()) == *__value {
            r = r.wrapping_add(1);
        }
        __wrap_iter::<*mut i8>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __count_20d2(
    mut __first: __wrap_iter<*mut i32>,
    __last: __wrap_iter<*mut i32>,
    __value: *const i32,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while !__Cr_op_eq_T_T_bc68b::<i32>(__first, __last) {
        if *__invoke___identity_ref::<*mut i32>(__proj, __first.op_deref()) == *__value {
            r = r.wrapping_add(1);
        }
        __wrap_iter::<*mut i32>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    r
}

#[inline]
pub unsafe fn __count_5df5(
    mut __first: __wrap_iter<*mut *mut rt::c_void>,
    __last: __wrap_iter<*mut *mut rt::c_void>,
    __value: *const *mut rt::c_void,
    __proj: __identity,
) -> isize {
    let mut r: isize = 0;
    while !__Cr_op_eq_T_T_bc68b::<*mut rt::c_void>(__first, __last) {
        if *__invoke___identity_ref::<*mut *mut rt::c_void>(__proj, __first.op_deref()) == *__value {
            r = r.wrapping_add(1);
        }
        __wrap_iter::<*mut *mut rt::c_void>::__Cr_op_inc_0be8d(&raw mut __first);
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
    __first: __wrap_iter<*mut i8>,
    __last: __wrap_iter<*mut i8>,
    __value: *const i8,
) -> isize {
    let proj = rt::room!(__identity);
    __count_40e0(__first, __last, __value, proj)
}

#[inline]
pub unsafe fn count___wrap_iter_i32_ptr_i32(
    __first: __wrap_iter<*mut i32>,
    __last: __wrap_iter<*mut i32>,
    __value: *const i32,
) -> isize {
    let proj = rt::room!(__identity);
    __count_20d2(__first, __last, __value, proj)
}

#[inline]
pub unsafe fn count_e374(
    __first: __wrap_iter<*mut *mut rt::c_void>,
    __last: __wrap_iter<*mut *mut rt::c_void>,
    __value: *const *mut rt::c_void,
) -> isize {
    let proj = rt::room!(__identity);
    __count_5df5(__first, __last, __value, proj)
}

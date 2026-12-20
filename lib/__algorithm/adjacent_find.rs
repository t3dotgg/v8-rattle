// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/adjacent_find.h

use crate::lib::__algorithm::comp::__equal_to;
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__type_traits::invoke::{
    __invoke___equal_to_ref_i32_ref_i32_ref_88, __invoke___equal_to_ref_usize_ref_usize_ref_88, __invoke___identity_ref,
};
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_256;
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::copies::lib::__type_traits::invoke::{
    __invoke_Lambda_ref_Case_ref_Case_ref, __invoke___equal_to_ref_f32_ref_f32_ref,
    __invoke___equal_to_ref_f64_ref_f64_ref, __invoke___equal_to_ref_u32_ref_u32_ref,
};

#[inline]
pub unsafe fn __adjacent_find_f64_ptr_f64_ptr_af4c(
    mut __first: *mut f64,
    __last: *mut f64,
    __pred: __equal_to,
    __proj: __identity,
) -> *mut f64 {
    if __first == __last {
        return __first;
    }
    let mut i = __first;
    while {
        i = i.add(1);
        i
    } != __last
    {
        if __invoke___equal_to_ref_f64_ref_f64_ref(
            __pred,
            *__invoke___identity_ref::<*mut f64>(__proj, __first),
            *__invoke___identity_ref::<*mut f64>(__proj, i),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn __adjacent_find_f32_ptr_f32_ptr_75e4(
    mut __first: *mut f32,
    __last: *mut f32,
    __pred: __equal_to,
    __proj: __identity,
) -> *mut f32 {
    if __first == __last {
        return __first;
    }
    let mut i = __first;
    while {
        i = i.add(1);
        i
    } != __last
    {
        if __invoke___equal_to_ref_f32_ref_f32_ref(
            __pred,
            *__invoke___identity_ref::<*mut f32>(__proj, __first),
            *__invoke___identity_ref::<*mut f32>(__proj, i),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn __adjacent_find_dc6c(
    mut __first: __wrap_iter<*mut f64>,
    __last: __wrap_iter<*mut f64>,
    __pred: __equal_to,
    __proj: __identity,
) -> __wrap_iter<*mut f64> {
    if __Cr_op_eq_T_T_bc68b::<f64>(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p_1 = __wrap_iter::<*mut f64>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut f64>;
        __Cr_op_eq_T_T_bc68b::<f64>(*p_1, __last)
    } {
        if __invoke___equal_to_ref_f64_ref_f64_ref(
            __pred,
            *__invoke___identity_ref::<*mut f64>(__proj, __first.op_deref()),
            *__invoke___identity_ref::<*mut f64>(__proj, i.op_deref()),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn __adjacent_find_1e5e(
    mut __first: __wrap_iter<*mut f32>,
    __last: __wrap_iter<*mut f32>,
    __pred: __equal_to,
    __proj: __identity,
) -> __wrap_iter<*mut f32> {
    if __Cr_op_eq_T_T_bc68b::<f32>(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p_1 = __wrap_iter::<*mut f32>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut f32>;
        __Cr_op_eq_T_T_bc68b::<f32>(*p_1, __last)
    } {
        if __invoke___equal_to_ref_f32_ref_f32_ref(
            __pred,
            *__invoke___identity_ref::<*mut f32>(__proj, __first.op_deref()),
            *__invoke___identity_ref::<*mut f32>(__proj, i.op_deref()),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn __adjacent_find_6d2b(
    mut __first: __wrap_iter<*mut i32>,
    __last: __wrap_iter<*mut i32>,
    __pred: __equal_to,
    __proj: __identity,
) -> __wrap_iter<*mut i32> {
    if __Cr_op_eq_T_T_bc68b::<i32>(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p_1 = __wrap_iter::<*mut i32>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut i32>;
        __Cr_op_eq_T_T_bc68b::<i32>(*p_1, __last)
    } {
        if __invoke___equal_to_ref_i32_ref_i32_ref_88(
            __pred,
            *__invoke___identity_ref::<*mut i32>(__proj, __first.op_deref()),
            *__invoke___identity_ref::<*mut i32>(__proj, i.op_deref()),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn __adjacent_find_f7c0(
    mut __first: __wrap_iter<*mut u32>,
    __last: __wrap_iter<*mut u32>,
    __pred: __equal_to,
    __proj: __identity,
) -> __wrap_iter<*mut u32> {
    if __Cr_op_eq_T_T_bc68b::<u32>(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p_1 = __wrap_iter::<*mut u32>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut u32>;
        __Cr_op_eq_T_T_bc68b::<u32>(*p_1, __last)
    } {
        if __invoke___equal_to_ref_u32_ref_u32_ref(
            __pred,
            *__invoke___identity_ref::<*mut u32>(__proj, __first.op_deref()),
            *__invoke___identity_ref::<*mut u32>(__proj, i.op_deref()),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn __adjacent_find_b1ab(
    mut __first: __wrap_iter<*mut usize>,
    __last: __wrap_iter<*mut usize>,
    __pred: __equal_to,
    __proj: __identity,
) -> __wrap_iter<*mut usize> {
    if __Cr_op_eq_T_T_bc68b::<usize>(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p_1 = __wrap_iter::<*mut usize>::__Cr_op_inc_0be8d(&raw mut i) as *const __wrap_iter<*mut usize>;
        __Cr_op_eq_T_T_bc68b::<usize>(*p_1, __last)
    } {
        if __invoke___equal_to_ref_usize_ref_usize_ref_88(
            __pred,
            *__invoke___identity_ref::<*mut usize>(__proj, __first.op_deref()),
            *__invoke___identity_ref::<*mut usize>(__proj, i.op_deref()),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn __adjacent_find_u32_ptr_u32_ptr_1775(
    mut __first: *mut u32,
    __last: *mut u32,
    __pred: __equal_to,
    __proj: __identity,
) -> *mut u32 {
    if __first == __last {
        return __first;
    }
    let mut i = __first;
    while {
        i = i.add(1);
        i
    } != __last
    {
        if __invoke___equal_to_ref_u32_ref_u32_ref(
            __pred,
            *__invoke___identity_ref::<*mut u32>(__proj, __first),
            *__invoke___identity_ref::<*mut u32>(__proj, i),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn __adjacent_find_usize_ptr_eee4(
    mut __first: *mut usize,
    __last: *mut usize,
    __pred: __equal_to,
    __proj: __identity,
) -> *mut usize {
    if __first == __last {
        return __first;
    }
    let mut i = __first;
    while {
        i = i.add(1);
        i
    } != __last
    {
        if __invoke___equal_to_ref_usize_ref_usize_ref_88(
            __pred,
            *__invoke___identity_ref::<*mut usize>(__proj, __first),
            *__invoke___identity_ref::<*mut usize>(__proj, i),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn __adjacent_find_Case_ptr_715e(
    mut __first: *mut SwitchOp_Case,
    __last: *mut SwitchOp_Case,
    __pred: *mut IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_256,
    __proj: __identity,
) -> *mut SwitchOp_Case {
    if __first == __last {
        return __first;
    }
    let mut i = __first;
    while {
        i = i.add(1);
        i
    } != __last
    {
        if __invoke_Lambda_ref_Case_ref_Case_ref(
            __pred,
            *__invoke___identity_ref::<*mut SwitchOp_Case>(__proj, __first),
            *__invoke___identity_ref::<*mut SwitchOp_Case>(__proj, i),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn adjacent_find_Case_ptr_Lambda(
    __first: *mut SwitchOp_Case,
    __last: *mut SwitchOp_Case,
    mut __pred: IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_256,
) -> *mut SwitchOp_Case {
    let proj = rt::room!(__identity);
    __adjacent_find_Case_ptr_715e(__first, __last, &raw mut __pred, proj)
}

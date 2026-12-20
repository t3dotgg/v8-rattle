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
use crate::lib::__iterator::wrap_iter::{__wrap_iter_usize_ptr, op_eq};
use crate::src::compiler::turboshaft::if_else_cascade_to_switch_reducer::IfElseCascadeToSwitchReducer_84c6_ReduceInputGraphBranch_Lambda_256;
use crate::src::compiler::turboshaft::operations::SwitchOp_Case;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_f32_ptr, __wrap_iter_f64_ptr, __wrap_iter_i32_ptr, __wrap_iter_u32_ptr, op_eq___wrap_iter_f32_ptr_ref,
    op_eq___wrap_iter_f64_ptr_ref, op_eq___wrap_iter_i32_ptr_ref, op_eq___wrap_iter_u32_ptr_ref,
};
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_Case_ref_Case_ref_Lambda_ref_Case_ref_Case_ref_88_27327,
    __Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_ec429,
    __Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_5c1ac,
    __Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_6c0b9, __invoke___equal_to_ref_2736,
    __invoke___equal_to_ref_f32_ref_f32_ref, __invoke___equal_to_ref_f64_ref_f64_ref,
    __invoke___equal_to_ref_i32_ref_i32_ref, __invoke___equal_to_ref_u32_ref_u32_ref, __invoke___identity_ref_Case_ref,
    __invoke___identity_ref_f32_ref, __invoke___identity_ref_f64_ref,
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
            *__invoke___identity_ref_f64_ref(__proj, __first),
            *__invoke___identity_ref_f64_ref(__proj, i),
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
            *__invoke___identity_ref_f32_ref(__proj, __first),
            *__invoke___identity_ref_f32_ref(__proj, i),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn __adjacent_find_dc6c(
    mut __first: __wrap_iter_f64_ptr,
    __last: __wrap_iter_f64_ptr,
    __pred: __equal_to,
    __proj: __identity,
) -> __wrap_iter_f64_ptr {
    if op_eq___wrap_iter_f64_ptr_ref(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p_1 = __wrap_iter_f64_ptr::op_inc(&raw mut i) as *const __wrap_iter_f64_ptr;
        op_eq___wrap_iter_f64_ptr_ref(*p_1, __last)
    } {
        if __invoke___equal_to_ref_f64_ref_f64_ref(
            __pred,
            *__invoke___identity_ref_f64_ref(__proj, __first.op_deref()),
            *__invoke___identity_ref_f64_ref(__proj, i.op_deref()),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn __adjacent_find_1e5e(
    mut __first: __wrap_iter_f32_ptr,
    __last: __wrap_iter_f32_ptr,
    __pred: __equal_to,
    __proj: __identity,
) -> __wrap_iter_f32_ptr {
    if op_eq___wrap_iter_f32_ptr_ref(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p_1 = __wrap_iter_f32_ptr::op_inc(&raw mut i) as *const __wrap_iter_f32_ptr;
        op_eq___wrap_iter_f32_ptr_ref(*p_1, __last)
    } {
        if __invoke___equal_to_ref_f32_ref_f32_ref(
            __pred,
            *__invoke___identity_ref_f32_ref(__proj, __first.op_deref()),
            *__invoke___identity_ref_f32_ref(__proj, i.op_deref()),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn __adjacent_find_6d2b(
    mut __first: __wrap_iter_i32_ptr,
    __last: __wrap_iter_i32_ptr,
    __pred: __equal_to,
    __proj: __identity,
) -> __wrap_iter_i32_ptr {
    if op_eq___wrap_iter_i32_ptr_ref(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p_1 = __wrap_iter_i32_ptr::op_inc(&raw mut i) as *const __wrap_iter_i32_ptr;
        op_eq___wrap_iter_i32_ptr_ref(*p_1, __last)
    } {
        if __invoke___equal_to_ref_i32_ref_i32_ref(
            __pred,
            *__Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_ec429(__proj, __first.op_deref()),
            *__Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_ec429(__proj, i.op_deref()),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn __adjacent_find_f7c0(
    mut __first: __wrap_iter_u32_ptr,
    __last: __wrap_iter_u32_ptr,
    __pred: __equal_to,
    __proj: __identity,
) -> __wrap_iter_u32_ptr {
    if op_eq___wrap_iter_u32_ptr_ref(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p_1 = __wrap_iter_u32_ptr::op_inc(&raw mut i) as *const __wrap_iter_u32_ptr;
        op_eq___wrap_iter_u32_ptr_ref(*p_1, __last)
    } {
        if __invoke___equal_to_ref_u32_ref_u32_ref(
            __pred,
            *__Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_5c1ac(__proj, __first.op_deref()),
            *__Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_5c1ac(__proj, i.op_deref()),
        ) {
            return __first;
        }
        __first = i;
    }
    i
}

#[inline]
pub unsafe fn __adjacent_find_b1ab(
    mut __first: __wrap_iter_usize_ptr,
    __last: __wrap_iter_usize_ptr,
    __pred: __equal_to,
    __proj: __identity,
) -> __wrap_iter_usize_ptr {
    if op_eq(__first, __last) {
        return __first;
    }
    let mut i = __first;
    while !{
        let p_1 = __wrap_iter_usize_ptr::__Cr_op_inc_53a73(&raw mut i) as *const __wrap_iter_usize_ptr;
        op_eq(*p_1, __last)
    } {
        if __invoke___equal_to_ref_2736(
            __pred,
            *__Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_6c0b9(
                __proj,
                __first.__Cr_op_deref_const_74620(),
            ),
            *__Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_6c0b9(
                __proj,
                i.__Cr_op_deref_const_74620(),
            ),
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
            *__Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_5c1ac(__proj, __first),
            *__Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_5c1ac(__proj, i),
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
        if __invoke___equal_to_ref_2736(
            __pred,
            *__Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_6c0b9(__proj, __first),
            *__Cr___invoke___identity_ref_usize_ref___identity_ref_usize_ref_88_6c0b9(__proj, i),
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
        if __Cr___invoke_Lambda_ref_Case_ref_Case_ref_Lambda_ref_Case_ref_Case_ref_88_27327(
            __pred,
            *__invoke___identity_ref_Case_ref(__proj, __first),
            *__invoke___identity_ref_Case_ref(__proj, i),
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

// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/find_if.h

use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_string_ptr};
use crate::lib::__type_traits::invoke::__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_23a7b;
use crate::src::torque::cfg::CfgAssembler_OptimizeCfg_Lambda;
use crate::src::torque::copies::lib::__algorithm::find::{
    __find_generic_Type_ptr_ptr_740c_Lambda, __find_generic_const_i8_ptr_ptr_09ec_Lambda,
    __find_generic_const_i8_ptr_ptr_62c5_Lambda,
};
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Block_ptr_ptr, __wrap_iter_ExternMacro_ptr_ptr, op_eq___wrap_iter_Block_ptr_ptr_ref,
    op_eq___wrap_iter_ExternMacro_ptr_ptr_ref, op_eq___wrap_iter_const_i8_ptr_ref, op_eq___wrap_iter_string_ptr_ref,
};
use crate::src::torque::copies::lib::__memory::valid_range::{
    __assume_valid_range_3ddc, __assume_valid_range_4fb6, __assume_valid_range_53d1, __assume_valid_range_8f08,
    __assume_valid_range_Type_ptr_ptr_ref_2d21, __assume_valid_range_i8_ptr_ptr_ref_i8_ptr_ptr_ref,
};
use crate::src::torque::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_ExternMacro_ptr_ref_Lambda_ref_ExternMacro_ptr_ref_88_e4812,
    __Cr___invoke_Lambda_ref_i8_ptr_ref_Lambda_ref_i8_ptr_ref_88_01107,
    __Cr___invoke_Lambda_ref_i8_ptr_ref_Lambda_ref_i8_ptr_ref_88_7e239,
    __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_3e25d,
    __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_4467d,
    __Cr___invoke___identity_ref_Type_ptr_ref___identity_ref_Type_ptr_ref_88_6f6fd, __invoke_Lambda_ref_Block_ptr_ref,
    __invoke_Lambda_ref_Type_ptr_ref, __invoke_Lambda_ref_string_ref, __invoke___identity_ref_8643,
    __invoke___identity_ref_Block_ptr_ref, __invoke___identity_ref_i8_ptr_ref, __invoke___identity_ref_string_ref,
};
use crate::src::torque::implementation_visitor::ReportAllUnusedMacros_Lambda;
use crate::src::torque::layout_loader::ExpressionKey_Lambda;
use crate::src::torque::rust_generator::NameOverloads_Lambda_1469;
use crate::src::torque::types::Type;
use crate::src::torque::utils::ContainsUpperCase_Lambda;

#[inline]
pub unsafe fn __find_if_const_i8_ptr_ptr_7357(
    mut __first: *const *const i8,
    mut __last: *const *const i8,
    __pred: *mut __find_generic_const_i8_ptr_ptr_09ec_Lambda,
    __proj: *mut __identity,
) -> *const *const i8 {
    __assume_valid_range_i8_ptr_ptr_ref_i8_ptr_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_i8_ptr_ref_Lambda_ref_i8_ptr_ref_88_7e239(
            __pred,
            *__invoke___identity_ref_i8_ptr_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_const_i8_ptr_ptr_b40b(
    mut __first: *const *const i8,
    mut __last: *const *const i8,
    __pred: *mut __find_generic_const_i8_ptr_ptr_62c5_Lambda,
    __proj: *mut __identity,
) -> *const *const i8 {
    __assume_valid_range_i8_ptr_ptr_ref_i8_ptr_ptr_ref(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_i8_ptr_ref_Lambda_ref_i8_ptr_ref_88_01107(
            __pred,
            *__invoke___identity_ref_i8_ptr_ref(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_Type_ptr_ptr_3482(
    mut __first: *mut *const Type,
    mut __last: *mut *const Type,
    __pred: *mut __find_generic_Type_ptr_ptr_740c_Lambda,
    __proj: *mut __identity,
) -> *mut *const Type {
    __assume_valid_range_Type_ptr_ptr_ref_2d21(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __invoke_Lambda_ref_Type_ptr_ref(
            __pred,
            *__Cr___invoke___identity_ref_Type_ptr_ref___identity_ref_Type_ptr_ref_88_6f6fd(*__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_733b(
    mut __first: __wrap_iter_const_i8_ptr,
    mut __last: __wrap_iter_const_i8_ptr,
    __pred: *mut ExpressionKey_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_i8_ptr {
    __assume_valid_range_53d1(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_const_i8_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_3e25d(
            __pred,
            *__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_23a7b(
                *__proj,
                __first.__Cr_op_deref_const_9b876(),
            ),
        ) {
            break;
        }
        __wrap_iter_const_i8_ptr::__Cr_op_inc_481e1(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_345d(
    mut __first: __wrap_iter_const_i8_ptr,
    mut __last: __wrap_iter_const_i8_ptr,
    __pred: *mut ContainsUpperCase_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_const_i8_ptr {
    __assume_valid_range_53d1(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_const_i8_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_4467d(
            __pred,
            *__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_23a7b(
                *__proj,
                __first.__Cr_op_deref_const_9b876(),
            ),
        ) != 0
        {
            break;
        }
        __wrap_iter_const_i8_ptr::__Cr_op_inc_481e1(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_a270(
    mut __first: __wrap_iter_ExternMacro_ptr_ptr,
    mut __last: __wrap_iter_ExternMacro_ptr_ptr,
    __pred: *mut NameOverloads_Lambda_1469,
    __proj: *mut __identity,
) -> __wrap_iter_ExternMacro_ptr_ptr {
    __assume_valid_range_4fb6(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_ExternMacro_ptr_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_ExternMacro_ptr_ref_Lambda_ref_ExternMacro_ptr_ref_88_e4812(
            __pred,
            *__invoke___identity_ref_8643(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_ExternMacro_ptr_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_ab46(
    mut __first: __wrap_iter_string_ptr,
    mut __last: __wrap_iter_string_ptr,
    __pred: *mut ReportAllUnusedMacros_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_string_ptr {
    __assume_valid_range_3ddc(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_string_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_string_ref(
            __pred,
            __invoke___identity_ref_string_ref(*__proj, __first.__Cr_op_deref_const_bbf0b()),
        ) {
            break;
        }
        __wrap_iter_string_ptr::__Cr_op_inc_5d77f(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_924c(
    mut __first: __wrap_iter_Block_ptr_ptr,
    mut __last: __wrap_iter_Block_ptr_ptr,
    __pred: *mut CfgAssembler_OptimizeCfg_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter_Block_ptr_ptr {
    __assume_valid_range_8f08(&raw mut __first, &raw mut __last);
    while !op_eq___wrap_iter_Block_ptr_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_Block_ptr_ref(
            __pred,
            *__invoke___identity_ref_Block_ptr_ref(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter_Block_ptr_ptr::op_inc(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn find_if_da8a(
    __first: __wrap_iter_Block_ptr_ptr,
    __last: __wrap_iter_Block_ptr_ptr,
    __pred: *mut CfgAssembler_OptimizeCfg_Lambda,
) -> __wrap_iter_Block_ptr_ptr {
    __find_if_924c(__first, __last, __pred, &mut rt::zeroed!(__identity))
}

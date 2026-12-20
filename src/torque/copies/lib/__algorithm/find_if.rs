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

use crate::lib::__algorithm::find::{
    __find_generic_Lambda, __find_generic_const_i8_ptr_ptr_09ec_Lambda, __find_generic_const_i8_ptr_ptr_62c5_Lambda,
};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__memory::valid_range::{__Cr___assume_valid_range_T_T_56_04ffb, __Cr___assume_valid_range_T_T_56_eac0f};
use crate::lib::__type_traits::invoke::{__Cr___invoke_Lambda_ref_T_88_e35e3, __invoke___identity_ref};
use crate::lib::string::basic_string;
use crate::src::torque::cfg::{Block, CfgAssembler_OptimizeCfg_Lambda};
use crate::src::torque::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_ExternMacro_ptr_ref_Lambda_ref_ExternMacro_ptr_ref_88_e4812,
    __Cr___invoke_Lambda_ref_i8_ptr_ref_Lambda_ref_i8_ptr_ref_88_01107,
    __Cr___invoke_Lambda_ref_i8_ptr_ref_Lambda_ref_i8_ptr_ref_88_7e239,
    __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_3e25d,
    __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_4467d, __invoke_Lambda_ref_Block_ptr_ref,
    __invoke_Lambda_ref_string_ref,
};
use crate::src::torque::declarable::ExternMacro;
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
    __proj: __identity,
) -> *const *const i8 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const *const i8>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_i8_ptr_ref_Lambda_ref_i8_ptr_ref_88_7e239(
            __pred,
            *__invoke___identity_ref::<*const *const i8>(__proj, __first),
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
    __proj: __identity,
) -> *const *const i8 {
    __Cr___assume_valid_range_T_T_56_04ffb::<*const *const i8>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_i8_ptr_ref_Lambda_ref_i8_ptr_ref_88_01107(
            __pred,
            *__invoke___identity_ref::<*const *const i8>(__proj, __first),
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
    __pred: *mut __find_generic_Lambda<*mut *const Type, *const Type>,
    __proj: __identity,
) -> *mut *const Type {
    __Cr___assume_valid_range_T_T_56_04ffb::<*mut *const Type>(&raw mut __first, &raw mut __last);
    while __first != __last {
        if __Cr___invoke_Lambda_ref_T_88_e35e3::<*mut *const Type, Type>(
            __pred,
            *__invoke___identity_ref::<*mut *const Type>(__proj, __first),
        ) {
            break;
        }
        __first = __first.add(1);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_733b(
    mut __first: __wrap_iter<*const i8>,
    mut __last: __wrap_iter<*const i8>,
    __pred: *mut ExpressionKey_Lambda,
    __proj: __identity,
) -> __wrap_iter<*const i8> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*const i8>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
        if __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_3e25d(
            __pred,
            *__invoke___identity_ref::<*const i8>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_345d(
    mut __first: __wrap_iter<*const i8>,
    mut __last: __wrap_iter<*const i8>,
    __pred: *mut ContainsUpperCase_Lambda,
    __proj: __identity,
) -> __wrap_iter<*const i8> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*const i8>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
        if __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_4467d(
            __pred,
            *__invoke___identity_ref::<*const i8>(__proj, __first.op_deref()),
        ) != 0
        {
            break;
        }
        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_a270(
    mut __first: __wrap_iter<*mut *const ExternMacro>,
    mut __last: __wrap_iter<*mut *const ExternMacro>,
    __pred: *mut NameOverloads_Lambda_1469,
    __proj: __identity,
) -> __wrap_iter<*mut *const ExternMacro> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut *const ExternMacro>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<*const ExternMacro>(__first, __last) {
        if __Cr___invoke_Lambda_ref_ExternMacro_ptr_ref_Lambda_ref_ExternMacro_ptr_ref_88_e4812(
            __pred,
            *__invoke___identity_ref::<*mut *const ExternMacro>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut *const ExternMacro>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_d98d(
    mut __first: __wrap_iter<*mut basic_string<i8>>,
    mut __last: __wrap_iter<*mut basic_string<i8>>,
    __pred: *mut ReportAllUnusedMacros_Lambda,
    __proj: *mut __identity,
) -> __wrap_iter<*mut basic_string<i8>> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut basic_string<i8>>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<basic_string<i8>>(__first, __last) {
        if __invoke_Lambda_ref_string_ref(
            __pred,
            __invoke___identity_ref::<*mut basic_string<i8>>(*__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut basic_string<i8>>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn __find_if_924c(
    mut __first: __wrap_iter<*mut *mut Block>,
    mut __last: __wrap_iter<*mut *mut Block>,
    __pred: *mut CfgAssembler_OptimizeCfg_Lambda,
    __proj: __identity,
) -> __wrap_iter<*mut *mut Block> {
    __Cr___assume_valid_range_T_T_56_eac0f::<*mut *mut Block>(&raw mut __first, &raw mut __last);
    while !__Cr_op_eq_T_T_bc68b::<*mut Block>(__first, __last) {
        if __invoke_Lambda_ref_Block_ptr_ref(
            __pred,
            *__invoke___identity_ref::<*mut *mut Block>(__proj, __first.op_deref()),
        ) {
            break;
        }
        __wrap_iter::<*mut *mut Block>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __first
}

#[inline]
pub unsafe fn find_if_da8a(
    __first: __wrap_iter<*mut *mut Block>,
    __last: __wrap_iter<*mut *mut Block>,
    __pred: *mut CfgAssembler_OptimizeCfg_Lambda,
) -> __wrap_iter<*mut *mut Block> {
    __find_if_924c(__first, __last, __pred, rt::zeroed!(__identity))
}

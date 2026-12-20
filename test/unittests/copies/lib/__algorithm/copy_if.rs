//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_if.h

use crate::lib::__algorithm::in_out_result::{
    __Cr___in_out_result_563d_9563d, __in_out_result_1ec2, __in_out_result_8e74, __in_out_result_f852,
};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__type_traits::invoke::__invoke___identity_ref;
use crate::lib::__vector::vector::{vector_BigO, vector_JsType, vector_i32, vector_i8};
use crate::test_::unittests::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_i32_ref_Lambda_ref_i32_ref_88_5afeb,
    __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_3bb96,
    __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_a8f87, __invoke_Lambda_ref_u8_ref,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::InRangeImpl_Init_Lambda_96;

#[inline]
pub unsafe fn __copy_if_7e3b(
    mut __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    mut __result: back_insert_iterator<vector_i8>,
    __pred: *mut InRangeImpl_Init_Lambda_96<i8>,
    __proj: *mut __identity,
) -> __Cr___in_out_result_563d_9563d {
    while !__Cr_op_eq_T_T_1f82b::<i8>(__first, __last) {
        if __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_3bb96(
            __pred,
            *__invoke___identity_ref::<*const i8>(*__proj, __first.op_deref()),
        ) {
            back_insert_iterator::<vector_i8>::__Cr_op_assign_T_6d237(
                back_insert_iterator::<vector_i8>::op_deref(&raw mut __result),
                *__first.op_deref(),
            );
        }
        __wrap_iter::<*const i8>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __Cr___in_out_result_563d_9563d { __in_: __first, __out_: __result }
}

#[inline]
pub unsafe fn __copy_if_154b(
    mut __first: __wrap_iter<*const i32>,
    __last: __wrap_iter<*const i32>,
    mut __result: back_insert_iterator<vector_i32>,
    __pred: *mut InRangeImpl_Init_Lambda_96<i32>,
    __proj: *mut __identity,
) -> __in_out_result_f852 {
    while !__Cr_op_eq_T_T_1f82b::<i32>(__first, __last) {
        if __Cr___invoke_Lambda_ref_i32_ref_Lambda_ref_i32_ref_88_5afeb(
            __pred,
            *__invoke___identity_ref::<*const i32>(*__proj, __first.op_deref()),
        ) {
            back_insert_iterator::<vector_i32>::__Cr_op_assign_T_6d661(
                back_insert_iterator::<vector_i32>::op_deref(&raw mut __result),
                *__first.op_deref(),
            );
        }
        __wrap_iter::<*const i32>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __in_out_result_f852 { __in_: __first, __out_: __result }
}

#[inline]
pub unsafe fn __copy_if_c23b(
    mut __first: __wrap_iter<*const u8>,
    __last: __wrap_iter<*const u8>,
    mut __result: back_insert_iterator<vector_JsType>,
    __pred: *mut InRangeImpl_Init_Lambda_96<u8>,
    __proj: *mut __identity,
) -> __in_out_result_1ec2 {
    while !__Cr_op_eq_T_T_1f82b::<u8>(__first, __last) {
        if __invoke_Lambda_ref_u8_ref(__pred, *__invoke___identity_ref::<*const u8>(*__proj, __first.op_deref())) {
            back_insert_iterator::<vector_JsType>::__Cr_op_assign_T_6d237(
                back_insert_iterator::<vector_JsType>::op_deref(&raw mut __result),
                *__first.op_deref(),
            );
        }
        __wrap_iter::<*const u8>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __in_out_result_1ec2 { __in_: __first, __out_: __result }
}

#[inline]
pub unsafe fn __copy_if_03b4(
    mut __first: __wrap_iter<*const u32>,
    __last: __wrap_iter<*const u32>,
    mut __result: back_insert_iterator<vector_BigO>,
    __pred: *mut InRangeImpl_Init_Lambda_96<u32>,
    __proj: *mut __identity,
) -> __in_out_result_8e74 {
    while !__Cr_op_eq_T_T_1f82b::<u32>(__first, __last) {
        if __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_a8f87(
            __pred,
            *__invoke___identity_ref::<*const u32>(*__proj, __first.op_deref()),
        ) {
            back_insert_iterator::<vector_BigO>::__Cr_op_assign_T_6d661(
                back_insert_iterator::<vector_BigO>::op_deref(&raw mut __result),
                *__first.op_deref(),
            );
        }
        __wrap_iter::<*const u32>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __in_out_result_8e74 { __in_: __first, __out_: __result }
}

#[inline]
pub unsafe fn copy_if_41ec(
    __first: __wrap_iter<*const i8>,
    __last: __wrap_iter<*const i8>,
    __result: back_insert_iterator<vector_i8>,
    mut __pred: InRangeImpl_Init_Lambda_96<i8>,
) -> back_insert_iterator<vector_i8> {
    let mut proj = rt::room!(__identity);
    __copy_if_7e3b(__first, __last, __result, &raw mut __pred, &raw mut proj).__out_
}

#[inline]
pub unsafe fn copy_if_4179(
    __first: __wrap_iter<*const i32>,
    __last: __wrap_iter<*const i32>,
    __result: back_insert_iterator<vector_i32>,
    mut __pred: InRangeImpl_Init_Lambda_96<i32>,
) -> back_insert_iterator<vector_i32> {
    let mut proj = rt::room!(__identity);
    __copy_if_154b(__first, __last, __result, &raw mut __pred, &raw mut proj).__out_
}

#[inline]
pub unsafe fn copy_if_b829(
    __first: __wrap_iter<*const u8>,
    __last: __wrap_iter<*const u8>,
    __result: back_insert_iterator<vector_JsType>,
    mut __pred: InRangeImpl_Init_Lambda_96<u8>,
) -> back_insert_iterator<vector_JsType> {
    let mut proj = rt::room!(__identity);
    __copy_if_c23b(__first, __last, __result, &raw mut __pred, &raw mut proj).__out_
}

#[inline]
pub unsafe fn copy_if_1fb8(
    __first: __wrap_iter<*const u32>,
    __last: __wrap_iter<*const u32>,
    __result: back_insert_iterator<vector_BigO>,
    mut __pred: InRangeImpl_Init_Lambda_96<u32>,
) -> back_insert_iterator<vector_BigO> {
    let mut proj = rt::room!(__identity);
    __copy_if_03b4(__first, __last, __result, &raw mut __pred, &raw mut proj).__out_
}

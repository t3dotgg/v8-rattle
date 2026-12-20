//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_if.h

use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, op_eq___wrap_iter_const_i8_ptr_ref};
use crate::lib::__type_traits::invoke::__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2;
use crate::src::copies::lib::__iterator::back_insert_iterator::back_insert_iterator_vector_u32;
use crate::src::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_i32_ptr, __wrap_iter_const_u32_ptr, __wrap_iter_const_u8_ptr,
    op_eq___wrap_iter_const_i32_ptr_ref, op_eq___wrap_iter_const_u32_ptr_ref, op_eq___wrap_iter_const_u8_ptr_ref,
};
use crate::src::copies::lib::__type_traits::invoke::{
    __Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_10238,
    __Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_7eecb,
    __Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_a63ef,
};
use crate::test_::unittests::copies::lib::__algorithm::in_out_result::{
    __in_out_result_1ec2, __in_out_result_563d, __in_out_result_8e74, __in_out_result_f852,
};
use crate::test_::unittests::copies::lib::__iterator::back_insert_iterator::{
    back_insert_iterator_vector_i32, back_insert_iterator_vector_i8, back_insert_iterator_vector_u8,
};
use crate::test_::unittests::copies::lib::__type_traits::invoke::{
    __Cr___invoke_Lambda_ref_i32_ref_Lambda_ref_i32_ref_88_5afeb,
    __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_3bb96,
    __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_a8f87, __invoke_Lambda_ref_u8_ref,
};
use crate::third_party::fuzztest::src::fuzztest::internal::domains::in_range_impl::{
    InRangeImpl_i32_Init_Lambda_96, InRangeImpl_i8_Init_Lambda_96, InRangeImpl_u32_Init_Lambda_96,
    InRangeImpl_u8_Init_Lambda_96,
};

#[inline]
pub unsafe fn __copy_if_7e3b(
    mut __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
    mut __result: back_insert_iterator_vector_i8,
    __pred: *mut InRangeImpl_i8_Init_Lambda_96,
    __proj: *mut __identity,
) -> __in_out_result_563d {
    while !op_eq___wrap_iter_const_i8_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_i8_ref_Lambda_ref_i8_ref_88_3bb96(
            __pred,
            *__Cr___invoke___identity_ref_i8_ref___identity_ref_i8_ref_88_11bf2(
                *__proj,
                __first.__Cr_op_deref_const_ec9da(),
            ),
        ) {
            back_insert_iterator_vector_i8::op_assign(
                back_insert_iterator_vector_i8::op_deref(&raw mut __result),
                __first.__Cr_op_deref_const_ec9da(),
            );
        }
        __wrap_iter_const_i8_ptr::__Cr_op_inc_3af31(&raw mut __first);
    }
    __in_out_result_563d { __in_: __first, __out_: __result }
}

#[inline]
pub unsafe fn __copy_if_154b(
    mut __first: __wrap_iter_const_i32_ptr,
    __last: __wrap_iter_const_i32_ptr,
    mut __result: back_insert_iterator_vector_i32,
    __pred: *mut InRangeImpl_i32_Init_Lambda_96,
    __proj: *mut __identity,
) -> __in_out_result_f852 {
    while !op_eq___wrap_iter_const_i32_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_i32_ref_Lambda_ref_i32_ref_88_5afeb(
            __pred,
            *__Cr___invoke___identity_ref_i32_ref___identity_ref_i32_ref_88_10238(*__proj, __first.op_deref()),
        ) {
            back_insert_iterator_vector_i32::op_assign(
                back_insert_iterator_vector_i32::op_deref(&raw mut __result),
                __first.op_deref(),
            );
        }
        __wrap_iter_const_i32_ptr::op_inc(&raw mut __first);
    }
    __in_out_result_f852 { __in_: __first, __out_: __result }
}

#[inline]
pub unsafe fn __copy_if_c23b(
    mut __first: __wrap_iter_const_u8_ptr,
    __last: __wrap_iter_const_u8_ptr,
    mut __result: back_insert_iterator_vector_u8,
    __pred: *mut InRangeImpl_u8_Init_Lambda_96,
    __proj: *mut __identity,
) -> __in_out_result_1ec2 {
    while !op_eq___wrap_iter_const_u8_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_u8_ref(
            __pred,
            *__Cr___invoke___identity_ref_u8_ref___identity_ref_u8_ref_88_a63ef(*__proj, __first.op_deref()),
        ) {
            back_insert_iterator_vector_u8::op_assign(
                back_insert_iterator_vector_u8::op_deref(&raw mut __result),
                __first.op_deref(),
            );
        }
        __wrap_iter_const_u8_ptr::op_inc(&raw mut __first);
    }
    __in_out_result_1ec2 { __in_: __first, __out_: __result }
}

#[inline]
pub unsafe fn __copy_if_03b4(
    mut __first: __wrap_iter_const_u32_ptr,
    __last: __wrap_iter_const_u32_ptr,
    mut __result: back_insert_iterator_vector_u32,
    __pred: *mut InRangeImpl_u32_Init_Lambda_96,
    __proj: *mut __identity,
) -> __in_out_result_8e74 {
    while !op_eq___wrap_iter_const_u32_ptr_ref(__first, __last) {
        if __Cr___invoke_Lambda_ref_u32_ref_Lambda_ref_u32_ref_88_a8f87(
            __pred,
            *__Cr___invoke___identity_ref_u32_ref___identity_ref_u32_ref_88_7eecb(*__proj, __first.op_deref()),
        ) {
            back_insert_iterator_vector_u32::op_assign(
                back_insert_iterator_vector_u32::op_deref(&raw mut __result),
                __first.op_deref(),
            );
        }
        __wrap_iter_const_u32_ptr::op_inc(&raw mut __first);
    }
    __in_out_result_8e74 { __in_: __first, __out_: __result }
}

#[inline]
pub unsafe fn copy_if_41ec(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
    __result: back_insert_iterator_vector_i8,
    mut __pred: InRangeImpl_i8_Init_Lambda_96,
) -> back_insert_iterator_vector_i8 {
    let mut proj = rt::room!(__identity);
    __copy_if_7e3b(__first, __last, __result, &raw mut __pred, &raw mut proj).__out_
}

#[inline]
pub unsafe fn copy_if_4179(
    __first: __wrap_iter_const_i32_ptr,
    __last: __wrap_iter_const_i32_ptr,
    __result: back_insert_iterator_vector_i32,
    mut __pred: InRangeImpl_i32_Init_Lambda_96,
) -> back_insert_iterator_vector_i32 {
    let mut proj = rt::room!(__identity);
    __copy_if_154b(__first, __last, __result, &raw mut __pred, &raw mut proj).__out_
}

#[inline]
pub unsafe fn copy_if_b829(
    __first: __wrap_iter_const_u8_ptr,
    __last: __wrap_iter_const_u8_ptr,
    __result: back_insert_iterator_vector_u8,
    mut __pred: InRangeImpl_u8_Init_Lambda_96,
) -> back_insert_iterator_vector_u8 {
    let mut proj = rt::room!(__identity);
    __copy_if_c23b(__first, __last, __result, &raw mut __pred, &raw mut proj).__out_
}

#[inline]
pub unsafe fn copy_if_1fb8(
    __first: __wrap_iter_const_u32_ptr,
    __last: __wrap_iter_const_u32_ptr,
    __result: back_insert_iterator_vector_u32,
    mut __pred: InRangeImpl_u32_Init_Lambda_96,
) -> back_insert_iterator_vector_u32 {
    let mut proj = rt::room!(__identity);
    __copy_if_03b4(__first, __last, __result, &raw mut __pred, &raw mut proj).__out_
}

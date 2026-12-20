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
use crate::src::torque::copies::lib::__algorithm::in_out_result::{__in_out_result_344f, __in_out_result_b5da};
use crate::src::torque::copies::lib::__iterator::back_insert_iterator::{
    back_insert_iterator_vector_ClassFieldExpression, back_insert_iterator_vector_Method_ptr,
};
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_ClassFieldExpression_ptr, __wrap_iter_const_Method_ptr_ptr,
    op_eq___wrap_iter_ClassFieldExpression_ptr_ref, op_eq___wrap_iter_const_Method_ptr_ptr_ref,
};
use crate::src::torque::copies::lib::__type_traits::invoke::{
    __invoke_Lambda_ref_1139, __invoke_Lambda_ref_Method_ptr_ref, __invoke___identity_ref_Method_ptr_ref,
    __invoke___identity_ref_a088,
};
use crate::src::torque::torque_parser::MakeClassDeclaration_Lambda;
use crate::src::torque::types::AggregateType_Methods_Lambda;

#[inline]
pub unsafe fn __copy_if_3119(
    mut __first: __wrap_iter_ClassFieldExpression_ptr,
    __last: __wrap_iter_ClassFieldExpression_ptr,
    mut __result: back_insert_iterator_vector_ClassFieldExpression,
    __pred: *mut MakeClassDeclaration_Lambda,
    __proj: *mut __identity,
) -> __in_out_result_344f {
    while !op_eq___wrap_iter_ClassFieldExpression_ptr_ref(__first, __last) {
        if rt::ok!(__invoke_Lambda_ref_1139(__pred, __invoke___identity_ref_a088(*__proj, __first.op_deref()))) {
            back_insert_iterator_vector_ClassFieldExpression::op_assign(
                back_insert_iterator_vector_ClassFieldExpression::op_deref(&raw mut __result),
                __first.op_deref(),
            );
        }
        __wrap_iter_ClassFieldExpression_ptr::op_inc(&raw mut __first);
    }
    __in_out_result_344f { __in_: __first, __out_: __result }
}

#[inline]
pub unsafe fn __copy_if_962e(
    mut __first: __wrap_iter_const_Method_ptr_ptr,
    __last: __wrap_iter_const_Method_ptr_ptr,
    mut __result: back_insert_iterator_vector_Method_ptr,
    __pred: *mut AggregateType_Methods_Lambda,
    __proj: *mut __identity,
) -> __in_out_result_b5da {
    while !op_eq___wrap_iter_const_Method_ptr_ptr_ref(__first, __last) {
        if __invoke_Lambda_ref_Method_ptr_ref(
            __pred,
            *__invoke___identity_ref_Method_ptr_ref(*__proj, __first.op_deref()),
        ) {
            back_insert_iterator_vector_Method_ptr::op_assign(
                back_insert_iterator_vector_Method_ptr::op_deref(&raw mut __result),
                __first.op_deref(),
            );
        }
        __wrap_iter_const_Method_ptr_ptr::op_inc(&raw mut __first);
    }
    __in_out_result_b5da { __in_: __first, __out_: __result }
}

#[inline]
pub unsafe fn copy_if_43d3(
    __first: __wrap_iter_ClassFieldExpression_ptr,
    __last: __wrap_iter_ClassFieldExpression_ptr,
    __result: back_insert_iterator_vector_ClassFieldExpression,
    mut __pred: MakeClassDeclaration_Lambda,
) -> back_insert_iterator_vector_ClassFieldExpression {
    let mut proj = rt::room!(__identity);
    rt::ok!(__copy_if_3119(__first, __last, __result, &raw mut __pred, &raw mut proj)).__out_
}

#[inline]
pub unsafe fn copy_if_0b51(
    __first: __wrap_iter_const_Method_ptr_ptr,
    __last: __wrap_iter_const_Method_ptr_ptr,
    __result: back_insert_iterator_vector_Method_ptr,
    __pred: *mut AggregateType_Methods_Lambda,
) -> back_insert_iterator_vector_Method_ptr {
    let mut proj = rt::room!(__identity);
    __copy_if_962e(__first, __last, __result, __pred, &raw mut proj).__out_
}

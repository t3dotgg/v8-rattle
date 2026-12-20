//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_if.h

use crate::lib::__algorithm::in_out_result::{__in_out_result_344f, __in_out_result_b5da};
use crate::lib::__functional::identity::__identity;
use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __Cr_op_eq_T_T_bc68b, __wrap_iter};
use crate::lib::__type_traits::invoke::__invoke___identity_ref;
use crate::lib::__vector::vector::{vector_ClassFieldExpression, vector_Method_ptr};
use crate::src::torque::ast::ClassFieldExpression;
use crate::src::torque::copies::lib::__type_traits::invoke::{__invoke_Lambda_ref_1139, __invoke_Lambda_ref_Method_ptr_ref};
use crate::src::torque::declarable::Method;
use crate::src::torque::torque_parser::MakeClassDeclaration_Lambda;
use crate::src::torque::types::AggregateType_Methods_Lambda;

#[inline]
pub unsafe fn __copy_if_3119(
    mut __first: __wrap_iter<*mut ClassFieldExpression>,
    __last: __wrap_iter<*mut ClassFieldExpression>,
    mut __result: back_insert_iterator<vector_ClassFieldExpression>,
    __pred: *mut MakeClassDeclaration_Lambda,
    __proj: *mut __identity,
) -> __in_out_result_344f {
    while !__Cr_op_eq_T_T_bc68b::<ClassFieldExpression>(__first, __last) {
        if rt::ok!(__invoke_Lambda_ref_1139(
            __pred,
            __invoke___identity_ref::<*mut ClassFieldExpression>(*__proj, __first.op_deref())
        )) {
            back_insert_iterator::<vector_ClassFieldExpression>::op_assign_ClassFieldExpression_ref(
                back_insert_iterator::<vector_ClassFieldExpression>::op_deref(&raw mut __result),
                __first.op_deref(),
            );
        }
        __wrap_iter::<*mut ClassFieldExpression>::__Cr_op_inc_0be8d(&raw mut __first);
    }
    __in_out_result_344f { __in_: __first, __out_: __result }
}

#[inline]
pub unsafe fn __copy_if_962e(
    mut __first: __wrap_iter<*const *mut Method>,
    __last: __wrap_iter<*const *mut Method>,
    mut __result: back_insert_iterator<vector_Method_ptr>,
    __pred: *mut AggregateType_Methods_Lambda,
    __proj: *mut __identity,
) -> __in_out_result_b5da {
    while !__Cr_op_eq_T_T_1f82b::<*mut Method>(__first, __last) {
        if __invoke_Lambda_ref_Method_ptr_ref(
            __pred,
            *__invoke___identity_ref::<*const *mut Method>(*__proj, __first.op_deref()),
        ) {
            back_insert_iterator::<vector_Method_ptr>::op_assign_Method_ptr_ref(
                back_insert_iterator::<vector_Method_ptr>::op_deref(&raw mut __result),
                *__first.op_deref(),
            );
        }
        __wrap_iter::<*const *mut Method>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __in_out_result_b5da { __in_: __first, __out_: __result }
}

#[inline]
pub unsafe fn copy_if_43d3(
    __first: __wrap_iter<*mut ClassFieldExpression>,
    __last: __wrap_iter<*mut ClassFieldExpression>,
    __result: back_insert_iterator<vector_ClassFieldExpression>,
    mut __pred: MakeClassDeclaration_Lambda,
) -> back_insert_iterator<vector_ClassFieldExpression> {
    let mut proj = rt::room!(__identity);
    rt::ok!(__copy_if_3119(__first, __last, __result, &raw mut __pred, &raw mut proj)).__out_
}

#[inline]
pub unsafe fn copy_if_0b51(
    __first: __wrap_iter<*const *mut Method>,
    __last: __wrap_iter<*const *mut Method>,
    __result: back_insert_iterator<vector_Method_ptr>,
    __pred: *mut AggregateType_Methods_Lambda,
) -> back_insert_iterator<vector_Method_ptr> {
    let mut proj = rt::room!(__identity);
    __copy_if_962e(__first, __last, __result, __pred, &raw mut proj).__out_
}

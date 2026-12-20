//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/transform.h

use crate::lib::__iterator::wrap_iter::__wrap_iter_i8_ptr;
use crate::lib::string::string;
use crate::src::torque::copies::lib::__iterator::back_insert_iterator::{
    back_insert_iterator_vector_optional_const_Type_ptr, back_insert_iterator_vector_string,
};
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Type_ptr_ptr, __wrap_iter_const_Parameter_ptr, __wrap_iter_const_Type_ptr_ptr, __wrap_iter_f61e, op_eq,
    op_eq___wrap_iter_const_Parameter_ptr_ref, op_eq___wrap_iter_const_Type_ptr_ptr_ref, op_eq___wrap_iter_i8_ptr_ref,
};
use crate::src::torque::cpp_builder::Function_GetParameterNames_Lambda;
use crate::src::torque::type_inference::TypeArgumentInference_GetResult_Lambda;
use crate::src::torque::utils::TransformVector_204f_Lambda;

#[inline]
pub unsafe fn transform_df8c(
    mut __first: __wrap_iter_i8_ptr,
    __last: __wrap_iter_i8_ptr,
    mut __result: __wrap_iter_i8_ptr,
    __op: Option<unsafe fn(i32) -> i32>,
) -> __wrap_iter_i8_ptr {
    while !op_eq___wrap_iter_i8_ptr_ref(__first, __last) {
        *__result.__Cr_op_deref_const_4a3bd() = rt::known(__op)(*__first.__Cr_op_deref_const_4a3bd() as i32) as i8;
        __wrap_iter_i8_ptr::__Cr_op_inc_1e9c2(&raw mut __first);
        __wrap_iter_i8_ptr::__Cr_op_inc_1e9c2(&raw mut __result);
    }
    __result
}

#[inline]
pub unsafe fn transform_756b(
    mut __first: __wrap_iter_f61e,
    __last: __wrap_iter_f61e,
    mut __result: __wrap_iter_Type_ptr_ptr,
    __op: TypeArgumentInference_GetResult_Lambda,
) -> __wrap_iter_Type_ptr_ptr {
    while !op_eq(__first, __last) {
        *__result.op_deref() = TypeArgumentInference_GetResult_Lambda::call(&raw const __op, *__first.op_deref());
        __wrap_iter_f61e::op_inc(&raw mut __first);
        __wrap_iter_Type_ptr_ptr::op_inc(&raw mut __result);
    }
    __result
}

#[inline]
pub unsafe fn transform_3741(
    mut __first: __wrap_iter_const_Type_ptr_ptr,
    __last: __wrap_iter_const_Type_ptr_ptr,
    mut __result: back_insert_iterator_vector_optional_const_Type_ptr,
    __op: TransformVector_204f_Lambda,
) -> back_insert_iterator_vector_optional_const_Type_ptr {
    while !op_eq___wrap_iter_const_Type_ptr_ptr_ref(__first, __last) {
        back_insert_iterator_vector_optional_const_Type_ptr::op_assign(
            back_insert_iterator_vector_optional_const_Type_ptr::op_deref(&raw mut __result),
            &mut TransformVector_204f_Lambda::call(&raw const __op, *__first.op_deref()),
        );
        __wrap_iter_const_Type_ptr_ptr::op_inc(&raw mut __first);
    }
    __result
}

#[inline]
pub unsafe fn transform_9bee(
    mut __first: __wrap_iter_const_Parameter_ptr,
    __last: __wrap_iter_const_Parameter_ptr,
    mut __result: back_insert_iterator_vector_string,
    __op: Function_GetParameterNames_Lambda,
) -> back_insert_iterator_vector_string {
    while !op_eq___wrap_iter_const_Parameter_ptr_ref(__first, __last) {
        {
            rt::temp!(t_1, string);
            Function_GetParameterNames_Lambda::call(t_1.p(), &raw const __op, __first.op_deref());
            let a_2 = t_1.live();
            back_insert_iterator_vector_string::op_assign(
                back_insert_iterator_vector_string::op_deref(&raw mut __result),
                a_2,
            )
        };
        __wrap_iter_const_Parameter_ptr::op_inc(&raw mut __first);
    }
    __result
}

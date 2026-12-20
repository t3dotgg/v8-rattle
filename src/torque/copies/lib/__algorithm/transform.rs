//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/transform.h

use crate::lib::__iterator::back_insert_iterator::back_insert_iterator;
use crate::lib::__iterator::wrap_iter::{__Cr_op_eq_T_T_1f82b, __wrap_iter};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__vector::vector::{vector_optional_const_Type_ptr, vector_string};
use crate::lib::string::basic_string;
use crate::src::torque::cpp_builder::{Function_GetParameterNames_Lambda, Function_Parameter};
use crate::src::torque::type_inference::TypeArgumentInference_GetResult_Lambda;
use crate::src::torque::types::Type;
use crate::src::torque::utils::TransformVector_204f_Lambda;

#[inline]
pub unsafe fn transform_756b(
    mut __first: __wrap_iter<*const __Cr_optional_15d95<*const Type>>,
    __last: __wrap_iter<*const __Cr_optional_15d95<*const Type>>,
    mut __result: __wrap_iter<*mut *const Type>,
    __op: TypeArgumentInference_GetResult_Lambda,
) -> __wrap_iter<*mut *const Type> {
    while !__Cr_op_eq_T_T_1f82b::<__Cr_optional_15d95<*const Type>>(__first, __last) {
        *__result.op_deref() = TypeArgumentInference_GetResult_Lambda::call(&raw const __op, *__first.op_deref());
        __wrap_iter::<*const __Cr_optional_15d95<*const Type>>::__Cr_op_inc_9f5ff(&raw mut __first);
        __wrap_iter::<*mut *const Type>::__Cr_op_inc_0be8d(&raw mut __result);
    }
    __result
}

#[inline]
pub unsafe fn transform_3741(
    mut __first: __wrap_iter<*const *const Type>,
    __last: __wrap_iter<*const *const Type>,
    mut __result: back_insert_iterator<vector_optional_const_Type_ptr>,
    __op: TransformVector_204f_Lambda,
) -> back_insert_iterator<vector_optional_const_Type_ptr> {
    while !__Cr_op_eq_T_T_1f82b::<*const Type>(__first, __last) {
        back_insert_iterator::<vector_optional_const_Type_ptr>::op_assign_optional_const_Type_ptr_ref(
            back_insert_iterator::<vector_optional_const_Type_ptr>::op_deref(&raw mut __result),
            TransformVector_204f_Lambda::call(&raw const __op, *__first.op_deref()),
        );
        __wrap_iter::<*const *const Type>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __result
}

#[inline]
pub unsafe fn transform_9bee(
    mut __first: __wrap_iter<*const Function_Parameter>,
    __last: __wrap_iter<*const Function_Parameter>,
    mut __result: back_insert_iterator<vector_string>,
    __op: Function_GetParameterNames_Lambda,
) -> back_insert_iterator<vector_string> {
    while !__Cr_op_eq_T_T_1f82b::<Function_Parameter>(__first, __last) {
        {
            rt::temp!(t_1, basic_string<i8>);
            Function_GetParameterNames_Lambda::call(t_1.p(), &raw const __op, __first.op_deref());
            let a_2 = t_1.live();
            back_insert_iterator::<vector_string>::op_assign_string_ref(
                back_insert_iterator::<vector_string>::op_deref(&raw mut __result),
                a_2,
            );
        }
        __wrap_iter::<*const Function_Parameter>::__Cr_op_inc_9f5ff(&raw mut __first);
    }
    __result
}

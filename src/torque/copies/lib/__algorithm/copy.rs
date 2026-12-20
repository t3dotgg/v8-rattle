//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy.h

use crate::lib::__algorithm::copy::__copy_impl;
use crate::lib::__algorithm::in_out_result::{
    __in_out_result, __in_out_result_0b41, __in_out_result_1878, __in_out_result_39a3, __in_out_result_3c2d,
    __in_out_result_5d65, __in_out_result_9bb8, __in_out_result_const_string_ptr_string_ptr,
};
use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_5f9c1, reverse_iterator___wrap_iter_string_ptr};
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::string::basic_string;
use crate::src::torque::ast::{ClassFieldExpression, ConditionalAnnotation, Declaration};
use crate::src::torque::copies::lib::__algorithm::copy_move_common::{
    __copy_move_unwrap_iters___copy_impl_058e, __copy_move_unwrap_iters___copy_impl_16a2,
    __copy_move_unwrap_iters___copy_impl_1d50, __copy_move_unwrap_iters___copy_impl_378a,
    __copy_move_unwrap_iters___copy_impl_8adf, __copy_move_unwrap_iters___copy_impl_bd01,
    __copy_move_unwrap_iters___copy_impl_ebcf, __copy_move_unwrap_iters___copy_impl_ec41,
    __copy_move_unwrap_iters___copy_impl_f4b8, __copy_move_unwrap_iters___copy_impl_fb9d,
};
use crate::src::torque::instructions::Instruction;
use crate::src::torque::types::{Field, TypeChecker, VisitResult};

impl __copy_impl {
    #[inline]
    pub unsafe fn call_e3c2(
        self,
        mut __first: *const ClassFieldExpression,
        __last: *const ClassFieldExpression,
        mut __result: *mut ClassFieldExpression,
    ) -> __in_out_result<*const ClassFieldExpression, *mut ClassFieldExpression> {
        while __first != __last {
            ClassFieldExpression::op_assign(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*const ClassFieldExpression, *mut ClassFieldExpression> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_4118(
        self,
        mut __first: *const ConditionalAnnotation,
        __last: *const ConditionalAnnotation,
        mut __result: *mut ConditionalAnnotation,
    ) -> __in_out_result<*const ConditionalAnnotation, *mut ConditionalAnnotation> {
        while __first != __last {
            ConditionalAnnotation::op_assign(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*const ConditionalAnnotation, *mut ConditionalAnnotation> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_const_Field_ptr_d5ee(
        self,
        mut __first: *const Field,
        __last: *const Field,
        mut __result: *mut Field,
    ) -> __in_out_result<*const Field, *mut Field> {
        while __first != __last {
            Field::torque_op_assign_Field_ref_28885(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*const Field, *mut Field> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_5789(
        self,
        mut __first: reverse_iterator___wrap_iter_string_ptr,
        __last: reverse_iterator___wrap_iter_string_ptr,
        mut __result: *mut basic_string<i8>,
    ) -> __in_out_result_9bb8 {
        while __Cr_op_ne_T_T_222_5f9c1::<basic_string<i8>>(__first, __last) {
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(__result, __first.__Cr_op_deref_const_390b9());
            reverse_iterator___wrap_iter_string_ptr::__Cr_op_inc_993af(&raw mut __first);
            __result = __result.add(1);
        }
        __in_out_result_9bb8 { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_Instruction_ptr_06c7(
        self,
        mut __first: *mut Instruction,
        __last: *mut Instruction,
        mut __result: *mut Instruction,
    ) -> __in_out_result<*mut Instruction, *mut Instruction> {
        while __first != __last {
            Instruction::op_assign(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut Instruction, *mut Instruction> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_TypeChecker_ptr_b69e(
        self,
        mut __first: *mut TypeChecker,
        __last: *mut TypeChecker,
        mut __result: *mut TypeChecker,
    ) -> __in_out_result<*mut TypeChecker, *mut TypeChecker> {
        while __first != __last {
            TypeChecker::torque_op_assign_TypeChecker_ref_78b42(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut TypeChecker, *mut TypeChecker> { __in_: __first, __out_: __result }
    }

    #[inline]
    pub unsafe fn call_VisitResult_ptr_d99b(
        self,
        mut __first: *mut VisitResult,
        __last: *mut VisitResult,
        mut __result: *mut VisitResult,
    ) -> __in_out_result<*mut VisitResult, *mut VisitResult> {
        while __first != __last {
            VisitResult::torque_op_assign_VisitResult_ref_f17c7(__result, __first);
            __first = __first.add(1);
            __result = __result.add(1);
        }
        __in_out_result::<*mut VisitResult, *mut VisitResult> { __in_: __first, __out_: __result }
    }
}

#[inline]
pub unsafe fn __copy_const_string_ptr_b06e(
    __first: *const basic_string<i8>,
    __last: *const basic_string<i8>,
    __result: *mut basic_string<i8>,
) -> __in_out_result_const_string_ptr_string_ptr {
    __copy_move_unwrap_iters___copy_impl_ec41(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_c4f8(
    __first: *const ClassFieldExpression,
    __last: *const ClassFieldExpression,
    __result: *mut ClassFieldExpression,
) -> __in_out_result<*const ClassFieldExpression, *mut ClassFieldExpression> {
    __copy_move_unwrap_iters___copy_impl_16a2(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_fa9f(
    __first: *const ConditionalAnnotation,
    __last: *const ConditionalAnnotation,
    __result: *mut ConditionalAnnotation,
) -> __in_out_result<*const ConditionalAnnotation, *mut ConditionalAnnotation> {
    __copy_move_unwrap_iters___copy_impl_8adf(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_638c(
    __first: __wrap_iter<*const Field>,
    __last: __wrap_iter<*const Field>,
    __result: *mut Field,
) -> __in_out_result_39a3 {
    __copy_move_unwrap_iters___copy_impl_f4b8(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_bdd7(
    __first: __wrap_iter<*mut *mut Declaration>,
    __last: __wrap_iter<*mut *mut Declaration>,
    __result: *mut *mut Declaration,
) -> __in_out_result_5d65 {
    __copy_move_unwrap_iters___copy_impl_1d50(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_1670(
    __first: __wrap_iter<*mut Instruction>,
    __last: __wrap_iter<*mut Instruction>,
    __result: *mut Instruction,
) -> __in_out_result_3c2d {
    __copy_move_unwrap_iters___copy_impl_bd01(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_7c84(
    __first: __wrap_iter<*mut TypeChecker>,
    __last: __wrap_iter<*mut TypeChecker>,
    __result: *mut TypeChecker,
) -> __in_out_result_1878 {
    __copy_move_unwrap_iters___copy_impl_378a(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_6102(
    __first: __wrap_iter<*mut VisitResult>,
    __last: __wrap_iter<*mut VisitResult>,
    __result: *mut VisitResult,
) -> __in_out_result_0b41 {
    __copy_move_unwrap_iters___copy_impl_fb9d(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_1915(
    __first: reverse_iterator___wrap_iter_string_ptr,
    __last: reverse_iterator___wrap_iter_string_ptr,
    __result: *mut basic_string<i8>,
) -> __in_out_result_9bb8 {
    __copy_move_unwrap_iters___copy_impl_058e(__first, __last, __result)
}

#[inline]
pub unsafe fn __copy_9b66(
    __first: *mut *mut Declaration,
    __last: *mut *mut Declaration,
    __result: *mut *mut Declaration,
) -> __in_out_result<*mut *mut Declaration, *mut *mut Declaration> {
    __copy_move_unwrap_iters___copy_impl_ebcf(__first, __last, __result)
}

#[inline]
pub unsafe fn copy_5387(
    __first: *mut *mut Declaration,
    __last: *mut *mut Declaration,
    __result: *mut *mut Declaration,
) -> *mut *mut Declaration {
    __copy_9b66(__first, __last, __result).__out_
}

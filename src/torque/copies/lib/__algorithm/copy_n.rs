//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__algorithm/copy_n.h

use crate::lib::__algorithm::in_out_result::{
    __in_out_result, __in_out_result_0b41, __in_out_result_1878, __in_out_result_39a3, __in_out_result_3c2d,
    __in_out_result_5d65, __in_out_result_9bb8, __in_out_result_const_string_ptr_string_ptr,
};
use crate::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_string_ptr;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::string::basic_string;
use crate::src::torque::ast::{ClassFieldExpression, ConditionalAnnotation, Declaration};
use crate::src::torque::copies::lib::__algorithm::copy::{
    __copy_1670, __copy_1915, __copy_6102, __copy_638c, __copy_7c84, __copy_bdd7, __copy_c4f8,
    __copy_const_string_ptr_b06e, __copy_fa9f,
};
use crate::src::torque::instructions::Instruction;
use crate::src::torque::types::{Field, TypeChecker, VisitResult};

#[inline]
pub unsafe fn __copy_n_52ce(
    __first: *const basic_string<i8>,
    __n: isize,
    __result: *mut basic_string<i8>,
) -> __in_out_result_const_string_ptr_string_ptr {
    if __n <= 0 {
        return __in_out_result_const_string_ptr_string_ptr { __in_: __first, __out_: __result };
    }
    __copy_const_string_ptr_b06e(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_d3fc(
    __first: *const ClassFieldExpression,
    __n: isize,
    __result: *mut ClassFieldExpression,
) -> __in_out_result<*const ClassFieldExpression, *mut ClassFieldExpression> {
    if __n <= 0 {
        return __in_out_result::<*const ClassFieldExpression, *mut ClassFieldExpression> {
            __in_: __first,
            __out_: __result,
        };
    }
    __copy_c4f8(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_8720(
    __first: *const ConditionalAnnotation,
    __n: isize,
    __result: *mut ConditionalAnnotation,
) -> __in_out_result<*const ConditionalAnnotation, *mut ConditionalAnnotation> {
    if __n <= 0 {
        return __in_out_result::<*const ConditionalAnnotation, *mut ConditionalAnnotation> {
            __in_: __first,
            __out_: __result,
        };
    }
    __copy_fa9f(__first, __first.offset(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_2ded(
    __first: __wrap_iter<*const Field>,
    __n: isize,
    __result: *mut Field,
) -> __in_out_result_39a3 {
    if __n <= 0 {
        return __in_out_result_39a3 { __in_: __first, __out_: __result };
    }
    __copy_638c(__first, __first.__Cr_op_add_isize_const_3e81d(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_a2f6(
    __first: __wrap_iter<*mut *mut Declaration>,
    __n: isize,
    __result: *mut *mut Declaration,
) -> __in_out_result_5d65 {
    if __n <= 0 {
        return __in_out_result_5d65 { __in_: __first, __out_: __result };
    }
    __copy_bdd7(__first, __first.__Cr_op_add_isize_const_972f5(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_eb1e(
    __first: __wrap_iter<*mut Instruction>,
    __n: isize,
    __result: *mut Instruction,
) -> __in_out_result_3c2d {
    if __n <= 0 {
        return __in_out_result_3c2d { __in_: __first, __out_: __result };
    }
    __copy_1670(__first, __first.__Cr_op_add_isize_const_972f5(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_06d9(
    __first: __wrap_iter<*mut TypeChecker>,
    __n: isize,
    __result: *mut TypeChecker,
) -> __in_out_result_1878 {
    if __n <= 0 {
        return __in_out_result_1878 { __in_: __first, __out_: __result };
    }
    __copy_7c84(__first, __first.__Cr_op_add_isize_const_972f5(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_ecfc(
    __first: __wrap_iter<*mut VisitResult>,
    __n: isize,
    __result: *mut VisitResult,
) -> __in_out_result_0b41 {
    if __n <= 0 {
        return __in_out_result_0b41 { __in_: __first, __out_: __result };
    }
    __copy_6102(__first, __first.__Cr_op_add_isize_const_972f5(__n), __result)
}

#[inline]
pub unsafe fn __copy_n_5c6f(
    __first: reverse_iterator___wrap_iter_string_ptr,
    __n: isize,
    __result: *mut basic_string<i8>,
) -> __in_out_result_9bb8 {
    if __n <= 0 {
        return __in_out_result_9bb8 { __in_: __first, __out_: __result };
    }
    __copy_1915(__first, __first.op_add(__n), __result)
}

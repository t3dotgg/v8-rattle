//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/erase.h

use crate::experimental::redline::copies::lib::__algorithm::remove_if::{
    remove_if_3d8e, remove_if___wrap_iter_Variable_ptr_Lambda,
};
use crate::experimental::redline::core_::builder::Variable;
use crate::experimental::redline::core_::environment::BuiltinFunction;
use crate::experimental::redline::core_::environment_typed::Environment_AddTypedModel_Lambda_707;
use crate::experimental::redline::generators::api_generators::HideEnclosingFunctions_Lambda;
use crate::lib::__iterator::wrap_iter::__wrap_iter;
use crate::lib::__vector::vector::{vector_BuiltinFunction, vector_Variable};

#[inline]
pub unsafe fn erase_if_BuiltinFunction_61cf(
    __c: *mut vector_BuiltinFunction,
    __pred: Environment_AddTypedModel_Lambda_707,
) -> usize {
    let old_size = vector_BuiltinFunction::size(__c);
    vector_BuiltinFunction::__Cr_erase_T_T_dadc1(
        __c,
        __wrap_iter::<*const BuiltinFunction>::new_T_56(remove_if_3d8e(
            vector_BuiltinFunction::begin(__c),
            vector_BuiltinFunction::end(__c),
            __pred,
        )),
        __wrap_iter::<*const BuiltinFunction>::new_T_56(vector_BuiltinFunction::end(__c)),
    );
    old_size.wrapping_sub(vector_BuiltinFunction::size(__c))
}

#[inline]
pub unsafe fn erase_if_Variable_5c63(__c: *mut vector_Variable, __pred: HideEnclosingFunctions_Lambda) -> usize {
    let old_size = vector_Variable::size(__c);
    vector_Variable::__Cr_erase_T_T_6f3bd::<33>(
        __c,
        __wrap_iter::<*const Variable>::new_T_56(remove_if___wrap_iter_Variable_ptr_Lambda(
            vector_Variable::begin(__c),
            vector_Variable::end(__c),
            __pred,
        )),
        __wrap_iter::<*const Variable>::new_T_56(vector_Variable::end(__c)),
    );
    old_size.wrapping_sub(vector_Variable::size(__c))
}

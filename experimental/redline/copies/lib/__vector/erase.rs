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
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_BuiltinFunction_ptr, __wrap_iter_const_Variable_ptr,
};
use crate::experimental::redline::copies::lib::__vector::vector::{vector_BuiltinFunction, vector_Variable};
use crate::experimental::redline::core_::environment_typed::Environment_AddTypedModel_Lambda_707;
use crate::experimental::redline::generators::api_generators::HideEnclosingFunctions_Lambda;

#[inline]
pub unsafe fn erase_if_BuiltinFunction_61cf(
    __c: *mut vector_BuiltinFunction,
    __pred: Environment_AddTypedModel_Lambda_707,
) -> usize {
    let old_size = vector_BuiltinFunction::size(__c);
    vector_BuiltinFunction::erase(
        __c,
        __wrap_iter_const_BuiltinFunction_ptr::new_BuiltinFunction_ptr_0(remove_if_3d8e(
            vector_BuiltinFunction::begin(__c),
            vector_BuiltinFunction::end(__c),
            __pred,
        )),
        __wrap_iter_const_BuiltinFunction_ptr::new_BuiltinFunction_ptr_0(vector_BuiltinFunction::end(__c)),
    );
    old_size.wrapping_sub(vector_BuiltinFunction::size(__c))
}

#[inline]
pub unsafe fn erase_if_Variable_5c63(__c: *mut vector_Variable, __pred: HideEnclosingFunctions_Lambda) -> usize {
    let old_size = vector_Variable::size(__c);
    vector_Variable::erase(
        __c,
        __wrap_iter_const_Variable_ptr::new_Variable_ptr_0(remove_if___wrap_iter_Variable_ptr_Lambda(
            vector_Variable::begin(__c),
            vector_Variable::end(__c),
            __pred,
        )),
        __wrap_iter_const_Variable_ptr::new_Variable_ptr_0(vector_Variable::end(__c)),
    );
    old_size.wrapping_sub(vector_Variable::size(__c))
}

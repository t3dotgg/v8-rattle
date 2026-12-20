// -*- C++ -*-
//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__iterator/distance.h

use crate::lib::__iterator::move_iterator::{move_iterator_string_ptr, move_iterator_string_ptr_ptr};
use crate::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_string_ptr;
use crate::lib::__iterator::wrap_iter::{__wrap_iter_const_i8_ptr, __wrap_iter_const_string_ptr};
use crate::lib::string::string;
use crate::src::torque::ast::{ClassFieldExpression, ConditionalAnnotation, Declaration};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__iterator::move_iterator::{
    move_iterator_Block_ptr_ptr_ptr, move_iterator_Identifier_ptr_ptr, move_iterator_JsonObject_ptr_ptr,
    move_iterator_Type_ptr_ptr, op_sub_28c6, op_sub_5499, op_sub_6151, op_sub_Type_ptr_ptr_Type_ptr_ptr,
    op_sub_string_ptr_ptr_string_ptr_ptr, op_sub_string_ptr_string_ptr,
};
use crate::src::torque::copies::lib::__iterator::reverse_iterator::op_sub_45a0;
use crate::src::torque::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_Declaration_ptr_ptr, __wrap_iter_ExternMacro_ptr_ptr, __wrap_iter_Instruction_ptr,
    __wrap_iter_TypeChecker_ptr, __wrap_iter_VisitResult_ptr, __wrap_iter_const_Field_ptr,
    __wrap_iter_const_Type_ptr_ptr, op_sub_Declaration_ptr_ptr, op_sub_ExternMacro_ptr_ptr, op_sub_Instruction_ptr,
    op_sub_TypeChecker_ptr, op_sub_VisitResult_ptr, op_sub_const_Field_ptr, op_sub_const_Type_ptr_ptr,
    op_sub_const_i8_ptr, op_sub_const_string_ptr,
};
use crate::src::torque::instructions::DefinitionLocation;
use crate::src::torque::source_positions::SourceId;
use crate::src::torque::types::Type;

#[inline]
pub unsafe fn __distance_const_string_ptr_0(__first: *const string, __last: *const string) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_ClassFieldExpression_ptr_0(
    __first: *const ClassFieldExpression,
    __last: *const ClassFieldExpression,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_4c0c(__first: *const ConditionalAnnotation, __last: *const ConditionalAnnotation) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_DefinitionLocation_ptr_0(
    __first: *const DefinitionLocation,
    __last: *const DefinitionLocation,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_SourceId_ptr_0(__first: *const SourceId, __last: *const SourceId) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_Type_ptr_ptr_0(__first: *const *const Type, __last: *const *const Type) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_const_i8_ptr_0(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
) -> isize {
    op_sub_const_i8_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_const_string_ptr_0(
    __first: __wrap_iter_const_string_ptr,
    __last: __wrap_iter_const_string_ptr,
) -> isize {
    op_sub_const_string_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_0e69(
    __first: __wrap_iter_ExternMacro_ptr_ptr,
    __last: __wrap_iter_ExternMacro_ptr_ptr,
) -> isize {
    op_sub_ExternMacro_ptr_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_const_Field_ptr_0(
    __first: __wrap_iter_const_Field_ptr,
    __last: __wrap_iter_const_Field_ptr,
) -> isize {
    op_sub_const_Field_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_const_Type_ptr_ptr_0(
    __first: __wrap_iter_const_Type_ptr_ptr,
    __last: __wrap_iter_const_Type_ptr_ptr,
) -> isize {
    op_sub_const_Type_ptr_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_fe03(
    __first: __wrap_iter_Declaration_ptr_ptr,
    __last: __wrap_iter_Declaration_ptr_ptr,
) -> isize {
    op_sub_Declaration_ptr_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_Instruction_ptr_0(
    __first: __wrap_iter_Instruction_ptr,
    __last: __wrap_iter_Instruction_ptr,
) -> isize {
    op_sub_Instruction_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_TypeChecker_ptr_0(
    __first: __wrap_iter_TypeChecker_ptr,
    __last: __wrap_iter_TypeChecker_ptr,
) -> isize {
    op_sub_TypeChecker_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance___wrap_iter_VisitResult_ptr_0(
    __first: __wrap_iter_VisitResult_ptr,
    __last: __wrap_iter_VisitResult_ptr,
) -> isize {
    op_sub_VisitResult_ptr(__last, __first)
}

#[inline]
pub unsafe fn __distance_f444(
    __first: move_iterator_JsonObject_ptr_ptr,
    __last: move_iterator_JsonObject_ptr_ptr,
) -> isize {
    op_sub_28c6(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_Type_ptr_ptr_0(
    __first: move_iterator_Type_ptr_ptr,
    __last: move_iterator_Type_ptr_ptr,
) -> isize {
    op_sub_Type_ptr_ptr_Type_ptr_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_string_ptr_ptr_0(
    __first: move_iterator_string_ptr_ptr,
    __last: move_iterator_string_ptr_ptr,
) -> isize {
    op_sub_string_ptr_ptr_string_ptr_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_move_iterator_string_ptr_0(
    __first: move_iterator_string_ptr,
    __last: move_iterator_string_ptr,
) -> isize {
    op_sub_string_ptr_string_ptr(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_9ca3(
    __first: move_iterator_Block_ptr_ptr_ptr,
    __last: move_iterator_Block_ptr_ptr_ptr,
) -> isize {
    op_sub_6151(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_32fe(
    __first: move_iterator_Identifier_ptr_ptr,
    __last: move_iterator_Identifier_ptr_ptr,
) -> isize {
    op_sub_5499(&raw const __last, &raw const __first)
}

#[inline]
pub unsafe fn __distance_fa2e(
    __first: reverse_iterator___wrap_iter_string_ptr,
    __last: reverse_iterator___wrap_iter_string_ptr,
) -> isize {
    op_sub_45a0(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_Block_ptr_ptr_0(__first: *const *mut Block, __last: *const *mut Block) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn __distance_const_Declaration_ptr_ptr_0(
    __first: *const *mut Declaration,
    __last: *const *mut Declaration,
) -> isize {
    rt::ptr_diff(__last, __first)
}

#[inline]
pub unsafe fn distance_const_string_ptr(__first: *const string, __last: *const string) -> isize {
    __distance_const_string_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_ClassFieldExpression_ptr(
    __first: *const ClassFieldExpression,
    __last: *const ClassFieldExpression,
) -> isize {
    __distance_const_ClassFieldExpression_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_ConditionalAnnotation_ptr(
    __first: *const ConditionalAnnotation,
    __last: *const ConditionalAnnotation,
) -> isize {
    __distance_4c0c(__first, __last)
}

#[inline]
pub unsafe fn distance_const_DefinitionLocation_ptr(
    __first: *const DefinitionLocation,
    __last: *const DefinitionLocation,
) -> isize {
    __distance_const_DefinitionLocation_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_SourceId_ptr(__first: *const SourceId, __last: *const SourceId) -> isize {
    __distance_const_SourceId_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_Type_ptr_ptr(__first: *const *const Type, __last: *const *const Type) -> isize {
    __distance_const_Type_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_const_i8_ptr(
    __first: __wrap_iter_const_i8_ptr,
    __last: __wrap_iter_const_i8_ptr,
) -> isize {
    __distance___wrap_iter_const_i8_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_const_string_ptr(
    __first: __wrap_iter_const_string_ptr,
    __last: __wrap_iter_const_string_ptr,
) -> isize {
    __distance___wrap_iter_const_string_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_ExternMacro_ptr_ptr(
    __first: __wrap_iter_ExternMacro_ptr_ptr,
    __last: __wrap_iter_ExternMacro_ptr_ptr,
) -> isize {
    __distance_0e69(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_const_Field_ptr(
    __first: __wrap_iter_const_Field_ptr,
    __last: __wrap_iter_const_Field_ptr,
) -> isize {
    __distance___wrap_iter_const_Field_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_const_Type_ptr_ptr(
    __first: __wrap_iter_const_Type_ptr_ptr,
    __last: __wrap_iter_const_Type_ptr_ptr,
) -> isize {
    __distance___wrap_iter_const_Type_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_Declaration_ptr_ptr(
    __first: __wrap_iter_Declaration_ptr_ptr,
    __last: __wrap_iter_Declaration_ptr_ptr,
) -> isize {
    __distance_fe03(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_Instruction_ptr(
    __first: __wrap_iter_Instruction_ptr,
    __last: __wrap_iter_Instruction_ptr,
) -> isize {
    __distance___wrap_iter_Instruction_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_TypeChecker_ptr(
    __first: __wrap_iter_TypeChecker_ptr,
    __last: __wrap_iter_TypeChecker_ptr,
) -> isize {
    __distance___wrap_iter_TypeChecker_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance___wrap_iter_VisitResult_ptr(
    __first: __wrap_iter_VisitResult_ptr,
    __last: __wrap_iter_VisitResult_ptr,
) -> isize {
    __distance___wrap_iter_VisitResult_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_JsonObject_ptr_ptr(
    __first: move_iterator_JsonObject_ptr_ptr,
    __last: move_iterator_JsonObject_ptr_ptr,
) -> isize {
    __distance_f444(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_Type_ptr_ptr(
    __first: move_iterator_Type_ptr_ptr,
    __last: move_iterator_Type_ptr_ptr,
) -> isize {
    __distance_move_iterator_Type_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_string_ptr_ptr(
    __first: move_iterator_string_ptr_ptr,
    __last: move_iterator_string_ptr_ptr,
) -> isize {
    __distance_move_iterator_string_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_string_ptr(
    __first: move_iterator_string_ptr,
    __last: move_iterator_string_ptr,
) -> isize {
    __distance_move_iterator_string_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_Block_ptr_ptr_ptr(
    __first: move_iterator_Block_ptr_ptr_ptr,
    __last: move_iterator_Block_ptr_ptr_ptr,
) -> isize {
    __distance_9ca3(__first, __last)
}

#[inline]
pub unsafe fn distance_move_iterator_Identifier_ptr_ptr(
    __first: move_iterator_Identifier_ptr_ptr,
    __last: move_iterator_Identifier_ptr_ptr,
) -> isize {
    __distance_32fe(__first, __last)
}

#[inline]
pub unsafe fn distance_ab68(
    __first: reverse_iterator___wrap_iter_string_ptr,
    __last: reverse_iterator___wrap_iter_string_ptr,
) -> isize {
    __distance_fa2e(__first, __last)
}

#[inline]
pub unsafe fn distance_const_Block_ptr_ptr(__first: *const *mut Block, __last: *const *mut Block) -> isize {
    __distance_const_Block_ptr_ptr_0(__first, __last)
}

#[inline]
pub unsafe fn distance_const_Declaration_ptr_ptr(
    __first: *const *mut Declaration,
    __last: *const *mut Declaration,
) -> isize {
    __distance_const_Declaration_ptr_ptr_0(__first, __last)
}

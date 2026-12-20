//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/destroy.h

use crate::lib::__memory::allocator::{allocator_pair_string_string, allocator_string};
use crate::lib::__memory::allocator_traits::{
    allocator_traits_allocator_pair_string_string, allocator_traits_allocator_string,
};
use crate::src::torque::ast::{
    Annotation, ClassFieldExpression, ConditionalAnnotation, EnumDescription, EnumDescription_Entry, LabelAndTypes,
};
use crate::src::torque::copies::lib::__iterator::reverse_iterator::{
    op_ne_0296, op_ne_066c, op_ne_1fc6, op_ne_2663, op_ne_5925, op_ne_78f9, op_ne_8332, op_ne_8be7,
    op_ne_Annotation_ptr_Annotation_ptr, op_ne_BitField_ptr_BitField_ptr, op_ne_Entry_ptr_Entry_ptr,
    op_ne_EnumEntry_ptr_EnumEntry_ptr, op_ne_Field_ptr_Field_ptr, op_ne_Instruction_ptr_Instruction_ptr,
    op_ne_JsonValue_ptr_JsonValue_ptr, op_ne_Parameter_ptr_Parameter_ptr, op_ne_ParseResult_ptr_ParseResult_ptr,
    op_ne_Signature_ptr_Signature_ptr, op_ne_TypeChecker_ptr_TypeChecker_ptr, op_ne_VisitResult_ptr_VisitResult_ptr,
    op_ne_aacd, op_ne_be7d, op_ne_db89, op_ne_string_ptr_string_ptr, reverse_iterator_Annotation_ptr,
    reverse_iterator_BitField_ptr, reverse_iterator_ClassFieldExpression_ptr,
    reverse_iterator_ConditionalAnnotation_ptr, reverse_iterator_Entry_ptr, reverse_iterator_EnumDescription_ptr,
    reverse_iterator_EnumEntry_ptr, reverse_iterator_Field_ptr, reverse_iterator_Instruction_ptr,
    reverse_iterator_JsonValue_ptr, reverse_iterator_KytheInlineMetadata_ptr, reverse_iterator_LabelAndTypes_ptr,
    reverse_iterator_LabelDeclaration_ptr, reverse_iterator_Parameter_ptr, reverse_iterator_ParseResult_ptr,
    reverse_iterator_Signature_ptr, reverse_iterator_TemplateParameter_ptr, reverse_iterator_TorqueMessage_ptr,
    reverse_iterator_TypeChecker_ptr, reverse_iterator_VisitResult_ptr, reverse_iterator_b9b8,
    reverse_iterator_pair_string_JsonValue_ptr, reverse_iterator_pair_string_string_ptr, reverse_iterator_string_ptr,
};
use crate::src::torque::copies::lib::__memory::allocator::{
    allocator_Annotation, allocator_BitField, allocator_ClassFieldExpression, allocator_ConditionalAnnotation,
    allocator_Entry, allocator_EnumDescription, allocator_EnumEntry, allocator_Field, allocator_Instruction,
    allocator_JsonValue, allocator_KytheInlineMetadata, allocator_LabelAndTypes, allocator_LabelDeclaration,
    allocator_Parameter, allocator_ParseResult, allocator_Signature, allocator_TemplateParameter,
    allocator_TorqueMessage, allocator_TypeChecker, allocator_VisitResult, allocator_pair_GenericCallable_ptr_string,
    allocator_pair_string_JsonValue,
};
use crate::src::torque::copies::lib::__memory::allocator_traits::{
    allocator_traits_182f, allocator_traits_allocator_Annotation, allocator_traits_allocator_BitField,
    allocator_traits_allocator_ClassFieldExpression, allocator_traits_allocator_ConditionalAnnotation,
    allocator_traits_allocator_Entry, allocator_traits_allocator_EnumDescription, allocator_traits_allocator_EnumEntry,
    allocator_traits_allocator_Field, allocator_traits_allocator_Instruction, allocator_traits_allocator_JsonValue,
    allocator_traits_allocator_KytheInlineMetadata, allocator_traits_allocator_LabelAndTypes,
    allocator_traits_allocator_LabelDeclaration, allocator_traits_allocator_Parameter,
    allocator_traits_allocator_ParseResult, allocator_traits_allocator_Signature,
    allocator_traits_allocator_TemplateParameter, allocator_traits_allocator_TorqueMessage,
    allocator_traits_allocator_TypeChecker, allocator_traits_allocator_VisitResult,
    allocator_traits_allocator_pair_string_JsonValue,
};
use crate::src::torque::copies::lib::__utility::pair::pair_string_JsonValue;
use crate::src::torque::cpp_builder::Function_Parameter;
use crate::src::torque::earley_parser::ParseResult;
use crate::src::torque::global_context::GlobalContext_KytheInlineMetadata;
use crate::src::torque::instructions::Instruction;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::types::{BitField, Field, LabelDeclaration, Signature, TypeChecker, VisitResult};
use crate::src::torque::utils::TorqueMessage;

// Destroy all elements in [__first, __last) from left to right using allocator destruction.
#[inline]
pub unsafe fn __allocator_destroy_c915(
    __alloc: *mut allocator_pair_string_string,
    mut __first: reverse_iterator_pair_string_string_ptr,
    __last: reverse_iterator_pair_string_string_ptr,
) {
    while op_ne_8be7(__first, __last) {
        allocator_traits_allocator_pair_string_string::__Cr_destroy_pair_string_string_0_allocator_pair_string_string_ref_pair_string_st_360b4(*__alloc, __first.op_deref());
        reverse_iterator_pair_string_string_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_74f2(
    __alloc: *mut allocator_pair_string_JsonValue,
    mut __first: *mut pair_string_JsonValue,
    __last: *mut pair_string_JsonValue,
) {
    while __first != __last {
        allocator_traits_allocator_pair_string_JsonValue::destroy_pair_string_JsonValue_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_4ae7(
    __alloc: *mut allocator_pair_string_JsonValue,
    mut __first: reverse_iterator_pair_string_JsonValue_ptr,
    __last: reverse_iterator_pair_string_JsonValue_ptr,
) {
    while op_ne_1fc6(__first, __last) {
        allocator_traits_allocator_pair_string_JsonValue::destroy_pair_string_JsonValue_0(*__alloc, __first.op_deref());
        reverse_iterator_pair_string_JsonValue_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_5fce(
    __alloc: *mut allocator_pair_GenericCallable_ptr_string,
    mut __first: reverse_iterator_b9b8,
    __last: reverse_iterator_b9b8,
) {
    while op_ne_db89(__first, __last) {
        allocator_traits_182f::destroy_b410(*__alloc, __first.op_deref());
        reverse_iterator_b9b8::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_string_ab01(
    __alloc: *mut allocator_string,
    mut __first: reverse_iterator_string_ptr,
    __last: reverse_iterator_string_ptr,
) {
    while op_ne_string_ptr_string_ptr(__first, __last) {
        allocator_traits_allocator_string::__Cr_destroy_string_0_allocator_string_ref_string_ptr_372_d37c8(
            *__alloc,
            __first.op_deref(),
        );
        reverse_iterator_string_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_2fc3(
    __alloc: *mut allocator_Annotation,
    mut __first: reverse_iterator_Annotation_ptr,
    __last: reverse_iterator_Annotation_ptr,
) {
    while op_ne_Annotation_ptr_Annotation_ptr(__first, __last) {
        allocator_traits_allocator_Annotation::destroy_Annotation_0(*__alloc, __first.op_deref());
        reverse_iterator_Annotation_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_e79e(
    __alloc: *mut allocator_Annotation,
    mut __first: *mut Annotation,
    __last: *mut Annotation,
) {
    while __first != __last {
        allocator_traits_allocator_Annotation::destroy_Annotation_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_d879(
    __alloc: *mut allocator_BitField,
    mut __first: reverse_iterator_BitField_ptr,
    __last: reverse_iterator_BitField_ptr,
) {
    while op_ne_BitField_ptr_BitField_ptr(__first, __last) {
        allocator_traits_allocator_BitField::destroy_BitField_0(*__alloc, __first.op_deref());
        reverse_iterator_BitField_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_5de6(
    __alloc: *mut allocator_BitField,
    mut __first: *mut BitField,
    __last: *mut BitField,
) {
    while __first != __last {
        allocator_traits_allocator_BitField::destroy_BitField_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_8785(
    __alloc: *mut allocator_ClassFieldExpression,
    mut __first: reverse_iterator_ClassFieldExpression_ptr,
    __last: reverse_iterator_ClassFieldExpression_ptr,
) {
    while op_ne_5925(__first, __last) {
        allocator_traits_allocator_ClassFieldExpression::destroy_ClassFieldExpression_0(*__alloc, __first.op_deref());
        reverse_iterator_ClassFieldExpression_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_209f(
    __alloc: *mut allocator_ClassFieldExpression,
    mut __first: *mut ClassFieldExpression,
    __last: *mut ClassFieldExpression,
) {
    while __first != __last {
        allocator_traits_allocator_ClassFieldExpression::destroy_ClassFieldExpression_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_f595(
    __alloc: *mut allocator_ConditionalAnnotation,
    mut __first: reverse_iterator_ConditionalAnnotation_ptr,
    __last: reverse_iterator_ConditionalAnnotation_ptr,
) {
    while op_ne_aacd(__first, __last) {
        allocator_traits_allocator_ConditionalAnnotation::destroy_ConditionalAnnotation_0(*__alloc, __first.op_deref());
        reverse_iterator_ConditionalAnnotation_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_2c69(
    __alloc: *mut allocator_ConditionalAnnotation,
    mut __first: *mut ConditionalAnnotation,
    __last: *mut ConditionalAnnotation,
) {
    while __first != __last {
        allocator_traits_allocator_ConditionalAnnotation::destroy_ConditionalAnnotation_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Entry_d839(
    __alloc: *mut allocator_Entry,
    mut __first: reverse_iterator_Entry_ptr,
    __last: reverse_iterator_Entry_ptr,
) {
    while op_ne_Entry_ptr_Entry_ptr(__first, __last) {
        allocator_traits_allocator_Entry::destroy_Entry_0(*__alloc, __first.op_deref());
        reverse_iterator_Entry_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Entry_08cf(
    __alloc: *mut allocator_Entry,
    mut __first: *mut EnumDescription_Entry,
    __last: *mut EnumDescription_Entry,
) {
    while __first != __last {
        allocator_traits_allocator_Entry::destroy_Entry_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_1a93(
    __alloc: *mut allocator_EnumDescription,
    mut __first: reverse_iterator_EnumDescription_ptr,
    __last: reverse_iterator_EnumDescription_ptr,
) {
    while op_ne_8332(__first, __last) {
        allocator_traits_allocator_EnumDescription::destroy_EnumDescription_0(*__alloc, __first.op_deref());
        reverse_iterator_EnumDescription_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_8ae8(
    __alloc: *mut allocator_EnumDescription,
    mut __first: *mut EnumDescription,
    __last: *mut EnumDescription,
) {
    while __first != __last {
        allocator_traits_allocator_EnumDescription::destroy_EnumDescription_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_71d5(
    __alloc: *mut allocator_EnumEntry,
    mut __first: reverse_iterator_EnumEntry_ptr,
    __last: reverse_iterator_EnumEntry_ptr,
) {
    while op_ne_EnumEntry_ptr_EnumEntry_ptr(__first, __last) {
        allocator_traits_allocator_EnumEntry::destroy_EnumEntry_0(*__alloc, __first.op_deref());
        reverse_iterator_EnumEntry_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_27f6(
    __alloc: *mut allocator_EnumEntry,
    mut __first: *mut EnumEntry,
    __last: *mut EnumEntry,
) {
    while __first != __last {
        allocator_traits_allocator_EnumEntry::destroy_EnumEntry_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Field_eece(
    __alloc: *mut allocator_Field,
    mut __first: reverse_iterator_Field_ptr,
    __last: reverse_iterator_Field_ptr,
) {
    while op_ne_Field_ptr_Field_ptr(__first, __last) {
        allocator_traits_allocator_Field::destroy_Field_0(*__alloc, __first.op_deref());
        reverse_iterator_Field_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Field_9fff(
    __alloc: *mut allocator_Field,
    mut __first: *mut Field,
    __last: *mut Field,
) {
    while __first != __last {
        allocator_traits_allocator_Field::destroy_Field_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_36f9(
    __alloc: *mut allocator_KytheInlineMetadata,
    mut __first: reverse_iterator_KytheInlineMetadata_ptr,
    __last: reverse_iterator_KytheInlineMetadata_ptr,
) {
    while op_ne_be7d(__first, __last) {
        allocator_traits_allocator_KytheInlineMetadata::destroy_KytheInlineMetadata_0(*__alloc, __first.op_deref());
        reverse_iterator_KytheInlineMetadata_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_729f(
    __alloc: *mut allocator_KytheInlineMetadata,
    mut __first: *mut GlobalContext_KytheInlineMetadata,
    __last: *mut GlobalContext_KytheInlineMetadata,
) {
    while __first != __last {
        allocator_traits_allocator_KytheInlineMetadata::destroy_KytheInlineMetadata_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_2edf(
    __alloc: *mut allocator_Instruction,
    mut __first: reverse_iterator_Instruction_ptr,
    __last: reverse_iterator_Instruction_ptr,
) {
    while op_ne_Instruction_ptr_Instruction_ptr(__first, __last) {
        allocator_traits_allocator_Instruction::destroy_Instruction_0(*__alloc, __first.op_deref());
        reverse_iterator_Instruction_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_ffe9(
    __alloc: *mut allocator_Instruction,
    mut __first: *mut Instruction,
    __last: *mut Instruction,
) {
    while __first != __last {
        allocator_traits_allocator_Instruction::destroy_Instruction_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_f789(
    __alloc: *mut allocator_LabelAndTypes,
    mut __first: reverse_iterator_LabelAndTypes_ptr,
    __last: reverse_iterator_LabelAndTypes_ptr,
) {
    while op_ne_0296(__first, __last) {
        allocator_traits_allocator_LabelAndTypes::destroy_LabelAndTypes_0(*__alloc, __first.op_deref());
        reverse_iterator_LabelAndTypes_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_4542(
    __alloc: *mut allocator_LabelAndTypes,
    mut __first: *mut LabelAndTypes,
    __last: *mut LabelAndTypes,
) {
    while __first != __last {
        allocator_traits_allocator_LabelAndTypes::destroy_LabelAndTypes_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_a459(
    __alloc: *mut allocator_LabelDeclaration,
    mut __first: reverse_iterator_LabelDeclaration_ptr,
    __last: reverse_iterator_LabelDeclaration_ptr,
) {
    while op_ne_066c(__first, __last) {
        allocator_traits_allocator_LabelDeclaration::destroy_LabelDeclaration_0(*__alloc, __first.op_deref());
        reverse_iterator_LabelDeclaration_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_8266(
    __alloc: *mut allocator_LabelDeclaration,
    mut __first: *mut LabelDeclaration,
    __last: *mut LabelDeclaration,
) {
    while __first != __last {
        allocator_traits_allocator_LabelDeclaration::destroy_LabelDeclaration_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_c393(
    __alloc: *mut allocator_ParseResult,
    mut __first: reverse_iterator_ParseResult_ptr,
    __last: reverse_iterator_ParseResult_ptr,
) {
    while op_ne_ParseResult_ptr_ParseResult_ptr(__first, __last) {
        allocator_traits_allocator_ParseResult::destroy_ParseResult_0(*__alloc, __first.op_deref());
        reverse_iterator_ParseResult_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_c6fa(
    __alloc: *mut allocator_ParseResult,
    mut __first: *mut ParseResult,
    __last: *mut ParseResult,
) {
    while __first != __last {
        allocator_traits_allocator_ParseResult::destroy_ParseResult_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_8737(
    __alloc: *mut allocator_Signature,
    mut __first: reverse_iterator_Signature_ptr,
    __last: reverse_iterator_Signature_ptr,
) {
    while op_ne_Signature_ptr_Signature_ptr(__first, __last) {
        allocator_traits_allocator_Signature::destroy_Signature_0(*__alloc, __first.op_deref());
        reverse_iterator_Signature_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_86f9(
    __alloc: *mut allocator_Signature,
    mut __first: *mut Signature,
    __last: *mut Signature,
) {
    while __first != __last {
        allocator_traits_allocator_Signature::destroy_Signature_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_52e1(
    __alloc: *mut allocator_TorqueMessage,
    mut __first: reverse_iterator_TorqueMessage_ptr,
    __last: reverse_iterator_TorqueMessage_ptr,
) {
    while op_ne_2663(__first, __last) {
        allocator_traits_allocator_TorqueMessage::__Cr_destroy_TorqueMessage_0_allocator_TorqueMessage_ref_TorqueMessage_ptr_3_a48e4(*__alloc, __first.op_deref());
        reverse_iterator_TorqueMessage_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_4497(
    __alloc: *mut allocator_TorqueMessage,
    mut __first: *mut TorqueMessage,
    __last: *mut TorqueMessage,
) {
    while __first != __last {
        allocator_traits_allocator_TorqueMessage::__Cr_destroy_TorqueMessage_0_allocator_TorqueMessage_ref_TorqueMessage_ptr_3_a48e4(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_84d2(
    __alloc: *mut allocator_TypeChecker,
    mut __first: reverse_iterator_TypeChecker_ptr,
    __last: reverse_iterator_TypeChecker_ptr,
) {
    while op_ne_TypeChecker_ptr_TypeChecker_ptr(__first, __last) {
        allocator_traits_allocator_TypeChecker::destroy_TypeChecker_0(*__alloc, __first.op_deref());
        reverse_iterator_TypeChecker_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_d98c(
    __alloc: *mut allocator_TypeChecker,
    mut __first: *mut TypeChecker,
    __last: *mut TypeChecker,
) {
    while __first != __last {
        allocator_traits_allocator_TypeChecker::destroy_TypeChecker_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_9296(
    __alloc: *mut allocator_VisitResult,
    mut __first: reverse_iterator_VisitResult_ptr,
    __last: reverse_iterator_VisitResult_ptr,
) {
    while op_ne_VisitResult_ptr_VisitResult_ptr(__first, __last) {
        allocator_traits_allocator_VisitResult::destroy_VisitResult_0(*__alloc, __first.op_deref());
        reverse_iterator_VisitResult_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_a9cb(
    __alloc: *mut allocator_VisitResult,
    mut __first: *mut VisitResult,
    __last: *mut VisitResult,
) {
    while __first != __last {
        allocator_traits_allocator_VisitResult::destroy_VisitResult_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_d8f0(
    __alloc: *mut allocator_Parameter,
    mut __first: reverse_iterator_Parameter_ptr,
    __last: reverse_iterator_Parameter_ptr,
) {
    while op_ne_Parameter_ptr_Parameter_ptr(__first, __last) {
        allocator_traits_allocator_Parameter::destroy_Parameter_0(*__alloc, __first.op_deref());
        reverse_iterator_Parameter_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_dcc8(
    __alloc: *mut allocator_Parameter,
    mut __first: *mut Function_Parameter,
    __last: *mut Function_Parameter,
) {
    while __first != __last {
        allocator_traits_allocator_Parameter::destroy_Parameter_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_50f4(
    __alloc: *mut allocator_TemplateParameter,
    mut __first: reverse_iterator_TemplateParameter_ptr,
    __last: reverse_iterator_TemplateParameter_ptr,
) {
    while op_ne_78f9(__first, __last) {
        allocator_traits_allocator_TemplateParameter::destroy_TemplateParameter_0(*__alloc, __first.op_deref());
        reverse_iterator_TemplateParameter_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_890a(
    __alloc: *mut allocator_JsonValue,
    mut __first: reverse_iterator_JsonValue_ptr,
    __last: reverse_iterator_JsonValue_ptr,
) {
    while op_ne_JsonValue_ptr_JsonValue_ptr(__first, __last) {
        allocator_traits_allocator_JsonValue::destroy_JsonValue_0(*__alloc, __first.op_deref());
        reverse_iterator_JsonValue_ptr::op_inc(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_95b4(
    __alloc: *mut allocator_JsonValue,
    mut __first: *mut JsonValue,
    __last: *mut JsonValue,
) {
    while __first != __last {
        allocator_traits_allocator_JsonValue::destroy_JsonValue_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

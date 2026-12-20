//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__memory/destroy.h

use crate::lib::__iterator::reverse_iterator::{__Cr_op_ne_T_T_222_178e3, reverse_iterator};
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_allocator_string};
use crate::lib::__utility::pair::{
    pair_GenericCallable_ptr_string, pair_const_string_JsonValue, pair_const_string_const_string,
};
use crate::lib::string::basic_string;
use crate::src::torque::ast::{
    Annotation, ClassFieldExpression, ConditionalAnnotation, EnumDescription, EnumDescription_Entry, LabelAndTypes,
};
use crate::src::torque::cpp_builder::{Function_Parameter, TemplateParameter};
use crate::src::torque::declarable::GenericCallable;
use crate::src::torque::earley_parser::ParseResult;
use crate::src::torque::global_context::GlobalContext_KytheInlineMetadata;
use crate::src::torque::instructions::Instruction;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::types::{BitField, Field, LabelDeclaration, Signature, TypeChecker, VisitResult};
use crate::src::torque::utils::TorqueMessage;

/// Destroy all elements in [__first, __last) from left to right using allocator destruction.
#[inline]
pub unsafe fn __allocator_destroy_c915(
    __alloc: *mut allocator<pair_const_string_const_string>,
    mut __first: reverse_iterator<*mut pair_const_string_const_string>,
    __last: reverse_iterator<*mut pair_const_string_const_string>,
) {
    while __Cr_op_ne_T_T_222_178e3::<pair_const_string_const_string>(__first, __last) {
        allocator_traits::<allocator<pair_const_string_const_string>>::__Cr_destroy_T_T_372_41fd7(
            *__alloc,
            __first.__Cr_op_deref_const_71233(),
        );
        reverse_iterator::<*mut pair_const_string_const_string>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_74f2(
    __alloc: *mut allocator<pair_const_string_JsonValue>,
    mut __first: *mut pair_const_string_JsonValue,
    __last: *mut pair_const_string_JsonValue,
) {
    while __first != __last {
        allocator_traits::<allocator<pair_const_string_JsonValue>>::__Cr_destroy_T_T_372_29a8d(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_4ae7(
    __alloc: *mut allocator<pair_const_string_JsonValue>,
    mut __first: reverse_iterator<*mut pair_const_string_JsonValue>,
    __last: reverse_iterator<*mut pair_const_string_JsonValue>,
) {
    while __Cr_op_ne_T_T_222_178e3::<pair_const_string_JsonValue>(__first, __last) {
        allocator_traits::<allocator<pair_const_string_JsonValue>>::__Cr_destroy_T_T_372_29a8d(
            *__alloc,
            __first.__Cr_op_deref_const_71233(),
        );
        reverse_iterator::<*mut pair_const_string_JsonValue>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_5fce(
    __alloc: *mut allocator<pair_GenericCallable_ptr_string>,
    mut __first: reverse_iterator<*mut pair_GenericCallable_ptr_string>,
    __last: reverse_iterator<*mut pair_GenericCallable_ptr_string>,
) {
    while __Cr_op_ne_T_T_222_178e3::<pair_GenericCallable_ptr_string>(__first, __last) {
        allocator_traits::<allocator<pair_GenericCallable_ptr_string>>::__Cr_destroy_T_T_372_477a5::<
            *mut GenericCallable,
        >(*__alloc, __first.__Cr_op_deref_const_71233());
        reverse_iterator::<*mut pair_GenericCallable_ptr_string>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_string_ab01(
    __alloc: *mut allocator<basic_string<i8>>,
    mut __first: reverse_iterator<*mut basic_string<i8>>,
    __last: reverse_iterator<*mut basic_string<i8>>,
) {
    while __Cr_op_ne_T_T_222_178e3::<basic_string<i8>>(__first, __last) {
        allocator_traits_allocator_string::destroy_string_ptr(*__alloc, __first.__Cr_op_deref_const_71233());
        reverse_iterator::<*mut basic_string<i8>>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_2fc3(
    __alloc: *mut allocator<Annotation>,
    mut __first: reverse_iterator<*mut Annotation>,
    __last: reverse_iterator<*mut Annotation>,
) {
    while __Cr_op_ne_T_T_222_178e3::<Annotation>(__first, __last) {
        allocator_traits::<allocator<Annotation>>::destroy_Annotation_0(*__alloc, __first.__Cr_op_deref_const_71233());
        reverse_iterator::<*mut Annotation>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_e79e(
    __alloc: *mut allocator<Annotation>,
    mut __first: *mut Annotation,
    __last: *mut Annotation,
) {
    while __first != __last {
        allocator_traits::<allocator<Annotation>>::destroy_Annotation_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_d879(
    __alloc: *mut allocator<BitField>,
    mut __first: reverse_iterator<*mut BitField>,
    __last: reverse_iterator<*mut BitField>,
) {
    while __Cr_op_ne_T_T_222_178e3::<BitField>(__first, __last) {
        allocator_traits::<allocator<BitField>>::destroy_BitField_0(*__alloc, __first.__Cr_op_deref_const_71233());
        reverse_iterator::<*mut BitField>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_5de6(
    __alloc: *mut allocator<BitField>,
    mut __first: *mut BitField,
    __last: *mut BitField,
) {
    while __first != __last {
        allocator_traits::<allocator<BitField>>::destroy_BitField_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_8785(
    __alloc: *mut allocator<ClassFieldExpression>,
    mut __first: reverse_iterator<*mut ClassFieldExpression>,
    __last: reverse_iterator<*mut ClassFieldExpression>,
) {
    while __Cr_op_ne_T_T_222_178e3::<ClassFieldExpression>(__first, __last) {
        allocator_traits::<allocator<ClassFieldExpression>>::destroy_ClassFieldExpression_0(
            *__alloc,
            __first.__Cr_op_deref_const_71233(),
        );
        reverse_iterator::<*mut ClassFieldExpression>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_209f(
    __alloc: *mut allocator<ClassFieldExpression>,
    mut __first: *mut ClassFieldExpression,
    __last: *mut ClassFieldExpression,
) {
    while __first != __last {
        allocator_traits::<allocator<ClassFieldExpression>>::destroy_ClassFieldExpression_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_f595(
    __alloc: *mut allocator<ConditionalAnnotation>,
    mut __first: reverse_iterator<*mut ConditionalAnnotation>,
    __last: reverse_iterator<*mut ConditionalAnnotation>,
) {
    while __Cr_op_ne_T_T_222_178e3::<ConditionalAnnotation>(__first, __last) {
        allocator_traits::<allocator<ConditionalAnnotation>>::destroy_ConditionalAnnotation_0(
            *__alloc,
            __first.__Cr_op_deref_const_71233(),
        );
        reverse_iterator::<*mut ConditionalAnnotation>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_2c69(
    __alloc: *mut allocator<ConditionalAnnotation>,
    mut __first: *mut ConditionalAnnotation,
    __last: *mut ConditionalAnnotation,
) {
    while __first != __last {
        allocator_traits::<allocator<ConditionalAnnotation>>::destroy_ConditionalAnnotation_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Entry_d839(
    __alloc: *mut allocator<EnumDescription_Entry>,
    mut __first: reverse_iterator<*mut EnumDescription_Entry>,
    __last: reverse_iterator<*mut EnumDescription_Entry>,
) {
    while __Cr_op_ne_T_T_222_178e3::<EnumDescription_Entry>(__first, __last) {
        allocator_traits::<allocator<EnumDescription_Entry>>::__Cr_destroy_Entry_0_allocator_Entry_ref_Entry_ptr_372_13c71(*__alloc, __first.__Cr_op_deref_const_71233());
        reverse_iterator::<*mut EnumDescription_Entry>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Entry_08cf(
    __alloc: *mut allocator<EnumDescription_Entry>,
    mut __first: *mut EnumDescription_Entry,
    __last: *mut EnumDescription_Entry,
) {
    while __first != __last {
        allocator_traits::<allocator<EnumDescription_Entry>>::__Cr_destroy_Entry_0_allocator_Entry_ref_Entry_ptr_372_13c71(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_1a93(
    __alloc: *mut allocator<EnumDescription>,
    mut __first: reverse_iterator<*mut EnumDescription>,
    __last: reverse_iterator<*mut EnumDescription>,
) {
    while __Cr_op_ne_T_T_222_178e3::<EnumDescription>(__first, __last) {
        allocator_traits::<allocator<EnumDescription>>::destroy_EnumDescription_0(
            *__alloc,
            __first.__Cr_op_deref_const_71233(),
        );
        reverse_iterator::<*mut EnumDescription>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_8ae8(
    __alloc: *mut allocator<EnumDescription>,
    mut __first: *mut EnumDescription,
    __last: *mut EnumDescription,
) {
    while __first != __last {
        allocator_traits::<allocator<EnumDescription>>::destroy_EnumDescription_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_71d5(
    __alloc: *mut allocator<EnumEntry>,
    mut __first: reverse_iterator<*mut EnumEntry>,
    __last: reverse_iterator<*mut EnumEntry>,
) {
    while __Cr_op_ne_T_T_222_178e3::<EnumEntry>(__first, __last) {
        allocator_traits::<allocator<EnumEntry>>::destroy_EnumEntry_0(*__alloc, __first.__Cr_op_deref_const_71233());
        reverse_iterator::<*mut EnumEntry>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_27f6(
    __alloc: *mut allocator<EnumEntry>,
    mut __first: *mut EnumEntry,
    __last: *mut EnumEntry,
) {
    while __first != __last {
        allocator_traits::<allocator<EnumEntry>>::destroy_EnumEntry_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Field_eece(
    __alloc: *mut allocator<Field>,
    mut __first: reverse_iterator<*mut Field>,
    __last: reverse_iterator<*mut Field>,
) {
    while __Cr_op_ne_T_T_222_178e3::<Field>(__first, __last) {
        allocator_traits::<allocator<Field>>::destroy_Field_0(*__alloc, __first.__Cr_op_deref_const_71233());
        reverse_iterator::<*mut Field>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_allocator_Field_9fff(
    __alloc: *mut allocator<Field>,
    mut __first: *mut Field,
    __last: *mut Field,
) {
    while __first != __last {
        allocator_traits::<allocator<Field>>::destroy_Field_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_36f9(
    __alloc: *mut allocator<GlobalContext_KytheInlineMetadata>,
    mut __first: reverse_iterator<*mut GlobalContext_KytheInlineMetadata>,
    __last: reverse_iterator<*mut GlobalContext_KytheInlineMetadata>,
) {
    while __Cr_op_ne_T_T_222_178e3::<GlobalContext_KytheInlineMetadata>(__first, __last) {
        allocator_traits::<allocator<GlobalContext_KytheInlineMetadata>>::destroy_KytheInlineMetadata_0(
            *__alloc,
            __first.__Cr_op_deref_const_71233(),
        );
        reverse_iterator::<*mut GlobalContext_KytheInlineMetadata>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_729f(
    __alloc: *mut allocator<GlobalContext_KytheInlineMetadata>,
    mut __first: *mut GlobalContext_KytheInlineMetadata,
    __last: *mut GlobalContext_KytheInlineMetadata,
) {
    while __first != __last {
        allocator_traits::<allocator<GlobalContext_KytheInlineMetadata>>::destroy_KytheInlineMetadata_0(
            *__alloc, __first,
        );
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_2edf(
    __alloc: *mut allocator<Instruction>,
    mut __first: reverse_iterator<*mut Instruction>,
    __last: reverse_iterator<*mut Instruction>,
) {
    while __Cr_op_ne_T_T_222_178e3::<Instruction>(__first, __last) {
        allocator_traits::<allocator<Instruction>>::destroy_Instruction_0(
            *__alloc,
            __first.__Cr_op_deref_const_71233(),
        );
        reverse_iterator::<*mut Instruction>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_ffe9(
    __alloc: *mut allocator<Instruction>,
    mut __first: *mut Instruction,
    __last: *mut Instruction,
) {
    while __first != __last {
        allocator_traits::<allocator<Instruction>>::destroy_Instruction_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_f789(
    __alloc: *mut allocator<LabelAndTypes>,
    mut __first: reverse_iterator<*mut LabelAndTypes>,
    __last: reverse_iterator<*mut LabelAndTypes>,
) {
    while __Cr_op_ne_T_T_222_178e3::<LabelAndTypes>(__first, __last) {
        allocator_traits::<allocator<LabelAndTypes>>::destroy_LabelAndTypes_0(
            *__alloc,
            __first.__Cr_op_deref_const_71233(),
        );
        reverse_iterator::<*mut LabelAndTypes>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_4542(
    __alloc: *mut allocator<LabelAndTypes>,
    mut __first: *mut LabelAndTypes,
    __last: *mut LabelAndTypes,
) {
    while __first != __last {
        allocator_traits::<allocator<LabelAndTypes>>::destroy_LabelAndTypes_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_a459(
    __alloc: *mut allocator<LabelDeclaration>,
    mut __first: reverse_iterator<*mut LabelDeclaration>,
    __last: reverse_iterator<*mut LabelDeclaration>,
) {
    while __Cr_op_ne_T_T_222_178e3::<LabelDeclaration>(__first, __last) {
        allocator_traits::<allocator<LabelDeclaration>>::destroy_LabelDeclaration_0(
            *__alloc,
            __first.__Cr_op_deref_const_71233(),
        );
        reverse_iterator::<*mut LabelDeclaration>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_8266(
    __alloc: *mut allocator<LabelDeclaration>,
    mut __first: *mut LabelDeclaration,
    __last: *mut LabelDeclaration,
) {
    while __first != __last {
        allocator_traits::<allocator<LabelDeclaration>>::destroy_LabelDeclaration_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_c393(
    __alloc: *mut allocator<ParseResult>,
    mut __first: reverse_iterator<*mut ParseResult>,
    __last: reverse_iterator<*mut ParseResult>,
) {
    while __Cr_op_ne_T_T_222_178e3::<ParseResult>(__first, __last) {
        allocator_traits::<allocator<ParseResult>>::destroy_ParseResult_0(
            *__alloc,
            __first.__Cr_op_deref_const_71233(),
        );
        reverse_iterator::<*mut ParseResult>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_c6fa(
    __alloc: *mut allocator<ParseResult>,
    mut __first: *mut ParseResult,
    __last: *mut ParseResult,
) {
    while __first != __last {
        allocator_traits::<allocator<ParseResult>>::destroy_ParseResult_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_8737(
    __alloc: *mut allocator<Signature>,
    mut __first: reverse_iterator<*mut Signature>,
    __last: reverse_iterator<*mut Signature>,
) {
    while __Cr_op_ne_T_T_222_178e3::<Signature>(__first, __last) {
        allocator_traits::<allocator<Signature>>::destroy_Signature_0(*__alloc, __first.__Cr_op_deref_const_71233());
        reverse_iterator::<*mut Signature>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_86f9(
    __alloc: *mut allocator<Signature>,
    mut __first: *mut Signature,
    __last: *mut Signature,
) {
    while __first != __last {
        allocator_traits::<allocator<Signature>>::destroy_Signature_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_52e1(
    __alloc: *mut allocator<TorqueMessage>,
    mut __first: reverse_iterator<*mut TorqueMessage>,
    __last: reverse_iterator<*mut TorqueMessage>,
) {
    while __Cr_op_ne_T_T_222_178e3::<TorqueMessage>(__first, __last) {
        allocator_traits::<allocator<TorqueMessage>>::destroy_allocator_TorqueMessage_ref(
            *__alloc,
            __first.__Cr_op_deref_const_71233(),
        );
        reverse_iterator::<*mut TorqueMessage>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_4497(
    __alloc: *mut allocator<TorqueMessage>,
    mut __first: *mut TorqueMessage,
    __last: *mut TorqueMessage,
) {
    while __first != __last {
        allocator_traits::<allocator<TorqueMessage>>::destroy_allocator_TorqueMessage_ref(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_84d2(
    __alloc: *mut allocator<TypeChecker>,
    mut __first: reverse_iterator<*mut TypeChecker>,
    __last: reverse_iterator<*mut TypeChecker>,
) {
    while __Cr_op_ne_T_T_222_178e3::<TypeChecker>(__first, __last) {
        allocator_traits::<allocator<TypeChecker>>::destroy_TypeChecker_0(
            *__alloc,
            __first.__Cr_op_deref_const_71233(),
        );
        reverse_iterator::<*mut TypeChecker>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_d98c(
    __alloc: *mut allocator<TypeChecker>,
    mut __first: *mut TypeChecker,
    __last: *mut TypeChecker,
) {
    while __first != __last {
        allocator_traits::<allocator<TypeChecker>>::destroy_TypeChecker_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_9296(
    __alloc: *mut allocator<VisitResult>,
    mut __first: reverse_iterator<*mut VisitResult>,
    __last: reverse_iterator<*mut VisitResult>,
) {
    while __Cr_op_ne_T_T_222_178e3::<VisitResult>(__first, __last) {
        allocator_traits::<allocator<VisitResult>>::destroy_VisitResult_0(
            *__alloc,
            __first.__Cr_op_deref_const_71233(),
        );
        reverse_iterator::<*mut VisitResult>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_a9cb(
    __alloc: *mut allocator<VisitResult>,
    mut __first: *mut VisitResult,
    __last: *mut VisitResult,
) {
    while __first != __last {
        allocator_traits::<allocator<VisitResult>>::destroy_VisitResult_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_d8f0(
    __alloc: *mut allocator<Function_Parameter>,
    mut __first: reverse_iterator<*mut Function_Parameter>,
    __last: reverse_iterator<*mut Function_Parameter>,
) {
    while __Cr_op_ne_T_T_222_178e3::<Function_Parameter>(__first, __last) {
        allocator_traits::<allocator<Function_Parameter>>::destroy_Parameter_0(
            *__alloc,
            __first.__Cr_op_deref_const_71233(),
        );
        reverse_iterator::<*mut Function_Parameter>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_dcc8(
    __alloc: *mut allocator<Function_Parameter>,
    mut __first: *mut Function_Parameter,
    __last: *mut Function_Parameter,
) {
    while __first != __last {
        allocator_traits::<allocator<Function_Parameter>>::destroy_Parameter_0(*__alloc, __first);
        __first = __first.add(1);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_50f4(
    __alloc: *mut allocator<TemplateParameter>,
    mut __first: reverse_iterator<*mut TemplateParameter>,
    __last: reverse_iterator<*mut TemplateParameter>,
) {
    while __Cr_op_ne_T_T_222_178e3::<TemplateParameter>(__first, __last) {
        allocator_traits::<allocator<TemplateParameter>>::destroy_TemplateParameter_0(
            *__alloc,
            __first.__Cr_op_deref_const_71233(),
        );
        reverse_iterator::<*mut TemplateParameter>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_890a(
    __alloc: *mut allocator<JsonValue>,
    mut __first: reverse_iterator<*mut JsonValue>,
    __last: reverse_iterator<*mut JsonValue>,
) {
    while __Cr_op_ne_T_T_222_178e3::<JsonValue>(__first, __last) {
        allocator_traits::<allocator<JsonValue>>::__Cr_destroy_JsonValue_0_allocator_JsonValue_ref_JsonValue_ptr_372_24eee(*__alloc, __first.__Cr_op_deref_const_71233());
        reverse_iterator::<*mut JsonValue>::__Cr_op_inc_a5871(&raw mut __first);
    }
}

#[inline]
pub unsafe fn __allocator_destroy_95b4(
    __alloc: *mut allocator<JsonValue>,
    mut __first: *mut JsonValue,
    __last: *mut JsonValue,
) {
    while __first != __last {
        allocator_traits::<allocator<JsonValue>>::__Cr_destroy_JsonValue_0_allocator_JsonValue_ref_JsonValue_ptr_372_24eee(*__alloc, __first);
        __first = __first.add(1);
    }
}

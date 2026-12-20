//===----------------------------------------------------------------------===//
//
// Part of the LLVM Project, under the Apache License v2.0 with LLVM Exceptions.
// See https://llvm.org/LICENSE.txt for license information.
// SPDX-License-Identifier: Apache-2.0 WITH LLVM-exception
//
//===----------------------------------------------------------------------===//
//
// From third_party/libc++/src/include/__vector/vector.h

use crate::imports::__libcpp_verbose_abort_87ddb;
use crate::lib::__algorithm::move_::__Cr_move__T_T_T_118_f980f;
use crate::lib::__compare::ordering::{_CmpUnspecifiedParam, __Cr_op_le_strong_ordering__CmpUnspecifiedParam_c58cf};
use crate::lib::__iterator::distance::{__Cr_distance_T_T_73_8171f, __Cr_distance_T_T_73_c1179, __Cr_distance_T_T_73_d2a2d};
use crate::lib::__iterator::next::{__Cr_next_T_isize_28_0b063, __Cr_next_T_isize_28_989f9};
use crate::lib::__iterator::reverse_iterator::reverse_iterator___wrap_iter_string_ptr;
use crate::lib::__iterator::wrap_iter::{
    __Cr_op_cmp_T_T_200_6820b, __Cr_op_eq_T_T_1f82b, __Cr_op_sub_T_T_218_d2053, __Cr_op_sub_T_T_218_e6543, __wrap_iter,
    op_eq_194,
};
use crate::lib::__memory::allocator::{allocator, allocator_6962};
use crate::lib::__memory::allocator_traits::{allocator_traits, allocator_traits_allocator_string, allocator_traits_d24b};
use crate::lib::__memory::temp_value::__temp_value;
use crate::lib::__memory::unique_ptr::{
    unique_ptr_AggregateType, unique_ptr_AstNode, unique_ptr_Binding_LocalLabel, unique_ptr_Binding_LocalValue,
    unique_ptr_BitFieldStructType, unique_ptr_Declarable, unique_ptr_InstanceTypeTree, unique_ptr_Namespace,
    unique_ptr_Rule, unique_ptr_Symbol, unique_ptr_Type,
};
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::lib::__split_buffer::{
    __Cr___split_buffer_03b59, __Cr___split_buffer_size_layout_1fc79, __Cr___split_buffer_size_layout_7ae8_f7ae8,
    __Cr___split_buffer_size_layout_7fc1_07fc1, __split_buffer_c685, __split_buffer_size_layout_0254,
    __split_buffer_size_layout_05c1, __split_buffer_size_layout_1150, __split_buffer_size_layout_2232,
    __split_buffer_size_layout_2ffe, __split_buffer_size_layout_3f83, __split_buffer_size_layout_47fb,
    __split_buffer_size_layout_5661, __split_buffer_size_layout_56bd, __split_buffer_size_layout_5929,
    __split_buffer_size_layout_5ad0, __split_buffer_size_layout_5f2e, __split_buffer_size_layout_6238,
    __split_buffer_size_layout_662f, __split_buffer_size_layout_7aaa, __split_buffer_size_layout_97b6,
    __split_buffer_size_layout_a00d, __split_buffer_size_layout_a64d, __split_buffer_size_layout_b980,
    __split_buffer_size_layout_ce14, __split_buffer_size_layout_d14c, __split_buffer_size_layout_f3d5,
    __split_buffer_size_layout_fe78, __split_buffer_usize_3b9e,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__type_traits::integral_constant::integral_constant;
use crate::lib::__utility::exception_guard::{__Cr___make_exception_guard_T_135_f6fbb, __exception_guard_exceptions};
use crate::lib::__utility::pair::{
    pair, pair_GenericCallable_ptr_string, pair_const_string_JsonValue, pair_const_string_const_string,
};
use crate::lib::__vector::layout::{
    __Cr___vector_layout_Block_ptr_allocator_Block_ptr_14d1d, __Cr___vector_layout_Entry_allocator_Entry_db9b2,
    __Cr___vector_layout_JsonValue_allocator_JsonValue_4297e, __vector_layout_0051, __vector_layout_1780,
    __vector_layout_251d, __vector_layout_3114, __vector_layout_3c0c, __vector_layout_3f6a, __vector_layout_5157,
    __vector_layout_52c1, __vector_layout_7e5b, __vector_layout_9387, __vector_layout_Annotation_allocator_Annotation,
    __vector_layout_BitField_allocator_BitField, __vector_layout_Declaration_ptr_888a,
    __vector_layout_EnumDescription_4920, __vector_layout_EnumEntry_allocator_EnumEntry,
    __vector_layout_Field_allocator_Field, __vector_layout_Instruction_cd50, __vector_layout_JsType_allocator_JsType,
    __vector_layout_LabelAndTypes_b7e7, __vector_layout_LabelDeclaration_7336,
    __vector_layout_Parameter_allocator_Parameter, __vector_layout_ParseResult_6e89,
    __vector_layout_Signature_allocator_Signature, __vector_layout_SourcePosition_f78b,
    __vector_layout_TorqueMessage_b263, __vector_layout_TypeChecker_8518, __vector_layout_VisitResult_736a,
    __vector_layout_a736, __vector_layout_a7c9, __vector_layout_a871, __vector_layout_abed, __vector_layout_aea8,
    __vector_layout_af7d, __vector_layout_cee8, __vector_layout_cefe, __vector_layout_const_Type_ptr_081d,
    __vector_layout_dc1c, __vector_layout_e20e, __vector_layout_f4ac, __vector_layout_ff80,
    __vector_layout_string_allocator_string, __vector_layout_unique_ptr_Rule_f1fb,
    __vector_layout_unique_ptr_Type_a47b, __vector_layout_vector_string_789a,
};
use crate::lib::__vector::vector::{
    GenericParameters, GenericParameters__ConstructTransaction, JsonArray, JsonArray___destroy_vector,
    LabelAndTypesVector, LabelAndTypesVector___destroy_vector, LabelDeclarationVector,
    LabelDeclarationVector__ConstructTransaction, LabelDeclarationVector___destroy_vector, __Cr_vector_Block_ptr_27b0a,
    __Cr_vector_Entry_27391, __Cr_vector_Entry___destroy_vector_25e97, __Cr_vector_Expression_ptr_8aae8,
    __Cr_vector_Expression_ptr__ConstructTransaction_d8fee, __Cr_vector_Identifier_ptr_91199,
    __Cr_vector_Statement_ptr_8e4f4, __Cr_vector_Statement_ptr__ConstructTransaction_5645e,
    __Cr_vector_pair_string_JsonValue_37168, __Cr_vector_pair_string_JsonValue___destroy_vector_8ace1,
    vector_Annotation, vector_Annotation___destroy_vector, vector_Binding_LocalLabel_ptr,
    vector_Binding_LocalLabel_ptr__ConstructTransaction, vector_BitField, vector_BitFieldDeclaration,
    vector_BitField___destroy_vector, vector_Block_ptr__ConstructTransaction, vector_Builtin_ptr,
    vector_ClassFieldExpression, vector_ClassFieldExpression__ConstructTransaction,
    vector_ClassFieldExpression___destroy_vector, vector_ConditionalAnnotation,
    vector_ConditionalAnnotation__ConstructTransaction, vector_ConditionalAnnotation___destroy_vector,
    vector_Declarable_ptr, vector_Declarable_ptr__ConstructTransaction, vector_Declaration_ptr,
    vector_Declaration_ptr__ConstructTransaction, vector_DefinitionLocation,
    vector_DefinitionLocation__ConstructTransaction, vector_ElementOfImplCorpusType,
    vector_ElementOfImplCorpusType__ConstructTransaction, vector_ElementOfImplCorpusType___destroy_vector,
    vector_EnumDescription, vector_EnumDescription___destroy_vector, vector_EnumEntry,
    vector_EnumEntry___destroy_vector, vector_Field, vector_Field__ConstructTransaction, vector_Field___destroy_vector,
    vector_GenericCallable_ptr, vector_GenericType_ptr, vector_Identifier_ptr__ConstructTransaction,
    vector_Instruction, vector_Instruction__ConstructTransaction, vector_Instruction___destroy_vector, vector_Item,
    vector_KytheInlineMetadata, vector_KytheInlineMetadata___destroy_vector, vector_Macro_ptr, vector_MatchedInput,
    vector_Method_ptr, vector_NameAndExpression, vector_NameAndTypeExpression, vector_Namespace_ptr,
    vector_ObjectSlotKind___destroy_vector, vector_Parameter, vector_Parameter___destroy_vector, vector_ParseResult,
    vector_ParseResult___destroy_vector, vector_RuntimeFunction_ptr, vector_Signature,
    vector_Signature___destroy_vector, vector_SourceId, vector_SourceId__ConstructTransaction, vector_SourcePosition,
    vector_SourcePosition__ConstructTransaction, vector_StructFieldExpression, vector_Symbol_ptr,
    vector_Symbol_ptr__ConstructTransaction, vector_TemplateParameter, vector_TemplateParameter__ConstructTransaction,
    vector_TemplateParameter___destroy_vector, vector_TorqueMessage, vector_TorqueMessage___destroy_vector,
    vector_TryHandler_ptr, vector_TypeAlias_ptr, vector_TypeChecker, vector_TypeChecker__ConstructTransaction,
    vector_TypeChecker___destroy_vector, vector_TypeConstraint, vector_TypeExpression_ptr,
    vector_TypeExpression_ptr__ConstructTransaction, vector_TypeswitchCase, vector_Value_ptr, vector_VisitResult,
    vector_VisitResult__ConstructTransaction, vector_VisitResult___destroy_vector, vector_c912,
    vector_const_AggregateType_ptr, vector_const_BuiltinPointerType_ptr, vector_const_ClassType_ptr,
    vector_const_ExternMacro_ptr, vector_const_Item_ptr, vector_const_JsonObject_ptr,
    vector_const_JsonObject_ptr__ConstructTransaction, vector_const_Type_ptr,
    vector_const_Type_ptr__ConstructTransaction, vector_const_Type_ptr___destroy_vector,
    vector_optional_const_Type_ptr, vector_optional_const_Type_ptr__ConstructTransaction,
    vector_optional_const_Type_ptr___destroy_vector, vector_pair_GenericCallable_ptr_string,
    vector_pair_GenericCallable_ptr_string__ConstructTransaction,
    vector_pair_GenericCallable_ptr_string___destroy_vector, vector_pair_TorqueMacro_ptr_SourceId,
    vector_pair_string_string, vector_pair_string_string__ConstructTransaction,
    vector_pair_string_string___destroy_vector, vector_string, vector_string__ConstructTransaction,
    vector_string___destroy_vector, vector_unique_ptr_AggregateType, vector_unique_ptr_AggregateType___destroy_vector,
    vector_unique_ptr_AstNode, vector_unique_ptr_AstNode___destroy_vector, vector_unique_ptr_Binding_LocalLabel,
    vector_unique_ptr_Binding_LocalLabel___destroy_vector, vector_unique_ptr_Binding_LocalValue,
    vector_unique_ptr_Binding_LocalValue___destroy_vector, vector_unique_ptr_BitFieldStructType,
    vector_unique_ptr_BitFieldStructType___destroy_vector, vector_unique_ptr_Declarable,
    vector_unique_ptr_Declarable___destroy_vector, vector_unique_ptr_InstanceTypeTree,
    vector_unique_ptr_InstanceTypeTree___destroy_vector, vector_unique_ptr_Namespace,
    vector_unique_ptr_Namespace___destroy_vector, vector_unique_ptr_Rule, vector_unique_ptr_Rule___destroy_vector,
    vector_unique_ptr_Symbol, vector_unique_ptr_Symbol___destroy_vector, vector_unique_ptr_Type,
    vector_unique_ptr_Type___destroy_vector, vector_vector_Declaration_ptr,
    vector_vector_Declaration_ptr___destroy_vector, vector_vector_string, vector_vector_string___destroy_vector,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::map::JsonObject;
use crate::lib::stdexcept::{__Cr___throw_length_error_i8_ptr_f58eb, __Cr___throw_out_of_range_i8_ptr_10fbe};
use crate::lib::string::basic_string;
use crate::lib::string_view::basic_string_view;
use crate::src::torque::ast::{
    Annotation, ClassFieldExpression, ConditionalAnnotation, Declaration, EnumDescription, EnumDescription_Entry,
    LabelAndTypes,
};
use crate::src::torque::cfg::Block;
use crate::src::torque::copies::lib::__algorithm::copy::{__copy_c4f8, __copy_const_string_ptr_b06e, __copy_fa9f};
use crate::src::torque::copies::lib::__algorithm::copy_n::{
    __copy_n_06d9, __copy_n_2ded, __copy_n_52ce, __copy_n_5c6f, __copy_n_8720, __copy_n_a2f6, __copy_n_d3fc,
    __copy_n_eb1e, __copy_n_ecfc,
};
use crate::src::torque::copies::lib::__algorithm::move_::move__string_ptr_string_ptr;
use crate::src::torque::copies::lib::__algorithm::move_backward::{
    move_backward_Field_ptr_Field_ptr, move_backward_Instruction_ptr_Instruction_ptr,
    move_backward_TypeChecker_ptr_TypeChecker_ptr, move_backward_VisitResult_ptr_VisitResult_ptr,
    move_backward_string_ptr_string_ptr,
};
use crate::src::torque::copies::lib::__iterator::distance::distance_ab68;
use crate::src::torque::copies::lib::__iterator::next::next_0099;
use crate::src::torque::copies::lib::__memory::uninitialized_algorithms::{
    __uninitialized_allocator_copy_0be2, __uninitialized_allocator_copy_22b5, __uninitialized_allocator_copy_28a3,
    __uninitialized_allocator_copy_553a, __uninitialized_allocator_copy_5582, __uninitialized_allocator_copy_56f9,
    __uninitialized_allocator_copy_73b7, __uninitialized_allocator_copy_7f41, __uninitialized_allocator_copy_8279,
    __uninitialized_allocator_copy_8f84, __uninitialized_allocator_copy_93d0, __uninitialized_allocator_copy_9ffc,
    __uninitialized_allocator_copy_allocator_Field_d7aa, __uninitialized_allocator_copy_allocator_string_0dda,
    __uninitialized_allocator_copy_allocator_string_3d8c, __uninitialized_allocator_copy_allocator_string_83e5,
    __uninitialized_allocator_copy_ded7,
};
use crate::src::torque::copies::lib::__split_buffer::__split_buffer_ObjectSlotKind_dde7;
use crate::src::torque::cpp_builder::{Function_Parameter, TemplateParameter};
use crate::src::torque::declarable::GenericCallable;
use crate::src::torque::earley_parser::ParseResult;
use crate::src::torque::global_context::GlobalContext_KytheInlineMetadata;
use crate::src::torque::instructions::{DefinitionLocation, Instruction};
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::SourcePosition;
use crate::src::torque::torque_parser::EnumEntry;
use crate::src::torque::types::{
    BitField, Field, LabelDeclaration, ObjectSlotKind, Signature, Type, TypeChecker, VisitResult,
};
use crate::src::torque::utils::TorqueMessage;

impl rt::Destroy for vector_const_JsonObject_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_JsonObject_ptr) { vector_const_JsonObject_ptr::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_const_AggregateType_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_AggregateType_ptr) {
        vector_const_AggregateType_ptr::__Cr_dtor_29b11(this)
    }
}

impl rt::Destroy for vector_const_BuiltinPointerType_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_BuiltinPointerType_ptr) {
        vector_const_BuiltinPointerType_ptr::__Cr_dtor_29b11(this)
    }
}

impl rt::Destroy for vector_const_ClassType_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_ClassType_ptr) { vector_const_ClassType_ptr::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_const_ExternMacro_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_ExternMacro_ptr) { vector_const_ExternMacro_ptr::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_const_Item_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_Item_ptr) { vector_const_Item_ptr::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_const_Type_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_Type_ptr) { vector_const_Type_ptr::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_optional_const_Type_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_optional_const_Type_ptr) {
        vector_optional_const_Type_ptr::__Cr_dtor_29b11(this)
    }
}

impl rt::Destroy for __Cr_vector_pair_string_JsonValue_37168 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_pair_string_JsonValue_37168) {
        __Cr_vector_pair_string_JsonValue_37168::__Cr_dtor_b1a4b(this)
    }
}

impl rt::Destroy for vector_pair_GenericCallable_ptr_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_GenericCallable_ptr_string) {
        vector_pair_GenericCallable_ptr_string::__Cr_dtor_2811d(this)
    }
}

impl rt::Destroy for vector_c912 {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_c912) { vector_c912::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_pair_TorqueMacro_ptr_SourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_TorqueMacro_ptr_SourceId) {
        vector_pair_TorqueMacro_ptr_SourceId::__Cr_dtor_29b11(this)
    }
}

impl rt::Destroy for vector_unique_ptr_InstanceTypeTree {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_InstanceTypeTree) {
        vector_unique_ptr_InstanceTypeTree::__Cr_dtor_1356d(this)
    }
}

impl rt::Destroy for vector_unique_ptr_AggregateType {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_AggregateType) {
        vector_unique_ptr_AggregateType::__Cr_dtor_eba4d(this)
    }
}

impl rt::Destroy for vector_unique_ptr_AstNode {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_AstNode) { vector_unique_ptr_AstNode::__Cr_dtor_90f8d(this) }
}

impl rt::Destroy for vector_unique_ptr_Binding_LocalLabel {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_Binding_LocalLabel) {
        let _hidden = rt::hide_thrown();
        vector_unique_ptr_Binding_LocalLabel::__Cr_dtor_d7ab2(this)
    }
}

impl rt::Destroy for vector_unique_ptr_Binding_LocalValue {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_Binding_LocalValue) {
        let _hidden = rt::hide_thrown();
        vector_unique_ptr_Binding_LocalValue::__Cr_dtor_f8320(this)
    }
}

impl rt::Destroy for vector_unique_ptr_BitFieldStructType {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_BitFieldStructType) {
        vector_unique_ptr_BitFieldStructType::__Cr_dtor_d8f18(this)
    }
}

impl rt::Destroy for vector_unique_ptr_Declarable {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_Declarable) { vector_unique_ptr_Declarable::__Cr_dtor_b90af(this) }
}

impl rt::Destroy for vector_unique_ptr_Namespace {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_Namespace) { vector_unique_ptr_Namespace::__Cr_dtor_ff921(this) }
}

impl rt::Destroy for vector_unique_ptr_Rule {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_Rule) { vector_unique_ptr_Rule::__Cr_dtor_73578(this) }
}

impl rt::Destroy for vector_unique_ptr_Symbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_Symbol) { vector_unique_ptr_Symbol::__Cr_dtor_15ee5(this) }
}

impl rt::Destroy for vector_unique_ptr_Type {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_unique_ptr_Type) { vector_unique_ptr_Type::__Cr_dtor_042be(this) }
}

impl rt::Destroy for vector_vector_string {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_string) { vector_vector_string::__Cr_dtor_037c1(this) }
}

impl rt::Destroy for vector_vector_Declaration_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_vector_Declaration_ptr) { vector_vector_Declaration_ptr::__Cr_dtor_326a8(this) }
}

impl rt::Destroy for vector_Annotation {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Annotation) { vector_Annotation::__Cr_dtor_29505(this) }
}

impl rt::Destroy for vector_Binding_LocalLabel_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Binding_LocalLabel_ptr) { vector_Binding_LocalLabel_ptr::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_BitField {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BitField) { vector_BitField::__Cr_dtor_a484e(this) }
}

impl rt::Destroy for vector_BitFieldDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_BitFieldDeclaration) { vector_BitFieldDeclaration::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for __Cr_vector_Block_ptr_27b0a {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Block_ptr_27b0a) { __Cr_vector_Block_ptr_27b0a::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_Builtin_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Builtin_ptr) { vector_Builtin_ptr::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_ClassFieldExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ClassFieldExpression) { vector_ClassFieldExpression::__Cr_dtor_c5cec(this) }
}

impl rt::Destroy for vector_ConditionalAnnotation {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ConditionalAnnotation) { vector_ConditionalAnnotation::__Cr_dtor_33926(this) }
}

impl rt::Destroy for vector_Declarable_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Declarable_ptr) { vector_Declarable_ptr::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_Declaration_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Declaration_ptr) { vector_Declaration_ptr::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_DefinitionLocation {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DefinitionLocation) { vector_DefinitionLocation::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_EnumDescription {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_EnumDescription) { vector_EnumDescription::__Cr_dtor_4f8d8(this) }
}

impl rt::Destroy for __Cr_vector_Entry_27391 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Entry_27391) { __Cr_vector_Entry_27391::__Cr_dtor_0fcbc(this) }
}

impl rt::Destroy for vector_EnumEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_EnumEntry) { vector_EnumEntry::__Cr_dtor_cc98d(this) }
}

impl rt::Destroy for __Cr_vector_Expression_ptr_8aae8 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Expression_ptr_8aae8) {
        __Cr_vector_Expression_ptr_8aae8::__Cr_dtor_29b11(this)
    }
}

impl rt::Destroy for vector_Field {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Field) { vector_Field::__Cr_dtor_b4e73(this) }
}

impl rt::Destroy for vector_GenericCallable_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_GenericCallable_ptr) { vector_GenericCallable_ptr::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for GenericParameters {
    #[inline(always)]
    unsafe fn destroy(this: *mut GenericParameters) { GenericParameters::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_GenericType_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_GenericType_ptr) { vector_GenericType_ptr::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_KytheInlineMetadata {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_KytheInlineMetadata) { vector_KytheInlineMetadata::__Cr_dtor_01089(this) }
}

impl rt::Destroy for __Cr_vector_Identifier_ptr_91199 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Identifier_ptr_91199) {
        __Cr_vector_Identifier_ptr_91199::__Cr_dtor_29b11(this)
    }
}

impl rt::Destroy for vector_Instruction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Instruction) { vector_Instruction::__Cr_dtor_84448(this) }
}

impl rt::Destroy for vector_Item {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Item) { vector_Item::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for LabelAndTypesVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut LabelAndTypesVector) { LabelAndTypesVector::__Cr_dtor_c7a91(this) }
}

impl rt::Destroy for LabelDeclarationVector {
    #[inline(always)]
    unsafe fn destroy(this: *mut LabelDeclarationVector) { LabelDeclarationVector::__Cr_dtor_50f09(this) }
}

impl rt::Destroy for vector_Macro_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Macro_ptr) { vector_Macro_ptr::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_MatchedInput {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_MatchedInput) { vector_MatchedInput::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_Method_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Method_ptr) { vector_Method_ptr::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_NameAndExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_NameAndExpression) { vector_NameAndExpression::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_NameAndTypeExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_NameAndTypeExpression) { vector_NameAndTypeExpression::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_Namespace_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Namespace_ptr) { vector_Namespace_ptr::__Cr_dtor_29b11(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct vector_ObjectSlotKind {
    pub __layout_: __vector_layout_JsType_allocator_JsType,
}

impl rt::Destroy for vector_ObjectSlotKind {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ObjectSlotKind) { vector_ObjectSlotKind::dtor(this) }
}

impl rt::Destroy for vector_ParseResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ParseResult) { vector_ParseResult::__Cr_dtor_4071e(this) }
}

impl rt::Destroy for vector_RuntimeFunction_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_RuntimeFunction_ptr) { vector_RuntimeFunction_ptr::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_Signature {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Signature) { vector_Signature::__Cr_dtor_130aa(this) }
}

impl rt::Destroy for vector_SourceId {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SourceId) { vector_SourceId::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_SourcePosition {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SourcePosition) { vector_SourcePosition::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for __Cr_vector_Statement_ptr_8e4f4 {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Statement_ptr_8e4f4) {
        __Cr_vector_Statement_ptr_8e4f4::__Cr_dtor_29b11(this)
    }
}

impl rt::Destroy for vector_StructFieldExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_StructFieldExpression) { vector_StructFieldExpression::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_Symbol_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Symbol_ptr) { vector_Symbol_ptr::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_TorqueMessage {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TorqueMessage) { vector_TorqueMessage::__Cr_dtor_1d9fc(this) }
}

impl rt::Destroy for vector_TryHandler_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TryHandler_ptr) { vector_TryHandler_ptr::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_TypeAlias_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TypeAlias_ptr) { vector_TypeAlias_ptr::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_TypeChecker {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TypeChecker) { vector_TypeChecker::__Cr_dtor_5004e(this) }
}

impl rt::Destroy for vector_TypeConstraint {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TypeConstraint) { vector_TypeConstraint::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_TypeExpression_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TypeExpression_ptr) { vector_TypeExpression_ptr::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_TypeswitchCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TypeswitchCase) { vector_TypeswitchCase::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_Value_ptr {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Value_ptr) { vector_Value_ptr::__Cr_dtor_29b11(this) }
}

impl rt::Destroy for vector_VisitResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_VisitResult) { vector_VisitResult::__Cr_dtor_83cb9(this) }
}

impl rt::Destroy for vector_Parameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Parameter) { vector_Parameter::__Cr_dtor_db582(this) }
}

impl rt::Destroy for vector_TemplateParameter {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TemplateParameter) { vector_TemplateParameter::__Cr_dtor_086b9(this) }
}

impl rt::Destroy for JsonArray {
    #[inline(always)]
    unsafe fn destroy(this: *mut JsonArray) { JsonArray::__Cr_dtor_35e10(this) }
}

impl vector_ObjectSlotKind {
    ///
    /// [vector.cons], construct/copy/destroy
    ///
    #[inline]
    pub unsafe fn new() -> Self { Self { __layout_: __vector_layout_JsType_allocator_JsType::new() } }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_ObjectSlotKind___destroy_vector::__Cr_call_a09d6(&mut vector_ObjectSlotKind___destroy_vector::new(this));
    }

    ///
    /// Iterators
    ///
    #[inline]
    pub unsafe fn begin(this: *mut Self) -> __wrap_iter<*mut u8> {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_ObjectSlotKind_ptr_0(
                __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_),
            ),
        )
    }

    #[inline]
    pub unsafe fn end(this: *mut Self) -> __wrap_iter<*mut u8> {
        Self::__make_iter(
            this,
            Self::__add_alignment_assumption_ObjectSlotKind_ptr_0(__vector_layout_JsType_allocator_JsType::__end_ptr(
                &raw mut (*this).__layout_,
            )),
        )
    }

    ///
    /// [vector.capacity], capacity
    ///
    #[inline]
    pub unsafe fn size(this: *const Self) -> usize {
        __vector_layout_JsType_allocator_JsType::__size(&raw const (*this).__layout_)
    }

    #[inline]
    pub unsafe fn capacity(this: *const Self) -> usize {
        __vector_layout_JsType_allocator_JsType::__capacity(&raw const (*this).__layout_)
    }

    #[inline]
    pub unsafe fn empty(this: *const Self) -> bool {
        __vector_layout_JsType_allocator_JsType::__empty(&raw const (*this).__layout_)
    }

    #[inline]
    pub unsafe fn max_size(this: *const Self) -> usize {
        allocator_traits::<allocator<u8>>::max_size::<allocator<u8>, ObjectSlotKind>(
            *__vector_layout_JsType_allocator_JsType::__alloc_const(&raw const (*this).__layout_),
        )
        .min(isize::MAX as usize)
    }

    #[inline]
    pub unsafe fn op_index(this: *const Self, __n: usize) -> *const ObjectSlotKind {
        rt::check!(
            __n < Self::size(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:420: libc++ Hardening assertion __n < size() failed: vector[] index out of bounds\n"
                    .as_ptr()
            )
        );
        __vector_layout_JsType_allocator_JsType::__begin_ptr_const(&raw const (*this).__layout_).add(__n)
    }

    #[inline]
    pub unsafe fn at(this: *mut Self, __n: usize) -> *mut ObjectSlotKind {
        if __n >= Self::size(this) {
            Self::__throw_out_of_range();
        }
        __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_).add(__n)
    }

    #[inline]
    pub unsafe fn front(this: *mut Self) -> *mut ObjectSlotKind {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:435: libc++ Hardening assertion !empty() failed: front() called on an empty vector\n"
                    .as_ptr()
            )
        );
        __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_)
    }

    #[inline]
    pub unsafe fn back(this: *mut Self) -> *mut ObjectSlotKind {
        rt::check!(
            !Self::empty(this),
            __libcpp_verbose_abort_87ddb(
                c"%s".as_ptr(),
                c"vector.h:443: libc++ Hardening assertion !empty() failed: back() called on an empty vector\n"
                    .as_ptr()
            )
        );
        Self::end(this).__Cr_op_index_isize_const_5890f(-1)
    }

    #[inline]
    pub unsafe fn push_back(this: *mut Self, __x: ObjectSlotKind) { Self::emplace_back_ObjectSlotKind(this, __x); }

    #[inline]
    pub unsafe fn clear(this: *mut Self) {
        Self::__base_destruct_at_end(
            this,
            __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __make_iter(this: *mut Self, __p: *mut ObjectSlotKind) -> __wrap_iter<*mut u8> {
        __wrap_iter::<*mut u8>::new_T(__p)
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end(this: *mut Self, __new_last: *mut ObjectSlotKind) {
        let soon_to_be_end = __new_last;
        __vector_layout_JsType_allocator_JsType::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __throw_length_error() -> ! {
        {
            __Cr___throw_length_error_i8_ptr_f58eb(c"vector".as_ptr());
            return rt::nothing();
        }
    }

    #[inline]
    pub unsafe fn __throw_out_of_range() -> ! {
        {
            __Cr___throw_out_of_range_i8_ptr_10fbe(c"vector".as_ptr());
            return rt::nothing();
        }
    }

    #[inline]
    pub unsafe fn __add_alignment_assumption_ObjectSlotKind_ptr_0(__p: *mut ObjectSlotKind) -> *mut ObjectSlotKind {
        __p
    }

    ///  Precondition:  __new_size > capacity()
    #[inline]
    pub unsafe fn __recommend(this: *const Self, __new_size: usize) -> usize {
        let ms: usize = Self::max_size(this);
        if __new_size > ms {
            Self::__throw_length_error();
        }
        let cap: usize = Self::capacity(this);
        if cap >= ms / 2 {
            return ms;
        }
        2usize.wrapping_mul(cap).max(__new_size)
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ObjectSlotKind(
        this: *mut Self,
        __args: ObjectSlotKind,
    ) -> *mut ObjectSlotKind {
        rt::local!(v, __split_buffer_ObjectSlotKind_dde7);
        __split_buffer_ObjectSlotKind_dde7::ctor(
            v,
            Self::__recommend(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut ObjectSlotKind =
            __Cr___split_buffer_size_layout_1fc79::<__split_buffer_ObjectSlotKind_dde7, ObjectSlotKind>::end(
                v as *mut __Cr___split_buffer_size_layout_1fc79<__split_buffer_ObjectSlotKind_dde7, ObjectSlotKind>,
            );
        allocator_traits::<allocator<u8>>::__Cr_construct_T_T_T_361_39e6f::<ObjectSlotKind>(
            *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<__split_buffer_ObjectSlotKind_dde7, ObjectSlotKind>::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__split_buffer_ObjectSlotKind_dde7, ObjectSlotKind>,
            end,
        );
        __vector_layout_JsType_allocator_JsType::__Cr___relocate_T_1d32f::<__split_buffer_ObjectSlotKind_dde7>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_ObjectSlotKind(this: *mut Self, __args: ObjectSlotKind) -> *mut ObjectSlotKind {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<u8>>::__Cr_construct_T_T_T_361_39e6f::<ObjectSlotKind>(
                *__vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*this).__layout_),
                __vector_layout_JsType_allocator_JsType::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_JsType_allocator_JsType::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_ObjectSlotKind(this, __args);
        }
        __vector_layout_JsType_allocator_JsType::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_const_Type_ptr {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_95937(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_const_Type_ptr_081d::new();
        let mut guard = rt::room!(__exception_guard_exceptions<vector_const_Type_ptr___destroy_vector>);
        __Cr___make_exception_guard_T_135_f6fbb::<vector_const_Type_ptr___destroy_vector>(
            &raw mut guard,
            vector_const_Type_ptr___destroy_vector::new(this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__Cr___vallocate_usize_eafc9(this, __n);
            Self::__Cr___construct_at_end_usize_08680(this, __n);
        }
        __exception_guard_exceptions::<vector_const_Type_ptr___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn ctor___wrap_iter_const_Type_ptr_ptr_0(
        this: *mut Self,
        __first: __wrap_iter<*const *const Type>,
        __last: __wrap_iter<*const *const Type>,
    ) {
        (*this).__layout_ = __vector_layout_const_Type_ptr_081d::new();
        let n = __Cr_distance_T_T_73_c1179::<*const Type>(__first, __last) as usize;
        Self::__init_with_size_e8c8(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn __init_with_size_e8c8(
        this: *mut Self,
        __first: __wrap_iter<*const *const Type>,
        __last: __wrap_iter<*const *const Type>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_exceptions<vector_const_Type_ptr___destroy_vector>);
        __Cr___make_exception_guard_T_135_f6fbb::<vector_const_Type_ptr___destroy_vector>(
            &raw mut guard,
            vector_const_Type_ptr___destroy_vector::new(this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__Cr___vallocate_usize_eafc9(this, __n);
            Self::__construct_at_end_9b9b(this, __first, __last, __n);
        }
        __exception_guard_exceptions::<vector_const_Type_ptr___destroy_vector>::__complete(&raw mut guard);
    }

    ///  Default constructs __n objects starting at __layout_.__end_ptr()
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == size() + __n
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_08680(this: *mut Self, __n: usize) {
        let mut tx: vector_const_Type_ptr__ConstructTransaction =
            vector_const_Type_ptr__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const *const Type != new_end {
            allocator_traits::<allocator<*const Type>>::construct_const_Type_ptr_0(
                *__vector_layout_const_Type_ptr_081d::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_9b9b(
        this: *mut Self,
        __first: __wrap_iter<*const *const Type>,
        __last: __wrap_iter<*const *const Type>,
        __n: usize,
    ) {
        let mut tx: vector_const_Type_ptr__ConstructTransaction =
            vector_const_Type_ptr__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_73b7(
            *__vector_layout_const_Type_ptr_081d::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_72240(this: *mut Self, __new_size: usize) {
        let current_size: usize = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_08680(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<*const Type>);
                __Cr___split_buffer_03b59::<*const Type>::__Cr_ctor_usize_usize_T_95699(
                    v,
                    Self::__Cr___recommend_usize_const_5b00f(this, __new_size),
                    current_size,
                    *__vector_layout_const_Type_ptr_081d::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<*const Type>::__Cr___construct_at_end_usize_62bab(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_const_Type_ptr_081d::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<*const Type>>(
                    &raw mut (*this).__layout_,
                    v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_const_Type_ptr_081d::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl vector_optional_const_Type_ptr {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_d0279(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_af7d::new();
        let mut guard = rt::room!(__exception_guard_exceptions<vector_optional_const_Type_ptr___destroy_vector>);
        __Cr___make_exception_guard_T_135_f6fbb::<vector_optional_const_Type_ptr___destroy_vector>(
            &raw mut guard,
            vector_optional_const_Type_ptr___destroy_vector::new(this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__Cr___vallocate_usize_eafc9(this, __n);
            Self::__Cr___construct_at_end_usize_dcdbe(this, __n);
        }
        __exception_guard_exceptions::<vector_optional_const_Type_ptr___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_dcdbe(this: *mut Self, __n: usize) {
        let mut tx: vector_optional_const_Type_ptr__ConstructTransaction =
            vector_optional_const_Type_ptr__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const __Cr_optional_15d95<*const Type> != new_end {
            allocator_traits_d24b::construct_optional_const_Type_ptr_0(
                *__vector_layout_af7d::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }
}

impl vector_string {
    #[inline]
    pub unsafe fn __Cr_ctor_usize_18c1d(this: *mut Self, __n: usize) {
        (*this).__layout_ = __vector_layout_string_allocator_string::new();
        let mut guard = rt::room!(__exception_guard_exceptions<vector_string___destroy_vector>);
        __Cr___make_exception_guard_T_135_f6fbb::<vector_string___destroy_vector>(
            &raw mut guard,
            vector_string___destroy_vector::new(this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__Cr___vallocate_usize_eafc9(this, __n);
            Self::__Cr___construct_at_end_usize_dad1f(this, __n);
        }
        __exception_guard_exceptions::<vector_string___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr_ctor___wrap_iter_const_string_ptr_0___wrap_iter_const_string_ptr___wrap_iter_const__345a3(
        this: *mut Self,
        __first: __wrap_iter<*const basic_string<i8>>,
        __last: __wrap_iter<*const basic_string<i8>>,
    ) {
        (*this).__layout_ = __vector_layout_string_allocator_string::new();
        let n = __Cr_distance_T_T_73_c1179::<basic_string<i8>>(__first, __last) as usize;
        Self::__init_with_size_d081(this, __first, __last, n);
    }

    #[inline]
    pub unsafe fn __Cr_ctor_vector_string_ref_d842b(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_string_allocator_string::__Cr_new_T_3ed6f(
            allocator_traits_allocator_string::select_on_container_copy_construction(
                *__vector_layout_string_allocator_string::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_const_string_ptr_bba2(
            this,
            __vector_layout_string_allocator_string::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_string_allocator_string::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn __Cr_ctor_initializer_list_string_bb016(this: *mut Self, __il: initializer_list<basic_string<i8>>) {
        (*this).__layout_ = __vector_layout_string_allocator_string::new();
        Self::__init_with_size_const_string_ptr_bba2(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_vector_string_ref_837b1(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__Cr___move_assign_vector_string_ref_true_type_267c0(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn __Cr_assign_const_string_ptr_0_string_ptr_string_ptr_319_05f67(
        this: *mut Self,
        __first: *const basic_string<i8>,
        __last: *const basic_string<i8>,
    ) {
        Self::__assign_with_size_4f8b(
            this,
            __first,
            __last,
            __Cr_distance_T_T_73_8171f::<basic_string<i8>>(__first, __last),
        );
    }

    ///
    /// [vector.modifiers], modifiers
    ///
    #[inline]
    pub unsafe fn __Cr_push_back_string_ref_4b0a3(this: *mut Self, __x: *const basic_string<i8>) {
        Self::__Cr_emplace_back_string_ref_string_ref_1091_42880(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_push_back_string_ref_dcb97(this: *mut Self, __x: *mut basic_string<i8>) {
        Self::__Cr_emplace_back_string_string_ref_1091_b6829(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr___emplace_back_assume_capacity_string_string_ref_473_81b0f(
        this: *mut Self,
        __args: *mut basic_string<i8>,
    ) {
        let mut tx: vector_string__ConstructTransaction =
            vector_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, 1);
        let _tx = rt::guard(&raw mut tx);
        allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_3e583(
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            __args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn __Cr_insert___wrap_iter_const_string_ptr_string_ref_4acb0(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
        __x: *mut basic_string<i8>,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        Self::__Cr_emplace_string___wrap_iter_const_string_ptr_string_ref_1147_09638(this, __position, __x)
    }

    #[inline]
    pub unsafe fn insert_27d5(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
        __first: reverse_iterator___wrap_iter_string_ptr,
        __last: reverse_iterator___wrap_iter_string_ptr,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        Self::__insert_with_size_8d1b(this, __position, __first, __last, distance_ab68(__first, __last))
    }

    #[inline]
    pub unsafe fn __init_with_size_const_string_ptr_bba2(
        this: *mut Self,
        __first: *const basic_string<i8>,
        __last: *const basic_string<i8>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_exceptions<vector_string___destroy_vector>);
        __Cr___make_exception_guard_T_135_f6fbb::<vector_string___destroy_vector>(
            &raw mut guard,
            vector_string___destroy_vector::new(this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__Cr___vallocate_usize_eafc9(this, __n);
            Self::__construct_at_end_const_string_ptr_95a2(this, __first, __last, __n);
        }
        __exception_guard_exceptions::<vector_string___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __init_with_size_d081(
        this: *mut Self,
        __first: __wrap_iter<*const basic_string<i8>>,
        __last: __wrap_iter<*const basic_string<i8>>,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_exceptions<vector_string___destroy_vector>);
        __Cr___make_exception_guard_T_135_f6fbb::<vector_string___destroy_vector>(
            &raw mut guard,
            vector_string___destroy_vector::new(this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__Cr___vallocate_usize_eafc9(this, __n);
            Self::__construct_at_end_b01a(this, __first, __last, __n);
        }
        __exception_guard_exceptions::<vector_string___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_5bb2(
        this: *mut Self,
        __first: reverse_iterator___wrap_iter_string_ptr,
        __n: isize,
        __position: *mut basic_string<i8>,
    ) {
        __copy_n_5c6f(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __Cr___destruct_at_end_string_ptr_2733f(this: *mut Self, __new_last: *mut basic_string<i8>) {
        Self::__Cr___base_destruct_at_end_string_ptr_f3cce(this, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_7d951(this: *mut Self) {
        if !__vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_34037(this);
            allocator_traits_allocator_string::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_string_allocator_string::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_dad1f(this: *mut Self, __n: usize) {
        let mut tx: vector_string__ConstructTransaction =
            vector_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const basic_string<i8> != new_end {
            allocator_traits_allocator_string::__Cr_construct_string_0_allocator_string_ref_string_ptr_361_6e5af(
                *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_const_string_ptr_95a2(
        this: *mut Self,
        __first: *const basic_string<i8>,
        __last: *const basic_string<i8>,
        __n: usize,
    ) {
        let mut tx: vector_string__ConstructTransaction =
            vector_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_string_83e5(
            __vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_b01a(
        this: *mut Self,
        __first: __wrap_iter<*const basic_string<i8>>,
        __last: __wrap_iter<*const basic_string<i8>>,
        __n: usize,
    ) {
        let mut tx: vector_string__ConstructTransaction =
            vector_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_string_3d8c(
            __vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_c3a7(
        this: *mut Self,
        __first: reverse_iterator___wrap_iter_string_ptr,
        __last: reverse_iterator___wrap_iter_string_ptr,
        __n: usize,
    ) {
        let mut tx: vector_string__ConstructTransaction =
            vector_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_string_0dda(
            __vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __Cr___move_assign_vector_string_ref_true_type_267c0(
        this: *mut Self,
        __c: *mut Self,
        p2: integral_constant<bool>,
    ) {
        Self::__Cr___vdeallocate_7d951(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_string_allocator_string::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_vector_string_ref_2149a(this: *mut Self, __x: *const Self) -> *mut Self {
        if this as *const Self != __x {
            Self::__Cr_assign_const_string_ptr_0_string_ptr_string_ptr_319_05f67(
                this,
                __vector_layout_string_allocator_string::__begin_ptr_const(&raw const (*__x).__layout_),
                __vector_layout_string_allocator_string::__end_ptr_const(&raw const (*__x).__layout_),
            );
        }
        this
    }

    // The `_Iterator` in `*_with_size` functions can be input-only only if called from `*_range` (since C++23).
    // Otherwise, `_Iterator` is a forward iterator.

    #[inline]
    pub unsafe fn __assign_with_size_4f8b(
        this: *mut Self,
        __first: *const basic_string<i8>,
        __last: *const basic_string<i8>,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size: usize = Self::size(this);
            if new_size > size {
                let mid = __copy_n_52ce(
                    __first,
                    size as isize,
                    __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__construct_at_end_const_string_ptr_95a2(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m = __copy_const_string_ptr_b06e(
                    __first,
                    __last,
                    __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__out_;
                Self::__Cr___destruct_at_end_string_ptr_2733f(this, m);
            }
        } else {
            Self::__Cr___vdeallocate_7d951(this);
            Self::__Cr___vallocate_usize_eafc9(this, Self::__Cr___recommend_usize_const_5b00f(this, new_size));
            Self::__construct_at_end_const_string_ptr_95a2(this, __first, __last, new_size);
        }
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_1060_ea32c(this: *mut Self) -> *mut basic_string<i8> {
        rt::local!(v, __Cr___split_buffer_03b59<basic_string<i8>>);
        __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut basic_string<i8> =
            __split_buffer_size_layout_fe78::end(v as *mut __split_buffer_size_layout_fe78);
        allocator_traits_allocator_string::__Cr_construct_string_0_allocator_string_ref_string_ptr_361_6e5af(
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            end,
        );
        end = end.add(1);
        __split_buffer_size_layout_fe78::__set_sentinel(v as *mut __split_buffer_size_layout_fe78, end);
        __vector_layout_string_allocator_string::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<basic_string<i8>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_string_ref_string_ref_1060_1869f(
        this: *mut Self,
        __args: *const basic_string<i8>,
    ) -> *mut basic_string<i8> {
        rt::local!(v, __Cr___split_buffer_03b59<basic_string<i8>>);
        __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut basic_string<i8> =
            __split_buffer_size_layout_fe78::end(v as *mut __split_buffer_size_layout_fe78);
        allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_db93b(
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_fe78::__set_sentinel(v as *mut __split_buffer_size_layout_fe78, end);
        __vector_layout_string_allocator_string::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<basic_string<i8>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_string_string_ref_1060_b2865(
        this: *mut Self,
        __args: *mut basic_string<i8>,
    ) -> *mut basic_string<i8> {
        rt::local!(v, __Cr___split_buffer_03b59<basic_string<i8>>);
        __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut basic_string<i8> =
            __split_buffer_size_layout_fe78::end(v as *mut __split_buffer_size_layout_fe78);
        allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_3e583(
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_fe78::__set_sentinel(v as *mut __split_buffer_size_layout_fe78, end);
        __vector_layout_string_allocator_string::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<basic_string<i8>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_view(
        this: *mut Self,
        __args: *mut basic_string_view<i8, char_traits_i8>,
    ) -> *mut basic_string<i8> {
        rt::local!(v, __Cr___split_buffer_03b59<basic_string<i8>>);
        __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut basic_string<i8> =
            __split_buffer_size_layout_fe78::end(v as *mut __split_buffer_size_layout_fe78);
        allocator_traits_allocator_string::construct_string_string_view_0(
            *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            end,
            *__args,
        );
        end = end.add(1);
        __split_buffer_size_layout_fe78::__set_sentinel(v as *mut __split_buffer_size_layout_fe78, end);
        __vector_layout_string_allocator_string::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<basic_string<i8>>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_1091_c1e1a(this: *mut Self) -> *mut basic_string<i8> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_string::__Cr_construct_string_0_allocator_string_ref_string_ptr_361_6e5af(
                *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_),
            );
            __vector_layout_string_allocator_string::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_1060_ea32c(this);
        }
        __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_string_ref_string_ref_1091_42880(
        this: *mut Self,
        __args: *const basic_string<i8>,
    ) -> *mut basic_string<i8> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_db93b(
                *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_string_allocator_string::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_string_ref_string_ref_1060_1869f(this, __args);
        }
        __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_string_string_ref_1091_b6829(
        this: *mut Self,
        __args: *mut basic_string<i8>,
    ) -> *mut basic_string<i8> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_3e583(
                *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_string_allocator_string::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_string_string_ref_1060_b2865(this, __args);
        }
        __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_string_view(
        this: *mut Self,
        __args: *mut basic_string_view<i8, char_traits_i8>,
    ) -> *mut basic_string<i8> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits_allocator_string::construct_string_string_view_0(
                *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_),
                *__args,
            );
            __vector_layout_string_allocator_string::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_string_view(this, __args);
        }
        __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __Cr_erase___wrap_iter_const_string_ptr_e65ed(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        rt::check!(!op_eq_194::<basic_string<i8>>(__position, Self::end(this)), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1104: libc++ Hardening assertion __position != end() failed: vector::erase(iterator) called with a non-dereferenceable iterator\n".as_ptr()));
        let ps: isize = __Cr_op_sub_T_T_218_d2053::<basic_string<i8>>(__position, Self::cbegin(this));
        let p: *mut basic_string<i8> =
            __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_).offset(ps);
        Self::__Cr___destruct_at_end_string_ptr_2733f(
            this,
            move__string_ptr_string_ptr(
                p.add(1),
                __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_),
                p,
            ),
        );
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __Cr___move_range_string_ptr_string_ptr_string_ptr_33648(
        this: *mut Self,
        __from_s: *mut basic_string<i8>,
        __from_e: *mut basic_string<i8>,
        __to: *mut basic_string<i8>,
    ) {
        let old_last: *mut basic_string<i8> =
            __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx: vector_string__ConstructTransaction =
                vector_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, rt::ptr_diff(__from_e, i) as usize);
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits_allocator_string::__Cr_construct_T_string_ptr_string_ref_361_3e583(
                    *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_string_ptr_string_ptr(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __Cr_emplace_string___wrap_iter_const_string_ptr_string_ref_1147_09638(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
        __args: *mut basic_string<i8>,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        let mut p: *mut basic_string<i8> =
            __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_)
                .offset(__Cr_op_sub_T_T_218_e6543::<basic_string<i8>>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end: *mut basic_string<i8> =
                __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_);
            if p == end {
                Self::__Cr___emplace_back_assume_capacity_string_string_ref_473_81b0f(this, __args);
            } else {
                rt::local!(tmp, __temp_value<basic_string<i8>>);
                __temp_value::<basic_string<i8>>::__Cr_ctor_string_allocator_string_ref_string_ref_47_cdb6f(
                    tmp,
                    __vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                    __args,
                );
                let _tmp = rt::guard(tmp);
                Self::__Cr___move_range_string_ptr_string_ptr_string_ptr_33648(this, p, end, p.add(1));
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(p, __temp_value::<basic_string<i8>>::get(tmp));
            }
        } else {
            rt::local!(v, __Cr___split_buffer_03b59<basic_string<i8>>);
            __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_ctor_usize_usize_T_95699(
                v,
                Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(p, __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_))
                    as usize,
                *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_emplace_back_string_string_ref_943_15ce6(v, __args);
            p = __vector_layout_string_allocator_string::__Cr___relocate_with_pivot_T_T_81e75(
                &raw mut (*this).__layout_,
                v,
                p,
            );
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __insert_with_size_8d1b(
        this: *mut Self,
        __position: __wrap_iter<*const basic_string<i8>>,
        __first: reverse_iterator___wrap_iter_string_ptr,
        __last: reverse_iterator___wrap_iter_string_ptr,
        __n: isize,
    ) -> __wrap_iter<*mut basic_string<i8>> {
        let mut p: *mut basic_string<i8> =
            __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_)
                .offset(__Cr_op_sub_T_T_218_e6543::<basic_string<i8>>(__position, Self::begin(this)));
        if __n > 0 {
            if __n
                <= __vector_layout_string_allocator_string::__remaining_capacity(&raw const (*this).__layout_) as isize
            {
                let end: *mut basic_string<i8> =
                    __vector_layout_string_allocator_string::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m: reverse_iterator___wrap_iter_string_ptr = next_0099(__first, dx);
                    Self::__construct_at_end_c3a7(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_string_ptr_string_ptr_string_ptr_33648(
                            this,
                            p,
                            old_last,
                            p.offset(__n),
                        );
                        Self::__insert_assign_n_unchecked_5bb2(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_string_ptr_string_ptr_string_ptr_33648(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_5bb2(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<basic_string<i8>>);
                __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_ctor_usize_usize_T_95699(
                    v,
                    Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_))
                        as usize,
                    *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<basic_string<i8>>::__construct_at_end_with_size_3341(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_string_allocator_string::__Cr___relocate_with_pivot_T_T_81e75(
                    &raw mut (*this).__layout_,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_45194(this: *mut Self, __new_size: usize) {
        let current_size: usize = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_dad1f(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<basic_string<i8>>);
                __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr_ctor_usize_usize_T_95699(
                    v,
                    Self::__Cr___recommend_usize_const_5b00f(this, __new_size),
                    current_size,
                    *__vector_layout_string_allocator_string::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<basic_string<i8>>::__Cr___construct_at_end_usize_fe586(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_string_allocator_string::__Cr___relocate_T_1d32f::<
                    __Cr___split_buffer_03b59<basic_string<i8>>,
                >(&raw mut (*this).__layout_, v);
            }
        } else if current_size > __new_size {
            Self::__Cr___destruct_at_end_string_ptr_2733f(
                this,
                __vector_layout_string_allocator_string::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl vector_ElementOfImplCorpusType {
    #[inline]
    pub unsafe fn ctor_usize_usize_ref(this: *mut Self, __n: usize, __x: *const usize) {
        (*this).__layout_ = __vector_layout_0051::new();
        let mut guard = rt::room!(__exception_guard_exceptions<vector_ElementOfImplCorpusType___destroy_vector>);
        __Cr___make_exception_guard_T_135_f6fbb::<vector_ElementOfImplCorpusType___destroy_vector>(
            &raw mut guard,
            vector_ElementOfImplCorpusType___destroy_vector::new(this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__Cr___vallocate_usize_eafc9(this, __n);
            Self::__construct_at_end_usize_ref(this, __n, __x);
        }
        __exception_guard_exceptions::<vector_ElementOfImplCorpusType___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __Cr_push_back_usize_ref_fe5c2(this: *mut Self, __x: usize) {
        Self::emplace_back_usize_ref_usize_ref_1091(this, __x);
    }

    ///  Copy constructs __n objects starting at __layout_.__end_ptr() from __x
    ///  throws if construction throws
    ///  Precondition:  __n > 0
    ///  Precondition:  size() + __n <= capacity()
    ///  Postcondition:  size() == old size() + __n
    ///  Postcondition:  [i] == __x for all i in [size() - __n, __n)
    #[inline]
    pub unsafe fn __construct_at_end_usize_ref(this: *mut Self, __n: usize, __x: *const usize) {
        let mut tx: vector_ElementOfImplCorpusType__ConstructTransaction =
            vector_ElementOfImplCorpusType__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const usize != new_end {
            allocator_traits::<allocator<usize>>::__Cr_construct_T_T_T_361_39e6f::<usize>(
                *__vector_layout_0051::__alloc(&raw mut (*this).__layout_),
                pos,
                *__x,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_usize_ref_usize_ref_1060(this: *mut Self, __args: usize) -> *mut usize {
        rt::local!(v, __split_buffer_usize_3b9e);
        __split_buffer_usize_3b9e::__Cr_ctor_usize_usize_allocator_usize_ref_bbd46(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_0051::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut usize = __Cr___split_buffer_size_layout_1fc79::<__split_buffer_usize_3b9e, usize>::end(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__split_buffer_usize_3b9e, usize>,
        );
        allocator_traits::<allocator<usize>>::__Cr_construct_T_T_T_361_39e6f::<usize>(
            *__vector_layout_0051::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_1fc79::<__split_buffer_usize_3b9e, usize>::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_1fc79<__split_buffer_usize_3b9e, usize>,
            end,
        );
        __vector_layout_0051::__Cr___relocate_T_1d32f::<__split_buffer_usize_3b9e>(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_usize_ref_usize_ref_1091(this: *mut Self, __args: usize) -> *mut usize {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<usize>>::__Cr_construct_T_T_T_361_39e6f::<usize>(
                *__vector_layout_0051::__alloc(&raw mut (*this).__layout_),
                __vector_layout_0051::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_0051::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_usize_ref_usize_ref_1060(this, __args);
        }
        __vector_layout_0051::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_pair_string_JsonValue___destroy_vector_8ace1 {
    #[inline]
    pub unsafe fn __Cr_call_b99f8(this: *mut Self) {
        if !__vector_layout_e20e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            __Cr_vector_pair_string_JsonValue_37168::__Cr_clear_d7f86((*this).__vec_);
            allocator_traits::<allocator<pair_const_string_JsonValue>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_e20e::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_e20e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                __Cr_vector_pair_string_JsonValue_37168::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_pair_GenericCallable_ptr_string___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_7950e(this: *mut Self) {
        if !__vector_layout_9387::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_pair_GenericCallable_ptr_string::__Cr_clear_af071((*this).__vec_);
            allocator_traits::<allocator<pair_GenericCallable_ptr_string>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_9387::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_9387::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_pair_GenericCallable_ptr_string::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_InstanceTypeTree___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_bdde5(this: *mut Self) {
        if !__vector_layout_cefe::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_InstanceTypeTree::__Cr_clear_1bb6e((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_InstanceTypeTree>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_cefe::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_cefe::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_InstanceTypeTree::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_AggregateType___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_1c3ce(this: *mut Self) {
        if !__vector_layout_aea8::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_AggregateType::__Cr_clear_bf2f9((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_AggregateType>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_aea8::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_aea8::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_AggregateType::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_AstNode___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_490e2(this: *mut Self) {
        if !__vector_layout_ff80::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_AstNode::__Cr_clear_48966((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_AstNode>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_ff80::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_ff80::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_AstNode::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Binding_LocalLabel___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_b0c45(this: *mut Self) {
        if !__vector_layout_dc1c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Binding_LocalLabel::__Cr_clear_e63de((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_Binding_LocalLabel>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_dc1c::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_dc1c::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Binding_LocalLabel::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Binding_LocalValue___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_bcb37(this: *mut Self) {
        if !__vector_layout_abed::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Binding_LocalValue::__Cr_clear_cca43((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_Binding_LocalValue>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_abed::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_abed::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Binding_LocalValue::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_BitFieldStructType___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_f4789(this: *mut Self) {
        if !__vector_layout_a736::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_BitFieldStructType::__Cr_clear_06ea0((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_BitFieldStructType>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_a736::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_a736::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_BitFieldStructType::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Declarable___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_69fd3(this: *mut Self) {
        if !__vector_layout_7e5b::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Declarable::__Cr_clear_7b008((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_Declarable>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_7e5b::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_7e5b::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Declarable::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Namespace___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_d1473(this: *mut Self) {
        if !__vector_layout_1780::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Namespace::__Cr_clear_dc032((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_Namespace>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_1780::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_1780::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Namespace::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Rule___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_cb895(this: *mut Self) {
        if !__vector_layout_unique_ptr_Rule_f1fb::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Rule::__Cr_clear_34ae9((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_Rule>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_unique_ptr_Rule_f1fb::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_unique_ptr_Rule_f1fb::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Rule::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Symbol___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_6e35a(this: *mut Self) {
        if !__vector_layout_5157::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Symbol::__Cr_clear_83845((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_Symbol>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_5157::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_5157::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Symbol::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_unique_ptr_Type___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_0e90e(this: *mut Self) {
        if !__vector_layout_unique_ptr_Type_a47b::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_unique_ptr_Type::__Cr_clear_2c65f((*this).__vec_);
            allocator_traits::<allocator<unique_ptr_Type>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_unique_ptr_Type_a47b::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_unique_ptr_Type_a47b::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_unique_ptr_Type::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_vector_string___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_3fbf3(this: *mut Self) {
        if !__vector_layout_vector_string_789a::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_vector_string::__Cr_clear_4c253((*this).__vec_);
            allocator_traits::<allocator<vector_string>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_vector_string_789a::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_vector_string_789a::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_vector_string::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_vector_Declaration_ptr___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_bab5c(this: *mut Self) {
        if !__vector_layout_a7c9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_vector_Declaration_ptr::__Cr_clear_568f9((*this).__vec_);
            allocator_traits::<allocator<vector_Declaration_ptr>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_a7c9::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_a7c9::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_vector_Declaration_ptr::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Annotation___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_cf5c2(this: *mut Self) {
        if !__vector_layout_Annotation_allocator_Annotation::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null()
        {
            vector_Annotation::__Cr_clear_96ed3((*this).__vec_);
            allocator_traits::<allocator<Annotation>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_Annotation_allocator_Annotation::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Annotation_allocator_Annotation::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Annotation::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_BitField___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_2889d(this: *mut Self) {
        if !__vector_layout_BitField_allocator_BitField::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_BitField::__Cr_clear_0933f((*this).__vec_);
            allocator_traits::<allocator<BitField>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_BitField_allocator_BitField::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_BitField_allocator_BitField::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_BitField::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_ClassFieldExpression___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_d7cf0(this: *mut Self) {
        if !__vector_layout_cee8::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_ClassFieldExpression::__Cr_clear_35783((*this).__vec_);
            allocator_traits::<allocator<ClassFieldExpression>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_cee8::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_cee8::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_ClassFieldExpression::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_ConditionalAnnotation___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_712ff(this: *mut Self) {
        if !__vector_layout_f4ac::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_ConditionalAnnotation::__Cr_clear_11953((*this).__vec_);
            allocator_traits::<allocator<ConditionalAnnotation>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_f4ac::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_f4ac::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_ConditionalAnnotation::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_EnumDescription___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_b5ac4(this: *mut Self) {
        if !__vector_layout_EnumDescription_4920::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_EnumDescription::__Cr_clear_1fad6((*this).__vec_);
            allocator_traits::<allocator<EnumDescription>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_EnumDescription_4920::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_EnumDescription_4920::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_EnumDescription::capacity((*this).__vec_),
            );
        }
    }
}

impl __Cr_vector_Entry___destroy_vector_25e97 {
    #[inline]
    pub unsafe fn __Cr_call_4af3e(this: *mut Self) {
        if !__Cr___vector_layout_Entry_allocator_Entry_db9b2::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
            .is_null()
        {
            __Cr_vector_Entry_27391::__Cr_clear_6639f((*this).__vec_);
            allocator_traits::<allocator<EnumDescription_Entry>>::__Cr_deallocate_T_T_usize_80f13(
                __Cr___vector_layout_Entry_allocator_Entry_db9b2::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __Cr___vector_layout_Entry_allocator_Entry_db9b2::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                __Cr_vector_Entry_27391::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_EnumEntry___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_bde85(this: *mut Self) {
        if !__vector_layout_EnumEntry_allocator_EnumEntry::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_EnumEntry::__Cr_clear_b32a9((*this).__vec_);
            allocator_traits::<allocator<EnumEntry>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_EnumEntry_allocator_EnumEntry::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_EnumEntry_allocator_EnumEntry::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_EnumEntry::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Field___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_c5ee3(this: *mut Self) {
        if !__vector_layout_Field_allocator_Field::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Field::__Cr_clear_c94e9((*this).__vec_);
            allocator_traits::<allocator<Field>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_Field_allocator_Field::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Field_allocator_Field::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Field::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_KytheInlineMetadata___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_febbd(this: *mut Self) {
        if !__vector_layout_52c1::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_KytheInlineMetadata::__Cr_clear_05bda((*this).__vec_);
            allocator_traits::<allocator<GlobalContext_KytheInlineMetadata>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_52c1::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_52c1::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_KytheInlineMetadata::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Instruction___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_f3038(this: *mut Self) {
        if !__vector_layout_Instruction_cd50::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Instruction::__Cr_clear_fd9d8((*this).__vec_);
            allocator_traits::<allocator<Instruction>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_Instruction_cd50::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Instruction_cd50::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Instruction::capacity((*this).__vec_),
            );
        }
    }
}

impl LabelAndTypesVector___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_28fbd(this: *mut Self) {
        if !__vector_layout_LabelAndTypes_b7e7::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            LabelAndTypesVector::__Cr_clear_aa149((*this).__vec_);
            allocator_traits::<allocator<LabelAndTypes>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_LabelAndTypes_b7e7::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_LabelAndTypes_b7e7::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                LabelAndTypesVector::capacity((*this).__vec_),
            );
        }
    }
}

impl LabelDeclarationVector___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_c342a(this: *mut Self) {
        if !__vector_layout_LabelDeclaration_7336::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            LabelDeclarationVector::__Cr_clear_f545e((*this).__vec_);
            allocator_traits::<allocator<LabelDeclaration>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_LabelDeclaration_7336::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_LabelDeclaration_7336::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                LabelDeclarationVector::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_ObjectSlotKind___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_a09d6(this: *mut Self) {
        if !__vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_ObjectSlotKind::clear((*this).__vec_);
            allocator_traits::<allocator<u8>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_JsType_allocator_JsType::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_JsType_allocator_JsType::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_ObjectSlotKind::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_ParseResult___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_fe103(this: *mut Self) {
        if !__vector_layout_ParseResult_6e89::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_ParseResult::__Cr_clear_da13f((*this).__vec_);
            allocator_traits::<allocator<ParseResult>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_ParseResult_6e89::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_ParseResult_6e89::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_ParseResult::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Signature___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_b46e3(this: *mut Self) {
        if !__vector_layout_Signature_allocator_Signature::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Signature::__Cr_clear_e47ed((*this).__vec_);
            allocator_traits::<allocator<Signature>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_Signature_allocator_Signature::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Signature_allocator_Signature::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Signature::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_TorqueMessage___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_9e580(this: *mut Self) {
        if !__vector_layout_TorqueMessage_b263::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_TorqueMessage::__Cr_clear_7d49f((*this).__vec_);
            allocator_traits::<allocator<TorqueMessage>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_TorqueMessage_b263::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_TorqueMessage_b263::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_TorqueMessage::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_TypeChecker___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_95959(this: *mut Self) {
        if !__vector_layout_TypeChecker_8518::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_TypeChecker::__Cr_clear_0a864((*this).__vec_);
            allocator_traits::<allocator<TypeChecker>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_TypeChecker_8518::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_TypeChecker_8518::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_TypeChecker::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_VisitResult___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_85c9f(this: *mut Self) {
        if !__vector_layout_VisitResult_736a::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_VisitResult::__Cr_clear_41ee4((*this).__vec_);
            allocator_traits::<allocator<VisitResult>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_VisitResult_736a::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_VisitResult_736a::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_VisitResult::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_Parameter___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_28730(this: *mut Self) {
        if !__vector_layout_Parameter_allocator_Parameter::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_Parameter::__Cr_clear_9347f((*this).__vec_);
            allocator_traits::<allocator<Function_Parameter>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_Parameter_allocator_Parameter::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_Parameter_allocator_Parameter::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_Parameter::capacity((*this).__vec_),
            );
        }
    }
}

impl vector_TemplateParameter___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_f4c3b(this: *mut Self) {
        if !__vector_layout_a871::__begin_ptr(&raw mut (*(*this).__vec_).__layout_).is_null() {
            vector_TemplateParameter::__Cr_clear_5ee0a((*this).__vec_);
            allocator_traits::<allocator<TemplateParameter>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_a871::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __vector_layout_a871::__begin_ptr(&raw mut (*(*this).__vec_).__layout_),
                vector_TemplateParameter::capacity((*this).__vec_),
            );
        }
    }
}

impl JsonArray___destroy_vector {
    #[inline]
    pub unsafe fn __Cr_call_5309a(this: *mut Self) {
        if !__Cr___vector_layout_JsonValue_allocator_JsonValue_4297e::__begin_ptr(&raw mut (*(*this).__vec_).__layout_)
            .is_null()
        {
            JsonArray::__Cr_clear_e622e((*this).__vec_);
            allocator_traits::<allocator<JsonValue>>::__Cr_deallocate_T_T_usize_80f13(
                __Cr___vector_layout_JsonValue_allocator_JsonValue_4297e::__alloc(&raw mut (*(*this).__vec_).__layout_),
                __Cr___vector_layout_JsonValue_allocator_JsonValue_4297e::__begin_ptr(
                    &raw mut (*(*this).__vec_).__layout_,
                ),
                JsonArray::capacity((*this).__vec_),
            );
        }
    }
}

impl __Cr_vector_pair_string_JsonValue_37168 {
    #[inline]
    pub unsafe fn __Cr_dtor_b1a4b(this: *mut Self) {
        __Cr_vector_pair_string_JsonValue___destroy_vector_8ace1::__Cr_call_b99f8(
            &mut __Cr_vector_pair_string_JsonValue___destroy_vector_8ace1::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_pair_string_JsonValue_ref(this: *mut Self, __x: *mut pair_const_string_JsonValue) {
        Self::emplace_back_pair_string_JsonValue(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_d7f86(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_pair_string_JsonValue_ptr_48f47(
            this,
            __vector_layout_e20e::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_pair_string_JsonValue_ptr_48f47(
        this: *mut Self,
        __new_last: *mut pair_const_string_JsonValue,
    ) {
        let mut soon_to_be_end: *mut pair_const_string_JsonValue =
            __vector_layout_e20e::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<pair_const_string_JsonValue>>::__Cr_destroy_T_T_372_29a8d(
                *__vector_layout_e20e::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_e20e::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_pair_string_JsonValue(
        this: *mut Self,
        __args: *mut pair_const_string_JsonValue,
    ) -> *mut pair_const_string_JsonValue {
        rt::local!(v, __Cr___split_buffer_03b59<pair_const_string_JsonValue>);
        __Cr___split_buffer_03b59::<pair_const_string_JsonValue>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_e20e::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut pair_const_string_JsonValue =
            __split_buffer_size_layout_2232::end(v as *mut __split_buffer_size_layout_2232);
        allocator_traits::<allocator<pair_const_string_JsonValue>>::construct_4988(
            *__vector_layout_e20e::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_2232::__set_sentinel(v as *mut __split_buffer_size_layout_2232, end);
        __vector_layout_e20e::__relocate___split_buffer_c98e_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_pair_string_JsonValue(
        this: *mut Self,
        __args: *mut pair_const_string_JsonValue,
    ) -> *mut pair_const_string_JsonValue {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_const_string_JsonValue>>::construct_4988(
                *__vector_layout_e20e::__alloc(&raw mut (*this).__layout_),
                __vector_layout_e20e::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_e20e::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_pair_string_JsonValue(this, __args);
        }
        __vector_layout_e20e::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_pair_GenericCallable_ptr_string {
    #[inline]
    pub unsafe fn __Cr_dtor_2811d(this: *mut Self) {
        vector_pair_GenericCallable_ptr_string___destroy_vector::__Cr_call_7950e(
            &mut vector_pair_GenericCallable_ptr_string___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn ctor_vector_pair_GenericCallable_ptr_string_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_9387::__Cr_new_T_3ed6f(allocator_traits::<
            allocator<pair_GenericCallable_ptr_string>,
        >::select_on_container_copy_construction(
            *__vector_layout_9387::__alloc_const(&raw const (*__x).__layout_),
        ));
        Self::__init_with_size_213a(
            this,
            __vector_layout_9387::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_9387::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_pair_GenericCallable_ptr_string_ref(
        this: *mut Self,
        __x: *mut pair_GenericCallable_ptr_string,
    ) {
        Self::emplace_back_pair_GenericCallable_ptr_string(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_af071(this: *mut Self) {
        Self::__base_destruct_at_end_pair_GenericCallable_ptr_string_ptr(
            this,
            __vector_layout_9387::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_213a(
        this: *mut Self,
        __first: *const pair_GenericCallable_ptr_string,
        __last: *const pair_GenericCallable_ptr_string,
        __n: usize,
    ) {
        let mut guard =
            rt::room!(__exception_guard_exceptions<vector_pair_GenericCallable_ptr_string___destroy_vector>);
        __Cr___make_exception_guard_T_135_f6fbb::<vector_pair_GenericCallable_ptr_string___destroy_vector>(
            &raw mut guard,
            vector_pair_GenericCallable_ptr_string___destroy_vector::new(this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__Cr___vallocate_usize_eafc9(this, __n);
            Self::__construct_at_end_a4e3(this, __first, __last, __n);
        }
        __exception_guard_exceptions::<vector_pair_GenericCallable_ptr_string___destroy_vector>::__complete(
            &raw mut guard,
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_pair_GenericCallable_ptr_string_ptr(
        this: *mut Self,
        __new_last: *mut pair_GenericCallable_ptr_string,
    ) {
        let mut soon_to_be_end: *mut pair_GenericCallable_ptr_string =
            __vector_layout_9387::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<pair_GenericCallable_ptr_string>>::__Cr_destroy_T_T_372_477a5::<
                *mut GenericCallable,
            >(*__vector_layout_9387::__alloc(&raw mut (*this).__layout_), soon_to_be_end);
        }
        __vector_layout_9387::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_a4e3(
        this: *mut Self,
        __first: *const pair_GenericCallable_ptr_string,
        __last: *const pair_GenericCallable_ptr_string,
        __n: usize,
    ) {
        let mut tx: vector_pair_GenericCallable_ptr_string__ConstructTransaction =
            vector_pair_GenericCallable_ptr_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_0be2(
            __vector_layout_9387::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_pair_GenericCallable_ptr_string(
        this: *mut Self,
        __args: *mut pair_GenericCallable_ptr_string,
    ) -> *mut pair_GenericCallable_ptr_string {
        rt::local!(v, __Cr___split_buffer_03b59<pair_GenericCallable_ptr_string>);
        __Cr___split_buffer_03b59::<pair_GenericCallable_ptr_string>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_9387::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut pair_GenericCallable_ptr_string =
            __split_buffer_size_layout_5661::end(v as *mut __split_buffer_size_layout_5661);
        allocator_traits::<allocator<pair_GenericCallable_ptr_string>>::construct_98b0(
            *__vector_layout_9387::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5661::__set_sentinel(v as *mut __split_buffer_size_layout_5661, end);
        __vector_layout_9387::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<pair_GenericCallable_ptr_string>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_pair_GenericCallable_ptr_string(
        this: *mut Self,
        __args: *mut pair_GenericCallable_ptr_string,
    ) -> *mut pair_GenericCallable_ptr_string {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_GenericCallable_ptr_string>>::construct_98b0(
                *__vector_layout_9387::__alloc(&raw mut (*this).__layout_),
                __vector_layout_9387::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_9387::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_pair_GenericCallable_ptr_string(this, __args);
        }
        __vector_layout_9387::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_unique_ptr_InstanceTypeTree {
    #[inline]
    pub unsafe fn __Cr_dtor_1356d(this: *mut Self) {
        vector_unique_ptr_InstanceTypeTree___destroy_vector::__Cr_call_bdde5(
            &mut vector_unique_ptr_InstanceTypeTree___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_1bb6e(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_InstanceTypeTree_ptr(
            this,
            __vector_layout_cefe::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_InstanceTypeTree_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_InstanceTypeTree,
    ) {
        let mut soon_to_be_end: *mut unique_ptr_InstanceTypeTree =
            __vector_layout_cefe::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_InstanceTypeTree>>::destroy_unique_ptr_InstanceTypeTree_0(
                *__vector_layout_cefe::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_cefe::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_AggregateType {
    #[inline]
    pub unsafe fn __Cr_dtor_eba4d(this: *mut Self) {
        vector_unique_ptr_AggregateType___destroy_vector::__Cr_call_1c3ce(
            &mut vector_unique_ptr_AggregateType___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_bf2f9(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_AggregateType_ptr(
            this,
            __vector_layout_aea8::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_AggregateType_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_AggregateType,
    ) {
        let mut soon_to_be_end: *mut unique_ptr_AggregateType =
            __vector_layout_aea8::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_AggregateType>>::destroy_unique_ptr_AggregateType_0(
                *__vector_layout_aea8::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_aea8::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_AstNode {
    #[inline]
    pub unsafe fn __Cr_dtor_90f8d(this: *mut Self) {
        vector_unique_ptr_AstNode___destroy_vector::__Cr_call_490e2(
            &mut vector_unique_ptr_AstNode___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_48966(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_AstNode_ptr(
            this,
            __vector_layout_ff80::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_AstNode_ptr(this: *mut Self, __new_last: *mut unique_ptr_AstNode) {
        let mut soon_to_be_end: *mut unique_ptr_AstNode = __vector_layout_ff80::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_AstNode>>::destroy_unique_ptr_AstNode_0(
                *__vector_layout_ff80::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_ff80::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_Binding_LocalLabel {
    #[inline]
    pub unsafe fn __Cr_dtor_d7ab2(this: *mut Self) {
        vector_unique_ptr_Binding_LocalLabel___destroy_vector::__Cr_call_b0c45(
            &mut vector_unique_ptr_Binding_LocalLabel___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_e63de(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_Binding_LocalLabel_ptr(
            this,
            __vector_layout_dc1c::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_Binding_LocalLabel_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_Binding_LocalLabel,
    ) {
        let mut soon_to_be_end: *mut unique_ptr_Binding_LocalLabel =
            __vector_layout_dc1c::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_Binding_LocalLabel>>::destroy_unique_ptr_Binding_LocalLabel_0(
                *__vector_layout_dc1c::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_dc1c::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_Binding_LocalValue {
    #[inline]
    pub unsafe fn __Cr_dtor_f8320(this: *mut Self) {
        vector_unique_ptr_Binding_LocalValue___destroy_vector::__Cr_call_bcb37(
            &mut vector_unique_ptr_Binding_LocalValue___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_cca43(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_Binding_LocalValue_ptr(
            this,
            __vector_layout_abed::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_Binding_LocalValue_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_Binding_LocalValue,
    ) {
        let mut soon_to_be_end: *mut unique_ptr_Binding_LocalValue =
            __vector_layout_abed::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_Binding_LocalValue>>::destroy_unique_ptr_Binding_LocalValue_0(
                *__vector_layout_abed::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_abed::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_BitFieldStructType {
    #[inline]
    pub unsafe fn __Cr_dtor_d8f18(this: *mut Self) {
        vector_unique_ptr_BitFieldStructType___destroy_vector::__Cr_call_f4789(
            &mut vector_unique_ptr_BitFieldStructType___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_06ea0(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_BitFieldStructType_ptr(
            this,
            __vector_layout_a736::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_BitFieldStructType_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_BitFieldStructType,
    ) {
        let mut soon_to_be_end: *mut unique_ptr_BitFieldStructType =
            __vector_layout_a736::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_BitFieldStructType>>::destroy_unique_ptr_BitFieldStructType_0(
                *__vector_layout_a736::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_a736::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_Declarable {
    #[inline]
    pub unsafe fn __Cr_dtor_b90af(this: *mut Self) {
        vector_unique_ptr_Declarable___destroy_vector::__Cr_call_69fd3(
            &mut vector_unique_ptr_Declarable___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_7b008(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_Declarable_ptr(
            this,
            __vector_layout_7e5b::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_Declarable_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_Declarable,
    ) {
        let mut soon_to_be_end: *mut unique_ptr_Declarable =
            __vector_layout_7e5b::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_Declarable>>::destroy_unique_ptr_Declarable_0(
                *__vector_layout_7e5b::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_7e5b::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_Namespace {
    #[inline]
    pub unsafe fn __Cr_dtor_ff921(this: *mut Self) {
        vector_unique_ptr_Namespace___destroy_vector::__Cr_call_d1473(
            &mut vector_unique_ptr_Namespace___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_dc032(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_Namespace_ptr(
            this,
            __vector_layout_1780::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_Namespace_ptr(
        this: *mut Self,
        __new_last: *mut unique_ptr_Namespace,
    ) {
        let mut soon_to_be_end: *mut unique_ptr_Namespace = __vector_layout_1780::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_Namespace>>::destroy_unique_ptr_Namespace_0(
                *__vector_layout_1780::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_1780::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_Rule {
    #[inline]
    pub unsafe fn __Cr_dtor_73578(this: *mut Self) {
        vector_unique_ptr_Rule___destroy_vector::__Cr_call_cb895(&mut vector_unique_ptr_Rule___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn __Cr_clear_34ae9(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_Rule_ptr(
            this,
            __vector_layout_unique_ptr_Rule_f1fb::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_Rule_ptr(this: *mut Self, __new_last: *mut unique_ptr_Rule) {
        let mut soon_to_be_end: *mut unique_ptr_Rule =
            __vector_layout_unique_ptr_Rule_f1fb::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_Rule>>::destroy_unique_ptr_Rule_0(
                *__vector_layout_unique_ptr_Rule_f1fb::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_unique_ptr_Rule_f1fb::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_Symbol {
    #[inline]
    pub unsafe fn __Cr_dtor_15ee5(this: *mut Self) {
        vector_unique_ptr_Symbol___destroy_vector::__Cr_call_6e35a(
            &mut vector_unique_ptr_Symbol___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_83845(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_Symbol_ptr(
            this,
            __vector_layout_5157::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_Symbol_ptr(this: *mut Self, __new_last: *mut unique_ptr_Symbol) {
        let mut soon_to_be_end: *mut unique_ptr_Symbol = __vector_layout_5157::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_Symbol>>::destroy_unique_ptr_Symbol_0(
                *__vector_layout_5157::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_5157::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_unique_ptr_Type {
    #[inline]
    pub unsafe fn __Cr_dtor_042be(this: *mut Self) {
        vector_unique_ptr_Type___destroy_vector::__Cr_call_0e90e(&mut vector_unique_ptr_Type___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn __Cr_clear_2c65f(this: *mut Self) {
        Self::__base_destruct_at_end_unique_ptr_Type_ptr(
            this,
            __vector_layout_unique_ptr_Type_a47b::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_unique_ptr_Type_ptr(this: *mut Self, __new_last: *mut unique_ptr_Type) {
        let mut soon_to_be_end: *mut unique_ptr_Type =
            __vector_layout_unique_ptr_Type_a47b::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<unique_ptr_Type>>::destroy_unique_ptr_Type_0(
                *__vector_layout_unique_ptr_Type_a47b::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_unique_ptr_Type_a47b::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_vector_string {
    #[inline]
    pub unsafe fn __Cr_dtor_037c1(this: *mut Self) {
        vector_vector_string___destroy_vector::__Cr_call_3fbf3(&mut vector_vector_string___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_4c253(this: *mut Self) {
        Self::__base_destruct_at_end_vector_string_ptr(
            this,
            __vector_layout_vector_string_789a::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_vector_string_ptr(this: *mut Self, __new_last: *mut vector_string) {
        let mut soon_to_be_end: *mut vector_string =
            __vector_layout_vector_string_789a::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<vector_string>>::destroy_vector_string_0(
                *__vector_layout_vector_string_789a::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_vector_string_789a::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_vector_Declaration_ptr {
    #[inline]
    pub unsafe fn __Cr_dtor_326a8(this: *mut Self) {
        vector_vector_Declaration_ptr___destroy_vector::__Cr_call_bab5c(
            &mut vector_vector_Declaration_ptr___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_clear_568f9(this: *mut Self) {
        Self::__base_destruct_at_end_vector_Declaration_ptr_ptr(
            this,
            __vector_layout_a7c9::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_vector_Declaration_ptr_ptr(
        this: *mut Self,
        __new_last: *mut vector_Declaration_ptr,
    ) {
        let mut soon_to_be_end: *mut vector_Declaration_ptr =
            __vector_layout_a7c9::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<vector_Declaration_ptr>>::destroy_vector_Declaration_ptr_0(
                *__vector_layout_a7c9::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_a7c9::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }
}

impl vector_Annotation {
    #[inline]
    pub unsafe fn __Cr_dtor_29505(this: *mut Self) {
        vector_Annotation___destroy_vector::__Cr_call_cf5c2(&mut vector_Annotation___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_Annotation_ref(this: *mut Self, __x: *mut Annotation) {
        Self::emplace_back_Annotation(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_96ed3(this: *mut Self) {
        Self::__base_destruct_at_end_Annotation_ptr(
            this,
            __vector_layout_Annotation_allocator_Annotation::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_Annotation_ptr(this: *mut Self, __new_last: *mut Annotation) {
        let mut soon_to_be_end: *mut Annotation =
            __vector_layout_Annotation_allocator_Annotation::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Annotation>>::destroy_Annotation_0(
                *__vector_layout_Annotation_allocator_Annotation::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_Annotation_allocator_Annotation::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Annotation(this: *mut Self, __args: *mut Annotation) -> *mut Annotation {
        rt::local!(v, __Cr___split_buffer_03b59<Annotation>);
        __Cr___split_buffer_03b59::<Annotation>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Annotation_allocator_Annotation::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut Annotation = __split_buffer_size_layout_3f83::end(v as *mut __split_buffer_size_layout_3f83);
        allocator_traits::<allocator<Annotation>>::construct_Annotation_Annotation_0(
            *__vector_layout_Annotation_allocator_Annotation::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_3f83::__set_sentinel(v as *mut __split_buffer_size_layout_3f83, end);
        __vector_layout_Annotation_allocator_Annotation::__relocate___split_buffer_Annotation_5436_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Annotation(this: *mut Self, __args: *mut Annotation) -> *mut Annotation {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Annotation>>::construct_Annotation_Annotation_0(
                *__vector_layout_Annotation_allocator_Annotation::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Annotation_allocator_Annotation::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_Annotation_allocator_Annotation::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Annotation(this, __args);
        }
        __vector_layout_Annotation_allocator_Annotation::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_BitField {
    #[inline]
    pub unsafe fn __Cr_dtor_a484e(this: *mut Self) {
        vector_BitField___destroy_vector::__Cr_call_2889d(&mut vector_BitField___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_BitField_ref(this: *mut Self, __x: *mut BitField) {
        Self::emplace_back_BitField(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_0933f(this: *mut Self) {
        Self::__base_destruct_at_end_BitField_ptr(
            this,
            __vector_layout_BitField_allocator_BitField::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_BitField_ptr(this: *mut Self, __new_last: *mut BitField) {
        let mut soon_to_be_end: *mut BitField =
            __vector_layout_BitField_allocator_BitField::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<BitField>>::destroy_BitField_0(
                *__vector_layout_BitField_allocator_BitField::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_BitField_allocator_BitField::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_BitField(this: *mut Self, __args: *mut BitField) -> *mut BitField {
        rt::local!(v, __Cr___split_buffer_03b59<BitField>);
        __Cr___split_buffer_03b59::<BitField>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_BitField_allocator_BitField::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut BitField = __split_buffer_size_layout_97b6::end(v as *mut __split_buffer_size_layout_97b6);
        allocator_traits::<allocator<BitField>>::construct_BitField_BitField_0(
            *__vector_layout_BitField_allocator_BitField::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_97b6::__set_sentinel(v as *mut __split_buffer_size_layout_97b6, end);
        __vector_layout_BitField_allocator_BitField::__relocate___split_buffer_BitField_3401_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_BitField(this: *mut Self, __args: *mut BitField) -> *mut BitField {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<BitField>>::construct_BitField_BitField_0(
                *__vector_layout_BitField_allocator_BitField::__alloc(&raw mut (*this).__layout_),
                __vector_layout_BitField_allocator_BitField::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_BitField_allocator_BitField::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_BitField(this, __args);
        }
        __vector_layout_BitField_allocator_BitField::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_ClassFieldExpression {
    #[inline]
    pub unsafe fn __Cr_dtor_c5cec(this: *mut Self) {
        vector_ClassFieldExpression___destroy_vector::__Cr_call_d7cf0(
            &mut vector_ClassFieldExpression___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_vector_ClassFieldExpression_ref_31d4c(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_vector_ClassFieldExpression_ref(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn assign_const_ClassFieldExpression_ptr_0(
        this: *mut Self,
        __first: *const ClassFieldExpression,
        __last: *const ClassFieldExpression,
    ) {
        Self::__assign_with_size_e8a0(
            this,
            __first,
            __last,
            __Cr_distance_T_T_73_8171f::<ClassFieldExpression>(__first, __last),
        );
    }

    #[inline]
    pub unsafe fn __Cr_push_back_ClassFieldExpression_ref_00eb4(this: *mut Self, __x: *const ClassFieldExpression) {
        Self::emplace_back_ClassFieldExpression_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_push_back_ClassFieldExpression_ref_d8513(this: *mut Self, __x: *mut ClassFieldExpression) {
        Self::emplace_back_ClassFieldExpression(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_35783(this: *mut Self) {
        Self::__base_destruct_at_end_ClassFieldExpression_ptr(
            this,
            __vector_layout_cee8::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ClassFieldExpression_ptr(this: *mut Self, __new_last: *mut ClassFieldExpression) {
        Self::__base_destruct_at_end_ClassFieldExpression_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_ClassFieldExpression_ptr(
        this: *mut Self,
        __new_last: *mut ClassFieldExpression,
    ) {
        let mut soon_to_be_end: *mut ClassFieldExpression = __vector_layout_cee8::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<ClassFieldExpression>>::destroy_ClassFieldExpression_0(
                *__vector_layout_cee8::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_cee8::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_7f166(this: *mut Self) {
        if !__vector_layout_cee8::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_35783(this);
            allocator_traits::<allocator<ClassFieldExpression>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_cee8::__alloc(&raw mut (*this).__layout_),
                __vector_layout_cee8::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_cee8::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_42d3(
        this: *mut Self,
        __first: *const ClassFieldExpression,
        __last: *const ClassFieldExpression,
        __n: usize,
    ) {
        let mut tx: vector_ClassFieldExpression__ConstructTransaction =
            vector_ClassFieldExpression__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_22b5(
            __vector_layout_cee8::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __move_assign_vector_ClassFieldExpression_ref(
        this: *mut Self,
        __c: *mut Self,
        p2: integral_constant<bool>,
    ) {
        Self::__Cr___vdeallocate_7f166(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_cee8::__move_assign_without_allocator(&raw mut (*this).__layout_, &raw mut (*__c).__layout_);
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_vector_ClassFieldExpression_ref_52805(this: *mut Self, __x: *const Self) -> *mut Self {
        if this as *const Self != __x {
            Self::assign_const_ClassFieldExpression_ptr_0(
                this,
                __vector_layout_cee8::__begin_ptr_const(&raw const (*__x).__layout_),
                __vector_layout_cee8::__end_ptr_const(&raw const (*__x).__layout_),
            );
        }
        this
    }

    #[inline]
    pub unsafe fn __assign_with_size_e8a0(
        this: *mut Self,
        __first: *const ClassFieldExpression,
        __last: *const ClassFieldExpression,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size: usize = Self::size(this);
            if new_size > size {
                let mid = __copy_n_d3fc(
                    __first,
                    size as isize,
                    __vector_layout_cee8::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__construct_at_end_42d3(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m =
                    __copy_c4f8(__first, __last, __vector_layout_cee8::__begin_ptr(&raw mut (*this).__layout_)).__out_;
                Self::__destruct_at_end_ClassFieldExpression_ptr(this, m);
            }
        } else {
            Self::__Cr___vdeallocate_7f166(this);
            Self::__Cr___vallocate_usize_eafc9(this, Self::__Cr___recommend_usize_const_5b00f(this, new_size));
            Self::__construct_at_end_42d3(this, __first, __last, new_size);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ClassFieldExpression_ref(
        this: *mut Self,
        __args: *const ClassFieldExpression,
    ) -> *mut ClassFieldExpression {
        rt::local!(v, __Cr___split_buffer_03b59<ClassFieldExpression>);
        __Cr___split_buffer_03b59::<ClassFieldExpression>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_cee8::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut ClassFieldExpression =
            __split_buffer_size_layout_1150::end(v as *mut __split_buffer_size_layout_1150);
        allocator_traits::<allocator<ClassFieldExpression>>::construct_9e27(
            *__vector_layout_cee8::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_1150::__set_sentinel(v as *mut __split_buffer_size_layout_1150, end);
        __vector_layout_cee8::__relocate___split_buffer_7504_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ClassFieldExpression(
        this: *mut Self,
        __args: *mut ClassFieldExpression,
    ) -> *mut ClassFieldExpression {
        rt::local!(v, __Cr___split_buffer_03b59<ClassFieldExpression>);
        __Cr___split_buffer_03b59::<ClassFieldExpression>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_cee8::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut ClassFieldExpression =
            __split_buffer_size_layout_1150::end(v as *mut __split_buffer_size_layout_1150);
        allocator_traits::<allocator<ClassFieldExpression>>::construct_cf45(
            *__vector_layout_cee8::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_1150::__set_sentinel(v as *mut __split_buffer_size_layout_1150, end);
        __vector_layout_cee8::__relocate___split_buffer_7504_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_ClassFieldExpression_ref(
        this: *mut Self,
        __args: *const ClassFieldExpression,
    ) -> *mut ClassFieldExpression {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<ClassFieldExpression>>::construct_9e27(
                *__vector_layout_cee8::__alloc(&raw mut (*this).__layout_),
                __vector_layout_cee8::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_cee8::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_ClassFieldExpression_ref(this, __args);
        }
        __vector_layout_cee8::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_ClassFieldExpression(
        this: *mut Self,
        __args: *mut ClassFieldExpression,
    ) -> *mut ClassFieldExpression {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<ClassFieldExpression>>::construct_cf45(
                *__vector_layout_cee8::__alloc(&raw mut (*this).__layout_),
                __vector_layout_cee8::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_cee8::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_ClassFieldExpression(this, __args);
        }
        __vector_layout_cee8::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_ConditionalAnnotation {
    #[inline]
    pub unsafe fn __Cr_dtor_33926(this: *mut Self) {
        vector_ConditionalAnnotation___destroy_vector::__Cr_call_712ff(
            &mut vector_ConditionalAnnotation___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn ctor_vector_ConditionalAnnotation_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_f4ac::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<ConditionalAnnotation>>::select_on_container_copy_construction(
                *__vector_layout_f4ac::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_9da0(
            this,
            __vector_layout_f4ac::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_f4ac::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn assign_f58c(
        this: *mut Self,
        __first: *const ConditionalAnnotation,
        __last: *const ConditionalAnnotation,
    ) {
        Self::__assign_with_size_2849(
            this,
            __first,
            __last,
            __Cr_distance_T_T_73_8171f::<ConditionalAnnotation>(__first, __last),
        );
    }

    #[inline]
    pub unsafe fn push_back_ConditionalAnnotation_ref(this: *mut Self, __x: *mut ConditionalAnnotation) {
        Self::emplace_back_ConditionalAnnotation(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_11953(this: *mut Self) {
        Self::__base_destruct_at_end_ConditionalAnnotation_ptr(
            this,
            __vector_layout_f4ac::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_9da0(
        this: *mut Self,
        __first: *const ConditionalAnnotation,
        __last: *const ConditionalAnnotation,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_exceptions<vector_ConditionalAnnotation___destroy_vector>);
        __Cr___make_exception_guard_T_135_f6fbb::<vector_ConditionalAnnotation___destroy_vector>(
            &raw mut guard,
            vector_ConditionalAnnotation___destroy_vector::new(this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__Cr___vallocate_usize_eafc9(this, __n);
            Self::__construct_at_end_7dd5(this, __first, __last, __n);
        }
        __exception_guard_exceptions::<vector_ConditionalAnnotation___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __destruct_at_end_ConditionalAnnotation_ptr(this: *mut Self, __new_last: *mut ConditionalAnnotation) {
        Self::__base_destruct_at_end_ConditionalAnnotation_ptr(this, __new_last);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_ConditionalAnnotation_ptr(
        this: *mut Self,
        __new_last: *mut ConditionalAnnotation,
    ) {
        let mut soon_to_be_end: *mut ConditionalAnnotation =
            __vector_layout_f4ac::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<ConditionalAnnotation>>::destroy_ConditionalAnnotation_0(
                *__vector_layout_f4ac::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_f4ac::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_c1c75(this: *mut Self) {
        if !__vector_layout_f4ac::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_11953(this);
            allocator_traits::<allocator<ConditionalAnnotation>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_f4ac::__alloc(&raw mut (*this).__layout_),
                __vector_layout_f4ac::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_f4ac::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_7dd5(
        this: *mut Self,
        __first: *const ConditionalAnnotation,
        __last: *const ConditionalAnnotation,
        __n: usize,
    ) {
        let mut tx: vector_ConditionalAnnotation__ConstructTransaction =
            vector_ConditionalAnnotation__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_8f84(
            __vector_layout_f4ac::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn op_assign_vector_ConditionalAnnotation_ref(this: *mut Self, __x: *const Self) -> *mut Self {
        if this as *const Self != __x {
            Self::assign_f58c(
                this,
                __vector_layout_f4ac::__begin_ptr_const(&raw const (*__x).__layout_),
                __vector_layout_f4ac::__end_ptr_const(&raw const (*__x).__layout_),
            );
        }
        this
    }

    #[inline]
    pub unsafe fn __assign_with_size_2849(
        this: *mut Self,
        __first: *const ConditionalAnnotation,
        __last: *const ConditionalAnnotation,
        __n: isize,
    ) {
        let new_size = __n as usize;
        if new_size <= Self::capacity(this) {
            let size: usize = Self::size(this);
            if new_size > size {
                let mid = __copy_n_8720(
                    __first,
                    size as isize,
                    __vector_layout_f4ac::__begin_ptr(&raw mut (*this).__layout_),
                )
                .__in_;
                Self::__construct_at_end_7dd5(this, mid, __last, new_size.wrapping_sub(size));
            } else {
                let m =
                    __copy_fa9f(__first, __last, __vector_layout_f4ac::__begin_ptr(&raw mut (*this).__layout_)).__out_;
                Self::__destruct_at_end_ConditionalAnnotation_ptr(this, m);
            }
        } else {
            Self::__Cr___vdeallocate_c1c75(this);
            Self::__Cr___vallocate_usize_eafc9(this, Self::__Cr___recommend_usize_const_5b00f(this, new_size));
            Self::__construct_at_end_7dd5(this, __first, __last, new_size);
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ConditionalAnnotation(
        this: *mut Self,
        __args: *mut ConditionalAnnotation,
    ) -> *mut ConditionalAnnotation {
        rt::local!(v, __Cr___split_buffer_03b59<ConditionalAnnotation>);
        __Cr___split_buffer_03b59::<ConditionalAnnotation>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_f4ac::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut ConditionalAnnotation =
            __split_buffer_size_layout_5929::end(v as *mut __split_buffer_size_layout_5929);
        allocator_traits::<allocator<ConditionalAnnotation>>::construct_c359(
            *__vector_layout_f4ac::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5929::__set_sentinel(v as *mut __split_buffer_size_layout_5929, end);
        __vector_layout_f4ac::__relocate___split_buffer_02ac_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_ConditionalAnnotation(
        this: *mut Self,
        __args: *mut ConditionalAnnotation,
    ) -> *mut ConditionalAnnotation {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<ConditionalAnnotation>>::construct_c359(
                *__vector_layout_f4ac::__alloc(&raw mut (*this).__layout_),
                __vector_layout_f4ac::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_f4ac::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_ConditionalAnnotation(this, __args);
        }
        __vector_layout_f4ac::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_EnumDescription {
    #[inline]
    pub unsafe fn __Cr_dtor_4f8d8(this: *mut Self) {
        vector_EnumDescription___destroy_vector::__Cr_call_b5ac4(&mut vector_EnumDescription___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn push_back_EnumDescription_ref(this: *mut Self, __x: *mut EnumDescription) {
        Self::emplace_back_EnumDescription(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_1fad6(this: *mut Self) {
        Self::__base_destruct_at_end_EnumDescription_ptr(
            this,
            __vector_layout_EnumDescription_4920::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_EnumDescription_ptr(this: *mut Self, __new_last: *mut EnumDescription) {
        let mut soon_to_be_end: *mut EnumDescription =
            __vector_layout_EnumDescription_4920::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<EnumDescription>>::destroy_EnumDescription_0(
                *__vector_layout_EnumDescription_4920::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_EnumDescription_4920::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_EnumDescription(
        this: *mut Self,
        __args: *mut EnumDescription,
    ) -> *mut EnumDescription {
        rt::local!(v, __Cr___split_buffer_03b59<EnumDescription>);
        __Cr___split_buffer_03b59::<EnumDescription>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_EnumDescription_4920::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut EnumDescription =
            __split_buffer_size_layout_05c1::end(v as *mut __split_buffer_size_layout_05c1);
        allocator_traits::<allocator<EnumDescription>>::construct_EnumDescription_94f3(
            *__vector_layout_EnumDescription_4920::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_05c1::__set_sentinel(v as *mut __split_buffer_size_layout_05c1, end);
        __vector_layout_EnumDescription_4920::__relocate___split_buffer_EnumDescription_4f31_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_EnumDescription(this: *mut Self, __args: *mut EnumDescription) -> *mut EnumDescription {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<EnumDescription>>::construct_EnumDescription_94f3(
                *__vector_layout_EnumDescription_4920::__alloc(&raw mut (*this).__layout_),
                __vector_layout_EnumDescription_4920::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_EnumDescription_4920::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_EnumDescription(this, __args);
        }
        __vector_layout_EnumDescription_4920::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_Entry_27391 {
    #[inline]
    pub unsafe fn __Cr_dtor_0fcbc(this: *mut Self) {
        __Cr_vector_Entry___destroy_vector_25e97::__Cr_call_4af3e(&mut __Cr_vector_Entry___destroy_vector_25e97::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn __Cr_clear_6639f(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_Entry_ptr_ec376(
            this,
            __Cr___vector_layout_Entry_allocator_Entry_db9b2::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_Entry_ptr_ec376(this: *mut Self, __new_last: *mut EnumDescription_Entry) {
        let mut soon_to_be_end: *mut EnumDescription_Entry =
            __Cr___vector_layout_Entry_allocator_Entry_db9b2::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<EnumDescription_Entry>>::__Cr_destroy_Entry_0_allocator_Entry_ref_Entry_ptr_372_13c71(*__Cr___vector_layout_Entry_allocator_Entry_db9b2::__alloc(&raw mut (*this).__layout_), soon_to_be_end);
        }
        __Cr___vector_layout_Entry_allocator_Entry_db9b2::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_string_ref(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut basic_string<i8>,
    ) -> *mut EnumDescription_Entry {
        rt::local!(v, __Cr___split_buffer_03b59<EnumDescription_Entry>);
        __Cr___split_buffer_03b59::<EnumDescription_Entry>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_Entry_allocator_Entry_db9b2::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut EnumDescription_Entry =
            __split_buffer_size_layout_662f::end(v as *mut __split_buffer_size_layout_662f);
        allocator_traits::<allocator<EnumDescription_Entry>>::construct_Entry_string_string_ref_0(
            *__Cr___vector_layout_Entry_allocator_Entry_db9b2::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_662f::__set_sentinel(v as *mut __split_buffer_size_layout_662f, end);
        __Cr___vector_layout_Entry_allocator_Entry_db9b2::__relocate___split_buffer_Entry_fb97_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_string_ref(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut basic_string<i8>,
    ) -> *mut EnumDescription_Entry {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<EnumDescription_Entry>>::construct_Entry_string_string_ref_0(
                *__Cr___vector_layout_Entry_allocator_Entry_db9b2::__alloc(&raw mut (*this).__layout_),
                __Cr___vector_layout_Entry_allocator_Entry_db9b2::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __Cr___vector_layout_Entry_allocator_Entry_db9b2::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_string_string_ref(this, __args, __args_2);
        }
        __Cr___vector_layout_Entry_allocator_Entry_db9b2::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_EnumEntry {
    #[inline]
    pub unsafe fn __Cr_dtor_cc98d(this: *mut Self) {
        vector_EnumEntry___destroy_vector::__Cr_call_bde85(&mut vector_EnumEntry___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn op_assign_vector_EnumEntry_ref(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_vector_EnumEntry_ref(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn push_back_EnumEntry_ref(this: *mut Self, __x: *mut EnumEntry) {
        Self::emplace_back_EnumEntry(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_b32a9(this: *mut Self) {
        Self::__base_destruct_at_end_EnumEntry_ptr(
            this,
            __vector_layout_EnumEntry_allocator_EnumEntry::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_EnumEntry_ptr(this: *mut Self, __new_last: *mut EnumEntry) {
        let mut soon_to_be_end: *mut EnumEntry =
            __vector_layout_EnumEntry_allocator_EnumEntry::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<EnumEntry>>::destroy_EnumEntry_0(
                *__vector_layout_EnumEntry_allocator_EnumEntry::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_EnumEntry_allocator_EnumEntry::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_3b0ea(this: *mut Self) {
        if !__vector_layout_EnumEntry_allocator_EnumEntry::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_b32a9(this);
            allocator_traits::<allocator<EnumEntry>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_EnumEntry_allocator_EnumEntry::__alloc(&raw mut (*this).__layout_),
                __vector_layout_EnumEntry_allocator_EnumEntry::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_EnumEntry_allocator_EnumEntry::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __move_assign_vector_EnumEntry_ref(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr___vdeallocate_3b0ea(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_EnumEntry_allocator_EnumEntry::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_EnumEntry(this: *mut Self, __args: *mut EnumEntry) -> *mut EnumEntry {
        rt::local!(v, __Cr___split_buffer_03b59<EnumEntry>);
        __Cr___split_buffer_03b59::<EnumEntry>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_EnumEntry_allocator_EnumEntry::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut EnumEntry = __split_buffer_size_layout_56bd::end(v as *mut __split_buffer_size_layout_56bd);
        allocator_traits::<allocator<EnumEntry>>::construct_EnumEntry_EnumEntry_0(
            *__vector_layout_EnumEntry_allocator_EnumEntry::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_56bd::__set_sentinel(v as *mut __split_buffer_size_layout_56bd, end);
        __vector_layout_EnumEntry_allocator_EnumEntry::__relocate___split_buffer_EnumEntry_2e1e_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_EnumEntry(this: *mut Self, __args: *mut EnumEntry) -> *mut EnumEntry {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<EnumEntry>>::construct_EnumEntry_EnumEntry_0(
                *__vector_layout_EnumEntry_allocator_EnumEntry::__alloc(&raw mut (*this).__layout_),
                __vector_layout_EnumEntry_allocator_EnumEntry::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_EnumEntry_allocator_EnumEntry::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_EnumEntry(this, __args);
        }
        __vector_layout_EnumEntry_allocator_EnumEntry::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Field {
    #[inline]
    pub unsafe fn __Cr_dtor_b4e73(this: *mut Self) {
        vector_Field___destroy_vector::__Cr_call_c5ee3(&mut vector_Field___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn op_assign_vector_Field_ref(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_vector_Field_ref(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn __Cr_push_back_Field_ref_3bafa(this: *mut Self, __x: *const Field) {
        Self::emplace_back_Field_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_push_back_Field_ref_e4073(this: *mut Self, __x: *mut Field) {
        Self::emplace_back_Field(this, __x);
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_Field_ptr_0(
        this: *mut Self,
        __position: __wrap_iter<*const Field>,
        __first: __wrap_iter<*const Field>,
        __last: __wrap_iter<*const Field>,
    ) -> __wrap_iter<*mut Field> {
        Self::__insert_with_size_287c(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_c1179::<Field>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __Cr_clear_c94e9(this: *mut Self) {
        Self::__base_destruct_at_end_Field_ptr(
            this,
            __vector_layout_Field_allocator_Field::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_1e32(
        this: *mut Self,
        __first: __wrap_iter<*const Field>,
        __n: isize,
        __position: *mut Field,
    ) {
        __copy_n_2ded(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_Field_ptr(this: *mut Self, __new_last: *mut Field) {
        let mut soon_to_be_end: *mut Field =
            __vector_layout_Field_allocator_Field::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Field>>::destroy_Field_0(
                *__vector_layout_Field_allocator_Field::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_Field_allocator_Field::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_cfd86(this: *mut Self) {
        if !__vector_layout_Field_allocator_Field::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_c94e9(this);
            allocator_traits::<allocator<Field>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_Field_allocator_Field::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Field_allocator_Field::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_Field_allocator_Field::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_a7e3(
        this: *mut Self,
        __first: __wrap_iter<*const Field>,
        __last: __wrap_iter<*const Field>,
        __n: usize,
    ) {
        let mut tx: vector_Field__ConstructTransaction =
            vector_Field__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_allocator_Field_d7aa(
            __vector_layout_Field_allocator_Field::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __move_assign_vector_Field_ref(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr___vdeallocate_cfd86(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_Field_allocator_Field::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Field_ref(this: *mut Self, __args: *const Field) -> *mut Field {
        rt::local!(v, __Cr___split_buffer_03b59<Field>);
        __Cr___split_buffer_03b59::<Field>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Field_allocator_Field::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut Field = __split_buffer_size_layout_d14c::end(v as *mut __split_buffer_size_layout_d14c);
        allocator_traits::<allocator<Field>>::construct_Field_Field_ref_0(
            *__vector_layout_Field_allocator_Field::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_d14c::__set_sentinel(v as *mut __split_buffer_size_layout_d14c, end);
        __vector_layout_Field_allocator_Field::__relocate___split_buffer_Field_3beb_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Field(this: *mut Self, __args: *mut Field) -> *mut Field {
        rt::local!(v, __Cr___split_buffer_03b59<Field>);
        __Cr___split_buffer_03b59::<Field>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Field_allocator_Field::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut Field = __split_buffer_size_layout_d14c::end(v as *mut __split_buffer_size_layout_d14c);
        allocator_traits::<allocator<Field>>::construct_Field_Field_0(
            *__vector_layout_Field_allocator_Field::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_d14c::__set_sentinel(v as *mut __split_buffer_size_layout_d14c, end);
        __vector_layout_Field_allocator_Field::__relocate___split_buffer_Field_3beb_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Field_ref(this: *mut Self, __args: *const Field) -> *mut Field {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Field>>::construct_Field_Field_ref_0(
                *__vector_layout_Field_allocator_Field::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Field_allocator_Field::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_Field_allocator_Field::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Field_ref(this, __args);
        }
        __vector_layout_Field_allocator_Field::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_Field(this: *mut Self, __args: *mut Field) -> *mut Field {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Field>>::construct_Field_Field_0(
                *__vector_layout_Field_allocator_Field::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Field_allocator_Field::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_Field_allocator_Field::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Field(this, __args);
        }
        __vector_layout_Field_allocator_Field::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __move_range_Field_ptr(
        this: *mut Self,
        __from_s: *mut Field,
        __from_e: *mut Field,
        __to: *mut Field,
    ) {
        let old_last: *mut Field = __vector_layout_Field_allocator_Field::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx: vector_Field__ConstructTransaction =
                vector_Field__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, rt::ptr_diff(__from_e, i) as usize);
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<Field>>::construct_Field_Field_0(
                    *__vector_layout_Field_allocator_Field::__alloc(&raw mut (*this).__layout_),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_Field_ptr_Field_ptr(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __insert_with_size_287c(
        this: *mut Self,
        __position: __wrap_iter<*const Field>,
        __first: __wrap_iter<*const Field>,
        __last: __wrap_iter<*const Field>,
        __n: isize,
    ) -> __wrap_iter<*mut Field> {
        let mut p: *mut Field = __vector_layout_Field_allocator_Field::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<Field>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= __vector_layout_Field_allocator_Field::__remaining_capacity(&raw const (*this).__layout_) as isize
            {
                let end: *mut Field = __vector_layout_Field_allocator_Field::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m: __wrap_iter<*const Field> = __Cr_next_T_isize_28_0b063::<Field>(__first, dx);
                    Self::__construct_at_end_a7e3(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_Field_ptr(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_1e32(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_Field_ptr(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_1e32(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<Field>);
                __Cr___split_buffer_03b59::<Field>::__Cr_ctor_usize_usize_T_95699(
                    v,
                    Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_Field_allocator_Field::__begin_ptr(&raw mut (*this).__layout_))
                        as usize,
                    *__vector_layout_Field_allocator_Field::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<Field>::__construct_at_end_with_size___wrap_iter_const_Field_ptr(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_Field_allocator_Field::__relocate_with_pivot___split_buffer_Field_3beb_ref(
                    &raw mut (*this).__layout_,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector_KytheInlineMetadata {
    #[inline]
    pub unsafe fn __Cr_dtor_01089(this: *mut Self) {
        vector_KytheInlineMetadata___destroy_vector::__Cr_call_febbd(
            &mut vector_KytheInlineMetadata___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn push_back_KytheInlineMetadata_ref(this: *mut Self, __x: *mut GlobalContext_KytheInlineMetadata) {
        Self::emplace_back_KytheInlineMetadata(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_05bda(this: *mut Self) {
        Self::__base_destruct_at_end_KytheInlineMetadata_ptr(
            this,
            __vector_layout_52c1::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_KytheInlineMetadata_ptr(
        this: *mut Self,
        __new_last: *mut GlobalContext_KytheInlineMetadata,
    ) {
        let mut soon_to_be_end: *mut GlobalContext_KytheInlineMetadata =
            __vector_layout_52c1::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<GlobalContext_KytheInlineMetadata>>::destroy_KytheInlineMetadata_0(
                *__vector_layout_52c1::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_52c1::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_KytheInlineMetadata(
        this: *mut Self,
        __args: *mut GlobalContext_KytheInlineMetadata,
    ) -> *mut GlobalContext_KytheInlineMetadata {
        rt::local!(v, __Cr___split_buffer_03b59<GlobalContext_KytheInlineMetadata>);
        __Cr___split_buffer_03b59::<GlobalContext_KytheInlineMetadata>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_52c1::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut GlobalContext_KytheInlineMetadata =
            __split_buffer_size_layout_0254::end(v as *mut __split_buffer_size_layout_0254);
        allocator_traits::<allocator<GlobalContext_KytheInlineMetadata>>::construct_a497(
            *__vector_layout_52c1::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_0254::__set_sentinel(v as *mut __split_buffer_size_layout_0254, end);
        __vector_layout_52c1::__relocate___split_buffer_cdc8_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_KytheInlineMetadata(
        this: *mut Self,
        __args: *mut GlobalContext_KytheInlineMetadata,
    ) -> *mut GlobalContext_KytheInlineMetadata {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<GlobalContext_KytheInlineMetadata>>::construct_a497(
                *__vector_layout_52c1::__alloc(&raw mut (*this).__layout_),
                __vector_layout_52c1::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_52c1::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_KytheInlineMetadata(this, __args);
        }
        __vector_layout_52c1::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Instruction {
    #[inline]
    pub unsafe fn __Cr_dtor_84448(this: *mut Self) {
        vector_Instruction___destroy_vector::__Cr_call_f3038(&mut vector_Instruction___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_Instruction_ref(this: *mut Self, __x: *mut Instruction) {
        Self::emplace_back_Instruction(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_pop_back_1d285(this: *mut Self) {
        rt::check!(!Self::empty(this), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:504: libc++ Hardening assertion !empty() failed: vector::pop_back called on an empty vector\n".as_ptr()));
        allocator_traits::<allocator<Instruction>>::destroy_Instruction_0(
            *__vector_layout_Instruction_cd50::__alloc(&raw mut (*this).__layout_),
            __vector_layout_Instruction_cd50::__end_ptr(&raw mut (*this).__layout_).sub(1),
        );
        __vector_layout_Instruction_cd50::__change_size(&raw mut (*this).__layout_, -1);
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_Instruction_ptr_0(
        this: *mut Self,
        __position: __wrap_iter<*const Instruction>,
        __first: __wrap_iter<*mut Instruction>,
        __last: __wrap_iter<*mut Instruction>,
    ) -> __wrap_iter<*mut Instruction> {
        Self::__insert_with_size_8aa2(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_d2a2d::<Instruction>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __Cr_clear_fd9d8(this: *mut Self) {
        Self::__base_destruct_at_end_Instruction_ptr(
            this,
            __vector_layout_Instruction_cd50::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_5780(
        this: *mut Self,
        __first: __wrap_iter<*mut Instruction>,
        __n: isize,
        __position: *mut Instruction,
    ) {
        __copy_n_eb1e(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_Instruction_ptr(this: *mut Self, __new_last: *mut Instruction) {
        let mut soon_to_be_end: *mut Instruction =
            __vector_layout_Instruction_cd50::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Instruction>>::destroy_Instruction_0(
                *__vector_layout_Instruction_cd50::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_Instruction_cd50::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_3cb7(
        this: *mut Self,
        __first: __wrap_iter<*mut Instruction>,
        __last: __wrap_iter<*mut Instruction>,
        __n: usize,
    ) {
        let mut tx: vector_Instruction__ConstructTransaction =
            vector_Instruction__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_7f41(
            __vector_layout_Instruction_cd50::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Instruction(this: *mut Self, __args: *mut Instruction) -> *mut Instruction {
        rt::local!(v, __Cr___split_buffer_03b59<Instruction>);
        __Cr___split_buffer_03b59::<Instruction>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Instruction_cd50::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut Instruction = __split_buffer_size_layout_5ad0::end(v as *mut __split_buffer_size_layout_5ad0);
        allocator_traits::<allocator<Instruction>>::construct_allocator_Instruction_ref(
            *__vector_layout_Instruction_cd50::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5ad0::__set_sentinel(v as *mut __split_buffer_size_layout_5ad0, end);
        __vector_layout_Instruction_cd50::__relocate___split_buffer_Instruction_d9f4_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Instruction(this: *mut Self, __args: *mut Instruction) -> *mut Instruction {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Instruction>>::construct_allocator_Instruction_ref(
                *__vector_layout_Instruction_cd50::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Instruction_cd50::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_Instruction_cd50::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Instruction(this, __args);
        }
        __vector_layout_Instruction_cd50::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __move_range_Instruction_ptr(
        this: *mut Self,
        __from_s: *mut Instruction,
        __from_e: *mut Instruction,
        __to: *mut Instruction,
    ) {
        let old_last: *mut Instruction = __vector_layout_Instruction_cd50::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx: vector_Instruction__ConstructTransaction =
                vector_Instruction__ConstructTransaction::__Cr_new_T_usize_f0ae5(
                    this,
                    rt::ptr_diff(__from_e, i) as usize,
                );
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<Instruction>>::construct_allocator_Instruction_ref(
                    *__vector_layout_Instruction_cd50::__alloc(&raw mut (*this).__layout_),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_Instruction_ptr_Instruction_ptr(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __insert_with_size_8aa2(
        this: *mut Self,
        __position: __wrap_iter<*const Instruction>,
        __first: __wrap_iter<*mut Instruction>,
        __last: __wrap_iter<*mut Instruction>,
        __n: isize,
    ) -> __wrap_iter<*mut Instruction> {
        let mut p: *mut Instruction = __vector_layout_Instruction_cd50::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<Instruction>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= __vector_layout_Instruction_cd50::__remaining_capacity(&raw const (*this).__layout_) as isize {
                let end: *mut Instruction = __vector_layout_Instruction_cd50::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m: __wrap_iter<*mut Instruction> = __Cr_next_T_isize_28_989f9::<Instruction>(__first, dx);
                    Self::__construct_at_end_3cb7(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_Instruction_ptr(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_5780(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_Instruction_ptr(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_5780(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<Instruction>);
                __Cr___split_buffer_03b59::<Instruction>::__Cr_ctor_usize_usize_T_95699(
                    v,
                    Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_Instruction_cd50::__begin_ptr(&raw mut (*this).__layout_)) as usize,
                    *__vector_layout_Instruction_cd50::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<Instruction>::__construct_at_end_with_size___wrap_iter_Instruction_ptr(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_Instruction_cd50::__relocate_with_pivot___split_buffer_Instruction_d9f4_ref(
                    &raw mut (*this).__layout_,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl LabelAndTypesVector {
    #[inline]
    pub unsafe fn __Cr_dtor_c7a91(this: *mut Self) {
        LabelAndTypesVector___destroy_vector::__Cr_call_28fbd(&mut LabelAndTypesVector___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_LabelAndTypes_ref(this: *mut Self, __x: *mut LabelAndTypes) {
        Self::emplace_back_LabelAndTypes(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_aa149(this: *mut Self) {
        Self::__base_destruct_at_end_LabelAndTypes_ptr(
            this,
            __vector_layout_LabelAndTypes_b7e7::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_LabelAndTypes_ptr(this: *mut Self, __new_last: *mut LabelAndTypes) {
        let mut soon_to_be_end: *mut LabelAndTypes =
            __vector_layout_LabelAndTypes_b7e7::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<LabelAndTypes>>::destroy_LabelAndTypes_0(
                *__vector_layout_LabelAndTypes_b7e7::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_LabelAndTypes_b7e7::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_LabelAndTypes(
        this: *mut Self,
        __args: *mut LabelAndTypes,
    ) -> *mut LabelAndTypes {
        rt::local!(v, __Cr___split_buffer_03b59<LabelAndTypes>);
        __Cr___split_buffer_03b59::<LabelAndTypes>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_LabelAndTypes_b7e7::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut LabelAndTypes =
            __split_buffer_size_layout_7aaa::end(v as *mut __split_buffer_size_layout_7aaa);
        allocator_traits::<allocator<LabelAndTypes>>::construct_LabelAndTypes_LabelAndTypes_0(
            *__vector_layout_LabelAndTypes_b7e7::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_7aaa::__set_sentinel(v as *mut __split_buffer_size_layout_7aaa, end);
        __vector_layout_LabelAndTypes_b7e7::__relocate___split_buffer_LabelAndTypes_4671_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_LabelAndTypes(this: *mut Self, __args: *mut LabelAndTypes) -> *mut LabelAndTypes {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<LabelAndTypes>>::construct_LabelAndTypes_LabelAndTypes_0(
                *__vector_layout_LabelAndTypes_b7e7::__alloc(&raw mut (*this).__layout_),
                __vector_layout_LabelAndTypes_b7e7::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_LabelAndTypes_b7e7::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_LabelAndTypes(this, __args);
        }
        __vector_layout_LabelAndTypes_b7e7::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl LabelDeclarationVector {
    #[inline]
    pub unsafe fn __Cr_dtor_50f09(this: *mut Self) {
        LabelDeclarationVector___destroy_vector::__Cr_call_c342a(&mut LabelDeclarationVector___destroy_vector::new(
            this,
        ));
    }

    #[inline]
    pub unsafe fn ctor_LabelDeclarationVector_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_LabelDeclaration_7336::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<LabelDeclaration>>::select_on_container_copy_construction(
                *__vector_layout_LabelDeclaration_7336::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_605d(
            this,
            __vector_layout_LabelDeclaration_7336::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_LabelDeclaration_7336::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn push_back_LabelDeclaration_ref(this: *mut Self, __x: *const LabelDeclaration) {
        Self::emplace_back_LabelDeclaration_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_f545e(this: *mut Self) {
        Self::__base_destruct_at_end_LabelDeclaration_ptr(
            this,
            __vector_layout_LabelDeclaration_7336::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_605d(
        this: *mut Self,
        __first: *const LabelDeclaration,
        __last: *const LabelDeclaration,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_exceptions<LabelDeclarationVector___destroy_vector>);
        __Cr___make_exception_guard_T_135_f6fbb::<LabelDeclarationVector___destroy_vector>(
            &raw mut guard,
            LabelDeclarationVector___destroy_vector::new(this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__Cr___vallocate_usize_eafc9(this, __n);
            Self::__construct_at_end_646c(this, __first, __last, __n);
        }
        __exception_guard_exceptions::<LabelDeclarationVector___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_LabelDeclaration_ptr(this: *mut Self, __new_last: *mut LabelDeclaration) {
        let mut soon_to_be_end: *mut LabelDeclaration =
            __vector_layout_LabelDeclaration_7336::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<LabelDeclaration>>::destroy_LabelDeclaration_0(
                *__vector_layout_LabelDeclaration_7336::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_LabelDeclaration_7336::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_646c(
        this: *mut Self,
        __first: *const LabelDeclaration,
        __last: *const LabelDeclaration,
        __n: usize,
    ) {
        let mut tx: LabelDeclarationVector__ConstructTransaction =
            LabelDeclarationVector__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_28a3(
            __vector_layout_LabelDeclaration_7336::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_LabelDeclaration_ref(
        this: *mut Self,
        __args: *const LabelDeclaration,
    ) -> *mut LabelDeclaration {
        rt::local!(v, __Cr___split_buffer_03b59<LabelDeclaration>);
        __Cr___split_buffer_03b59::<LabelDeclaration>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_LabelDeclaration_7336::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut LabelDeclaration =
            __split_buffer_size_layout_2ffe::end(v as *mut __split_buffer_size_layout_2ffe);
        allocator_traits::<allocator<LabelDeclaration>>::construct_LabelDeclaration_109a(
            *__vector_layout_LabelDeclaration_7336::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_2ffe::__set_sentinel(v as *mut __split_buffer_size_layout_2ffe, end);
        __vector_layout_LabelDeclaration_7336::__relocate___split_buffer_LabelDeclaration_a540_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_LabelDeclaration_ref(
        this: *mut Self,
        __args: *const LabelDeclaration,
    ) -> *mut LabelDeclaration {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<LabelDeclaration>>::construct_LabelDeclaration_109a(
                *__vector_layout_LabelDeclaration_7336::__alloc(&raw mut (*this).__layout_),
                __vector_layout_LabelDeclaration_7336::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_LabelDeclaration_7336::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_LabelDeclaration_ref(this, __args);
        }
        __vector_layout_LabelDeclaration_7336::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_ParseResult {
    #[inline]
    pub unsafe fn __Cr_dtor_4071e(this: *mut Self) {
        vector_ParseResult___destroy_vector::__Cr_call_fe103(&mut vector_ParseResult___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn push_back_ParseResult_ref(this: *mut Self, __x: *mut ParseResult) {
        Self::emplace_back_ParseResult(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_da13f(this: *mut Self) {
        Self::__base_destruct_at_end_ParseResult_ptr(
            this,
            __vector_layout_ParseResult_6e89::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_ParseResult_ptr(this: *mut Self, __new_last: *mut ParseResult) {
        let mut soon_to_be_end: *mut ParseResult =
            __vector_layout_ParseResult_6e89::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<ParseResult>>::destroy_ParseResult_0(
                *__vector_layout_ParseResult_6e89::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_ParseResult_6e89::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_ParseResult(this: *mut Self, __args: *mut ParseResult) -> *mut ParseResult {
        rt::local!(v, __Cr___split_buffer_03b59<ParseResult>);
        __Cr___split_buffer_03b59::<ParseResult>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_ParseResult_6e89::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut ParseResult =
            __Cr___split_buffer_size_layout_7fc1_07fc1::end(v as *mut __Cr___split_buffer_size_layout_7fc1_07fc1);
        allocator_traits::<allocator<ParseResult>>::construct_ParseResult_ParseResult_0(
            *__vector_layout_ParseResult_6e89::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_7fc1_07fc1::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_7fc1_07fc1,
            end,
        );
        __vector_layout_ParseResult_6e89::__relocate___split_buffer_ParseResult_637d_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_ParseResult(this: *mut Self, __args: *mut ParseResult) -> *mut ParseResult {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<ParseResult>>::construct_ParseResult_ParseResult_0(
                *__vector_layout_ParseResult_6e89::__alloc(&raw mut (*this).__layout_),
                __vector_layout_ParseResult_6e89::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_ParseResult_6e89::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_ParseResult(this, __args);
        }
        __vector_layout_ParseResult_6e89::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_Signature {
    #[inline]
    pub unsafe fn __Cr_dtor_130aa(this: *mut Self) {
        vector_Signature___destroy_vector::__Cr_call_b46e3(&mut vector_Signature___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_push_back_Signature_ref_c10b2(this: *mut Self, __x: *const Signature) {
        Self::emplace_back_Signature_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_push_back_Signature_ref_4299d(this: *mut Self, __x: *mut Signature) {
        Self::emplace_back_Signature(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_e47ed(this: *mut Self) {
        Self::__base_destruct_at_end_Signature_ptr(
            this,
            __vector_layout_Signature_allocator_Signature::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_Signature_ptr(this: *mut Self, __new_last: *mut Signature) {
        let mut soon_to_be_end: *mut Signature =
            __vector_layout_Signature_allocator_Signature::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Signature>>::destroy_Signature_0(
                *__vector_layout_Signature_allocator_Signature::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_Signature_allocator_Signature::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_67fd5(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_7a50d();
            }
            rt::local!(v, __Cr___split_buffer_03b59<Signature>);
            __Cr___split_buffer_03b59::<Signature>::__Cr_ctor_usize_usize_T_95699(
                v,
                __n,
                Self::size(this),
                *__vector_layout_Signature_allocator_Signature::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_Signature_allocator_Signature::__relocate___split_buffer_Signature_f588_ref(
                &raw mut (*this).__layout_,
                v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Signature_ref(this: *mut Self, __args: *const Signature) -> *mut Signature {
        rt::local!(v, __Cr___split_buffer_03b59<Signature>);
        __Cr___split_buffer_03b59::<Signature>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Signature_allocator_Signature::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut Signature = __split_buffer_size_layout_5f2e::end(v as *mut __split_buffer_size_layout_5f2e);
        allocator_traits::<allocator<Signature>>::construct_Signature_Signature_ref_0(
            *__vector_layout_Signature_allocator_Signature::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5f2e::__set_sentinel(v as *mut __split_buffer_size_layout_5f2e, end);
        __vector_layout_Signature_allocator_Signature::__relocate___split_buffer_Signature_f588_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_Signature(this: *mut Self, __args: *mut Signature) -> *mut Signature {
        rt::local!(v, __Cr___split_buffer_03b59<Signature>);
        __Cr___split_buffer_03b59::<Signature>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Signature_allocator_Signature::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut Signature = __split_buffer_size_layout_5f2e::end(v as *mut __split_buffer_size_layout_5f2e);
        allocator_traits::<allocator<Signature>>::construct_Signature_Signature_0(
            *__vector_layout_Signature_allocator_Signature::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_5f2e::__set_sentinel(v as *mut __split_buffer_size_layout_5f2e, end);
        __vector_layout_Signature_allocator_Signature::__relocate___split_buffer_Signature_f588_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_Signature_ref(this: *mut Self, __args: *const Signature) -> *mut Signature {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Signature>>::construct_Signature_Signature_ref_0(
                *__vector_layout_Signature_allocator_Signature::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Signature_allocator_Signature::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_Signature_allocator_Signature::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Signature_ref(this, __args);
        }
        __vector_layout_Signature_allocator_Signature::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_Signature(this: *mut Self, __args: *mut Signature) -> *mut Signature {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Signature>>::construct_Signature_Signature_0(
                *__vector_layout_Signature_allocator_Signature::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Signature_allocator_Signature::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_Signature_allocator_Signature::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_Signature(this, __args);
        }
        __vector_layout_Signature_allocator_Signature::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_TorqueMessage {
    #[inline]
    pub unsafe fn __Cr_dtor_1d9fc(this: *mut Self) {
        vector_TorqueMessage___destroy_vector::__Cr_call_9e580(&mut vector_TorqueMessage___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_op_assign_vector_TorqueMessage_ref_f7a7f(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__Cr___move_assign_vector_TorqueMessage_ref_true_type_de71a(
            this,
            __x,
            rt::zeroed!(integral_constant<bool>),
        );
        this
    }

    #[inline]
    pub unsafe fn __Cr_push_back_TorqueMessage_ref_4f2ed(this: *mut Self, __x: *const TorqueMessage) {
        Self::emplace_back_TorqueMessage_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_push_back_TorqueMessage_ref_ff891(this: *mut Self, __x: *mut TorqueMessage) {
        Self::emplace_back_TorqueMessage(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_7d49f(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_TorqueMessage_ptr_cbd0f(
            this,
            __vector_layout_TorqueMessage_b263::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_TorqueMessage_ptr_cbd0f(this: *mut Self, __new_last: *mut TorqueMessage) {
        let mut soon_to_be_end: *mut TorqueMessage =
            __vector_layout_TorqueMessage_b263::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TorqueMessage>>::destroy_allocator_TorqueMessage_ref(
                *__vector_layout_TorqueMessage_b263::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_TorqueMessage_b263::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_9da94(this: *mut Self) {
        if !__vector_layout_TorqueMessage_b263::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_7d49f(this);
            allocator_traits::<allocator<TorqueMessage>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_TorqueMessage_b263::__alloc(&raw mut (*this).__layout_),
                __vector_layout_TorqueMessage_b263::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_TorqueMessage_b263::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __Cr___move_assign_vector_TorqueMessage_ref_true_type_de71a(
        this: *mut Self,
        __c: *mut Self,
        p2: integral_constant<bool>,
    ) {
        Self::__Cr___vdeallocate_9da94(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_TorqueMessage_b263::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_TorqueMessage_ref(
        this: *mut Self,
        __args: *const TorqueMessage,
    ) -> *mut TorqueMessage {
        rt::local!(v, __Cr___split_buffer_03b59<TorqueMessage>);
        __Cr___split_buffer_03b59::<TorqueMessage>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_TorqueMessage_b263::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut TorqueMessage =
            __split_buffer_size_layout_b980::end(v as *mut __split_buffer_size_layout_b980);
        allocator_traits::<allocator<TorqueMessage>>::construct_TorqueMessage_0814(
            *__vector_layout_TorqueMessage_b263::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_b980::__set_sentinel(v as *mut __split_buffer_size_layout_b980, end);
        __vector_layout_TorqueMessage_b263::__relocate___split_buffer_TorqueMessage_2cca_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_TorqueMessage(
        this: *mut Self,
        __args: *mut TorqueMessage,
    ) -> *mut TorqueMessage {
        rt::local!(v, __Cr___split_buffer_03b59<TorqueMessage>);
        __Cr___split_buffer_03b59::<TorqueMessage>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_TorqueMessage_b263::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut TorqueMessage =
            __split_buffer_size_layout_b980::end(v as *mut __split_buffer_size_layout_b980);
        allocator_traits::<allocator<TorqueMessage>>::construct_TorqueMessage_TorqueMessage_0(
            *__vector_layout_TorqueMessage_b263::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_b980::__set_sentinel(v as *mut __split_buffer_size_layout_b980, end);
        __vector_layout_TorqueMessage_b263::__relocate___split_buffer_TorqueMessage_2cca_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_TorqueMessage_ref(this: *mut Self, __args: *const TorqueMessage) -> *mut TorqueMessage {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<TorqueMessage>>::construct_TorqueMessage_0814(
                *__vector_layout_TorqueMessage_b263::__alloc(&raw mut (*this).__layout_),
                __vector_layout_TorqueMessage_b263::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_TorqueMessage_b263::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_TorqueMessage_ref(this, __args);
        }
        __vector_layout_TorqueMessage_b263::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_TorqueMessage(this: *mut Self, __args: *mut TorqueMessage) -> *mut TorqueMessage {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<TorqueMessage>>::construct_TorqueMessage_TorqueMessage_0(
                *__vector_layout_TorqueMessage_b263::__alloc(&raw mut (*this).__layout_),
                __vector_layout_TorqueMessage_b263::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_TorqueMessage_b263::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_TorqueMessage(this, __args);
        }
        __vector_layout_TorqueMessage_b263::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_TypeChecker {
    #[inline]
    pub unsafe fn __Cr_dtor_5004e(this: *mut Self) {
        vector_TypeChecker___destroy_vector::__Cr_call_95959(&mut vector_TypeChecker___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_TypeChecker(this: *mut Self, __il: initializer_list<TypeChecker>) {
        (*this).__layout_ = __vector_layout_TypeChecker_8518::new();
        Self::__init_with_size_aa8c(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn push_back_TypeChecker_ref(this: *mut Self, __x: *mut TypeChecker) {
        Self::emplace_back_TypeChecker(this, __x);
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_TypeChecker_ptr_0(
        this: *mut Self,
        __position: __wrap_iter<*const TypeChecker>,
        __first: __wrap_iter<*mut TypeChecker>,
        __last: __wrap_iter<*mut TypeChecker>,
    ) -> __wrap_iter<*mut TypeChecker> {
        Self::__insert_with_size_33dd(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_d2a2d::<TypeChecker>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __Cr_clear_0a864(this: *mut Self) {
        Self::__base_destruct_at_end_TypeChecker_ptr(
            this,
            __vector_layout_TypeChecker_8518::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_aa8c(
        this: *mut Self,
        __first: *const TypeChecker,
        __last: *const TypeChecker,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_exceptions<vector_TypeChecker___destroy_vector>);
        __Cr___make_exception_guard_T_135_f6fbb::<vector_TypeChecker___destroy_vector>(
            &raw mut guard,
            vector_TypeChecker___destroy_vector::new(this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__Cr___vallocate_usize_eafc9(this, __n);
            Self::__construct_at_end_78ed(this, __first, __last, __n);
        }
        __exception_guard_exceptions::<vector_TypeChecker___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_e6b8(
        this: *mut Self,
        __first: __wrap_iter<*mut TypeChecker>,
        __n: isize,
        __position: *mut TypeChecker,
    ) {
        __copy_n_06d9(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_TypeChecker_ptr(this: *mut Self, __new_last: *mut TypeChecker) {
        let mut soon_to_be_end: *mut TypeChecker =
            __vector_layout_TypeChecker_8518::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TypeChecker>>::destroy_TypeChecker_0(
                *__vector_layout_TypeChecker_8518::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_TypeChecker_8518::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_78ed(
        this: *mut Self,
        __first: *const TypeChecker,
        __last: *const TypeChecker,
        __n: usize,
    ) {
        let mut tx: vector_TypeChecker__ConstructTransaction =
            vector_TypeChecker__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_ded7(
            __vector_layout_TypeChecker_8518::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_e777(
        this: *mut Self,
        __first: __wrap_iter<*mut TypeChecker>,
        __last: __wrap_iter<*mut TypeChecker>,
        __n: usize,
    ) {
        let mut tx: vector_TypeChecker__ConstructTransaction =
            vector_TypeChecker__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_5582(
            __vector_layout_TypeChecker_8518::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_TypeChecker(this: *mut Self, __args: *mut TypeChecker) -> *mut TypeChecker {
        rt::local!(v, __Cr___split_buffer_03b59<TypeChecker>);
        __Cr___split_buffer_03b59::<TypeChecker>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_TypeChecker_8518::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut TypeChecker = __split_buffer_size_layout_6238::end(v as *mut __split_buffer_size_layout_6238);
        allocator_traits::<allocator<TypeChecker>>::construct_TypeChecker_TypeChecker_0(
            *__vector_layout_TypeChecker_8518::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_6238::__set_sentinel(v as *mut __split_buffer_size_layout_6238, end);
        __vector_layout_TypeChecker_8518::__relocate___split_buffer_TypeChecker_c211_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_TypeChecker(this: *mut Self, __args: *mut TypeChecker) -> *mut TypeChecker {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<TypeChecker>>::construct_TypeChecker_TypeChecker_0(
                *__vector_layout_TypeChecker_8518::__alloc(&raw mut (*this).__layout_),
                __vector_layout_TypeChecker_8518::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_TypeChecker_8518::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_TypeChecker(this, __args);
        }
        __vector_layout_TypeChecker_8518::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __move_range_TypeChecker_ptr(
        this: *mut Self,
        __from_s: *mut TypeChecker,
        __from_e: *mut TypeChecker,
        __to: *mut TypeChecker,
    ) {
        let old_last: *mut TypeChecker = __vector_layout_TypeChecker_8518::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx: vector_TypeChecker__ConstructTransaction =
                vector_TypeChecker__ConstructTransaction::__Cr_new_T_usize_f0ae5(
                    this,
                    rt::ptr_diff(__from_e, i) as usize,
                );
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<TypeChecker>>::construct_TypeChecker_TypeChecker_0(
                    *__vector_layout_TypeChecker_8518::__alloc(&raw mut (*this).__layout_),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_TypeChecker_ptr_TypeChecker_ptr(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __insert_with_size_33dd(
        this: *mut Self,
        __position: __wrap_iter<*const TypeChecker>,
        __first: __wrap_iter<*mut TypeChecker>,
        __last: __wrap_iter<*mut TypeChecker>,
        __n: isize,
    ) -> __wrap_iter<*mut TypeChecker> {
        let mut p: *mut TypeChecker = __vector_layout_TypeChecker_8518::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<TypeChecker>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= __vector_layout_TypeChecker_8518::__remaining_capacity(&raw const (*this).__layout_) as isize {
                let end: *mut TypeChecker = __vector_layout_TypeChecker_8518::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m: __wrap_iter<*mut TypeChecker> = __Cr_next_T_isize_28_989f9::<TypeChecker>(__first, dx);
                    Self::__construct_at_end_e777(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_TypeChecker_ptr(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_e6b8(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_TypeChecker_ptr(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_e6b8(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<TypeChecker>);
                __Cr___split_buffer_03b59::<TypeChecker>::__Cr_ctor_usize_usize_T_95699(
                    v,
                    Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_TypeChecker_8518::__begin_ptr(&raw mut (*this).__layout_)) as usize,
                    *__vector_layout_TypeChecker_8518::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<TypeChecker>::__construct_at_end_with_size___wrap_iter_TypeChecker_ptr(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_TypeChecker_8518::__relocate_with_pivot___split_buffer_TypeChecker_c211_ref(
                    &raw mut (*this).__layout_,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector_VisitResult {
    #[inline]
    pub unsafe fn __Cr_dtor_83cb9(this: *mut Self) {
        vector_VisitResult___destroy_vector::__Cr_call_85c9f(&mut vector_VisitResult___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn ctor_vector_VisitResult_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_VisitResult_736a::__Cr_new_T_3ed6f(allocator_traits::<
            allocator<VisitResult>,
        >::select_on_container_copy_construction(
            *__vector_layout_VisitResult_736a::__alloc_const(&raw const (*__x).__layout_),
        ));
        Self::__init_with_size_e9df(
            this,
            __vector_layout_VisitResult_736a::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_VisitResult_736a::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_VisitResult(this: *mut Self, __il: initializer_list<VisitResult>) {
        (*this).__layout_ = __vector_layout_VisitResult_736a::new();
        Self::__init_with_size_e9df(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn op_assign_vector_VisitResult_ref(this: *mut Self, __x: *mut Self) -> *mut Self {
        Self::__move_assign_vector_VisitResult_ref(this, __x, rt::zeroed!(integral_constant<bool>));
        this
    }

    #[inline]
    pub unsafe fn __Cr_push_back_VisitResult_ref_b85de(this: *mut Self, __x: *const VisitResult) {
        Self::emplace_back_VisitResult_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_push_back_VisitResult_ref_49d48(this: *mut Self, __x: *mut VisitResult) {
        Self::emplace_back_VisitResult(this, __x);
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_VisitResult_ptr_0(
        this: *mut Self,
        __position: __wrap_iter<*const VisitResult>,
        __first: __wrap_iter<*mut VisitResult>,
        __last: __wrap_iter<*mut VisitResult>,
    ) -> __wrap_iter<*mut VisitResult> {
        Self::__insert_with_size_8161(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_d2a2d::<VisitResult>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __Cr_clear_41ee4(this: *mut Self) {
        Self::__base_destruct_at_end_VisitResult_ptr(
            this,
            __vector_layout_VisitResult_736a::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_e9df(
        this: *mut Self,
        __first: *const VisitResult,
        __last: *const VisitResult,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_exceptions<vector_VisitResult___destroy_vector>);
        __Cr___make_exception_guard_T_135_f6fbb::<vector_VisitResult___destroy_vector>(
            &raw mut guard,
            vector_VisitResult___destroy_vector::new(this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__Cr___vallocate_usize_eafc9(this, __n);
            Self::__construct_at_end_3696(this, __first, __last, __n);
        }
        __exception_guard_exceptions::<vector_VisitResult___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_9dfa(
        this: *mut Self,
        __first: __wrap_iter<*mut VisitResult>,
        __n: isize,
        __position: *mut VisitResult,
    ) {
        __copy_n_ecfc(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_VisitResult_ptr(this: *mut Self, __new_last: *mut VisitResult) {
        let mut soon_to_be_end: *mut VisitResult =
            __vector_layout_VisitResult_736a::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<VisitResult>>::destroy_VisitResult_0(
                *__vector_layout_VisitResult_736a::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_VisitResult_736a::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __Cr___vdeallocate_8d7a1(this: *mut Self) {
        if !__vector_layout_VisitResult_736a::__begin_ptr(&raw mut (*this).__layout_).is_null() {
            Self::__Cr_clear_41ee4(this);
            allocator_traits::<allocator<VisitResult>>::__Cr_deallocate_T_T_usize_80f13(
                __vector_layout_VisitResult_736a::__alloc(&raw mut (*this).__layout_),
                __vector_layout_VisitResult_736a::__begin_ptr(&raw mut (*this).__layout_),
                Self::capacity(this),
            );
            __vector_layout_VisitResult_736a::__reset_without_allocator(&raw mut (*this).__layout_);
        }
    }

    #[inline]
    pub unsafe fn __construct_at_end_3696(
        this: *mut Self,
        __first: *const VisitResult,
        __last: *const VisitResult,
        __n: usize,
    ) {
        let mut tx: vector_VisitResult__ConstructTransaction =
            vector_VisitResult__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_8279(
            __vector_layout_VisitResult_736a::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __construct_at_end_86d0(
        this: *mut Self,
        __first: __wrap_iter<*mut VisitResult>,
        __last: __wrap_iter<*mut VisitResult>,
        __n: usize,
    ) {
        let mut tx: vector_VisitResult__ConstructTransaction =
            vector_VisitResult__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_9ffc(
            __vector_layout_VisitResult_736a::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __move_assign_vector_VisitResult_ref(this: *mut Self, __c: *mut Self, p2: integral_constant<bool>) {
        Self::__Cr___vdeallocate_8d7a1(this);
        Self::__move_assign_alloc(this, __c); // this can throw
        __vector_layout_VisitResult_736a::__move_assign_without_allocator(
            &raw mut (*this).__layout_,
            &raw mut (*__c).__layout_,
        );
    }

    #[inline]
    pub unsafe fn __Cr_reserve_usize_d5f3f(this: *mut Self, __n: usize) {
        if __n > Self::capacity(this) {
            if __n > Self::max_size(this) {
                Self::__Cr___throw_length_error_7a50d();
            }
            rt::local!(v, __Cr___split_buffer_03b59<VisitResult>);
            __Cr___split_buffer_03b59::<VisitResult>::__Cr_ctor_usize_usize_T_95699(
                v,
                __n,
                Self::size(this),
                *__vector_layout_VisitResult_736a::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __vector_layout_VisitResult_736a::__relocate___split_buffer_VisitResult_f7bc_ref(
                &raw mut (*this).__layout_,
                v,
            );
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_VisitResult_ref(
        this: *mut Self,
        __args: *const VisitResult,
    ) -> *mut VisitResult {
        rt::local!(v, __Cr___split_buffer_03b59<VisitResult>);
        __Cr___split_buffer_03b59::<VisitResult>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_VisitResult_736a::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut VisitResult = __split_buffer_size_layout_a00d::end(v as *mut __split_buffer_size_layout_a00d);
        allocator_traits::<allocator<VisitResult>>::__Cr_construct_VisitResult_VisitResult_ref_0_allocator_VisitResult_ref_VisitResult_ptr_Visit_afe9c(*__vector_layout_VisitResult_736a::__alloc(&raw mut (*this).__layout_), end, __args);
        end = end.add(1);
        __split_buffer_size_layout_a00d::__set_sentinel(v as *mut __split_buffer_size_layout_a00d, end);
        __vector_layout_VisitResult_736a::__relocate___split_buffer_VisitResult_f7bc_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_VisitResult(this: *mut Self, __args: *mut VisitResult) -> *mut VisitResult {
        rt::local!(v, __Cr___split_buffer_03b59<VisitResult>);
        __Cr___split_buffer_03b59::<VisitResult>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_VisitResult_736a::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut VisitResult = __split_buffer_size_layout_a00d::end(v as *mut __split_buffer_size_layout_a00d);
        allocator_traits::<allocator<VisitResult>>::construct_VisitResult_VisitResult_0(
            *__vector_layout_VisitResult_736a::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_a00d::__set_sentinel(v as *mut __split_buffer_size_layout_a00d, end);
        __vector_layout_VisitResult_736a::__relocate___split_buffer_VisitResult_f7bc_ref(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_VisitResult_ref(this: *mut Self, __args: *const VisitResult) -> *mut VisitResult {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<VisitResult>>::__Cr_construct_VisitResult_VisitResult_ref_0_allocator_VisitResult_ref_VisitResult_ptr_Visit_afe9c(*__vector_layout_VisitResult_736a::__alloc(&raw mut (*this).__layout_), __vector_layout_VisitResult_736a::__end_ptr(&raw mut (*this).__layout_), __args);
            __vector_layout_VisitResult_736a::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_VisitResult_ref(this, __args);
        }
        __vector_layout_VisitResult_736a::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn emplace_back_VisitResult(this: *mut Self, __args: *mut VisitResult) -> *mut VisitResult {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<VisitResult>>::construct_VisitResult_VisitResult_0(
                *__vector_layout_VisitResult_736a::__alloc(&raw mut (*this).__layout_),
                __vector_layout_VisitResult_736a::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_VisitResult_736a::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_VisitResult(this, __args);
        }
        __vector_layout_VisitResult_736a::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn __move_range_VisitResult_ptr(
        this: *mut Self,
        __from_s: *mut VisitResult,
        __from_e: *mut VisitResult,
        __to: *mut VisitResult,
    ) {
        let old_last: *mut VisitResult = __vector_layout_VisitResult_736a::__end_ptr(&raw mut (*this).__layout_);
        let n: isize = rt::ptr_diff(old_last, __to);
        {
            let mut i = __from_s.offset(n);
            let mut tx: vector_VisitResult__ConstructTransaction =
                vector_VisitResult__ConstructTransaction::__Cr_new_T_usize_f0ae5(
                    this,
                    rt::ptr_diff(__from_e, i) as usize,
                );
            let _tx = rt::guard(&raw mut tx);
            let mut pos = tx.__pos_;
            while i < __from_e {
                allocator_traits::<allocator<VisitResult>>::construct_VisitResult_VisitResult_0(
                    *__vector_layout_VisitResult_736a::__alloc(&raw mut (*this).__layout_),
                    pos,
                    i,
                );
                i = i.add(1);
                pos = pos.add(1);
                tx.__pos_ = pos;
            }
        }
        move_backward_VisitResult_ptr_VisitResult_ptr(__from_s, __from_s.offset(n), old_last);
    }

    #[inline]
    pub unsafe fn __insert_with_size_8161(
        this: *mut Self,
        __position: __wrap_iter<*const VisitResult>,
        __first: __wrap_iter<*mut VisitResult>,
        __last: __wrap_iter<*mut VisitResult>,
        __n: isize,
    ) -> __wrap_iter<*mut VisitResult> {
        let mut p: *mut VisitResult = __vector_layout_VisitResult_736a::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<VisitResult>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= __vector_layout_VisitResult_736a::__remaining_capacity(&raw const (*this).__layout_) as isize {
                let end: *mut VisitResult = __vector_layout_VisitResult_736a::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m: __wrap_iter<*mut VisitResult> = __Cr_next_T_isize_28_989f9::<VisitResult>(__first, dx);
                    Self::__construct_at_end_86d0(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__move_range_VisitResult_ptr(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_9dfa(this, __first, dx, p);
                    }
                } else {
                    Self::__move_range_VisitResult_ptr(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_9dfa(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<VisitResult>);
                __Cr___split_buffer_03b59::<VisitResult>::__Cr_ctor_usize_usize_T_95699(
                    v,
                    Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_VisitResult_736a::__begin_ptr(&raw mut (*this).__layout_)) as usize,
                    *__vector_layout_VisitResult_736a::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<VisitResult>::__construct_at_end_with_size___wrap_iter_VisitResult_ptr(
                    v,
                    __first,
                    __n as usize,
                );
                p = __vector_layout_VisitResult_736a::__relocate_with_pivot___split_buffer_VisitResult_f7bc_ref(
                    &raw mut (*this).__layout_,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl vector_Parameter {
    #[inline]
    pub unsafe fn __Cr_dtor_db582(this: *mut Self) {
        vector_Parameter___destroy_vector::__Cr_call_28730(&mut vector_Parameter___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_clear_9347f(this: *mut Self) {
        Self::__base_destruct_at_end_Parameter_ptr(
            this,
            __vector_layout_Parameter_allocator_Parameter::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_Parameter_ptr(this: *mut Self, __new_last: *mut Function_Parameter) {
        let mut soon_to_be_end: *mut Function_Parameter =
            __vector_layout_Parameter_allocator_Parameter::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<Function_Parameter>>::destroy_Parameter_0(
                *__vector_layout_Parameter_allocator_Parameter::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_Parameter_allocator_Parameter::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_string_string_string(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut basic_string<i8>,
        __args_3: *mut basic_string<i8>,
    ) -> *mut Function_Parameter {
        rt::local!(v, __Cr___split_buffer_03b59<Function_Parameter>);
        __Cr___split_buffer_03b59::<Function_Parameter>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_Parameter_allocator_Parameter::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut Function_Parameter =
            __split_buffer_size_layout_ce14::end(v as *mut __split_buffer_size_layout_ce14);
        allocator_traits::<allocator<Function_Parameter>>::construct_Parameter_string_string_string_0(
            *__vector_layout_Parameter_allocator_Parameter::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
            __args_3,
        );
        end = end.add(1);
        __split_buffer_size_layout_ce14::__set_sentinel(v as *mut __split_buffer_size_layout_ce14, end);
        __vector_layout_Parameter_allocator_Parameter::__relocate___split_buffer_Parameter_b8e8_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_string_string_string(
        this: *mut Self,
        __args: *mut basic_string<i8>,
        __args_2: *mut basic_string<i8>,
        __args_3: *mut basic_string<i8>,
    ) -> *mut Function_Parameter {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<Function_Parameter>>::construct_Parameter_string_string_string_0(
                *__vector_layout_Parameter_allocator_Parameter::__alloc(&raw mut (*this).__layout_),
                __vector_layout_Parameter_allocator_Parameter::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
                __args_3,
            );
            __vector_layout_Parameter_allocator_Parameter::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_string_string_string(this, __args, __args_2, __args_3);
        }
        __vector_layout_Parameter_allocator_Parameter::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_TemplateParameter {
    #[inline]
    pub unsafe fn __Cr_dtor_086b9(this: *mut Self) {
        vector_TemplateParameter___destroy_vector::__Cr_call_f4c3b(
            &mut vector_TemplateParameter___destroy_vector::new(this),
        );
    }

    #[inline]
    pub unsafe fn ctor_vector_TemplateParameter_ref(this: *mut Self, __x: *const Self) {
        (*this).__layout_ = __vector_layout_a871::__Cr_new_T_3ed6f(
            allocator_traits::<allocator<TemplateParameter>>::select_on_container_copy_construction(
                *__vector_layout_a871::__alloc_const(&raw const (*__x).__layout_),
            ),
        );
        Self::__init_with_size_0a6e(
            this,
            __vector_layout_a871::__begin_ptr_const(&raw const (*__x).__layout_),
            __vector_layout_a871::__end_ptr_const(&raw const (*__x).__layout_),
            Self::size(__x),
        );
    }

    #[inline]
    pub unsafe fn ctor_initializer_list_TemplateParameter(this: *mut Self, __il: initializer_list<TemplateParameter>) {
        (*this).__layout_ = __vector_layout_a871::new();
        Self::__init_with_size_0a6e(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn __Cr_clear_5ee0a(this: *mut Self) {
        Self::__base_destruct_at_end_TemplateParameter_ptr(
            this,
            __vector_layout_a871::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __init_with_size_0a6e(
        this: *mut Self,
        __first: *const TemplateParameter,
        __last: *const TemplateParameter,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_exceptions<vector_TemplateParameter___destroy_vector>);
        __Cr___make_exception_guard_T_135_f6fbb::<vector_TemplateParameter___destroy_vector>(
            &raw mut guard,
            vector_TemplateParameter___destroy_vector::new(this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__Cr___vallocate_usize_eafc9(this, __n);
            Self::__construct_at_end_3da9(this, __first, __last, __n);
        }
        __exception_guard_exceptions::<vector_TemplateParameter___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __base_destruct_at_end_TemplateParameter_ptr(this: *mut Self, __new_last: *mut TemplateParameter) {
        let mut soon_to_be_end: *mut TemplateParameter = __vector_layout_a871::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<TemplateParameter>>::destroy_TemplateParameter_0(
                *__vector_layout_a871::__alloc(&raw mut (*this).__layout_),
                soon_to_be_end,
            );
        }
        __vector_layout_a871::__set_bound_using_pointer(&raw mut (*this).__layout_, __new_last);
    }

    #[inline]
    pub unsafe fn __construct_at_end_3da9(
        this: *mut Self,
        __first: *const TemplateParameter,
        __last: *const TemplateParameter,
        __n: usize,
    ) {
        let mut tx: vector_TemplateParameter__ConstructTransaction =
            vector_TemplateParameter__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_93d0(
            __vector_layout_a871::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }
}

impl JsonArray {
    #[inline]
    pub unsafe fn __Cr_dtor_35e10(this: *mut Self) {
        JsonArray___destroy_vector::__Cr_call_5309a(&mut JsonArray___destroy_vector::new(this));
    }

    #[inline]
    pub unsafe fn __Cr_push_back_JsonValue_ref_cce2d(this: *mut Self, __x: *mut JsonValue) {
        Self::emplace_back_JsonValue(this, __x);
    }

    #[inline]
    pub unsafe fn __Cr_clear_e622e(this: *mut Self) {
        Self::__Cr___base_destruct_at_end_JsonValue_ptr_2b5dc(
            this,
            __Cr___vector_layout_JsonValue_allocator_JsonValue_4297e::__begin_ptr(&raw mut (*this).__layout_),
        );
    }

    #[inline]
    pub unsafe fn __Cr___base_destruct_at_end_JsonValue_ptr_2b5dc(this: *mut Self, __new_last: *mut JsonValue) {
        let mut soon_to_be_end: *mut JsonValue =
            __Cr___vector_layout_JsonValue_allocator_JsonValue_4297e::__end_ptr(&raw mut (*this).__layout_);
        while __new_last != soon_to_be_end {
            soon_to_be_end = soon_to_be_end.sub(1);
            allocator_traits::<allocator<JsonValue>>::__Cr_destroy_JsonValue_0_allocator_JsonValue_ref_JsonValue_ptr_372_24eee(*__Cr___vector_layout_JsonValue_allocator_JsonValue_4297e::__alloc(&raw mut (*this).__layout_), soon_to_be_end);
        }
        __Cr___vector_layout_JsonValue_allocator_JsonValue_4297e::__set_bound_using_pointer(
            &raw mut (*this).__layout_,
            __new_last,
        );
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_JsonValue(this: *mut Self, __args: *mut JsonValue) -> *mut JsonValue {
        rt::local!(v, __Cr___split_buffer_03b59<JsonValue>);
        __Cr___split_buffer_03b59::<JsonValue>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__Cr___vector_layout_JsonValue_allocator_JsonValue_4297e::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut JsonValue = __split_buffer_size_layout_f3d5::end(v as *mut __split_buffer_size_layout_f3d5);
        allocator_traits::<allocator<JsonValue>>::__Cr_construct_JsonValue_JsonValue_0_allocator_JsonValue_ref_JsonValue_ptr_JsonValue_5e5b3(*__Cr___vector_layout_JsonValue_allocator_JsonValue_4297e::__alloc(&raw mut (*this).__layout_), end, __args);
        end = end.add(1);
        __split_buffer_size_layout_f3d5::__set_sentinel(v as *mut __split_buffer_size_layout_f3d5, end);
        __Cr___vector_layout_JsonValue_allocator_JsonValue_4297e::__relocate___split_buffer_JsonValue_5bd3_ref(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_JsonValue(this: *mut Self, __args: *mut JsonValue) -> *mut JsonValue {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<JsonValue>>::__Cr_construct_JsonValue_JsonValue_0_allocator_JsonValue_ref_JsonValue_ptr_JsonValue_5e5b3(*__Cr___vector_layout_JsonValue_allocator_JsonValue_4297e::__alloc(&raw mut (*this).__layout_), __Cr___vector_layout_JsonValue_allocator_JsonValue_4297e::__end_ptr(&raw mut (*this).__layout_), __args);
            __Cr___vector_layout_JsonValue_allocator_JsonValue_4297e::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_JsonValue(this, __args);
        }
        __Cr___vector_layout_JsonValue_allocator_JsonValue_4297e::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_pair_string_string {
    #[inline]
    pub unsafe fn __Cr_ctor_initializer_list_pair_string_string_d0e42(
        this: *mut Self,
        __il: initializer_list<pair_const_string_const_string>,
    ) {
        (*this).__layout_ = __vector_layout_3c0c::new();
        Self::__init_with_size_406b(this, __il.begin(), __il.end(), __il.size());
    }

    #[inline]
    pub unsafe fn __Cr_push_back_pair_string_string_ref_d95cd(
        this: *mut Self,
        __x: *mut pair_const_string_const_string,
    ) {
        Self::__Cr_emplace_back_pair_string_string_pair_string_string_ref_1091_67c37(this, __x);
    }

    #[inline]
    pub unsafe fn __init_with_size_406b(
        this: *mut Self,
        __first: *const pair_const_string_const_string,
        __last: *const pair_const_string_const_string,
        __n: usize,
    ) {
        let mut guard = rt::room!(__exception_guard_exceptions<vector_pair_string_string___destroy_vector>);
        __Cr___make_exception_guard_T_135_f6fbb::<vector_pair_string_string___destroy_vector>(
            &raw mut guard,
            vector_pair_string_string___destroy_vector::new(this),
        );
        let _guard = rt::guard(&raw mut guard);
        if __n > 0 {
            Self::__Cr___vallocate_usize_eafc9(this, __n);
            Self::__construct_at_end_fcea(this, __first, __last, __n);
        }
        __exception_guard_exceptions::<vector_pair_string_string___destroy_vector>::__complete(&raw mut guard);
    }

    #[inline]
    pub unsafe fn __construct_at_end_fcea(
        this: *mut Self,
        __first: *const pair_const_string_const_string,
        __last: *const pair_const_string_const_string,
        __n: usize,
    ) {
        let mut tx: vector_pair_string_string__ConstructTransaction =
            vector_pair_string_string__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_56f9(
            __vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline(never)]
    pub unsafe fn __Cr___emplace_back_slow_path_pair_string_string_pair_string_string_ref_1060_b0e29(
        this: *mut Self,
        __args: *mut pair_const_string_const_string,
    ) -> *mut pair_const_string_const_string {
        rt::local!(v, __Cr___split_buffer_03b59<pair_const_string_const_string>);
        __Cr___split_buffer_03b59::<pair_const_string_const_string>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut pair_const_string_const_string =
            __split_buffer_size_layout_a64d::end(v as *mut __split_buffer_size_layout_a64d);
        allocator_traits::<allocator<pair_const_string_const_string>>::construct_da4b(
            *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __split_buffer_size_layout_a64d::__set_sentinel(v as *mut __split_buffer_size_layout_a64d, end);
        __vector_layout_3c0c::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<pair_const_string_const_string>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn __Cr_emplace_back_pair_string_string_pair_string_string_ref_1091_67c37(
        this: *mut Self,
        __args: *mut pair_const_string_const_string,
    ) -> *mut pair_const_string_const_string {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<pair_const_string_const_string>>::construct_da4b(
                *__vector_layout_3c0c::__alloc(&raw mut (*this).__layout_),
                __vector_layout_3c0c::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_3c0c::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__Cr___emplace_back_slow_path_pair_string_string_pair_string_string_ref_1060_b0e29(this, __args);
        }
        __vector_layout_3c0c::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl vector_SourcePosition {
    #[inline]
    pub unsafe fn push_back_SourcePosition_ref(this: *mut Self, __x: *const SourcePosition) {
        Self::emplace_back_SourcePosition_ref(this, __x);
    }

    #[inline]
    pub unsafe fn __construct_at_end_SourcePosition_ref(this: *mut Self, __n: usize, __x: *const SourcePosition) {
        let mut tx: vector_SourcePosition__ConstructTransaction =
            vector_SourcePosition__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const SourcePosition != new_end {
            allocator_traits::<allocator<SourcePosition>>::__Cr_construct_T_T_T_361_f5341(
                *__vector_layout_SourcePosition_f78b::__alloc(&raw mut (*this).__layout_),
                pos,
                __x,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_SourcePosition_ref(
        this: *mut Self,
        __args: *const SourcePosition,
    ) -> *mut SourcePosition {
        rt::local!(v, __Cr___split_buffer_03b59<SourcePosition>);
        __Cr___split_buffer_03b59::<SourcePosition>::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_SourcePosition_f78b::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut SourcePosition =
            __Cr___split_buffer_size_layout_7ae8_f7ae8::end(v as *mut __Cr___split_buffer_size_layout_7ae8_f7ae8);
        allocator_traits::<allocator<SourcePosition>>::__Cr_construct_T_T_T_361_f5341(
            *__vector_layout_SourcePosition_f78b::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
        );
        end = end.add(1);
        __Cr___split_buffer_size_layout_7ae8_f7ae8::__set_sentinel(
            v as *mut __Cr___split_buffer_size_layout_7ae8_f7ae8,
            end,
        );
        __vector_layout_SourcePosition_f78b::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<SourcePosition>>(
            &raw mut (*this).__layout_,
            v,
        );
        end
    }

    #[inline]
    pub unsafe fn emplace_back_SourcePosition_ref(
        this: *mut Self,
        __args: *const SourcePosition,
    ) -> *mut SourcePosition {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator<SourcePosition>>::__Cr_construct_T_T_T_361_f5341(
                *__vector_layout_SourcePosition_f78b::__alloc(&raw mut (*this).__layout_),
                __vector_layout_SourcePosition_f78b::__end_ptr(&raw mut (*this).__layout_),
                __args,
            );
            __vector_layout_SourcePosition_f78b::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_SourcePosition_ref(this, __args);
        }
        __vector_layout_SourcePosition_f78b::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }

    #[inline]
    pub unsafe fn resize_SourcePosition_ref(this: *mut Self, __new_size: usize, __x: *const SourcePosition) {
        let current_size: usize = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__construct_at_end_SourcePosition_ref(this, __new_size.wrapping_sub(current_size), __x);
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<SourcePosition>);
                __Cr___split_buffer_03b59::<SourcePosition>::__Cr_ctor_usize_usize_T_95699(
                    v,
                    Self::__Cr___recommend_usize_const_5b00f(this, __new_size),
                    current_size,
                    *__vector_layout_SourcePosition_f78b::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<SourcePosition>::__construct_at_end_SourcePosition_ref(
                    v,
                    __new_size.wrapping_sub(current_size),
                    __x,
                );
                __vector_layout_SourcePosition_f78b::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<SourcePosition>>(
                    &raw mut (*this).__layout_,
                    v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_SourcePosition_f78b::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl vector_const_JsonObject_ptr {
    #[inline]
    pub unsafe fn __emplace_back_assume_capacity_JsonObject_ptr_ref(this: *mut Self, __args: *const *const JsonObject) {
        let mut tx: vector_const_JsonObject_ptr__ConstructTransaction =
            vector_const_JsonObject_ptr__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, 1);
        let _tx = rt::guard(&raw mut tx);
        allocator_traits::<allocator<*const JsonObject>>::__Cr_construct_T_T_T_361_39e6f::<*const JsonObject>(
            *__vector_layout_251d::__alloc(&raw mut (*this).__layout_),
            tx.__pos_,
            *__args,
        );
        tx.__pos_ = tx.__pos_.add(1);
    }

    #[inline]
    pub unsafe fn insert___wrap_iter_const_JsonObject_ptr_ptr(
        this: *mut Self,
        __position: __wrap_iter<*const *const JsonObject>,
        __x: *const *const JsonObject,
    ) -> __wrap_iter<*mut *const JsonObject> {
        Self::emplace_JsonObject_ptr_ref(this, __position, __x)
    }

    #[inline]
    pub unsafe fn emplace_JsonObject_ptr_ref(
        this: *mut Self,
        __position: __wrap_iter<*const *const JsonObject>,
        __args: *const *const JsonObject,
    ) -> __wrap_iter<*mut *const JsonObject> {
        let mut p: *mut *const JsonObject = __vector_layout_251d::__begin_ptr(&raw mut (*this).__layout_)
            .offset(__Cr_op_sub_T_T_218_e6543::<*const JsonObject>(__position, Self::begin(this)));
        if Self::size(this) != Self::capacity(this) {
            let end: *mut *const JsonObject = __vector_layout_251d::__end_ptr(&raw mut (*this).__layout_);
            if p == end {
                Self::__emplace_back_assume_capacity_JsonObject_ptr_ref(this, __args);
            } else {
                rt::local!(tmp, __temp_value<*const JsonObject>);
                __temp_value::<*const JsonObject>::__Cr_ctor_T_T_47_17cd1(
                    tmp,
                    __vector_layout_251d::__alloc(&raw mut (*this).__layout_),
                    *__args,
                );
                Self::__Cr___move_range_T_T_T_f7857(this, p, end, p.add(1));
                *p = *__temp_value::<*const JsonObject>::get(tmp);
            }
        } else {
            rt::local!(v, __Cr___split_buffer_03b59<*const JsonObject>);
            __Cr___split_buffer_03b59::<*const JsonObject>::__Cr_ctor_usize_usize_T_95699(
                v,
                Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
                rt::ptr_diff(p, __vector_layout_251d::__begin_ptr(&raw mut (*this).__layout_)) as usize,
                *__vector_layout_251d::__alloc(&raw mut (*this).__layout_),
            );
            let _v = rt::guard(v);
            __Cr___split_buffer_03b59::<*const JsonObject>::emplace_back_JsonObject_ptr_ref(v, __args);
            p = __vector_layout_251d::__Cr___relocate_with_pivot_T_T_81e75(&raw mut (*this).__layout_, v, p);
        }
        Self::__make_iter(this, p)
    }
}

impl vector_Declaration_ptr {
    #[inline]
    pub unsafe fn insert_1614(
        this: *mut Self,
        __position: __wrap_iter<*const *mut Declaration>,
        __first: __wrap_iter<*mut *mut Declaration>,
        __last: __wrap_iter<*mut *mut Declaration>,
    ) -> __wrap_iter<*mut *mut Declaration> {
        Self::__insert_with_size_1f9a(
            this,
            __position,
            __first,
            __last,
            __Cr_distance_T_T_73_d2a2d::<*mut Declaration>(__first, __last),
        )
    }

    #[inline]
    pub unsafe fn __insert_assign_n_unchecked_1086(
        this: *mut Self,
        __first: __wrap_iter<*mut *mut Declaration>,
        __n: isize,
        __position: *mut *mut Declaration,
    ) {
        __copy_n_a2f6(__first, __n, __position);
    }

    #[inline]
    pub unsafe fn __construct_at_end_201c(
        this: *mut Self,
        __first: __wrap_iter<*mut *mut Declaration>,
        __last: __wrap_iter<*mut *mut Declaration>,
        __n: usize,
    ) {
        let mut tx: vector_Declaration_ptr__ConstructTransaction =
            vector_Declaration_ptr__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        tx.__pos_ = __uninitialized_allocator_copy_553a(
            *__vector_layout_Declaration_ptr_888a::__alloc(&raw mut (*this).__layout_),
            __first,
            __last,
            tx.__pos_,
        );
    }

    #[inline]
    pub unsafe fn __insert_with_size_1f9a(
        this: *mut Self,
        __position: __wrap_iter<*const *mut Declaration>,
        __first: __wrap_iter<*mut *mut Declaration>,
        __last: __wrap_iter<*mut *mut Declaration>,
        __n: isize,
    ) -> __wrap_iter<*mut *mut Declaration> {
        let mut p: *mut *mut Declaration =
            __vector_layout_Declaration_ptr_888a::__begin_ptr(&raw mut (*this).__layout_)
                .offset(__Cr_op_sub_T_T_218_e6543::<*mut Declaration>(__position, Self::begin(this)));
        if __n > 0 {
            if __n <= __vector_layout_Declaration_ptr_888a::__remaining_capacity(&raw const (*this).__layout_) as isize
            {
                let end: *mut *mut Declaration =
                    __vector_layout_Declaration_ptr_888a::__end_ptr(&raw mut (*this).__layout_);
                let old_last = end;
                let dx: isize = rt::ptr_diff(end, p);
                if __n > dx {
                    let m: __wrap_iter<*mut *mut Declaration> =
                        __Cr_next_T_isize_28_989f9::<*mut Declaration>(__first, dx);
                    Self::__construct_at_end_201c(this, m, __last, __n.wrapping_sub(dx) as usize);
                    if dx > 0 {
                        Self::__Cr___move_range_T_T_T_f7857(this, p, old_last, p.offset(__n));
                        Self::__insert_assign_n_unchecked_1086(this, __first, dx, p);
                    }
                } else {
                    Self::__Cr___move_range_T_T_T_f7857(this, p, old_last, p.offset(__n));
                    Self::__insert_assign_n_unchecked_1086(this, __first, __n, p);
                }
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<*mut Declaration>);
                __Cr___split_buffer_03b59::<*mut Declaration>::__Cr_ctor_usize_usize_T_95699(
                    v,
                    Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(__n as usize)),
                    rt::ptr_diff(p, __vector_layout_Declaration_ptr_888a::__begin_ptr(&raw mut (*this).__layout_))
                        as usize,
                    *__vector_layout_Declaration_ptr_888a::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<*mut Declaration>::__construct_at_end_with_size___wrap_iter_Declaration_ptr_ptr(v, __first, __n as usize);
                p = __vector_layout_Declaration_ptr_888a::__Cr___relocate_with_pivot_T_T_81e75(
                    &raw mut (*this).__layout_,
                    v,
                    p,
                );
            }
        }
        Self::__make_iter(this, p)
    }
}

impl rt::Destroy for vector_const_JsonObject_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_JsonObject_ptr__ConstructTransaction) {
        vector_const_JsonObject_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_const_Type_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_const_Type_ptr__ConstructTransaction) {
        vector_const_Type_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_optional_const_Type_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_optional_const_Type_ptr__ConstructTransaction) {
        vector_optional_const_Type_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_pair_GenericCallable_ptr_string__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_pair_GenericCallable_ptr_string__ConstructTransaction) {
        vector_pair_GenericCallable_ptr_string__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Binding_LocalLabel_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Binding_LocalLabel_ptr__ConstructTransaction) {
        vector_Binding_LocalLabel_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Block_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Block_ptr__ConstructTransaction) {
        vector_Block_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ClassFieldExpression__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ClassFieldExpression__ConstructTransaction) {
        vector_ClassFieldExpression__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_ConditionalAnnotation__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_ConditionalAnnotation__ConstructTransaction) {
        vector_ConditionalAnnotation__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Declarable_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Declarable_ptr__ConstructTransaction) {
        vector_Declarable_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Declaration_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Declaration_ptr__ConstructTransaction) {
        vector_Declaration_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_DefinitionLocation__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_DefinitionLocation__ConstructTransaction) {
        vector_DefinitionLocation__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for __Cr_vector_Expression_ptr__ConstructTransaction_d8fee {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Expression_ptr__ConstructTransaction_d8fee) {
        __Cr_vector_Expression_ptr__ConstructTransaction_d8fee::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Field__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Field__ConstructTransaction) {
        vector_Field__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for GenericParameters__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut GenericParameters__ConstructTransaction) {
        GenericParameters__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Identifier_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Identifier_ptr__ConstructTransaction) {
        vector_Identifier_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Instruction__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Instruction__ConstructTransaction) {
        vector_Instruction__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for LabelDeclarationVector__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut LabelDeclarationVector__ConstructTransaction) {
        LabelDeclarationVector__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_SourceId__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SourceId__ConstructTransaction) {
        vector_SourceId__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_SourcePosition__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_SourcePosition__ConstructTransaction) {
        vector_SourcePosition__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for __Cr_vector_Statement_ptr__ConstructTransaction_5645e {
    #[inline(always)]
    unsafe fn destroy(this: *mut __Cr_vector_Statement_ptr__ConstructTransaction_5645e) {
        __Cr_vector_Statement_ptr__ConstructTransaction_5645e::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_Symbol_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_Symbol_ptr__ConstructTransaction) {
        vector_Symbol_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_TypeChecker__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TypeChecker__ConstructTransaction) {
        vector_TypeChecker__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_TypeExpression_ptr__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TypeExpression_ptr__ConstructTransaction) {
        vector_TypeExpression_ptr__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_VisitResult__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_VisitResult__ConstructTransaction) {
        vector_VisitResult__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl rt::Destroy for vector_TemplateParameter__ConstructTransaction {
    #[inline(always)]
    unsafe fn destroy(this: *mut vector_TemplateParameter__ConstructTransaction) {
        vector_TemplateParameter__ConstructTransaction::__Cr_dtor_a12d3(this)
    }
}

impl vector_DefinitionLocation {
    #[inline]
    pub unsafe fn __Cr___construct_at_end_usize_489ad(this: *mut Self, __n: usize) {
        let mut tx: vector_DefinitionLocation__ConstructTransaction =
            vector_DefinitionLocation__ConstructTransaction::__Cr_new_T_usize_f0ae5(this, __n);
        let _tx = rt::guard(&raw mut tx);
        let new_end = tx.__new_end_;
        let mut pos = tx.__pos_;
        while pos as *const DefinitionLocation != new_end {
            allocator_traits::<allocator<DefinitionLocation>>::construct_DefinitionLocation_0(
                *__vector_layout_3f6a::__alloc(&raw mut (*this).__layout_),
                pos,
            );
            pos = pos.add(1);
            tx.__pos_ = pos;
        }
    }

    #[inline]
    pub unsafe fn __Cr_resize_usize_d43da(this: *mut Self, __new_size: usize) {
        let current_size: usize = Self::size(this);
        if current_size < __new_size {
            if __new_size <= Self::capacity(this) {
                Self::__Cr___construct_at_end_usize_489ad(this, __new_size.wrapping_sub(current_size));
            } else {
                rt::local!(v, __Cr___split_buffer_03b59<DefinitionLocation>);
                __Cr___split_buffer_03b59::<DefinitionLocation>::__Cr_ctor_usize_usize_T_95699(
                    v,
                    Self::__Cr___recommend_usize_const_5b00f(this, __new_size),
                    current_size,
                    *__vector_layout_3f6a::__alloc(&raw mut (*this).__layout_),
                );
                let _v = rt::guard(v);
                __Cr___split_buffer_03b59::<DefinitionLocation>::__Cr___construct_at_end_usize_05a02(
                    v,
                    __new_size.wrapping_sub(current_size),
                );
                __vector_layout_3f6a::__Cr___relocate_T_1d32f::<__Cr___split_buffer_03b59<DefinitionLocation>>(
                    &raw mut (*this).__layout_,
                    v,
                );
            }
        } else if current_size > __new_size {
            Self::__destruct_at_end(
                this,
                __vector_layout_3f6a::__begin_ptr(&raw mut (*this).__layout_).add(__new_size),
            );
        }
    }
}

impl vector_c912 {
    #[inline(never)]
    pub unsafe fn __emplace_back_slow_path_beaf(
        this: *mut Self,
        __args: *mut SourcePosition,
        __args_2: *mut SourcePosition,
    ) -> *mut pair<SourcePosition, SourcePosition> {
        rt::local!(v, __split_buffer_c685);
        __split_buffer_c685::__Cr_ctor_usize_usize_T_95699(
            v,
            Self::__Cr___recommend_usize_const_5b00f(this, Self::size(this).wrapping_add(1)),
            Self::size(this),
            *__vector_layout_3114::__alloc(&raw mut (*this).__layout_),
        );
        let _v = rt::guard(v);
        //    __v.emplace_back(std::forward<_Args>(__args)...);
        let mut end: *mut pair<SourcePosition, SourcePosition> =
            __split_buffer_size_layout_47fb::end(v as *mut __split_buffer_size_layout_47fb);
        allocator_traits::<allocator_6962>::construct_6350(
            *__vector_layout_3114::__alloc(&raw mut (*this).__layout_),
            end,
            __args,
            __args_2,
        );
        end = end.add(1);
        __split_buffer_size_layout_47fb::__set_sentinel(v as *mut __split_buffer_size_layout_47fb, end);
        __vector_layout_3114::__Cr___relocate_T_1d32f::<__split_buffer_c685>(&raw mut (*this).__layout_, v);
        end
    }

    #[inline]
    pub unsafe fn emplace_back_a89a(
        this: *mut Self,
        __args: *mut SourcePosition,
        __args_2: *mut SourcePosition,
    ) -> *mut pair<SourcePosition, SourcePosition> {
        if Self::size(this) != Self::capacity(this) {
            allocator_traits::<allocator_6962>::construct_6350(
                *__vector_layout_3114::__alloc(&raw mut (*this).__layout_),
                __vector_layout_3114::__end_ptr(&raw mut (*this).__layout_),
                __args,
                __args_2,
            );
            __vector_layout_3114::__change_size(&raw mut (*this).__layout_, 1);
        } else {
            Self::__emplace_back_slow_path_beaf(this, __args, __args_2);
        }
        __vector_layout_3114::__end_ptr(&raw mut (*this).__layout_).sub(1)
    }
}

impl __Cr_vector_Block_ptr_27b0a {
    #[inline]
    pub unsafe fn erase___wrap_iter_const_Block_ptr_ptr(
        this: *mut Self,
        __first: __wrap_iter<*const *mut Block>,
        __last: __wrap_iter<*const *mut Block>,
    ) -> __wrap_iter<*mut *mut Block> {
        rt::check!(__Cr_op_le_strong_ordering__CmpUnspecifiedParam_c58cf(__Cr_op_cmp_T_T_200_6820b::<*mut Block>(__first, __last), _CmpUnspecifiedParam { _empty: 0 }), __libcpp_verbose_abort_87ddb(c"%s".as_ptr(), c"vector.h:1114: libc++ Hardening assertion __first <= __last failed: vector::erase(first, last) called with invalid range\n".as_ptr()));
        let p: *mut *mut Block =
            __Cr___vector_layout_Block_ptr_allocator_Block_ptr_14d1d::__begin_ptr(&raw mut (*this).__layout_)
                .offset(__Cr_op_sub_T_T_218_e6543::<*mut Block>(__first, Self::begin(this)));
        if !__Cr_op_eq_T_T_1f82b::<*mut Block>(__first, __last) {
            Self::__destruct_at_end(
                this,
                __Cr_move__T_T_T_118_f980f::<*mut Block>(
                    p.offset(__Cr_op_sub_T_T_218_d2053::<*mut Block>(__last, __first)),
                    __Cr___vector_layout_Block_ptr_allocator_Block_ptr_14d1d::__end_ptr(&raw mut (*this).__layout_),
                    p,
                ),
            );
        }
        Self::__make_iter(this, p)
    }
}

// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/earley-parser.cc, src/torque/earley-parser.h

use std::marker::PhantomData;
use crate::include::v8_maybe::{New, NewWithZone};
use crate::lib::algorithm::reverse_ptr___wrap_iter;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{distance, reverse_iterator};
use crate::lib::map::{MapIteratorSymbol, MapSymbolFn, MapSymbolString, __map_iterator, ne};
use crate::lib::memory::{
    AllocatorDestroyRangeReverse, ConstructAtJsonObject, DestroyAt, allocator, default_delete, make_unique_with_args_4,
    unique_ptr,
};
use crate::lib::optional::{
    NULLOPT, OptionalAnnotationParameter, OptionalImplicitParameters, OptionalParseResult, OptionalStringBasicString,
    OptionalTypeExpression, __optional_destruct_base, __optional_move_base, optional, optional_2,
};
use crate::lib::ostream::{print_str, print_string};
use crate::lib::set::SetItem;
use crate::lib::split_buffer::__split_buffer;
use crate::lib::sstream::stringstream;
use crate::lib::string::{add_str, add_str_copy, add_string, eq, string};
use crate::lib::tree::{TreeIteratorSymbol, __tree_const_iterator, __tree_node, ne_tree_const_iterator};
use crate::lib::utility::{PairRawHashSetIteratorBool_17, __exception_guard_exceptions, pair};
use crate::lib::vector::{
    GenericParameters, JsonArray, LabelAndTypesVector, NameVector, VectorDeclaration, VectorRule,
    VectorStringPairJsonValue_2, VectorSymbol, swap, vector,
};
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::hashing::{HashValueWithValue, hash};
use crate::src::base::iterator::{iterator_range, reversed};
use crate::src::base::logging::{check, check_eq, check_lt, v8_fatal};
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::torque_parser;
use crate::src::torque::ast::{
    Annotation, AnnotationParameter, BitFieldDeclaration, ClassBody, ClassFieldExpression, Declaration, Expression,
    GenericParameter, Identifier, ImplicitKind, ImplicitParameters, IncrementDecrementOperator, LabelAndTypes,
    NameAndExpression, NameAndTypeExpression, ParameterList, Statement, StructFieldExpression, TryHandler,
    TypeExpression, TypeswitchCase,
};
use crate::src::torque::copies::lib::iterator;
use crate::src::torque::copies::lib::memory::make_unique_symbol;
use crate::src::torque::copies::src::base::hashing::hash_combine_rule;
use crate::src::torque::copies::src::base::logging::cmp_eq_impl_source_id;
use crate::src::torque::ls::json_parser;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::ls::json_parser::{PARSE_RESULT_HOLDER_ID_2, PARSE_RESULT_HOLDER_ID_3, PARSE_RESULT_HOLDER_ID_4};
use crate::src::torque::source_positions::{
    CurrentSourceFile, CurrentSourcePosition, LineAndColumn, SourceId, SourcePosition,
};
use crate::src::torque::torque_parser::{
    EnumEntry, ExpressionWithSource, PARSE_RESULT_HOLDER_ID, PARSE_RESULT_HOLDER_ID_10, PARSE_RESULT_HOLDER_ID_11,
    PARSE_RESULT_HOLDER_ID_12, PARSE_RESULT_HOLDER_ID_13, PARSE_RESULT_HOLDER_ID_14, PARSE_RESULT_HOLDER_ID_15,
    PARSE_RESULT_HOLDER_ID_16, PARSE_RESULT_HOLDER_ID_17, PARSE_RESULT_HOLDER_ID_18, PARSE_RESULT_HOLDER_ID_19,
    PARSE_RESULT_HOLDER_ID_20, PARSE_RESULT_HOLDER_ID_21, PARSE_RESULT_HOLDER_ID_22, PARSE_RESULT_HOLDER_ID_23,
    PARSE_RESULT_HOLDER_ID_24, PARSE_RESULT_HOLDER_ID_25, PARSE_RESULT_HOLDER_ID_26, PARSE_RESULT_HOLDER_ID_27,
    PARSE_RESULT_HOLDER_ID_28, PARSE_RESULT_HOLDER_ID_29, PARSE_RESULT_HOLDER_ID_30, PARSE_RESULT_HOLDER_ID_31,
    PARSE_RESULT_HOLDER_ID_32, PARSE_RESULT_HOLDER_ID_33, PARSE_RESULT_HOLDER_ID_34, PARSE_RESULT_HOLDER_ID_35,
    PARSE_RESULT_HOLDER_ID_36, PARSE_RESULT_HOLDER_ID_37, PARSE_RESULT_HOLDER_ID_38, PARSE_RESULT_HOLDER_ID_39,
    PARSE_RESULT_HOLDER_ID_40, PARSE_RESULT_HOLDER_ID_41, PARSE_RESULT_HOLDER_ID_42, PARSE_RESULT_HOLDER_ID_43,
    PARSE_RESULT_HOLDER_ID_44, PARSE_RESULT_HOLDER_ID_45, PARSE_RESULT_HOLDER_ID_46, PARSE_RESULT_HOLDER_ID_47,
    PARSE_RESULT_HOLDER_ID_48, PARSE_RESULT_HOLDER_ID_49, PARSE_RESULT_HOLDER_ID_5, PARSE_RESULT_HOLDER_ID_50,
    PARSE_RESULT_HOLDER_ID_52, PARSE_RESULT_HOLDER_ID_53, PARSE_RESULT_HOLDER_ID_54, PARSE_RESULT_HOLDER_ID_6,
    PARSE_RESULT_HOLDER_ID_7, PARSE_RESULT_HOLDER_ID_8, PARSE_RESULT_HOLDER_ID_9, make_bit_field_struct_declaration,
    make_cpp_include_declaration, make_extern_const_declaration, make_external_runtime, make_intrinsic_declaration,
    make_namespace_declaration, make_struct_declaration,
};
use crate::src::torque::utils::{report_error_with_arg, string_literal_quote};
use crate::third_party::abseil_cpp::absl::container::internal::node_slot_policy::node_slot_policy;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{RawHashSetIteratorHash, ne_3};
use crate::third_party::abseil_cpp::absl::container::node_hash_map::node_hash_map;
use crate::third_party::abseil_cpp::absl::container::node_hash_set::{NodeHashSetPolicy, node_hash_set};
use rt::offset_of;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseResultHolderBase {
    pub vptr: Ptr<rt::Table>,
    pub type_id: TypeId,
}

impl ParseResultHolderBase {
    #[inline(always)]
    pub unsafe fn delete(&self) { ((*self.p().cast::<Ptr<ParseResultHolderBaseVtable>>()).delete)(self.p().raw()) }

    #[inline]
    pub unsafe fn destroy(&self) {}

    #[inline]
    pub unsafe fn construct(&self, type_id: TypeId) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_BASE_VTABLE));
        self.m().type_id = type_id;
        // MSVC wrongly complains about type_id being an unused private field.
    }
}

pub static PARSE_RESULT_HOLDER_BASE_TYPE_INFO: rt::Const<rt::TypeInfo> =
    rt::Const::new(rt::TypeInfo::new(c"N2v88internal6torque21ParseResultHolderBaseE"));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseResultHolderBaseVtable {
    pub destroy: unsafe fn(*mut ParseResultHolderBase),
    pub delete: unsafe fn(*mut ParseResultHolderBase),
}

impl rt::Destroy for ParseResultHolderBase {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParseResultHolderBase) { ParseResultHolderBase::destroy(&*this) }
}

pub static PARSE_RESULT_HOLDER_BASE_VTABLE: rt::Const<(rt::VTable<ParseResultHolderBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ParseResultHolderBaseVtable {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
        },
    },));

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TypeId {
    StdString,
    Bool,
    Int32,
    OptionalInt32,
    Double,
    IntegerLiteral,
    StdVectorOfString,
    ExpressionPtr,
    IdentifierPtr,
    OptionalIdentifierPtr,
    StatementPtr,
    DeclarationPtr,
    TypeExpressionPtr,
    OptionalTypeExpressionPtr,
    TryHandlerPtr,
    NameAndTypeExpression,
    EnumEntry,
    StdVectorOfEnumEntry,
    ImplicitParameters,
    OptionalImplicitParameters,
    NameAndExpression,
    Annotation,
    VectorOfAnnotation,
    AnnotationParameter,
    OptionalAnnotationParameter,
    ClassFieldExpression,
    StructFieldExpression,
    BitFieldDeclaration,
    StdVectorOfNameAndTypeExpression,
    StdVectorOfNameAndExpression,
    StdVectorOfClassFieldExpression,
    StdVectorOfStructFieldExpression,
    StdVectorOfBitFieldDeclaration,
    IncrementDecrementOperator,
    OptionalStdString,
    StdVectorOfStatementPtr,
    StdVectorOfDeclarationPtr,
    StdVectorOfStdVectorOfDeclarationPtr,
    StdVectorOfExpressionPtr,
    ExpressionWithSource,
    ParameterList,
    TypeList,
    OptionalTypeList,
    LabelAndTypes,
    StdVectorOfLabelAndTypes,
    StdVectorOfTryHandlerPtr,
    OptionalStatementPtr,
    OptionalExpressionPtr,
    TypeswitchCase,
    StdVectorOfTypeswitchCase,
    StdVectorOfIdentifierPtr,
    OptionalClassBody,
    GenericParameter,
    GenericParameters,
    JsonValue,
    JsonMember,
    StdVectorOfJsonValue,
    StdVectorOfJsonMember,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseResultHolder_2<T> {
    pub vptr: Ptr<rt::Table>,
    pub type_id: TypeId,
    pub value: T,
}

impl<T: Copy> ParseResultHolder_2<T> {
    #[inline]
    pub unsafe fn destroy(&self) { ParseResultHolderBase::destroy(self); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseResultHolder<T> {
    pub base: ParseResultHolderBase,
    pub value: T,
}

rt::derives!([T: Copy] ParseResultHolder<T>, base: ParseResultHolderBase);

impl<T: Copy> ParseResultHolder<T> {
    #[inline]
    pub unsafe fn destroy(&self) { ParseResultHolderBase::destroy(self); }
}

impl ParseResultHolder<OptionalStringBasicString> {
    #[inline]
    pub unsafe fn destroy_string_optional(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_STRING_OPTIONAL_VTABLE));
        self.value.destroy();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<OptionalStringBasicString>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_35.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_STRING_OPTIONAL_VTABLE));
        self.value.construct_move_optional_move(value);
    }
}

impl ParseResultHolder<OptionalTypeExpression> {
    #[inline]
    pub unsafe fn destroy_type_expression_optional(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_TYPE_EXPRESSION_VECTOR_OPTIONAL_VTABLE));
        self.value.destroy_3();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<OptionalTypeExpression>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_43.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_TYPE_EXPRESSION_VECTOR_OPTIONAL_VTABLE));
        self.value.construct_move_optional_move(value);
    }
}

impl ParseResultHolder<OptionalAnnotationParameter> {
    #[inline]
    pub unsafe fn destroy_annotation_parameter_optional(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_ANNOTATION_PARAMETER_OPTIONAL_VTABLE));
        self.value.destroy();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<OptionalAnnotationParameter>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_23.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_ANNOTATION_PARAMETER_OPTIONAL_VTABLE));
        self.value.construct_move_optional_move(value);
    }
}

impl ParseResultHolder<OptionalImplicitParameters> {
    #[inline]
    pub unsafe fn destroy_implicit_parameters_optional(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_IMPLICIT_PARAMETERS_OPTIONAL_VTABLE));
        self.value.destroy();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<OptionalImplicitParameters>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_29.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_IMPLICIT_PARAMETERS_OPTIONAL_VTABLE));
        self.value.construct_move_optional_move(value);
    }
}

impl ParseResultHolder<pair<string, JsonValue>> {
    #[inline]
    pub unsafe fn destroy_string_pair(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_STRING_PAIR_VTABLE));
        self.value.destroy_2();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<pair<string, JsonValue>>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_2.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_STRING_PAIR_VTABLE));
        self.m().value = pair::new_move_pair_move_2(value);
    }
}

impl ParseResultHolder<string> {
    #[inline]
    pub unsafe fn destroy_string_basic_string(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_STRING_BASIC_STRING_VTABLE));
        self.value.destroy();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<string>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_STRING_BASIC_STRING_VTABLE));
        self.m().value = string::new_move(value);
    }
}

impl ParseResultHolder<VectorStringPairJsonValue_2> {
    #[inline]
    pub unsafe fn destroy_string_pair_vector(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_STRING_PAIR_VECTOR_VTABLE));
        self.value.destroy_4();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<VectorStringPairJsonValue_2>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_4.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_STRING_PAIR_VECTOR_VTABLE));
        self.m().value = VectorStringPairJsonValue_2::new_move(value);
    }
}

impl ParseResultHolder<vector<string, allocator<string>>> {
    #[inline]
    pub unsafe fn destroy_string_vector(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_STRING_VECTOR_VTABLE));
        self.value.destroy_4();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<vector<string, allocator<string>>>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_7.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_STRING_VECTOR_VTABLE));
        self.m().value = vector::new_move(value);
    }
}

impl ParseResultHolder<VectorDeclaration> {
    #[inline]
    pub unsafe fn destroy_declaration_vector(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_DECLARATION_VECTOR_VTABLE));
        self.value.destroy_4();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<VectorDeclaration>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_38.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_DECLARATION_VECTOR_VTABLE));
        self.m().value = VectorDeclaration::new_move(value);
    }
}

impl ParseResultHolder<vector<Annotation, allocator<Annotation>>> {
    #[inline]
    pub unsafe fn destroy_annotation_vector(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_ANNOTATION_VECTOR_VTABLE));
        self.value.destroy_4();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<vector<Annotation, allocator<Annotation>>>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_21.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_ANNOTATION_VECTOR_VTABLE));
        self.m().value = vector::new_move(value);
    }
}

impl ParseResultHolder<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>> {
    #[inline]
    pub unsafe fn destroy_bit_field_declaration(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_BIT_FIELD_DECLARATION_VECTOR_VTABLE));
        self.value.destroy_3();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_33.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_BIT_FIELD_DECLARATION_VECTOR_VTABLE));
        self.m().value = vector::new_move(value);
    }
}

impl ParseResultHolder<vector<ClassFieldExpression, allocator<ClassFieldExpression>>> {
    #[inline]
    pub unsafe fn destroy_class_field_expression_vector(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_CLASS_FIELD_EXPRESSION_VECTOR_VTABLE));
        self.value.destroy_4();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_31.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_CLASS_FIELD_EXPRESSION_VECTOR_VTABLE));
        self.m().value = vector::new_move(value);
    }
}

impl ParseResultHolder<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>> {
    #[inline]
    pub unsafe fn destroy_declaration(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_DECLARATION_PTR_VTABLE));
        self.value.destroy_3();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_37.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_DECLARATION_PTR_VTABLE));
        self.m().value = vector::new_move(value);
    }
}

impl ParseResultHolder<vector<EnumEntry, allocator<EnumEntry>>> {
    #[inline]
    pub unsafe fn destroy_enum_entry_vector(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_ENUM_ENTRY_VECTOR_VTABLE));
        self.value.destroy_4();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<vector<EnumEntry, allocator<EnumEntry>>>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_18.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_ENUM_ENTRY_VECTOR_VTABLE));
        self.m().value = vector::new_move(value);
    }
}

impl ParseResultHolder<vector<Ptr<Expression>, allocator<Ptr<Expression>>>> {
    #[inline]
    pub unsafe fn destroy_expression(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_EXPRESSION_VECTOR_VTABLE));
        self.value.destroy_3();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_39.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_EXPRESSION_VECTOR_VTABLE));
        self.m().value = vector::new_move(value);
    }
}

impl ParseResultHolder<GenericParameters> {
    #[inline]
    pub unsafe fn destroy_generic_parameters(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_GENERIC_PARAMETERS_VTABLE));
        self.value.destroy_3();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<GenericParameters>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_54.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_GENERIC_PARAMETERS_VTABLE));
        self.m().value = GenericParameters::new_move(value);
    }
}

impl ParseResultHolder<LabelAndTypesVector> {
    #[inline]
    pub unsafe fn destroy_label_and_types_vector(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_LABEL_AND_TYPES_VECTOR_VTABLE));
        self.value.destroy_4();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<LabelAndTypesVector>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_45.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_LABEL_AND_TYPES_VECTOR_VTABLE));
        self.m().value = LabelAndTypesVector::new_move(value);
    }
}

impl ParseResultHolder<vector<NameAndExpression, allocator<NameAndExpression>>> {
    #[inline]
    pub unsafe fn destroy_name_and_expression(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_NAME_AND_EXPRESSION_VECTOR_VTABLE));
        self.value.destroy_3();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<vector<NameAndExpression, allocator<NameAndExpression>>>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_30.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_NAME_AND_EXPRESSION_VECTOR_VTABLE));
        self.m().value = vector::new_move(value);
    }
}

impl ParseResultHolder<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>> {
    #[inline]
    pub unsafe fn destroy_name_and_type_expression(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_NAME_AND_TYPE_EXPRESSION_VECTOR_VTABLE));
        self.value.destroy_3();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_27.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_NAME_AND_TYPE_EXPRESSION_VECTOR_VTABLE));
        self.m().value = vector::new_move(value);
    }
}

impl ParseResultHolder<vector<Ptr<Statement>, allocator<Ptr<Statement>>>> {
    #[inline]
    pub unsafe fn destroy_statement(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_STATEMENT_VECTOR_VTABLE));
        self.value.destroy_3();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_36.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_STATEMENT_VECTOR_VTABLE));
        self.m().value = vector::new_move(value);
    }
}

impl ParseResultHolder<vector<StructFieldExpression, allocator<StructFieldExpression>>> {
    #[inline]
    pub unsafe fn destroy_struct_field_expression(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_STRUCT_FIELD_EXPRESSION_VECTOR_VTABLE));
        self.value.destroy_3();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<vector<StructFieldExpression, allocator<StructFieldExpression>>>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_32.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_STRUCT_FIELD_EXPRESSION_VECTOR_VTABLE));
        self.m().value = vector::new_move(value);
    }
}

impl ParseResultHolder<vector<Ptr<TryHandler>, allocator<Ptr<TryHandler>>>> {
    #[inline]
    pub unsafe fn destroy_try_handler(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_TRY_HANDLER_VECTOR_VTABLE));
        self.value.destroy_3();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<vector<Ptr<TryHandler>, allocator<Ptr<TryHandler>>>>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_46.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_TRY_HANDLER_VECTOR_VTABLE));
        self.m().value = vector::new_move(value);
    }
}

impl ParseResultHolder<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>> {
    #[inline]
    pub unsafe fn destroy_type_expression(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_TYPE_EXPRESSION_VECTOR_VTABLE));
        self.value.destroy_3();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_42.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_TYPE_EXPRESSION_VECTOR_VTABLE));
        self.m().value = vector::new_move(value);
    }
}

impl ParseResultHolder<vector<TypeswitchCase, allocator<TypeswitchCase>>> {
    #[inline]
    pub unsafe fn destroy_typeswitch_case(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_TYPESWITCH_CASE_VECTOR_VTABLE));
        self.value.destroy_3();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<vector<TypeswitchCase, allocator<TypeswitchCase>>>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_50.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_TYPESWITCH_CASE_VECTOR_VTABLE));
        self.m().value = vector::new_move(value);
    }
}

impl ParseResultHolder<JsonArray> {
    #[inline]
    pub unsafe fn destroy_json_array(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_JSON_ARRAY_VTABLE));
        self.value.destroy_4();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<JsonArray>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_3.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_JSON_ARRAY_VTABLE));
        self.m().value = JsonArray::new_move(value);
    }
}

impl ParseResultHolder<Annotation> {
    #[inline]
    pub unsafe fn destroy_annotation(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_ANNOTATION_VTABLE));
        self.value.destroy();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<Annotation>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_20.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_ANNOTATION_VTABLE));
        self.value.construct_move(value);
    }
}

impl ParseResultHolder<AnnotationParameter> {
    #[inline]
    pub unsafe fn destroy_annotation_parameter(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_ANNOTATION_PARAMETER_VTABLE));
        self.value.destroy();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<AnnotationParameter>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_22.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_ANNOTATION_PARAMETER_VTABLE));
        self.m().value = AnnotationParameter::new_move(value);
    }
}

impl ParseResultHolder<ClassFieldExpression> {
    #[inline]
    pub unsafe fn destroy_class_field_expression(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_CLASS_FIELD_EXPRESSION_VTABLE));
        self.value.destroy();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<ClassFieldExpression>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_24.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_CLASS_FIELD_EXPRESSION_VTABLE));
        self.m().value = ClassFieldExpression::new_move(value);
    }
}

impl ParseResultHolder<EnumEntry> {
    #[inline]
    pub unsafe fn destroy_enum_entry(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_ENUM_ENTRY_VTABLE));
        self.value.destroy();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<EnumEntry>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_17.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_ENUM_ENTRY_VTABLE));
        self.value.construct_move(value);
    }
}

impl ParseResultHolder<ExpressionWithSource> {
    #[inline]
    pub unsafe fn destroy_expression_with_source(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_EXPRESSION_WITH_SOURCE_VTABLE));
        self.value.destroy();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<ExpressionWithSource>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_40.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_EXPRESSION_WITH_SOURCE_VTABLE));
        self.m().value = ExpressionWithSource::new_move(value);
    }
}

impl ParseResultHolder<ImplicitParameters> {
    #[inline]
    pub unsafe fn destroy_implicit_parameters(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_IMPLICIT_PARAMETERS_VTABLE));
        self.value.destroy();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<ImplicitParameters>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_28.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_IMPLICIT_PARAMETERS_VTABLE));
        self.m().value = ImplicitParameters::new_move(value);
    }
}

impl ParseResultHolder<LabelAndTypes> {
    #[inline]
    pub unsafe fn destroy_label_and_types(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_LABEL_AND_TYPES_VTABLE));
        self.value.destroy();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<LabelAndTypes>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_44.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_LABEL_AND_TYPES_VTABLE));
        self.m().value = LabelAndTypes::new_move(value);
    }
}

impl ParseResultHolder<ParameterList> {
    #[inline]
    pub unsafe fn destroy_parameter_list(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_PARAMETER_LIST_VTABLE));
        self.value.destroy();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<ParameterList>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_41.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_PARAMETER_LIST_VTABLE));
        self.m().value = ParameterList::new_move(value);
    }
}

impl ParseResultHolder<JsonValue> {
    #[inline]
    pub unsafe fn destroy_json_value(&self) {
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_JSON_VALUE_VTABLE));
        self.value.destroy();
        ParseResultHolderBase::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, value: Ptr<JsonValue>) {
        ParseResultHolderBase::construct(self, *json_parser::PARSE_RESULT_HOLDER_ID.p());

        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_JSON_VALUE_VTABLE));
        self.m().value = JsonValue::new_move(value);
    }
}

impl ParseResultHolder_2<bool> {
    #[inline]
    pub unsafe fn construct(&self, value: bool) {
        ParseResultHolderBase::construct(self, *torque_parser::PARSE_RESULT_HOLDER_ID_2.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_BOOL_VTABLE));
        self.m().value = value;
    }
}

impl ParseResultHolder<f64> {
    #[inline]
    pub unsafe fn construct(&self, value: f64) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_5.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_F64_VTABLE));
        self.m().value = value;
    }
}

impl ParseResultHolder_2<i32> {
    #[inline]
    pub unsafe fn construct(&self, value: i32) {
        ParseResultHolderBase::construct(self, *torque_parser::PARSE_RESULT_HOLDER_ID_3.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_I32_VTABLE));
        self.m().value = value;
    }
}

impl ParseResultHolder_2<optional_2<i32>> {
    #[inline]
    pub unsafe fn construct(&self, value: optional_2<i32>) {
        ParseResultHolderBase::construct(self, *torque_parser::PARSE_RESULT_HOLDER_ID_4.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_I32_OPTIONAL_VTABLE));
        self.m().value = value;
    }
}

impl ParseResultHolder<optional_2<Ptr<ClassBody>>> {
    #[inline]
    pub unsafe fn construct(&self, value: optional_2<Ptr<ClassBody>>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_52.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_CLASS_BODY_VTABLE));
        self.m().value = value;
    }
}

impl ParseResultHolder<optional_2<Ptr<Expression>>> {
    #[inline]
    pub unsafe fn construct(&self, value: optional_2<Ptr<Expression>>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_48.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_EXPRESSION_OPTIONAL_VTABLE));
        self.m().value = value;
    }
}

impl ParseResultHolder<optional_2<Ptr<Identifier>>> {
    #[inline]
    pub unsafe fn construct(&self, value: optional_2<Ptr<Identifier>>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_14.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_IDENTIFIER_OPTIONAL_VTABLE));
        self.m().value = value;
    }
}

impl ParseResultHolder<optional_2<Ptr<Statement>>> {
    #[inline]
    pub unsafe fn construct(&self, value: optional_2<Ptr<Statement>>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_47.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_STATEMENT_OPTIONAL_VTABLE));
        self.m().value = value;
    }
}

impl ParseResultHolder<optional_2<Ptr<TypeExpression>>> {
    #[inline]
    pub unsafe fn construct(&self, value: optional_2<Ptr<TypeExpression>>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_10.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_TYPE_EXPRESSION_OPTIONAL_VTABLE));
        self.m().value = value;
    }
}

impl ParseResultHolder<IntegerLiteral> {
    #[inline]
    pub unsafe fn construct(&self, value: IntegerLiteral) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_6.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_INTEGER_LITERAL_VTABLE));
        self.m().value = value;
    }
}

impl ParseResultHolder<BitFieldDeclaration> {
    #[inline]
    pub unsafe fn construct(&self, value: BitFieldDeclaration) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_26.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_BIT_FIELD_DECLARATION_VTABLE));
        self.m().value = value;
    }
}

impl ParseResultHolder<Ptr<Declaration>> {
    #[inline]
    pub unsafe fn construct(&self, value: Ptr<Declaration>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_8.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_DECLARATION_VTABLE));
        self.m().value = value;
    }
}

impl ParseResultHolder<Ptr<Expression>> {
    #[inline]
    pub unsafe fn construct(&self, value: Ptr<Expression>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_12.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_EXPRESSION_VTABLE));
        self.m().value = value;
    }
}

impl ParseResultHolder<GenericParameter> {
    #[inline]
    pub unsafe fn construct(&self, value: GenericParameter) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_53.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_GENERIC_PARAMETER_VTABLE));
        self.m().value = value;
    }
}

impl ParseResultHolder<Ptr<Identifier>> {
    #[inline]
    pub unsafe fn construct(&self, value: Ptr<Identifier>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_13.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_IDENTIFIER_VTABLE));
        self.m().value = value;
    }
}

impl ParseResultHolder_2<IncrementDecrementOperator> {
    #[inline]
    pub unsafe fn construct(&self, value: IncrementDecrementOperator) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_34.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_INCREMENT_DECREMENT_OPERATOR_VTABLE));
        self.m().value = value;
    }
}

impl ParseResultHolder<NameAndExpression> {
    #[inline]
    pub unsafe fn construct(&self, value: NameAndExpression) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_19.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_NAME_AND_EXPRESSION_VTABLE));
        self.m().value = value;
    }
}

impl ParseResultHolder<NameAndTypeExpression> {
    #[inline]
    pub unsafe fn construct(&self, value: NameAndTypeExpression) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_16.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_NAME_AND_TYPE_EXPRESSION_VTABLE));
        self.m().value = value;
    }
}

impl ParseResultHolder<Ptr<Statement>> {
    #[inline]
    pub unsafe fn construct(&self, value: Ptr<Statement>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_15.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_STATEMENT_VTABLE));
        self.m().value = value;
    }
}

impl ParseResultHolder<StructFieldExpression> {
    #[inline]
    pub unsafe fn construct(&self, value: StructFieldExpression) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_25.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_STRUCT_FIELD_EXPRESSION_VTABLE));
        self.m().value = value;
    }
}

impl ParseResultHolder<Ptr<TryHandler>> {
    #[inline]
    pub unsafe fn construct(&self, value: Ptr<TryHandler>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_11.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_TRY_HANDLER_VTABLE));
        self.m().value = value;
    }
}

impl ParseResultHolder<Ptr<TypeExpression>> {
    #[inline]
    pub unsafe fn construct(&self, value: Ptr<TypeExpression>) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_9.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_TYPE_EXPRESSION_VTABLE));
        self.m().value = value;
    }
}

impl ParseResultHolder<TypeswitchCase> {
    #[inline]
    pub unsafe fn construct(&self, value: TypeswitchCase) {
        ParseResultHolderBase::construct(self, *PARSE_RESULT_HOLDER_ID_49.p());
        self.m().vptr = Ptr::new(rt::table!(PARSE_RESULT_HOLDER_TYPESWITCH_CASE_VTABLE));
        self.m().value = value;
    }
}

pub static PARSE_RESULT_HOLDER_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIbEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_2_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIdEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_3_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIiEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_4_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIiEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_5_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalINS3_12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEEEEEE", PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo));

pub static PARSE_RESULT_HOLDER_6_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalINS3_6vectorIPNS1_14TypeExpressionENS3_9allocatorIS7_EEEEEEEE", PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo));

pub static PARSE_RESULT_HOLDER_7_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalINS1_19AnnotationParameterEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_8_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIPNS1_9ClassBodyEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_9_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIPNS1_10ExpressionEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_10_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIPNS1_10IdentifierEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_11_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalINS1_18ImplicitParametersEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_12_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIPNS1_9StatementEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_13_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIPNS1_14TypeExpressionEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_14_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr4pairINS3_12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEENS1_2ls9JsonValueEEEEE", PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo));

pub static PARSE_RESULT_HOLDER_15_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_16_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS3_4pairINS3_12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEENS1_2ls9JsonValueEEENS9_ISE_EEEEEE", PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo));

pub static PARSE_RESULT_HOLDER_17_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS3_12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEENS8_ISA_EEEEEE", PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo));

pub static PARSE_RESULT_HOLDER_18_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS4_IPNS1_11DeclarationENS3_9allocatorIS6_EEEENS7_IS9_EEEEEE", PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo));

pub static PARSE_RESULT_HOLDER_19_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_10AnnotationENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_20_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_19BitFieldDeclarationENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_21_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_20ClassFieldExpressionENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_22_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorIPNS1_11DeclarationENS3_9allocatorIS6_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_23_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_9EnumEntryENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_24_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorIPNS1_10ExpressionENS3_9allocatorIS6_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_25_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_16GenericParameterENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_26_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_13LabelAndTypesENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_27_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_17NameAndExpressionENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_28_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_21NameAndTypeExpressionENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_29_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorIPNS1_9StatementENS3_9allocatorIS6_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_30_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_21StructFieldExpressionENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_31_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorIPNS1_10TryHandlerENS3_9allocatorIS6_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_32_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorIPNS1_14TypeExpressionENS3_9allocatorIS6_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_33_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_14TypeswitchCaseENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_34_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_2ls9JsonValueENS3_9allocatorIS6_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_35_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS0_14IntegerLiteralEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_36_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_10AnnotationEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_37_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_19AnnotationParameterEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_38_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_19BitFieldDeclarationEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_39_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_20ClassFieldExpressionEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_40_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_11DeclarationEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_41_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_9EnumEntryEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_42_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_10ExpressionEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_43_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_20ExpressionWithSourceEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_44_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_16GenericParameterEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_45_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_10IdentifierEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_46_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_18ImplicitParametersEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_47_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_26IncrementDecrementOperatorEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_48_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_13LabelAndTypesEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_49_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_17NameAndExpressionEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_50_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_21NameAndTypeExpressionEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_51_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_13ParameterListEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_52_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_9StatementEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_53_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_21StructFieldExpressionEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_54_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_10TryHandlerEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_55_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_14TypeExpressionEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_56_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_14TypeswitchCaseEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

pub static PARSE_RESULT_HOLDER_57_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_2ls9JsonValueEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseResultHolderVtable<T, U = ParseResultHolder<T>> {
    pub destroy: unsafe fn(*mut U),
    pub delete: unsafe fn(*mut U),
    pub _of: PhantomData<T>,
}

pub static PARSE_RESULT_HOLDER_BOOL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<bool, ParseResultHolder_2<bool>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<bool, ParseResultHolder_2<bool>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

rt::derives!([T: Copy] ParseResultHolder_2<T> as ParseResultHolderBase);

pub static PARSE_RESULT_HOLDER_F64_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_2_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<f64, ParseResultHolder<f64>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_I32_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<i32, ParseResultHolder_2<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_3_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<i32, ParseResultHolder_2<i32>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub type ParseResultHolderVtable_2 = ParseResultHolderVtable<optional_2<i32>, ParseResultHolder_2<optional_2<i32>>>;

pub static PARSE_RESULT_HOLDER_I32_OPTIONAL_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_4_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable_2 {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_STRING_OPTIONAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<OptionalStringBasicString>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_5_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<OptionalStringBasicString, ParseResultHolder<OptionalStringBasicString>> {
        destroy: |p0| unsafe { (*p0).destroy_string_optional() },
        delete: |p0| unsafe {
            (*p0).destroy_string_optional();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_TYPE_EXPRESSION_VECTOR_OPTIONAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<OptionalTypeExpression>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_6_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<OptionalTypeExpression, ParseResultHolder<OptionalTypeExpression>> {
        destroy: |p0| unsafe { (*p0).destroy_type_expression_optional() },
        delete: |p0| unsafe {
            (*p0).destroy_type_expression_optional();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_ANNOTATION_PARAMETER_OPTIONAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<OptionalAnnotationParameter>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_7_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<OptionalAnnotationParameter, ParseResultHolder<OptionalAnnotationParameter>> {
        destroy: |p0| unsafe { (*p0).destroy_annotation_parameter_optional() },
        delete: |p0| unsafe {
            (*p0).destroy_annotation_parameter_optional();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_CLASS_BODY_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<optional_2<Ptr<ClassBody>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_8_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<optional_2<Ptr<ClassBody>>, ParseResultHolder<optional_2<Ptr<ClassBody>>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_EXPRESSION_OPTIONAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<optional_2<Ptr<Expression>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_9_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<optional_2<Ptr<Expression>>, ParseResultHolder<optional_2<Ptr<Expression>>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_IDENTIFIER_OPTIONAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<optional_2<Ptr<Identifier>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_10_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<optional_2<Ptr<Identifier>>, ParseResultHolder<optional_2<Ptr<Identifier>>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_IMPLICIT_PARAMETERS_OPTIONAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<OptionalImplicitParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_11_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<OptionalImplicitParameters, ParseResultHolder<OptionalImplicitParameters>> {
        destroy: |p0| unsafe { (*p0).destroy_implicit_parameters_optional() },
        delete: |p0| unsafe {
            (*p0).destroy_implicit_parameters_optional();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_STATEMENT_OPTIONAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<optional_2<Ptr<Statement>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_12_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<optional_2<Ptr<Statement>>, ParseResultHolder<optional_2<Ptr<Statement>>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_TYPE_EXPRESSION_OPTIONAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<optional_2<Ptr<TypeExpression>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_13_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        optional_2<Ptr<TypeExpression>>,
        ParseResultHolder<optional_2<Ptr<TypeExpression>>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_STRING_PAIR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<pair<string, JsonValue>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_14_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<pair<string, JsonValue>, ParseResultHolder<pair<string, JsonValue>>> {
        destroy: |p0| unsafe { (*p0).destroy_string_pair() },
        delete: |p0| unsafe {
            (*p0).destroy_string_pair();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_STRING_BASIC_STRING_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<string>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_15_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<string, ParseResultHolder<string>> {
            destroy: |p0| unsafe { (*p0).destroy_string_basic_string() },
            delete: |p0| unsafe {
                (*p0).destroy_string_basic_string();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_STRING_PAIR_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<VectorStringPairJsonValue_2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_16_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<VectorStringPairJsonValue_2, ParseResultHolder<VectorStringPairJsonValue_2>> {
        destroy: |p0| unsafe { (*p0).destroy_string_pair_vector() },
        delete: |p0| unsafe {
            (*p0).destroy_string_pair_vector();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_STRING_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<string, allocator<string>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_17_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<string, allocator<string>>,
        ParseResultHolder<vector<string, allocator<string>>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_string_vector() },
        delete: |p0| unsafe {
            (*p0).destroy_string_vector();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_DECLARATION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<VectorDeclaration>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_18_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<VectorDeclaration, ParseResultHolder<VectorDeclaration>> {
        destroy: |p0| unsafe { (*p0).destroy_declaration_vector() },
        delete: |p0| unsafe {
            (*p0).destroy_declaration_vector();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_ANNOTATION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<Annotation, allocator<Annotation>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_19_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<Annotation, allocator<Annotation>>,
        ParseResultHolder<vector<Annotation, allocator<Annotation>>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_annotation_vector() },
        delete: |p0| unsafe {
            (*p0).destroy_annotation_vector();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_BIT_FIELD_DECLARATION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_20_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>,
        ParseResultHolder<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_bit_field_declaration() },
        delete: |p0| unsafe {
            (*p0).destroy_bit_field_declaration();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_CLASS_FIELD_EXPRESSION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_21_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<ClassFieldExpression, allocator<ClassFieldExpression>>,
        ParseResultHolder<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_class_field_expression_vector() },
        delete: |p0| unsafe {
            (*p0).destroy_class_field_expression_vector();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_DECLARATION_PTR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_22_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>,
        ParseResultHolder<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_declaration() },
        delete: |p0| unsafe {
            (*p0).destroy_declaration();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_ENUM_ENTRY_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<EnumEntry, allocator<EnumEntry>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_23_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<EnumEntry, allocator<EnumEntry>>,
        ParseResultHolder<vector<EnumEntry, allocator<EnumEntry>>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_enum_entry_vector() },
        delete: |p0| unsafe {
            (*p0).destroy_enum_entry_vector();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_EXPRESSION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_24_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
        ParseResultHolder<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_expression() },
        delete: |p0| unsafe {
            (*p0).destroy_expression();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_GENERIC_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<GenericParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_25_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<GenericParameters, ParseResultHolder<GenericParameters>> {
        destroy: |p0| unsafe { (*p0).destroy_generic_parameters() },
        delete: |p0| unsafe {
            (*p0).destroy_generic_parameters();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_LABEL_AND_TYPES_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<LabelAndTypesVector>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_26_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<LabelAndTypesVector, ParseResultHolder<LabelAndTypesVector>> {
        destroy: |p0| unsafe { (*p0).destroy_label_and_types_vector() },
        delete: |p0| unsafe {
            (*p0).destroy_label_and_types_vector();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_NAME_AND_EXPRESSION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<NameAndExpression, allocator<NameAndExpression>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_27_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<NameAndExpression, allocator<NameAndExpression>>,
        ParseResultHolder<vector<NameAndExpression, allocator<NameAndExpression>>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_name_and_expression() },
        delete: |p0| unsafe {
            (*p0).destroy_name_and_expression();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_NAME_AND_TYPE_EXPRESSION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_28_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>,
        ParseResultHolder<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_name_and_type_expression() },
        delete: |p0| unsafe {
            (*p0).destroy_name_and_type_expression();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_STATEMENT_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_29_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
        ParseResultHolder<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_statement() },
        delete: |p0| unsafe {
            (*p0).destroy_statement();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_STRUCT_FIELD_EXPRESSION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<StructFieldExpression, allocator<StructFieldExpression>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_30_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<StructFieldExpression, allocator<StructFieldExpression>>,
        ParseResultHolder<vector<StructFieldExpression, allocator<StructFieldExpression>>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_struct_field_expression() },
        delete: |p0| unsafe {
            (*p0).destroy_struct_field_expression();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_TRY_HANDLER_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<Ptr<TryHandler>, allocator<Ptr<TryHandler>>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_31_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<Ptr<TryHandler>, allocator<Ptr<TryHandler>>>,
        ParseResultHolder<vector<Ptr<TryHandler>, allocator<Ptr<TryHandler>>>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_try_handler() },
        delete: |p0| unsafe {
            (*p0).destroy_try_handler();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_TYPE_EXPRESSION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_32_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>,
        ParseResultHolder<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_type_expression() },
        delete: |p0| unsafe {
            (*p0).destroy_type_expression();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_TYPESWITCH_CASE_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<TypeswitchCase, allocator<TypeswitchCase>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_33_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<TypeswitchCase, allocator<TypeswitchCase>>,
        ParseResultHolder<vector<TypeswitchCase, allocator<TypeswitchCase>>>,
    > {
        destroy: |p0| unsafe { (*p0).destroy_typeswitch_case() },
        delete: |p0| unsafe {
            (*p0).destroy_typeswitch_case();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_JSON_ARRAY_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<JsonArray>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_34_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<JsonArray, ParseResultHolder<JsonArray>> {
            destroy: |p0| unsafe { (*p0).destroy_json_array() },
            delete: |p0| unsafe {
                (*p0).destroy_json_array();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_INTEGER_LITERAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<IntegerLiteral>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_35_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<IntegerLiteral, ParseResultHolder<IntegerLiteral>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_ANNOTATION_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<Annotation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_36_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<Annotation, ParseResultHolder<Annotation>> {
            destroy: |p0| unsafe { (*p0).destroy_annotation() },
            delete: |p0| unsafe {
                (*p0).destroy_annotation();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_ANNOTATION_PARAMETER_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<AnnotationParameter>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_37_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<AnnotationParameter, ParseResultHolder<AnnotationParameter>> {
        destroy: |p0| unsafe { (*p0).destroy_annotation_parameter() },
        delete: |p0| unsafe {
            (*p0).destroy_annotation_parameter();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_BIT_FIELD_DECLARATION_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<BitFieldDeclaration>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_38_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<BitFieldDeclaration, ParseResultHolder<BitFieldDeclaration>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_CLASS_FIELD_EXPRESSION_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<ClassFieldExpression>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_39_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<ClassFieldExpression, ParseResultHolder<ClassFieldExpression>> {
        destroy: |p0| unsafe { (*p0).destroy_class_field_expression() },
        delete: |p0| unsafe {
            (*p0).destroy_class_field_expression();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_DECLARATION_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<Ptr<Declaration>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_40_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<Ptr<Declaration>, ParseResultHolder<Ptr<Declaration>>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_ENUM_ENTRY_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<EnumEntry>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_41_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<EnumEntry, ParseResultHolder<EnumEntry>> {
            destroy: |p0| unsafe { (*p0).destroy_enum_entry() },
            delete: |p0| unsafe {
                (*p0).destroy_enum_entry();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_EXPRESSION_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<Ptr<Expression>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_42_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<Ptr<Expression>, ParseResultHolder<Ptr<Expression>>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_EXPRESSION_WITH_SOURCE_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<ExpressionWithSource>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_43_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<ExpressionWithSource, ParseResultHolder<ExpressionWithSource>> {
        destroy: |p0| unsafe { (*p0).destroy_expression_with_source() },
        delete: |p0| unsafe {
            (*p0).destroy_expression_with_source();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_GENERIC_PARAMETER_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<GenericParameter>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_44_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<GenericParameter, ParseResultHolder<GenericParameter>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_IDENTIFIER_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<Ptr<Identifier>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_45_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<Ptr<Identifier>, ParseResultHolder<Ptr<Identifier>>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_IMPLICIT_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<ImplicitParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_46_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<ImplicitParameters, ParseResultHolder<ImplicitParameters>> {
        destroy: |p0| unsafe { (*p0).destroy_implicit_parameters() },
        delete: |p0| unsafe {
            (*p0).destroy_implicit_parameters();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_INCREMENT_DECREMENT_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<IncrementDecrementOperator, ParseResultHolder_2<IncrementDecrementOperator>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_47_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<IncrementDecrementOperator, ParseResultHolder_2<IncrementDecrementOperator>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_LABEL_AND_TYPES_VTABLE: rt::Const<
    (rt::VTable<ParseResultHolderVtable<LabelAndTypes>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_48_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<LabelAndTypes, ParseResultHolder<LabelAndTypes>> {
        destroy: |p0| unsafe { (*p0).destroy_label_and_types() },
        delete: |p0| unsafe {
            (*p0).destroy_label_and_types();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_NAME_AND_EXPRESSION_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<NameAndExpression>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_49_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<NameAndExpression, ParseResultHolder<NameAndExpression>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_NAME_AND_TYPE_EXPRESSION_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<NameAndTypeExpression>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_50_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<NameAndTypeExpression, ParseResultHolder<NameAndTypeExpression>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_PARAMETER_LIST_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<ParameterList>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_51_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<ParameterList, ParseResultHolder<ParameterList>> {
            destroy: |p0| unsafe { (*p0).destroy_parameter_list() },
            delete: |p0| unsafe {
                (*p0).destroy_parameter_list();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_STATEMENT_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<Ptr<Statement>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_52_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<Ptr<Statement>, ParseResultHolder<Ptr<Statement>>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_STRUCT_FIELD_EXPRESSION_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<StructFieldExpression>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_53_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<StructFieldExpression, ParseResultHolder<StructFieldExpression>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_TRY_HANDLER_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<Ptr<TryHandler>>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_54_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<Ptr<TryHandler>, ParseResultHolder<Ptr<TryHandler>>> {
            destroy: |p0| unsafe { (*p0).destroy() },
            delete: |p0| unsafe {
                (*p0).destroy();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_TYPE_EXPRESSION_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<Ptr<TypeExpression>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_55_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<Ptr<TypeExpression>, ParseResultHolder<Ptr<TypeExpression>>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_TYPESWITCH_CASE_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<TypeswitchCase>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_56_TYPE_INFO.p().raw() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<TypeswitchCase, ParseResultHolder<TypeswitchCase>> {
        destroy: |p0| unsafe { (*p0).destroy() },
        delete: |p0| unsafe {
            (*p0).destroy();
            rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
        },
        _of: PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_JSON_VALUE_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<JsonValue>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_57_TYPE_INFO.p().raw() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<JsonValue, ParseResultHolder<JsonValue>> {
            destroy: |p0| unsafe { (*p0).destroy_json_value() },
            delete: |p0| unsafe {
                (*p0).destroy_json_value();
                rt::operator_delete(Ptr::new(p0 as *mut rt::c_void));
            },
            _of: PhantomData,
        },
    },));

rt::forward!(ParseResultHolder_2<bool> as ConstructBool<bool>: construct(&self, value: bool) = Self::construct);
rt::forward!(ParseResultHolder<f64> as ConstructF64<f64>: construct(&self, value: f64) = Self::construct);
rt::forward!(ParseResultHolder_2<i32> as ConstructBool<i32>: construct(&self, value: i32) = Self::construct);
rt::forward!(ParseResultHolder_2<optional_2<i32>> as ConstructBool<optional_2<i32>>: construct(&self, value: optional_2<i32>) = Self::construct);
rt::forward!(ParseResultHolder<OptionalStringBasicString> as ConstructOptional<string>: construct(&self, value: Ptr<OptionalStringBasicString>) = Self::construct);
rt::forward!(ParseResultHolder<OptionalTypeExpression> as ConstructOptional<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>: construct(&self, value: Ptr<OptionalTypeExpression>) = Self::construct);
rt::forward!(ParseResultHolder<OptionalAnnotationParameter> as ConstructOptional<AnnotationParameter>: construct(&self, value: Ptr<OptionalAnnotationParameter>) = Self::construct);
rt::forward!(ParseResultHolder<optional_2<Ptr<ClassBody>>> as ConstructF64<optional_2<Ptr<ClassBody>>>: construct(&self, value: optional_2<Ptr<ClassBody>>) = Self::construct);
rt::forward!(ParseResultHolder<optional_2<Ptr<Expression>>> as ConstructF64<optional_2<Ptr<Expression>>>: construct(&self, value: optional_2<Ptr<Expression>>) = Self::construct);
rt::forward!(ParseResultHolder<optional_2<Ptr<Identifier>>> as ConstructF64<optional_2<Ptr<Identifier>>>: construct(&self, value: optional_2<Ptr<Identifier>>) = Self::construct);
rt::forward!(ParseResultHolder<OptionalImplicitParameters> as ConstructOptional<ImplicitParameters>: construct(&self, value: Ptr<OptionalImplicitParameters>) = Self::construct);
rt::forward!(ParseResultHolder<optional_2<Ptr<Statement>>> as ConstructF64<optional_2<Ptr<Statement>>>: construct(&self, value: optional_2<Ptr<Statement>>) = Self::construct);
rt::forward!(ParseResultHolder<optional_2<Ptr<TypeExpression>>> as ConstructF64<optional_2<Ptr<TypeExpression>>>: construct(&self, value: optional_2<Ptr<TypeExpression>>) = Self::construct);
rt::forward!(ParseResultHolder<string> as Construct<string>: construct(&self, value: Ptr<string>) = Self::construct);
rt::forward!(ParseResultHolder<VectorStringPairJsonValue_2> as Construct<VectorStringPairJsonValue_2>: construct(&self, value: Ptr<VectorStringPairJsonValue_2>) = Self::construct);
rt::forward!(ParseResultHolder<vector<string, allocator<string>>> as Construct<vector<string, allocator<string>>>: construct(&self, value: Ptr<vector<string, allocator<string>>>) = Self::construct);
rt::forward!(ParseResultHolder<VectorDeclaration> as Construct<VectorDeclaration>: construct(&self, value: Ptr<VectorDeclaration>) = Self::construct);
rt::forward!(ParseResultHolder<vector<Annotation, allocator<Annotation>>> as Construct<vector<Annotation, allocator<Annotation>>>: construct(&self, value: Ptr<vector<Annotation, allocator<Annotation>>>) = Self::construct);
rt::forward!(ParseResultHolder<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>> as Construct<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>: construct(&self, value: Ptr<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>) = Self::construct);
rt::forward!(ParseResultHolder<vector<ClassFieldExpression, allocator<ClassFieldExpression>>> as Construct<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>: construct(&self, value: Ptr<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>) = Self::construct);
rt::forward!(ParseResultHolder<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>> as Construct<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>: construct(&self, value: Ptr<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>) = Self::construct);
rt::forward!(ParseResultHolder<vector<EnumEntry, allocator<EnumEntry>>> as Construct<vector<EnumEntry, allocator<EnumEntry>>>: construct(&self, value: Ptr<vector<EnumEntry, allocator<EnumEntry>>>) = Self::construct);
rt::forward!(ParseResultHolder<vector<Ptr<Expression>, allocator<Ptr<Expression>>>> as Construct<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>: construct(&self, value: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>) = Self::construct);
rt::forward!(ParseResultHolder<GenericParameters> as Construct<GenericParameters>: construct(&self, value: Ptr<GenericParameters>) = Self::construct);
rt::forward!(ParseResultHolder<LabelAndTypesVector> as Construct<LabelAndTypesVector>: construct(&self, value: Ptr<LabelAndTypesVector>) = Self::construct);
rt::forward!(ParseResultHolder<vector<NameAndExpression, allocator<NameAndExpression>>> as Construct<vector<NameAndExpression, allocator<NameAndExpression>>>: construct(&self, value: Ptr<vector<NameAndExpression, allocator<NameAndExpression>>>) = Self::construct);
rt::forward!(ParseResultHolder<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>> as Construct<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>: construct(&self, value: Ptr<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>) = Self::construct);
rt::forward!(ParseResultHolder<vector<Ptr<Statement>, allocator<Ptr<Statement>>>> as Construct<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>: construct(&self, value: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>) = Self::construct);
rt::forward!(ParseResultHolder<vector<StructFieldExpression, allocator<StructFieldExpression>>> as Construct<vector<StructFieldExpression, allocator<StructFieldExpression>>>: construct(&self, value: Ptr<vector<StructFieldExpression, allocator<StructFieldExpression>>>) = Self::construct);
rt::forward!(ParseResultHolder<vector<Ptr<TryHandler>, allocator<Ptr<TryHandler>>>> as Construct<vector<Ptr<TryHandler>, allocator<Ptr<TryHandler>>>>: construct(&self, value: Ptr<vector<Ptr<TryHandler>, allocator<Ptr<TryHandler>>>>) = Self::construct);
rt::forward!(ParseResultHolder<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>> as Construct<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>: construct(&self, value: Ptr<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>) = Self::construct);
rt::forward!(ParseResultHolder<vector<TypeswitchCase, allocator<TypeswitchCase>>> as Construct<vector<TypeswitchCase, allocator<TypeswitchCase>>>: construct(&self, value: Ptr<vector<TypeswitchCase, allocator<TypeswitchCase>>>) = Self::construct);
rt::forward!(ParseResultHolder<JsonArray> as Construct<JsonArray>: construct(&self, value: Ptr<JsonArray>) = Self::construct);
rt::forward!(ParseResultHolder<IntegerLiteral> as ConstructF64<IntegerLiteral>: construct(&self, value: IntegerLiteral) = Self::construct);
rt::forward!(ParseResultHolder<AnnotationParameter> as Construct<AnnotationParameter>: construct(&self, value: Ptr<AnnotationParameter>) = Self::construct);
rt::forward!(ParseResultHolder<BitFieldDeclaration> as ConstructF64<BitFieldDeclaration>: construct(&self, value: BitFieldDeclaration) = Self::construct);
rt::forward!(ParseResultHolder<Ptr<Declaration>> as ConstructF64<Ptr<Declaration>>: construct(&self, value: Ptr<Declaration>) = Self::construct);
rt::forward!(ParseResultHolder<Ptr<Expression>> as ConstructF64<Ptr<Expression>>: construct(&self, value: Ptr<Expression>) = Self::construct);
rt::forward!(ParseResultHolder<ExpressionWithSource> as Construct<ExpressionWithSource>: construct(&self, value: Ptr<ExpressionWithSource>) = Self::construct);
rt::forward!(ParseResultHolder<GenericParameter> as ConstructF64<GenericParameter>: construct(&self, value: GenericParameter) = Self::construct);
rt::forward!(ParseResultHolder<Ptr<Identifier>> as ConstructF64<Ptr<Identifier>>: construct(&self, value: Ptr<Identifier>) = Self::construct);
rt::forward!(ParseResultHolder<ImplicitParameters> as Construct<ImplicitParameters>: construct(&self, value: Ptr<ImplicitParameters>) = Self::construct);
rt::forward!(ParseResultHolder_2<IncrementDecrementOperator> as ConstructBool<IncrementDecrementOperator>: construct(&self, value: IncrementDecrementOperator) = Self::construct);
rt::forward!(ParseResultHolder<LabelAndTypes> as Construct<LabelAndTypes>: construct(&self, value: Ptr<LabelAndTypes>) = Self::construct);
rt::forward!(ParseResultHolder<NameAndExpression> as ConstructF64<NameAndExpression>: construct(&self, value: NameAndExpression) = Self::construct);
rt::forward!(ParseResultHolder<NameAndTypeExpression> as ConstructF64<NameAndTypeExpression>: construct(&self, value: NameAndTypeExpression) = Self::construct);
rt::forward!(ParseResultHolder<ParameterList> as Construct<ParameterList>: construct(&self, value: Ptr<ParameterList>) = Self::construct);
rt::forward!(ParseResultHolder<Ptr<Statement>> as ConstructF64<Ptr<Statement>>: construct(&self, value: Ptr<Statement>) = Self::construct);
rt::forward!(ParseResultHolder<StructFieldExpression> as ConstructF64<StructFieldExpression>: construct(&self, value: StructFieldExpression) = Self::construct);
rt::forward!(ParseResultHolder<Ptr<TryHandler>> as ConstructF64<Ptr<TryHandler>>: construct(&self, value: Ptr<TryHandler>) = Self::construct);
rt::forward!(ParseResultHolder<Ptr<TypeExpression>> as ConstructF64<Ptr<TypeExpression>>: construct(&self, value: Ptr<TypeExpression>) = Self::construct);
rt::forward!(ParseResultHolder<TypeswitchCase> as ConstructF64<TypeswitchCase>: construct(&self, value: TypeswitchCase) = Self::construct);
rt::forward!(ParseResultHolder<JsonValue> as Construct<JsonValue>: construct(&self, value: Ptr<JsonValue>) = Self::construct);

impl ParseResultHolderBase {
    pub unsafe fn cast_2<T: Copy>(&self) -> Ptr<T>
    where
        ParseResultHolder_2<T>: Id_2,
    {
        check_eq!(
            *<ParseResultHolder_2<T> as Id_2>::value().p(),
            self.type_id,
            c"ParseResultHolder<T>::id == type_id_"
        );
        self.p().cast::<ParseResultHolder_2<T>>().value.p()
    }

    pub unsafe fn cast<T: Copy>(&self) -> Ptr<T>
    where
        ParseResultHolder<T>: Id,
    {
        check_eq!(*<ParseResultHolder<T> as Id>::value().p(), self.type_id, c"ParseResultHolder<T>::id == type_id_");
        self.p().cast::<ParseResultHolder<T>>().value.p()
    }
}

pub trait Id: Sized {
    unsafe fn value() -> &'static rt::Const<TypeId>;
}

pub trait Id_2: Sized {
    unsafe fn value() -> &'static rt::Const<TypeId>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseResult {
    pub value: unique_ptr<ParseResultHolderBase, default_delete<ParseResultHolderBase>>,
}

impl ParseResult {
    #[inline]
    pub unsafe fn new_move(other: Ptr<Self>) -> Self { Self { value: unique_ptr::new_move(other.value.p()) } }

    #[inline]
    pub unsafe fn destroy(&self) { self.value.destroy::<(), (), (), ()>(); }
}

rt::forward!(ParseResult as NewWithZone<Ptr<ParseResult>, false, (), (), (), false>: new(other: Ptr<ParseResult>) -> Self = Self::new_move);

impl ParseResult {
    #[inline]
    pub unsafe fn new_3<T: Copy>(x: T) -> Self
    where
        ParseResultHolder_2<T>: ConstructBool<T>,
    {
        Self {
            value: unique_ptr::with_ptr(
                ({
                    let p = rt::operator_new(size_of::<ParseResultHolder_2<T>>()).cast::<ParseResultHolder_2<T>>();

                    <ParseResultHolder_2<T> as ConstructBool<T>>::construct(&p, x);
                    p
                })
                .cast(),
            ),
        }
    }

    #[inline]
    pub unsafe fn new<T: Copy>(x: T) -> Self
    where
        ParseResultHolder<T>: ConstructF64<T>,
    {
        Self {
            value: unique_ptr::with_ptr(
                ({
                    let p = rt::operator_new(size_of::<ParseResultHolder<T>>()).cast::<ParseResultHolder<T>>();

                    <ParseResultHolder<T> as ConstructF64<T>>::construct(&p, x);
                    p
                })
                .cast(),
            ),
        }
    }

    #[inline]
    pub unsafe fn from_optional<T: Copy>(
        x: Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
    ) -> Self
    where
        optional<T, __optional_move_base<T, __optional_destruct_base<T>>>: rt::Destroy,
        ParseResultHolder<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>: ConstructOptional<T>,
        Ptr<T>: ConstructAtJsonObject<Ptr<T>, T>,
    {
        Self {
            value: {
                rt::temp!(t, optional<T, __optional_move_base<T, __optional_destruct_base<T>>>);
                unique_ptr::<ParseResultHolderBase, default_delete<ParseResultHolderBase>>::with_ptr(({
                let p = rt::operator_new(size_of::<ParseResultHolder<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>>()).cast::<ParseResultHolder<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>>();
                
                <ParseResultHolder<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>> as ConstructOptional<T>>::construct(&p, {
                    t.p().construct_move_optional_move(x);
                    t.live()
                });
                p
            }).cast())
            },
        }
    }

    #[inline]
    pub unsafe fn new_2<T: Copy>(x: Ptr<T>) -> Self
    where
        T: rt::Destroy + NewWithZone<Ptr<T>, false, (), (), (), false>,
        ParseResultHolder<T>: Construct<T>,
    {
        Self {
            value: {
                rt::temp!(t, T);
                unique_ptr::<ParseResultHolderBase, default_delete<ParseResultHolderBase>>::with_ptr(
                    ({
                        let p = rt::operator_new(size_of::<ParseResultHolder<T>>()).cast::<ParseResultHolder<T>>();

                        <ParseResultHolder<T> as Construct<T>>::construct(&p, {
                            *t.p().m() = <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(x);
                            t.live()
                        });
                        p
                    })
                    .cast(),
                )
            },
        }
    }

    #[inline]
    pub unsafe fn cast<T: Copy>(&self) -> Ptr<T>
    where
        ParseResultHolder<T>: Id,
    {
        (*self.value.arrow()).cast::<T>()
    }

    #[inline]
    pub unsafe fn cast_move_2<T: Copy>(&self) -> Ptr<T>
    where
        ParseResultHolder_2<T>: Id_2,
    {
        (*self.value.arrow()).cast_2::<T>()
    }

    #[inline]
    pub unsafe fn cast_move<T: Copy>(&self) -> Ptr<T>
    where
        ParseResultHolder<T>: Id,
    {
        (*self.value.arrow()).cast::<T>()
    }

    #[inline]
    pub unsafe fn from_string(x: Ptr<pair<string, JsonValue>>) -> Self {
        Self {
            value: {
                rt::temp!(t, pair<string, JsonValue>);
                unique_ptr::<ParseResultHolderBase, default_delete<ParseResultHolderBase>>::with_ptr(
                    ({
                        let p = rt::operator_new(size_of::<ParseResultHolder<pair<string, JsonValue>>>())
                            .cast::<ParseResultHolder<pair<string, JsonValue>>>();

                        p.construct({
                            *t.p().m() = pair::new_move_pair_move_2(x);
                            t.live()
                        });
                        p
                    })
                    .cast(),
                )
            },
        }
    }

    #[inline]
    pub unsafe fn from_annotation(x: Ptr<Annotation>) -> Self {
        Self {
            value: {
                rt::temp!(t, Annotation);
                unique_ptr::<ParseResultHolderBase, default_delete<ParseResultHolderBase>>::with_ptr(
                    ({
                        let p = rt::operator_new(size_of::<ParseResultHolder<Annotation>>())
                            .cast::<ParseResultHolder<Annotation>>();

                        p.construct({
                            t.p().construct_move(x);
                            t.live()
                        });
                        p
                    })
                    .cast(),
                )
            },
        }
    }

    #[inline]
    pub unsafe fn from_class_field_expression(x: Ptr<ClassFieldExpression>) -> Self {
        Self {
            value: {
                rt::temp!(t, ClassFieldExpression);
                unique_ptr::<ParseResultHolderBase, default_delete<ParseResultHolderBase>>::with_ptr(
                    ({
                        let p = rt::operator_new(size_of::<ParseResultHolder<ClassFieldExpression>>())
                            .cast::<ParseResultHolder<ClassFieldExpression>>();

                        p.construct({
                            *t.p().m() = ClassFieldExpression::new_move(x);
                            t.live()
                        });
                        p
                    })
                    .cast(),
                )
            },
        }
    }

    #[inline]
    pub unsafe fn from_enum_entry(x: Ptr<EnumEntry>) -> Self {
        Self {
            value: {
                rt::temp!(t, EnumEntry);
                unique_ptr::<ParseResultHolderBase, default_delete<ParseResultHolderBase>>::with_ptr(
                    ({
                        let p = rt::operator_new(size_of::<ParseResultHolder<EnumEntry>>())
                            .cast::<ParseResultHolder<EnumEntry>>();

                        p.construct({
                            t.p().construct_move(x);
                            t.live()
                        });
                        p
                    })
                    .cast(),
                )
            },
        }
    }
}

impl rt::Destroy for ParseResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParseResult) { ParseResult::destroy(&*this) }
}

pub trait ConstructBool<T>: Sized {
    unsafe fn construct(&self, value: T);
}

pub trait ConstructF64<T>: Sized {
    unsafe fn construct(&self, value: T);
}

pub trait ConstructOptional<T>: Sized {
    unsafe fn construct(&self, value: Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>);
}

pub trait Construct<T>: Sized {
    unsafe fn construct(&self, value: Ptr<T>);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchedInput {
    pub begin: Ptr<i8>,
    pub end: Ptr<i8>,
    pub pos: SourcePosition,
}

impl MatchedInput {
    #[inline]
    pub unsafe fn new(begin: Ptr<i8>, end: Ptr<i8>, pos: SourcePosition) -> Self { Self { begin, end, pos } }

    #[inline]
    pub unsafe fn to_string(&self, ret: Ptr<string>) {
        *ret.m() = string::with_first_str(self.begin, self.end, rt::zeroed!(allocator<i8>));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseResultIterator {
    pub results: vector<ParseResult, allocator<ParseResult>>,
    pub i: usize,
    pub matched_input: MatchedInput,
}

impl ParseResultIterator {
    #[inline]
    pub unsafe fn destroy(&self) { self.results.destroy_4(); }

    #[inline]
    pub unsafe fn new(results: Ptr<vector<ParseResult, allocator<ParseResult>>>, matched_input: MatchedInput) -> Self {
        Self { results: vector::new_move(results), i: 0, matched_input }
    }

    #[inline]
    pub unsafe fn next(&self) -> ParseResult {
        check_lt!(self.i, self.results.size(), c"i_ < results_.size()");
        ParseResult::new_move(self.results.index_mut({
            let v = self.i;
            self.m().i = v.wrapping_add(1);
            v
        }))
    }

    #[inline]
    pub unsafe fn next_as_3<T: Copy>(&self) -> T
    where
        ParseResultHolder_2<T>: Id_2,
    {
        *(*Ptr::to(&mut rt::scoped(self.next()).0)).cast_move_2::<T>()
    }

    #[inline]
    pub unsafe fn next_as<T: Copy>(&self) -> T
    where
        ParseResultHolder<T>: Id,
    {
        *(*Ptr::to(&mut rt::scoped(self.next()).0)).cast_move::<T>()
    }

    #[inline]
    pub unsafe fn next_as_optional<T: Copy>(
        &self,
        ret: Ptr<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
    ) where
        Ptr<T>: ConstructAtJsonObject<Ptr<T>, T>,
        ParseResultHolder<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>: Id,
    {
        ret.construct_move_optional_move(
            (*Ptr::to(&mut rt::scoped(self.next()).0))
                .cast_move::<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>(),
        );
    }

    #[inline]
    pub unsafe fn next_as_2<T: Copy>(&self, ret: Ptr<T>)
    where
        T: NewWithZone<Ptr<T>, false, (), (), (), false>,
        ParseResultHolder<T>: Id,
    {
        *ret.m() = {
            <T as NewWithZone<Ptr<T>, false, (), (), (), false>>::new(
                (*Ptr::to(&mut rt::scoped(self.next()).0)).cast_move::<T>(),
            )
        };
    }

    #[inline]
    pub unsafe fn next_as_string(&self, ret: Ptr<pair<string, JsonValue>>) {
        *ret.m() = {
            pair::<string, JsonValue>::new_move_pair_move_2(
                (*Ptr::to(&mut rt::scoped(self.next()).0)).cast_move::<pair<string, JsonValue>>(),
            )
        };
    }

    #[inline]
    pub unsafe fn next_as_annotation(&self, ret: Ptr<Annotation>) {
        ret.construct_move((*Ptr::to(&mut rt::scoped(self.next()).0)).cast_move::<Annotation>());
    }

    #[inline]
    pub unsafe fn next_as_class_field_expression(&self, ret: Ptr<ClassFieldExpression>) {
        *ret.m() = {
            ClassFieldExpression::new_move(
                (*Ptr::to(&mut rt::scoped(self.next()).0)).cast_move::<ClassFieldExpression>(),
            )
        };
    }

    #[inline]
    pub unsafe fn next_as_enum_entry(&self, ret: Ptr<EnumEntry>) {
        ret.construct_move((*Ptr::to(&mut rt::scoped(self.next()).0)).cast_move::<EnumEntry>());
    }

    #[inline]
    pub unsafe fn has_next(&self) -> bool { self.i < self.results.size() }

    #[inline]
    pub unsafe fn matched_input(&self) -> Ptr<MatchedInput> { self.matched_input.p() }
}

impl rt::Destroy for ParseResultIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParseResultIterator) { ParseResultIterator::destroy(&*this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LexerResult {
    pub token_symbols: vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>,
    pub token_contents: vector<MatchedInput, allocator<MatchedInput>>,
}

impl LexerResult {
    #[inline]
    pub unsafe fn new() -> Self { Self { token_symbols: vector::new(), token_contents: vector::new() } }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.token_contents.destroy_3();
        self.token_symbols.destroy_3();
    }
}

impl rt::Destroy for LexerResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut LexerResult) { LexerResult::destroy(&*this) }
}

#[inline]
pub unsafe fn default_action(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
    if !child_results.has_next() {
        *ret.m() = OptionalParseResult::from_nullopt_t(NULLOPT);
        return;
    }
    *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(child_results.next()).0)) };
}

pub unsafe fn default_action_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
    default_action(Ptr::new(p0), Ptr::new(p1))
}

#[inline]
pub unsafe fn as_singleton_vector_make_bit_field_struct_declaration()
-> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
    AsSingletonVectorClosure { _empty: 0 }.to_fn_make_bit_field_struct_declaration()
}

#[inline]
pub unsafe fn as_singleton_vector_make_cpp_include_declaration()
-> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
    AsSingletonVectorClosure { _empty: 0 }.to_fn_make_cpp_include_declaration()
}

#[inline]
pub unsafe fn as_singleton_vector_make_extern_const_declaration()
-> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
    AsSingletonVectorClosure { _empty: 0 }.to_fn_make_extern_const_declaration()
}

#[inline]
pub unsafe fn as_singleton_vector_make_external_runtime()
-> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
    AsSingletonVectorClosure { _empty: 0 }.to_fn_make_external_runtime()
}

#[inline]
pub unsafe fn as_singleton_vector_make_intrinsic_declaration()
-> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
    AsSingletonVectorClosure { _empty: 0 }.to_fn_make_intrinsic_declaration()
}

#[inline]
pub unsafe fn as_singleton_vector_make_namespace_declaration()
-> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
    AsSingletonVectorClosure { _empty: 0 }.to_fn_make_namespace_declaration()
}

#[inline]
pub unsafe fn as_singleton_vector_make_struct_declaration()
-> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
    AsSingletonVectorClosure { _empty: 0 }.to_fn_make_struct_declaration()
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsSingletonVectorClosure {
    pub _empty: u8,
}

impl AsSingletonVectorClosure {
    #[inline]
    pub unsafe fn __invoke_make_intrinsic_declaration(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        rt::zeroed!(Self).call_make_intrinsic_declaration(ret, child_results);
    }

    #[inline]
    pub unsafe fn __invoke_make_extern_const_declaration(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        rt::zeroed!(Self).call_make_extern_const_declaration(ret, child_results);
    }

    #[inline]
    pub unsafe fn __invoke_make_struct_declaration(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        rt::zeroed!(Self).call_make_struct_declaration(ret, child_results);
    }

    #[inline]
    pub unsafe fn __invoke_make_cpp_include_declaration(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        rt::zeroed!(Self).call_make_cpp_include_declaration(ret, child_results);
    }

    #[inline]
    pub unsafe fn __invoke_make_bit_field_struct_declaration(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        rt::zeroed!(Self).call_make_bit_field_struct_declaration(ret, child_results);
    }

    #[inline]
    pub unsafe fn __invoke_make_external_runtime(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        rt::zeroed!(Self).call_make_external_runtime(ret, child_results);
    }

    #[inline]
    pub unsafe fn __invoke_make_namespace_declaration(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        rt::zeroed!(Self).call_make_namespace_declaration(ret, child_results);
    }

    pub unsafe fn __invoke_plain_make_extern_const_declaration(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::__invoke_make_extern_const_declaration(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __invoke_plain_make_external_runtime(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::__invoke_make_external_runtime(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __invoke_plain_make_bit_field_struct_declaration(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::__invoke_make_bit_field_struct_declaration(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __invoke_plain_make_cpp_include_declaration(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::__invoke_make_cpp_include_declaration(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __invoke_plain_make_namespace_declaration(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::__invoke_make_namespace_declaration(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __invoke_plain_make_struct_declaration(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::__invoke_make_struct_declaration(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn __invoke_plain_make_intrinsic_declaration(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::__invoke_make_intrinsic_declaration(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn to_fn_make_struct_declaration(
        &self,
    ) -> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
        Some(Self::__invoke_plain_make_struct_declaration)
    }

    #[inline]
    pub unsafe fn to_fn_make_extern_const_declaration(
        &self,
    ) -> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
        Some(Self::__invoke_plain_make_extern_const_declaration)
    }

    #[inline]
    pub unsafe fn to_fn_make_bit_field_struct_declaration(
        &self,
    ) -> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
        Some(Self::__invoke_plain_make_bit_field_struct_declaration)
    }

    #[inline]
    pub unsafe fn to_fn_make_namespace_declaration(
        &self,
    ) -> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
        Some(Self::__invoke_plain_make_namespace_declaration)
    }

    #[inline]
    pub unsafe fn to_fn_make_external_runtime(
        &self,
    ) -> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
        Some(Self::__invoke_plain_make_external_runtime)
    }

    #[inline]
    pub unsafe fn to_fn_make_cpp_include_declaration(
        &self,
    ) -> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
        Some(Self::__invoke_plain_make_cpp_include_declaration)
    }

    #[inline]
    pub unsafe fn to_fn_make_intrinsic_declaration(
        &self,
    ) -> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
        Some(Self::__invoke_plain_make_intrinsic_declaration)
    }

    #[inline]
    pub unsafe fn call_make_namespace_declaration(
        &self,
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        rt::local!(result, OptionalParseResult);
        make_namespace_declaration(result, child_results);
        let _result = rt::guard(result);
        if !result.to_bool() {
            ret.construct_move_optional_move(result);
            return;
        }
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(
                    &mut rt::scoped(
                        vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::from_initializer_list_ptr(
                            initializer_list::of(&[*(*(*result).deref_mut()).cast::<Ptr<Declaration>>()]),
                        ),
                    )
                    .0,
                )))
                .0,
            ))
        };
    }

    #[inline]
    pub unsafe fn call_make_extern_const_declaration(
        &self,
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        rt::local!(result, OptionalParseResult);
        make_extern_const_declaration(result, child_results);
        let _result = rt::guard(result);
        if !result.to_bool() {
            ret.construct_move_optional_move(result);
            return;
        }
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(
                    &mut rt::scoped(
                        vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::from_initializer_list_ptr(
                            initializer_list::of(&[*(*(*result).deref_mut()).cast::<Ptr<Declaration>>()]),
                        ),
                    )
                    .0,
                )))
                .0,
            ))
        };
    }

    #[inline]
    pub unsafe fn call_make_external_runtime(
        &self,
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        rt::local!(result, OptionalParseResult);
        make_external_runtime(result, child_results);
        let _result = rt::guard(result);
        if !result.to_bool() {
            ret.construct_move_optional_move(result);
            return;
        }
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(
                    &mut rt::scoped(
                        vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::from_initializer_list_ptr(
                            initializer_list::of(&[*(*(*result).deref_mut()).cast::<Ptr<Declaration>>()]),
                        ),
                    )
                    .0,
                )))
                .0,
            ))
        };
    }

    #[inline]
    pub unsafe fn call_make_struct_declaration(
        &self,
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        rt::local!(result, OptionalParseResult);
        make_struct_declaration(result, child_results);
        let _result = rt::guard(result);
        if !result.to_bool() {
            ret.construct_move_optional_move(result);
            return;
        }
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(
                    &mut rt::scoped(
                        vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::from_initializer_list_ptr(
                            initializer_list::of(&[*(*(*result).deref_mut()).cast::<Ptr<Declaration>>()]),
                        ),
                    )
                    .0,
                )))
                .0,
            ))
        };
    }

    #[inline]
    pub unsafe fn call_make_cpp_include_declaration(
        &self,
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        rt::local!(result, OptionalParseResult);
        make_cpp_include_declaration(result, child_results);
        let _result = rt::guard(result);
        if !result.to_bool() {
            ret.construct_move_optional_move(result);
            return;
        }
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(
                    &mut rt::scoped(
                        vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::from_initializer_list_ptr(
                            initializer_list::of(&[*(*(*result).deref_mut()).cast::<Ptr<Declaration>>()]),
                        ),
                    )
                    .0,
                )))
                .0,
            ))
        };
    }

    #[inline]
    pub unsafe fn call_make_intrinsic_declaration(
        &self,
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        rt::local!(result, OptionalParseResult);
        make_intrinsic_declaration(result, child_results);
        let _result = rt::guard(result);
        if !result.to_bool() {
            ret.construct_move_optional_move(result);
            return;
        }
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(
                    &mut rt::scoped(
                        vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::from_initializer_list_ptr(
                            initializer_list::of(&[*(*(*result).deref_mut()).cast::<Ptr<Declaration>>()]),
                        ),
                    )
                    .0,
                )))
                .0,
            ))
        };
    }

    #[inline]
    pub unsafe fn call_make_bit_field_struct_declaration(
        &self,
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        rt::local!(result, OptionalParseResult);
        make_bit_field_struct_declaration(result, child_results);
        let _result = rt::guard(result);
        if !result.to_bool() {
            ret.construct_move_optional_move(result);
            return;
        }
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(
                    &mut rt::scoped(
                        vector::<Ptr<Declaration>, allocator<Ptr<Declaration>>>::from_initializer_list_ptr(
                            initializer_list::of(&[*(*(*result).deref_mut()).cast::<Ptr<Declaration>>()]),
                        ),
                    )
                    .0,
                )))
                .0,
            ))
        };
    }
}

/// A rule of the context-free grammar. Each rule can have an action attached to
/// it, which is executed after the parsing is finished.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rule {
    pub left_hand_side: Ptr<Symbol>,
    pub right_hand_side: vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>,
    pub action: Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)>,
}

impl Rule {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            left_hand_side: other.left_hand_side,
            right_hand_side: vector::new_copy_2(other.right_hand_side.p()),
            action: other.action,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.right_hand_side.destroy_3(); }
}

rt::forward!(Rule as NewWithZone<Ptr<Rule>, false, (), (), (), false>: new(other: Ptr<Rule>) -> Self = Self::new_copy);

impl Rule {
    #[inline]
    pub unsafe fn new(
        right_hand_side: Ptr<vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>>,
        action: Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)>,
    ) -> Self {
        Self { left_hand_side: Ptr::null(), right_hand_side: vector::new_move(right_hand_side), action }
    }

    #[inline]
    // DCHECK_NOT_NULL(left_hand_side);
    pub unsafe fn left(&self) -> Ptr<Symbol> { self.left_hand_side }

    #[inline]
    pub unsafe fn right(&self) -> Ptr<vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>> { self.right_hand_side.p() }

    #[inline]
    pub unsafe fn set_left_hand_side(&self, left_hand_side: Ptr<Symbol>) {
        rt::dcheck!(self.left_hand_side.is_null());
        self.m().left_hand_side = left_hand_side;
    }
}

impl rt::Destroy for Rule {
    #[inline(always)]
    unsafe fn destroy(this: *mut Rule) { Rule::destroy(&*this) }
}

/// A Symbol represents a terminal or a non-terminal of the grammar.
/// It stores the list of rules, which have this symbol as the
/// left-hand side.
/// Terminals have an empty list of rules, they are created by the Lexer
/// instead of from rules.
/// Symbols need to reside at stable memory addresses, because the addresses are
/// used in the parser.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Symbol {
    pub rules: VectorRule,
}

impl Symbol {
    #[inline]
    pub unsafe fn destroy(&self) { self.rules.destroy_4(); }

    #[inline]
    pub unsafe fn new() -> Self { Self { rules: VectorRule::new() } }

    #[inline]
    pub unsafe fn construct(&self, rules: initializer_list<Rule>) {
        self.m().rules = VectorRule::new();

        self.assign(rules);
    }

    #[inline]
    pub unsafe fn is_terminal(&self) -> bool { self.rules.empty() }

    #[inline]
    pub unsafe fn rule(&self, index: usize) -> Ptr<Rule> { self.rules.index(index).get() }

    #[inline]
    pub unsafe fn rule_number(&self) -> usize { self.rules.size() }

    #[inline]
    pub unsafe fn add_rule(&self, rule: Ptr<Rule>) {
        self.rules.push_back_move_3(Ptr::to(&mut rt::scoped(make_unique_with_args_4::<Rule, _>(rule)).0));
        self.rules.back_mut().arrow().set_left_hand_side(self.p());
    }
}

impl rt::Destroy for Symbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut Symbol) { Symbol::destroy(&*this) }
}

rt::forward!(Symbol as New: new() -> Self = Self::new);

/// Items are the core datastructure of Earley's algorithm.
/// They consist of a (partially) matched rule, a marked position inside of the
/// right-hand side of the rule (traditionally written as a dot) and an input
/// range from {start} to {pos} that matches the symbols of the right-hand side
/// that are left of the mark. In addition, they store a child and a left-sibling
/// pointer to reconstruct the AST in the end.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Item {
    pub rule: Ptr<Rule>,
    pub mark: usize,
    pub start: usize,
    pub pos: usize,
    pub prev: Ptr<Item>,
    pub child: Ptr<Item>,
}

impl Item {
    #[inline]
    pub unsafe fn new(rule: Ptr<Rule>, mark: usize, start: usize, pos: usize) -> Self {
        // DCHECK_LE(mark, right().size());
        Self { rule, mark, start, pos, prev: Ptr::null(), child: Ptr::null() }
    }

    /// A complete item has the mark at the right end, which means the input range
    /// matches the complete rule.
    #[inline]
    // DCHECK_LE(mark, right().size());
    pub unsafe fn is_complete(&self) -> bool { self.mark == self.right().size() }

    /// The symbol right after the mark is expected at {pos} for this item to
    /// advance.
    #[inline]
    // DCHECK(!is_complete());
    // DCHECK_LT(mark, right().size());
    pub unsafe fn next_symbol(&self) -> Ptr<Symbol> { *self.right().index(self.mark) }

    /// We successfully parsed next_symbol() between {pos} and {new_pos}.
    /// If next_symbol() was a non-terminal, then {child} is a pointer to a
    /// completed item for this parse.
    /// We create a new item, which moves the mark one forward.
    #[inline]
    pub unsafe fn advance(&self, new_pos: usize, child: Ptr<Self>) -> Self {
        // DCHECK(child->is_complete());
        // DCHECK_EQ(pos(), child->start());
        // DCHECK_EQ(new_pos, child->pos());
        // DCHECK_EQ(next_symbol(), child->left());
        if !child.is_null() {}
        let mut result: Self = Self::new(self.rule, self.mark.wrapping_add(1), self.start, new_pos);
        result.prev = self.p();
        result.child = child;
        result
    }

    #[inline]
    pub unsafe fn get_matched_input(&self, tokens: Ptr<LexerResult>) -> MatchedInput {
        let start: Ptr<MatchedInput> = tokens.token_contents.index(self.start);
        let end: Ptr<MatchedInput> = if self.start == self.pos {
            tokens.token_contents.index(self.start)
        } else {
            tokens.token_contents.index(self.pos.wrapping_sub(1))
        };
        let _cmp: bool = cmp_eq_impl_source_id(start.pos.source, end.pos.source);
        rt::check!(_cmp, v8_fatal, c"start.pos.source == end.pos.source");
        let combined = SourcePosition { source: start.pos.source, start: start.pos.start, end: end.pos.end };
        MatchedInput::new(start.begin, end.end, combined)
    }

    /// We exclude {prev} and {child} from equality and hash computations,
    /// because they are just globally unique data associated with an item.
    #[inline]
    pub unsafe fn eq(&self, other: Ptr<Self>) -> bool {
        self.rule == other.rule && self.mark == other.mark && self.start == other.start && self.pos == other.pos
    }
}

#[inline]
pub unsafe fn hash_value(i: Ptr<Item>) -> usize { hash_combine_rule(i.rule, i.mark.p(), i.start.p(), i.pos.p()) }

impl Item {
    #[inline]
    pub unsafe fn rule(&self) -> Ptr<Rule> { self.rule }

    #[inline]
    pub unsafe fn left(&self) -> Ptr<Symbol> { self.rule.left() }

    #[inline]
    pub unsafe fn right(&self) -> Ptr<vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>> { self.rule.right() }

    #[inline]
    pub unsafe fn pos(&self) -> usize { self.pos }

    #[inline]
    pub unsafe fn start(&self) -> usize { self.start }
}

rt::forward!(Ptr<Item> as HashValueWithValue: hash_value(i: Self) -> usize = hash_value);

impl Symbol {
    #[inline]
    pub unsafe fn run_action(&self, ret: Ptr<OptionalParseResult>, item: Ptr<Item>, tokens: Ptr<LexerResult>) {
        rt::dcheck!(item.is_complete());
        rt::dcheck!(item.left() == self.p());
        rt::ok!(item.rule().run_action(ret, item, tokens));
    }
}

#[inline]
pub unsafe fn parse_tokens(ret: Ptr<OptionalParseResult>, start: Ptr<Symbol>, tokens: Ptr<LexerResult>) {
    rt::scoped!(node_hash_set, table = node_hash_set::new());
    let final_item: Ptr<Item> = rt::ok!(run_earley_algorithm(start, tokens, table.p()));
    rt::ok!(start.run_action(ret, final_item, tokens));
}

/// The lexical syntax is dynamically defined while building the grammar by
/// adding patterns and keywords to the Lexer.
/// The term keyword here can stand for any fixed character sequence, including
/// operators and parentheses.
/// Each pattern or keyword automatically gets a terminal symbol associated with
/// it. These symbols form the result of the lexing.
/// Patterns and keywords are matched using the longest match principle. If the
/// longest matching pattern coincides with a keyword, the keyword symbol is
/// chosen instead of the pattern.
/// In addition, there is a single whitespace pattern which is consumed but does
/// not become part of the token list.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Lexer {
    pub match_whitespace: Option<unsafe fn(*mut Ptr<i8>) -> bool>,
    pub patterns: MapSymbolFn,
    pub keywords: MapSymbolString,
}

impl Lexer {
    #[inline]
    pub unsafe fn construct(&self) {
        self.m().match_whitespace = LexerClosure { _empty: 0 }.to_fn();
        self.patterns.construct();
        self.keywords.construct();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.keywords.destroy_2();
        self.patterns.destroy_2();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LexerClosure {
    pub _empty: u8,
}

impl Lexer {
    #[inline]
    pub unsafe fn set_whitespace(&self, whitespace: Option<unsafe fn(*mut Ptr<i8>) -> bool>) {
        self.m().match_whitespace = whitespace;
    }

    #[inline]
    pub unsafe fn pattern(&self, pattern: Option<unsafe fn(*mut Ptr<i8>) -> bool>) -> Ptr<Symbol> {
        self.patterns.index_copy_4(pattern.p())
    }

    #[inline]
    pub unsafe fn token(&self, keyword: Ptr<string>) -> Ptr<Symbol> { self.keywords.index_copy_string(keyword) }
}

impl LexerClosure {
    #[inline]
    pub unsafe fn __invoke(p1: Ptr<Ptr<i8>>) -> bool { rt::zeroed!(Self).call(p1) }

    pub unsafe fn __invoke_plain(p0: *mut Ptr<i8>) -> bool { Self::__invoke(Ptr::new(p0)) }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(*mut Ptr<i8>) -> bool> { Some(Self::__invoke_plain) }

    #[inline]
    pub unsafe fn call(&self, p1: Ptr<Ptr<i8>>) -> bool { false }
}

impl rt::Destroy for Lexer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Lexer) { Lexer::destroy(&*this) }
}

/// A grammar can have a result, which is the results of the start symbol.
/// Grammar is intended to be subclassed, with Symbol members forming the
/// mutually recursive rules of the grammar.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Grammar {
    pub lexer: Lexer,
    pub generated_symbols: VectorSymbol,
    pub start: Ptr<Symbol>,
}

impl Grammar {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.generated_symbols.destroy_4();
        self.lexer.destroy();
    }

    #[inline]
    pub unsafe fn construct(&self, start: Ptr<Symbol>) {
        self.lexer.construct();

        self.m().generated_symbols = VectorSymbol::new();
        self.m().start = start;
    }

    #[inline]
    pub unsafe fn parse(&self, ret: Ptr<OptionalParseResult>, input: Ptr<string>) {
        rt::local!(tokens, LexerResult);
        rt::ok!(self.lexer().run_lexer(tokens, input));
        let _tokens = rt::guard(tokens);
        rt::ok!(parse_tokens(ret, self.start, tokens));
    }

    #[inline]
    pub unsafe fn parse_symbol(
        &self,
        ret: Ptr<OptionalParseResult>,
        start: Ptr<Symbol>,
        input: Ptr<string>,
        origin: SourcePosition,
    ) {
        rt::local!(tokens, LexerResult);
        rt::ok!(self.lexer().run_lexer_with_origin(tokens, input, origin));
        let _tokens = rt::guard(tokens);
        rt::ok!(parse_tokens(ret, start, tokens));
    }

    #[inline]
    pub unsafe fn token(&self, s: Ptr<string>) -> Ptr<Symbol> { self.lexer.token(s) }

    #[inline]
    pub unsafe fn pattern(&self, pattern: Option<unsafe fn(*mut Ptr<i8>) -> bool>) -> Ptr<Symbol> {
        self.lexer.pattern(pattern)
    }

    #[inline]
    pub unsafe fn set_whitespace(&self, ws: Option<unsafe fn(*mut Ptr<i8>) -> bool>) { self.lexer.set_whitespace(ws); }

    /// new_symbol() allocates a fresh symbol and stores it in the current grammar.
    /// This is necessary to define helpers that create new symbols.
    #[inline]
    pub unsafe fn new_symbol(&self, rules: initializer_list<Rule>) -> Ptr<Symbol> {
        rt::scoped!(unique_ptr<Symbol, default_delete<Symbol>>, symbol = make_unique_symbol(rules));
        let result: Ptr<Symbol> = symbol.get();
        self.generated_symbols.push_back_move_3(symbol.p());
        result
    }

    /// The action MatchInput() produces the input matched by the rule as
    /// result.
    #[inline]
    pub unsafe fn yield_matched_input(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
        *ret.m() = {
            rt::temp!(t, string);
            rt::temp!(t_2, ParseResult);
            OptionalParseResult::from_value({
                *t_2.p().m() = ParseResult::new_2::<string>({
                    child_results.matched_input().to_string(t.p());
                    t.live()
                });
                t_2.live()
            })
        };
    }

    pub unsafe fn yield_matched_input_plain(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::yield_matched_input(Ptr::new(p0), Ptr::new(p1))
    }

    /// Create a new symbol to parse the given sequence of symbols.
    /// At most one of the symbols can return a result.
    #[inline]
    pub unsafe fn sequence(&self, symbols: Ptr<vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([Rule::new(Ptr::to(&mut rt::scoped(vector::new_move(symbols)).0), Some(default_action_plain))])
                .0,
        ))
    }

    #[inline]
    pub unsafe fn yield_integral_constant<const VALUE: bool>(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new_3(VALUE)).0)) };
    }

    #[inline]
    pub unsafe fn yield_integral_constant_increment_decrement_operator<const VALUE: i32>(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_3(IncrementDecrementOperator::from_raw(VALUE))).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_optional<T: Copy>(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) where
        optional<T, __optional_move_base<T, __optional_destruct_base<T>>>: rt::Destroy,
        ParseResultHolder<optional<T, __optional_move_base<T, __optional_destruct_base<T>>>>: ConstructOptional<T>,
        Ptr<T>: ConstructAtJsonObject<Ptr<T>, T>,
    {
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::from_optional(Ptr::to(
                    &mut rt::scoped(optional::<T, __optional_move_base<T, __optional_destruct_base<T>>>::new()).0,
                )))
                .0,
            ))
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_ptr<T: Copy>(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) where
        ParseResultHolder<optional_2<Ptr<T>>>: ConstructF64<optional_2<Ptr<T>>>,
    {
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new::<optional_2<Ptr<T>>>(optional_2::<Ptr<T>>::new())).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn yield_default_value<T: Copy>(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>)
    where
        vector<T, allocator<T>>: rt::Destroy,
        ParseResultHolder<vector<T, allocator<T>>>: Construct<vector<T, allocator<T>>>,
    {
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::<T, allocator<T>>::new()).0))).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_optional<From: Copy>(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) where
        optional<From, __optional_move_base<From, __optional_destruct_base<From>>>: rt::Destroy,
        From: rt::Destroy + NewWithZone<Ptr<From>, false, (), (), (), false>,
        ParseResultHolder<From>: Id,
        ParseResultHolder<optional<From, __optional_move_base<From, __optional_destruct_base<From>>>>:
            ConstructOptional<From>,
        Ptr<From>: ConstructAtJsonObject<Ptr<From>, From>,
    {
        rt::scoped!(optional<From, __optional_move_base<From, __optional_destruct_base<From>>>, result = {
            rt::temp!(t, From);
            optional::<From, __optional_move_base<From, __optional_destruct_base<From>>>::from_value({
                child_results.next_as_2::<From>(t.p());
                t.live()
            })
        });
        *ret.m() = {
            rt::temp!(t, optional<From, __optional_move_base<From, __optional_destruct_base<From>>>);
            rt::temp!(t_2, ParseResult);
            OptionalParseResult::from_value({
                *t_2.p().m() = ParseResult::from_optional::<From>({
                    t.p().construct_move_optional_move(result.p());
                    t.live()
                });
                t_2.live()
            })
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result<From: Copy>(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>)
    where
        From: rt::Destroy + NewWithZone<Ptr<From>, false, (), (), (), false>,
        ParseResultHolder<From>: Id + Construct<From>,
    {
        let mut result = rt::room::<From>();
        child_results.next_as_2(result.p());
        let _result = rt::guard(result.p());
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(
                    &mut rt::scoped(<From as NewWithZone<Ptr<From>, false, (), (), (), false>>::new(result.p())).0,
                )))
                .0,
            ))
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_ptr<T: Copy>(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>)
    where
        ParseResultHolder<Ptr<T>>: Id,
        ParseResultHolder<optional_2<Ptr<T>>>: ConstructF64<optional_2<Ptr<T>>>,
    {
        let result: optional_2<Ptr<T>> = optional_2::<Ptr<T>>::from_value(child_results.next_as::<Ptr<T>>());
        *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new(result)).0)) };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_2<T: Copy>(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) where
        __split_buffer<T>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        T: rt::Destroy + NewWithZone<Ptr<T>, false, (), (), (), false>,
        ParseResultHolder<T>: Id,
        Ptr<T>: ConstructAtJsonObject<Ptr<T>, T>,
        ParseResultHolder<vector<T, allocator<T>>>: Construct<vector<T, allocator<T>>>,
    {
        let mut x = rt::room::<T>();
        child_results.next_as_2(x.p());
        let _x = rt::guard(x.p());
        rt::scoped!(vector<T, allocator<T>>, result = vector::<T, allocator<T>>::new());
        result.push_back_move_3(x.p());
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2::<vector<T, allocator<T>>>(Ptr::to(
                    &mut rt::scoped(vector::new_move(result.p())).0,
                )))
                .0,
            ))
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector<T: Copy>(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>)
    where
        __split_buffer<T>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        ParseResultHolder<T>: Id,
        Ptr<T>: ConstructAtJsonObject<T, T>,
        ParseResultHolder<vector<T, allocator<T>>>: Construct<vector<T, allocator<T>>>,
    {
        let x: T = child_results.next_as::<T>();
        rt::scoped!(vector<T, allocator<T>>, result = vector::<T, allocator<T>>::new());
        result.push_back_move_4(x);
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(result.p())).0))).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_3<T: Copy>(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) where
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<T>, Ptr<T>>>: rt::Destroy,
        __split_buffer<T>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        T: rt::Destroy + NewWithZone<Ptr<T>, false, (), (), (), false>,
        ParseResultHolder<T>: Id,
        Ptr<T>: DestroyAt<()> + ConstructAtJsonObject<Ptr<T>, T>,
        ParseResultHolder<vector<T, allocator<T>>>: Construct<vector<T, allocator<T>>>,
    {
        let mut x = rt::room::<T>();
        child_results.next_as_2(x.p());
        let _x = rt::guard(x.p());
        rt::scoped!(vector<T, allocator<T>>, result = vector::<T, allocator<T>>::new());
        result.push_back_move_5(x.p());
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2::<vector<T, allocator<T>>>(Ptr::to(
                    &mut rt::scoped(vector::new_move(result.p())).0,
                )))
                .0,
            ))
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_2<T: Copy>(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) where
        __split_buffer<T>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        T: rt::Destroy + NewWithZone<Ptr<T>, false, (), (), (), false>,
        ParseResultHolder<vector<T, allocator<T>>>: Id + Construct<vector<T, allocator<T>>>,
        ParseResultHolder<T>: Id,
        Ptr<T>: ConstructAtJsonObject<Ptr<T>, T>,
    {
        let mut l = rt::room::<vector<T, allocator<T>>>();
        child_results.next_as_2::<vector<T, allocator<T>>>(l.p());
        let _l = rt::guard(l.p());
        let mut x = rt::room::<T>();
        child_results.next_as_2(x.p());
        let _x = rt::guard(x.p());
        l.push_back_move_3(x.p());
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2::<vector<T, allocator<T>>>(Ptr::to(
                    &mut rt::scoped(vector::new_move(l.p())).0,
                )))
                .0,
            ))
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector<T: Copy>(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>)
    where
        __split_buffer<T>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        ParseResultHolder<vector<T, allocator<T>>>: Id + Construct<vector<T, allocator<T>>>,
        ParseResultHolder<T>: Id,
        Ptr<T>: ConstructAtJsonObject<T, T>,
    {
        let mut l = rt::room::<vector<T, allocator<T>>>();
        child_results.next_as_2(l.p());
        let _l = rt::guard(l.p());
        let x: T = child_results.next_as::<T>();
        l.push_back_move_4(x);
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(l.p())).0))).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_3<T: Copy>(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) where
        __exception_guard_exceptions<AllocatorDestroyRangeReverse<allocator<T>, Ptr<T>>>: rt::Destroy,
        __split_buffer<T>: rt::Destroy,
        vector<T, allocator<T>>: rt::Destroy,
        T: rt::Destroy + NewWithZone<Ptr<T>, false, (), (), (), false>,
        ParseResultHolder<vector<T, allocator<T>>>: Id + Construct<vector<T, allocator<T>>>,
        ParseResultHolder<T>: Id,
        Ptr<T>: DestroyAt<()> + ConstructAtJsonObject<Ptr<T>, T>,
    {
        let mut l = rt::room::<vector<T, allocator<T>>>();
        child_results.next_as_2::<vector<T, allocator<T>>>(l.p());
        let _l = rt::guard(l.p());
        let mut x = rt::room::<T>();
        child_results.next_as_2(x.p());
        let _x = rt::guard(x.p());
        l.push_back_move_5(x.p());
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2::<vector<T, allocator<T>>>(Ptr::to(
                    &mut rt::scoped(vector::new_move(l.p())).0,
                )))
                .0,
            ))
        };
    }

    #[inline]
    pub unsafe fn list<T: Copy>(&self, element: Ptr<Symbol>, separator: optional_2<Ptr<Symbol>>) -> Ptr<Symbol>
    where
        Self: TryOrDefault<vector<T, allocator<T>>> + NonemptyList<T>,
    {
        <Self as TryOrDefault<vector<T, allocator<T>>>>::try_or_default(
            self,
            <Self as NonemptyList<T>>::nonempty_list(self, element, separator),
        )
    }

    #[inline]
    pub unsafe fn optional<T_2: Copy, T: Copy>(&self, x: Ptr<Symbol>) -> Ptr<Symbol>
    where
        Self: TryOrDefault_2<T, T_2>,
    {
        <Self as TryOrDefault_2<T, T_2>>::try_or_default(self, x)
    }

    pub unsafe fn yield_integral_constant_plain_no_value(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::yield_integral_constant::<false>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_integral_constant_plain_value(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::yield_integral_constant::<true>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_integral_constant_plain_decrement(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::yield_integral_constant_increment_decrement_operator::<{ IncrementDecrementOperator::Decrement as i32 }>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn yield_integral_constant_plain_increment(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::yield_integral_constant_increment_decrement_operator::<{ IncrementDecrementOperator::Increment as i32 }>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    #[inline]
    pub unsafe fn yield_default_value_i32(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_3::<optional_2<i32>>(optional_2::<i32>::new())).0,
            ))
        };
    }

    pub unsafe fn yield_default_value_plain_i32(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::yield_default_value_i32(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_string_optional(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::yield_default_value_optional::<string>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_type_expression_vector_optional(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::yield_default_value_optional::<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn yield_default_value_plain_annotation_parameter(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::yield_default_value_optional::<AnnotationParameter>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_class_body(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::yield_default_value_ptr::<ClassBody>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_expression_optional(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::yield_default_value_ptr::<Expression>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_identifier(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::yield_default_value_ptr::<Identifier>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_implicit_parameters(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::yield_default_value_optional::<ImplicitParameters>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_statement_optional(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::yield_default_value_ptr::<Statement>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_type_expression_optional(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::yield_default_value_ptr::<TypeExpression>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_string_pair(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::yield_default_value::<pair<string, JsonValue>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_string_vector(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::yield_default_value::<string>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_declaration_vector(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::yield_default_value::<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_annotation(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::yield_default_value::<Annotation>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_bit_field_declaration(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::yield_default_value::<BitFieldDeclaration>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_class_field_expression(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::yield_default_value::<ClassFieldExpression>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_declaration(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::yield_default_value::<Ptr<Declaration>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_expression_vector(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::yield_default_value::<Ptr<Expression>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_generic_parameters(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::yield_default_value::<GenericParameter>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_label_and_types_vector(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::yield_default_value::<LabelAndTypes>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_name_and_expression(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::yield_default_value::<NameAndExpression>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_name_and_type_expression(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::yield_default_value::<NameAndTypeExpression>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_statement_vector(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::yield_default_value::<Ptr<Statement>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_struct_field_expression(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::yield_default_value::<StructFieldExpression>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_try_handler(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::yield_default_value::<Ptr<TryHandler>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_type_expression_vector(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::yield_default_value::<Ptr<TypeExpression>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn yield_default_value_plain_json_array(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::yield_default_value::<JsonValue>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn yield_default_value_parameter_list(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(
                    &mut rt::scoped(ParameterList {
                        names: NameVector::new(),
                        types: vector::new(),
                        implicit_kind: ImplicitKind::NoImplicit,
                        implicit_kind_pos: SourcePosition::invalid(),
                        implicit_count: 0,
                        has_varargs: false,
                        arguments_variable: string::with_value(
                            Ptr::new(rt::EMPTY.as_ptr()),
                            rt::zeroed!(allocator<i8>),
                        ),
                    })
                    .0,
                )))
                .0,
            ))
        };
    }

    pub unsafe fn yield_default_value_plain_parameter_list(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::yield_default_value_parameter_list(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn cast_parse_result_i32(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
        let result: optional_2<i32> = optional_2::<i32>::from_value(child_results.next_as_3::<i32>());
        *ret.m() = { OptionalParseResult::from_value(Ptr::to(&mut rt::scoped(ParseResult::new_3(result)).0)) };
    }

    pub unsafe fn cast_parse_result_plain_i32(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::cast_parse_result_i32(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn cast_parse_result_plain_string_optional(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::cast_parse_result_optional::<string>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn cast_parse_result_plain_string_pair(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::cast_parse_result::<VectorStringPairJsonValue_2>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn cast_parse_result_plain_string_vector(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::cast_parse_result::<vector<string, allocator<string>>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn cast_parse_result_plain_declaration_vector(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::cast_parse_result::<VectorDeclaration>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn cast_parse_result_plain_annotation(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::cast_parse_result::<vector<Annotation, allocator<Annotation>>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn cast_parse_result_plain_bit_field_declaration(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::cast_parse_result::<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn cast_parse_result_plain_class_field_expression(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::cast_parse_result::<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn cast_parse_result_plain_declaration(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::cast_parse_result::<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn cast_parse_result_plain_expression_vector(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::cast_parse_result::<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn cast_parse_result_plain_generic_parameters(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::cast_parse_result::<GenericParameters>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn cast_parse_result_plain_label_and_types_vector(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::cast_parse_result::<LabelAndTypesVector>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn cast_parse_result_plain_name_and_expression(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::cast_parse_result::<vector<NameAndExpression, allocator<NameAndExpression>>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn cast_parse_result_plain_name_and_type_expression(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::cast_parse_result::<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn cast_parse_result_plain_statement_vector(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::cast_parse_result::<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn cast_parse_result_plain_struct_field_expression(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::cast_parse_result::<vector<StructFieldExpression, allocator<StructFieldExpression>>>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn cast_parse_result_plain_try_handler(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::cast_parse_result::<vector<Ptr<TryHandler>, allocator<Ptr<TryHandler>>>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn cast_parse_result_plain_type_expression_vector_optional(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::cast_parse_result_optional::<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn cast_parse_result_plain_type_expression_vector(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::cast_parse_result::<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    pub unsafe fn cast_parse_result_plain_json_array(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::cast_parse_result::<JsonArray>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn cast_parse_result_plain_annotation_parameter(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::cast_parse_result_optional::<AnnotationParameter>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn cast_parse_result_plain_expression_optional(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::cast_parse_result_ptr::<Expression>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn cast_parse_result_plain_identifier(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::cast_parse_result_ptr::<Identifier>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn cast_parse_result_plain_implicit_parameters(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::cast_parse_result_optional::<ImplicitParameters>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn cast_parse_result_plain_parameter_list(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::cast_parse_result::<ParameterList>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn cast_parse_result_plain_statement_optional(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::cast_parse_result_ptr::<Statement>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn cast_parse_result_plain_type_expression_optional(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::cast_parse_result_ptr::<TypeExpression>(Ptr::new(p0), Ptr::new(p1))
    }

    /// Try to parse {s} and return the result of type {Result} casted to {T}.
    /// Otherwise, the result is a default-constructed {T}.
    #[inline]
    pub unsafe fn try_or_default_i32(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_i32),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_i32),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_string_optional(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_string_optional),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_string_optional),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_type_expression_vector_optional(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_type_expression_vector_optional),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_type_expression_vector_optional),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_annotation_parameter(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_annotation_parameter),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_annotation_parameter),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_expression_optional(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_expression_optional),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_expression_optional),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_identifier(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_identifier),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_identifier),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_implicit_parameters(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_implicit_parameters),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_implicit_parameters),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_statement_optional(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_statement_optional),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_statement_optional),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_type_expression_optional(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_type_expression_optional),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_type_expression_optional),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_string_pair(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_string_pair),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_string_pair),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_string_vector(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_string_vector),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_string_vector),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_declaration_vector(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_declaration_vector),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_declaration_vector),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_annotation(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_annotation),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_annotation),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_bit_field_declaration(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_bit_field_declaration),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_bit_field_declaration),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_class_field_expression(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_class_field_expression),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_class_field_expression),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_declaration(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_declaration),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_declaration),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_expression_vector(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_expression_vector),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_expression_vector),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_generic_parameters(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_generic_parameters),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_generic_parameters),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_label_and_types_vector(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_label_and_types_vector),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_label_and_types_vector),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_name_and_expression(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_name_and_expression),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_name_and_expression),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_name_and_type_expression(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_name_and_type_expression),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_name_and_type_expression),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_statement_vector(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_statement_vector),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_statement_vector),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_struct_field_expression(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_struct_field_expression),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_struct_field_expression),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_try_handler(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_try_handler),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_try_handler),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_type_expression_vector(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_type_expression_vector),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_type_expression_vector),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_json_array(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_json_array),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_json_array),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn try_or_default_parameter_list(&self, s: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                    ),
                    Some(Self::cast_parse_result_plain_parameter_list),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_default_value_plain_parameter_list),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn make_singleton_vector_string(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
        let mut x = rt::room!(pair<string, JsonValue>);
        child_results.next_as_string(x.p());
        let _x = rt::guard(x.p());
        rt::scoped!(VectorStringPairJsonValue_2, result = VectorStringPairJsonValue_2::new());
        result.push_back_move_5(x.p());
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(
                    &mut rt::scoped(VectorStringPairJsonValue_2::new_move(result.p())).0,
                )))
                .0,
            ))
        };
    }

    pub unsafe fn make_singleton_vector_plain_string_pair(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::make_singleton_vector_string(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_singleton_vector_plain_string_basic_string(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_singleton_vector_2::<string>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_singleton_vector_plain_declaration_vector(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_singleton_vector_2::<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    #[inline]
    pub unsafe fn make_singleton_vector_annotation(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        let mut x = rt::room!(Annotation);
        child_results.next_as_annotation(x.p());
        let _x = rt::guard(x.p());
        rt::scoped!(vector<Annotation, allocator<Annotation>>, result = vector::<Annotation, allocator<Annotation>>::new());
        result.push_back_move_5(x.p());
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(result.p())).0))).0,
            ))
        };
    }

    pub unsafe fn make_singleton_vector_plain_annotation(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::make_singleton_vector_annotation(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn make_singleton_vector_class_field_expression(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        let mut x = rt::room!(ClassFieldExpression);
        child_results.next_as_class_field_expression(x.p());
        let _x = rt::guard(x.p());
        rt::scoped!(vector<ClassFieldExpression, allocator<ClassFieldExpression>>, result = vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::new());
        result.push_back_move_5(x.p());
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(result.p())).0))).0,
            ))
        };
    }

    pub unsafe fn make_singleton_vector_plain_class_field_expression(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_singleton_vector_class_field_expression(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_singleton_vector_plain_declaration(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::make_singleton_vector::<Ptr<Declaration>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_singleton_vector_plain_expression(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::make_singleton_vector::<Ptr<Expression>>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn make_singleton_vector_generic_parameter(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        let mut x: GenericParameter = child_results.next_as::<GenericParameter>();
        rt::scoped!(GenericParameters, result = GenericParameters::new());
        result.push_back_move_3(x.p());
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(
                    &mut rt::scoped(GenericParameters::new_move(result.p())).0,
                )))
                .0,
            ))
        };
    }

    pub unsafe fn make_singleton_vector_plain_generic_parameter(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_singleton_vector_generic_parameter(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_singleton_vector_plain_label_and_types(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_singleton_vector_3::<LabelAndTypes>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_singleton_vector_plain_name_and_expression(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_singleton_vector::<NameAndExpression>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_singleton_vector_plain_name_and_type_expression(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_singleton_vector::<NameAndTypeExpression>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_singleton_vector_plain_statement(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::make_singleton_vector::<Ptr<Statement>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_singleton_vector_plain_try_handler(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::make_singleton_vector::<Ptr<TryHandler>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_singleton_vector_plain_type_expression(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_singleton_vector::<Ptr<TypeExpression>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_singleton_vector_plain_json_value(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::make_singleton_vector_3::<JsonValue>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn make_extended_vector_string(ret: Ptr<OptionalParseResult>, child_results: Ptr<ParseResultIterator>) {
        let mut l = rt::room!(VectorStringPairJsonValue_2);
        child_results.next_as_2(l.p());
        let _l = rt::guard(l.p());
        let mut x = rt::room!(pair<string, JsonValue>);
        child_results.next_as_string(x.p());
        let _x = rt::guard(x.p());
        l.push_back_move_5(x.p());
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(
                    &mut rt::scoped(VectorStringPairJsonValue_2::new_move(l.p())).0,
                )))
                .0,
            ))
        };
    }

    pub unsafe fn make_extended_vector_plain_string_pair(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::make_extended_vector_string(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_extended_vector_plain_string_basic_string(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_extended_vector_2::<string>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_extended_vector_plain_declaration_vector(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_extended_vector_2::<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>(
            Ptr::new(p0),
            Ptr::new(p1),
        )
    }

    #[inline]
    pub unsafe fn make_extended_vector_annotation(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        let mut l = rt::room!(vector<Annotation, allocator<Annotation>>);
        child_results.next_as_2(l.p());
        let _l = rt::guard(l.p());
        let mut x = rt::room!(Annotation);
        child_results.next_as_annotation(x.p());
        let _x = rt::guard(x.p());
        l.push_back_move_5(x.p());
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(l.p())).0))).0,
            ))
        };
    }

    pub unsafe fn make_extended_vector_plain_annotation(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::make_extended_vector_annotation(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn make_extended_vector_class_field_expression(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        let mut l = rt::room!(vector<ClassFieldExpression, allocator<ClassFieldExpression>>);
        child_results.next_as_2(l.p());
        let _l = rt::guard(l.p());
        let mut x = rt::room!(ClassFieldExpression);
        child_results.next_as_class_field_expression(x.p());
        let _x = rt::guard(x.p());
        l.push_back_move_5(x.p());
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(vector::new_move(l.p())).0))).0,
            ))
        };
    }

    pub unsafe fn make_extended_vector_plain_class_field_expression(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_extended_vector_class_field_expression(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_extended_vector_plain_declaration(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::make_extended_vector::<Ptr<Declaration>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_extended_vector_plain_expression(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::make_extended_vector::<Ptr<Expression>>(Ptr::new(p0), Ptr::new(p1))
    }

    #[inline]
    pub unsafe fn make_extended_vector_generic_parameter(
        ret: Ptr<OptionalParseResult>,
        child_results: Ptr<ParseResultIterator>,
    ) {
        let mut l = rt::room!(GenericParameters);
        child_results.next_as_2(l.p());
        let _l = rt::guard(l.p());
        let mut x: GenericParameter = child_results.next_as::<GenericParameter>();
        l.push_back_move_3(x.p());
        *ret.m() = {
            OptionalParseResult::from_value(Ptr::to(
                &mut rt::scoped(ParseResult::new_2(Ptr::to(&mut rt::scoped(GenericParameters::new_move(l.p())).0))).0,
            ))
        };
    }

    pub unsafe fn make_extended_vector_plain_generic_parameter(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_extended_vector_generic_parameter(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_extended_vector_plain_label_and_types(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_extended_vector_3::<LabelAndTypes>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_extended_vector_plain_name_and_expression(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_extended_vector::<NameAndExpression>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_extended_vector_plain_name_and_type_expression(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_extended_vector::<NameAndTypeExpression>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_extended_vector_plain_statement(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::make_extended_vector::<Ptr<Statement>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_extended_vector_plain_try_handler(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::make_extended_vector::<Ptr<TryHandler>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_extended_vector_plain_type_expression(
        p0: *mut OptionalParseResult,
        p1: *mut ParseResultIterator,
    ) {
        Self::make_extended_vector::<Ptr<TypeExpression>>(Ptr::new(p0), Ptr::new(p1))
    }

    pub unsafe fn make_extended_vector_plain_json_value(p0: *mut OptionalParseResult, p1: *mut ParseResultIterator) {
        Self::make_extended_vector_3::<JsonValue>(Ptr::new(p0), Ptr::new(p1))
    }

    /// For example, NonemptyList(Token("A"), Token(",")) parses any of
    /// A or A,A or A,A,A and so on.
    #[inline]
    pub unsafe fn nonempty_list_string_pair(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol> {
        let list: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        {
            rt::temp!(t, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_2 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_3, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_4 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, [Rule; 2]);
            list.assign(initializer_list::<Rule>::of(
                ({
                    *t_6.p().m() = [
                        Rule::new(
                            {
                                *t.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[element]));
                                t.live()
                            },
                            Some(Self::make_singleton_vector_plain_string_pair),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_2 = [list, *separator.deref_mut(), element];
                                            t_2.p().raw()
                                        }));
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_plain_string_pair),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_4 = [list, element];
                                            t_4.p().raw()
                                        }));
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_plain_string_pair),
                            )
                        },
                    ];
                    t_6.live()
                })
                .raw(),
            ));
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_string_basic_string(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol> {
        let list: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        {
            rt::temp!(t, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_2 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_3, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_4 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, [Rule; 2]);
            list.assign(initializer_list::<Rule>::of(
                ({
                    *t_6.p().m() = [
                        Rule::new(
                            {
                                *t.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[element]));
                                t.live()
                            },
                            Some(Self::make_singleton_vector_plain_string_basic_string),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_2 = [list, *separator.deref_mut(), element];
                                            t_2.p().raw()
                                        }));
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_plain_string_basic_string),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_4 = [list, element];
                                            t_4.p().raw()
                                        }));
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_plain_string_basic_string),
                            )
                        },
                    ];
                    t_6.live()
                })
                .raw(),
            ));
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_declaration_vector(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol> {
        let list: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        {
            rt::temp!(t, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_2 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_3, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_4 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, [Rule; 2]);
            list.assign(initializer_list::<Rule>::of(
                ({
                    *t_6.p().m() = [
                        Rule::new(
                            {
                                *t.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[element]));
                                t.live()
                            },
                            Some(Self::make_singleton_vector_plain_declaration_vector),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_2 = [list, *separator.deref_mut(), element];
                                            t_2.p().raw()
                                        }));
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_plain_declaration_vector),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_4 = [list, element];
                                            t_4.p().raw()
                                        }));
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_plain_declaration_vector),
                            )
                        },
                    ];
                    t_6.live()
                })
                .raw(),
            ));
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_annotation(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol> {
        let list: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        {
            rt::temp!(t, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_2 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_3, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_4 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, [Rule; 2]);
            list.assign(initializer_list::<Rule>::of(
                ({
                    *t_6.p().m() = [
                        Rule::new(
                            {
                                *t.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[element]));
                                t.live()
                            },
                            Some(Self::make_singleton_vector_plain_annotation),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_2 = [list, *separator.deref_mut(), element];
                                            t_2.p().raw()
                                        }));
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_plain_annotation),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_4 = [list, element];
                                            t_4.p().raw()
                                        }));
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_plain_annotation),
                            )
                        },
                    ];
                    t_6.live()
                })
                .raw(),
            ));
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_class_field_expression(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol> {
        let list: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        {
            rt::temp!(t, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_2 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_3, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_4 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, [Rule; 2]);
            list.assign(initializer_list::<Rule>::of(
                ({
                    *t_6.p().m() = [
                        Rule::new(
                            {
                                *t.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[element]));
                                t.live()
                            },
                            Some(Self::make_singleton_vector_plain_class_field_expression),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_2 = [list, *separator.deref_mut(), element];
                                            t_2.p().raw()
                                        }));
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_plain_class_field_expression),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_4 = [list, element];
                                            t_4.p().raw()
                                        }));
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_plain_class_field_expression),
                            )
                        },
                    ];
                    t_6.live()
                })
                .raw(),
            ));
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_declaration(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol> {
        let list: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        {
            rt::temp!(t, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_2 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_3, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_4 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, [Rule; 2]);
            list.assign(initializer_list::<Rule>::of(
                ({
                    *t_6.p().m() = [
                        Rule::new(
                            {
                                *t.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[element]));
                                t.live()
                            },
                            Some(Self::make_singleton_vector_plain_declaration),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_2 = [list, *separator.deref_mut(), element];
                                            t_2.p().raw()
                                        }));
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_plain_declaration),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_4 = [list, element];
                                            t_4.p().raw()
                                        }));
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_plain_declaration),
                            )
                        },
                    ];
                    t_6.live()
                })
                .raw(),
            ));
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_expression(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol> {
        let list: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        {
            rt::temp!(t, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_2 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_3, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_4 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, [Rule; 2]);
            list.assign(initializer_list::<Rule>::of(
                ({
                    *t_6.p().m() = [
                        Rule::new(
                            {
                                *t.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[element]));
                                t.live()
                            },
                            Some(Self::make_singleton_vector_plain_expression),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_2 = [list, *separator.deref_mut(), element];
                                            t_2.p().raw()
                                        }));
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_plain_expression),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_4 = [list, element];
                                            t_4.p().raw()
                                        }));
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_plain_expression),
                            )
                        },
                    ];
                    t_6.live()
                })
                .raw(),
            ));
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_generic_parameter(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol> {
        let list: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        {
            rt::temp!(t, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_2 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_3, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_4 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, [Rule; 2]);
            list.assign(initializer_list::<Rule>::of(
                ({
                    *t_6.p().m() = [
                        Rule::new(
                            {
                                *t.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[element]));
                                t.live()
                            },
                            Some(Self::make_singleton_vector_plain_generic_parameter),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_2 = [list, *separator.deref_mut(), element];
                                            t_2.p().raw()
                                        }));
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_plain_generic_parameter),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_4 = [list, element];
                                            t_4.p().raw()
                                        }));
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_plain_generic_parameter),
                            )
                        },
                    ];
                    t_6.live()
                })
                .raw(),
            ));
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_label_and_types(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol> {
        let list: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        {
            rt::temp!(t, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_2 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_3, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_4 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, [Rule; 2]);
            list.assign(initializer_list::<Rule>::of(
                ({
                    *t_6.p().m() = [
                        Rule::new(
                            {
                                *t.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[element]));
                                t.live()
                            },
                            Some(Self::make_singleton_vector_plain_label_and_types),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_2 = [list, *separator.deref_mut(), element];
                                            t_2.p().raw()
                                        }));
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_plain_label_and_types),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_4 = [list, element];
                                            t_4.p().raw()
                                        }));
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_plain_label_and_types),
                            )
                        },
                    ];
                    t_6.live()
                })
                .raw(),
            ));
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_name_and_expression(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol> {
        let list: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        {
            rt::temp!(t, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_2 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_3, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_4 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, [Rule; 2]);
            list.assign(initializer_list::<Rule>::of(
                ({
                    *t_6.p().m() = [
                        Rule::new(
                            {
                                *t.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[element]));
                                t.live()
                            },
                            Some(Self::make_singleton_vector_plain_name_and_expression),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_2 = [list, *separator.deref_mut(), element];
                                            t_2.p().raw()
                                        }));
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_plain_name_and_expression),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_4 = [list, element];
                                            t_4.p().raw()
                                        }));
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_plain_name_and_expression),
                            )
                        },
                    ];
                    t_6.live()
                })
                .raw(),
            ));
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_name_and_type_expression(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol> {
        let list: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        {
            rt::temp!(t, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_2 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_3, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_4 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, [Rule; 2]);
            list.assign(initializer_list::<Rule>::of(
                ({
                    *t_6.p().m() = [
                        Rule::new(
                            {
                                *t.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[element]));
                                t.live()
                            },
                            Some(Self::make_singleton_vector_plain_name_and_type_expression),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_2 = [list, *separator.deref_mut(), element];
                                            t_2.p().raw()
                                        }));
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_plain_name_and_type_expression),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_4 = [list, element];
                                            t_4.p().raw()
                                        }));
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_plain_name_and_type_expression),
                            )
                        },
                    ];
                    t_6.live()
                })
                .raw(),
            ));
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_statement(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol> {
        let list: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        {
            rt::temp!(t, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_2 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_3, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_4 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, [Rule; 2]);
            list.assign(initializer_list::<Rule>::of(
                ({
                    *t_6.p().m() = [
                        Rule::new(
                            {
                                *t.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[element]));
                                t.live()
                            },
                            Some(Self::make_singleton_vector_plain_statement),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_2 = [list, *separator.deref_mut(), element];
                                            t_2.p().raw()
                                        }));
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_plain_statement),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_4 = [list, element];
                                            t_4.p().raw()
                                        }));
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_plain_statement),
                            )
                        },
                    ];
                    t_6.live()
                })
                .raw(),
            ));
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_try_handler(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol> {
        let list: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        {
            rt::temp!(t, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_2 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_3, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_4 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, [Rule; 2]);
            list.assign(initializer_list::<Rule>::of(
                ({
                    *t_6.p().m() = [
                        Rule::new(
                            {
                                *t.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[element]));
                                t.live()
                            },
                            Some(Self::make_singleton_vector_plain_try_handler),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_2 = [list, *separator.deref_mut(), element];
                                            t_2.p().raw()
                                        }));
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_plain_try_handler),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_4 = [list, element];
                                            t_4.p().raw()
                                        }));
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_plain_try_handler),
                            )
                        },
                    ];
                    t_6.live()
                })
                .raw(),
            ));
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_type_expression(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol> {
        let list: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        {
            rt::temp!(t, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_2 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_3, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_4 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, [Rule; 2]);
            list.assign(initializer_list::<Rule>::of(
                ({
                    *t_6.p().m() = [
                        Rule::new(
                            {
                                *t.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[element]));
                                t.live()
                            },
                            Some(Self::make_singleton_vector_plain_type_expression),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_2 = [list, *separator.deref_mut(), element];
                                            t_2.p().raw()
                                        }));
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_plain_type_expression),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_4 = [list, element];
                                            t_4.p().raw()
                                        }));
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_plain_type_expression),
                            )
                        },
                    ];
                    t_6.live()
                })
                .raw(),
            ));
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_json_value(
        &self,
        element: Ptr<Symbol>,
        separator: optional_2<Ptr<Symbol>>,
    ) -> Ptr<Symbol> {
        let list: Ptr<Symbol> = self.new_symbol(initializer_list::new());
        {
            rt::temp!(t, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_2 = rt::room!([Ptr<Symbol>; 3]);
            rt::temp!(t_3, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            let mut t_4 = rt::room!([Ptr<Symbol>; 2]);
            rt::temp!(t_5, vector<Ptr<Symbol>, allocator<Ptr<Symbol>>>);
            rt::temp!(t_6, [Rule; 2]);
            list.assign(initializer_list::<Rule>::of(
                ({
                    *t_6.p().m() = [
                        Rule::new(
                            {
                                *t.p().m() = vector::from_initializer_list_ptr(initializer_list::of(&[element]));
                                t.live()
                            },
                            Some(Self::make_singleton_vector_plain_json_value),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_2 = [list, *separator.deref_mut(), element];
                                            t_2.p().raw()
                                        }));
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_plain_json_value),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p().m() =
                                        vector::from_initializer_list_ptr(initializer_list::<Ptr<Symbol>>::of({
                                            t_4 = [list, element];
                                            t_4.p().raw()
                                        }));
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_plain_json_value),
                            )
                        },
                    ];
                    t_6.live()
                })
                .raw(),
            ));
        }
        list
    }

    #[inline]
    pub unsafe fn check_if(&self, x: Ptr<Symbol>) -> Ptr<Symbol> {
        self.new_symbol(initializer_list::<Rule>::of(
            &rt::scoped([
                Rule::new(
                    Ptr::to(
                        &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                            initializer_list::of(&[x]),
                        ))
                        .0,
                    ),
                    Some(Self::yield_integral_constant_plain_value),
                ),
                Rule::new(
                    Ptr::to(&mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::new()).0),
                    Some(Self::yield_integral_constant_plain_no_value),
                ),
            ])
            .0,
        ))
    }

    #[inline]
    pub unsafe fn lexer(&self) -> Ptr<Lexer> { self.lexer.p() }
}

impl rt::Destroy for Grammar {
    #[inline(always)]
    unsafe fn destroy(this: *mut Grammar) { Grammar::destroy(&*this) }
}

rt::forward!(Grammar as TryOrDefault_2<optional_2<i32>, i32>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_i32);
rt::forward!(Grammar as TryOrDefault_2<OptionalStringBasicString, string>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_string_optional);
rt::forward!(Grammar as TryOrDefault_2<OptionalTypeExpression, vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_type_expression_vector_optional);
rt::forward!(Grammar as TryOrDefault_2<OptionalAnnotationParameter, AnnotationParameter>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_annotation_parameter);
rt::forward!(Grammar as TryOrDefault_2<optional_2<Ptr<Expression>>, Ptr<Expression>>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_expression_optional);
rt::forward!(Grammar as TryOrDefault_2<optional_2<Ptr<Identifier>>, Ptr<Identifier>>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_identifier);
rt::forward!(Grammar as TryOrDefault_2<OptionalImplicitParameters, ImplicitParameters>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_implicit_parameters);
rt::forward!(Grammar as TryOrDefault_2<optional_2<Ptr<Statement>>, Ptr<Statement>>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_statement_optional);
rt::forward!(Grammar as TryOrDefault_2<optional_2<Ptr<TypeExpression>>, Ptr<TypeExpression>>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_type_expression_optional);
rt::forward!(Grammar as TryOrDefault<VectorStringPairJsonValue_2>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_string_pair);
rt::forward!(Grammar as TryOrDefault<vector<string, allocator<string>>>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_string_vector);
rt::forward!(Grammar as TryOrDefault<VectorDeclaration>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_declaration_vector);
rt::forward!(Grammar as TryOrDefault<vector<Annotation, allocator<Annotation>>>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_annotation);
rt::forward!(Grammar as TryOrDefault<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_bit_field_declaration);
rt::forward!(Grammar as TryOrDefault<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_class_field_expression);
rt::forward!(Grammar as TryOrDefault<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_declaration);
rt::forward!(Grammar as TryOrDefault<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_expression_vector);
rt::forward!(Grammar as TryOrDefault<GenericParameters>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_generic_parameters);
rt::forward!(Grammar as TryOrDefault<vector<NameAndExpression, allocator<NameAndExpression>>>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_name_and_expression);
rt::forward!(Grammar as TryOrDefault<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_name_and_type_expression);
rt::forward!(Grammar as TryOrDefault<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_statement_vector);
rt::forward!(Grammar as TryOrDefault<vector<StructFieldExpression, allocator<StructFieldExpression>>>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_struct_field_expression);
rt::forward!(Grammar as TryOrDefault<vector<Ptr<TryHandler>, allocator<Ptr<TryHandler>>>>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_try_handler);
rt::forward!(Grammar as TryOrDefault<vector<Ptr<TypeExpression>, allocator<Ptr<TypeExpression>>>>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_type_expression_vector);
rt::forward!(Grammar as TryOrDefault<JsonArray>: try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol> = Self::try_or_default_json_array);
rt::forward!(Grammar as NonemptyList<pair<string, JsonValue>>: nonempty_list(&self, element: Ptr<Symbol>, separator: optional_2<Ptr<Symbol>>) -> Ptr<Symbol> = Self::nonempty_list_string_pair);
rt::forward!(Grammar as NonemptyList<string>: nonempty_list(&self, element: Ptr<Symbol>, separator: optional_2<Ptr<Symbol>>) -> Ptr<Symbol> = Self::nonempty_list_string_basic_string);
rt::forward!(Grammar as NonemptyList<vector<Ptr<Declaration>, allocator<Ptr<Declaration>>>>: nonempty_list(&self, element: Ptr<Symbol>, separator: optional_2<Ptr<Symbol>>) -> Ptr<Symbol> = Self::nonempty_list_declaration_vector);
rt::forward!(Grammar as NonemptyList<Annotation>: nonempty_list(&self, element: Ptr<Symbol>, separator: optional_2<Ptr<Symbol>>) -> Ptr<Symbol> = Self::nonempty_list_annotation);
rt::forward!(Grammar as NonemptyList<ClassFieldExpression>: nonempty_list(&self, element: Ptr<Symbol>, separator: optional_2<Ptr<Symbol>>) -> Ptr<Symbol> = Self::nonempty_list_class_field_expression);
rt::forward!(Grammar as NonemptyList<Ptr<Declaration>>: nonempty_list(&self, element: Ptr<Symbol>, separator: optional_2<Ptr<Symbol>>) -> Ptr<Symbol> = Self::nonempty_list_declaration);
rt::forward!(Grammar as NonemptyList<Ptr<Expression>>: nonempty_list(&self, element: Ptr<Symbol>, separator: optional_2<Ptr<Symbol>>) -> Ptr<Symbol> = Self::nonempty_list_expression);
rt::forward!(Grammar as NonemptyList<GenericParameter>: nonempty_list(&self, element: Ptr<Symbol>, separator: optional_2<Ptr<Symbol>>) -> Ptr<Symbol> = Self::nonempty_list_generic_parameter);
rt::forward!(Grammar as NonemptyList<NameAndExpression>: nonempty_list(&self, element: Ptr<Symbol>, separator: optional_2<Ptr<Symbol>>) -> Ptr<Symbol> = Self::nonempty_list_name_and_expression);
rt::forward!(Grammar as NonemptyList<NameAndTypeExpression>: nonempty_list(&self, element: Ptr<Symbol>, separator: optional_2<Ptr<Symbol>>) -> Ptr<Symbol> = Self::nonempty_list_name_and_type_expression);
rt::forward!(Grammar as NonemptyList<Ptr<TryHandler>>: nonempty_list(&self, element: Ptr<Symbol>, separator: optional_2<Ptr<Symbol>>) -> Ptr<Symbol> = Self::nonempty_list_try_handler);
rt::forward!(Grammar as NonemptyList<Ptr<TypeExpression>>: nonempty_list(&self, element: Ptr<Symbol>, separator: optional_2<Ptr<Symbol>>) -> Ptr<Symbol> = Self::nonempty_list_type_expression);
rt::forward!(Grammar as NonemptyList<JsonValue>: nonempty_list(&self, element: Ptr<Symbol>, separator: optional_2<Ptr<Symbol>>) -> Ptr<Symbol> = Self::nonempty_list_json_value);

pub trait TryOrDefault<T>: Sized {
    unsafe fn try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol>;
}

pub trait NonemptyList<T>: Sized {
    unsafe fn nonempty_list(&self, element: Ptr<Symbol>, separator: optional_2<Ptr<Symbol>>) -> Ptr<Symbol>;
}

pub trait TryOrDefault_2<T, Result_>: Sized {
    unsafe fn try_or_default(&self, s: Ptr<Symbol>) -> Ptr<Symbol>;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LineAndColumnTracker {
    pub source: SourceId,
    pub previous: LineAndColumn,
    pub current: LineAndColumn,
}

impl LineAndColumnTracker {
    #[inline]
    pub unsafe fn advance(&self, mut from: Ptr<i8>, to: Ptr<i8>) {
        self.m().previous = self.current;
        self.m().current.offset = self.current.offset.wrapping_add(distance(from, to) as i32);
        while from != to {
            if *from as u8 == b'\n' {
                self.m().current.line = self.current.line.wrapping_add(1);
                self.m().current.column = 0;
            } else {
                self.m().current.column = self.current.column.wrapping_add(1);
            }
            from = from.add(1);
        }
    }

    #[inline]
    pub unsafe fn to_source_position(&self) -> SourcePosition {
        SourcePosition { source: self.source, start: self.previous, end: self.current }
    }
}

impl Rule {
    pub unsafe fn run_action(
        &self,
        ret: Ptr<OptionalParseResult>,
        completed_item: Ptr<Item>,
        tokens: Ptr<LexerResult>,
    ) {
        rt::scoped!(vector<ParseResult, allocator<ParseResult>>, results = vector::<ParseResult, allocator<ParseResult>>::new());
        {
            rt::local!(range, vector<Ptr<Item>, allocator<Ptr<Item>>>);
            completed_item.children(range);
            let _range = rt::guard(range);
            for child in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                if child.is_null() {
                    continue;
                }
                let mut child_result = rt::room!(OptionalParseResult);
                rt::ok!(child.left().run_action(child_result.p(), child, tokens));
                let _child_result = rt::guard(child_result.p());
                if child_result.to_bool() {
                    results.push_back_move_5(child_result.deref_mut());
                }
            }
        }
        let mut matched_input: MatchedInput = completed_item.get_matched_input(tokens);
        rt::local!(pos_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        pos_scope.construct(matched_input.pos.p());
        let _pos_scope = rt::guard(pos_scope);
        rt::scoped!(
            ParseResultIterator,
            iterator =
                ParseResultIterator::new(Ptr::to(&mut rt::scoped(vector::new_move(results.p())).0), matched_input)
        );
        rt::ok!(rt::known(self.action)(ret.raw(), iterator.p().raw()));
        let _result = rt::guard(ret);
        // Make sure the parse action consumed all the child results.
        check!(!iterator.has_next(), c"!iterator.HasNext()");
        core::mem::forget(_result);
    }
}

impl Symbol {
    pub unsafe fn assign(&self, rules: initializer_list<Rule>) -> Ptr<Self> {
        self.rules.clear_3();
        for rule in rt::each(rules.begin(), rules.end()) {
            self.add_rule(rule);
        }
        self.p()
    }
}

impl Item {
    /// Collect the items representing the AST children of this completed item.
    pub unsafe fn children(&self, ret: Ptr<vector<Ptr<Self>, allocator<Ptr<Self>>>>) {
        *ret.m() = vector::new();
        let _children = rt::guard(ret);
        let mut current = self.p();
        while !current.prev.is_null() {
            ret.push_back_copy_4(current.child);
            current = current.prev;
        }
        // The above loop collects the child nodes in reversed order.
        reverse_ptr___wrap_iter::<Ptr<Self>>(ret.begin_mut(), ret.end_mut());
        // DCHECK_EQ(children.size(), right().size());
        core::mem::forget(_children);
    }

    /// The matched input separated according to the next branching AST level.
    pub unsafe fn split_by_children(&self, ret: Ptr<string>, tokens: Ptr<LexerResult>) {
        if self.right().size() == 1 {
            let child: Ptr<Self> = {
                rt::temp!(t, vector<Ptr<Self>, allocator<Ptr<Self>>>);
                *({
                    self.children(t.p());
                    t.live()
                })
                .index_mut(0)
            };
            if !child.is_null() {
                child.split_by_children(ret, tokens);
                return;
            }
        }
        rt::local!(s, stringstream);
        s.construct();
        let _s = rt::guard(s);
        let mut first = true;
        {
            rt::local!(range, vector<Ptr<Self>, allocator<Ptr<Self>>>);
            self.children(range);
            let _range = rt::guard(range);
            for item in rt::values(range.begin_mut().__i, range.end_mut().__i) {
                if item.is_null() {
                    continue;
                }
                if !first {
                    print_str(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), c"  ".p());
                }
                {
                    rt::temp!(t, string);
                    print_string(s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(), {
                        item.get_matched_input(tokens).to_string(t.p());
                        t.live()
                    });
                }
                first = false;
            }
        }
        s.str(ret);
    }

    /// Check if {other} results in the same AST as this Item.
    pub unsafe fn check_ambiguity(&self, other: Ptr<Self>, tokens: Ptr<LexerResult>) {
        rt::dcheck!(self.eq(other));
        if self.child != other.child {
            rt::local!(s, stringstream);
            s.construct();
            let _s = rt::guard(s);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                        c"Ambiguous grammer rules for \"".p(),
                                    ),
                                    {
                                        self.child.get_matched_input(tokens).to_string(t.p());
                                        t.live()
                                    },
                                ),
                                c"\":\n   ".p(),
                            ),
                            {
                                self.child.split_by_children(t_2.p(), tokens);
                                t_2.live()
                            },
                        ),
                        c"\nvs\n   ".p(),
                    ),
                    {
                        other.child.split_by_children(t_3.p(), tokens);
                        t_3.live()
                    },
                );
            }
            {
                rt::temp!(t, string);
                {
                    report_error_with_arg::<string, string>({
                        s.str(t.p());
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        if self.prev != other.prev {
            rt::local!(s, stringstream);
            s.construct();
            let _s = rt::guard(s);
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(
                                            s.cast::<u8>().add(offset_of!(stringstream, vptr_16)).cast(),
                                            c"Ambiguous grammer rules for \"".p(),
                                        ),
                                        {
                                            self.get_matched_input(tokens).to_string(t.p());
                                            t.live()
                                        },
                                    ),
                                    c"\":\n   ".p(),
                                ),
                                {
                                    self.split_by_children(t_2.p(), tokens);
                                    t_2.live()
                                },
                            ),
                            c"  ...\nvs\n   ".p(),
                        ),
                        {
                            other.split_by_children(t_3.p(), tokens);
                            t_3.live()
                        },
                    ),
                    c"  ...".p(),
                );
            }
            {
                rt::temp!(t, string);
                {
                    report_error_with_arg::<string, string>({
                        s.str(t.p());
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
    }
}

impl Lexer {
    pub unsafe fn run_lexer(&self, ret: Ptr<LexerResult>, input: Ptr<string>) {
        let zero = LineAndColumn { offset: 0, line: 0, column: 0 };
        rt::ok!(self.run_lexer_with_origin(
            ret,
            input,
            SourcePosition {
                source: *ContextualVariable::<CurrentSourceFile, SourceId>::get(),
                start: zero,
                end: zero
            }
        ));
    }

    pub unsafe fn run_lexer_with_origin(&self, ret: Ptr<LexerResult>, input: Ptr<string>, origin: SourcePosition) {
        *ret.m() = LexerResult::new();
        let _result = rt::guard(ret);
        let begin: Ptr<i8> = input.c_str();
        let end = begin.add(input.size());
        let mut pos = begin;
        let mut token_start = pos;
        let line_column_tracker =
            LineAndColumnTracker { source: origin.source, previous: origin.start, current: origin.start };
        rt::known(self.match_whitespace)(pos.p().raw());
        line_column_tracker.advance(token_start, pos);
        while pos != end {
            token_start = pos;
            let symbol: Ptr<Symbol> = self.match_token(pos.p(), end);
            rt::dcheck!(!!symbol.is_null() || pos != token_start);
            let token_end = pos;
            line_column_tracker.advance(token_start, token_end);
            if symbol.is_null() {
                rt::local!(pos_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                pos_scope.construct(Ptr::to(&mut line_column_tracker.to_source_position()));
                let _pos_scope = rt::guard(pos_scope);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    {
                        report_error_with_arg::<string, string>({
                            add_str(t_3.p(), c"Lexer Error: unknown token ".p(), {
                                string_literal_quote(t_2.p(), {
                                    *t.p().m() = string::with_first_str(
                                        token_start,
                                        token_start.offset(rt::ptr_diff(end, token_start).min(10)),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    t.live()
                                });
                                t_2.live()
                            });
                            t_3.live()
                        });
                        return rt::nothing();
                    }
                }
            }
            ret.token_symbols.push_back_copy_4(symbol);
            ret.token_contents.push_back_move_3(Ptr::to(&mut MatchedInput::new(
                token_start,
                pos,
                line_column_tracker.to_source_position(),
            )));
            rt::known(self.match_whitespace)(pos.p().raw());
            line_column_tracker.advance(token_end, pos);
        }
        // Add an additional token position to simplify corner cases.
        line_column_tracker.advance(token_start, pos);
        ret.token_contents.push_back_move_3(Ptr::to(&mut MatchedInput::new(
            pos,
            pos,
            line_column_tracker.to_source_position(),
        )));
        core::mem::forget(_result);
    }

    pub unsafe fn match_token(&self, pos: Ptr<Ptr<i8>>, end: Ptr<i8>) -> Ptr<Symbol> {
        let token_start = *pos;
        let mut symbol: Ptr<Symbol> = Ptr::null();
        // Find longest matching pattern.
        let begin: __map_iterator<TreeIteratorSymbol> = self.patterns.begin_mut();
        let end_2: __map_iterator<TreeIteratorSymbol> = self.patterns.end_mut();
        while ne(begin, end_2) {
            let pair: Ptr<pair<Option<unsafe fn(*mut Ptr<i8>) -> bool>, Symbol>> = begin.deref();
            let mut token_end = token_start;
            let match_pattern = pair.first;
            if rt::known(match_pattern)(token_end.p().raw()) && token_end > *pos {
                *pos.m() = token_end;
                symbol = pair.second.p();
            }
            begin.inc();
        }
        let pattern_size = rt::ptr_diff(*pos, token_start) as usize;
        // Now check for keywords. Prefer keywords over patterns unless the pattern is
        // longer. Iterate from the end to ensure that if one keyword is a prefix of
        // another, we first try to match the longer one.
        let range: iterator_range<reverse_iterator<MapIteratorSymbol>> =
            reversed::<_, reverse_iterator<MapIteratorSymbol>, MapSymbolString>(self.keywords.p());
        let begin_2: reverse_iterator<MapIteratorSymbol> = range.begin_2();
        let end_3: reverse_iterator<MapIteratorSymbol> = range.end_2();
        while iterator::ne(begin_2, end_3) {
            'next: {
                let parts: Ptr<pair<string, Symbol>> = begin_2.deref();
                let keyword = parts.first.p();
                let keyword_symbol = parts.second.p();
                if (rt::ptr_diff(end, token_start) as usize) < keyword.size() {
                    break 'next;
                }
                if keyword.size() >= pattern_size
                    && eq(
                        keyword,
                        Ptr::to(
                            &mut rt::scoped(string::with_first_str(
                                token_start,
                                token_start.add(keyword.size()),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                    )
                {
                    *pos.m() = token_start.add(keyword.size());
                    return keyword_symbol;
                }
            }
            begin_2.inc();
        }
        if pattern_size > 0 {
            return symbol;
        }
        Ptr::null()
    }
}

/// This is an implementation of Earley's parsing algorithm
/// (https://en.wikipedia.org/wiki/Earley_parser).
pub unsafe fn run_earley_algorithm(
    start: Ptr<Symbol>,
    tokens: Ptr<LexerResult>,
    processed: Ptr<node_hash_set>,
) -> Ptr<Item> {
    // Worklist for items at the current position.
    rt::scoped!(vector<Item, allocator<Item>>, worklist = vector::<Item, allocator<Item>>::new());
    // Worklist for items at the next position.
    rt::scoped!(vector<Item, allocator<Item>>, future_items = vector::<Item, allocator<Item>>::new());
    rt::local!(source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
    source_position.construct(Ptr::to(&mut SourcePosition {
        source: *ContextualVariable::<CurrentSourceFile, SourceId>::get(),
        start: LineAndColumn::invalid(),
        end: LineAndColumn::invalid(),
    }));
    let _source_position = rt::guard(source_position);
    let _completed_items = rt::scoped(vector::<Ptr<Item>, allocator<Ptr<Item>>>::new());
    rt::scoped!(node_hash_map, waiting = node_hash_map::new());
    rt::scoped!(
        vector<Ptr<Item>, allocator<Ptr<Item>>>,
        debug_trace = vector::<Ptr<Item>, allocator<Ptr<Item>>>::new()
    );
    // Start with one top_level symbol mapping to the start symbol of the grammar.
    // This simplifies things because the start symbol might have several
    // rules.
    rt::scoped!(Symbol, top_level = Symbol::new());
    top_level.add_rule(Ptr::to(
        &mut rt::scoped(Rule::new(
            Ptr::to(
                &mut rt::scoped(vector::<Ptr<Symbol>, allocator<Ptr<Symbol>>>::from_initializer_list_ptr(
                    initializer_list::of(&[start]),
                ))
                .0,
            ),
            Some(default_action_plain),
        ))
        .0,
    ));
    worklist.push_back_move_3(Ptr::to(&mut Item::new(top_level.rule(0), 0, 0, 0)));
    let input_length: usize = tokens.token_symbols.size();
    let mut pos: usize = 0;
    while pos <= input_length {
        while !worklist.empty() {
            let insert_result: PairRawHashSetIteratorBool_17 = processed.insert(worklist.back_mut());
            let item: Ptr<Item> = insert_result.first.deref::<Item, node_slot_policy<Ptr<Item>, NodeHashSetPolicy>>();
            rt::dcheck!(pos == item.pos());
            let last_token = *tokens.token_contents.index(pos);
            *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get().m() = last_token.pos;
            let is_new = insert_result.second;
            if !is_new {
                rt::ok!(item.check_ambiguity(worklist.back_mut(), tokens));
            }
            worklist.pop_back();
            if !is_new {
                continue;
            }
            debug_trace.push_back_move_4(item);
            if item.is_complete() {
                // 'Complete' phase: Advance all items that were waiting to match this
                // symbol next.
                let range: Ptr<SetItem> =
                    waiting.index_usize(Ptr::to(&mut pair::<usize, Ptr<Symbol>>::with_u1(item.start(), item.left())));
                let begin: __tree_const_iterator<Ptr<Item>, Ptr<__tree_node<Ptr<Item>, Ptr<Item>>>> = range.begin_mut();
                let end: __tree_const_iterator<Ptr<Item>, Ptr<__tree_node<Ptr<Item>, Ptr<Item>>>> = range.end_mut();
                while ne_tree_const_iterator(begin, end) {
                    let parent = *begin.deref();
                    worklist.push_back_move_3(Ptr::to(&mut parent.advance(pos, item)));
                    begin.inc();
                }
            } else {
                let next: Ptr<Symbol> = item.next_symbol();
                // 'Scan' phase: Check if {next} is the next symbol in the input (this
                // is never the case if {next} is a non-terminal).
                if pos < tokens.token_symbols.size() && *tokens.token_symbols.index(pos) == next {
                    future_items.push_back_move_3(Ptr::to(&mut item.advance(pos.wrapping_add(1), Ptr::null())));
                }
                // 'Predict' phase: Add items for every rule of the non-terminal.
                if !next.is_terminal() {
                    // Remember that this item is waiting for completion with {next}.
                    waiting
                        .index_usize(Ptr::to(&mut pair::with_u1(pos, next)))
                        .insert_move_3::<__tree_node<Ptr<Item>, Ptr<Item>>>(Ptr::to(&mut { item }));
                }
                let mut i: usize = 0;
                while i < next.rule_number() {
                    let rule: Ptr<Rule> = next.rule(i);
                    let already_completed: RawHashSetIteratorHash<NodeHashSetPolicy, hash<Item>, Ptr<Item>> =
                        processed.find(Ptr::to(&mut Item::new(rule, rule.right().size(), pos, pos)));
                    // As discussed in section 3 of
                    //    Aycock, John, and R. Nigel Horspool. "Practical earley
                    //    parsing." The Computer Journal 45.6 (2002): 620-630.
                    // Earley parsing has the following problem with epsilon rules:
                    // When we complete an item that started at the current position
                    // (that is, it matched zero tokens), we might not yet have
                    // predicted all items it can complete with. Thus we check for the
                    // existence of such items here and complete them immediately.
                    if ne_3(already_completed.p(), Ptr::to(&mut processed.end::<Ptr<Item>>())) {
                        worklist.push_back_move_3(Ptr::to(&mut item.advance(
                            pos,
                            already_completed.deref::<Item, node_slot_policy<Ptr<Item>, NodeHashSetPolicy>>(),
                        )));
                    } else {
                        worklist.push_back_move_3(Ptr::to(&mut Item::new(rule, 0, pos, pos)));
                    }
                    i += 1;
                }
            }
        }
        swap(worklist.p(), future_items.p());
        pos = pos.wrapping_add(1);
    }
    let final_item: RawHashSetIteratorHash<NodeHashSetPolicy, hash<Item>, Ptr<Item>> =
        processed.find(Ptr::to(&mut Item::new(top_level.rule(0), 1, 0, input_length)));
    if ne_3(final_item.p(), Ptr::to(&mut processed.end::<Ptr<Item>>())) {
        // Success: The {top_level} rule matches the complete input.
        return {
            rt::temp!(t, vector<Ptr<Item>, allocator<Ptr<Item>>>);
            *({
                final_item.arrow::<Item, node_slot_policy<Ptr<Item>, NodeHashSetPolicy>>().children(t.p());
                t.live()
            })
            .index_mut(0)
        };
    }
    rt::scoped!(string, reason = string::new());
    let last_item = *debug_trace.back_mut();
    if last_item.pos() < tokens.token_symbols.size() {
        let mut next_token = rt::room!(string);
        tokens.token_contents.index(last_item.pos()).to_string(next_token.p());
        let _next_token = rt::guard(next_token.p());
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            reason.assign_move({
                add_string(
                    t_2.p(),
                    {
                        add_str_copy(t.p(), c"unexpected token \"".p(), next_token.p());
                        t.live()
                    },
                    c"\"".p(),
                );
                t_2.live()
            });
        }
    } else {
        reason.assign_str_2(c"unexpected end of input".p());
    }
    {
        rt::temp!(t, string);
        {
            report_error_with_arg::<string, string>({
                add_str_copy(t.p(), c"Parser Error: ".p(), reason.p());
                t.live()
            });
            return rt::nothing();
        }
    }
}

impl Grammar {
    pub unsafe fn match_char(char_class: Option<unsafe fn(i32) -> i32>, pos: Ptr<Ptr<i8>>) -> bool {
        if **pos != 0 && rt::known(char_class)(**pos as u8 as i32) != 0 {
            *pos.m() = (*pos).add(1);
            return true;
        }
        false
    }

    pub unsafe fn match_char_2(char_class: Option<unsafe fn(i8) -> bool>, pos: Ptr<Ptr<i8>>) -> bool {
        if **pos != 0 && rt::known(char_class)(**pos) {
            *pos.m() = (*pos).add(1);
            return true;
        }
        false
    }

    pub unsafe fn match_string(mut s: Ptr<i8>, pos: Ptr<Ptr<i8>>) -> bool {
        let mut current = *pos;
        while *s != 0 {
            if *s != *current {
                return false;
            }
            s = s.add(1);
            current = current.add(1);
        }
        *pos.m() = current;
        true
    }

    pub unsafe fn match_any_char(pos: Ptr<Ptr<i8>>) -> bool {
        Self::match_char_2(MatchAnyCharClosure { _empty: 0 }.to_fn(), pos)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchAnyCharClosure {
    pub _empty: u8,
}

impl MatchAnyCharClosure {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { rt::zeroed!(Self).call(c) }

    #[inline]
    pub unsafe fn to_fn(&self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(&self, c: i8) -> bool { true }
}

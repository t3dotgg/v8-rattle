// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/earley-parser.cc, src/torque/earley-parser.h

use crate::include::v8_maybe::{Destroy, New, NewWithZone};
use crate::lib::algorithm::{Eq, reverse_ptr_ptr___wrap_iter};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{distance, reverse_iterator};
use crate::lib::map::{MapIteratorSymbol, MapSymbolFn, MapSymbolString, __map_iterator, ne};
use crate::lib::memory::{Delete, allocator, default_delete, make_unique_with_args_3, make_unique_with_args_4, unique_ptr};
use crate::lib::optional::{
    NULLOPT, OptionalAnnotationParameter, OptionalImplicitParameters, OptionalParseResult, OptionalStringBasicString,
    OptionalTypeExpression, __optional_destruct_base, __optional_move_base, optional, optional_2,
};
use crate::lib::ostream::{ostream, print_str, print_string};
use crate::lib::set::SetItem;
use crate::lib::sstream::stringstream;
use crate::lib::string::{add_str, add_str_copy, add_str_string, eq, string};
use crate::lib::tree::{TreeIteratorSymbol, TreeNodeSymbolFn, __tree_const_iterator, __tree_node, ne_tree_const_iterator};
use crate::lib::utility::{PairRawHashSetIteratorBool_18, pair};
use crate::lib::vector::{
    GenericParameters, JsonArray, LabelAndTypesVector, NameVector, VectorDeclaration, VectorRule,
    VectorStringPairJsonValue_2, VectorSymbol, swap, vector,
};
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::hashing::{HashValueWithP, hash};
use crate::src::base::iterator::{iterator_range, reversed};
use crate::src::base::logging::{check, cmp_lt_impl_usize, v8_fatal};
use crate::src::heap::memory_pool::ConstructMove;
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::ast::{
    Annotation, AnnotationParameter, BitFieldDeclaration, ClassBody, ClassFieldExpression, Declaration, Expression,
    GenericParameter, Identifier, ImplicitKind, ImplicitParameters, IncrementDecrementOperator, LabelAndTypes,
    NameAndExpression, NameAndTypeExpression, ParameterList, Statement, StructFieldExpression, TryHandler,
    TypeExpression, TypeswitchCase,
};
use crate::src::torque::copies::lib::iterator;
use crate::src::torque::copies::src::base::hashing::hash_combine_rule;
use crate::src::torque::copies::src::base::logging::{cmp_eq_impl_source_id, cmp_eq_impl_type_id};
use crate::src::torque::ls::json_parser;
use crate::src::torque::ls::json::JsonValue;
use crate::src::torque::source_positions::{
    CurrentSourceFile, CurrentSourcePosition, LineAndColumn, SourceId, SourcePosition,
};
use crate::src::torque::torque_parser::{
    EnumEntry, ExpressionWithSource, PARSE_RESULT_HOLDER_ID, PARSE_RESULT_HOLDER_ID_10, PARSE_RESULT_HOLDER_ID_11,
    PARSE_RESULT_HOLDER_ID_12, PARSE_RESULT_HOLDER_ID_13, PARSE_RESULT_HOLDER_ID_14, PARSE_RESULT_HOLDER_ID_15,
    PARSE_RESULT_HOLDER_ID_16, PARSE_RESULT_HOLDER_ID_17, PARSE_RESULT_HOLDER_ID_18, PARSE_RESULT_HOLDER_ID_19,
    PARSE_RESULT_HOLDER_ID_2, PARSE_RESULT_HOLDER_ID_20, PARSE_RESULT_HOLDER_ID_21, PARSE_RESULT_HOLDER_ID_22,
    PARSE_RESULT_HOLDER_ID_23, PARSE_RESULT_HOLDER_ID_24, PARSE_RESULT_HOLDER_ID_25, PARSE_RESULT_HOLDER_ID_26,
    PARSE_RESULT_HOLDER_ID_27, PARSE_RESULT_HOLDER_ID_28, PARSE_RESULT_HOLDER_ID_29, PARSE_RESULT_HOLDER_ID_3,
    PARSE_RESULT_HOLDER_ID_30, PARSE_RESULT_HOLDER_ID_31, PARSE_RESULT_HOLDER_ID_32, PARSE_RESULT_HOLDER_ID_33,
    PARSE_RESULT_HOLDER_ID_34, PARSE_RESULT_HOLDER_ID_35, PARSE_RESULT_HOLDER_ID_36, PARSE_RESULT_HOLDER_ID_37,
    PARSE_RESULT_HOLDER_ID_38, PARSE_RESULT_HOLDER_ID_39, PARSE_RESULT_HOLDER_ID_4, PARSE_RESULT_HOLDER_ID_40,
    PARSE_RESULT_HOLDER_ID_41, PARSE_RESULT_HOLDER_ID_42, PARSE_RESULT_HOLDER_ID_43, PARSE_RESULT_HOLDER_ID_44,
    PARSE_RESULT_HOLDER_ID_45, PARSE_RESULT_HOLDER_ID_46, PARSE_RESULT_HOLDER_ID_47, PARSE_RESULT_HOLDER_ID_48,
    PARSE_RESULT_HOLDER_ID_49, PARSE_RESULT_HOLDER_ID_5, PARSE_RESULT_HOLDER_ID_50, PARSE_RESULT_HOLDER_ID_52,
    PARSE_RESULT_HOLDER_ID_53, PARSE_RESULT_HOLDER_ID_54, PARSE_RESULT_HOLDER_ID_6, PARSE_RESULT_HOLDER_ID_7,
    PARSE_RESULT_HOLDER_ID_8, PARSE_RESULT_HOLDER_ID_9, make_bit_field_struct_declaration,
    make_cpp_include_declaration, make_extern_const_declaration, make_external_runtime, make_intrinsic_declaration,
    make_namespace_declaration, make_struct_declaration,
};
use crate::src::torque::utils::{report_error, string_literal_quote};
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetHash, RawHashSetIteratorHash, RawHashSetUsize, ne_3,
};
use crate::third_party::abseil_cpp::absl::container::node_hash_map::node_hash_map;
use crate::third_party::abseil_cpp::absl::container::node_hash_set::{NodeHashSetPolicy, node_hash_set};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseResultHolderBase {
    pub vptr: *const rt::Table,
    pub type_id: TypeId,
}

impl ParseResultHolderBase {
    #[inline(always)]
    pub unsafe fn delete(this: *mut Self) { ((**(this as *const *const ParseResultHolderBaseVtable)).delete)(this) }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn construct(this: *mut Self, type_id: TypeId) {
        (*this).vptr = rt::table!(PARSE_RESULT_HOLDER_BASE_VTABLE);
        (*this).type_id = type_id;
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
    unsafe fn destroy(this: *mut ParseResultHolderBase) { ParseResultHolderBase::destroy(this) }
}

pub static PARSE_RESULT_HOLDER_BASE_VTABLE: rt::Const<(rt::VTable<ParseResultHolderBaseVtable>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
        slots: ParseResultHolderBaseVtable {
            destroy: ParseResultHolderBase::destroy,
            delete: |p0| unsafe {
                ParseResultHolderBase::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
        },
    },));

rt::forward!(ParseResultHolderBase as Delete<(), (), ()>: delete(this: *mut Self) = Self::delete);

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
    pub vptr: *const rt::Table,
    pub type_id: TypeId,
    pub value: T,
}

impl ParseResultHolder_2<bool> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: bool) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_2.p());
        (*this).vptr = rt::table!(PARSE_RESULT_HOLDER_BOOL_VTABLE);
        (*this).value = value;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseResultHolder<T> {
    pub base: ParseResultHolderBase,
    pub value: T,
}

impl ParseResultHolder<f64> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: f64) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_5.p());
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_F64_VTABLE);
        (*this).value = value;
    }
}

impl ParseResultHolder_2<i32> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: i32) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_3.p());
        (*this).vptr = rt::table!(PARSE_RESULT_HOLDER_I32_VTABLE);
        (*this).value = value;
    }
}

impl ParseResultHolder_2<optional<i32>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: optional<i32>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_4.p());
        (*this).vptr = rt::table!(PARSE_RESULT_HOLDER_I32_OPTIONAL_VTABLE);
        (*this).value = value;
    }
}

impl ParseResultHolder<OptionalStringBasicString> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_STRING_OPTIONAL_VTABLE);
        OptionalStringBasicString::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut OptionalStringBasicString) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_35.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_STRING_OPTIONAL_VTABLE);
        OptionalStringBasicString::construct_move_optional_move(&raw mut (*this).value, value);
    }
}

impl ParseResultHolder<OptionalTypeExpression> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_TYPE_EXPRESSION_VECTOR_OPTIONAL_VTABLE);
        OptionalTypeExpression::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut OptionalTypeExpression) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_43.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_TYPE_EXPRESSION_VECTOR_OPTIONAL_VTABLE);
        OptionalTypeExpression::construct_move_optional_move(&raw mut (*this).value, value);
    }
}

impl ParseResultHolder<OptionalAnnotationParameter> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_ANNOTATION_PARAMETER_OPTIONAL_VTABLE);
        OptionalAnnotationParameter::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut OptionalAnnotationParameter) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_23.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_ANNOTATION_PARAMETER_OPTIONAL_VTABLE);
        OptionalAnnotationParameter::construct_move_optional_move(&raw mut (*this).value, value);
    }
}

impl ParseResultHolder<optional<*mut ClassBody>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: optional<*mut ClassBody>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_52.p());
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_CLASS_BODY_VTABLE);
        (*this).value = value;
    }
}

impl ParseResultHolder<optional<*mut Expression>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: optional<*mut Expression>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_48.p());
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_EXPRESSION_OPTIONAL_VTABLE);
        (*this).value = value;
    }
}

impl ParseResultHolder<optional<*mut Identifier>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: optional<*mut Identifier>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_14.p());
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_IDENTIFIER_OPTIONAL_VTABLE);
        (*this).value = value;
    }
}

impl ParseResultHolder<OptionalImplicitParameters> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_IMPLICIT_PARAMETERS_OPTIONAL_VTABLE);
        OptionalImplicitParameters::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut OptionalImplicitParameters) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_29.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_IMPLICIT_PARAMETERS_OPTIONAL_VTABLE);
        OptionalImplicitParameters::construct_move_optional_move(&raw mut (*this).value, value);
    }
}

impl ParseResultHolder<optional<*mut Statement>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: optional<*mut Statement>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_47.p());
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_STATEMENT_OPTIONAL_VTABLE);
        (*this).value = value;
    }
}

impl ParseResultHolder<optional<*mut TypeExpression>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: optional<*mut TypeExpression>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_10.p());
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_TYPE_EXPRESSION_OPTIONAL_VTABLE);
        (*this).value = value;
    }
}

impl ParseResultHolder<pair<string, JsonValue>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_STRING_PAIR_VTABLE);
        pair::<string, JsonValue>::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut pair<string, JsonValue>) {
        ParseResultHolderBase::construct(
            this as *mut ParseResultHolderBase,
            *json_parser::PARSE_RESULT_HOLDER_ID_2.p(),
        );

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_STRING_PAIR_VTABLE);
        (*this).value = pair::<string, JsonValue>::new_move_pair_move_2(value);
    }
}

impl ParseResultHolder<string> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_STRING_BASIC_STRING_VTABLE);
        string::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut string) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_STRING_BASIC_STRING_VTABLE);
        (*this).value = string::new_move(value);
    }
}

impl ParseResultHolder<VectorStringPairJsonValue_2> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_STRING_PAIR_VECTOR_VTABLE);
        VectorStringPairJsonValue_2::destroy_7(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut VectorStringPairJsonValue_2) {
        ParseResultHolderBase::construct(
            this as *mut ParseResultHolderBase,
            *json_parser::PARSE_RESULT_HOLDER_ID_4.p(),
        );

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_STRING_PAIR_VECTOR_VTABLE);
        (*this).value = VectorStringPairJsonValue_2::new_move(value);
    }
}

impl ParseResultHolder<vector<string, allocator<string>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_STRING_VECTOR_VTABLE);
        vector::<string, allocator<string>>::destroy_4(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut vector<string, allocator<string>>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_7.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_STRING_VECTOR_VTABLE);
        (*this).value = vector::<string, allocator<string>>::new_move(value);
    }
}

impl ParseResultHolder<VectorDeclaration> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_DECLARATION_VECTOR_VTABLE);
        VectorDeclaration::destroy_declaration(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut VectorDeclaration) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_38.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_DECLARATION_VECTOR_VTABLE);
        (*this).value = VectorDeclaration::new_move(value);
    }
}

impl ParseResultHolder<vector<Annotation, allocator<Annotation>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_ANNOTATION_VECTOR_VTABLE);
        vector::<Annotation, allocator<Annotation>>::destroy_4(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut vector<Annotation, allocator<Annotation>>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_21.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_ANNOTATION_VECTOR_VTABLE);
        (*this).value = vector::<Annotation, allocator<Annotation>>::new_move(value);
    }
}

impl ParseResultHolder<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_BIT_FIELD_DECLARATION_VECTOR_VTABLE);
        vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_33.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_BIT_FIELD_DECLARATION_VECTOR_VTABLE);
        (*this).value = vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::new_move(value);
    }
}

impl ParseResultHolder<vector<ClassFieldExpression, allocator<ClassFieldExpression>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_CLASS_FIELD_EXPRESSION_VECTOR_VTABLE);
        vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::destroy_4(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        value: *mut vector<ClassFieldExpression, allocator<ClassFieldExpression>>,
    ) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_31.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_CLASS_FIELD_EXPRESSION_VECTOR_VTABLE);
        (*this).value = vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::new_move(value);
    }
}

impl ParseResultHolder<vector<*mut Declaration, allocator<*mut Declaration>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_DECLARATION_PTR_VTABLE);
        vector::<*mut Declaration, allocator<*mut Declaration>>::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut vector<*mut Declaration, allocator<*mut Declaration>>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_37.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_DECLARATION_PTR_VTABLE);
        (*this).value = vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(value);
    }
}

impl ParseResultHolder<vector<EnumEntry, allocator<EnumEntry>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_ENUM_ENTRY_VECTOR_VTABLE);
        vector::<EnumEntry, allocator<EnumEntry>>::destroy_4(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut vector<EnumEntry, allocator<EnumEntry>>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_18.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_ENUM_ENTRY_VECTOR_VTABLE);
        (*this).value = vector::<EnumEntry, allocator<EnumEntry>>::new_move(value);
    }
}

impl ParseResultHolder<vector<*mut Expression, allocator<*mut Expression>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_EXPRESSION_VECTOR_VTABLE);
        vector::<*mut Expression, allocator<*mut Expression>>::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut vector<*mut Expression, allocator<*mut Expression>>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_39.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_EXPRESSION_VECTOR_VTABLE);
        (*this).value = vector::<*mut Expression, allocator<*mut Expression>>::new_move(value);
    }
}

impl ParseResultHolder<GenericParameters> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_GENERIC_PARAMETERS_VTABLE);
        GenericParameters::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut GenericParameters) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_54.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_GENERIC_PARAMETERS_VTABLE);
        (*this).value = GenericParameters::new_move(value);
    }
}

impl ParseResultHolder<LabelAndTypesVector> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_LABEL_AND_TYPES_VECTOR_VTABLE);
        LabelAndTypesVector::destroy_4(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut LabelAndTypesVector) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_45.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_LABEL_AND_TYPES_VECTOR_VTABLE);
        (*this).value = LabelAndTypesVector::new_move(value);
    }
}

impl ParseResultHolder<vector<NameAndExpression, allocator<NameAndExpression>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_NAME_AND_EXPRESSION_VECTOR_VTABLE);
        vector::<NameAndExpression, allocator<NameAndExpression>>::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut vector<NameAndExpression, allocator<NameAndExpression>>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_30.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_NAME_AND_EXPRESSION_VECTOR_VTABLE);
        (*this).value = vector::<NameAndExpression, allocator<NameAndExpression>>::new_move(value);
    }
}

impl ParseResultHolder<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_NAME_AND_TYPE_EXPRESSION_VECTOR_VTABLE);
        vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        value: *mut vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>,
    ) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_27.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_NAME_AND_TYPE_EXPRESSION_VECTOR_VTABLE);
        (*this).value = vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::new_move(value);
    }
}

impl ParseResultHolder<vector<*mut Statement, allocator<*mut Statement>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_STATEMENT_VECTOR_VTABLE);
        vector::<*mut Statement, allocator<*mut Statement>>::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut vector<*mut Statement, allocator<*mut Statement>>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_36.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_STATEMENT_VECTOR_VTABLE);
        (*this).value = vector::<*mut Statement, allocator<*mut Statement>>::new_move(value);
    }
}

impl ParseResultHolder<vector<StructFieldExpression, allocator<StructFieldExpression>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_STRUCT_FIELD_EXPRESSION_VECTOR_VTABLE);
        vector::<StructFieldExpression, allocator<StructFieldExpression>>::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        value: *mut vector<StructFieldExpression, allocator<StructFieldExpression>>,
    ) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_32.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_STRUCT_FIELD_EXPRESSION_VECTOR_VTABLE);
        (*this).value = vector::<StructFieldExpression, allocator<StructFieldExpression>>::new_move(value);
    }
}

impl ParseResultHolder<vector<*mut TryHandler, allocator<*mut TryHandler>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_TRY_HANDLER_VECTOR_VTABLE);
        vector::<*mut TryHandler, allocator<*mut TryHandler>>::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut vector<*mut TryHandler, allocator<*mut TryHandler>>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_46.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_TRY_HANDLER_VECTOR_VTABLE);
        (*this).value = vector::<*mut TryHandler, allocator<*mut TryHandler>>::new_move(value);
    }
}

impl ParseResultHolder<vector<*mut TypeExpression, allocator<*mut TypeExpression>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_TYPE_EXPRESSION_VECTOR_VTABLE);
        vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut vector<*mut TypeExpression, allocator<*mut TypeExpression>>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_42.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_TYPE_EXPRESSION_VECTOR_VTABLE);
        (*this).value = vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(value);
    }
}

impl ParseResultHolder<vector<TypeswitchCase, allocator<TypeswitchCase>>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_TYPESWITCH_CASE_VECTOR_VTABLE);
        vector::<TypeswitchCase, allocator<TypeswitchCase>>::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut vector<TypeswitchCase, allocator<TypeswitchCase>>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_50.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_TYPESWITCH_CASE_VECTOR_VTABLE);
        (*this).value = vector::<TypeswitchCase, allocator<TypeswitchCase>>::new_move(value);
    }
}

impl ParseResultHolder<JsonArray> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_JSON_ARRAY_VTABLE);
        JsonArray::destroy_4(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut JsonArray) {
        ParseResultHolderBase::construct(
            this as *mut ParseResultHolderBase,
            *json_parser::PARSE_RESULT_HOLDER_ID_3.p(),
        );

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_JSON_ARRAY_VTABLE);
        (*this).value = JsonArray::new_move(value);
    }
}

impl ParseResultHolder<IntegerLiteral> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: IntegerLiteral) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_6.p());
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_INTEGER_LITERAL_VTABLE);
        (*this).value = value;
    }
}

impl ParseResultHolder<Annotation> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_ANNOTATION_VTABLE);
        Annotation::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut Annotation) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_20.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_ANNOTATION_VTABLE);
        Annotation::construct_move(&raw mut (*this).value, value);
    }
}

impl ParseResultHolder<AnnotationParameter> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_ANNOTATION_PARAMETER_VTABLE);
        AnnotationParameter::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut AnnotationParameter) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_22.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_ANNOTATION_PARAMETER_VTABLE);
        (*this).value = AnnotationParameter::new_move(value);
    }
}

impl ParseResultHolder<BitFieldDeclaration> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: BitFieldDeclaration) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_26.p());
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_BIT_FIELD_DECLARATION_VTABLE);
        (*this).value = value;
    }
}

impl ParseResultHolder<ClassFieldExpression> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_CLASS_FIELD_EXPRESSION_VTABLE);
        ClassFieldExpression::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut ClassFieldExpression) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_24.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_CLASS_FIELD_EXPRESSION_VTABLE);
        (*this).value = ClassFieldExpression::new_move(value);
    }
}

impl ParseResultHolder<*mut Declaration> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut Declaration) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_8.p());
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_DECLARATION_VTABLE);
        (*this).value = value;
    }
}

impl ParseResultHolder<EnumEntry> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_ENUM_ENTRY_VTABLE);
        EnumEntry::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut EnumEntry) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_17.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_ENUM_ENTRY_VTABLE);
        EnumEntry::construct_move(&raw mut (*this).value, value);
    }
}

impl ParseResultHolder<*mut Expression> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut Expression) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_12.p());
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_EXPRESSION_VTABLE);
        (*this).value = value;
    }
}

impl ParseResultHolder<ExpressionWithSource> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_EXPRESSION_WITH_SOURCE_VTABLE);
        ExpressionWithSource::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut ExpressionWithSource) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_40.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_EXPRESSION_WITH_SOURCE_VTABLE);
        (*this).value = ExpressionWithSource::new_move(value);
    }
}

impl ParseResultHolder<GenericParameter> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: GenericParameter) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_53.p());
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_GENERIC_PARAMETER_VTABLE);
        (*this).value = value;
    }
}

impl ParseResultHolder<*mut Identifier> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut Identifier) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_13.p());
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_IDENTIFIER_VTABLE);
        (*this).value = value;
    }
}

impl ParseResultHolder<ImplicitParameters> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_IMPLICIT_PARAMETERS_VTABLE);
        ImplicitParameters::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut ImplicitParameters) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_28.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_IMPLICIT_PARAMETERS_VTABLE);
        (*this).value = ImplicitParameters::new_move(value);
    }
}

impl ParseResultHolder_2<IncrementDecrementOperator> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: IncrementDecrementOperator) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_34.p());
        (*this).vptr = rt::table!(PARSE_RESULT_HOLDER_INCREMENT_DECREMENT_OPERATOR_VTABLE);
        (*this).value = value;
    }
}

impl ParseResultHolder<LabelAndTypes> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_LABEL_AND_TYPES_VTABLE);
        LabelAndTypes::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut LabelAndTypes) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_44.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_LABEL_AND_TYPES_VTABLE);
        (*this).value = LabelAndTypes::new_move(value);
    }
}

impl ParseResultHolder<NameAndExpression> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: NameAndExpression) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_19.p());
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_NAME_AND_EXPRESSION_VTABLE);
        (*this).value = value;
    }
}

impl ParseResultHolder<NameAndTypeExpression> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: NameAndTypeExpression) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_16.p());
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_NAME_AND_TYPE_EXPRESSION_VTABLE);
        (*this).value = value;
    }
}

impl ParseResultHolder<ParameterList> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_PARAMETER_LIST_VTABLE);
        ParameterList::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut ParameterList) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_41.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_PARAMETER_LIST_VTABLE);
        (*this).value = ParameterList::new_move(value);
    }
}

impl ParseResultHolder<*mut Statement> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut Statement) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_15.p());
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_STATEMENT_VTABLE);
        (*this).value = value;
    }
}

impl ParseResultHolder<StructFieldExpression> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: StructFieldExpression) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_25.p());
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_STRUCT_FIELD_EXPRESSION_VTABLE);
        (*this).value = value;
    }
}

impl ParseResultHolder<*mut TryHandler> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut TryHandler) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_11.p());
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_TRY_HANDLER_VTABLE);
        (*this).value = value;
    }
}

impl ParseResultHolder<*mut TypeExpression> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut TypeExpression) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_9.p());
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_TYPE_EXPRESSION_VTABLE);
        (*this).value = value;
    }
}

impl ParseResultHolder<TypeswitchCase> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: TypeswitchCase) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_49.p());
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_TYPESWITCH_CASE_VTABLE);
        (*this).value = value;
    }
}

impl ParseResultHolder<JsonValue> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_JSON_VALUE_VTABLE);
        JsonValue::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut JsonValue) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *json_parser::PARSE_RESULT_HOLDER_ID.p());

        (*this).base.vptr = rt::table!(PARSE_RESULT_HOLDER_JSON_VALUE_VTABLE);
        (*this).value = JsonValue::new_move(value);
    }
}

pub static PARSE_RESULT_HOLDER_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderIbEE", PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p()),
);

pub static PARSE_RESULT_HOLDER_2_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderIdEE", PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p()),
);

pub static PARSE_RESULT_HOLDER_3_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(
    rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderIiEE", PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p()),
);

pub static PARSE_RESULT_HOLDER_4_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIiEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_5_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalINS3_12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEEEEEE", PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p()));

pub static PARSE_RESULT_HOLDER_6_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalINS3_6vectorIPNS1_14TypeExpressionENS3_9allocatorIS7_EEEEEEEE", PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p()));

pub static PARSE_RESULT_HOLDER_7_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalINS1_19AnnotationParameterEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_8_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIPNS1_9ClassBodyEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_9_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIPNS1_10ExpressionEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_10_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIPNS1_10IdentifierEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_11_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalINS1_18ImplicitParametersEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_12_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIPNS1_9StatementEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_13_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIPNS1_14TypeExpressionEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_14_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr4pairINS3_12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEENS1_2ls9JsonValueEEEEE", PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p()));

pub static PARSE_RESULT_HOLDER_15_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_16_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS3_4pairINS3_12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEENS1_2ls9JsonValueEEENS9_ISE_EEEEEE", PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p()));

pub static PARSE_RESULT_HOLDER_17_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS3_12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEENS8_ISA_EEEEEE", PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p()));

pub static PARSE_RESULT_HOLDER_18_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS4_IPNS1_11DeclarationENS3_9allocatorIS6_EEEENS7_IS9_EEEEEE", PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p()));

pub static PARSE_RESULT_HOLDER_19_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_10AnnotationENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_20_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_19BitFieldDeclarationENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_21_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_20ClassFieldExpressionENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_22_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorIPNS1_11DeclarationENS3_9allocatorIS6_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_23_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_9EnumEntryENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_24_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorIPNS1_10ExpressionENS3_9allocatorIS6_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_25_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_16GenericParameterENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_26_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_13LabelAndTypesENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_27_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_17NameAndExpressionENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_28_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_21NameAndTypeExpressionENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_29_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorIPNS1_9StatementENS3_9allocatorIS6_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_30_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_21StructFieldExpressionENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_31_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorIPNS1_10TryHandlerENS3_9allocatorIS6_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_32_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorIPNS1_14TypeExpressionENS3_9allocatorIS6_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_33_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_14TypeswitchCaseENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_34_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_2ls9JsonValueENS3_9allocatorIS6_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_35_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS0_14IntegerLiteralEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_36_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_10AnnotationEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_37_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_19AnnotationParameterEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_38_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_19BitFieldDeclarationEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_39_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_20ClassFieldExpressionEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_40_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_11DeclarationEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_41_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_9EnumEntryEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_42_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_10ExpressionEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_43_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_20ExpressionWithSourceEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_44_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_16GenericParameterEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_45_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_10IdentifierEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_46_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_18ImplicitParametersEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_47_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_26IncrementDecrementOperatorEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_48_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_13LabelAndTypesEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_49_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_17NameAndExpressionEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_50_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_21NameAndTypeExpressionEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_51_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_13ParameterListEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_52_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_9StatementEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_53_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_21StructFieldExpressionEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_54_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_10TryHandlerEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_55_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_14TypeExpressionEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_56_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_14TypeswitchCaseEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_57_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_2ls9JsonValueEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseResultHolderVtable<T, U = ParseResultHolder<T>> {
    pub destroy: unsafe fn(*mut U),
    pub delete: unsafe fn(*mut U),
    pub _of: std::marker::PhantomData<T>,
}

pub static PARSE_RESULT_HOLDER_BOOL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<bool, ParseResultHolder_2<bool>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<bool, ParseResultHolder_2<bool>> {
        destroy: ParseResultHolder_2::<bool>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder_2::<bool>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_F64_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_2_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<f64, ParseResultHolder<f64>> {
            destroy: ParseResultHolder::<f64>::destroy,
            delete: |p0| unsafe {
                ParseResultHolder::<f64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_I32_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<i32, ParseResultHolder_2<i32>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_3_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<i32, ParseResultHolder_2<i32>> {
        destroy: ParseResultHolder_2::<i32>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder_2::<i32>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub type ParseResultHolderVtable_2 = ParseResultHolderVtable<optional<i32>, ParseResultHolder_2<optional<i32>>>;

pub static PARSE_RESULT_HOLDER_I32_OPTIONAL_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable_2>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_4_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable_2 {
            destroy: ParseResultHolder_2::<optional<i32>>::destroy,
            delete: |p0| unsafe {
                ParseResultHolder_2::<optional<i32>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_STRING_OPTIONAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<OptionalStringBasicString>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_5_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<OptionalStringBasicString, ParseResultHolder<OptionalStringBasicString>> {
        destroy: ParseResultHolder::<OptionalStringBasicString>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<OptionalStringBasicString>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_TYPE_EXPRESSION_VECTOR_OPTIONAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<OptionalTypeExpression>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_6_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<OptionalTypeExpression, ParseResultHolder<OptionalTypeExpression>> {
        destroy: ParseResultHolder::<OptionalTypeExpression>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<OptionalTypeExpression>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_ANNOTATION_PARAMETER_OPTIONAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<OptionalAnnotationParameter>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_7_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<OptionalAnnotationParameter, ParseResultHolder<OptionalAnnotationParameter>> {
        destroy: ParseResultHolder::<OptionalAnnotationParameter>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<OptionalAnnotationParameter>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_CLASS_BODY_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<optional<*mut ClassBody>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_8_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<optional<*mut ClassBody>, ParseResultHolder<optional<*mut ClassBody>>> {
        destroy: ParseResultHolder::<optional<*mut ClassBody>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<optional<*mut ClassBody>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_EXPRESSION_OPTIONAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<optional<*mut Expression>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_9_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<optional<*mut Expression>, ParseResultHolder<optional<*mut Expression>>> {
        destroy: ParseResultHolder::<optional<*mut Expression>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<optional<*mut Expression>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_IDENTIFIER_OPTIONAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<optional<*mut Identifier>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_10_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<optional<*mut Identifier>, ParseResultHolder<optional<*mut Identifier>>> {
        destroy: ParseResultHolder::<optional<*mut Identifier>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<optional<*mut Identifier>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_IMPLICIT_PARAMETERS_OPTIONAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<OptionalImplicitParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_11_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<OptionalImplicitParameters, ParseResultHolder<OptionalImplicitParameters>> {
        destroy: ParseResultHolder::<OptionalImplicitParameters>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<OptionalImplicitParameters>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_STATEMENT_OPTIONAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<optional<*mut Statement>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_12_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<optional<*mut Statement>, ParseResultHolder<optional<*mut Statement>>> {
        destroy: ParseResultHolder::<optional<*mut Statement>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<optional<*mut Statement>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_TYPE_EXPRESSION_OPTIONAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<optional<*mut TypeExpression>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_13_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<optional<*mut TypeExpression>, ParseResultHolder<optional<*mut TypeExpression>>> {
        destroy: ParseResultHolder::<optional<*mut TypeExpression>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<optional<*mut TypeExpression>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_STRING_PAIR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<pair<string, JsonValue>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_14_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<pair<string, JsonValue>, ParseResultHolder<pair<string, JsonValue>>> {
        destroy: ParseResultHolder::<pair<string, JsonValue>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<pair<string, JsonValue>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_STRING_BASIC_STRING_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<string>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_15_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<string, ParseResultHolder<string>> {
            destroy: ParseResultHolder::<string>::destroy,
            delete: |p0| unsafe {
                ParseResultHolder::<string>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_STRING_PAIR_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<VectorStringPairJsonValue_2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_16_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<VectorStringPairJsonValue_2, ParseResultHolder<VectorStringPairJsonValue_2>> {
        destroy: ParseResultHolder::<VectorStringPairJsonValue_2>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<VectorStringPairJsonValue_2>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_STRING_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<string, allocator<string>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_17_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<string, allocator<string>>,
        ParseResultHolder<vector<string, allocator<string>>>,
    > {
        destroy: ParseResultHolder::<vector<string, allocator<string>>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<vector<string, allocator<string>>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_DECLARATION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<VectorDeclaration>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_18_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<VectorDeclaration, ParseResultHolder<VectorDeclaration>> {
        destroy: ParseResultHolder::<VectorDeclaration>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<VectorDeclaration>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_ANNOTATION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<Annotation, allocator<Annotation>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_19_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<Annotation, allocator<Annotation>>,
        ParseResultHolder<vector<Annotation, allocator<Annotation>>>,
    > {
        destroy: ParseResultHolder::<vector<Annotation, allocator<Annotation>>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<vector<Annotation, allocator<Annotation>>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_BIT_FIELD_DECLARATION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_20_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>,
        ParseResultHolder<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>,
    > {
        destroy: ParseResultHolder::<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_CLASS_FIELD_EXPRESSION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_21_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<ClassFieldExpression, allocator<ClassFieldExpression>>,
        ParseResultHolder<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>,
    > {
        destroy: ParseResultHolder::<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_DECLARATION_PTR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<*mut Declaration, allocator<*mut Declaration>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_22_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<*mut Declaration, allocator<*mut Declaration>>,
        ParseResultHolder<vector<*mut Declaration, allocator<*mut Declaration>>>,
    > {
        destroy: ParseResultHolder::<vector<*mut Declaration, allocator<*mut Declaration>>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<vector<*mut Declaration, allocator<*mut Declaration>>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_ENUM_ENTRY_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<EnumEntry, allocator<EnumEntry>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_23_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<EnumEntry, allocator<EnumEntry>>,
        ParseResultHolder<vector<EnumEntry, allocator<EnumEntry>>>,
    > {
        destroy: ParseResultHolder::<vector<EnumEntry, allocator<EnumEntry>>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<vector<EnumEntry, allocator<EnumEntry>>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_EXPRESSION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<*mut Expression, allocator<*mut Expression>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_24_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<*mut Expression, allocator<*mut Expression>>,
        ParseResultHolder<vector<*mut Expression, allocator<*mut Expression>>>,
    > {
        destroy: ParseResultHolder::<vector<*mut Expression, allocator<*mut Expression>>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<vector<*mut Expression, allocator<*mut Expression>>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_GENERIC_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<GenericParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_25_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<GenericParameters, ParseResultHolder<GenericParameters>> {
        destroy: ParseResultHolder::<GenericParameters>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<GenericParameters>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_LABEL_AND_TYPES_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<LabelAndTypesVector>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_26_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<LabelAndTypesVector, ParseResultHolder<LabelAndTypesVector>> {
        destroy: ParseResultHolder::<LabelAndTypesVector>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<LabelAndTypesVector>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_NAME_AND_EXPRESSION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<NameAndExpression, allocator<NameAndExpression>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_27_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<NameAndExpression, allocator<NameAndExpression>>,
        ParseResultHolder<vector<NameAndExpression, allocator<NameAndExpression>>>,
    > {
        destroy: ParseResultHolder::<vector<NameAndExpression, allocator<NameAndExpression>>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<vector<NameAndExpression, allocator<NameAndExpression>>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_NAME_AND_TYPE_EXPRESSION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_28_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>,
        ParseResultHolder<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>,
    > {
        destroy: ParseResultHolder::<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_STATEMENT_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<*mut Statement, allocator<*mut Statement>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_29_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<*mut Statement, allocator<*mut Statement>>,
        ParseResultHolder<vector<*mut Statement, allocator<*mut Statement>>>,
    > {
        destroy: ParseResultHolder::<vector<*mut Statement, allocator<*mut Statement>>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<vector<*mut Statement, allocator<*mut Statement>>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_STRUCT_FIELD_EXPRESSION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<StructFieldExpression, allocator<StructFieldExpression>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_30_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<StructFieldExpression, allocator<StructFieldExpression>>,
        ParseResultHolder<vector<StructFieldExpression, allocator<StructFieldExpression>>>,
    > {
        destroy: ParseResultHolder::<vector<StructFieldExpression, allocator<StructFieldExpression>>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<vector<StructFieldExpression, allocator<StructFieldExpression>>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_TRY_HANDLER_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<*mut TryHandler, allocator<*mut TryHandler>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_31_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<*mut TryHandler, allocator<*mut TryHandler>>,
        ParseResultHolder<vector<*mut TryHandler, allocator<*mut TryHandler>>>,
    > {
        destroy: ParseResultHolder::<vector<*mut TryHandler, allocator<*mut TryHandler>>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<vector<*mut TryHandler, allocator<*mut TryHandler>>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_TYPE_EXPRESSION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_32_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
        ParseResultHolder<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>,
    > {
        destroy: ParseResultHolder::<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_TYPESWITCH_CASE_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<vector<TypeswitchCase, allocator<TypeswitchCase>>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_33_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<
        vector<TypeswitchCase, allocator<TypeswitchCase>>,
        ParseResultHolder<vector<TypeswitchCase, allocator<TypeswitchCase>>>,
    > {
        destroy: ParseResultHolder::<vector<TypeswitchCase, allocator<TypeswitchCase>>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<vector<TypeswitchCase, allocator<TypeswitchCase>>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_JSON_ARRAY_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<JsonArray>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_34_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<JsonArray, ParseResultHolder<JsonArray>> {
            destroy: ParseResultHolder::<JsonArray>::destroy,
            delete: |p0| unsafe {
                ParseResultHolder::<JsonArray>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_INTEGER_LITERAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<IntegerLiteral>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_35_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<IntegerLiteral, ParseResultHolder<IntegerLiteral>> {
        destroy: ParseResultHolder::<IntegerLiteral>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<IntegerLiteral>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_ANNOTATION_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<Annotation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_36_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<Annotation, ParseResultHolder<Annotation>> {
            destroy: ParseResultHolder::<Annotation>::destroy,
            delete: |p0| unsafe {
                ParseResultHolder::<Annotation>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_ANNOTATION_PARAMETER_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<AnnotationParameter>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_37_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<AnnotationParameter, ParseResultHolder<AnnotationParameter>> {
        destroy: ParseResultHolder::<AnnotationParameter>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<AnnotationParameter>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_BIT_FIELD_DECLARATION_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<BitFieldDeclaration>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_38_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<BitFieldDeclaration, ParseResultHolder<BitFieldDeclaration>> {
        destroy: ParseResultHolder::<BitFieldDeclaration>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<BitFieldDeclaration>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_CLASS_FIELD_EXPRESSION_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<ClassFieldExpression>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_39_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<ClassFieldExpression, ParseResultHolder<ClassFieldExpression>> {
        destroy: ParseResultHolder::<ClassFieldExpression>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<ClassFieldExpression>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_DECLARATION_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<*mut Declaration>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_40_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<*mut Declaration, ParseResultHolder<*mut Declaration>> {
            destroy: ParseResultHolder::<*mut Declaration>::destroy,
            delete: |p0| unsafe {
                ParseResultHolder::<*mut Declaration>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_ENUM_ENTRY_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<EnumEntry>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_41_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<EnumEntry, ParseResultHolder<EnumEntry>> {
            destroy: ParseResultHolder::<EnumEntry>::destroy,
            delete: |p0| unsafe {
                ParseResultHolder::<EnumEntry>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_EXPRESSION_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<*mut Expression>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_42_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<*mut Expression, ParseResultHolder<*mut Expression>> {
            destroy: ParseResultHolder::<*mut Expression>::destroy,
            delete: |p0| unsafe {
                ParseResultHolder::<*mut Expression>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_EXPRESSION_WITH_SOURCE_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<ExpressionWithSource>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_43_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<ExpressionWithSource, ParseResultHolder<ExpressionWithSource>> {
        destroy: ParseResultHolder::<ExpressionWithSource>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<ExpressionWithSource>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_GENERIC_PARAMETER_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<GenericParameter>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_44_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<GenericParameter, ParseResultHolder<GenericParameter>> {
        destroy: ParseResultHolder::<GenericParameter>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<GenericParameter>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_IDENTIFIER_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<*mut Identifier>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_45_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<*mut Identifier, ParseResultHolder<*mut Identifier>> {
            destroy: ParseResultHolder::<*mut Identifier>::destroy,
            delete: |p0| unsafe {
                ParseResultHolder::<*mut Identifier>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_IMPLICIT_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<ImplicitParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_46_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<ImplicitParameters, ParseResultHolder<ImplicitParameters>> {
        destroy: ParseResultHolder::<ImplicitParameters>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<ImplicitParameters>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_INCREMENT_DECREMENT_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<IncrementDecrementOperator, ParseResultHolder_2<IncrementDecrementOperator>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_47_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<IncrementDecrementOperator, ParseResultHolder_2<IncrementDecrementOperator>> {
        destroy: ParseResultHolder_2::<IncrementDecrementOperator>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder_2::<IncrementDecrementOperator>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_LABEL_AND_TYPES_VTABLE: rt::Const<
    (rt::VTable<ParseResultHolderVtable<LabelAndTypes>>,),
> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_48_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<LabelAndTypes, ParseResultHolder<LabelAndTypes>> {
        destroy: ParseResultHolder::<LabelAndTypes>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<LabelAndTypes>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_NAME_AND_EXPRESSION_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<NameAndExpression>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_49_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<NameAndExpression, ParseResultHolder<NameAndExpression>> {
        destroy: ParseResultHolder::<NameAndExpression>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<NameAndExpression>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_NAME_AND_TYPE_EXPRESSION_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<NameAndTypeExpression>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_50_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<NameAndTypeExpression, ParseResultHolder<NameAndTypeExpression>> {
        destroy: ParseResultHolder::<NameAndTypeExpression>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<NameAndTypeExpression>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_PARAMETER_LIST_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<ParameterList>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_51_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<ParameterList, ParseResultHolder<ParameterList>> {
            destroy: ParseResultHolder::<ParameterList>::destroy,
            delete: |p0| unsafe {
                ParseResultHolder::<ParameterList>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_STATEMENT_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<*mut Statement>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_52_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<*mut Statement, ParseResultHolder<*mut Statement>> {
            destroy: ParseResultHolder::<*mut Statement>::destroy,
            delete: |p0| unsafe {
                ParseResultHolder::<*mut Statement>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_STRUCT_FIELD_EXPRESSION_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<StructFieldExpression>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_53_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<StructFieldExpression, ParseResultHolder<StructFieldExpression>> {
        destroy: ParseResultHolder::<StructFieldExpression>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<StructFieldExpression>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_TRY_HANDLER_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<*mut TryHandler>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_54_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<*mut TryHandler, ParseResultHolder<*mut TryHandler>> {
            destroy: ParseResultHolder::<*mut TryHandler>::destroy,
            delete: |p0| unsafe {
                ParseResultHolder::<*mut TryHandler>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_TYPE_EXPRESSION_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<*mut TypeExpression>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_55_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<*mut TypeExpression, ParseResultHolder<*mut TypeExpression>> {
        destroy: ParseResultHolder::<*mut TypeExpression>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<*mut TypeExpression>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_TYPESWITCH_CASE_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable<TypeswitchCase>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_56_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable::<TypeswitchCase, ParseResultHolder<TypeswitchCase>> {
        destroy: ParseResultHolder::<TypeswitchCase>::destroy,
        delete: |p0| unsafe {
            ParseResultHolder::<TypeswitchCase>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_JSON_VALUE_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable<JsonValue>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_57_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable::<JsonValue, ParseResultHolder<JsonValue>> {
            destroy: ParseResultHolder::<JsonValue>::destroy,
            delete: |p0| unsafe {
                ParseResultHolder::<JsonValue>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

rt::forward!(ParseResultHolder_2<bool> as ConstructBool<bool>: construct(this: *mut Self, value: bool) = ParseResultHolder_2::<bool>::construct);
rt::forward!(ParseResultHolder<f64> as ConstructBool<f64>: construct(this: *mut Self, value: f64) = ParseResultHolder::<f64>::construct);
rt::forward!(ParseResultHolder_2<i32> as ConstructBool<i32>: construct(this: *mut Self, value: i32) = ParseResultHolder_2::<i32>::construct);
rt::forward!(ParseResultHolder_2<optional<i32>> as ConstructBool<optional<i32>>: construct(this: *mut Self, value: optional<i32>) = ParseResultHolder_2::<optional<i32>>::construct);
rt::forward!(ParseResultHolder<OptionalStringBasicString> as ConstructOptional<string>: construct(this: *mut Self, value: *mut OptionalStringBasicString) = ParseResultHolder::<OptionalStringBasicString>::construct);
rt::forward!(ParseResultHolder<OptionalTypeExpression> as ConstructOptional<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>: construct(this: *mut Self, value: *mut OptionalTypeExpression) = ParseResultHolder::<OptionalTypeExpression>::construct);
rt::forward!(ParseResultHolder<OptionalAnnotationParameter> as ConstructOptional<AnnotationParameter>: construct(this: *mut Self, value: *mut OptionalAnnotationParameter) = ParseResultHolder::<OptionalAnnotationParameter>::construct);
rt::forward!(ParseResultHolder<optional<*mut ClassBody>> as ConstructBool<optional<*mut ClassBody>>: construct(this: *mut Self, value: optional<*mut ClassBody>) = ParseResultHolder::<optional<*mut ClassBody>>::construct);
rt::forward!(ParseResultHolder<optional<*mut Expression>> as ConstructBool<optional<*mut Expression>>: construct(this: *mut Self, value: optional<*mut Expression>) = ParseResultHolder::<optional<*mut Expression>>::construct);
rt::forward!(ParseResultHolder<optional<*mut Identifier>> as ConstructBool<optional<*mut Identifier>>: construct(this: *mut Self, value: optional<*mut Identifier>) = ParseResultHolder::<optional<*mut Identifier>>::construct);
rt::forward!(ParseResultHolder<OptionalImplicitParameters> as ConstructOptional<ImplicitParameters>: construct(this: *mut Self, value: *mut OptionalImplicitParameters) = ParseResultHolder::<OptionalImplicitParameters>::construct);
rt::forward!(ParseResultHolder<optional<*mut Statement>> as ConstructBool<optional<*mut Statement>>: construct(this: *mut Self, value: optional<*mut Statement>) = ParseResultHolder::<optional<*mut Statement>>::construct);
rt::forward!(ParseResultHolder<optional<*mut TypeExpression>> as ConstructBool<optional<*mut TypeExpression>>: construct(this: *mut Self, value: optional<*mut TypeExpression>) = ParseResultHolder::<optional<*mut TypeExpression>>::construct);
rt::forward!(ParseResultHolder<string> as Construct<string>: construct(this: *mut Self, value: *mut string) = ParseResultHolder::<string>::construct);
rt::forward!(ParseResultHolder<VectorStringPairJsonValue_2> as Construct<VectorStringPairJsonValue_2>: construct(this: *mut Self, value: *mut VectorStringPairJsonValue_2) = ParseResultHolder::<VectorStringPairJsonValue_2>::construct);
rt::forward!(ParseResultHolder<vector<string, allocator<string>>> as Construct<vector<string, allocator<string>>>: construct(this: *mut Self, value: *mut vector<string, allocator<string>>) = ParseResultHolder::<vector<string, allocator<string>>>::construct);
rt::forward!(ParseResultHolder<VectorDeclaration> as Construct<VectorDeclaration>: construct(this: *mut Self, value: *mut VectorDeclaration) = ParseResultHolder::<VectorDeclaration>::construct);
rt::forward!(ParseResultHolder<vector<Annotation, allocator<Annotation>>> as Construct<vector<Annotation, allocator<Annotation>>>: construct(this: *mut Self, value: *mut vector<Annotation, allocator<Annotation>>) = ParseResultHolder::<vector<Annotation, allocator<Annotation>>>::construct);
rt::forward!(ParseResultHolder<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>> as Construct<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>: construct(this: *mut Self, value: *mut vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>) = ParseResultHolder::<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>::construct);
rt::forward!(ParseResultHolder<vector<ClassFieldExpression, allocator<ClassFieldExpression>>> as Construct<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>: construct(this: *mut Self, value: *mut vector<ClassFieldExpression, allocator<ClassFieldExpression>>) = ParseResultHolder::<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>::construct);
rt::forward!(ParseResultHolder<vector<*mut Declaration, allocator<*mut Declaration>>> as Construct<vector<*mut Declaration, allocator<*mut Declaration>>>: construct(this: *mut Self, value: *mut vector<*mut Declaration, allocator<*mut Declaration>>) = ParseResultHolder::<vector<*mut Declaration, allocator<*mut Declaration>>>::construct);
rt::forward!(ParseResultHolder<vector<EnumEntry, allocator<EnumEntry>>> as Construct<vector<EnumEntry, allocator<EnumEntry>>>: construct(this: *mut Self, value: *mut vector<EnumEntry, allocator<EnumEntry>>) = ParseResultHolder::<vector<EnumEntry, allocator<EnumEntry>>>::construct);
rt::forward!(ParseResultHolder<vector<*mut Expression, allocator<*mut Expression>>> as Construct<vector<*mut Expression, allocator<*mut Expression>>>: construct(this: *mut Self, value: *mut vector<*mut Expression, allocator<*mut Expression>>) = ParseResultHolder::<vector<*mut Expression, allocator<*mut Expression>>>::construct);
rt::forward!(ParseResultHolder<GenericParameters> as Construct<GenericParameters>: construct(this: *mut Self, value: *mut GenericParameters) = ParseResultHolder::<GenericParameters>::construct);
rt::forward!(ParseResultHolder<LabelAndTypesVector> as Construct<LabelAndTypesVector>: construct(this: *mut Self, value: *mut LabelAndTypesVector) = ParseResultHolder::<LabelAndTypesVector>::construct);
rt::forward!(ParseResultHolder<vector<NameAndExpression, allocator<NameAndExpression>>> as Construct<vector<NameAndExpression, allocator<NameAndExpression>>>: construct(this: *mut Self, value: *mut vector<NameAndExpression, allocator<NameAndExpression>>) = ParseResultHolder::<vector<NameAndExpression, allocator<NameAndExpression>>>::construct);
rt::forward!(ParseResultHolder<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>> as Construct<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>: construct(this: *mut Self, value: *mut vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>) = ParseResultHolder::<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>::construct);
rt::forward!(ParseResultHolder<vector<*mut Statement, allocator<*mut Statement>>> as Construct<vector<*mut Statement, allocator<*mut Statement>>>: construct(this: *mut Self, value: *mut vector<*mut Statement, allocator<*mut Statement>>) = ParseResultHolder::<vector<*mut Statement, allocator<*mut Statement>>>::construct);
rt::forward!(ParseResultHolder<vector<StructFieldExpression, allocator<StructFieldExpression>>> as Construct<vector<StructFieldExpression, allocator<StructFieldExpression>>>: construct(this: *mut Self, value: *mut vector<StructFieldExpression, allocator<StructFieldExpression>>) = ParseResultHolder::<vector<StructFieldExpression, allocator<StructFieldExpression>>>::construct);
rt::forward!(ParseResultHolder<vector<*mut TryHandler, allocator<*mut TryHandler>>> as Construct<vector<*mut TryHandler, allocator<*mut TryHandler>>>: construct(this: *mut Self, value: *mut vector<*mut TryHandler, allocator<*mut TryHandler>>) = ParseResultHolder::<vector<*mut TryHandler, allocator<*mut TryHandler>>>::construct);
rt::forward!(ParseResultHolder<vector<*mut TypeExpression, allocator<*mut TypeExpression>>> as Construct<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>: construct(this: *mut Self, value: *mut vector<*mut TypeExpression, allocator<*mut TypeExpression>>) = ParseResultHolder::<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>::construct);
rt::forward!(ParseResultHolder<vector<TypeswitchCase, allocator<TypeswitchCase>>> as Construct<vector<TypeswitchCase, allocator<TypeswitchCase>>>: construct(this: *mut Self, value: *mut vector<TypeswitchCase, allocator<TypeswitchCase>>) = ParseResultHolder::<vector<TypeswitchCase, allocator<TypeswitchCase>>>::construct);
rt::forward!(ParseResultHolder<JsonArray> as Construct<JsonArray>: construct(this: *mut Self, value: *mut JsonArray) = ParseResultHolder::<JsonArray>::construct);
rt::forward!(ParseResultHolder<IntegerLiteral> as ConstructBool<IntegerLiteral>: construct(this: *mut Self, value: IntegerLiteral) = ParseResultHolder::<IntegerLiteral>::construct);
rt::forward!(ParseResultHolder<Annotation> as ConstructAnnotation<Annotation>: construct(this: *mut Self, value: *mut Annotation) = ParseResultHolder::<Annotation>::construct);
rt::forward!(ParseResultHolder<AnnotationParameter> as Construct<AnnotationParameter>: construct(this: *mut Self, value: *mut AnnotationParameter) = ParseResultHolder::<AnnotationParameter>::construct);
rt::forward!(ParseResultHolder<BitFieldDeclaration> as ConstructBool<BitFieldDeclaration>: construct(this: *mut Self, value: BitFieldDeclaration) = ParseResultHolder::<BitFieldDeclaration>::construct);
rt::forward!(ParseResultHolder<ClassFieldExpression> as Construct<ClassFieldExpression>: construct(this: *mut Self, value: *mut ClassFieldExpression) = ParseResultHolder::<ClassFieldExpression>::construct);
rt::forward!(ParseResultHolder<*mut Declaration> as ConstructBool<*mut Declaration>: construct(this: *mut Self, value: *mut Declaration) = ParseResultHolder::<*mut Declaration>::construct);
rt::forward!(ParseResultHolder<EnumEntry> as ConstructAnnotation<EnumEntry>: construct(this: *mut Self, value: *mut EnumEntry) = ParseResultHolder::<EnumEntry>::construct);
rt::forward!(ParseResultHolder<*mut Expression> as ConstructBool<*mut Expression>: construct(this: *mut Self, value: *mut Expression) = ParseResultHolder::<*mut Expression>::construct);
rt::forward!(ParseResultHolder<ExpressionWithSource> as Construct<ExpressionWithSource>: construct(this: *mut Self, value: *mut ExpressionWithSource) = ParseResultHolder::<ExpressionWithSource>::construct);
rt::forward!(ParseResultHolder<GenericParameter> as ConstructBool<GenericParameter>: construct(this: *mut Self, value: GenericParameter) = ParseResultHolder::<GenericParameter>::construct);
rt::forward!(ParseResultHolder<*mut Identifier> as ConstructBool<*mut Identifier>: construct(this: *mut Self, value: *mut Identifier) = ParseResultHolder::<*mut Identifier>::construct);
rt::forward!(ParseResultHolder<ImplicitParameters> as Construct<ImplicitParameters>: construct(this: *mut Self, value: *mut ImplicitParameters) = ParseResultHolder::<ImplicitParameters>::construct);
rt::forward!(ParseResultHolder_2<IncrementDecrementOperator> as ConstructBool<IncrementDecrementOperator>: construct(this: *mut Self, value: IncrementDecrementOperator) = ParseResultHolder_2::<IncrementDecrementOperator>::construct);
rt::forward!(ParseResultHolder<LabelAndTypes> as Construct<LabelAndTypes>: construct(this: *mut Self, value: *mut LabelAndTypes) = ParseResultHolder::<LabelAndTypes>::construct);
rt::forward!(ParseResultHolder<NameAndExpression> as ConstructBool<NameAndExpression>: construct(this: *mut Self, value: NameAndExpression) = ParseResultHolder::<NameAndExpression>::construct);
rt::forward!(ParseResultHolder<NameAndTypeExpression> as ConstructBool<NameAndTypeExpression>: construct(this: *mut Self, value: NameAndTypeExpression) = ParseResultHolder::<NameAndTypeExpression>::construct);
rt::forward!(ParseResultHolder<ParameterList> as Construct<ParameterList>: construct(this: *mut Self, value: *mut ParameterList) = ParseResultHolder::<ParameterList>::construct);
rt::forward!(ParseResultHolder<*mut Statement> as ConstructBool<*mut Statement>: construct(this: *mut Self, value: *mut Statement) = ParseResultHolder::<*mut Statement>::construct);
rt::forward!(ParseResultHolder<StructFieldExpression> as ConstructBool<StructFieldExpression>: construct(this: *mut Self, value: StructFieldExpression) = ParseResultHolder::<StructFieldExpression>::construct);
rt::forward!(ParseResultHolder<*mut TryHandler> as ConstructBool<*mut TryHandler>: construct(this: *mut Self, value: *mut TryHandler) = ParseResultHolder::<*mut TryHandler>::construct);
rt::forward!(ParseResultHolder<*mut TypeExpression> as ConstructBool<*mut TypeExpression>: construct(this: *mut Self, value: *mut TypeExpression) = ParseResultHolder::<*mut TypeExpression>::construct);
rt::forward!(ParseResultHolder<TypeswitchCase> as ConstructBool<TypeswitchCase>: construct(this: *mut Self, value: TypeswitchCase) = ParseResultHolder::<TypeswitchCase>::construct);
rt::forward!(ParseResultHolder<JsonValue> as Construct<JsonValue>: construct(this: *mut Self, value: *mut JsonValue) = ParseResultHolder::<JsonValue>::construct);

impl ParseResultHolderBase {
    pub unsafe fn cast_2<T: Copy>(this: *mut Self) -> *mut T
    where
        ParseResultHolder_2<T>: Id_2,
    {
        let _cmp: bool = cmp_eq_impl_type_id(*<ParseResultHolder_2<T> as Id_2>::value().p(), (*this).type_id);
        rt::check!(_cmp, v8_fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut ParseResultHolder_2<T>)).value
    }

    pub unsafe fn cast<T: Copy>(this: *mut Self) -> *mut T
    where
        ParseResultHolder<T>: Id,
    {
        let _cmp: bool = cmp_eq_impl_type_id(*<ParseResultHolder<T> as Id>::value().p(), (*this).type_id);
        rt::check!(_cmp, v8_fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut ParseResultHolder<T>)).value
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
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self {
            value: unique_ptr::<ParseResultHolderBase, default_delete<ParseResultHolderBase>>::new_move(
                &raw mut (*other).value,
            ),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        unique_ptr::<ParseResultHolderBase, default_delete<ParseResultHolderBase>>::destroy::<(), (), ()>(
            &raw mut (*this).value,
        );
    }
}

rt::forward!(ParseResult as NewWithZone<*mut ParseResult, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);
rt::forward!(ParseResult as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl ParseResult {
    #[inline]
    pub unsafe fn new_2<T: Copy, U: Copy>(x: T) -> Self
    where
        U: ConstructBool<T>,
    {
        Self {
            value: unique_ptr::<ParseResultHolderBase, default_delete<ParseResultHolderBase>>::with_p({
                let p = rt::operator_new(size_of::<U>()) as *mut U;

                <U as ConstructBool<T>>::construct(p, x);
                p
            }
                as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn from_optional<T: Copy>(
        x: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
    ) -> Self
    where
        optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>: rt::Destroy,
        ParseResultHolder<optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>>: ConstructOptional<T>,
        T: NewWithZone<*mut T, (), false, (), (), false>,
    {
        Self {
            value: {
                rt::temp!(t, optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>);
                unique_ptr::<ParseResultHolderBase, default_delete<ParseResultHolderBase>>::with_p({
                    let p = rt::operator_new(size_of::<
                        ParseResultHolder<optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
                    >())
                        as *mut ParseResultHolder<optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>>;

                    <ParseResultHolder<optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>> as ConstructOptional<T>>::construct(p, {
                    optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::construct_move_optional_move(t.p(), x);
                    t.live()
                });
                    p
                }
                    as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new<T: Copy>(x: *mut T) -> Self
    where
        T: rt::Destroy + NewWithZone<*mut T, (), false, (), (), false>,
        ParseResultHolder<T>: Construct<T>,
    {
        Self {
            value: {
                rt::temp!(t, T);
                unique_ptr::<ParseResultHolderBase, default_delete<ParseResultHolderBase>>::with_p({
                    let p = rt::operator_new(size_of::<ParseResultHolder<T>>()) as *mut ParseResultHolder<T>;

                    <ParseResultHolder<T> as Construct<T>>::construct(p, {
                        *t.p() = <T as NewWithZone<*mut T, (), false, (), (), false>>::new(x);
                        t.live()
                    });
                    p
                }
                    as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_3<T: Copy>(x: *mut T) -> Self
    where
        T: rt::Destroy + ConstructMove<*mut T, 0, (), (), (), (), (), (), (), (), (), ()>,
        ParseResultHolder<T>: ConstructAnnotation<T>,
    {
        Self {
            value: {
                rt::temp!(t, T);
                unique_ptr::<ParseResultHolderBase, default_delete<ParseResultHolderBase>>::with_p({
                    let p = rt::operator_new(size_of::<ParseResultHolder<T>>()) as *mut ParseResultHolder<T>;

                    <ParseResultHolder<T> as ConstructAnnotation<T>>::construct(p, {
                        <T as ConstructMove<*mut T, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(
                            t.p(),
                            x,
                        );
                        t.live()
                    });
                    p
                }
                    as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn cast<T: Copy>(this: *mut Self) -> *mut T
    where
        ParseResultHolder<T>: Id,
    {
        ParseResultHolderBase::cast::<T>((*this).value.arrow())
    }

    #[inline]
    pub unsafe fn cast_move_2<T: Copy>(this: *mut Self) -> *mut T
    where
        ParseResultHolder_2<T>: Id_2,
    {
        ParseResultHolderBase::cast_2::<T>((*this).value.arrow())
    }

    #[inline]
    pub unsafe fn cast_move<T: Copy>(this: *mut Self) -> *mut T
    where
        ParseResultHolder<T>: Id,
    {
        ParseResultHolderBase::cast::<T>((*this).value.arrow())
    }

    #[inline]
    pub unsafe fn from_string(x: *mut pair<string, JsonValue>) -> Self {
        Self {
            value: {
                rt::temp!(t, pair<string, JsonValue>);
                unique_ptr::<ParseResultHolderBase, default_delete<ParseResultHolderBase>>::with_p({
                    let p = rt::operator_new(size_of::<ParseResultHolder<pair<string, JsonValue>>>())
                        as *mut ParseResultHolder<pair<string, JsonValue>>;

                    ParseResultHolder::<pair<string, JsonValue>>::construct(p, {
                        *t.p() = pair::<string, JsonValue>::new_move_pair_move_2(x);
                        t.live()
                    });
                    p
                }
                    as *mut ParseResultHolderBase)
            },
        }
    }
}

impl rt::Destroy for ParseResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParseResult) { ParseResult::destroy(this) }
}

pub trait ConstructBool<T>: Sized {
    unsafe fn construct(this: *mut Self, value: T);
}

pub trait ConstructOptional<T>: Sized {
    unsafe fn construct(
        this: *mut Self,
        value: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
    );
}

pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut Self, value: *mut T);
}

pub trait ConstructAnnotation<T>: Sized {
    unsafe fn construct(this: *mut Self, value: *mut T);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchedInput {
    pub begin: *const i8,
    pub end: *const i8,
    pub pos: SourcePosition,
}

impl MatchedInput {
    #[inline]
    pub unsafe fn new(begin: *const i8, end: *const i8, pos: SourcePosition) -> Self { Self { begin, end, pos } }

    #[inline]
    pub unsafe fn to_string(ret: *mut string, this: *const Self) {
        *ret = string::with_first_str((*this).begin, (*this).end, rt::zeroed!(allocator<i8>));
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
    pub unsafe fn destroy(this: *mut Self) {
        vector::<ParseResult, allocator<ParseResult>>::destroy_4(&raw mut (*this).results);
    }

    #[inline]
    pub unsafe fn new(results: *mut vector<ParseResult, allocator<ParseResult>>, matched_input: MatchedInput) -> Self {
        Self { results: vector::<ParseResult, allocator<ParseResult>>::new_move(results), i: 0, matched_input }
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> ParseResult {
        let _cmp: bool = cmp_lt_impl_usize(
            (*this).i,
            vector::<ParseResult, allocator<ParseResult>>::size(&raw const (*this).results),
        );
        rt::check!(_cmp, v8_fatal, c"i_ < results_.size()");
        ParseResult::new_move(vector::<ParseResult, allocator<ParseResult>>::index_mut(&raw mut (*this).results, {
            let v = (*this).i;
            (*this).i = v.wrapping_add(1);
            v
        }))
    }

    #[inline]
    pub unsafe fn next_as_3<T: Copy>(this: *mut Self) -> T
    where
        ParseResultHolder_2<T>: Id_2,
    {
        *ParseResult::cast_move_2::<T>(&mut rt::scoped(Self::next(this)).0)
    }

    #[inline]
    pub unsafe fn next_as<T: Copy>(this: *mut Self) -> T
    where
        ParseResultHolder<T>: Id,
    {
        *ParseResult::cast_move::<T>(&mut rt::scoped(Self::next(this)).0)
    }

    #[inline]
    pub unsafe fn next_as_optional<T: Copy>(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *mut Self,
    ) where
        T: NewWithZone<*mut T, (), false, (), (), false>,
        ParseResultHolder<optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>>: Id,
    {
        optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::construct_move_optional_move(
            ret,
            ParseResult::cast_move::<optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>>(
                &mut rt::scoped(Self::next(this)).0,
            ),
        );
    }

    #[inline]
    pub unsafe fn next_as_2<T: Copy>(ret: *mut T, this: *mut Self)
    where
        T: NewWithZone<*mut T, (), false, (), (), false>,
        ParseResultHolder<T>: Id,
    {
        *ret = {
            <T as NewWithZone<*mut T, (), false, (), (), false>>::new(ParseResult::cast_move::<T>(
                &mut rt::scoped(Self::next(this)).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn next_as_4<T: Copy>(ret: *mut T, this: *mut Self)
    where
        T: ConstructMove<*mut T, 0, (), (), (), (), (), (), (), (), (), ()>,
        ParseResultHolder<T>: Id,
    {
        <T as ConstructMove<*mut T, 0, (), (), (), (), (), (), (), (), (), ()>>::construct_move(
            ret,
            ParseResult::cast_move::<T>(&mut rt::scoped(Self::next(this)).0),
        );
    }

    #[inline]
    pub unsafe fn next_as_string(ret: *mut pair<string, JsonValue>, this: *mut Self) {
        *ret = {
            pair::<string, JsonValue>::new_move_pair_move_2(ParseResult::cast_move::<pair<string, JsonValue>>(
                &mut rt::scoped(Self::next(this)).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn has_next(this: *const Self) -> bool {
        (*this).i < vector::<ParseResult, allocator<ParseResult>>::size(&raw const (*this).results)
    }

    #[inline]
    pub unsafe fn matched_input(this: *const Self) -> *const MatchedInput { &raw const (*this).matched_input }
}

impl rt::Destroy for ParseResultIterator {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParseResultIterator) { ParseResultIterator::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LexerResult {
    pub token_symbols: vector<*mut Symbol, allocator<*mut Symbol>>,
    pub token_contents: vector<MatchedInput, allocator<MatchedInput>>,
}

impl LexerResult {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            token_symbols: vector::<*mut Symbol, allocator<*mut Symbol>>::new(),
            token_contents: vector::<MatchedInput, allocator<MatchedInput>>::new(),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<MatchedInput, allocator<MatchedInput>>::destroy_3(&raw mut (*this).token_contents);
        vector::<*mut Symbol, allocator<*mut Symbol>>::destroy_3(&raw mut (*this).token_symbols);
    }
}

impl rt::Destroy for LexerResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut LexerResult) { LexerResult::destroy(this) }
}

#[inline]
pub unsafe fn default_action(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    if !ParseResultIterator::has_next(child_results) {
        *ret = OptionalParseResult::from_nullopt_t(NULLOPT);
        return;
    }
    *ret = { OptionalParseResult::from_v(&mut rt::scoped(ParseResultIterator::next(child_results)).0) };
}

#[inline]
pub unsafe fn as_singleton_vector_make_bit_field_struct_declaration()
-> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
    AsSingletonVectorClosure::to_fn_make_bit_field_struct_declaration(&AsSingletonVectorClosure { _empty: 0 })
}

#[inline]
pub unsafe fn as_singleton_vector_make_cpp_include_declaration()
-> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
    AsSingletonVectorClosure::to_fn_make_cpp_include_declaration(&AsSingletonVectorClosure { _empty: 0 })
}

#[inline]
pub unsafe fn as_singleton_vector_make_extern_const_declaration()
-> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
    AsSingletonVectorClosure::to_fn_make_extern_const_declaration(&AsSingletonVectorClosure { _empty: 0 })
}

#[inline]
pub unsafe fn as_singleton_vector_make_external_runtime()
-> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
    AsSingletonVectorClosure::to_fn_make_external_runtime(&AsSingletonVectorClosure { _empty: 0 })
}

#[inline]
pub unsafe fn as_singleton_vector_make_intrinsic_declaration()
-> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
    AsSingletonVectorClosure::to_fn_make_intrinsic_declaration(&AsSingletonVectorClosure { _empty: 0 })
}

#[inline]
pub unsafe fn as_singleton_vector_make_namespace_declaration()
-> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
    AsSingletonVectorClosure::to_fn_make_namespace_declaration(&AsSingletonVectorClosure { _empty: 0 })
}

#[inline]
pub unsafe fn as_singleton_vector_make_struct_declaration()
-> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
    AsSingletonVectorClosure::to_fn_make_struct_declaration(&AsSingletonVectorClosure { _empty: 0 })
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AsSingletonVectorClosure {
    pub _empty: u8,
}

impl AsSingletonVectorClosure {
    #[inline]
    pub unsafe fn __invoke_make_intrinsic_declaration(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        Self::call_make_intrinsic_declaration(ret, std::ptr::null::<Self>(), child_results);
    }

    #[inline]
    pub unsafe fn __invoke_make_extern_const_declaration(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        Self::call_make_extern_const_declaration(ret, std::ptr::null::<Self>(), child_results);
    }

    #[inline]
    pub unsafe fn __invoke_make_struct_declaration(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        Self::call_make_struct_declaration(ret, std::ptr::null::<Self>(), child_results);
    }

    #[inline]
    pub unsafe fn __invoke_make_cpp_include_declaration(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        Self::call_make_cpp_include_declaration(ret, std::ptr::null::<Self>(), child_results);
    }

    #[inline]
    pub unsafe fn __invoke_make_bit_field_struct_declaration(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        Self::call_make_bit_field_struct_declaration(ret, std::ptr::null::<Self>(), child_results);
    }

    #[inline]
    pub unsafe fn __invoke_make_external_runtime(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        Self::call_make_external_runtime(ret, std::ptr::null::<Self>(), child_results);
    }

    #[inline]
    pub unsafe fn __invoke_make_namespace_declaration(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        Self::call_make_namespace_declaration(ret, std::ptr::null::<Self>(), child_results);
    }

    #[inline]
    pub unsafe fn to_fn_make_namespace_declaration(
        this: *const Self,
    ) -> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
        Some(Self::__invoke_make_namespace_declaration)
    }

    #[inline]
    pub unsafe fn to_fn_make_cpp_include_declaration(
        this: *const Self,
    ) -> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
        Some(Self::__invoke_make_cpp_include_declaration)
    }

    #[inline]
    pub unsafe fn to_fn_make_bit_field_struct_declaration(
        this: *const Self,
    ) -> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
        Some(Self::__invoke_make_bit_field_struct_declaration)
    }

    #[inline]
    pub unsafe fn to_fn_make_external_runtime(
        this: *const Self,
    ) -> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
        Some(Self::__invoke_make_external_runtime)
    }

    #[inline]
    pub unsafe fn to_fn_make_intrinsic_declaration(
        this: *const Self,
    ) -> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
        Some(Self::__invoke_make_intrinsic_declaration)
    }

    #[inline]
    pub unsafe fn to_fn_make_extern_const_declaration(
        this: *const Self,
    ) -> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
        Some(Self::__invoke_make_extern_const_declaration)
    }

    #[inline]
    pub unsafe fn to_fn_make_struct_declaration(
        this: *const Self,
    ) -> Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)> {
        Some(Self::__invoke_make_struct_declaration)
    }

    #[inline]
    pub unsafe fn call_make_namespace_declaration(
        ret: *mut OptionalParseResult,
        this: *const Self,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, OptionalParseResult);
        make_namespace_declaration(result, child_results);
        let _result = rt::guard(result);
        if !OptionalParseResult::to_bool(result) {
            OptionalParseResult::construct_move_optional_move(ret, result);
            return;
        }
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                    &mut rt::scoped(
                        vector::<*mut Declaration, allocator<*mut Declaration>>::from_initializer_list_ptr(
                            initializer_list::of(&[*ParseResult::cast::<*mut Declaration>(
                                OptionalParseResult::deref_mut(result),
                            )]),
                        ),
                    )
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn call_make_cpp_include_declaration(
        ret: *mut OptionalParseResult,
        this: *const Self,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, OptionalParseResult);
        make_cpp_include_declaration(result, child_results);
        let _result = rt::guard(result);
        if !OptionalParseResult::to_bool(result) {
            OptionalParseResult::construct_move_optional_move(ret, result);
            return;
        }
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                    &mut rt::scoped(
                        vector::<*mut Declaration, allocator<*mut Declaration>>::from_initializer_list_ptr(
                            initializer_list::of(&[*ParseResult::cast::<*mut Declaration>(
                                OptionalParseResult::deref_mut(result),
                            )]),
                        ),
                    )
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn call_make_bit_field_struct_declaration(
        ret: *mut OptionalParseResult,
        this: *const Self,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, OptionalParseResult);
        make_bit_field_struct_declaration(result, child_results);
        let _result = rt::guard(result);
        if !OptionalParseResult::to_bool(result) {
            OptionalParseResult::construct_move_optional_move(ret, result);
            return;
        }
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                    &mut rt::scoped(
                        vector::<*mut Declaration, allocator<*mut Declaration>>::from_initializer_list_ptr(
                            initializer_list::of(&[*ParseResult::cast::<*mut Declaration>(
                                OptionalParseResult::deref_mut(result),
                            )]),
                        ),
                    )
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn call_make_external_runtime(
        ret: *mut OptionalParseResult,
        this: *const Self,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, OptionalParseResult);
        make_external_runtime(result, child_results);
        let _result = rt::guard(result);
        if !OptionalParseResult::to_bool(result) {
            OptionalParseResult::construct_move_optional_move(ret, result);
            return;
        }
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                    &mut rt::scoped(
                        vector::<*mut Declaration, allocator<*mut Declaration>>::from_initializer_list_ptr(
                            initializer_list::of(&[*ParseResult::cast::<*mut Declaration>(
                                OptionalParseResult::deref_mut(result),
                            )]),
                        ),
                    )
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn call_make_intrinsic_declaration(
        ret: *mut OptionalParseResult,
        this: *const Self,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, OptionalParseResult);
        make_intrinsic_declaration(result, child_results);
        let _result = rt::guard(result);
        if !OptionalParseResult::to_bool(result) {
            OptionalParseResult::construct_move_optional_move(ret, result);
            return;
        }
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                    &mut rt::scoped(
                        vector::<*mut Declaration, allocator<*mut Declaration>>::from_initializer_list_ptr(
                            initializer_list::of(&[*ParseResult::cast::<*mut Declaration>(
                                OptionalParseResult::deref_mut(result),
                            )]),
                        ),
                    )
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn call_make_extern_const_declaration(
        ret: *mut OptionalParseResult,
        this: *const Self,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, OptionalParseResult);
        make_extern_const_declaration(result, child_results);
        let _result = rt::guard(result);
        if !OptionalParseResult::to_bool(result) {
            OptionalParseResult::construct_move_optional_move(ret, result);
            return;
        }
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                    &mut rt::scoped(
                        vector::<*mut Declaration, allocator<*mut Declaration>>::from_initializer_list_ptr(
                            initializer_list::of(&[*ParseResult::cast::<*mut Declaration>(
                                OptionalParseResult::deref_mut(result),
                            )]),
                        ),
                    )
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn call_make_struct_declaration(
        ret: *mut OptionalParseResult,
        this: *const Self,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, OptionalParseResult);
        make_struct_declaration(result, child_results);
        let _result = rt::guard(result);
        if !OptionalParseResult::to_bool(result) {
            OptionalParseResult::construct_move_optional_move(ret, result);
            return;
        }
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                    &mut rt::scoped(
                        vector::<*mut Declaration, allocator<*mut Declaration>>::from_initializer_list_ptr(
                            initializer_list::of(&[*ParseResult::cast::<*mut Declaration>(
                                OptionalParseResult::deref_mut(result),
                            )]),
                        ),
                    )
                    .0,
                ))
                .0,
            )
        };
    }
}

/// A rule of the context-free grammar. Each rule can have an action attached to
/// it, which is executed after the parsing is finished.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rule {
    pub left_hand_side: *mut Symbol,
    pub right_hand_side: vector<*mut Symbol, allocator<*mut Symbol>>,
    pub action: Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)>,
}

impl Rule {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            left_hand_side: (*other).left_hand_side,
            right_hand_side: vector::<*mut Symbol, allocator<*mut Symbol>>::new_copy_2(
                &raw const (*other).right_hand_side,
            ),
            action: (*other).action,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut Symbol, allocator<*mut Symbol>>::destroy_3(&raw mut (*this).right_hand_side);
    }
}

rt::forward!(Rule as NewWithZone<*const Rule, (), false, (), (), false>: new(other: *const Self) -> Self = Self::new_copy);
rt::forward!(Rule as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl Rule {
    #[inline]
    pub unsafe fn new(
        right_hand_side: *mut vector<*mut Symbol, allocator<*mut Symbol>>,
        action: Option<unsafe fn(*mut OptionalParseResult, *mut ParseResultIterator)>,
    ) -> Self {
        Self {
            left_hand_side: std::ptr::null_mut::<Symbol>(),
            right_hand_side: vector::<*mut Symbol, allocator<*mut Symbol>>::new_move(right_hand_side),
            action,
        }
    }

    #[inline]
    pub unsafe fn left(this: *const Self) -> *mut Symbol { (*this).left_hand_side }

    #[inline]
    pub unsafe fn right(this: *const Self) -> *const vector<*mut Symbol, allocator<*mut Symbol>> {
        &raw const (*this).right_hand_side
    }

    #[inline]
    pub unsafe fn set_left_hand_side(this: *mut Self, left_hand_side: *mut Symbol) {
        (*this).left_hand_side = left_hand_side;
    }
}

impl rt::Destroy for Rule {
    #[inline(always)]
    unsafe fn destroy(this: *mut Rule) { Rule::destroy(this) }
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
    pub unsafe fn destroy(this: *mut Self) { VectorRule::destroy_6(&raw mut (*this).rules); }
}

rt::forward!(Symbol as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl Symbol {
    #[inline]
    pub unsafe fn new() -> Self { Self { rules: VectorRule::new() } }

    #[inline]
    pub unsafe fn construct(this: *mut Self, rules: initializer_list<Rule>) {
        (*this).rules = VectorRule::new();

        Self::assign(this, rules);
    }

    #[inline]
    pub unsafe fn is_terminal(this: *const Self) -> bool { VectorRule::empty(&raw const (*this).rules) }

    #[inline]
    pub unsafe fn rule(this: *const Self, index: usize) -> *mut Rule {
        (*VectorRule::index(&raw const (*this).rules, index)).get()
    }

    #[inline]
    pub unsafe fn rule_number(this: *const Self) -> usize { VectorRule::size(&raw const (*this).rules) }

    #[inline]
    pub unsafe fn add_rule(this: *mut Self, rule: *const Rule) {
        VectorRule::push_back_move_5(
            &raw mut (*this).rules,
            &mut rt::scoped(make_unique_with_args_4::<*const Rule, Rule>(rule)).0,
        );
        Rule::set_left_hand_side((*VectorRule::back_mut(&raw mut (*this).rules)).arrow(), this);
    }
}

impl rt::Destroy for Symbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut Symbol) { Symbol::destroy(this) }
}

rt::forward!(Symbol as New: new() -> Self = Self::new);
rt::forward!(Symbol as ConstructMove<initializer_list<Rule>, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, rules: initializer_list<Rule>) = Self::construct);

/// Items are the core datastructure of Earley's algorithm.
/// They consist of a (partially) matched rule, a marked position inside of the
/// right-hand side of the rule (traditionally written as a dot) and an input
/// range from {start} to {pos} that matches the symbols of the right-hand side
/// that are left of the mark. In addition, they store a child and a left-sibling
/// pointer to reconstruct the AST in the end.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Item {
    pub rule: *const Rule,
    pub mark: usize,
    pub start: usize,
    pub pos: usize,
    pub prev: *const Item,
    pub child: *const Item,
}

impl Item {
    #[inline]
    pub unsafe fn new(rule: *const Rule, mark: usize, start: usize, pos: usize) -> Self {
        Self { rule, mark, start, pos, prev: std::ptr::null::<Self>(), child: std::ptr::null::<Self>() }
    }

    /// A complete item has the mark at the right end, which means the input range
    /// matches the complete rule.
    #[inline]
    pub unsafe fn is_complete(this: *const Self) -> bool {
        (*this).mark == vector::<*mut Symbol, allocator<*mut Symbol>>::size(Self::right(this))
    }

    /// The symbol right after the mark is expected at {pos} for this item to
    /// advance.
    #[inline]
    pub unsafe fn next_symbol(this: *const Self) -> *mut Symbol {
        *vector::<*mut Symbol, allocator<*mut Symbol>>::index(Self::right(this), (*this).mark)
    }

    /// We successfully parsed next_symbol() between {pos} and {new_pos}.
    /// If next_symbol() was a non-terminal, then {child} is a pointer to a
    /// completed item for this parse.
    /// We create a new item, which moves the mark one forward.
    #[inline]
    pub unsafe fn advance(this: *const Self, new_pos: usize, child: *const Self) -> Self {
        if !child.is_null() {}
        let mut result: Self = Self::new((*this).rule, (*this).mark.wrapping_add(1), (*this).start, new_pos);
        result.prev = this;
        result.child = child;
        result
    }

    #[inline]
    pub unsafe fn get_matched_input(this: *const Self, tokens: *const LexerResult) -> MatchedInput {
        let start: *const MatchedInput =
            vector::<MatchedInput, allocator<MatchedInput>>::index(&raw const (*tokens).token_contents, (*this).start);
        let end: *const MatchedInput = if (*this).start == (*this).pos {
            vector::<MatchedInput, allocator<MatchedInput>>::index(&raw const (*tokens).token_contents, (*this).start)
        } else {
            vector::<MatchedInput, allocator<MatchedInput>>::index(
                &raw const (*tokens).token_contents,
                (*this).pos.wrapping_sub(1),
            )
        };
        let _cmp: bool = cmp_eq_impl_source_id((*start).pos.source, (*end).pos.source);
        rt::check!(_cmp, v8_fatal, c"start.pos.source == end.pos.source");
        let combined = SourcePosition { source: (*start).pos.source, start: (*start).pos.start, end: (*end).pos.end };
        MatchedInput::new((*start).begin, (*end).end, combined)
    }

    /// We exclude {prev} and {child} from equality and hash computations,
    /// because they are just globally unique data associated with an item.
    #[inline]
    pub unsafe fn eq(this: *const Self, other: *const Self) -> bool {
        (*this).rule == (*other).rule
            && (*this).mark == (*other).mark
            && (*this).start == (*other).start
            && (*this).pos == (*other).pos
    }
}

#[inline]
pub unsafe fn hash_value(i: *const Item) -> usize {
    hash_combine_rule((*i).rule, &raw const (*i).mark, &raw const (*i).start, &raw const (*i).pos)
}

impl Item {
    #[inline]
    pub unsafe fn rule(this: *const Self) -> *const Rule { (*this).rule }

    #[inline]
    pub unsafe fn left(this: *const Self) -> *mut Symbol { Rule::left((*this).rule) }

    #[inline]
    pub unsafe fn right(this: *const Self) -> *const vector<*mut Symbol, allocator<*mut Symbol>> {
        Rule::right((*this).rule)
    }

    #[inline]
    pub unsafe fn pos(this: *const Self) -> usize { (*this).pos }

    #[inline]
    pub unsafe fn start(this: *const Self) -> usize { (*this).start }
}

rt::forward!(Item as Eq: eq(this: *const Self, other: *const Self) -> bool = Self::eq);
rt::forward!(*const Item as HashValueWithP: hash_value(i: Self) -> usize = hash_value);

impl Symbol {
    #[inline]
    pub unsafe fn run_action(
        ret: *mut OptionalParseResult,
        this: *mut Self,
        item: *const Item,
        tokens: *const LexerResult,
    ) {
        rt::ok!(Rule::run_action(ret, Item::rule(item), item, tokens));
    }
}

#[inline]
pub unsafe fn parse_tokens(ret: *mut OptionalParseResult, start: *mut Symbol, tokens: *const LexerResult) {
    rt::scoped!(node_hash_set, table = node_hash_set::new());
    let final_item: *const Item = rt::ok!(run_earley_algorithm(start, tokens, &raw mut table));
    rt::ok!(Symbol::run_action(ret, start, final_item, tokens));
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
    pub match_whitespace: Option<unsafe fn(*mut *const i8) -> bool>,
    pub patterns: MapSymbolFn,
    pub keywords: MapSymbolString,
}

impl Lexer {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).match_whitespace = LexerClosure::to_fn(&LexerClosure { _empty: 0 });
        MapSymbolFn::construct(&raw mut (*this).patterns);
        MapSymbolString::construct(&raw mut (*this).keywords);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapSymbolString::destroy_6(&raw mut (*this).keywords);
        MapSymbolFn::destroy_7(&raw mut (*this).patterns);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LexerClosure {
    pub _empty: u8,
}

impl Lexer {
    #[inline]
    pub unsafe fn set_whitespace(this: *mut Self, whitespace: Option<unsafe fn(*mut *const i8) -> bool>) {
        (*this).match_whitespace = whitespace;
    }

    #[inline]
    pub unsafe fn pattern(this: *mut Self, pattern: Option<unsafe fn(*mut *const i8) -> bool>) -> *mut Symbol {
        MapSymbolFn::index_copy_3(&raw mut (*this).patterns, &raw const pattern)
    }

    #[inline]
    pub unsafe fn token(this: *mut Self, keyword: *const string) -> *mut Symbol {
        MapSymbolString::index_copy_string(&raw mut (*this).keywords, keyword)
    }
}

impl LexerClosure {
    #[inline]
    pub unsafe fn __invoke(p1: *mut *const i8) -> bool { Self::call(std::ptr::null::<Self>(), p1) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(*mut *const i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, p1: *mut *const i8) -> bool { false }
}

impl rt::Destroy for Lexer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Lexer) { Lexer::destroy(this) }
}

/// A grammar can have a result, which is the results of the start symbol.
/// Grammar is intended to be subclassed, with Symbol members forming the
/// mutually recursive rules of the grammar.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Grammar {
    pub lexer: Lexer,
    pub generated_symbols: VectorSymbol,
    pub start: *mut Symbol,
}

impl Grammar {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorSymbol::destroy_6(&raw mut (*this).generated_symbols);
        Lexer::destroy(&raw mut (*this).lexer);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, start: *mut Symbol) {
        Lexer::construct(&raw mut (*this).lexer);

        (*this).generated_symbols = VectorSymbol::new();
        (*this).start = start;
    }

    #[inline]
    pub unsafe fn parse(ret: *mut OptionalParseResult, this: *mut Self, input: *const string) {
        rt::local!(tokens, LexerResult);
        rt::ok!(Lexer::run_lexer(tokens, Self::lexer(this), input));
        let _tokens = rt::guard(tokens);
        rt::ok!(parse_tokens(ret, (*this).start, tokens));
    }

    #[inline]
    pub unsafe fn parse_symbol(
        ret: *mut OptionalParseResult,
        this: *mut Self,
        start: *mut Symbol,
        input: *const string,
        origin: SourcePosition,
    ) {
        rt::local!(tokens, LexerResult);
        rt::ok!(Lexer::run_lexer_with_origin(tokens, Self::lexer(this), input, origin));
        let _tokens = rt::guard(tokens);
        rt::ok!(parse_tokens(ret, start, tokens));
    }

    #[inline]
    pub unsafe fn token(this: *mut Self, s: *const string) -> *mut Symbol { Lexer::token(&raw mut (*this).lexer, s) }

    #[inline]
    pub unsafe fn pattern(this: *mut Self, pattern: Option<unsafe fn(*mut *const i8) -> bool>) -> *mut Symbol {
        Lexer::pattern(&raw mut (*this).lexer, pattern)
    }

    #[inline]
    pub unsafe fn set_whitespace(this: *mut Self, ws: Option<unsafe fn(*mut *const i8) -> bool>) {
        Lexer::set_whitespace(&raw mut (*this).lexer, ws);
    }

    /// new_symbol() allocates a fresh symbol and stores it in the current grammar.
    /// This is necessary to define helpers that create new symbols.
    #[inline]
    pub unsafe fn new_symbol(this: *mut Self, rules: initializer_list<Rule>) -> *mut Symbol {
        rt::scoped!(unique_ptr<Symbol, default_delete<Symbol>>, symbol = make_unique_with_args_3::<initializer_list<Rule>, Symbol>(rules));
        let result: *mut Symbol = symbol.get();
        VectorSymbol::push_back_move_5(&raw mut (*this).generated_symbols, &raw mut symbol);
        result
    }

    /// The action MatchInput() produces the input matched by the rule as
    /// result.
    #[inline]
    pub unsafe fn yield_matched_input(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
        *ret = {
            rt::temp!(t, string);
            rt::temp!(t_2, ParseResult);
            OptionalParseResult::from_v({
                *t_2.p() = ParseResult::new::<string>({
                    MatchedInput::to_string(t.p(), ParseResultIterator::matched_input(child_results));
                    t.live()
                });
                t_2.live()
            })
        };
    }

    /// Create a new symbol to parse the given sequence of symbols.
    /// At most one of the symbols can return a result.
    #[inline]
    pub unsafe fn sequence(this: *mut Self, symbols: *mut vector<*mut Symbol, allocator<*mut Symbol>>) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new_move(symbols)).0,
                    Some(default_action),
                )])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn yield_integral_constant_no_value(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(&mut rt::scoped(ParseResult::new_2::<bool, ParseResultHolder_2<bool>>(false)).0)
        };
    }

    #[inline]
    pub unsafe fn yield_integral_constant_value(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(&mut rt::scoped(ParseResult::new_2::<bool, ParseResultHolder_2<bool>>(true)).0)
        };
    }

    #[inline]
    pub unsafe fn yield_integral_constant_decrement(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new_2::<
                    IncrementDecrementOperator,
                    ParseResultHolder_2<IncrementDecrementOperator>,
                >(IncrementDecrementOperator::Decrement))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_integral_constant_increment(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new_2::<
                    IncrementDecrementOperator,
                    ParseResultHolder_2<IncrementDecrementOperator>,
                >(IncrementDecrementOperator::Increment))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_i32(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new_2::<optional<i32>, ParseResultHolder_2<optional<i32>>>(
                    optional::<i32>::new_2(),
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_string_optional(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::from_optional::<string>(
                    &mut rt::scoped(OptionalStringBasicString::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_type_expression_vector_optional(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::from_optional::<
                    vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
                >(&mut rt::scoped(OptionalTypeExpression::new()).0))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_annotation_parameter(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::from_optional::<AnnotationParameter>(
                    &mut rt::scoped(OptionalAnnotationParameter::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_class_body(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new_2::<
                    optional<*mut ClassBody>,
                    ParseResultHolder<optional<*mut ClassBody>>,
                >(optional::<*mut ClassBody>::new_2()))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_expression_optional(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new_2::<
                    optional<*mut Expression>,
                    ParseResultHolder<optional<*mut Expression>>,
                >(optional::<*mut Expression>::new_2()))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_identifier(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new_2::<
                    optional<*mut Identifier>,
                    ParseResultHolder<optional<*mut Identifier>>,
                >(optional::<*mut Identifier>::new_2()))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_implicit_parameters(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::from_optional::<ImplicitParameters>(
                    &mut rt::scoped(OptionalImplicitParameters::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_statement_optional(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new_2::<
                    optional<*mut Statement>,
                    ParseResultHolder<optional<*mut Statement>>,
                >(optional::<*mut Statement>::new_2()))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_type_expression_optional(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new_2::<
                    optional<*mut TypeExpression>,
                    ParseResultHolder<optional<*mut TypeExpression>>,
                >(optional::<*mut TypeExpression>::new_2()))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_string_pair(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<VectorStringPairJsonValue_2>(
                    &mut rt::scoped(VectorStringPairJsonValue_2::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_string_vector(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<string, allocator<string>>>(
                    &mut rt::scoped(vector::<string, allocator<string>>::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_declaration_vector(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<VectorDeclaration>(&mut rt::scoped(VectorDeclaration::new()).0)).0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_annotation(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<Annotation, allocator<Annotation>>>(
                    &mut rt::scoped(vector::<Annotation, allocator<Annotation>>::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_bit_field_declaration(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>(
                    &mut rt::scoped(vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_class_field_expression(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>(
                    &mut rt::scoped(vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_declaration(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                    &mut rt::scoped(vector::<*mut Declaration, allocator<*mut Declaration>>::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_expression_vector(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut Expression, allocator<*mut Expression>>>(
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_generic_parameters(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<GenericParameters>(&mut rt::scoped(GenericParameters::new()).0)).0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_label_and_types_vector(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<LabelAndTypesVector>(&mut rt::scoped(LabelAndTypesVector::new()).0))
                    .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_name_and_expression(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<NameAndExpression, allocator<NameAndExpression>>>(
                    &mut rt::scoped(vector::<NameAndExpression, allocator<NameAndExpression>>::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_name_and_type_expression(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>(
                    &mut rt::scoped(vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_statement_vector(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut Statement, allocator<*mut Statement>>>(
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_struct_field_expression(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<StructFieldExpression, allocator<StructFieldExpression>>>(
                    &mut rt::scoped(vector::<StructFieldExpression, allocator<StructFieldExpression>>::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_try_handler(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut TryHandler, allocator<*mut TryHandler>>>(
                    &mut rt::scoped(vector::<*mut TryHandler, allocator<*mut TryHandler>>::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_type_expression_vector(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>(
                    &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_json_array(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<JsonArray>(&mut rt::scoped(JsonArray::new()).0)).0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_parameter_list(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<ParameterList>(
                    &mut rt::scoped(ParameterList {
                        names: NameVector::new(),
                        types: vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new(),
                        implicit_kind: ImplicitKind::NoImplicit,
                        implicit_kind_pos: SourcePosition::invalid(),
                        implicit_count: 0,
                        has_varargs: false,
                        arguments_variable: string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>)),
                    })
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_i32(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
        let result: optional<i32> = optional::<i32>::from_v(ParseResultIterator::next_as_3::<i32>(child_results));
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new_2::<optional<i32>, ParseResultHolder_2<optional<i32>>>(result)).0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_string_optional(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(
            OptionalStringBasicString,
            result = {
                rt::temp!(t, string);
                OptionalStringBasicString::from_v({
                    ParseResultIterator::next_as_2::<string>(t.p(), child_results);
                    t.live()
                })
            }
        );
        *ret = {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, ParseResult);
            OptionalParseResult::from_v({
                *t_2.p() = ParseResult::from_optional::<string>({
                    OptionalStringBasicString::construct_move_optional_move(t.p(), &raw mut result);
                    t.live()
                });
                t_2.live()
            })
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_string_pair(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(VectorStringPairJsonValue_2);
        ParseResultIterator::next_as_2::<VectorStringPairJsonValue_2>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<VectorStringPairJsonValue_2>(
                    &mut rt::scoped(VectorStringPairJsonValue_2::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_string_vector(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(vector<string, allocator<string>>);
        ParseResultIterator::next_as_2::<vector<string, allocator<string>>>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<string, allocator<string>>>(
                    &mut rt::scoped(vector::<string, allocator<string>>::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_declaration_vector(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(VectorDeclaration);
        ParseResultIterator::next_as_2::<VectorDeclaration>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<VectorDeclaration>(
                    &mut rt::scoped(VectorDeclaration::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_annotation(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
        let mut result = rt::room!(vector<Annotation, allocator<Annotation>>);
        ParseResultIterator::next_as_2::<vector<Annotation, allocator<Annotation>>>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<Annotation, allocator<Annotation>>>(
                    &mut rt::scoped(vector::<Annotation, allocator<Annotation>>::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_bit_field_declaration(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>);
        ParseResultIterator::next_as_2::<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>(
            &raw mut result,
            child_results,
        );
        let _result = rt::guard(&raw mut result);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>(
                    &mut rt::scoped(vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::new_move(
                        &raw mut result,
                    ))
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_class_field_expression(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(vector<ClassFieldExpression, allocator<ClassFieldExpression>>);
        ParseResultIterator::next_as_2::<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>(
            &raw mut result,
            child_results,
        );
        let _result = rt::guard(&raw mut result);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>(
                    &mut rt::scoped(vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::new_move(
                        &raw mut result,
                    ))
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_declaration(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(vector<*mut Declaration, allocator<*mut Declaration>>);
        ParseResultIterator::next_as_2::<vector<*mut Declaration, allocator<*mut Declaration>>>(
            &raw mut result,
            child_results,
        );
        let _result = rt::guard(&raw mut result);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                    &mut rt::scoped(vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(&raw mut result))
                        .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_expression_vector(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(vector<*mut Expression, allocator<*mut Expression>>);
        ParseResultIterator::next_as_2::<vector<*mut Expression, allocator<*mut Expression>>>(
            &raw mut result,
            child_results,
        );
        let _result = rt::guard(&raw mut result);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut Expression, allocator<*mut Expression>>>(
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_generic_parameters(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(GenericParameters);
        ParseResultIterator::next_as_2::<GenericParameters>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<GenericParameters>(
                    &mut rt::scoped(GenericParameters::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_label_and_types_vector(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(LabelAndTypesVector);
        ParseResultIterator::next_as_2::<LabelAndTypesVector>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<LabelAndTypesVector>(
                    &mut rt::scoped(LabelAndTypesVector::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_name_and_expression(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(vector<NameAndExpression, allocator<NameAndExpression>>);
        ParseResultIterator::next_as_2::<vector<NameAndExpression, allocator<NameAndExpression>>>(
            &raw mut result,
            child_results,
        );
        let _result = rt::guard(&raw mut result);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<NameAndExpression, allocator<NameAndExpression>>>(
                    &mut rt::scoped(vector::<NameAndExpression, allocator<NameAndExpression>>::new_move(
                        &raw mut result,
                    ))
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_name_and_type_expression(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>);
        ParseResultIterator::next_as_2::<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>(
            &raw mut result,
            child_results,
        );
        let _result = rt::guard(&raw mut result);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>(
                    &mut rt::scoped(vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::new_move(
                        &raw mut result,
                    ))
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_statement_vector(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(vector<*mut Statement, allocator<*mut Statement>>);
        ParseResultIterator::next_as_2::<vector<*mut Statement, allocator<*mut Statement>>>(
            &raw mut result,
            child_results,
        );
        let _result = rt::guard(&raw mut result);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut Statement, allocator<*mut Statement>>>(
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_struct_field_expression(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(vector<StructFieldExpression, allocator<StructFieldExpression>>);
        ParseResultIterator::next_as_2::<vector<StructFieldExpression, allocator<StructFieldExpression>>>(
            &raw mut result,
            child_results,
        );
        let _result = rt::guard(&raw mut result);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<StructFieldExpression, allocator<StructFieldExpression>>>(
                    &mut rt::scoped(vector::<StructFieldExpression, allocator<StructFieldExpression>>::new_move(
                        &raw mut result,
                    ))
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_try_handler(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(vector<*mut TryHandler, allocator<*mut TryHandler>>);
        ParseResultIterator::next_as_2::<vector<*mut TryHandler, allocator<*mut TryHandler>>>(
            &raw mut result,
            child_results,
        );
        let _result = rt::guard(&raw mut result);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut TryHandler, allocator<*mut TryHandler>>>(
                    &mut rt::scoped(vector::<*mut TryHandler, allocator<*mut TryHandler>>::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_type_expression_vector_optional(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(
            OptionalTypeExpression,
            result = {
                rt::temp!(t, vector<*mut TypeExpression, allocator<*mut TypeExpression>>);
                OptionalTypeExpression::from_v({
                    ParseResultIterator::next_as_2::<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>(
                        t.p(),
                        child_results,
                    );
                    t.live()
                })
            }
        );
        *ret = {
            rt::temp!(t, OptionalTypeExpression);
            rt::temp!(t_2, ParseResult);
            OptionalParseResult::from_v({
                *t_2.p() = ParseResult::from_optional::<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>({
                    OptionalTypeExpression::construct_move_optional_move(t.p(), &raw mut result);
                    t.live()
                });
                t_2.live()
            })
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_type_expression_vector(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(vector<*mut TypeExpression, allocator<*mut TypeExpression>>);
        ParseResultIterator::next_as_2::<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>(
            &raw mut result,
            child_results,
        );
        let _result = rt::guard(&raw mut result);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>(
                    &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(
                        &raw mut result,
                    ))
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_json_array(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
        let mut result = rt::room!(JsonArray);
        ParseResultIterator::next_as_2::<JsonArray>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<JsonArray>(&mut rt::scoped(JsonArray::new_move(&raw mut result)).0))
                    .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_annotation_parameter(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(
            OptionalAnnotationParameter,
            result = {
                rt::temp!(t, AnnotationParameter);
                OptionalAnnotationParameter::from_v({
                    ParseResultIterator::next_as_2::<AnnotationParameter>(t.p(), child_results);
                    t.live()
                })
            }
        );
        *ret = {
            rt::temp!(t, OptionalAnnotationParameter);
            rt::temp!(t_2, ParseResult);
            OptionalParseResult::from_v({
                *t_2.p() = ParseResult::from_optional::<AnnotationParameter>({
                    OptionalAnnotationParameter::construct_move_optional_move(t.p(), &raw mut result);
                    t.live()
                });
                t_2.live()
            })
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_expression_optional(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let result: optional<*mut Expression> =
            optional::<*mut Expression>::from_v(ParseResultIterator::next_as::<*mut Expression>(child_results));
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new_2::<
                    optional<*mut Expression>,
                    ParseResultHolder<optional<*mut Expression>>,
                >(result))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_identifier(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
        let result: optional<*mut Identifier> =
            optional::<*mut Identifier>::from_v(ParseResultIterator::next_as::<*mut Identifier>(child_results));
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new_2::<
                    optional<*mut Identifier>,
                    ParseResultHolder<optional<*mut Identifier>>,
                >(result))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_implicit_parameters(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(
            OptionalImplicitParameters,
            result = {
                rt::temp!(t, ImplicitParameters);
                OptionalImplicitParameters::from_v({
                    ParseResultIterator::next_as_2::<ImplicitParameters>(t.p(), child_results);
                    t.live()
                })
            }
        );
        *ret = {
            rt::temp!(t, OptionalImplicitParameters);
            rt::temp!(t_2, ParseResult);
            OptionalParseResult::from_v({
                *t_2.p() = ParseResult::from_optional::<ImplicitParameters>({
                    OptionalImplicitParameters::construct_move_optional_move(t.p(), &raw mut result);
                    t.live()
                });
                t_2.live()
            })
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_parameter_list(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(ParameterList);
        ParseResultIterator::next_as_2::<ParameterList>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<ParameterList>(
                    &mut rt::scoped(ParameterList::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_statement_optional(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let result: optional<*mut Statement> =
            optional::<*mut Statement>::from_v(ParseResultIterator::next_as::<*mut Statement>(child_results));
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new_2::<
                    optional<*mut Statement>,
                    ParseResultHolder<optional<*mut Statement>>,
                >(result))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_type_expression_optional(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let result: optional<*mut TypeExpression> =
            optional::<*mut TypeExpression>::from_v(ParseResultIterator::next_as::<*mut TypeExpression>(child_results));
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new_2::<
                    optional<*mut TypeExpression>,
                    ParseResultHolder<optional<*mut TypeExpression>>,
                >(result))
                .0,
            )
        };
    }

    /// Try to parse {s} and return the result of type {Result} casted to {T}.
    /// Otherwise, the result is a default-constructed {T}.
    #[inline]
    pub unsafe fn try_or_default_i32(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_i32),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_i32),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_string_optional(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_string_optional),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_string_optional),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_type_expression_vector_optional(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_type_expression_vector_optional),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_type_expression_vector_optional),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_annotation_parameter(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_annotation_parameter),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_annotation_parameter),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_expression_optional(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_expression_optional),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_expression_optional),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_identifier(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_identifier),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_identifier),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_implicit_parameters(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_implicit_parameters),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_implicit_parameters),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_statement_optional(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_statement_optional),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_statement_optional),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_type_expression_optional(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_type_expression_optional),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_type_expression_optional),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_string_pair(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_string_pair),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_string_pair),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_string_vector(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_string_vector),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_string_vector),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_declaration_vector(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_declaration_vector),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_declaration_vector),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_annotation(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_annotation),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_annotation),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_bit_field_declaration(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_bit_field_declaration),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_bit_field_declaration),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_class_field_expression(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_class_field_expression),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_class_field_expression),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_declaration(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_declaration),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_declaration),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_expression_vector(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_expression_vector),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_expression_vector),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_generic_parameters(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_generic_parameters),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_generic_parameters),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_label_and_types_vector(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_label_and_types_vector),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_label_and_types_vector),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_name_and_expression(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_name_and_expression),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_name_and_expression),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_name_and_type_expression(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_name_and_type_expression),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_name_and_type_expression),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_statement_vector(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_statement_vector),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_statement_vector),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_struct_field_expression(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_struct_field_expression),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_struct_field_expression),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_try_handler(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_try_handler),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_try_handler),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_type_expression_vector(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_type_expression_vector),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_type_expression_vector),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_json_array(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_json_array),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_json_array),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn try_or_default_parameter_list(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[s]),
                        ))
                        .0,
                        Some(Self::cast_parse_result_parameter_list),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_default_value_parameter_list),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn make_singleton_vector_string_pair(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x = rt::room!(pair<string, JsonValue>);
        ParseResultIterator::next_as_string(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        rt::scoped!(VectorStringPairJsonValue_2, result = VectorStringPairJsonValue_2::new());
        VectorStringPairJsonValue_2::push_back_string_json_value(&raw mut result, &raw mut x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<VectorStringPairJsonValue_2>(
                    &mut rt::scoped(VectorStringPairJsonValue_2::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_string_basic_string(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x = rt::room!(string);
        ParseResultIterator::next_as_2::<string>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        rt::scoped!(vector<string, allocator<string>>, result = vector::<string, allocator<string>>::new());
        vector::<string, allocator<string>>::push_back_move_5(&raw mut result, &raw mut x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<string, allocator<string>>>(
                    &mut rt::scoped(vector::<string, allocator<string>>::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_declaration_vector(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x = rt::room!(vector<*mut Declaration, allocator<*mut Declaration>>);
        ParseResultIterator::next_as_2::<vector<*mut Declaration, allocator<*mut Declaration>>>(
            &raw mut x,
            child_results,
        );
        let _x = rt::guard(&raw mut x);
        rt::scoped!(VectorDeclaration, result = VectorDeclaration::new());
        VectorDeclaration::push_back_move_5(&raw mut result, &raw mut x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<VectorDeclaration>(
                    &mut rt::scoped(VectorDeclaration::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_annotation(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x = rt::room!(Annotation);
        ParseResultIterator::next_as_4::<Annotation>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        rt::scoped!(vector<Annotation, allocator<Annotation>>, result = vector::<Annotation, allocator<Annotation>>::new());
        vector::<Annotation, allocator<Annotation>>::push_back_move_10(&raw mut result, &raw mut x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<Annotation, allocator<Annotation>>>(
                    &mut rt::scoped(vector::<Annotation, allocator<Annotation>>::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_class_field_expression(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x = rt::room!(ClassFieldExpression);
        ParseResultIterator::next_as_2::<ClassFieldExpression>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        rt::scoped!(vector<ClassFieldExpression, allocator<ClassFieldExpression>>, result = vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::new());
        vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::push_back_move_8(&raw mut result, &raw mut x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>(
                    &mut rt::scoped(vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::new_move(
                        &raw mut result,
                    ))
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_declaration(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let x: *mut Declaration = ParseResultIterator::next_as::<*mut Declaration>(child_results);
        rt::scoped!(
            vector<*mut Declaration, allocator<*mut Declaration>>,
            result = vector::<*mut Declaration, allocator<*mut Declaration>>::new()
        );
        vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_move_7(&raw mut result, x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                    &mut rt::scoped(vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(&raw mut result))
                        .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_expression(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let x: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
        rt::scoped!(
            vector<*mut Expression, allocator<*mut Expression>>,
            result = vector::<*mut Expression, allocator<*mut Expression>>::new()
        );
        vector::<*mut Expression, allocator<*mut Expression>>::push_back_move_7(&raw mut result, x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut Expression, allocator<*mut Expression>>>(
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_generic_parameter(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x: GenericParameter = ParseResultIterator::next_as::<GenericParameter>(child_results);
        rt::scoped!(GenericParameters, result = GenericParameters::new());
        GenericParameters::push_back_move_9(&raw mut result, &raw mut x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<GenericParameters>(
                    &mut rt::scoped(GenericParameters::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_label_and_types(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x = rt::room!(LabelAndTypes);
        ParseResultIterator::next_as_2::<LabelAndTypes>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        rt::scoped!(LabelAndTypesVector, result = LabelAndTypesVector::new());
        LabelAndTypesVector::push_back_move_8(&raw mut result, &raw mut x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<LabelAndTypesVector>(
                    &mut rt::scoped(LabelAndTypesVector::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_name_and_expression(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let x: NameAndExpression = ParseResultIterator::next_as::<NameAndExpression>(child_results);
        rt::scoped!(vector<NameAndExpression, allocator<NameAndExpression>>, result = vector::<NameAndExpression, allocator<NameAndExpression>>::new());
        vector::<NameAndExpression, allocator<NameAndExpression>>::push_back_move_7(&raw mut result, x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<NameAndExpression, allocator<NameAndExpression>>>(
                    &mut rt::scoped(vector::<NameAndExpression, allocator<NameAndExpression>>::new_move(
                        &raw mut result,
                    ))
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_name_and_type_expression(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let x: NameAndTypeExpression = ParseResultIterator::next_as::<NameAndTypeExpression>(child_results);
        rt::scoped!(vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>, result = vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::new());
        vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::push_back_move_7(&raw mut result, x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>(
                    &mut rt::scoped(vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::new_move(
                        &raw mut result,
                    ))
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_statement(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let x: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            result = vector::<*mut Statement, allocator<*mut Statement>>::new()
        );
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move_7(&raw mut result, x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut Statement, allocator<*mut Statement>>>(
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_try_handler(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let x: *mut TryHandler = ParseResultIterator::next_as::<*mut TryHandler>(child_results);
        rt::scoped!(
            vector<*mut TryHandler, allocator<*mut TryHandler>>,
            result = vector::<*mut TryHandler, allocator<*mut TryHandler>>::new()
        );
        vector::<*mut TryHandler, allocator<*mut TryHandler>>::push_back_move_7(&raw mut result, x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut TryHandler, allocator<*mut TryHandler>>>(
                    &mut rt::scoped(vector::<*mut TryHandler, allocator<*mut TryHandler>>::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_type_expression(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let x: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
        rt::scoped!(
            vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
            result = vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new()
        );
        vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::push_back_move_7(&raw mut result, x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>(
                    &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(
                        &raw mut result,
                    ))
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_json_value(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x = rt::room!(JsonValue);
        ParseResultIterator::next_as_2::<JsonValue>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        rt::scoped!(JsonArray, result = JsonArray::new());
        JsonArray::push_back_move_8(&raw mut result, &raw mut x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<JsonArray>(&mut rt::scoped(JsonArray::new_move(&raw mut result)).0))
                    .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_string_pair(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(VectorStringPairJsonValue_2);
        ParseResultIterator::next_as_2::<VectorStringPairJsonValue_2>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x = rt::room!(pair<string, JsonValue>);
        ParseResultIterator::next_as_string(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        VectorStringPairJsonValue_2::push_back_string_json_value(&raw mut l, &raw mut x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<VectorStringPairJsonValue_2>(
                    &mut rt::scoped(VectorStringPairJsonValue_2::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_string_basic_string(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(vector<string, allocator<string>>);
        ParseResultIterator::next_as_2::<vector<string, allocator<string>>>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x = rt::room!(string);
        ParseResultIterator::next_as_2::<string>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        vector::<string, allocator<string>>::push_back_move_5(&raw mut l, &raw mut x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<string, allocator<string>>>(
                    &mut rt::scoped(vector::<string, allocator<string>>::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_declaration_vector(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(VectorDeclaration);
        ParseResultIterator::next_as_2::<VectorDeclaration>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x = rt::room!(vector<*mut Declaration, allocator<*mut Declaration>>);
        ParseResultIterator::next_as_2::<vector<*mut Declaration, allocator<*mut Declaration>>>(
            &raw mut x,
            child_results,
        );
        let _x = rt::guard(&raw mut x);
        VectorDeclaration::push_back_move_5(&raw mut l, &raw mut x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<VectorDeclaration>(
                    &mut rt::scoped(VectorDeclaration::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_annotation(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(vector<Annotation, allocator<Annotation>>);
        ParseResultIterator::next_as_2::<vector<Annotation, allocator<Annotation>>>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x = rt::room!(Annotation);
        ParseResultIterator::next_as_4::<Annotation>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        vector::<Annotation, allocator<Annotation>>::push_back_move_10(&raw mut l, &raw mut x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<Annotation, allocator<Annotation>>>(
                    &mut rt::scoped(vector::<Annotation, allocator<Annotation>>::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_class_field_expression(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(vector<ClassFieldExpression, allocator<ClassFieldExpression>>);
        ParseResultIterator::next_as_2::<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>(
            &raw mut l,
            child_results,
        );
        let _l = rt::guard(&raw mut l);
        let mut x = rt::room!(ClassFieldExpression);
        ParseResultIterator::next_as_2::<ClassFieldExpression>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::push_back_move_8(&raw mut l, &raw mut x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>(
                    &mut rt::scoped(vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::new_move(
                        &raw mut l,
                    ))
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_declaration(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(vector<*mut Declaration, allocator<*mut Declaration>>);
        ParseResultIterator::next_as_2::<vector<*mut Declaration, allocator<*mut Declaration>>>(
            &raw mut l,
            child_results,
        );
        let _l = rt::guard(&raw mut l);
        let x: *mut Declaration = ParseResultIterator::next_as::<*mut Declaration>(child_results);
        vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_move_7(&raw mut l, x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                    &mut rt::scoped(vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_expression(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(vector<*mut Expression, allocator<*mut Expression>>);
        ParseResultIterator::next_as_2::<vector<*mut Expression, allocator<*mut Expression>>>(
            &raw mut l,
            child_results,
        );
        let _l = rt::guard(&raw mut l);
        let x: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
        vector::<*mut Expression, allocator<*mut Expression>>::push_back_move_7(&raw mut l, x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut Expression, allocator<*mut Expression>>>(
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_generic_parameter(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(GenericParameters);
        ParseResultIterator::next_as_2::<GenericParameters>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x: GenericParameter = ParseResultIterator::next_as::<GenericParameter>(child_results);
        GenericParameters::push_back_move_9(&raw mut l, &raw mut x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<GenericParameters>(
                    &mut rt::scoped(GenericParameters::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_label_and_types(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(LabelAndTypesVector);
        ParseResultIterator::next_as_2::<LabelAndTypesVector>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x = rt::room!(LabelAndTypes);
        ParseResultIterator::next_as_2::<LabelAndTypes>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        LabelAndTypesVector::push_back_move_8(&raw mut l, &raw mut x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<LabelAndTypesVector>(
                    &mut rt::scoped(LabelAndTypesVector::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_name_and_expression(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(vector<NameAndExpression, allocator<NameAndExpression>>);
        ParseResultIterator::next_as_2::<vector<NameAndExpression, allocator<NameAndExpression>>>(
            &raw mut l,
            child_results,
        );
        let _l = rt::guard(&raw mut l);
        let x: NameAndExpression = ParseResultIterator::next_as::<NameAndExpression>(child_results);
        vector::<NameAndExpression, allocator<NameAndExpression>>::push_back_move_7(&raw mut l, x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<NameAndExpression, allocator<NameAndExpression>>>(
                    &mut rt::scoped(vector::<NameAndExpression, allocator<NameAndExpression>>::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_name_and_type_expression(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>);
        ParseResultIterator::next_as_2::<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>(
            &raw mut l,
            child_results,
        );
        let _l = rt::guard(&raw mut l);
        let x: NameAndTypeExpression = ParseResultIterator::next_as::<NameAndTypeExpression>(child_results);
        vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::push_back_move_7(&raw mut l, x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>(
                    &mut rt::scoped(vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::new_move(
                        &raw mut l,
                    ))
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_statement(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(vector<*mut Statement, allocator<*mut Statement>>);
        ParseResultIterator::next_as_2::<vector<*mut Statement, allocator<*mut Statement>>>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let x: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move_7(&raw mut l, x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut Statement, allocator<*mut Statement>>>(
                    &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_try_handler(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(vector<*mut TryHandler, allocator<*mut TryHandler>>);
        ParseResultIterator::next_as_2::<vector<*mut TryHandler, allocator<*mut TryHandler>>>(
            &raw mut l,
            child_results,
        );
        let _l = rt::guard(&raw mut l);
        let x: *mut TryHandler = ParseResultIterator::next_as::<*mut TryHandler>(child_results);
        vector::<*mut TryHandler, allocator<*mut TryHandler>>::push_back_move_7(&raw mut l, x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut TryHandler, allocator<*mut TryHandler>>>(
                    &mut rt::scoped(vector::<*mut TryHandler, allocator<*mut TryHandler>>::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_type_expression(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(vector<*mut TypeExpression, allocator<*mut TypeExpression>>);
        ParseResultIterator::next_as_2::<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>(
            &raw mut l,
            child_results,
        );
        let _l = rt::guard(&raw mut l);
        let x: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
        vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::push_back_move_7(&raw mut l, x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>(
                    &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(
                        &raw mut l,
                    ))
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_json_value(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(JsonArray);
        ParseResultIterator::next_as_2::<JsonArray>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x = rt::room!(JsonValue);
        ParseResultIterator::next_as_2::<JsonValue>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        JsonArray::push_back_move_8(&raw mut l, &raw mut x);
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<JsonArray>(&mut rt::scoped(JsonArray::new_move(&raw mut l)).0)).0,
            )
        };
    }

    /// For example, NonemptyList(Token("A"), Token(",")) parses any of
    /// A or A,A or A,A,A and so on.
    #[inline]
    pub unsafe fn nonempty_list_string_pair(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::new_symbol(this, initializer_list::<Rule>::new());
        {
            rt::temp!(t, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_2 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule>::of({
                    *t_6.p() = [
                        Rule::new(
                            {
                                *t.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::of(&[element]),
                                );
                                t.live()
                            },
                            Some(Self::make_singleton_vector_string_pair),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_2 = [
                                                list,
                                                *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                element,
                                            ];
                                            &raw const t_2
                                        }),
                                    );
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_string_pair),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_4 = [list, element];
                                            &raw const t_4
                                        }),
                                    );
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_string_pair),
                            )
                        },
                    ];
                    t_6.live()
                }),
            );
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_string_basic_string(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::new_symbol(this, initializer_list::<Rule>::new());
        {
            rt::temp!(t, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_2 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule>::of({
                    *t_6.p() = [
                        Rule::new(
                            {
                                *t.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::of(&[element]),
                                );
                                t.live()
                            },
                            Some(Self::make_singleton_vector_string_basic_string),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_2 = [
                                                list,
                                                *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                element,
                                            ];
                                            &raw const t_2
                                        }),
                                    );
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_string_basic_string),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_4 = [list, element];
                                            &raw const t_4
                                        }),
                                    );
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_string_basic_string),
                            )
                        },
                    ];
                    t_6.live()
                }),
            );
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_declaration_vector(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::new_symbol(this, initializer_list::<Rule>::new());
        {
            rt::temp!(t, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_2 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule>::of({
                    *t_6.p() = [
                        Rule::new(
                            {
                                *t.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::of(&[element]),
                                );
                                t.live()
                            },
                            Some(Self::make_singleton_vector_declaration_vector),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_2 = [
                                                list,
                                                *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                element,
                                            ];
                                            &raw const t_2
                                        }),
                                    );
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_declaration_vector),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_4 = [list, element];
                                            &raw const t_4
                                        }),
                                    );
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_declaration_vector),
                            )
                        },
                    ];
                    t_6.live()
                }),
            );
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_annotation(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::new_symbol(this, initializer_list::<Rule>::new());
        {
            rt::temp!(t, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_2 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule>::of({
                    *t_6.p() = [
                        Rule::new(
                            {
                                *t.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::of(&[element]),
                                );
                                t.live()
                            },
                            Some(Self::make_singleton_vector_annotation),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_2 = [
                                                list,
                                                *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                element,
                                            ];
                                            &raw const t_2
                                        }),
                                    );
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_annotation),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_4 = [list, element];
                                            &raw const t_4
                                        }),
                                    );
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_annotation),
                            )
                        },
                    ];
                    t_6.live()
                }),
            );
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_class_field_expression(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::new_symbol(this, initializer_list::<Rule>::new());
        {
            rt::temp!(t, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_2 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule>::of({
                    *t_6.p() = [
                        Rule::new(
                            {
                                *t.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::of(&[element]),
                                );
                                t.live()
                            },
                            Some(Self::make_singleton_vector_class_field_expression),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_2 = [
                                                list,
                                                *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                element,
                                            ];
                                            &raw const t_2
                                        }),
                                    );
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_class_field_expression),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_4 = [list, element];
                                            &raw const t_4
                                        }),
                                    );
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_class_field_expression),
                            )
                        },
                    ];
                    t_6.live()
                }),
            );
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_declaration(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::new_symbol(this, initializer_list::<Rule>::new());
        {
            rt::temp!(t, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_2 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule>::of({
                    *t_6.p() = [
                        Rule::new(
                            {
                                *t.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::of(&[element]),
                                );
                                t.live()
                            },
                            Some(Self::make_singleton_vector_declaration),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_2 = [
                                                list,
                                                *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                element,
                                            ];
                                            &raw const t_2
                                        }),
                                    );
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_declaration),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_4 = [list, element];
                                            &raw const t_4
                                        }),
                                    );
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_declaration),
                            )
                        },
                    ];
                    t_6.live()
                }),
            );
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_expression(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::new_symbol(this, initializer_list::<Rule>::new());
        {
            rt::temp!(t, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_2 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule>::of({
                    *t_6.p() = [
                        Rule::new(
                            {
                                *t.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::of(&[element]),
                                );
                                t.live()
                            },
                            Some(Self::make_singleton_vector_expression),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_2 = [
                                                list,
                                                *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                element,
                                            ];
                                            &raw const t_2
                                        }),
                                    );
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_expression),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_4 = [list, element];
                                            &raw const t_4
                                        }),
                                    );
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_expression),
                            )
                        },
                    ];
                    t_6.live()
                }),
            );
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_generic_parameter(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::new_symbol(this, initializer_list::<Rule>::new());
        {
            rt::temp!(t, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_2 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule>::of({
                    *t_6.p() = [
                        Rule::new(
                            {
                                *t.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::of(&[element]),
                                );
                                t.live()
                            },
                            Some(Self::make_singleton_vector_generic_parameter),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_2 = [
                                                list,
                                                *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                element,
                                            ];
                                            &raw const t_2
                                        }),
                                    );
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_generic_parameter),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_4 = [list, element];
                                            &raw const t_4
                                        }),
                                    );
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_generic_parameter),
                            )
                        },
                    ];
                    t_6.live()
                }),
            );
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_label_and_types(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::new_symbol(this, initializer_list::<Rule>::new());
        {
            rt::temp!(t, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_2 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule>::of({
                    *t_6.p() = [
                        Rule::new(
                            {
                                *t.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::of(&[element]),
                                );
                                t.live()
                            },
                            Some(Self::make_singleton_vector_label_and_types),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_2 = [
                                                list,
                                                *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                element,
                                            ];
                                            &raw const t_2
                                        }),
                                    );
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_label_and_types),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_4 = [list, element];
                                            &raw const t_4
                                        }),
                                    );
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_label_and_types),
                            )
                        },
                    ];
                    t_6.live()
                }),
            );
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_name_and_expression(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::new_symbol(this, initializer_list::<Rule>::new());
        {
            rt::temp!(t, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_2 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule>::of({
                    *t_6.p() = [
                        Rule::new(
                            {
                                *t.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::of(&[element]),
                                );
                                t.live()
                            },
                            Some(Self::make_singleton_vector_name_and_expression),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_2 = [
                                                list,
                                                *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                element,
                                            ];
                                            &raw const t_2
                                        }),
                                    );
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_name_and_expression),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_4 = [list, element];
                                            &raw const t_4
                                        }),
                                    );
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_name_and_expression),
                            )
                        },
                    ];
                    t_6.live()
                }),
            );
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_name_and_type_expression(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::new_symbol(this, initializer_list::<Rule>::new());
        {
            rt::temp!(t, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_2 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule>::of({
                    *t_6.p() = [
                        Rule::new(
                            {
                                *t.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::of(&[element]),
                                );
                                t.live()
                            },
                            Some(Self::make_singleton_vector_name_and_type_expression),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_2 = [
                                                list,
                                                *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                element,
                                            ];
                                            &raw const t_2
                                        }),
                                    );
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_name_and_type_expression),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_4 = [list, element];
                                            &raw const t_4
                                        }),
                                    );
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_name_and_type_expression),
                            )
                        },
                    ];
                    t_6.live()
                }),
            );
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_statement(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::new_symbol(this, initializer_list::<Rule>::new());
        {
            rt::temp!(t, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_2 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule>::of({
                    *t_6.p() = [
                        Rule::new(
                            {
                                *t.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::of(&[element]),
                                );
                                t.live()
                            },
                            Some(Self::make_singleton_vector_statement),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_2 = [
                                                list,
                                                *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                element,
                                            ];
                                            &raw const t_2
                                        }),
                                    );
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_statement),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_4 = [list, element];
                                            &raw const t_4
                                        }),
                                    );
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_statement),
                            )
                        },
                    ];
                    t_6.live()
                }),
            );
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_try_handler(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::new_symbol(this, initializer_list::<Rule>::new());
        {
            rt::temp!(t, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_2 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule>::of({
                    *t_6.p() = [
                        Rule::new(
                            {
                                *t.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::of(&[element]),
                                );
                                t.live()
                            },
                            Some(Self::make_singleton_vector_try_handler),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_2 = [
                                                list,
                                                *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                element,
                                            ];
                                            &raw const t_2
                                        }),
                                    );
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_try_handler),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_4 = [list, element];
                                            &raw const t_4
                                        }),
                                    );
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_try_handler),
                            )
                        },
                    ];
                    t_6.live()
                }),
            );
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_type_expression(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::new_symbol(this, initializer_list::<Rule>::new());
        {
            rt::temp!(t, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_2 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule>::of({
                    *t_6.p() = [
                        Rule::new(
                            {
                                *t.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::of(&[element]),
                                );
                                t.live()
                            },
                            Some(Self::make_singleton_vector_type_expression),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_2 = [
                                                list,
                                                *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                element,
                                            ];
                                            &raw const t_2
                                        }),
                                    );
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_type_expression),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_4 = [list, element];
                                            &raw const t_4
                                        }),
                                    );
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_type_expression),
                            )
                        },
                    ];
                    t_6.live()
                }),
            );
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_json_value(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::new_symbol(this, initializer_list::<Rule>::new());
        {
            rt::temp!(t, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_2 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule>::of({
                    *t_6.p() = [
                        Rule::new(
                            {
                                *t.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::of(&[element]),
                                );
                                t.live()
                            },
                            Some(Self::make_singleton_vector_json_value),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_2 = [
                                                list,
                                                *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                element,
                                            ];
                                            &raw const t_2
                                        }),
                                    );
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_json_value),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_4 = [list, element];
                                            &raw const t_4
                                        }),
                                    );
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_json_value),
                            )
                        },
                    ];
                    t_6.live()
                }),
            );
        }
        list
    }

    #[inline]
    pub unsafe fn list<T: Copy>(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol
    where
        Self: TryOrDefault<vector<T, allocator<T>>> + NonemptyList<T>,
    {
        <Self as TryOrDefault<vector<T, allocator<T>>>>::try_or_default(
            this,
            <Self as NonemptyList<T>>::nonempty_list(this, element, separator),
        )
    }

    #[inline]
    pub unsafe fn optional<T: Copy, T_2: Copy>(this: *mut Self, x: *mut Symbol) -> *mut Symbol
    where
        Self: TryOrDefault_2<T, T_2>,
    {
        <Self as TryOrDefault_2<T, T_2>>::try_or_default(this, x)
    }

    #[inline]
    pub unsafe fn check_if(this: *mut Self, x: *mut Symbol) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[x]),
                        ))
                        .0,
                        Some(Self::yield_integral_constant_value),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(Self::yield_integral_constant_no_value),
                    ),
                ])
                .0,
            ),
        )
    }

    #[inline]
    pub unsafe fn lexer(this: *mut Self) -> *mut Lexer { &raw mut (*this).lexer }
}

impl rt::Destroy for Grammar {
    #[inline(always)]
    unsafe fn destroy(this: *mut Grammar) { Grammar::destroy(this) }
}

rt::forward!(Grammar as TryOrDefault_2<optional<i32>, i32>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_i32);
rt::forward!(Grammar as TryOrDefault_2<OptionalStringBasicString, string>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_string_optional);
rt::forward!(Grammar as TryOrDefault_2<OptionalTypeExpression, vector<*mut TypeExpression, allocator<*mut TypeExpression>>>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_type_expression_vector_optional);
rt::forward!(Grammar as TryOrDefault_2<OptionalAnnotationParameter, AnnotationParameter>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_annotation_parameter);
rt::forward!(Grammar as TryOrDefault_2<optional<*mut Expression>, *mut Expression>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_expression_optional);
rt::forward!(Grammar as TryOrDefault_2<optional<*mut Identifier>, *mut Identifier>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_identifier);
rt::forward!(Grammar as TryOrDefault_2<OptionalImplicitParameters, ImplicitParameters>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_implicit_parameters);
rt::forward!(Grammar as TryOrDefault_2<optional<*mut Statement>, *mut Statement>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_statement_optional);
rt::forward!(Grammar as TryOrDefault_2<optional<*mut TypeExpression>, *mut TypeExpression>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_type_expression_optional);
rt::forward!(Grammar as TryOrDefault<VectorStringPairJsonValue_2>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_string_pair);
rt::forward!(Grammar as TryOrDefault<vector<string, allocator<string>>>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_string_vector);
rt::forward!(Grammar as TryOrDefault<VectorDeclaration>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_declaration_vector);
rt::forward!(Grammar as TryOrDefault<vector<Annotation, allocator<Annotation>>>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_annotation);
rt::forward!(Grammar as TryOrDefault<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_bit_field_declaration);
rt::forward!(Grammar as TryOrDefault<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_class_field_expression);
rt::forward!(Grammar as TryOrDefault<vector<*mut Declaration, allocator<*mut Declaration>>>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_declaration);
rt::forward!(Grammar as TryOrDefault<vector<*mut Expression, allocator<*mut Expression>>>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_expression_vector);
rt::forward!(Grammar as TryOrDefault<GenericParameters>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_generic_parameters);
rt::forward!(Grammar as TryOrDefault<vector<NameAndExpression, allocator<NameAndExpression>>>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_name_and_expression);
rt::forward!(Grammar as TryOrDefault<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_name_and_type_expression);
rt::forward!(Grammar as TryOrDefault<vector<*mut Statement, allocator<*mut Statement>>>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_statement_vector);
rt::forward!(Grammar as TryOrDefault<vector<StructFieldExpression, allocator<StructFieldExpression>>>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_struct_field_expression);
rt::forward!(Grammar as TryOrDefault<vector<*mut TryHandler, allocator<*mut TryHandler>>>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_try_handler);
rt::forward!(Grammar as TryOrDefault<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_type_expression_vector);
rt::forward!(Grammar as TryOrDefault<JsonArray>: try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol = Self::try_or_default_json_array);
rt::forward!(Grammar as NonemptyList<pair<string, JsonValue>>: nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol = Self::nonempty_list_string_pair);
rt::forward!(Grammar as NonemptyList<string>: nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol = Self::nonempty_list_string_basic_string);
rt::forward!(Grammar as NonemptyList<vector<*mut Declaration, allocator<*mut Declaration>>>: nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol = Self::nonempty_list_declaration_vector);
rt::forward!(Grammar as NonemptyList<Annotation>: nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol = Self::nonempty_list_annotation);
rt::forward!(Grammar as NonemptyList<ClassFieldExpression>: nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol = Self::nonempty_list_class_field_expression);
rt::forward!(Grammar as NonemptyList<*mut Declaration>: nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol = Self::nonempty_list_declaration);
rt::forward!(Grammar as NonemptyList<*mut Expression>: nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol = Self::nonempty_list_expression);
rt::forward!(Grammar as NonemptyList<GenericParameter>: nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol = Self::nonempty_list_generic_parameter);
rt::forward!(Grammar as NonemptyList<NameAndExpression>: nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol = Self::nonempty_list_name_and_expression);
rt::forward!(Grammar as NonemptyList<NameAndTypeExpression>: nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol = Self::nonempty_list_name_and_type_expression);
rt::forward!(Grammar as NonemptyList<*mut TryHandler>: nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol = Self::nonempty_list_try_handler);
rt::forward!(Grammar as NonemptyList<*mut TypeExpression>: nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol = Self::nonempty_list_type_expression);
rt::forward!(Grammar as NonemptyList<JsonValue>: nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol = Self::nonempty_list_json_value);

pub trait TryOrDefault<T>: Sized {
    unsafe fn try_or_default(this: *mut Grammar, s: *mut Symbol) -> *mut Symbol;
}

pub trait NonemptyList<T>: Sized {
    unsafe fn nonempty_list(this: *mut Grammar, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol;
}

pub trait TryOrDefault_2<T, Result_>: Sized {
    unsafe fn try_or_default(this: *mut Grammar, s: *mut Symbol) -> *mut Symbol;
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
    pub unsafe fn advance(this: *mut Self, mut from: *const i8, to: *const i8) {
        (*this).previous = (*this).current;
        (*this).current.offset = (*this).current.offset.wrapping_add(distance::<*const i8>(from, to) as i32);
        while from != to {
            if *from as u8 == b'\n' {
                (*this).current.line = (*this).current.line.wrapping_add(1);
                (*this).current.column = 0;
            } else {
                (*this).current.column = (*this).current.column.wrapping_add(1);
            }
            from = from.add(1);
        }
    }

    #[inline]
    pub unsafe fn to_source_position(this: *mut Self) -> SourcePosition {
        SourcePosition { source: (*this).source, start: (*this).previous, end: (*this).current }
    }
}

impl Rule {
    pub unsafe fn run_action(
        ret: *mut OptionalParseResult,
        this: *const Self,
        completed_item: *const Item,
        tokens: *const LexerResult,
    ) {
        rt::scoped!(vector<ParseResult, allocator<ParseResult>>, results = vector::<ParseResult, allocator<ParseResult>>::new());
        {
            rt::local!(range, vector<*const Item, allocator<*const Item>>);
            Item::children(range, completed_item);
            let _range = rt::guard(range);
            for child in rt::values(
                vector::<*const Item, allocator<*const Item>>::begin_mut(range).__i,
                vector::<*const Item, allocator<*const Item>>::end_mut(range).__i,
            ) {
                if child.is_null() {
                    continue;
                }
                let mut child_result = rt::room!(OptionalParseResult);
                rt::ok!(Symbol::run_action(&raw mut child_result, Item::left(child), child, tokens));
                let _child_result = rt::guard(&raw mut child_result);
                if OptionalParseResult::to_bool(&raw const child_result) {
                    vector::<ParseResult, allocator<ParseResult>>::push_back_move_8(
                        &raw mut results,
                        OptionalParseResult::deref_mut(&raw mut child_result),
                    );
                }
            }
        }
        let mut matched_input: MatchedInput = Item::get_matched_input(completed_item, tokens);
        rt::local!(pos_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
            pos_scope,
            &raw mut matched_input.pos,
        );
        let _pos_scope = rt::guard(pos_scope);
        rt::scoped!(
            ParseResultIterator,
            iterator = ParseResultIterator::new(
                &mut rt::scoped(vector::<ParseResult, allocator<ParseResult>>::new_move(&raw mut results)).0,
                matched_input
            )
        );
        rt::ok!(rt::known((*this).action)(ret, &raw mut iterator));
        let _result = rt::guard(ret);
        // Make sure the parse action consumed all the child results.
        check!(!ParseResultIterator::has_next(&raw const iterator), c"!iterator.HasNext()");
        core::mem::forget(_result);
    }
}

impl Symbol {
    pub unsafe fn assign(this: *mut Self, rules: initializer_list<Rule>) -> *mut Self {
        VectorRule::clear_4(&raw mut (*this).rules);
        for rule in rt::each(rules.begin(), rules.end()) {
            Self::add_rule(this, rule);
        }
        this
    }
}

impl Item {
    /// Collect the items representing the AST children of this completed item.
    pub unsafe fn children(ret: *mut vector<*const Self, allocator<*const Self>>, this: *const Self) {
        *ret = vector::<*const Self, allocator<*const Self>>::new();
        let _children = rt::guard(ret);
        let mut current = this;
        while !(*current).prev.is_null() {
            vector::<*const Self, allocator<*const Self>>::push_back_copy_5(ret, (*current).child);
            current = (*current).prev;
        }
        // The above loop collects the child nodes in reversed order.
        reverse_ptr_ptr___wrap_iter::<Self>(
            vector::<*const Self, allocator<*const Self>>::begin_mut(ret),
            vector::<*const Self, allocator<*const Self>>::end_mut(ret),
        );
        core::mem::forget(_children);
    }

    /// The matched input separated according to the next branching AST level.
    pub unsafe fn split_by_children(ret: *mut string, this: *const Self, tokens: *const LexerResult) {
        if vector::<*mut Symbol, allocator<*mut Symbol>>::size(Self::right(this)) == 1 {
            let child: *const Self = {
                rt::temp!(t, vector<*const Self, allocator<*const Self>>);
                *vector::<*const Self, allocator<*const Self>>::index_mut(
                    {
                        Self::children(t.p(), this);
                        t.live()
                    },
                    0,
                )
            };
            if !child.is_null() {
                Self::split_by_children(ret, child, tokens);
                return;
            }
        }
        rt::local!(s, stringstream);
        stringstream::construct(s);
        let _s = rt::guard(s);
        let mut first = true;
        {
            rt::local!(range, vector<*const Self, allocator<*const Self>>);
            Self::children(range, this);
            let _range = rt::guard(range);
            for item in rt::values(
                vector::<*const Self, allocator<*const Self>>::begin_mut(range).__i,
                vector::<*const Self, allocator<*const Self>>::end_mut(range).__i,
            ) {
                if item.is_null() {
                    continue;
                }
                if !first {
                    print_str((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, c"  ".as_ptr());
                }
                {
                    let mut t = rt::room!(MatchedInput);
                    rt::temp!(t_2, string);
                    print_string((s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream, {
                        MatchedInput::to_string(t_2.p(), {
                            t = Self::get_matched_input(item, tokens);
                            &raw const t
                        });
                        t_2.live()
                    });
                }
                first = false;
            }
        }
        stringstream::str(ret, s);
    }

    /// Check if {other} results in the same AST as this Item.
    pub unsafe fn check_ambiguity(this: *const Self, other: *const Self, tokens: *const LexerResult) {
        if (*this).child != (*other).child {
            rt::local!(s, stringstream);
            stringstream::construct(s);
            let _s = rt::guard(s);
            {
                let mut t = rt::room!(MatchedInput);
                rt::temp!(t_4, string);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                        c"Ambiguous grammer rules for \"".as_ptr(),
                                    ),
                                    {
                                        MatchedInput::to_string(t_4.p(), {
                                            t = Self::get_matched_input((*this).child, tokens);
                                            &raw const t
                                        });
                                        t_4.live()
                                    },
                                ),
                                c"\":\n   ".as_ptr(),
                            ),
                            {
                                Self::split_by_children(t_2.p(), (*this).child, tokens);
                                t_2.live()
                            },
                        ),
                        c"\nvs\n   ".as_ptr(),
                    ),
                    {
                        Self::split_by_children(t_3.p(), (*other).child, tokens);
                        t_3.live()
                    },
                );
            }
            {
                rt::temp!(t, string);
                {
                    report_error::<*mut string, string>({
                        stringstream::str(t.p(), s);
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        if (*this).prev != (*other).prev {
            rt::local!(s, stringstream);
            stringstream::construct(s);
            let _s = rt::guard(s);
            {
                let mut t = rt::room!(MatchedInput);
                rt::temp!(t_2, string);
                rt::temp!(t_3, string);
                rt::temp!(t_4, string);
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(
                                            (s as *mut u8).add(offset_of!(stringstream, vptr_16)) as *mut ostream,
                                            c"Ambiguous grammer rules for \"".as_ptr(),
                                        ),
                                        {
                                            MatchedInput::to_string(t_2.p(), {
                                                t = Self::get_matched_input(this, tokens);
                                                &raw const t
                                            });
                                            t_2.live()
                                        },
                                    ),
                                    c"\":\n   ".as_ptr(),
                                ),
                                {
                                    Self::split_by_children(t_3.p(), this, tokens);
                                    t_3.live()
                                },
                            ),
                            c"  ...\nvs\n   ".as_ptr(),
                        ),
                        {
                            Self::split_by_children(t_4.p(), other, tokens);
                            t_4.live()
                        },
                    ),
                    c"  ...".as_ptr(),
                );
            }
            {
                rt::temp!(t, string);
                {
                    report_error::<*mut string, string>({
                        stringstream::str(t.p(), s);
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
    }
}

impl Lexer {
    pub unsafe fn run_lexer(ret: *mut LexerResult, this: *mut Self, input: *const string) {
        let zero = LineAndColumn { offset: 0, line: 0, column: 0 };
        rt::ok!(Self::run_lexer_with_origin(
            ret,
            this,
            input,
            SourcePosition {
                source: *ContextualVariable::<CurrentSourceFile, SourceId>::get(),
                start: zero,
                end: zero
            }
        ));
    }

    pub unsafe fn run_lexer_with_origin(
        ret: *mut LexerResult,
        this: *mut Self,
        input: *const string,
        origin: SourcePosition,
    ) {
        *ret = LexerResult::new();
        let _result = rt::guard(ret);
        let begin: *const i8 = string::c_str(input);
        let end = begin.add(string::size(input));
        let mut pos = begin;
        let mut token_start = pos;
        let mut line_column_tracker =
            LineAndColumnTracker { source: origin.source, previous: origin.start, current: origin.start };
        rt::known((*this).match_whitespace)(&raw mut pos);
        LineAndColumnTracker::advance(&raw mut line_column_tracker, token_start, pos);
        while pos != end {
            token_start = pos;
            let symbol: *mut Symbol = Self::match_token(this, &raw mut pos, end);
            let token_end = pos;
            LineAndColumnTracker::advance(&raw mut line_column_tracker, token_start, token_end);
            if symbol.is_null() {
                rt::local!(pos_scope, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
                ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                    pos_scope,
                    &mut LineAndColumnTracker::to_source_position(&raw mut line_column_tracker),
                );
                let _pos_scope = rt::guard(pos_scope);
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, string);
                    {
                        report_error::<*mut string, string>({
                            add_str(t_3.p(), c"Lexer Error: unknown token ".as_ptr(), {
                                string_literal_quote(t_2.p(), {
                                    *t.p() = string::with_first_str(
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
            vector::<*mut Symbol, allocator<*mut Symbol>>::push_back_copy_5(&raw mut (*ret).token_symbols, symbol);
            vector::<MatchedInput, allocator<MatchedInput>>::push_back_move_9(
                &raw mut (*ret).token_contents,
                &mut MatchedInput::new(
                    token_start,
                    pos,
                    LineAndColumnTracker::to_source_position(&raw mut line_column_tracker),
                ),
            );
            rt::known((*this).match_whitespace)(&raw mut pos);
            LineAndColumnTracker::advance(&raw mut line_column_tracker, token_end, pos);
        }
        // Add an additional token position to simplify corner cases.
        LineAndColumnTracker::advance(&raw mut line_column_tracker, token_start, pos);
        vector::<MatchedInput, allocator<MatchedInput>>::push_back_move_9(
            &raw mut (*ret).token_contents,
            &mut MatchedInput::new(pos, pos, LineAndColumnTracker::to_source_position(&raw mut line_column_tracker)),
        );
        core::mem::forget(_result);
    }

    pub unsafe fn match_token(this: *mut Self, pos: *mut *const i8, end: *const i8) -> *mut Symbol {
        let token_start = *pos;
        let mut symbol: *mut Symbol = std::ptr::null_mut::<Symbol>();
        // Find longest matching pattern.
        let mut begin: __map_iterator<TreeIteratorSymbol> = MapSymbolFn::begin_mut(&raw mut (*this).patterns);
        let end_2: __map_iterator<TreeIteratorSymbol> = MapSymbolFn::end_mut(&raw mut (*this).patterns);
        while ne::<Option<unsafe fn(*mut *const i8) -> bool>, Symbol, TreeNodeSymbolFn>(begin, end_2) {
            let pair: *mut pair<Option<unsafe fn(*mut *const i8) -> bool>, Symbol> =
                __map_iterator::<TreeIteratorSymbol>::deref(&raw const begin);
            let mut token_end = token_start;
            let match_pattern = (*pair).first;
            if rt::known(match_pattern)(&raw mut token_end) && token_end > *pos {
                *pos = token_end;
                symbol = &raw mut (*pair).second;
            }
            __map_iterator::<TreeIteratorSymbol>::inc(&raw mut begin);
        }
        let pattern_size = rt::ptr_diff(*pos, token_start) as usize;
        // Now check for keywords. Prefer keywords over patterns unless the pattern is
        // longer. Iterate from the end to ensure that if one keyword is a prefix of
        // another, we first try to match the longer one.
        let range: iterator_range<reverse_iterator<MapIteratorSymbol>> =
            reversed::<*mut MapSymbolString, reverse_iterator<MapIteratorSymbol>, MapSymbolString>(
                &raw mut (*this).keywords,
            );
        let mut begin_2: reverse_iterator<MapIteratorSymbol> = range.begin();
        let end_3: reverse_iterator<MapIteratorSymbol> = range.end();
        while iterator::ne(begin_2, end_3) {
            'next: {
                let parts: *mut pair<string, Symbol> = begin_2.deref_2::<*mut pair<string, Symbol>>();
                let keyword = &raw const (*parts).first;
                let keyword_symbol = &raw mut (*parts).second;
                if (rt::ptr_diff(end, token_start) as usize) < string::size(keyword) {
                    break 'next;
                }
                if string::size(keyword) >= pattern_size
                    && eq(
                        keyword,
                        &rt::scoped(string::with_first_str(
                            token_start,
                            token_start.add(string::size(keyword)),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    )
                {
                    *pos = token_start.add(string::size(keyword));
                    return keyword_symbol;
                }
            }
            reverse_iterator::<MapIteratorSymbol>::inc_2(&raw mut begin_2);
        }
        if pattern_size > 0 {
            return symbol;
        }
        std::ptr::null_mut::<Symbol>()
    }
}

/// This is an implementation of Earley's parsing algorithm
/// (https://en.wikipedia.org/wiki/Earley_parser).
pub unsafe fn run_earley_algorithm(
    start: *mut Symbol,
    tokens: *const LexerResult,
    processed: *mut node_hash_set,
) -> *const Item {
    // Worklist for items at the current position.
    rt::scoped!(vector<Item, allocator<Item>>, worklist = vector::<Item, allocator<Item>>::new());
    // Worklist for items at the next position.
    rt::scoped!(vector<Item, allocator<Item>>, future_items = vector::<Item, allocator<Item>>::new());
    rt::local!(source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
    ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
        source_position,
        &mut SourcePosition {
            source: *ContextualVariable::<CurrentSourceFile, SourceId>::get(),
            start: LineAndColumn::invalid(),
            end: LineAndColumn::invalid(),
        },
    );
    let _source_position = rt::guard(source_position);
    let _completed_items = rt::scoped(vector::<*const Item, allocator<*const Item>>::new());
    rt::scoped!(node_hash_map, waiting = node_hash_map::new());
    rt::scoped!(
        vector<*const Item, allocator<*const Item>>,
        debug_trace = vector::<*const Item, allocator<*const Item>>::new()
    );
    // Start with one top_level symbol mapping to the start symbol of the grammar.
    // This simplifies things because the start symbol might have several
    // rules.
    rt::scoped!(Symbol, top_level = Symbol::new());
    Symbol::add_rule(
        &raw mut top_level,
        &rt::scoped(Rule::new(
            &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                initializer_list::of(&[start]),
            ))
            .0,
            Some(default_action),
        ))
        .0,
    );
    vector::<Item, allocator<Item>>::push_back_move_9(
        &raw mut worklist,
        &mut Item::new(Symbol::rule(&raw const top_level, 0), 0, 0, 0),
    );
    let input_length: usize = vector::<*mut Symbol, allocator<*mut Symbol>>::size(&raw const (*tokens).token_symbols);
    let mut pos: usize = 0;
    while pos <= input_length {
        while !vector::<Item, allocator<Item>>::empty(&raw const worklist) {
            let insert_result: PairRawHashSetIteratorBool_18 = RawHashSetHash::<NodeHashSetPolicy, hash<Item>>::insert(
                processed as *mut RawHashSetHash<NodeHashSetPolicy, hash<Item>>,
                vector::<Item, allocator<Item>>::back_mut(&raw mut worklist),
            );
            let item: *const Item = RawHashSetIteratorHash::<NodeHashSetPolicy, hash<Item>, *mut Item>::deref(
                &raw const insert_result.first,
            );
            let last_token =
                *vector::<MatchedInput, allocator<MatchedInput>>::index(&raw const (*tokens).token_contents, pos);
            *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get() = last_token.pos;
            let is_new = insert_result.second;
            if !is_new {
                rt::ok!(Item::check_ambiguity(
                    item,
                    vector::<Item, allocator<Item>>::back_mut(&raw mut worklist),
                    tokens
                ));
            }
            vector::<Item, allocator<Item>>::pop_back(&raw mut worklist);
            if !is_new {
                continue;
            }
            vector::<*const Item, allocator<*const Item>>::push_back_move_7(&raw mut debug_trace, item);
            if Item::is_complete(item) {
                // 'Complete' phase: Advance all items that were waiting to match this
                // symbol next.
                let range: *mut SetItem = raw_hash_map::<RawHashSetUsize>::index_usize(
                    &raw mut waiting.base,
                    &mut pair::<usize, *mut Symbol>::with_u1(Item::start(item), Item::left(item)),
                );
                let mut begin: __tree_const_iterator<*const Item, *mut __tree_node<*const Item, *const Item>> =
                    SetItem::begin_mut(range);
                let end: __tree_const_iterator<*const Item, *mut __tree_node<*const Item, *const Item>> =
                    SetItem::end_mut(range);
                while ne_tree_const_iterator::<*const Item, __tree_node<*const Item, *const Item>>(begin, end) {
                    let parent =
                        *__tree_const_iterator::<*const Item, *mut __tree_node<*const Item, *const Item>>::deref::<
                            *const Item,
                        >(&raw const begin);
                    vector::<Item, allocator<Item>>::push_back_move_9(
                        &raw mut worklist,
                        &mut Item::advance(parent, pos, item),
                    );
                    __tree_const_iterator::<*const Item, *mut __tree_node<*const Item, *const Item>>::inc(
                        &raw mut begin,
                    );
                }
            } else {
                let next: *mut Symbol = Item::next_symbol(item);
                // 'Scan' phase: Check if {next} is the next symbol in the input (this
                // is never the case if {next} is a non-terminal).
                if pos < vector::<*mut Symbol, allocator<*mut Symbol>>::size(&raw const (*tokens).token_symbols)
                    && *vector::<*mut Symbol, allocator<*mut Symbol>>::index(&raw const (*tokens).token_symbols, pos)
                        == next
                {
                    vector::<Item, allocator<Item>>::push_back_move_9(
                        &raw mut future_items,
                        &mut Item::advance(item, pos.wrapping_add(1), std::ptr::null::<Item>()),
                    );
                }
                // 'Predict' phase: Add items for every rule of the non-terminal.
                if !Symbol::is_terminal(next) {
                    // Remember that this item is waiting for completion with {next}.
                    SetItem::insert(
                        raw_hash_map::<RawHashSetUsize>::index_usize(
                            &raw mut waiting.base,
                            &mut pair::<usize, *mut Symbol>::with_u1(pos, next),
                        ),
                        &mut { item },
                    );
                }
                let mut i: usize = 0;
                while i < Symbol::rule_number(next) {
                    let rule: *mut Rule = Symbol::rule(next, i);
                    let already_completed: RawHashSetIteratorHash<NodeHashSetPolicy, hash<Item>, *mut Item> =
                        RawHashSetHash::<NodeHashSetPolicy, hash<Item>>::find(
                            processed as *mut RawHashSetHash<NodeHashSetPolicy, hash<Item>>,
                            &Item::new(
                                rule,
                                vector::<*mut Symbol, allocator<*mut Symbol>>::size(Rule::right(rule)),
                                pos,
                                pos,
                            ),
                        );
                    // As discussed in section 3 of
                    //    Aycock, John, and R. Nigel Horspool. "Practical earley
                    //    parsing." The Computer Journal 45.6 (2002): 620-630.
                    // Earley parsing has the following problem with epsilon rules:
                    // When we complete an item that started at the current position
                    // (that is, it matched zero tokens), we might not yet have
                    // predicted all items it can complete with. Thus we check for the
                    // existence of such items here and complete them immediately.
                    if ne_3::<NodeHashSetPolicy, hash<Item>, *mut Item>(
                        &raw const already_completed,
                        &RawHashSetHash::<NodeHashSetPolicy, hash<Item>>::end::<*mut Item>(
                            processed as *mut RawHashSetHash<NodeHashSetPolicy, hash<Item>>,
                        ),
                    ) {
                        vector::<Item, allocator<Item>>::push_back_move_9(
                            &raw mut worklist,
                            &mut Item::advance(
                                item,
                                pos,
                                RawHashSetIteratorHash::<NodeHashSetPolicy, hash<Item>, *mut Item>::deref(
                                    &raw const already_completed,
                                ),
                            ),
                        );
                    } else {
                        vector::<Item, allocator<Item>>::push_back_move_9(
                            &raw mut worklist,
                            &mut Item::new(rule, 0, pos, pos),
                        );
                    }
                    i += 1;
                }
            }
        }
        swap::<Item>(&raw mut worklist, &raw mut future_items);
        pos = pos.wrapping_add(1);
    }
    let final_item: RawHashSetIteratorHash<NodeHashSetPolicy, hash<Item>, *mut Item> =
        RawHashSetHash::<NodeHashSetPolicy, hash<Item>>::find(
            processed as *mut RawHashSetHash<NodeHashSetPolicy, hash<Item>>,
            &Item::new(Symbol::rule(&raw const top_level, 0), 1, 0, input_length),
        );
    if ne_3::<NodeHashSetPolicy, hash<Item>, *mut Item>(
        &raw const final_item,
        &RawHashSetHash::<NodeHashSetPolicy, hash<Item>>::end::<*mut Item>(
            processed as *mut RawHashSetHash<NodeHashSetPolicy, hash<Item>>,
        ),
    ) {
        // Success: The {top_level} rule matches the complete input.
        return {
            rt::temp!(t, vector<*const Item, allocator<*const Item>>);
            *vector::<*const Item, allocator<*const Item>>::index_mut(
                {
                    Item::children(
                        t.p(),
                        RawHashSetIteratorHash::<NodeHashSetPolicy, hash<Item>, *mut Item>::arrow::<*const Item>(
                            &raw const final_item,
                        ),
                    );
                    t.live()
                },
                0,
            )
        };
    }
    rt::scoped!(string, reason = string::new());
    let last_item = *vector::<*const Item, allocator<*const Item>>::back_mut(&raw mut debug_trace);
    if Item::pos(last_item) < vector::<*mut Symbol, allocator<*mut Symbol>>::size(&raw const (*tokens).token_symbols) {
        let mut next_token = rt::room!(string);
        MatchedInput::to_string(
            &raw mut next_token,
            vector::<MatchedInput, allocator<MatchedInput>>::index(
                &raw const (*tokens).token_contents,
                Item::pos(last_item),
            ),
        );
        let _next_token = rt::guard(&raw mut next_token);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            string::assign_move(&raw mut reason, {
                add_str_string(
                    t_2.p(),
                    {
                        add_str_copy(t.p(), c"unexpected token \"".as_ptr(), &raw const next_token);
                        t.live()
                    },
                    c"\"".as_ptr(),
                );
                t_2.live()
            });
        }
    } else {
        string::assign_str_2(&raw mut reason, c"unexpected end of input".as_ptr());
    }
    {
        rt::temp!(t, string);
        {
            report_error::<*mut string, string>({
                add_str_copy(t.p(), c"Parser Error: ".as_ptr(), &raw const reason);
                t.live()
            });
            return rt::nothing();
        }
    }
}

impl Grammar {
    pub unsafe fn match_char(char_class: Option<unsafe fn(i32) -> i32>, pos: *mut *const i8) -> bool {
        if **pos != 0 && rt::known(char_class)(**pos as u8 as i32) != 0 {
            *pos = (*pos).add(1);
            return true;
        }
        false
    }

    pub unsafe fn match_char_2(char_class: Option<unsafe fn(i8) -> bool>, pos: *mut *const i8) -> bool {
        if **pos != 0 && rt::known(char_class)(**pos) {
            *pos = (*pos).add(1);
            return true;
        }
        false
    }

    pub unsafe fn match_string(mut s: *const i8, pos: *mut *const i8) -> bool {
        let mut current = *pos;
        while *s != 0 {
            if *s != *current {
                return false;
            }
            s = s.add(1);
            current = current.add(1);
        }
        *pos = current;
        true
    }

    pub unsafe fn match_any_char(pos: *mut *const i8) -> bool {
        Self::match_char_2(MatchAnyCharClosure::to_fn(&MatchAnyCharClosure { _empty: 0 }), pos)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchAnyCharClosure {
    pub _empty: u8,
}

impl MatchAnyCharClosure {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { Self::call(std::ptr::null::<Self>(), c) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { true }
}

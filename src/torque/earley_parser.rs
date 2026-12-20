// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/earley-parser.cc, src/torque/earley-parser.h

use crate::experimental::fuzztests::modules_fuzztest::{Destroy, New};
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::experimental::redline::fast::scope;
use crate::lib::algorithm::reverse_ptr___wrap_iter;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{distance, reverse_iterator};
use crate::lib::map::{MapSymbolFn, MapSymbolString, __map_iterator, ne};
use crate::lib::memory::{UniquePtrParseResultHolderBase, UniquePtrSymbol, allocator, make_unique_with_args_3};
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseAnnotationParameter, OptionalMoveBaseImplicitParameters, OptionalMoveBaseParseResult,
    OptionalMoveBaseTypeExpressionPtrVector, OptionalStringBasicString, __optional_destruct_base, __optional_move_base,
    optional, optional_2,
};
use crate::lib::ostream::{basic_ostream, print_str, print_string};
use crate::lib::set::SetItem;
use crate::lib::sstream::basic_stringstream;
use crate::lib::string::{add_move_str, add_str, add_str_move, basic_string, eq};
use crate::lib::tree::{
    TreeConstIteratorItem, TreeIteratorSymbolFn, TreeIteratorSymbolString, __tree_node, ne_tree_const_iterator,
};
use crate::lib::utility::{PairFnConst, PairStringBasicStringConstJsonValue, PairStringBasicStringConstSymbol, pair};
use crate::lib::vector::{
    VectorAnnotation, VectorBitFieldDeclaration, VectorClassFieldExpression, VectorDeclarationPtrAllocator,
    VectorDeclarationPtrVectorAllocator, VectorEnumEntry, VectorExpressionPtrAllocator_2, VectorGenericParameter,
    VectorIdentifier_2, VectorItemAllocator, VectorItemPtrAllocator, VectorJsonValue_2, VectorLabelAndTypes,
    VectorMatchedInput, VectorNameAndExpression, VectorNameAndTypeExpression, VectorParseResult,
    VectorRuleUniquePtrAllocator, VectorStatementPtrAllocator_2, VectorStringAllocator,
    VectorStringPairAllocatorJsonValue_2, VectorStructFieldExpression, VectorSymbolPtrAllocator,
    VectorSymbolUniquePtrAllocator, VectorTryHandler, VectorTypeExpression, VectorTypeswitchCase, swap, vector,
};
use crate::opaque::ValueTypeSymbolFn;
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::hashing::{HashUsizeSymbol, hash};
use crate::src::base::iterator::{IteratorRangeString, reversed};
use crate::src::base::logging::{check, cmp_lt_impl_usize, v8_fatal};
use crate::src::codegen::signature::Eq;
use crate::src::compiler::common_operator::HashValue;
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
    EnumEntry, ExpressionWithSource, Id, PARSE_RESULT_HOLDER_ID, PARSE_RESULT_HOLDER_ID_10, PARSE_RESULT_HOLDER_ID_11,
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
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_map::raw_hash_map_2;
use crate::third_party::abseil_cpp::absl::container::internal::raw_hash_set::{
    RawHashSetItem, RawHashSetIteratorItem, ne_2,
};
use crate::third_party::abseil_cpp::absl::container::node_hash_map::{NodeHashMapPolicy, node_hash_map};
use crate::third_party::abseil_cpp::absl::container::node_hash_set::{NodeHashSetPolicy, node_hash_set};
use rt::offset_of;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseResultHolderBase {
    pub vptr: *const rt::Table,
    pub type_id: ParseResultHolderBaseTypeId,
}

impl ParseResultHolderBase {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {}

    #[inline]
    pub unsafe fn construct(this: *mut Self, type_id: ParseResultHolderBaseTypeId) {
        (*this).vptr = &raw const PARSE_RESULT_HOLDER_BASE_VTABLE.0.0.slots as *const rt::Table;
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

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ParseResultHolderBaseTypeId {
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
pub struct ParseResultHolderVtable_3<T> {
    pub vptr: *const rt::Table,
    pub type_id: ParseResultHolderBaseTypeId,
    pub value: T,
}

impl ParseResultHolderVtable_3<bool> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: bool) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_2.p());
        (*this).vptr = &raw const PARSE_RESULT_HOLDER_BOOL_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseResultHolderVtable<T> {
    pub base: ParseResultHolderBase,
    pub value: T,
}

impl ParseResultHolderVtable<f64> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: f64) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_5.p());
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_F64_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

impl ParseResultHolderVtable_3<i32> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: i32) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_3.p());
        (*this).vptr = &raw const PARSE_RESULT_HOLDER_I32_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

impl ParseResultHolderVtable_3<optional<i32>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: optional<i32>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_4.p());
        (*this).vptr = &raw const PARSE_RESULT_HOLDER_I32_OPTIONAL_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

impl ParseResultHolderVtable<OptionalStringBasicString> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_STRING_OPTIONAL_VTABLE.0.0.slots as *const rt::Table;
        OptionalStringBasicString::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut OptionalStringBasicString) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_35.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_STRING_OPTIONAL_VTABLE.0.0.slots as *const rt::Table;
        OptionalStringBasicString::construct_move(&raw mut (*this).value, value);
    }
}

pub type ParseResultHolderTypeExpression =
    ParseResultHolderVtable<optional_2<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>>;

impl ParseResultHolderTypeExpression {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_TYPE_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        optional_2::<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>::destroy_7(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        value: *mut optional_2<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>,
    ) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_43.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_TYPE_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        optional_2::<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>::construct_move_optional_move_3(
            &raw mut (*this).value,
            value,
        );
    }
}

pub type ParseResultHolderAnnotationParameter =
    ParseResultHolderVtable<optional_2<AnnotationParameter, OptionalMoveBaseAnnotationParameter>>;

impl ParseResultHolderAnnotationParameter {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_ANNOTATION_PARAMETER_2_VTABLE.0.0.slots as *const rt::Table;
        optional_2::<AnnotationParameter, OptionalMoveBaseAnnotationParameter>::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        value: *mut optional_2<AnnotationParameter, OptionalMoveBaseAnnotationParameter>,
    ) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_23.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_ANNOTATION_PARAMETER_2_VTABLE.0.0.slots as *const rt::Table;
        optional_2::<AnnotationParameter, OptionalMoveBaseAnnotationParameter>::construct_move(
            &raw mut (*this).value,
            value,
        );
    }
}

impl ParseResultHolderVtable<optional<*mut ClassBody>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: optional<*mut ClassBody>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_52.p());
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_CLASS_BODY_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

impl ParseResultHolderVtable<optional<*mut Expression>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: optional<*mut Expression>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_48.p());
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_EXPRESSION_PTR_OPTIONAL_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

impl ParseResultHolderVtable<optional<*mut Identifier>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: optional<*mut Identifier>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_14.p());
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_IDENTIFIER_PTR_OPTIONAL_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

pub type ParseResultHolderImplicitParameters =
    ParseResultHolderVtable<optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters>>;

impl ParseResultHolderImplicitParameters {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_IMPLICIT_PARAMETERS_2_VTABLE.0.0.slots as *const rt::Table;
        optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        value: *mut optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters>,
    ) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_29.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_IMPLICIT_PARAMETERS_2_VTABLE.0.0.slots as *const rt::Table;
        optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::construct_move_optional_move_3(
            &raw mut (*this).value,
            value,
        );
    }
}

impl ParseResultHolderVtable<optional<*mut Statement>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: optional<*mut Statement>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_47.p());
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_STATEMENT_PTR_OPTIONAL_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

impl ParseResultHolderVtable<optional<*mut TypeExpression>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: optional<*mut TypeExpression>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_10.p());
        (*this).base.vptr =
            &raw const PARSE_RESULT_HOLDER_TYPE_EXPRESSION_PTR_OPTIONAL_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

impl ParseResultHolderVtable<PairStringBasicStringConstJsonValue> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_STRING_PAIR_VTABLE.0.0.slots as *const rt::Table;
        PairStringBasicStringConstJsonValue::destroy_6(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut PairStringBasicStringConstJsonValue) {
        ParseResultHolderBase::construct(
            this as *mut ParseResultHolderBase,
            *json_parser::PARSE_RESULT_HOLDER_ID_2.p(),
        );

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_STRING_PAIR_VTABLE.0.0.slots as *const rt::Table;
        PairStringBasicStringConstJsonValue::construct_move_pair_move_2(&raw mut (*this).value, value);
    }
}

impl ParseResultHolderVtable<basic_string<i8>> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_STRING_BASIC_STRING_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut basic_string<i8>) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_STRING_BASIC_STRING_VTABLE.0.0.slots as *const rt::Table;
        <basic_string<i8>>::construct_move(&raw mut (*this).value, value);
    }
}

impl ParseResultHolderVtable<VectorStringPairAllocatorJsonValue_2> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_STRING_PAIR_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        VectorStringPairAllocatorJsonValue_2::destroy_7(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut VectorStringPairAllocatorJsonValue_2) {
        ParseResultHolderBase::construct(
            this as *mut ParseResultHolderBase,
            *json_parser::PARSE_RESULT_HOLDER_ID_4.p(),
        );

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_STRING_PAIR_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = VectorStringPairAllocatorJsonValue_2::new_move(value);
    }
}

impl ParseResultHolderVtable<VectorStringAllocator> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_STRING_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        VectorStringAllocator::destroy_8(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut VectorStringAllocator) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_7.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_STRING_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = VectorStringAllocator::new_move(value);
    }
}

impl ParseResultHolderVtable<VectorDeclarationPtrVectorAllocator> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr =
            &raw const PARSE_RESULT_HOLDER_DECLARATION_PTR_VECTOR_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        VectorDeclarationPtrVectorAllocator::destroy_declaration(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut VectorDeclarationPtrVectorAllocator) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_38.p());

        (*this).base.vptr =
            &raw const PARSE_RESULT_HOLDER_DECLARATION_PTR_VECTOR_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = VectorDeclarationPtrVectorAllocator::new_move(value);
    }
}

impl ParseResultHolderVtable<VectorAnnotation> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_ANNOTATION_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        VectorAnnotation::destroy_8(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut VectorAnnotation) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_21.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_ANNOTATION_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = VectorAnnotation::new_move(value);
    }
}

impl ParseResultHolderVtable<VectorBitFieldDeclaration> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr =
            &raw const PARSE_RESULT_HOLDER_BIT_FIELD_DECLARATION_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        VectorBitFieldDeclaration::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut VectorBitFieldDeclaration) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_33.p());

        (*this).base.vptr =
            &raw const PARSE_RESULT_HOLDER_BIT_FIELD_DECLARATION_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = VectorBitFieldDeclaration::new_move(value);
    }
}

impl ParseResultHolderVtable<VectorClassFieldExpression> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr =
            &raw const PARSE_RESULT_HOLDER_CLASS_FIELD_EXPRESSION_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        VectorClassFieldExpression::destroy_8(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut VectorClassFieldExpression) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_31.p());

        (*this).base.vptr =
            &raw const PARSE_RESULT_HOLDER_CLASS_FIELD_EXPRESSION_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = VectorClassFieldExpression::new_move(value);
    }
}

impl ParseResultHolderVtable<VectorDeclarationPtrAllocator> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_DECLARATION_PTR_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        VectorDeclarationPtrAllocator::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut VectorDeclarationPtrAllocator) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_37.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_DECLARATION_PTR_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = VectorDeclarationPtrAllocator::new_move(value);
    }
}

impl ParseResultHolderVtable<VectorEnumEntry> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_ENUM_ENTRY_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        VectorEnumEntry::destroy_8(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut VectorEnumEntry) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_18.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_ENUM_ENTRY_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = VectorEnumEntry::new_move(value);
    }
}

impl ParseResultHolderVtable<VectorExpressionPtrAllocator_2> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_EXPRESSION_PTR_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        VectorExpressionPtrAllocator_2::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut VectorExpressionPtrAllocator_2) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_39.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_EXPRESSION_PTR_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = VectorExpressionPtrAllocator_2::new_move(value);
    }
}

impl ParseResultHolderVtable<VectorGenericParameter> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_GENERIC_PARAMETERS_VTABLE.0.0.slots as *const rt::Table;
        VectorGenericParameter::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut VectorGenericParameter) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_54.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_GENERIC_PARAMETERS_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = VectorGenericParameter::new_move(value);
    }
}

impl ParseResultHolderVtable<VectorLabelAndTypes> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_LABEL_AND_TYPES_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        VectorLabelAndTypes::destroy_8(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut VectorLabelAndTypes) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_45.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_LABEL_AND_TYPES_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = VectorLabelAndTypes::new_move(value);
    }
}

impl ParseResultHolderVtable<VectorNameAndExpression> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr =
            &raw const PARSE_RESULT_HOLDER_NAME_AND_EXPRESSION_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        VectorNameAndExpression::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut VectorNameAndExpression) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_30.p());

        (*this).base.vptr =
            &raw const PARSE_RESULT_HOLDER_NAME_AND_EXPRESSION_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = VectorNameAndExpression::new_move(value);
    }
}

impl ParseResultHolderVtable<VectorNameAndTypeExpression> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr =
            &raw const PARSE_RESULT_HOLDER_NAME_AND_TYPE_EXPRESSION_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        VectorNameAndTypeExpression::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut VectorNameAndTypeExpression) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_27.p());

        (*this).base.vptr =
            &raw const PARSE_RESULT_HOLDER_NAME_AND_TYPE_EXPRESSION_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = VectorNameAndTypeExpression::new_move(value);
    }
}

impl ParseResultHolderVtable<VectorStatementPtrAllocator_2> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_STATEMENT_PTR_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        VectorStatementPtrAllocator_2::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut VectorStatementPtrAllocator_2) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_36.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_STATEMENT_PTR_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = VectorStatementPtrAllocator_2::new_move(value);
    }
}

impl ParseResultHolderVtable<VectorStructFieldExpression> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr =
            &raw const PARSE_RESULT_HOLDER_STRUCT_FIELD_EXPRESSION_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        VectorStructFieldExpression::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut VectorStructFieldExpression) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_32.p());

        (*this).base.vptr =
            &raw const PARSE_RESULT_HOLDER_STRUCT_FIELD_EXPRESSION_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = VectorStructFieldExpression::new_move(value);
    }
}

impl ParseResultHolderVtable<VectorTryHandler> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_TRY_HANDLER_PTR_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        VectorTryHandler::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut VectorTryHandler) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_46.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_TRY_HANDLER_PTR_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = VectorTryHandler::new_move(value);
    }
}

impl ParseResultHolderVtable<VectorTypeExpression> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr =
            &raw const PARSE_RESULT_HOLDER_TYPE_EXPRESSION_PTR_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        VectorTypeExpression::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut VectorTypeExpression) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_42.p());

        (*this).base.vptr =
            &raw const PARSE_RESULT_HOLDER_TYPE_EXPRESSION_PTR_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = VectorTypeExpression::new_move(value);
    }
}

impl ParseResultHolderVtable<VectorTypeswitchCase> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_TYPESWITCH_CASE_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        VectorTypeswitchCase::destroy_3(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut VectorTypeswitchCase) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_50.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_TYPESWITCH_CASE_VECTOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = VectorTypeswitchCase::new_move(value);
    }
}

impl ParseResultHolderVtable<VectorJsonValue_2> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_JSON_ARRAY_VTABLE.0.0.slots as *const rt::Table;
        VectorJsonValue_2::destroy_8(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut VectorJsonValue_2) {
        ParseResultHolderBase::construct(
            this as *mut ParseResultHolderBase,
            *json_parser::PARSE_RESULT_HOLDER_ID_3.p(),
        );

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_JSON_ARRAY_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = VectorJsonValue_2::new_move(value);
    }
}

impl ParseResultHolderVtable<IntegerLiteral> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: IntegerLiteral) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_6.p());
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_INTEGER_LITERAL_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

impl ParseResultHolderVtable<Annotation> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_ANNOTATION_VTABLE.0.0.slots as *const rt::Table;
        Annotation::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut Annotation) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_20.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_ANNOTATION_VTABLE.0.0.slots as *const rt::Table;
        Annotation::construct_move(&raw mut (*this).value, value);
    }
}

impl ParseResultHolderVtable<AnnotationParameter> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_ANNOTATION_PARAMETER_VTABLE.0.0.slots as *const rt::Table;
        AnnotationParameter::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut AnnotationParameter) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_22.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_ANNOTATION_PARAMETER_VTABLE.0.0.slots as *const rt::Table;
        AnnotationParameter::construct_move(&raw mut (*this).value, value);
    }
}

impl ParseResultHolderVtable<BitFieldDeclaration> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: BitFieldDeclaration) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_26.p());
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_BIT_FIELD_DECLARATION_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

impl ParseResultHolderVtable<ClassFieldExpression> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_CLASS_FIELD_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        ClassFieldExpression::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut ClassFieldExpression) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_24.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_CLASS_FIELD_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = ClassFieldExpression::new_move(value);
    }
}

impl ParseResultHolderVtable<*mut Declaration> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut Declaration) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_8.p());
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_DECLARATION_PTR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

impl ParseResultHolderVtable<EnumEntry> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_ENUM_ENTRY_VTABLE.0.0.slots as *const rt::Table;
        EnumEntry::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut EnumEntry) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_17.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_ENUM_ENTRY_VTABLE.0.0.slots as *const rt::Table;
        EnumEntry::construct_move(&raw mut (*this).value, value);
    }
}

impl ParseResultHolderVtable<*mut Expression> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut Expression) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_12.p());
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_EXPRESSION_PTR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

impl ParseResultHolderVtable<ExpressionWithSource> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_EXPRESSION_WITH_SOURCE_VTABLE.0.0.slots as *const rt::Table;
        ExpressionWithSource::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut ExpressionWithSource) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_40.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_EXPRESSION_WITH_SOURCE_VTABLE.0.0.slots as *const rt::Table;
        ExpressionWithSource::construct_move(&raw mut (*this).value, value);
    }
}

impl ParseResultHolderVtable<GenericParameter> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: GenericParameter) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_53.p());
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_GENERIC_PARAMETER_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

impl ParseResultHolderVtable<*mut Identifier> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut Identifier) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_13.p());
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_IDENTIFIER_PTR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

impl ParseResultHolderVtable<ImplicitParameters> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_IMPLICIT_PARAMETERS_VTABLE.0.0.slots as *const rt::Table;
        ImplicitParameters::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut ImplicitParameters) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_28.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_IMPLICIT_PARAMETERS_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = ImplicitParameters::new_move(value);
    }
}

impl ParseResultHolderVtable_3<IncrementDecrementOperator> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: IncrementDecrementOperator) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_34.p());
        (*this).vptr = &raw const PARSE_RESULT_HOLDER_INCREMENT_DECREMENT_OPERATOR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

impl ParseResultHolderVtable<LabelAndTypes> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_LABEL_AND_TYPES_VTABLE.0.0.slots as *const rt::Table;
        LabelAndTypes::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut LabelAndTypes) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_44.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_LABEL_AND_TYPES_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = LabelAndTypes::new_move(value);
    }
}

impl ParseResultHolderVtable<NameAndExpression> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: NameAndExpression) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_19.p());
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_NAME_AND_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

impl ParseResultHolderVtable<NameAndTypeExpression> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: NameAndTypeExpression) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_16.p());
        (*this).base.vptr =
            &raw const PARSE_RESULT_HOLDER_NAME_AND_TYPE_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

impl ParseResultHolderVtable<ParameterList> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_PARAMETER_LIST_VTABLE.0.0.slots as *const rt::Table;
        ParameterList::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut ParameterList) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_41.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_PARAMETER_LIST_VTABLE.0.0.slots as *const rt::Table;
        ParameterList::construct_move(&raw mut (*this).value, value);
    }
}

impl ParseResultHolderVtable<*mut Statement> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut Statement) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_15.p());
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_STATEMENT_PTR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

impl ParseResultHolderVtable<StructFieldExpression> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: StructFieldExpression) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_25.p());
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_STRUCT_FIELD_EXPRESSION_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

impl ParseResultHolderVtable<*mut TryHandler> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut TryHandler) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_11.p());
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_TRY_HANDLER_PTR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

impl ParseResultHolderVtable<*mut TypeExpression> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut TypeExpression) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_9.p());
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_TYPE_EXPRESSION_PTR_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

impl ParseResultHolderVtable<TypeswitchCase> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase); }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: TypeswitchCase) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *PARSE_RESULT_HOLDER_ID_49.p());
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_TYPESWITCH_CASE_VTABLE.0.0.slots as *const rt::Table;
        (*this).value = value;
    }
}

impl ParseResultHolderVtable<JsonValue> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_JSON_VALUE_VTABLE.0.0.slots as *const rt::Table;
        JsonValue::destroy(&raw mut (*this).value);
        ParseResultHolderBase::destroy(this as *mut ParseResultHolderBase);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, value: *mut JsonValue) {
        ParseResultHolderBase::construct(this as *mut ParseResultHolderBase, *json_parser::PARSE_RESULT_HOLDER_ID.p());

        (*this).base.vptr = &raw const PARSE_RESULT_HOLDER_JSON_VALUE_VTABLE.0.0.slots as *const rt::Table;
        JsonValue::construct_move(&raw mut (*this).value, value);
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

pub static PARSE_RESULT_HOLDER_TYPE_EXPRESSION_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalINS3_6vectorIPNS1_14TypeExpressionENS3_9allocatorIS7_EEEEEEEE", PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p()));

pub static PARSE_RESULT_HOLDER_ANNOTATION_PARAMETER_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalINS1_19AnnotationParameterEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_6_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIPNS1_9ClassBodyEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_7_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIPNS1_10ExpressionEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_8_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIPNS1_10IdentifierEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_IMPLICIT_PARAMETERS_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalINS1_18ImplicitParametersEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_9_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIPNS1_9StatementEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_10_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr8optionalIPNS1_14TypeExpressionEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_11_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr4pairINS3_12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEENS1_2ls9JsonValueEEEEE", PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p()));

pub static PARSE_RESULT_HOLDER_12_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_13_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS3_4pairINS3_12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEENS1_2ls9JsonValueEEENS9_ISE_EEEEEE", PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p()));

pub static PARSE_RESULT_HOLDER_14_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS3_12basic_stringIcNS3_11char_traitsIcEENS3_9allocatorIcEEEENS8_ISA_EEEEEE", PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p()));

pub static PARSE_RESULT_HOLDER_15_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> = rt::Const::new(rt::TypeInfo::with_base(c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS4_IPNS1_11DeclarationENS3_9allocatorIS6_EEEENS7_IS9_EEEEEE", PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p()));

pub static PARSE_RESULT_HOLDER_16_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_10AnnotationENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_17_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_19BitFieldDeclarationENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_18_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_20ClassFieldExpressionENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_19_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorIPNS1_11DeclarationENS3_9allocatorIS6_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_20_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_9EnumEntryENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_21_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorIPNS1_10ExpressionENS3_9allocatorIS6_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_22_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_16GenericParameterENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_23_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_13LabelAndTypesENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_24_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_17NameAndExpressionENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_25_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_21NameAndTypeExpressionENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_26_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorIPNS1_9StatementENS3_9allocatorIS6_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_27_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_21StructFieldExpressionENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_28_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorIPNS1_10TryHandlerENS3_9allocatorIS6_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_29_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorIPNS1_14TypeExpressionENS3_9allocatorIS6_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_30_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_14TypeswitchCaseENS3_9allocatorIS5_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_31_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINSt4__Cr6vectorINS1_2ls9JsonValueENS3_9allocatorIS6_EEEEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_32_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS0_14IntegerLiteralEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_33_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_10AnnotationEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_34_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_19AnnotationParameterEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_35_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_19BitFieldDeclarationEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_36_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_20ClassFieldExpressionEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_37_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_11DeclarationEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_38_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_9EnumEntryEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_39_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_10ExpressionEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_40_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_20ExpressionWithSourceEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_41_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_16GenericParameterEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_42_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_10IdentifierEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_43_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_18ImplicitParametersEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_44_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_26IncrementDecrementOperatorEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_45_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_13LabelAndTypesEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_46_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_17NameAndExpressionEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_47_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_21NameAndTypeExpressionEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_48_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_13ParameterListEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_49_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_9StatementEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_50_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_21StructFieldExpressionEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_51_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_10TryHandlerEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_52_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderIPNS1_14TypeExpressionEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_53_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_14TypeswitchCaseEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

pub static PARSE_RESULT_HOLDER_54_TYPE_INFO: rt::Const<rt::TypeInfo<*const rt::TypeInfo>> =
    rt::Const::new(rt::TypeInfo::with_base(
        c"N2v88internal6torque17ParseResultHolderINS1_2ls9JsonValueEEE",
        PARSE_RESULT_HOLDER_BASE_TYPE_INFO.p(),
    ));

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseResultHolderVtable_2<T, U = ParseResultHolderVtable<T>> {
    pub destroy: unsafe fn(*mut U),
    pub delete: unsafe fn(*mut U),
    pub _of: std::marker::PhantomData<T>,
}

pub type ParseResultHolderVtableBool = ParseResultHolderVtable_2<bool, ParseResultHolderVtable_3<bool>>;

pub static PARSE_RESULT_HOLDER_BOOL_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtableBool>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolderVtableBool {
            destroy: ParseResultHolderVtable_3::<bool>::destroy,
            delete: |p0| unsafe {
                ParseResultHolderVtable_3::<bool>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_F64_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable_2<f64>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_2_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable_2::<f64, ParseResultHolderVtable<f64>> {
            destroy: ParseResultHolderVtable::<f64>::destroy,
            delete: |p0| unsafe {
                ParseResultHolderVtable::<f64>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub type ParseResultHolderVtableI32 = ParseResultHolderVtable_2<i32, ParseResultHolderVtable_3<i32>>;

pub static PARSE_RESULT_HOLDER_I32_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtableI32>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_3_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolderVtableI32 {
            destroy: ParseResultHolderVtable_3::<i32>::destroy,
            delete: |p0| unsafe {
                ParseResultHolderVtable_3::<i32>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub type ParseResultHolderVtableI32Optional =
    ParseResultHolderVtable_2<optional<i32>, ParseResultHolderVtable_3<optional<i32>>>;

pub static PARSE_RESULT_HOLDER_I32_OPTIONAL_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtableI32Optional>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_4_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolderVtableI32Optional {
            destroy: ParseResultHolderVtable_3::<optional<i32>>::destroy,
            delete: |p0| unsafe {
                ParseResultHolderVtable_3::<optional<i32>>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_STRING_OPTIONAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<OptionalStringBasicString>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_5_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<OptionalStringBasicString, ParseResultHolderVtable<OptionalStringBasicString>> {
        destroy: ParseResultHolderVtable::<OptionalStringBasicString>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<OptionalStringBasicString>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub type ParseResultHolderVtableTypeExpression =
    ParseResultHolderVtable_2<optional_2<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>>;

pub static PARSE_RESULT_HOLDER_TYPE_EXPRESSION_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtableTypeExpression>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_TYPE_EXPRESSION_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolderVtableTypeExpression {
            destroy: ParseResultHolderTypeExpression::destroy,
            delete: |p0| unsafe {
                ParseResultHolderTypeExpression::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub type ParseResultHolderVtableAnnotationParameter =
    ParseResultHolderVtable_2<optional_2<AnnotationParameter, OptionalMoveBaseAnnotationParameter>>;

pub static PARSE_RESULT_HOLDER_ANNOTATION_PARAMETER_2_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtableAnnotationParameter>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_ANNOTATION_PARAMETER_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtableAnnotationParameter {
        destroy: ParseResultHolderAnnotationParameter::destroy,
        delete: |p0| unsafe {
            ParseResultHolderAnnotationParameter::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_CLASS_BODY_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<optional<*mut ClassBody>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_6_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<optional<*mut ClassBody>, ParseResultHolderVtable<optional<*mut ClassBody>>> {
        destroy: ParseResultHolderVtable::<optional<*mut ClassBody>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<optional<*mut ClassBody>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_EXPRESSION_PTR_OPTIONAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<optional<*mut Expression>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_7_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<optional<*mut Expression>, ParseResultHolderVtable<optional<*mut Expression>>> {
        destroy: ParseResultHolderVtable::<optional<*mut Expression>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<optional<*mut Expression>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_IDENTIFIER_PTR_OPTIONAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<optional<*mut Identifier>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_8_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<optional<*mut Identifier>, ParseResultHolderVtable<optional<*mut Identifier>>> {
        destroy: ParseResultHolderVtable::<optional<*mut Identifier>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<optional<*mut Identifier>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub type ParseResultHolderVtableImplicitParameters =
    ParseResultHolderVtable_2<optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters>>;

pub static PARSE_RESULT_HOLDER_IMPLICIT_PARAMETERS_2_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtableImplicitParameters>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_IMPLICIT_PARAMETERS_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtableImplicitParameters {
        destroy: ParseResultHolderImplicitParameters::destroy,
        delete: |p0| unsafe {
            ParseResultHolderImplicitParameters::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_STATEMENT_PTR_OPTIONAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<optional<*mut Statement>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_9_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<optional<*mut Statement>, ParseResultHolderVtable<optional<*mut Statement>>> {
        destroy: ParseResultHolderVtable::<optional<*mut Statement>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<optional<*mut Statement>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_TYPE_EXPRESSION_PTR_OPTIONAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<optional<*mut TypeExpression>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_10_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<
        optional<*mut TypeExpression>,
        ParseResultHolderVtable<optional<*mut TypeExpression>>,
    > {
        destroy: ParseResultHolderVtable::<optional<*mut TypeExpression>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<optional<*mut TypeExpression>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_STRING_PAIR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<PairStringBasicStringConstJsonValue>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_11_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<
        PairStringBasicStringConstJsonValue,
        ParseResultHolderVtable<PairStringBasicStringConstJsonValue>,
    > {
        destroy: ParseResultHolderVtable::<PairStringBasicStringConstJsonValue>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<PairStringBasicStringConstJsonValue>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_STRING_BASIC_STRING_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<basic_string<i8>>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_12_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<basic_string<i8>, ParseResultHolderVtable<basic_string<i8>>> {
        destroy: ParseResultHolderVtable::<basic_string<i8>>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<basic_string<i8>>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_STRING_PAIR_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<VectorStringPairAllocatorJsonValue_2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_13_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<
        VectorStringPairAllocatorJsonValue_2,
        ParseResultHolderVtable<VectorStringPairAllocatorJsonValue_2>,
    > {
        destroy: ParseResultHolderVtable::<VectorStringPairAllocatorJsonValue_2>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<VectorStringPairAllocatorJsonValue_2>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_STRING_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<VectorStringAllocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_14_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<VectorStringAllocator, ParseResultHolderVtable<VectorStringAllocator>> {
        destroy: ParseResultHolderVtable::<VectorStringAllocator>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<VectorStringAllocator>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_DECLARATION_PTR_VECTOR_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<VectorDeclarationPtrVectorAllocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_15_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<
        VectorDeclarationPtrVectorAllocator,
        ParseResultHolderVtable<VectorDeclarationPtrVectorAllocator>,
    > {
        destroy: ParseResultHolderVtable::<VectorDeclarationPtrVectorAllocator>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<VectorDeclarationPtrVectorAllocator>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_ANNOTATION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<VectorAnnotation>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_16_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<VectorAnnotation, ParseResultHolderVtable<VectorAnnotation>> {
        destroy: ParseResultHolderVtable::<VectorAnnotation>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<VectorAnnotation>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_BIT_FIELD_DECLARATION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<VectorBitFieldDeclaration>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_17_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<VectorBitFieldDeclaration, ParseResultHolderVtable<VectorBitFieldDeclaration>> {
        destroy: ParseResultHolderVtable::<VectorBitFieldDeclaration>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<VectorBitFieldDeclaration>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_CLASS_FIELD_EXPRESSION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<VectorClassFieldExpression>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_18_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<VectorClassFieldExpression, ParseResultHolderVtable<VectorClassFieldExpression>> {
        destroy: ParseResultHolderVtable::<VectorClassFieldExpression>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<VectorClassFieldExpression>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_DECLARATION_PTR_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<VectorDeclarationPtrAllocator>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_19_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<
        VectorDeclarationPtrAllocator,
        ParseResultHolderVtable<VectorDeclarationPtrAllocator>,
    > {
        destroy: ParseResultHolderVtable::<VectorDeclarationPtrAllocator>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<VectorDeclarationPtrAllocator>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_ENUM_ENTRY_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<VectorEnumEntry>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_20_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<VectorEnumEntry, ParseResultHolderVtable<VectorEnumEntry>> {
        destroy: ParseResultHolderVtable::<VectorEnumEntry>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<VectorEnumEntry>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_EXPRESSION_PTR_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<VectorExpressionPtrAllocator_2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_21_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<
        VectorExpressionPtrAllocator_2,
        ParseResultHolderVtable<VectorExpressionPtrAllocator_2>,
    > {
        destroy: ParseResultHolderVtable::<VectorExpressionPtrAllocator_2>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<VectorExpressionPtrAllocator_2>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_GENERIC_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<VectorGenericParameter>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_22_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<VectorGenericParameter, ParseResultHolderVtable<VectorGenericParameter>> {
        destroy: ParseResultHolderVtable::<VectorGenericParameter>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<VectorGenericParameter>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_LABEL_AND_TYPES_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<VectorLabelAndTypes>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_23_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<VectorLabelAndTypes, ParseResultHolderVtable<VectorLabelAndTypes>> {
        destroy: ParseResultHolderVtable::<VectorLabelAndTypes>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<VectorLabelAndTypes>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_NAME_AND_EXPRESSION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<VectorNameAndExpression>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_24_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<VectorNameAndExpression, ParseResultHolderVtable<VectorNameAndExpression>> {
        destroy: ParseResultHolderVtable::<VectorNameAndExpression>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<VectorNameAndExpression>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_NAME_AND_TYPE_EXPRESSION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<VectorNameAndTypeExpression>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_25_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<
        VectorNameAndTypeExpression,
        ParseResultHolderVtable<VectorNameAndTypeExpression>,
    > {
        destroy: ParseResultHolderVtable::<VectorNameAndTypeExpression>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<VectorNameAndTypeExpression>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_STATEMENT_PTR_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<VectorStatementPtrAllocator_2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_26_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<
        VectorStatementPtrAllocator_2,
        ParseResultHolderVtable<VectorStatementPtrAllocator_2>,
    > {
        destroy: ParseResultHolderVtable::<VectorStatementPtrAllocator_2>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<VectorStatementPtrAllocator_2>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_STRUCT_FIELD_EXPRESSION_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<VectorStructFieldExpression>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_27_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<
        VectorStructFieldExpression,
        ParseResultHolderVtable<VectorStructFieldExpression>,
    > {
        destroy: ParseResultHolderVtable::<VectorStructFieldExpression>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<VectorStructFieldExpression>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_TRY_HANDLER_PTR_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<VectorTryHandler>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_28_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<VectorTryHandler, ParseResultHolderVtable<VectorTryHandler>> {
        destroy: ParseResultHolderVtable::<VectorTryHandler>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<VectorTryHandler>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_TYPE_EXPRESSION_PTR_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<VectorTypeExpression>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_29_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<VectorTypeExpression, ParseResultHolderVtable<VectorTypeExpression>> {
        destroy: ParseResultHolderVtable::<VectorTypeExpression>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<VectorTypeExpression>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_TYPESWITCH_CASE_VECTOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<VectorTypeswitchCase>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_30_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<VectorTypeswitchCase, ParseResultHolderVtable<VectorTypeswitchCase>> {
        destroy: ParseResultHolderVtable::<VectorTypeswitchCase>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<VectorTypeswitchCase>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_JSON_ARRAY_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<VectorJsonValue_2>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_31_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<VectorJsonValue_2, ParseResultHolderVtable<VectorJsonValue_2>> {
        destroy: ParseResultHolderVtable::<VectorJsonValue_2>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<VectorJsonValue_2>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_INTEGER_LITERAL_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<IntegerLiteral>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_32_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<IntegerLiteral, ParseResultHolderVtable<IntegerLiteral>> {
        destroy: ParseResultHolderVtable::<IntegerLiteral>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<IntegerLiteral>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_ANNOTATION_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable_2<Annotation>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_33_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable_2::<Annotation, ParseResultHolderVtable<Annotation>> {
            destroy: ParseResultHolderVtable::<Annotation>::destroy,
            delete: |p0| unsafe {
                ParseResultHolderVtable::<Annotation>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_ANNOTATION_PARAMETER_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<AnnotationParameter>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_34_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<AnnotationParameter, ParseResultHolderVtable<AnnotationParameter>> {
        destroy: ParseResultHolderVtable::<AnnotationParameter>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<AnnotationParameter>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_BIT_FIELD_DECLARATION_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<BitFieldDeclaration>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_35_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<BitFieldDeclaration, ParseResultHolderVtable<BitFieldDeclaration>> {
        destroy: ParseResultHolderVtable::<BitFieldDeclaration>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<BitFieldDeclaration>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_CLASS_FIELD_EXPRESSION_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<ClassFieldExpression>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_36_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<ClassFieldExpression, ParseResultHolderVtable<ClassFieldExpression>> {
        destroy: ParseResultHolderVtable::<ClassFieldExpression>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<ClassFieldExpression>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_DECLARATION_PTR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<*mut Declaration>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_37_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<*mut Declaration, ParseResultHolderVtable<*mut Declaration>> {
        destroy: ParseResultHolderVtable::<*mut Declaration>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<*mut Declaration>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_ENUM_ENTRY_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable_2<EnumEntry>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_38_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable_2::<EnumEntry, ParseResultHolderVtable<EnumEntry>> {
            destroy: ParseResultHolderVtable::<EnumEntry>::destroy,
            delete: |p0| unsafe {
                ParseResultHolderVtable::<EnumEntry>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub static PARSE_RESULT_HOLDER_EXPRESSION_PTR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<*mut Expression>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_39_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>> {
        destroy: ParseResultHolderVtable::<*mut Expression>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<*mut Expression>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_EXPRESSION_WITH_SOURCE_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<ExpressionWithSource>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_40_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<ExpressionWithSource, ParseResultHolderVtable<ExpressionWithSource>> {
        destroy: ParseResultHolderVtable::<ExpressionWithSource>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<ExpressionWithSource>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_GENERIC_PARAMETER_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<GenericParameter>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_41_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<GenericParameter, ParseResultHolderVtable<GenericParameter>> {
        destroy: ParseResultHolderVtable::<GenericParameter>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<GenericParameter>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_IDENTIFIER_PTR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<*mut Identifier>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_42_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<*mut Identifier, ParseResultHolderVtable<*mut Identifier>> {
        destroy: ParseResultHolderVtable::<*mut Identifier>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<*mut Identifier>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_IMPLICIT_PARAMETERS_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<ImplicitParameters>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_43_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<ImplicitParameters, ParseResultHolderVtable<ImplicitParameters>> {
        destroy: ParseResultHolderVtable::<ImplicitParameters>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<ImplicitParameters>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub type ParseResultHolderVtableIncrementDecrementOperator =
    ParseResultHolderVtable_2<IncrementDecrementOperator, ParseResultHolderVtable_3<IncrementDecrementOperator>>;

pub static PARSE_RESULT_HOLDER_INCREMENT_DECREMENT_OPERATOR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtableIncrementDecrementOperator>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_44_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtableIncrementDecrementOperator {
        destroy: ParseResultHolderVtable_3::<IncrementDecrementOperator>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable_3::<IncrementDecrementOperator>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_LABEL_AND_TYPES_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<LabelAndTypes>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_45_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<LabelAndTypes, ParseResultHolderVtable<LabelAndTypes>> {
        destroy: ParseResultHolderVtable::<LabelAndTypes>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<LabelAndTypes>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_NAME_AND_EXPRESSION_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<NameAndExpression>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_46_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<NameAndExpression, ParseResultHolderVtable<NameAndExpression>> {
        destroy: ParseResultHolderVtable::<NameAndExpression>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<NameAndExpression>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_NAME_AND_TYPE_EXPRESSION_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<NameAndTypeExpression>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_47_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<NameAndTypeExpression, ParseResultHolderVtable<NameAndTypeExpression>> {
        destroy: ParseResultHolderVtable::<NameAndTypeExpression>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<NameAndTypeExpression>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_PARAMETER_LIST_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<ParameterList>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_48_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<ParameterList, ParseResultHolderVtable<ParameterList>> {
        destroy: ParseResultHolderVtable::<ParameterList>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<ParameterList>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_STATEMENT_PTR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<*mut Statement>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_49_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<*mut Statement, ParseResultHolderVtable<*mut Statement>> {
        destroy: ParseResultHolderVtable::<*mut Statement>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<*mut Statement>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_STRUCT_FIELD_EXPRESSION_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<StructFieldExpression>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_50_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<StructFieldExpression, ParseResultHolderVtable<StructFieldExpression>> {
        destroy: ParseResultHolderVtable::<StructFieldExpression>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<StructFieldExpression>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_TRY_HANDLER_PTR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<*mut TryHandler>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_51_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<*mut TryHandler, ParseResultHolderVtable<*mut TryHandler>> {
        destroy: ParseResultHolderVtable::<*mut TryHandler>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<*mut TryHandler>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_TYPE_EXPRESSION_PTR_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<*mut TypeExpression>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_52_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<*mut TypeExpression, ParseResultHolderVtable<*mut TypeExpression>> {
        destroy: ParseResultHolderVtable::<*mut TypeExpression>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<*mut TypeExpression>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_TYPESWITCH_CASE_VTABLE: rt::Const<(
    rt::VTable<ParseResultHolderVtable_2<TypeswitchCase>>,
)> = rt::Const::new((rt::VTable {
    offset_to_top: 0,
    type_info: PARSE_RESULT_HOLDER_53_TYPE_INFO.p() as *const rt::TypeInfo,
    slots: ParseResultHolderVtable_2::<TypeswitchCase, ParseResultHolderVtable<TypeswitchCase>> {
        destroy: ParseResultHolderVtable::<TypeswitchCase>::destroy,
        delete: |p0| unsafe {
            ParseResultHolderVtable::<TypeswitchCase>::destroy(p0);
            rt::operator_delete(p0 as *mut rt::c_void);
        },
        _of: std::marker::PhantomData,
    },
},));

pub static PARSE_RESULT_HOLDER_JSON_VALUE_VTABLE: rt::Const<(rt::VTable<ParseResultHolderVtable_2<JsonValue>>,)> =
    rt::Const::new((rt::VTable {
        offset_to_top: 0,
        type_info: PARSE_RESULT_HOLDER_54_TYPE_INFO.p() as *const rt::TypeInfo,
        slots: ParseResultHolderVtable_2::<JsonValue, ParseResultHolderVtable<JsonValue>> {
            destroy: ParseResultHolderVtable::<JsonValue>::destroy,
            delete: |p0| unsafe {
                ParseResultHolderVtable::<JsonValue>::destroy(p0);
                rt::operator_delete(p0 as *mut rt::c_void);
            },
            _of: std::marker::PhantomData,
        },
    },));

pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut Self, value: T);
}

pub trait Construct_4<T>: Sized {
    unsafe fn construct(
        this: *mut Self,
        value: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
    );
}

pub trait Construct_3<T>: Sized {
    unsafe fn construct(this: *mut Self, value: *mut T);
}

pub trait Construct_2<T>: Sized {
    unsafe fn construct(this: *mut Self, value: *mut T);
}

impl Construct<bool> for ParseResultHolderVtable_3<bool> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: bool) { ParseResultHolderVtable_3::<bool>::construct(this, value) }
}

impl Construct<f64> for ParseResultHolderVtable<f64> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: f64) { ParseResultHolderVtable::<f64>::construct(this, value) }
}

impl Construct<i32> for ParseResultHolderVtable_3<i32> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: i32) { ParseResultHolderVtable_3::<i32>::construct(this, value) }
}

impl Construct<optional<i32>> for ParseResultHolderVtable_3<optional<i32>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: optional<i32>) {
        ParseResultHolderVtable_3::<optional<i32>>::construct(this, value)
    }
}

impl Construct_4<basic_string<i8>> for ParseResultHolderVtable<OptionalStringBasicString> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut OptionalStringBasicString) {
        ParseResultHolderVtable::<OptionalStringBasicString>::construct(this, value)
    }
}

impl Construct_3<optional_2<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>>
    for ParseResultHolderTypeExpression
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        value: *mut optional_2<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>,
    ) {
        ParseResultHolderTypeExpression::construct(this, value)
    }
}

impl Construct_4<AnnotationParameter> for ParseResultHolderAnnotationParameter {
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        value: *mut optional_2<AnnotationParameter, OptionalMoveBaseAnnotationParameter>,
    ) {
        ParseResultHolderAnnotationParameter::construct(this, value)
    }
}

impl Construct<optional<*mut ClassBody>> for ParseResultHolderVtable<optional<*mut ClassBody>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: optional<*mut ClassBody>) {
        ParseResultHolderVtable::<optional<*mut ClassBody>>::construct(this, value)
    }
}

impl Construct<optional<*mut Expression>> for ParseResultHolderVtable<optional<*mut Expression>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: optional<*mut Expression>) {
        ParseResultHolderVtable::<optional<*mut Expression>>::construct(this, value)
    }
}

impl Construct<optional<*mut Identifier>> for ParseResultHolderVtable<optional<*mut Identifier>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: optional<*mut Identifier>) {
        ParseResultHolderVtable::<optional<*mut Identifier>>::construct(this, value)
    }
}

impl Construct_3<optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters>>
    for ParseResultHolderImplicitParameters
{
    #[inline(always)]
    unsafe fn construct(
        this: *mut Self,
        value: *mut optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters>,
    ) {
        ParseResultHolderImplicitParameters::construct(this, value)
    }
}

impl Construct<optional<*mut Statement>> for ParseResultHolderVtable<optional<*mut Statement>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: optional<*mut Statement>) {
        ParseResultHolderVtable::<optional<*mut Statement>>::construct(this, value)
    }
}

impl Construct<optional<*mut TypeExpression>> for ParseResultHolderVtable<optional<*mut TypeExpression>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: optional<*mut TypeExpression>) {
        ParseResultHolderVtable::<optional<*mut TypeExpression>>::construct(this, value)
    }
}

impl Construct_3<PairStringBasicStringConstJsonValue> for ParseResultHolderVtable<PairStringBasicStringConstJsonValue> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut PairStringBasicStringConstJsonValue) {
        ParseResultHolderVtable::<PairStringBasicStringConstJsonValue>::construct(this, value)
    }
}

impl Construct_3<basic_string<i8>> for ParseResultHolderVtable<basic_string<i8>> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut basic_string<i8>) {
        ParseResultHolderVtable::<basic_string<i8>>::construct(this, value)
    }
}

impl Construct_2<VectorStringPairAllocatorJsonValue_2>
    for ParseResultHolderVtable<VectorStringPairAllocatorJsonValue_2>
{
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut VectorStringPairAllocatorJsonValue_2) {
        ParseResultHolderVtable::<VectorStringPairAllocatorJsonValue_2>::construct(this, value)
    }
}

impl Construct_2<VectorStringAllocator> for ParseResultHolderVtable<VectorStringAllocator> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut VectorStringAllocator) {
        ParseResultHolderVtable::<VectorStringAllocator>::construct(this, value)
    }
}

impl Construct_2<VectorDeclarationPtrVectorAllocator> for ParseResultHolderVtable<VectorDeclarationPtrVectorAllocator> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut VectorDeclarationPtrVectorAllocator) {
        ParseResultHolderVtable::<VectorDeclarationPtrVectorAllocator>::construct(this, value)
    }
}

impl Construct_2<VectorAnnotation> for ParseResultHolderVtable<VectorAnnotation> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut VectorAnnotation) {
        ParseResultHolderVtable::<VectorAnnotation>::construct(this, value)
    }
}

impl Construct_2<VectorBitFieldDeclaration> for ParseResultHolderVtable<VectorBitFieldDeclaration> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut VectorBitFieldDeclaration) {
        ParseResultHolderVtable::<VectorBitFieldDeclaration>::construct(this, value)
    }
}

impl Construct_2<VectorClassFieldExpression> for ParseResultHolderVtable<VectorClassFieldExpression> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut VectorClassFieldExpression) {
        ParseResultHolderVtable::<VectorClassFieldExpression>::construct(this, value)
    }
}

impl Construct_2<VectorDeclarationPtrAllocator> for ParseResultHolderVtable<VectorDeclarationPtrAllocator> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut VectorDeclarationPtrAllocator) {
        ParseResultHolderVtable::<VectorDeclarationPtrAllocator>::construct(this, value)
    }
}

impl Construct_2<VectorEnumEntry> for ParseResultHolderVtable<VectorEnumEntry> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut VectorEnumEntry) {
        ParseResultHolderVtable::<VectorEnumEntry>::construct(this, value)
    }
}

impl Construct_2<VectorExpressionPtrAllocator_2> for ParseResultHolderVtable<VectorExpressionPtrAllocator_2> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut VectorExpressionPtrAllocator_2) {
        ParseResultHolderVtable::<VectorExpressionPtrAllocator_2>::construct(this, value)
    }
}

impl Construct_2<VectorGenericParameter> for ParseResultHolderVtable<VectorGenericParameter> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut VectorGenericParameter) {
        ParseResultHolderVtable::<VectorGenericParameter>::construct(this, value)
    }
}

impl Construct_2<VectorLabelAndTypes> for ParseResultHolderVtable<VectorLabelAndTypes> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut VectorLabelAndTypes) {
        ParseResultHolderVtable::<VectorLabelAndTypes>::construct(this, value)
    }
}

impl Construct_2<VectorNameAndExpression> for ParseResultHolderVtable<VectorNameAndExpression> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut VectorNameAndExpression) {
        ParseResultHolderVtable::<VectorNameAndExpression>::construct(this, value)
    }
}

impl Construct_2<VectorNameAndTypeExpression> for ParseResultHolderVtable<VectorNameAndTypeExpression> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut VectorNameAndTypeExpression) {
        ParseResultHolderVtable::<VectorNameAndTypeExpression>::construct(this, value)
    }
}

impl Construct_2<VectorStatementPtrAllocator_2> for ParseResultHolderVtable<VectorStatementPtrAllocator_2> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut VectorStatementPtrAllocator_2) {
        ParseResultHolderVtable::<VectorStatementPtrAllocator_2>::construct(this, value)
    }
}

impl Construct_2<VectorStructFieldExpression> for ParseResultHolderVtable<VectorStructFieldExpression> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut VectorStructFieldExpression) {
        ParseResultHolderVtable::<VectorStructFieldExpression>::construct(this, value)
    }
}

impl Construct_2<VectorTryHandler> for ParseResultHolderVtable<VectorTryHandler> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut VectorTryHandler) {
        ParseResultHolderVtable::<VectorTryHandler>::construct(this, value)
    }
}

impl Construct_2<VectorTypeExpression> for ParseResultHolderVtable<VectorTypeExpression> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut VectorTypeExpression) {
        ParseResultHolderVtable::<VectorTypeExpression>::construct(this, value)
    }
}

impl Construct_2<VectorTypeswitchCase> for ParseResultHolderVtable<VectorTypeswitchCase> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut VectorTypeswitchCase) {
        ParseResultHolderVtable::<VectorTypeswitchCase>::construct(this, value)
    }
}

impl Construct_2<VectorJsonValue_2> for ParseResultHolderVtable<VectorJsonValue_2> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut VectorJsonValue_2) {
        ParseResultHolderVtable::<VectorJsonValue_2>::construct(this, value)
    }
}

impl Construct<IntegerLiteral> for ParseResultHolderVtable<IntegerLiteral> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: IntegerLiteral) {
        ParseResultHolderVtable::<IntegerLiteral>::construct(this, value)
    }
}

impl Construct_3<Annotation> for ParseResultHolderVtable<Annotation> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut Annotation) {
        ParseResultHolderVtable::<Annotation>::construct(this, value)
    }
}

impl Construct_3<AnnotationParameter> for ParseResultHolderVtable<AnnotationParameter> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut AnnotationParameter) {
        ParseResultHolderVtable::<AnnotationParameter>::construct(this, value)
    }
}

impl Construct<BitFieldDeclaration> for ParseResultHolderVtable<BitFieldDeclaration> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: BitFieldDeclaration) {
        ParseResultHolderVtable::<BitFieldDeclaration>::construct(this, value)
    }
}

impl Construct_2<ClassFieldExpression> for ParseResultHolderVtable<ClassFieldExpression> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut ClassFieldExpression) {
        ParseResultHolderVtable::<ClassFieldExpression>::construct(this, value)
    }
}

impl Construct<*mut Declaration> for ParseResultHolderVtable<*mut Declaration> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut Declaration) {
        ParseResultHolderVtable::<*mut Declaration>::construct(this, value)
    }
}

impl Construct_3<EnumEntry> for ParseResultHolderVtable<EnumEntry> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut EnumEntry) {
        ParseResultHolderVtable::<EnumEntry>::construct(this, value)
    }
}

impl Construct<*mut Expression> for ParseResultHolderVtable<*mut Expression> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut Expression) {
        ParseResultHolderVtable::<*mut Expression>::construct(this, value)
    }
}

impl Construct_3<ExpressionWithSource> for ParseResultHolderVtable<ExpressionWithSource> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut ExpressionWithSource) {
        ParseResultHolderVtable::<ExpressionWithSource>::construct(this, value)
    }
}

impl Construct<GenericParameter> for ParseResultHolderVtable<GenericParameter> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: GenericParameter) {
        ParseResultHolderVtable::<GenericParameter>::construct(this, value)
    }
}

impl Construct<*mut Identifier> for ParseResultHolderVtable<*mut Identifier> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut Identifier) {
        ParseResultHolderVtable::<*mut Identifier>::construct(this, value)
    }
}

impl Construct_2<ImplicitParameters> for ParseResultHolderVtable<ImplicitParameters> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut ImplicitParameters) {
        ParseResultHolderVtable::<ImplicitParameters>::construct(this, value)
    }
}

impl Construct<IncrementDecrementOperator> for ParseResultHolderVtable_3<IncrementDecrementOperator> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: IncrementDecrementOperator) {
        ParseResultHolderVtable_3::<IncrementDecrementOperator>::construct(this, value)
    }
}

impl Construct_2<LabelAndTypes> for ParseResultHolderVtable<LabelAndTypes> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut LabelAndTypes) {
        ParseResultHolderVtable::<LabelAndTypes>::construct(this, value)
    }
}

impl Construct<NameAndExpression> for ParseResultHolderVtable<NameAndExpression> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: NameAndExpression) {
        ParseResultHolderVtable::<NameAndExpression>::construct(this, value)
    }
}

impl Construct<NameAndTypeExpression> for ParseResultHolderVtable<NameAndTypeExpression> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: NameAndTypeExpression) {
        ParseResultHolderVtable::<NameAndTypeExpression>::construct(this, value)
    }
}

impl Construct_3<ParameterList> for ParseResultHolderVtable<ParameterList> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut ParameterList) {
        ParseResultHolderVtable::<ParameterList>::construct(this, value)
    }
}

impl Construct<*mut Statement> for ParseResultHolderVtable<*mut Statement> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut Statement) {
        ParseResultHolderVtable::<*mut Statement>::construct(this, value)
    }
}

impl Construct<StructFieldExpression> for ParseResultHolderVtable<StructFieldExpression> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: StructFieldExpression) {
        ParseResultHolderVtable::<StructFieldExpression>::construct(this, value)
    }
}

impl Construct<*mut TryHandler> for ParseResultHolderVtable<*mut TryHandler> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut TryHandler) {
        ParseResultHolderVtable::<*mut TryHandler>::construct(this, value)
    }
}

impl Construct<*mut TypeExpression> for ParseResultHolderVtable<*mut TypeExpression> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut TypeExpression) {
        ParseResultHolderVtable::<*mut TypeExpression>::construct(this, value)
    }
}

impl Construct<TypeswitchCase> for ParseResultHolderVtable<TypeswitchCase> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: TypeswitchCase) {
        ParseResultHolderVtable::<TypeswitchCase>::construct(this, value)
    }
}

impl Construct_3<JsonValue> for ParseResultHolderVtable<JsonValue> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, value: *mut JsonValue) {
        ParseResultHolderVtable::<JsonValue>::construct(this, value)
    }
}

impl ParseResultHolderBase {
    pub unsafe fn cast_2<T: Copy>(this: *mut Self) -> *mut T
    where
        ParseResultHolderVtable_3<T>: Id,
    {
        let _cmp: bool = cmp_eq_impl_type_id(*<ParseResultHolderVtable_3<T> as Id>::value().p(), (*this).type_id);
        rt::check!(_cmp, v8_fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut ParseResultHolderVtable_3<T>)).value
    }

    pub unsafe fn cast<T: Copy>(this: *mut Self) -> *mut T
    where
        ParseResultHolderVtable<T>: json_parser::Id,
    {
        let _cmp: bool =
            cmp_eq_impl_type_id(*<ParseResultHolderVtable<T> as json_parser::Id>::value().p(), (*this).type_id);
        rt::check!(_cmp, v8_fatal, c"ParseResultHolder<T>::id == type_id_");
        &raw mut (*(this as *mut ParseResultHolderVtable<T>)).value
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseResult {
    pub value: UniquePtrParseResultHolderBase,
}

impl ParseResult {
    #[inline]
    pub unsafe fn new_move(p1: *mut Self) -> Self {
        Self { value: UniquePtrParseResultHolderBase::new_move(&raw mut (*p1).value) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        UniquePtrParseResultHolderBase::destroy::<(), (), ()>(&raw mut (*this).value);
    }
}

impl New<*mut ParseResult, false, (), (), (), false> for ParseResult {
    #[inline(always)]
    unsafe fn new(p1: *mut Self) -> Self { ParseResult::new_move(p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for ParseResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ParseResult::destroy(this) }
}

impl ParseResult {
    #[inline]
    pub unsafe fn new_2<T: Copy, U: Copy>(x: T) -> Self
    where
        U: Construct<T>,
    {
        Self {
            value: UniquePtrParseResultHolderBase::with_p({
                let p = rt::operator_new(size_of::<U>()) as *mut U;

                <U as Construct<T>>::construct(p, x);
                p
            } as *mut ParseResultHolderBase),
        }
    }

    #[inline]
    pub unsafe fn from_optional<T: Copy>(
        x: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
    ) -> Self
    where
        optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>: rt::Destroy,
        ParseResultHolderVtable<optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>>: Construct_4<T>,
        T: ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
    {
        Self {
            value: {
                rt::temp!(t, optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>);
                UniquePtrParseResultHolderBase::with_p({
                    let p = rt::operator_new(size_of::<
                        ParseResultHolderVtable<optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>>,
                    >())
                        as *mut ParseResultHolderVtable<
                            optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
                        >;

                    <ParseResultHolderVtable<optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>> as Construct_4<T>>::construct(p, {
                    optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::construct_move(t.p(), x);
                    t.live()
                });
                    p
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new_3<T: Copy>(x: *mut T) -> Self
    where
        T: rt::Destroy + ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        ParseResultHolderVtable<T>: Construct_3<T>,
    {
        Self {
            value: {
                rt::temp!(t, T);
                UniquePtrParseResultHolderBase::with_p({
                    let p =
                        rt::operator_new(size_of::<ParseResultHolderVtable<T>>()) as *mut ParseResultHolderVtable<T>;

                    <ParseResultHolderVtable<T> as Construct_3<T>>::construct(p, {
                        <T as ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
                            t.p(),
                            x,
                        );
                        t.live()
                    });
                    p
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn new<T: Copy>(x: *mut T) -> Self
    where
        T: rt::Destroy + New<*mut T, false, (), (), (), false>,
        ParseResultHolderVtable<T>: Construct_2<T>,
    {
        Self {
            value: {
                rt::temp!(t, T);
                UniquePtrParseResultHolderBase::with_p({
                    let p =
                        rt::operator_new(size_of::<ParseResultHolderVtable<T>>()) as *mut ParseResultHolderVtable<T>;

                    <ParseResultHolderVtable<T> as Construct_2<T>>::construct(p, {
                        *t.p() = <T as New<*mut T, false, (), (), (), false>>::new(x);
                        t.live()
                    });
                    p
                } as *mut ParseResultHolderBase)
            },
        }
    }

    #[inline]
    pub unsafe fn cast<T: Copy>(this: *mut Self) -> *mut T
    where
        ParseResultHolderVtable<T>: json_parser::Id,
    {
        ParseResultHolderBase::cast::<T>((*this).value.arrow())
    }

    #[inline]
    pub unsafe fn cast_3<T: Copy>(this: *mut Self) -> *mut T
    where
        ParseResultHolderVtable_3<T>: Id,
    {
        ParseResultHolderBase::cast_2::<T>((*this).value.arrow())
    }

    #[inline]
    pub unsafe fn cast_2<T: Copy>(this: *mut Self) -> *mut T
    where
        ParseResultHolderVtable<T>: json_parser::Id,
    {
        ParseResultHolderBase::cast::<T>((*this).value.arrow())
    }
}

impl rt::Destroy for ParseResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParseResult) { ParseResult::destroy(this) }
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
    pub unsafe fn to_string(ret: *mut basic_string<i8>, this: *const Self) {
        <basic_string<i8>>::construct_with_first_str(ret, (*this).begin, (*this).end, rt::zeroed!(allocator<i8>));
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseResultIterator {
    pub results: VectorParseResult,
    pub i: usize,
    pub matched_input: MatchedInput,
}

impl ParseResultIterator {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorParseResult::destroy_8(&raw mut (*this).results); }

    #[inline]
    pub unsafe fn new(results: *mut VectorParseResult, matched_input: MatchedInput) -> Self {
        Self { results: VectorParseResult::new_move(results), i: 0, matched_input }
    }

    #[inline]
    pub unsafe fn next(this: *mut Self) -> ParseResult {
        let _cmp: bool = cmp_lt_impl_usize((*this).i, VectorParseResult::size(&raw const (*this).results));
        rt::check!(_cmp, v8_fatal, c"i_ < results_.size()");
        ParseResult::new_move(VectorParseResult::index(&raw mut (*this).results, {
            let v = (*this).i;
            (*this).i = v.wrapping_add(1);
            v
        }))
    }

    #[inline]
    pub unsafe fn next_as_2<T: Copy>(this: *mut Self) -> T
    where
        ParseResultHolderVtable_3<T>: Id,
    {
        *ParseResult::cast_3::<T>(&mut rt::scoped(Self::next(this)).0)
    }

    #[inline]
    pub unsafe fn next_as<T: Copy>(this: *mut Self) -> T
    where
        ParseResultHolderVtable<T>: json_parser::Id,
    {
        *ParseResult::cast_2::<T>(&mut rt::scoped(Self::next(this)).0)
    }

    #[inline]
    pub unsafe fn next_as_optional<T: Copy>(
        ret: *mut optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>,
        this: *mut Self,
    ) where
        T: ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        ParseResultHolderVtable<optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>>: json_parser::Id,
    {
        optional_2::<T, __optional_move_base<T, __optional_destruct_base<T>>>::construct_move(
            ret,
            ParseResult::cast_2::<optional_2<T, __optional_move_base<T, __optional_destruct_base<T>>>>(
                &mut rt::scoped(Self::next(this)).0,
            ),
        );
    }

    #[inline]
    pub unsafe fn next_as_3<T: Copy>(ret: *mut T, this: *mut Self)
    where
        T: ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>,
        ParseResultHolderVtable<T>: json_parser::Id,
    {
        <T as ConstructCopy<*mut T, 0, (), (), (), (), (), (), (), (), (), (), 0>>::construct_copy(
            ret,
            ParseResult::cast_2::<T>(&mut rt::scoped(Self::next(this)).0),
        );
    }

    #[inline]
    pub unsafe fn next_as_4<T: Copy>(ret: *mut T, this: *mut Self)
    where
        T: New<*mut T, false, (), (), (), false>,
        ParseResultHolderVtable<T>: json_parser::Id,
    {
        *ret = {
            <T as New<*mut T, false, (), (), (), false>>::new(ParseResult::cast_2::<T>(
                &mut rt::scoped(Self::next(this)).0,
            ))
        };
    }

    #[inline]
    pub unsafe fn has_next(this: *const Self) -> bool {
        (*this).i < VectorParseResult::size(&raw const (*this).results)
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
    pub token_symbols: VectorSymbolPtrAllocator,
    pub token_contents: VectorMatchedInput,
}

impl LexerResult {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { token_symbols: VectorSymbolPtrAllocator::new(), token_contents: VectorMatchedInput::new() }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorMatchedInput::destroy_3(&raw mut (*this).token_contents);
        VectorSymbolPtrAllocator::destroy_3(&raw mut (*this).token_symbols);
    }
}

impl rt::Destroy for LexerResult {
    #[inline(always)]
    unsafe fn destroy(this: *mut LexerResult) { LexerResult::destroy(this) }
}

#[inline]
pub unsafe fn default_action(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    if !ParseResultIterator::has_next(child_results) {
        *ret = optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_nullopt_t(NULLOPT);
        return;
    }
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResultIterator::next(child_results)).0,
        )
    };
}

#[inline]
pub unsafe fn as_singleton_vector_make_bit_field_struct_declaration()
-> Option<unsafe fn(*mut optional_2<ParseResult, OptionalMoveBaseParseResult>, *mut ParseResultIterator)> {
    AsSingletonVectorClosure::to_fn_make_bit_field_struct_declaration(&AsSingletonVectorClosure { _empty: 0 })
}

#[inline]
pub unsafe fn as_singleton_vector_make_cpp_include_declaration()
-> Option<unsafe fn(*mut optional_2<ParseResult, OptionalMoveBaseParseResult>, *mut ParseResultIterator)> {
    AsSingletonVectorClosure::to_fn_make_cpp_include_declaration(&AsSingletonVectorClosure { _empty: 0 })
}

#[inline]
pub unsafe fn as_singleton_vector_make_extern_const_declaration()
-> Option<unsafe fn(*mut optional_2<ParseResult, OptionalMoveBaseParseResult>, *mut ParseResultIterator)> {
    AsSingletonVectorClosure::to_fn_make_extern_const_declaration(&AsSingletonVectorClosure { _empty: 0 })
}

#[inline]
pub unsafe fn as_singleton_vector_make_external_runtime()
-> Option<unsafe fn(*mut optional_2<ParseResult, OptionalMoveBaseParseResult>, *mut ParseResultIterator)> {
    AsSingletonVectorClosure::to_fn_make_external_runtime(&AsSingletonVectorClosure { _empty: 0 })
}

#[inline]
pub unsafe fn as_singleton_vector_make_intrinsic_declaration()
-> Option<unsafe fn(*mut optional_2<ParseResult, OptionalMoveBaseParseResult>, *mut ParseResultIterator)> {
    AsSingletonVectorClosure::to_fn_make_intrinsic_declaration(&AsSingletonVectorClosure { _empty: 0 })
}

#[inline]
pub unsafe fn as_singleton_vector_make_namespace_declaration()
-> Option<unsafe fn(*mut optional_2<ParseResult, OptionalMoveBaseParseResult>, *mut ParseResultIterator)> {
    AsSingletonVectorClosure::to_fn_make_namespace_declaration(&AsSingletonVectorClosure { _empty: 0 })
}

#[inline]
pub unsafe fn as_singleton_vector_make_struct_declaration()
-> Option<unsafe fn(*mut optional_2<ParseResult, OptionalMoveBaseParseResult>, *mut ParseResultIterator)> {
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
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        Self::call_make_intrinsic_declaration(ret, std::ptr::null::<Self>(), child_results);
    }

    #[inline]
    pub unsafe fn __invoke_make_extern_const_declaration(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        Self::call_make_extern_const_declaration(ret, std::ptr::null::<Self>(), child_results);
    }

    #[inline]
    pub unsafe fn __invoke_make_struct_declaration(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        Self::call_make_struct_declaration(ret, std::ptr::null::<Self>(), child_results);
    }

    #[inline]
    pub unsafe fn __invoke_make_cpp_include_declaration(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        Self::call_make_cpp_include_declaration(ret, std::ptr::null::<Self>(), child_results);
    }

    #[inline]
    pub unsafe fn __invoke_make_bit_field_struct_declaration(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        Self::call_make_bit_field_struct_declaration(ret, std::ptr::null::<Self>(), child_results);
    }

    #[inline]
    pub unsafe fn __invoke_make_external_runtime(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        Self::call_make_external_runtime(ret, std::ptr::null::<Self>(), child_results);
    }

    #[inline]
    pub unsafe fn __invoke_make_namespace_declaration(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        Self::call_make_namespace_declaration(ret, std::ptr::null::<Self>(), child_results);
    }

    #[inline]
    pub unsafe fn to_fn_make_namespace_declaration(
        this: *const Self,
    ) -> Option<unsafe fn(*mut optional_2<ParseResult, OptionalMoveBaseParseResult>, *mut ParseResultIterator)> {
        Some(Self::__invoke_make_namespace_declaration)
    }

    #[inline]
    pub unsafe fn to_fn_make_cpp_include_declaration(
        this: *const Self,
    ) -> Option<unsafe fn(*mut optional_2<ParseResult, OptionalMoveBaseParseResult>, *mut ParseResultIterator)> {
        Some(Self::__invoke_make_cpp_include_declaration)
    }

    #[inline]
    pub unsafe fn to_fn_make_bit_field_struct_declaration(
        this: *const Self,
    ) -> Option<unsafe fn(*mut optional_2<ParseResult, OptionalMoveBaseParseResult>, *mut ParseResultIterator)> {
        Some(Self::__invoke_make_bit_field_struct_declaration)
    }

    #[inline]
    pub unsafe fn to_fn_make_external_runtime(
        this: *const Self,
    ) -> Option<unsafe fn(*mut optional_2<ParseResult, OptionalMoveBaseParseResult>, *mut ParseResultIterator)> {
        Some(Self::__invoke_make_external_runtime)
    }

    #[inline]
    pub unsafe fn to_fn_make_intrinsic_declaration(
        this: *const Self,
    ) -> Option<unsafe fn(*mut optional_2<ParseResult, OptionalMoveBaseParseResult>, *mut ParseResultIterator)> {
        Some(Self::__invoke_make_intrinsic_declaration)
    }

    #[inline]
    pub unsafe fn to_fn_make_extern_const_declaration(
        this: *const Self,
    ) -> Option<unsafe fn(*mut optional_2<ParseResult, OptionalMoveBaseParseResult>, *mut ParseResultIterator)> {
        Some(Self::__invoke_make_extern_const_declaration)
    }

    #[inline]
    pub unsafe fn to_fn_make_struct_declaration(
        this: *const Self,
    ) -> Option<unsafe fn(*mut optional_2<ParseResult, OptionalMoveBaseParseResult>, *mut ParseResultIterator)> {
        Some(Self::__invoke_make_struct_declaration)
    }

    #[inline]
    pub unsafe fn call_make_namespace_declaration(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        this: *const Self,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, optional_2<ParseResult, OptionalMoveBaseParseResult>);
        make_namespace_declaration(result, child_results);
        let _result = rt::guard(result);
        if !optional_2::<ParseResult, OptionalMoveBaseParseResult>::to_bool(result) {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::construct_move_optional_move_3(ret, result);
            return;
        }
        *ret = {
            let mut t = rt::room!([*mut Declaration; 1]);
            rt::temp!(t_2, VectorDeclarationPtrAllocator);
            rt::temp!(t_3, ParseResult);
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
                *t_3.p() = ParseResult::new::<VectorDeclarationPtrAllocator>({
                    VectorDeclarationPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Declaration> {
                            __begin: {
                                t = [*ParseResult::cast::<*mut Declaration>(optional_2::<
                                    ParseResult,
                                    OptionalMoveBaseParseResult,
                                >::deref_mut(
                                    result
                                ))];
                                &raw const t
                            } as *const *mut Declaration,
                            __size: 1,
                        },
                    );
                    t_2.live()
                });
                t_3.live()
            })
        };
    }

    #[inline]
    pub unsafe fn call_make_cpp_include_declaration(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        this: *const Self,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, optional_2<ParseResult, OptionalMoveBaseParseResult>);
        make_cpp_include_declaration(result, child_results);
        let _result = rt::guard(result);
        if !optional_2::<ParseResult, OptionalMoveBaseParseResult>::to_bool(result) {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::construct_move_optional_move_3(ret, result);
            return;
        }
        *ret = {
            let mut t = rt::room!([*mut Declaration; 1]);
            rt::temp!(t_2, VectorDeclarationPtrAllocator);
            rt::temp!(t_3, ParseResult);
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
                *t_3.p() = ParseResult::new::<VectorDeclarationPtrAllocator>({
                    VectorDeclarationPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Declaration> {
                            __begin: {
                                t = [*ParseResult::cast::<*mut Declaration>(optional_2::<
                                    ParseResult,
                                    OptionalMoveBaseParseResult,
                                >::deref_mut(
                                    result
                                ))];
                                &raw const t
                            } as *const *mut Declaration,
                            __size: 1,
                        },
                    );
                    t_2.live()
                });
                t_3.live()
            })
        };
    }

    #[inline]
    pub unsafe fn call_make_bit_field_struct_declaration(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        this: *const Self,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, optional_2<ParseResult, OptionalMoveBaseParseResult>);
        make_bit_field_struct_declaration(result, child_results);
        let _result = rt::guard(result);
        if !optional_2::<ParseResult, OptionalMoveBaseParseResult>::to_bool(result) {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::construct_move_optional_move_3(ret, result);
            return;
        }
        *ret = {
            let mut t = rt::room!([*mut Declaration; 1]);
            rt::temp!(t_2, VectorDeclarationPtrAllocator);
            rt::temp!(t_3, ParseResult);
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
                *t_3.p() = ParseResult::new::<VectorDeclarationPtrAllocator>({
                    VectorDeclarationPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Declaration> {
                            __begin: {
                                t = [*ParseResult::cast::<*mut Declaration>(optional_2::<
                                    ParseResult,
                                    OptionalMoveBaseParseResult,
                                >::deref_mut(
                                    result
                                ))];
                                &raw const t
                            } as *const *mut Declaration,
                            __size: 1,
                        },
                    );
                    t_2.live()
                });
                t_3.live()
            })
        };
    }

    #[inline]
    pub unsafe fn call_make_external_runtime(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        this: *const Self,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, optional_2<ParseResult, OptionalMoveBaseParseResult>);
        make_external_runtime(result, child_results);
        let _result = rt::guard(result);
        if !optional_2::<ParseResult, OptionalMoveBaseParseResult>::to_bool(result) {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::construct_move_optional_move_3(ret, result);
            return;
        }
        *ret = {
            let mut t = rt::room!([*mut Declaration; 1]);
            rt::temp!(t_2, VectorDeclarationPtrAllocator);
            rt::temp!(t_3, ParseResult);
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
                *t_3.p() = ParseResult::new::<VectorDeclarationPtrAllocator>({
                    VectorDeclarationPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Declaration> {
                            __begin: {
                                t = [*ParseResult::cast::<*mut Declaration>(optional_2::<
                                    ParseResult,
                                    OptionalMoveBaseParseResult,
                                >::deref_mut(
                                    result
                                ))];
                                &raw const t
                            } as *const *mut Declaration,
                            __size: 1,
                        },
                    );
                    t_2.live()
                });
                t_3.live()
            })
        };
    }

    #[inline]
    pub unsafe fn call_make_intrinsic_declaration(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        this: *const Self,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, optional_2<ParseResult, OptionalMoveBaseParseResult>);
        make_intrinsic_declaration(result, child_results);
        let _result = rt::guard(result);
        if !optional_2::<ParseResult, OptionalMoveBaseParseResult>::to_bool(result) {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::construct_move_optional_move_3(ret, result);
            return;
        }
        *ret = {
            let mut t = rt::room!([*mut Declaration; 1]);
            rt::temp!(t_2, VectorDeclarationPtrAllocator);
            rt::temp!(t_3, ParseResult);
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
                *t_3.p() = ParseResult::new::<VectorDeclarationPtrAllocator>({
                    VectorDeclarationPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Declaration> {
                            __begin: {
                                t = [*ParseResult::cast::<*mut Declaration>(optional_2::<
                                    ParseResult,
                                    OptionalMoveBaseParseResult,
                                >::deref_mut(
                                    result
                                ))];
                                &raw const t
                            } as *const *mut Declaration,
                            __size: 1,
                        },
                    );
                    t_2.live()
                });
                t_3.live()
            })
        };
    }

    #[inline]
    pub unsafe fn call_make_extern_const_declaration(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        this: *const Self,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, optional_2<ParseResult, OptionalMoveBaseParseResult>);
        make_extern_const_declaration(result, child_results);
        let _result = rt::guard(result);
        if !optional_2::<ParseResult, OptionalMoveBaseParseResult>::to_bool(result) {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::construct_move_optional_move_3(ret, result);
            return;
        }
        *ret = {
            let mut t = rt::room!([*mut Declaration; 1]);
            rt::temp!(t_2, VectorDeclarationPtrAllocator);
            rt::temp!(t_3, ParseResult);
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
                *t_3.p() = ParseResult::new::<VectorDeclarationPtrAllocator>({
                    VectorDeclarationPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Declaration> {
                            __begin: {
                                t = [*ParseResult::cast::<*mut Declaration>(optional_2::<
                                    ParseResult,
                                    OptionalMoveBaseParseResult,
                                >::deref_mut(
                                    result
                                ))];
                                &raw const t
                            } as *const *mut Declaration,
                            __size: 1,
                        },
                    );
                    t_2.live()
                });
                t_3.live()
            })
        };
    }

    #[inline]
    pub unsafe fn call_make_struct_declaration(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        this: *const Self,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, optional_2<ParseResult, OptionalMoveBaseParseResult>);
        make_struct_declaration(result, child_results);
        let _result = rt::guard(result);
        if !optional_2::<ParseResult, OptionalMoveBaseParseResult>::to_bool(result) {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::construct_move_optional_move_3(ret, result);
            return;
        }
        *ret = {
            let mut t = rt::room!([*mut Declaration; 1]);
            rt::temp!(t_2, VectorDeclarationPtrAllocator);
            rt::temp!(t_3, ParseResult);
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
                *t_3.p() = ParseResult::new::<VectorDeclarationPtrAllocator>({
                    VectorDeclarationPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Declaration> {
                            __begin: {
                                t = [*ParseResult::cast::<*mut Declaration>(optional_2::<
                                    ParseResult,
                                    OptionalMoveBaseParseResult,
                                >::deref_mut(
                                    result
                                ))];
                                &raw const t
                            } as *const *mut Declaration,
                            __size: 1,
                        },
                    );
                    t_2.live()
                });
                t_3.live()
            })
        };
    }
}

/// A rule of the context-free grammar. Each rule can have an action attached to
/// it, which is executed after the parsing is finished.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rule {
    pub left_hand_side: *mut Symbol,
    pub right_hand_side: VectorSymbolPtrAllocator,
    pub action: Option<unsafe fn(*mut optional_2<ParseResult, OptionalMoveBaseParseResult>, *mut ParseResultIterator)>,
}

impl Rule {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).left_hand_side = (*p1).left_hand_side;
        VectorSymbolPtrAllocator::construct_copy_2(&raw mut (*this).right_hand_side, &raw const (*p1).right_hand_side);
        (*this).action = (*p1).action;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorSymbolPtrAllocator::destroy_3(&raw mut (*this).right_hand_side); }
}

impl ConstructCopy<*const Rule, 0, (), (), (), (), (), (), (), (), (), (), 0> for Rule {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { Rule::construct_copy(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for Rule {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Rule::destroy(this) }
}

impl Rule {
    #[inline]
    pub unsafe fn new(
        right_hand_side: *mut VectorSymbolPtrAllocator,
        action: Option<unsafe fn(*mut optional_2<ParseResult, OptionalMoveBaseParseResult>, *mut ParseResultIterator)>,
    ) -> Self {
        Self {
            left_hand_side: std::ptr::null_mut::<Symbol>(),
            right_hand_side: VectorSymbolPtrAllocator::new_move(right_hand_side),
            action,
        }
    }

    #[inline]
    pub unsafe fn left(this: *const Self) -> *mut Symbol { (*this).left_hand_side }

    #[inline]
    pub unsafe fn right(this: *const Self) -> *const VectorSymbolPtrAllocator { &raw const (*this).right_hand_side }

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
    pub rules: VectorRuleUniquePtrAllocator,
}

impl Symbol {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorRuleUniquePtrAllocator::destroy_15(&raw mut (*this).rules); }
}

impl Destroy<(), (), (), 0, 0, 0> for Symbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Symbol::destroy(this) }
}

impl Symbol {
    #[inline]
    pub unsafe fn new() -> Self { Self { rules: VectorRuleUniquePtrAllocator::new() } }

    #[inline]
    pub unsafe fn construct(this: *mut Self, rules: initializer_list<Rule>) {
        (*this).rules = VectorRuleUniquePtrAllocator::new();

        Self::assign(this, rules);
    }

    #[inline]
    pub unsafe fn is_terminal(this: *const Self) -> bool {
        VectorRuleUniquePtrAllocator::empty(&raw const (*this).rules)
    }

    #[inline]
    pub unsafe fn rule(this: *const Self, index: usize) -> *mut Rule {
        (*VectorRuleUniquePtrAllocator::index_const(&raw const (*this).rules, index)).get()
    }

    #[inline]
    pub unsafe fn rule_number(this: *const Self) -> usize {
        VectorRuleUniquePtrAllocator::size(&raw const (*this).rules)
    }

    #[inline]
    pub unsafe fn add_rule(this: *mut Self, rule: *const Rule) {
        VectorRuleUniquePtrAllocator::push_back_move_move_9(
            &raw mut (*this).rules,
            &mut rt::scoped(make_unique_with_args_3::<*const Rule, Rule>(rule)).0,
        );
        Rule::set_left_hand_side((*VectorRuleUniquePtrAllocator::back(&raw mut (*this).rules)).arrow(), this);
    }
}

impl rt::Destroy for Symbol {
    #[inline(always)]
    unsafe fn destroy(this: *mut Symbol) { Symbol::destroy(this) }
}

impl scope::New for Symbol {
    #[inline(always)]
    unsafe fn new() -> Self { Symbol::new() }
}

impl ConstructCopy<initializer_list<Rule>, 0, (), (), (), (), (), (), (), (), (), (), 0> for Symbol {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, rules: initializer_list<Rule>) { Symbol::construct(this, rules) }
}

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
        (*this).mark == VectorSymbolPtrAllocator::size(Self::right(this))
    }

    /// The symbol right after the mark is expected at {pos} for this item to
    /// advance.
    #[inline]
    pub unsafe fn next_symbol(this: *const Self) -> *mut Symbol {
        *VectorSymbolPtrAllocator::index_const(Self::right(this), (*this).mark)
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
            VectorMatchedInput::index_const(&raw const (*tokens).token_contents, (*this).start);
        let end: *const MatchedInput = if (*this).start == (*this).pos {
            VectorMatchedInput::index_const(&raw const (*tokens).token_contents, (*this).start)
        } else {
            VectorMatchedInput::index_const(&raw const (*tokens).token_contents, (*this).pos.wrapping_sub(1))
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
    pub unsafe fn right(this: *const Self) -> *const VectorSymbolPtrAllocator { Rule::right((*this).rule) }

    #[inline]
    pub unsafe fn pos(this: *const Self) -> usize { (*this).pos }

    #[inline]
    pub unsafe fn start(this: *const Self) -> usize { (*this).start }
}

impl Eq for Item {
    #[inline(always)]
    unsafe fn eq(this: *const Self, other: *const Self) -> bool { Item::eq(this, other) }
}

impl HashValue for *const Item {
    #[inline(always)]
    unsafe fn hash_value(i: Self) -> usize { hash_value(i) }
}

impl Symbol {
    #[inline]
    pub unsafe fn run_action(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        this: *mut Self,
        item: *const Item,
        tokens: *const LexerResult,
    ) {
        rt::ok!(Rule::run_action(ret, Item::rule(item), item, tokens));
    }
}

#[inline]
pub unsafe fn parse_tokens(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    start: *mut Symbol,
    tokens: *const LexerResult,
) {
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
        MapSymbolString::destroy_10(&raw mut (*this).keywords);
        MapSymbolFn::destroy_2(&raw mut (*this).patterns);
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
        MapSymbolFn::index_2(&raw mut (*this).patterns, &raw const pattern)
    }

    #[inline]
    pub unsafe fn token(this: *mut Self, keyword: *const basic_string<i8>) -> *mut Symbol {
        MapSymbolString::index_string(&raw mut (*this).keywords, keyword)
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
    pub generated_symbols: VectorSymbolUniquePtrAllocator,
    pub start: *mut Symbol,
}

impl Grammar {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorSymbolUniquePtrAllocator::destroy_15(&raw mut (*this).generated_symbols);
        Lexer::destroy(&raw mut (*this).lexer);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, start: *mut Symbol) {
        Lexer::construct(&raw mut (*this).lexer);

        (*this).generated_symbols = VectorSymbolUniquePtrAllocator::new();
        (*this).start = start;
    }

    #[inline]
    pub unsafe fn parse(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        this: *mut Self,
        input: *const basic_string<i8>,
    ) {
        rt::local!(tokens, LexerResult);
        rt::ok!(Lexer::run_lexer(tokens, Self::lexer(this), input));
        let _tokens = rt::guard(tokens);
        rt::ok!(parse_tokens(ret, (*this).start, tokens));
    }

    #[inline]
    pub unsafe fn parse_symbol(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        this: *mut Self,
        start: *mut Symbol,
        input: *const basic_string<i8>,
        origin: SourcePosition,
    ) {
        rt::local!(tokens, LexerResult);
        rt::ok!(Lexer::run_lexer_with_origin(tokens, Self::lexer(this), input, origin));
        let _tokens = rt::guard(tokens);
        rt::ok!(parse_tokens(ret, start, tokens));
    }

    #[inline]
    pub unsafe fn token(this: *mut Self, s: *const basic_string<i8>) -> *mut Symbol {
        Lexer::token(&raw mut (*this).lexer, s)
    }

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
        rt::scoped!(UniquePtrSymbol, symbol = make_unique_with_args_3::<initializer_list<Rule>, Symbol>(rules));
        let result: *mut Symbol = symbol.get();
        VectorSymbolUniquePtrAllocator::push_back_move_move_9(&raw mut (*this).generated_symbols, &raw mut symbol);
        result
    }

    /// The action MatchInput() produces the input matched by the rule as
    /// result.
    #[inline]
    pub unsafe fn yield_matched_input(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, ParseResult);
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
                *t_2.p() = ParseResult::new_3::<basic_string<i8>>({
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
    pub unsafe fn sequence(this: *mut Self, symbols: *mut VectorSymbolPtrAllocator) -> *mut Symbol {
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: &rt::scoped([Rule::new(
                    &mut rt::scoped(VectorSymbolPtrAllocator::new_move(symbols)).0,
                    Some(default_action),
                )])
                .0 as *const [Rule; 1] as *const Rule,
                __size: 1,
            },
        )
    }

    #[inline]
    pub unsafe fn yield_integral_constant_no_value(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new_2::<bool, ParseResultHolderVtable_3<bool>>(false)).0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_integral_constant_value(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new_2::<bool, ParseResultHolderVtable_3<bool>>(true)).0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_integral_constant_decrement(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new_2::<
                    IncrementDecrementOperator,
                    ParseResultHolderVtable_3<IncrementDecrementOperator>,
                >(IncrementDecrementOperator::Decrement))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_integral_constant_increment(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new_2::<
                    IncrementDecrementOperator,
                    ParseResultHolderVtable_3<IncrementDecrementOperator>,
                >(IncrementDecrementOperator::Increment))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_i32(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new_2::<optional<i32>, ParseResultHolderVtable_3<optional<i32>>>(
                    optional::<i32>::new_2(),
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_string_optional(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::from_optional::<basic_string<i8>>(
                    &mut rt::scoped(OptionalStringBasicString::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_type_expression_ptr_vector_optional(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new_3::<
                    optional_2<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>,
                >(
                    &mut rt::scoped(optional_2::<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>::new())
                        .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_annotation_parameter(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::from_optional::<AnnotationParameter>(
                    &mut rt::scoped(optional_2::<AnnotationParameter, OptionalMoveBaseAnnotationParameter>::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_class_body(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new_2::<
                    optional<*mut ClassBody>,
                    ParseResultHolderVtable<optional<*mut ClassBody>>,
                >(optional::<*mut ClassBody>::new_4()))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_expression_ptr_optional(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new_2::<
                    optional<*mut Expression>,
                    ParseResultHolderVtable<optional<*mut Expression>>,
                >(optional::<*mut Expression>::new_4()))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_identifier(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new_2::<
                    optional<*mut Identifier>,
                    ParseResultHolderVtable<optional<*mut Identifier>>,
                >(optional::<*mut Identifier>::new_4()))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_implicit_parameters(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(
                    ParseResult::new_3::<optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters>>(
                        &mut rt::scoped(optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::new()).0,
                    ),
                )
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_statement_ptr_optional(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new_2::<
                    optional<*mut Statement>,
                    ParseResultHolderVtable<optional<*mut Statement>>,
                >(optional::<*mut Statement>::new_4()))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_type_expression_ptr_optional(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new_2::<
                    optional<*mut TypeExpression>,
                    ParseResultHolderVtable<optional<*mut TypeExpression>>,
                >(optional::<*mut TypeExpression>::new_4()))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_string_pair_vector(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorStringPairAllocatorJsonValue_2>(
                    &mut rt::scoped(VectorStringPairAllocatorJsonValue_2::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_string_vector(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorStringAllocator>(
                    &mut rt::scoped(VectorStringAllocator::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_declaration_ptr_vector_vector(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorDeclarationPtrVectorAllocator>(
                    &mut rt::scoped(VectorDeclarationPtrVectorAllocator::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_annotation(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorAnnotation>(&mut rt::scoped(VectorAnnotation::new()).0)).0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_bit_field_declaration(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorBitFieldDeclaration>(
                    &mut rt::scoped(VectorBitFieldDeclaration::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_class_field_expression(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorClassFieldExpression>(
                    &mut rt::scoped(VectorClassFieldExpression::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_declaration_ptr_vector(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorDeclarationPtrAllocator>(
                    &mut rt::scoped(VectorDeclarationPtrAllocator::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_expression_ptr_vector(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorExpressionPtrAllocator_2>(
                    &mut rt::scoped(VectorExpressionPtrAllocator_2::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_generic_parameters(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorGenericParameter>(
                    &mut rt::scoped(VectorGenericParameter::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_label_and_types_vector(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorLabelAndTypes>(&mut rt::scoped(VectorLabelAndTypes::new()).0))
                    .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_name_and_expression(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorNameAndExpression>(
                    &mut rt::scoped(VectorNameAndExpression::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_name_and_type_expression(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorNameAndTypeExpression>(
                    &mut rt::scoped(VectorNameAndTypeExpression::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_statement_ptr_vector(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorStatementPtrAllocator_2>(
                    &mut rt::scoped(VectorStatementPtrAllocator_2::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_struct_field_expression(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorStructFieldExpression>(
                    &mut rt::scoped(VectorStructFieldExpression::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_try_handler(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorTryHandler>(&mut rt::scoped(VectorTryHandler::new()).0)).0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_type_expression_ptr_vector(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorTypeExpression>(
                    &mut rt::scoped(VectorTypeExpression::new()).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_json_array(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorJsonValue_2>(&mut rt::scoped(VectorJsonValue_2::new()).0)).0,
            )
        };
    }

    #[inline]
    pub unsafe fn yield_default_value_parameter_list(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        *ret = {
            rt::temp!(t, ParameterList);
            rt::temp!(t_2, ParseResult);
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
                *t_2.p() = ParseResult::new_3::<ParameterList>({
                    {
                        let v = t.p();
                        (*v).names = VectorIdentifier_2::new();

                        (*v).types = VectorTypeExpression::new();

                        (*v).implicit_kind = ImplicitKind::NoImplicit;
                        (*v).implicit_kind_pos = SourcePosition::invalid();
                        (*v).implicit_count = 0;
                        (*v).has_varargs = false;
                        <basic_string<i8>>::construct_with_s(
                            &raw mut (*v).arguments_variable,
                            rt::EMPTY.as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                    }
                    t.live()
                });
                t_2.live()
            })
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_i32(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let result: optional<i32> = optional::<i32>::from_v(ParseResultIterator::next_as_2::<i32>(child_results));
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new_2::<optional<i32>, ParseResultHolderVtable_3<optional<i32>>>(result))
                    .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_string_optional(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, OptionalStringBasicString);
        {
            rt::temp!(t, basic_string<i8>);
            OptionalStringBasicString::construct_from_v(result, {
                ParseResultIterator::next_as_3::<basic_string<i8>>(t.p(), child_results);
                t.live()
            });
        }
        let _result = rt::guard(result);
        *ret = {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, ParseResult);
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
                *t_2.p() = ParseResult::from_optional::<basic_string<i8>>({
                    OptionalStringBasicString::construct_move(t.p(), result);
                    t.live()
                });
                t_2.live()
            })
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_string_pair_vector(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(VectorStringPairAllocatorJsonValue_2);
        ParseResultIterator::next_as_4::<VectorStringPairAllocatorJsonValue_2>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorStringPairAllocatorJsonValue_2>(
                    &mut rt::scoped(VectorStringPairAllocatorJsonValue_2::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_string_vector(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(VectorStringAllocator);
        ParseResultIterator::next_as_4::<VectorStringAllocator>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorStringAllocator>(
                    &mut rt::scoped(VectorStringAllocator::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_declaration_ptr_vector_vector(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(VectorDeclarationPtrVectorAllocator);
        ParseResultIterator::next_as_4::<VectorDeclarationPtrVectorAllocator>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorDeclarationPtrVectorAllocator>(
                    &mut rt::scoped(VectorDeclarationPtrVectorAllocator::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_annotation(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(VectorAnnotation);
        ParseResultIterator::next_as_4::<VectorAnnotation>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorAnnotation>(
                    &mut rt::scoped(VectorAnnotation::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_bit_field_declaration(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(VectorBitFieldDeclaration);
        ParseResultIterator::next_as_4::<VectorBitFieldDeclaration>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorBitFieldDeclaration>(
                    &mut rt::scoped(VectorBitFieldDeclaration::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_class_field_expression(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(VectorClassFieldExpression);
        ParseResultIterator::next_as_4::<VectorClassFieldExpression>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorClassFieldExpression>(
                    &mut rt::scoped(VectorClassFieldExpression::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_declaration_ptr_vector(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(VectorDeclarationPtrAllocator);
        ParseResultIterator::next_as_4::<VectorDeclarationPtrAllocator>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorDeclarationPtrAllocator>(
                    &mut rt::scoped(VectorDeclarationPtrAllocator::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_expression_ptr_vector(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(VectorExpressionPtrAllocator_2);
        ParseResultIterator::next_as_4::<VectorExpressionPtrAllocator_2>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorExpressionPtrAllocator_2>(
                    &mut rt::scoped(VectorExpressionPtrAllocator_2::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_generic_parameters(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(VectorGenericParameter);
        ParseResultIterator::next_as_4::<VectorGenericParameter>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorGenericParameter>(
                    &mut rt::scoped(VectorGenericParameter::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_label_and_types_vector(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(VectorLabelAndTypes);
        ParseResultIterator::next_as_4::<VectorLabelAndTypes>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorLabelAndTypes>(
                    &mut rt::scoped(VectorLabelAndTypes::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_name_and_expression(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(VectorNameAndExpression);
        ParseResultIterator::next_as_4::<VectorNameAndExpression>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorNameAndExpression>(
                    &mut rt::scoped(VectorNameAndExpression::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_name_and_type_expression(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(VectorNameAndTypeExpression);
        ParseResultIterator::next_as_4::<VectorNameAndTypeExpression>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorNameAndTypeExpression>(
                    &mut rt::scoped(VectorNameAndTypeExpression::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_statement_ptr_vector(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(VectorStatementPtrAllocator_2);
        ParseResultIterator::next_as_4::<VectorStatementPtrAllocator_2>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorStatementPtrAllocator_2>(
                    &mut rt::scoped(VectorStatementPtrAllocator_2::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_struct_field_expression(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(VectorStructFieldExpression);
        ParseResultIterator::next_as_4::<VectorStructFieldExpression>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorStructFieldExpression>(
                    &mut rt::scoped(VectorStructFieldExpression::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_try_handler(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(VectorTryHandler);
        ParseResultIterator::next_as_4::<VectorTryHandler>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorTryHandler>(
                    &mut rt::scoped(VectorTryHandler::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_type_expression_ptr_vector_optional(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(optional_2<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>, result = {
            rt::temp!(t, VectorTypeExpression);
            optional_2::<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>::from_v({
                ParseResultIterator::next_as_4::<VectorTypeExpression>(t.p(), child_results);
                t.live()
            })
        });
        *ret = {
            rt::temp!(t, optional_2<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>);
            rt::temp!(t_2, ParseResult);
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
                *t_2.p() = ParseResult::new_3::<
                    optional_2<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>,
                >({
                    optional_2::<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>::construct_move_optional_move_3(t.p(), &raw mut result);
                    t.live()
                });
                t_2.live()
            })
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_type_expression_ptr_vector(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(VectorTypeExpression);
        ParseResultIterator::next_as_4::<VectorTypeExpression>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorTypeExpression>(
                    &mut rt::scoped(VectorTypeExpression::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_json_array(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(VectorJsonValue_2);
        ParseResultIterator::next_as_4::<VectorJsonValue_2>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorJsonValue_2>(
                    &mut rt::scoped(VectorJsonValue_2::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_annotation_parameter(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        rt::local!(result, optional_2<AnnotationParameter, OptionalMoveBaseAnnotationParameter>);
        {
            rt::temp!(t, AnnotationParameter);
            optional_2::<AnnotationParameter, OptionalMoveBaseAnnotationParameter>::construct_from_v(result, {
                ParseResultIterator::next_as_3::<AnnotationParameter>(t.p(), child_results);
                t.live()
            });
        }
        let _result = rt::guard(result);
        *ret = {
            rt::temp!(t, optional_2<AnnotationParameter, OptionalMoveBaseAnnotationParameter>);
            rt::temp!(t_2, ParseResult);
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
                *t_2.p() = ParseResult::from_optional::<AnnotationParameter>({
                    optional_2::<AnnotationParameter, OptionalMoveBaseAnnotationParameter>::construct_move(
                        t.p(),
                        result,
                    );
                    t.live()
                });
                t_2.live()
            })
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_expression_ptr_optional(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let result: optional<*mut Expression> =
            optional::<*mut Expression>::from_v(ParseResultIterator::next_as::<*mut Expression>(child_results));
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new_2::<
                    optional<*mut Expression>,
                    ParseResultHolderVtable<optional<*mut Expression>>,
                >(result))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_identifier(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let result: optional<*mut Identifier> =
            optional::<*mut Identifier>::from_v(ParseResultIterator::next_as::<*mut Identifier>(child_results));
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new_2::<
                    optional<*mut Identifier>,
                    ParseResultHolderVtable<optional<*mut Identifier>>,
                >(result))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_implicit_parameters(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters>, result = {
            rt::temp!(t, ImplicitParameters);
            optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::from_v({
                ParseResultIterator::next_as_4::<ImplicitParameters>(t.p(), child_results);
                t.live()
            })
        });
        *ret = {
            rt::temp!(t, optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters>);
            rt::temp!(t_2, ParseResult);
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
                *t_2.p() = ParseResult::new_3::<optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters>>({
                    optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::construct_move_optional_move_3(t.p(), &raw mut result);
                    t.live()
                });
                t_2.live()
            })
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_parameter_list(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut result = rt::room!(ParameterList);
        ParseResultIterator::next_as_3::<ParameterList>(&raw mut result, child_results);
        let _result = rt::guard(&raw mut result);
        *ret = {
            rt::temp!(t, ParameterList);
            rt::temp!(t_2, ParseResult);
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
                *t_2.p() = ParseResult::new_3::<ParameterList>({
                    ParameterList::construct_move(t.p(), &raw mut result);
                    t.live()
                });
                t_2.live()
            })
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_statement_ptr_optional(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let result: optional<*mut Statement> =
            optional::<*mut Statement>::from_v(ParseResultIterator::next_as::<*mut Statement>(child_results));
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new_2::<
                    optional<*mut Statement>,
                    ParseResultHolderVtable<optional<*mut Statement>>,
                >(result))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn cast_parse_result_type_expression_ptr_optional(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let result: optional<*mut TypeExpression> =
            optional::<*mut TypeExpression>::from_v(ParseResultIterator::next_as::<*mut TypeExpression>(child_results));
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new_2::<
                    optional<*mut TypeExpression>,
                    ParseResultHolderVtable<optional<*mut TypeExpression>>,
                >(result))
                .0,
            )
        };
    }

    /// Try to parse {s} and return the result of type {Result} casted to {T}.
    /// Otherwise, the result is a default-constructed {T}.
    #[inline]
    pub unsafe fn try_or_default_i32(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_i32),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_i32),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_string_optional(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_string_optional),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_string_optional),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_type_expression_ptr_vector_optional(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_type_expression_ptr_vector_optional),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_type_expression_ptr_vector_optional),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_annotation_parameter(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_annotation_parameter),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_annotation_parameter),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_expression_ptr_optional(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_expression_ptr_optional),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_expression_ptr_optional),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_identifier(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_identifier),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_identifier),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_implicit_parameters(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_implicit_parameters),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_implicit_parameters),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_statement_ptr_optional(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_statement_ptr_optional),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_statement_ptr_optional),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_type_expression_ptr_optional(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_type_expression_ptr_optional),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_type_expression_ptr_optional),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_string_pair_vector(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_string_pair_vector),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_string_pair_vector),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_string_vector(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_string_vector),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_string_vector),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_declaration_ptr_vector_vector(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_declaration_ptr_vector_vector),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_declaration_ptr_vector_vector),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_annotation(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_annotation),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_annotation),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_bit_field_declaration(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_bit_field_declaration),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_bit_field_declaration),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_class_field_expression(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_class_field_expression),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_class_field_expression),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_declaration_ptr_vector(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_declaration_ptr_vector),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_declaration_ptr_vector),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_expression_ptr_vector(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_expression_ptr_vector),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_expression_ptr_vector),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_generic_parameters(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_generic_parameters),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_generic_parameters),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_label_and_types_vector(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_label_and_types_vector),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_label_and_types_vector),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_name_and_expression(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_name_and_expression),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_name_and_expression),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_name_and_type_expression(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_name_and_type_expression),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_name_and_type_expression),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_statement_ptr_vector(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_statement_ptr_vector),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_statement_ptr_vector),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_struct_field_expression(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_struct_field_expression),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_struct_field_expression),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_try_handler(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_try_handler),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_try_handler),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_type_expression_ptr_vector(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_type_expression_ptr_vector),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_type_expression_ptr_vector),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_json_array(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_json_array),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_json_array),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn try_or_default_parameter_list(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [s];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::cast_parse_result_parameter_list),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_default_value_parameter_list),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn make_singleton_vector_string_pair(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x = rt::room!(PairStringBasicStringConstJsonValue);
        ParseResultIterator::next_as_3::<PairStringBasicStringConstJsonValue>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        rt::scoped!(VectorStringPairAllocatorJsonValue_2, result = VectorStringPairAllocatorJsonValue_2::new());
        VectorStringPairAllocatorJsonValue_2::push_back_move_string_pair(&raw mut result, &raw mut x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorStringPairAllocatorJsonValue_2>(
                    &mut rt::scoped(VectorStringPairAllocatorJsonValue_2::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_string_basic_string(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x = rt::room!(basic_string<i8>);
        ParseResultIterator::next_as_3::<basic_string<i8>>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        rt::scoped!(VectorStringAllocator, result = VectorStringAllocator::new());
        VectorStringAllocator::push_back_move_move_8(&raw mut result, &raw mut x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorStringAllocator>(
                    &mut rt::scoped(VectorStringAllocator::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_declaration_ptr_vector(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x = rt::room!(VectorDeclarationPtrAllocator);
        ParseResultIterator::next_as_4::<VectorDeclarationPtrAllocator>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        rt::scoped!(VectorDeclarationPtrVectorAllocator, result = VectorDeclarationPtrVectorAllocator::new());
        VectorDeclarationPtrVectorAllocator::push_back_move_move_9(&raw mut result, &raw mut x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorDeclarationPtrVectorAllocator>(
                    &mut rt::scoped(VectorDeclarationPtrVectorAllocator::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_annotation(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x = rt::room!(Annotation);
        ParseResultIterator::next_as_3::<Annotation>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        rt::scoped!(VectorAnnotation, result = VectorAnnotation::new());
        VectorAnnotation::push_back_move_move_10(&raw mut result, &raw mut x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorAnnotation>(
                    &mut rt::scoped(VectorAnnotation::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_class_field_expression(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x = rt::room!(ClassFieldExpression);
        ParseResultIterator::next_as_4::<ClassFieldExpression>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        rt::scoped!(VectorClassFieldExpression, result = VectorClassFieldExpression::new());
        VectorClassFieldExpression::push_back_move_move_12(&raw mut result, &raw mut x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorClassFieldExpression>(
                    &mut rt::scoped(VectorClassFieldExpression::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_declaration_ptr(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let x: *mut Declaration = ParseResultIterator::next_as::<*mut Declaration>(child_results);
        rt::scoped!(VectorDeclarationPtrAllocator, result = VectorDeclarationPtrAllocator::new());
        VectorDeclarationPtrAllocator::push_back_move_move_5(&raw mut result, x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorDeclarationPtrAllocator>(
                    &mut rt::scoped(VectorDeclarationPtrAllocator::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_expression(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let x: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
        rt::scoped!(VectorExpressionPtrAllocator_2, result = VectorExpressionPtrAllocator_2::new());
        VectorExpressionPtrAllocator_2::push_back_move_move_5(&raw mut result, x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorExpressionPtrAllocator_2>(
                    &mut rt::scoped(VectorExpressionPtrAllocator_2::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_generic_parameter(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x: GenericParameter = ParseResultIterator::next_as::<GenericParameter>(child_results);
        rt::scoped!(VectorGenericParameter, result = VectorGenericParameter::new());
        VectorGenericParameter::push_back_move_move_11(&raw mut result, &raw mut x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorGenericParameter>(
                    &mut rt::scoped(VectorGenericParameter::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_label_and_types(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x = rt::room!(LabelAndTypes);
        ParseResultIterator::next_as_4::<LabelAndTypes>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        rt::scoped!(VectorLabelAndTypes, result = VectorLabelAndTypes::new());
        VectorLabelAndTypes::push_back_move_move_12(&raw mut result, &raw mut x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorLabelAndTypes>(
                    &mut rt::scoped(VectorLabelAndTypes::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_name_and_expression(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let x: NameAndExpression = ParseResultIterator::next_as::<NameAndExpression>(child_results);
        rt::scoped!(VectorNameAndExpression, result = VectorNameAndExpression::new());
        VectorNameAndExpression::push_back_move_move_5(&raw mut result, x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorNameAndExpression>(
                    &mut rt::scoped(VectorNameAndExpression::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_name_and_type_expression(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let x: NameAndTypeExpression = ParseResultIterator::next_as::<NameAndTypeExpression>(child_results);
        rt::scoped!(VectorNameAndTypeExpression, result = VectorNameAndTypeExpression::new());
        VectorNameAndTypeExpression::push_back_move_move_5(&raw mut result, x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorNameAndTypeExpression>(
                    &mut rt::scoped(VectorNameAndTypeExpression::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_statement(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let x: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
        rt::scoped!(VectorStatementPtrAllocator_2, result = VectorStatementPtrAllocator_2::new());
        VectorStatementPtrAllocator_2::push_back_move_move_5(&raw mut result, x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorStatementPtrAllocator_2>(
                    &mut rt::scoped(VectorStatementPtrAllocator_2::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_try_handler(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let x: *mut TryHandler = ParseResultIterator::next_as::<*mut TryHandler>(child_results);
        rt::scoped!(VectorTryHandler, result = VectorTryHandler::new());
        VectorTryHandler::push_back_move_move_5(&raw mut result, x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorTryHandler>(
                    &mut rt::scoped(VectorTryHandler::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_type_expression(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let x: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
        rt::scoped!(VectorTypeExpression, result = VectorTypeExpression::new());
        VectorTypeExpression::push_back_move_move_5(&raw mut result, x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorTypeExpression>(
                    &mut rt::scoped(VectorTypeExpression::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_singleton_vector_json_value(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut x = rt::room!(JsonValue);
        ParseResultIterator::next_as_3::<JsonValue>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        rt::scoped!(VectorJsonValue_2, result = VectorJsonValue_2::new());
        VectorJsonValue_2::push_back_move_move_10(&raw mut result, &raw mut x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorJsonValue_2>(
                    &mut rt::scoped(VectorJsonValue_2::new_move(&raw mut result)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_string_pair(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(VectorStringPairAllocatorJsonValue_2);
        ParseResultIterator::next_as_4::<VectorStringPairAllocatorJsonValue_2>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x = rt::room!(PairStringBasicStringConstJsonValue);
        ParseResultIterator::next_as_3::<PairStringBasicStringConstJsonValue>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        VectorStringPairAllocatorJsonValue_2::push_back_move_string_pair(&raw mut l, &raw mut x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorStringPairAllocatorJsonValue_2>(
                    &mut rt::scoped(VectorStringPairAllocatorJsonValue_2::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_string_basic_string(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(VectorStringAllocator);
        ParseResultIterator::next_as_4::<VectorStringAllocator>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x = rt::room!(basic_string<i8>);
        ParseResultIterator::next_as_3::<basic_string<i8>>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        VectorStringAllocator::push_back_move_move_8(&raw mut l, &raw mut x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorStringAllocator>(
                    &mut rt::scoped(VectorStringAllocator::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_declaration_ptr_vector(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(VectorDeclarationPtrVectorAllocator);
        ParseResultIterator::next_as_4::<VectorDeclarationPtrVectorAllocator>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x = rt::room!(VectorDeclarationPtrAllocator);
        ParseResultIterator::next_as_4::<VectorDeclarationPtrAllocator>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        VectorDeclarationPtrVectorAllocator::push_back_move_move_9(&raw mut l, &raw mut x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorDeclarationPtrVectorAllocator>(
                    &mut rt::scoped(VectorDeclarationPtrVectorAllocator::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_annotation(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(VectorAnnotation);
        ParseResultIterator::next_as_4::<VectorAnnotation>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x = rt::room!(Annotation);
        ParseResultIterator::next_as_3::<Annotation>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        VectorAnnotation::push_back_move_move_10(&raw mut l, &raw mut x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorAnnotation>(
                    &mut rt::scoped(VectorAnnotation::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_class_field_expression(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(VectorClassFieldExpression);
        ParseResultIterator::next_as_4::<VectorClassFieldExpression>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x = rt::room!(ClassFieldExpression);
        ParseResultIterator::next_as_4::<ClassFieldExpression>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        VectorClassFieldExpression::push_back_move_move_12(&raw mut l, &raw mut x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorClassFieldExpression>(
                    &mut rt::scoped(VectorClassFieldExpression::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_declaration_ptr(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(VectorDeclarationPtrAllocator);
        ParseResultIterator::next_as_4::<VectorDeclarationPtrAllocator>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let x: *mut Declaration = ParseResultIterator::next_as::<*mut Declaration>(child_results);
        VectorDeclarationPtrAllocator::push_back_move_move_5(&raw mut l, x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorDeclarationPtrAllocator>(
                    &mut rt::scoped(VectorDeclarationPtrAllocator::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_expression(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(VectorExpressionPtrAllocator_2);
        ParseResultIterator::next_as_4::<VectorExpressionPtrAllocator_2>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let x: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
        VectorExpressionPtrAllocator_2::push_back_move_move_5(&raw mut l, x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorExpressionPtrAllocator_2>(
                    &mut rt::scoped(VectorExpressionPtrAllocator_2::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_generic_parameter(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(VectorGenericParameter);
        ParseResultIterator::next_as_4::<VectorGenericParameter>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x: GenericParameter = ParseResultIterator::next_as::<GenericParameter>(child_results);
        VectorGenericParameter::push_back_move_move_11(&raw mut l, &raw mut x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorGenericParameter>(
                    &mut rt::scoped(VectorGenericParameter::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_label_and_types(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(VectorLabelAndTypes);
        ParseResultIterator::next_as_4::<VectorLabelAndTypes>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x = rt::room!(LabelAndTypes);
        ParseResultIterator::next_as_4::<LabelAndTypes>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        VectorLabelAndTypes::push_back_move_move_12(&raw mut l, &raw mut x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorLabelAndTypes>(
                    &mut rt::scoped(VectorLabelAndTypes::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_name_and_expression(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(VectorNameAndExpression);
        ParseResultIterator::next_as_4::<VectorNameAndExpression>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let x: NameAndExpression = ParseResultIterator::next_as::<NameAndExpression>(child_results);
        VectorNameAndExpression::push_back_move_move_5(&raw mut l, x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorNameAndExpression>(
                    &mut rt::scoped(VectorNameAndExpression::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_name_and_type_expression(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(VectorNameAndTypeExpression);
        ParseResultIterator::next_as_4::<VectorNameAndTypeExpression>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let x: NameAndTypeExpression = ParseResultIterator::next_as::<NameAndTypeExpression>(child_results);
        VectorNameAndTypeExpression::push_back_move_move_5(&raw mut l, x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorNameAndTypeExpression>(
                    &mut rt::scoped(VectorNameAndTypeExpression::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_statement(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(VectorStatementPtrAllocator_2);
        ParseResultIterator::next_as_4::<VectorStatementPtrAllocator_2>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let x: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
        VectorStatementPtrAllocator_2::push_back_move_move_5(&raw mut l, x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorStatementPtrAllocator_2>(
                    &mut rt::scoped(VectorStatementPtrAllocator_2::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_try_handler(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(VectorTryHandler);
        ParseResultIterator::next_as_4::<VectorTryHandler>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let x: *mut TryHandler = ParseResultIterator::next_as::<*mut TryHandler>(child_results);
        VectorTryHandler::push_back_move_move_5(&raw mut l, x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorTryHandler>(
                    &mut rt::scoped(VectorTryHandler::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_type_expression(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(VectorTypeExpression);
        ParseResultIterator::next_as_4::<VectorTypeExpression>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let x: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
        VectorTypeExpression::push_back_move_move_5(&raw mut l, x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorTypeExpression>(
                    &mut rt::scoped(VectorTypeExpression::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_json_value(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        let mut l = rt::room!(VectorJsonValue_2);
        ParseResultIterator::next_as_4::<VectorJsonValue_2>(&raw mut l, child_results);
        let _l = rt::guard(&raw mut l);
        let mut x = rt::room!(JsonValue);
        ParseResultIterator::next_as_3::<JsonValue>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        VectorJsonValue_2::push_back_move_move_10(&raw mut l, &raw mut x);
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorJsonValue_2>(
                    &mut rt::scoped(VectorJsonValue_2::new_move(&raw mut l)).0,
                ))
                .0,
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
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule> {
                    __begin: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [element];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Self::make_singleton_vector_string_pair),
                            ),
                            if separator.to_bool() {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_5 = [
                                                        list,
                                                        *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::make_extended_vector_string_pair),
                                )
                            } else {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::make_extended_vector_string_pair),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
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
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule> {
                    __begin: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [element];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Self::make_singleton_vector_string_basic_string),
                            ),
                            if separator.to_bool() {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_5 = [
                                                        list,
                                                        *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::make_extended_vector_string_basic_string),
                                )
                            } else {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::make_extended_vector_string_basic_string),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_declaration_ptr_vector(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::new_symbol(this, initializer_list::<Rule>::new());
        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule> {
                    __begin: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [element];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Self::make_singleton_vector_declaration_ptr_vector),
                            ),
                            if separator.to_bool() {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_5 = [
                                                        list,
                                                        *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::make_extended_vector_declaration_ptr_vector),
                                )
                            } else {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::make_extended_vector_declaration_ptr_vector),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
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
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule> {
                    __begin: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [element];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Self::make_singleton_vector_annotation),
                            ),
                            if separator.to_bool() {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_5 = [
                                                        list,
                                                        *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::make_extended_vector_annotation),
                                )
                            } else {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::make_extended_vector_annotation),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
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
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule> {
                    __begin: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [element];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Self::make_singleton_vector_class_field_expression),
                            ),
                            if separator.to_bool() {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_5 = [
                                                        list,
                                                        *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::make_extended_vector_class_field_expression),
                                )
                            } else {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::make_extended_vector_class_field_expression),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
            );
        }
        list
    }

    #[inline]
    pub unsafe fn nonempty_list_declaration_ptr(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Self::new_symbol(this, initializer_list::<Rule>::new());
        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule> {
                    __begin: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [element];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Self::make_singleton_vector_declaration_ptr),
                            ),
                            if separator.to_bool() {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_5 = [
                                                        list,
                                                        *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::make_extended_vector_declaration_ptr),
                                )
                            } else {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::make_extended_vector_declaration_ptr),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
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
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule> {
                    __begin: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [element];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Self::make_singleton_vector_expression),
                            ),
                            if separator.to_bool() {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_5 = [
                                                        list,
                                                        *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::make_extended_vector_expression),
                                )
                            } else {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::make_extended_vector_expression),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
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
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule> {
                    __begin: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [element];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Self::make_singleton_vector_generic_parameter),
                            ),
                            if separator.to_bool() {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_5 = [
                                                        list,
                                                        *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::make_extended_vector_generic_parameter),
                                )
                            } else {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::make_extended_vector_generic_parameter),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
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
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule> {
                    __begin: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [element];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Self::make_singleton_vector_label_and_types),
                            ),
                            if separator.to_bool() {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_5 = [
                                                        list,
                                                        *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::make_extended_vector_label_and_types),
                                )
                            } else {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::make_extended_vector_label_and_types),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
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
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule> {
                    __begin: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [element];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Self::make_singleton_vector_name_and_expression),
                            ),
                            if separator.to_bool() {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_5 = [
                                                        list,
                                                        *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::make_extended_vector_name_and_expression),
                                )
                            } else {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::make_extended_vector_name_and_expression),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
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
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule> {
                    __begin: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [element];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Self::make_singleton_vector_name_and_type_expression),
                            ),
                            if separator.to_bool() {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_5 = [
                                                        list,
                                                        *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::make_extended_vector_name_and_type_expression),
                                )
                            } else {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::make_extended_vector_name_and_type_expression),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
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
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule> {
                    __begin: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [element];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Self::make_singleton_vector_statement),
                            ),
                            if separator.to_bool() {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_5 = [
                                                        list,
                                                        *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::make_extended_vector_statement),
                                )
                            } else {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::make_extended_vector_statement),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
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
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule> {
                    __begin: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [element];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Self::make_singleton_vector_try_handler),
                            ),
                            if separator.to_bool() {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_5 = [
                                                        list,
                                                        *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::make_extended_vector_try_handler),
                                )
                            } else {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::make_extended_vector_try_handler),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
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
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule> {
                    __begin: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [element];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Self::make_singleton_vector_type_expression),
                            ),
                            if separator.to_bool() {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_5 = [
                                                        list,
                                                        *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::make_extended_vector_type_expression),
                                )
                            } else {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::make_extended_vector_type_expression),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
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
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule> {
                    __begin: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [element];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Self::make_singleton_vector_json_value),
                            ),
                            if separator.to_bool() {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_2.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_5 = [
                                                        list,
                                                        *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size: 3,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::make_extended_vector_json_value),
                                )
                            } else {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_6 = [list, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size: 2,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::make_extended_vector_json_value),
                                )
                            },
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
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
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, VectorSymbolPtrAllocator);
        rt::temp!(t_4, [Rule; 2]);
        Self::new_symbol(
            this,
            initializer_list::<Rule> {
                __begin: {
                    *t_4.p() = [
                        Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [x];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Self::yield_integral_constant_value),
                        ),
                        Rule::new(
                            {
                                *t_3.p() = VectorSymbolPtrAllocator::new();
                                t_3.live()
                            },
                            Some(Self::yield_integral_constant_no_value),
                        ),
                    ];
                    t_4.live()
                } as *const [Rule; 2] as *const Rule,
                __size: 2,
            },
        )
    }

    #[inline]
    pub unsafe fn lexer(this: *mut Self) -> *mut Lexer { &raw mut (*this).lexer }
}

impl rt::Destroy for Grammar {
    #[inline(always)]
    unsafe fn destroy(this: *mut Grammar) { Grammar::destroy(this) }
}

pub trait TryOrDefault_2<T, Result_>: Sized {
    unsafe fn try_or_default(this: *mut Grammar, s: *mut Symbol) -> *mut Symbol;
}

pub trait TryOrDefault<T>: Sized {
    unsafe fn try_or_default(this: *mut Grammar, s: *mut Symbol) -> *mut Symbol;
}

impl TryOrDefault_2<optional<i32>, i32> for Grammar {
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol { Grammar::try_or_default_i32(this, s) }
}

impl TryOrDefault_2<OptionalStringBasicString, basic_string<i8>> for Grammar {
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_string_optional(this, s)
    }
}

impl TryOrDefault_2<optional_2<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>, VectorTypeExpression>
    for Grammar
{
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_type_expression_ptr_vector_optional(this, s)
    }
}

impl TryOrDefault_2<optional_2<AnnotationParameter, OptionalMoveBaseAnnotationParameter>, AnnotationParameter>
    for Grammar
{
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_annotation_parameter(this, s)
    }
}

impl TryOrDefault_2<optional<*mut Expression>, *mut Expression> for Grammar {
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_expression_ptr_optional(this, s)
    }
}

impl TryOrDefault_2<optional<*mut Identifier>, *mut Identifier> for Grammar {
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_identifier(this, s)
    }
}

impl TryOrDefault_2<optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters>, ImplicitParameters>
    for Grammar
{
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_implicit_parameters(this, s)
    }
}

impl TryOrDefault_2<optional<*mut Statement>, *mut Statement> for Grammar {
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_statement_ptr_optional(this, s)
    }
}

impl TryOrDefault_2<optional<*mut TypeExpression>, *mut TypeExpression> for Grammar {
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_type_expression_ptr_optional(this, s)
    }
}

impl TryOrDefault<VectorStringPairAllocatorJsonValue_2> for Grammar {
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_string_pair_vector(this, s)
    }
}

impl TryOrDefault<VectorStringAllocator> for Grammar {
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_string_vector(this, s)
    }
}

impl TryOrDefault<VectorDeclarationPtrVectorAllocator> for Grammar {
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_declaration_ptr_vector_vector(this, s)
    }
}

impl TryOrDefault<VectorAnnotation> for Grammar {
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_annotation(this, s)
    }
}

impl TryOrDefault<VectorBitFieldDeclaration> for Grammar {
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_bit_field_declaration(this, s)
    }
}

impl TryOrDefault<VectorClassFieldExpression> for Grammar {
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_class_field_expression(this, s)
    }
}

impl TryOrDefault<VectorDeclarationPtrAllocator> for Grammar {
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_declaration_ptr_vector(this, s)
    }
}

impl TryOrDefault<VectorExpressionPtrAllocator_2> for Grammar {
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_expression_ptr_vector(this, s)
    }
}

impl TryOrDefault<VectorGenericParameter> for Grammar {
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_generic_parameters(this, s)
    }
}

impl TryOrDefault<VectorNameAndExpression> for Grammar {
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_name_and_expression(this, s)
    }
}

impl TryOrDefault<VectorNameAndTypeExpression> for Grammar {
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_name_and_type_expression(this, s)
    }
}

impl TryOrDefault<VectorStatementPtrAllocator_2> for Grammar {
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_statement_ptr_vector(this, s)
    }
}

impl TryOrDefault<VectorStructFieldExpression> for Grammar {
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_struct_field_expression(this, s)
    }
}

impl TryOrDefault<VectorTryHandler> for Grammar {
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_try_handler(this, s)
    }
}

impl TryOrDefault<VectorTypeExpression> for Grammar {
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_type_expression_ptr_vector(this, s)
    }
}

impl TryOrDefault<VectorJsonValue_2> for Grammar {
    #[inline(always)]
    unsafe fn try_or_default(this: *mut Self, s: *mut Symbol) -> *mut Symbol {
        Grammar::try_or_default_json_array(this, s)
    }
}

pub trait NonemptyList<T>: Sized {
    unsafe fn nonempty_list(this: *mut Grammar, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol;
}

impl NonemptyList<PairStringBasicStringConstJsonValue> for Grammar {
    #[inline(always)]
    unsafe fn nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol {
        Grammar::nonempty_list_string_pair(this, element, separator)
    }
}

impl NonemptyList<basic_string<i8>> for Grammar {
    #[inline(always)]
    unsafe fn nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol {
        Grammar::nonempty_list_string_basic_string(this, element, separator)
    }
}

impl NonemptyList<VectorDeclarationPtrAllocator> for Grammar {
    #[inline(always)]
    unsafe fn nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol {
        Grammar::nonempty_list_declaration_ptr_vector(this, element, separator)
    }
}

impl NonemptyList<Annotation> for Grammar {
    #[inline(always)]
    unsafe fn nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol {
        Grammar::nonempty_list_annotation(this, element, separator)
    }
}

impl NonemptyList<ClassFieldExpression> for Grammar {
    #[inline(always)]
    unsafe fn nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol {
        Grammar::nonempty_list_class_field_expression(this, element, separator)
    }
}

impl NonemptyList<*mut Declaration> for Grammar {
    #[inline(always)]
    unsafe fn nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol {
        Grammar::nonempty_list_declaration_ptr(this, element, separator)
    }
}

impl NonemptyList<*mut Expression> for Grammar {
    #[inline(always)]
    unsafe fn nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol {
        Grammar::nonempty_list_expression(this, element, separator)
    }
}

impl NonemptyList<GenericParameter> for Grammar {
    #[inline(always)]
    unsafe fn nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol {
        Grammar::nonempty_list_generic_parameter(this, element, separator)
    }
}

impl NonemptyList<NameAndExpression> for Grammar {
    #[inline(always)]
    unsafe fn nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol {
        Grammar::nonempty_list_name_and_expression(this, element, separator)
    }
}

impl NonemptyList<NameAndTypeExpression> for Grammar {
    #[inline(always)]
    unsafe fn nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol {
        Grammar::nonempty_list_name_and_type_expression(this, element, separator)
    }
}

impl NonemptyList<*mut TryHandler> for Grammar {
    #[inline(always)]
    unsafe fn nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol {
        Grammar::nonempty_list_try_handler(this, element, separator)
    }
}

impl NonemptyList<*mut TypeExpression> for Grammar {
    #[inline(always)]
    unsafe fn nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol {
        Grammar::nonempty_list_type_expression(this, element, separator)
    }
}

impl NonemptyList<JsonValue> for Grammar {
    #[inline(always)]
    unsafe fn nonempty_list(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol {
        Grammar::nonempty_list_json_value(this, element, separator)
    }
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
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        this: *const Self,
        completed_item: *const Item,
        tokens: *const LexerResult,
    ) {
        rt::scoped!(VectorParseResult, results = VectorParseResult::new());
        {
            rt::local!(range, VectorItemPtrAllocator);
            Item::children(range, completed_item);
            let _range = rt::guard(range);
            for child in rt::values(VectorItemPtrAllocator::begin(range).__i, VectorItemPtrAllocator::end(range).__i) {
                if child.is_null() {
                    continue;
                }
                let mut child_result = rt::room!(optional_2<ParseResult, OptionalMoveBaseParseResult>);
                rt::ok!(Symbol::run_action(&raw mut child_result, Item::left(child), child, tokens));
                let _child_result = rt::guard(&raw mut child_result);
                if optional_2::<ParseResult, OptionalMoveBaseParseResult>::to_bool(&raw const child_result) {
                    VectorParseResult::push_back_move_move_12(
                        &raw mut results,
                        optional_2::<ParseResult, OptionalMoveBaseParseResult>::deref_mut(&raw mut child_result),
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
                &mut rt::scoped(VectorParseResult::new_move(&raw mut results)).0,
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
        VectorRuleUniquePtrAllocator::clear_14(&raw mut (*this).rules);
        for rule in rt::each(rules.begin(), rules.end()) {
            Self::add_rule(this, rule);
        }
        this
    }
}

impl Item {
    /// Collect the items representing the AST children of this completed item.
    pub unsafe fn children(ret: *mut VectorItemPtrAllocator, this: *const Self) {
        *ret = VectorItemPtrAllocator::new();
        let _children = rt::guard(ret);
        let mut current = this;
        while !(*current).prev.is_null() {
            VectorItemPtrAllocator::push_back_4(ret, (*current).child);
            current = (*current).prev;
        }
        // The above loop collects the child nodes in reversed order.
        reverse_ptr___wrap_iter::<*const Self>(VectorItemPtrAllocator::begin(ret), VectorItemPtrAllocator::end(ret));
        core::mem::forget(_children);
    }

    /// The matched input separated according to the next branching AST level.
    pub unsafe fn split_by_children(ret: *mut basic_string<i8>, this: *const Self, tokens: *const LexerResult) {
        if VectorSymbolPtrAllocator::size(Self::right(this)) == 1 {
            let child: *const Self = {
                rt::temp!(t, VectorItemPtrAllocator);
                *VectorItemPtrAllocator::index(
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
        rt::local!(s, basic_stringstream);
        basic_stringstream::construct(s);
        let _s = rt::guard(s);
        let mut first = true;
        {
            rt::local!(range, VectorItemPtrAllocator);
            Self::children(range, this);
            let _range = rt::guard(range);
            for item in rt::values(VectorItemPtrAllocator::begin(range).__i, VectorItemPtrAllocator::end(range).__i) {
                if item.is_null() {
                    continue;
                }
                if !first {
                    print_str(
                        (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream,
                        c"  ".as_ptr(),
                    );
                }
                {
                    let mut t = rt::room!(MatchedInput);
                    rt::temp!(t_2, basic_string<i8>);
                    print_string((s as *mut u8).add(offset_of!(basic_stringstream, vptr_16)) as *mut basic_ostream, {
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
        basic_stringstream::str(ret, s);
    }

    /// Check if {other} results in the same AST as this Item.
    pub unsafe fn check_ambiguity(this: *const Self, other: *const Self, tokens: *const LexerResult) {
        if (*this).child != (*other).child {
            rt::local!(s, basic_stringstream);
            basic_stringstream::construct(s);
            let _s = rt::guard(s);
            {
                let mut t = rt::room!(MatchedInput);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                print_string(
                    print_str(
                        print_string(
                            print_str(
                                print_string(
                                    print_str(
                                        (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                            as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                {
                    report_error::<*mut basic_string<i8>, basic_string<i8>>({
                        basic_stringstream::str(t.p(), s);
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        if (*this).prev != (*other).prev {
            rt::local!(s, basic_stringstream);
            basic_stringstream::construct(s);
            let _s = rt::guard(s);
            {
                let mut t = rt::room!(MatchedInput);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                print_str(
                    print_string(
                        print_str(
                            print_string(
                                print_str(
                                    print_string(
                                        print_str(
                                            (s as *mut u8).add(offset_of!(basic_stringstream, vptr_16))
                                                as *mut basic_ostream,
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
                rt::temp!(t, basic_string<i8>);
                {
                    report_error::<*mut basic_string<i8>, basic_string<i8>>({
                        basic_stringstream::str(t.p(), s);
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
    }
}

impl Lexer {
    pub unsafe fn run_lexer(ret: *mut LexerResult, this: *mut Self, input: *const basic_string<i8>) {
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
        input: *const basic_string<i8>,
        origin: SourcePosition,
    ) {
        *ret = LexerResult::new();
        let _result = rt::guard(ret);
        let begin: *const i8 = <basic_string<i8>>::c_str(input);
        let end = begin.add(<basic_string<i8>>::size(input));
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
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, basic_string<i8>);
                    {
                        report_error::<*mut basic_string<i8>, basic_string<i8>>({
                            add_str_move(t_3.p(), c"Lexer Error: unknown token ".as_ptr(), {
                                string_literal_quote(t_2.p(), {
                                    <basic_string<i8>>::construct_with_first_str(
                                        t.p(),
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
            VectorSymbolPtrAllocator::push_back_4(&raw mut (*ret).token_symbols, symbol);
            VectorMatchedInput::push_back_move_move_11(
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
        VectorMatchedInput::push_back_move_move_11(
            &raw mut (*ret).token_contents,
            &mut MatchedInput::new(pos, pos, LineAndColumnTracker::to_source_position(&raw mut line_column_tracker)),
        );
        core::mem::forget(_result);
    }

    pub unsafe fn match_token(this: *mut Self, pos: *mut *const i8, end: *const i8) -> *mut Symbol {
        let token_start = *pos;
        let mut symbol: *mut Symbol = std::ptr::null_mut::<Symbol>();
        // Find longest matching pattern.
        let mut begin: __map_iterator<TreeIteratorSymbolFn> = MapSymbolFn::begin(&raw mut (*this).patterns);
        let end_2: __map_iterator<TreeIteratorSymbolFn> = MapSymbolFn::end(&raw mut (*this).patterns);
        while ne::<Option<unsafe fn(*mut *const i8) -> bool>, Symbol, __tree_node<ValueTypeSymbolFn, PairFnConst>>(
            begin, end_2,
        ) {
            let pair: *mut PairFnConst = __map_iterator::<TreeIteratorSymbolFn>::deref(&raw const begin);
            let mut token_end = token_start;
            let match_pattern = (*pair).first;
            if rt::known(match_pattern)(&raw mut token_end) && token_end > *pos {
                *pos = token_end;
                symbol = &raw mut (*pair).second;
            }
            __map_iterator::<TreeIteratorSymbolFn>::inc(&raw mut begin);
        }
        let pattern_size = rt::ptr_diff(*pos, token_start) as usize;
        // Now check for keywords. Prefer keywords over patterns unless the pattern is
        // longer. Iterate from the end to ensure that if one keyword is a prefix of
        // another, we first try to match the longer one.
        let range: IteratorRangeString = reversed::<
            *mut MapSymbolString,
            reverse_iterator<__map_iterator<TreeIteratorSymbolString>>,
            MapSymbolString,
        >(&raw mut (*this).keywords);
        let mut begin_2: reverse_iterator<__map_iterator<TreeIteratorSymbolString>> = range.begin();
        let end_3: reverse_iterator<__map_iterator<TreeIteratorSymbolString>> = range.end();
        while iterator::ne(begin_2, end_3) {
            'next: {
                let parts: *mut PairStringBasicStringConstSymbol =
                    begin_2.deref_3::<*mut PairStringBasicStringConstSymbol>();
                let keyword = &raw const (*parts).first;
                let keyword_symbol = &raw mut (*parts).second;
                if (rt::ptr_diff(end, token_start) as usize) < <basic_string<i8>>::size(keyword) {
                    break 'next;
                }
                if {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::size(keyword) >= pattern_size
                        && eq(keyword, {
                            <basic_string<i8>>::construct_with_first_str(
                                t.p(),
                                token_start,
                                token_start.add(<basic_string<i8>>::size(keyword)),
                                rt::zeroed!(allocator<i8>),
                            );
                            t.live()
                        })
                } {
                    *pos = token_start.add(<basic_string<i8>>::size(keyword));
                    return keyword_symbol;
                }
            }
            reverse_iterator::<__map_iterator<TreeIteratorSymbolString>>::inc(&raw mut begin_2);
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
    rt::scoped!(VectorItemAllocator, worklist = VectorItemAllocator::new());
    // Worklist for items at the next position.
    rt::scoped!(VectorItemAllocator, future_items = VectorItemAllocator::new());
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
    let _completed_items = rt::scoped(VectorItemPtrAllocator::new());
    rt::scoped!(node_hash_map, waiting = node_hash_map::new());
    rt::scoped!(VectorItemPtrAllocator, debug_trace = VectorItemPtrAllocator::new());
    // Start with one top_level symbol mapping to the start symbol of the grammar.
    // This simplifies things because the start symbol might have several
    // rules.
    rt::scoped!(Symbol, top_level = Symbol::new());
    {
        let mut t = rt::room!([*mut Symbol; 1]);
        rt::temp!(t_2, VectorSymbolPtrAllocator);
        rt::temp!(t_3, Rule);
        Symbol::add_rule(&raw mut top_level, {
            *t_3.p() = Rule::new(
                {
                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Symbol> {
                            __begin: {
                                t = [start];
                                &raw const t
                            } as *const *mut Symbol,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                Some(default_action),
            );
            t_3.live()
        });
    }
    VectorItemAllocator::push_back_move_move_11(
        &raw mut worklist,
        &mut Item::new(Symbol::rule(&raw const top_level, 0), 0, 0, 0),
    );
    let input_length: usize = VectorSymbolPtrAllocator::size(&raw const (*tokens).token_symbols);
    let mut pos: usize = 0;
    while pos <= input_length {
        while !VectorItemAllocator::empty(&raw const worklist) {
            let insert_result: pair<RawHashSetIteratorItem, bool> =
                RawHashSetItem::insert(processed as *mut RawHashSetItem, VectorItemAllocator::back(&raw mut worklist));
            let item: *const Item = RawHashSetIteratorItem::deref_item(&raw const insert_result.first);
            let last_token = *VectorMatchedInput::index_const(&raw const (*tokens).token_contents, pos);
            *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get() = last_token.pos;
            let is_new = insert_result.second;
            if !is_new {
                rt::ok!(Item::check_ambiguity(item, VectorItemAllocator::back(&raw mut worklist), tokens));
            }
            VectorItemAllocator::pop_back(&raw mut worklist);
            if !is_new {
                continue;
            }
            VectorItemPtrAllocator::push_back_move_move_5(&raw mut debug_trace, item);
            if Item::is_complete(item) {
                // 'Complete' phase: Advance all items that were waiting to match this
                // symbol next.
                let range: *mut SetItem = raw_hash_map_2::<NodeHashMapPolicy, HashUsizeSymbol>::index(
                    &raw mut waiting.base,
                    &mut pair::<usize, *mut Symbol>::with_u1(Item::start(item), Item::left(item)),
                );
                let mut begin: TreeConstIteratorItem = SetItem::begin(range);
                let end: TreeConstIteratorItem = SetItem::end(range);
                while ne_tree_const_iterator::<*const Item, __tree_node<*const Item, *const Item>>(begin, end) {
                    let parent = *TreeConstIteratorItem::deref::<*const Item>(&raw const begin);
                    VectorItemAllocator::push_back_move_move_11(
                        &raw mut worklist,
                        &mut Item::advance(parent, pos, item),
                    );
                    TreeConstIteratorItem::inc(&raw mut begin);
                }
            } else {
                let next: *mut Symbol = Item::next_symbol(item);
                // 'Scan' phase: Check if {next} is the next symbol in the input (this
                // is never the case if {next} is a non-terminal).
                if pos < VectorSymbolPtrAllocator::size(&raw const (*tokens).token_symbols)
                    && *VectorSymbolPtrAllocator::index_const(&raw const (*tokens).token_symbols, pos) == next
                {
                    VectorItemAllocator::push_back_move_move_11(
                        &raw mut future_items,
                        &mut Item::advance(item, pos.wrapping_add(1), std::ptr::null::<Item>()),
                    );
                }
                // 'Predict' phase: Add items for every rule of the non-terminal.
                if !Symbol::is_terminal(next) {
                    // Remember that this item is waiting for completion with {next}.
                    SetItem::insert_move_ptr_move(
                        raw_hash_map_2::<NodeHashMapPolicy, HashUsizeSymbol>::index(
                            &raw mut waiting.base,
                            &mut pair::<usize, *mut Symbol>::with_u1(pos, next),
                        ),
                        &mut { item },
                    );
                }
                let mut i: usize = 0;
                while i < Symbol::rule_number(next) {
                    let rule: *mut Rule = Symbol::rule(next, i);
                    let already_completed: RawHashSetIteratorItem = RawHashSetItem::find_item(
                        processed as *mut RawHashSetItem,
                        &Item::new(rule, VectorSymbolPtrAllocator::size(Rule::right(rule)), pos, pos),
                    );
                    // As discussed in section 3 of
                    //    Aycock, John, and R. Nigel Horspool. "Practical earley
                    //    parsing." The Computer Journal 45.6 (2002): 620-630.
                    // Earley parsing has the following problem with epsilon rules:
                    // When we complete an item that started at the current position
                    // (that is, it matched zero tokens), we might not yet have
                    // predicted all items it can complete with. Thus we check for the
                    // existence of such items here and complete them immediately.
                    if ne_2::<NodeHashSetPolicy, hash<Item>, *mut Item>(
                        &raw const already_completed,
                        &RawHashSetItem::end::<*mut Item>(processed as *mut RawHashSetItem),
                    ) {
                        VectorItemAllocator::push_back_move_move_11(
                            &raw mut worklist,
                            &mut Item::advance(
                                item,
                                pos,
                                RawHashSetIteratorItem::deref_item(&raw const already_completed),
                            ),
                        );
                    } else {
                        VectorItemAllocator::push_back_move_move_11(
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
    let final_item: RawHashSetIteratorItem = RawHashSetItem::find_item(
        processed as *mut RawHashSetItem,
        &Item::new(Symbol::rule(&raw const top_level, 0), 1, 0, input_length),
    );
    if ne_2::<NodeHashSetPolicy, hash<Item>, *mut Item>(
        &raw const final_item,
        &RawHashSetItem::end::<*mut Item>(processed as *mut RawHashSetItem),
    ) {
        // Success: The {top_level} rule matches the complete input.
        return {
            rt::temp!(t, VectorItemPtrAllocator);
            *VectorItemPtrAllocator::index(
                {
                    Item::children(t.p(), RawHashSetIteratorItem::arrow::<*const Item>(&raw const final_item));
                    t.live()
                },
                0,
            )
        };
    }
    rt::local!(reason, basic_string<i8>);
    <basic_string<i8>>::construct(reason);
    let _reason = rt::guard(reason);
    let last_item = *VectorItemPtrAllocator::back(&raw mut debug_trace);
    if Item::pos(last_item) < VectorSymbolPtrAllocator::size(&raw const (*tokens).token_symbols) {
        let mut next_token = rt::room!(basic_string<i8>);
        MatchedInput::to_string(
            &raw mut next_token,
            VectorMatchedInput::index_const(&raw const (*tokens).token_contents, Item::pos(last_item)),
        );
        let _next_token = rt::guard(&raw mut next_token);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            <basic_string<i8>>::assign_move(reason, {
                add_move_str(
                    t_2.p(),
                    {
                        add_str(t.p(), c"unexpected token \"".as_ptr(), &raw const next_token);
                        t.live()
                    },
                    c"\"".as_ptr(),
                );
                t_2.live()
            });
        }
    } else {
        <basic_string<i8>>::assign_str_2(reason, c"unexpected end of input".as_ptr());
    }
    {
        rt::temp!(t, basic_string<i8>);
        {
            report_error::<*mut basic_string<i8>, basic_string<i8>>({
                add_str(t.p(), c"Parser Error: ".as_ptr(), reason);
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

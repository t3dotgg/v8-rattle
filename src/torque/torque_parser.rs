// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/torque-parser.cc

use crate::include::v8_maybe::{Destroy, NewWithZone};
use crate::lib::map;
use crate::lib::ctype::{isalnum, isalpha, isdigit, isspace, isxdigit};
use crate::lib::functional::less;
use crate::lib::hash_table::{HashNodeBoolString, __hash_iterator};
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, back_inserter};
use crate::lib::map::{MapAnnotationParameter, __map_const_iterator};
use crate::lib::memory::{allocator, unique_ptr_2};
use crate::lib::optional::{
    NULLOPT, OptionalAnnotationParameter, OptionalImplicitParameters, OptionalParseResult, OptionalStringBasicString,
    OptionalTypeExpression, __optional_destruct_base, __optional_storage_base, nullopt_t, optional,
};
use crate::lib::set::SetStringString;
use crate::lib::stdexcept::{invalid_argument, out_of_range};
use crate::lib::string::{add, add_copy, add_copy_copy_str, add_str_copy, eq_str, string};
use crate::lib::tree::{
    TreeConstIteratorStringAnnotationParameter, TreeNodeAnnotationParameter, __tree_node, __tree_node_destructor,
    eq_tree_const_iterator, ne_tree_const_iterator,
};
use crate::lib::unordered_map::{UnorderedMapBoolString, __hash_map_iterator, eq};
use crate::lib::utility::pair;
use crate::lib::vector::{GenericParameters, LabelAndTypesVector, NameVector, VectorDeclaration, vector};
use crate::src::base::contextual::{Construct_2, ContextualVariable, ContextualVariableScope};
use crate::src::base::flags::{AbstractTypeFlags, ClassFlags, StructFlags, bitand_4, bitor};
use crate::src::base::logging::unreachable;
use crate::src::heap::memory_pool::ConstructMove;
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::ast::{
    AbstractTypeDeclaration, Annotation, AnnotationParameter, AssertKind, AssertStatement, AssignmentExpression, Ast,
    AstNode, BasicTypeExpression, BitFieldDeclaration, BitFieldStructDeclaration, BlockStatement, BreakStatement,
    CallExpression, CallMethodExpression, CallableDeclaration, ClassBody, ClassFieldExpression, ClassFieldIndexInfo,
    ConditionalAnnotation, ConditionalAnnotationType, ConditionalExpression, ConstDeclaration, ContinueStatement,
    CppIncludeDeclaration, CurrentAst, DebugStatementKind, Declaration, EnumDescription, EnumDescriptionEntry,
    Expression, ExpressionStatement, ExternConstDeclaration, ForLoopStatement, FunctionTypeExpression,
    GenericCallableDeclaration, GenericParameter, GenericTypeDeclaration, HandlerKind, Identifier,
    IdentifierExpression, IfStatement, ImplicitKind, ImplicitParameters, IncludeSelector, IncrementDecrementExpression,
    IncrementDecrementOperator, InstanceTypeConstraints, IntrinsicCallExpression, IntrinsicDeclaration, LabelAndTypes,
    NameAndExpression, NameAndTypeExpression, NamespaceDeclaration, NewExpression, ParameterList, ReturnStatement,
    Statement, StructDeclaration, StructExpression, StructFieldExpression, TryHandler, TryLabelExpression,
    TypeDeclaration, TypeExpression, TypeswitchCase, VarDeclarationStatement, make_node, make_node_2, make_node_3,
    make_node_assume_type_impossible_expression, make_node_basic_type_expression, make_node_block_statement,
    make_node_class_declaration, make_node_const_declaration, make_node_debug_statement,
    make_node_dereference_expression, make_node_element_access_expression_expression,
    make_node_expression_statement_expression, make_node_expression_statement_ptr, make_node_extern_const_declaration,
    make_node_external_builtin_declaration, make_node_external_macro_declaration,
    make_node_external_runtime_declaration, make_node_field_access_expression,
    make_node_floating_point_literal_expression, make_node_goto_statement, make_node_identifier,
    make_node_identifier_expression_identifier, make_node_identifier_expression_string, make_node_identifier_str,
    make_node_identifier_string, make_node_integer_literal_expression, make_node_logical_and_expression,
    make_node_logical_or_expression, make_node_ptr, make_node_ptr_2, make_node_ptr_3, make_node_ptr_vector,
    make_node_return_statement_expression, make_node_return_statement_expression_optional,
    make_node_return_statement_intrinsic_call_expression, make_node_specialization_declaration,
    make_node_spread_expression, make_node_statement_expression_block_statement,
    make_node_statement_expression_statement, make_node_string_literal_expression, make_node_tail_call_statement,
    make_node_torque_builtin_declaration, make_node_torque_macro_declaration,
    make_node_try_label_expression_expression, make_node_try_label_expression_statement_expression,
    make_node_type_alias_declaration, make_node_union_type_expression_basic_type_expression,
    make_node_union_type_expression_type_expression_basic_type_expression,
    make_node_union_type_expression_type_expression_type_expression, make_node_vector, make_node_vector_2,
    make_node_while_statement,
};
use crate::src::torque::constants::{
    ANNOTATION_ABSTRACT, ANNOTATION_CPP_ACQUIRE_LOAD, ANNOTATION_CPP_OBJECT_LAYOUT_DEFINITION,
    ANNOTATION_CPP_RELAXED_LOAD, ANNOTATION_CPP_RELAXED_STORE, ANNOTATION_CPP_RELEASE_STORE, ANNOTATION_CPP_SCOPE,
    ANNOTATION_CUSTOM_CPP_CLASS, ANNOTATION_CUSTOM_INTERFACE_DESCRIPTOR, ANNOTATION_CUSTOM_MAP,
    ANNOTATION_CUSTOM_WEAK_MARKING, ANNOTATION_DO_NOT_GENERATE_CAST, ANNOTATION_DO_NOT_GENERATE_CPP_CLASS,
    ANNOTATION_DO_NOT_GENERATE_INSTANCE_TYPE_CHECK, ANNOTATION_EXPORT, ANNOTATION_HAS_SAME_INSTANCE_TYPE_AS_PARENT,
    ANNOTATION_HIGHEST_INSTANCE_TYPE_WITHIN_PARENT, ANNOTATION_IF, ANNOTATION_IFNOT, ANNOTATION_INCREMENT_USE_COUNTER,
    ANNOTATION_INSTANCE_TYPE_VALUE, ANNOTATION_LOWEST_INSTANCE_TYPE_WITHIN_PARENT,
    ANNOTATION_RESERVE_BITS_IN_INSTANCE_TYPE, ANNOTATION_SAME_ENUM_VALUE_AS, ANNOTATION_SUPPORTS_TSA,
    ANNOTATION_USE_PARENT_TYPE_CHECKER, AbstractTypeFlag, CONSTEXPR_TYPE_PREFIX, CONST_REFERENCE_TYPE_STRING,
    ClassFlag, FieldSynchronization, MUTABLE_REFERENCE_TYPE_STRING, StructFlag, TORQUE_INTERNAL_NAMESPACE_STRING,
    get_constexpr_name,
};
use crate::src::torque::copies::lib::algorithm::copy_if_class_field_expression;
use crate::src::torque::declarations::{CATCH_LABEL_NAME, NEXT_CASE_LABEL_NAME};
use crate::src::torque::earley_parser::{
    Grammar, Id, Id_2, MatchedInput, ParseResult, ParseResultHolder, ParseResultHolder_2, ParseResultIterator, Rule,
    Symbol, TryOrDefault, TypeId, as_singleton_vector_make_bit_field_struct_declaration,
    as_singleton_vector_make_cpp_include_declaration, as_singleton_vector_make_extern_const_declaration,
    as_singleton_vector_make_external_runtime, as_singleton_vector_make_intrinsic_declaration,
    as_singleton_vector_make_namespace_declaration, as_singleton_vector_make_struct_declaration, default_action,
};
use crate::src::torque::global_context::TargetArchitecture;
use crate::src::torque::source_positions::{CurrentSourcePosition, SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::utils::{
    MessageBuilder, error, error_4, error_i8_6, is_lower_camel_case, is_snake_case, is_upper_camel_case,
    is_valid_namespace_const_name, is_valid_type_name, lint, lint_2, lint_3, lint_string, report_error,
    report_error_i8_2, report_error_i8_4, string_literal_unquote,
};
use crate::third_party::libc__::src::src::string::{stod, stoi, stoull, to_string_usize};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionWithSource {
    pub expression: *mut Expression,
    pub source: string,
}

impl ExpressionWithSource {
    #[inline]
    pub unsafe fn new_move(other: *mut Self) -> Self {
        Self { expression: (*other).expression, source: string::new_move(&raw mut (*other).source) }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).source); }
}

rt::forward!(ExpressionWithSource as NewWithZone<*mut ExpressionWithSource, (), false, (), (), false>: new(other: *mut Self) -> Self = Self::new_move);

impl rt::Destroy for ExpressionWithSource {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpressionWithSource) { ExpressionWithSource::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EnumEntry {
    pub name: *mut Identifier,
    pub type_: optional<*mut TypeExpression>,
    pub alias_entry: OptionalStringBasicString,
}

impl EnumEntry {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, other: *mut Self) {
        (*this).name = (*other).name;
        (*this).type_ = (*other).type_;
        OptionalStringBasicString::construct_move_optional_move(
            &raw mut (*this).alias_entry,
            &raw mut (*other).alias_entry,
        );
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OptionalStringBasicString::destroy(&raw mut (*this).alias_entry); }
}

rt::forward!(EnumEntry as ConstructMove<*mut EnumEntry, 0, (), (), (), (), (), (), (), (), (), ()>: construct_move(this: *mut Self, other: *mut Self) = Self::construct_move);
rt::forward!(EnumEntry as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl rt::Destroy for EnumEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut EnumEntry) { EnumEntry::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BuildFlags {
    pub build_flags: UnorderedMapBoolString,
}

impl BuildFlags {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { UnorderedMapBoolString::destroy_7(&raw mut (*this).build_flags); }
}

rt::forward!(BuildFlags as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl BuildFlags {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).build_flags = UnorderedMapBoolString::new();

        *UnorderedMapBoolString::index_move_2(
            &raw mut (*this).build_flags,
            &mut rt::scoped(string::with_s(c"V8_EXTERNAL_CODE_SPACE".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ) = true;
        *UnorderedMapBoolString::index_move_2(
            &raw mut (*this).build_flags,
            &mut rt::scoped(string::with_s(c"TAGGED_SIZE_8_BYTES".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ) = TargetArchitecture::tagged_size() == 8;
        *UnorderedMapBoolString::index_move_2(
            &raw mut (*this).build_flags,
            &mut rt::scoped(string::with_s(c"V8_ENABLE_UNDEFINED_DOUBLE".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ) = true;
        *UnorderedMapBoolString::index_move_2(
            &raw mut (*this).build_flags,
            &mut rt::scoped(string::with_s(
                c"V8_ENABLE_EXPERIMENTAL_TSA_BUILTINS".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ) = false;
        *UnorderedMapBoolString::index_move_2(
            &raw mut (*this).build_flags,
            &mut rt::scoped(string::with_s(
                c"V8_ENABLE_EXPERIMENTAL_TSA_BUILTINS_WITHOUT_TQ_TO_TSA".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ) = false;
        *UnorderedMapBoolString::index_move_2(
            &raw mut (*this).build_flags,
            &mut rt::scoped(string::with_s(c"V8_INTL_SUPPORT".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ) = true;
        *UnorderedMapBoolString::index_move_2(
            &raw mut (*this).build_flags,
            &mut rt::scoped(string::with_s(c"V8_ENABLE_SWISS_NAME_DICTIONARY".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ) = false;
        *UnorderedMapBoolString::index_move_2(
            &raw mut (*this).build_flags,
            &mut rt::scoped(string::with_s(
                c"V8_ENABLE_DESCRIPTOR_ARRAY_LOOKUP_TABLE".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ) = false;
        *UnorderedMapBoolString::index_move_2(
            &raw mut (*this).build_flags,
            &mut rt::scoped(string::with_s(c"V8_ENABLE_JAVASCRIPT_PROMISE_HOOKS".as_ptr(), rt::zeroed!(allocator<i8>)))
                .0,
        ) = false;
        *UnorderedMapBoolString::index_move_2(
            &raw mut (*this).build_flags,
            &mut rt::scoped(string::with_s(
                c"V8_ENABLE_CONTINUATION_PRESERVED_EMBEDDER_DATA".as_ptr(),
                rt::zeroed!(allocator<i8>),
            ))
            .0,
        ) = true;
        *UnorderedMapBoolString::index_move_2(
            &raw mut (*this).build_flags,
            &mut rt::scoped(string::with_s(c"TRUE_FOR_TESTING".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ) = true;
        *UnorderedMapBoolString::index_move_2(
            &raw mut (*this).build_flags,
            &mut rt::scoped(string::with_s(c"FALSE_FOR_TESTING".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ) = false;
        *UnorderedMapBoolString::index_move_2(
            &raw mut (*this).build_flags,
            &mut rt::scoped(string::with_s(c"V8_SCRIPTORMODULE_LEGACY_LIFETIME".as_ptr(), rt::zeroed!(allocator<i8>)))
                .0,
        ) = false;
        *UnorderedMapBoolString::index_move_2(
            &raw mut (*this).build_flags,
            &mut rt::scoped(string::with_s(c"V8_ENABLE_WEBASSEMBLY".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ) = true;
        *UnorderedMapBoolString::index_move_2(
            &raw mut (*this).build_flags,
            &mut rt::scoped(string::with_s(c"WASM_CODE_POINTER_NEEDS_PADDING".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ) = TargetArchitecture::tagged_size() == 8;
        *UnorderedMapBoolString::index_move_2(
            &raw mut (*this).build_flags,
            &mut rt::scoped(string::with_s(c"V8_ENABLE_SANDBOX".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ) = true;
        *UnorderedMapBoolString::index_move_2(
            &raw mut (*this).build_flags,
            &mut rt::scoped(string::with_s(c"DEBUG".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ) = false;
        *UnorderedMapBoolString::index_move_2(
            &raw mut (*this).build_flags,
            &mut rt::scoped(string::with_s(c"V8_ENABLE_DRUMBRAKE".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ) = false;
        *UnorderedMapBoolString::index_move_2(
            &raw mut (*this).build_flags,
            &mut rt::scoped(string::with_s(c"V8_ENABLE_SEEDED_ARRAY_INDEX_HASH".as_ptr(), rt::zeroed!(allocator<i8>)))
                .0,
        ) = false;
        *UnorderedMapBoolString::index_move_2(
            &raw mut (*this).build_flags,
            &mut rt::scoped(string::with_s(c"V8_IS_TSAN".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        ) = false;
    }

    #[inline]
    pub unsafe fn get_flag(name: *const string, mut production: *const i8) -> bool {
        let it: __hash_map_iterator<__hash_iterator<*mut HashNodeBoolString>> = UnorderedMapBoolString::find_mut_string(
            &raw mut (*ContextualVariable::<Self, Self>::get()).build_flags,
            name,
        );
        if eq::<string, bool>(
            it,
            UnorderedMapBoolString::end_mut(&raw mut (*ContextualVariable::<Self, Self>::get()).build_flags),
        ) {
            {
                report_error_i8_2::<22, *mut *const i8, 3, *const string, 43, *mut *const i8, *const string>(
                    rt::literal(b"Unknown flag used in \0"),
                    &raw mut production,
                    rt::literal(b": \0"),
                    name,
                    rt::literal(b". Please add it to the list in BuildFlags.\0"),
                );
                return rt::nothing();
            };
        }
        (*it.arrow()).second
    }
}

impl rt::Destroy for BuildFlags {
    #[inline(always)]
    unsafe fn destroy(this: *mut BuildFlags) { BuildFlags::destroy(this) }
}

rt::forward!(BuildFlags as Construct_2: construct(this: *mut Self) = Self::construct);

pub static PARSE_RESULT_HOLDER_ID: rt::Const<TypeId> = rt::Const::new(TypeId::StdString);

rt::forward!(ParseResultHolder<string> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID);

pub static PARSE_RESULT_HOLDER_ID_2: rt::Const<TypeId> = rt::Const::new(TypeId::Bool);

rt::forward!(ParseResultHolder_2<bool> as Id_2: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_2);

pub static PARSE_RESULT_HOLDER_ID_3: rt::Const<TypeId> = rt::Const::new(TypeId::Int32);

rt::forward!(ParseResultHolder_2<i32> as Id_2: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_3);

pub static PARSE_RESULT_HOLDER_ID_4: rt::Const<TypeId> = rt::Const::new(TypeId::OptionalInt32);

rt::forward!(ParseResultHolder_2<optional<i32>> as Id_2: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_4);

pub static PARSE_RESULT_HOLDER_ID_5: rt::Const<TypeId> = rt::Const::new(TypeId::Double);

rt::forward!(ParseResultHolder<f64> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_5);

pub static PARSE_RESULT_HOLDER_ID_6: rt::Const<TypeId> = rt::Const::new(TypeId::IntegerLiteral);

rt::forward!(ParseResultHolder<IntegerLiteral> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_6);

pub static PARSE_RESULT_HOLDER_ID_7: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfString);

rt::forward!(ParseResultHolder<vector<string, allocator<string>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_7);

pub static PARSE_RESULT_HOLDER_ID_8: rt::Const<TypeId> = rt::Const::new(TypeId::DeclarationPtr);

rt::forward!(ParseResultHolder<*mut Declaration> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_8);

pub static PARSE_RESULT_HOLDER_ID_9: rt::Const<TypeId> = rt::Const::new(TypeId::TypeExpressionPtr);

rt::forward!(ParseResultHolder<*mut TypeExpression> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_9);

pub static PARSE_RESULT_HOLDER_ID_10: rt::Const<TypeId> = rt::Const::new(TypeId::OptionalTypeExpressionPtr);

rt::forward!(ParseResultHolder<optional<*mut TypeExpression>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_10);

pub static PARSE_RESULT_HOLDER_ID_11: rt::Const<TypeId> = rt::Const::new(TypeId::TryHandlerPtr);

rt::forward!(ParseResultHolder<*mut TryHandler> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_11);

pub static PARSE_RESULT_HOLDER_ID_12: rt::Const<TypeId> = rt::Const::new(TypeId::ExpressionPtr);

rt::forward!(ParseResultHolder<*mut Expression> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_12);

pub static PARSE_RESULT_HOLDER_ID_13: rt::Const<TypeId> = rt::Const::new(TypeId::IdentifierPtr);

rt::forward!(ParseResultHolder<*mut Identifier> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_13);

pub static PARSE_RESULT_HOLDER_ID_14: rt::Const<TypeId> = rt::Const::new(TypeId::OptionalIdentifierPtr);

rt::forward!(ParseResultHolder<optional<*mut Identifier>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_14);

pub static PARSE_RESULT_HOLDER_ID_15: rt::Const<TypeId> = rt::Const::new(TypeId::StatementPtr);

rt::forward!(ParseResultHolder<*mut Statement> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_15);

pub static PARSE_RESULT_HOLDER_ID_16: rt::Const<TypeId> = rt::Const::new(TypeId::NameAndTypeExpression);

rt::forward!(ParseResultHolder<NameAndTypeExpression> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_16);

pub static PARSE_RESULT_HOLDER_ID_17: rt::Const<TypeId> = rt::Const::new(TypeId::EnumEntry);

rt::forward!(ParseResultHolder<EnumEntry> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_17);

pub static PARSE_RESULT_HOLDER_ID_18: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfEnumEntry);

rt::forward!(ParseResultHolder<vector<EnumEntry, allocator<EnumEntry>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_18);

pub static PARSE_RESULT_HOLDER_ID_19: rt::Const<TypeId> = rt::Const::new(TypeId::NameAndExpression);

rt::forward!(ParseResultHolder<NameAndExpression> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_19);

pub static PARSE_RESULT_HOLDER_ID_20: rt::Const<TypeId> = rt::Const::new(TypeId::Annotation);

rt::forward!(ParseResultHolder<Annotation> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_20);

pub static PARSE_RESULT_HOLDER_ID_21: rt::Const<TypeId> = rt::Const::new(TypeId::VectorOfAnnotation);

rt::forward!(ParseResultHolder<vector<Annotation, allocator<Annotation>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_21);

pub static PARSE_RESULT_HOLDER_ID_22: rt::Const<TypeId> = rt::Const::new(TypeId::AnnotationParameter);

rt::forward!(ParseResultHolder<AnnotationParameter> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_22);

pub static PARSE_RESULT_HOLDER_ID_23: rt::Const<TypeId> = rt::Const::new(TypeId::OptionalAnnotationParameter);

rt::forward!(ParseResultHolder<OptionalAnnotationParameter> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_23);

pub static PARSE_RESULT_HOLDER_ID_24: rt::Const<TypeId> = rt::Const::new(TypeId::ClassFieldExpression);

rt::forward!(ParseResultHolder<ClassFieldExpression> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_24);

pub static PARSE_RESULT_HOLDER_ID_25: rt::Const<TypeId> = rt::Const::new(TypeId::StructFieldExpression);

rt::forward!(ParseResultHolder<StructFieldExpression> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_25);

pub static PARSE_RESULT_HOLDER_ID_26: rt::Const<TypeId> = rt::Const::new(TypeId::BitFieldDeclaration);

rt::forward!(ParseResultHolder<BitFieldDeclaration> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_26);

pub static PARSE_RESULT_HOLDER_ID_27: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfNameAndTypeExpression);

rt::forward!(ParseResultHolder<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_27);

pub static PARSE_RESULT_HOLDER_ID_28: rt::Const<TypeId> = rt::Const::new(TypeId::ImplicitParameters);

rt::forward!(ParseResultHolder<ImplicitParameters> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_28);

pub static PARSE_RESULT_HOLDER_ID_29: rt::Const<TypeId> = rt::Const::new(TypeId::OptionalImplicitParameters);

rt::forward!(ParseResultHolder<OptionalImplicitParameters> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_29);

pub static PARSE_RESULT_HOLDER_ID_30: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfNameAndExpression);

rt::forward!(ParseResultHolder<vector<NameAndExpression, allocator<NameAndExpression>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_30);

pub static PARSE_RESULT_HOLDER_ID_31: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfClassFieldExpression);

rt::forward!(ParseResultHolder<vector<ClassFieldExpression, allocator<ClassFieldExpression>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_31);

pub static PARSE_RESULT_HOLDER_ID_32: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfStructFieldExpression);

rt::forward!(ParseResultHolder<vector<StructFieldExpression, allocator<StructFieldExpression>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_32);

pub static PARSE_RESULT_HOLDER_ID_33: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfBitFieldDeclaration);

rt::forward!(ParseResultHolder<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_33);

pub static PARSE_RESULT_HOLDER_ID_34: rt::Const<TypeId> = rt::Const::new(TypeId::IncrementDecrementOperator);

rt::forward!(ParseResultHolder_2<IncrementDecrementOperator> as Id_2: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_34);

pub static PARSE_RESULT_HOLDER_ID_35: rt::Const<TypeId> = rt::Const::new(TypeId::OptionalStdString);

rt::forward!(ParseResultHolder<OptionalStringBasicString> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_35);

pub static PARSE_RESULT_HOLDER_ID_36: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfStatementPtr);

rt::forward!(ParseResultHolder<vector<*mut Statement, allocator<*mut Statement>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_36);

pub static PARSE_RESULT_HOLDER_ID_37: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfDeclarationPtr);

rt::forward!(ParseResultHolder<vector<*mut Declaration, allocator<*mut Declaration>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_37);

pub static PARSE_RESULT_HOLDER_ID_38: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfStdVectorOfDeclarationPtr);

rt::forward!(ParseResultHolder<VectorDeclaration> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_38);

pub static PARSE_RESULT_HOLDER_ID_39: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfExpressionPtr);

rt::forward!(ParseResultHolder<vector<*mut Expression, allocator<*mut Expression>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_39);

pub static PARSE_RESULT_HOLDER_ID_40: rt::Const<TypeId> = rt::Const::new(TypeId::ExpressionWithSource);

rt::forward!(ParseResultHolder<ExpressionWithSource> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_40);

pub static PARSE_RESULT_HOLDER_ID_41: rt::Const<TypeId> = rt::Const::new(TypeId::ParameterList);

rt::forward!(ParseResultHolder<ParameterList> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_41);

pub static PARSE_RESULT_HOLDER_ID_42: rt::Const<TypeId> = rt::Const::new(TypeId::TypeList);

rt::forward!(ParseResultHolder<vector<*mut TypeExpression, allocator<*mut TypeExpression>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_42);

pub static PARSE_RESULT_HOLDER_ID_43: rt::Const<TypeId> = rt::Const::new(TypeId::OptionalTypeList);

pub static PARSE_RESULT_HOLDER_ID_44: rt::Const<TypeId> = rt::Const::new(TypeId::LabelAndTypes);

rt::forward!(ParseResultHolder<LabelAndTypes> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_44);

pub static PARSE_RESULT_HOLDER_ID_45: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfLabelAndTypes);

rt::forward!(ParseResultHolder<LabelAndTypesVector> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_45);

pub static PARSE_RESULT_HOLDER_ID_46: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfTryHandlerPtr);

rt::forward!(ParseResultHolder<vector<*mut TryHandler, allocator<*mut TryHandler>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_46);

pub static PARSE_RESULT_HOLDER_ID_47: rt::Const<TypeId> = rt::Const::new(TypeId::OptionalStatementPtr);

rt::forward!(ParseResultHolder<optional<*mut Statement>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_47);

pub static PARSE_RESULT_HOLDER_ID_48: rt::Const<TypeId> = rt::Const::new(TypeId::OptionalExpressionPtr);

rt::forward!(ParseResultHolder<optional<*mut Expression>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_48);

pub static PARSE_RESULT_HOLDER_ID_49: rt::Const<TypeId> = rt::Const::new(TypeId::TypeswitchCase);

rt::forward!(ParseResultHolder<TypeswitchCase> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_49);

pub static PARSE_RESULT_HOLDER_ID_50: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfTypeswitchCase);

rt::forward!(ParseResultHolder<vector<TypeswitchCase, allocator<TypeswitchCase>>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_50);

pub static PARSE_RESULT_HOLDER_ID_51: rt::Const<TypeId> = rt::Const::new(TypeId::StdVectorOfIdentifierPtr);

pub static PARSE_RESULT_HOLDER_ID_52: rt::Const<TypeId> = rt::Const::new(TypeId::OptionalClassBody);

rt::forward!(ParseResultHolder<optional<*mut ClassBody>> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_52);

pub static PARSE_RESULT_HOLDER_ID_53: rt::Const<TypeId> = rt::Const::new(TypeId::GenericParameter);

rt::forward!(ParseResultHolder<GenericParameter> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_53);

pub static PARSE_RESULT_HOLDER_ID_54: rt::Const<TypeId> = rt::Const::new(TypeId::GenericParameters);

rt::forward!(ParseResultHolder<GenericParameters> as Id: value() -> &'static rt::Const<TypeId> = &PARSE_RESULT_HOLDER_ID_54);

pub unsafe fn add_global_declarations(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let mut declarations = rt::room!(vector<*mut Declaration, allocator<*mut Declaration>>);
    ParseResultIterator::next_as_2::<vector<*mut Declaration, allocator<*mut Declaration>>>(
        &raw mut declarations,
        child_results,
    );
    let _declarations = rt::guard(&raw mut declarations);
    for declaration in rt::values(
        vector::<*mut Declaration, allocator<*mut Declaration>>::begin_mut(&raw mut declarations).__i,
        vector::<*mut Declaration, allocator<*mut Declaration>>::end_mut(&raw mut declarations).__i,
    ) {
        vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_copy_5(
            Ast::declarations(ContextualVariable::<CurrentAst, Ast>::get()),
            declaration,
        );
    }
    *ret = OptionalParseResult::from_nullopt_t(NULLOPT);
}

pub unsafe fn naming_convention_error_string(
    type_: *const string,
    name: *const string,
    convention: *const string,
    pos: SourcePosition,
) {
    {
        rt::temp!(t, MessageBuilder);
        MessageBuilder::position(
            {
                lint_string(
                    t.p(),
                    type_,
                    rt::literal(b" \"\0"),
                    name,
                    rt::literal(b"\" does not follow \"\0"),
                    convention,
                    rt::literal(b"\" naming convention.\0"),
                );
                t.live()
            },
            pos,
        );
    }
}

pub unsafe fn naming_convention_error(type_: *const string, name: *const Identifier, convention: *const string) {
    naming_convention_error_string(type_, &raw const (*name).value, convention, (*name).base.pos);
}

pub unsafe fn lint_generic_parameters(parameters: *const GenericParameters) {
    for parameter in rt::values(GenericParameters::begin(parameters).__i, GenericParameters::end(parameters).__i) {
        if !is_upper_camel_case(string::to_string_view(&raw const (*parameter.name).value)) {
            naming_convention_error(
                &rt::scoped(string::with_s(c"Generic parameter".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                parameter.name,
                &rt::scoped(string::with_s(c"UpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            );
        }
    }
}

pub unsafe fn concat_list(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let mut list_of_lists = rt::room!(VectorDeclaration);
    ParseResultIterator::next_as_2::<VectorDeclaration>(&raw mut list_of_lists, child_results);
    let _list_of_lists = rt::guard(&raw mut list_of_lists);
    rt::scoped!(
        vector<*mut Declaration, allocator<*mut Declaration>>,
        result = vector::<*mut Declaration, allocator<*mut Declaration>>::new()
    );
    for list in rt::each(
        VectorDeclaration::begin_mut(&raw mut list_of_lists).__i,
        VectorDeclaration::end_mut(&raw mut list_of_lists).__i,
    ) {
        vector::<*mut Declaration, allocator<*mut Declaration>>::insert_copy_with_last_declaration(
            &raw mut result,
            __wrap_iter::<*const *mut Declaration>::from_ptr(
                vector::<*mut Declaration, allocator<*mut Declaration>>::end_mut(&raw mut result),
            ),
            vector::<*mut Declaration, allocator<*mut Declaration>>::begin_mut(list),
            vector::<*mut Declaration, allocator<*mut Declaration>>::end_mut(list),
        );
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                &mut rt::scoped(vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn check_not_deferred_statement(statement: *mut Statement) {
    rt::local!(source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
    ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
        source_position,
        &raw mut (*statement).base.pos,
    );
    let _source_position = rt::guard(source_position);
    let block: *mut BlockStatement = BlockStatement::dynamic_cast(statement as *mut AstNode);
    if !block.is_null() {
        if (*block).deferred {
            {
                rt::temp!(t, MessageBuilder);
                lint_2::<72>(
                    t.p(),
                    rt::literal(b"cannot use deferred with a statement block here, it will have no effect\0"),
                );
                t.live();
            }
        }
    }
}

pub unsafe fn add_constexpr(type_: *mut TypeExpression) -> *mut TypeExpression {
    let basic: *mut BasicTypeExpression = BasicTypeExpression::dynamic_cast(type_ as *mut AstNode);
    if basic.is_null() {
        {
            rt::temp!(t, MessageBuilder);
            {
                MessageBuilder::throw({
                    error::<*const [i8; 28], *const [i8; 28]>(t.p(), rt::literal(b"Unsupported extends clause.\0"));
                    t.live()
                });
                return rt::nothing();
            }
        }
    }
    {
        rt::temp!(t, vector<string, allocator<string>>);
        rt::temp!(t_2, string);
        rt::temp!(t_3, vector<*mut TypeExpression, allocator<*mut TypeExpression>>);
        make_node_identifier::<BasicTypeExpression>(
            {
                *t.p() = vector::<string, allocator<string>>::new_copy_3(&raw const (*basic).namespace_qualification);
                t.live()
            },
            make_node_identifier_string({
                add_str_copy(t_2.p(), *CONSTEXPR_TYPE_PREFIX.p(), &raw const (*(*basic).name).value);
                t_2.live()
            }),
            {
                *t_3.p() = vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_copy_2(
                    &raw const (*basic).generic_arguments,
                );
                t_3.live()
            },
        ) as *mut TypeExpression
    }
}

pub unsafe fn make_call_identifier_expression(
    callee: *mut IdentifierExpression,
    mut target: optional<*mut Expression>,
    arguments: *mut vector<*mut Expression, allocator<*mut Expression>>,
    otherwise: *const vector<*mut Statement, allocator<*mut Statement>>,
) -> *mut Expression {
    rt::scoped!(NameVector, labels = NameVector::new());
    // All IdentifierExpressions are treated as label names and can be directly
    // used as labels identifiers. All other statements in a call's otherwise
    // must create intermediate Labels for the otherwise's statement code.
    let mut label_id_count: usize = 0;
    rt::scoped!(
        vector<*mut TryHandler, allocator<*mut TryHandler>>,
        temp_labels = vector::<*mut TryHandler, allocator<*mut TryHandler>>::new()
    );
    for statement in rt::values(
        vector::<*mut Statement, allocator<*mut Statement>>::begin(otherwise).__i,
        vector::<*mut Statement, allocator<*mut Statement>>::end(otherwise).__i,
    ) {
        let e: *mut ExpressionStatement = ExpressionStatement::dynamic_cast(statement as *mut AstNode);
        if !e.is_null() {
            let id: *mut IdentifierExpression = IdentifierExpression::dynamic_cast((*e).expression as *mut AstNode);
            if !id.is_null() {
                if !vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::empty(
                    &raw const (*id).generic_arguments,
                ) {
                    {
                        report_error::<*const [i8; 50], *const [i8; 50]>(rt::literal(
                            b"An otherwise label cannot have generic parameters\0",
                        ));
                        return rt::nothing();
                    };
                }
                NameVector::push_back_copy_5(&raw mut labels, (*id).name);
                continue;
            }
        }
        let mut label_name = rt::room!(string);
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            add(
                &raw mut label_name,
                {
                    *t.p() = string::with_s(c"__label".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                {
                    to_string_usize(t_2.p(), label_id_count);
                    t_2.live()
                },
            );
        }
        let _label_name = rt::guard(&raw mut label_name);
        label_id_count = label_id_count.wrapping_add(1);
        let label_id: *mut Identifier =
            make_node_identifier_string(&mut rt::scoped(string::new_copy(&raw const label_name)).0);
        (*(label_id as *mut AstNode)).pos = SourcePosition::invalid();
        NameVector::push_back_copy_5(&raw mut labels, label_id);
        let handler: *mut TryHandler = {
            rt::temp!(t, ParameterList);
            make_node::<
                HandlerKind,
                *mut Identifier,
                *mut ParameterList,
                *mut Statement,
                TryHandler,
                ParameterList,
                *mut Statement,
            >(
                HandlerKind::Label,
                label_id,
                {
                    ParameterList::empty(t.p());
                    t.live()
                },
                statement,
            )
        };
        vector::<*mut TryHandler, allocator<*mut TryHandler>>::push_back_copy_5(&raw mut temp_labels, handler);
    }
    // Create nested try-label expression for all of the temporary Labels that
    // were created.
    let mut result: *mut Expression = if target.to_bool() {
        make_node::<
            *mut Expression,
            *mut IdentifierExpression,
            *mut vector<*mut Expression, allocator<*mut Expression>>,
            *mut NameVector,
            CallMethodExpression,
            vector<*mut Expression, allocator<*mut Expression>>,
            NameVector,
        >(
            *optional::<*mut Expression>::deref_mut(&raw mut target),
            callee,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(arguments)).0,
            &mut rt::scoped(NameVector::new_move(&raw mut labels)).0,
        ) as *mut Expression
    } else {
        make_node_ptr_vector::<IdentifierExpression, Expression, Identifier, CallExpression>(
            callee,
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(arguments)).0,
            &mut rt::scoped(NameVector::new_move(&raw mut labels)).0,
        ) as *mut Expression
    };
    for label in rt::values(
        vector::<*mut TryHandler, allocator<*mut TryHandler>>::begin_mut(&raw mut temp_labels).__i,
        vector::<*mut TryHandler, allocator<*mut TryHandler>>::end_mut(&raw mut temp_labels).__i,
    ) {
        result = make_node_try_label_expression_expression(result, label) as *mut Expression;
    }
    result
}

pub unsafe fn make_call_identifier(
    callee: *mut Identifier,
    generic_arguments: *const vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
    arguments: *const vector<*mut Expression, allocator<*mut Expression>>,
    otherwise: *const vector<*mut Statement, allocator<*mut Statement>>,
) -> *mut Expression {
    rt::ok!(make_call_identifier_expression(
        make_node_vector_2::<*mut Identifier, *mut TypeExpression, IdentifierExpression>(
            callee,
            &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_copy_2(
                generic_arguments
            ))
            .0
        ),
        optional::<*mut Expression>::from_nullopt_t_nullopt_t(NULLOPT),
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_copy_2(arguments)).0,
        otherwise
    ))
}

pub unsafe fn make_call(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let callee: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let mut args = rt::room!(vector<*mut Expression, allocator<*mut Expression>>);
    ParseResultIterator::next_as_2::<vector<*mut Expression, allocator<*mut Expression>>>(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let mut otherwise = rt::room!(vector<*mut Statement, allocator<*mut Statement>>);
    ParseResultIterator::next_as_2::<vector<*mut Statement, allocator<*mut Statement>>>(
        &raw mut otherwise,
        child_results,
    );
    let _otherwise = rt::guard(&raw mut otherwise);
    let target: *mut IdentifierExpression = IdentifierExpression::cast(callee as *mut AstNode);
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolder<*mut Expression>>(rt::ok!(
                make_call_identifier_expression(
                    target,
                    optional::<*mut Expression>::from_nullopt_t_nullopt_t(NULLOPT),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
                    &raw const otherwise
                )
            )))
            .0,
        )
    };
}

pub unsafe fn make_method_call(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let this_arg: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let callee: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let mut args = rt::room!(vector<*mut Expression, allocator<*mut Expression>>);
    ParseResultIterator::next_as_2::<vector<*mut Expression, allocator<*mut Expression>>>(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let mut otherwise = rt::room!(vector<*mut Statement, allocator<*mut Statement>>);
    ParseResultIterator::next_as_2::<vector<*mut Statement, allocator<*mut Statement>>>(
        &raw mut otherwise,
        child_results,
    );
    let _otherwise = rt::guard(&raw mut otherwise);
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolder<*mut Expression>>(rt::ok!(
                make_call_identifier_expression(
                    make_node_identifier_expression_identifier(callee),
                    optional::<*mut Expression>::from_v_ref(this_arg),
                    &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
                    &raw const otherwise
                )
            )))
            .0,
        )
    };
}

pub unsafe fn make_new_expression(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let clear_padding: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    let type_: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let mut initializers = rt::room!(vector<NameAndExpression, allocator<NameAndExpression>>);
    ParseResultIterator::next_as_2::<vector<NameAndExpression, allocator<NameAndExpression>>>(
        &raw mut initializers,
        child_results,
    );
    let _initializers = rt::guard(&raw mut initializers);
    let result = make_node_ptr_2::<
        TypeExpression,
        vector<NameAndExpression, allocator<NameAndExpression>>,
        bool,
        NewExpression,
    >(
        type_,
        &mut rt::scoped(vector::<NameAndExpression, allocator<NameAndExpression>>::new_move(&raw mut initializers)).0,
        clear_padding,
    ) as *mut Expression;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolder<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_binary_operator(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let left: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let op: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let right: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolder<*mut Expression>>(rt::ok!(
                make_call_identifier(
                    op,
                    &rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new()).0,
                    &rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list_ptr(
                        initializer_list::of(&[left, right])
                    ))
                    .0,
                    &rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0
                )
            )))
            .0,
        )
    };
}

pub unsafe fn make_intrinsic_call_expression(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let callee: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let mut generic_arguments = rt::room!(vector<*mut TypeExpression, allocator<*mut TypeExpression>>);
    ParseResultIterator::next_as_2::<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>(
        &raw mut generic_arguments,
        child_results,
    );
    let _generic_arguments = rt::guard(&raw mut generic_arguments);
    let mut args = rt::room!(vector<*mut Expression, allocator<*mut Expression>>);
    ParseResultIterator::next_as_2::<vector<*mut Expression, allocator<*mut Expression>>>(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let result = make_node_ptr_vector::<Identifier, TypeExpression, Expression, IntrinsicCallExpression>(
        callee,
        &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(
            &raw mut generic_arguments,
        ))
        .0,
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut args)).0,
    ) as *mut Expression;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolder<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_unary_operator(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let op: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let e: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolder<*mut Expression>>(rt::ok!(
                make_call_identifier(
                    op,
                    &rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new()).0,
                    &rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list_ptr(
                        initializer_list::of(&[e])
                    ))
                    .0,
                    &rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0
                )
            )))
            .0,
        )
    };
}

pub unsafe fn make_spread_expression(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let spreadee: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let result = make_node_spread_expression(spreadee) as *mut Expression;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolder<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_implicit_parameter_list(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let kind: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let mut parameters = rt::room!(vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>);
    ParseResultIterator::next_as_2::<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>(
        &raw mut parameters,
        child_results,
    );
    let _parameters = rt::guard(&raw mut parameters);
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new::<ImplicitParameters>(
                &mut rt::scoped(ImplicitParameters {
                    kind,
                    parameters: vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::new_move(
                        &raw mut parameters,
                    ),
                })
                .0,
            ))
            .0,
        )
    };
}

pub unsafe fn add_parameter(parameter_list: *mut ParameterList, param: *const NameAndTypeExpression) {
    if !is_lower_camel_case(string::to_string_view(&raw const (*(*param).name).value)) {
        naming_convention_error(
            &rt::scoped(string::with_s(c"Parameter".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            (*param).name,
            &rt::scoped(string::with_s(c"lowerCamelCase".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
    NameVector::push_back_copy_5(&raw mut (*parameter_list).names, (*param).name);
    vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::push_back_copy_5(
        &raw mut (*parameter_list).types,
        (*param).type_,
    );
}

pub unsafe fn make_parameter_list_no_has_varargs_no_has_explicit_parameter_names(
    ret: *mut OptionalParseResult,
    child_results: *mut ParseResultIterator,
) {
    let mut implicit_params = rt::room!(OptionalImplicitParameters);
    ParseResultIterator::next_as_optional::<ImplicitParameters>(&raw mut implicit_params, child_results);
    let _implicit_params = rt::guard(&raw mut implicit_params);
    rt::scoped!(ParameterList, result = ParameterList::new());
    result.has_varargs = false;
    result.implicit_count = 0;
    result.implicit_kind = ImplicitKind::NoImplicit;
    if OptionalImplicitParameters::to_bool(&raw const implicit_params) {
        result.implicit_count = vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::size(
            &raw const (*OptionalImplicitParameters::arrow_mut_2(&raw mut implicit_params)).parameters,
        );
        if eq_str(
            &raw const (*(*OptionalImplicitParameters::arrow_mut_2(&raw mut implicit_params)).kind).value,
            c"implicit".as_ptr(),
        ) {
            result.implicit_kind = ImplicitKind::Implicit;
        } else {
            result.implicit_kind = ImplicitKind::JSImplicit;
        }
        result.implicit_kind_pos =
            (*(*OptionalImplicitParameters::arrow_mut_2(&raw mut implicit_params)).kind).base.pos;
        let range = &raw mut (*OptionalImplicitParameters::arrow_mut_2(&raw mut implicit_params)).parameters;
        for implicit_param in rt::each(
            vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::begin_mut(range).__i,
            vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::end_mut(range).__i,
        ) {
            add_parameter(&raw mut result, implicit_param);
        }
    }
    {
        let mut explicit_types = rt::room!(vector<*mut TypeExpression, allocator<*mut TypeExpression>>);
        ParseResultIterator::next_as_2::<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>(
            &raw mut explicit_types,
            child_results,
        );
        let _explicit_types = rt::guard(&raw mut explicit_types);
        for explicit_type in rt::values(
            vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::begin_mut(&raw mut explicit_types).__i,
            vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::end_mut(&raw mut explicit_types).__i,
        ) {
            vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::push_back_copy_5(
                &raw mut result.types,
                explicit_type,
            );
        }
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new::<ParameterList>(
                &mut rt::scoped(ParameterList::new_move(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_parameter_list_no_has_varargs_has_explicit_parameter_names(
    ret: *mut OptionalParseResult,
    child_results: *mut ParseResultIterator,
) {
    let mut implicit_params = rt::room!(OptionalImplicitParameters);
    ParseResultIterator::next_as_optional::<ImplicitParameters>(&raw mut implicit_params, child_results);
    let _implicit_params = rt::guard(&raw mut implicit_params);
    rt::scoped!(ParameterList, result = ParameterList::new());
    result.has_varargs = false;
    result.implicit_count = 0;
    result.implicit_kind = ImplicitKind::NoImplicit;
    if OptionalImplicitParameters::to_bool(&raw const implicit_params) {
        result.implicit_count = vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::size(
            &raw const (*OptionalImplicitParameters::arrow_mut_2(&raw mut implicit_params)).parameters,
        );
        if eq_str(
            &raw const (*(*OptionalImplicitParameters::arrow_mut_2(&raw mut implicit_params)).kind).value,
            c"implicit".as_ptr(),
        ) {
            result.implicit_kind = ImplicitKind::Implicit;
        } else {
            result.implicit_kind = ImplicitKind::JSImplicit;
        }
        result.implicit_kind_pos =
            (*(*OptionalImplicitParameters::arrow_mut_2(&raw mut implicit_params)).kind).base.pos;
        let range = &raw mut (*OptionalImplicitParameters::arrow_mut_2(&raw mut implicit_params)).parameters;
        for implicit_param in rt::each(
            vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::begin_mut(range).__i,
            vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::end_mut(range).__i,
        ) {
            add_parameter(&raw mut result, implicit_param);
        }
    }
    {
        let mut explicit_params = rt::room!(vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>);
        ParseResultIterator::next_as_2::<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>(
            &raw mut explicit_params,
            child_results,
        );
        let _explicit_params = rt::guard(&raw mut explicit_params);
        rt::scoped!(string, arguments_variable = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>)));
        for param in rt::each(
            vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::begin_mut(&raw mut explicit_params).__i,
            vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::end_mut(&raw mut explicit_params).__i,
        ) {
            add_parameter(&raw mut result, param);
        }
        string::assign_str_str_2(&raw mut result.arguments_variable, &raw const arguments_variable);
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new::<ParameterList>(
                &mut rt::scoped(ParameterList::new_move(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_parameter_list_has_varargs_no_has_explicit_parameter_names(
    ret: *mut OptionalParseResult,
    child_results: *mut ParseResultIterator,
) {
    let mut implicit_params = rt::room!(OptionalImplicitParameters);
    ParseResultIterator::next_as_optional::<ImplicitParameters>(&raw mut implicit_params, child_results);
    let _implicit_params = rt::guard(&raw mut implicit_params);
    rt::scoped!(ParameterList, result = ParameterList::new());
    result.has_varargs = true;
    result.implicit_count = 0;
    result.implicit_kind = ImplicitKind::NoImplicit;
    if OptionalImplicitParameters::to_bool(&raw const implicit_params) {
        result.implicit_count = vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::size(
            &raw const (*OptionalImplicitParameters::arrow_mut_2(&raw mut implicit_params)).parameters,
        );
        if eq_str(
            &raw const (*(*OptionalImplicitParameters::arrow_mut_2(&raw mut implicit_params)).kind).value,
            c"implicit".as_ptr(),
        ) {
            result.implicit_kind = ImplicitKind::Implicit;
        } else {
            result.implicit_kind = ImplicitKind::JSImplicit;
        }
        result.implicit_kind_pos =
            (*(*OptionalImplicitParameters::arrow_mut_2(&raw mut implicit_params)).kind).base.pos;
        let range = &raw mut (*OptionalImplicitParameters::arrow_mut_2(&raw mut implicit_params)).parameters;
        for implicit_param in rt::each(
            vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::begin_mut(range).__i,
            vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::end_mut(range).__i,
        ) {
            add_parameter(&raw mut result, implicit_param);
        }
    }
    {
        let mut explicit_types = rt::room!(vector<*mut TypeExpression, allocator<*mut TypeExpression>>);
        ParseResultIterator::next_as_2::<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>(
            &raw mut explicit_types,
            child_results,
        );
        let _explicit_types = rt::guard(&raw mut explicit_types);
        for explicit_type in rt::values(
            vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::begin_mut(&raw mut explicit_types).__i,
            vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::end_mut(&raw mut explicit_types).__i,
        ) {
            vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::push_back_copy_5(
                &raw mut result.types,
                explicit_type,
            );
        }
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new::<ParameterList>(
                &mut rt::scoped(ParameterList::new_move(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_parameter_list_has_varargs_has_explicit_parameter_names(
    ret: *mut OptionalParseResult,
    child_results: *mut ParseResultIterator,
) {
    let mut implicit_params = rt::room!(OptionalImplicitParameters);
    ParseResultIterator::next_as_optional::<ImplicitParameters>(&raw mut implicit_params, child_results);
    let _implicit_params = rt::guard(&raw mut implicit_params);
    rt::scoped!(ParameterList, result = ParameterList::new());
    result.has_varargs = true;
    result.implicit_count = 0;
    result.implicit_kind = ImplicitKind::NoImplicit;
    if OptionalImplicitParameters::to_bool(&raw const implicit_params) {
        result.implicit_count = vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::size(
            &raw const (*OptionalImplicitParameters::arrow_mut_2(&raw mut implicit_params)).parameters,
        );
        if eq_str(
            &raw const (*(*OptionalImplicitParameters::arrow_mut_2(&raw mut implicit_params)).kind).value,
            c"implicit".as_ptr(),
        ) {
            result.implicit_kind = ImplicitKind::Implicit;
        } else {
            result.implicit_kind = ImplicitKind::JSImplicit;
        }
        result.implicit_kind_pos =
            (*(*OptionalImplicitParameters::arrow_mut_2(&raw mut implicit_params)).kind).base.pos;
        let range = &raw mut (*OptionalImplicitParameters::arrow_mut_2(&raw mut implicit_params)).parameters;
        for implicit_param in rt::each(
            vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::begin_mut(range).__i,
            vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::end_mut(range).__i,
        ) {
            add_parameter(&raw mut result, implicit_param);
        }
    }
    {
        let mut explicit_params = rt::room!(vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>);
        ParseResultIterator::next_as_2::<vector<NameAndTypeExpression, allocator<NameAndTypeExpression>>>(
            &raw mut explicit_params,
            child_results,
        );
        let _explicit_params = rt::guard(&raw mut explicit_params);
        rt::scoped!(string, arguments_variable = string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>)));
        {
            rt::temp!(t, string);
            string::assign_move(&raw mut arguments_variable, {
                ParseResultIterator::next_as_2::<string>(t.p(), child_results);
                t.live()
            });
        }
        for param in rt::each(
            vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::begin_mut(&raw mut explicit_params).__i,
            vector::<NameAndTypeExpression, allocator<NameAndTypeExpression>>::end_mut(&raw mut explicit_params).__i,
        ) {
            add_parameter(&raw mut result, param);
        }
        string::assign_str_str_2(&raw mut result.arguments_variable, &raw const arguments_variable);
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new::<ParameterList>(
                &mut rt::scoped(ParameterList::new_move(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_assert_statement(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    rt::scoped!(
        string,
        kind_string =
            string::new_copy(&raw const (*ParseResultIterator::next_as::<*mut Identifier>(child_results)).value)
    );
    let mut expr_with_source = rt::room!(ExpressionWithSource);
    ParseResultIterator::next_as_2::<ExpressionWithSource>(&raw mut expr_with_source, child_results);
    let _expr_with_source = rt::guard(&raw mut expr_with_source);
    let mut kind = AssertKind::Dcheck;
    if eq_str(&raw const kind_string, c"dcheck".as_ptr()) {
        kind = AssertKind::Dcheck;
    } else if eq_str(&raw const kind_string, c"check".as_ptr()) {
        kind = AssertKind::Check;
    } else if eq_str(&raw const kind_string, c"sbxcheck".as_ptr()) {
        kind = AssertKind::SbxCheck;
    } else if eq_str(&raw const kind_string, c"static_assert".as_ptr()) {
        kind = AssertKind::StaticAssert;
    } else {
        unreachable!();
    }
    let result = make_node_ptr_3::<AssertKind, Expression, AssertStatement>(
        kind,
        expr_with_source.expression,
        &mut rt::scoped(string::new_copy(&raw const expr_with_source.source)).0,
    ) as *mut Statement;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolder<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_debug_statement(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    rt::scoped!(
        string,
        kind = string::new_copy(&raw const (*ParseResultIterator::next_as::<*mut Identifier>(child_results)).value)
    );
    let result = make_node_debug_statement(if eq_str(&raw const kind, c"unreachable".as_ptr()) {
        DebugStatementKind::Unreachable
    } else {
        DebugStatementKind::Debug
    }) as *mut Statement;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolder<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn deprecated_make_void_type(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    {
        rt::temp!(t, MessageBuilder);
        error::<*const [i8; 56], *const [i8; 56]>(
            t.p(),
            rt::literal(b"Default void return types are deprecated. Add `: void`.\0"),
        );
        t.live();
    }
    let result = make_node_identifier::<BasicTypeExpression>(
        &mut rt::scoped(vector::<string, allocator<string>>::new()).0,
        make_node_identifier_str(c"void".as_ptr()),
        &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new()).0,
    ) as *mut TypeExpression;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut TypeExpression, ParseResultHolder<*mut TypeExpression>>(result))
                .0,
        )
    };
}

pub unsafe fn make_external_macro(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
    let transitioning: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    let mut operator_name = rt::room!(OptionalStringBasicString);
    ParseResultIterator::next_as_optional::<string>(&raw mut operator_name, child_results);
    let _operator_name = rt::guard(&raw mut operator_name);
    let mut external_assembler_name = rt::room!(OptionalStringBasicString);
    ParseResultIterator::next_as_optional::<string>(&raw mut external_assembler_name, child_results);
    let _external_assembler_name = rt::guard(&raw mut external_assembler_name);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let mut generic_parameters = rt::room!(GenericParameters);
    ParseResultIterator::next_as_2::<GenericParameters>(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    lint_generic_parameters(&raw const generic_parameters);
    let mut args = rt::room!(ParameterList);
    ParseResultIterator::next_as_2::<ParameterList>(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let return_type: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let mut labels = rt::room!(LabelAndTypesVector);
    ParseResultIterator::next_as_2::<LabelAndTypesVector>(&raw mut labels, child_results);
    let _labels = rt::guard(&raw mut labels);
    rt::scoped!(
        vector<*mut Declaration, allocator<*mut Declaration>>,
        result = vector::<*mut Declaration, allocator<*mut Declaration>>::new()
    );
    if enabled {
        {
            rt::temp!(t, string);
            rt::temp!(t_2, OptionalStringBasicString);
            rt::temp!(t_3, ParameterList);
            rt::temp!(t_4, LabelAndTypesVector);
            vector::<*mut Declaration, allocator<*mut Declaration>>::assign_initializer_list_initializer_list(
                &raw mut result,
                initializer_list::of(&[make_node_external_macro_declaration(
                    transitioning,
                    {
                        *t.p() = if OptionalStringBasicString::to_bool(&raw const external_assembler_name) {
                            string::new_copy(OptionalStringBasicString::deref_mut(&raw mut external_assembler_name))
                        } else {
                            string::with_s(c"CodeStubAssembler".as_ptr(), rt::zeroed!(allocator<i8>))
                        };
                        t.live()
                    },
                    name,
                    {
                        OptionalStringBasicString::construct_copy(t_2.p(), &raw const operator_name);
                        t_2.live()
                    },
                    {
                        *t_3.p() = ParameterList::new_copy(&raw const args);
                        t_3.live()
                    },
                    return_type,
                    {
                        *t_4.p() = LabelAndTypesVector::new_move(&raw mut labels);
                        t_4.live()
                    },
                ) as *mut Declaration]),
            );
        }
    }
    if !GenericParameters::empty(&raw const generic_parameters) {
        {
            rt::temp!(t, MessageBuilder);
            error::<*const [i8; 37], *const [i8; 37]>(t.p(), rt::literal(b"External builtins cannot be generic.\0"));
            t.live();
        }
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                &mut rt::scoped(vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_intrinsic_declaration(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let mut generic_parameters = rt::room!(GenericParameters);
    ParseResultIterator::next_as_2::<GenericParameters>(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    lint_generic_parameters(&raw const generic_parameters);
    let mut args = rt::room!(ParameterList);
    ParseResultIterator::next_as_2::<ParameterList>(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let return_type: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let body: optional<*mut Statement> = ParseResultIterator::next_as::<optional<*mut Statement>>(child_results);
    let declaration: *mut CallableDeclaration = if body.to_bool() {
        make_node_torque_macro_declaration::<optional<*mut Statement>>(
            false,
            name,
            &mut rt::scoped(OptionalStringBasicString::new()).0,
            &mut rt::scoped(ParameterList::new_copy(&raw const args)).0,
            return_type,
            &mut rt::scoped(LabelAndTypesVector::new()).0,
            false,
            false,
            body,
        ) as *mut CallableDeclaration
    } else {
        make_node_ptr_2::<Identifier, ParameterList, *mut TypeExpression, IntrinsicDeclaration>(
            name,
            &mut rt::scoped(ParameterList::new_copy(&raw const args)).0,
            return_type,
        ) as *mut CallableDeclaration
    };
    let mut result = declaration as *mut Declaration;
    if !GenericParameters::empty(&raw const generic_parameters) {
        result = make_node_3::<GenericParameters, *mut CallableDeclaration, GenericCallableDeclaration>(
            &mut rt::scoped(GenericParameters::new_move(&raw mut generic_parameters)).0,
            declaration,
        ) as *mut Declaration;
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Declaration, ParseResultHolder<*mut Declaration>>(result)).0,
        )
    };
}

pub unsafe fn has_annotation(
    child_results: *mut ParseResultIterator,
    mut annotation: *const i8,
    mut declaration: *const i8,
) -> bool {
    let mut annotations = rt::room!(vector<Annotation, allocator<Annotation>>);
    ParseResultIterator::next_as_2::<vector<Annotation, allocator<Annotation>>>(&raw mut annotations, child_results);
    let _annotations = rt::guard(&raw mut annotations);
    if !vector::<Annotation, allocator<Annotation>>::empty(&raw const annotations) {
        if vector::<Annotation, allocator<Annotation>>::size(&raw const annotations) > 1
            || !eq_str(
                &raw const (*(*vector::<Annotation, allocator<Annotation>>::index_mut(&raw mut annotations, 0)).name)
                    .value,
                annotation,
            )
        {
            {
                rt::temp!(t, MessageBuilder);
                error_4::<*mut *const i8, *const [i8; 37], *mut *const i8, *const [i8; 12], *const [i8; 12]>(
                    t.p(),
                    &raw mut declaration,
                    rt::literal(b" declarations only support a single \0"),
                    &raw mut annotation,
                    rt::literal(b" annotation\0"),
                );
                t.live();
            }
        }
        return true;
    }
    false
}

pub unsafe fn has_export_annotation(child_results: *mut ParseResultIterator, declaration: *const i8) -> bool {
    has_annotation(child_results, *ANNOTATION_EXPORT.p(), declaration)
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AnnotationSet {
    pub set: SetStringString,
    pub map: MapAnnotationParameter,
}

impl AnnotationSet {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        MapAnnotationParameter::destroy_annotation_parameter(&raw mut (*this).map);
        SetStringString::destroy_4(&raw mut (*this).set);
    }

    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        iter: *mut ParseResultIterator,
        allowed_without_param: *const SetStringString,
        allowed_with_param: *const SetStringString,
    ) {
        SetStringString::construct(&raw mut (*this).set);

        MapAnnotationParameter::construct(&raw mut (*this).map);

        let mut list = rt::room!(vector<Annotation, allocator<Annotation>>);
        ParseResultIterator::next_as_2::<vector<Annotation, allocator<Annotation>>>(&raw mut list, iter);
        let _list = rt::guard(&raw mut list);
        for a in rt::each(
            vector::<Annotation, allocator<Annotation>>::begin_mut(&raw mut list).__i,
            vector::<Annotation, allocator<Annotation>>::end_mut(&raw mut list).__i,
        ) {
            if __optional_storage_base::<AnnotationParameter, __optional_destruct_base<AnnotationParameter>>::has_value(
                &raw const (*a).param.base.base.base.base.base,
            ) {
                if eq_tree_const_iterator::<string, __tree_node<string, string>>(
                    SetStringString::find_string(allowed_with_param, &raw const (*(*a).name).value),
                    SetStringString::end(allowed_with_param),
                ) {
                    let mut error_message: *const i8 = if eq_tree_const_iterator::<string, __tree_node<string, string>>(
                        SetStringString::find_string(allowed_without_param, &raw const (*(*a).name).value),
                        SetStringString::end(allowed_without_param),
                    ) {
                        c" is not allowed here".as_ptr()
                    } else {
                        c" cannot have parameter here".as_ptr()
                    };
                    {
                        rt::temp!(t, MessageBuilder);
                        MessageBuilder::position(
                            {
                                lint_3::<12, *mut string, *mut *const i8>(
                                    t.p(),
                                    rt::literal(b"Annotation \0"),
                                    &raw mut (*(*a).name).value,
                                    &raw mut error_message,
                                );
                                t.live()
                            },
                            (*(*a).name).base.pos,
                        );
                    }
                }
                if !MapAnnotationParameter::insert::<
                    unique_ptr_2<
                        TreeNodeAnnotationParameter,
                        __tree_node_destructor<allocator<TreeNodeAnnotationParameter>>,
                    >,
                >(
                    &raw mut (*this).map,
                    &mut rt::scoped(
                        pair::<string, pair<AnnotationParameter, SourcePosition>>::with_t1_string_basic_string(
                            &raw const (*(*a).name).value,
                            &rt::scoped(pair::<AnnotationParameter, SourcePosition>::with_u1_5::<
                                *const AnnotationParameter,
                            >(
                                OptionalAnnotationParameter::deref(&raw const (*a).param),
                                &raw mut (*(*a).name).base.pos,
                            ))
                            .0,
                        ),
                    )
                    .0,
                )
                .second
                {
                    {
                        rt::temp!(t, MessageBuilder);
                        MessageBuilder::position(
                            {
                                lint::<22>(t.p(), rt::literal(b"Duplicate annotation \0"), &raw mut (*(*a).name).value);
                                t.live()
                            },
                            (*(*a).name).base.pos,
                        );
                    }
                }
            } else {
                if eq_tree_const_iterator::<string, __tree_node<string, string>>(
                    SetStringString::find_string(allowed_without_param, &raw const (*(*a).name).value),
                    SetStringString::end(allowed_without_param),
                ) {
                    let mut error_message: *const i8 = if eq_tree_const_iterator::<string, __tree_node<string, string>>(
                        SetStringString::find_string(allowed_with_param, &raw const (*(*a).name).value),
                        SetStringString::end(allowed_with_param),
                    ) {
                        c" is not allowed here".as_ptr()
                    } else {
                        c" requires a parameter here".as_ptr()
                    };
                    {
                        rt::temp!(t, MessageBuilder);
                        MessageBuilder::position(
                            {
                                lint_3::<12, *mut string, *mut *const i8>(
                                    t.p(),
                                    rt::literal(b"Annotation \0"),
                                    &raw mut (*(*a).name).value,
                                    &raw mut error_message,
                                );
                                t.live()
                            },
                            (*(*a).name).base.pos,
                        );
                    }
                }
                if !SetStringString::insert_copy(&raw mut (*this).set, &raw const (*(*a).name).value).second {
                    {
                        rt::temp!(t, MessageBuilder);
                        MessageBuilder::position(
                            {
                                lint::<22>(t.p(), rt::literal(b"Duplicate annotation \0"), &raw mut (*(*a).name).value);
                                t.live()
                            },
                            (*(*a).name).base.pos,
                        );
                    }
                }
            }
        }
    }

    #[inline]
    pub unsafe fn contains(this: *const Self, s: *const string) -> bool {
        ne_tree_const_iterator::<string, __tree_node<string, string>>(
            SetStringString::find_string(&raw const (*this).set, s),
            SetStringString::end(&raw const (*this).set),
        )
    }

    #[inline]
    pub unsafe fn get_string_param(ret: *mut OptionalStringBasicString, this: *const Self, s: *const string) {
        let it: __map_const_iterator<TreeConstIteratorStringAnnotationParameter> =
            MapAnnotationParameter::find_string(&raw const (*this).map, s);
        if map::eq_tree_const_iterator::<string, pair<AnnotationParameter, SourcePosition>, TreeNodeAnnotationParameter>(
            it,
            MapAnnotationParameter::end(&raw const (*this).map),
        ) {
            *ret = OptionalStringBasicString::new();
            return;
        }
        if (*__map_const_iterator::<TreeConstIteratorStringAnnotationParameter>::arrow(&raw const it))
            .second
            .first
            .is_int
        {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_6::<12, *const string, 44, *const string>(
                            t.p(),
                            rt::literal(b"Annotation \0"),
                            s,
                            rt::literal(b" requires a string parameter but has an int\0"),
                        );
                        t.live()
                    },
                    (*__map_const_iterator::<TreeConstIteratorStringAnnotationParameter>::arrow(&raw const it))
                        .second
                        .second,
                );
            }
        }
        *ret = OptionalStringBasicString::from_v_3(
            &raw const (*__map_const_iterator::<TreeConstIteratorStringAnnotationParameter>::arrow(&raw const it))
                .second
                .first
                .string_value,
        );
    }

    #[inline]
    pub unsafe fn get_int_param(this: *const Self, s: *const string) -> optional<i32> {
        let it: __map_const_iterator<TreeConstIteratorStringAnnotationParameter> =
            MapAnnotationParameter::find_string(&raw const (*this).map, s);
        if map::eq_tree_const_iterator::<string, pair<AnnotationParameter, SourcePosition>, TreeNodeAnnotationParameter>(
            it,
            MapAnnotationParameter::end(&raw const (*this).map),
        ) {
            return optional::<i32>::new_2();
        }
        if !(*__map_const_iterator::<TreeConstIteratorStringAnnotationParameter>::arrow(&raw const it))
            .second
            .first
            .is_int
        {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_6::<12, *const string, 44, *const string>(
                            t.p(),
                            rt::literal(b"Annotation \0"),
                            s,
                            rt::literal(b" requires an int parameter but has a string\0"),
                        );
                        t.live()
                    },
                    (*__map_const_iterator::<TreeConstIteratorStringAnnotationParameter>::arrow(&raw const it))
                        .second
                        .second,
                );
            }
        }
        optional::from_v_2(
            (*__map_const_iterator::<TreeConstIteratorStringAnnotationParameter>::arrow(&raw const it))
                .second
                .first
                .int_value,
        )
    }
}

impl rt::Destroy for AnnotationSet {
    #[inline(always)]
    unsafe fn destroy(this: *mut AnnotationSet) { AnnotationSet::destroy(this) }
}

pub unsafe fn make_torque_macro_declaration(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, [string; 2]);
        rt::temp!(t_3, SetStringString);
        rt::temp!(t_4, [string; 2]);
        rt::temp!(t_2, SetStringString);
        AnnotationSet::construct(
            annotations,
            child_results,
            {
                SetStringString::construct_with_il_string(
                    t_3.p(),
                    initializer_list::<string>::of({
                        *t.p() = [
                            string::with_s(*ANNOTATION_EXPORT.p(), rt::zeroed!(allocator<i8>)),
                            string::with_s(*ANNOTATION_SUPPORTS_TSA.p(), rt::zeroed!(allocator<i8>)),
                        ];
                        t.live()
                    }),
                    rt::zeroed!(less<string>),
                );
                t_3.live()
            },
            {
                SetStringString::construct_with_il_string(
                    t_2.p(),
                    initializer_list::<string>::of({
                        *t_4.p() = [
                            string::with_s(*ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>)),
                            string::with_s(*ANNOTATION_IFNOT.p(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_4.live()
                    }),
                    rt::zeroed!(less<string>),
                );
                t_2.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let enabled: bool = rt::ok!(process_if_annotation(annotations));
    let export_to_csa: bool = AnnotationSet::contains(
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_EXPORT.p(), rt::zeroed!(allocator<i8>))).0,
    );
    let supports_tsa: bool = AnnotationSet::contains(
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_SUPPORTS_TSA.p(), rt::zeroed!(allocator<i8>))).0,
    );
    let transitioning: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    let mut operator_name = rt::room!(OptionalStringBasicString);
    ParseResultIterator::next_as_optional::<string>(&raw mut operator_name, child_results);
    let _operator_name = rt::guard(&raw mut operator_name);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    if !is_upper_camel_case(string::to_string_view(&raw const (*name).value)) {
        naming_convention_error(
            &rt::scoped(string::with_s(c"Macro".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            name,
            &rt::scoped(string::with_s(c"UpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
    let mut generic_parameters = rt::room!(GenericParameters);
    ParseResultIterator::next_as_2::<GenericParameters>(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    lint_generic_parameters(&raw const generic_parameters);
    let mut args = rt::room!(ParameterList);
    ParseResultIterator::next_as_2::<ParameterList>(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let return_type: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let mut labels = rt::room!(LabelAndTypesVector);
    ParseResultIterator::next_as_2::<LabelAndTypesVector>(&raw mut labels, child_results);
    let _labels = rt::guard(&raw mut labels);
    let body: optional<*mut Statement> = ParseResultIterator::next_as::<optional<*mut Statement>>(child_results);
    rt::scoped!(
        vector<*mut Declaration, allocator<*mut Declaration>>,
        result = vector::<*mut Declaration, allocator<*mut Declaration>>::new()
    );
    if enabled {
        let declaration: *mut CallableDeclaration = {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, ParameterList);
            rt::temp!(t_3, LabelAndTypesVector);
            make_node_torque_macro_declaration::<optional<*mut Statement>>(
                transitioning,
                name,
                {
                    OptionalStringBasicString::construct_copy(t.p(), &raw const operator_name);
                    t.live()
                },
                {
                    *t_2.p() = ParameterList::new_copy(&raw const args);
                    t_2.live()
                },
                return_type,
                {
                    *t_3.p() = LabelAndTypesVector::new_move(&raw mut labels);
                    t_3.live()
                },
                export_to_csa,
                supports_tsa,
                body,
            ) as *mut CallableDeclaration
        };
        vector::<*mut Declaration, allocator<*mut Declaration>>::assign_initializer_list_initializer_list(
            &raw mut result,
            initializer_list::of(&[declaration as *mut Declaration]),
        );
        if GenericParameters::empty(&raw const generic_parameters) {
            if !body.to_bool() {
                {
                    report_error::<*const [i8; 40], *const [i8; 40]>(rt::literal(
                        b"A non-generic declaration needs a body.\0",
                    ));
                    return rt::nothing();
                };
            }
        } else {
            if export_to_csa {
                {
                    report_error::<*const [i8; 31], *const [i8; 31]>(rt::literal(b"Cannot export generics to CSA.\0"));
                    return rt::nothing();
                };
            }
            vector::<*mut Declaration, allocator<*mut Declaration>>::assign_initializer_list_initializer_list(
                &raw mut result,
                initializer_list::of(&[make_node_3::<
                    GenericParameters,
                    *mut CallableDeclaration,
                    GenericCallableDeclaration,
                >(
                    &mut rt::scoped(GenericParameters::new_move(&raw mut generic_parameters)).0,
                    declaration,
                ) as *mut Declaration]),
            );
        }
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                &mut rt::scoped(vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_const_declaration(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    if !is_valid_namespace_const_name(string::to_string_view(&raw const (*name).value)) {
        naming_convention_error(
            &rt::scoped(string::with_s(c"Constant".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            name,
            &rt::scoped(string::with_s(c"kUpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
    let type_: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let expression: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    rt::scoped!(
        vector<*mut Declaration, allocator<*mut Declaration>>,
        result = vector::<*mut Declaration, allocator<*mut Declaration>>::new()
    );
    if enabled {
        vector::<*mut Declaration, allocator<*mut Declaration>>::assign_initializer_list_initializer_list(
            &raw mut result,
            initializer_list::of(&[
                make_node_ptr::<Identifier, *mut TypeExpression, *mut Expression, ConstDeclaration>(
                    name, type_, expression,
                ) as *mut Declaration,
            ]),
        );
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                &mut rt::scoped(vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_extern_const_declaration(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let type_: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let mut literal = rt::room!(string);
    ParseResultIterator::next_as_2::<string>(&raw mut literal, child_results);
    let _literal = rt::guard(&raw mut literal);
    let result = make_node_ptr_3::<*mut Identifier, TypeExpression, ExternConstDeclaration>(
        name,
        type_,
        &mut rt::scoped(string::new_move(&raw mut literal)).0,
    ) as *mut Declaration;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Declaration, ParseResultHolder<*mut Declaration>>(result)).0,
        )
    };
}

pub unsafe fn make_type_alias_declaration(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let type_: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    rt::scoped!(
        vector<*mut Declaration, allocator<*mut Declaration>>,
        result = vector::<*mut Declaration, allocator<*mut Declaration>>::new()
    );
    if enabled {
        vector::<*mut Declaration, allocator<*mut Declaration>>::assign_initializer_list_initializer_list(
            &raw mut result,
            initializer_list::of(&[make_node_type_alias_declaration(name, type_) as *mut Declaration]),
        );
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                &mut rt::scoped(vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_abstract_type_declaration(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let use_parent_type_checker: bool =
        has_annotation(child_results, *ANNOTATION_USE_PARENT_TYPE_CHECKER.p(), c"abstract type".as_ptr());
    let transient: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    if !is_valid_type_name(&raw const (*name).value) {
        naming_convention_error(
            &rt::scoped(string::with_s(c"Type".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            name,
            &rt::scoped(string::with_s(c"UpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
    let mut generic_parameters = rt::room!(GenericParameters);
    ParseResultIterator::next_as_2::<GenericParameters>(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    let mut extends: optional<*mut TypeExpression> =
        ParseResultIterator::next_as::<optional<*mut TypeExpression>>(child_results);
    let mut generates = rt::room!(OptionalStringBasicString);
    ParseResultIterator::next_as_optional::<string>(&raw mut generates, child_results);
    let _generates = rt::guard(&raw mut generates);
    let mut flags: AbstractTypeFlags = AbstractTypeFlags::from_flag_abstract_type_flag(AbstractTypeFlag::None);
    if transient {
        AbstractTypeFlags::bitor_assign(&raw mut flags, AbstractTypeFlag::Transient);
    }
    if use_parent_type_checker {
        AbstractTypeFlags::bitor_assign(&raw mut flags, AbstractTypeFlag::UseParentTypeChecker);
    }
    let type_decl: *mut TypeDeclaration = {
        rt::temp!(t, OptionalStringBasicString);
        make_node::<
            *mut Identifier,
            AbstractTypeFlags,
            optional<*mut TypeExpression>,
            *mut OptionalStringBasicString,
            AbstractTypeDeclaration,
            optional<*mut TypeExpression>,
            OptionalStringBasicString,
        >(name, flags, extends, {
            OptionalStringBasicString::construct_move_optional_move(t.p(), &raw mut generates);
            t.live()
        }) as *mut TypeDeclaration
    };
    let mut decl = type_decl as *mut Declaration;
    if !GenericParameters::empty(&raw const generic_parameters) {
        decl = make_node_3::<GenericParameters, *mut TypeDeclaration, GenericTypeDeclaration>(
            &mut rt::scoped(GenericParameters::new_copy_2(&raw const generic_parameters)).0,
            type_decl,
        ) as *mut Declaration;
    }
    let mut constexpr_generates = rt::room!(OptionalStringBasicString);
    ParseResultIterator::next_as_optional::<string>(&raw mut constexpr_generates, child_results);
    let _constexpr_generates = rt::guard(&raw mut constexpr_generates);
    rt::scoped!(
        vector<*mut Declaration, allocator<*mut Declaration>>,
        result = vector::<*mut Declaration, allocator<*mut Declaration>>::from_initializer_list_ptr(
            initializer_list::of(&[decl])
        )
    );
    if OptionalStringBasicString::to_bool(&raw const constexpr_generates) {
        // Create a AbstractTypeDeclaration for the associated constexpr type.
        let constexpr_name: *mut Identifier = {
            rt::temp!(t, string);
            make_node_identifier_string({
                add_str_copy(t.p(), *CONSTEXPR_TYPE_PREFIX.p(), &raw const (*name).value);
                t.live()
            })
        };
        (*constexpr_name).base.pos = (*name).base.pos;
        let mut constexpr_extends: optional<*mut TypeExpression> = optional::<*mut TypeExpression>::new_2();
        if extends.to_bool() {
            constexpr_extends =
                optional::<*mut TypeExpression>::from_v(rt::ok!(add_constexpr(
                    *optional::<*mut TypeExpression>::deref_mut(&raw mut extends)
                )));
        }
        let constexpr_decl: *mut TypeDeclaration = {
            rt::temp!(t, OptionalStringBasicString);
            make_node::<
                *mut Identifier,
                AbstractTypeFlags,
                optional<*mut TypeExpression>,
                *mut OptionalStringBasicString,
                AbstractTypeDeclaration,
                optional<*mut TypeExpression>,
                OptionalStringBasicString,
            >(
                constexpr_name,
                bitor::<AbstractTypeFlag, i32>(flags, AbstractTypeFlag::Constexpr),
                constexpr_extends,
                {
                    OptionalStringBasicString::construct_copy(t.p(), &raw const constexpr_generates);
                    t.live()
                },
            ) as *mut TypeDeclaration
        };
        (*constexpr_decl).base.base.pos = (*name).base.pos;
        decl = constexpr_decl as *mut Declaration;
        if !GenericParameters::empty(&raw const generic_parameters) {
            decl = make_node_3::<GenericParameters, *mut TypeDeclaration, GenericTypeDeclaration>(
                &mut rt::scoped(GenericParameters::new_move(&raw mut generic_parameters)).0,
                constexpr_decl,
            ) as *mut Declaration;
        }
        vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_copy_5(&raw mut result, decl);
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                &mut rt::scoped(vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_method_declaration(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let transitioning: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    let mut operator_name = rt::room!(OptionalStringBasicString);
    ParseResultIterator::next_as_optional::<string>(&raw mut operator_name, child_results);
    let _operator_name = rt::guard(&raw mut operator_name);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    if !is_upper_camel_case(string::to_string_view(&raw const (*name).value)) {
        naming_convention_error(
            &rt::scoped(string::with_s(c"Method".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            name,
            &rt::scoped(string::with_s(c"UpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
    let mut args = rt::room!(ParameterList);
    ParseResultIterator::next_as_2::<ParameterList>(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let return_type: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let mut labels = rt::room!(LabelAndTypesVector);
    ParseResultIterator::next_as_2::<LabelAndTypesVector>(&raw mut labels, child_results);
    let _labels = rt::guard(&raw mut labels);
    let body: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
    let result: *mut Declaration = {
        rt::temp!(t, OptionalStringBasicString);
        rt::temp!(t_2, ParameterList);
        rt::temp!(t_3, LabelAndTypesVector);
        make_node_torque_macro_declaration::<*mut Statement>(
            transitioning,
            name,
            {
                OptionalStringBasicString::construct_copy(t.p(), &raw const operator_name);
                t.live()
            },
            {
                *t_2.p() = ParameterList::new_copy(&raw const args);
                t_2.live()
            },
            return_type,
            {
                *t_3.p() = LabelAndTypesVector::new_move(&raw mut labels);
                t_3.live()
            },
            false,
            false,
            body,
        ) as *mut Declaration
    };
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Declaration, ParseResultHolder<*mut Declaration>>(result)).0,
        )
    };
}

pub unsafe fn process_if_annotation(annotations: *const AnnotationSet) -> bool {
    {
        let mut condition = rt::room!(OptionalStringBasicString);
        AnnotationSet::get_string_param(
            &raw mut condition,
            annotations,
            &rt::scoped(string::with_s(*ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>))).0,
        );
        let _condition = rt::guard(&raw mut condition);
        if OptionalStringBasicString::to_bool(&raw const condition) {
            if !rt::ok!(BuildFlags::get_flag(
                OptionalStringBasicString::deref_mut(&raw mut condition),
                *ANNOTATION_IF.p()
            )) {
                return false;
            }
        }
    }
    {
        let mut condition = rt::room!(OptionalStringBasicString);
        AnnotationSet::get_string_param(
            &raw mut condition,
            annotations,
            &rt::scoped(string::with_s(*ANNOTATION_IFNOT.p(), rt::zeroed!(allocator<i8>))).0,
        );
        let _condition = rt::guard(&raw mut condition);
        if OptionalStringBasicString::to_bool(&raw const condition) {
            if rt::ok!(BuildFlags::get_flag(
                OptionalStringBasicString::deref_mut(&raw mut condition),
                *ANNOTATION_IFNOT.p()
            )) {
                return false;
            }
        }
    }
    true
}

pub unsafe fn process_if_annotation_parse_result_iterator(child_results: *mut ParseResultIterator) -> bool {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, SetStringString);
        rt::temp!(t_3, [string; 2]);
        rt::temp!(t_2, SetStringString);
        AnnotationSet::construct(
            annotations,
            child_results,
            {
                SetStringString::construct(t.p());
                t.live()
            },
            {
                SetStringString::construct_with_il_string(
                    t_2.p(),
                    initializer_list::<string>::of({
                        *t_3.p() = [
                            string::with_s(*ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>)),
                            string::with_s(*ANNOTATION_IFNOT.p(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_3.live()
                    }),
                    rt::zeroed!(less<string>),
                );
                t_2.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    rt::ok!(process_if_annotation(annotations))
}

pub unsafe fn yield_int32(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let mut value = rt::room!(string);
    MatchedInput::to_string(&raw mut value, ParseResultIterator::matched_input(child_results));
    let _value = rt::guard(&raw mut value);
    let mut num_chars_converted: usize = 0;
    let mut result: i32 = 0;
    'tried: {
        'caught: {
            rt::tried!(c"St16invalid_argument", c"St12out_of_range");
            result = rt::ok!(stoi(&raw const value, &raw mut num_chars_converted, 0), break 'caught);
            break 'tried;
        }
        if let Some(caught) = rt::caught::<invalid_argument>(c"St16invalid_argument") {
            {
                rt::temp!(t, MessageBuilder);
                error::<*const [i8; 20], *const [i8; 20]>(t.p(), rt::literal(b"Expected an integer\0"));
                t.live();
            }
            *ret = {
                OptionalParseResult::from_v(
                    &mut rt::scoped(ParseResult::new_2::<i32, ParseResultHolder_2<i32>>(result)).0,
                )
            };
            return;
        }
        if let Some(caught_2) = rt::caught::<out_of_range>(c"St12out_of_range") {
            {
                rt::temp!(t, MessageBuilder);
                error::<*const [i8; 28], *const [i8; 28]>(t.p(), rt::literal(b"Integer out of 32-bit range\0"));
                t.live();
            }
            *ret = {
                OptionalParseResult::from_v(
                    &mut rt::scoped(ParseResult::new_2::<i32, ParseResultHolder_2<i32>>(result)).0,
                )
            };
            return;
        }
        return rt::nothing();
    }
    // Tokenizer shouldn't have included extra trailing characters.
    *ret =
        { OptionalParseResult::from_v(&mut rt::scoped(ParseResult::new_2::<i32, ParseResultHolder_2<i32>>(result)).0) };
}

pub unsafe fn yield_double(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let mut value = rt::room!(string);
    MatchedInput::to_string(&raw mut value, ParseResultIterator::matched_input(child_results));
    let _value = rt::guard(&raw mut value);
    let mut num_chars_converted: usize = 0;
    let mut result: f64 = 0.0;
    'tried: {
        'caught: {
            rt::tried!(c"St12out_of_range");
            result = rt::ok!(stod(&raw const value, &raw mut num_chars_converted), break 'caught);
            break 'tried;
        }
        if let Some(caught) = rt::caught::<out_of_range>(c"St12out_of_range") {
            {
                rt::temp!(t, MessageBuilder);
                error::<*const [i8; 28], *const [i8; 28]>(t.p(), rt::literal(b"double literal out-of-range\0"));
                t.live();
            }
            *ret = {
                OptionalParseResult::from_v(
                    &mut rt::scoped(ParseResult::new_2::<f64, ParseResultHolder<f64>>(result)).0,
                )
            };
            return;
        }
        return rt::nothing();
    }
    // Tokenizer shouldn't have included extra trailing characters.
    *ret =
        { OptionalParseResult::from_v(&mut rt::scoped(ParseResult::new_2::<f64, ParseResultHolder<f64>>(result)).0) };
}

pub unsafe fn yield_integer_literal(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let mut value = rt::room!(string);
    MatchedInput::to_string(&raw mut value, ParseResultIterator::matched_input(child_results));
    let _value = rt::guard(&raw mut value);
    // Consume a leading minus.
    let mut negative = false;
    if !string::empty(&raw const value) && *string::index_mut(&raw mut value, 0) as u8 == b'-' {
        negative = true;
        {
            rt::temp!(t, string);
            string::assign_move(&raw mut value, {
                rt::ok!(string::substr(t.p(), &raw const value, 1, usize::MAX));
                t.live()
            });
        }
    }
    let mut absolute_value: usize = 0;
    'tried: {
        'caught: {
            rt::tried!(c"St16invalid_argument", c"St12out_of_range");
            let mut parsed: usize = 0;
            absolute_value = rt::ok!(stoull(&raw const value, &raw mut parsed, 0), break 'caught) as usize;
            break 'tried;
        }
        if let Some(caught) = rt::caught::<invalid_argument>(c"St16invalid_argument") {
            {
                rt::temp!(t, MessageBuilder);
                {
                    MessageBuilder::throw({
                        error::<*const [i8; 36], *const [i8; 36]>(
                            t.p(),
                            rt::literal(b"integer literal could not be parsed\0"),
                        );
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        if let Some(caught_2) = rt::caught::<out_of_range>(c"St12out_of_range") {
            {
                rt::temp!(t, MessageBuilder);
                {
                    MessageBuilder::throw({
                        error::<*const [i8; 35], *const [i8; 35]>(
                            t.p(),
                            rt::literal(b"integer literal value out of range\0"),
                        );
                        t.live()
                    });
                    return rt::nothing();
                }
            }
        }
        return rt::nothing();
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<IntegerLiteral, ParseResultHolder<IntegerLiteral>>(
                IntegerLiteral::with_negative(negative, absolute_value),
            ))
            .0,
        )
    };
}

pub unsafe fn make_string_annotation_parameter(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let mut value = rt::room!(string);
    ParseResultIterator::next_as_2::<string>(&raw mut value, child_results);
    let _value = rt::guard(&raw mut value);
    rt::scoped!(
        AnnotationParameter,
        result = AnnotationParameter { string_value: string::new_copy(&raw const value), int_value: 0, is_int: false }
    );
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new::<AnnotationParameter>(
                &mut rt::scoped(AnnotationParameter::new_copy(&raw const result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_int_annotation_parameter(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let value: i32 = ParseResultIterator::next_as_3::<i32>(child_results);
    rt::scoped!(
        AnnotationParameter,
        result = AnnotationParameter {
            string_value: string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>)),
            int_value: value,
            is_int: true
        }
    );
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new::<AnnotationParameter>(
                &mut rt::scoped(AnnotationParameter::new_copy(&raw const result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn get_annotation_value(annotations: *const AnnotationSet, name: *const i8, default_value: i32) -> i32 {
    let mut opt_value: optional<i32> =
        AnnotationSet::get_int_param(annotations, &rt::scoped(string::with_s(name, rt::zeroed!(allocator<i8>))).0);
    if opt_value.base.base.base.base.base.has_value() {
        *optional::<i32>::deref_mut(&raw mut opt_value)
    } else {
        default_value
    }
}

pub unsafe fn make_torque_builtin_declaration(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, [string; 2]);
        rt::temp!(t_3, SetStringString);
        rt::temp!(t_4, [string; 3]);
        rt::temp!(t_2, SetStringString);
        AnnotationSet::construct(
            annotations,
            child_results,
            {
                SetStringString::construct_with_il_string(
                    t_3.p(),
                    initializer_list::<string>::of({
                        *t.p() = [
                            string::with_s(*ANNOTATION_CUSTOM_INTERFACE_DESCRIPTOR.p(), rt::zeroed!(allocator<i8>)),
                            string::with_s(*ANNOTATION_SUPPORTS_TSA.p(), rt::zeroed!(allocator<i8>)),
                        ];
                        t.live()
                    }),
                    rt::zeroed!(less<string>),
                );
                t_3.live()
            },
            {
                SetStringString::construct_with_il_string(
                    t_2.p(),
                    initializer_list::<string>::of({
                        *t_4.p() = [
                            string::with_s(*ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>)),
                            string::with_s(*ANNOTATION_IFNOT.p(), rt::zeroed!(allocator<i8>)),
                            string::with_s(*ANNOTATION_INCREMENT_USE_COUNTER.p(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_4.live()
                    }),
                    rt::zeroed!(less<string>),
                );
                t_2.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let has_custom_interface_descriptor: bool = AnnotationSet::contains(
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_CUSTOM_INTERFACE_DESCRIPTOR.p(), rt::zeroed!(allocator<i8>))).0,
    );
    let mut use_counter_name = rt::room!(OptionalStringBasicString);
    AnnotationSet::get_string_param(
        &raw mut use_counter_name,
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_INCREMENT_USE_COUNTER.p(), rt::zeroed!(allocator<i8>))).0,
    );
    let _use_counter_name = rt::guard(&raw mut use_counter_name);
    let enabled: bool = rt::ok!(process_if_annotation(annotations));
    let supports_tsa: bool = AnnotationSet::contains(
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_SUPPORTS_TSA.p(), rt::zeroed!(allocator<i8>))).0,
    );
    let transitioning: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    let javascript_linkage: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    if !is_upper_camel_case(string::to_string_view(&raw const (*name).value)) {
        naming_convention_error(
            &rt::scoped(string::with_s(c"Builtin".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            name,
            &rt::scoped(string::with_s(c"UpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
    let mut generic_parameters = rt::room!(GenericParameters);
    ParseResultIterator::next_as_2::<GenericParameters>(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    lint_generic_parameters(&raw const generic_parameters);
    let mut args = rt::room!(ParameterList);
    ParseResultIterator::next_as_2::<ParameterList>(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let return_type: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let body: optional<*mut Statement> = ParseResultIterator::next_as::<optional<*mut Statement>>(child_results);
    let declaration: *mut CallableDeclaration = {
        rt::temp!(t, ParameterList);
        rt::temp!(t_2, OptionalStringBasicString);
        make_node_torque_builtin_declaration(
            transitioning,
            javascript_linkage,
            name,
            {
                *t.p() = ParameterList::new_copy(&raw const args);
                t.live()
            },
            return_type,
            has_custom_interface_descriptor,
            supports_tsa,
            {
                OptionalStringBasicString::construct_copy(t_2.p(), &raw const use_counter_name);
                t_2.live()
            },
            body,
        ) as *mut CallableDeclaration
    };
    let mut result = declaration as *mut Declaration;
    if GenericParameters::empty(&raw const generic_parameters) {
        if !body.to_bool() {
            {
                report_error::<*const [i8; 40], *const [i8; 40]>(rt::literal(
                    b"A non-generic declaration needs a body.\0",
                ));
                return rt::nothing();
            };
        }
    } else {
        result = make_node_3::<GenericParameters, *mut CallableDeclaration, GenericCallableDeclaration>(
            &mut rt::scoped(GenericParameters::new_move(&raw mut generic_parameters)).0,
            declaration,
        ) as *mut Declaration;
    }
    if OptionalStringBasicString::to_bool(&raw const use_counter_name) && !body.to_bool() {
        {
            report_error::<*const [i8; 35], *const [i8; 35]>(rt::literal(b"@incrementUseCounter needs a body.\0"));
            return rt::nothing();
        };
    }
    rt::scoped!(
        vector<*mut Declaration, allocator<*mut Declaration>>,
        results = vector::<*mut Declaration, allocator<*mut Declaration>>::new()
    );
    if enabled {
        vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_copy_5(&raw mut results, result);
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                &mut rt::scoped(vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(&raw mut results)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_instance_type_constraints(annotations: *const AnnotationSet) -> InstanceTypeConstraints {
    let mut result: InstanceTypeConstraints = InstanceTypeConstraints::new();
    result.value = get_annotation_value(annotations, *ANNOTATION_INSTANCE_TYPE_VALUE.p(), -1);
    result.num_flags_bits = get_annotation_value(annotations, *ANNOTATION_RESERVE_BITS_IN_INSTANCE_TYPE.p(), -1);
    result
}

pub unsafe fn make_class_body(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let mut methods = rt::room!(vector<*mut Declaration, allocator<*mut Declaration>>);
    ParseResultIterator::next_as_2::<vector<*mut Declaration, allocator<*mut Declaration>>>(
        &raw mut methods,
        child_results,
    );
    let _methods = rt::guard(&raw mut methods);
    let mut fields = rt::room!(vector<ClassFieldExpression, allocator<ClassFieldExpression>>);
    ParseResultIterator::next_as_2::<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>(
        &raw mut fields,
        child_results,
    );
    let _fields = rt::guard(&raw mut fields);
    let result: optional<*mut ClassBody> = optional::<*mut ClassBody>::from_v(make_node_vector::<
        vector<*mut Declaration, allocator<*mut Declaration>>,
        ClassFieldExpression,
        ClassBody,
    >(
        &mut rt::scoped(vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(&raw mut methods)).0,
        &mut rt::scoped(vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::new_move(&raw mut fields)).0,
    ));
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(
                ParseResult::new_2::<optional<*mut ClassBody>, ParseResultHolder<optional<*mut ClassBody>>>(result),
            )
            .0,
        )
    };
}

pub unsafe fn make_class_declaration(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, [string; 11]);
        rt::temp!(t_2, SetStringString);
        rt::temp!(t_3, [string; 2]);
        rt::temp!(t_4, SetStringString);
        AnnotationSet::construct(
            annotations,
            child_results,
            {
                SetStringString::construct_with_il_string(
                    t_2.p(),
                    initializer_list::<string>::of({
                        {
                            let a = t.p() as *mut string;
                            *a = string::with_s(*ANNOTATION_ABSTRACT.p(), rt::zeroed!(allocator<i8>));

                            *a.add(1) = string::with_s(
                                *ANNOTATION_HAS_SAME_INSTANCE_TYPE_AS_PARENT.p(),
                                rt::zeroed!(allocator<i8>),
                            );

                            *a.add(2) =
                                string::with_s(*ANNOTATION_DO_NOT_GENERATE_CPP_CLASS.p(), rt::zeroed!(allocator<i8>));

                            *a.add(3) = string::with_s(*ANNOTATION_CUSTOM_CPP_CLASS.p(), rt::zeroed!(allocator<i8>));

                            *a.add(4) = string::with_s(*ANNOTATION_CUSTOM_MAP.p(), rt::zeroed!(allocator<i8>));

                            *a.add(5) = string::with_s(*ANNOTATION_EXPORT.p(), rt::zeroed!(allocator<i8>));

                            *a.add(6) =
                                string::with_s(*ANNOTATION_DO_NOT_GENERATE_CAST.p(), rt::zeroed!(allocator<i8>));

                            *a.add(7) = string::with_s(
                                *ANNOTATION_DO_NOT_GENERATE_INSTANCE_TYPE_CHECK.p(),
                                rt::zeroed!(allocator<i8>),
                            );

                            *a.add(8) = string::with_s(
                                *ANNOTATION_HIGHEST_INSTANCE_TYPE_WITHIN_PARENT.p(),
                                rt::zeroed!(allocator<i8>),
                            );

                            *a.add(9) = string::with_s(
                                *ANNOTATION_LOWEST_INSTANCE_TYPE_WITHIN_PARENT.p(),
                                rt::zeroed!(allocator<i8>),
                            );

                            *a.add(10) = string::with_s(
                                *ANNOTATION_CPP_OBJECT_LAYOUT_DEFINITION.p(),
                                rt::zeroed!(allocator<i8>),
                            );
                        }
                        t.live()
                    }),
                    rt::zeroed!(less<string>),
                );
                t_2.live()
            },
            {
                SetStringString::construct_with_il_string(
                    t_4.p(),
                    initializer_list::<string>::of({
                        *t_3.p() = [
                            string::with_s(*ANNOTATION_RESERVE_BITS_IN_INSTANCE_TYPE.p(), rt::zeroed!(allocator<i8>)),
                            string::with_s(*ANNOTATION_INSTANCE_TYPE_VALUE.p(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_3.live()
                    }),
                    rt::zeroed!(less<string>),
                );
                t_4.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let mut flags: ClassFlags = ClassFlags::from_flag_class_flag(ClassFlag::None);
    if AnnotationSet::contains(
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_ABSTRACT.p(), rt::zeroed!(allocator<i8>))).0,
    ) {
        ClassFlags::bitor_assign(&raw mut flags, ClassFlag::Abstract);
    }
    if AnnotationSet::contains(
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_HAS_SAME_INSTANCE_TYPE_AS_PARENT.p(), rt::zeroed!(allocator<i8>))).0,
    ) {
        ClassFlags::bitor_assign(&raw mut flags, ClassFlag::HasSameInstanceTypeAsParent);
    }
    let do_not_generate_cpp_class: bool = AnnotationSet::contains(
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_DO_NOT_GENERATE_CPP_CLASS.p(), rt::zeroed!(allocator<i8>))).0,
    );
    if AnnotationSet::contains(
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_CUSTOM_CPP_CLASS.p(), rt::zeroed!(allocator<i8>))).0,
    ) {
        {
            rt::temp!(t, MessageBuilder);
            error::<*const [i8; 133], *const [i8; 133]>(t.p(), rt::literal(b"@customCppClass is deprecated. Use 'extern' instead. @generateUniqueMap accomplishes most of what '@export @customCppClass' used to.\0"));
            t.live();
        }
    }
    if AnnotationSet::contains(
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_CUSTOM_MAP.p(), rt::zeroed!(allocator<i8>))).0,
    ) {
        {
            rt::temp!(t, MessageBuilder);
            error::<*const [i8; 90], *const [i8; 90]>(
                t.p(),
                rt::literal(
                    b"@customMap is deprecated. Generating a unique map is opt-in now using @generateUniqueMap.\0",
                ),
            );
            t.live();
        }
    }
    if AnnotationSet::contains(
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_DO_NOT_GENERATE_CAST.p(), rt::zeroed!(allocator<i8>))).0,
    ) {
        ClassFlags::bitor_assign(&raw mut flags, ClassFlag::DoNotGenerateCast);
    }
    if AnnotationSet::contains(
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_DO_NOT_GENERATE_INSTANCE_TYPE_CHECK.p(), rt::zeroed!(allocator<i8>))).0,
    ) {
        ClassFlags::bitor_assign(&raw mut flags, ClassFlag::DoNotGenerateInstanceTypeCheck);
    }
    if AnnotationSet::contains(
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_EXPORT.p(), rt::zeroed!(allocator<i8>))).0,
    ) {
        ClassFlags::bitor_assign(&raw mut flags, ClassFlag::Export);
    }
    if AnnotationSet::contains(
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_HIGHEST_INSTANCE_TYPE_WITHIN_PARENT.p(), rt::zeroed!(allocator<i8>))).0,
    ) {
        ClassFlags::bitor_assign(&raw mut flags, ClassFlag::HighestInstanceTypeWithinParent);
    }
    if AnnotationSet::contains(
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_LOWEST_INSTANCE_TYPE_WITHIN_PARENT.p(), rt::zeroed!(allocator<i8>))).0,
    ) {
        ClassFlags::bitor_assign(&raw mut flags, ClassFlag::LowestInstanceTypeWithinParent);
    }
    if AnnotationSet::contains(
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_CPP_OBJECT_LAYOUT_DEFINITION.p(), rt::zeroed!(allocator<i8>))).0,
    ) {
        ClassFlags::bitor_assign(&raw mut flags, ClassFlag::CppObjectLayoutDefinition);
    }
    let is_extern: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    if is_extern {
        ClassFlags::bitor_assign(&raw mut flags, ClassFlag::Extern);
    }
    let transient: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    if transient {
        ClassFlags::bitor_assign(&raw mut flags, ClassFlag::Transient);
    }
    rt::scoped!(
        string,
        kind = string::new_copy(&raw const (*ParseResultIterator::next_as::<*mut Identifier>(child_results)).value)
    );
    if eq_str(&raw const kind, c"shape".as_ptr()) {
        ClassFlags::bitor_assign(&raw mut flags, ClassFlag::IsShape);
        ClassFlags::bitor_assign(&raw mut flags, ClassFlag::Transient);
        ClassFlags::bitor_assign(&raw mut flags, ClassFlag::HasSameInstanceTypeAsParent);
        ClassFlags::bitor_assign(&raw mut flags, ClassFlag::DoNotGenerateCast);
    }
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    if !is_valid_type_name(&raw const (*name).value) {
        naming_convention_error(
            &rt::scoped(string::with_s(c"Type".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            name,
            &rt::scoped(string::with_s(c"UpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
    let extends: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    if BasicTypeExpression::dynamic_cast(extends as *mut AstNode).is_null() {
        {
            report_error::<*const [i8; 38], *const [i8; 38]>(rt::literal(b"Expected type name in extends clause.\0"));
            return rt::nothing();
        };
    }
    let mut generates = rt::room!(OptionalStringBasicString);
    ParseResultIterator::next_as_optional::<string>(&raw mut generates, child_results);
    let _generates = rt::guard(&raw mut generates);
    let mut body: optional<*mut ClassBody> = ParseResultIterator::next_as::<optional<*mut ClassBody>>(child_results);
    rt::scoped!(
        vector<*mut Declaration, allocator<*mut Declaration>>,
        methods = vector::<*mut Declaration, allocator<*mut Declaration>>::new()
    );
    rt::scoped!(vector<ClassFieldExpression, allocator<ClassFieldExpression>>, fields_raw = vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::new());
    if body.base.base.base.base.base.has_value() {
        vector::<*mut Declaration, allocator<*mut Declaration>>::assign_x_2(
            &raw mut methods,
            &raw const (**optional::<*mut ClassBody>::deref_mut(&raw mut body)).methods,
        );
        vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::assign_x_vector_3(
            &raw mut fields_raw,
            &raw const (**optional::<*mut ClassBody>::deref_mut(&raw mut body)).fields,
        );
    } else {
        ClassFlags::bitor_assign(&raw mut flags, ClassFlag::UndefinedLayout);
    }
    let is_shape = bitand_4::<ClassFlag, i32>(flags, ClassFlag::IsShape).to_i32() != 0;
    if is_extern && body.base.base.base.base.base.has_value() && !is_shape {
        if !do_not_generate_cpp_class {
            ClassFlags::bitor_assign(&raw mut flags, ClassFlag::GenerateCppClassDefinitions);
        }
    } else if do_not_generate_cpp_class {
        {
            rt::temp!(t, MessageBuilder);
            lint_2::<48>(t.p(), rt::literal(b"Annotation @doNotGenerateCppClass has no effect\0"));
            t.live();
        }
    }
    // Filter to only include fields that should be present based on decoration.
    rt::scoped!(vector<ClassFieldExpression, allocator<ClassFieldExpression>>, fields = vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::new());
    rt::ok!(copy_if_class_field_expression(
        vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::begin_mut(&raw mut fields_raw),
        vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::end_mut(&raw mut fields_raw),
        back_inserter::<vector<ClassFieldExpression, allocator<ClassFieldExpression>>>(&raw mut fields),
        MakeClassDeclarationClosure { _empty: 0 }
    ));
    rt::scoped!(
        vector<*mut Declaration, allocator<*mut Declaration>>,
        result = vector::<*mut Declaration, allocator<*mut Declaration>>::new()
    );
    {
        rt::temp!(t, OptionalStringBasicString);
        rt::temp!(t_2, vector<*mut Declaration, allocator<*mut Declaration>>);
        rt::temp!(t_3, vector<ClassFieldExpression, allocator<ClassFieldExpression>>);
        vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_move_7(
            &raw mut result,
            make_node_class_declaration(
                name,
                flags,
                extends,
                {
                    OptionalStringBasicString::construct_copy(t.p(), &raw const generates);
                    t.live()
                },
                {
                    *t_2.p() = vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(&raw mut methods);
                    t_2.live()
                },
                {
                    *t_3.p() =
                        vector::<ClassFieldExpression, allocator<ClassFieldExpression>>::new_move(&raw mut fields);
                    t_3.live()
                },
                make_instance_type_constraints(annotations),
            ) as *mut Declaration,
        );
    }
    let constexpr_name: *mut Identifier = {
        rt::temp!(t, string);
        make_node_identifier_string({
            add_str_copy(t.p(), *CONSTEXPR_TYPE_PREFIX.p(), &raw const (*name).value);
            t.live()
        })
    };
    (*constexpr_name).base.pos = (*name).base.pos;
    let constexpr_extends: *mut TypeExpression = rt::ok!(add_constexpr(extends));
    let mut abstract_type_flags: AbstractTypeFlags =
        AbstractTypeFlags::from_flag_abstract_type_flag(AbstractTypeFlag::Constexpr);
    if transient {
        AbstractTypeFlags::bitor_assign(&raw mut abstract_type_flags, AbstractTypeFlag::Transient);
    }
    let constexpr_decl = make_node::<
        *mut Identifier,
        AbstractTypeFlags,
        *mut TypeExpression,
        *mut string,
        AbstractTypeDeclaration,
        *mut TypeExpression,
        string,
    >(
        constexpr_name,
        abstract_type_flags,
        constexpr_extends,
        &mut rt::scoped(string::new_copy(if OptionalStringBasicString::to_bool(&raw const generates) {
            OptionalStringBasicString::deref_mut(&raw mut generates)
        } else {
            &raw mut (*name).value
        }))
        .0,
    ) as *mut TypeDeclaration;
    (*constexpr_decl).base.base.pos = (*name).base.pos;
    vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_move_7(
        &raw mut result,
        constexpr_decl as *mut Declaration,
    );
    if bitand_4::<ClassFlag, i32>(flags, ClassFlag::DoNotGenerateCast).to_i32() == 0
        && bitand_4::<ClassFlag, i32>(flags, ClassFlag::IsShape).to_i32() == 0
    {
        rt::scoped!(ParameterList, parameters = ParameterList::new());
        NameVector::push_back_move_7(&raw mut parameters.names, make_node_identifier_str(c"obj".as_ptr()));
        vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::push_back_move_7(
            &raw mut parameters.types,
            make_node_identifier::<BasicTypeExpression>(
                &mut rt::scoped(vector::<string, allocator<string>>::new()).0,
                make_node_identifier_str(c"HeapObject".as_ptr()),
                &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new()).0,
            ) as *mut TypeExpression,
        );
        rt::scoped!(LabelAndTypesVector, labels = LabelAndTypesVector::new());
        LabelAndTypesVector::push_back_move_8(
            &raw mut labels,
            &mut rt::scoped(LabelAndTypes {
                name: make_node_identifier_str(c"CastError".as_ptr()),
                types: vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new(),
            })
            .0,
        );
        let class_type = make_node_identifier::<BasicTypeExpression>(
            &mut rt::scoped(vector::<string, allocator<string>>::new()).0,
            name,
            &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new()).0,
        ) as *mut TypeExpression;
        rt::scoped!(vector<string, allocator<string>>, namespace_qualification = vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(initializer_list::<string>::of(&rt::scoped([string::with_s(*TORQUE_INTERNAL_NAMESPACE_STRING.p(), rt::zeroed!(allocator<i8>))]).0)));
        let internal_downcast_target: *mut IdentifierExpression = make_node_identifier::<IdentifierExpression>(
            &mut rt::scoped(vector::<string, allocator<string>>::new_move(&raw mut namespace_qualification)).0,
            make_node_identifier_str(c"DownCastForTorqueClass".as_ptr()),
            &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::from_initializer_list_ptr(
                initializer_list::of(&[class_type]),
            ))
            .0,
        );
        let internal_downcast_otherwise: *mut IdentifierExpression = make_node_identifier_expression_string(
            &mut rt::scoped(vector::<string, allocator<string>>::new()).0,
            make_node_identifier_str(c"CastError".as_ptr()),
        );
        let argument = make_node_identifier_expression_string(
            &mut rt::scoped(vector::<string, allocator<string>>::new()).0,
            make_node_identifier_str(c"obj".as_ptr()),
        ) as *mut Expression;
        let value: *mut Expression = rt::ok!(make_call_identifier_expression(
            internal_downcast_target,
            optional::<*mut Expression>::from_nullopt_t_nullopt_t(NULLOPT),
            &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list_ptr(
                initializer_list::of(&[argument])
            ))
            .0,
            &rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list_ptr(
                initializer_list::of(&[make_node_expression_statement_ptr::<IdentifierExpression>(
                    internal_downcast_otherwise
                ) as *mut Statement])
            ))
            .0
        ));
        let cast_body: *mut ReturnStatement = make_node_return_statement_expression(value);
        rt::scoped!(
            vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
            generic_parameters = vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new()
        );
        vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::push_back_move_7(
            &raw mut generic_parameters,
            make_node_identifier::<BasicTypeExpression>(
                &mut rt::scoped(vector::<string, allocator<string>>::new()).0,
                name,
                &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new()).0,
            ) as *mut TypeExpression,
        );
        let specialization = make_node_specialization_declaration::<ReturnStatement>(
            false,
            make_node_identifier_str(c"Cast".as_ptr()),
            &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(
                &raw mut generic_parameters,
            ))
            .0,
            &mut rt::scoped(ParameterList::new_move(&raw mut parameters)).0,
            class_type,
            &mut rt::scoped(LabelAndTypesVector::new_move(&raw mut labels)).0,
            cast_body,
        ) as *mut Declaration;
        vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_copy_5(&raw mut result, specialization);
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                &mut rt::scoped(vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(&raw mut result)).0,
            ))
            .0,
        )
    };
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MakeClassDeclarationClosure {
    pub _empty: u8,
}

impl MakeClassDeclarationClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, exp: *const ClassFieldExpression) -> bool {
        for condition in rt::each(
            vector::<ConditionalAnnotation, allocator<ConditionalAnnotation>>::begin(&raw const (*exp).conditions).__i,
            vector::<ConditionalAnnotation, allocator<ConditionalAnnotation>>::end(&raw const (*exp).conditions).__i,
        ) {
            if if matches!((*condition).type_, ConditionalAnnotationType::Positive) {
                !rt::ok!(BuildFlags::get_flag(&raw const (*condition).condition, *ANNOTATION_IF.p()))
            } else {
                rt::ok!(BuildFlags::get_flag(&raw const (*condition).condition, *ANNOTATION_IFNOT.p()))
            } {
                return false;
            }
        }
        true
    }
}

pub unsafe fn make_namespace_declaration(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let mut name = rt::room!(string);
    ParseResultIterator::next_as_2::<string>(&raw mut name, child_results);
    let _name = rt::guard(&raw mut name);
    if !is_snake_case(&raw const name) {
        naming_convention_error_string(
            &rt::scoped(string::with_s(c"Namespace".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &raw const name,
            &rt::scoped(string::with_s(c"snake_case".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        );
    }
    let mut declarations = rt::room!(vector<*mut Declaration, allocator<*mut Declaration>>);
    ParseResultIterator::next_as_2::<vector<*mut Declaration, allocator<*mut Declaration>>>(
        &raw mut declarations,
        child_results,
    );
    let _declarations = rt::guard(&raw mut declarations);
    let result = make_node_vector::<string, *mut Declaration, NamespaceDeclaration>(
        &mut rt::scoped(string::new_move(&raw mut name)).0,
        &mut rt::scoped(vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(&raw mut declarations)).0,
    ) as *mut Declaration;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Declaration, ParseResultHolder<*mut Declaration>>(result)).0,
        )
    };
}

pub unsafe fn make_specialization_declaration(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
    let transitioning: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let mut generic_parameters = rt::room!(vector<*mut TypeExpression, allocator<*mut TypeExpression>>);
    ParseResultIterator::next_as_2::<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>(
        &raw mut generic_parameters,
        child_results,
    );
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    let mut parameters = rt::room!(ParameterList);
    ParseResultIterator::next_as_2::<ParameterList>(&raw mut parameters, child_results);
    let _parameters = rt::guard(&raw mut parameters);
    let return_type: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let mut labels = rt::room!(LabelAndTypesVector);
    ParseResultIterator::next_as_2::<LabelAndTypesVector>(&raw mut labels, child_results);
    let _labels = rt::guard(&raw mut labels);
    let body: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
    check_not_deferred_statement(body);
    rt::scoped!(
        vector<*mut Declaration, allocator<*mut Declaration>>,
        result = vector::<*mut Declaration, allocator<*mut Declaration>>::new()
    );
    if enabled {
        vector::<*mut Declaration, allocator<*mut Declaration>>::assign_initializer_list_initializer_list(
            &raw mut result,
            initializer_list::of(&[make_node_specialization_declaration::<Statement>(
                transitioning,
                name,
                &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(
                    &raw mut generic_parameters,
                ))
                .0,
                &mut rt::scoped(ParameterList::new_move(&raw mut parameters)).0,
                return_type,
                &mut rt::scoped(LabelAndTypesVector::new_move(&raw mut labels)).0,
                body,
            ) as *mut Declaration]),
        );
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                &mut rt::scoped(vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_struct_declaration(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let is_export: bool = has_export_annotation(child_results, c"Struct".as_ptr());
    let mut flags: StructFlags = StructFlags::from_flag_struct_flag(StructFlag::None);
    if is_export {
        StructFlags::bitor_assign(&raw mut flags, StructFlag::Export);
    }
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    if !is_valid_type_name(&raw const (*name).value) {
        naming_convention_error(
            &rt::scoped(string::with_s(c"Struct".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            name,
            &rt::scoped(string::with_s(c"UpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
    let mut generic_parameters = rt::room!(GenericParameters);
    ParseResultIterator::next_as_2::<GenericParameters>(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    lint_generic_parameters(&raw const generic_parameters);
    let mut methods = rt::room!(vector<*mut Declaration, allocator<*mut Declaration>>);
    ParseResultIterator::next_as_2::<vector<*mut Declaration, allocator<*mut Declaration>>>(
        &raw mut methods,
        child_results,
    );
    let _methods = rt::guard(&raw mut methods);
    let mut fields = rt::room!(vector<StructFieldExpression, allocator<StructFieldExpression>>);
    ParseResultIterator::next_as_2::<vector<StructFieldExpression, allocator<StructFieldExpression>>>(
        &raw mut fields,
        child_results,
    );
    let _fields = rt::guard(&raw mut fields);
    let struct_decl = make_node::<
        StructFlags,
        *mut Identifier,
        *mut vector<*mut Declaration, allocator<*mut Declaration>>,
        *mut vector<StructFieldExpression, allocator<StructFieldExpression>>,
        StructDeclaration,
        vector<*mut Declaration, allocator<*mut Declaration>>,
        vector<StructFieldExpression, allocator<StructFieldExpression>>,
    >(
        flags,
        name,
        &mut rt::scoped(vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(&raw mut methods)).0,
        &mut rt::scoped(vector::<StructFieldExpression, allocator<StructFieldExpression>>::new_move(&raw mut fields)).0,
    ) as *mut TypeDeclaration;
    let mut result = struct_decl as *mut Declaration;
    if !GenericParameters::empty(&raw const generic_parameters) {
        result = make_node_3::<GenericParameters, *mut TypeDeclaration, GenericTypeDeclaration>(
            &mut rt::scoped(GenericParameters::new_move(&raw mut generic_parameters)).0,
            struct_decl,
        ) as *mut Declaration;
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Declaration, ParseResultHolder<*mut Declaration>>(result)).0,
        )
    };
}

pub unsafe fn make_bit_field_struct_declaration(
    ret: *mut OptionalParseResult,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, SetStringString);
        rt::temp!(t_3, [string; 1]);
        rt::temp!(t_2, SetStringString);
        AnnotationSet::construct(
            annotations,
            child_results,
            {
                SetStringString::construct(t.p());
                t.live()
            },
            {
                SetStringString::construct_with_il_string(
                    t_2.p(),
                    initializer_list::<string>::of({
                        *t_3.p() = [string::with_s(*ANNOTATION_CPP_SCOPE.p(), rt::zeroed!(allocator<i8>))];
                        t_3.live()
                    }),
                    rt::zeroed!(less<string>),
                );
                t_2.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let mut cpp_scope = rt::room!(OptionalStringBasicString);
    AnnotationSet::get_string_param(
        &raw mut cpp_scope,
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_CPP_SCOPE.p(), rt::zeroed!(allocator<i8>))).0,
    );
    let _cpp_scope = rt::guard(&raw mut cpp_scope);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    if !is_valid_type_name(&raw const (*name).value) {
        naming_convention_error(
            &rt::scoped(string::with_s(c"Bitfield struct".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            name,
            &rt::scoped(string::with_s(c"UpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
    let extends: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let mut fields = rt::room!(vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>);
    ParseResultIterator::next_as_2::<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>(
        &raw mut fields,
        child_results,
    );
    let _fields = rt::guard(&raw mut fields);
    let decl: *mut Declaration = {
        rt::temp!(t, vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>);
        rt::temp!(t_2, OptionalStringBasicString);
        make_node::<
            *mut Identifier,
            *mut TypeExpression,
            *mut vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>,
            *mut OptionalStringBasicString,
            BitFieldStructDeclaration,
            vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>,
            OptionalStringBasicString,
        >(
            name,
            extends,
            {
                *t.p() = vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::new_move(&raw mut fields);
                t.live()
            },
            {
                OptionalStringBasicString::construct_move_optional_move(t_2.p(), &raw mut cpp_scope);
                t_2.live()
            },
        ) as *mut Declaration
    };
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Declaration, ParseResultHolder<*mut Declaration>>(decl)).0,
        )
    };
}

pub unsafe fn make_cpp_include_declaration(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let mut include_selector = rt::room!(OptionalStringBasicString);
    ParseResultIterator::next_as_optional::<string>(&raw mut include_selector, child_results);
    let _include_selector = rt::guard(&raw mut include_selector);
    let mut include_path = rt::room!(string);
    ParseResultIterator::next_as_2::<string>(&raw mut include_path, child_results);
    let _include_path = rt::guard(&raw mut include_path);
    let mut selector = IncludeSelector::Any;
    if OptionalStringBasicString::to_bool(&raw const include_selector) {
        if eq_str(OptionalStringBasicString::value_mut_string(&raw mut include_selector), c"csa".as_ptr()) {
            selector = IncludeSelector::CSA;
        } else if eq_str(OptionalStringBasicString::value_mut_string(&raw mut include_selector), c"tsa".as_ptr()) {
            selector = IncludeSelector::TSA;
        } else {
            {
                rt::temp!(t, MessageBuilder);
                error_i8_6::<2, *mut string, 34, *mut string>(
                    t.p(),
                    rt::literal(b"'\0"),
                    OptionalStringBasicString::value_mut_string(&raw mut include_selector),
                    rt::literal(b"' is not a valid include selector\0"),
                );
                t.live();
            }
        }
    }
    let result = make_node_3::<string, IncludeSelector, CppIncludeDeclaration>(
        &mut rt::scoped(string::new_move(&raw mut include_path)).0,
        selector,
    ) as *mut Declaration;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Declaration, ParseResultHolder<*mut Declaration>>(result)).0,
        )
    };
}

pub unsafe fn process_torque_import_declaration(
    ret: *mut OptionalParseResult,
    child_results: *mut ParseResultIterator,
) {
    let mut import_path = rt::room!(string);
    ParseResultIterator::next_as_2::<string>(&raw mut import_path, child_results);
    let _import_path = rt::guard(&raw mut import_path);
    if !SourceFileMap::file_relative_to_v8_root_exists(&raw const import_path) {
        {
            rt::temp!(t, MessageBuilder);
            error_i8_6::<7, *mut string, 13, *mut string>(
                t.p(),
                rt::literal(b"File '\0"),
                &raw mut import_path,
                rt::literal(b"' not found.\0"),
            );
            t.live();
        }
    }
    let import_id: SourceId = SourceFileMap::get_source_id(&raw const import_path);
    if !import_id.is_valid() {
        // TODO(szuend): Instead of reporting and error. Queue the file up
        //               for compilation.
        {
            rt::temp!(t, MessageBuilder);
            {
                MessageBuilder::throw({
                    error_i8_6::<7, *mut string, 32, *mut string>(
                        t.p(),
                        rt::literal(b"File '\0"),
                        &raw mut import_path,
                        rt::literal(b"'is not part of the source set.\0"),
                    );
                    t.live()
                });
                return rt::nothing();
            }
        }
    }
    Ast::declare_import_for_current_file(ContextualVariable::<CurrentAst, Ast>::get(), import_id);
    *ret = OptionalParseResult::from_nullopt_t(NULLOPT);
}

pub unsafe fn make_external_builtin(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, SetStringString);
        rt::temp!(t_3, [string; 2]);
        rt::temp!(t_2, SetStringString);
        AnnotationSet::construct(
            annotations,
            child_results,
            {
                SetStringString::construct(t.p());
                t.live()
            },
            {
                SetStringString::construct_with_il_string(
                    t_2.p(),
                    initializer_list::<string>::of({
                        *t_3.p() = [
                            string::with_s(*ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>)),
                            string::with_s(*ANNOTATION_IFNOT.p(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_3.live()
                    }),
                    rt::zeroed!(less<string>),
                );
                t_2.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let enabled: bool = rt::ok!(process_if_annotation(annotations));
    let transitioning: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    let js_linkage: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let mut generic_parameters = rt::room!(GenericParameters);
    ParseResultIterator::next_as_2::<GenericParameters>(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    lint_generic_parameters(&raw const generic_parameters);
    let mut args = rt::room!(ParameterList);
    ParseResultIterator::next_as_2::<ParameterList>(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let return_type: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let result = make_node_external_builtin_declaration(
        transitioning,
        js_linkage,
        name,
        &mut rt::scoped(ParameterList::new_copy(&raw const args)).0,
        return_type,
    ) as *mut Declaration;
    if !GenericParameters::empty(&raw const generic_parameters) {
        {
            rt::temp!(t, MessageBuilder);
            error::<*const [i8; 37], *const [i8; 37]>(t.p(), rt::literal(b"External builtins cannot be generic.\0"));
            t.live();
        }
    }
    rt::scoped!(
        vector<*mut Declaration, allocator<*mut Declaration>>,
        results = vector::<*mut Declaration, allocator<*mut Declaration>>::new()
    );
    if enabled {
        vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_copy_5(&raw mut results, result);
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                &mut rt::scoped(vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(&raw mut results)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_external_runtime(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let transitioning: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let mut args = rt::room!(ParameterList);
    ParseResultIterator::next_as_2::<ParameterList>(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let return_type: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let result = make_node_external_runtime_declaration(
        transitioning,
        name,
        &mut rt::scoped(ParameterList::new_copy(&raw const args)).0,
        return_type,
    ) as *mut Declaration;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Declaration, ParseResultHolder<*mut Declaration>>(result)).0,
        )
    };
}

pub unsafe fn string_literal_unquote_action(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    *ret = {
        rt::temp!(t, string);
        rt::temp!(t_2, string);
        rt::temp!(t_3, ParseResult);
        OptionalParseResult::from_v({
            *t_3.p() = ParseResult::new::<string>({
                string_literal_unquote(t_2.p(), {
                    ParseResultIterator::next_as_2::<string>(t.p(), child_results);
                    t.live()
                });
                t_2.live()
            });
            t_3.live()
        })
    };
}

pub unsafe fn make_basic_type_expression(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let mut namespace_qualification = rt::room!(vector<string, allocator<string>>);
    ParseResultIterator::next_as_2::<vector<string, allocator<string>>>(
        &raw mut namespace_qualification,
        child_results,
    );
    let _namespace_qualification = rt::guard(&raw mut namespace_qualification);
    let is_constexpr: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    let mut name = rt::room!(string);
    ParseResultIterator::next_as_2::<string>(&raw mut name, child_results);
    let _name = rt::guard(&raw mut name);
    let mut generic_arguments = rt::room!(vector<*mut TypeExpression, allocator<*mut TypeExpression>>);
    ParseResultIterator::next_as_2::<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>(
        &raw mut generic_arguments,
        child_results,
    );
    let _generic_arguments = rt::guard(&raw mut generic_arguments);
    let result: *mut TypeExpression = {
        rt::temp!(t, vector<string, allocator<string>>);
        rt::temp!(t_2, string);
        rt::temp!(t_3, vector<*mut TypeExpression, allocator<*mut TypeExpression>>);
        make_node_identifier::<BasicTypeExpression>(
            {
                *t.p() = vector::<string, allocator<string>>::new_move(&raw mut namespace_qualification);
                t.live()
            },
            make_node_identifier_string({
                if is_constexpr {
                    get_constexpr_name(t_2.p(), &raw const name);
                } else {
                    *t_2.p() = string::new_move(&raw mut name);
                }
                t_2.live()
            }),
            {
                *t_3.p() =
                    vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(&raw mut generic_arguments);
                t_3.live()
            },
        ) as *mut TypeExpression
    };
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut TypeExpression, ParseResultHolder<*mut TypeExpression>>(result))
                .0,
        )
    };
}

pub unsafe fn make_function_type_expression(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let mut parameters = rt::room!(vector<*mut TypeExpression, allocator<*mut TypeExpression>>);
    ParseResultIterator::next_as_2::<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>(
        &raw mut parameters,
        child_results,
    );
    let _parameters = rt::guard(&raw mut parameters);
    let return_type: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let result = make_node_3::<
        vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
        *mut TypeExpression,
        FunctionTypeExpression,
    >(
        &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(&raw mut parameters)).0,
        return_type,
    ) as *mut TypeExpression;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut TypeExpression, ParseResultHolder<*mut TypeExpression>>(result))
                .0,
        )
    };
}

pub unsafe fn make_reference_type_expression(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let is_const: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    let referenced_type: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    rt::scoped!(vector<string, allocator<string>>, namespace_qualification = vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(initializer_list::<string>::of(&rt::scoped([string::with_s(*TORQUE_INTERNAL_NAMESPACE_STRING.p(), rt::zeroed!(allocator<i8>))]).0)));
    rt::scoped!(
        vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
        generic_arguments = vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::from_initializer_list_ptr(
            initializer_list::of(&[referenced_type])
        )
    );
    let result = make_node_identifier::<BasicTypeExpression>(
        &mut rt::scoped(vector::<string, allocator<string>>::new_move(&raw mut namespace_qualification)).0,
        make_node_identifier_str(if is_const {
            *CONST_REFERENCE_TYPE_STRING.p()
        } else {
            *MUTABLE_REFERENCE_TYPE_STRING.p()
        }),
        &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(
            &raw mut generic_arguments,
        ))
        .0,
    ) as *mut TypeExpression;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut TypeExpression, ParseResultHolder<*mut TypeExpression>>(result))
                .0,
        )
    };
}

pub unsafe fn make_union_type_expression(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let a: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let b: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let result = make_node_union_type_expression_type_expression_type_expression(a, b) as *mut TypeExpression;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut TypeExpression, ParseResultHolder<*mut TypeExpression>>(result))
                .0,
        )
    };
}

pub unsafe fn make_generic_parameter(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let constraint: optional<*mut TypeExpression> =
        ParseResultIterator::next_as::<optional<*mut TypeExpression>>(child_results);
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<GenericParameter, ParseResultHolder<GenericParameter>>(
                GenericParameter { name, constraint },
            ))
            .0,
        )
    };
}

pub unsafe fn make_expression_statement(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let expression: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let result = make_node_expression_statement_expression(expression) as *mut Statement;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolder<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_if_statement(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let is_constexpr: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    let condition: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let if_true: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
    let mut if_false: optional<*mut Statement> =
        ParseResultIterator::next_as::<optional<*mut Statement>>(child_results);
    if if_false.to_bool()
        && !(!BlockStatement::dynamic_cast(if_true as *mut AstNode).is_null()
            && (!BlockStatement::dynamic_cast(
                *optional::<*mut Statement>::deref_mut(&raw mut if_false) as *mut AstNode
            )
            .is_null()
                || !IfStatement::dynamic_cast(
                    *optional::<*mut Statement>::deref_mut(&raw mut if_false) as *mut AstNode
                )
                .is_null()))
    {
        {
            report_error::<*const [i8; 40], *const [i8; 40]>(rt::literal(b"if-else statements require curly braces\0"));
            return rt::nothing();
        };
    }
    if is_constexpr {
        check_not_deferred_statement(if_true);
        if if_false.to_bool() {
            check_not_deferred_statement(*optional::<*mut Statement>::deref_mut(&raw mut if_false));
        }
    }
    let result = make_node::<
        bool,
        *mut Expression,
        *mut Statement,
        optional<*mut Statement>,
        IfStatement,
        *mut Statement,
        optional<*mut Statement>,
    >(is_constexpr, condition, if_true, if_false) as *mut Statement;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolder<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_enum_declaration(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let is_extern: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    let name_identifier: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    rt::scoped!(string, name = string::new_copy(&raw const (*name_identifier).value));
    let mut base_type_expression: optional<*mut TypeExpression> =
        ParseResultIterator::next_as::<optional<*mut TypeExpression>>(child_results);
    let mut constexpr_generates_opt = rt::room!(OptionalStringBasicString);
    ParseResultIterator::next_as_optional::<string>(&raw mut constexpr_generates_opt, child_results);
    let _constexpr_generates_opt = rt::guard(&raw mut constexpr_generates_opt);
    let mut entries = rt::room!(vector<EnumEntry, allocator<EnumEntry>>);
    ParseResultIterator::next_as_2::<vector<EnumEntry, allocator<EnumEntry>>>(&raw mut entries, child_results);
    let _entries = rt::guard(&raw mut entries);
    let is_open: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    rt::local!(current_source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
    ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct_from_source_position(
        current_source_position,
        &raw const (*ParseResultIterator::matched_input(child_results)).pos,
    );
    let _current_source_position = rt::guard(current_source_position);
    if !is_extern {
        {
            report_error::<*const [i8; 39], *const [i8; 39]>(rt::literal(b"non-extern enums are not supported yet\0"));
            return rt::nothing();
        };
    }
    if !is_valid_type_name(&raw const name) {
        naming_convention_error_string(
            &rt::scoped(string::with_s(c"Type".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            &raw const name,
            &rt::scoped(string::with_s(c"UpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
        );
    }
    if OptionalStringBasicString::to_bool(&raw const constexpr_generates_opt)
        && crate::lib::string::eq(
            OptionalStringBasicString::deref_mut(&raw mut constexpr_generates_opt),
            &raw const name,
        )
    {
        {
            rt::temp!(t, MessageBuilder);
            lint::<41>(t.p(), rt::literal(b"Unnecessary 'constexpr' clause for enum \0"), &raw mut name);
            t.live();
        }
    }
    rt::scoped!(
        string,
        constexpr_generates =
            string::new_copy(if OptionalStringBasicString::to_bool(&raw const constexpr_generates_opt) {
                OptionalStringBasicString::deref_mut(&raw mut constexpr_generates_opt)
            } else {
                &raw mut name
            })
    );
    let generate_nonconstexpr: bool = base_type_expression.base.base.base.base.base.has_value();
    rt::scoped!(
        vector<*mut Declaration, allocator<*mut Declaration>>,
        result = vector::<*mut Declaration, allocator<*mut Declaration>>::new()
    );
    // Build non-constexpr types.
    if generate_nonconstexpr {
        if is_open {
            // For open enumerations, we define an abstract type and inherit all
            // entries' types from that:
            //   type Enum extends Base;
            //   namespace Enum {
            //     type kEntry0 extends Enum;
            //     ...
            //     type kEntryN extends Enum;
            //   }
            let type_decl: *mut AbstractTypeDeclaration =
                make_node::<
                    *mut Identifier,
                    AbstractTypeFlag,
                    optional<*mut TypeExpression>,
                    nullopt_t,
                    AbstractTypeDeclaration,
                    optional<*mut TypeExpression>,
                    nullopt_t,
                >(name_identifier, AbstractTypeFlag::None, base_type_expression, NULLOPT);
            let mut name_type_expression = make_node_basic_type_expression(name_identifier) as *mut TypeExpression;
            (*name_type_expression).base.pos = (*name_identifier).base.pos;
            rt::scoped!(
                vector<*mut Declaration, allocator<*mut Declaration>>,
                entry_decls = vector::<*mut Declaration, allocator<*mut Declaration>>::new()
            );
            vector::<*mut Declaration, allocator<*mut Declaration>>::reserve_5(
                &raw mut entry_decls,
                vector::<EnumEntry, allocator<EnumEntry>>::size(&raw const entries),
            );
            for entry in rt::each(
                vector::<EnumEntry, allocator<EnumEntry>>::begin_mut(&raw mut entries).__i,
                vector::<EnumEntry, allocator<EnumEntry>>::end_mut(&raw mut entries).__i,
            ) {
                vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_move_7(
                    &raw mut entry_decls,
                    make_node::<
                        *mut Identifier,
                        AbstractTypeFlag,
                        *mut TypeExpression,
                        nullopt_t,
                        AbstractTypeDeclaration,
                        *mut TypeExpression,
                        nullopt_t,
                    >(
                        (*entry).name,
                        AbstractTypeFlag::None,
                        optional::<*mut TypeExpression>::value_or(
                            &raw const (*entry).type_,
                            &raw mut name_type_expression,
                        ),
                        NULLOPT,
                    ) as *mut Declaration,
                );
            }
            vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_move_7(
                &raw mut result,
                type_decl as *mut Declaration,
            );
            vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_move_7(
                &raw mut result,
                make_node_vector::<string, *mut Declaration, NamespaceDeclaration>(
                    &mut rt::scoped(string::new_copy(&raw const name)).0,
                    &mut rt::scoped(vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(
                        &raw mut entry_decls,
                    ))
                    .0,
                ) as *mut Declaration,
            );
        } else {
            // For closed enumerations, we define abstract types for all entries and
            // define the enumeration as a union of those:
            //   namespace Enum {
            //     type kEntry0 extends Base;
            //     ...
            //     type kEntryN extends Base;
            //   }
            //   type Enum = Enum::kEntry0 | ... | Enum::kEntryN;
            let mut union_type: *mut TypeExpression = std::ptr::null_mut::<TypeExpression>();
            rt::scoped!(
                vector<*mut Declaration, allocator<*mut Declaration>>,
                entry_decls = vector::<*mut Declaration, allocator<*mut Declaration>>::new()
            );
            for entry in rt::each(
                vector::<EnumEntry, allocator<EnumEntry>>::begin_mut(&raw mut entries).__i,
                vector::<EnumEntry, allocator<EnumEntry>>::end_mut(&raw mut entries).__i,
            ) {
                vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_move_7(
                    &raw mut entry_decls,
                    make_node::<
                        *mut Identifier,
                        AbstractTypeFlag,
                        *mut TypeExpression,
                        nullopt_t,
                        AbstractTypeDeclaration,
                        *mut TypeExpression,
                        nullopt_t,
                    >(
                        (*entry).name,
                        AbstractTypeFlag::None,
                        optional::<*mut TypeExpression>::value_or(
                            &raw const (*entry).type_,
                            optional::<*mut TypeExpression>::deref_mut(&raw mut base_type_expression),
                        ),
                        NULLOPT,
                    ) as *mut Declaration,
                );
                let entry_type: *mut BasicTypeExpression = make_node_identifier::<BasicTypeExpression>(
                    &mut rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(
                        initializer_list::<string>::of(&rt::scoped([string::new_copy(&raw const name)]).0),
                    ))
                    .0,
                    (*entry).name,
                    &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new()).0,
                );
                if !union_type.is_null() {
                    union_type =
                        make_node_union_type_expression_type_expression_basic_type_expression(union_type, entry_type)
                            as *mut TypeExpression;
                } else {
                    union_type = entry_type as *mut TypeExpression;
                }
            }
            vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_move_7(
                &raw mut result,
                make_node_vector::<string, *mut Declaration, NamespaceDeclaration>(
                    &mut rt::scoped(string::new_copy(&raw const name)).0,
                    &mut rt::scoped(vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(
                        &raw mut entry_decls,
                    ))
                    .0,
                ) as *mut Declaration,
            );
            vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_move_7(
                &raw mut result,
                make_node_type_alias_declaration(name_identifier, union_type) as *mut Declaration,
            );
        }
    }
    // Build constexpr types.
    {
        // The constexpr entries inherit from an abstract enumeration type:
        //   type constexpr Enum extends constexpr Base;
        //   namespace Enum {
        //     type constexpr kEntry0 extends constexpr Enum;
        //     ...
        //     type constexpr kEntry1 extends constexpr Enum;
        //   }
        let constexpr_type_identifier: *mut Identifier = {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            make_node_identifier_string({
                add_copy(
                    t_2.p(),
                    {
                        *t.p() = string::with_s(*CONSTEXPR_TYPE_PREFIX.p(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    &raw const name,
                );
                t_2.live()
            })
        };
        let constexpr_type_expression: *mut TypeExpression = {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            make_node_basic_type_expression(make_node_identifier_string({
                add_copy(
                    t_2.p(),
                    {
                        *t.p() = string::with_s(*CONSTEXPR_TYPE_PREFIX.p(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    &raw const name,
                );
                t_2.live()
            })) as *mut TypeExpression
        };
        let mut base_constexpr_type_expression: optional<*mut TypeExpression> =
            optional::<*mut TypeExpression>::from_nullopt_t_nullopt_t(NULLOPT);
        if base_type_expression.to_bool() {
            base_constexpr_type_expression = optional::<*mut TypeExpression>::from_v(rt::ok!(add_constexpr(
                *optional::<*mut TypeExpression>::deref_mut(&raw mut base_type_expression)
            )));
        }
        vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_move_7(
            &raw mut result,
            make_node::<
                *mut Identifier,
                AbstractTypeFlag,
                optional<*mut TypeExpression>,
                *mut string,
                AbstractTypeDeclaration,
                optional<*mut TypeExpression>,
                string,
            >(
                constexpr_type_identifier,
                AbstractTypeFlag::Constexpr,
                base_constexpr_type_expression,
                &mut rt::scoped(string::new_copy(&raw const constexpr_generates)).0,
            ) as *mut Declaration,
        );
        let mut type_expr: *mut TypeExpression = std::ptr::null_mut::<TypeExpression>();
        let mut fromconstexpr_identifier: *mut Identifier = std::ptr::null_mut::<Identifier>();
        let mut fromconstexpr_parameter_identifier: *mut Identifier = std::ptr::null_mut::<Identifier>();
        let mut fromconstexpr_body: *mut Statement = std::ptr::null_mut::<Statement>();
        if generate_nonconstexpr {
            type_expr = make_node_identifier::<BasicTypeExpression>(
                &mut rt::scoped(vector::<string, allocator<string>>::new()).0,
                make_node_identifier_string(&mut rt::scoped(string::new_copy(&raw const name)).0),
                &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new()).0,
            ) as *mut TypeExpression;
            // return %RawDownCast<Enum>(%FromConstexpr<Base>(o)))
            fromconstexpr_identifier = make_node_identifier_str(c"FromConstexpr".as_ptr());
            fromconstexpr_parameter_identifier = make_node_identifier_str(c"o".as_ptr());
            fromconstexpr_body = make_node_return_statement_intrinsic_call_expression(make_node_ptr_vector::<
                Identifier,
                TypeExpression,
                Expression,
                IntrinsicCallExpression,
            >(
                make_node_identifier_str(c"%RawDownCast".as_ptr()),
                &mut rt::scoped(
                    vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::from_initializer_list_ptr(
                        initializer_list::of(&[type_expr]),
                    ),
                )
                .0,
                &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list_ptr(
                    initializer_list::of(&[make_node_ptr_vector::<
                        Identifier,
                        TypeExpression,
                        Expression,
                        IntrinsicCallExpression,
                    >(
                        make_node_identifier_str(c"%FromConstexpr".as_ptr()),
                        &mut rt::scoped(
                            vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::from_initializer_list_ptr(
                                initializer_list::of(&[*optional::<*mut TypeExpression>::deref_mut(
                                    &raw mut base_type_expression,
                                )]),
                            ),
                        )
                        .0,
                        &mut rt::scoped(
                            vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list_ptr(
                                initializer_list::of(&[make_node_identifier_expression_string(
                                    &mut rt::scoped(vector::<string, allocator<string>>::new()).0,
                                    fromconstexpr_parameter_identifier,
                                ) as *mut Expression]),
                            ),
                        )
                        .0,
                    ) as *mut Expression]),
                ))
                .0,
            )) as *mut Statement;
        }
        rt::scoped!(
            EnumDescription,
            enum_description = EnumDescription::new(
                *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
                &mut rt::scoped(string::new_copy(&raw const name)).0,
                &mut rt::scoped(string::new_copy(&raw const constexpr_generates)).0,
                is_open,
                &mut rt::scoped(vector::<EnumDescriptionEntry, allocator<EnumDescriptionEntry>>::new()).0
            )
        );
        rt::scoped!(
            vector<*mut Declaration, allocator<*mut Declaration>>,
            entry_decls = vector::<*mut Declaration, allocator<*mut Declaration>>::new()
        );
        for entry in rt::each(
            vector::<EnumEntry, allocator<EnumEntry>>::begin_mut(&raw mut entries).__i,
            vector::<EnumEntry, allocator<EnumEntry>>::end_mut(&raw mut entries).__i,
        ) {
            rt::scoped!(string, entry_name = string::new_copy(&raw const (*(*entry).name).value));
            let mut entry_constexpr_type = rt::room!(string);
            add_str_copy(&raw mut entry_constexpr_type, *CONSTEXPR_TYPE_PREFIX.p(), &raw const entry_name);
            let _entry_constexpr_type = rt::guard(&raw mut entry_constexpr_type);
            rt::scoped!(string, alias_entry = string::new());
            if OptionalStringBasicString::to_bool(&raw const (*entry).alias_entry) {
                {
                    rt::temp!(t, string);
                    rt::temp!(t_2, string);
                    string::assign_move(&raw mut alias_entry, {
                        add_copy(
                            t_2.p(),
                            {
                                add_copy_copy_str(t.p(), &raw const constexpr_generates, c"::".as_ptr());
                                t.live()
                            },
                            OptionalStringBasicString::deref(&raw const (*entry).alias_entry),
                        );
                        t_2.live()
                    });
                }
            }
            {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                vector::<EnumDescriptionEntry, allocator<EnumDescriptionEntry>>::emplace_back_string_basic_string(
                    &raw mut enum_description.entries,
                    {
                        add_copy(
                            t_2.p(),
                            {
                                add_copy_copy_str(t.p(), &raw const constexpr_generates, c"::".as_ptr());
                                t.live()
                            },
                            &raw const entry_name,
                        );
                        t_2.live()
                    },
                    &raw mut alias_entry,
                );
            }
            vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_move_7(
                &raw mut entry_decls,
                make_node::<
                    *mut Identifier,
                    AbstractTypeFlag,
                    *mut TypeExpression,
                    *mut string,
                    AbstractTypeDeclaration,
                    *mut TypeExpression,
                    string,
                >(
                    make_node_identifier_string(&mut rt::scoped(string::new_copy(&raw const entry_constexpr_type)).0),
                    AbstractTypeFlag::Constexpr,
                    constexpr_type_expression,
                    &mut rt::scoped(string::new_copy(&raw const constexpr_generates)).0,
                ) as *mut Declaration,
            );
            let generate_typed_constant: bool = (*entry).type_.base.base.base.base.base.has_value();
            if generate_typed_constant {
                // namespace Enum {
                //   const constexpr_constant_kEntry0: constexpr kEntry0 constexpr
                //       'Enum::kEntry0';
                //   const kEntry0 = %RawDownCast<T, Base>(
                //       FromConstexpr<Enum>(constexpr_constant_kEntry0));
                // }
                if !generate_nonconstexpr {
                    {
                        rt::temp!(t, MessageBuilder);
                        MessageBuilder::position(
                            {
                                error::<*const [i8; 73], *const [i8; 73]>(
                                    t.p(),
                                    rt::literal(
                                        b"Enum constants with custom types require an enum with an extends clause.\0",
                                    ),
                                );
                                t.live()
                            },
                            (**optional::<*mut TypeExpression>::deref(&raw const (*entry).type_)).base.pos,
                        );
                    }
                }
                let constexpr_constant_name: *mut Identifier = {
                    rt::temp!(t, string);
                    make_node_identifier_string({
                        add_str_copy(t.p(), c"constexpr constant ".as_ptr(), &raw const entry_name);
                        t.live()
                    })
                };
                {
                    rt::temp!(t, vector<string, allocator<string>>);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, vector<*mut TypeExpression, allocator<*mut TypeExpression>>);
                    rt::temp!(t_4, string);
                    rt::temp!(t_5, string);
                    vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_move_7(
                        &raw mut entry_decls,
                        make_node_extern_const_declaration(
                            constexpr_constant_name,
                            make_node_identifier::<BasicTypeExpression>(
                                {
                                    *t.p() = vector::<string, allocator<string>>::new();
                                    t.live()
                                },
                                make_node_identifier_string({
                                    *t_2.p() = string::new_copy(&raw const entry_constexpr_type);
                                    t_2.live()
                                }),
                                {
                                    *t_3.p() = vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new();
                                    t_3.live()
                                },
                            ),
                            {
                                add_copy(
                                    t_5.p(),
                                    {
                                        add_copy_copy_str(t_4.p(), &raw const constexpr_generates, c"::".as_ptr());
                                        t_4.live()
                                    },
                                    &raw const entry_name,
                                );
                                t_5.live()
                            },
                        ) as *mut Declaration,
                    );
                }
                vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_move_7(&raw mut entry_decls, make_node_const_declaration((*entry).name, *optional::<*mut TypeExpression>::deref(&raw const (*entry).type_), make_node_ptr_vector::<Identifier, TypeExpression, Expression, IntrinsicCallExpression>(make_node_identifier_str(c"%RawDownCast".as_ptr()), &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::from_initializer_list_ptr(initializer_list::of(&[*optional::<*mut TypeExpression>::deref(&raw const (*entry).type_), *optional::<*mut TypeExpression>::deref_mut(&raw mut base_type_expression)]))).0, &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list_ptr(initializer_list::<*mut Expression>::of(&[rt::ok!(make_call_identifier(make_node_identifier_str(c"FromConstexpr".as_ptr()), &rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::from_initializer_list_ptr(initializer_list::of(&[type_expr]))).0, &rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list_ptr(initializer_list::of(&[make_node_identifier_expression_string(&mut rt::scoped(vector::<string, allocator<string>>::new()).0, constexpr_constant_name) as *mut Expression]))).0, &rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0))]))).0)) as *mut Declaration);
            } else {
                // namespace Enum {
                //   const kEntry0: constexpr kEntry0 constexpr 'Enum::kEntry0';
                // }
                {
                    rt::temp!(t, vector<string, allocator<string>>);
                    rt::temp!(t_2, string);
                    rt::temp!(t_3, vector<*mut TypeExpression, allocator<*mut TypeExpression>>);
                    rt::temp!(t_4, string);
                    rt::temp!(t_5, string);
                    vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_move_7(
                        &raw mut entry_decls,
                        make_node_extern_const_declaration(
                            (*entry).name,
                            make_node_identifier::<BasicTypeExpression>(
                                {
                                    *t.p() = vector::<string, allocator<string>>::new();
                                    t.live()
                                },
                                make_node_identifier_string({
                                    *t_2.p() = string::new_copy(&raw const entry_constexpr_type);
                                    t_2.live()
                                }),
                                {
                                    *t_3.p() = vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new();
                                    t_3.live()
                                },
                            ),
                            {
                                add_copy(
                                    t_5.p(),
                                    {
                                        add_copy_copy_str(t_4.p(), &raw const constexpr_generates, c"::".as_ptr());
                                        t_4.live()
                                    },
                                    &raw const entry_name,
                                );
                                t_5.live()
                            },
                        ) as *mut Declaration,
                    );
                }
            }
            // FromConstexpr<Enum, Enum::constexpr kEntry0>(
            //   : Enum::constexpr kEntry0): Enum
            if generate_nonconstexpr {
                let entry_constexpr_type_expr = make_node_identifier::<BasicTypeExpression>(
                    &mut rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(
                        initializer_list::<string>::of(&rt::scoped([string::new_copy(&raw const name)]).0),
                    ))
                    .0,
                    make_node_identifier_string(&mut rt::scoped(string::new_copy(&raw const entry_constexpr_type)).0),
                    &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new()).0,
                ) as *mut TypeExpression;
                rt::scoped!(ParameterList, parameters = ParameterList::new());
                NameVector::push_back_copy_5(&raw mut parameters.names, fromconstexpr_parameter_identifier);
                vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::push_back_copy_5(
                    &raw mut parameters.types,
                    entry_constexpr_type_expr,
                );
                vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_move_7(
                    &raw mut result,
                    make_node_specialization_declaration::<Statement>(
                        false,
                        fromconstexpr_identifier,
                        &mut rt::scoped(
                            vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::from_initializer_list_ptr(
                                initializer_list::of(&[type_expr, entry_constexpr_type_expr]),
                            ),
                        )
                        .0,
                        &mut rt::scoped(ParameterList::new_move(&raw mut parameters)).0,
                        type_expr,
                        &mut rt::scoped(LabelAndTypesVector::new()).0,
                        fromconstexpr_body,
                    ) as *mut Declaration,
                );
            }
        }
        vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_move_7(
            &raw mut result,
            make_node_vector::<string, *mut Declaration, NamespaceDeclaration>(
                &mut rt::scoped(string::new_copy(&raw const name)).0,
                &mut rt::scoped(vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(
                    &raw mut entry_decls,
                ))
                .0,
            ) as *mut Declaration,
        );
        Ast::add_enum_description(
            ContextualVariable::<CurrentAst, Ast>::get(),
            &mut rt::scoped(EnumDescription::new_move(&raw mut enum_description)).0,
        );
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                &mut rt::scoped(vector::<*mut Declaration, allocator<*mut Declaration>>::new_move(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_typeswitch_statement(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let expression: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let mut cases = rt::room!(vector<TypeswitchCase, allocator<TypeswitchCase>>);
    ParseResultIterator::next_as_2::<vector<TypeswitchCase, allocator<TypeswitchCase>>>(&raw mut cases, child_results);
    let _cases = rt::guard(&raw mut cases);
    rt::local!(matched_input_current_source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
    ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct_from_source_position(
        matched_input_current_source_position,
        &raw const (*ParseResultIterator::matched_input(child_results)).pos,
    );
    let _matched_input_current_source_position = rt::guard(matched_input_current_source_position);
    // typeswitch (expression) case (x1 : T1) {
    //   ...b1
    // } case (x2 : T2) {
    //   ...b2
    // } case (x3 : T3) {
    //   ...b3
    // }
    //
    // desugars to
    //
    // {
    //   const _value = expression;
    //   try {
    //     const x1 : T1 = cast<T1>(_value) otherwise _NextCase;
    //     ...b1
    //   } label _NextCase {
    //     try {
    //       const x2 : T2 = cast<T2>(%assume_impossible<T1>(_value));
    //       ...b2
    //     } label _NextCase {
    //       const x3 : T3 = %assume_impossible<T1|T2>(_value);
    //       ...b3
    //     }
    //   }
    // }

    let mut current_block: *mut BlockStatement = make_node_block_statement();
    let result = current_block as *mut Statement;
    {
        rt::local!(current_source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
        ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
            current_source_position,
            &raw mut (*expression).base.pos,
        );
        let _current_source_position = rt::guard(current_source_position);
        vector::<*mut Statement, allocator<*mut Statement>>::push_back_move_7(
            &raw mut (*current_block).statements,
            make_node::<
                bool,
                *mut Identifier,
                nullopt_t,
                *mut Expression,
                VarDeclarationStatement,
                nullopt_t,
                *mut Expression,
            >(true, make_node_identifier_str(c"__value".as_ptr()), NULLOPT, expression) as *mut Statement,
        );
    }
    let mut accumulated_types = std::ptr::null_mut::<TypeExpression>();
    let mut i: usize = 0;
    while i < vector::<TypeswitchCase, allocator<TypeswitchCase>>::size(&raw const cases) {
        {
            rt::local!(current_source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                current_source_position,
                &raw mut (*vector::<TypeswitchCase, allocator<TypeswitchCase>>::index_mut(&raw mut cases, i)).pos,
            );
            let _current_source_position = rt::guard(current_source_position);
            let mut value = make_node_identifier_expression_identifier(make_node_identifier_str(c"__value".as_ptr()))
                as *mut Expression;
            if i >= 1 {
                value = make_node_assume_type_impossible_expression(accumulated_types, value) as *mut Expression;
            }
            let case_block: *mut BlockStatement =
                if i < vector::<TypeswitchCase, allocator<TypeswitchCase>>::size(&raw const cases).wrapping_sub(1) {
                    value = rt::ok!(make_call_identifier(
                        make_node_identifier_str(c"Cast".as_ptr()),
                        &rt::scoped(
                            vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::from_initializer_list_ptr(
                                initializer_list::of(&[
                                    (*vector::<TypeswitchCase, allocator<TypeswitchCase>>::index_mut(
                                        &raw mut cases,
                                        i
                                    ))
                                    .type_
                                ])
                            )
                        )
                        .0,
                        &rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list_ptr(
                            initializer_list::of(&[value])
                        ))
                        .0,
                        &rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::from_initializer_list_ptr(
                            initializer_list::of(&[make_node_expression_statement_ptr::<IdentifierExpression>(
                                make_node_identifier_expression_identifier(make_node_identifier_str(
                                    *NEXT_CASE_LABEL_NAME.p()
                                ))
                            ) as *mut Statement])
                        ))
                        .0
                    ));
                    make_node_block_statement()
                } else {
                    current_block
                };
            let mut name: *mut Identifier = if (*vector::<TypeswitchCase, allocator<TypeswitchCase>>::index_mut(
                &raw mut cases,
                i,
            ))
            .name
            .to_bool()
            {
                *optional::<*mut Identifier>::deref_mut(
                    &raw mut (*vector::<TypeswitchCase, allocator<TypeswitchCase>>::index_mut(&raw mut cases, i)).name,
                )
            } else {
                make_node_identifier_str(c"__case_value".as_ptr())
            };
            if (*vector::<TypeswitchCase, allocator<TypeswitchCase>>::index_mut(&raw mut cases, i)).name.to_bool() {
                name = *optional::<*mut Identifier>::deref_mut(
                    &raw mut (*vector::<TypeswitchCase, allocator<TypeswitchCase>>::index_mut(&raw mut cases, i)).name,
                );
            }
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move_7(
                &raw mut (*case_block).statements,
                make_node::<
                    bool,
                    *mut Identifier,
                    *mut TypeExpression,
                    *mut Expression,
                    VarDeclarationStatement,
                    *mut TypeExpression,
                    *mut Expression,
                >(
                    true,
                    name,
                    (*vector::<TypeswitchCase, allocator<TypeswitchCase>>::index_mut(&raw mut cases, i)).type_,
                    value,
                ) as *mut Statement,
            );
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_copy_5(
                &raw mut (*case_block).statements,
                (*vector::<TypeswitchCase, allocator<TypeswitchCase>>::index_mut(&raw mut cases, i)).block,
            );
            if i < vector::<TypeswitchCase, allocator<TypeswitchCase>>::size(&raw const cases).wrapping_sub(1) {
                let next_block: *mut BlockStatement = make_node_block_statement();
                {
                    rt::temp!(t, ParameterList);
                    vector::<*mut Statement, allocator<*mut Statement>>::push_back_move_7(
                        &raw mut (*current_block).statements,
                        make_node_expression_statement_ptr::<TryLabelExpression>(
                            make_node_try_label_expression_statement_expression(
                                make_node_statement_expression_block_statement(case_block),
                                make_node::<
                                    HandlerKind,
                                    *mut Identifier,
                                    *mut ParameterList,
                                    *mut BlockStatement,
                                    TryHandler,
                                    ParameterList,
                                    *mut BlockStatement,
                                >(
                                    HandlerKind::Label,
                                    make_node_identifier_str(*NEXT_CASE_LABEL_NAME.p()),
                                    {
                                        ParameterList::empty(t.p());
                                        t.live()
                                    },
                                    next_block,
                                ),
                            ),
                        ) as *mut Statement,
                    );
                }
                current_block = next_block;
            }
            accumulated_types = if i > 0 {
                make_node_union_type_expression_type_expression_type_expression(
                    accumulated_types,
                    (*vector::<TypeswitchCase, allocator<TypeswitchCase>>::index_mut(&raw mut cases, i)).type_,
                ) as *mut TypeExpression
            } else {
                (*vector::<TypeswitchCase, allocator<TypeswitchCase>>::index_mut(&raw mut cases, i)).type_
            };
        }
        i += 1;
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolder<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_typeswitch_case(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let name: optional<*mut Identifier> = ParseResultIterator::next_as::<optional<*mut Identifier>>(child_results);
    let type_: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let block: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<TypeswitchCase, ParseResultHolder<TypeswitchCase>>(TypeswitchCase {
                pos: (*ParseResultIterator::matched_input(child_results)).pos,
                name,
                type_,
                block,
            }))
            .0,
        )
    };
}

pub unsafe fn make_while_statement(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let condition: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let body: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
    let result = make_node_while_statement(condition, body) as *mut Statement;
    check_not_deferred_statement(result);
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolder<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_return_statement(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let value: optional<*mut Expression> = ParseResultIterator::next_as::<optional<*mut Expression>>(child_results);
    let result = make_node_return_statement_expression_optional(value) as *mut Statement;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolder<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_tail_call_statement(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let value: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let result = make_node_tail_call_statement(CallExpression::cast(value as *mut AstNode)) as *mut Statement;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolder<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_var_declaration_statement(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let kind: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let const_qualified: bool = eq_str(&raw const (*kind).value, c"const".as_ptr());
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    if !is_lower_camel_case(string::to_string_view(&raw const (*name).value)) {
        naming_convention_error(
            &rt::scoped(string::with_s(c"Variable".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            name,
            &rt::scoped(string::with_s(c"lowerCamelCase".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
    let type_: optional<*mut TypeExpression> =
        ParseResultIterator::next_as::<optional<*mut TypeExpression>>(child_results);
    let mut initializer: optional<*mut Expression> = optional::<*mut Expression>::new_2();
    if ParseResultIterator::has_next(child_results) {
        initializer =
            optional::<*mut Expression>::from_v(ParseResultIterator::next_as::<*mut Expression>(child_results));
    }
    if !initializer.to_bool() && !type_.to_bool() {
        {
            report_error::<*const [i8; 31], *const [i8; 31]>(rt::literal(b"Declaration is missing a type.\0"));
            return rt::nothing();
        };
    }
    let result = make_node::<
        bool,
        *mut Identifier,
        optional<*mut TypeExpression>,
        optional<*mut Expression>,
        VarDeclarationStatement,
        optional<*mut TypeExpression>,
        optional<*mut Expression>,
    >(const_qualified, name, type_, initializer) as *mut Statement;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolder<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_break_statement(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let result = make_node_2::<BreakStatement>() as *mut Statement;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolder<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_continue_statement(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let result = make_node_2::<ContinueStatement>() as *mut Statement;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolder<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_goto_statement(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let label: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let mut arguments = rt::room!(vector<*mut Expression, allocator<*mut Expression>>);
    ParseResultIterator::next_as_2::<vector<*mut Expression, allocator<*mut Expression>>>(
        &raw mut arguments,
        child_results,
    );
    let _arguments = rt::guard(&raw mut arguments);
    let result = make_node_goto_statement(
        label,
        &mut rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::new_move(&raw mut arguments)).0,
    ) as *mut Statement;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolder<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_block_statement(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let deferred: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    let mut statements = rt::room!(vector<*mut Statement, allocator<*mut Statement>>);
    ParseResultIterator::next_as_2::<vector<*mut Statement, allocator<*mut Statement>>>(
        &raw mut statements,
        child_results,
    );
    let _statements = rt::guard(&raw mut statements);
    for statement in rt::values(
        vector::<*mut Statement, allocator<*mut Statement>>::begin_mut(&raw mut statements).__i,
        vector::<*mut Statement, allocator<*mut Statement>>::end_mut(&raw mut statements).__i,
    ) {
        check_not_deferred_statement(statement);
    }
    let result = make_node_vector_2::<bool, *mut Statement, BlockStatement>(
        deferred,
        &mut rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new_move(&raw mut statements)).0,
    ) as *mut Statement;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolder<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_try_label_expression(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let try_block: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
    check_not_deferred_statement(try_block);
    let mut result = try_block;
    let mut handlers = rt::room!(vector<*mut TryHandler, allocator<*mut TryHandler>>);
    ParseResultIterator::next_as_2::<vector<*mut TryHandler, allocator<*mut TryHandler>>>(
        &raw mut handlers,
        child_results,
    );
    let _handlers = rt::guard(&raw mut handlers);
    if vector::<*mut TryHandler, allocator<*mut TryHandler>>::empty(&raw const handlers) {
        {
            rt::temp!(t, MessageBuilder);
            error::<*const [i8; 52], *const [i8; 52]>(
                t.p(),
                rt::literal(b"Try blocks without catch or label don't make sense.\0"),
            );
            t.live();
        }
    }
    let mut i: usize = 0;
    while i < vector::<*mut TryHandler, allocator<*mut TryHandler>>::size(&raw const handlers) {
        if i != 0
            && matches!(
                (**vector::<*mut TryHandler, allocator<*mut TryHandler>>::index_mut(&raw mut handlers, i)).handler_kind,
                HandlerKind::Catch
            )
        {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error::<*const [i8; 153], *const [i8; 153]>(t.p(), rt::literal(b"A catch handler always has to be first, before any label handler, to avoid ambiguity about whether it catches exceptions from preceding handlers or not.\0"));
                        t.live()
                    },
                    (**vector::<*mut TryHandler, allocator<*mut TryHandler>>::index_mut(&raw mut handlers, i)).base.pos,
                );
            }
        }
        result = make_node_expression_statement_ptr::<TryLabelExpression>(
            make_node_try_label_expression_statement_expression(
                make_node_statement_expression_statement(result),
                *vector::<*mut TryHandler, allocator<*mut TryHandler>>::index_mut(&raw mut handlers, i),
            ),
        ) as *mut Statement;
        i += 1;
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolder<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_for_loop_statement(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let var_decl: optional<*mut Statement> = ParseResultIterator::next_as::<optional<*mut Statement>>(child_results);
    let test: optional<*mut Expression> = ParseResultIterator::next_as::<optional<*mut Expression>>(child_results);
    let mut action: optional<*mut Expression> =
        ParseResultIterator::next_as::<optional<*mut Expression>>(child_results);
    let mut action_stmt: optional<*mut Statement> = optional::<*mut Statement>::new_2();
    if action.to_bool() {
        optional::<*mut Statement>::assign_v_ptr::<ExpressionStatement>(
            &raw mut action_stmt,
            make_node_expression_statement_expression(*optional::<*mut Expression>::deref_mut(&raw mut action)),
        );
    }
    let body: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
    check_not_deferred_statement(body);
    let result = make_node::<
        optional<*mut Statement>,
        optional<*mut Expression>,
        optional<*mut Statement>,
        *mut Statement,
        ForLoopStatement,
        optional<*mut Statement>,
        *mut Statement,
    >(var_decl, test, action_stmt, body) as *mut Statement;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolder<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_label_block(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let label: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    if !is_upper_camel_case(string::to_string_view(&raw const (*label).value)) {
        naming_convention_error(
            &rt::scoped(string::with_s(c"Label".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            label,
            &rt::scoped(string::with_s(c"UpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
    let mut parameters = rt::room!(ParameterList);
    ParseResultIterator::next_as_2::<ParameterList>(&raw mut parameters, child_results);
    let _parameters = rt::guard(&raw mut parameters);
    let body: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
    let result: *mut TryHandler =
        make_node::<
            HandlerKind,
            *mut Identifier,
            *mut ParameterList,
            *mut Statement,
            TryHandler,
            ParameterList,
            *mut Statement,
        >(HandlerKind::Label, label, &mut rt::scoped(ParameterList::new_move(&raw mut parameters)).0, body);
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut TryHandler, ParseResultHolder<*mut TryHandler>>(result)).0,
        )
    };
}

pub unsafe fn make_catch_block(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let mut parameter_names = rt::room!(vector<string, allocator<string>>);
    ParseResultIterator::next_as_2::<vector<string, allocator<string>>>(&raw mut parameter_names, child_results);
    let _parameter_names = rt::guard(&raw mut parameter_names);
    let body: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
    for variable in rt::each(
        vector::<string, allocator<string>>::begin_mut(&raw mut parameter_names).__i,
        vector::<string, allocator<string>>::end_mut(&raw mut parameter_names).__i,
    ) {
        if !is_lower_camel_case(string::to_string_view(variable)) {
            naming_convention_error_string(
                &rt::scoped(string::with_s(c"Exception".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                variable,
                &rt::scoped(string::with_s(c"lowerCamelCase".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            );
        }
    }
    if vector::<string, allocator<string>>::size(&raw const parameter_names) != 2 {
        {
            report_error::<*const [i8; 131], *const [i8; 131]>(rt::literal(b"A catch clause needs to have exactly two parameters: The exception and the message. How about: \"catch (exception, message) { ...\".\0"));
            return rt::nothing();
        };
    }
    rt::scoped!(ParameterList, parameters = ParameterList::new());
    NameVector::push_back_move_7(
        &raw mut parameters.names,
        make_node_identifier_string(
            &mut rt::scoped(string::new_copy(vector::<string, allocator<string>>::index_mut(
                &raw mut parameter_names,
                0,
            )))
            .0,
        ),
    );
    vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::push_back_move_7(
        &raw mut parameters.types,
        make_node_identifier::<BasicTypeExpression>(
            &mut rt::scoped(vector::<string, allocator<string>>::new()).0,
            make_node_identifier_str(c"JSAny".as_ptr()),
            &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new()).0,
        ) as *mut TypeExpression,
    );
    NameVector::push_back_move_7(
        &raw mut parameters.names,
        make_node_identifier_string(
            &mut rt::scoped(string::new_copy(vector::<string, allocator<string>>::index_mut(
                &raw mut parameter_names,
                1,
            )))
            .0,
        ),
    );
    vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::push_back_move_7(
        &raw mut parameters.types,
        make_node_union_type_expression_basic_type_expression(
            make_node_identifier::<BasicTypeExpression>(
                &mut rt::scoped(vector::<string, allocator<string>>::new()).0,
                make_node_identifier_str(c"JSMessageObject".as_ptr()),
                &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new()).0,
            ),
            make_node_identifier::<BasicTypeExpression>(
                &mut rt::scoped(vector::<string, allocator<string>>::new()).0,
                make_node_identifier_str(c"TheHole".as_ptr()),
                &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new()).0,
            ),
        ) as *mut TypeExpression,
    );
    parameters.has_varargs = false;
    let result: *mut TryHandler = make_node::<
        HandlerKind,
        *mut Identifier,
        *mut ParameterList,
        *mut Statement,
        TryHandler,
        ParameterList,
        *mut Statement,
    >(
        HandlerKind::Catch,
        make_node_identifier_str(*CATCH_LABEL_NAME.p()),
        &mut rt::scoped(ParameterList::new_move(&raw mut parameters)).0,
        body,
    );
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut TryHandler, ParseResultHolder<*mut TryHandler>>(result)).0,
        )
    };
}

pub unsafe fn make_expression_with_source(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let e: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    *ret = {
        rt::temp!(t, ExpressionWithSource);
        rt::temp!(t_2, ParseResult);
        OptionalParseResult::from_v({
            *t_2.p() = ParseResult::new::<ExpressionWithSource>({
                let v = t.p();
                (*v).expression = e;
                MatchedInput::to_string(&raw mut (*v).source, ParseResultIterator::matched_input(child_results));
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn make_identifier(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let mut name = rt::room!(string);
    ParseResultIterator::next_as_2::<string>(&raw mut name, child_results);
    let _name = rt::guard(&raw mut name);
    let result: *mut Identifier = make_node_identifier_string(&mut rt::scoped(string::new_move(&raw mut name)).0);
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Identifier, ParseResultHolder<*mut Identifier>>(result)).0,
        )
    };
}

pub unsafe fn make_identifier_from_matched_input(
    ret: *mut OptionalParseResult,
    child_results: *mut ParseResultIterator,
) {
    *ret = {
        rt::temp!(t, string);
        rt::temp!(t_2, ParseResult);
        OptionalParseResult::from_v({
            *t_2.p() = ParseResult::new_2::<*mut Identifier, ParseResultHolder<*mut Identifier>>(
                make_node_identifier_string({
                    MatchedInput::to_string(t.p(), ParseResultIterator::matched_input(child_results));
                    t.live()
                }),
            );
            t_2.live()
        })
    };
}

pub unsafe fn make_right_shift_identifier(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let mut str_ = rt::room!(string);
    MatchedInput::to_string(&raw mut str_, ParseResultIterator::matched_input(child_results));
    let _str = rt::guard(&raw mut str_);
    for character in rt::values(string::begin_mut(&raw mut str_).__i, string::end_mut(&raw mut str_).__i) {
        if character as u8 != b'>' {
            {
                report_error::<*const [i8; 53], *const [i8; 53]>(rt::literal(
                    b"right-shift operators may not contain any whitespace\0",
                ));
                return rt::nothing();
            };
        }
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Identifier, ParseResultHolder<*mut Identifier>>(
                make_node_identifier_string(&mut rt::scoped(string::new_copy(&raw const str_)).0),
            ))
            .0,
        )
    };
}

pub unsafe fn make_namespace_qualification(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let global_namespace: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    let mut namespace_qualification = rt::room!(vector<string, allocator<string>>);
    ParseResultIterator::next_as_2::<vector<string, allocator<string>>>(
        &raw mut namespace_qualification,
        child_results,
    );
    let _namespace_qualification = rt::guard(&raw mut namespace_qualification);
    if global_namespace {
        vector::<string, allocator<string>>::insert_string(
            &raw mut namespace_qualification,
            __wrap_iter::<*const string>::from_ptr(vector::<string, allocator<string>>::begin_mut(
                &raw mut namespace_qualification,
            )),
            &mut rt::scoped(string::with_s(rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new::<vector<string, allocator<string>>>(
                &mut rt::scoped(vector::<string, allocator<string>>::new_move(&raw mut namespace_qualification)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_identifier_expression(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let mut namespace_qualification = rt::room!(vector<string, allocator<string>>);
    ParseResultIterator::next_as_2::<vector<string, allocator<string>>>(
        &raw mut namespace_qualification,
        child_results,
    );
    let _namespace_qualification = rt::guard(&raw mut namespace_qualification);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let mut generic_arguments = rt::room!(vector<*mut TypeExpression, allocator<*mut TypeExpression>>);
    ParseResultIterator::next_as_2::<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>(
        &raw mut generic_arguments,
        child_results,
    );
    let _generic_arguments = rt::guard(&raw mut generic_arguments);
    let result = make_node_identifier::<IdentifierExpression>(
        &mut rt::scoped(vector::<string, allocator<string>>::new_move(&raw mut namespace_qualification)).0,
        name,
        &mut rt::scoped(vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(
            &raw mut generic_arguments,
        ))
        .0,
    ) as *mut Expression;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolder<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_field_access_expression(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let object: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let field: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let result = make_node_field_access_expression(object, field) as *mut Expression;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolder<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_reference_field_access_expression(
    ret: *mut OptionalParseResult,
    child_results: *mut ParseResultIterator,
) {
    let object: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let field: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    // `a->b` is equivalent to `(*a).b`.
    let deref = make_node_dereference_expression(object) as *mut Expression;
    let result = make_node_field_access_expression(deref, field) as *mut Expression;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolder<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_element_access_expression(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let object: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let field: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let result = make_node_element_access_expression_expression(object, field) as *mut Expression;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolder<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_dereference_expression(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let reference: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let result = make_node_dereference_expression(reference) as *mut Expression;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolder<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_struct_expression(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let type_: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let mut initializers = rt::room!(vector<NameAndExpression, allocator<NameAndExpression>>);
    ParseResultIterator::next_as_2::<vector<NameAndExpression, allocator<NameAndExpression>>>(
        &raw mut initializers,
        child_results,
    );
    let _initializers = rt::guard(&raw mut initializers);
    let result = make_node_vector_2::<*mut TypeExpression, NameAndExpression, StructExpression>(
        type_,
        &mut rt::scoped(vector::<NameAndExpression, allocator<NameAndExpression>>::new_move(&raw mut initializers)).0,
    ) as *mut Expression;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolder<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_assignment_expression(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let location: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let mut op = rt::room!(OptionalStringBasicString);
    ParseResultIterator::next_as_optional::<string>(&raw mut op, child_results);
    let _op = rt::guard(&raw mut op);
    let value: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let result: *mut Expression = {
        rt::temp!(t, OptionalStringBasicString);
        make_node_ptr_2::<Expression, OptionalStringBasicString, *mut Expression, AssignmentExpression>(
            location,
            {
                OptionalStringBasicString::construct_move_optional_move(t.p(), &raw mut op);
                t.live()
            },
            value,
        ) as *mut Expression
    };
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolder<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_floating_point_literal_expression(
    ret: *mut OptionalParseResult,
    child_results: *mut ParseResultIterator,
) {
    let value: f64 = ParseResultIterator::next_as::<f64>(child_results);
    let result = make_node_floating_point_literal_expression(value) as *mut Expression;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolder<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_integer_literal_expression(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let value: IntegerLiteral = ParseResultIterator::next_as::<IntegerLiteral>(child_results);
    let result = make_node_integer_literal_expression(value) as *mut Expression;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolder<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_string_literal_expression(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let mut literal = rt::room!(string);
    ParseResultIterator::next_as_2::<string>(&raw mut literal, child_results);
    let _literal = rt::guard(&raw mut literal);
    let result =
        make_node_string_literal_expression(&mut rt::scoped(string::new_move(&raw mut literal)).0) as *mut Expression;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolder<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_increment_decrement_expression_postfix(
    ret: *mut OptionalParseResult,
    child_results: *mut ParseResultIterator,
) {
    let location: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let op: IncrementDecrementOperator = ParseResultIterator::next_as_3::<IncrementDecrementOperator>(child_results);
    let result =
        make_node_ptr::<Expression, IncrementDecrementOperator, bool, IncrementDecrementExpression>(location, op, true)
            as *mut Expression;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolder<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_increment_decrement_expression_prefix(
    ret: *mut OptionalParseResult,
    child_results: *mut ParseResultIterator,
) {
    let op: IncrementDecrementOperator = ParseResultIterator::next_as_3::<IncrementDecrementOperator>(child_results);
    let location: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let result = make_node_ptr::<Expression, IncrementDecrementOperator, bool, IncrementDecrementExpression>(
        location, op, false,
    ) as *mut Expression;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolder<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_logical_or_expression(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let left: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let right: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let result = make_node_logical_or_expression(left, right) as *mut Expression;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolder<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_logical_and_expression(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let left: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let right: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let result = make_node_logical_and_expression(left, right) as *mut Expression;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolder<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_conditional_expression(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let condition: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let if_true: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let if_false: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let result = make_node_ptr::<Expression, *mut Expression, *mut Expression, ConditionalExpression>(
        condition, if_true, if_false,
    ) as *mut Expression;
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolder<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_label_and_types(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    if !is_upper_camel_case(string::to_string_view(&raw const (*name).value)) {
        naming_convention_error(
            &rt::scoped(string::with_s(c"Label".as_ptr(), rt::zeroed!(allocator<i8>))).0,
            name,
            &rt::scoped(string::with_s(c"UpperCamelCase".as_ptr(), rt::zeroed!(allocator<i8>))).0,
        );
    }
    let mut types = rt::room!(vector<*mut TypeExpression, allocator<*mut TypeExpression>>);
    ParseResultIterator::next_as_2::<vector<*mut TypeExpression, allocator<*mut TypeExpression>>>(
        &raw mut types,
        child_results,
    );
    let _types = rt::guard(&raw mut types);
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new::<LabelAndTypes>(
                &mut rt::scoped(LabelAndTypes {
                    name,
                    types: vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new_move(&raw mut types),
                })
                .0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_name_and_type(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let type_: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<NameAndTypeExpression, ParseResultHolder<NameAndTypeExpression>>(
                NameAndTypeExpression { name, type_ },
            ))
            .0,
        )
    };
}

pub unsafe fn make_enum_entry(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, SetStringString);
        rt::temp!(t_3, [string; 1]);
        rt::temp!(t_2, SetStringString);
        AnnotationSet::construct(
            annotations,
            child_results,
            {
                SetStringString::construct(t.p());
                t.live()
            },
            {
                SetStringString::construct_with_il_string(
                    t_2.p(),
                    initializer_list::<string>::of({
                        *t_3.p() = [string::with_s(*ANNOTATION_SAME_ENUM_VALUE_AS.p(), rt::zeroed!(allocator<i8>))];
                        t_3.live()
                    }),
                    rt::zeroed!(less<string>),
                );
                t_2.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let _conditions = rt::scoped(vector::<ConditionalAnnotation, allocator<ConditionalAnnotation>>::new());
    let mut alias_entry = rt::room!(OptionalStringBasicString);
    AnnotationSet::get_string_param(
        &raw mut alias_entry,
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_SAME_ENUM_VALUE_AS.p(), rt::zeroed!(allocator<i8>))).0,
    );
    let _alias_entry = rt::guard(&raw mut alias_entry);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let type_: optional<*mut TypeExpression> =
        ParseResultIterator::next_as::<optional<*mut TypeExpression>>(child_results);
    *ret = {
        rt::temp!(t, EnumEntry);
        rt::temp!(t_2, ParseResult);
        OptionalParseResult::from_v({
            *t_2.p() = ParseResult::new_3::<EnumEntry>({
                let v = t.p();
                (*v).name = name;
                (*v).type_ = type_;
                OptionalStringBasicString::construct_copy(&raw mut (*v).alias_entry, &raw const alias_entry);
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn make_name_and_expression(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let expression: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<NameAndExpression, ParseResultHolder<NameAndExpression>>(
                NameAndExpression { name, expression },
            ))
            .0,
        )
    };
}

pub unsafe fn make_name_and_expression_from_expression(
    ret: *mut OptionalParseResult,
    child_results: *mut ParseResultIterator,
) {
    let expression: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let id: *mut IdentifierExpression = IdentifierExpression::dynamic_cast(expression as *mut AstNode);
    if !id.is_null() {
        if !vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::empty(&raw const (*id).generic_arguments)
            || !vector::<string, allocator<string>>::empty(&raw const (*id).namespace_qualification)
        {
            {
                report_error::<*const [i8; 50], *const [i8; 50]>(rt::literal(
                    b"expected a plain identifier without qualification\0",
                ));
                return rt::nothing();
            };
        }
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new_2::<NameAndExpression, ParseResultHolder<NameAndExpression>>(
                    NameAndExpression { name: (*id).name, expression: id as *mut Expression },
                ))
                .0,
            )
        };
        return;
    }
    {
        report_error::<*const [i8; 41], *const [i8; 41]>(rt::literal(b"Constructor parameters need to be named.\0"));
        return rt::nothing();
    }
}

pub unsafe fn make_annotation(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    *ret = {
        rt::temp!(t, Annotation);
        rt::temp!(t_2, ParseResult);
        OptionalParseResult::from_v({
            *t_2.p() = ParseResult::new_3::<Annotation>({
                let v = t.p();
                (*v).name = ParseResultIterator::next_as::<*mut Identifier>(child_results);
                ParseResultIterator::next_as_optional::<AnnotationParameter>(&raw mut (*v).param, child_results);
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn make_class_field(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, [string; 5]);
        rt::temp!(t_3, SetStringString);
        rt::temp!(t_4, [string; 2]);
        rt::temp!(t_2, SetStringString);
        AnnotationSet::construct(
            annotations,
            child_results,
            {
                SetStringString::construct_with_il_string(
                    t_3.p(),
                    initializer_list::<string>::of({
                        *t.p() = [
                            string::with_s(*ANNOTATION_CPP_RELAXED_STORE.p(), rt::zeroed!(allocator<i8>)),
                            string::with_s(*ANNOTATION_CPP_RELAXED_LOAD.p(), rt::zeroed!(allocator<i8>)),
                            string::with_s(*ANNOTATION_CPP_RELEASE_STORE.p(), rt::zeroed!(allocator<i8>)),
                            string::with_s(*ANNOTATION_CPP_ACQUIRE_LOAD.p(), rt::zeroed!(allocator<i8>)),
                            string::with_s(*ANNOTATION_CUSTOM_WEAK_MARKING.p(), rt::zeroed!(allocator<i8>)),
                        ];
                        t.live()
                    }),
                    rt::zeroed!(less<string>),
                );
                t_3.live()
            },
            {
                SetStringString::construct_with_il_string(
                    t_2.p(),
                    initializer_list::<string>::of({
                        *t_4.p() = [
                            string::with_s(*ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>)),
                            string::with_s(*ANNOTATION_IFNOT.p(), rt::zeroed!(allocator<i8>)),
                        ];
                        t_4.live()
                    }),
                    rt::zeroed!(less<string>),
                );
                t_2.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let mut synchronization = FieldSynchronization::None;
    if AnnotationSet::contains(
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_CPP_RELEASE_STORE.p(), rt::zeroed!(allocator<i8>))).0,
    ) {
        synchronization = FieldSynchronization::AcquireRelease;
    } else if AnnotationSet::contains(
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_CPP_RELAXED_STORE.p(), rt::zeroed!(allocator<i8>))).0,
    ) {
        synchronization = FieldSynchronization::Relaxed;
    }
    let mut read_synchronization = FieldSynchronization::None;
    if AnnotationSet::contains(
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_CPP_ACQUIRE_LOAD.p(), rt::zeroed!(allocator<i8>))).0,
    ) {
        read_synchronization = FieldSynchronization::AcquireRelease;
    } else if AnnotationSet::contains(
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_CPP_RELAXED_LOAD.p(), rt::zeroed!(allocator<i8>))).0,
    ) {
        read_synchronization = FieldSynchronization::Relaxed;
    }
    if read_synchronization != synchronization {
        {
            rt::temp!(t, MessageBuilder);
            error::<*const [i8; 65], *const [i8; 65]>(
                t.p(),
                rt::literal(b"Incompatible read/write synchronization annotations for a field.\0"),
            );
            t.live();
        }
    }
    rt::scoped!(vector<ConditionalAnnotation, allocator<ConditionalAnnotation>>, conditions = vector::<ConditionalAnnotation, allocator<ConditionalAnnotation>>::new());
    let mut if_condition = rt::room!(OptionalStringBasicString);
    AnnotationSet::get_string_param(
        &raw mut if_condition,
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>))).0,
    );
    let _if_condition = rt::guard(&raw mut if_condition);
    let mut ifnot_condition = rt::room!(OptionalStringBasicString);
    AnnotationSet::get_string_param(
        &raw mut ifnot_condition,
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_IFNOT.p(), rt::zeroed!(allocator<i8>))).0,
    );
    let _ifnot_condition = rt::guard(&raw mut ifnot_condition);
    if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(
        &raw const if_condition.base.base.base.base.base,
    ) {
        vector::<ConditionalAnnotation, allocator<ConditionalAnnotation>>::push_back_move_8(
            &raw mut conditions,
            &mut rt::scoped(ConditionalAnnotation {
                condition: string::new_copy(OptionalStringBasicString::deref_mut(&raw mut if_condition)),
                type_: ConditionalAnnotationType::Positive,
            })
            .0,
        );
    }
    if __optional_storage_base::<string, __optional_destruct_base<string>>::has_value(
        &raw const ifnot_condition.base.base.base.base.base,
    ) {
        vector::<ConditionalAnnotation, allocator<ConditionalAnnotation>>::push_back_move_8(
            &raw mut conditions,
            &mut rt::scoped(ConditionalAnnotation {
                condition: string::new_copy(OptionalStringBasicString::deref_mut(&raw mut ifnot_condition)),
                type_: ConditionalAnnotationType::Negative,
            })
            .0,
        );
    }
    let mut custom_weak_marking: bool = AnnotationSet::contains(
        annotations,
        &rt::scoped(string::with_s(*ANNOTATION_CUSTOM_WEAK_MARKING.p(), rt::zeroed!(allocator<i8>))).0,
    );
    let deprecated_weak: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    if deprecated_weak {
        {
            rt::temp!(t, MessageBuilder);
            error::<*const [i8; 182], *const [i8; 182]>(t.p(), rt::literal(b"The keyword 'weak' is deprecated. For a field that can contain a normal weak pointer, use type Weak<T>. For a field that should be marked in some custom way, use @customWeakMarking.\0"));
            t.live();
        }
        custom_weak_marking = true;
    }
    let const_qualified: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let optional: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    let mut index: optional<*mut Expression> = ParseResultIterator::next_as::<optional<*mut Expression>>(child_results);
    if optional && !index.to_bool() {
        {
            rt::temp!(t, MessageBuilder);
            error::<*const [i8; 122], *const [i8; 122]>(t.p(), rt::literal(b"Fields using optional specifier must also provide an expression indicating the condition for whether the field is present\0"));
            t.live();
        }
    }
    let mut index_info: optional<ClassFieldIndexInfo> = optional::<ClassFieldIndexInfo>::new();
    if index.to_bool() {
        if optional {
            // Internally, an optional field is just an indexed field where the count
            // is zero or one.
            optional::<*mut Expression>::assign_v_ptr::<ConditionalExpression>(
                &raw mut index,
                make_node_ptr::<Expression, *mut Expression, *mut Expression, ConditionalExpression>(
                    *optional::<*mut Expression>::deref_mut(&raw mut index),
                    rt::ok!(make_call_identifier(
                        make_node_identifier_str(c"FromConstexpr".as_ptr()),
                        &rt::scoped(
                            vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::from_initializer_list_ptr(
                                initializer_list::of(&[make_node_identifier::<BasicTypeExpression>(
                                    &mut rt::scoped(vector::<string, allocator<string>>::new()).0,
                                    make_node_identifier_str(c"intptr".as_ptr()),
                                    &mut rt::scoped(
                                        vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new()
                                    )
                                    .0
                                ) as *mut TypeExpression])
                            )
                        )
                        .0,
                        &rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                make_node_integer_literal_expression(IntegerLiteral::new::<i32>(1)) as *mut Expression
                            ])
                        ))
                        .0,
                        &rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0
                    )),
                    rt::ok!(make_call_identifier(
                        make_node_identifier_str(c"FromConstexpr".as_ptr()),
                        &rt::scoped(
                            vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::from_initializer_list_ptr(
                                initializer_list::of(&[make_node_identifier::<BasicTypeExpression>(
                                    &mut rt::scoped(vector::<string, allocator<string>>::new()).0,
                                    make_node_identifier_str(c"intptr".as_ptr()),
                                    &mut rt::scoped(
                                        vector::<*mut TypeExpression, allocator<*mut TypeExpression>>::new()
                                    )
                                    .0
                                ) as *mut TypeExpression])
                            )
                        )
                        .0,
                        &rt::scoped(vector::<*mut Expression, allocator<*mut Expression>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                make_node_integer_literal_expression(IntegerLiteral::new::<i32>(0)) as *mut Expression
                            ])
                        ))
                        .0,
                        &rt::scoped(vector::<*mut Statement, allocator<*mut Statement>>::new()).0
                    )),
                ),
            );
        }
        optional::<ClassFieldIndexInfo>::assign_v_class_field_index_info(
            &raw mut index_info,
            ClassFieldIndexInfo { expr: *optional::<*mut Expression>::deref_mut(&raw mut index), optional },
        );
    }
    let type_: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new::<ClassFieldExpression>(
                &mut rt::scoped(ClassFieldExpression {
                    name_and_type: NameAndTypeExpression { name, type_ },
                    index: index_info,
                    conditions: vector::<ConditionalAnnotation, allocator<ConditionalAnnotation>>::new_move(
                        &raw mut conditions,
                    ),
                    custom_weak_marking,
                    const_qualified,
                    synchronization,
                })
                .0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_struct_field(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let const_qualified: bool = ParseResultIterator::next_as_3::<bool>(child_results);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let type_: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<StructFieldExpression, ParseResultHolder<StructFieldExpression>>(
                StructFieldExpression { name_and_type: NameAndTypeExpression { name, type_ }, const_qualified },
            ))
            .0,
        )
    };
}

pub unsafe fn make_bit_field_declaration(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let type_: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let num_bits: i32 = ParseResultIterator::next_as_3::<i32>(child_results);
    let offset: optional<i32> = ParseResultIterator::next_as_3::<optional<i32>>(child_results);
    *ret = {
        OptionalParseResult::from_v(
            &mut rt::scoped(ParseResult::new_2::<BitFieldDeclaration, ParseResultHolder<BitFieldDeclaration>>(
                BitFieldDeclaration { name_and_type: NameAndTypeExpression { name, type_ }, num_bits, offset },
            ))
            .0,
        )
    };
}

pub unsafe fn extract_assignment_operator(ret: *mut OptionalParseResult, child_results: *mut ParseResultIterator) {
    let op: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    rt::scoped!(
        OptionalStringBasicString,
        result = OptionalStringBasicString::from_v(
            &mut rt::scoped(string::with_first_i8::<__wrap_iter<*mut i8>, ()>(
                string::begin_mut(&raw mut (*op).value),
                string::end_mut(&raw mut (*op).value).sub(1),
                rt::zeroed!(allocator<i8>)
            ))
            .0
        )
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueGrammar {
    pub base: Grammar,
    /// Result: Expression*
    pub expression: *mut Symbol,
    /// Result: std::string
    pub identifier: Symbol,
    /// Result: Identifier*
    pub name: Symbol,
    /// Result: Identifier*
    pub annotation_name: Symbol,
    /// Result: std::string
    pub intrinsic_name: Symbol,
    /// Result: std::string
    pub string_literal: Symbol,
    /// Result: std::string
    pub external_string: Symbol,
    /// Result: IntegerLiteral
    pub integer_literal: Symbol,
    /// Result: double
    pub floating_point_literal: Symbol,
    /// Result: int32_t
    pub int32_literal: Symbol,
    /// Result: AnnotationParameter
    pub annotation_parameter: Symbol,
    /// Result: AnnotationParameter
    pub annotation_parameters: Symbol,
    /// Result: Annotation
    pub annotation: Symbol,
    /// Result: std::vector<Annotation>
    pub annotations: *mut Symbol,
    /// Result: std::vector<std::string>
    pub namespace_qualification: Symbol,
    /// Result: TypeList
    pub type_list: *mut Symbol,
    /// Result: TypeExpression*
    pub simple_type: Symbol,
    /// Result: TypeExpression*
    pub type_: Symbol,
    /// Result: GenericParameter
    pub generic_parameter: Symbol,
    /// Result: GenericParameters
    pub generic_parameters: Symbol,
    /// Result: TypeList
    pub generic_specialization_type_list: Symbol,
    /// Result: std::optional<GenericParameters>
    pub optional_generic_parameters: *mut Symbol,
    pub implicit_parameter_list: Symbol,
    pub optional_implicit_parameter_list: *mut Symbol,
    /// Result: ParameterList
    pub type_list_maybe_var_args: Symbol,
    /// Result: LabelAndTypes
    pub label_parameter: Symbol,
    /// Result: TypeExpression*
    pub return_type: Symbol,
    /// Result: LabelAndTypesVector
    pub optional_label_list: *mut Symbol,
    /// Result: std::vector<Statement*>
    pub optional_otherwise: *mut Symbol,
    /// Result: NameAndTypeExpression
    pub name_and_type: Symbol,
    /// Result: std::optional<Expression*>
    pub optional_array_specifier: *mut Symbol,
    /// Result: ClassFieldExpression
    pub class_field: Symbol,
    /// Result: StructFieldExpression
    pub struct_field: Symbol,
    /// Result: BitFieldDeclaration
    pub bit_field_declaration: Symbol,
    /// Result: ParameterList
    pub parameter_list_no_vararg: Symbol,
    /// Result: ParameterList
    pub parameter_list_allow_vararg: Symbol,
    /// Result: IncrementDecrementOperator
    pub increment_decrement_operator: Symbol,
    /// Result: Expression*
    pub identifier_expression: Symbol,
    /// Result: std::vector<Expression*>
    pub argument_list: Symbol,
    /// Result: Expression*
    pub call_expression: Symbol,
    /// Result: Expression*
    pub call_method_expression: Symbol,
    /// Result: NameAndExpression
    pub named_expression: Symbol,
    /// Result: std::vector<NameAndExpression>
    pub initializer_list: Symbol,
    /// Result: Expression*
    pub intrinsic_call_expression: Symbol,
    /// Result: Expression*
    pub new_expression: Symbol,
    /// Result: Expression*
    pub primary_expression: Symbol,
    /// Result: Expression*
    pub unary_expression: Symbol,
    /// Result: Expression*
    pub multiplicative_expression: *mut Symbol,
    /// Result: Expression*
    pub additive_expression: *mut Symbol,
    /// Result: Identifier*
    pub shift_operator: Symbol,
    /// Result: Expression*
    pub shift_expression: *mut Symbol,
    /// Do not allow expressions like a < b > c because this is never
    /// useful and ambiguous with template parameters.
    /// Result: Expression*
    pub relational_expression: Symbol,
    /// Result: Expression*
    pub equality_expression: *mut Symbol,
    /// Result: Expression*
    pub bitwise_expression: *mut Symbol,
    /// Result: Expression*
    pub logical_and_expression: Symbol,
    /// Result: Expression*
    pub logical_or_expression: Symbol,
    /// Result: Expression*
    pub conditional_expression: Symbol,
    /// Result: std::optional<std::string>
    pub assignment_operator: Symbol,
    /// Result: Expression*
    pub assignment_expression: Symbol,
    /// Result: Statement*
    pub block: Symbol,
    /// Result: TryHandler*
    pub try_handler: Symbol,
    /// Result: ExpressionWithSource
    pub expression_with_source: Symbol,
    pub optional_type_specifier: *mut Symbol,
    /// Result: EnumEntry
    pub enum_entry: Symbol,
    /// Result: Statement*
    pub var_declaration: Symbol,
    /// Result: Statement*
    pub var_declaration_with_initialization: Symbol,
    /// Result: Statement*
    pub atomar_statement: Symbol,
    /// Result: Statement*
    pub statement: Symbol,
    /// Result: TypeswitchCase
    pub typeswitch_case: Symbol,
    /// Result: std::optional<Statement*>
    pub optional_body: Symbol,
    /// Result: Declaration*
    pub method: Symbol,
    /// Result: std::optional<ClassBody*>
    pub optional_class_body: Symbol,
    /// Result: std::vector<Declaration*>
    pub declaration: Symbol,
    /// Result: std::vector<Declaration*>
    pub declaration_list: Symbol,
    pub file: Symbol,
}

impl TorqueGrammar {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        Symbol::destroy(&raw mut (*this).file);
        Symbol::destroy(&raw mut (*this).declaration_list);
        Symbol::destroy(&raw mut (*this).declaration);
        Symbol::destroy(&raw mut (*this).optional_class_body);
        Symbol::destroy(&raw mut (*this).method);
        Symbol::destroy(&raw mut (*this).optional_body);
        Symbol::destroy(&raw mut (*this).typeswitch_case);
        Symbol::destroy(&raw mut (*this).statement);
        Symbol::destroy(&raw mut (*this).atomar_statement);
        Symbol::destroy(&raw mut (*this).var_declaration_with_initialization);
        Symbol::destroy(&raw mut (*this).var_declaration);
        Symbol::destroy(&raw mut (*this).enum_entry);
        Symbol::destroy(&raw mut (*this).expression_with_source);
        Symbol::destroy(&raw mut (*this).try_handler);
        Symbol::destroy(&raw mut (*this).block);
        Symbol::destroy(&raw mut (*this).assignment_expression);
        Symbol::destroy(&raw mut (*this).assignment_operator);
        Symbol::destroy(&raw mut (*this).conditional_expression);
        Symbol::destroy(&raw mut (*this).logical_or_expression);
        Symbol::destroy(&raw mut (*this).logical_and_expression);
        Symbol::destroy(&raw mut (*this).relational_expression);
        Symbol::destroy(&raw mut (*this).shift_operator);
        Symbol::destroy(&raw mut (*this).unary_expression);
        Symbol::destroy(&raw mut (*this).primary_expression);
        Symbol::destroy(&raw mut (*this).new_expression);
        Symbol::destroy(&raw mut (*this).intrinsic_call_expression);
        Symbol::destroy(&raw mut (*this).initializer_list);
        Symbol::destroy(&raw mut (*this).named_expression);
        Symbol::destroy(&raw mut (*this).call_method_expression);
        Symbol::destroy(&raw mut (*this).call_expression);
        Symbol::destroy(&raw mut (*this).argument_list);
        Symbol::destroy(&raw mut (*this).identifier_expression);
        Symbol::destroy(&raw mut (*this).increment_decrement_operator);
        Symbol::destroy(&raw mut (*this).parameter_list_allow_vararg);
        Symbol::destroy(&raw mut (*this).parameter_list_no_vararg);
        Symbol::destroy(&raw mut (*this).bit_field_declaration);
        Symbol::destroy(&raw mut (*this).struct_field);
        Symbol::destroy(&raw mut (*this).class_field);
        Symbol::destroy(&raw mut (*this).name_and_type);
        Symbol::destroy(&raw mut (*this).return_type);
        Symbol::destroy(&raw mut (*this).label_parameter);
        Symbol::destroy(&raw mut (*this).type_list_maybe_var_args);
        Symbol::destroy(&raw mut (*this).implicit_parameter_list);
        Symbol::destroy(&raw mut (*this).generic_specialization_type_list);
        Symbol::destroy(&raw mut (*this).generic_parameters);
        Symbol::destroy(&raw mut (*this).generic_parameter);
        Symbol::destroy(&raw mut (*this).type_);
        Symbol::destroy(&raw mut (*this).simple_type);
        Symbol::destroy(&raw mut (*this).namespace_qualification);
        Symbol::destroy(&raw mut (*this).annotation);
        Symbol::destroy(&raw mut (*this).annotation_parameters);
        Symbol::destroy(&raw mut (*this).annotation_parameter);
        Symbol::destroy(&raw mut (*this).int32_literal);
        Symbol::destroy(&raw mut (*this).floating_point_literal);
        Symbol::destroy(&raw mut (*this).integer_literal);
        Symbol::destroy(&raw mut (*this).external_string);
        Symbol::destroy(&raw mut (*this).string_literal);
        Symbol::destroy(&raw mut (*this).intrinsic_name);
        Symbol::destroy(&raw mut (*this).annotation_name);
        Symbol::destroy(&raw mut (*this).name);
        Symbol::destroy(&raw mut (*this).identifier);
        Grammar::destroy(this as *mut Grammar);
    }

    #[inline]
    pub unsafe fn match_whitespace(pos: *mut *const i8) -> bool {
        loop {
            if Grammar::match_char(Some(isspace), pos) {
                continue;
            }
            if Grammar::match_string(c"//".as_ptr(), pos) {
                while Grammar::match_char_2(MatchWhitespaceClosure::to_fn(&MatchWhitespaceClosure { _empty: 0 }), pos) {
                }
                continue;
            }
            if Grammar::match_string(c"/*".as_ptr(), pos) {
                while !Grammar::match_string(c"*/".as_ptr(), pos) {
                    *pos = (*pos).add(1);
                }
                continue;
            }
            return true;
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MatchWhitespaceClosure {
    pub _empty: u8,
}

impl MatchWhitespaceClosure {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { Self::call(std::ptr::null::<Self>(), c) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { c as u8 != b'\n' }
}

impl TorqueGrammar {
    #[inline]
    pub unsafe fn match_identifier(pos: *mut *const i8) -> bool {
        let mut current = *pos;
        Grammar::match_string(c"_".as_ptr(), &raw mut current);
        if !Grammar::match_char(Some(isalpha), &raw mut current) {
            return false;
        }
        while Grammar::match_char(Some(isalnum), &raw mut current)
            || Grammar::match_string(c"_".as_ptr(), &raw mut current)
        {}
        *pos = current;
        true
    }

    #[inline]
    pub unsafe fn match_annotation(pos: *mut *const i8) -> bool {
        let mut current = *pos;
        if !Grammar::match_string(c"@".as_ptr(), &raw mut current) {
            return false;
        }
        if !Self::match_identifier(&raw mut current) {
            return false;
        }
        *pos = current;
        true
    }

    #[inline]
    pub unsafe fn match_intrinsic_name(pos: *mut *const i8) -> bool {
        let mut current = *pos;
        if !Grammar::match_string(c"%".as_ptr(), &raw mut current) {
            return false;
        }
        if !Self::match_identifier(&raw mut current) {
            return false;
        }
        *pos = current;
        true
    }

    #[inline]
    pub unsafe fn match_string_literal(pos: *mut *const i8) -> bool {
        let mut current = *pos;
        if Grammar::match_string(c"\"".as_ptr(), &raw mut current) {
            while (Grammar::match_string(c"\\".as_ptr(), &raw mut current) && Grammar::match_any_char(&raw mut current))
                || Grammar::match_char_2(
                    TorqueGrammarMatchStringLiteralClosure::to_fn(&TorqueGrammarMatchStringLiteralClosure {
                        _empty: 0,
                    }),
                    &raw mut current,
                )
            {}
            if Grammar::match_string(c"\"".as_ptr(), &raw mut current) {
                *pos = current;
                return true;
            }
        }
        current = *pos;
        if Grammar::match_string(c"'".as_ptr(), &raw mut current) {
            while (Grammar::match_string(c"\\".as_ptr(), &raw mut current) && Grammar::match_any_char(&raw mut current))
                || Grammar::match_char_2(
                    TorqueGrammarMatchStringLiteralClosure_2::to_fn(&TorqueGrammarMatchStringLiteralClosure_2 {
                        _empty: 0,
                    }),
                    &raw mut current,
                )
            {}
            if Grammar::match_string(c"'".as_ptr(), &raw mut current) {
                *pos = current;
                return true;
            }
        }
        false
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueGrammarMatchStringLiteralClosure {
    pub _empty: u8,
}

impl TorqueGrammarMatchStringLiteralClosure {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { Self::call(std::ptr::null::<Self>(), c) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { c as u8 != b'"' && c as u8 != b'\n' }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TorqueGrammarMatchStringLiteralClosure_2 {
    pub _empty: u8,
}

impl TorqueGrammarMatchStringLiteralClosure_2 {
    #[inline]
    pub unsafe fn __invoke(c: i8) -> bool { Self::call(std::ptr::null::<Self>(), c) }

    #[inline]
    pub unsafe fn to_fn(this: *const Self) -> Option<unsafe fn(i8) -> bool> { Some(Self::__invoke) }

    #[inline]
    pub unsafe fn call(this: *const Self, c: i8) -> bool { c != 39 && c as u8 != b'\n' }
}

impl TorqueGrammar {
    #[inline]
    pub unsafe fn match_hex_literal(pos: *mut *const i8) -> bool {
        let mut current = *pos;
        Grammar::match_string(c"-".as_ptr(), &raw mut current);
        if Grammar::match_string(c"0x".as_ptr(), &raw mut current)
            && Grammar::match_char(Some(isxdigit), &raw mut current)
        {
            while Grammar::match_char(Some(isxdigit), &raw mut current) {}
            *pos = current;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_integer_literal(pos: *mut *const i8) -> bool {
        let mut current = *pos;
        let mut found_digit = false;
        Grammar::match_string(c"-".as_ptr(), &raw mut current);
        while Grammar::match_char(Some(isdigit), &raw mut current) {
            found_digit = true;
        }
        if found_digit {
            *pos = current;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn match_floating_point_literal(pos: *mut *const i8) -> bool {
        let mut current = *pos;
        let mut found_digit = false;
        Grammar::match_string(c"-".as_ptr(), &raw mut current);
        while Grammar::match_char(Some(isdigit), &raw mut current) {
            found_digit = true;
        }
        if !Grammar::match_string(c".".as_ptr(), &raw mut current) {
            return false;
        }
        while Grammar::match_char(Some(isdigit), &raw mut current) {
            found_digit = true;
        }
        if !found_digit {
            return false;
        }
        *pos = current;
        if (Grammar::match_string(c"e".as_ptr(), &raw mut current)
            || Grammar::match_string(c"E".as_ptr(), &raw mut current))
            && (Grammar::match_string(c"+".as_ptr(), &raw mut current)
                || Grammar::match_string(c"-".as_ptr(), &raw mut current)
                || true)
            && Grammar::match_char(Some(isdigit), &raw mut current)
        {
            while Grammar::match_char(Some(isdigit), &raw mut current) {}
            *pos = current;
            return true;
        }
        true
    }

    #[inline]
    pub unsafe fn make_extended_vector_if_annotation_bit_field_declaration_no_first(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>, l = vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::new());
        {
            rt::temp!(t, vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>);
            vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::assign_move_move_2(&raw mut l, {
                ParseResultIterator::next_as_2::<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>(
                    t.p(),
                    child_results,
                );
                t.live()
            });
        }
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let mut x: BitFieldDeclaration = ParseResultIterator::next_as::<BitFieldDeclaration>(child_results);
        if enabled {
            vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::push_back_move_9(&raw mut l, &raw mut x);
        }
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>(
                    &mut rt::scoped(vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::new_move(
                        &raw mut l,
                    ))
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_if_annotation_bit_field_declaration_first(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>, l = vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::new());
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let mut x: BitFieldDeclaration = ParseResultIterator::next_as::<BitFieldDeclaration>(child_results);
        if enabled {
            vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::push_back_move_9(&raw mut l, &raw mut x);
        }
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<BitFieldDeclaration, allocator<BitFieldDeclaration>>>(
                    &mut rt::scoped(vector::<BitFieldDeclaration, allocator<BitFieldDeclaration>>::new_move(
                        &raw mut l,
                    ))
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_if_annotation_declaration_no_first(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(
            vector<*mut Declaration, allocator<*mut Declaration>>,
            l = vector::<*mut Declaration, allocator<*mut Declaration>>::new()
        );
        {
            rt::temp!(t, vector<*mut Declaration, allocator<*mut Declaration>>);
            vector::<*mut Declaration, allocator<*mut Declaration>>::assign_move_move_2(&raw mut l, {
                ParseResultIterator::next_as_2::<vector<*mut Declaration, allocator<*mut Declaration>>>(
                    t.p(),
                    child_results,
                );
                t.live()
            });
        }
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let x: *mut Declaration = ParseResultIterator::next_as::<*mut Declaration>(child_results);
        if enabled {
            vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_move_7(&raw mut l, x);
        }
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
    pub unsafe fn make_extended_vector_if_annotation_declaration_first(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(
            vector<*mut Declaration, allocator<*mut Declaration>>,
            l = vector::<*mut Declaration, allocator<*mut Declaration>>::new()
        );
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let x: *mut Declaration = ParseResultIterator::next_as::<*mut Declaration>(child_results);
        if enabled {
            vector::<*mut Declaration, allocator<*mut Declaration>>::push_back_move_7(&raw mut l, x);
        }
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
    pub unsafe fn make_extended_vector_if_annotation_enum_entry_no_first(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(vector<EnumEntry, allocator<EnumEntry>>, l = vector::<EnumEntry, allocator<EnumEntry>>::new());
        {
            rt::temp!(t, vector<EnumEntry, allocator<EnumEntry>>);
            vector::<EnumEntry, allocator<EnumEntry>>::assign_move_vector(&raw mut l, {
                ParseResultIterator::next_as_2::<vector<EnumEntry, allocator<EnumEntry>>>(t.p(), child_results);
                t.live()
            });
        }
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let mut x = rt::room!(EnumEntry);
        ParseResultIterator::next_as_4::<EnumEntry>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        if enabled {
            vector::<EnumEntry, allocator<EnumEntry>>::push_back_move_10(&raw mut l, &raw mut x);
        }
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<EnumEntry, allocator<EnumEntry>>>(
                    &mut rt::scoped(vector::<EnumEntry, allocator<EnumEntry>>::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_if_annotation_enum_entry_first(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(vector<EnumEntry, allocator<EnumEntry>>, l = vector::<EnumEntry, allocator<EnumEntry>>::new());
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let mut x = rt::room!(EnumEntry);
        ParseResultIterator::next_as_4::<EnumEntry>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        if enabled {
            vector::<EnumEntry, allocator<EnumEntry>>::push_back_move_10(&raw mut l, &raw mut x);
        }
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<EnumEntry, allocator<EnumEntry>>>(
                    &mut rt::scoped(vector::<EnumEntry, allocator<EnumEntry>>::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_if_annotation_statement_no_first(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            l = vector::<*mut Statement, allocator<*mut Statement>>::new()
        );
        {
            rt::temp!(t, vector<*mut Statement, allocator<*mut Statement>>);
            vector::<*mut Statement, allocator<*mut Statement>>::assign_move_move_2(&raw mut l, {
                ParseResultIterator::next_as_2::<vector<*mut Statement, allocator<*mut Statement>>>(
                    t.p(),
                    child_results,
                );
                t.live()
            });
        }
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let x: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
        if enabled {
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move_7(&raw mut l, x);
        }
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
    pub unsafe fn make_extended_vector_if_annotation_statement_first(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(
            vector<*mut Statement, allocator<*mut Statement>>,
            l = vector::<*mut Statement, allocator<*mut Statement>>::new()
        );
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let x: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
        if enabled {
            vector::<*mut Statement, allocator<*mut Statement>>::push_back_move_7(&raw mut l, x);
        }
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
    pub unsafe fn make_extended_vector_if_annotation_struct_field_expression_no_first(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(vector<StructFieldExpression, allocator<StructFieldExpression>>, l = vector::<StructFieldExpression, allocator<StructFieldExpression>>::new());
        {
            rt::temp!(t, vector<StructFieldExpression, allocator<StructFieldExpression>>);
            vector::<StructFieldExpression, allocator<StructFieldExpression>>::assign_move_move_2(&raw mut l, {
                ParseResultIterator::next_as_2::<vector<StructFieldExpression, allocator<StructFieldExpression>>>(
                    t.p(),
                    child_results,
                );
                t.live()
            });
        }
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let mut x: StructFieldExpression = ParseResultIterator::next_as::<StructFieldExpression>(child_results);
        if enabled {
            vector::<StructFieldExpression, allocator<StructFieldExpression>>::push_back_move_9(&raw mut l, &raw mut x);
        }
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<StructFieldExpression, allocator<StructFieldExpression>>>(
                    &mut rt::scoped(vector::<StructFieldExpression, allocator<StructFieldExpression>>::new_move(
                        &raw mut l,
                    ))
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_if_annotation_struct_field_expression_first(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(vector<StructFieldExpression, allocator<StructFieldExpression>>, l = vector::<StructFieldExpression, allocator<StructFieldExpression>>::new());
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let mut x: StructFieldExpression = ParseResultIterator::next_as::<StructFieldExpression>(child_results);
        if enabled {
            vector::<StructFieldExpression, allocator<StructFieldExpression>>::push_back_move_9(&raw mut l, &raw mut x);
        }
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<StructFieldExpression, allocator<StructFieldExpression>>>(
                    &mut rt::scoped(vector::<StructFieldExpression, allocator<StructFieldExpression>>::new_move(
                        &raw mut l,
                    ))
                    .0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_if_annotation_typeswitch_case_no_first(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(vector<TypeswitchCase, allocator<TypeswitchCase>>, l = vector::<TypeswitchCase, allocator<TypeswitchCase>>::new());
        {
            rt::temp!(t, vector<TypeswitchCase, allocator<TypeswitchCase>>);
            vector::<TypeswitchCase, allocator<TypeswitchCase>>::assign_move_move_2(&raw mut l, {
                ParseResultIterator::next_as_2::<vector<TypeswitchCase, allocator<TypeswitchCase>>>(
                    t.p(),
                    child_results,
                );
                t.live()
            });
        }
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let mut x: TypeswitchCase = ParseResultIterator::next_as::<TypeswitchCase>(child_results);
        if enabled {
            vector::<TypeswitchCase, allocator<TypeswitchCase>>::push_back_move_9(&raw mut l, &raw mut x);
        }
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<TypeswitchCase, allocator<TypeswitchCase>>>(
                    &mut rt::scoped(vector::<TypeswitchCase, allocator<TypeswitchCase>>::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_if_annotation_typeswitch_case_first(
        ret: *mut OptionalParseResult,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(vector<TypeswitchCase, allocator<TypeswitchCase>>, l = vector::<TypeswitchCase, allocator<TypeswitchCase>>::new());
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let mut x: TypeswitchCase = ParseResultIterator::next_as::<TypeswitchCase>(child_results);
        if enabled {
            vector::<TypeswitchCase, allocator<TypeswitchCase>>::push_back_move_9(&raw mut l, &raw mut x);
        }
        *ret = {
            OptionalParseResult::from_v(
                &mut rt::scoped(ParseResult::new::<vector<TypeswitchCase, allocator<TypeswitchCase>>>(
                    &mut rt::scoped(vector::<TypeswitchCase, allocator<TypeswitchCase>>::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn nonempty_list_allow_if_annotation_bit_field_declaration(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Grammar::new_symbol(this as *mut Grammar, initializer_list::<Rule>::new());
        {
            rt::temp!(t, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_2 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_3, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_4 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule>::of({
                    *t_6.p() = [
                        Rule::new(
                            {
                                *t.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::of(&[(*this).annotations, element]),
                                );
                                t.live()
                            },
                            Some(Self::make_extended_vector_if_annotation_bit_field_declaration_first),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_2 = [
                                                list,
                                                (*this).annotations,
                                                *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                element,
                                            ];
                                            &raw const t_2
                                        }),
                                    );
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_bit_field_declaration_no_first),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_4 = [list, (*this).annotations, element];
                                            &raw const t_4
                                        }),
                                    );
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_bit_field_declaration_no_first),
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
    pub unsafe fn nonempty_list_allow_if_annotation_declaration(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Grammar::new_symbol(this as *mut Grammar, initializer_list::<Rule>::new());
        {
            rt::temp!(t, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_2 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_3, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_4 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule>::of({
                    *t_6.p() = [
                        Rule::new(
                            {
                                *t.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::of(&[(*this).annotations, element]),
                                );
                                t.live()
                            },
                            Some(Self::make_extended_vector_if_annotation_declaration_first),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_2 = [
                                                list,
                                                (*this).annotations,
                                                *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                element,
                                            ];
                                            &raw const t_2
                                        }),
                                    );
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_declaration_no_first),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_4 = [list, (*this).annotations, element];
                                            &raw const t_4
                                        }),
                                    );
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_declaration_no_first),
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
    pub unsafe fn nonempty_list_allow_if_annotation_enum_entry(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Grammar::new_symbol(this as *mut Grammar, initializer_list::<Rule>::new());
        {
            rt::temp!(t, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_2 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_3, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_4 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule>::of({
                    *t_6.p() = [
                        Rule::new(
                            {
                                *t.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::of(&[(*this).annotations, element]),
                                );
                                t.live()
                            },
                            Some(Self::make_extended_vector_if_annotation_enum_entry_first),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_2 = [
                                                list,
                                                (*this).annotations,
                                                *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                element,
                                            ];
                                            &raw const t_2
                                        }),
                                    );
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_enum_entry_no_first),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_4 = [list, (*this).annotations, element];
                                            &raw const t_4
                                        }),
                                    );
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_enum_entry_no_first),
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
    pub unsafe fn nonempty_list_allow_if_annotation_statement(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Grammar::new_symbol(this as *mut Grammar, initializer_list::<Rule>::new());
        {
            rt::temp!(t, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_2 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_3, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_4 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule>::of({
                    *t_6.p() = [
                        Rule::new(
                            {
                                *t.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::of(&[(*this).annotations, element]),
                                );
                                t.live()
                            },
                            Some(Self::make_extended_vector_if_annotation_statement_first),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_2 = [
                                                list,
                                                (*this).annotations,
                                                *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                element,
                                            ];
                                            &raw const t_2
                                        }),
                                    );
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_statement_no_first),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_4 = [list, (*this).annotations, element];
                                            &raw const t_4
                                        }),
                                    );
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_statement_no_first),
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
    pub unsafe fn nonempty_list_allow_if_annotation_struct_field_expression(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Grammar::new_symbol(this as *mut Grammar, initializer_list::<Rule>::new());
        {
            rt::temp!(t, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_2 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_3, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_4 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule>::of({
                    *t_6.p() = [
                        Rule::new(
                            {
                                *t.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::of(&[(*this).annotations, element]),
                                );
                                t.live()
                            },
                            Some(Self::make_extended_vector_if_annotation_struct_field_expression_first),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_2 = [
                                                list,
                                                (*this).annotations,
                                                *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                element,
                                            ];
                                            &raw const t_2
                                        }),
                                    );
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_struct_field_expression_no_first),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_4 = [list, (*this).annotations, element];
                                            &raw const t_4
                                        }),
                                    );
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_struct_field_expression_no_first),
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
    pub unsafe fn nonempty_list_allow_if_annotation_typeswitch_case(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Grammar::new_symbol(this as *mut Grammar, initializer_list::<Rule>::new());
        {
            rt::temp!(t, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_2 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_3, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_4 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::assign(
                list,
                initializer_list::<Rule>::of({
                    *t_6.p() = [
                        Rule::new(
                            {
                                *t.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::of(&[(*this).annotations, element]),
                                );
                                t.live()
                            },
                            Some(Self::make_extended_vector_if_annotation_typeswitch_case_first),
                        ),
                        if separator.to_bool() {
                            Rule::new(
                                {
                                    *t_3.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_2 = [
                                                list,
                                                (*this).annotations,
                                                *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                element,
                                            ];
                                            &raw const t_2
                                        }),
                                    );
                                    t_3.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_typeswitch_case_no_first),
                            )
                        } else {
                            Rule::new(
                                {
                                    *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                        initializer_list::<*mut Symbol>::of({
                                            t_4 = [list, (*this).annotations, element];
                                            &raw const t_4
                                        }),
                                    );
                                    t_5.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_typeswitch_case_no_first),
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
    pub unsafe fn list_allow_if_annotation<T: Copy>(
        this: *mut Self,
        element: *mut Symbol,
        separator: optional<*mut Symbol>,
    ) -> *mut Symbol
    where
        Grammar: TryOrDefault<vector<T, allocator<T>>>,
        Self: NonemptyListAllowIfAnnotation<T>,
    {
        <Grammar as TryOrDefault<vector<T, allocator<T>>>>::try_or_default(
            this as *mut Grammar,
            <Self as NonemptyListAllowIfAnnotation<T>>::nonempty_list_allow_if_annotation(this, element, separator),
        )
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        Grammar::construct(this as *mut Grammar, &raw mut (*this).file);

        (*this).expression = &raw mut (*this).assignment_expression;
        Symbol::construct(
            &raw mut (*this).identifier,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::<*mut Symbol>::of(&[Grammar::pattern(
                                this as *mut Grammar,
                                Some(Self::match_identifier),
                            )]),
                        ))
                        .0,
                        Some(Grammar::yield_matched_input),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::<*mut Symbol>::of(&[Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"runtime".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            )]),
                        ))
                        .0,
                        Some(Grammar::yield_matched_input),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::<*mut Symbol>::of(&[Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"type".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            )]),
                        ))
                        .0,
                        Some(Grammar::yield_matched_input),
                    ),
                ])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).name,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[&raw mut (*this).identifier]),
                    ))
                    .0,
                    Some(make_identifier),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).annotation_name,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::<*mut Symbol>::of(&[Grammar::pattern(
                            this as *mut Grammar,
                            Some(Self::match_annotation),
                        )]),
                    ))
                    .0,
                    Some(make_identifier_from_matched_input),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).intrinsic_name,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::<*mut Symbol>::of(&[Grammar::pattern(
                            this as *mut Grammar,
                            Some(Self::match_intrinsic_name),
                        )]),
                    ))
                    .0,
                    Some(make_identifier_from_matched_input),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).string_literal,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::<*mut Symbol>::of(&[Grammar::pattern(
                            this as *mut Grammar,
                            Some(Self::match_string_literal),
                        )]),
                    ))
                    .0,
                    Some(Grammar::yield_matched_input),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).external_string,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[&raw mut (*this).string_literal]),
                    ))
                    .0,
                    Some(string_literal_unquote_action),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).integer_literal,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::<*mut Symbol>::of(&[Grammar::pattern(
                                this as *mut Grammar,
                                Some(Self::match_integer_literal),
                            )]),
                        ))
                        .0,
                        Some(yield_integer_literal),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::<*mut Symbol>::of(&[Grammar::pattern(
                                this as *mut Grammar,
                                Some(Self::match_hex_literal),
                            )]),
                        ))
                        .0,
                        Some(yield_integer_literal),
                    ),
                ])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).floating_point_literal,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::<*mut Symbol>::of(&[Grammar::pattern(
                            this as *mut Grammar,
                            Some(Self::match_floating_point_literal),
                        )]),
                    ))
                    .0,
                    Some(yield_double),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).int32_literal,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::<*mut Symbol>::of(&[Grammar::pattern(
                                this as *mut Grammar,
                                Some(Self::match_integer_literal),
                            )]),
                        ))
                        .0,
                        Some(yield_int32),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::<*mut Symbol>::of(&[Grammar::pattern(
                                this as *mut Grammar,
                                Some(Self::match_hex_literal),
                            )]),
                        ))
                        .0,
                        Some(yield_int32),
                    ),
                ])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).annotation_parameter,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[&raw mut (*this).identifier]),
                        ))
                        .0,
                        Some(make_string_annotation_parameter),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[&raw mut (*this).int32_literal]),
                        ))
                        .0,
                        Some(make_int_annotation_parameter),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[&raw mut (*this).external_string]),
                        ))
                        .0,
                        Some(make_string_annotation_parameter),
                    ),
                ])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).annotation_parameters,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"(".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            &raw mut (*this).annotation_parameter,
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c")".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                        ]),
                    ))
                    .0,
                    Some(default_action),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).annotation,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            &raw mut (*this).annotation_name,
                            Grammar::optional::<OptionalAnnotationParameter, AnnotationParameter>(
                                this as *mut Grammar,
                                &raw mut (*this).annotation_parameters,
                            ),
                        ]),
                    ))
                    .0,
                    Some(make_annotation),
                )])
                .0,
            ),
        );

        (*this).annotations = Grammar::list::<Annotation>(
            this as *mut Grammar,
            &raw mut (*this).annotation,
            optional::<*mut Symbol>::new_2(),
        );
        Symbol::construct(
            &raw mut (*this).namespace_qualification,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::<*mut Symbol>::of(&[
                            Grammar::check_if(
                                this as *mut Grammar,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"::".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                            ),
                            Grammar::list::<string>(
                                this as *mut Grammar,
                                Grammar::sequence(
                                    this as *mut Grammar,
                                    &mut rt::scoped(
                                        vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                            initializer_list::of(&[
                                                &raw mut (*this).identifier,
                                                Grammar::token(
                                                    this as *mut Grammar,
                                                    &rt::scoped(string::with_s(
                                                        c"::".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    ))
                                                    .0,
                                                ),
                                            ]),
                                        ),
                                    )
                                    .0,
                                ),
                                optional::<*mut Symbol>::new_2(),
                            ),
                        ]),
                    ))
                    .0,
                    Some(make_namespace_qualification),
                )])
                .0,
            ),
        );

        (*this).type_list = {
            Grammar::list::<*mut TypeExpression>(
                this as *mut Grammar,
                &raw mut (*this).type_,
                optional::<*mut Symbol>::from_v(Grammar::token(
                    this as *mut Grammar,
                    &rt::scoped(string::with_s(c",".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                )),
            )
        };
        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            let mut t_3 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_4, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_5, string);
            let mut t_6 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_7, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_8, string);
            rt::temp!(t_9, string);
            rt::temp!(t_10, string);
            rt::temp!(t_11, string);
            let mut t_12 = rt::room!([*mut Symbol; 6]);
            rt::temp!(t_13, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_14, string);
            rt::temp!(t_15, string);
            let mut t_16 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_17, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_18, [Rule; 4]);
            Symbol::construct(
                &raw mut (*this).simple_type,
                initializer_list::<Rule>::of({
                    {
                        let a = t_18.p() as *mut Rule;
                        *a = Rule::new(
                            {
                                *t_4.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_3 = [
                                            Grammar::token(this as *mut Grammar, {
                                                *t.p() = string::with_s(c"(".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t.live()
                                            }),
                                            &raw mut (*this).type_,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_2.p() = string::with_s(c")".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_2.live()
                                            }),
                                        ];
                                        &raw const t_3
                                    }),
                                );
                                t_4.live()
                            },
                            Some(default_action),
                        );

                        *a.add(1) = Rule::new(
                            {
                                *t_7.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_6 = [
                                            &raw mut (*this).namespace_qualification,
                                            Grammar::check_if(
                                                this as *mut Grammar,
                                                Grammar::token(this as *mut Grammar, {
                                                    *t_5.p() = string::with_s(
                                                        c"constexpr".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_5.live()
                                                }),
                                            ),
                                            &raw mut (*this).identifier,
                                            Grammar::try_or_default_type_expression_vector(
                                                this as *mut Grammar,
                                                &raw mut (*this).generic_specialization_type_list,
                                            ),
                                        ];
                                        &raw const t_6
                                    }),
                                );
                                t_7.live()
                            },
                            Some(make_basic_type_expression),
                        );

                        *a.add(2) = Rule::new(
                            {
                                *t_13.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_12 = [
                                            Grammar::token(this as *mut Grammar, {
                                                *t_8.p() =
                                                    string::with_s(c"builtin".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_8.live()
                                            }),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_9.p() = string::with_s(c"(".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_9.live()
                                            }),
                                            (*this).type_list,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_10.p() = string::with_s(c")".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_10.live()
                                            }),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_11.p() = string::with_s(c"=>".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_11.live()
                                            }),
                                            &raw mut (*this).simple_type,
                                        ];
                                        &raw const t_12
                                    }),
                                );
                                t_13.live()
                            },
                            Some(make_function_type_expression),
                        );

                        *a.add(3) = Rule::new(
                            {
                                *t_17.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_16 = [
                                            Grammar::check_if(
                                                this as *mut Grammar,
                                                Grammar::token(this as *mut Grammar, {
                                                    *t_14.p() =
                                                        string::with_s(c"const".as_ptr(), rt::zeroed!(allocator<i8>));
                                                    t_14.live()
                                                }),
                                            ),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_15.p() = string::with_s(c"&".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_15.live()
                                            }),
                                            &raw mut (*this).simple_type,
                                        ];
                                        &raw const t_16
                                    }),
                                );
                                t_17.live()
                            },
                            Some(make_reference_type_expression),
                        );
                    }
                    t_18.live()
                }),
            );
        }

        Symbol::construct(
            &raw mut (*this).type_,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[&raw mut (*this).simple_type]),
                        ))
                        .0,
                        Some(default_action),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                &raw mut (*this).type_,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"|".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                &raw mut (*this).simple_type,
                            ]),
                        ))
                        .0,
                        Some(make_union_type_expression),
                    ),
                ])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).generic_parameter,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            &raw mut (*this).name,
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c":".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"type".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            Grammar::optional::<optional<*mut TypeExpression>, *mut TypeExpression>(
                                this as *mut Grammar,
                                Grammar::sequence(
                                    this as *mut Grammar,
                                    &mut rt::scoped(
                                        vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                            initializer_list::of(&[
                                                Grammar::token(
                                                    this as *mut Grammar,
                                                    &rt::scoped(string::with_s(
                                                        c"extends".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    ))
                                                    .0,
                                                ),
                                                &raw mut (*this).type_,
                                            ]),
                                        ),
                                    )
                                    .0,
                                ),
                            ),
                        ]),
                    ))
                    .0,
                    Some(make_generic_parameter),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).generic_parameters,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::<*mut Symbol>::of(&[
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"<".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            Grammar::list::<GenericParameter>(
                                this as *mut Grammar,
                                &raw mut (*this).generic_parameter,
                                optional::<*mut Symbol>::from_v(Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c",".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                )),
                            ),
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c">".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                        ]),
                    ))
                    .0,
                    Some(default_action),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).generic_specialization_type_list,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"<".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            (*this).type_list,
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c">".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                        ]),
                    ))
                    .0,
                    Some(default_action),
                )])
                .0,
            ),
        );

        (*this).optional_generic_parameters = Grammar::optional::<
            OptionalTypeExpression,
            vector<*mut TypeExpression, allocator<*mut TypeExpression>>,
        >(this as *mut Grammar, &raw mut (*this).generic_parameters);
        Symbol::construct(
            &raw mut (*this).implicit_parameter_list,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::<*mut Symbol>::of(&[
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"(".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            Self::one_of(
                                this,
                                &rt::scoped(
                                    vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(
                                        initializer_list::<string>::of(
                                            &rt::scoped([
                                                string::with_s(c"implicit".as_ptr(), rt::zeroed!(allocator<i8>)),
                                                string::with_s(c"js-implicit".as_ptr(), rt::zeroed!(allocator<i8>)),
                                            ])
                                            .0,
                                        ),
                                    ),
                                )
                                .0,
                            ),
                            Grammar::list::<NameAndTypeExpression>(
                                this as *mut Grammar,
                                &raw mut (*this).name_and_type,
                                optional::<*mut Symbol>::from_v(Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c",".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                )),
                            ),
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c")".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                        ]),
                    ))
                    .0,
                    Some(make_implicit_parameter_list),
                )])
                .0,
            ),
        );

        (*this).optional_implicit_parameter_list = Grammar::optional::<OptionalImplicitParameters, ImplicitParameters>(
            this as *mut Grammar,
            &raw mut (*this).implicit_parameter_list,
        );
        Symbol::construct(
            &raw mut (*this).type_list_maybe_var_args,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                (*this).optional_implicit_parameter_list,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"(".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                Grammar::list::<*mut TypeExpression>(
                                    this as *mut Grammar,
                                    Grammar::sequence(
                                        this as *mut Grammar,
                                        &mut rt::scoped(
                                            vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                                initializer_list::of(&[
                                                    &raw mut (*this).type_,
                                                    Grammar::token(
                                                        this as *mut Grammar,
                                                        &rt::scoped(string::with_s(
                                                            c",".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        ))
                                                        .0,
                                                    ),
                                                ]),
                                            ),
                                        )
                                        .0,
                                    ),
                                    optional::<*mut Symbol>::new_2(),
                                ),
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"...".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c")".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                            ]),
                        ))
                        .0,
                        Some(make_parameter_list_has_varargs_no_has_explicit_parameter_names),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                (*this).optional_implicit_parameter_list,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"(".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                (*this).type_list,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c")".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                            ]),
                        ))
                        .0,
                        Some(make_parameter_list_no_has_varargs_no_has_explicit_parameter_names),
                    ),
                ])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).label_parameter,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            &raw mut (*this).name,
                            Grammar::try_or_default_type_expression_vector(
                                this as *mut Grammar,
                                Grammar::sequence(
                                    this as *mut Grammar,
                                    &mut rt::scoped(
                                        vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                            initializer_list::of(&[
                                                Grammar::token(
                                                    this as *mut Grammar,
                                                    &rt::scoped(string::with_s(
                                                        c"(".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    ))
                                                    .0,
                                                ),
                                                (*this).type_list,
                                                Grammar::token(
                                                    this as *mut Grammar,
                                                    &rt::scoped(string::with_s(
                                                        c")".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    ))
                                                    .0,
                                                ),
                                            ]),
                                        ),
                                    )
                                    .0,
                                ),
                            ),
                        ]),
                    ))
                    .0,
                    Some(make_label_and_types),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).return_type,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c":".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                &raw mut (*this).type_,
                            ]),
                        ))
                        .0,
                        Some(default_action),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(deprecated_make_void_type),
                    ),
                ])
                .0,
            ),
        );

        (*this).optional_label_list = {
            Grammar::try_or_default_label_and_types_vector(
                this as *mut Grammar,
                Grammar::sequence(
                    this as *mut Grammar,
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::<*mut Symbol>::of(&[
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"labels".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            Grammar::nonempty_list_label_and_types(
                                this as *mut Grammar,
                                &raw mut (*this).label_parameter,
                                optional::<*mut Symbol>::from_v(Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c",".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                )),
                            ),
                        ]),
                    ))
                    .0,
                ),
            )
        };
        (*this).optional_otherwise = {
            Grammar::try_or_default_statement_vector(
                this as *mut Grammar,
                Grammar::sequence(
                    this as *mut Grammar,
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::<*mut Symbol>::of(&[
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"otherwise".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            Grammar::nonempty_list_statement(
                                this as *mut Grammar,
                                &raw mut (*this).atomar_statement,
                                optional::<*mut Symbol>::from_v(Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c",".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                )),
                            ),
                        ]),
                    ))
                    .0,
                ),
            )
        };
        Symbol::construct(
            &raw mut (*this).name_and_type,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            &raw mut (*this).name,
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c":".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            &raw mut (*this).type_,
                        ]),
                    ))
                    .0,
                    Some(make_name_and_type),
                )])
                .0,
            ),
        );

        (*this).optional_array_specifier = {
            Grammar::optional::<optional<*mut Expression>, *mut Expression>(
                this as *mut Grammar,
                Grammar::sequence(
                    this as *mut Grammar,
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"[".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            (*this).expression,
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"]".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                        ]),
                    ))
                    .0,
                ),
            )
        };
        Symbol::construct(
            &raw mut (*this).class_field,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            (*this).annotations,
                            Grammar::check_if(
                                this as *mut Grammar,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"weak".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                            ),
                            Grammar::check_if(
                                this as *mut Grammar,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"const".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                            ),
                            &raw mut (*this).name,
                            Grammar::check_if(
                                this as *mut Grammar,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"?".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                            ),
                            (*this).optional_array_specifier,
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c":".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            &raw mut (*this).type_,
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c";".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                        ]),
                    ))
                    .0,
                    Some(make_class_field),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).struct_field,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            Grammar::check_if(
                                this as *mut Grammar,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"const".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                            ),
                            &raw mut (*this).name,
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c":".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            &raw mut (*this).type_,
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c";".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                        ]),
                    ))
                    .0,
                    Some(make_struct_field),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).bit_field_declaration,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            &raw mut (*this).name,
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c":".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            &raw mut (*this).type_,
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c":".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            &raw mut (*this).int32_literal,
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"bit".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            Grammar::optional::<optional<i32>, i32>(
                                this as *mut Grammar,
                                Grammar::sequence(
                                    this as *mut Grammar,
                                    &mut rt::scoped(
                                        vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                            initializer_list::of(&[
                                                Grammar::token(
                                                    this as *mut Grammar,
                                                    &rt::scoped(string::with_s(
                                                        c"at".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    ))
                                                    .0,
                                                ),
                                                &raw mut (*this).int32_literal,
                                            ]),
                                        ),
                                    )
                                    .0,
                                ),
                            ),
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c";".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                        ]),
                    ))
                    .0,
                    Some(make_bit_field_declaration),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).parameter_list_no_vararg,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            (*this).optional_implicit_parameter_list,
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"(".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            Grammar::list::<NameAndTypeExpression>(
                                this as *mut Grammar,
                                &raw mut (*this).name_and_type,
                                optional::<*mut Symbol>::from_v(Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c",".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                )),
                            ),
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c")".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                        ]),
                    ))
                    .0,
                    Some(make_parameter_list_no_has_varargs_has_explicit_parameter_names),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).parameter_list_allow_vararg,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[&raw mut (*this).parameter_list_no_vararg]),
                        ))
                        .0,
                        Some(default_action),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                (*this).optional_implicit_parameter_list,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"(".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                Grammar::list::<NameAndTypeExpression>(
                                    this as *mut Grammar,
                                    Grammar::sequence(
                                        this as *mut Grammar,
                                        &mut rt::scoped(
                                            vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                                initializer_list::of(&[
                                                    &raw mut (*this).name_and_type,
                                                    Grammar::token(
                                                        this as *mut Grammar,
                                                        &rt::scoped(string::with_s(
                                                            c",".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        ))
                                                        .0,
                                                    ),
                                                ]),
                                            ),
                                        )
                                        .0,
                                    ),
                                    optional::<*mut Symbol>::new_2(),
                                ),
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"...".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                &raw mut (*this).identifier,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c")".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                            ]),
                        ))
                        .0,
                        Some(make_parameter_list_has_varargs_has_explicit_parameter_names),
                    ),
                ])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).increment_decrement_operator,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::<*mut Symbol>::of(&[Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"++".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            )]),
                        ))
                        .0,
                        Some(Grammar::yield_integral_constant_increment),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::<*mut Symbol>::of(&[Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"--".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            )]),
                        ))
                        .0,
                        Some(Grammar::yield_integral_constant_decrement),
                    ),
                ])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).identifier_expression,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            &raw mut (*this).namespace_qualification,
                            &raw mut (*this).name,
                            Grammar::try_or_default_type_expression_vector(
                                this as *mut Grammar,
                                &raw mut (*this).generic_specialization_type_list,
                            ),
                        ]),
                    ))
                    .0,
                    Some(make_identifier_expression),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).argument_list,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::<*mut Symbol>::of(&[
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"(".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            Grammar::list::<*mut Expression>(
                                this as *mut Grammar,
                                (*this).expression,
                                optional::<*mut Symbol>::from_v(Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c",".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                )),
                            ),
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c")".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                        ]),
                    ))
                    .0,
                    Some(default_action),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).call_expression,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            &raw mut (*this).identifier_expression,
                            &raw mut (*this).argument_list,
                            (*this).optional_otherwise,
                        ]),
                    ))
                    .0,
                    Some(make_call),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).call_method_expression,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            &raw mut (*this).primary_expression,
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c".".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            &raw mut (*this).name,
                            &raw mut (*this).argument_list,
                            (*this).optional_otherwise,
                        ]),
                    ))
                    .0,
                    Some(make_method_call),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).named_expression,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                &raw mut (*this).name,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c":".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                (*this).expression,
                            ]),
                        ))
                        .0,
                        Some(make_name_and_expression),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[(*this).expression]),
                        ))
                        .0,
                        Some(make_name_and_expression_from_expression),
                    ),
                ])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).initializer_list,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::<*mut Symbol>::of(&[
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"{".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            Grammar::list::<NameAndExpression>(
                                this as *mut Grammar,
                                &raw mut (*this).named_expression,
                                optional::<*mut Symbol>::from_v(Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c",".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                )),
                            ),
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"}".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                        ]),
                    ))
                    .0,
                    Some(default_action),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).intrinsic_call_expression,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            &raw mut (*this).intrinsic_name,
                            Grammar::try_or_default_type_expression_vector(
                                this as *mut Grammar,
                                &raw mut (*this).generic_specialization_type_list,
                            ),
                            &raw mut (*this).argument_list,
                        ]),
                    ))
                    .0,
                    Some(make_intrinsic_call_expression),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).new_expression,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"new".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            Grammar::check_if(
                                this as *mut Grammar,
                                Grammar::sequence(
                                    this as *mut Grammar,
                                    &mut rt::scoped(
                                        vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                            initializer_list::<*mut Symbol>::of(&[
                                                Grammar::token(
                                                    this as *mut Grammar,
                                                    &rt::scoped(string::with_s(
                                                        c"(".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    ))
                                                    .0,
                                                ),
                                                Grammar::token(
                                                    this as *mut Grammar,
                                                    &rt::scoped(string::with_s(
                                                        c"ClearPadding".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    ))
                                                    .0,
                                                ),
                                                Grammar::token(
                                                    this as *mut Grammar,
                                                    &rt::scoped(string::with_s(
                                                        c")".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    ))
                                                    .0,
                                                ),
                                            ]),
                                        ),
                                    )
                                    .0,
                                ),
                            ),
                            &raw mut (*this).simple_type,
                            &raw mut (*this).initializer_list,
                        ]),
                    ))
                    .0,
                    Some(make_new_expression),
                )])
                .0,
            ),
        );

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_3 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_5 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_6, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_7 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_8, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_9, string);
            let mut t_10 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_11, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_12, string);
            let mut t_13 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_14, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_15, string);
            rt::temp!(t_16, string);
            let mut t_17 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_18, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_19 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_21, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_22 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_23, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_24 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_25, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_26 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_27, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_28 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_29, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_30, string);
            rt::temp!(t_31, string);
            let mut t_32 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_33, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_20, [Rule; 13]);
            Symbol::construct(
                &raw mut (*this).primary_expression,
                initializer_list::<Rule>::of({
                    {
                        let a = t_20.p() as *mut Rule;
                        *a = Rule::new(
                            {
                                *t_2.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t = [&raw mut (*this).call_expression];
                                        &raw const t
                                    }),
                                );
                                t_2.live()
                            },
                            Some(default_action),
                        );

                        *a.add(1) = Rule::new(
                            {
                                *t_4.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_3 = [&raw mut (*this).call_method_expression];
                                        &raw const t_3
                                    }),
                                );
                                t_4.live()
                            },
                            Some(default_action),
                        );

                        *a.add(2) = Rule::new(
                            {
                                *t_6.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_5 = [&raw mut (*this).intrinsic_call_expression];
                                        &raw const t_5
                                    }),
                                );
                                t_6.live()
                            },
                            Some(default_action),
                        );

                        *a.add(3) = Rule::new(
                            {
                                *t_8.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_7 = [&raw mut (*this).identifier_expression];
                                        &raw const t_7
                                    }),
                                );
                                t_8.live()
                            },
                            Some(default_action),
                        );

                        *a.add(4) = Rule::new(
                            {
                                *t_11.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_10 = [
                                            &raw mut (*this).primary_expression,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_9.p() = string::with_s(c".".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_9.live()
                                            }),
                                            &raw mut (*this).name,
                                        ];
                                        &raw const t_10
                                    }),
                                );
                                t_11.live()
                            },
                            Some(make_field_access_expression),
                        );

                        *a.add(5) = Rule::new(
                            {
                                *t_14.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_13 = [
                                            &raw mut (*this).primary_expression,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_12.p() = string::with_s(c"->".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_12.live()
                                            }),
                                            &raw mut (*this).name,
                                        ];
                                        &raw const t_13
                                    }),
                                );
                                t_14.live()
                            },
                            Some(make_reference_field_access_expression),
                        );

                        *a.add(6) = Rule::new(
                            {
                                *t_18.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_17 = [
                                            &raw mut (*this).primary_expression,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_15.p() = string::with_s(c"[".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_15.live()
                                            }),
                                            (*this).expression,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_16.p() = string::with_s(c"]".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_16.live()
                                            }),
                                        ];
                                        &raw const t_17
                                    }),
                                );
                                t_18.live()
                            },
                            Some(make_element_access_expression),
                        );

                        *a.add(7) = Rule::new(
                            {
                                *t_21.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_19 = [&raw mut (*this).integer_literal];
                                        &raw const t_19
                                    }),
                                );
                                t_21.live()
                            },
                            Some(make_integer_literal_expression),
                        );

                        *a.add(8) = Rule::new(
                            {
                                *t_23.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_22 = [&raw mut (*this).floating_point_literal];
                                        &raw const t_22
                                    }),
                                );
                                t_23.live()
                            },
                            Some(make_floating_point_literal_expression),
                        );

                        *a.add(9) = Rule::new(
                            {
                                *t_25.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_24 = [&raw mut (*this).string_literal];
                                        &raw const t_24
                                    }),
                                );
                                t_25.live()
                            },
                            Some(make_string_literal_expression),
                        );

                        *a.add(10) = Rule::new(
                            {
                                *t_27.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_26 = [&raw mut (*this).simple_type, &raw mut (*this).initializer_list];
                                        &raw const t_26
                                    }),
                                );
                                t_27.live()
                            },
                            Some(make_struct_expression),
                        );

                        *a.add(11) = Rule::new(
                            {
                                *t_29.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_28 = [&raw mut (*this).new_expression];
                                        &raw const t_28
                                    }),
                                );
                                t_29.live()
                            },
                            Some(default_action),
                        );

                        *a.add(12) = Rule::new(
                            {
                                *t_33.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_32 = [
                                            Grammar::token(this as *mut Grammar, {
                                                *t_30.p() = string::with_s(c"(".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_30.live()
                                            }),
                                            (*this).expression,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_31.p() = string::with_s(c")".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_31.live()
                                            }),
                                        ];
                                        &raw const t_32
                                    }),
                                );
                                t_33.live()
                            },
                            Some(default_action),
                        );
                    }
                    t_20.live()
                }),
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_3, [string; 5]);
            rt::temp!(t_4, vector<string, allocator<string>>);
            let mut t_5 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_6, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_7, string);
            let mut t_8 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_9, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_10, string);
            let mut t_11 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_12, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_13 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_14, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_15 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_16, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_17, [Rule; 6]);
            Symbol::construct(
                &raw mut (*this).unary_expression,
                initializer_list::<Rule>::of({
                    {
                        let a = t_17.p() as *mut Rule;
                        *a = Rule::new(
                            {
                                *t_2.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t = [&raw mut (*this).primary_expression];
                                        &raw const t
                                    }),
                                );
                                t_2.live()
                            },
                            Some(default_action),
                        );

                        *a.add(1) = Rule::new(
                            {
                                *t_6.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_5 = [
                                            Self::one_of(this, {
                                                *t_4.p() = vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(initializer_list::<string>::of({
                                        *t_3.p() = [string::with_s(c"+".as_ptr(), rt::zeroed!(allocator<i8>)), string::with_s(c"-".as_ptr(), rt::zeroed!(allocator<i8>)), string::with_s(c"!".as_ptr(), rt::zeroed!(allocator<i8>)), string::with_s(c"~".as_ptr(), rt::zeroed!(allocator<i8>)), string::with_s(c"&".as_ptr(), rt::zeroed!(allocator<i8>))];
                                        t_3.live()
                                    }));
                                                t_4.live()
                                            }),
                                            &raw mut (*this).unary_expression,
                                        ];
                                        &raw const t_5
                                    }),
                                );
                                t_6.live()
                            },
                            Some(make_unary_operator),
                        );

                        *a.add(2) = Rule::new(
                            {
                                *t_9.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_8 = [
                                            Grammar::token(this as *mut Grammar, {
                                                *t_7.p() = string::with_s(c"*".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_7.live()
                                            }),
                                            &raw mut (*this).unary_expression,
                                        ];
                                        &raw const t_8
                                    }),
                                );
                                t_9.live()
                            },
                            Some(make_dereference_expression),
                        );

                        *a.add(3) = Rule::new(
                            {
                                *t_12.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_11 = [
                                            Grammar::token(this as *mut Grammar, {
                                                *t_10.p() = string::with_s(c"...".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_10.live()
                                            }),
                                            &raw mut (*this).unary_expression,
                                        ];
                                        &raw const t_11
                                    }),
                                );
                                t_12.live()
                            },
                            Some(make_spread_expression),
                        );

                        *a.add(4) = Rule::new(
                            {
                                *t_14.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_13 = [
                                            &raw mut (*this).increment_decrement_operator,
                                            &raw mut (*this).unary_expression,
                                        ];
                                        &raw const t_13
                                    }),
                                );
                                t_14.live()
                            },
                            Some(make_increment_decrement_expression_prefix),
                        );

                        *a.add(5) = Rule::new(
                            {
                                *t_16.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_15 = [
                                            &raw mut (*this).unary_expression,
                                            &raw mut (*this).increment_decrement_operator,
                                        ];
                                        &raw const t_15
                                    }),
                                );
                                t_16.live()
                            },
                            Some(make_increment_decrement_expression_postfix),
                        );
                    }
                    t_17.live()
                }),
            );
        }

        (*this).multiplicative_expression = {
            Self::binary_operator(
                this,
                &raw mut (*this).unary_expression,
                Self::one_of(
                    this,
                    &rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(
                        initializer_list::<string>::of(
                            &rt::scoped([
                                string::with_s(c"*".as_ptr(), rt::zeroed!(allocator<i8>)),
                                string::with_s(c"/".as_ptr(), rt::zeroed!(allocator<i8>)),
                                string::with_s(c"%".as_ptr(), rt::zeroed!(allocator<i8>)),
                            ])
                            .0,
                        ),
                    ))
                    .0,
                ),
            )
        };
        (*this).additive_expression = {
            Self::binary_operator(
                this,
                (*this).multiplicative_expression,
                Self::one_of(
                    this,
                    &rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(
                        initializer_list::<string>::of(
                            &rt::scoped([
                                string::with_s(c"+".as_ptr(), rt::zeroed!(allocator<i8>)),
                                string::with_s(c"-".as_ptr(), rt::zeroed!(allocator<i8>)),
                            ])
                            .0,
                        ),
                    ))
                    .0,
                ),
            )
        };
        Symbol::construct(
            &raw mut (*this).shift_operator,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::<*mut Symbol>::of(&[Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"<<".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            )]),
                        ))
                        .0,
                        Some(make_identifier_from_matched_input),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::<*mut Symbol>::of(&[
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c">".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c">".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                            ]),
                        ))
                        .0,
                        Some(make_right_shift_identifier),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::<*mut Symbol>::of(&[
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c">".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c">".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c">".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                            ]),
                        ))
                        .0,
                        Some(make_right_shift_identifier),
                    ),
                ])
                .0,
            ),
        );

        (*this).shift_expression =
            Self::binary_operator(this, (*this).additive_expression, &raw mut (*this).shift_operator);
        Symbol::construct(
            &raw mut (*this).relational_expression,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[(*this).shift_expression]),
                        ))
                        .0,
                        Some(default_action),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                (*this).shift_expression,
                                Self::one_of(
                                    this,
                                    &rt::scoped(
                                        vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(
                                            initializer_list::<string>::of(
                                                &rt::scoped([
                                                    string::with_s(c"<".as_ptr(), rt::zeroed!(allocator<i8>)),
                                                    string::with_s(c">".as_ptr(), rt::zeroed!(allocator<i8>)),
                                                    string::with_s(c"<=".as_ptr(), rt::zeroed!(allocator<i8>)),
                                                    string::with_s(c">=".as_ptr(), rt::zeroed!(allocator<i8>)),
                                                ])
                                                .0,
                                            ),
                                        ),
                                    )
                                    .0,
                                ),
                                (*this).shift_expression,
                            ]),
                        ))
                        .0,
                        Some(make_binary_operator),
                    ),
                ])
                .0,
            ),
        );

        (*this).equality_expression = {
            Self::binary_operator(
                this,
                &raw mut (*this).relational_expression,
                Self::one_of(
                    this,
                    &rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(
                        initializer_list::<string>::of(
                            &rt::scoped([
                                string::with_s(c"==".as_ptr(), rt::zeroed!(allocator<i8>)),
                                string::with_s(c"!=".as_ptr(), rt::zeroed!(allocator<i8>)),
                            ])
                            .0,
                        ),
                    ))
                    .0,
                ),
            )
        };
        (*this).bitwise_expression = {
            Self::binary_operator(
                this,
                (*this).equality_expression,
                Self::one_of(
                    this,
                    &rt::scoped(vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(
                        initializer_list::<string>::of(
                            &rt::scoped([
                                string::with_s(c"&".as_ptr(), rt::zeroed!(allocator<i8>)),
                                string::with_s(c"|".as_ptr(), rt::zeroed!(allocator<i8>)),
                            ])
                            .0,
                        ),
                    ))
                    .0,
                ),
            )
        };
        Symbol::construct(
            &raw mut (*this).logical_and_expression,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[(*this).bitwise_expression]),
                        ))
                        .0,
                        Some(default_action),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                &raw mut (*this).logical_and_expression,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"&&".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                (*this).bitwise_expression,
                            ]),
                        ))
                        .0,
                        Some(make_logical_and_expression),
                    ),
                ])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).logical_or_expression,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[&raw mut (*this).logical_and_expression]),
                        ))
                        .0,
                        Some(default_action),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                &raw mut (*this).logical_or_expression,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"||".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                &raw mut (*this).logical_and_expression,
                            ]),
                        ))
                        .0,
                        Some(make_logical_or_expression),
                    ),
                ])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).conditional_expression,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[&raw mut (*this).logical_or_expression]),
                        ))
                        .0,
                        Some(default_action),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                &raw mut (*this).logical_or_expression,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"?".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                (*this).expression,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c":".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                &raw mut (*this).conditional_expression,
                            ]),
                        ))
                        .0,
                        Some(make_conditional_expression),
                    ),
                ])
                .0,
            ),
        );

        {
            rt::temp!(t, string);
            rt::temp!(t_2, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_3, [string; 11]);
            rt::temp!(t_4, vector<string, allocator<string>>);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::construct(
                &raw mut (*this).assignment_operator,
                initializer_list::<Rule>::of({
                    *t_6.p() = [
                        Rule::new(
                            {
                                *t_2.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of(&[Grammar::token(this as *mut Grammar, {
                                        *t.p() = string::with_s(c"=".as_ptr(), rt::zeroed!(allocator<i8>));
                                        t.live()
                                    })]),
                                );
                                t_2.live()
                            },
                            Some(Grammar::yield_default_value_string_optional),
                        ),
                        Rule::new(
                            {
                                *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of(&[Self::one_of(this, {
                                        *t_4.p() = vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(initializer_list::<string>::of({
                                    {
                                        let a = t_3.p() as *mut string;
                                        *a = string::with_s(c"*=".as_ptr(), rt::zeroed!(allocator<i8>));
                                        
                                        *a.add(1) = string::with_s(c"/=".as_ptr(), rt::zeroed!(allocator<i8>));
                                        
                                        *a.add(2) = string::with_s(c"%=".as_ptr(), rt::zeroed!(allocator<i8>));
                                        
                                        *a.add(3) = string::with_s(c"+=".as_ptr(), rt::zeroed!(allocator<i8>));
                                        
                                        *a.add(4) = string::with_s(c"-=".as_ptr(), rt::zeroed!(allocator<i8>));
                                        
                                        *a.add(5) = string::with_s(c"<<=".as_ptr(), rt::zeroed!(allocator<i8>));
                                        
                                        *a.add(6) = string::with_s(c">>=".as_ptr(), rt::zeroed!(allocator<i8>));
                                        
                                        *a.add(7) = string::with_s(c">>>=".as_ptr(), rt::zeroed!(allocator<i8>));
                                        
                                        *a.add(8) = string::with_s(c"&=".as_ptr(), rt::zeroed!(allocator<i8>));
                                        
                                        *a.add(9) = string::with_s(c"^=".as_ptr(), rt::zeroed!(allocator<i8>));
                                        
                                        *a.add(10) = string::with_s(c"|=".as_ptr(), rt::zeroed!(allocator<i8>));
                                    }
                                    t_3.live()
                                }));
                                        t_4.live()
                                    })]),
                                );
                                t_5.live()
                            },
                            Some(extract_assignment_operator),
                        ),
                    ];
                    t_6.live()
                }),
            );
        }

        Symbol::construct(
            &raw mut (*this).assignment_expression,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[&raw mut (*this).conditional_expression]),
                        ))
                        .0,
                        Some(default_action),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                &raw mut (*this).conditional_expression,
                                &raw mut (*this).assignment_operator,
                                &raw mut (*this).assignment_expression,
                            ]),
                        ))
                        .0,
                        Some(make_assignment_expression),
                    ),
                ])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).block,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::<*mut Symbol>::of(&[
                            Grammar::check_if(
                                this as *mut Grammar,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"deferred".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                            ),
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"{".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            Self::list_allow_if_annotation::<*mut Statement>(
                                this,
                                &raw mut (*this).statement,
                                optional::<*mut Symbol>::new_2(),
                            ),
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"}".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                        ]),
                    ))
                    .0,
                    Some(make_block_statement),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).try_handler,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"label".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                &raw mut (*this).name,
                                Grammar::try_or_default_parameter_list(
                                    this as *mut Grammar,
                                    &raw mut (*this).parameter_list_no_vararg,
                                ),
                                &raw mut (*this).block,
                            ]),
                        ))
                        .0,
                        Some(make_label_block),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"catch".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"(".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                Grammar::list::<string>(
                                    this as *mut Grammar,
                                    &raw mut (*this).identifier,
                                    optional::<*mut Symbol>::from_v(Grammar::token(
                                        this as *mut Grammar,
                                        &rt::scoped(string::with_s(c",".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                    )),
                                ),
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c")".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                &raw mut (*this).block,
                            ]),
                        ))
                        .0,
                        Some(make_catch_block),
                    ),
                ])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).expression_with_source,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[(*this).expression]),
                    ))
                    .0,
                    Some(make_expression_with_source),
                )])
                .0,
            ),
        );

        (*this).optional_type_specifier = {
            Grammar::optional::<optional<*mut TypeExpression>, *mut TypeExpression>(
                this as *mut Grammar,
                Grammar::sequence(
                    this as *mut Grammar,
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c":".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            &raw mut (*this).type_,
                        ]),
                    ))
                    .0,
                ),
            )
        };
        Symbol::construct(
            &raw mut (*this).enum_entry,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            (*this).annotations,
                            &raw mut (*this).name,
                            (*this).optional_type_specifier,
                        ]),
                    ))
                    .0,
                    Some(make_enum_entry),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).var_declaration,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            Self::one_of(
                                this,
                                &rt::scoped(
                                    vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(
                                        initializer_list::<string>::of(
                                            &rt::scoped([
                                                string::with_s(c"let".as_ptr(), rt::zeroed!(allocator<i8>)),
                                                string::with_s(c"const".as_ptr(), rt::zeroed!(allocator<i8>)),
                                            ])
                                            .0,
                                        ),
                                    ),
                                )
                                .0,
                            ),
                            &raw mut (*this).name,
                            (*this).optional_type_specifier,
                        ]),
                    ))
                    .0,
                    Some(make_var_declaration_statement),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).var_declaration_with_initialization,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            Self::one_of(
                                this,
                                &rt::scoped(
                                    vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(
                                        initializer_list::<string>::of(
                                            &rt::scoped([
                                                string::with_s(c"let".as_ptr(), rt::zeroed!(allocator<i8>)),
                                                string::with_s(c"const".as_ptr(), rt::zeroed!(allocator<i8>)),
                                            ])
                                            .0,
                                        ),
                                    ),
                                )
                                .0,
                            ),
                            &raw mut (*this).name,
                            (*this).optional_type_specifier,
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"=".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            (*this).expression,
                        ]),
                    ))
                    .0,
                    Some(make_var_declaration_statement),
                )])
                .0,
            ),
        );

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_3, string);
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, string);
            let mut t_7 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_8, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_9, string);
            let mut t_10 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_11, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_12, string);
            let mut t_13 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_14, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_15, string);
            let mut t_16 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_17, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_18, [string; 2]);
            rt::temp!(t_19, vector<string, allocator<string>>);
            let mut t_20 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_21, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_22, [Rule; 7]);
            Symbol::construct(
                &raw mut (*this).atomar_statement,
                initializer_list::<Rule>::of({
                    {
                        let a = t_22.p() as *mut Rule;
                        *a = Rule::new(
                            {
                                *t_2.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t = [(*this).expression];
                                        &raw const t
                                    }),
                                );
                                t_2.live()
                            },
                            Some(make_expression_statement),
                        );

                        *a.add(1) = Rule::new(
                            {
                                *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_4 = [
                                            Grammar::token(this as *mut Grammar, {
                                                *t_3.p() =
                                                    string::with_s(c"return".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_3.live()
                                            }),
                                            Grammar::optional::<optional<*mut Expression>, *mut Expression>(
                                                this as *mut Grammar,
                                                (*this).expression,
                                            ),
                                        ];
                                        &raw const t_4
                                    }),
                                );
                                t_5.live()
                            },
                            Some(make_return_statement),
                        );

                        *a.add(2) = Rule::new(
                            {
                                *t_8.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_7 = [
                                            Grammar::token(this as *mut Grammar, {
                                                *t_6.p() = string::with_s(c"tail".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_6.live()
                                            }),
                                            &raw mut (*this).call_expression,
                                        ];
                                        &raw const t_7
                                    }),
                                );
                                t_8.live()
                            },
                            Some(make_tail_call_statement),
                        );

                        *a.add(3) = Rule::new(
                            {
                                *t_11.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_10 = [Grammar::token(this as *mut Grammar, {
                                            *t_9.p() = string::with_s(c"break".as_ptr(), rt::zeroed!(allocator<i8>));
                                            t_9.live()
                                        })];
                                        &raw const t_10
                                    }),
                                );
                                t_11.live()
                            },
                            Some(make_break_statement),
                        );

                        *a.add(4) = Rule::new(
                            {
                                *t_14.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_13 = [Grammar::token(this as *mut Grammar, {
                                            *t_12.p() =
                                                string::with_s(c"continue".as_ptr(), rt::zeroed!(allocator<i8>));
                                            t_12.live()
                                        })];
                                        &raw const t_13
                                    }),
                                );
                                t_14.live()
                            },
                            Some(make_continue_statement),
                        );

                        *a.add(5) = Rule::new(
                            {
                                *t_17.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_16 = [
                                            Grammar::token(this as *mut Grammar, {
                                                *t_15.p() =
                                                    string::with_s(c"goto".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_15.live()
                                            }),
                                            &raw mut (*this).name,
                                            Grammar::try_or_default_expression_vector(
                                                this as *mut Grammar,
                                                &raw mut (*this).argument_list,
                                            ),
                                        ];
                                        &raw const t_16
                                    }),
                                );
                                t_17.live()
                            },
                            Some(make_goto_statement),
                        );

                        *a.add(6) = Rule::new(
                            {
                                *t_21.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_20 = [Self::one_of(this, {
                                            *t_19.p() = vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(initializer_list::<string>::of({
                                        *t_18.p() = [string::with_s(c"debug".as_ptr(), rt::zeroed!(allocator<i8>)), string::with_s(c"unreachable".as_ptr(), rt::zeroed!(allocator<i8>))];
                                        t_18.live()
                                    }));
                                            t_19.live()
                                        })];
                                        &raw const t_20
                                    }),
                                );
                                t_21.live()
                            },
                            Some(make_debug_statement),
                        );
                    }
                    t_22.live()
                }),
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_3, string);
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_5, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_6, string);
            let mut t_7 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_8, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_9, string);
            let mut t_10 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_11, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_12, string);
            rt::temp!(t_13, string);
            rt::temp!(t_14, string);
            rt::temp!(t_15, string);
            rt::temp!(t_16, string);
            let mut t_17 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_18, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_19 = rt::room!([*mut Symbol; 7]);
            rt::temp!(t_20, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_21, string);
            rt::temp!(t_22, string);
            rt::temp!(t_23, string);
            rt::temp!(t_24, string);
            rt::temp!(t_25, string);
            let mut t_26 = rt::room!([*mut Symbol; 7]);
            rt::temp!(t_27, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_28, string);
            let mut t_29 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_30, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_31, [string; 4]);
            rt::temp!(t_32, vector<string, allocator<string>>);
            rt::temp!(t_33, string);
            rt::temp!(t_34, string);
            rt::temp!(t_35, string);
            let mut t_36 = rt::room!([*mut Symbol; 5]);
            rt::temp!(t_37, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_38, string);
            rt::temp!(t_39, string);
            rt::temp!(t_40, string);
            let mut t_41 = rt::room!([*mut Symbol; 5]);
            rt::temp!(t_42, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_43, string);
            rt::temp!(t_44, string);
            rt::temp!(t_45, string);
            rt::temp!(t_46, string);
            rt::temp!(t_47, string);
            let mut t_48 = rt::room!([*mut Symbol; 9]);
            rt::temp!(t_49, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_50, [Rule; 10]);
            Symbol::construct(
                &raw mut (*this).statement,
                initializer_list::<Rule>::of({
                    {
                        let a = t_50.p() as *mut Rule;
                        *a = Rule::new(
                            {
                                *t_2.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t = [&raw mut (*this).block];
                                        &raw const t
                                    }),
                                );
                                t_2.live()
                            },
                            Some(default_action),
                        );

                        *a.add(1) = Rule::new(
                            {
                                *t_5.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_4 = [
                                            &raw mut (*this).atomar_statement,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_3.p() = string::with_s(c";".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_3.live()
                                            }),
                                        ];
                                        &raw const t_4
                                    }),
                                );
                                t_5.live()
                            },
                            Some(default_action),
                        );

                        *a.add(2) = Rule::new(
                            {
                                *t_8.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_7 = [
                                            &raw mut (*this).var_declaration,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_6.p() = string::with_s(c";".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_6.live()
                                            }),
                                        ];
                                        &raw const t_7
                                    }),
                                );
                                t_8.live()
                            },
                            Some(default_action),
                        );

                        *a.add(3) = Rule::new(
                            {
                                *t_11.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_10 = [
                                            &raw mut (*this).var_declaration_with_initialization,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_9.p() = string::with_s(c";".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_9.live()
                                            }),
                                        ];
                                        &raw const t_10
                                    }),
                                );
                                t_11.live()
                            },
                            Some(default_action),
                        );

                        *a.add(4) = Rule::new(
                            {
                                *t_20.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_19 = [
                                            Grammar::token(this as *mut Grammar, {
                                                *t_12.p() = string::with_s(c"if".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_12.live()
                                            }),
                                            Grammar::check_if(
                                                this as *mut Grammar,
                                                Grammar::token(this as *mut Grammar, {
                                                    *t_13.p() = string::with_s(
                                                        c"constexpr".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_13.live()
                                                }),
                                            ),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_14.p() = string::with_s(c"(".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_14.live()
                                            }),
                                            (*this).expression,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_15.p() = string::with_s(c")".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_15.live()
                                            }),
                                            &raw mut (*this).statement,
                                            Grammar::optional::<optional<*mut Statement>, *mut Statement>(
                                                this as *mut Grammar,
                                                Grammar::sequence(this as *mut Grammar, {
                                                    *t_18.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(initializer_list::<*mut Symbol>::of({
                                        t_17 = [Grammar::token(this as *mut Grammar, {
                                                *t_16.p() = string::with_s(c"else".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_16.live()
                                            }), &raw mut (*this).statement];
                                        &raw const t_17
                                    }));
                                                    t_18.live()
                                                }),
                                            ),
                                        ];
                                        &raw const t_19
                                    }),
                                );
                                t_20.live()
                            },
                            Some(make_if_statement),
                        );

                        *a.add(5) = Rule::new(
                            {
                                *t_27.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_26 = [
                                            Grammar::token(this as *mut Grammar, {
                                                *t_21.p() =
                                                    string::with_s(c"typeswitch".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_21.live()
                                            }),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_22.p() = string::with_s(c"(".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_22.live()
                                            }),
                                            (*this).expression,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_23.p() = string::with_s(c")".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_23.live()
                                            }),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_24.p() = string::with_s(c"{".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_24.live()
                                            }),
                                            Self::nonempty_list_allow_if_annotation_typeswitch_case(
                                                this,
                                                &raw mut (*this).typeswitch_case,
                                                optional::<*mut Symbol>::new_2(),
                                            ),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_25.p() = string::with_s(c"}".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_25.live()
                                            }),
                                        ];
                                        &raw const t_26
                                    }),
                                );
                                t_27.live()
                            },
                            Some(make_typeswitch_statement),
                        );

                        *a.add(6) = Rule::new(
                            {
                                *t_30.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_29 = [
                                            Grammar::token(this as *mut Grammar, {
                                                *t_28.p() = string::with_s(c"try".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_28.live()
                                            }),
                                            &raw mut (*this).block,
                                            Grammar::list::<*mut TryHandler>(
                                                this as *mut Grammar,
                                                &raw mut (*this).try_handler,
                                                optional::<*mut Symbol>::new_2(),
                                            ),
                                        ];
                                        &raw const t_29
                                    }),
                                );
                                t_30.live()
                            },
                            Some(make_try_label_expression),
                        );

                        *a.add(7) = Rule::new(
                            {
                                *t_37.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_36 = [
                                            Self::one_of(this, {
                                                *t_32.p() = vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(initializer_list::<string>::of({
                                        *t_31.p() = [string::with_s(c"dcheck".as_ptr(), rt::zeroed!(allocator<i8>)), string::with_s(c"check".as_ptr(), rt::zeroed!(allocator<i8>)), string::with_s(c"sbxcheck".as_ptr(), rt::zeroed!(allocator<i8>)), string::with_s(c"static_assert".as_ptr(), rt::zeroed!(allocator<i8>))];
                                        t_31.live()
                                    }));
                                                t_32.live()
                                            }),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_33.p() = string::with_s(c"(".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_33.live()
                                            }),
                                            &raw mut (*this).expression_with_source,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_34.p() = string::with_s(c")".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_34.live()
                                            }),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_35.p() = string::with_s(c";".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_35.live()
                                            }),
                                        ];
                                        &raw const t_36
                                    }),
                                );
                                t_37.live()
                            },
                            Some(make_assert_statement),
                        );

                        *a.add(8) = Rule::new(
                            {
                                *t_42.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_41 = [
                                            Grammar::token(this as *mut Grammar, {
                                                *t_38.p() =
                                                    string::with_s(c"while".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_38.live()
                                            }),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_39.p() = string::with_s(c"(".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_39.live()
                                            }),
                                            (*this).expression,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_40.p() = string::with_s(c")".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_40.live()
                                            }),
                                            &raw mut (*this).statement,
                                        ];
                                        &raw const t_41
                                    }),
                                );
                                t_42.live()
                            },
                            Some(make_while_statement),
                        );

                        *a.add(9) = Rule::new(
                            {
                                *t_49.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_48 = [
                                            Grammar::token(this as *mut Grammar, {
                                                *t_43.p() = string::with_s(c"for".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_43.live()
                                            }),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_44.p() = string::with_s(c"(".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_44.live()
                                            }),
                                            Grammar::optional::<optional<*mut Statement>, *mut Statement>(
                                                this as *mut Grammar,
                                                &raw mut (*this).var_declaration_with_initialization,
                                            ),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_45.p() = string::with_s(c";".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_45.live()
                                            }),
                                            Grammar::optional::<optional<*mut Expression>, *mut Expression>(
                                                this as *mut Grammar,
                                                (*this).expression,
                                            ),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_46.p() = string::with_s(c";".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_46.live()
                                            }),
                                            Grammar::optional::<optional<*mut Expression>, *mut Expression>(
                                                this as *mut Grammar,
                                                (*this).expression,
                                            ),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_47.p() = string::with_s(c")".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_47.live()
                                            }),
                                            &raw mut (*this).statement,
                                        ];
                                        &raw const t_48
                                    }),
                                );
                                t_49.live()
                            },
                            Some(make_for_loop_statement),
                        );
                    }
                    t_50.live()
                }),
            );
        }

        Symbol::construct(
            &raw mut (*this).typeswitch_case,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"case".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"(".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            Grammar::optional::<optional<*mut Identifier>, *mut Identifier>(
                                this as *mut Grammar,
                                Grammar::sequence(
                                    this as *mut Grammar,
                                    &mut rt::scoped(
                                        vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                            initializer_list::of(&[
                                                &raw mut (*this).name,
                                                Grammar::token(
                                                    this as *mut Grammar,
                                                    &rt::scoped(string::with_s(
                                                        c":".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    ))
                                                    .0,
                                                ),
                                            ]),
                                        ),
                                    )
                                    .0,
                                ),
                            ),
                            &raw mut (*this).type_,
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c")".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c":".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            &raw mut (*this).block,
                        ]),
                    ))
                    .0,
                    Some(make_typeswitch_case),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).optional_body,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[&raw mut (*this).block]),
                        ))
                        .0,
                        Some(Grammar::cast_parse_result_statement_optional),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::<*mut Symbol>::of(&[Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c";".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            )]),
                        ))
                        .0,
                        Some(Grammar::yield_default_value_statement_optional),
                    ),
                ])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).method,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::of(&[
                            Grammar::check_if(
                                this as *mut Grammar,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"transitioning".as_ptr(), rt::zeroed!(allocator<i8>)))
                                        .0,
                                ),
                            ),
                            Grammar::optional::<OptionalStringBasicString, string>(
                                this as *mut Grammar,
                                Grammar::sequence(
                                    this as *mut Grammar,
                                    &mut rt::scoped(
                                        vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                            initializer_list::of(&[
                                                Grammar::token(
                                                    this as *mut Grammar,
                                                    &rt::scoped(string::with_s(
                                                        c"operator".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    ))
                                                    .0,
                                                ),
                                                &raw mut (*this).external_string,
                                            ]),
                                        ),
                                    )
                                    .0,
                                ),
                            ),
                            Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c"macro".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            ),
                            &raw mut (*this).name,
                            &raw mut (*this).parameter_list_no_vararg,
                            &raw mut (*this).return_type,
                            (*this).optional_label_list,
                            &raw mut (*this).block,
                        ]),
                    ))
                    .0,
                    Some(make_method_declaration),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).optional_class_body,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::<*mut Symbol>::of(&[
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"{".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                Grammar::list::<*mut Declaration>(
                                    this as *mut Grammar,
                                    &raw mut (*this).method,
                                    optional::<*mut Symbol>::new_2(),
                                ),
                                Grammar::list::<ClassFieldExpression>(
                                    this as *mut Grammar,
                                    &raw mut (*this).class_field,
                                    optional::<*mut Symbol>::new_2(),
                                ),
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"}".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                            ]),
                        ))
                        .0,
                        Some(make_class_body),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::<*mut Symbol>::of(&[Grammar::token(
                                this as *mut Grammar,
                                &rt::scoped(string::with_s(c";".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                            )]),
                        ))
                        .0,
                        Some(Grammar::yield_default_value_class_body),
                    ),
                ])
                .0,
            ),
        );

        {
            rt::temp!(t, string);
            rt::temp!(t_2, string);
            rt::temp!(t_3, string);
            rt::temp!(t_4, string);
            let mut t_5 = rt::room!([*mut Symbol; 8]);
            rt::temp!(t_6, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_7, string);
            rt::temp!(t_8, string);
            rt::temp!(t_9, string);
            rt::temp!(t_10, string);
            let mut t_11 = rt::room!([*mut Symbol; 7]);
            rt::temp!(t_12, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_13, string);
            rt::temp!(t_14, string);
            rt::temp!(t_15, [string; 2]);
            rt::temp!(t_16, vector<string, allocator<string>>);
            rt::temp!(t_17, string);
            rt::temp!(t_18, string);
            let mut t_19 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_20, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_21 = rt::room!([*mut Symbol; 9]);
            rt::temp!(t_22, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_23, string);
            rt::temp!(t_24, string);
            rt::temp!(t_25, string);
            let mut t_26 = rt::room!([*mut Symbol; 8]);
            rt::temp!(t_27, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_28, string);
            rt::temp!(t_29, string);
            rt::temp!(t_30, string);
            rt::temp!(t_31, string);
            rt::temp!(t_32, string);
            let mut t_33 = rt::room!([*mut Symbol; 9]);
            rt::temp!(t_34, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_35, string);
            rt::temp!(t_36, string);
            rt::temp!(t_37, string);
            let mut t_38 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_39, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_40, string);
            let mut t_41 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_42, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_43, string);
            let mut t_44 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_45, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_46, string);
            let mut t_47 = rt::room!([*mut Symbol; 9]);
            rt::temp!(t_48, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_49, string);
            rt::temp!(t_50, string);
            rt::temp!(t_51, string);
            let mut t_52 = rt::room!([*mut Symbol; 6]);
            rt::temp!(t_53, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_54, string);
            let mut t_55 = rt::room!([*mut Symbol; 6]);
            rt::temp!(t_56, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_57, string);
            rt::temp!(t_58, string);
            rt::temp!(t_59, string);
            let mut t_60 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_61, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_62, string);
            rt::temp!(t_63, string);
            let mut t_64 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_65, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_66, string);
            let mut t_67 = rt::room!([*mut Symbol; 12]);
            rt::temp!(t_68, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_69, string);
            rt::temp!(t_70, string);
            rt::temp!(t_71, string);
            rt::temp!(t_72, string);
            rt::temp!(t_73, string);
            let mut t_74 = rt::room!([*mut Symbol; 10]);
            rt::temp!(t_75, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_76, string);
            rt::temp!(t_77, string);
            rt::temp!(t_78, string);
            rt::temp!(t_79, string);
            let mut t_80 = rt::room!([*mut Symbol; 7]);
            rt::temp!(t_81, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_82, string);
            rt::temp!(t_83, string);
            let mut t_84 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_85, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_86, string);
            let mut t_87 = rt::room!([*mut Symbol; 10]);
            rt::temp!(t_88, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_89, string);
            rt::temp!(t_90, string);
            rt::temp!(t_91, string);
            let mut t_92 = rt::room!([*mut Symbol; 9]);
            rt::temp!(t_93, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_94, string);
            let mut t_95 = rt::room!([*mut Symbol; 8]);
            rt::temp!(t_96, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_97, string);
            rt::temp!(t_98, string);
            rt::temp!(t_99, string);
            let mut t_100 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_101, vector<*mut Symbol, allocator<*mut Symbol>>);
            let mut t_102 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_103, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_104, string);
            rt::temp!(t_105, string);
            rt::temp!(t_106, string);
            let mut t_107 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_108, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_109, string);
            let mut t_110 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_111, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_112, string);
            rt::temp!(t_113, string);
            rt::temp!(t_114, string);
            rt::temp!(t_115, string);
            let mut t_116 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_117, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_118, string);
            let mut t_119 = rt::room!([*mut Symbol; 9]);
            rt::temp!(t_120, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_121, string);
            rt::temp!(t_122, string);
            rt::temp!(t_123, string);
            let mut t_124 = rt::room!([*mut Symbol; 5]);
            rt::temp!(t_125, vector<*mut Symbol, allocator<*mut Symbol>>);
            rt::temp!(t_126, [Rule; 17]);
            Symbol::construct(
                &raw mut (*this).declaration,
                initializer_list::<Rule>::of({
                    {
                        let a = t_126.p() as *mut Rule;
                        *a = Rule::new(
                            {
                                *t_6.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_5 = [
                                            (*this).annotations,
                                            Grammar::token(this as *mut Grammar, {
                                                *t.p() = string::with_s(c"const".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t.live()
                                            }),
                                            &raw mut (*this).name,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_2.p() = string::with_s(c":".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_2.live()
                                            }),
                                            &raw mut (*this).type_,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_3.p() = string::with_s(c"=".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_3.live()
                                            }),
                                            (*this).expression,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_4.p() = string::with_s(c";".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_4.live()
                                            }),
                                        ];
                                        &raw const t_5
                                    }),
                                );
                                t_6.live()
                            },
                            Some(make_const_declaration),
                        );

                        *a.add(1) = Rule::new(
                            {
                                *t_12.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_11 = [
                                            Grammar::token(this as *mut Grammar, {
                                                *t_7.p() =
                                                    string::with_s(c"const".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_7.live()
                                            }),
                                            &raw mut (*this).name,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_8.p() = string::with_s(c":".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_8.live()
                                            }),
                                            &raw mut (*this).type_,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_9.p() =
                                                    string::with_s(c"generates".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_9.live()
                                            }),
                                            &raw mut (*this).external_string,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_10.p() = string::with_s(c";".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_10.live()
                                            }),
                                        ];
                                        &raw const t_11
                                    }),
                                );
                                t_12.live()
                            },
                            as_singleton_vector_make_extern_const_declaration(),
                        );

                        *a.add(2) = Rule::new(
                            {
                                *t_22.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_21 = [
                                            (*this).annotations,
                                            Grammar::check_if(
                                                this as *mut Grammar,
                                                Grammar::token(this as *mut Grammar, {
                                                    *t_13.p() =
                                                        string::with_s(c"extern".as_ptr(), rt::zeroed!(allocator<i8>));
                                                    t_13.live()
                                                }),
                                            ),
                                            Grammar::check_if(
                                                this as *mut Grammar,
                                                Grammar::token(this as *mut Grammar, {
                                                    *t_14.p() = string::with_s(
                                                        c"transient".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_14.live()
                                                }),
                                            ),
                                            Self::one_of(this, {
                                                *t_16.p() = vector::<string, allocator<string>>::from_initializer_list_initializer_list_3(initializer_list::<string>::of({
                                        *t_15.p() = [string::with_s(c"class".as_ptr(), rt::zeroed!(allocator<i8>)), string::with_s(c"shape".as_ptr(), rt::zeroed!(allocator<i8>))];
                                        t_15.live()
                                    }));
                                                t_16.live()
                                            }),
                                            &raw mut (*this).name,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_17.p() =
                                                    string::with_s(c"extends".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_17.live()
                                            }),
                                            &raw mut (*this).type_,
                                            Grammar::optional::<OptionalStringBasicString, string>(
                                                this as *mut Grammar,
                                                Grammar::sequence(this as *mut Grammar, {
                                                    *t_20.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(initializer_list::<*mut Symbol>::of({
                                        t_19 = [Grammar::token(this as *mut Grammar, {
                                                *t_18.p() = string::with_s(c"generates".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_18.live()
                                            }), &raw mut (*this).external_string];
                                        &raw const t_19
                                    }));
                                                    t_20.live()
                                                }),
                                            ),
                                            &raw mut (*this).optional_class_body,
                                        ];
                                        &raw const t_21
                                    }),
                                );
                                t_22.live()
                            },
                            Some(make_class_declaration),
                        );

                        *a.add(3) = Rule::new(
                            {
                                *t_27.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_26 = [
                                            (*this).annotations,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_23.p() =
                                                    string::with_s(c"struct".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_23.live()
                                            }),
                                            &raw mut (*this).name,
                                            Grammar::try_or_default_generic_parameters(
                                                this as *mut Grammar,
                                                &raw mut (*this).generic_parameters,
                                            ),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_24.p() = string::with_s(c"{".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_24.live()
                                            }),
                                            Self::list_allow_if_annotation::<*mut Declaration>(
                                                this,
                                                &raw mut (*this).method,
                                                optional::<*mut Symbol>::new_2(),
                                            ),
                                            Self::list_allow_if_annotation::<StructFieldExpression>(
                                                this,
                                                &raw mut (*this).struct_field,
                                                optional::<*mut Symbol>::new_2(),
                                            ),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_25.p() = string::with_s(c"}".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_25.live()
                                            }),
                                        ];
                                        &raw const t_26
                                    }),
                                );
                                t_27.live()
                            },
                            as_singleton_vector_make_struct_declaration(),
                        );

                        *a.add(4) = Rule::new(
                            {
                                *t_34.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_33 = [
                                            (*this).annotations,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_28.p() =
                                                    string::with_s(c"bitfield".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_28.live()
                                            }),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_29.p() =
                                                    string::with_s(c"struct".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_29.live()
                                            }),
                                            &raw mut (*this).name,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_30.p() =
                                                    string::with_s(c"extends".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_30.live()
                                            }),
                                            &raw mut (*this).type_,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_31.p() = string::with_s(c"{".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_31.live()
                                            }),
                                            Self::list_allow_if_annotation::<BitFieldDeclaration>(
                                                this,
                                                &raw mut (*this).bit_field_declaration,
                                                optional::<*mut Symbol>::new_2(),
                                            ),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_32.p() = string::with_s(c"}".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_32.live()
                                            }),
                                        ];
                                        &raw const t_33
                                    }),
                                );
                                t_34.live()
                            },
                            as_singleton_vector_make_bit_field_struct_declaration(),
                        );

                        *a.add(5) = Rule::new(
                            {
                                *t_48.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_47 = [
                                            (*this).annotations,
                                            Grammar::check_if(
                                                this as *mut Grammar,
                                                Grammar::token(this as *mut Grammar, {
                                                    *t_35.p() = string::with_s(
                                                        c"transient".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_35.live()
                                                }),
                                            ),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_36.p() =
                                                    string::with_s(c"type".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_36.live()
                                            }),
                                            &raw mut (*this).name,
                                            Grammar::try_or_default_generic_parameters(
                                                this as *mut Grammar,
                                                &raw mut (*this).generic_parameters,
                                            ),
                                            Grammar::optional::<optional<*mut TypeExpression>, *mut TypeExpression>(
                                                this as *mut Grammar,
                                                Grammar::sequence(this as *mut Grammar, {
                                                    *t_39.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(initializer_list::<*mut Symbol>::of({
                                        t_38 = [Grammar::token(this as *mut Grammar, {
                                                *t_37.p() = string::with_s(c"extends".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_37.live()
                                            }), &raw mut (*this).type_];
                                        &raw const t_38
                                    }));
                                                    t_39.live()
                                                }),
                                            ),
                                            Grammar::optional::<OptionalStringBasicString, string>(
                                                this as *mut Grammar,
                                                Grammar::sequence(this as *mut Grammar, {
                                                    *t_42.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(initializer_list::<*mut Symbol>::of({
                                        t_41 = [Grammar::token(this as *mut Grammar, {
                                                *t_40.p() = string::with_s(c"generates".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_40.live()
                                            }), &raw mut (*this).external_string];
                                        &raw const t_41
                                    }));
                                                    t_42.live()
                                                }),
                                            ),
                                            Grammar::optional::<OptionalStringBasicString, string>(
                                                this as *mut Grammar,
                                                Grammar::sequence(this as *mut Grammar, {
                                                    *t_45.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(initializer_list::<*mut Symbol>::of({
                                        t_44 = [Grammar::token(this as *mut Grammar, {
                                                *t_43.p() = string::with_s(c"constexpr".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_43.live()
                                            }), &raw mut (*this).external_string];
                                        &raw const t_44
                                    }));
                                                    t_45.live()
                                                }),
                                            ),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_46.p() = string::with_s(c";".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_46.live()
                                            }),
                                        ];
                                        &raw const t_47
                                    }),
                                );
                                t_48.live()
                            },
                            Some(make_abstract_type_declaration),
                        );

                        *a.add(6) = Rule::new(
                            {
                                *t_53.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_52 = [
                                            (*this).annotations,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_49.p() =
                                                    string::with_s(c"type".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_49.live()
                                            }),
                                            &raw mut (*this).name,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_50.p() = string::with_s(c"=".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_50.live()
                                            }),
                                            &raw mut (*this).type_,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_51.p() = string::with_s(c";".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_51.live()
                                            }),
                                        ];
                                        &raw const t_52
                                    }),
                                );
                                t_53.live()
                            },
                            Some(make_type_alias_declaration),
                        );

                        *a.add(7) = Rule::new(
                            {
                                *t_56.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_55 = [
                                            Grammar::token(this as *mut Grammar, {
                                                *t_54.p() =
                                                    string::with_s(c"intrinsic".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_54.live()
                                            }),
                                            &raw mut (*this).intrinsic_name,
                                            Grammar::try_or_default_generic_parameters(
                                                this as *mut Grammar,
                                                &raw mut (*this).generic_parameters,
                                            ),
                                            &raw mut (*this).parameter_list_no_vararg,
                                            &raw mut (*this).return_type,
                                            &raw mut (*this).optional_body,
                                        ];
                                        &raw const t_55
                                    }),
                                );
                                t_56.live()
                            },
                            as_singleton_vector_make_intrinsic_declaration(),
                        );

                        *a.add(8) = Rule::new(
                            {
                                *t_68.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_67 = [
                                            (*this).annotations,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_57.p() =
                                                    string::with_s(c"extern".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_57.live()
                                            }),
                                            Grammar::check_if(
                                                this as *mut Grammar,
                                                Grammar::token(this as *mut Grammar, {
                                                    *t_58.p() = string::with_s(
                                                        c"transitioning".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_58.live()
                                                }),
                                            ),
                                            Grammar::optional::<OptionalStringBasicString, string>(
                                                this as *mut Grammar,
                                                Grammar::sequence(this as *mut Grammar, {
                                                    *t_61.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(initializer_list::<*mut Symbol>::of({
                                        t_60 = [Grammar::token(this as *mut Grammar, {
                                                *t_59.p() = string::with_s(c"operator".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_59.live()
                                            }), &raw mut (*this).external_string];
                                        &raw const t_60
                                    }));
                                                    t_61.live()
                                                }),
                                            ),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_62.p() =
                                                    string::with_s(c"macro".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_62.live()
                                            }),
                                            Grammar::optional::<OptionalStringBasicString, string>(
                                                this as *mut Grammar,
                                                Grammar::sequence(this as *mut Grammar, {
                                                    *t_65.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(initializer_list::<*mut Symbol>::of({
                                        t_64 = [&raw mut (*this).identifier, Grammar::token(this as *mut Grammar, {
                                                *t_63.p() = string::with_s(c"::".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_63.live()
                                            })];
                                        &raw const t_64
                                    }));
                                                    t_65.live()
                                                }),
                                            ),
                                            &raw mut (*this).name,
                                            Grammar::try_or_default_generic_parameters(
                                                this as *mut Grammar,
                                                &raw mut (*this).generic_parameters,
                                            ),
                                            &raw mut (*this).type_list_maybe_var_args,
                                            &raw mut (*this).return_type,
                                            (*this).optional_label_list,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_66.p() = string::with_s(c";".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_66.live()
                                            }),
                                        ];
                                        &raw const t_67
                                    }),
                                );
                                t_68.live()
                            },
                            Some(make_external_macro),
                        );

                        *a.add(9) = Rule::new(
                            {
                                *t_75.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_74 = [
                                            (*this).annotations,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_69.p() =
                                                    string::with_s(c"extern".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_69.live()
                                            }),
                                            Grammar::check_if(
                                                this as *mut Grammar,
                                                Grammar::token(this as *mut Grammar, {
                                                    *t_70.p() = string::with_s(
                                                        c"transitioning".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_70.live()
                                                }),
                                            ),
                                            Grammar::check_if(
                                                this as *mut Grammar,
                                                Grammar::token(this as *mut Grammar, {
                                                    *t_71.p() = string::with_s(
                                                        c"javascript".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_71.live()
                                                }),
                                            ),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_72.p() =
                                                    string::with_s(c"builtin".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_72.live()
                                            }),
                                            &raw mut (*this).name,
                                            Grammar::try_or_default_generic_parameters(
                                                this as *mut Grammar,
                                                &raw mut (*this).generic_parameters,
                                            ),
                                            &raw mut (*this).type_list_maybe_var_args,
                                            &raw mut (*this).return_type,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_73.p() = string::with_s(c";".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_73.live()
                                            }),
                                        ];
                                        &raw const t_74
                                    }),
                                );
                                t_75.live()
                            },
                            Some(make_external_builtin),
                        );

                        *a.add(10) = Rule::new(
                            {
                                *t_81.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_80 = [
                                            Grammar::token(this as *mut Grammar, {
                                                *t_76.p() =
                                                    string::with_s(c"extern".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_76.live()
                                            }),
                                            Grammar::check_if(
                                                this as *mut Grammar,
                                                Grammar::token(this as *mut Grammar, {
                                                    *t_77.p() = string::with_s(
                                                        c"transitioning".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_77.live()
                                                }),
                                            ),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_78.p() =
                                                    string::with_s(c"runtime".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_78.live()
                                            }),
                                            &raw mut (*this).name,
                                            &raw mut (*this).type_list_maybe_var_args,
                                            &raw mut (*this).return_type,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_79.p() = string::with_s(c";".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_79.live()
                                            }),
                                        ];
                                        &raw const t_80
                                    }),
                                );
                                t_81.live()
                            },
                            as_singleton_vector_make_external_runtime(),
                        );

                        *a.add(11) = Rule::new(
                            {
                                *t_88.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_87 = [
                                            (*this).annotations,
                                            Grammar::check_if(
                                                this as *mut Grammar,
                                                Grammar::token(this as *mut Grammar, {
                                                    *t_82.p() = string::with_s(
                                                        c"transitioning".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_82.live()
                                                }),
                                            ),
                                            Grammar::optional::<OptionalStringBasicString, string>(
                                                this as *mut Grammar,
                                                Grammar::sequence(this as *mut Grammar, {
                                                    *t_85.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(initializer_list::<*mut Symbol>::of({
                                        t_84 = [Grammar::token(this as *mut Grammar, {
                                                *t_83.p() = string::with_s(c"operator".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_83.live()
                                            }), &raw mut (*this).external_string];
                                        &raw const t_84
                                    }));
                                                    t_85.live()
                                                }),
                                            ),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_86.p() =
                                                    string::with_s(c"macro".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_86.live()
                                            }),
                                            &raw mut (*this).name,
                                            Grammar::try_or_default_generic_parameters(
                                                this as *mut Grammar,
                                                &raw mut (*this).generic_parameters,
                                            ),
                                            &raw mut (*this).parameter_list_no_vararg,
                                            &raw mut (*this).return_type,
                                            (*this).optional_label_list,
                                            &raw mut (*this).optional_body,
                                        ];
                                        &raw const t_87
                                    }),
                                );
                                t_88.live()
                            },
                            Some(make_torque_macro_declaration),
                        );

                        *a.add(12) = Rule::new(
                            {
                                *t_93.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_92 = [
                                            (*this).annotations,
                                            Grammar::check_if(
                                                this as *mut Grammar,
                                                Grammar::token(this as *mut Grammar, {
                                                    *t_89.p() = string::with_s(
                                                        c"transitioning".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_89.live()
                                                }),
                                            ),
                                            Grammar::check_if(
                                                this as *mut Grammar,
                                                Grammar::token(this as *mut Grammar, {
                                                    *t_90.p() = string::with_s(
                                                        c"javascript".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_90.live()
                                                }),
                                            ),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_91.p() =
                                                    string::with_s(c"builtin".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_91.live()
                                            }),
                                            &raw mut (*this).name,
                                            Grammar::try_or_default_generic_parameters(
                                                this as *mut Grammar,
                                                &raw mut (*this).generic_parameters,
                                            ),
                                            &raw mut (*this).parameter_list_allow_vararg,
                                            &raw mut (*this).return_type,
                                            &raw mut (*this).optional_body,
                                        ];
                                        &raw const t_92
                                    }),
                                );
                                t_93.live()
                            },
                            Some(make_torque_builtin_declaration),
                        );

                        *a.add(13) = Rule::new(
                            {
                                *t_96.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_95 = [
                                            (*this).annotations,
                                            Grammar::check_if(
                                                this as *mut Grammar,
                                                Grammar::token(this as *mut Grammar, {
                                                    *t_94.p() = string::with_s(
                                                        c"transitioning".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_94.live()
                                                }),
                                            ),
                                            &raw mut (*this).name,
                                            &raw mut (*this).generic_specialization_type_list,
                                            &raw mut (*this).parameter_list_allow_vararg,
                                            &raw mut (*this).return_type,
                                            (*this).optional_label_list,
                                            &raw mut (*this).block,
                                        ];
                                        &raw const t_95
                                    }),
                                );
                                t_96.live()
                            },
                            Some(make_specialization_declaration),
                        );

                        *a.add(14) = Rule::new(
                            {
                                *t_103.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_102 = [
                                            Grammar::token(this as *mut Grammar, {
                                                *t_97.p() =
                                                    string::with_s(c"#include".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_97.live()
                                            }),
                                            Grammar::optional::<OptionalStringBasicString, string>(
                                                this as *mut Grammar,
                                                Grammar::sequence(this as *mut Grammar, {
                                                    *t_101.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(initializer_list::<*mut Symbol>::of({
                                        t_100 = [Grammar::token(this as *mut Grammar, {
                                                *t_98.p() = string::with_s(c"[".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_98.live()
                                            }), &raw mut (*this).external_string, Grammar::token(this as *mut Grammar, {
                                                *t_99.p() = string::with_s(c"]".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_99.live()
                                            })];
                                        &raw const t_100
                                    }));
                                                    t_101.live()
                                                }),
                                            ),
                                            &raw mut (*this).external_string,
                                        ];
                                        &raw const t_102
                                    }),
                                );
                                t_103.live()
                            },
                            as_singleton_vector_make_cpp_include_declaration(),
                        );

                        *a.add(15) = Rule::new(
                            {
                                *t_120.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_119 = [
                                            Grammar::check_if(
                                                this as *mut Grammar,
                                                Grammar::token(this as *mut Grammar, {
                                                    *t_104.p() =
                                                        string::with_s(c"extern".as_ptr(), rt::zeroed!(allocator<i8>));
                                                    t_104.live()
                                                }),
                                            ),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_105.p() =
                                                    string::with_s(c"enum".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_105.live()
                                            }),
                                            &raw mut (*this).name,
                                            Grammar::optional::<optional<*mut TypeExpression>, *mut TypeExpression>(
                                                this as *mut Grammar,
                                                Grammar::sequence(this as *mut Grammar, {
                                                    *t_108.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(initializer_list::<*mut Symbol>::of({
                                        t_107 = [Grammar::token(this as *mut Grammar, {
                                                *t_106.p() = string::with_s(c"extends".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_106.live()
                                            }), &raw mut (*this).type_];
                                        &raw const t_107
                                    }));
                                                    t_108.live()
                                                }),
                                            ),
                                            Grammar::optional::<OptionalStringBasicString, string>(
                                                this as *mut Grammar,
                                                Grammar::sequence(this as *mut Grammar, {
                                                    *t_111.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(initializer_list::<*mut Symbol>::of({
                                        t_110 = [Grammar::token(this as *mut Grammar, {
                                                *t_109.p() = string::with_s(c"constexpr".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_109.live()
                                            }), &raw mut (*this).external_string];
                                        &raw const t_110
                                    }));
                                                    t_111.live()
                                                }),
                                            ),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_112.p() = string::with_s(c"{".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_112.live()
                                            }),
                                            Self::nonempty_list_allow_if_annotation_enum_entry(
                                                this,
                                                &raw mut (*this).enum_entry,
                                                optional::<*mut Symbol>::from_v(Grammar::token(
                                                    this as *mut Grammar,
                                                    {
                                                        *t_113.p() =
                                                            string::with_s(c",".as_ptr(), rt::zeroed!(allocator<i8>));
                                                        t_113.live()
                                                    },
                                                )),
                                            ),
                                            Grammar::check_if(
                                                this as *mut Grammar,
                                                Grammar::sequence(this as *mut Grammar, {
                                                    *t_117.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(initializer_list::<*mut Symbol>::of({
                                        t_116 = [Grammar::token(this as *mut Grammar, {
                                                *t_114.p() = string::with_s(c",".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_114.live()
                                            }), Grammar::token(this as *mut Grammar, {
                                                *t_115.p() = string::with_s(c"...".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_115.live()
                                            })];
                                        &raw const t_116
                                    }));
                                                    t_117.live()
                                                }),
                                            ),
                                            Grammar::token(this as *mut Grammar, {
                                                *t_118.p() = string::with_s(c"}".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_118.live()
                                            }),
                                        ];
                                        &raw const t_119
                                    }),
                                );
                                t_120.live()
                            },
                            Some(make_enum_declaration),
                        );

                        *a.add(16) = Rule::new(
                            {
                                *t_125.p() = vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                                    initializer_list::<*mut Symbol>::of({
                                        t_124 = [
                                            Grammar::token(this as *mut Grammar, {
                                                *t_121.p() =
                                                    string::with_s(c"namespace".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_121.live()
                                            }),
                                            &raw mut (*this).identifier,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_122.p() = string::with_s(c"{".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_122.live()
                                            }),
                                            &raw mut (*this).declaration_list,
                                            Grammar::token(this as *mut Grammar, {
                                                *t_123.p() = string::with_s(c"}".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_123.live()
                                            }),
                                        ];
                                        &raw const t_124
                                    }),
                                );
                                t_125.live()
                            },
                            as_singleton_vector_make_namespace_declaration(),
                        );
                    }
                    t_126.live()
                }),
            );
        }

        Symbol::construct(
            &raw mut (*this).declaration_list,
            initializer_list::<Rule>::of(
                &rt::scoped([Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::<*mut Symbol>::of(&[Grammar::list::<
                            vector<*mut Declaration, allocator<*mut Declaration>>,
                        >(
                            this as *mut Grammar,
                            &raw mut (*this).declaration,
                            optional::<*mut Symbol>::new_2(),
                        )]),
                    ))
                    .0,
                    Some(concat_list),
                )])
                .0,
            ),
        );

        Symbol::construct(
            &raw mut (*this).file,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[
                                &raw mut (*this).file,
                                Grammar::token(
                                    this as *mut Grammar,
                                    &rt::scoped(string::with_s(c"import".as_ptr(), rt::zeroed!(allocator<i8>))).0,
                                ),
                                &raw mut (*this).external_string,
                            ]),
                        ))
                        .0,
                        Some(process_torque_import_declaration),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[&raw mut (*this).file, &raw mut (*this).declaration]),
                        ))
                        .0,
                        Some(add_global_declarations),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::new()).0,
                        Some(default_action),
                    ),
                ])
                .0,
            ),
        );

        Grammar::set_whitespace(this as *mut Grammar, Some(Self::match_whitespace));
    }

    /// Result: Identifier*
    #[inline]
    pub unsafe fn one_of(this: *mut Self, alternatives: *const vector<string, allocator<string>>) -> *mut Symbol {
        let result: *mut Symbol = Grammar::new_symbol(this as *mut Grammar, initializer_list::<Rule>::new());
        for s in rt::each(
            vector::<string, allocator<string>>::begin(alternatives).__i,
            vector::<string, allocator<string>>::end(alternatives).__i,
        ) {
            Symbol::add_rule(
                result,
                &rt::scoped(Rule::new(
                    &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                        initializer_list::<*mut Symbol>::of(&[Grammar::token(this as *mut Grammar, s)]),
                    ))
                    .0,
                    Some(make_identifier_from_matched_input),
                ))
                .0,
            );
        }
        result
    }

    /// Result: Expression*
    #[inline]
    pub unsafe fn binary_operator(this: *mut Self, next_level: *mut Symbol, op: *mut Symbol) -> *mut Symbol {
        let result: *mut Symbol = Grammar::new_symbol(this as *mut Grammar, initializer_list::<Rule>::new());
        Symbol::assign(
            result,
            initializer_list::<Rule>::of(
                &rt::scoped([
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[next_level]),
                        ))
                        .0,
                        Some(default_action),
                    ),
                    Rule::new(
                        &mut rt::scoped(vector::<*mut Symbol, allocator<*mut Symbol>>::from_initializer_list_ptr(
                            initializer_list::of(&[result, op, next_level]),
                        ))
                        .0,
                        Some(make_binary_operator),
                    ),
                ])
                .0,
            ),
        );
        result
    }
}

impl rt::Destroy for TorqueGrammar {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueGrammar) { TorqueGrammar::destroy(this) }
}

rt::forward!(TorqueGrammar as NonemptyListAllowIfAnnotation<BitFieldDeclaration>: nonempty_list_allow_if_annotation(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol = Self::nonempty_list_allow_if_annotation_bit_field_declaration);
rt::forward!(TorqueGrammar as NonemptyListAllowIfAnnotation<*mut Declaration>: nonempty_list_allow_if_annotation(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol = Self::nonempty_list_allow_if_annotation_declaration);
rt::forward!(TorqueGrammar as NonemptyListAllowIfAnnotation<*mut Statement>: nonempty_list_allow_if_annotation(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol = Self::nonempty_list_allow_if_annotation_statement);
rt::forward!(TorqueGrammar as NonemptyListAllowIfAnnotation<StructFieldExpression>: nonempty_list_allow_if_annotation(this: *mut Self, element: *mut Symbol, separator: optional<*mut Symbol>) -> *mut Symbol = Self::nonempty_list_allow_if_annotation_struct_field_expression);

pub trait NonemptyListAllowIfAnnotation<T>: Sized {
    unsafe fn nonempty_list_allow_if_annotation(
        this: *mut TorqueGrammar,
        element: *mut Symbol,
        separator: optional<*mut Symbol>,
    ) -> *mut Symbol;
}

/// Adds the parsed input to {CurrentAst}
pub unsafe fn parse_torque(input: *const string) {
    rt::local!(build_flags_scope, ContextualVariableScope<BuildFlags, BuildFlags>);
    ContextualVariableScope::<BuildFlags, BuildFlags>::construct_4(build_flags_scope);
    let _build_flags_scope = rt::guard(build_flags_scope);
    {
        rt::temp!(t, TorqueGrammar);
        rt::temp!(t_2, OptionalParseResult);
        rt::ok!(Grammar::parse(
            t_2.p(),
            {
                TorqueGrammar::construct(t.p());
                t.live()
            } as *mut Grammar,
            input
        ));
        t_2.live();
    }
}

/// The annotation argument parsers run once per V8_TQ_TYPE / V8_TQ_EXTENT_NAME
/// argument; the grammar is immutable after construction, so build it once.
pub unsafe fn annotation_grammar() -> *mut TorqueGrammar {
    if ANNOTATION_GRAMMAR_GRAMMAR_GUARD.begin() {
        *ANNOTATION_GRAMMAR_GRAMMAR.p() = {
            let p = rt::operator_new(size_of::<TorqueGrammar>()) as *mut TorqueGrammar;
            TorqueGrammar::construct(p);
            p
        };
        ANNOTATION_GRAMMAR_GRAMMAR_GUARD.end();
    }
    *ANNOTATION_GRAMMAR_GRAMMAR.p()
}

pub static ANNOTATION_GRAMMAR_GRAMMAR: rt::Global<*mut TorqueGrammar> = rt::Global::zeroed();

pub static ANNOTATION_GRAMMAR_GRAMMAR_GUARD: rt::StaticGuard = rt::StaticGuard::new();

/// Parse a standalone Torque type or expression without adding a declaration
/// to CurrentAst. Used for the Torque source in V8_TQ_* annotation arguments.
pub unsafe fn parse_torque_type_expression(input: *const string) -> *mut TypeExpression {
    rt::local!(build_flags_scope, ContextualVariableScope<BuildFlags, BuildFlags>);
    ContextualVariableScope::<BuildFlags, BuildFlags>::construct_4(build_flags_scope);
    let _build_flags_scope = rt::guard(build_flags_scope);
    let grammar: *mut TorqueGrammar = annotation_grammar();
    let mut result = rt::room!(OptionalParseResult);
    rt::ok!(Grammar::parse_symbol(
        &raw mut result,
        grammar as *mut Grammar,
        &raw mut (*grammar).type_,
        input,
        *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get()
    ));
    let _result = rt::guard(&raw mut result);
    if !__optional_storage_base::<ParseResult, __optional_destruct_base<ParseResult>>::has_value(
        &raw const result.base.base.base.base.base,
    ) {
        {
            report_error_i8_4::<38, *const string, *const string>(
                rt::literal(b"cannot parse Torque type expression: \0"),
                input,
            );
            return rt::nothing();
        };
    }
    *ParseResult::cast_move::<*mut TypeExpression>(OptionalParseResult::deref_mut(&raw mut result))
}

pub unsafe fn parse_torque_expression(input: *const string) -> *mut Expression {
    rt::local!(build_flags_scope, ContextualVariableScope<BuildFlags, BuildFlags>);
    ContextualVariableScope::<BuildFlags, BuildFlags>::construct_4(build_flags_scope);
    let _build_flags_scope = rt::guard(build_flags_scope);
    let grammar: *mut TorqueGrammar = annotation_grammar();
    let mut result = rt::room!(OptionalParseResult);
    rt::ok!(Grammar::parse_symbol(
        &raw mut result,
        grammar as *mut Grammar,
        (*grammar).expression,
        input,
        *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get()
    ));
    let _result = rt::guard(&raw mut result);
    if !__optional_storage_base::<ParseResult, __optional_destruct_base<ParseResult>>::has_value(
        &raw const result.base.base.base.base.base,
    ) {
        {
            report_error_i8_4::<33, *const string, *const string>(
                rt::literal(b"cannot parse Torque expression: \0"),
                input,
            );
            return rt::nothing();
        };
    }
    *ParseResult::cast_move::<*mut Expression>(OptionalParseResult::deref_mut(&raw mut result))
}

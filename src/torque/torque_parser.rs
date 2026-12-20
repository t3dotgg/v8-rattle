// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/torque/torque-parser.cc

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::base::json_parser::ConstructCopy;
use crate::lib::{map, string};
use crate::lib::ctype::{isalnum, isalpha, isdigit, isspace, isxdigit};
use crate::lib::functional::less;
use crate::lib::hash_table::HashIteratorString;
use crate::lib::initializer_list::initializer_list;
use crate::lib::iterator::{__wrap_iter, back_inserter};
use crate::lib::map::{MapAnnotationParameter, __map_const_iterator};
use crate::lib::memory::{UniquePtrStringValueTypeTreeNodeAnnotationParameter, allocator};
use crate::lib::optional::{
    NULLOPT, OptionalMoveBaseAnnotationParameter, OptionalMoveBaseImplicitParameters, OptionalMoveBaseParseResult,
    OptionalMoveBaseTypeExpressionPtrVector, OptionalStorageBaseAnnotationParameter, OptionalStorageBaseParseResult,
    OptionalStorageBaseStringBasicString, OptionalStringBasicString, nullopt_t, optional, optional_2,
};
use crate::lib::set::SetStringString;
use crate::lib::stdexcept::{invalid_argument, out_of_range};
use crate::lib::string::{add_move, add_move_move, add_str, add_str_string, basic_string, eq_str};
use crate::lib::tree::{
    TreeConstIteratorStringValueTypeAnnotationParameter, TreeNodeI8CharTraitsString, __tree_node,
    eq_tree_const_iterator, ne_tree_const_iterator,
};
use crate::lib::unordered_map::{UnorderedMapBoolString, __hash_map_iterator, eq};
use crate::lib::utility::{PairStringBasicStringConstAnnotationParameter, pair};
use crate::lib::vector::{
    VectorAnnotation, VectorBitFieldDeclaration, VectorClassFieldExpression, VectorConditionalAnnotation,
    VectorDeclarationPtrAllocator, VectorDeclarationPtrVectorAllocator, VectorEnumDescriptionEntry, VectorEnumEntry,
    VectorExpressionPtrAllocator_2, VectorGenericParameter, VectorIdentifier_2, VectorLabelAndTypes,
    VectorNameAndExpression, VectorNameAndTypeExpression, VectorStatementPtrAllocator_2, VectorStringAllocator,
    VectorStructFieldExpression, VectorSymbolPtrAllocator, VectorTryHandler, VectorTypeExpression,
    VectorTypeswitchCase, vector,
};
use crate::opaque::ValueTypeAnnotationParameter;
use crate::src::base::contextual::{ContextualVariable, ContextualVariableScope};
use crate::src::base::flags::{Flags, bitand_4, bitor};
use crate::src::base::logging::unreachable;
use crate::src::numbers::integer_literal::IntegerLiteral;
use crate::src::torque::ast::{
    AbstractTypeDeclaration, Annotation, AnnotationParameter, AssertKind, AssertStatement, AssignmentExpression, Ast,
    AstNode, BasicTypeExpression, BitFieldDeclaration, BitFieldStructDeclaration, BlockStatement, BreakStatement,
    CallExpression, CallMethodExpression, CallableDeclaration, ClassBody, ClassFieldExpression, ClassFieldIndexInfo,
    ConditionalAnnotation, ConditionalAnnotationType, ConditionalExpression, ConstDeclaration, ContinueStatement,
    CppIncludeDeclaration, CurrentAst, DebugStatementKind, Declaration, EnumDescription, Expression,
    ExpressionStatement, ExternConstDeclaration, ForLoopStatement, FunctionTypeExpression, GenericCallableDeclaration,
    GenericParameter, GenericTypeDeclaration, HandlerKind, Identifier, IdentifierExpression, IfStatement, ImplicitKind,
    ImplicitParameters, IncludeSelector, IncrementDecrementExpression, IncrementDecrementOperator,
    InstanceTypeConstraints, IntrinsicCallExpression, IntrinsicDeclaration, LabelAndTypes, NameAndExpression,
    NameAndTypeExpression, NewExpression, ParameterList, ReturnStatement, Statement, StructDeclaration,
    StructExpression, StructFieldExpression, TryHandler, TryLabelExpression, TypeDeclaration, TypeExpression,
    TypeswitchCase, VarDeclarationStatement, make_node, make_node_2, make_node_3,
    make_node_assume_type_impossible_expression, make_node_basic_type_expression, make_node_block_statement,
    make_node_class_body, make_node_class_declaration, make_node_const_declaration, make_node_debug_statement,
    make_node_dereference_expression, make_node_element_access_expression_expression,
    make_node_expression_statement_expression, make_node_expression_statement_ptr, make_node_extern_const_declaration,
    make_node_external_builtin_declaration, make_node_external_macro_declaration,
    make_node_external_runtime_declaration, make_node_field_access_expression,
    make_node_floating_point_literal_expression, make_node_goto_statement, make_node_identifier,
    make_node_identifier_expression_identifier, make_node_identifier_expression_string, make_node_identifier_str,
    make_node_identifier_string, make_node_integer_literal_expression, make_node_logical_and_expression,
    make_node_logical_or_expression, make_node_namespace_declaration, make_node_ptr, make_node_ptr_2, make_node_ptr_3,
    make_node_ptr_vector, make_node_return_statement_expression_ptr,
    make_node_return_statement_expression_ptr_optional, make_node_return_statement_intrinsic_call_expression,
    make_node_specialization_declaration, make_node_spread_expression, make_node_statement_expression_block_statement,
    make_node_statement_expression_statement, make_node_string_literal_expression, make_node_tail_call_statement,
    make_node_torque_builtin_declaration, make_node_torque_macro_declaration,
    make_node_try_label_expression_expression, make_node_try_label_expression_statement_expression,
    make_node_type_alias_declaration, make_node_union_type_expression_basic_type_expression,
    make_node_union_type_expression_type_expression_basic_type_expression,
    make_node_union_type_expression_type_expression_type_expression, make_node_vector, make_node_while_statement,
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
    Grammar, MatchedInput, ParseResult, ParseResultHolderAnnotationParameter, ParseResultHolderBaseTypeId,
    ParseResultHolderImplicitParameters, ParseResultHolderVtable, ParseResultHolderVtable_3, ParseResultIterator, Rule,
    Symbol, TryOrDefault, as_singleton_vector_make_bit_field_struct_declaration,
    as_singleton_vector_make_cpp_include_declaration, as_singleton_vector_make_extern_const_declaration,
    as_singleton_vector_make_external_runtime, as_singleton_vector_make_intrinsic_declaration,
    as_singleton_vector_make_namespace_declaration, as_singleton_vector_make_struct_declaration, default_action,
};
use crate::src::torque::global_context::TargetArchitecture;
use crate::src::torque::ls::json_parser;
use crate::src::torque::ls::globals::Construct;
use crate::src::torque::source_positions::{CurrentSourcePosition, SourceFileMap, SourceId, SourcePosition};
use crate::src::torque::utils::{
    MessageBuilder, error, error_4, error_i8_6, is_lower_camel_case, is_snake_case, is_upper_camel_case,
    is_valid_namespace_const_name, is_valid_type_name, lint, lint_2, lint_3, lint_string_string, report_error,
    report_error_i8_2, report_error_i8_4, string_literal_unquote,
};
use crate::third_party::libc__::src::src::string::{stod, stoi, stoull, to_string_usize};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionWithSource {
    pub expression: *mut Expression,
    pub source: basic_string<i8>,
}

impl ExpressionWithSource {
    #[inline]
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).expression = (*p1).expression;
        <basic_string<i8>>::construct_move(&raw mut (*this).source, &raw mut (*p1).source);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).source); }
}

impl ConstructCopy<*mut ExpressionWithSource, 0, (), (), (), (), (), (), (), (), (), (), 0> for ExpressionWithSource {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { ExpressionWithSource::construct_move(this, p1) }
}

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
    pub unsafe fn construct_move(this: *mut Self, p1: *mut Self) {
        (*this).name = (*p1).name;
        (*this).type_ = (*p1).type_;
        OptionalStringBasicString::construct_move(&raw mut (*this).alias_entry, &raw mut (*p1).alias_entry);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OptionalStringBasicString::destroy(&raw mut (*this).alias_entry); }
}

impl ConstructCopy<*mut EnumEntry, 0, (), (), (), (), (), (), (), (), (), (), 0> for EnumEntry {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *mut Self) { EnumEntry::construct_move(this, p1) }
}

impl Destroy<(), (), (), 0, 0, 0> for EnumEntry {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { EnumEntry::destroy(this) }
}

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
    pub unsafe fn destroy(this: *mut Self) { UnorderedMapBoolString::destroy_5(&raw mut (*this).build_flags); }
}

impl Destroy<(), (), (), 0, 0, 0> for BuildFlags {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BuildFlags::destroy(this) }
}

impl BuildFlags {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        (*this).build_flags = UnorderedMapBoolString::new();

        {
            rt::temp!(t, basic_string<i8>);
            *UnorderedMapBoolString::index_move_string(&raw mut (*this).build_flags, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"V8_EXTERNAL_CODE_SPACE".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            }) = true;
        }
        {
            rt::temp!(t, basic_string<i8>);
            *UnorderedMapBoolString::index_move_string(&raw mut (*this).build_flags, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"TAGGED_SIZE_8_BYTES".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            }) = TargetArchitecture::tagged_size() == 8;
        }
        {
            rt::temp!(t, basic_string<i8>);
            *UnorderedMapBoolString::index_move_string(&raw mut (*this).build_flags, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"V8_ENABLE_UNDEFINED_DOUBLE".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            }) = true;
        }
        {
            rt::temp!(t, basic_string<i8>);
            *UnorderedMapBoolString::index_move_string(&raw mut (*this).build_flags, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"V8_ENABLE_EXPERIMENTAL_TSA_BUILTINS".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            }) = false;
        }
        {
            rt::temp!(t, basic_string<i8>);
            *UnorderedMapBoolString::index_move_string(&raw mut (*this).build_flags, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"V8_ENABLE_EXPERIMENTAL_TSA_BUILTINS_WITHOUT_TQ_TO_TSA".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            }) = false;
        }
        {
            rt::temp!(t, basic_string<i8>);
            *UnorderedMapBoolString::index_move_string(&raw mut (*this).build_flags, {
                <basic_string<i8>>::construct_with_s(t.p(), c"V8_INTL_SUPPORT".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            }) = true;
        }
        {
            rt::temp!(t, basic_string<i8>);
            *UnorderedMapBoolString::index_move_string(&raw mut (*this).build_flags, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"V8_ENABLE_SWISS_NAME_DICTIONARY".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            }) = false;
        }
        {
            rt::temp!(t, basic_string<i8>);
            *UnorderedMapBoolString::index_move_string(&raw mut (*this).build_flags, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"V8_ENABLE_DESCRIPTOR_ARRAY_LOOKUP_TABLE".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            }) = false;
        }
        {
            rt::temp!(t, basic_string<i8>);
            *UnorderedMapBoolString::index_move_string(&raw mut (*this).build_flags, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"V8_ENABLE_JAVASCRIPT_PROMISE_HOOKS".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            }) = false;
        }
        {
            rt::temp!(t, basic_string<i8>);
            *UnorderedMapBoolString::index_move_string(&raw mut (*this).build_flags, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"V8_ENABLE_CONTINUATION_PRESERVED_EMBEDDER_DATA".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            }) = true;
        }
        {
            rt::temp!(t, basic_string<i8>);
            *UnorderedMapBoolString::index_move_string(&raw mut (*this).build_flags, {
                <basic_string<i8>>::construct_with_s(t.p(), c"TRUE_FOR_TESTING".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            }) = true;
        }
        {
            rt::temp!(t, basic_string<i8>);
            *UnorderedMapBoolString::index_move_string(&raw mut (*this).build_flags, {
                <basic_string<i8>>::construct_with_s(t.p(), c"FALSE_FOR_TESTING".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            }) = false;
        }
        {
            rt::temp!(t, basic_string<i8>);
            *UnorderedMapBoolString::index_move_string(&raw mut (*this).build_flags, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"V8_SCRIPTORMODULE_LEGACY_LIFETIME".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            }) = false;
        }
        {
            rt::temp!(t, basic_string<i8>);
            *UnorderedMapBoolString::index_move_string(&raw mut (*this).build_flags, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"V8_ENABLE_WEBASSEMBLY".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            }) = true;
        }
        {
            rt::temp!(t, basic_string<i8>);
            *UnorderedMapBoolString::index_move_string(&raw mut (*this).build_flags, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"WASM_CODE_POINTER_NEEDS_PADDING".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            }) = TargetArchitecture::tagged_size() == 8;
        }
        {
            rt::temp!(t, basic_string<i8>);
            *UnorderedMapBoolString::index_move_string(&raw mut (*this).build_flags, {
                <basic_string<i8>>::construct_with_s(t.p(), c"V8_ENABLE_SANDBOX".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            }) = true;
        }
        {
            rt::temp!(t, basic_string<i8>);
            *UnorderedMapBoolString::index_move_string(&raw mut (*this).build_flags, {
                <basic_string<i8>>::construct_with_s(t.p(), c"DEBUG".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            }) = false;
        }
        {
            rt::temp!(t, basic_string<i8>);
            *UnorderedMapBoolString::index_move_string(&raw mut (*this).build_flags, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"V8_ENABLE_DRUMBRAKE".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            }) = false;
        }
        {
            rt::temp!(t, basic_string<i8>);
            *UnorderedMapBoolString::index_move_string(&raw mut (*this).build_flags, {
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"V8_ENABLE_SEEDED_ARRAY_INDEX_HASH".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                t.live()
            }) = false;
        }
        {
            rt::temp!(t, basic_string<i8>);
            *UnorderedMapBoolString::index_move_string(&raw mut (*this).build_flags, {
                <basic_string<i8>>::construct_with_s(t.p(), c"V8_IS_TSAN".as_ptr(), rt::zeroed!(allocator<i8>));
                t.live()
            }) = false;
        }
    }

    #[inline]
    pub unsafe fn get_flag(name: *const basic_string<i8>, mut production: *const i8) -> bool {
        let it: __hash_map_iterator<HashIteratorString> =
            UnorderedMapBoolString::find_string(&raw mut (*ContextualVariable::<Self, Self>::get()).build_flags, name);
        if eq::<basic_string<i8>, bool>(
            it,
            UnorderedMapBoolString::end(&raw mut (*ContextualVariable::<Self, Self>::get()).build_flags),
        ) {
            {
                report_error_i8_2::<
                    22,
                    *mut *const i8,
                    3,
                    *const basic_string<i8>,
                    43,
                    *mut *const i8,
                    *const basic_string<i8>,
                >(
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

impl Construct for BuildFlags {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { BuildFlags::construct(this) }
}

pub static PARSE_RESULT_HOLDER_ID: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::StdString);

impl json_parser::Id for ParseResultHolderVtable<basic_string<i8>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID }
}

pub trait Id: Sized {
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId>;
}

pub static PARSE_RESULT_HOLDER_ID_2: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::Bool);

impl Id for ParseResultHolderVtable_3<bool> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_2 }
}

pub static PARSE_RESULT_HOLDER_ID_3: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::Int32);

impl Id for ParseResultHolderVtable_3<i32> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_3 }
}

pub static PARSE_RESULT_HOLDER_ID_4: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::OptionalInt32);

impl Id for ParseResultHolderVtable_3<optional<i32>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_4 }
}

pub static PARSE_RESULT_HOLDER_ID_5: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::Double);

impl json_parser::Id for ParseResultHolderVtable<f64> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_5 }
}

pub static PARSE_RESULT_HOLDER_ID_6: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::IntegerLiteral);

impl json_parser::Id for ParseResultHolderVtable<IntegerLiteral> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_6 }
}

pub static PARSE_RESULT_HOLDER_ID_7: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::StdVectorOfString);

impl json_parser::Id for ParseResultHolderVtable<VectorStringAllocator> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_7 }
}

pub static PARSE_RESULT_HOLDER_ID_8: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::DeclarationPtr);

impl json_parser::Id for ParseResultHolderVtable<*mut Declaration> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_8 }
}

pub static PARSE_RESULT_HOLDER_ID_9: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::TypeExpressionPtr);

impl json_parser::Id for ParseResultHolderVtable<*mut TypeExpression> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_9 }
}

pub static PARSE_RESULT_HOLDER_ID_10: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::OptionalTypeExpressionPtr);

impl json_parser::Id for ParseResultHolderVtable<optional<*mut TypeExpression>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_10 }
}

pub static PARSE_RESULT_HOLDER_ID_11: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::TryHandlerPtr);

impl json_parser::Id for ParseResultHolderVtable<*mut TryHandler> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_11 }
}

pub static PARSE_RESULT_HOLDER_ID_12: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::ExpressionPtr);

impl json_parser::Id for ParseResultHolderVtable<*mut Expression> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_12 }
}

pub static PARSE_RESULT_HOLDER_ID_13: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::IdentifierPtr);

impl json_parser::Id for ParseResultHolderVtable<*mut Identifier> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_13 }
}

pub static PARSE_RESULT_HOLDER_ID_14: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::OptionalIdentifierPtr);

impl json_parser::Id for ParseResultHolderVtable<optional<*mut Identifier>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_14 }
}

pub static PARSE_RESULT_HOLDER_ID_15: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::StatementPtr);

impl json_parser::Id for ParseResultHolderVtable<*mut Statement> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_15 }
}

pub static PARSE_RESULT_HOLDER_ID_16: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::NameAndTypeExpression);

impl json_parser::Id for ParseResultHolderVtable<NameAndTypeExpression> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_16 }
}

pub static PARSE_RESULT_HOLDER_ID_17: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::EnumEntry);

impl json_parser::Id for ParseResultHolderVtable<EnumEntry> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_17 }
}

pub static PARSE_RESULT_HOLDER_ID_18: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::StdVectorOfEnumEntry);

impl json_parser::Id for ParseResultHolderVtable<VectorEnumEntry> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_18 }
}

pub static PARSE_RESULT_HOLDER_ID_19: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::NameAndExpression);

impl json_parser::Id for ParseResultHolderVtable<NameAndExpression> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_19 }
}

pub static PARSE_RESULT_HOLDER_ID_20: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::Annotation);

impl json_parser::Id for ParseResultHolderVtable<Annotation> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_20 }
}

pub static PARSE_RESULT_HOLDER_ID_21: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::VectorOfAnnotation);

impl json_parser::Id for ParseResultHolderVtable<VectorAnnotation> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_21 }
}

pub static PARSE_RESULT_HOLDER_ID_22: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::AnnotationParameter);

impl json_parser::Id for ParseResultHolderVtable<AnnotationParameter> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_22 }
}

pub static PARSE_RESULT_HOLDER_ID_23: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::OptionalAnnotationParameter);

impl json_parser::Id for ParseResultHolderAnnotationParameter {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_23 }
}

pub static PARSE_RESULT_HOLDER_ID_24: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::ClassFieldExpression);

impl json_parser::Id for ParseResultHolderVtable<ClassFieldExpression> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_24 }
}

pub static PARSE_RESULT_HOLDER_ID_25: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::StructFieldExpression);

impl json_parser::Id for ParseResultHolderVtable<StructFieldExpression> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_25 }
}

pub static PARSE_RESULT_HOLDER_ID_26: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::BitFieldDeclaration);

impl json_parser::Id for ParseResultHolderVtable<BitFieldDeclaration> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_26 }
}

pub static PARSE_RESULT_HOLDER_ID_27: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::StdVectorOfNameAndTypeExpression);

impl json_parser::Id for ParseResultHolderVtable<VectorNameAndTypeExpression> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_27 }
}

pub static PARSE_RESULT_HOLDER_ID_28: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::ImplicitParameters);

impl json_parser::Id for ParseResultHolderVtable<ImplicitParameters> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_28 }
}

pub static PARSE_RESULT_HOLDER_ID_29: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::OptionalImplicitParameters);

impl json_parser::Id for ParseResultHolderImplicitParameters {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_29 }
}

pub static PARSE_RESULT_HOLDER_ID_30: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::StdVectorOfNameAndExpression);

impl json_parser::Id for ParseResultHolderVtable<VectorNameAndExpression> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_30 }
}

pub static PARSE_RESULT_HOLDER_ID_31: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::StdVectorOfClassFieldExpression);

impl json_parser::Id for ParseResultHolderVtable<VectorClassFieldExpression> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_31 }
}

pub static PARSE_RESULT_HOLDER_ID_32: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::StdVectorOfStructFieldExpression);

impl json_parser::Id for ParseResultHolderVtable<VectorStructFieldExpression> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_32 }
}

pub static PARSE_RESULT_HOLDER_ID_33: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::StdVectorOfBitFieldDeclaration);

impl json_parser::Id for ParseResultHolderVtable<VectorBitFieldDeclaration> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_33 }
}

pub static PARSE_RESULT_HOLDER_ID_34: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::IncrementDecrementOperator);

impl Id for ParseResultHolderVtable_3<IncrementDecrementOperator> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_34 }
}

pub static PARSE_RESULT_HOLDER_ID_35: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::OptionalStdString);

impl json_parser::Id for ParseResultHolderVtable<OptionalStringBasicString> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_35 }
}

pub static PARSE_RESULT_HOLDER_ID_36: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::StdVectorOfStatementPtr);

impl json_parser::Id for ParseResultHolderVtable<VectorStatementPtrAllocator_2> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_36 }
}

pub static PARSE_RESULT_HOLDER_ID_37: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::StdVectorOfDeclarationPtr);

impl json_parser::Id for ParseResultHolderVtable<VectorDeclarationPtrAllocator> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_37 }
}

pub static PARSE_RESULT_HOLDER_ID_38: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::StdVectorOfStdVectorOfDeclarationPtr);

impl json_parser::Id for ParseResultHolderVtable<VectorDeclarationPtrVectorAllocator> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_38 }
}

pub static PARSE_RESULT_HOLDER_ID_39: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::StdVectorOfExpressionPtr);

impl json_parser::Id for ParseResultHolderVtable<VectorExpressionPtrAllocator_2> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_39 }
}

pub static PARSE_RESULT_HOLDER_ID_40: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::ExpressionWithSource);

impl json_parser::Id for ParseResultHolderVtable<ExpressionWithSource> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_40 }
}

pub static PARSE_RESULT_HOLDER_ID_41: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::ParameterList);

impl json_parser::Id for ParseResultHolderVtable<ParameterList> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_41 }
}

pub static PARSE_RESULT_HOLDER_ID_42: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::TypeList);

impl json_parser::Id for ParseResultHolderVtable<VectorTypeExpression> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_42 }
}

pub static PARSE_RESULT_HOLDER_ID_43: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::OptionalTypeList);

pub static PARSE_RESULT_HOLDER_ID_44: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::LabelAndTypes);

impl json_parser::Id for ParseResultHolderVtable<LabelAndTypes> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_44 }
}

pub static PARSE_RESULT_HOLDER_ID_45: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::StdVectorOfLabelAndTypes);

impl json_parser::Id for ParseResultHolderVtable<VectorLabelAndTypes> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_45 }
}

pub static PARSE_RESULT_HOLDER_ID_46: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::StdVectorOfTryHandlerPtr);

impl json_parser::Id for ParseResultHolderVtable<VectorTryHandler> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_46 }
}

pub static PARSE_RESULT_HOLDER_ID_47: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::OptionalStatementPtr);

impl json_parser::Id for ParseResultHolderVtable<optional<*mut Statement>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_47 }
}

pub static PARSE_RESULT_HOLDER_ID_48: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::OptionalExpressionPtr);

impl json_parser::Id for ParseResultHolderVtable<optional<*mut Expression>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_48 }
}

pub static PARSE_RESULT_HOLDER_ID_49: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::TypeswitchCase);

impl json_parser::Id for ParseResultHolderVtable<TypeswitchCase> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_49 }
}

pub static PARSE_RESULT_HOLDER_ID_50: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::StdVectorOfTypeswitchCase);

impl json_parser::Id for ParseResultHolderVtable<VectorTypeswitchCase> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_50 }
}

pub static PARSE_RESULT_HOLDER_ID_51: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::StdVectorOfIdentifierPtr);

pub static PARSE_RESULT_HOLDER_ID_52: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::OptionalClassBody);

impl json_parser::Id for ParseResultHolderVtable<optional<*mut ClassBody>> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_52 }
}

pub static PARSE_RESULT_HOLDER_ID_53: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::GenericParameter);

impl json_parser::Id for ParseResultHolderVtable<GenericParameter> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_53 }
}

pub static PARSE_RESULT_HOLDER_ID_54: rt::Const<ParseResultHolderBaseTypeId> =
    rt::Const::new(ParseResultHolderBaseTypeId::GenericParameters);

impl json_parser::Id for ParseResultHolderVtable<VectorGenericParameter> {
    #[inline(always)]
    unsafe fn value() -> &'static rt::Const<ParseResultHolderBaseTypeId> { &PARSE_RESULT_HOLDER_ID_54 }
}

pub unsafe fn add_global_declarations(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut declarations = rt::room!(VectorDeclarationPtrAllocator);
    ParseResultIterator::next_as_4::<VectorDeclarationPtrAllocator>(&raw mut declarations, child_results);
    let _declarations = rt::guard(&raw mut declarations);
    for declaration in rt::values(
        VectorDeclarationPtrAllocator::begin(&raw mut declarations).__i,
        VectorDeclarationPtrAllocator::end(&raw mut declarations).__i,
    ) {
        VectorDeclarationPtrAllocator::push_back_4(
            Ast::declarations(ContextualVariable::<CurrentAst, Ast>::get()),
            declaration,
        );
    }
    *ret = optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_nullopt_t(NULLOPT);
}

pub unsafe fn naming_convention_error_string(
    type_: *const basic_string<i8>,
    name: *const basic_string<i8>,
    convention: *const basic_string<i8>,
    pos: SourcePosition,
) {
    {
        rt::temp!(t, MessageBuilder);
        MessageBuilder::position(
            {
                lint_string_string(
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

pub unsafe fn naming_convention_error(
    type_: *const basic_string<i8>,
    name: *const Identifier,
    convention: *const basic_string<i8>,
) {
    naming_convention_error_string(type_, &raw const (*name).value, convention, (*name).base.pos);
}

pub unsafe fn lint_generic_parameters(parameters: *const VectorGenericParameter) {
    for parameter in rt::values(
        VectorGenericParameter::begin_const(parameters).__i,
        VectorGenericParameter::end_const(parameters).__i,
    ) {
        if !is_upper_camel_case(<basic_string<i8>>::to_string_view(&raw const (*parameter.name).value)) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                naming_convention_error(
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Generic parameter".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    parameter.name,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_2.p(),
                            c"UpperCamelCase".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    },
                );
            }
        }
    }
}

pub unsafe fn concat_list(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut list_of_lists = rt::room!(VectorDeclarationPtrVectorAllocator);
    ParseResultIterator::next_as_4::<VectorDeclarationPtrVectorAllocator>(&raw mut list_of_lists, child_results);
    let _list_of_lists = rt::guard(&raw mut list_of_lists);
    rt::scoped!(VectorDeclarationPtrAllocator, result = VectorDeclarationPtrAllocator::new());
    for list in rt::each(
        VectorDeclarationPtrVectorAllocator::begin(&raw mut list_of_lists).__i,
        VectorDeclarationPtrVectorAllocator::end(&raw mut list_of_lists).__i,
    ) {
        VectorDeclarationPtrAllocator::insert_with_last_declaration(
            &raw mut result,
            __wrap_iter::<*const *mut Declaration>::from_ptr(VectorDeclarationPtrAllocator::end(&raw mut result)),
            VectorDeclarationPtrAllocator::begin(list),
            VectorDeclarationPtrAllocator::end(list),
        );
    }
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new::<VectorDeclarationPtrAllocator>(
                &mut rt::scoped(VectorDeclarationPtrAllocator::new_move(&raw mut result)).0,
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
        rt::temp!(t, VectorStringAllocator);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, VectorTypeExpression);
        make_node_identifier::<BasicTypeExpression>(
            {
                VectorStringAllocator::construct_copy_3(t.p(), &raw const (*basic).namespace_qualification);
                t.live()
            },
            make_node_identifier_string({
                add_str(t_2.p(), *CONSTEXPR_TYPE_PREFIX.p(), &raw const (*(*basic).name).value);
                t_2.live()
            }),
            {
                VectorTypeExpression::construct_copy_2(t_3.p(), &raw const (*basic).generic_arguments);
                t_3.live()
            },
        ) as *mut TypeExpression
    }
}

pub unsafe fn make_call_identifier_expression(
    callee: *mut IdentifierExpression,
    mut target: optional<*mut Expression>,
    arguments: *mut VectorExpressionPtrAllocator_2,
    otherwise: *const VectorStatementPtrAllocator_2,
) -> *mut Expression {
    rt::scoped!(VectorIdentifier_2, labels = VectorIdentifier_2::new());
    // All IdentifierExpressions are treated as label names and can be directly
    // used as labels identifiers. All other statements in a call's otherwise
    // must create intermediate Labels for the otherwise's statement code.
    let mut label_id_count: usize = 0;
    rt::scoped!(VectorTryHandler, temp_labels = VectorTryHandler::new());
    for statement in rt::values(
        VectorStatementPtrAllocator_2::begin_const(otherwise).__i,
        VectorStatementPtrAllocator_2::end_const(otherwise).__i,
    ) {
        let e: *mut ExpressionStatement = ExpressionStatement::dynamic_cast(statement as *mut AstNode);
        if !e.is_null() {
            let id: *mut IdentifierExpression = IdentifierExpression::dynamic_cast((*e).expression as *mut AstNode);
            if !id.is_null() {
                if !VectorTypeExpression::empty(&raw const (*id).generic_arguments) {
                    {
                        report_error::<*const [i8; 50], *const [i8; 50]>(rt::literal(
                            b"An otherwise label cannot have generic parameters\0",
                        ));
                        return rt::nothing();
                    };
                }
                VectorIdentifier_2::push_back_4(&raw mut labels, (*id).name);
                continue;
            }
        }
        let mut label_name = rt::room!(basic_string<i8>);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            add_move_move(
                &raw mut label_name,
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"__label".as_ptr(), rt::zeroed!(allocator<i8>));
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
        let label_id: *mut Identifier = {
            rt::temp!(t, basic_string<i8>);
            make_node_identifier_string({
                <basic_string<i8>>::construct_copy(t.p(), &raw const label_name);
                t.live()
            })
        };
        (*(label_id as *mut AstNode)).pos = SourcePosition::invalid();
        VectorIdentifier_2::push_back_4(&raw mut labels, label_id);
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
        VectorTryHandler::push_back_4(&raw mut temp_labels, handler);
    }
    // Create nested try-label expression for all of the temporary Labels that
    // were created.
    let mut result: *mut Expression = if target.to_bool() {
        make_node::<
            *mut Expression,
            *mut IdentifierExpression,
            *mut VectorExpressionPtrAllocator_2,
            *mut VectorIdentifier_2,
            CallMethodExpression,
            VectorExpressionPtrAllocator_2,
            VectorIdentifier_2,
        >(
            *optional::<*mut Expression>::deref_mut(&raw mut target),
            callee,
            &mut rt::scoped(VectorExpressionPtrAllocator_2::new_move(arguments)).0,
            &mut rt::scoped(VectorIdentifier_2::new_move(&raw mut labels)).0,
        ) as *mut Expression
    } else {
        make_node_ptr_vector::<IdentifierExpression, Expression, Identifier, CallExpression>(
            callee,
            &mut rt::scoped(VectorExpressionPtrAllocator_2::new_move(arguments)).0,
            &mut rt::scoped(VectorIdentifier_2::new_move(&raw mut labels)).0,
        ) as *mut Expression
    };
    for label in
        rt::values(VectorTryHandler::begin(&raw mut temp_labels).__i, VectorTryHandler::end(&raw mut temp_labels).__i)
    {
        result = make_node_try_label_expression_expression(result, label) as *mut Expression;
    }
    result
}

pub unsafe fn make_call_identifier(
    callee: *mut Identifier,
    generic_arguments: *const VectorTypeExpression,
    arguments: *const VectorExpressionPtrAllocator_2,
    otherwise: *const VectorStatementPtrAllocator_2,
) -> *mut Expression {
    rt::temp!(t, VectorTypeExpression);
    rt::temp!(t_2, VectorExpressionPtrAllocator_2);
    rt::ok!(make_call_identifier_expression(
        make_node_vector::<*mut Identifier, *mut TypeExpression, IdentifierExpression>(callee, {
            VectorTypeExpression::construct_copy_2(t.p(), generic_arguments);
            t.live()
        }),
        optional::<*mut Expression>::from_nullopt_t_nullopt_t_3(NULLOPT),
        {
            VectorExpressionPtrAllocator_2::construct_copy_2(t_2.p(), arguments);
            t_2.live()
        },
        otherwise
    ))
}

pub unsafe fn make_call(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let callee: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let mut args = rt::room!(VectorExpressionPtrAllocator_2);
    ParseResultIterator::next_as_4::<VectorExpressionPtrAllocator_2>(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let mut otherwise = rt::room!(VectorStatementPtrAllocator_2);
    ParseResultIterator::next_as_4::<VectorStatementPtrAllocator_2>(&raw mut otherwise, child_results);
    let _otherwise = rt::guard(&raw mut otherwise);
    let target: *mut IdentifierExpression = IdentifierExpression::cast(callee as *mut AstNode);
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>>(rt::ok!(
                make_call_identifier_expression(
                    target,
                    optional::<*mut Expression>::from_nullopt_t_nullopt_t_3(NULLOPT),
                    &mut rt::scoped(VectorExpressionPtrAllocator_2::new_move(&raw mut args)).0,
                    &raw const otherwise
                )
            )))
            .0,
        )
    };
}

pub unsafe fn make_method_call(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let this_arg: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let callee: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let mut args = rt::room!(VectorExpressionPtrAllocator_2);
    ParseResultIterator::next_as_4::<VectorExpressionPtrAllocator_2>(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let mut otherwise = rt::room!(VectorStatementPtrAllocator_2);
    ParseResultIterator::next_as_4::<VectorStatementPtrAllocator_2>(&raw mut otherwise, child_results);
    let _otherwise = rt::guard(&raw mut otherwise);
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>>(rt::ok!(
                make_call_identifier_expression(
                    make_node_identifier_expression_identifier(callee),
                    optional::<*mut Expression>::from_v_ref(this_arg),
                    &mut rt::scoped(VectorExpressionPtrAllocator_2::new_move(&raw mut args)).0,
                    &raw const otherwise
                )
            )))
            .0,
        )
    };
}

pub unsafe fn make_new_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let clear_padding: bool = ParseResultIterator::next_as_2::<bool>(child_results);
    let type_: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let mut initializers = rt::room!(VectorNameAndExpression);
    ParseResultIterator::next_as_4::<VectorNameAndExpression>(&raw mut initializers, child_results);
    let _initializers = rt::guard(&raw mut initializers);
    let result = make_node_ptr::<TypeExpression, VectorNameAndExpression, bool, NewExpression>(
        type_,
        &mut rt::scoped(VectorNameAndExpression::new_move(&raw mut initializers)).0,
        clear_padding,
    ) as *mut Expression;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_binary_operator(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let left: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let op: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let right: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    *ret = {
        rt::temp!(t, VectorTypeExpression);
        let mut t_2 = rt::room!([*mut Expression; 2]);
        rt::temp!(t_3, VectorExpressionPtrAllocator_2);
        rt::temp!(t_4, VectorStatementPtrAllocator_2);
        rt::temp!(t_5, ParseResult);
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
            *t_5.p() = ParseResult::new_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>>(rt::ok!(
                make_call_identifier(
                    op,
                    {
                        *t.p() = VectorTypeExpression::new();
                        t.live()
                    },
                    {
                        VectorExpressionPtrAllocator_2::construct_from_initializer_list_ptr_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [left, right];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 2,
                            },
                        );
                        t_3.live()
                    },
                    {
                        *t_4.p() = VectorStatementPtrAllocator_2::new();
                        t_4.live()
                    }
                )
            ));
            t_5.live()
        })
    };
}

pub unsafe fn make_intrinsic_call_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let callee: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let mut generic_arguments = rt::room!(VectorTypeExpression);
    ParseResultIterator::next_as_4::<VectorTypeExpression>(&raw mut generic_arguments, child_results);
    let _generic_arguments = rt::guard(&raw mut generic_arguments);
    let mut args = rt::room!(VectorExpressionPtrAllocator_2);
    ParseResultIterator::next_as_4::<VectorExpressionPtrAllocator_2>(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let result = make_node_ptr_vector::<Identifier, TypeExpression, Expression, IntrinsicCallExpression>(
        callee,
        &mut rt::scoped(VectorTypeExpression::new_move(&raw mut generic_arguments)).0,
        &mut rt::scoped(VectorExpressionPtrAllocator_2::new_move(&raw mut args)).0,
    ) as *mut Expression;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_unary_operator(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let op: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let e: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    *ret = {
        rt::temp!(t, VectorTypeExpression);
        let mut t_2 = rt::room!([*mut Expression; 1]);
        rt::temp!(t_3, VectorExpressionPtrAllocator_2);
        rt::temp!(t_4, VectorStatementPtrAllocator_2);
        rt::temp!(t_5, ParseResult);
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
            *t_5.p() = ParseResult::new_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>>(rt::ok!(
                make_call_identifier(
                    op,
                    {
                        *t.p() = VectorTypeExpression::new();
                        t.live()
                    },
                    {
                        VectorExpressionPtrAllocator_2::construct_from_initializer_list_ptr_initializer_list(
                            t_3.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_2 = [e];
                                    &raw const t_2
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_3.live()
                    },
                    {
                        *t_4.p() = VectorStatementPtrAllocator_2::new();
                        t_4.live()
                    }
                )
            ));
            t_5.live()
        })
    };
}

pub unsafe fn make_spread_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let spreadee: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let result = make_node_spread_expression(spreadee) as *mut Expression;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_implicit_parameter_list(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let kind: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let mut parameters = rt::room!(VectorNameAndTypeExpression);
    ParseResultIterator::next_as_4::<VectorNameAndTypeExpression>(&raw mut parameters, child_results);
    let _parameters = rt::guard(&raw mut parameters);
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new::<ImplicitParameters>(
                &mut rt::scoped(ImplicitParameters {
                    kind,
                    parameters: VectorNameAndTypeExpression::new_move(&raw mut parameters),
                })
                .0,
            ))
            .0,
        )
    };
}

pub unsafe fn add_parameter(parameter_list: *mut ParameterList, param: *const NameAndTypeExpression) {
    if !is_lower_camel_case(<basic_string<i8>>::to_string_view(&raw const (*(*param).name).value)) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            naming_convention_error(
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"Parameter".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                (*param).name,
                {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"lowerCamelCase".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
            );
        }
    }
    VectorIdentifier_2::push_back_4(&raw mut (*parameter_list).names, (*param).name);
    VectorTypeExpression::push_back_4(&raw mut (*parameter_list).types, (*param).type_);
}

pub unsafe fn make_parameter_list_no_has_varargs_no_has_explicit_parameter_names(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut implicit_params = rt::room!(optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters>);
    ParseResultIterator::next_as_3::<optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters>>(
        &raw mut implicit_params,
        child_results,
    );
    let _implicit_params = rt::guard(&raw mut implicit_params);
    rt::local!(result, ParameterList);
    ParameterList::construct(result);
    let _result = rt::guard(result);
    (*result).has_varargs = false;
    (*result).implicit_count = 0;
    (*result).implicit_kind = ImplicitKind::NoImplicit;
    if optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::to_bool(&raw const implicit_params) {
        (*result).implicit_count = VectorNameAndTypeExpression::size(
            &raw const (*optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::arrow_mut_2(
                &raw mut implicit_params,
            ))
            .parameters,
        );
        if eq_str(
            &raw const (*(*optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::arrow_mut_2(
                &raw mut implicit_params,
            ))
            .kind)
                .value,
            c"implicit".as_ptr(),
        ) {
            (*result).implicit_kind = ImplicitKind::Implicit;
        } else {
            (*result).implicit_kind = ImplicitKind::JSImplicit;
        }
        (*result).implicit_kind_pos =
            (*(*optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::arrow_mut_2(
                &raw mut implicit_params,
            ))
            .kind)
                .base
                .pos;
        let range = &raw mut (*optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::arrow_mut_2(
            &raw mut implicit_params,
        ))
        .parameters;
        for implicit_param in
            rt::each(VectorNameAndTypeExpression::begin(range).__i, VectorNameAndTypeExpression::end(range).__i)
        {
            add_parameter(result, implicit_param);
        }
    }
    {
        let mut explicit_types = rt::room!(VectorTypeExpression);
        ParseResultIterator::next_as_4::<VectorTypeExpression>(&raw mut explicit_types, child_results);
        let _explicit_types = rt::guard(&raw mut explicit_types);
        for explicit_type in rt::values(
            VectorTypeExpression::begin(&raw mut explicit_types).__i,
            VectorTypeExpression::end(&raw mut explicit_types).__i,
        ) {
            VectorTypeExpression::push_back_4(&raw mut (*result).types, explicit_type);
        }
    }
    *ret = {
        rt::temp!(t, ParameterList);
        rt::temp!(t_2, ParseResult);
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
            *t_2.p() = ParseResult::new_3::<ParameterList>({
                ParameterList::construct_move(t.p(), result);
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn make_parameter_list_no_has_varargs_has_explicit_parameter_names(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut implicit_params = rt::room!(optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters>);
    ParseResultIterator::next_as_3::<optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters>>(
        &raw mut implicit_params,
        child_results,
    );
    let _implicit_params = rt::guard(&raw mut implicit_params);
    rt::local!(result, ParameterList);
    ParameterList::construct(result);
    let _result = rt::guard(result);
    (*result).has_varargs = false;
    (*result).implicit_count = 0;
    (*result).implicit_kind = ImplicitKind::NoImplicit;
    if optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::to_bool(&raw const implicit_params) {
        (*result).implicit_count = VectorNameAndTypeExpression::size(
            &raw const (*optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::arrow_mut_2(
                &raw mut implicit_params,
            ))
            .parameters,
        );
        if eq_str(
            &raw const (*(*optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::arrow_mut_2(
                &raw mut implicit_params,
            ))
            .kind)
                .value,
            c"implicit".as_ptr(),
        ) {
            (*result).implicit_kind = ImplicitKind::Implicit;
        } else {
            (*result).implicit_kind = ImplicitKind::JSImplicit;
        }
        (*result).implicit_kind_pos =
            (*(*optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::arrow_mut_2(
                &raw mut implicit_params,
            ))
            .kind)
                .base
                .pos;
        let range = &raw mut (*optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::arrow_mut_2(
            &raw mut implicit_params,
        ))
        .parameters;
        for implicit_param in
            rt::each(VectorNameAndTypeExpression::begin(range).__i, VectorNameAndTypeExpression::end(range).__i)
        {
            add_parameter(result, implicit_param);
        }
    }
    {
        let mut explicit_params = rt::room!(VectorNameAndTypeExpression);
        ParseResultIterator::next_as_4::<VectorNameAndTypeExpression>(&raw mut explicit_params, child_results);
        let _explicit_params = rt::guard(&raw mut explicit_params);
        rt::local!(arguments_variable, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(arguments_variable, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        let _arguments_variable = rt::guard(arguments_variable);
        for param in rt::each(
            VectorNameAndTypeExpression::begin(&raw mut explicit_params).__i,
            VectorNameAndTypeExpression::end(&raw mut explicit_params).__i,
        ) {
            add_parameter(result, param);
        }
        <basic_string<i8>>::assign_str_str_2(&raw mut (*result).arguments_variable, arguments_variable);
    }
    *ret = {
        rt::temp!(t, ParameterList);
        rt::temp!(t_2, ParseResult);
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
            *t_2.p() = ParseResult::new_3::<ParameterList>({
                ParameterList::construct_move(t.p(), result);
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn make_parameter_list_has_varargs_no_has_explicit_parameter_names(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut implicit_params = rt::room!(optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters>);
    ParseResultIterator::next_as_3::<optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters>>(
        &raw mut implicit_params,
        child_results,
    );
    let _implicit_params = rt::guard(&raw mut implicit_params);
    rt::local!(result, ParameterList);
    ParameterList::construct(result);
    let _result = rt::guard(result);
    (*result).has_varargs = true;
    (*result).implicit_count = 0;
    (*result).implicit_kind = ImplicitKind::NoImplicit;
    if optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::to_bool(&raw const implicit_params) {
        (*result).implicit_count = VectorNameAndTypeExpression::size(
            &raw const (*optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::arrow_mut_2(
                &raw mut implicit_params,
            ))
            .parameters,
        );
        if eq_str(
            &raw const (*(*optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::arrow_mut_2(
                &raw mut implicit_params,
            ))
            .kind)
                .value,
            c"implicit".as_ptr(),
        ) {
            (*result).implicit_kind = ImplicitKind::Implicit;
        } else {
            (*result).implicit_kind = ImplicitKind::JSImplicit;
        }
        (*result).implicit_kind_pos =
            (*(*optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::arrow_mut_2(
                &raw mut implicit_params,
            ))
            .kind)
                .base
                .pos;
        let range = &raw mut (*optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::arrow_mut_2(
            &raw mut implicit_params,
        ))
        .parameters;
        for implicit_param in
            rt::each(VectorNameAndTypeExpression::begin(range).__i, VectorNameAndTypeExpression::end(range).__i)
        {
            add_parameter(result, implicit_param);
        }
    }
    {
        let mut explicit_types = rt::room!(VectorTypeExpression);
        ParseResultIterator::next_as_4::<VectorTypeExpression>(&raw mut explicit_types, child_results);
        let _explicit_types = rt::guard(&raw mut explicit_types);
        for explicit_type in rt::values(
            VectorTypeExpression::begin(&raw mut explicit_types).__i,
            VectorTypeExpression::end(&raw mut explicit_types).__i,
        ) {
            VectorTypeExpression::push_back_4(&raw mut (*result).types, explicit_type);
        }
    }
    *ret = {
        rt::temp!(t, ParameterList);
        rt::temp!(t_2, ParseResult);
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
            *t_2.p() = ParseResult::new_3::<ParameterList>({
                ParameterList::construct_move(t.p(), result);
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn make_parameter_list_has_varargs_has_explicit_parameter_names(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut implicit_params = rt::room!(optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters>);
    ParseResultIterator::next_as_3::<optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters>>(
        &raw mut implicit_params,
        child_results,
    );
    let _implicit_params = rt::guard(&raw mut implicit_params);
    rt::local!(result, ParameterList);
    ParameterList::construct(result);
    let _result = rt::guard(result);
    (*result).has_varargs = true;
    (*result).implicit_count = 0;
    (*result).implicit_kind = ImplicitKind::NoImplicit;
    if optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::to_bool(&raw const implicit_params) {
        (*result).implicit_count = VectorNameAndTypeExpression::size(
            &raw const (*optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::arrow_mut_2(
                &raw mut implicit_params,
            ))
            .parameters,
        );
        if eq_str(
            &raw const (*(*optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::arrow_mut_2(
                &raw mut implicit_params,
            ))
            .kind)
                .value,
            c"implicit".as_ptr(),
        ) {
            (*result).implicit_kind = ImplicitKind::Implicit;
        } else {
            (*result).implicit_kind = ImplicitKind::JSImplicit;
        }
        (*result).implicit_kind_pos =
            (*(*optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::arrow_mut_2(
                &raw mut implicit_params,
            ))
            .kind)
                .base
                .pos;
        let range = &raw mut (*optional_2::<ImplicitParameters, OptionalMoveBaseImplicitParameters>::arrow_mut_2(
            &raw mut implicit_params,
        ))
        .parameters;
        for implicit_param in
            rt::each(VectorNameAndTypeExpression::begin(range).__i, VectorNameAndTypeExpression::end(range).__i)
        {
            add_parameter(result, implicit_param);
        }
    }
    {
        let mut explicit_params = rt::room!(VectorNameAndTypeExpression);
        ParseResultIterator::next_as_4::<VectorNameAndTypeExpression>(&raw mut explicit_params, child_results);
        let _explicit_params = rt::guard(&raw mut explicit_params);
        rt::local!(arguments_variable, basic_string<i8>);
        <basic_string<i8>>::construct_with_s(arguments_variable, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
        let _arguments_variable = rt::guard(arguments_variable);
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::assign_move(arguments_variable, {
                ParseResultIterator::next_as_3::<basic_string<i8>>(t.p(), child_results);
                t.live()
            });
        }
        for param in rt::each(
            VectorNameAndTypeExpression::begin(&raw mut explicit_params).__i,
            VectorNameAndTypeExpression::end(&raw mut explicit_params).__i,
        ) {
            add_parameter(result, param);
        }
        <basic_string<i8>>::assign_str_str_2(&raw mut (*result).arguments_variable, arguments_variable);
    }
    *ret = {
        rt::temp!(t, ParameterList);
        rt::temp!(t_2, ParseResult);
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
            *t_2.p() = ParseResult::new_3::<ParameterList>({
                ParameterList::construct_move(t.p(), result);
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn make_assert_statement(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(kind_string, basic_string<i8>);
    <basic_string<i8>>::construct_copy(
        kind_string,
        &raw const (*ParseResultIterator::next_as::<*mut Identifier>(child_results)).value,
    );
    let _kind_string = rt::guard(kind_string);
    let mut expr_with_source = rt::room!(ExpressionWithSource);
    ParseResultIterator::next_as_3::<ExpressionWithSource>(&raw mut expr_with_source, child_results);
    let _expr_with_source = rt::guard(&raw mut expr_with_source);
    let mut kind = AssertKind::Dcheck;
    if eq_str(kind_string, c"dcheck".as_ptr()) {
        kind = AssertKind::Dcheck;
    } else if eq_str(kind_string, c"check".as_ptr()) {
        kind = AssertKind::Check;
    } else if eq_str(kind_string, c"sbxcheck".as_ptr()) {
        kind = AssertKind::SbxCheck;
    } else if eq_str(kind_string, c"static_assert".as_ptr()) {
        kind = AssertKind::StaticAssert;
    } else {
        unreachable!();
    }
    let result: *mut Statement = {
        rt::temp!(t, basic_string<i8>);
        make_node_ptr_3::<AssertKind, Expression, AssertStatement>(kind, expr_with_source.expression, {
            <basic_string<i8>>::construct_copy(t.p(), &raw const expr_with_source.source);
            t.live()
        }) as *mut Statement
    };
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolderVtable<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_debug_statement(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(kind, basic_string<i8>);
    <basic_string<i8>>::construct_copy(
        kind,
        &raw const (*ParseResultIterator::next_as::<*mut Identifier>(child_results)).value,
    );
    let _kind = rt::guard(kind);
    let result = make_node_debug_statement(if eq_str(kind, c"unreachable".as_ptr()) {
        DebugStatementKind::Unreachable
    } else {
        DebugStatementKind::Debug
    }) as *mut Statement;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolderVtable<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn deprecated_make_void_type(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    {
        rt::temp!(t, MessageBuilder);
        error::<*const [i8; 56], *const [i8; 56]>(
            t.p(),
            rt::literal(b"Default void return types are deprecated. Add `: void`.\0"),
        );
        t.live();
    }
    let result = make_node_identifier::<BasicTypeExpression>(
        &mut rt::scoped(VectorStringAllocator::new()).0,
        make_node_identifier_str(c"void".as_ptr()),
        &mut rt::scoped(VectorTypeExpression::new()).0,
    ) as *mut TypeExpression;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut TypeExpression, ParseResultHolderVtable<*mut TypeExpression>>(
                result,
            ))
            .0,
        )
    };
}

pub unsafe fn make_external_macro(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
    let transitioning: bool = ParseResultIterator::next_as_2::<bool>(child_results);
    let mut operator_name = rt::room!(OptionalStringBasicString);
    ParseResultIterator::next_as_optional::<basic_string<i8>>(&raw mut operator_name, child_results);
    let _operator_name = rt::guard(&raw mut operator_name);
    let mut external_assembler_name = rt::room!(OptionalStringBasicString);
    ParseResultIterator::next_as_optional::<basic_string<i8>>(&raw mut external_assembler_name, child_results);
    let _external_assembler_name = rt::guard(&raw mut external_assembler_name);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let mut generic_parameters = rt::room!(VectorGenericParameter);
    ParseResultIterator::next_as_4::<VectorGenericParameter>(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    lint_generic_parameters(&raw const generic_parameters);
    let mut args = rt::room!(ParameterList);
    ParseResultIterator::next_as_3::<ParameterList>(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let return_type: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let mut labels = rt::room!(VectorLabelAndTypes);
    ParseResultIterator::next_as_4::<VectorLabelAndTypes>(&raw mut labels, child_results);
    let _labels = rt::guard(&raw mut labels);
    rt::scoped!(VectorDeclarationPtrAllocator, result = VectorDeclarationPtrAllocator::new());
    if enabled {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, OptionalStringBasicString);
            rt::temp!(t_3, ParameterList);
            rt::temp!(t_4, VectorLabelAndTypes);
            VectorDeclarationPtrAllocator::assign_initializer_list_initializer_list(
                &raw mut result,
                initializer_list::<*mut Declaration> {
                    __begin: &[make_node_external_macro_declaration(
                        transitioning,
                        {
                            if OptionalStringBasicString::to_bool(&raw const external_assembler_name) {
                                <basic_string<i8>>::construct_copy(
                                    t.p(),
                                    OptionalStringBasicString::deref_mut(&raw mut external_assembler_name),
                                );
                            } else {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"CodeStubAssembler".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t.live()
                        },
                        name,
                        {
                            OptionalStringBasicString::construct_copy(t_2.p(), &raw const operator_name);
                            t_2.live()
                        },
                        {
                            ParameterList::construct_copy(t_3.p(), &raw const args);
                            t_3.live()
                        },
                        return_type,
                        {
                            *t_4.p() = VectorLabelAndTypes::new_move(&raw mut labels);
                            t_4.live()
                        },
                    ) as *mut Declaration] as *const [*mut Declaration; 1]
                        as *const *mut Declaration,
                    __size: 1,
                },
            );
        }
    }
    if !VectorGenericParameter::empty(&raw const generic_parameters) {
        {
            rt::temp!(t, MessageBuilder);
            error::<*const [i8; 37], *const [i8; 37]>(t.p(), rt::literal(b"External builtins cannot be generic.\0"));
            t.live();
        }
    }
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new::<VectorDeclarationPtrAllocator>(
                &mut rt::scoped(VectorDeclarationPtrAllocator::new_move(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_intrinsic_declaration(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let mut generic_parameters = rt::room!(VectorGenericParameter);
    ParseResultIterator::next_as_4::<VectorGenericParameter>(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    lint_generic_parameters(&raw const generic_parameters);
    let mut args = rt::room!(ParameterList);
    ParseResultIterator::next_as_3::<ParameterList>(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let return_type: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let body: optional<*mut Statement> = ParseResultIterator::next_as::<optional<*mut Statement>>(child_results);
    let declaration: *mut CallableDeclaration = if body.to_bool() {
        {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, ParameterList);
            rt::temp!(t_3, VectorLabelAndTypes);
            make_node_torque_macro_declaration::<optional<*mut Statement>>(
                false,
                name,
                {
                    *t.p() = OptionalStringBasicString::new();
                    t.live()
                },
                {
                    ParameterList::construct_copy(t_2.p(), &raw const args);
                    t_2.live()
                },
                return_type,
                {
                    *t_3.p() = VectorLabelAndTypes::new();
                    t_3.live()
                },
                false,
                false,
                body,
            ) as *mut CallableDeclaration
        }
    } else {
        {
            rt::temp!(t, ParameterList);
            make_node_ptr::<Identifier, ParameterList, *mut TypeExpression, IntrinsicDeclaration>(
                name,
                {
                    ParameterList::construct_copy(t.p(), &raw const args);
                    t.live()
                },
                return_type,
            ) as *mut CallableDeclaration
        }
    };
    let mut result = declaration as *mut Declaration;
    if !VectorGenericParameter::empty(&raw const generic_parameters) {
        result = make_node_3::<VectorGenericParameter, *mut CallableDeclaration, GenericCallableDeclaration>(
            &mut rt::scoped(VectorGenericParameter::new_move(&raw mut generic_parameters)).0,
            declaration,
        ) as *mut Declaration;
    }
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Declaration, ParseResultHolderVtable<*mut Declaration>>(result))
                .0,
        )
    };
}

pub unsafe fn has_annotation(
    child_results: *mut ParseResultIterator,
    mut annotation: *const i8,
    mut declaration: *const i8,
) -> bool {
    let mut annotations = rt::room!(VectorAnnotation);
    ParseResultIterator::next_as_4::<VectorAnnotation>(&raw mut annotations, child_results);
    let _annotations = rt::guard(&raw mut annotations);
    if !VectorAnnotation::empty(&raw const annotations) {
        if VectorAnnotation::size(&raw const annotations) > 1
            || !eq_str(&raw const (*(*VectorAnnotation::index(&raw mut annotations, 0)).name).value, annotation)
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
        SetStringString::destroy_6(&raw mut (*this).set);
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

        let mut list = rt::room!(VectorAnnotation);
        ParseResultIterator::next_as_4::<VectorAnnotation>(&raw mut list, iter);
        let _list = rt::guard(&raw mut list);
        for a in rt::each(VectorAnnotation::begin(&raw mut list).__i, VectorAnnotation::end(&raw mut list).__i) {
            if OptionalStorageBaseAnnotationParameter::has_value_2(&raw const (*a).param.base.base.base.base.base) {
                if eq_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(
                    SetStringString::find_const_string(allowed_with_param, &raw const (*(*a).name).value),
                    SetStringString::end_const(allowed_with_param),
                ) {
                    let mut error_message: *const i8 =
                        if eq_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(
                            SetStringString::find_const_string(allowed_without_param, &raw const (*(*a).name).value),
                            SetStringString::end_const(allowed_without_param),
                        ) {
                            c" is not allowed here".as_ptr()
                        } else {
                            c" cannot have parameter here".as_ptr()
                        };
                    {
                        rt::temp!(t, MessageBuilder);
                        MessageBuilder::position(
                            {
                                lint_3::<12, *mut basic_string<i8>, *mut *const i8>(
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
                if {
                    rt::temp!(t, pair<AnnotationParameter, SourcePosition>);
                    rt::temp!(t_2, PairStringBasicStringConstAnnotationParameter);
                    !MapAnnotationParameter::insert_string_2::<UniquePtrStringValueTypeTreeNodeAnnotationParameter>(
                        &raw mut (*this).map,
                        {
                            PairStringBasicStringConstAnnotationParameter::construct_with_t1_string_basic_string_const(
                                t_2.p(),
                                &raw const (*(*a).name).value,
                                {
                                    pair::<AnnotationParameter, SourcePosition>::construct_with_u1_3::<
                                        *const AnnotationParameter,
                                    >(
                                        t.p(),
                                        optional_2::<AnnotationParameter, OptionalMoveBaseAnnotationParameter>::deref(
                                            &raw const (*a).param,
                                        ),
                                        &raw mut (*(*a).name).base.pos,
                                    );
                                    t.live()
                                },
                            );
                            t_2.live()
                        },
                    )
                    .second
                } {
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
                if eq_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(
                    SetStringString::find_const_string(allowed_without_param, &raw const (*(*a).name).value),
                    SetStringString::end_const(allowed_without_param),
                ) {
                    let mut error_message: *const i8 =
                        if eq_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(
                            SetStringString::find_const_string(allowed_with_param, &raw const (*(*a).name).value),
                            SetStringString::end_const(allowed_with_param),
                        ) {
                            c" is not allowed here".as_ptr()
                        } else {
                            c" requires a parameter here".as_ptr()
                        };
                    {
                        rt::temp!(t, MessageBuilder);
                        MessageBuilder::position(
                            {
                                lint_3::<12, *mut basic_string<i8>, *mut *const i8>(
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
                if !SetStringString::insert_string(&raw mut (*this).set, &raw const (*(*a).name).value).second {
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
    pub unsafe fn contains(this: *const Self, s: *const basic_string<i8>) -> bool {
        ne_tree_const_iterator::<basic_string<i8>, TreeNodeI8CharTraitsString>(
            SetStringString::find_const_string(&raw const (*this).set, s),
            SetStringString::end_const(&raw const (*this).set),
        )
    }

    #[inline]
    pub unsafe fn get_string_param(ret: *mut OptionalStringBasicString, this: *const Self, s: *const basic_string<i8>) {
        let it: __map_const_iterator<TreeConstIteratorStringValueTypeAnnotationParameter> =
            MapAnnotationParameter::find_const_string(&raw const (*this).map, s);
        if map::eq_tree_const_iterator::<
            basic_string<i8>,
            pair<AnnotationParameter, SourcePosition>,
            __tree_node<ValueTypeAnnotationParameter, PairStringBasicStringConstAnnotationParameter>,
        >(it, MapAnnotationParameter::end_const(&raw const (*this).map))
        {
            *ret = OptionalStringBasicString::new();
            return;
        }
        if (*__map_const_iterator::<TreeConstIteratorStringValueTypeAnnotationParameter>::arrow(&raw const it))
            .second
            .first
            .is_int
        {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_6::<12, *const basic_string<i8>, 44, *const basic_string<i8>>(
                            t.p(),
                            rt::literal(b"Annotation \0"),
                            s,
                            rt::literal(b" requires a string parameter but has an int\0"),
                        );
                        t.live()
                    },
                    (*__map_const_iterator::<TreeConstIteratorStringValueTypeAnnotationParameter>::arrow(
                        &raw const it,
                    ))
                    .second
                    .second,
                );
            }
        }
        OptionalStringBasicString::construct_from_v_3(
            ret,
            &raw const (*__map_const_iterator::<TreeConstIteratorStringValueTypeAnnotationParameter>::arrow(
                &raw const it,
            ))
            .second
            .first
            .string_value,
        );
    }

    #[inline]
    pub unsafe fn get_int_param(this: *const Self, s: *const basic_string<i8>) -> optional<i32> {
        let it: __map_const_iterator<TreeConstIteratorStringValueTypeAnnotationParameter> =
            MapAnnotationParameter::find_const_string(&raw const (*this).map, s);
        if map::eq_tree_const_iterator::<
            basic_string<i8>,
            pair<AnnotationParameter, SourcePosition>,
            __tree_node<ValueTypeAnnotationParameter, PairStringBasicStringConstAnnotationParameter>,
        >(it, MapAnnotationParameter::end_const(&raw const (*this).map))
        {
            return optional::<i32>::new_2();
        }
        if !(*__map_const_iterator::<TreeConstIteratorStringValueTypeAnnotationParameter>::arrow(&raw const it))
            .second
            .first
            .is_int
        {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error_i8_6::<12, *const basic_string<i8>, 44, *const basic_string<i8>>(
                            t.p(),
                            rt::literal(b"Annotation \0"),
                            s,
                            rt::literal(b" requires an int parameter but has a string\0"),
                        );
                        t.live()
                    },
                    (*__map_const_iterator::<TreeConstIteratorStringValueTypeAnnotationParameter>::arrow(
                        &raw const it,
                    ))
                    .second
                    .second,
                );
            }
        }
        optional::from_v_2(
            (*__map_const_iterator::<TreeConstIteratorStringValueTypeAnnotationParameter>::arrow(&raw const it))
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

pub unsafe fn make_torque_macro_declaration(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, [basic_string<i8>; 2]);
        rt::temp!(t_2, SetStringString);
        rt::temp!(t_3, [basic_string<i8>; 2]);
        rt::temp!(t_4, SetStringString);
        AnnotationSet::construct(
            annotations,
            child_results,
            {
                SetStringString::construct_with_il_string(
                    t_2.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    *ANNOTATION_EXPORT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    *ANNOTATION_SUPPORTS_TSA.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                    rt::zeroed!(less<basic_string<i8>>),
                );
                t_2.live()
            },
            {
                SetStringString::construct_with_il_string(
                    t_4.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            {
                                let a = t_3.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(a, *ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    *ANNOTATION_IFNOT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t_3.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                    rt::zeroed!(less<basic_string<i8>>),
                );
                t_4.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let enabled: bool = rt::ok!(process_if_annotation(annotations));
    let export_to_csa: bool = {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::contains(annotations, {
            <basic_string<i8>>::construct_with_s(t.p(), *ANNOTATION_EXPORT.p(), rt::zeroed!(allocator<i8>));
            t.live()
        })
    };
    let supports_tsa: bool = {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::contains(annotations, {
            <basic_string<i8>>::construct_with_s(t.p(), *ANNOTATION_SUPPORTS_TSA.p(), rt::zeroed!(allocator<i8>));
            t.live()
        })
    };
    let transitioning: bool = ParseResultIterator::next_as_2::<bool>(child_results);
    let mut operator_name = rt::room!(OptionalStringBasicString);
    ParseResultIterator::next_as_optional::<basic_string<i8>>(&raw mut operator_name, child_results);
    let _operator_name = rt::guard(&raw mut operator_name);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    if !is_upper_camel_case(<basic_string<i8>>::to_string_view(&raw const (*name).value)) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            naming_convention_error(
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"Macro".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                name,
                {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"UpperCamelCase".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
            );
        }
    }
    let mut generic_parameters = rt::room!(VectorGenericParameter);
    ParseResultIterator::next_as_4::<VectorGenericParameter>(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    lint_generic_parameters(&raw const generic_parameters);
    let mut args = rt::room!(ParameterList);
    ParseResultIterator::next_as_3::<ParameterList>(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let return_type: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let mut labels = rt::room!(VectorLabelAndTypes);
    ParseResultIterator::next_as_4::<VectorLabelAndTypes>(&raw mut labels, child_results);
    let _labels = rt::guard(&raw mut labels);
    let body: optional<*mut Statement> = ParseResultIterator::next_as::<optional<*mut Statement>>(child_results);
    rt::scoped!(VectorDeclarationPtrAllocator, result = VectorDeclarationPtrAllocator::new());
    if enabled {
        let declaration: *mut CallableDeclaration = {
            rt::temp!(t, OptionalStringBasicString);
            rt::temp!(t_2, ParameterList);
            rt::temp!(t_3, VectorLabelAndTypes);
            make_node_torque_macro_declaration::<optional<*mut Statement>>(
                transitioning,
                name,
                {
                    OptionalStringBasicString::construct_copy(t.p(), &raw const operator_name);
                    t.live()
                },
                {
                    ParameterList::construct_copy(t_2.p(), &raw const args);
                    t_2.live()
                },
                return_type,
                {
                    *t_3.p() = VectorLabelAndTypes::new_move(&raw mut labels);
                    t_3.live()
                },
                export_to_csa,
                supports_tsa,
                body,
            ) as *mut CallableDeclaration
        };
        VectorDeclarationPtrAllocator::assign_initializer_list_initializer_list(
            &raw mut result,
            initializer_list::<*mut Declaration> {
                __begin: &[declaration as *mut Declaration] as *const [*mut Declaration; 1] as *const *mut Declaration,
                __size: 1,
            },
        );
        if VectorGenericParameter::empty(&raw const generic_parameters) {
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
            VectorDeclarationPtrAllocator::assign_initializer_list_initializer_list(
                &raw mut result,
                initializer_list::<*mut Declaration> {
                    __begin: &[
                        make_node_3::<VectorGenericParameter, *mut CallableDeclaration, GenericCallableDeclaration>(
                            &mut rt::scoped(VectorGenericParameter::new_move(&raw mut generic_parameters)).0,
                            declaration,
                        ) as *mut Declaration,
                    ] as *const [*mut Declaration; 1] as *const *mut Declaration,
                    __size: 1,
                },
            );
        }
    }
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new::<VectorDeclarationPtrAllocator>(
                &mut rt::scoped(VectorDeclarationPtrAllocator::new_move(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_const_declaration(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    if !is_valid_namespace_const_name(<basic_string<i8>>::to_string_view(&raw const (*name).value)) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            naming_convention_error(
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"Constant".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                name,
                {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"kUpperCamelCase".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
            );
        }
    }
    let type_: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let expression: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    rt::scoped!(VectorDeclarationPtrAllocator, result = VectorDeclarationPtrAllocator::new());
    if enabled {
        VectorDeclarationPtrAllocator::assign_initializer_list_initializer_list(
            &raw mut result,
            initializer_list::<*mut Declaration> {
                __begin: &[make_node_ptr_2::<Identifier, *mut TypeExpression, *mut Expression, ConstDeclaration>(
                    name, type_, expression,
                ) as *mut Declaration] as *const [*mut Declaration; 1]
                    as *const *mut Declaration,
                __size: 1,
            },
        );
    }
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new::<VectorDeclarationPtrAllocator>(
                &mut rt::scoped(VectorDeclarationPtrAllocator::new_move(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_extern_const_declaration(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let type_: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let mut literal = rt::room!(basic_string<i8>);
    ParseResultIterator::next_as_3::<basic_string<i8>>(&raw mut literal, child_results);
    let _literal = rt::guard(&raw mut literal);
    let result: *mut Declaration = {
        rt::temp!(t, basic_string<i8>);
        make_node_ptr_3::<*mut Identifier, TypeExpression, ExternConstDeclaration>(name, type_, {
            <basic_string<i8>>::construct_move(t.p(), &raw mut literal);
            t.live()
        }) as *mut Declaration
    };
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Declaration, ParseResultHolderVtable<*mut Declaration>>(result))
                .0,
        )
    };
}

pub unsafe fn make_type_alias_declaration(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let type_: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    rt::scoped!(VectorDeclarationPtrAllocator, result = VectorDeclarationPtrAllocator::new());
    if enabled {
        VectorDeclarationPtrAllocator::assign_initializer_list_initializer_list(
            &raw mut result,
            initializer_list::<*mut Declaration> {
                __begin: &[make_node_type_alias_declaration(name, type_) as *mut Declaration]
                    as *const [*mut Declaration; 1] as *const *mut Declaration,
                __size: 1,
            },
        );
    }
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new::<VectorDeclarationPtrAllocator>(
                &mut rt::scoped(VectorDeclarationPtrAllocator::new_move(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_abstract_type_declaration(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let use_parent_type_checker: bool =
        has_annotation(child_results, *ANNOTATION_USE_PARENT_TYPE_CHECKER.p(), c"abstract type".as_ptr());
    let transient: bool = ParseResultIterator::next_as_2::<bool>(child_results);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    if !is_valid_type_name(&raw const (*name).value) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            naming_convention_error(
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"Type".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                name,
                {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"UpperCamelCase".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
            );
        }
    }
    let mut generic_parameters = rt::room!(VectorGenericParameter);
    ParseResultIterator::next_as_4::<VectorGenericParameter>(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    let mut extends: optional<*mut TypeExpression> =
        ParseResultIterator::next_as::<optional<*mut TypeExpression>>(child_results);
    let mut generates = rt::room!(OptionalStringBasicString);
    ParseResultIterator::next_as_optional::<basic_string<i8>>(&raw mut generates, child_results);
    let _generates = rt::guard(&raw mut generates);
    let mut flags: Flags<AbstractTypeFlag, i32> =
        <Flags<AbstractTypeFlag, i32>>::from_flag_abstract_type_flag(AbstractTypeFlag::None);
    if transient {
        <Flags<AbstractTypeFlag, i32>>::bitor_assign(&raw mut flags, AbstractTypeFlag::Transient);
    }
    if use_parent_type_checker {
        <Flags<AbstractTypeFlag, i32>>::bitor_assign(&raw mut flags, AbstractTypeFlag::UseParentTypeChecker);
    }
    let type_decl: *mut TypeDeclaration = {
        rt::temp!(t, OptionalStringBasicString);
        make_node::<
            *mut Identifier,
            Flags<AbstractTypeFlag, i32>,
            optional<*mut TypeExpression>,
            *mut OptionalStringBasicString,
            AbstractTypeDeclaration,
            optional<*mut TypeExpression>,
            OptionalStringBasicString,
        >(name, flags, extends, {
            OptionalStringBasicString::construct_move(t.p(), &raw mut generates);
            t.live()
        }) as *mut TypeDeclaration
    };
    let mut decl = type_decl as *mut Declaration;
    if !VectorGenericParameter::empty(&raw const generic_parameters) {
        {
            rt::temp!(t, VectorGenericParameter);
            decl = make_node_3::<VectorGenericParameter, *mut TypeDeclaration, GenericTypeDeclaration>(
                {
                    VectorGenericParameter::construct_copy_2(t.p(), &raw const generic_parameters);
                    t.live()
                },
                type_decl,
            ) as *mut Declaration;
        }
    }
    let mut constexpr_generates = rt::room!(OptionalStringBasicString);
    ParseResultIterator::next_as_optional::<basic_string<i8>>(&raw mut constexpr_generates, child_results);
    let _constexpr_generates = rt::guard(&raw mut constexpr_generates);
    rt::local!(result, VectorDeclarationPtrAllocator);
    VectorDeclarationPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
        result,
        initializer_list::<*mut Declaration> {
            __begin: &[decl] as *const [*mut Declaration; 1] as *const *mut Declaration,
            __size: 1,
        },
    );
    let _result = rt::guard(result);
    if OptionalStringBasicString::to_bool(&raw const constexpr_generates) {
        // Create a AbstractTypeDeclaration for the associated constexpr type.
        let constexpr_name: *mut Identifier = {
            rt::temp!(t, basic_string<i8>);
            make_node_identifier_string({
                add_str(t.p(), *CONSTEXPR_TYPE_PREFIX.p(), &raw const (*name).value);
                t.live()
            })
        };
        (*constexpr_name).base.pos = (*name).base.pos;
        let mut constexpr_extends: optional<*mut TypeExpression> = optional::<*mut TypeExpression>::new_4();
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
                Flags<AbstractTypeFlag, i32>,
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
        if !VectorGenericParameter::empty(&raw const generic_parameters) {
            decl = make_node_3::<VectorGenericParameter, *mut TypeDeclaration, GenericTypeDeclaration>(
                &mut rt::scoped(VectorGenericParameter::new_move(&raw mut generic_parameters)).0,
                constexpr_decl,
            ) as *mut Declaration;
        }
        VectorDeclarationPtrAllocator::push_back_4(result, decl);
    }
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new::<VectorDeclarationPtrAllocator>(
                &mut rt::scoped(VectorDeclarationPtrAllocator::new_move(result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_method_declaration(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let transitioning: bool = ParseResultIterator::next_as_2::<bool>(child_results);
    let mut operator_name = rt::room!(OptionalStringBasicString);
    ParseResultIterator::next_as_optional::<basic_string<i8>>(&raw mut operator_name, child_results);
    let _operator_name = rt::guard(&raw mut operator_name);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    if !is_upper_camel_case(<basic_string<i8>>::to_string_view(&raw const (*name).value)) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            naming_convention_error(
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"Method".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                name,
                {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"UpperCamelCase".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
            );
        }
    }
    let mut args = rt::room!(ParameterList);
    ParseResultIterator::next_as_3::<ParameterList>(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let return_type: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let mut labels = rt::room!(VectorLabelAndTypes);
    ParseResultIterator::next_as_4::<VectorLabelAndTypes>(&raw mut labels, child_results);
    let _labels = rt::guard(&raw mut labels);
    let body: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
    let result: *mut Declaration = {
        rt::temp!(t, OptionalStringBasicString);
        rt::temp!(t_2, ParameterList);
        rt::temp!(t_3, VectorLabelAndTypes);
        make_node_torque_macro_declaration::<*mut Statement>(
            transitioning,
            name,
            {
                OptionalStringBasicString::construct_copy(t.p(), &raw const operator_name);
                t.live()
            },
            {
                ParameterList::construct_copy(t_2.p(), &raw const args);
                t_2.live()
            },
            return_type,
            {
                *t_3.p() = VectorLabelAndTypes::new_move(&raw mut labels);
                t_3.live()
            },
            false,
            false,
            body,
        ) as *mut Declaration
    };
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Declaration, ParseResultHolderVtable<*mut Declaration>>(result))
                .0,
        )
    };
}

pub unsafe fn process_if_annotation(annotations: *const AnnotationSet) -> bool {
    {
        let mut condition = rt::room!(OptionalStringBasicString);
        {
            rt::temp!(t, basic_string<i8>);
            AnnotationSet::get_string_param(&raw mut condition, annotations, {
                <basic_string<i8>>::construct_with_s(t.p(), *ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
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
        {
            rt::temp!(t, basic_string<i8>);
            AnnotationSet::get_string_param(&raw mut condition, annotations, {
                <basic_string<i8>>::construct_with_s(t.p(), *ANNOTATION_IFNOT.p(), rt::zeroed!(allocator<i8>));
                t.live()
            });
        }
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
        rt::temp!(t_3, [basic_string<i8>; 2]);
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
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            {
                                let a = t_3.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(a, *ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    *ANNOTATION_IFNOT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t_3.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                    rt::zeroed!(less<basic_string<i8>>),
                );
                t_2.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    rt::ok!(process_if_annotation(annotations))
}

pub unsafe fn yield_int32(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut value = rt::room!(basic_string<i8>);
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
                optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                    &mut rt::scoped(ParseResult::new_2::<i32, ParseResultHolderVtable_3<i32>>(result)).0,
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
                optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                    &mut rt::scoped(ParseResult::new_2::<i32, ParseResultHolderVtable_3<i32>>(result)).0,
                )
            };
            return;
        }
        return rt::nothing();
    }
    // Tokenizer shouldn't have included extra trailing characters.
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<i32, ParseResultHolderVtable_3<i32>>(result)).0,
        )
    };
}

pub unsafe fn yield_double(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut value = rt::room!(basic_string<i8>);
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
                optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                    &mut rt::scoped(ParseResult::new_2::<f64, ParseResultHolderVtable<f64>>(result)).0,
                )
            };
            return;
        }
        return rt::nothing();
    }
    // Tokenizer shouldn't have included extra trailing characters.
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<f64, ParseResultHolderVtable<f64>>(result)).0,
        )
    };
}

pub unsafe fn yield_integer_literal(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut value = rt::room!(basic_string<i8>);
    MatchedInput::to_string(&raw mut value, ParseResultIterator::matched_input(child_results));
    let _value = rt::guard(&raw mut value);
    // Consume a leading minus.
    let mut negative = false;
    if !<basic_string<i8>>::empty(&raw const value) && *<basic_string<i8>>::index_mut(&raw mut value, 0) as u8 == b'-' {
        negative = true;
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::assign_move(&raw mut value, {
                rt::ok!(<basic_string<i8>>::substr(t.p(), &raw const value, 1, usize::MAX));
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
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<IntegerLiteral, ParseResultHolderVtable<IntegerLiteral>>(
                IntegerLiteral::with_negative(negative, absolute_value),
            ))
            .0,
        )
    };
}

pub unsafe fn make_string_annotation_parameter(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut value = rt::room!(basic_string<i8>);
    ParseResultIterator::next_as_3::<basic_string<i8>>(&raw mut value, child_results);
    let _value = rt::guard(&raw mut value);
    let mut result = rt::room!(AnnotationParameter);
    <basic_string<i8>>::construct_copy(&raw mut result.string_value, &raw const value);
    result.int_value = 0;
    result.is_int = false;
    let _result = rt::guard(&raw mut result);
    *ret = {
        rt::temp!(t, AnnotationParameter);
        rt::temp!(t_2, ParseResult);
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
            *t_2.p() = ParseResult::new_3::<AnnotationParameter>({
                AnnotationParameter::construct_copy(t.p(), &raw const result);
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn make_int_annotation_parameter(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let value: i32 = ParseResultIterator::next_as_2::<i32>(child_results);
    let mut result = rt::room!(AnnotationParameter);
    <basic_string<i8>>::construct_with_s(&raw mut result.string_value, rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
    result.int_value = value;
    result.is_int = true;
    let _result = rt::guard(&raw mut result);
    *ret = {
        rt::temp!(t, AnnotationParameter);
        rt::temp!(t_2, ParseResult);
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
            *t_2.p() = ParseResult::new_3::<AnnotationParameter>({
                AnnotationParameter::construct_copy(t.p(), &raw const result);
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn get_annotation_value(annotations: *const AnnotationSet, name: *const i8, default_value: i32) -> i32 {
    let mut opt_value: optional<i32> = {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::get_int_param(annotations, {
            <basic_string<i8>>::construct_with_s(t.p(), name, rt::zeroed!(allocator<i8>));
            t.live()
        })
    };
    if opt_value.base.base.base.base.base.has_value() {
        *optional::<i32>::deref_mut(&raw mut opt_value)
    } else {
        default_value
    }
}

pub unsafe fn make_torque_builtin_declaration(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, [basic_string<i8>; 2]);
        rt::temp!(t_2, SetStringString);
        rt::temp!(t_3, [basic_string<i8>; 3]);
        rt::temp!(t_4, SetStringString);
        AnnotationSet::construct(
            annotations,
            child_results,
            {
                SetStringString::construct_with_il_string(
                    t_2.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    *ANNOTATION_CUSTOM_INTERFACE_DESCRIPTOR.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    *ANNOTATION_SUPPORTS_TSA.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                    rt::zeroed!(less<basic_string<i8>>),
                );
                t_2.live()
            },
            {
                SetStringString::construct_with_il_string(
                    t_4.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            {
                                let a = t_3.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(a, *ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    *ANNOTATION_IFNOT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    *ANNOTATION_INCREMENT_USE_COUNTER.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t_3.live()
                        } as *const basic_string<i8>,
                        __size: 3,
                    },
                    rt::zeroed!(less<basic_string<i8>>),
                );
                t_4.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let has_custom_interface_descriptor: bool = {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::contains(annotations, {
            <basic_string<i8>>::construct_with_s(
                t.p(),
                *ANNOTATION_CUSTOM_INTERFACE_DESCRIPTOR.p(),
                rt::zeroed!(allocator<i8>),
            );
            t.live()
        })
    };
    let mut use_counter_name = rt::room!(OptionalStringBasicString);
    {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::get_string_param(&raw mut use_counter_name, annotations, {
            <basic_string<i8>>::construct_with_s(
                t.p(),
                *ANNOTATION_INCREMENT_USE_COUNTER.p(),
                rt::zeroed!(allocator<i8>),
            );
            t.live()
        });
    }
    let _use_counter_name = rt::guard(&raw mut use_counter_name);
    let enabled: bool = rt::ok!(process_if_annotation(annotations));
    let supports_tsa: bool = {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::contains(annotations, {
            <basic_string<i8>>::construct_with_s(t.p(), *ANNOTATION_SUPPORTS_TSA.p(), rt::zeroed!(allocator<i8>));
            t.live()
        })
    };
    let transitioning: bool = ParseResultIterator::next_as_2::<bool>(child_results);
    let javascript_linkage: bool = ParseResultIterator::next_as_2::<bool>(child_results);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    if !is_upper_camel_case(<basic_string<i8>>::to_string_view(&raw const (*name).value)) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            naming_convention_error(
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"Builtin".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                name,
                {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"UpperCamelCase".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
            );
        }
    }
    let mut generic_parameters = rt::room!(VectorGenericParameter);
    ParseResultIterator::next_as_4::<VectorGenericParameter>(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    lint_generic_parameters(&raw const generic_parameters);
    let mut args = rt::room!(ParameterList);
    ParseResultIterator::next_as_3::<ParameterList>(&raw mut args, child_results);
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
                ParameterList::construct_copy(t.p(), &raw const args);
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
    if VectorGenericParameter::empty(&raw const generic_parameters) {
        if !body.to_bool() {
            {
                report_error::<*const [i8; 40], *const [i8; 40]>(rt::literal(
                    b"A non-generic declaration needs a body.\0",
                ));
                return rt::nothing();
            };
        }
    } else {
        result = make_node_3::<VectorGenericParameter, *mut CallableDeclaration, GenericCallableDeclaration>(
            &mut rt::scoped(VectorGenericParameter::new_move(&raw mut generic_parameters)).0,
            declaration,
        ) as *mut Declaration;
    }
    if OptionalStringBasicString::to_bool(&raw const use_counter_name) && !body.to_bool() {
        {
            report_error::<*const [i8; 35], *const [i8; 35]>(rt::literal(b"@incrementUseCounter needs a body.\0"));
            return rt::nothing();
        };
    }
    rt::scoped!(VectorDeclarationPtrAllocator, results = VectorDeclarationPtrAllocator::new());
    if enabled {
        VectorDeclarationPtrAllocator::push_back_4(&raw mut results, result);
    }
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new::<VectorDeclarationPtrAllocator>(
                &mut rt::scoped(VectorDeclarationPtrAllocator::new_move(&raw mut results)).0,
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

pub unsafe fn make_class_body(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut methods = rt::room!(VectorDeclarationPtrAllocator);
    ParseResultIterator::next_as_4::<VectorDeclarationPtrAllocator>(&raw mut methods, child_results);
    let _methods = rt::guard(&raw mut methods);
    let mut fields = rt::room!(VectorClassFieldExpression);
    ParseResultIterator::next_as_4::<VectorClassFieldExpression>(&raw mut fields, child_results);
    let _fields = rt::guard(&raw mut fields);
    let result: optional<*mut ClassBody> = optional::<*mut ClassBody>::from_v(make_node_class_body(
        &mut rt::scoped(VectorDeclarationPtrAllocator::new_move(&raw mut methods)).0,
        &mut rt::scoped(VectorClassFieldExpression::new_move(&raw mut fields)).0,
    ));
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<
                optional<*mut ClassBody>,
                ParseResultHolderVtable<optional<*mut ClassBody>>,
            >(result))
            .0,
        )
    };
}

pub unsafe fn make_class_declaration(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, [basic_string<i8>; 11]);
        rt::temp!(t_2, SetStringString);
        rt::temp!(t_3, [basic_string<i8>; 2]);
        rt::temp!(t_4, SetStringString);
        AnnotationSet::construct(
            annotations,
            child_results,
            {
                SetStringString::construct_with_il_string(
                    t_2.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    *ANNOTATION_ABSTRACT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    *ANNOTATION_HAS_SAME_INSTANCE_TYPE_AS_PARENT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    *ANNOTATION_DO_NOT_GENERATE_CPP_CLASS.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(3),
                                    *ANNOTATION_CUSTOM_CPP_CLASS.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(4),
                                    *ANNOTATION_CUSTOM_MAP.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(5),
                                    *ANNOTATION_EXPORT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(6),
                                    *ANNOTATION_DO_NOT_GENERATE_CAST.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(7),
                                    *ANNOTATION_DO_NOT_GENERATE_INSTANCE_TYPE_CHECK.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(8),
                                    *ANNOTATION_HIGHEST_INSTANCE_TYPE_WITHIN_PARENT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(9),
                                    *ANNOTATION_LOWEST_INSTANCE_TYPE_WITHIN_PARENT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(10),
                                    *ANNOTATION_CPP_OBJECT_LAYOUT_DEFINITION.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t.live()
                        } as *const basic_string<i8>,
                        __size: 11,
                    },
                    rt::zeroed!(less<basic_string<i8>>),
                );
                t_2.live()
            },
            {
                SetStringString::construct_with_il_string(
                    t_4.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            {
                                let a = t_3.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    *ANNOTATION_RESERVE_BITS_IN_INSTANCE_TYPE.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    *ANNOTATION_INSTANCE_TYPE_VALUE.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t_3.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                    rt::zeroed!(less<basic_string<i8>>),
                );
                t_4.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let mut flags: Flags<ClassFlag, i32> = <Flags<ClassFlag, i32>>::from_flag_class_flag(ClassFlag::None);
    if {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::contains(annotations, {
            <basic_string<i8>>::construct_with_s(t.p(), *ANNOTATION_ABSTRACT.p(), rt::zeroed!(allocator<i8>));
            t.live()
        })
    } {
        <Flags<ClassFlag, i32>>::bitor_assign(&raw mut flags, ClassFlag::Abstract);
    }
    if {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::contains(annotations, {
            <basic_string<i8>>::construct_with_s(
                t.p(),
                *ANNOTATION_HAS_SAME_INSTANCE_TYPE_AS_PARENT.p(),
                rt::zeroed!(allocator<i8>),
            );
            t.live()
        })
    } {
        <Flags<ClassFlag, i32>>::bitor_assign(&raw mut flags, ClassFlag::HasSameInstanceTypeAsParent);
    }
    let do_not_generate_cpp_class: bool = {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::contains(annotations, {
            <basic_string<i8>>::construct_with_s(
                t.p(),
                *ANNOTATION_DO_NOT_GENERATE_CPP_CLASS.p(),
                rt::zeroed!(allocator<i8>),
            );
            t.live()
        })
    };
    if {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::contains(annotations, {
            <basic_string<i8>>::construct_with_s(t.p(), *ANNOTATION_CUSTOM_CPP_CLASS.p(), rt::zeroed!(allocator<i8>));
            t.live()
        })
    } {
        {
            rt::temp!(t, MessageBuilder);
            error::<*const [i8; 133], *const [i8; 133]>(t.p(), rt::literal(b"@customCppClass is deprecated. Use 'extern' instead. @generateUniqueMap accomplishes most of what '@export @customCppClass' used to.\0"));
            t.live();
        }
    }
    if {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::contains(annotations, {
            <basic_string<i8>>::construct_with_s(t.p(), *ANNOTATION_CUSTOM_MAP.p(), rt::zeroed!(allocator<i8>));
            t.live()
        })
    } {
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
    if {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::contains(annotations, {
            <basic_string<i8>>::construct_with_s(
                t.p(),
                *ANNOTATION_DO_NOT_GENERATE_CAST.p(),
                rt::zeroed!(allocator<i8>),
            );
            t.live()
        })
    } {
        <Flags<ClassFlag, i32>>::bitor_assign(&raw mut flags, ClassFlag::DoNotGenerateCast);
    }
    if {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::contains(annotations, {
            <basic_string<i8>>::construct_with_s(
                t.p(),
                *ANNOTATION_DO_NOT_GENERATE_INSTANCE_TYPE_CHECK.p(),
                rt::zeroed!(allocator<i8>),
            );
            t.live()
        })
    } {
        <Flags<ClassFlag, i32>>::bitor_assign(&raw mut flags, ClassFlag::DoNotGenerateInstanceTypeCheck);
    }
    if {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::contains(annotations, {
            <basic_string<i8>>::construct_with_s(t.p(), *ANNOTATION_EXPORT.p(), rt::zeroed!(allocator<i8>));
            t.live()
        })
    } {
        <Flags<ClassFlag, i32>>::bitor_assign(&raw mut flags, ClassFlag::Export);
    }
    if {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::contains(annotations, {
            <basic_string<i8>>::construct_with_s(
                t.p(),
                *ANNOTATION_HIGHEST_INSTANCE_TYPE_WITHIN_PARENT.p(),
                rt::zeroed!(allocator<i8>),
            );
            t.live()
        })
    } {
        <Flags<ClassFlag, i32>>::bitor_assign(&raw mut flags, ClassFlag::HighestInstanceTypeWithinParent);
    }
    if {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::contains(annotations, {
            <basic_string<i8>>::construct_with_s(
                t.p(),
                *ANNOTATION_LOWEST_INSTANCE_TYPE_WITHIN_PARENT.p(),
                rt::zeroed!(allocator<i8>),
            );
            t.live()
        })
    } {
        <Flags<ClassFlag, i32>>::bitor_assign(&raw mut flags, ClassFlag::LowestInstanceTypeWithinParent);
    }
    if {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::contains(annotations, {
            <basic_string<i8>>::construct_with_s(
                t.p(),
                *ANNOTATION_CPP_OBJECT_LAYOUT_DEFINITION.p(),
                rt::zeroed!(allocator<i8>),
            );
            t.live()
        })
    } {
        <Flags<ClassFlag, i32>>::bitor_assign(&raw mut flags, ClassFlag::CppObjectLayoutDefinition);
    }
    let is_extern: bool = ParseResultIterator::next_as_2::<bool>(child_results);
    if is_extern {
        <Flags<ClassFlag, i32>>::bitor_assign(&raw mut flags, ClassFlag::Extern);
    }
    let transient: bool = ParseResultIterator::next_as_2::<bool>(child_results);
    if transient {
        <Flags<ClassFlag, i32>>::bitor_assign(&raw mut flags, ClassFlag::Transient);
    }
    rt::local!(kind, basic_string<i8>);
    <basic_string<i8>>::construct_copy(
        kind,
        &raw const (*ParseResultIterator::next_as::<*mut Identifier>(child_results)).value,
    );
    let _kind = rt::guard(kind);
    if eq_str(kind, c"shape".as_ptr()) {
        <Flags<ClassFlag, i32>>::bitor_assign(&raw mut flags, ClassFlag::IsShape);
        <Flags<ClassFlag, i32>>::bitor_assign(&raw mut flags, ClassFlag::Transient);
        <Flags<ClassFlag, i32>>::bitor_assign(&raw mut flags, ClassFlag::HasSameInstanceTypeAsParent);
        <Flags<ClassFlag, i32>>::bitor_assign(&raw mut flags, ClassFlag::DoNotGenerateCast);
    }
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    if !is_valid_type_name(&raw const (*name).value) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            naming_convention_error(
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"Type".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                name,
                {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"UpperCamelCase".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
            );
        }
    }
    let extends: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    if BasicTypeExpression::dynamic_cast(extends as *mut AstNode).is_null() {
        {
            report_error::<*const [i8; 38], *const [i8; 38]>(rt::literal(b"Expected type name in extends clause.\0"));
            return rt::nothing();
        };
    }
    let mut generates = rt::room!(OptionalStringBasicString);
    ParseResultIterator::next_as_optional::<basic_string<i8>>(&raw mut generates, child_results);
    let _generates = rt::guard(&raw mut generates);
    let mut body: optional<*mut ClassBody> = ParseResultIterator::next_as::<optional<*mut ClassBody>>(child_results);
    rt::scoped!(VectorDeclarationPtrAllocator, methods = VectorDeclarationPtrAllocator::new());
    rt::scoped!(VectorClassFieldExpression, fields_raw = VectorClassFieldExpression::new());
    if body.base.base.base.base.base.has_value() {
        VectorDeclarationPtrAllocator::assign_x_vector(
            &raw mut methods,
            &raw const (**optional::<*mut ClassBody>::deref_mut(&raw mut body)).methods,
        );
        VectorClassFieldExpression::assign_x_vector_5(
            &raw mut fields_raw,
            &raw const (**optional::<*mut ClassBody>::deref_mut(&raw mut body)).fields,
        );
    } else {
        <Flags<ClassFlag, i32>>::bitor_assign(&raw mut flags, ClassFlag::UndefinedLayout);
    }
    let is_shape = bitand_4::<ClassFlag, i32>(flags, ClassFlag::IsShape).to_i32() != 0;
    if is_extern && body.base.base.base.base.base.has_value() && !is_shape {
        if !do_not_generate_cpp_class {
            <Flags<ClassFlag, i32>>::bitor_assign(&raw mut flags, ClassFlag::GenerateCppClassDefinitions);
        }
    } else if do_not_generate_cpp_class {
        {
            rt::temp!(t, MessageBuilder);
            lint_2::<48>(t.p(), rt::literal(b"Annotation @doNotGenerateCppClass has no effect\0"));
            t.live();
        }
    }
    // Filter to only include fields that should be present based on decoration.
    rt::scoped!(VectorClassFieldExpression, fields = VectorClassFieldExpression::new());
    rt::ok!(copy_if_class_field_expression(
        VectorClassFieldExpression::begin(&raw mut fields_raw),
        VectorClassFieldExpression::end(&raw mut fields_raw),
        back_inserter::<VectorClassFieldExpression>(&raw mut fields),
        MakeClassDeclarationClosure { _empty: 0 }
    ));
    rt::scoped!(VectorDeclarationPtrAllocator, result = VectorDeclarationPtrAllocator::new());
    {
        rt::temp!(t, OptionalStringBasicString);
        rt::temp!(t_2, VectorDeclarationPtrAllocator);
        rt::temp!(t_3, VectorClassFieldExpression);
        VectorDeclarationPtrAllocator::push_back_move_move_5(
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
                    *t_2.p() = VectorDeclarationPtrAllocator::new_move(&raw mut methods);
                    t_2.live()
                },
                {
                    *t_3.p() = VectorClassFieldExpression::new_move(&raw mut fields);
                    t_3.live()
                },
                make_instance_type_constraints(annotations),
            ) as *mut Declaration,
        );
    }
    let constexpr_name: *mut Identifier = {
        rt::temp!(t, basic_string<i8>);
        make_node_identifier_string({
            add_str(t.p(), *CONSTEXPR_TYPE_PREFIX.p(), &raw const (*name).value);
            t.live()
        })
    };
    (*constexpr_name).base.pos = (*name).base.pos;
    let constexpr_extends: *mut TypeExpression = rt::ok!(add_constexpr(extends));
    let mut abstract_type_flags: Flags<AbstractTypeFlag, i32> =
        <Flags<AbstractTypeFlag, i32>>::from_flag_abstract_type_flag(AbstractTypeFlag::Constexpr);
    if transient {
        <Flags<AbstractTypeFlag, i32>>::bitor_assign(&raw mut abstract_type_flags, AbstractTypeFlag::Transient);
    }
    let constexpr_decl: *mut TypeDeclaration = {
        rt::temp!(t, basic_string<i8>);
        make_node::<
            *mut Identifier,
            Flags<AbstractTypeFlag, i32>,
            *mut TypeExpression,
            *mut basic_string<i8>,
            AbstractTypeDeclaration,
            *mut TypeExpression,
            basic_string<i8>,
        >(constexpr_name, abstract_type_flags, constexpr_extends, {
            <basic_string<i8>>::construct_copy(
                t.p(),
                if OptionalStringBasicString::to_bool(&raw const generates) {
                    OptionalStringBasicString::deref_mut(&raw mut generates)
                } else {
                    &raw mut (*name).value
                },
            );
            t.live()
        }) as *mut TypeDeclaration
    };
    (*constexpr_decl).base.base.pos = (*name).base.pos;
    VectorDeclarationPtrAllocator::push_back_move_move_5(&raw mut result, constexpr_decl as *mut Declaration);
    if bitand_4::<ClassFlag, i32>(flags, ClassFlag::DoNotGenerateCast).to_i32() == 0
        && bitand_4::<ClassFlag, i32>(flags, ClassFlag::IsShape).to_i32() == 0
    {
        rt::local!(parameters, ParameterList);
        ParameterList::construct(parameters);
        let _parameters = rt::guard(parameters);
        VectorIdentifier_2::push_back_move_move_5(
            &raw mut (*parameters).names,
            make_node_identifier_str(c"obj".as_ptr()),
        );
        VectorTypeExpression::push_back_move_move_5(
            &raw mut (*parameters).types,
            make_node_identifier::<BasicTypeExpression>(
                &mut rt::scoped(VectorStringAllocator::new()).0,
                make_node_identifier_str(c"HeapObject".as_ptr()),
                &mut rt::scoped(VectorTypeExpression::new()).0,
            ) as *mut TypeExpression,
        );
        rt::scoped!(VectorLabelAndTypes, labels = VectorLabelAndTypes::new());
        VectorLabelAndTypes::push_back_move_move_12(
            &raw mut labels,
            &mut rt::scoped(LabelAndTypes {
                name: make_node_identifier_str(c"CastError".as_ptr()),
                types: VectorTypeExpression::new(),
            })
            .0,
        );
        let class_type = make_node_identifier::<BasicTypeExpression>(
            &mut rt::scoped(VectorStringAllocator::new()).0,
            name,
            &mut rt::scoped(VectorTypeExpression::new()).0,
        ) as *mut TypeExpression;
        rt::local!(namespace_qualification, VectorStringAllocator);
        {
            rt::temp!(t, [basic_string<i8>; 1]);
            VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                namespace_qualification,
                initializer_list::<basic_string<i8>> {
                    __begin: {
                        let a = t.p() as *mut basic_string<i8>;
                        <basic_string<i8>>::construct_with_s(
                            a,
                            *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    } as *const basic_string<i8>,
                    __size: 1,
                },
            );
        }
        let _namespace_qualification = rt::guard(namespace_qualification);
        let internal_downcast_target: *mut IdentifierExpression = {
            rt::temp!(t, VectorStringAllocator);
            let mut t_2 = rt::room!([*mut TypeExpression; 1]);
            rt::temp!(t_3, VectorTypeExpression);
            make_node_identifier::<IdentifierExpression>(
                {
                    *t.p() = VectorStringAllocator::new_move(namespace_qualification);
                    t.live()
                },
                make_node_identifier_str(c"DownCastForTorqueClass".as_ptr()),
                {
                    VectorTypeExpression::construct_from_initializer_list_ptr_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut TypeExpression> {
                            __begin: {
                                t_2 = [class_type];
                                &raw const t_2
                            } as *const *mut TypeExpression,
                            __size: 1,
                        },
                    );
                    t_3.live()
                },
            )
        };
        let internal_downcast_otherwise: *mut IdentifierExpression = make_node_identifier_expression_string(
            &mut rt::scoped(VectorStringAllocator::new()).0,
            make_node_identifier_str(c"CastError".as_ptr()),
        );
        let argument = make_node_identifier_expression_string(
            &mut rt::scoped(VectorStringAllocator::new()).0,
            make_node_identifier_str(c"obj".as_ptr()),
        ) as *mut Expression;
        let value: *mut Expression = {
            let mut t = rt::room!([*mut Expression; 1]);
            rt::temp!(t_2, VectorExpressionPtrAllocator_2);
            let mut t_3 = rt::room!([*mut Statement; 1]);
            rt::temp!(t_4, VectorStatementPtrAllocator_2);
            rt::ok!(make_call_identifier_expression(
                internal_downcast_target,
                optional::<*mut Expression>::from_nullopt_t_nullopt_t_3(NULLOPT),
                {
                    VectorExpressionPtrAllocator_2::construct_from_initializer_list_ptr_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t = [argument];
                                &raw const t
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    t_2.live()
                },
                {
                    VectorStatementPtrAllocator_2::construct_from_initializer_list_ptr_initializer_list(
                        t_4.p(),
                        initializer_list::<*mut Statement> {
                            __begin: {
                                t_3 = [make_node_expression_statement_ptr::<IdentifierExpression>(
                                    internal_downcast_otherwise,
                                ) as *mut Statement];
                                &raw const t_3
                            } as *const *mut Statement,
                            __size: 1,
                        },
                    );
                    t_4.live()
                }
            ))
        };
        let cast_body: *mut ReturnStatement = make_node_return_statement_expression_ptr(value);
        rt::scoped!(VectorTypeExpression, generic_parameters = VectorTypeExpression::new());
        VectorTypeExpression::push_back_move_move_5(
            &raw mut generic_parameters,
            make_node_identifier::<BasicTypeExpression>(
                &mut rt::scoped(VectorStringAllocator::new()).0,
                name,
                &mut rt::scoped(VectorTypeExpression::new()).0,
            ) as *mut TypeExpression,
        );
        let specialization: *mut Declaration = {
            rt::temp!(t, VectorTypeExpression);
            rt::temp!(t_2, ParameterList);
            rt::temp!(t_3, VectorLabelAndTypes);
            make_node_specialization_declaration::<ReturnStatement>(
                false,
                make_node_identifier_str(c"Cast".as_ptr()),
                {
                    *t.p() = VectorTypeExpression::new_move(&raw mut generic_parameters);
                    t.live()
                },
                {
                    ParameterList::construct_move(t_2.p(), parameters);
                    t_2.live()
                },
                class_type,
                {
                    *t_3.p() = VectorLabelAndTypes::new_move(&raw mut labels);
                    t_3.live()
                },
                cast_body,
            ) as *mut Declaration
        };
        VectorDeclarationPtrAllocator::push_back_4(&raw mut result, specialization);
    }
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new::<VectorDeclarationPtrAllocator>(
                &mut rt::scoped(VectorDeclarationPtrAllocator::new_move(&raw mut result)).0,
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
            VectorConditionalAnnotation::begin_const(&raw const (*exp).conditions).__i,
            VectorConditionalAnnotation::end_const(&raw const (*exp).conditions).__i,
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

pub unsafe fn make_namespace_declaration(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut name = rt::room!(basic_string<i8>);
    ParseResultIterator::next_as_3::<basic_string<i8>>(&raw mut name, child_results);
    let _name = rt::guard(&raw mut name);
    if !is_snake_case(&raw const name) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            naming_convention_error_string(
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"Namespace".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                &raw const name,
                {
                    <basic_string<i8>>::construct_with_s(t_2.p(), c"snake_case".as_ptr(), rt::zeroed!(allocator<i8>));
                    t_2.live()
                },
                *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            );
        }
    }
    let mut declarations = rt::room!(VectorDeclarationPtrAllocator);
    ParseResultIterator::next_as_4::<VectorDeclarationPtrAllocator>(&raw mut declarations, child_results);
    let _declarations = rt::guard(&raw mut declarations);
    let result: *mut Declaration = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, VectorDeclarationPtrAllocator);
        make_node_namespace_declaration(
            {
                <basic_string<i8>>::construct_move(t.p(), &raw mut name);
                t.live()
            },
            {
                *t_2.p() = VectorDeclarationPtrAllocator::new_move(&raw mut declarations);
                t_2.live()
            },
        ) as *mut Declaration
    };
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Declaration, ParseResultHolderVtable<*mut Declaration>>(result))
                .0,
        )
    };
}

pub unsafe fn make_specialization_declaration(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
    let transitioning: bool = ParseResultIterator::next_as_2::<bool>(child_results);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let mut generic_parameters = rt::room!(VectorTypeExpression);
    ParseResultIterator::next_as_4::<VectorTypeExpression>(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    let mut parameters = rt::room!(ParameterList);
    ParseResultIterator::next_as_3::<ParameterList>(&raw mut parameters, child_results);
    let _parameters = rt::guard(&raw mut parameters);
    let return_type: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let mut labels = rt::room!(VectorLabelAndTypes);
    ParseResultIterator::next_as_4::<VectorLabelAndTypes>(&raw mut labels, child_results);
    let _labels = rt::guard(&raw mut labels);
    let body: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
    check_not_deferred_statement(body);
    rt::scoped!(VectorDeclarationPtrAllocator, result = VectorDeclarationPtrAllocator::new());
    if enabled {
        {
            rt::temp!(t, VectorTypeExpression);
            rt::temp!(t_2, ParameterList);
            rt::temp!(t_3, VectorLabelAndTypes);
            VectorDeclarationPtrAllocator::assign_initializer_list_initializer_list(
                &raw mut result,
                initializer_list::<*mut Declaration> {
                    __begin: &[make_node_specialization_declaration::<Statement>(
                        transitioning,
                        name,
                        {
                            *t.p() = VectorTypeExpression::new_move(&raw mut generic_parameters);
                            t.live()
                        },
                        {
                            ParameterList::construct_move(t_2.p(), &raw mut parameters);
                            t_2.live()
                        },
                        return_type,
                        {
                            *t_3.p() = VectorLabelAndTypes::new_move(&raw mut labels);
                            t_3.live()
                        },
                        body,
                    ) as *mut Declaration] as *const [*mut Declaration; 1]
                        as *const *mut Declaration,
                    __size: 1,
                },
            );
        }
    }
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new::<VectorDeclarationPtrAllocator>(
                &mut rt::scoped(VectorDeclarationPtrAllocator::new_move(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_struct_declaration(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let is_export: bool = has_export_annotation(child_results, c"Struct".as_ptr());
    let mut flags: Flags<StructFlag, i32> = <Flags<StructFlag, i32>>::from_flag_struct_flag(StructFlag::None);
    if is_export {
        <Flags<StructFlag, i32>>::bitor_assign(&raw mut flags, StructFlag::Export);
    }
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    if !is_valid_type_name(&raw const (*name).value) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            naming_convention_error(
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"Struct".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                name,
                {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"UpperCamelCase".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
            );
        }
    }
    let mut generic_parameters = rt::room!(VectorGenericParameter);
    ParseResultIterator::next_as_4::<VectorGenericParameter>(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    lint_generic_parameters(&raw const generic_parameters);
    let mut methods = rt::room!(VectorDeclarationPtrAllocator);
    ParseResultIterator::next_as_4::<VectorDeclarationPtrAllocator>(&raw mut methods, child_results);
    let _methods = rt::guard(&raw mut methods);
    let mut fields = rt::room!(VectorStructFieldExpression);
    ParseResultIterator::next_as_4::<VectorStructFieldExpression>(&raw mut fields, child_results);
    let _fields = rt::guard(&raw mut fields);
    let struct_decl = make_node::<
        Flags<StructFlag, i32>,
        *mut Identifier,
        *mut VectorDeclarationPtrAllocator,
        *mut VectorStructFieldExpression,
        StructDeclaration,
        VectorDeclarationPtrAllocator,
        VectorStructFieldExpression,
    >(
        flags,
        name,
        &mut rt::scoped(VectorDeclarationPtrAllocator::new_move(&raw mut methods)).0,
        &mut rt::scoped(VectorStructFieldExpression::new_move(&raw mut fields)).0,
    ) as *mut TypeDeclaration;
    let mut result = struct_decl as *mut Declaration;
    if !VectorGenericParameter::empty(&raw const generic_parameters) {
        result = make_node_3::<VectorGenericParameter, *mut TypeDeclaration, GenericTypeDeclaration>(
            &mut rt::scoped(VectorGenericParameter::new_move(&raw mut generic_parameters)).0,
            struct_decl,
        ) as *mut Declaration;
    }
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Declaration, ParseResultHolderVtable<*mut Declaration>>(result))
                .0,
        )
    };
}

pub unsafe fn make_bit_field_struct_declaration(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, SetStringString);
        rt::temp!(t_3, [basic_string<i8>; 1]);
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
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            let a = t_3.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::construct_with_s(
                                a,
                                *ANNOTATION_CPP_SCOPE.p(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        } as *const basic_string<i8>,
                        __size: 1,
                    },
                    rt::zeroed!(less<basic_string<i8>>),
                );
                t_2.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let mut cpp_scope = rt::room!(OptionalStringBasicString);
    {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::get_string_param(&raw mut cpp_scope, annotations, {
            <basic_string<i8>>::construct_with_s(t.p(), *ANNOTATION_CPP_SCOPE.p(), rt::zeroed!(allocator<i8>));
            t.live()
        });
    }
    let _cpp_scope = rt::guard(&raw mut cpp_scope);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    if !is_valid_type_name(&raw const (*name).value) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            naming_convention_error(
                {
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Bitfield struct".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                },
                name,
                {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"UpperCamelCase".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
            );
        }
    }
    let extends: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let mut fields = rt::room!(VectorBitFieldDeclaration);
    ParseResultIterator::next_as_4::<VectorBitFieldDeclaration>(&raw mut fields, child_results);
    let _fields = rt::guard(&raw mut fields);
    let decl: *mut Declaration = {
        rt::temp!(t, VectorBitFieldDeclaration);
        rt::temp!(t_2, OptionalStringBasicString);
        make_node::<
            *mut Identifier,
            *mut TypeExpression,
            *mut VectorBitFieldDeclaration,
            *mut OptionalStringBasicString,
            BitFieldStructDeclaration,
            VectorBitFieldDeclaration,
            OptionalStringBasicString,
        >(
            name,
            extends,
            {
                *t.p() = VectorBitFieldDeclaration::new_move(&raw mut fields);
                t.live()
            },
            {
                OptionalStringBasicString::construct_move(t_2.p(), &raw mut cpp_scope);
                t_2.live()
            },
        ) as *mut Declaration
    };
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Declaration, ParseResultHolderVtable<*mut Declaration>>(decl)).0,
        )
    };
}

pub unsafe fn make_cpp_include_declaration(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut include_selector = rt::room!(OptionalStringBasicString);
    ParseResultIterator::next_as_optional::<basic_string<i8>>(&raw mut include_selector, child_results);
    let _include_selector = rt::guard(&raw mut include_selector);
    let mut include_path = rt::room!(basic_string<i8>);
    ParseResultIterator::next_as_3::<basic_string<i8>>(&raw mut include_path, child_results);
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
                error_i8_6::<2, *mut basic_string<i8>, 34, *mut basic_string<i8>>(
                    t.p(),
                    rt::literal(b"'\0"),
                    OptionalStringBasicString::value_mut_string(&raw mut include_selector),
                    rt::literal(b"' is not a valid include selector\0"),
                );
                t.live();
            }
        }
    }
    let result: *mut Declaration = {
        rt::temp!(t, basic_string<i8>);
        make_node_3::<basic_string<i8>, IncludeSelector, CppIncludeDeclaration>(
            {
                <basic_string<i8>>::construct_move(t.p(), &raw mut include_path);
                t.live()
            },
            selector,
        ) as *mut Declaration
    };
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Declaration, ParseResultHolderVtable<*mut Declaration>>(result))
                .0,
        )
    };
}

pub unsafe fn process_torque_import_declaration(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut import_path = rt::room!(basic_string<i8>);
    ParseResultIterator::next_as_3::<basic_string<i8>>(&raw mut import_path, child_results);
    let _import_path = rt::guard(&raw mut import_path);
    if !SourceFileMap::file_relative_to_v8_root_exists(&raw const import_path) {
        {
            rt::temp!(t, MessageBuilder);
            error_i8_6::<7, *mut basic_string<i8>, 13, *mut basic_string<i8>>(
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
                    error_i8_6::<7, *mut basic_string<i8>, 32, *mut basic_string<i8>>(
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
    *ret = optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_nullopt_t(NULLOPT);
}

pub unsafe fn make_external_builtin(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, SetStringString);
        rt::temp!(t_3, [basic_string<i8>; 2]);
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
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            {
                                let a = t_3.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(a, *ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    *ANNOTATION_IFNOT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t_3.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                    rt::zeroed!(less<basic_string<i8>>),
                );
                t_2.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let enabled: bool = rt::ok!(process_if_annotation(annotations));
    let transitioning: bool = ParseResultIterator::next_as_2::<bool>(child_results);
    let js_linkage: bool = ParseResultIterator::next_as_2::<bool>(child_results);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let mut generic_parameters = rt::room!(VectorGenericParameter);
    ParseResultIterator::next_as_4::<VectorGenericParameter>(&raw mut generic_parameters, child_results);
    let _generic_parameters = rt::guard(&raw mut generic_parameters);
    lint_generic_parameters(&raw const generic_parameters);
    let mut args = rt::room!(ParameterList);
    ParseResultIterator::next_as_3::<ParameterList>(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let return_type: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let result: *mut Declaration = {
        rt::temp!(t, ParameterList);
        make_node_external_builtin_declaration(
            transitioning,
            js_linkage,
            name,
            {
                ParameterList::construct_copy(t.p(), &raw const args);
                t.live()
            },
            return_type,
        ) as *mut Declaration
    };
    if !VectorGenericParameter::empty(&raw const generic_parameters) {
        {
            rt::temp!(t, MessageBuilder);
            error::<*const [i8; 37], *const [i8; 37]>(t.p(), rt::literal(b"External builtins cannot be generic.\0"));
            t.live();
        }
    }
    rt::scoped!(VectorDeclarationPtrAllocator, results = VectorDeclarationPtrAllocator::new());
    if enabled {
        VectorDeclarationPtrAllocator::push_back_4(&raw mut results, result);
    }
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new::<VectorDeclarationPtrAllocator>(
                &mut rt::scoped(VectorDeclarationPtrAllocator::new_move(&raw mut results)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_external_runtime(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let transitioning: bool = ParseResultIterator::next_as_2::<bool>(child_results);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let mut args = rt::room!(ParameterList);
    ParseResultIterator::next_as_3::<ParameterList>(&raw mut args, child_results);
    let _args = rt::guard(&raw mut args);
    let return_type: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let result: *mut Declaration = {
        rt::temp!(t, ParameterList);
        make_node_external_runtime_declaration(
            transitioning,
            name,
            {
                ParameterList::construct_copy(t.p(), &raw const args);
                t.live()
            },
            return_type,
        ) as *mut Declaration
    };
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Declaration, ParseResultHolderVtable<*mut Declaration>>(result))
                .0,
        )
    };
}

pub unsafe fn string_literal_unquote_action(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    *ret = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, ParseResult);
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
            *t_3.p() = ParseResult::new_3::<basic_string<i8>>({
                string_literal_unquote(t_2.p(), {
                    ParseResultIterator::next_as_3::<basic_string<i8>>(t.p(), child_results);
                    t.live()
                });
                t_2.live()
            });
            t_3.live()
        })
    };
}

pub unsafe fn make_basic_type_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut namespace_qualification = rt::room!(VectorStringAllocator);
    ParseResultIterator::next_as_4::<VectorStringAllocator>(&raw mut namespace_qualification, child_results);
    let _namespace_qualification = rt::guard(&raw mut namespace_qualification);
    let is_constexpr: bool = ParseResultIterator::next_as_2::<bool>(child_results);
    let mut name = rt::room!(basic_string<i8>);
    ParseResultIterator::next_as_3::<basic_string<i8>>(&raw mut name, child_results);
    let _name = rt::guard(&raw mut name);
    let mut generic_arguments = rt::room!(VectorTypeExpression);
    ParseResultIterator::next_as_4::<VectorTypeExpression>(&raw mut generic_arguments, child_results);
    let _generic_arguments = rt::guard(&raw mut generic_arguments);
    let result: *mut TypeExpression = {
        rt::temp!(t, VectorStringAllocator);
        rt::temp!(t_2, basic_string<i8>);
        rt::temp!(t_3, VectorTypeExpression);
        make_node_identifier::<BasicTypeExpression>(
            {
                *t.p() = VectorStringAllocator::new_move(&raw mut namespace_qualification);
                t.live()
            },
            make_node_identifier_string({
                if is_constexpr {
                    get_constexpr_name(t_2.p(), &raw const name);
                } else {
                    <basic_string<i8>>::construct_move(t_2.p(), &raw mut name);
                }
                t_2.live()
            }),
            {
                *t_3.p() = VectorTypeExpression::new_move(&raw mut generic_arguments);
                t_3.live()
            },
        ) as *mut TypeExpression
    };
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut TypeExpression, ParseResultHolderVtable<*mut TypeExpression>>(
                result,
            ))
            .0,
        )
    };
}

pub unsafe fn make_function_type_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut parameters = rt::room!(VectorTypeExpression);
    ParseResultIterator::next_as_4::<VectorTypeExpression>(&raw mut parameters, child_results);
    let _parameters = rt::guard(&raw mut parameters);
    let return_type: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let result = make_node_3::<VectorTypeExpression, *mut TypeExpression, FunctionTypeExpression>(
        &mut rt::scoped(VectorTypeExpression::new_move(&raw mut parameters)).0,
        return_type,
    ) as *mut TypeExpression;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut TypeExpression, ParseResultHolderVtable<*mut TypeExpression>>(
                result,
            ))
            .0,
        )
    };
}

pub unsafe fn make_reference_type_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let is_const: bool = ParseResultIterator::next_as_2::<bool>(child_results);
    let referenced_type: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    rt::local!(namespace_qualification, VectorStringAllocator);
    {
        rt::temp!(t, [basic_string<i8>; 1]);
        VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
            namespace_qualification,
            initializer_list::<basic_string<i8>> {
                __begin: {
                    let a = t.p() as *mut basic_string<i8>;
                    <basic_string<i8>>::construct_with_s(
                        a,
                        *TORQUE_INTERNAL_NAMESPACE_STRING.p(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t.live()
                } as *const basic_string<i8>,
                __size: 1,
            },
        );
    }
    let _namespace_qualification = rt::guard(namespace_qualification);
    rt::local!(generic_arguments, VectorTypeExpression);
    VectorTypeExpression::construct_from_initializer_list_ptr_initializer_list(
        generic_arguments,
        initializer_list::<*mut TypeExpression> {
            __begin: &[referenced_type] as *const [*mut TypeExpression; 1] as *const *mut TypeExpression,
            __size: 1,
        },
    );
    let _generic_arguments = rt::guard(generic_arguments);
    let result = make_node_identifier::<BasicTypeExpression>(
        &mut rt::scoped(VectorStringAllocator::new_move(namespace_qualification)).0,
        make_node_identifier_str(if is_const {
            *CONST_REFERENCE_TYPE_STRING.p()
        } else {
            *MUTABLE_REFERENCE_TYPE_STRING.p()
        }),
        &mut rt::scoped(VectorTypeExpression::new_move(generic_arguments)).0,
    ) as *mut TypeExpression;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut TypeExpression, ParseResultHolderVtable<*mut TypeExpression>>(
                result,
            ))
            .0,
        )
    };
}

pub unsafe fn make_union_type_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let a: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let b: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let result = make_node_union_type_expression_type_expression_type_expression(a, b) as *mut TypeExpression;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut TypeExpression, ParseResultHolderVtable<*mut TypeExpression>>(
                result,
            ))
            .0,
        )
    };
}

pub unsafe fn make_generic_parameter(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let constraint: optional<*mut TypeExpression> =
        ParseResultIterator::next_as::<optional<*mut TypeExpression>>(child_results);
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<GenericParameter, ParseResultHolderVtable<GenericParameter>>(
                GenericParameter { name, constraint },
            ))
            .0,
        )
    };
}

pub unsafe fn make_expression_statement(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let expression: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let result = make_node_expression_statement_expression(expression) as *mut Statement;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolderVtable<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_if_statement(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let is_constexpr: bool = ParseResultIterator::next_as_2::<bool>(child_results);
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
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolderVtable<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_enum_declaration(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let is_extern: bool = ParseResultIterator::next_as_2::<bool>(child_results);
    let name_identifier: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    rt::local!(name, basic_string<i8>);
    <basic_string<i8>>::construct_copy(name, &raw const (*name_identifier).value);
    let _name = rt::guard(name);
    let mut base_type_expression: optional<*mut TypeExpression> =
        ParseResultIterator::next_as::<optional<*mut TypeExpression>>(child_results);
    let mut constexpr_generates_opt = rt::room!(OptionalStringBasicString);
    ParseResultIterator::next_as_optional::<basic_string<i8>>(&raw mut constexpr_generates_opt, child_results);
    let _constexpr_generates_opt = rt::guard(&raw mut constexpr_generates_opt);
    let mut entries = rt::room!(VectorEnumEntry);
    ParseResultIterator::next_as_4::<VectorEnumEntry>(&raw mut entries, child_results);
    let _entries = rt::guard(&raw mut entries);
    let is_open: bool = ParseResultIterator::next_as_2::<bool>(child_results);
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
    if !is_valid_type_name(name) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            naming_convention_error_string(
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"Type".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                name,
                {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"UpperCamelCase".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
                *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
            );
        }
    }
    if OptionalStringBasicString::to_bool(&raw const constexpr_generates_opt)
        && string::eq(OptionalStringBasicString::deref_mut(&raw mut constexpr_generates_opt), name)
    {
        {
            rt::temp!(t, MessageBuilder);
            lint::<41>(t.p(), rt::literal(b"Unnecessary 'constexpr' clause for enum \0"), name);
            t.live();
        }
    }
    rt::local!(constexpr_generates, basic_string<i8>);
    <basic_string<i8>>::construct_copy(
        constexpr_generates,
        if OptionalStringBasicString::to_bool(&raw const constexpr_generates_opt) {
            OptionalStringBasicString::deref_mut(&raw mut constexpr_generates_opt)
        } else {
            name
        },
    );
    let _constexpr_generates = rt::guard(constexpr_generates);
    let generate_nonconstexpr: bool = base_type_expression.base.base.base.base.base.has_value();
    rt::scoped!(VectorDeclarationPtrAllocator, result = VectorDeclarationPtrAllocator::new());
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
            rt::scoped!(VectorDeclarationPtrAllocator, entry_decls = VectorDeclarationPtrAllocator::new());
            VectorDeclarationPtrAllocator::reserve_4(&raw mut entry_decls, VectorEnumEntry::size(&raw const entries));
            for entry in
                rt::each(VectorEnumEntry::begin(&raw mut entries).__i, VectorEnumEntry::end(&raw mut entries).__i)
            {
                VectorDeclarationPtrAllocator::push_back_move_move_5(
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
            VectorDeclarationPtrAllocator::push_back_move_move_5(&raw mut result, type_decl as *mut Declaration);
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, VectorDeclarationPtrAllocator);
                VectorDeclarationPtrAllocator::push_back_move_move_5(
                    &raw mut result,
                    make_node_namespace_declaration(
                        {
                            <basic_string<i8>>::construct_copy(t.p(), name);
                            t.live()
                        },
                        {
                            *t_2.p() = VectorDeclarationPtrAllocator::new_move(&raw mut entry_decls);
                            t_2.live()
                        },
                    ) as *mut Declaration,
                );
            }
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
            rt::scoped!(VectorDeclarationPtrAllocator, entry_decls = VectorDeclarationPtrAllocator::new());
            for entry in
                rt::each(VectorEnumEntry::begin(&raw mut entries).__i, VectorEnumEntry::end(&raw mut entries).__i)
            {
                VectorDeclarationPtrAllocator::push_back_move_move_5(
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
                let entry_type: *mut BasicTypeExpression = {
                    rt::temp!(t, [basic_string<i8>; 1]);
                    rt::temp!(t_2, VectorStringAllocator);
                    rt::temp!(t_3, VectorTypeExpression);
                    make_node_identifier::<BasicTypeExpression>(
                        {
                            VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                                t_2.p(),
                                initializer_list::<basic_string<i8>> {
                                    __begin: {
                                        let a = t.p() as *mut basic_string<i8>;
                                        <basic_string<i8>>::construct_copy(a, name);
                                        t.live()
                                    } as *const basic_string<i8>,
                                    __size: 1,
                                },
                            );
                            t_2.live()
                        },
                        (*entry).name,
                        {
                            *t_3.p() = VectorTypeExpression::new();
                            t_3.live()
                        },
                    )
                };
                if !union_type.is_null() {
                    union_type =
                        make_node_union_type_expression_type_expression_basic_type_expression(union_type, entry_type)
                            as *mut TypeExpression;
                } else {
                    union_type = entry_type as *mut TypeExpression;
                }
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, VectorDeclarationPtrAllocator);
                VectorDeclarationPtrAllocator::push_back_move_move_5(
                    &raw mut result,
                    make_node_namespace_declaration(
                        {
                            <basic_string<i8>>::construct_copy(t.p(), name);
                            t.live()
                        },
                        {
                            *t_2.p() = VectorDeclarationPtrAllocator::new_move(&raw mut entry_decls);
                            t_2.live()
                        },
                    ) as *mut Declaration,
                );
            }
            VectorDeclarationPtrAllocator::push_back_move_move_5(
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
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            make_node_identifier_string({
                add_move(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            *CONSTEXPR_TYPE_PREFIX.p(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    name,
                );
                t_2.live()
            })
        };
        let constexpr_type_expression: *mut TypeExpression = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            make_node_basic_type_expression(make_node_identifier_string({
                add_move(
                    t_2.p(),
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            *CONSTEXPR_TYPE_PREFIX.p(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    name,
                );
                t_2.live()
            })) as *mut TypeExpression
        };
        let mut base_constexpr_type_expression: optional<*mut TypeExpression> =
            optional::<*mut TypeExpression>::from_nullopt_t_nullopt_t_3(NULLOPT);
        if base_type_expression.to_bool() {
            base_constexpr_type_expression = optional::<*mut TypeExpression>::from_v(rt::ok!(add_constexpr(
                *optional::<*mut TypeExpression>::deref_mut(&raw mut base_type_expression)
            )));
        }
        {
            rt::temp!(t, basic_string<i8>);
            VectorDeclarationPtrAllocator::push_back_move_move_5(
                &raw mut result,
                make_node::<
                    *mut Identifier,
                    AbstractTypeFlag,
                    optional<*mut TypeExpression>,
                    *mut basic_string<i8>,
                    AbstractTypeDeclaration,
                    optional<*mut TypeExpression>,
                    basic_string<i8>,
                >(
                    constexpr_type_identifier,
                    AbstractTypeFlag::Constexpr,
                    base_constexpr_type_expression,
                    {
                        <basic_string<i8>>::construct_copy(t.p(), constexpr_generates);
                        t.live()
                    },
                ) as *mut Declaration,
            );
        }
        let mut type_expr: *mut TypeExpression = std::ptr::null_mut::<TypeExpression>();
        let mut fromconstexpr_identifier: *mut Identifier = std::ptr::null_mut::<Identifier>();
        let mut fromconstexpr_parameter_identifier: *mut Identifier = std::ptr::null_mut::<Identifier>();
        let mut fromconstexpr_body: *mut Statement = std::ptr::null_mut::<Statement>();
        if generate_nonconstexpr {
            {
                rt::temp!(t, VectorStringAllocator);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_3, VectorTypeExpression);
                type_expr = make_node_identifier::<BasicTypeExpression>(
                    {
                        *t.p() = VectorStringAllocator::new();
                        t.live()
                    },
                    make_node_identifier_string({
                        <basic_string<i8>>::construct_copy(t_2.p(), name);
                        t_2.live()
                    }),
                    {
                        *t_3.p() = VectorTypeExpression::new();
                        t_3.live()
                    },
                ) as *mut TypeExpression;
            }
            // return %RawDownCast<Enum>(%FromConstexpr<Base>(o)))
            fromconstexpr_identifier = make_node_identifier_str(c"FromConstexpr".as_ptr());
            fromconstexpr_parameter_identifier = make_node_identifier_str(c"o".as_ptr());
            {
                let mut t = rt::room!([*mut TypeExpression; 1]);
                rt::temp!(t_2, VectorTypeExpression);
                let mut t_3 = rt::room!([*mut TypeExpression; 1]);
                rt::temp!(t_4, VectorTypeExpression);
                rt::temp!(t_5, VectorStringAllocator);
                let mut t_6 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_7, VectorExpressionPtrAllocator_2);
                let mut t_8 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_9, VectorExpressionPtrAllocator_2);
                fromconstexpr_body = make_node_return_statement_intrinsic_call_expression(make_node_ptr_vector::<
                    Identifier,
                    TypeExpression,
                    Expression,
                    IntrinsicCallExpression,
                >(
                    make_node_identifier_str(c"%RawDownCast".as_ptr()),
                    {
                        VectorTypeExpression::construct_from_initializer_list_ptr_initializer_list(
                            t_2.p(),
                            initializer_list::<*mut TypeExpression> {
                                __begin: {
                                    t = [type_expr];
                                    &raw const t
                                } as *const *mut TypeExpression,
                                __size: 1,
                            },
                        );
                        t_2.live()
                    },
                    {
                        VectorExpressionPtrAllocator_2::construct_from_initializer_list_ptr_initializer_list(
                            t_9.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t_8 = [make_node_ptr_vector::<
                                        Identifier,
                                        TypeExpression,
                                        Expression,
                                        IntrinsicCallExpression,
                                    >(
                                        make_node_identifier_str(c"%FromConstexpr".as_ptr()),
                                        {
                                            VectorTypeExpression::construct_from_initializer_list_ptr_initializer_list(
                                                t_4.p(),
                                                initializer_list::<*mut TypeExpression> {
                                                    __begin: {
                                                        t_3 = [*optional::<*mut TypeExpression>::deref_mut(
                                                            &raw mut base_type_expression,
                                                        )];
                                                        &raw const t_3
                                                    }
                                                        as *const *mut TypeExpression,
                                                    __size: 1,
                                                },
                                            );
                                            t_4.live()
                                        },
                                        {
                                            VectorExpressionPtrAllocator_2::construct_from_initializer_list_ptr_initializer_list(t_7.p(), initializer_list::<*mut Expression> { __begin: {
                                    t_6 = [make_node_identifier_expression_string({
                                            *t_5.p() = VectorStringAllocator::new();
                                            t_5.live()
                                        }, fromconstexpr_parameter_identifier) as *mut Expression];
                                    &raw const t_6
                                } as *const *mut Expression, __size: 1 });
                                            t_7.live()
                                        },
                                    ) as *mut Expression];
                                    &raw const t_8
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        t_9.live()
                    },
                )) as *mut Statement;
            }
        }
        rt::local!(enum_description, EnumDescription);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, VectorEnumDescriptionEntry);
            EnumDescription::construct(
                enum_description,
                *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
                {
                    <basic_string<i8>>::construct_copy(t.p(), name);
                    t.live()
                },
                {
                    <basic_string<i8>>::construct_copy(t_2.p(), constexpr_generates);
                    t_2.live()
                },
                is_open,
                {
                    *t_3.p() = VectorEnumDescriptionEntry::new();
                    t_3.live()
                },
            );
        }
        let _enum_description = rt::guard(enum_description);
        rt::scoped!(VectorDeclarationPtrAllocator, entry_decls = VectorDeclarationPtrAllocator::new());
        for entry in rt::each(VectorEnumEntry::begin(&raw mut entries).__i, VectorEnumEntry::end(&raw mut entries).__i)
        {
            rt::local!(entry_name, basic_string<i8>);
            <basic_string<i8>>::construct_copy(entry_name, &raw const (*(*entry).name).value);
            let _entry_name = rt::guard(entry_name);
            let mut entry_constexpr_type = rt::room!(basic_string<i8>);
            add_str(&raw mut entry_constexpr_type, *CONSTEXPR_TYPE_PREFIX.p(), entry_name);
            let _entry_constexpr_type = rt::guard(&raw mut entry_constexpr_type);
            rt::local!(alias_entry, basic_string<i8>);
            <basic_string<i8>>::construct(alias_entry);
            let _alias_entry = rt::guard(alias_entry);
            if OptionalStringBasicString::to_bool(&raw const (*entry).alias_entry) {
                {
                    rt::temp!(t, basic_string<i8>);
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::assign_move(alias_entry, {
                        add_move(
                            t_2.p(),
                            {
                                add_str_string(t.p(), constexpr_generates, c"::".as_ptr());
                                t.live()
                            },
                            OptionalStringBasicString::deref(&raw const (*entry).alias_entry),
                        );
                        t_2.live()
                    });
                }
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                VectorEnumDescriptionEntry::emplace_back_string_basic_string(
                    &raw mut (*enum_description).entries,
                    {
                        add_move(
                            t_2.p(),
                            {
                                add_str_string(t.p(), constexpr_generates, c"::".as_ptr());
                                t.live()
                            },
                            entry_name,
                        );
                        t_2.live()
                    },
                    alias_entry,
                );
            }
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                VectorDeclarationPtrAllocator::push_back_move_move_5(
                    &raw mut entry_decls,
                    make_node::<
                        *mut Identifier,
                        AbstractTypeFlag,
                        *mut TypeExpression,
                        *mut basic_string<i8>,
                        AbstractTypeDeclaration,
                        *mut TypeExpression,
                        basic_string<i8>,
                    >(
                        make_node_identifier_string({
                            <basic_string<i8>>::construct_copy(t.p(), &raw const entry_constexpr_type);
                            t.live()
                        }),
                        AbstractTypeFlag::Constexpr,
                        constexpr_type_expression,
                        {
                            <basic_string<i8>>::construct_copy(t_2.p(), constexpr_generates);
                            t_2.live()
                        },
                    ) as *mut Declaration,
                );
            }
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
                    rt::temp!(t, basic_string<i8>);
                    make_node_identifier_string({
                        add_str(t.p(), c"constexpr constant ".as_ptr(), entry_name);
                        t.live()
                    })
                };
                {
                    rt::temp!(t, VectorStringAllocator);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, VectorTypeExpression);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    VectorDeclarationPtrAllocator::push_back_move_move_5(
                        &raw mut entry_decls,
                        make_node_extern_const_declaration(
                            constexpr_constant_name,
                            make_node_identifier::<BasicTypeExpression>(
                                {
                                    *t.p() = VectorStringAllocator::new();
                                    t.live()
                                },
                                make_node_identifier_string({
                                    <basic_string<i8>>::construct_copy(t_2.p(), &raw const entry_constexpr_type);
                                    t_2.live()
                                }),
                                {
                                    *t_3.p() = VectorTypeExpression::new();
                                    t_3.live()
                                },
                            ),
                            {
                                add_move(
                                    t_5.p(),
                                    {
                                        add_str_string(t_4.p(), constexpr_generates, c"::".as_ptr());
                                        t_4.live()
                                    },
                                    entry_name,
                                );
                                t_5.live()
                            },
                        ) as *mut Declaration,
                    );
                }
                {
                    let mut t = rt::room!([*mut TypeExpression; 2]);
                    rt::temp!(t_2, VectorTypeExpression);
                    let mut t_3 = rt::room!([*mut TypeExpression; 1]);
                    rt::temp!(t_4, VectorTypeExpression);
                    rt::temp!(t_5, VectorStringAllocator);
                    let mut t_6 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_7, VectorExpressionPtrAllocator_2);
                    rt::temp!(t_8, VectorStatementPtrAllocator_2);
                    let mut t_9 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_10, VectorExpressionPtrAllocator_2);
                    VectorDeclarationPtrAllocator::push_back_move_move_5(
                        &raw mut entry_decls,
                        make_node_const_declaration(
                            (*entry).name,
                            *optional::<*mut TypeExpression>::deref(&raw const (*entry).type_),
                            make_node_ptr_vector::<Identifier, TypeExpression, Expression, IntrinsicCallExpression>(
                                make_node_identifier_str(c"%RawDownCast".as_ptr()),
                                {
                                    VectorTypeExpression::construct_from_initializer_list_ptr_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut TypeExpression> {
                                            __begin: {
                                                t = [
                                                    *optional::<*mut TypeExpression>::deref(&raw const (*entry).type_),
                                                    *optional::<*mut TypeExpression>::deref_mut(
                                                        &raw mut base_type_expression,
                                                    ),
                                                ];
                                                &raw const t
                                            }
                                                as *const *mut TypeExpression,
                                            __size: 2,
                                        },
                                    );
                                    t_2.live()
                                },
                                {
                                    VectorExpressionPtrAllocator_2::construct_from_initializer_list_ptr_initializer_list(t_10.p(), initializer_list::<*mut Expression> { __begin: {
                            t_9 = [rt::ok!(make_call_identifier(make_node_identifier_str(c"FromConstexpr".as_ptr()), {
                                    VectorTypeExpression::construct_from_initializer_list_ptr_initializer_list(t_4.p(), initializer_list::<*mut TypeExpression> { __begin: {
                                        t_3 = [type_expr];
                                        &raw const t_3
                                    } as *const *mut TypeExpression, __size: 1 });
                                    t_4.live()
                                }, {
                                    VectorExpressionPtrAllocator_2::construct_from_initializer_list_ptr_initializer_list(t_7.p(), initializer_list::<*mut Expression> { __begin: {
                                        t_6 = [make_node_identifier_expression_string({
                                                *t_5.p() = VectorStringAllocator::new();
                                                t_5.live()
                                            }, constexpr_constant_name) as *mut Expression];
                                        &raw const t_6
                                    } as *const *mut Expression, __size: 1 });
                                    t_7.live()
                                }, {
                                    *t_8.p() = VectorStatementPtrAllocator_2::new();
                                    t_8.live()
                                }))];
                            &raw const t_9
                        } as *const *mut Expression, __size: 1 });
                                    t_10.live()
                                },
                            ),
                        ) as *mut Declaration,
                    );
                }
            } else {
                // namespace Enum {
                //   const kEntry0: constexpr kEntry0 constexpr 'Enum::kEntry0';
                // }
                {
                    rt::temp!(t, VectorStringAllocator);
                    rt::temp!(t_2, basic_string<i8>);
                    rt::temp!(t_3, VectorTypeExpression);
                    rt::temp!(t_4, basic_string<i8>);
                    rt::temp!(t_5, basic_string<i8>);
                    VectorDeclarationPtrAllocator::push_back_move_move_5(
                        &raw mut entry_decls,
                        make_node_extern_const_declaration(
                            (*entry).name,
                            make_node_identifier::<BasicTypeExpression>(
                                {
                                    *t.p() = VectorStringAllocator::new();
                                    t.live()
                                },
                                make_node_identifier_string({
                                    <basic_string<i8>>::construct_copy(t_2.p(), &raw const entry_constexpr_type);
                                    t_2.live()
                                }),
                                {
                                    *t_3.p() = VectorTypeExpression::new();
                                    t_3.live()
                                },
                            ),
                            {
                                add_move(
                                    t_5.p(),
                                    {
                                        add_str_string(t_4.p(), constexpr_generates, c"::".as_ptr());
                                        t_4.live()
                                    },
                                    entry_name,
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
                let entry_constexpr_type_expr: *mut TypeExpression = {
                    rt::temp!(t, [basic_string<i8>; 1]);
                    rt::temp!(t_2, VectorStringAllocator);
                    rt::temp!(t_3, basic_string<i8>);
                    rt::temp!(t_4, VectorTypeExpression);
                    make_node_identifier::<BasicTypeExpression>(
                        {
                            VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                                t_2.p(),
                                initializer_list::<basic_string<i8>> {
                                    __begin: {
                                        let a = t.p() as *mut basic_string<i8>;
                                        <basic_string<i8>>::construct_copy(a, name);
                                        t.live()
                                    } as *const basic_string<i8>,
                                    __size: 1,
                                },
                            );
                            t_2.live()
                        },
                        make_node_identifier_string({
                            <basic_string<i8>>::construct_copy(t_3.p(), &raw const entry_constexpr_type);
                            t_3.live()
                        }),
                        {
                            *t_4.p() = VectorTypeExpression::new();
                            t_4.live()
                        },
                    ) as *mut TypeExpression
                };
                rt::local!(parameters, ParameterList);
                ParameterList::construct(parameters);
                let _parameters = rt::guard(parameters);
                VectorIdentifier_2::push_back_4(&raw mut (*parameters).names, fromconstexpr_parameter_identifier);
                VectorTypeExpression::push_back_4(&raw mut (*parameters).types, entry_constexpr_type_expr);
                {
                    let mut t = rt::room!([*mut TypeExpression; 2]);
                    rt::temp!(t_2, VectorTypeExpression);
                    rt::temp!(t_3, ParameterList);
                    rt::temp!(t_4, VectorLabelAndTypes);
                    VectorDeclarationPtrAllocator::push_back_move_move_5(
                        &raw mut result,
                        make_node_specialization_declaration::<Statement>(
                            false,
                            fromconstexpr_identifier,
                            {
                                VectorTypeExpression::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut TypeExpression> {
                                        __begin: {
                                            t = [type_expr, entry_constexpr_type_expr];
                                            &raw const t
                                        }
                                            as *const *mut TypeExpression,
                                        __size: 2,
                                    },
                                );
                                t_2.live()
                            },
                            {
                                ParameterList::construct_move(t_3.p(), parameters);
                                t_3.live()
                            },
                            type_expr,
                            {
                                *t_4.p() = VectorLabelAndTypes::new();
                                t_4.live()
                            },
                            fromconstexpr_body,
                        ) as *mut Declaration,
                    );
                }
            }
        }
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, VectorDeclarationPtrAllocator);
            VectorDeclarationPtrAllocator::push_back_move_move_5(
                &raw mut result,
                make_node_namespace_declaration(
                    {
                        <basic_string<i8>>::construct_copy(t.p(), name);
                        t.live()
                    },
                    {
                        *t_2.p() = VectorDeclarationPtrAllocator::new_move(&raw mut entry_decls);
                        t_2.live()
                    },
                ) as *mut Declaration,
            );
        }
        {
            rt::temp!(t, EnumDescription);
            Ast::add_enum_description(ContextualVariable::<CurrentAst, Ast>::get(), {
                EnumDescription::construct_move(t.p(), enum_description);
                t.live()
            });
        }
    }
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new::<VectorDeclarationPtrAllocator>(
                &mut rt::scoped(VectorDeclarationPtrAllocator::new_move(&raw mut result)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_typeswitch_statement(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let expression: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let mut cases = rt::room!(VectorTypeswitchCase);
    ParseResultIterator::next_as_4::<VectorTypeswitchCase>(&raw mut cases, child_results);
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
        VectorStatementPtrAllocator_2::push_back_move_move_5(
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
    while i < VectorTypeswitchCase::size(&raw const cases) {
        {
            rt::local!(current_source_position, ContextualVariableScope<CurrentSourcePosition, SourcePosition>);
            ContextualVariableScope::<CurrentSourcePosition, SourcePosition>::construct(
                current_source_position,
                &raw mut (*VectorTypeswitchCase::index(&raw mut cases, i)).pos,
            );
            let _current_source_position = rt::guard(current_source_position);
            let mut value = make_node_identifier_expression_identifier(make_node_identifier_str(c"__value".as_ptr()))
                as *mut Expression;
            if i >= 1 {
                value = make_node_assume_type_impossible_expression(accumulated_types, value) as *mut Expression;
            }
            let case_block: *mut BlockStatement = if i < VectorTypeswitchCase::size(&raw const cases).wrapping_sub(1) {
                {
                    let mut t = rt::room!([*mut TypeExpression; 1]);
                    rt::temp!(t_4, VectorTypeExpression);
                    let mut t_5 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_2, VectorExpressionPtrAllocator_2);
                    let mut t_6 = rt::room!([*mut Statement; 1]);
                    rt::temp!(t_3, VectorStatementPtrAllocator_2);
                    value = rt::ok!(make_call_identifier(
                        make_node_identifier_str(c"Cast".as_ptr()),
                        {
                            VectorTypeExpression::construct_from_initializer_list_ptr_initializer_list(
                                t_4.p(),
                                initializer_list::<*mut TypeExpression> {
                                    __begin: {
                                        t = [(*VectorTypeswitchCase::index(&raw mut cases, i)).type_];
                                        &raw const t
                                    } as *const *mut TypeExpression,
                                    __size: 1,
                                },
                            );
                            t_4.live()
                        },
                        {
                            VectorExpressionPtrAllocator_2::construct_from_initializer_list_ptr_initializer_list(
                                t_2.p(),
                                initializer_list::<*mut Expression> {
                                    __begin: {
                                        t_5 = [value];
                                        &raw const t_5
                                    } as *const *mut Expression,
                                    __size: 1,
                                },
                            );
                            t_2.live()
                        },
                        {
                            VectorStatementPtrAllocator_2::construct_from_initializer_list_ptr_initializer_list(
                                t_3.p(),
                                initializer_list::<*mut Statement> {
                                    __begin: {
                                        t_6 = [make_node_expression_statement_ptr::<IdentifierExpression>(
                                            make_node_identifier_expression_identifier(make_node_identifier_str(
                                                *NEXT_CASE_LABEL_NAME.p(),
                                            )),
                                        ) as *mut Statement];
                                        &raw const t_6
                                    } as *const *mut Statement,
                                    __size: 1,
                                },
                            );
                            t_3.live()
                        }
                    ));
                }
                make_node_block_statement()
            } else {
                current_block
            };
            let mut name: *mut Identifier = if (*VectorTypeswitchCase::index(&raw mut cases, i)).name.to_bool() {
                *optional::<*mut Identifier>::deref_mut(&raw mut (*VectorTypeswitchCase::index(&raw mut cases, i)).name)
            } else {
                make_node_identifier_str(c"__case_value".as_ptr())
            };
            if (*VectorTypeswitchCase::index(&raw mut cases, i)).name.to_bool() {
                name = *optional::<*mut Identifier>::deref_mut(
                    &raw mut (*VectorTypeswitchCase::index(&raw mut cases, i)).name,
                );
            }
            VectorStatementPtrAllocator_2::push_back_move_move_5(
                &raw mut (*case_block).statements,
                make_node::<
                    bool,
                    *mut Identifier,
                    *mut TypeExpression,
                    *mut Expression,
                    VarDeclarationStatement,
                    *mut TypeExpression,
                    *mut Expression,
                >(true, name, (*VectorTypeswitchCase::index(&raw mut cases, i)).type_, value)
                    as *mut Statement,
            );
            VectorStatementPtrAllocator_2::push_back_4(
                &raw mut (*case_block).statements,
                (*VectorTypeswitchCase::index(&raw mut cases, i)).block,
            );
            if i < VectorTypeswitchCase::size(&raw const cases).wrapping_sub(1) {
                let next_block: *mut BlockStatement = make_node_block_statement();
                {
                    rt::temp!(t, ParameterList);
                    VectorStatementPtrAllocator_2::push_back_move_move_5(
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
                    (*VectorTypeswitchCase::index(&raw mut cases, i)).type_,
                ) as *mut TypeExpression
            } else {
                (*VectorTypeswitchCase::index(&raw mut cases, i)).type_
            };
        }
        i += 1;
    }
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolderVtable<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_typeswitch_case(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let name: optional<*mut Identifier> = ParseResultIterator::next_as::<optional<*mut Identifier>>(child_results);
    let type_: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let block: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<TypeswitchCase, ParseResultHolderVtable<TypeswitchCase>>(
                TypeswitchCase { pos: (*ParseResultIterator::matched_input(child_results)).pos, name, type_, block },
            ))
            .0,
        )
    };
}

pub unsafe fn make_while_statement(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let condition: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let body: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
    let result = make_node_while_statement(condition, body) as *mut Statement;
    check_not_deferred_statement(result);
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolderVtable<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_return_statement(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let value: optional<*mut Expression> = ParseResultIterator::next_as::<optional<*mut Expression>>(child_results);
    let result = make_node_return_statement_expression_ptr_optional(value) as *mut Statement;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolderVtable<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_tail_call_statement(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let value: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let result = make_node_tail_call_statement(CallExpression::cast(value as *mut AstNode)) as *mut Statement;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolderVtable<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_var_declaration_statement(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let kind: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let const_qualified: bool = eq_str(&raw const (*kind).value, c"const".as_ptr());
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    if !is_lower_camel_case(<basic_string<i8>>::to_string_view(&raw const (*name).value)) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            naming_convention_error(
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"Variable".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                name,
                {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"lowerCamelCase".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
            );
        }
    }
    let type_: optional<*mut TypeExpression> =
        ParseResultIterator::next_as::<optional<*mut TypeExpression>>(child_results);
    let mut initializer: optional<*mut Expression> = optional::<*mut Expression>::new_4();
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
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolderVtable<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_break_statement(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let result = make_node_2::<BreakStatement>() as *mut Statement;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolderVtable<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_continue_statement(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let result = make_node_2::<ContinueStatement>() as *mut Statement;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolderVtable<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_goto_statement(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let label: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let mut arguments = rt::room!(VectorExpressionPtrAllocator_2);
    ParseResultIterator::next_as_4::<VectorExpressionPtrAllocator_2>(&raw mut arguments, child_results);
    let _arguments = rt::guard(&raw mut arguments);
    let result = make_node_goto_statement(
        label,
        &mut rt::scoped(VectorExpressionPtrAllocator_2::new_move(&raw mut arguments)).0,
    ) as *mut Statement;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolderVtable<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_block_statement(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let deferred: bool = ParseResultIterator::next_as_2::<bool>(child_results);
    let mut statements = rt::room!(VectorStatementPtrAllocator_2);
    ParseResultIterator::next_as_4::<VectorStatementPtrAllocator_2>(&raw mut statements, child_results);
    let _statements = rt::guard(&raw mut statements);
    for statement in rt::values(
        VectorStatementPtrAllocator_2::begin(&raw mut statements).__i,
        VectorStatementPtrAllocator_2::end(&raw mut statements).__i,
    ) {
        check_not_deferred_statement(statement);
    }
    let result = make_node_vector::<bool, *mut Statement, BlockStatement>(
        deferred,
        &mut rt::scoped(VectorStatementPtrAllocator_2::new_move(&raw mut statements)).0,
    ) as *mut Statement;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolderVtable<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_try_label_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let try_block: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
    check_not_deferred_statement(try_block);
    let mut result = try_block;
    let mut handlers = rt::room!(VectorTryHandler);
    ParseResultIterator::next_as_4::<VectorTryHandler>(&raw mut handlers, child_results);
    let _handlers = rt::guard(&raw mut handlers);
    if VectorTryHandler::empty(&raw const handlers) {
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
    while i < VectorTryHandler::size(&raw const handlers) {
        if i != 0 && matches!((**VectorTryHandler::index(&raw mut handlers, i)).handler_kind, HandlerKind::Catch) {
            {
                rt::temp!(t, MessageBuilder);
                MessageBuilder::position(
                    {
                        error::<*const [i8; 153], *const [i8; 153]>(t.p(), rt::literal(b"A catch handler always has to be first, before any label handler, to avoid ambiguity about whether it catches exceptions from preceding handlers or not.\0"));
                        t.live()
                    },
                    (**VectorTryHandler::index(&raw mut handlers, i)).base.pos,
                );
            }
        }
        result = make_node_expression_statement_ptr::<TryLabelExpression>(
            make_node_try_label_expression_statement_expression(
                make_node_statement_expression_statement(result),
                *VectorTryHandler::index(&raw mut handlers, i),
            ),
        ) as *mut Statement;
        i += 1;
    }
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolderVtable<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_for_loop_statement(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let var_decl: optional<*mut Statement> = ParseResultIterator::next_as::<optional<*mut Statement>>(child_results);
    let test: optional<*mut Expression> = ParseResultIterator::next_as::<optional<*mut Expression>>(child_results);
    let mut action: optional<*mut Expression> =
        ParseResultIterator::next_as::<optional<*mut Expression>>(child_results);
    let mut action_stmt: optional<*mut Statement> = optional::<*mut Statement>::new_4();
    if action.to_bool() {
        optional::<*mut Statement>::assign_v_ptr_move::<ExpressionStatement>(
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
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Statement, ParseResultHolderVtable<*mut Statement>>(result)).0,
        )
    };
}

pub unsafe fn make_label_block(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let label: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    if !is_upper_camel_case(<basic_string<i8>>::to_string_view(&raw const (*label).value)) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            naming_convention_error(
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"Label".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                label,
                {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"UpperCamelCase".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
            );
        }
    }
    let mut parameters = rt::room!(ParameterList);
    ParseResultIterator::next_as_3::<ParameterList>(&raw mut parameters, child_results);
    let _parameters = rt::guard(&raw mut parameters);
    let body: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
    let result: *mut TryHandler = {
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
            label,
            {
                ParameterList::construct_move(t.p(), &raw mut parameters);
                t.live()
            },
            body,
        )
    };
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut TryHandler, ParseResultHolderVtable<*mut TryHandler>>(result)).0,
        )
    };
}

pub unsafe fn make_catch_block(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut parameter_names = rt::room!(VectorStringAllocator);
    ParseResultIterator::next_as_4::<VectorStringAllocator>(&raw mut parameter_names, child_results);
    let _parameter_names = rt::guard(&raw mut parameter_names);
    let body: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
    for variable in rt::each(
        VectorStringAllocator::begin(&raw mut parameter_names).__i,
        VectorStringAllocator::end(&raw mut parameter_names).__i,
    ) {
        if !is_lower_camel_case(<basic_string<i8>>::to_string_view(variable)) {
            {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                naming_convention_error_string(
                    {
                        <basic_string<i8>>::construct_with_s(t.p(), c"Exception".as_ptr(), rt::zeroed!(allocator<i8>));
                        t.live()
                    },
                    variable,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t_2.p(),
                            c"lowerCamelCase".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_2.live()
                    },
                    *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get(),
                );
            }
        }
    }
    if VectorStringAllocator::size(&raw const parameter_names) != 2 {
        {
            report_error::<*const [i8; 131], *const [i8; 131]>(rt::literal(b"A catch clause needs to have exactly two parameters: The exception and the message. How about: \"catch (exception, message) { ...\".\0"));
            return rt::nothing();
        };
    }
    rt::local!(parameters, ParameterList);
    ParameterList::construct(parameters);
    let _parameters = rt::guard(parameters);
    {
        rt::temp!(t, basic_string<i8>);
        VectorIdentifier_2::push_back_move_move_5(
            &raw mut (*parameters).names,
            make_node_identifier_string({
                <basic_string<i8>>::construct_copy(t.p(), VectorStringAllocator::index(&raw mut parameter_names, 0));
                t.live()
            }),
        );
    }
    VectorTypeExpression::push_back_move_move_5(
        &raw mut (*parameters).types,
        make_node_identifier::<BasicTypeExpression>(
            &mut rt::scoped(VectorStringAllocator::new()).0,
            make_node_identifier_str(c"JSAny".as_ptr()),
            &mut rt::scoped(VectorTypeExpression::new()).0,
        ) as *mut TypeExpression,
    );
    {
        rt::temp!(t, basic_string<i8>);
        VectorIdentifier_2::push_back_move_move_5(
            &raw mut (*parameters).names,
            make_node_identifier_string({
                <basic_string<i8>>::construct_copy(t.p(), VectorStringAllocator::index(&raw mut parameter_names, 1));
                t.live()
            }),
        );
    }
    VectorTypeExpression::push_back_move_move_5(
        &raw mut (*parameters).types,
        make_node_union_type_expression_basic_type_expression(
            make_node_identifier::<BasicTypeExpression>(
                &mut rt::scoped(VectorStringAllocator::new()).0,
                make_node_identifier_str(c"JSMessageObject".as_ptr()),
                &mut rt::scoped(VectorTypeExpression::new()).0,
            ),
            make_node_identifier::<BasicTypeExpression>(
                &mut rt::scoped(VectorStringAllocator::new()).0,
                make_node_identifier_str(c"TheHole".as_ptr()),
                &mut rt::scoped(VectorTypeExpression::new()).0,
            ),
        ) as *mut TypeExpression,
    );
    (*parameters).has_varargs = false;
    let result: *mut TryHandler = {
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
            HandlerKind::Catch,
            make_node_identifier_str(*CATCH_LABEL_NAME.p()),
            {
                ParameterList::construct_move(t.p(), parameters);
                t.live()
            },
            body,
        )
    };
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut TryHandler, ParseResultHolderVtable<*mut TryHandler>>(result)).0,
        )
    };
}

pub unsafe fn make_expression_with_source(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let e: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    *ret = {
        rt::temp!(t, ExpressionWithSource);
        rt::temp!(t_2, ParseResult);
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
            *t_2.p() = ParseResult::new_3::<ExpressionWithSource>({
                let v = t.p();
                (*v).expression = e;
                MatchedInput::to_string(&raw mut (*v).source, ParseResultIterator::matched_input(child_results));
                t.live()
            });
            t_2.live()
        })
    };
}

pub unsafe fn make_identifier(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut name = rt::room!(basic_string<i8>);
    ParseResultIterator::next_as_3::<basic_string<i8>>(&raw mut name, child_results);
    let _name = rt::guard(&raw mut name);
    let result: *mut Identifier = {
        rt::temp!(t, basic_string<i8>);
        make_node_identifier_string({
            <basic_string<i8>>::construct_move(t.p(), &raw mut name);
            t.live()
        })
    };
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Identifier, ParseResultHolderVtable<*mut Identifier>>(result)).0,
        )
    };
}

pub unsafe fn make_identifier_from_matched_input(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    *ret = {
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, ParseResult);
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
            *t_2.p() = ParseResult::new_2::<*mut Identifier, ParseResultHolderVtable<*mut Identifier>>(
                make_node_identifier_string({
                    MatchedInput::to_string(t.p(), ParseResultIterator::matched_input(child_results));
                    t.live()
                }),
            );
            t_2.live()
        })
    };
}

pub unsafe fn make_right_shift_identifier(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut str_ = rt::room!(basic_string<i8>);
    MatchedInput::to_string(&raw mut str_, ParseResultIterator::matched_input(child_results));
    let _str = rt::guard(&raw mut str_);
    for character in
        rt::values(<basic_string<i8>>::begin(&raw mut str_).__i, <basic_string<i8>>::end(&raw mut str_).__i)
    {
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
        rt::temp!(t, basic_string<i8>);
        rt::temp!(t_2, ParseResult);
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
            *t_2.p() = ParseResult::new_2::<*mut Identifier, ParseResultHolderVtable<*mut Identifier>>(
                make_node_identifier_string({
                    <basic_string<i8>>::construct_copy(t.p(), &raw const str_);
                    t.live()
                }),
            );
            t_2.live()
        })
    };
}

pub unsafe fn make_namespace_qualification(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let global_namespace: bool = ParseResultIterator::next_as_2::<bool>(child_results);
    let mut namespace_qualification = rt::room!(VectorStringAllocator);
    ParseResultIterator::next_as_4::<VectorStringAllocator>(&raw mut namespace_qualification, child_results);
    let _namespace_qualification = rt::guard(&raw mut namespace_qualification);
    if global_namespace {
        {
            rt::temp!(t, basic_string<i8>);
            VectorStringAllocator::insert_move_string(
                &raw mut namespace_qualification,
                __wrap_iter::<*const basic_string<i8>>::from_ptr(VectorStringAllocator::begin(
                    &raw mut namespace_qualification,
                )),
                {
                    <basic_string<i8>>::construct_with_s(t.p(), rt::EMPTY.as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
            );
        }
    }
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new::<VectorStringAllocator>(
                &mut rt::scoped(VectorStringAllocator::new_move(&raw mut namespace_qualification)).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_identifier_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut namespace_qualification = rt::room!(VectorStringAllocator);
    ParseResultIterator::next_as_4::<VectorStringAllocator>(&raw mut namespace_qualification, child_results);
    let _namespace_qualification = rt::guard(&raw mut namespace_qualification);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let mut generic_arguments = rt::room!(VectorTypeExpression);
    ParseResultIterator::next_as_4::<VectorTypeExpression>(&raw mut generic_arguments, child_results);
    let _generic_arguments = rt::guard(&raw mut generic_arguments);
    let result = make_node_identifier::<IdentifierExpression>(
        &mut rt::scoped(VectorStringAllocator::new_move(&raw mut namespace_qualification)).0,
        name,
        &mut rt::scoped(VectorTypeExpression::new_move(&raw mut generic_arguments)).0,
    ) as *mut Expression;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_field_access_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let object: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let field: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let result = make_node_field_access_expression(object, field) as *mut Expression;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_reference_field_access_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let object: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let field: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    // `a->b` is equivalent to `(*a).b`.
    let deref = make_node_dereference_expression(object) as *mut Expression;
    let result = make_node_field_access_expression(deref, field) as *mut Expression;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_element_access_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let object: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let field: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let result = make_node_element_access_expression_expression(object, field) as *mut Expression;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_dereference_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let reference: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let result = make_node_dereference_expression(reference) as *mut Expression;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_struct_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let type_: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let mut initializers = rt::room!(VectorNameAndExpression);
    ParseResultIterator::next_as_4::<VectorNameAndExpression>(&raw mut initializers, child_results);
    let _initializers = rt::guard(&raw mut initializers);
    let result = make_node_vector::<*mut TypeExpression, NameAndExpression, StructExpression>(
        type_,
        &mut rt::scoped(VectorNameAndExpression::new_move(&raw mut initializers)).0,
    ) as *mut Expression;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_assignment_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let location: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let mut op = rt::room!(OptionalStringBasicString);
    ParseResultIterator::next_as_optional::<basic_string<i8>>(&raw mut op, child_results);
    let _op = rt::guard(&raw mut op);
    let value: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let result: *mut Expression = {
        rt::temp!(t, OptionalStringBasicString);
        make_node_ptr::<Expression, OptionalStringBasicString, *mut Expression, AssignmentExpression>(
            location,
            {
                OptionalStringBasicString::construct_move(t.p(), &raw mut op);
                t.live()
            },
            value,
        ) as *mut Expression
    };
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_floating_point_literal_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let value: f64 = ParseResultIterator::next_as::<f64>(child_results);
    let result = make_node_floating_point_literal_expression(value) as *mut Expression;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_integer_literal_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let value: IntegerLiteral = ParseResultIterator::next_as::<IntegerLiteral>(child_results);
    let result = make_node_integer_literal_expression(value) as *mut Expression;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_string_literal_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let mut literal = rt::room!(basic_string<i8>);
    ParseResultIterator::next_as_3::<basic_string<i8>>(&raw mut literal, child_results);
    let _literal = rt::guard(&raw mut literal);
    let result: *mut Expression = {
        rt::temp!(t, basic_string<i8>);
        make_node_string_literal_expression({
            <basic_string<i8>>::construct_move(t.p(), &raw mut literal);
            t.live()
        }) as *mut Expression
    };
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_increment_decrement_expression_postfix(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let location: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let op: IncrementDecrementOperator = ParseResultIterator::next_as_2::<IncrementDecrementOperator>(child_results);
    let result = make_node_ptr_2::<Expression, IncrementDecrementOperator, bool, IncrementDecrementExpression>(
        location, op, true,
    ) as *mut Expression;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_increment_decrement_expression_prefix(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let op: IncrementDecrementOperator = ParseResultIterator::next_as_2::<IncrementDecrementOperator>(child_results);
    let location: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let result = make_node_ptr_2::<Expression, IncrementDecrementOperator, bool, IncrementDecrementExpression>(
        location, op, false,
    ) as *mut Expression;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_logical_or_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let left: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let right: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let result = make_node_logical_or_expression(left, right) as *mut Expression;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_logical_and_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let left: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let right: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let result = make_node_logical_and_expression(left, right) as *mut Expression;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_conditional_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let condition: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let if_true: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let if_false: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let result = make_node_ptr_2::<Expression, *mut Expression, *mut Expression, ConditionalExpression>(
        condition, if_true, if_false,
    ) as *mut Expression;
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<*mut Expression, ParseResultHolderVtable<*mut Expression>>(result)).0,
        )
    };
}

pub unsafe fn make_label_and_types(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    if !is_upper_camel_case(<basic_string<i8>>::to_string_view(&raw const (*name).value)) {
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            naming_convention_error(
                {
                    <basic_string<i8>>::construct_with_s(t.p(), c"Label".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                },
                name,
                {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"UpperCamelCase".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    t_2.live()
                },
            );
        }
    }
    let mut types = rt::room!(VectorTypeExpression);
    ParseResultIterator::next_as_4::<VectorTypeExpression>(&raw mut types, child_results);
    let _types = rt::guard(&raw mut types);
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new::<LabelAndTypes>(
                &mut rt::scoped(LabelAndTypes { name, types: VectorTypeExpression::new_move(&raw mut types) }).0,
            ))
            .0,
        )
    };
}

pub unsafe fn make_name_and_type(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let type_: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(
                ParseResult::new_2::<NameAndTypeExpression, ParseResultHolderVtable<NameAndTypeExpression>>(
                    NameAndTypeExpression { name, type_ },
                ),
            )
            .0,
        )
    };
}

pub unsafe fn make_enum_entry(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, SetStringString);
        rt::temp!(t_3, [basic_string<i8>; 1]);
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
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            let a = t_3.p() as *mut basic_string<i8>;
                            <basic_string<i8>>::construct_with_s(
                                a,
                                *ANNOTATION_SAME_ENUM_VALUE_AS.p(),
                                rt::zeroed!(allocator<i8>),
                            );
                            t_3.live()
                        } as *const basic_string<i8>,
                        __size: 1,
                    },
                    rt::zeroed!(less<basic_string<i8>>),
                );
                t_2.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let _conditions = rt::scoped(VectorConditionalAnnotation::new());
    let mut alias_entry = rt::room!(OptionalStringBasicString);
    {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::get_string_param(&raw mut alias_entry, annotations, {
            <basic_string<i8>>::construct_with_s(t.p(), *ANNOTATION_SAME_ENUM_VALUE_AS.p(), rt::zeroed!(allocator<i8>));
            t.live()
        });
    }
    let _alias_entry = rt::guard(&raw mut alias_entry);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let type_: optional<*mut TypeExpression> =
        ParseResultIterator::next_as::<optional<*mut TypeExpression>>(child_results);
    *ret = {
        rt::temp!(t, EnumEntry);
        rt::temp!(t_2, ParseResult);
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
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

pub unsafe fn make_name_and_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let expression: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<NameAndExpression, ParseResultHolderVtable<NameAndExpression>>(
                NameAndExpression { name, expression },
            ))
            .0,
        )
    };
}

pub unsafe fn make_name_and_expression_from_expression(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let expression: *mut Expression = ParseResultIterator::next_as::<*mut Expression>(child_results);
    let id: *mut IdentifierExpression = IdentifierExpression::dynamic_cast(expression as *mut AstNode);
    if !id.is_null() {
        if !VectorTypeExpression::empty(&raw const (*id).generic_arguments)
            || !VectorStringAllocator::empty(&raw const (*id).namespace_qualification)
        {
            {
                report_error::<*const [i8; 50], *const [i8; 50]>(rt::literal(
                    b"expected a plain identifier without qualification\0",
                ));
                return rt::nothing();
            };
        }
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new_2::<NameAndExpression, ParseResultHolderVtable<NameAndExpression>>(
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

pub unsafe fn make_annotation(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    *ret = {
        rt::temp!(t, Annotation);
        rt::temp!(t_2, ParseResult);
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v({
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

pub unsafe fn make_class_field(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    rt::local!(annotations, AnnotationSet);
    {
        rt::temp!(t, [basic_string<i8>; 5]);
        rt::temp!(t_2, SetStringString);
        rt::temp!(t_3, [basic_string<i8>; 2]);
        rt::temp!(t_4, SetStringString);
        AnnotationSet::construct(
            annotations,
            child_results,
            {
                SetStringString::construct_with_il_string(
                    t_2.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            {
                                let a = t.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(
                                    a,
                                    *ANNOTATION_CPP_RELAXED_STORE.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    *ANNOTATION_CPP_RELAXED_LOAD.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(2),
                                    *ANNOTATION_CPP_RELEASE_STORE.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(3),
                                    *ANNOTATION_CPP_ACQUIRE_LOAD.p(),
                                    rt::zeroed!(allocator<i8>),
                                );

                                <basic_string<i8>>::construct_with_s(
                                    a.add(4),
                                    *ANNOTATION_CUSTOM_WEAK_MARKING.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t.live()
                        } as *const basic_string<i8>,
                        __size: 5,
                    },
                    rt::zeroed!(less<basic_string<i8>>),
                );
                t_2.live()
            },
            {
                SetStringString::construct_with_il_string(
                    t_4.p(),
                    initializer_list::<basic_string<i8>> {
                        __begin: {
                            {
                                let a = t_3.p() as *mut basic_string<i8>;
                                <basic_string<i8>>::construct_with_s(a, *ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>));

                                <basic_string<i8>>::construct_with_s(
                                    a.add(1),
                                    *ANNOTATION_IFNOT.p(),
                                    rt::zeroed!(allocator<i8>),
                                );
                            }
                            t_3.live()
                        } as *const basic_string<i8>,
                        __size: 2,
                    },
                    rt::zeroed!(less<basic_string<i8>>),
                );
                t_4.live()
            },
        );
    }
    let _annotations = rt::guard(annotations);
    let mut synchronization = FieldSynchronization::None;
    if {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::contains(annotations, {
            <basic_string<i8>>::construct_with_s(t.p(), *ANNOTATION_CPP_RELEASE_STORE.p(), rt::zeroed!(allocator<i8>));
            t.live()
        })
    } {
        synchronization = FieldSynchronization::AcquireRelease;
    } else if {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::contains(annotations, {
            <basic_string<i8>>::construct_with_s(t.p(), *ANNOTATION_CPP_RELAXED_STORE.p(), rt::zeroed!(allocator<i8>));
            t.live()
        })
    } {
        synchronization = FieldSynchronization::Relaxed;
    }
    let mut read_synchronization = FieldSynchronization::None;
    if {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::contains(annotations, {
            <basic_string<i8>>::construct_with_s(t.p(), *ANNOTATION_CPP_ACQUIRE_LOAD.p(), rt::zeroed!(allocator<i8>));
            t.live()
        })
    } {
        read_synchronization = FieldSynchronization::AcquireRelease;
    } else if {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::contains(annotations, {
            <basic_string<i8>>::construct_with_s(t.p(), *ANNOTATION_CPP_RELAXED_LOAD.p(), rt::zeroed!(allocator<i8>));
            t.live()
        })
    } {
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
    rt::scoped!(VectorConditionalAnnotation, conditions = VectorConditionalAnnotation::new());
    let mut if_condition = rt::room!(OptionalStringBasicString);
    {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::get_string_param(&raw mut if_condition, annotations, {
            <basic_string<i8>>::construct_with_s(t.p(), *ANNOTATION_IF.p(), rt::zeroed!(allocator<i8>));
            t.live()
        });
    }
    let _if_condition = rt::guard(&raw mut if_condition);
    let mut ifnot_condition = rt::room!(OptionalStringBasicString);
    {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::get_string_param(&raw mut ifnot_condition, annotations, {
            <basic_string<i8>>::construct_with_s(t.p(), *ANNOTATION_IFNOT.p(), rt::zeroed!(allocator<i8>));
            t.live()
        });
    }
    let _ifnot_condition = rt::guard(&raw mut ifnot_condition);
    if OptionalStorageBaseStringBasicString::has_value_2(&raw const if_condition.base.base.base.base.base) {
        {
            rt::temp!(t, ConditionalAnnotation);
            VectorConditionalAnnotation::push_back_move_move_10(&raw mut conditions, {
                let v = t.p();
                <basic_string<i8>>::construct_copy(
                    &raw mut (*v).condition,
                    OptionalStringBasicString::deref_mut(&raw mut if_condition),
                );
                (*v).type_ = ConditionalAnnotationType::Positive;
                t.live()
            });
        }
    }
    if OptionalStorageBaseStringBasicString::has_value_2(&raw const ifnot_condition.base.base.base.base.base) {
        {
            rt::temp!(t, ConditionalAnnotation);
            VectorConditionalAnnotation::push_back_move_move_10(&raw mut conditions, {
                let v = t.p();
                <basic_string<i8>>::construct_copy(
                    &raw mut (*v).condition,
                    OptionalStringBasicString::deref_mut(&raw mut ifnot_condition),
                );
                (*v).type_ = ConditionalAnnotationType::Negative;
                t.live()
            });
        }
    }
    let mut custom_weak_marking: bool = {
        rt::temp!(t, basic_string<i8>);
        AnnotationSet::contains(annotations, {
            <basic_string<i8>>::construct_with_s(
                t.p(),
                *ANNOTATION_CUSTOM_WEAK_MARKING.p(),
                rt::zeroed!(allocator<i8>),
            );
            t.live()
        })
    };
    let deprecated_weak: bool = ParseResultIterator::next_as_2::<bool>(child_results);
    if deprecated_weak {
        {
            rt::temp!(t, MessageBuilder);
            error::<*const [i8; 182], *const [i8; 182]>(t.p(), rt::literal(b"The keyword 'weak' is deprecated. For a field that can contain a normal weak pointer, use type Weak<T>. For a field that should be marked in some custom way, use @customWeakMarking.\0"));
            t.live();
        }
        custom_weak_marking = true;
    }
    let const_qualified: bool = ParseResultIterator::next_as_2::<bool>(child_results);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let optional: bool = ParseResultIterator::next_as_2::<bool>(child_results);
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
            {
                rt::temp!(t, VectorStringAllocator);
                rt::temp!(t_2, VectorTypeExpression);
                let mut t_3 = rt::room!([*mut TypeExpression; 1]);
                rt::temp!(t_4, VectorTypeExpression);
                let mut t_5 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_6, VectorExpressionPtrAllocator_2);
                rt::temp!(t_7, VectorStatementPtrAllocator_2);
                rt::temp!(t_8, VectorStringAllocator);
                rt::temp!(t_9, VectorTypeExpression);
                let mut t_10 = rt::room!([*mut TypeExpression; 1]);
                rt::temp!(t_11, VectorTypeExpression);
                let mut t_12 = rt::room!([*mut Expression; 1]);
                rt::temp!(t_13, VectorExpressionPtrAllocator_2);
                rt::temp!(t_14, VectorStatementPtrAllocator_2);
                optional::<*mut Expression>::assign_v_ptr_move::<ConditionalExpression>(
                    &raw mut index,
                    make_node_ptr_2::<Expression, *mut Expression, *mut Expression, ConditionalExpression>(
                        *optional::<*mut Expression>::deref_mut(&raw mut index),
                        rt::ok!(make_call_identifier(
                            make_node_identifier_str(c"FromConstexpr".as_ptr()),
                            {
                                VectorTypeExpression::construct_from_initializer_list_ptr_initializer_list(
                                    t_4.p(),
                                    initializer_list::<*mut TypeExpression> {
                                        __begin: {
                                            t_3 = [make_node_identifier::<BasicTypeExpression>(
                                                {
                                                    *t.p() = VectorStringAllocator::new();
                                                    t.live()
                                                },
                                                make_node_identifier_str(c"intptr".as_ptr()),
                                                {
                                                    *t_2.p() = VectorTypeExpression::new();
                                                    t_2.live()
                                                },
                                            )
                                                as *mut TypeExpression];
                                            &raw const t_3
                                        }
                                            as *const *mut TypeExpression,
                                        __size: 1,
                                    },
                                );
                                t_4.live()
                            },
                            {
                                VectorExpressionPtrAllocator_2::construct_from_initializer_list_ptr_initializer_list(
                                    t_6.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin: {
                                            t_5 = [make_node_integer_literal_expression(IntegerLiteral::new::<i32>(1))
                                                as *mut Expression];
                                            &raw const t_5
                                        } as *const *mut Expression,
                                        __size: 1,
                                    },
                                );
                                t_6.live()
                            },
                            {
                                *t_7.p() = VectorStatementPtrAllocator_2::new();
                                t_7.live()
                            }
                        )),
                        rt::ok!(make_call_identifier(
                            make_node_identifier_str(c"FromConstexpr".as_ptr()),
                            {
                                VectorTypeExpression::construct_from_initializer_list_ptr_initializer_list(
                                    t_11.p(),
                                    initializer_list::<*mut TypeExpression> {
                                        __begin: {
                                            t_10 = [make_node_identifier::<BasicTypeExpression>(
                                                {
                                                    *t_8.p() = VectorStringAllocator::new();
                                                    t_8.live()
                                                },
                                                make_node_identifier_str(c"intptr".as_ptr()),
                                                {
                                                    *t_9.p() = VectorTypeExpression::new();
                                                    t_9.live()
                                                },
                                            )
                                                as *mut TypeExpression];
                                            &raw const t_10
                                        }
                                            as *const *mut TypeExpression,
                                        __size: 1,
                                    },
                                );
                                t_11.live()
                            },
                            {
                                VectorExpressionPtrAllocator_2::construct_from_initializer_list_ptr_initializer_list(
                                    t_13.p(),
                                    initializer_list::<*mut Expression> {
                                        __begin: {
                                            t_12 =
                                                [make_node_integer_literal_expression(IntegerLiteral::new::<i32>(0))
                                                    as *mut Expression];
                                            &raw const t_12
                                        } as *const *mut Expression,
                                        __size: 1,
                                    },
                                );
                                t_13.live()
                            },
                            {
                                *t_14.p() = VectorStatementPtrAllocator_2::new();
                                t_14.live()
                            }
                        )),
                    ),
                );
            }
        }
        optional::<ClassFieldIndexInfo>::assign_v_class_field_index_info(
            &raw mut index_info,
            ClassFieldIndexInfo { expr: *optional::<*mut Expression>::deref_mut(&raw mut index), optional },
        );
    }
    let type_: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new::<ClassFieldExpression>(
                &mut rt::scoped(ClassFieldExpression {
                    name_and_type: NameAndTypeExpression { name, type_ },
                    index: index_info,
                    conditions: VectorConditionalAnnotation::new_move(&raw mut conditions),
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

pub unsafe fn make_struct_field(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let const_qualified: bool = ParseResultIterator::next_as_2::<bool>(child_results);
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let type_: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(
                ParseResult::new_2::<StructFieldExpression, ParseResultHolderVtable<StructFieldExpression>>(
                    StructFieldExpression { name_and_type: NameAndTypeExpression { name, type_ }, const_qualified },
                ),
            )
            .0,
        )
    };
}

pub unsafe fn make_bit_field_declaration(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let name: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    let type_: *mut TypeExpression = ParseResultIterator::next_as::<*mut TypeExpression>(child_results);
    let num_bits: i32 = ParseResultIterator::next_as_2::<i32>(child_results);
    let offset: optional<i32> = ParseResultIterator::next_as_2::<optional<i32>>(child_results);
    *ret = {
        optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
            &mut rt::scoped(ParseResult::new_2::<BitFieldDeclaration, ParseResultHolderVtable<BitFieldDeclaration>>(
                BitFieldDeclaration { name_and_type: NameAndTypeExpression { name, type_ }, num_bits, offset },
            ))
            .0,
        )
    };
}

pub unsafe fn extract_assignment_operator(
    ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
    child_results: *mut ParseResultIterator,
) {
    let op: *mut Identifier = ParseResultIterator::next_as::<*mut Identifier>(child_results);
    rt::local!(result, OptionalStringBasicString);
    {
        rt::temp!(t, basic_string<i8>);
        OptionalStringBasicString::construct_from_v(result, {
            <basic_string<i8>>::construct_with_first_i8::<__wrap_iter<*mut i8>, ()>(
                t.p(),
                <basic_string<i8>>::begin(&raw mut (*op).value),
                <basic_string<i8>>::end(&raw mut (*op).value).sub(1),
                rt::zeroed!(allocator<i8>),
            );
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
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(VectorBitFieldDeclaration, l = VectorBitFieldDeclaration::new());
        {
            rt::temp!(t, VectorBitFieldDeclaration);
            VectorBitFieldDeclaration::assign_move_vector_move(&raw mut l, {
                ParseResultIterator::next_as_4::<VectorBitFieldDeclaration>(t.p(), child_results);
                t.live()
            });
        }
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let mut x: BitFieldDeclaration = ParseResultIterator::next_as::<BitFieldDeclaration>(child_results);
        if enabled {
            VectorBitFieldDeclaration::push_back_move_move_11(&raw mut l, &raw mut x);
        }
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorBitFieldDeclaration>(
                    &mut rt::scoped(VectorBitFieldDeclaration::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_if_annotation_bit_field_declaration_first(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(VectorBitFieldDeclaration, l = VectorBitFieldDeclaration::new());
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let mut x: BitFieldDeclaration = ParseResultIterator::next_as::<BitFieldDeclaration>(child_results);
        if enabled {
            VectorBitFieldDeclaration::push_back_move_move_11(&raw mut l, &raw mut x);
        }
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorBitFieldDeclaration>(
                    &mut rt::scoped(VectorBitFieldDeclaration::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_if_annotation_declaration_no_first(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(VectorDeclarationPtrAllocator, l = VectorDeclarationPtrAllocator::new());
        {
            rt::temp!(t, VectorDeclarationPtrAllocator);
            VectorDeclarationPtrAllocator::assign_move_vector_move(&raw mut l, {
                ParseResultIterator::next_as_4::<VectorDeclarationPtrAllocator>(t.p(), child_results);
                t.live()
            });
        }
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let x: *mut Declaration = ParseResultIterator::next_as::<*mut Declaration>(child_results);
        if enabled {
            VectorDeclarationPtrAllocator::push_back_move_move_5(&raw mut l, x);
        }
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
    pub unsafe fn make_extended_vector_if_annotation_declaration_first(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(VectorDeclarationPtrAllocator, l = VectorDeclarationPtrAllocator::new());
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let x: *mut Declaration = ParseResultIterator::next_as::<*mut Declaration>(child_results);
        if enabled {
            VectorDeclarationPtrAllocator::push_back_move_move_5(&raw mut l, x);
        }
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
    pub unsafe fn make_extended_vector_if_annotation_enum_entry_no_first(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(VectorEnumEntry, l = VectorEnumEntry::new());
        {
            rt::temp!(t, VectorEnumEntry);
            VectorEnumEntry::assign_move_vector_move_2(&raw mut l, {
                ParseResultIterator::next_as_4::<VectorEnumEntry>(t.p(), child_results);
                t.live()
            });
        }
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let mut x = rt::room!(EnumEntry);
        ParseResultIterator::next_as_3::<EnumEntry>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        if enabled {
            VectorEnumEntry::push_back_move_move_10(&raw mut l, &raw mut x);
        }
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorEnumEntry>(
                    &mut rt::scoped(VectorEnumEntry::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_if_annotation_enum_entry_first(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(VectorEnumEntry, l = VectorEnumEntry::new());
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let mut x = rt::room!(EnumEntry);
        ParseResultIterator::next_as_3::<EnumEntry>(&raw mut x, child_results);
        let _x = rt::guard(&raw mut x);
        if enabled {
            VectorEnumEntry::push_back_move_move_10(&raw mut l, &raw mut x);
        }
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorEnumEntry>(
                    &mut rt::scoped(VectorEnumEntry::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_if_annotation_statement_no_first(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(VectorStatementPtrAllocator_2, l = VectorStatementPtrAllocator_2::new());
        {
            rt::temp!(t, VectorStatementPtrAllocator_2);
            VectorStatementPtrAllocator_2::assign_move_vector_move(&raw mut l, {
                ParseResultIterator::next_as_4::<VectorStatementPtrAllocator_2>(t.p(), child_results);
                t.live()
            });
        }
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let x: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
        if enabled {
            VectorStatementPtrAllocator_2::push_back_move_move_5(&raw mut l, x);
        }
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
    pub unsafe fn make_extended_vector_if_annotation_statement_first(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(VectorStatementPtrAllocator_2, l = VectorStatementPtrAllocator_2::new());
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let x: *mut Statement = ParseResultIterator::next_as::<*mut Statement>(child_results);
        if enabled {
            VectorStatementPtrAllocator_2::push_back_move_move_5(&raw mut l, x);
        }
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
    pub unsafe fn make_extended_vector_if_annotation_struct_field_expression_no_first(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(VectorStructFieldExpression, l = VectorStructFieldExpression::new());
        {
            rt::temp!(t, VectorStructFieldExpression);
            VectorStructFieldExpression::assign_move_vector_move(&raw mut l, {
                ParseResultIterator::next_as_4::<VectorStructFieldExpression>(t.p(), child_results);
                t.live()
            });
        }
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let mut x: StructFieldExpression = ParseResultIterator::next_as::<StructFieldExpression>(child_results);
        if enabled {
            VectorStructFieldExpression::push_back_move_move_11(&raw mut l, &raw mut x);
        }
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorStructFieldExpression>(
                    &mut rt::scoped(VectorStructFieldExpression::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_if_annotation_struct_field_expression_first(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(VectorStructFieldExpression, l = VectorStructFieldExpression::new());
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let mut x: StructFieldExpression = ParseResultIterator::next_as::<StructFieldExpression>(child_results);
        if enabled {
            VectorStructFieldExpression::push_back_move_move_11(&raw mut l, &raw mut x);
        }
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorStructFieldExpression>(
                    &mut rt::scoped(VectorStructFieldExpression::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_if_annotation_typeswitch_case_no_first(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(VectorTypeswitchCase, l = VectorTypeswitchCase::new());
        {
            rt::temp!(t, VectorTypeswitchCase);
            VectorTypeswitchCase::assign_move_vector_move(&raw mut l, {
                ParseResultIterator::next_as_4::<VectorTypeswitchCase>(t.p(), child_results);
                t.live()
            });
        }
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let mut x: TypeswitchCase = ParseResultIterator::next_as::<TypeswitchCase>(child_results);
        if enabled {
            VectorTypeswitchCase::push_back_move_move_11(&raw mut l, &raw mut x);
        }
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorTypeswitchCase>(
                    &mut rt::scoped(VectorTypeswitchCase::new_move(&raw mut l)).0,
                ))
                .0,
            )
        };
    }

    #[inline]
    pub unsafe fn make_extended_vector_if_annotation_typeswitch_case_first(
        ret: *mut optional_2<ParseResult, OptionalMoveBaseParseResult>,
        child_results: *mut ParseResultIterator,
    ) {
        rt::scoped!(VectorTypeswitchCase, l = VectorTypeswitchCase::new());
        let enabled: bool = rt::ok!(process_if_annotation_parse_result_iterator(child_results));
        let mut x: TypeswitchCase = ParseResultIterator::next_as::<TypeswitchCase>(child_results);
        if enabled {
            VectorTypeswitchCase::push_back_move_move_11(&raw mut l, &raw mut x);
        }
        *ret = {
            optional_2::<ParseResult, OptionalMoveBaseParseResult>::from_v(
                &mut rt::scoped(ParseResult::new::<VectorTypeswitchCase>(
                    &mut rt::scoped(VectorTypeswitchCase::new_move(&raw mut l)).0,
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
            let mut t = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 3]);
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
                                                t = [(*this).annotations, element];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 2,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_bit_field_declaration_first),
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
                                                        (*this).annotations,
                                                        *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size: 4,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::make_extended_vector_if_annotation_bit_field_declaration_no_first),
                                )
                            } else {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_6 = [list, (*this).annotations, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size: 3,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::make_extended_vector_if_annotation_bit_field_declaration_no_first),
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
    pub unsafe fn nonempty_list_allow_if_annotation_declaration(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Grammar::new_symbol(this as *mut Grammar, initializer_list::<Rule>::new());
        {
            let mut t = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 3]);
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
                                                t = [(*this).annotations, element];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 2,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_declaration_first),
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
                                                        (*this).annotations,
                                                        *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size: 4,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::make_extended_vector_if_annotation_declaration_no_first),
                                )
                            } else {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_6 = [list, (*this).annotations, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size: 3,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::make_extended_vector_if_annotation_declaration_no_first),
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
    pub unsafe fn nonempty_list_allow_if_annotation_enum_entry(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Grammar::new_symbol(this as *mut Grammar, initializer_list::<Rule>::new());
        {
            let mut t = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 3]);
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
                                                t = [(*this).annotations, element];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 2,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_enum_entry_first),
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
                                                        (*this).annotations,
                                                        *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size: 4,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::make_extended_vector_if_annotation_enum_entry_no_first),
                                )
                            } else {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_6 = [list, (*this).annotations, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size: 3,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::make_extended_vector_if_annotation_enum_entry_no_first),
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
    pub unsafe fn nonempty_list_allow_if_annotation_statement(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Grammar::new_symbol(this as *mut Grammar, initializer_list::<Rule>::new());
        {
            let mut t = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 3]);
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
                                                t = [(*this).annotations, element];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 2,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_statement_first),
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
                                                        (*this).annotations,
                                                        *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size: 4,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::make_extended_vector_if_annotation_statement_no_first),
                                )
                            } else {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_6 = [list, (*this).annotations, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size: 3,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::make_extended_vector_if_annotation_statement_no_first),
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
    pub unsafe fn nonempty_list_allow_if_annotation_struct_field_expression(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Grammar::new_symbol(this as *mut Grammar, initializer_list::<Rule>::new());
        {
            let mut t = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 3]);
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
                                                t = [(*this).annotations, element];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 2,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_struct_field_expression_first),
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
                                                        (*this).annotations,
                                                        *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size: 4,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::make_extended_vector_if_annotation_struct_field_expression_no_first),
                                )
                            } else {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_6 = [list, (*this).annotations, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size: 3,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::make_extended_vector_if_annotation_struct_field_expression_no_first),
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
    pub unsafe fn nonempty_list_allow_if_annotation_typeswitch_case(
        this: *mut Self,
        element: *mut Symbol,
        mut separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        let list: *mut Symbol = Grammar::new_symbol(this as *mut Grammar, initializer_list::<Rule>::new());
        {
            let mut t = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 3]);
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
                                                t = [(*this).annotations, element];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 2,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Self::make_extended_vector_if_annotation_typeswitch_case_first),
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
                                                        (*this).annotations,
                                                        *optional::<*mut Symbol>::deref_mut(&raw mut separator),
                                                        element,
                                                    ];
                                                    &raw const t_5
                                                }
                                                    as *const *mut Symbol,
                                                __size: 4,
                                            },
                                        );
                                        t_2.live()
                                    },
                                    Some(Self::make_extended_vector_if_annotation_typeswitch_case_no_first),
                                )
                            } else {
                                Rule::new(
                                    {
                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                            t_3.p(),
                                            initializer_list::<*mut Symbol> {
                                                __begin: {
                                                    t_6 = [list, (*this).annotations, element];
                                                    &raw const t_6
                                                }
                                                    as *const *mut Symbol,
                                                __size: 3,
                                            },
                                        );
                                        t_3.live()
                                    },
                                    Some(Self::make_extended_vector_if_annotation_typeswitch_case_no_first),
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
        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_6, VectorSymbolPtrAllocator);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_7 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_5, basic_string<i8>);
            let mut t_8 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            rt::temp!(t_9, [Rule; 3]);
            Symbol::construct(
                &raw mut (*this).identifier,
                initializer_list::<Rule> {
                    __begin: {
                        *t_9.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_6.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [Grammar::pattern(
                                                    this as *mut Grammar,
                                                    Some(Self::match_identifier),
                                                )];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_6.live()
                                },
                                Some(Grammar::yield_matched_input),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_7 = [Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_3.p(),
                                                        c"runtime".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_3.live()
                                                })];
                                                &raw const t_7
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                Some(Grammar::yield_matched_input),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_8 = [Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_5.p(),
                                                        c"type".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_5.live()
                                                })];
                                                &raw const t_8
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(Grammar::yield_matched_input),
                            ),
                        ];
                        t_9.live()
                    } as *const [Rule; 3] as *const Rule,
                    __size: 3,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).name,
                initializer_list::<Rule> {
                    __begin: {
                        *t_3.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [&raw mut (*this).identifier];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(make_identifier),
                        )];
                        t_3.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).annotation_name,
                initializer_list::<Rule> {
                    __begin: {
                        *t_3.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [Grammar::pattern(this as *mut Grammar, Some(Self::match_annotation))];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(make_identifier_from_matched_input),
                        )];
                        t_3.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).intrinsic_name,
                initializer_list::<Rule> {
                    __begin: {
                        *t_3.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [Grammar::pattern(
                                                this as *mut Grammar,
                                                Some(Self::match_intrinsic_name),
                                            )];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(make_identifier_from_matched_input),
                        )];
                        t_3.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).string_literal,
                initializer_list::<Rule> {
                    __begin: {
                        *t_3.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [Grammar::pattern(
                                                this as *mut Grammar,
                                                Some(Self::match_string_literal),
                                            )];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(Grammar::yield_matched_input),
                        )];
                        t_3.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).external_string,
                initializer_list::<Rule> {
                    __begin: {
                        *t_3.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [&raw mut (*this).string_literal];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(string_literal_unquote_action),
                        )];
                        t_3.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_3 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            rt::temp!(t_5, [Rule; 2]);
            Symbol::construct(
                &raw mut (*this).integer_literal,
                initializer_list::<Rule> {
                    __begin: {
                        *t_5.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [Grammar::pattern(
                                                    this as *mut Grammar,
                                                    Some(Self::match_integer_literal),
                                                )];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                Some(yield_integer_literal),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_3 = [Grammar::pattern(
                                                    this as *mut Grammar,
                                                    Some(Self::match_hex_literal),
                                                )];
                                                &raw const t_3
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(yield_integer_literal),
                            ),
                        ];
                        t_5.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).floating_point_literal,
                initializer_list::<Rule> {
                    __begin: {
                        *t_3.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [Grammar::pattern(
                                                this as *mut Grammar,
                                                Some(Self::match_floating_point_literal),
                                            )];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(yield_double),
                        )];
                        t_3.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_3 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            rt::temp!(t_5, [Rule; 2]);
            Symbol::construct(
                &raw mut (*this).int32_literal,
                initializer_list::<Rule> {
                    __begin: {
                        *t_5.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [Grammar::pattern(
                                                    this as *mut Grammar,
                                                    Some(Self::match_integer_literal),
                                                )];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                Some(yield_int32),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_3 = [Grammar::pattern(
                                                    this as *mut Grammar,
                                                    Some(Self::match_hex_literal),
                                                )];
                                                &raw const t_3
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(yield_int32),
                            ),
                        ];
                        t_5.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_3 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_6, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 3]);
            Symbol::construct(
                &raw mut (*this).annotation_parameter,
                initializer_list::<Rule> {
                    __begin: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [&raw mut (*this).identifier];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                Some(make_string_annotation_parameter),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_3 = [&raw mut (*this).int32_literal];
                                                &raw const t_3
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(make_int_annotation_parameter),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_6.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_5 = [&raw mut (*this).external_string];
                                                &raw const t_5
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_6.live()
                                },
                                Some(make_string_annotation_parameter),
                            ),
                        ];
                        t_7.live()
                    } as *const [Rule; 3] as *const Rule,
                    __size: 3,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_3 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            rt::temp!(t_5, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).annotation_parameters,
                initializer_list::<Rule> {
                    __begin: {
                        *t_5.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_4.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_3 = [
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c"(".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                }),
                                                &raw mut (*this).annotation_parameter,
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_2.p(),
                                                        c")".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_2.live()
                                                }),
                                            ];
                                            &raw const t_3
                                        } as *const *mut Symbol,
                                        __size: 3,
                                    },
                                );
                                t_4.live()
                            },
                            Some(default_action),
                        )];
                        t_5.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).annotation,
                initializer_list::<Rule> {
                    __begin: {
                        *t_3.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [
                                                &raw mut (*this).annotation_name,
                                                Grammar::optional::<
                                                    optional_2<
                                                        AnnotationParameter,
                                                        OptionalMoveBaseAnnotationParameter,
                                                    >,
                                                    AnnotationParameter,
                                                >(
                                                    this as *mut Grammar, &raw mut (*this).annotation_parameters
                                                ),
                                            ];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 2,
                                    },
                                );
                                t_2.live()
                            },
                            Some(make_annotation),
                        )];
                        t_3.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        (*this).annotations = Grammar::list::<Annotation>(
            this as *mut Grammar,
            &raw mut (*this).annotation,
            optional::<*mut Symbol>::new_4(),
        );
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_3 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_6, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).namespace_qualification,
                initializer_list::<Rule> {
                    __begin: {
                        *t_7.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_6.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_5 = [
                                                Grammar::check_if(
                                                    this as *mut Grammar,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t.p(),
                                                            c"::".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t.live()
                                                    }),
                                                ),
                                                Grammar::list::<basic_string<i8>>(
                                                    this as *mut Grammar,
                                                    Grammar::sequence(this as *mut Grammar, {
                                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(t_4.p(), initializer_list::<*mut Symbol> { __begin: {
                                        t_3 = [&raw mut (*this).identifier, Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_2.p(), c"::".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_2.live()
                                            })];
                                        &raw const t_3
                                    } as *const *mut Symbol, __size: 2 });
                                                        t_4.live()
                                                    }),
                                                    optional::<*mut Symbol>::new_4(),
                                                ),
                                            ];
                                            &raw const t_5
                                        } as *const *mut Symbol,
                                        __size: 2,
                                    },
                                );
                                t_6.live()
                            },
                            Some(make_namespace_qualification),
                        )];
                        t_7.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        (*this).type_list = {
            rt::temp!(t, basic_string<i8>);
            Grammar::list::<*mut TypeExpression>(
                this as *mut Grammar,
                &raw mut (*this).type_,
                optional::<*mut Symbol>::from_v(Grammar::token(this as *mut Grammar, {
                    <basic_string<i8>>::construct_with_s(t.p(), c",".as_ptr(), rt::zeroed!(allocator<i8>));
                    t.live()
                })),
            )
        };
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_3 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            rt::temp!(t_5, basic_string<i8>);
            let mut t_6 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_7, VectorSymbolPtrAllocator);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            rt::temp!(t_10, basic_string<i8>);
            rt::temp!(t_11, basic_string<i8>);
            let mut t_12 = rt::room!([*mut Symbol; 6]);
            rt::temp!(t_13, VectorSymbolPtrAllocator);
            rt::temp!(t_14, basic_string<i8>);
            rt::temp!(t_15, basic_string<i8>);
            let mut t_16 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_17, VectorSymbolPtrAllocator);
            rt::temp!(t_18, [Rule; 4]);
            Symbol::construct(
                &raw mut (*this).simple_type,
                initializer_list::<Rule> {
                    __begin: {
                        {
                            let a = t_18.p() as *mut Rule;
                            *a = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_3 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t.live()
                                                    }),
                                                    &raw mut (*this).type_,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_2.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_2.live()
                                                    }),
                                                ];
                                                &raw const t_3
                                            }
                                                as *const *mut Symbol,
                                            __size: 3,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(default_action),
                            );

                            *a.add(1) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_7.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_6 = [
                                                    &raw mut (*this).namespace_qualification,
                                                    Grammar::check_if(
                                                        this as *mut Grammar,
                                                        Grammar::token(this as *mut Grammar, {
                                                            <basic_string<i8>>::construct_with_s(
                                                                t_5.p(),
                                                                c"constexpr".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_5.live()
                                                        }),
                                                    ),
                                                    &raw mut (*this).identifier,
                                                    Grammar::try_or_default_type_expression_ptr_vector(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).generic_specialization_type_list,
                                                    ),
                                                ];
                                                &raw const t_6
                                            }
                                                as *const *mut Symbol,
                                            __size: 4,
                                        },
                                    );
                                    t_7.live()
                                },
                                Some(make_basic_type_expression),
                            );

                            *a.add(2) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_13.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_12 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_8.p(),
                                                            c"builtin".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_8.live()
                                                    }),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_9.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_9.live()
                                                    }),
                                                    (*this).type_list,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_10.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_10.live()
                                                    }),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_11.p(),
                                                            c"=>".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_11.live()
                                                    }),
                                                    &raw mut (*this).simple_type,
                                                ];
                                                &raw const t_12
                                            }
                                                as *const *mut Symbol,
                                            __size: 6,
                                        },
                                    );
                                    t_13.live()
                                },
                                Some(make_function_type_expression),
                            );

                            *a.add(3) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_17.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_16 = [
                                                    Grammar::check_if(
                                                        this as *mut Grammar,
                                                        Grammar::token(this as *mut Grammar, {
                                                            <basic_string<i8>>::construct_with_s(
                                                                t_14.p(),
                                                                c"const".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_14.live()
                                                        }),
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_15.p(),
                                                            c"&".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_15.live()
                                                    }),
                                                    &raw mut (*this).simple_type,
                                                ];
                                                &raw const t_16
                                            }
                                                as *const *mut Symbol,
                                            __size: 3,
                                        },
                                    );
                                    t_17.live()
                                },
                                Some(make_reference_type_expression),
                            );
                        }
                        t_18.live()
                    } as *const Rule,
                    __size: 4,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_4 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_5, VectorSymbolPtrAllocator);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::construct(
                &raw mut (*this).type_,
                initializer_list::<Rule> {
                    __begin: {
                        *t_6.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [&raw mut (*this).simple_type];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                Some(default_action),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_5.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_4 = [
                                                    &raw mut (*this).type_,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_3.p(),
                                                            c"|".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_3.live()
                                                    }),
                                                    &raw mut (*this).simple_type,
                                                ];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size: 3,
                                        },
                                    );
                                    t_5.live()
                                },
                                Some(make_union_type_expression),
                            ),
                        ];
                        t_6.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_5, VectorSymbolPtrAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_7, VectorSymbolPtrAllocator);
            rt::temp!(t_8, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).generic_parameter,
                initializer_list::<Rule> {
                    __begin: {
                        *t_8.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_7.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_6 = [
                                                &raw mut (*this).name,
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c":".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                }),
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_2.p(),
                                                        c"type".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_2.live()
                                                }),
                                                Grammar::optional::<optional<*mut TypeExpression>, *mut TypeExpression>(
                                                    this as *mut Grammar,
                                                    Grammar::sequence(this as *mut Grammar, {
                                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(t_5.p(), initializer_list::<*mut Symbol> { __begin: {
                                        t_4 = [Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_3.p(), c"extends".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_3.live()
                                            }), &raw mut (*this).type_];
                                        &raw const t_4
                                    } as *const *mut Symbol, __size: 2 });
                                                        t_5.live()
                                                    }),
                                                ),
                                            ];
                                            &raw const t_6
                                        } as *const *mut Symbol,
                                        __size: 4,
                                    },
                                );
                                t_7.live()
                            },
                            Some(make_generic_parameter),
                        )];
                        t_8.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_4 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_5, VectorSymbolPtrAllocator);
            rt::temp!(t_6, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).generic_parameters,
                initializer_list::<Rule> {
                    __begin: {
                        *t_6.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_5.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_4 = [
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c"<".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                }),
                                                Grammar::list::<GenericParameter>(
                                                    this as *mut Grammar,
                                                    &raw mut (*this).generic_parameter,
                                                    optional::<*mut Symbol>::from_v(Grammar::token(
                                                        this as *mut Grammar,
                                                        {
                                                            <basic_string<i8>>::construct_with_s(
                                                                t_2.p(),
                                                                c",".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_2.live()
                                                        },
                                                    )),
                                                ),
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_3.p(),
                                                        c">".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_3.live()
                                                }),
                                            ];
                                            &raw const t_4
                                        } as *const *mut Symbol,
                                        __size: 3,
                                    },
                                );
                                t_5.live()
                            },
                            Some(default_action),
                        )];
                        t_6.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_3 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            rt::temp!(t_5, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).generic_specialization_type_list,
                initializer_list::<Rule> {
                    __begin: {
                        *t_5.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_4.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_3 = [
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c"<".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                }),
                                                (*this).type_list,
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_2.p(),
                                                        c">".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_2.live()
                                                }),
                                            ];
                                            &raw const t_3
                                        } as *const *mut Symbol,
                                        __size: 3,
                                    },
                                );
                                t_4.live()
                            },
                            Some(default_action),
                        )];
                        t_5.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        (*this).optional_generic_parameters = Grammar::optional::<
            optional_2<VectorTypeExpression, OptionalMoveBaseTypeExpressionPtrVector>,
            VectorTypeExpression,
        >(this as *mut Grammar, &raw mut (*this).generic_parameters);
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, [basic_string<i8>; 2]);
            rt::temp!(t_3, VectorStringAllocator);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            let mut t_6 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_7, VectorSymbolPtrAllocator);
            rt::temp!(t_8, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).implicit_parameter_list,
                initializer_list::<Rule> {
                    __begin: {
                        *t_8.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_7.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_6 = [
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c"(".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                }),
                                                Self::one_of(this, {
                                                    VectorStringAllocator::construct_from_initializer_list_initializer_list_5(t_3.p(), initializer_list::<basic_string<i8>> { __begin: {
                                        {
                                            let a = t_2.p() as *mut basic_string<i8>;
                                            <basic_string<i8>>::construct_with_s(a, c"implicit".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a.add(1), c"js-implicit".as_ptr(), rt::zeroed!(allocator<i8>));
                                        }
                                        t_2.live()
                                    } as *const basic_string<i8>, __size: 2 });
                                                    t_3.live()
                                                }),
                                                Grammar::list::<NameAndTypeExpression>(
                                                    this as *mut Grammar,
                                                    &raw mut (*this).name_and_type,
                                                    optional::<*mut Symbol>::from_v(Grammar::token(
                                                        this as *mut Grammar,
                                                        {
                                                            <basic_string<i8>>::construct_with_s(
                                                                t_4.p(),
                                                                c",".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_4.live()
                                                        },
                                                    )),
                                                ),
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_5.p(),
                                                        c")".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_5.live()
                                                }),
                                            ];
                                            &raw const t_6
                                        } as *const *mut Symbol,
                                        __size: 4,
                                    },
                                );
                                t_7.live()
                            },
                            Some(make_implicit_parameter_list),
                        )];
                        t_8.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        (*this).optional_implicit_parameter_list = Grammar::optional::<
            optional_2<ImplicitParameters, OptionalMoveBaseImplicitParameters>,
            ImplicitParameters,
        >(
            this as *mut Grammar, &raw mut (*this).implicit_parameter_list
        );
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_3 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            let mut t_7 = rt::room!([*mut Symbol; 5]);
            rt::temp!(t_8, VectorSymbolPtrAllocator);
            rt::temp!(t_9, basic_string<i8>);
            rt::temp!(t_10, basic_string<i8>);
            let mut t_11 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_12, VectorSymbolPtrAllocator);
            rt::temp!(t_13, [Rule; 2]);
            Symbol::construct(
                &raw mut (*this).type_list_maybe_var_args,
                initializer_list::<Rule> {
                    __begin: {
                        *t_13.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_8.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_7 = [
                                                    (*this).optional_implicit_parameter_list,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t.live()
                                                    }),
                                                    Grammar::list::<*mut TypeExpression>(
                                                        this as *mut Grammar,
                                                        Grammar::sequence(this as *mut Grammar, {
                                                            VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(t_4.p(), initializer_list::<*mut Symbol> { __begin: {
                                        t_3 = [&raw mut (*this).type_, Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_2.p(), c",".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_2.live()
                                            })];
                                        &raw const t_3
                                    } as *const *mut Symbol, __size: 2 });
                                                            t_4.live()
                                                        }),
                                                        optional::<*mut Symbol>::new_4(),
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_5.p(),
                                                            c"...".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_5.live()
                                                    }),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_6.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_6.live()
                                                    }),
                                                ];
                                                &raw const t_7
                                            }
                                                as *const *mut Symbol,
                                            __size: 5,
                                        },
                                    );
                                    t_8.live()
                                },
                                Some(make_parameter_list_has_varargs_no_has_explicit_parameter_names),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_12.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_11 = [
                                                    (*this).optional_implicit_parameter_list,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_9.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_9.live()
                                                    }),
                                                    (*this).type_list,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_10.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_10.live()
                                                    }),
                                                ];
                                                &raw const t_11
                                            }
                                                as *const *mut Symbol,
                                            __size: 4,
                                        },
                                    );
                                    t_12.live()
                                },
                                Some(make_parameter_list_no_has_varargs_no_has_explicit_parameter_names),
                            ),
                        ];
                        t_13.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_3 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_6, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).label_parameter,
                initializer_list::<Rule> {
                    __begin: {
                        *t_7.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_6.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_5 = [
                                                &raw mut (*this).name,
                                                Grammar::try_or_default_type_expression_ptr_vector(
                                                    this as *mut Grammar,
                                                    Grammar::sequence(this as *mut Grammar, {
                                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(t_4.p(), initializer_list::<*mut Symbol> { __begin: {
                                        t_3 = [Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t.p(), c"(".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t.live()
                                            }), (*this).type_list, Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_2.p(), c")".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_2.live()
                                            })];
                                        &raw const t_3
                                    } as *const *mut Symbol, __size: 3 });
                                                        t_4.live()
                                                    }),
                                                ),
                                            ];
                                            &raw const t_5
                                        } as *const *mut Symbol,
                                        __size: 2,
                                    },
                                );
                                t_6.live()
                            },
                            Some(make_label_and_types),
                        )];
                        t_7.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            let mut t_2 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            rt::temp!(t_5, [Rule; 2]);
            Symbol::construct(
                &raw mut (*this).return_type,
                initializer_list::<Rule> {
                    __begin: {
                        *t_5.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_3.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_2 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t.p(),
                                                            c":".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t.live()
                                                    }),
                                                    &raw mut (*this).type_,
                                                ];
                                                &raw const t_2
                                            }
                                                as *const *mut Symbol,
                                            __size: 2,
                                        },
                                    );
                                    t_3.live()
                                },
                                Some(default_action),
                            ),
                            Rule::new(
                                {
                                    *t_4.p() = VectorSymbolPtrAllocator::new();
                                    t_4.live()
                                },
                                Some(deprecated_make_void_type),
                            ),
                        ];
                        t_5.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
            );
        }

        (*this).optional_label_list = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_3 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            Grammar::try_or_default_label_and_types_vector(
                this as *mut Grammar,
                Grammar::sequence(this as *mut Grammar, {
                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                        t_4.p(),
                        initializer_list::<*mut Symbol> {
                            __begin: {
                                t_3 = [
                                    Grammar::token(this as *mut Grammar, {
                                        <basic_string<i8>>::construct_with_s(
                                            t.p(),
                                            c"labels".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t.live()
                                    }),
                                    Grammar::nonempty_list_label_and_types(
                                        this as *mut Grammar,
                                        &raw mut (*this).label_parameter,
                                        optional::<*mut Symbol>::from_v(Grammar::token(this as *mut Grammar, {
                                            <basic_string<i8>>::construct_with_s(
                                                t_2.p(),
                                                c",".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        })),
                                    ),
                                ];
                                &raw const t_3
                            } as *const *mut Symbol,
                            __size: 2,
                        },
                    );
                    t_4.live()
                }),
            )
        };
        (*this).optional_otherwise = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_3 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            Grammar::try_or_default_statement_ptr_vector(
                this as *mut Grammar,
                Grammar::sequence(this as *mut Grammar, {
                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                        t_4.p(),
                        initializer_list::<*mut Symbol> {
                            __begin: {
                                t_3 = [
                                    Grammar::token(this as *mut Grammar, {
                                        <basic_string<i8>>::construct_with_s(
                                            t.p(),
                                            c"otherwise".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t.live()
                                    }),
                                    Grammar::nonempty_list_statement(
                                        this as *mut Grammar,
                                        &raw mut (*this).atomar_statement,
                                        optional::<*mut Symbol>::from_v(Grammar::token(this as *mut Grammar, {
                                            <basic_string<i8>>::construct_with_s(
                                                t_2.p(),
                                                c",".as_ptr(),
                                                rt::zeroed!(allocator<i8>),
                                            );
                                            t_2.live()
                                        })),
                                    ),
                                ];
                                &raw const t_3
                            } as *const *mut Symbol,
                            __size: 2,
                        },
                    );
                    t_4.live()
                }),
            )
        };
        {
            rt::temp!(t, basic_string<i8>);
            let mut t_2 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_4, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).name_and_type,
                initializer_list::<Rule> {
                    __begin: {
                        *t_4.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_2 = [
                                                &raw mut (*this).name,
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c":".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                }),
                                                &raw mut (*this).type_,
                                            ];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size: 3,
                                    },
                                );
                                t_3.live()
                            },
                            Some(make_name_and_type),
                        )];
                        t_4.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        (*this).optional_array_specifier = {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_3 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            Grammar::optional::<optional<*mut Expression>, *mut Expression>(
                this as *mut Grammar,
                Grammar::sequence(this as *mut Grammar, {
                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                        t_4.p(),
                        initializer_list::<*mut Symbol> {
                            __begin: {
                                t_3 = [
                                    Grammar::token(this as *mut Grammar, {
                                        <basic_string<i8>>::construct_with_s(
                                            t.p(),
                                            c"[".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t.live()
                                    }),
                                    (*this).expression,
                                    Grammar::token(this as *mut Grammar, {
                                        <basic_string<i8>>::construct_with_s(
                                            t_2.p(),
                                            c"]".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t_2.live()
                                    }),
                                ];
                                &raw const t_3
                            } as *const *mut Symbol,
                            __size: 3,
                        },
                    );
                    t_4.live()
                }),
            )
        };
        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            let mut t_6 = rt::room!([*mut Symbol; 9]);
            rt::temp!(t_7, VectorSymbolPtrAllocator);
            rt::temp!(t_8, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).class_field,
                initializer_list::<Rule> {
                    __begin: {
                        *t_8.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_7.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_6 = [
                                                (*this).annotations,
                                                Grammar::check_if(
                                                    this as *mut Grammar,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t.p(),
                                                            c"weak".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t.live()
                                                    }),
                                                ),
                                                Grammar::check_if(
                                                    this as *mut Grammar,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_2.p(),
                                                            c"const".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_2.live()
                                                    }),
                                                ),
                                                &raw mut (*this).name,
                                                Grammar::check_if(
                                                    this as *mut Grammar,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_3.p(),
                                                            c"?".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_3.live()
                                                    }),
                                                ),
                                                (*this).optional_array_specifier,
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_4.p(),
                                                        c":".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_4.live()
                                                }),
                                                &raw mut (*this).type_,
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_5.p(),
                                                        c";".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_5.live()
                                                }),
                                            ];
                                            &raw const t_6
                                        } as *const *mut Symbol,
                                        __size: 9,
                                    },
                                );
                                t_7.live()
                            },
                            Some(make_class_field),
                        )];
                        t_8.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_4 = rt::room!([*mut Symbol; 5]);
            rt::temp!(t_5, VectorSymbolPtrAllocator);
            rt::temp!(t_6, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).struct_field,
                initializer_list::<Rule> {
                    __begin: {
                        *t_6.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_5.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_4 = [
                                                Grammar::check_if(
                                                    this as *mut Grammar,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t.p(),
                                                            c"const".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t.live()
                                                    }),
                                                ),
                                                &raw mut (*this).name,
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_2.p(),
                                                        c":".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_2.live()
                                                }),
                                                &raw mut (*this).type_,
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_3.p(),
                                                        c";".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_3.live()
                                                }),
                                            ];
                                            &raw const t_4
                                        } as *const *mut Symbol,
                                        __size: 5,
                                    },
                                );
                                t_5.live()
                            },
                            Some(make_struct_field),
                        )];
                        t_6.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            let mut t_5 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_6, VectorSymbolPtrAllocator);
            rt::temp!(t_7, basic_string<i8>);
            let mut t_8 = rt::room!([*mut Symbol; 8]);
            rt::temp!(t_9, VectorSymbolPtrAllocator);
            rt::temp!(t_10, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).bit_field_declaration,
                initializer_list::<Rule> {
                    __begin: {
                        *t_10.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_9.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_8 = [
                                                &raw mut (*this).name,
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c":".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                }),
                                                &raw mut (*this).type_,
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_2.p(),
                                                        c":".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_2.live()
                                                }),
                                                &raw mut (*this).int32_literal,
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_3.p(),
                                                        c"bit".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_3.live()
                                                }),
                                                Grammar::optional::<optional<i32>, i32>(
                                                    this as *mut Grammar,
                                                    Grammar::sequence(this as *mut Grammar, {
                                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(t_6.p(), initializer_list::<*mut Symbol> { __begin: {
                                        t_5 = [Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_4.p(), c"at".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_4.live()
                                            }), &raw mut (*this).int32_literal];
                                        &raw const t_5
                                    } as *const *mut Symbol, __size: 2 });
                                                        t_6.live()
                                                    }),
                                                ),
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_7.p(),
                                                        c";".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_7.live()
                                                }),
                                            ];
                                            &raw const t_8
                                        } as *const *mut Symbol,
                                        __size: 8,
                                    },
                                );
                                t_9.live()
                            },
                            Some(make_bit_field_declaration),
                        )];
                        t_10.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_4 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_5, VectorSymbolPtrAllocator);
            rt::temp!(t_6, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).parameter_list_no_vararg,
                initializer_list::<Rule> {
                    __begin: {
                        *t_6.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_5.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_4 = [
                                                (*this).optional_implicit_parameter_list,
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c"(".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                }),
                                                Grammar::list::<NameAndTypeExpression>(
                                                    this as *mut Grammar,
                                                    &raw mut (*this).name_and_type,
                                                    optional::<*mut Symbol>::from_v(Grammar::token(
                                                        this as *mut Grammar,
                                                        {
                                                            <basic_string<i8>>::construct_with_s(
                                                                t_2.p(),
                                                                c",".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_2.live()
                                                        },
                                                    )),
                                                ),
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_3.p(),
                                                        c")".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_3.live()
                                                }),
                                            ];
                                            &raw const t_4
                                        } as *const *mut Symbol,
                                        __size: 4,
                                    },
                                );
                                t_5.live()
                            },
                            Some(make_parameter_list_no_has_varargs_has_explicit_parameter_names),
                        )];
                        t_6.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            let mut t_5 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_6, VectorSymbolPtrAllocator);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            let mut t_9 = rt::room!([*mut Symbol; 6]);
            rt::temp!(t_10, VectorSymbolPtrAllocator);
            rt::temp!(t_11, [Rule; 2]);
            Symbol::construct(
                &raw mut (*this).parameter_list_allow_vararg,
                initializer_list::<Rule> {
                    __begin: {
                        *t_11.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [&raw mut (*this).parameter_list_no_vararg];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                Some(default_action),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_10.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_9 = [
                                                    (*this).optional_implicit_parameter_list,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_3.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_3.live()
                                                    }),
                                                    Grammar::list::<NameAndTypeExpression>(
                                                        this as *mut Grammar,
                                                        Grammar::sequence(this as *mut Grammar, {
                                                            VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(t_6.p(), initializer_list::<*mut Symbol> { __begin: {
                                        t_5 = [&raw mut (*this).name_and_type, Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_4.p(), c",".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_4.live()
                                            })];
                                        &raw const t_5
                                    } as *const *mut Symbol, __size: 2 });
                                                            t_6.live()
                                                        }),
                                                        optional::<*mut Symbol>::new_4(),
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_7.p(),
                                                            c"...".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_7.live()
                                                    }),
                                                    &raw mut (*this).identifier,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_8.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_8.live()
                                                    }),
                                                ];
                                                &raw const t_9
                                            }
                                                as *const *mut Symbol,
                                            __size: 6,
                                        },
                                    );
                                    t_10.live()
                                },
                                Some(make_parameter_list_has_varargs_has_explicit_parameter_names),
                            ),
                        ];
                        t_11.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            let mut t_2 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_4, basic_string<i8>);
            let mut t_5 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_6, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::construct(
                &raw mut (*this).increment_decrement_operator,
                initializer_list::<Rule> {
                    __begin: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_3.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_2 = [Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c"++".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                })];
                                                &raw const t_2
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_3.live()
                                },
                                Some(Grammar::yield_integral_constant_increment),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_6.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_5 = [Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_4.p(),
                                                        c"--".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_4.live()
                                                })];
                                                &raw const t_5
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_6.live()
                                },
                                Some(Grammar::yield_integral_constant_decrement),
                            ),
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).identifier_expression,
                initializer_list::<Rule> {
                    __begin: {
                        *t_3.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [
                                                &raw mut (*this).namespace_qualification,
                                                &raw mut (*this).name,
                                                Grammar::try_or_default_type_expression_ptr_vector(
                                                    this as *mut Grammar,
                                                    &raw mut (*this).generic_specialization_type_list,
                                                ),
                                            ];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 3,
                                    },
                                );
                                t_2.live()
                            },
                            Some(make_identifier_expression),
                        )];
                        t_3.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_4 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_5, VectorSymbolPtrAllocator);
            rt::temp!(t_6, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).argument_list,
                initializer_list::<Rule> {
                    __begin: {
                        *t_6.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_5.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_4 = [
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c"(".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                }),
                                                Grammar::list::<*mut Expression>(
                                                    this as *mut Grammar,
                                                    (*this).expression,
                                                    optional::<*mut Symbol>::from_v(Grammar::token(
                                                        this as *mut Grammar,
                                                        {
                                                            <basic_string<i8>>::construct_with_s(
                                                                t_2.p(),
                                                                c",".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_2.live()
                                                        },
                                                    )),
                                                ),
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_3.p(),
                                                        c")".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_3.live()
                                                }),
                                            ];
                                            &raw const t_4
                                        } as *const *mut Symbol,
                                        __size: 3,
                                    },
                                );
                                t_5.live()
                            },
                            Some(default_action),
                        )];
                        t_6.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).call_expression,
                initializer_list::<Rule> {
                    __begin: {
                        *t_3.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [
                                                &raw mut (*this).identifier_expression,
                                                &raw mut (*this).argument_list,
                                                (*this).optional_otherwise,
                                            ];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 3,
                                    },
                                );
                                t_2.live()
                            },
                            Some(make_call),
                        )];
                        t_3.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            let mut t_2 = rt::room!([*mut Symbol; 5]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_4, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).call_method_expression,
                initializer_list::<Rule> {
                    __begin: {
                        *t_4.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_3.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_2 = [
                                                &raw mut (*this).primary_expression,
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c".".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                }),
                                                &raw mut (*this).name,
                                                &raw mut (*this).argument_list,
                                                (*this).optional_otherwise,
                                            ];
                                            &raw const t_2
                                        } as *const *mut Symbol,
                                        __size: 5,
                                    },
                                );
                                t_3.live()
                            },
                            Some(make_method_call),
                        )];
                        t_4.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            let mut t_2 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            let mut t_4 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_5, VectorSymbolPtrAllocator);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::construct(
                &raw mut (*this).named_expression,
                initializer_list::<Rule> {
                    __begin: {
                        *t_6.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_3.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_2 = [
                                                    &raw mut (*this).name,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t.p(),
                                                            c":".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t.live()
                                                    }),
                                                    (*this).expression,
                                                ];
                                                &raw const t_2
                                            }
                                                as *const *mut Symbol,
                                            __size: 3,
                                        },
                                    );
                                    t_3.live()
                                },
                                Some(make_name_and_expression),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_5.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_4 = [(*this).expression];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_5.live()
                                },
                                Some(make_name_and_expression_from_expression),
                            ),
                        ];
                        t_6.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_4 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_5, VectorSymbolPtrAllocator);
            rt::temp!(t_6, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).initializer_list,
                initializer_list::<Rule> {
                    __begin: {
                        *t_6.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_5.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_4 = [
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c"{".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                }),
                                                Grammar::list::<NameAndExpression>(
                                                    this as *mut Grammar,
                                                    &raw mut (*this).named_expression,
                                                    optional::<*mut Symbol>::from_v(Grammar::token(
                                                        this as *mut Grammar,
                                                        {
                                                            <basic_string<i8>>::construct_with_s(
                                                                t_2.p(),
                                                                c",".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_2.live()
                                                        },
                                                    )),
                                                ),
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_3.p(),
                                                        c"}".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_3.live()
                                                }),
                                            ];
                                            &raw const t_4
                                        } as *const *mut Symbol,
                                        __size: 3,
                                    },
                                );
                                t_5.live()
                            },
                            Some(default_action),
                        )];
                        t_6.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).intrinsic_call_expression,
                initializer_list::<Rule> {
                    __begin: {
                        *t_3.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [
                                                &raw mut (*this).intrinsic_name,
                                                Grammar::try_or_default_type_expression_ptr_vector(
                                                    this as *mut Grammar,
                                                    &raw mut (*this).generic_specialization_type_list,
                                                ),
                                                &raw mut (*this).argument_list,
                                            ];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 3,
                                    },
                                );
                                t_2.live()
                            },
                            Some(make_intrinsic_call_expression),
                        )];
                        t_3.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_6, VectorSymbolPtrAllocator);
            let mut t_7 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_8, VectorSymbolPtrAllocator);
            rt::temp!(t_9, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).new_expression,
                initializer_list::<Rule> {
                    __begin: {
                        *t_9.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_8.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_7 = [
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c"new".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                }),
                                                Grammar::check_if(
                                                    this as *mut Grammar,
                                                    Grammar::sequence(this as *mut Grammar, {
                                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(t_6.p(), initializer_list::<*mut Symbol> { __begin: {
                                        t_5 = [Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_2.p(), c"(".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_2.live()
                                            }), Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_3.p(), c"ClearPadding".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_3.live()
                                            }), Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_4.p(), c")".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_4.live()
                                            })];
                                        &raw const t_5
                                    } as *const *mut Symbol, __size: 3 });
                                                        t_6.live()
                                                    }),
                                                ),
                                                &raw mut (*this).simple_type,
                                                &raw mut (*this).initializer_list,
                                            ];
                                            &raw const t_7
                                        } as *const *mut Symbol,
                                        __size: 4,
                                    },
                                );
                                t_8.live()
                            },
                            Some(make_new_expression),
                        )];
                        t_9.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_3 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_6, VectorSymbolPtrAllocator);
            let mut t_7 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_8, VectorSymbolPtrAllocator);
            rt::temp!(t_9, basic_string<i8>);
            let mut t_10 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_11, VectorSymbolPtrAllocator);
            rt::temp!(t_12, basic_string<i8>);
            let mut t_13 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_14, VectorSymbolPtrAllocator);
            rt::temp!(t_15, basic_string<i8>);
            rt::temp!(t_16, basic_string<i8>);
            let mut t_17 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_18, VectorSymbolPtrAllocator);
            let mut t_19 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_20, VectorSymbolPtrAllocator);
            let mut t_21 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_22, VectorSymbolPtrAllocator);
            let mut t_23 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_24, VectorSymbolPtrAllocator);
            let mut t_25 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_26, VectorSymbolPtrAllocator);
            let mut t_27 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_28, VectorSymbolPtrAllocator);
            rt::temp!(t_29, basic_string<i8>);
            rt::temp!(t_30, basic_string<i8>);
            let mut t_31 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_32, VectorSymbolPtrAllocator);
            rt::temp!(t_33, [Rule; 13]);
            Symbol::construct(
                &raw mut (*this).primary_expression,
                initializer_list::<Rule> {
                    __begin: {
                        {
                            let a = t_33.p() as *mut Rule;
                            *a = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [&raw mut (*this).call_expression];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                Some(default_action),
                            );

                            *a.add(1) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_3 = [&raw mut (*this).call_method_expression];
                                                &raw const t_3
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(default_action),
                            );

                            *a.add(2) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_6.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_5 = [&raw mut (*this).intrinsic_call_expression];
                                                &raw const t_5
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_6.live()
                                },
                                Some(default_action),
                            );

                            *a.add(3) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_8.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_7 = [&raw mut (*this).identifier_expression];
                                                &raw const t_7
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_8.live()
                                },
                                Some(default_action),
                            );

                            *a.add(4) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_11.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_10 = [
                                                    &raw mut (*this).primary_expression,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_9.p(),
                                                            c".".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_9.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                ];
                                                &raw const t_10
                                            }
                                                as *const *mut Symbol,
                                            __size: 3,
                                        },
                                    );
                                    t_11.live()
                                },
                                Some(make_field_access_expression),
                            );

                            *a.add(5) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_14.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_13 = [
                                                    &raw mut (*this).primary_expression,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_12.p(),
                                                            c"->".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_12.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                ];
                                                &raw const t_13
                                            }
                                                as *const *mut Symbol,
                                            __size: 3,
                                        },
                                    );
                                    t_14.live()
                                },
                                Some(make_reference_field_access_expression),
                            );

                            *a.add(6) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_18.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_17 = [
                                                    &raw mut (*this).primary_expression,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_15.p(),
                                                            c"[".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_15.live()
                                                    }),
                                                    (*this).expression,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_16.p(),
                                                            c"]".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_16.live()
                                                    }),
                                                ];
                                                &raw const t_17
                                            }
                                                as *const *mut Symbol,
                                            __size: 4,
                                        },
                                    );
                                    t_18.live()
                                },
                                Some(make_element_access_expression),
                            );

                            *a.add(7) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_20.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_19 = [&raw mut (*this).integer_literal];
                                                &raw const t_19
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_20.live()
                                },
                                Some(make_integer_literal_expression),
                            );

                            *a.add(8) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_22.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_21 = [&raw mut (*this).floating_point_literal];
                                                &raw const t_21
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_22.live()
                                },
                                Some(make_floating_point_literal_expression),
                            );

                            *a.add(9) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_24.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_23 = [&raw mut (*this).string_literal];
                                                &raw const t_23
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_24.live()
                                },
                                Some(make_string_literal_expression),
                            );

                            *a.add(10) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_26.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_25 =
                                                    [&raw mut (*this).simple_type, &raw mut (*this).initializer_list];
                                                &raw const t_25
                                            }
                                                as *const *mut Symbol,
                                            __size: 2,
                                        },
                                    );
                                    t_26.live()
                                },
                                Some(make_struct_expression),
                            );

                            *a.add(11) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_28.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_27 = [&raw mut (*this).new_expression];
                                                &raw const t_27
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_28.live()
                                },
                                Some(default_action),
                            );

                            *a.add(12) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_32.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_31 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_29.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_29.live()
                                                    }),
                                                    (*this).expression,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_30.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_30.live()
                                                    }),
                                                ];
                                                &raw const t_31
                                            }
                                                as *const *mut Symbol,
                                            __size: 3,
                                        },
                                    );
                                    t_32.live()
                                },
                                Some(default_action),
                            );
                        }
                        t_33.live()
                    } as *const Rule,
                    __size: 13,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, [basic_string<i8>; 5]);
            rt::temp!(t_4, VectorStringAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_6, VectorSymbolPtrAllocator);
            rt::temp!(t_7, basic_string<i8>);
            let mut t_8 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_9, VectorSymbolPtrAllocator);
            rt::temp!(t_10, basic_string<i8>);
            let mut t_11 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_12, VectorSymbolPtrAllocator);
            let mut t_13 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_14, VectorSymbolPtrAllocator);
            let mut t_15 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_16, VectorSymbolPtrAllocator);
            rt::temp!(t_17, [Rule; 6]);
            Symbol::construct(
                &raw mut (*this).unary_expression,
                initializer_list::<Rule> {
                    __begin: {
                        {
                            let a = t_17.p() as *mut Rule;
                            *a = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [&raw mut (*this).primary_expression];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                Some(default_action),
                            );

                            *a.add(1) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_6.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_5 = [
                                                    Self::one_of(this, {
                                                        VectorStringAllocator::construct_from_initializer_list_initializer_list_5(t_4.p(), initializer_list::<basic_string<i8>> { __begin: {
                                        {
                                            let a_2 = t_3.p() as *mut basic_string<i8>;
                                            <basic_string<i8>>::construct_with_s(a_2, c"+".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a_2.add(1), c"-".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a_2.add(2), c"!".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a_2.add(3), c"~".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a_2.add(4), c"&".as_ptr(), rt::zeroed!(allocator<i8>));
                                        }
                                        t_3.live()
                                    } as *const basic_string<i8>, __size: 5 });
                                                        t_4.live()
                                                    }),
                                                    &raw mut (*this).unary_expression,
                                                ];
                                                &raw const t_5
                                            }
                                                as *const *mut Symbol,
                                            __size: 2,
                                        },
                                    );
                                    t_6.live()
                                },
                                Some(make_unary_operator),
                            );

                            *a.add(2) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_9.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_8 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_7.p(),
                                                            c"*".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_7.live()
                                                    }),
                                                    &raw mut (*this).unary_expression,
                                                ];
                                                &raw const t_8
                                            }
                                                as *const *mut Symbol,
                                            __size: 2,
                                        },
                                    );
                                    t_9.live()
                                },
                                Some(make_dereference_expression),
                            );

                            *a.add(3) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_12.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_11 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_10.p(),
                                                            c"...".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_10.live()
                                                    }),
                                                    &raw mut (*this).unary_expression,
                                                ];
                                                &raw const t_11
                                            }
                                                as *const *mut Symbol,
                                            __size: 2,
                                        },
                                    );
                                    t_12.live()
                                },
                                Some(make_spread_expression),
                            );

                            *a.add(4) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_14.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_13 = [
                                                    &raw mut (*this).increment_decrement_operator,
                                                    &raw mut (*this).unary_expression,
                                                ];
                                                &raw const t_13
                                            }
                                                as *const *mut Symbol,
                                            __size: 2,
                                        },
                                    );
                                    t_14.live()
                                },
                                Some(make_increment_decrement_expression_prefix),
                            );

                            *a.add(5) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_16.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_15 = [
                                                    &raw mut (*this).unary_expression,
                                                    &raw mut (*this).increment_decrement_operator,
                                                ];
                                                &raw const t_15
                                            }
                                                as *const *mut Symbol,
                                            __size: 2,
                                        },
                                    );
                                    t_16.live()
                                },
                                Some(make_increment_decrement_expression_postfix),
                            );
                        }
                        t_17.live()
                    } as *const Rule,
                    __size: 6,
                },
            );
        }

        (*this).multiplicative_expression = {
            rt::temp!(t, [basic_string<i8>; 3]);
            rt::temp!(t_2, VectorStringAllocator);
            Self::binary_operator(
                this,
                &raw mut (*this).unary_expression,
                Self::one_of(this, {
                    VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                {
                                    let a = t.p() as *mut basic_string<i8>;
                                    <basic_string<i8>>::construct_with_s(a, c"*".as_ptr(), rt::zeroed!(allocator<i8>));

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(1),
                                        c"/".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(2),
                                        c"%".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                }
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 3,
                        },
                    );
                    t_2.live()
                }),
            )
        };
        (*this).additive_expression = {
            rt::temp!(t, [basic_string<i8>; 2]);
            rt::temp!(t_2, VectorStringAllocator);
            Self::binary_operator(
                this,
                (*this).multiplicative_expression,
                Self::one_of(this, {
                    VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                {
                                    let a = t.p() as *mut basic_string<i8>;
                                    <basic_string<i8>>::construct_with_s(a, c"+".as_ptr(), rt::zeroed!(allocator<i8>));

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(1),
                                        c"-".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                }
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                    t_2.live()
                }),
            )
        };
        {
            rt::temp!(t, basic_string<i8>);
            let mut t_2 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            let mut t_6 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_7, VectorSymbolPtrAllocator);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            rt::temp!(t_10, basic_string<i8>);
            let mut t_11 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_12, VectorSymbolPtrAllocator);
            rt::temp!(t_13, [Rule; 3]);
            Symbol::construct(
                &raw mut (*this).shift_operator,
                initializer_list::<Rule> {
                    __begin: {
                        *t_13.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_3.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_2 = [Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c"<<".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                })];
                                                &raw const t_2
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_3.live()
                                },
                                Some(make_identifier_from_matched_input),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_7.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_6 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_4.p(),
                                                            c">".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_4.live()
                                                    }),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_5.p(),
                                                            c">".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_5.live()
                                                    }),
                                                ];
                                                &raw const t_6
                                            }
                                                as *const *mut Symbol,
                                            __size: 2,
                                        },
                                    );
                                    t_7.live()
                                },
                                Some(make_right_shift_identifier),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_12.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_11 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_8.p(),
                                                            c">".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_8.live()
                                                    }),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_9.p(),
                                                            c">".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_9.live()
                                                    }),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_10.p(),
                                                            c">".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_10.live()
                                                    }),
                                                ];
                                                &raw const t_11
                                            }
                                                as *const *mut Symbol,
                                            __size: 3,
                                        },
                                    );
                                    t_12.live()
                                },
                                Some(make_right_shift_identifier),
                            ),
                        ];
                        t_13.live()
                    } as *const [Rule; 3] as *const Rule,
                    __size: 3,
                },
            );
        }

        (*this).shift_expression =
            Self::binary_operator(this, (*this).additive_expression, &raw mut (*this).shift_operator);
        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, [basic_string<i8>; 4]);
            rt::temp!(t_4, VectorStringAllocator);
            let mut t_5 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_6, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::construct(
                &raw mut (*this).relational_expression,
                initializer_list::<Rule> {
                    __begin: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [(*this).shift_expression];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                Some(default_action),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_6.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_5 = [
                                                    (*this).shift_expression,
                                                    Self::one_of(this, {
                                                        VectorStringAllocator::construct_from_initializer_list_initializer_list_5(t_4.p(), initializer_list::<basic_string<i8>> { __begin: {
                                        {
                                            let a = t_3.p() as *mut basic_string<i8>;
                                            <basic_string<i8>>::construct_with_s(a, c"<".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a.add(1), c">".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a.add(2), c"<=".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a.add(3), c">=".as_ptr(), rt::zeroed!(allocator<i8>));
                                        }
                                        t_3.live()
                                    } as *const basic_string<i8>, __size: 4 });
                                                        t_4.live()
                                                    }),
                                                    (*this).shift_expression,
                                                ];
                                                &raw const t_5
                                            }
                                                as *const *mut Symbol,
                                            __size: 3,
                                        },
                                    );
                                    t_6.live()
                                },
                                Some(make_binary_operator),
                            ),
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
            );
        }

        (*this).equality_expression = {
            rt::temp!(t, [basic_string<i8>; 2]);
            rt::temp!(t_2, VectorStringAllocator);
            Self::binary_operator(
                this,
                &raw mut (*this).relational_expression,
                Self::one_of(this, {
                    VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                {
                                    let a = t.p() as *mut basic_string<i8>;
                                    <basic_string<i8>>::construct_with_s(a, c"==".as_ptr(), rt::zeroed!(allocator<i8>));

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(1),
                                        c"!=".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                }
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                    t_2.live()
                }),
            )
        };
        (*this).bitwise_expression = {
            rt::temp!(t, [basic_string<i8>; 2]);
            rt::temp!(t_2, VectorStringAllocator);
            Self::binary_operator(
                this,
                (*this).equality_expression,
                Self::one_of(this, {
                    VectorStringAllocator::construct_from_initializer_list_initializer_list_5(
                        t_2.p(),
                        initializer_list::<basic_string<i8>> {
                            __begin: {
                                {
                                    let a = t.p() as *mut basic_string<i8>;
                                    <basic_string<i8>>::construct_with_s(a, c"&".as_ptr(), rt::zeroed!(allocator<i8>));

                                    <basic_string<i8>>::construct_with_s(
                                        a.add(1),
                                        c"|".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                }
                                t.live()
                            } as *const basic_string<i8>,
                            __size: 2,
                        },
                    );
                    t_2.live()
                }),
            )
        };
        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_4 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_5, VectorSymbolPtrAllocator);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::construct(
                &raw mut (*this).logical_and_expression,
                initializer_list::<Rule> {
                    __begin: {
                        *t_6.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [(*this).bitwise_expression];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                Some(default_action),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_5.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_4 = [
                                                    &raw mut (*this).logical_and_expression,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_3.p(),
                                                            c"&&".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_3.live()
                                                    }),
                                                    (*this).bitwise_expression,
                                                ];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size: 3,
                                        },
                                    );
                                    t_5.live()
                                },
                                Some(make_logical_and_expression),
                            ),
                        ];
                        t_6.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_4 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_5, VectorSymbolPtrAllocator);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::construct(
                &raw mut (*this).logical_or_expression,
                initializer_list::<Rule> {
                    __begin: {
                        *t_6.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [&raw mut (*this).logical_and_expression];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                Some(default_action),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_5.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_4 = [
                                                    &raw mut (*this).logical_or_expression,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_3.p(),
                                                            c"||".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_3.live()
                                                    }),
                                                    &raw mut (*this).logical_and_expression,
                                                ];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size: 3,
                                        },
                                    );
                                    t_5.live()
                                },
                                Some(make_logical_or_expression),
                            ),
                        ];
                        t_6.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            let mut t_5 = rt::room!([*mut Symbol; 5]);
            rt::temp!(t_6, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 2]);
            Symbol::construct(
                &raw mut (*this).conditional_expression,
                initializer_list::<Rule> {
                    __begin: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [&raw mut (*this).logical_or_expression];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                Some(default_action),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_6.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_5 = [
                                                    &raw mut (*this).logical_or_expression,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_3.p(),
                                                            c"?".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_3.live()
                                                    }),
                                                    (*this).expression,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_4.p(),
                                                            c":".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_4.live()
                                                    }),
                                                    &raw mut (*this).conditional_expression,
                                                ];
                                                &raw const t_5
                                            }
                                                as *const *mut Symbol,
                                            __size: 5,
                                        },
                                    );
                                    t_6.live()
                                },
                                Some(make_conditional_expression),
                            ),
                        ];
                        t_7.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            let mut t_2 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_4, [basic_string<i8>; 11]);
            rt::temp!(t_5, VectorStringAllocator);
            let mut t_6 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_7, VectorSymbolPtrAllocator);
            rt::temp!(t_8, [Rule; 2]);
            Symbol::construct(
                &raw mut (*this).assignment_operator,
                initializer_list::<Rule> {
                    __begin: {
                        *t_8.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_3.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_2 = [Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c"=".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                })];
                                                &raw const t_2
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_3.live()
                                },
                                Some(Grammar::yield_default_value_string_optional),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_7.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_6 = [Self::one_of(this, {
                                                    VectorStringAllocator::construct_from_initializer_list_initializer_list_5(t_5.p(), initializer_list::<basic_string<i8>> { __begin: {
                                        {
                                            let a = t_4.p() as *mut basic_string<i8>;
                                            <basic_string<i8>>::construct_with_s(a, c"*=".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a.add(1), c"/=".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a.add(2), c"%=".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a.add(3), c"+=".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a.add(4), c"-=".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a.add(5), c"<<=".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a.add(6), c">>=".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a.add(7), c">>>=".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a.add(8), c"&=".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a.add(9), c"^=".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a.add(10), c"|=".as_ptr(), rt::zeroed!(allocator<i8>));
                                        }
                                        t_4.live()
                                    } as *const basic_string<i8>, __size: 11 });
                                                    t_5.live()
                                                })];
                                                &raw const t_6
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_7.live()
                                },
                                Some(extract_assignment_operator),
                            ),
                        ];
                        t_8.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            let mut t_3 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            rt::temp!(t_5, [Rule; 2]);
            Symbol::construct(
                &raw mut (*this).assignment_expression,
                initializer_list::<Rule> {
                    __begin: {
                        *t_5.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [&raw mut (*this).conditional_expression];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                Some(default_action),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_3 = [
                                                    &raw mut (*this).conditional_expression,
                                                    &raw mut (*this).assignment_operator,
                                                    &raw mut (*this).assignment_expression,
                                                ];
                                                &raw const t_3
                                            }
                                                as *const *mut Symbol,
                                            __size: 3,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(make_assignment_expression),
                            ),
                        ];
                        t_5.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_4 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_5, VectorSymbolPtrAllocator);
            rt::temp!(t_6, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).block,
                initializer_list::<Rule> {
                    __begin: {
                        *t_6.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_5.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_4 = [
                                                Grammar::check_if(
                                                    this as *mut Grammar,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t.p(),
                                                            c"deferred".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t.live()
                                                    }),
                                                ),
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_2.p(),
                                                        c"{".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_2.live()
                                                }),
                                                Self::list_allow_if_annotation::<*mut Statement>(
                                                    this,
                                                    &raw mut (*this).statement,
                                                    optional::<*mut Symbol>::new_4(),
                                                ),
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_3.p(),
                                                        c"}".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_3.live()
                                                }),
                                            ];
                                            &raw const t_4
                                        } as *const *mut Symbol,
                                        __size: 4,
                                    },
                                );
                                t_5.live()
                            },
                            Some(make_block_statement),
                        )];
                        t_6.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            let mut t_2 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            rt::temp!(t_4, basic_string<i8>);
            rt::temp!(t_5, basic_string<i8>);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            let mut t_8 = rt::room!([*mut Symbol; 5]);
            rt::temp!(t_9, VectorSymbolPtrAllocator);
            rt::temp!(t_10, [Rule; 2]);
            Symbol::construct(
                &raw mut (*this).try_handler,
                initializer_list::<Rule> {
                    __begin: {
                        *t_10.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_3.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_2 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t.p(),
                                                            c"label".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::try_or_default_parameter_list(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).parameter_list_no_vararg,
                                                    ),
                                                    &raw mut (*this).block,
                                                ];
                                                &raw const t_2
                                            }
                                                as *const *mut Symbol,
                                            __size: 4,
                                        },
                                    );
                                    t_3.live()
                                },
                                Some(make_label_block),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_9.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_8 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_4.p(),
                                                            c"catch".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_4.live()
                                                    }),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_5.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_5.live()
                                                    }),
                                                    Grammar::list::<basic_string<i8>>(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).identifier,
                                                        optional::<*mut Symbol>::from_v(Grammar::token(
                                                            this as *mut Grammar,
                                                            {
                                                                <basic_string<i8>>::construct_with_s(
                                                                    t_6.p(),
                                                                    c",".as_ptr(),
                                                                    rt::zeroed!(allocator<i8>),
                                                                );
                                                                t_6.live()
                                                            },
                                                        )),
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_7.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_7.live()
                                                    }),
                                                    &raw mut (*this).block,
                                                ];
                                                &raw const t_8
                                            }
                                                as *const *mut Symbol,
                                            __size: 5,
                                        },
                                    );
                                    t_9.live()
                                },
                                Some(make_catch_block),
                            ),
                        ];
                        t_10.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).expression_with_source,
                initializer_list::<Rule> {
                    __begin: {
                        *t_3.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [(*this).expression];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(make_expression_with_source),
                        )];
                        t_3.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        (*this).optional_type_specifier = {
            rt::temp!(t, basic_string<i8>);
            let mut t_2 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            Grammar::optional::<optional<*mut TypeExpression>, *mut TypeExpression>(
                this as *mut Grammar,
                Grammar::sequence(this as *mut Grammar, {
                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                        t_3.p(),
                        initializer_list::<*mut Symbol> {
                            __begin: {
                                t_2 = [
                                    Grammar::token(this as *mut Grammar, {
                                        <basic_string<i8>>::construct_with_s(
                                            t.p(),
                                            c":".as_ptr(),
                                            rt::zeroed!(allocator<i8>),
                                        );
                                        t.live()
                                    }),
                                    &raw mut (*this).type_,
                                ];
                                &raw const t_2
                            } as *const *mut Symbol,
                            __size: 2,
                        },
                    );
                    t_3.live()
                }),
            )
        };
        {
            let mut t = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).enum_entry,
                initializer_list::<Rule> {
                    __begin: {
                        *t_3.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [
                                                (*this).annotations,
                                                &raw mut (*this).name,
                                                (*this).optional_type_specifier,
                                            ];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 3,
                                    },
                                );
                                t_2.live()
                            },
                            Some(make_enum_entry),
                        )];
                        t_3.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            rt::temp!(t, [basic_string<i8>; 2]);
            rt::temp!(t_2, VectorStringAllocator);
            let mut t_3 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            rt::temp!(t_5, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).var_declaration,
                initializer_list::<Rule> {
                    __begin: {
                        *t_5.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_4.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_3 = [
                                                Self::one_of(this, {
                                                    VectorStringAllocator::construct_from_initializer_list_initializer_list_5(t_2.p(), initializer_list::<basic_string<i8>> { __begin: {
                                        {
                                            let a = t.p() as *mut basic_string<i8>;
                                            <basic_string<i8>>::construct_with_s(a, c"let".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a.add(1), c"const".as_ptr(), rt::zeroed!(allocator<i8>));
                                        }
                                        t.live()
                                    } as *const basic_string<i8>, __size: 2 });
                                                    t_2.live()
                                                }),
                                                &raw mut (*this).name,
                                                (*this).optional_type_specifier,
                                            ];
                                            &raw const t_3
                                        } as *const *mut Symbol,
                                        __size: 3,
                                    },
                                );
                                t_4.live()
                            },
                            Some(make_var_declaration_statement),
                        )];
                        t_5.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            rt::temp!(t, [basic_string<i8>; 2]);
            rt::temp!(t_2, VectorStringAllocator);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_4 = rt::room!([*mut Symbol; 5]);
            rt::temp!(t_5, VectorSymbolPtrAllocator);
            rt::temp!(t_6, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).var_declaration_with_initialization,
                initializer_list::<Rule> {
                    __begin: {
                        *t_6.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_5.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_4 = [
                                                Self::one_of(this, {
                                                    VectorStringAllocator::construct_from_initializer_list_initializer_list_5(t_2.p(), initializer_list::<basic_string<i8>> { __begin: {
                                        {
                                            let a = t.p() as *mut basic_string<i8>;
                                            <basic_string<i8>>::construct_with_s(a, c"let".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a.add(1), c"const".as_ptr(), rt::zeroed!(allocator<i8>));
                                        }
                                        t.live()
                                    } as *const basic_string<i8>, __size: 2 });
                                                    t_2.live()
                                                }),
                                                &raw mut (*this).name,
                                                (*this).optional_type_specifier,
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_3.p(),
                                                        c"=".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_3.live()
                                                }),
                                                (*this).expression,
                                            ];
                                            &raw const t_4
                                        } as *const *mut Symbol,
                                        __size: 5,
                                    },
                                );
                                t_5.live()
                            },
                            Some(make_var_declaration_statement),
                        )];
                        t_6.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_5, VectorSymbolPtrAllocator);
            rt::temp!(t_6, basic_string<i8>);
            let mut t_7 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_8, VectorSymbolPtrAllocator);
            rt::temp!(t_9, basic_string<i8>);
            let mut t_10 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_11, VectorSymbolPtrAllocator);
            rt::temp!(t_12, basic_string<i8>);
            let mut t_13 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_14, VectorSymbolPtrAllocator);
            rt::temp!(t_15, basic_string<i8>);
            let mut t_16 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_17, VectorSymbolPtrAllocator);
            rt::temp!(t_18, [basic_string<i8>; 2]);
            rt::temp!(t_19, VectorStringAllocator);
            let mut t_20 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_21, VectorSymbolPtrAllocator);
            rt::temp!(t_22, [Rule; 7]);
            Symbol::construct(
                &raw mut (*this).atomar_statement,
                initializer_list::<Rule> {
                    __begin: {
                        {
                            let a = t_22.p() as *mut Rule;
                            *a = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [(*this).expression];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                Some(make_expression_statement),
                            );

                            *a.add(1) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_5.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_4 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_3.p(),
                                                            c"return".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_3.live()
                                                    }),
                                                    Grammar::optional::<optional<*mut Expression>, *mut Expression>(
                                                        this as *mut Grammar,
                                                        (*this).expression,
                                                    ),
                                                ];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size: 2,
                                        },
                                    );
                                    t_5.live()
                                },
                                Some(make_return_statement),
                            );

                            *a.add(2) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_8.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_7 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_6.p(),
                                                            c"tail".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_6.live()
                                                    }),
                                                    &raw mut (*this).call_expression,
                                                ];
                                                &raw const t_7
                                            }
                                                as *const *mut Symbol,
                                            __size: 2,
                                        },
                                    );
                                    t_8.live()
                                },
                                Some(make_tail_call_statement),
                            );

                            *a.add(3) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_11.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_10 = [Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_9.p(),
                                                        c"break".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_9.live()
                                                })];
                                                &raw const t_10
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_11.live()
                                },
                                Some(make_break_statement),
                            );

                            *a.add(4) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_14.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_13 = [Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_12.p(),
                                                        c"continue".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_12.live()
                                                })];
                                                &raw const t_13
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_14.live()
                                },
                                Some(make_continue_statement),
                            );

                            *a.add(5) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_17.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_16 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_15.p(),
                                                            c"goto".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_15.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::try_or_default_expression_ptr_vector(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).argument_list,
                                                    ),
                                                ];
                                                &raw const t_16
                                            }
                                                as *const *mut Symbol,
                                            __size: 3,
                                        },
                                    );
                                    t_17.live()
                                },
                                Some(make_goto_statement),
                            );

                            *a.add(6) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_21.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_20 = [Self::one_of(this, {
                                                    VectorStringAllocator::construct_from_initializer_list_initializer_list_5(t_19.p(), initializer_list::<basic_string<i8>> { __begin: {
                                        {
                                            let a_2 = t_18.p() as *mut basic_string<i8>;
                                            <basic_string<i8>>::construct_with_s(a_2, c"debug".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a_2.add(1), c"unreachable".as_ptr(), rt::zeroed!(allocator<i8>));
                                        }
                                        t_18.live()
                                    } as *const basic_string<i8>, __size: 2 });
                                                    t_19.live()
                                                })];
                                                &raw const t_20
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_21.live()
                                },
                                Some(make_debug_statement),
                            );
                        }
                        t_22.live()
                    } as *const Rule,
                    __size: 7,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_5, VectorSymbolPtrAllocator);
            rt::temp!(t_6, basic_string<i8>);
            let mut t_7 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_8, VectorSymbolPtrAllocator);
            rt::temp!(t_9, basic_string<i8>);
            let mut t_10 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_11, VectorSymbolPtrAllocator);
            rt::temp!(t_12, basic_string<i8>);
            rt::temp!(t_13, basic_string<i8>);
            rt::temp!(t_14, basic_string<i8>);
            rt::temp!(t_15, basic_string<i8>);
            rt::temp!(t_16, basic_string<i8>);
            let mut t_17 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_18, VectorSymbolPtrAllocator);
            let mut t_19 = rt::room!([*mut Symbol; 7]);
            rt::temp!(t_20, VectorSymbolPtrAllocator);
            rt::temp!(t_21, basic_string<i8>);
            rt::temp!(t_22, basic_string<i8>);
            rt::temp!(t_23, basic_string<i8>);
            rt::temp!(t_24, basic_string<i8>);
            rt::temp!(t_25, basic_string<i8>);
            let mut t_26 = rt::room!([*mut Symbol; 7]);
            rt::temp!(t_27, VectorSymbolPtrAllocator);
            rt::temp!(t_28, basic_string<i8>);
            let mut t_29 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_30, VectorSymbolPtrAllocator);
            rt::temp!(t_31, [basic_string<i8>; 4]);
            rt::temp!(t_32, VectorStringAllocator);
            rt::temp!(t_33, basic_string<i8>);
            rt::temp!(t_34, basic_string<i8>);
            rt::temp!(t_35, basic_string<i8>);
            let mut t_36 = rt::room!([*mut Symbol; 5]);
            rt::temp!(t_37, VectorSymbolPtrAllocator);
            rt::temp!(t_38, basic_string<i8>);
            rt::temp!(t_39, basic_string<i8>);
            rt::temp!(t_40, basic_string<i8>);
            let mut t_41 = rt::room!([*mut Symbol; 5]);
            rt::temp!(t_42, VectorSymbolPtrAllocator);
            rt::temp!(t_43, basic_string<i8>);
            rt::temp!(t_44, basic_string<i8>);
            rt::temp!(t_45, basic_string<i8>);
            rt::temp!(t_46, basic_string<i8>);
            rt::temp!(t_47, basic_string<i8>);
            let mut t_48 = rt::room!([*mut Symbol; 9]);
            rt::temp!(t_49, VectorSymbolPtrAllocator);
            rt::temp!(t_50, [Rule; 10]);
            Symbol::construct(
                &raw mut (*this).statement,
                initializer_list::<Rule> {
                    __begin: {
                        {
                            let a = t_50.p() as *mut Rule;
                            *a = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [&raw mut (*this).block];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                Some(default_action),
                            );

                            *a.add(1) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_5.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_4 = [
                                                    &raw mut (*this).atomar_statement,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_3.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_3.live()
                                                    }),
                                                ];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size: 2,
                                        },
                                    );
                                    t_5.live()
                                },
                                Some(default_action),
                            );

                            *a.add(2) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_8.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_7 = [
                                                    &raw mut (*this).var_declaration,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_6.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_6.live()
                                                    }),
                                                ];
                                                &raw const t_7
                                            }
                                                as *const *mut Symbol,
                                            __size: 2,
                                        },
                                    );
                                    t_8.live()
                                },
                                Some(default_action),
                            );

                            *a.add(3) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_11.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_10 = [
                                                    &raw mut (*this).var_declaration_with_initialization,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_9.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_9.live()
                                                    }),
                                                ];
                                                &raw const t_10
                                            }
                                                as *const *mut Symbol,
                                            __size: 2,
                                        },
                                    );
                                    t_11.live()
                                },
                                Some(default_action),
                            );

                            *a.add(4) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_20.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_19 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_12.p(),
                                                            c"if".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_12.live()
                                                    }),
                                                    Grammar::check_if(
                                                        this as *mut Grammar,
                                                        Grammar::token(this as *mut Grammar, {
                                                            <basic_string<i8>>::construct_with_s(
                                                                t_13.p(),
                                                                c"constexpr".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_13.live()
                                                        }),
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_14.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_14.live()
                                                    }),
                                                    (*this).expression,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_15.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_15.live()
                                                    }),
                                                    &raw mut (*this).statement,
                                                    Grammar::optional::<optional<*mut Statement>, *mut Statement>(
                                                        this as *mut Grammar,
                                                        Grammar::sequence(this as *mut Grammar, {
                                                            VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(t_18.p(), initializer_list::<*mut Symbol> { __begin: {
                                        t_17 = [Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_16.p(), c"else".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_16.live()
                                            }), &raw mut (*this).statement];
                                        &raw const t_17
                                    } as *const *mut Symbol, __size: 2 });
                                                            t_18.live()
                                                        }),
                                                    ),
                                                ];
                                                &raw const t_19
                                            }
                                                as *const *mut Symbol,
                                            __size: 7,
                                        },
                                    );
                                    t_20.live()
                                },
                                Some(make_if_statement),
                            );

                            *a.add(5) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_27.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_26 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_21.p(),
                                                            c"typeswitch".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_21.live()
                                                    }),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_22.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_22.live()
                                                    }),
                                                    (*this).expression,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_23.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_23.live()
                                                    }),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_24.p(),
                                                            c"{".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_24.live()
                                                    }),
                                                    Self::nonempty_list_allow_if_annotation_typeswitch_case(
                                                        this,
                                                        &raw mut (*this).typeswitch_case,
                                                        optional::<*mut Symbol>::new_4(),
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_25.p(),
                                                            c"}".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_25.live()
                                                    }),
                                                ];
                                                &raw const t_26
                                            }
                                                as *const *mut Symbol,
                                            __size: 7,
                                        },
                                    );
                                    t_27.live()
                                },
                                Some(make_typeswitch_statement),
                            );

                            *a.add(6) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_30.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_29 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_28.p(),
                                                            c"try".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_28.live()
                                                    }),
                                                    &raw mut (*this).block,
                                                    Grammar::list::<*mut TryHandler>(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).try_handler,
                                                        optional::<*mut Symbol>::new_4(),
                                                    ),
                                                ];
                                                &raw const t_29
                                            }
                                                as *const *mut Symbol,
                                            __size: 3,
                                        },
                                    );
                                    t_30.live()
                                },
                                Some(make_try_label_expression),
                            );

                            *a.add(7) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_37.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_36 = [
                                                    Self::one_of(this, {
                                                        VectorStringAllocator::construct_from_initializer_list_initializer_list_5(t_32.p(), initializer_list::<basic_string<i8>> { __begin: {
                                        {
                                            let a_2 = t_31.p() as *mut basic_string<i8>;
                                            <basic_string<i8>>::construct_with_s(a_2, c"dcheck".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a_2.add(1), c"check".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a_2.add(2), c"sbxcheck".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a_2.add(3), c"static_assert".as_ptr(), rt::zeroed!(allocator<i8>));
                                        }
                                        t_31.live()
                                    } as *const basic_string<i8>, __size: 4 });
                                                        t_32.live()
                                                    }),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_33.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_33.live()
                                                    }),
                                                    &raw mut (*this).expression_with_source,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_34.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_34.live()
                                                    }),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_35.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_35.live()
                                                    }),
                                                ];
                                                &raw const t_36
                                            }
                                                as *const *mut Symbol,
                                            __size: 5,
                                        },
                                    );
                                    t_37.live()
                                },
                                Some(make_assert_statement),
                            );

                            *a.add(8) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_42.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_41 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_38.p(),
                                                            c"while".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_38.live()
                                                    }),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_39.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_39.live()
                                                    }),
                                                    (*this).expression,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_40.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_40.live()
                                                    }),
                                                    &raw mut (*this).statement,
                                                ];
                                                &raw const t_41
                                            }
                                                as *const *mut Symbol,
                                            __size: 5,
                                        },
                                    );
                                    t_42.live()
                                },
                                Some(make_while_statement),
                            );

                            *a.add(9) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_49.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_48 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_43.p(),
                                                            c"for".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_43.live()
                                                    }),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_44.p(),
                                                            c"(".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_44.live()
                                                    }),
                                                    Grammar::optional::<optional<*mut Statement>, *mut Statement>(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).var_declaration_with_initialization,
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_45.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_45.live()
                                                    }),
                                                    Grammar::optional::<optional<*mut Expression>, *mut Expression>(
                                                        this as *mut Grammar,
                                                        (*this).expression,
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_46.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_46.live()
                                                    }),
                                                    Grammar::optional::<optional<*mut Expression>, *mut Expression>(
                                                        this as *mut Grammar,
                                                        (*this).expression,
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_47.p(),
                                                            c")".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_47.live()
                                                    }),
                                                    &raw mut (*this).statement,
                                                ];
                                                &raw const t_48
                                            }
                                                as *const *mut Symbol,
                                            __size: 9,
                                        },
                                    );
                                    t_49.live()
                                },
                                Some(make_for_loop_statement),
                            );
                        }
                        t_50.live()
                    } as *const Rule,
                    __size: 10,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_5, VectorSymbolPtrAllocator);
            rt::temp!(t_6, basic_string<i8>);
            rt::temp!(t_7, basic_string<i8>);
            let mut t_8 = rt::room!([*mut Symbol; 7]);
            rt::temp!(t_9, VectorSymbolPtrAllocator);
            rt::temp!(t_10, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).typeswitch_case,
                initializer_list::<Rule> {
                    __begin: {
                        *t_10.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_9.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_8 = [
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t.p(),
                                                        c"case".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t.live()
                                                }),
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_2.p(),
                                                        c"(".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_2.live()
                                                }),
                                                Grammar::optional::<optional<*mut Identifier>, *mut Identifier>(
                                                    this as *mut Grammar,
                                                    Grammar::sequence(this as *mut Grammar, {
                                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(t_5.p(), initializer_list::<*mut Symbol> { __begin: {
                                        t_4 = [&raw mut (*this).name, Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_3.p(), c":".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_3.live()
                                            })];
                                        &raw const t_4
                                    } as *const *mut Symbol, __size: 2 });
                                                        t_5.live()
                                                    }),
                                                ),
                                                &raw mut (*this).type_,
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_6.p(),
                                                        c")".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_6.live()
                                                }),
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_7.p(),
                                                        c":".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_7.live()
                                                }),
                                                &raw mut (*this).block,
                                            ];
                                            &raw const t_8
                                        } as *const *mut Symbol,
                                        __size: 7,
                                    },
                                );
                                t_9.live()
                            },
                            Some(make_typeswitch_case),
                        )];
                        t_10.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, basic_string<i8>);
            let mut t_4 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_5, VectorSymbolPtrAllocator);
            rt::temp!(t_6, [Rule; 2]);
            Symbol::construct(
                &raw mut (*this).optional_body,
                initializer_list::<Rule> {
                    __begin: {
                        *t_6.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [&raw mut (*this).block];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_2.live()
                                },
                                Some(Grammar::cast_parse_result_statement_ptr_optional),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_5.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_4 = [Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_3.p(),
                                                        c";".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_3.live()
                                                })];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_5.live()
                                },
                                Some(Grammar::yield_default_value_statement_ptr_optional),
                            ),
                        ];
                        t_6.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_3 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            rt::temp!(t_5, basic_string<i8>);
            let mut t_6 = rt::room!([*mut Symbol; 8]);
            rt::temp!(t_7, VectorSymbolPtrAllocator);
            rt::temp!(t_8, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).method,
                initializer_list::<Rule> {
                    __begin: {
                        *t_8.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_7.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t_6 = [
                                                Grammar::check_if(
                                                    this as *mut Grammar,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t.p(),
                                                            c"transitioning".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t.live()
                                                    }),
                                                ),
                                                Grammar::optional::<OptionalStringBasicString, basic_string<i8>>(
                                                    this as *mut Grammar,
                                                    Grammar::sequence(this as *mut Grammar, {
                                                        VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(t_4.p(), initializer_list::<*mut Symbol> { __begin: {
                                        t_3 = [Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_2.p(), c"operator".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_2.live()
                                            }), &raw mut (*this).external_string];
                                        &raw const t_3
                                    } as *const *mut Symbol, __size: 2 });
                                                        t_4.live()
                                                    }),
                                                ),
                                                Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_5.p(),
                                                        c"macro".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_5.live()
                                                }),
                                                &raw mut (*this).name,
                                                &raw mut (*this).parameter_list_no_vararg,
                                                &raw mut (*this).return_type,
                                                (*this).optional_label_list,
                                                &raw mut (*this).block,
                                            ];
                                            &raw const t_6
                                        } as *const *mut Symbol,
                                        __size: 8,
                                    },
                                );
                                t_7.live()
                            },
                            Some(make_method_declaration),
                        )];
                        t_8.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            let mut t_3 = rt::room!([*mut Symbol; 4]);
            rt::temp!(t_4, VectorSymbolPtrAllocator);
            rt::temp!(t_5, basic_string<i8>);
            let mut t_6 = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_7, VectorSymbolPtrAllocator);
            rt::temp!(t_8, [Rule; 2]);
            Symbol::construct(
                &raw mut (*this).optional_class_body,
                initializer_list::<Rule> {
                    __begin: {
                        *t_8.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_4.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_3 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t.p(),
                                                            c"{".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t.live()
                                                    }),
                                                    Grammar::list::<*mut Declaration>(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).method,
                                                        optional::<*mut Symbol>::new_4(),
                                                    ),
                                                    Grammar::list::<ClassFieldExpression>(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).class_field,
                                                        optional::<*mut Symbol>::new_4(),
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_2.p(),
                                                            c"}".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_2.live()
                                                    }),
                                                ];
                                                &raw const t_3
                                            }
                                                as *const *mut Symbol,
                                            __size: 4,
                                        },
                                    );
                                    t_4.live()
                                },
                                Some(make_class_body),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_7.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_6 = [Grammar::token(this as *mut Grammar, {
                                                    <basic_string<i8>>::construct_with_s(
                                                        t_5.p(),
                                                        c";".as_ptr(),
                                                        rt::zeroed!(allocator<i8>),
                                                    );
                                                    t_5.live()
                                                })];
                                                &raw const t_6
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_7.live()
                                },
                                Some(Grammar::yield_default_value_class_body),
                            ),
                        ];
                        t_8.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            rt::temp!(t_2, basic_string<i8>);
            rt::temp!(t_3, basic_string<i8>);
            rt::temp!(t_4, basic_string<i8>);
            let mut t_5 = rt::room!([*mut Symbol; 8]);
            rt::temp!(t_6, VectorSymbolPtrAllocator);
            rt::temp!(t_7, basic_string<i8>);
            rt::temp!(t_8, basic_string<i8>);
            rt::temp!(t_9, basic_string<i8>);
            rt::temp!(t_10, basic_string<i8>);
            let mut t_11 = rt::room!([*mut Symbol; 7]);
            rt::temp!(t_12, VectorSymbolPtrAllocator);
            rt::temp!(t_13, basic_string<i8>);
            rt::temp!(t_14, basic_string<i8>);
            rt::temp!(t_15, [basic_string<i8>; 2]);
            rt::temp!(t_16, VectorStringAllocator);
            rt::temp!(t_17, basic_string<i8>);
            rt::temp!(t_18, basic_string<i8>);
            let mut t_19 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_20, VectorSymbolPtrAllocator);
            let mut t_21 = rt::room!([*mut Symbol; 9]);
            rt::temp!(t_22, VectorSymbolPtrAllocator);
            rt::temp!(t_23, basic_string<i8>);
            rt::temp!(t_24, basic_string<i8>);
            rt::temp!(t_25, basic_string<i8>);
            let mut t_26 = rt::room!([*mut Symbol; 8]);
            rt::temp!(t_27, VectorSymbolPtrAllocator);
            rt::temp!(t_28, basic_string<i8>);
            rt::temp!(t_29, basic_string<i8>);
            rt::temp!(t_30, basic_string<i8>);
            rt::temp!(t_31, basic_string<i8>);
            rt::temp!(t_32, basic_string<i8>);
            let mut t_33 = rt::room!([*mut Symbol; 9]);
            rt::temp!(t_34, VectorSymbolPtrAllocator);
            rt::temp!(t_35, basic_string<i8>);
            rt::temp!(t_36, basic_string<i8>);
            rt::temp!(t_37, basic_string<i8>);
            let mut t_38 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_39, VectorSymbolPtrAllocator);
            rt::temp!(t_40, basic_string<i8>);
            let mut t_41 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_42, VectorSymbolPtrAllocator);
            rt::temp!(t_43, basic_string<i8>);
            let mut t_44 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_45, VectorSymbolPtrAllocator);
            rt::temp!(t_46, basic_string<i8>);
            let mut t_47 = rt::room!([*mut Symbol; 9]);
            rt::temp!(t_48, VectorSymbolPtrAllocator);
            rt::temp!(t_49, basic_string<i8>);
            rt::temp!(t_50, basic_string<i8>);
            rt::temp!(t_51, basic_string<i8>);
            let mut t_52 = rt::room!([*mut Symbol; 6]);
            rt::temp!(t_53, VectorSymbolPtrAllocator);
            rt::temp!(t_54, basic_string<i8>);
            let mut t_55 = rt::room!([*mut Symbol; 6]);
            rt::temp!(t_56, VectorSymbolPtrAllocator);
            rt::temp!(t_57, basic_string<i8>);
            rt::temp!(t_58, basic_string<i8>);
            rt::temp!(t_59, basic_string<i8>);
            let mut t_60 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_61, VectorSymbolPtrAllocator);
            rt::temp!(t_62, basic_string<i8>);
            rt::temp!(t_63, basic_string<i8>);
            let mut t_64 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_65, VectorSymbolPtrAllocator);
            rt::temp!(t_66, basic_string<i8>);
            let mut t_67 = rt::room!([*mut Symbol; 12]);
            rt::temp!(t_68, VectorSymbolPtrAllocator);
            rt::temp!(t_69, basic_string<i8>);
            rt::temp!(t_70, basic_string<i8>);
            rt::temp!(t_71, basic_string<i8>);
            rt::temp!(t_72, basic_string<i8>);
            rt::temp!(t_73, basic_string<i8>);
            let mut t_74 = rt::room!([*mut Symbol; 10]);
            rt::temp!(t_75, VectorSymbolPtrAllocator);
            rt::temp!(t_76, basic_string<i8>);
            rt::temp!(t_77, basic_string<i8>);
            rt::temp!(t_78, basic_string<i8>);
            rt::temp!(t_79, basic_string<i8>);
            let mut t_80 = rt::room!([*mut Symbol; 7]);
            rt::temp!(t_81, VectorSymbolPtrAllocator);
            rt::temp!(t_82, basic_string<i8>);
            rt::temp!(t_83, basic_string<i8>);
            let mut t_84 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_85, VectorSymbolPtrAllocator);
            rt::temp!(t_86, basic_string<i8>);
            let mut t_87 = rt::room!([*mut Symbol; 10]);
            rt::temp!(t_88, VectorSymbolPtrAllocator);
            rt::temp!(t_89, basic_string<i8>);
            rt::temp!(t_90, basic_string<i8>);
            rt::temp!(t_91, basic_string<i8>);
            let mut t_92 = rt::room!([*mut Symbol; 9]);
            rt::temp!(t_93, VectorSymbolPtrAllocator);
            rt::temp!(t_94, basic_string<i8>);
            let mut t_95 = rt::room!([*mut Symbol; 8]);
            rt::temp!(t_96, VectorSymbolPtrAllocator);
            rt::temp!(t_97, basic_string<i8>);
            rt::temp!(t_98, basic_string<i8>);
            rt::temp!(t_99, basic_string<i8>);
            let mut t_100 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_101, VectorSymbolPtrAllocator);
            let mut t_102 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_103, VectorSymbolPtrAllocator);
            rt::temp!(t_104, basic_string<i8>);
            rt::temp!(t_105, basic_string<i8>);
            rt::temp!(t_106, basic_string<i8>);
            let mut t_107 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_108, VectorSymbolPtrAllocator);
            rt::temp!(t_109, basic_string<i8>);
            let mut t_110 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_111, VectorSymbolPtrAllocator);
            rt::temp!(t_112, basic_string<i8>);
            rt::temp!(t_113, basic_string<i8>);
            rt::temp!(t_114, basic_string<i8>);
            rt::temp!(t_115, basic_string<i8>);
            let mut t_116 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_117, VectorSymbolPtrAllocator);
            rt::temp!(t_118, basic_string<i8>);
            let mut t_119 = rt::room!([*mut Symbol; 9]);
            rt::temp!(t_120, VectorSymbolPtrAllocator);
            rt::temp!(t_121, basic_string<i8>);
            rt::temp!(t_122, basic_string<i8>);
            rt::temp!(t_123, basic_string<i8>);
            let mut t_124 = rt::room!([*mut Symbol; 5]);
            rt::temp!(t_125, VectorSymbolPtrAllocator);
            rt::temp!(t_126, [Rule; 17]);
            Symbol::construct(
                &raw mut (*this).declaration,
                initializer_list::<Rule> {
                    __begin: {
                        {
                            let a = t_126.p() as *mut Rule;
                            *a = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_6.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_5 = [
                                                    (*this).annotations,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t.p(),
                                                            c"const".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_2.p(),
                                                            c":".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_2.live()
                                                    }),
                                                    &raw mut (*this).type_,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_3.p(),
                                                            c"=".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_3.live()
                                                    }),
                                                    (*this).expression,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_4.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_4.live()
                                                    }),
                                                ];
                                                &raw const t_5
                                            }
                                                as *const *mut Symbol,
                                            __size: 8,
                                        },
                                    );
                                    t_6.live()
                                },
                                Some(make_const_declaration),
                            );

                            *a.add(1) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_12.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_11 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_7.p(),
                                                            c"const".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_7.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_8.p(),
                                                            c":".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_8.live()
                                                    }),
                                                    &raw mut (*this).type_,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_9.p(),
                                                            c"generates".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_9.live()
                                                    }),
                                                    &raw mut (*this).external_string,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_10.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_10.live()
                                                    }),
                                                ];
                                                &raw const t_11
                                            }
                                                as *const *mut Symbol,
                                            __size: 7,
                                        },
                                    );
                                    t_12.live()
                                },
                                as_singleton_vector_make_extern_const_declaration(),
                            );

                            *a.add(2) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_22.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_21 = [
                                                    (*this).annotations,
                                                    Grammar::check_if(
                                                        this as *mut Grammar,
                                                        Grammar::token(this as *mut Grammar, {
                                                            <basic_string<i8>>::construct_with_s(
                                                                t_13.p(),
                                                                c"extern".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_13.live()
                                                        }),
                                                    ),
                                                    Grammar::check_if(
                                                        this as *mut Grammar,
                                                        Grammar::token(this as *mut Grammar, {
                                                            <basic_string<i8>>::construct_with_s(
                                                                t_14.p(),
                                                                c"transient".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_14.live()
                                                        }),
                                                    ),
                                                    Self::one_of(this, {
                                                        VectorStringAllocator::construct_from_initializer_list_initializer_list_5(t_16.p(), initializer_list::<basic_string<i8>> { __begin: {
                                        {
                                            let a_2 = t_15.p() as *mut basic_string<i8>;
                                            <basic_string<i8>>::construct_with_s(a_2, c"class".as_ptr(), rt::zeroed!(allocator<i8>));
                                            
                                            <basic_string<i8>>::construct_with_s(a_2.add(1), c"shape".as_ptr(), rt::zeroed!(allocator<i8>));
                                        }
                                        t_15.live()
                                    } as *const basic_string<i8>, __size: 2 });
                                                        t_16.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_17.p(),
                                                            c"extends".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_17.live()
                                                    }),
                                                    &raw mut (*this).type_,
                                                    Grammar::optional::<OptionalStringBasicString, basic_string<i8>>(
                                                        this as *mut Grammar,
                                                        Grammar::sequence(this as *mut Grammar, {
                                                            VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(t_20.p(), initializer_list::<*mut Symbol> { __begin: {
                                        t_19 = [Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_18.p(), c"generates".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_18.live()
                                            }), &raw mut (*this).external_string];
                                        &raw const t_19
                                    } as *const *mut Symbol, __size: 2 });
                                                            t_20.live()
                                                        }),
                                                    ),
                                                    &raw mut (*this).optional_class_body,
                                                ];
                                                &raw const t_21
                                            }
                                                as *const *mut Symbol,
                                            __size: 9,
                                        },
                                    );
                                    t_22.live()
                                },
                                Some(make_class_declaration),
                            );

                            *a.add(3) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_27.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_26 = [
                                                    (*this).annotations,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_23.p(),
                                                            c"struct".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_23.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::try_or_default_generic_parameters(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).generic_parameters,
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_24.p(),
                                                            c"{".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_24.live()
                                                    }),
                                                    Self::list_allow_if_annotation::<*mut Declaration>(
                                                        this,
                                                        &raw mut (*this).method,
                                                        optional::<*mut Symbol>::new_4(),
                                                    ),
                                                    Self::list_allow_if_annotation::<StructFieldExpression>(
                                                        this,
                                                        &raw mut (*this).struct_field,
                                                        optional::<*mut Symbol>::new_4(),
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_25.p(),
                                                            c"}".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_25.live()
                                                    }),
                                                ];
                                                &raw const t_26
                                            }
                                                as *const *mut Symbol,
                                            __size: 8,
                                        },
                                    );
                                    t_27.live()
                                },
                                as_singleton_vector_make_struct_declaration(),
                            );

                            *a.add(4) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_34.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_33 = [
                                                    (*this).annotations,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_28.p(),
                                                            c"bitfield".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_28.live()
                                                    }),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_29.p(),
                                                            c"struct".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_29.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_30.p(),
                                                            c"extends".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_30.live()
                                                    }),
                                                    &raw mut (*this).type_,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_31.p(),
                                                            c"{".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_31.live()
                                                    }),
                                                    Self::list_allow_if_annotation::<BitFieldDeclaration>(
                                                        this,
                                                        &raw mut (*this).bit_field_declaration,
                                                        optional::<*mut Symbol>::new_4(),
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_32.p(),
                                                            c"}".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_32.live()
                                                    }),
                                                ];
                                                &raw const t_33
                                            }
                                                as *const *mut Symbol,
                                            __size: 9,
                                        },
                                    );
                                    t_34.live()
                                },
                                as_singleton_vector_make_bit_field_struct_declaration(),
                            );

                            *a.add(5) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_48.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_47 = [
                                                    (*this).annotations,
                                                    Grammar::check_if(
                                                        this as *mut Grammar,
                                                        Grammar::token(this as *mut Grammar, {
                                                            <basic_string<i8>>::construct_with_s(
                                                                t_35.p(),
                                                                c"transient".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_35.live()
                                                        }),
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_36.p(),
                                                            c"type".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_36.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::try_or_default_generic_parameters(
                                                        this as *mut Grammar,
                                                        &raw mut (*this).generic_parameters,
                                                    ),
                                                    Grammar::optional::<
                                                        optional<*mut TypeExpression>,
                                                        *mut TypeExpression,
                                                    >(
                                                        this as *mut Grammar,
                                                        Grammar::sequence(this as *mut Grammar, {
                                                            VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(t_39.p(), initializer_list::<*mut Symbol> { __begin: {
                                        t_38 = [Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_37.p(), c"extends".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_37.live()
                                            }), &raw mut (*this).type_];
                                        &raw const t_38
                                    } as *const *mut Symbol, __size: 2 });
                                                            t_39.live()
                                                        }),
                                                    ),
                                                    Grammar::optional::<OptionalStringBasicString, basic_string<i8>>(
                                                        this as *mut Grammar,
                                                        Grammar::sequence(this as *mut Grammar, {
                                                            VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(t_42.p(), initializer_list::<*mut Symbol> { __begin: {
                                        t_41 = [Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_40.p(), c"generates".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_40.live()
                                            }), &raw mut (*this).external_string];
                                        &raw const t_41
                                    } as *const *mut Symbol, __size: 2 });
                                                            t_42.live()
                                                        }),
                                                    ),
                                                    Grammar::optional::<OptionalStringBasicString, basic_string<i8>>(
                                                        this as *mut Grammar,
                                                        Grammar::sequence(this as *mut Grammar, {
                                                            VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(t_45.p(), initializer_list::<*mut Symbol> { __begin: {
                                        t_44 = [Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_43.p(), c"constexpr".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_43.live()
                                            }), &raw mut (*this).external_string];
                                        &raw const t_44
                                    } as *const *mut Symbol, __size: 2 });
                                                            t_45.live()
                                                        }),
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_46.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_46.live()
                                                    }),
                                                ];
                                                &raw const t_47
                                            }
                                                as *const *mut Symbol,
                                            __size: 9,
                                        },
                                    );
                                    t_48.live()
                                },
                                Some(make_abstract_type_declaration),
                            );

                            *a.add(6) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_53.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_52 = [
                                                    (*this).annotations,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_49.p(),
                                                            c"type".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_49.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_50.p(),
                                                            c"=".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_50.live()
                                                    }),
                                                    &raw mut (*this).type_,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_51.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_51.live()
                                                    }),
                                                ];
                                                &raw const t_52
                                            }
                                                as *const *mut Symbol,
                                            __size: 6,
                                        },
                                    );
                                    t_53.live()
                                },
                                Some(make_type_alias_declaration),
                            );

                            *a.add(7) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_56.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_55 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_54.p(),
                                                            c"intrinsic".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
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
                                            }
                                                as *const *mut Symbol,
                                            __size: 6,
                                        },
                                    );
                                    t_56.live()
                                },
                                as_singleton_vector_make_intrinsic_declaration(),
                            );

                            *a.add(8) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_68.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_67 = [
                                                    (*this).annotations,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_57.p(),
                                                            c"extern".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_57.live()
                                                    }),
                                                    Grammar::check_if(
                                                        this as *mut Grammar,
                                                        Grammar::token(this as *mut Grammar, {
                                                            <basic_string<i8>>::construct_with_s(
                                                                t_58.p(),
                                                                c"transitioning".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_58.live()
                                                        }),
                                                    ),
                                                    Grammar::optional::<OptionalStringBasicString, basic_string<i8>>(
                                                        this as *mut Grammar,
                                                        Grammar::sequence(this as *mut Grammar, {
                                                            VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(t_61.p(), initializer_list::<*mut Symbol> { __begin: {
                                        t_60 = [Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_59.p(), c"operator".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_59.live()
                                            }), &raw mut (*this).external_string];
                                        &raw const t_60
                                    } as *const *mut Symbol, __size: 2 });
                                                            t_61.live()
                                                        }),
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_62.p(),
                                                            c"macro".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_62.live()
                                                    }),
                                                    Grammar::optional::<OptionalStringBasicString, basic_string<i8>>(
                                                        this as *mut Grammar,
                                                        Grammar::sequence(this as *mut Grammar, {
                                                            VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(t_65.p(), initializer_list::<*mut Symbol> { __begin: {
                                        t_64 = [&raw mut (*this).identifier, Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_63.p(), c"::".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_63.live()
                                            })];
                                        &raw const t_64
                                    } as *const *mut Symbol, __size: 2 });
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
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_66.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_66.live()
                                                    }),
                                                ];
                                                &raw const t_67
                                            }
                                                as *const *mut Symbol,
                                            __size: 12,
                                        },
                                    );
                                    t_68.live()
                                },
                                Some(make_external_macro),
                            );

                            *a.add(9) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_75.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_74 = [
                                                    (*this).annotations,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_69.p(),
                                                            c"extern".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_69.live()
                                                    }),
                                                    Grammar::check_if(
                                                        this as *mut Grammar,
                                                        Grammar::token(this as *mut Grammar, {
                                                            <basic_string<i8>>::construct_with_s(
                                                                t_70.p(),
                                                                c"transitioning".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_70.live()
                                                        }),
                                                    ),
                                                    Grammar::check_if(
                                                        this as *mut Grammar,
                                                        Grammar::token(this as *mut Grammar, {
                                                            <basic_string<i8>>::construct_with_s(
                                                                t_71.p(),
                                                                c"javascript".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_71.live()
                                                        }),
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_72.p(),
                                                            c"builtin".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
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
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_73.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_73.live()
                                                    }),
                                                ];
                                                &raw const t_74
                                            }
                                                as *const *mut Symbol,
                                            __size: 10,
                                        },
                                    );
                                    t_75.live()
                                },
                                Some(make_external_builtin),
                            );

                            *a.add(10) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_81.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_80 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_76.p(),
                                                            c"extern".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_76.live()
                                                    }),
                                                    Grammar::check_if(
                                                        this as *mut Grammar,
                                                        Grammar::token(this as *mut Grammar, {
                                                            <basic_string<i8>>::construct_with_s(
                                                                t_77.p(),
                                                                c"transitioning".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_77.live()
                                                        }),
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_78.p(),
                                                            c"runtime".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_78.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    &raw mut (*this).type_list_maybe_var_args,
                                                    &raw mut (*this).return_type,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_79.p(),
                                                            c";".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_79.live()
                                                    }),
                                                ];
                                                &raw const t_80
                                            }
                                                as *const *mut Symbol,
                                            __size: 7,
                                        },
                                    );
                                    t_81.live()
                                },
                                as_singleton_vector_make_external_runtime(),
                            );

                            *a.add(11) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_88.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_87 = [
                                                    (*this).annotations,
                                                    Grammar::check_if(
                                                        this as *mut Grammar,
                                                        Grammar::token(this as *mut Grammar, {
                                                            <basic_string<i8>>::construct_with_s(
                                                                t_82.p(),
                                                                c"transitioning".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_82.live()
                                                        }),
                                                    ),
                                                    Grammar::optional::<OptionalStringBasicString, basic_string<i8>>(
                                                        this as *mut Grammar,
                                                        Grammar::sequence(this as *mut Grammar, {
                                                            VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(t_85.p(), initializer_list::<*mut Symbol> { __begin: {
                                        t_84 = [Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_83.p(), c"operator".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_83.live()
                                            }), &raw mut (*this).external_string];
                                        &raw const t_84
                                    } as *const *mut Symbol, __size: 2 });
                                                            t_85.live()
                                                        }),
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_86.p(),
                                                            c"macro".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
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
                                            }
                                                as *const *mut Symbol,
                                            __size: 10,
                                        },
                                    );
                                    t_88.live()
                                },
                                Some(make_torque_macro_declaration),
                            );

                            *a.add(12) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_93.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_92 = [
                                                    (*this).annotations,
                                                    Grammar::check_if(
                                                        this as *mut Grammar,
                                                        Grammar::token(this as *mut Grammar, {
                                                            <basic_string<i8>>::construct_with_s(
                                                                t_89.p(),
                                                                c"transitioning".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_89.live()
                                                        }),
                                                    ),
                                                    Grammar::check_if(
                                                        this as *mut Grammar,
                                                        Grammar::token(this as *mut Grammar, {
                                                            <basic_string<i8>>::construct_with_s(
                                                                t_90.p(),
                                                                c"javascript".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_90.live()
                                                        }),
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_91.p(),
                                                            c"builtin".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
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
                                            }
                                                as *const *mut Symbol,
                                            __size: 9,
                                        },
                                    );
                                    t_93.live()
                                },
                                Some(make_torque_builtin_declaration),
                            );

                            *a.add(13) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_96.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_95 = [
                                                    (*this).annotations,
                                                    Grammar::check_if(
                                                        this as *mut Grammar,
                                                        Grammar::token(this as *mut Grammar, {
                                                            <basic_string<i8>>::construct_with_s(
                                                                t_94.p(),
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
                                            }
                                                as *const *mut Symbol,
                                            __size: 8,
                                        },
                                    );
                                    t_96.live()
                                },
                                Some(make_specialization_declaration),
                            );

                            *a.add(14) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_103.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_102 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_97.p(),
                                                            c"#include".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_97.live()
                                                    }),
                                                    Grammar::optional::<OptionalStringBasicString, basic_string<i8>>(
                                                        this as *mut Grammar,
                                                        Grammar::sequence(this as *mut Grammar, {
                                                            VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(t_101.p(), initializer_list::<*mut Symbol> { __begin: {
                                        t_100 = [Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_98.p(), c"[".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_98.live()
                                            }), &raw mut (*this).external_string, Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_99.p(), c"]".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_99.live()
                                            })];
                                        &raw const t_100
                                    } as *const *mut Symbol, __size: 3 });
                                                            t_101.live()
                                                        }),
                                                    ),
                                                    &raw mut (*this).external_string,
                                                ];
                                                &raw const t_102
                                            }
                                                as *const *mut Symbol,
                                            __size: 3,
                                        },
                                    );
                                    t_103.live()
                                },
                                as_singleton_vector_make_cpp_include_declaration(),
                            );

                            *a.add(15) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_120.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_119 = [
                                                    Grammar::check_if(
                                                        this as *mut Grammar,
                                                        Grammar::token(this as *mut Grammar, {
                                                            <basic_string<i8>>::construct_with_s(
                                                                t_104.p(),
                                                                c"extern".as_ptr(),
                                                                rt::zeroed!(allocator<i8>),
                                                            );
                                                            t_104.live()
                                                        }),
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_105.p(),
                                                            c"enum".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_105.live()
                                                    }),
                                                    &raw mut (*this).name,
                                                    Grammar::optional::<
                                                        optional<*mut TypeExpression>,
                                                        *mut TypeExpression,
                                                    >(
                                                        this as *mut Grammar,
                                                        Grammar::sequence(this as *mut Grammar, {
                                                            VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(t_108.p(), initializer_list::<*mut Symbol> { __begin: {
                                        t_107 = [Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_106.p(), c"extends".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_106.live()
                                            }), &raw mut (*this).type_];
                                        &raw const t_107
                                    } as *const *mut Symbol, __size: 2 });
                                                            t_108.live()
                                                        }),
                                                    ),
                                                    Grammar::optional::<OptionalStringBasicString, basic_string<i8>>(
                                                        this as *mut Grammar,
                                                        Grammar::sequence(this as *mut Grammar, {
                                                            VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(t_111.p(), initializer_list::<*mut Symbol> { __begin: {
                                        t_110 = [Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_109.p(), c"constexpr".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_109.live()
                                            }), &raw mut (*this).external_string];
                                        &raw const t_110
                                    } as *const *mut Symbol, __size: 2 });
                                                            t_111.live()
                                                        }),
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_112.p(),
                                                            c"{".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_112.live()
                                                    }),
                                                    Self::nonempty_list_allow_if_annotation_enum_entry(
                                                        this,
                                                        &raw mut (*this).enum_entry,
                                                        optional::<*mut Symbol>::from_v(Grammar::token(
                                                            this as *mut Grammar,
                                                            {
                                                                <basic_string<i8>>::construct_with_s(
                                                                    t_113.p(),
                                                                    c",".as_ptr(),
                                                                    rt::zeroed!(allocator<i8>),
                                                                );
                                                                t_113.live()
                                                            },
                                                        )),
                                                    ),
                                                    Grammar::check_if(
                                                        this as *mut Grammar,
                                                        Grammar::sequence(this as *mut Grammar, {
                                                            VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(t_117.p(), initializer_list::<*mut Symbol> { __begin: {
                                        t_116 = [Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_114.p(), c",".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_114.live()
                                            }), Grammar::token(this as *mut Grammar, {
                                                <basic_string<i8>>::construct_with_s(t_115.p(), c"...".as_ptr(), rt::zeroed!(allocator<i8>));
                                                t_115.live()
                                            })];
                                        &raw const t_116
                                    } as *const *mut Symbol, __size: 2 });
                                                            t_117.live()
                                                        }),
                                                    ),
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_118.p(),
                                                            c"}".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_118.live()
                                                    }),
                                                ];
                                                &raw const t_119
                                            }
                                                as *const *mut Symbol,
                                            __size: 9,
                                        },
                                    );
                                    t_120.live()
                                },
                                Some(make_enum_declaration),
                            );

                            *a.add(16) = Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_125.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_124 = [
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_121.p(),
                                                            c"namespace".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_121.live()
                                                    }),
                                                    &raw mut (*this).identifier,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_122.p(),
                                                            c"{".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_122.live()
                                                    }),
                                                    &raw mut (*this).declaration_list,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t_123.p(),
                                                            c"}".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t_123.live()
                                                    }),
                                                ];
                                                &raw const t_124
                                            }
                                                as *const *mut Symbol,
                                            __size: 5,
                                        },
                                    );
                                    t_125.live()
                                },
                                as_singleton_vector_make_namespace_declaration(),
                            );
                        }
                        t_126.live()
                    } as *const Rule,
                    __size: 17,
                },
            );
        }

        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_3, [Rule; 1]);
            Symbol::construct(
                &raw mut (*this).declaration_list,
                initializer_list::<Rule> {
                    __begin: {
                        *t_3.p() = [Rule::new(
                            {
                                VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                    t_2.p(),
                                    initializer_list::<*mut Symbol> {
                                        __begin: {
                                            t = [Grammar::list::<VectorDeclarationPtrAllocator>(
                                                this as *mut Grammar,
                                                &raw mut (*this).declaration,
                                                optional::<*mut Symbol>::new_4(),
                                            )];
                                            &raw const t
                                        } as *const *mut Symbol,
                                        __size: 1,
                                    },
                                );
                                t_2.live()
                            },
                            Some(concat_list),
                        )];
                        t_3.live()
                    } as *const [Rule; 1] as *const Rule,
                    __size: 1,
                },
            );
        }

        {
            rt::temp!(t, basic_string<i8>);
            let mut t_2 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            let mut t_4 = rt::room!([*mut Symbol; 2]);
            rt::temp!(t_5, VectorSymbolPtrAllocator);
            rt::temp!(t_6, VectorSymbolPtrAllocator);
            rt::temp!(t_7, [Rule; 3]);
            Symbol::construct(
                &raw mut (*this).file,
                initializer_list::<Rule> {
                    __begin: {
                        *t_7.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_3.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_2 = [
                                                    &raw mut (*this).file,
                                                    Grammar::token(this as *mut Grammar, {
                                                        <basic_string<i8>>::construct_with_s(
                                                            t.p(),
                                                            c"import".as_ptr(),
                                                            rt::zeroed!(allocator<i8>),
                                                        );
                                                        t.live()
                                                    }),
                                                    &raw mut (*this).external_string,
                                                ];
                                                &raw const t_2
                                            }
                                                as *const *mut Symbol,
                                            __size: 3,
                                        },
                                    );
                                    t_3.live()
                                },
                                Some(process_torque_import_declaration),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_5.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_4 = [&raw mut (*this).file, &raw mut (*this).declaration];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size: 2,
                                        },
                                    );
                                    t_5.live()
                                },
                                Some(add_global_declarations),
                            ),
                            Rule::new(
                                {
                                    *t_6.p() = VectorSymbolPtrAllocator::new();
                                    t_6.live()
                                },
                                Some(default_action),
                            ),
                        ];
                        t_7.live()
                    } as *const [Rule; 3] as *const Rule,
                    __size: 3,
                },
            );
        }

        Grammar::set_whitespace(this as *mut Grammar, Some(Self::match_whitespace));
    }

    /// Result: Identifier*
    #[inline]
    pub unsafe fn one_of(this: *mut Self, alternatives: *const VectorStringAllocator) -> *mut Symbol {
        let result: *mut Symbol = Grammar::new_symbol(this as *mut Grammar, initializer_list::<Rule>::new());
        for s in rt::each(
            VectorStringAllocator::begin_const(alternatives).__i,
            VectorStringAllocator::end_const(alternatives).__i,
        ) {
            {
                let mut t = rt::room!([*mut Symbol; 1]);
                rt::temp!(t_2, VectorSymbolPtrAllocator);
                rt::temp!(t_3, Rule);
                Symbol::add_rule(result, {
                    *t_3.p() = Rule::new(
                        {
                            VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                t_2.p(),
                                initializer_list::<*mut Symbol> {
                                    __begin: {
                                        t = [Grammar::token(this as *mut Grammar, s)];
                                        &raw const t
                                    } as *const *mut Symbol,
                                    __size: 1,
                                },
                            );
                            t_2.live()
                        },
                        Some(make_identifier_from_matched_input),
                    );
                    t_3.live()
                });
            }
        }
        result
    }

    /// Result: Expression*
    #[inline]
    pub unsafe fn binary_operator(this: *mut Self, next_level: *mut Symbol, op: *mut Symbol) -> *mut Symbol {
        let result: *mut Symbol = Grammar::new_symbol(this as *mut Grammar, initializer_list::<Rule>::new());
        {
            let mut t = rt::room!([*mut Symbol; 1]);
            rt::temp!(t_3, VectorSymbolPtrAllocator);
            let mut t_4 = rt::room!([*mut Symbol; 3]);
            rt::temp!(t_2, VectorSymbolPtrAllocator);
            rt::temp!(t_5, [Rule; 2]);
            Symbol::assign(
                result,
                initializer_list::<Rule> {
                    __begin: {
                        *t_5.p() = [
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_3.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t = [next_level];
                                                &raw const t
                                            }
                                                as *const *mut Symbol,
                                            __size: 1,
                                        },
                                    );
                                    t_3.live()
                                },
                                Some(default_action),
                            ),
                            Rule::new(
                                {
                                    VectorSymbolPtrAllocator::construct_from_initializer_list_ptr_initializer_list(
                                        t_2.p(),
                                        initializer_list::<*mut Symbol> {
                                            __begin: {
                                                t_4 = [result, op, next_level];
                                                &raw const t_4
                                            }
                                                as *const *mut Symbol,
                                            __size: 3,
                                        },
                                    );
                                    t_2.live()
                                },
                                Some(make_binary_operator),
                            ),
                        ];
                        t_5.live()
                    } as *const [Rule; 2] as *const Rule,
                    __size: 2,
                },
            );
        }
        result
    }
}

impl rt::Destroy for TorqueGrammar {
    #[inline(always)]
    unsafe fn destroy(this: *mut TorqueGrammar) { TorqueGrammar::destroy(this) }
}

pub trait NonemptyListAllowIfAnnotation<T>: Sized {
    unsafe fn nonempty_list_allow_if_annotation(
        this: *mut TorqueGrammar,
        element: *mut Symbol,
        separator: optional<*mut Symbol>,
    ) -> *mut Symbol;
}

impl NonemptyListAllowIfAnnotation<BitFieldDeclaration> for TorqueGrammar {
    #[inline(always)]
    unsafe fn nonempty_list_allow_if_annotation(
        this: *mut Self,
        element: *mut Symbol,
        separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        TorqueGrammar::nonempty_list_allow_if_annotation_bit_field_declaration(this, element, separator)
    }
}

impl NonemptyListAllowIfAnnotation<*mut Declaration> for TorqueGrammar {
    #[inline(always)]
    unsafe fn nonempty_list_allow_if_annotation(
        this: *mut Self,
        element: *mut Symbol,
        separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        TorqueGrammar::nonempty_list_allow_if_annotation_declaration(this, element, separator)
    }
}

impl NonemptyListAllowIfAnnotation<*mut Statement> for TorqueGrammar {
    #[inline(always)]
    unsafe fn nonempty_list_allow_if_annotation(
        this: *mut Self,
        element: *mut Symbol,
        separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        TorqueGrammar::nonempty_list_allow_if_annotation_statement(this, element, separator)
    }
}

impl NonemptyListAllowIfAnnotation<StructFieldExpression> for TorqueGrammar {
    #[inline(always)]
    unsafe fn nonempty_list_allow_if_annotation(
        this: *mut Self,
        element: *mut Symbol,
        separator: optional<*mut Symbol>,
    ) -> *mut Symbol {
        TorqueGrammar::nonempty_list_allow_if_annotation_struct_field_expression(this, element, separator)
    }
}

/// Adds the parsed input to {CurrentAst}
pub unsafe fn parse_torque(input: *const basic_string<i8>) {
    rt::local!(build_flags_scope, ContextualVariableScope<BuildFlags, BuildFlags>);
    ContextualVariableScope::<BuildFlags, BuildFlags>::construct_2(build_flags_scope);
    let _build_flags_scope = rt::guard(build_flags_scope);
    {
        rt::temp!(t, TorqueGrammar);
        rt::temp!(t_2, optional_2<ParseResult, OptionalMoveBaseParseResult>);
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
pub unsafe fn parse_torque_type_expression(input: *const basic_string<i8>) -> *mut TypeExpression {
    rt::local!(build_flags_scope, ContextualVariableScope<BuildFlags, BuildFlags>);
    ContextualVariableScope::<BuildFlags, BuildFlags>::construct_2(build_flags_scope);
    let _build_flags_scope = rt::guard(build_flags_scope);
    let grammar: *mut TorqueGrammar = annotation_grammar();
    let mut result = rt::room!(optional_2<ParseResult, OptionalMoveBaseParseResult>);
    rt::ok!(Grammar::parse_symbol(
        &raw mut result,
        grammar as *mut Grammar,
        &raw mut (*grammar).type_,
        input,
        *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get()
    ));
    let _result = rt::guard(&raw mut result);
    if !OptionalStorageBaseParseResult::has_value_2(&raw const result.base.base.base.base.base) {
        {
            report_error_i8_4::<38, *const basic_string<i8>, *const basic_string<i8>>(
                rt::literal(b"cannot parse Torque type expression: \0"),
                input,
            );
            return rt::nothing();
        };
    }
    *ParseResult::cast_2::<*mut TypeExpression>(optional_2::<ParseResult, OptionalMoveBaseParseResult>::deref_mut(
        &raw mut result,
    ))
}

pub unsafe fn parse_torque_expression(input: *const basic_string<i8>) -> *mut Expression {
    rt::local!(build_flags_scope, ContextualVariableScope<BuildFlags, BuildFlags>);
    ContextualVariableScope::<BuildFlags, BuildFlags>::construct_2(build_flags_scope);
    let _build_flags_scope = rt::guard(build_flags_scope);
    let grammar: *mut TorqueGrammar = annotation_grammar();
    let mut result = rt::room!(optional_2<ParseResult, OptionalMoveBaseParseResult>);
    rt::ok!(Grammar::parse_symbol(
        &raw mut result,
        grammar as *mut Grammar,
        (*grammar).expression,
        input,
        *ContextualVariable::<CurrentSourcePosition, SourcePosition>::get()
    ));
    let _result = rt::guard(&raw mut result);
    if !OptionalStorageBaseParseResult::has_value_2(&raw const result.base.base.base.base.base) {
        {
            report_error_i8_4::<33, *const basic_string<i8>, *const basic_string<i8>>(
                rt::literal(b"cannot parse Torque expression: \0"),
                input,
            );
            return rt::nothing();
        };
    }
    *ParseResult::cast_2::<*mut Expression>(optional_2::<ParseResult, OptionalMoveBaseParseResult>::deref_mut(
        &raw mut result,
    ))
}

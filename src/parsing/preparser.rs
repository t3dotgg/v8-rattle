// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/preparser.cc, src/parsing/preparser.h

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_isolate::UseCounterFeature;
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use crate::src::ast::ast::{
    AstNodeFactory, BindingMode, ClassLiteralPropertyKind, Declaration, EagerCompileHint, IteratorType,
    ObjectLiteralPropertyKind, OnAbruptResume, ParameterFlag, VariableProxy, VisitMode,
};
use crate::src::ast::ast_function_literal_id_reindexer::AllowReindexScope;
use crate::src::ast::ast_value_factory::{AstRawString, AstValueFactory};
use crate::src::ast::scopes::{ClassScope, DeclarationScope, PrivateNameScopeIterator, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_3, BitField};
use crate::src::base::bounds::is_in_range_pre_parser_identifier_type;
use crate::src::base::logging::unreachable;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::threaded_list::ThreadedListBase;
use crate::src::common::globals::{
    InitializationFlag, IsStaticFlag, LanguageMode, NO_SOURCE_POSITION, REPLMode, VariableKind, VariableMode,
    is_lexical_variable_mode, is_sloppy, is_strict,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::function_kind::{FunctionKind, is_arrow_function, is_concise_method};
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::parsing::parser_base;
use crate::src::parsing::expression_scope::{ExpressionScope, ParameterDeclarationParsingScope};
use crate::src::parsing::parse_info::UnoptimizedCompileFlags;
use crate::src::parsing::parser_base::{
    AsIdentifier, BuildInitializationBlock, CatchInfo, ClassInfo, CountUsage, DeclarationParsingResult,
    EmptyIdentifierString, ForInfo, FormalParametersBase, FunctionBodyType, FunctionNameValidity, FunctionParsingScope,
    GetIdentifier, GetSymbol, HasCheckedSyntax, IsArguments, IsEval, IsEvalOrArguments, IsIdentifier, IsNull,
    ParserBase, ParserBaseBlockState, ParserBaseFunctionState, SetLanguageMode, ValidateDuplicate, ValidateStrictMode,
};
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::src::parsing::preparse_data::{DataGatheringScope, PreparseDataBuilder, ProducedPreparseData};
use crate::src::parsing::preparser_logger::PreParserLogger;
use crate::src::parsing::scanner::{Scanner, ScannerLocation};
use crate::src::parsing::token::TokenValue;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_list::ZoneList;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserIdentifier {
    pub string: *const AstRawString,
    pub type_: PreParserIdentifierType,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PreParserIdentifierType {
    NullIdentifier,
    UnknownIdentifier,
    EvalIdentifier,
    ArgumentsIdentifier,
    ConstructorIdentifier,
    AsyncIdentifier,
    PrivateNameIdentifier,
}

impl PreParserIdentifier {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { string: std::ptr::null::<AstRawString>(), type_: PreParserIdentifierType::UnknownIdentifier }
    }

    #[inline]
    pub unsafe fn default() -> Self { Self::with_type(PreParserIdentifierType::UnknownIdentifier) }

    #[inline]
    pub unsafe fn null() -> Self { Self::with_type(PreParserIdentifierType::NullIdentifier) }

    #[inline]
    pub unsafe fn eval() -> Self { Self::with_type(PreParserIdentifierType::EvalIdentifier) }

    #[inline]
    pub unsafe fn arguments() -> Self { Self::with_type(PreParserIdentifierType::ArgumentsIdentifier) }

    #[inline]
    pub unsafe fn constructor() -> Self { Self::with_type(PreParserIdentifierType::ConstructorIdentifier) }

    #[inline]
    pub unsafe fn async_() -> Self { Self::with_type(PreParserIdentifierType::AsyncIdentifier) }

    #[inline]
    pub unsafe fn private_name() -> Self { Self::with_type(PreParserIdentifierType::PrivateNameIdentifier) }

    #[inline]
    pub unsafe fn is_null(self) -> bool { matches!(self.type_, PreParserIdentifierType::NullIdentifier) }

    #[inline]
    pub unsafe fn is_eval(self) -> bool { matches!(self.type_, PreParserIdentifierType::EvalIdentifier) }

    #[inline]
    pub unsafe fn is_arguments(self) -> bool { matches!(self.type_, PreParserIdentifierType::ArgumentsIdentifier) }

    #[inline]
    pub unsafe fn is_eval_or_arguments(self) -> bool {
        const {
            assert!(
                PreParserIdentifierType::EvalIdentifier as i32 + 1
                    == PreParserIdentifierType::ArgumentsIdentifier as i32
            )
        };
        is_in_range_pre_parser_identifier_type(
            self.type_,
            PreParserIdentifierType::EvalIdentifier,
            PreParserIdentifierType::ArgumentsIdentifier,
        )
    }

    #[inline]
    pub unsafe fn is_constructor(self) -> bool { matches!(self.type_, PreParserIdentifierType::ConstructorIdentifier) }

    #[inline]
    pub unsafe fn is_private_name(self) -> bool { matches!(self.type_, PreParserIdentifierType::PrivateNameIdentifier) }
}

impl PreParserIdentifierType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::PrivateNameIdentifier as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl PreParserIdentifier {
    #[inline]
    pub unsafe fn with_type(type_: PreParserIdentifierType) -> Self {
        Self { string: std::ptr::null::<AstRawString>(), type_ }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserExpression {
    pub code: u32,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PreParserExpressionType {
    Null,
    Failure,
    Expression,
    IdentifierExpression,
    StringLiteralExpression,
    ArrayOrObjectLiteralExpression,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExpressionType {
    DefaultExpression,
    ThisExpression,
    ThisPropertyExpression,
    ThisPrivateReferenceExpression,
    PropertyExpression,
    PrivateReferenceExpression,
    OptionalChainPrivateReferenceExpression,
    CallExpression,
    CallEvalExpression,
    SuperCallReference,
    Assignment,
    ImportCallExpression,
}

impl PreParserExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { code: <BitField<PreParserExpressionType, 0, 3>>::encode(PreParserExpressionType::Null) }
    }

    #[inline]
    pub unsafe fn null() -> Self { Self::new() }

    #[inline]
    pub unsafe fn failure() -> Self {
        Self::with_expression_code(<BitField<PreParserExpressionType, 0, 3>>::encode(PreParserExpressionType::Failure))
    }

    #[inline]
    pub unsafe fn default() -> Self {
        Self::with_expression_code(
            <BitField<PreParserExpressionType, 0, 3>>::encode(PreParserExpressionType::Expression)
                | <BitField<ExpressionType, 4, 4>>::encode(ExpressionType::DefaultExpression),
        )
    }

    #[inline]
    pub unsafe fn from_identifier(id: PreParserIdentifier) -> Self {
        Self::with_expression_code(
            <BitField<PreParserExpressionType, 0, 3>>::encode(PreParserExpressionType::IdentifierExpression)
                | <BitField<PreParserIdentifierType, 4, 8>>::encode(id.type_),
        )
    }

    #[inline]
    pub unsafe fn assignment() -> Self {
        Self::with_expression_code(
            <BitField<PreParserExpressionType, 0, 3>>::encode(PreParserExpressionType::Expression)
                | <BitField<ExpressionType, 4, 4>>::encode(ExpressionType::Assignment),
        )
    }

    #[inline]
    pub unsafe fn object_literal() -> Self {
        Self::with_expression_code(<BitField<PreParserExpressionType, 0, 3>>::encode(
            PreParserExpressionType::ArrayOrObjectLiteralExpression,
        ))
    }

    #[inline]
    pub unsafe fn array_literal() -> Self {
        Self::with_expression_code(<BitField<PreParserExpressionType, 0, 3>>::encode(
            PreParserExpressionType::ArrayOrObjectLiteralExpression,
        ))
    }

    #[inline]
    pub unsafe fn string_literal() -> Self {
        Self::with_expression_code(<BitField<PreParserExpressionType, 0, 3>>::encode(
            PreParserExpressionType::StringLiteralExpression,
        ))
    }

    #[inline]
    pub unsafe fn this_() -> Self {
        Self::with_expression_code(
            <BitField<PreParserExpressionType, 0, 3>>::encode(PreParserExpressionType::Expression)
                | <BitField<ExpressionType, 4, 4>>::encode(ExpressionType::ThisExpression),
        )
    }

    #[inline]
    pub unsafe fn this_private_reference() -> Self {
        Self::with_expression_code(
            <BitField<PreParserExpressionType, 0, 3>>::encode(PreParserExpressionType::Expression)
                | <BitField<ExpressionType, 4, 4>>::encode(ExpressionType::ThisPrivateReferenceExpression),
        )
    }

    #[inline]
    pub unsafe fn this_property() -> Self {
        Self::with_expression_code(
            <BitField<PreParserExpressionType, 0, 3>>::encode(PreParserExpressionType::Expression)
                | <BitField<ExpressionType, 4, 4>>::encode(ExpressionType::ThisPropertyExpression),
        )
    }

    #[inline]
    pub unsafe fn property() -> Self {
        Self::with_expression_code(
            <BitField<PreParserExpressionType, 0, 3>>::encode(PreParserExpressionType::Expression)
                | <BitField<ExpressionType, 4, 4>>::encode(ExpressionType::PropertyExpression),
        )
    }

    #[inline]
    pub unsafe fn private_reference() -> Self {
        Self::with_expression_code(
            <BitField<PreParserExpressionType, 0, 3>>::encode(PreParserExpressionType::Expression)
                | <BitField<ExpressionType, 4, 4>>::encode(ExpressionType::PrivateReferenceExpression),
        )
    }

    #[inline]
    pub unsafe fn optional_chain_private_reference() -> Self {
        Self::with_expression_code(
            <BitField<PreParserExpressionType, 0, 3>>::encode(PreParserExpressionType::Expression)
                | <BitField<ExpressionType, 4, 4>>::encode(ExpressionType::OptionalChainPrivateReferenceExpression),
        )
    }

    #[inline]
    pub unsafe fn call() -> Self {
        Self::with_expression_code(
            <BitField<PreParserExpressionType, 0, 3>>::encode(PreParserExpressionType::Expression)
                | <BitField<ExpressionType, 4, 4>>::encode(ExpressionType::CallExpression),
        )
    }

    #[inline]
    pub unsafe fn call_eval() -> Self {
        Self::with_expression_code(
            <BitField<PreParserExpressionType, 0, 3>>::encode(PreParserExpressionType::Expression)
                | <BitField<ExpressionType, 4, 4>>::encode(ExpressionType::CallEvalExpression),
        )
    }

    #[inline]
    pub unsafe fn import_call() -> Self {
        Self::with_expression_code(
            <BitField<PreParserExpressionType, 0, 3>>::encode(PreParserExpressionType::Expression)
                | <BitField<ExpressionType, 4, 4>>::encode(ExpressionType::ImportCallExpression),
        )
    }

    #[inline]
    pub unsafe fn super_call_reference() -> Self {
        Self::with_expression_code(
            <BitField<PreParserExpressionType, 0, 3>>::encode(PreParserExpressionType::Expression)
                | <BitField<ExpressionType, 4, 4>>::encode(ExpressionType::SuperCallReference),
        )
    }

    #[inline]
    pub unsafe fn is_null(self) -> bool {
        matches!(<BitField<PreParserExpressionType, 0, 3>>::decode(self.code), PreParserExpressionType::Null)
    }

    #[inline]
    pub unsafe fn is_failure_expression(self) -> bool {
        matches!(<BitField<PreParserExpressionType, 0, 3>>::decode(self.code), PreParserExpressionType::Failure)
    }

    #[inline]
    pub unsafe fn is_identifier(self) -> bool {
        matches!(
            <BitField<PreParserExpressionType, 0, 3>>::decode(self.code),
            PreParserExpressionType::IdentifierExpression
        )
    }

    #[inline]
    pub unsafe fn as_identifier(self) -> PreParserIdentifier {
        PreParserIdentifier::with_type(<BitField<PreParserIdentifierType, 4, 8>>::decode(self.code))
    }

    #[inline]
    pub unsafe fn is_assignment(self) -> bool {
        matches!(<BitField<PreParserExpressionType, 0, 3>>::decode(self.code), PreParserExpressionType::Expression)
            && matches!(<BitField<ExpressionType, 4, 4>>::decode(self.code), ExpressionType::Assignment)
    }

    #[inline]
    pub unsafe fn is_pattern(self) -> bool {
        matches!(
            <BitField<PreParserExpressionType, 0, 3>>::decode(self.code),
            PreParserExpressionType::ArrayOrObjectLiteralExpression
        )
    }

    #[inline]
    pub unsafe fn is_string_literal(self) -> bool {
        matches!(
            <BitField<PreParserExpressionType, 0, 3>>::decode(self.code),
            PreParserExpressionType::StringLiteralExpression
        )
    }

    #[inline]
    pub unsafe fn is_this(self) -> bool {
        matches!(<BitField<PreParserExpressionType, 0, 3>>::decode(self.code), PreParserExpressionType::Expression)
            && matches!(<BitField<ExpressionType, 4, 4>>::decode(self.code), ExpressionType::ThisExpression)
    }

    #[inline]
    pub unsafe fn is_this_property(self) -> bool {
        matches!(<BitField<PreParserExpressionType, 0, 3>>::decode(self.code), PreParserExpressionType::Expression)
            && (matches!(<BitField<ExpressionType, 4, 4>>::decode(self.code), ExpressionType::ThisPropertyExpression)
                || matches!(
                    <BitField<ExpressionType, 4, 4>>::decode(self.code),
                    ExpressionType::ThisPrivateReferenceExpression
                ))
    }

    #[inline]
    pub unsafe fn is_property(self) -> bool {
        matches!(<BitField<PreParserExpressionType, 0, 3>>::decode(self.code), PreParserExpressionType::Expression)
            && (matches!(<BitField<ExpressionType, 4, 4>>::decode(self.code), ExpressionType::PropertyExpression)
                || matches!(
                    <BitField<ExpressionType, 4, 4>>::decode(self.code),
                    ExpressionType::ThisPropertyExpression
                )
                || matches!(
                    <BitField<ExpressionType, 4, 4>>::decode(self.code),
                    ExpressionType::PrivateReferenceExpression
                )
                || matches!(
                    <BitField<ExpressionType, 4, 4>>::decode(self.code),
                    ExpressionType::ThisPrivateReferenceExpression
                ))
    }

    #[inline]
    pub unsafe fn is_private_reference(self) -> bool {
        matches!(<BitField<PreParserExpressionType, 0, 3>>::decode(self.code), PreParserExpressionType::Expression)
            && (matches!(
                <BitField<ExpressionType, 4, 4>>::decode(self.code),
                ExpressionType::PrivateReferenceExpression
            ) || matches!(
                <BitField<ExpressionType, 4, 4>>::decode(self.code),
                ExpressionType::ThisPrivateReferenceExpression
            ) || matches!(
                <BitField<ExpressionType, 4, 4>>::decode(self.code),
                ExpressionType::OptionalChainPrivateReferenceExpression
            ))
    }

    #[inline]
    pub unsafe fn is_call(self) -> bool {
        matches!(<BitField<PreParserExpressionType, 0, 3>>::decode(self.code), PreParserExpressionType::Expression)
            && (matches!(<BitField<ExpressionType, 4, 4>>::decode(self.code), ExpressionType::CallExpression)
                || matches!(<BitField<ExpressionType, 4, 4>>::decode(self.code), ExpressionType::CallEvalExpression))
    }

    #[inline]
    pub unsafe fn is_super_call_reference(self) -> bool {
        matches!(<BitField<PreParserExpressionType, 0, 3>>::decode(self.code), PreParserExpressionType::Expression)
            && matches!(<BitField<ExpressionType, 4, 4>>::decode(self.code), ExpressionType::SuperCallReference)
    }

    #[inline]
    pub unsafe fn is_import_call_expression(self) -> bool {
        matches!(<BitField<PreParserExpressionType, 0, 3>>::decode(self.code), PreParserExpressionType::Expression)
            && matches!(<BitField<ExpressionType, 4, 4>>::decode(self.code), ExpressionType::ImportCallExpression)
    }

    /// At the moment PreParser doesn't track these expression types.
    #[inline]
    pub unsafe fn is_function_literal(self) -> bool { false }

    #[inline]
    pub unsafe fn is_call_new(self) -> bool { false }

    #[inline]
    pub unsafe fn is_tagged_template(self) -> bool { false }

    #[inline]
    pub unsafe fn is_parenthesized(self) -> bool {
        <BitField<bool, 3, 1>>::decode::<{ <BitField<bool, 3, 1>>::MASK_BOOL }>(self.code)
    }

    #[inline]
    pub unsafe fn mark_parenthesized(this: *mut Self) {
        (*this).code = <BitField<bool, 3, 1>>::update::<{ <BitField<bool, 3, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_3 }, 0>(
            (*this).code,
            true,
        );
    }

    #[inline]
    pub unsafe fn clear_parenthesized(this: *mut Self) {
        (*this).code = <BitField<bool, 3, 1>>::update::<{ <BitField<bool, 3, 1>>::MASK_BOOL }, { BIT_FIELD_SHIFT_3 }, 0>(
            (*this).code,
            false,
        );
    }

    #[inline]
    pub unsafe fn as_call(this: *mut Self) -> *mut Self { this }

    /// Dummy implementation for making expression->somefunc() work in both Parser
    /// and PreParser.
    #[inline]
    pub unsafe fn arrow(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn position(self) -> i32 { NO_SOURCE_POSITION }
}

impl PreParserExpressionType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::ArrayOrObjectLiteralExpression as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl ExpressionType {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u32) -> Self {
        if number > Self::ImportCallExpression as u32 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

impl PreParserExpression {
    #[inline]
    pub unsafe fn with_expression_code(expression_code: u32) -> Self { Self { code: expression_code } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserScopedStatementList {
    pub _empty: u8,
}

impl PreParserScopedStatementList {
    #[inline]
    pub unsafe fn new(buffer: *mut vector<*mut rt::c_void, allocator<*mut rt::c_void>>) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn add(this: *mut Self, element: *const PreParserStatement) {}
}

/// The pre-parser doesn't need to build lists of expressions, identifiers, or
/// the like. If the PreParser is used in variable tracking mode, it needs to
/// build lists of variables though.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserExpressionList {
    pub length: i32,
}

impl PreParserExpressionList {
    #[inline]
    pub unsafe fn new(buffer: *mut vector<*mut rt::c_void, allocator<*mut rt::c_void>>) -> Self { Self { length: 0 } }

    #[inline]
    pub unsafe fn length(self) -> i32 { self.length }

    #[inline]
    pub unsafe fn add(this: *mut Self, expression: *const PreParserExpression) {
        (*this).length = (*this).length.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserStatement {
    pub code: PreParserStatementType,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PreParserStatementType {
    NullStatement,
    UnknownStatement,
    JumpStatement,
    IterationStatement,
    StringLiteralExpressionStatement,
}

impl PreParserStatement {
    #[inline]
    pub unsafe fn default() -> Self { Self::new(PreParserStatementType::UnknownStatement) }

    #[inline]
    pub unsafe fn iteration() -> Self { Self::new(PreParserStatementType::IterationStatement) }

    #[inline]
    pub unsafe fn null() -> Self { Self::new(PreParserStatementType::NullStatement) }

    #[inline]
    pub unsafe fn jump() -> Self { Self::new(PreParserStatementType::JumpStatement) }

    /// Creates expression statement from expression.
    /// Preserves being an unparenthesized string literal, possibly
    /// "use strict".
    #[inline]
    pub unsafe fn expression_statement(expression: PreParserExpression) -> Self {
        if expression.is_string_literal() {
            return Self::new(PreParserStatementType::StringLiteralExpressionStatement);
        }
        Self::default()
    }

    #[inline]
    pub unsafe fn is_string_literal(this: *mut Self) -> bool {
        matches!((*this).code, PreParserStatementType::StringLiteralExpressionStatement)
    }

    #[inline]
    pub unsafe fn is_jump_statement(this: *mut Self) -> bool {
        matches!((*this).code, PreParserStatementType::JumpStatement)
    }

    #[inline]
    pub unsafe fn is_null(this: *mut Self) -> bool { matches!((*this).code, PreParserStatementType::NullStatement) }

    #[inline]
    pub unsafe fn is_iteration_statement(this: *mut Self) -> bool {
        matches!((*this).code, PreParserStatementType::IterationStatement)
    }

    #[inline]
    pub unsafe fn is_empty_statement(this: *mut Self) -> bool { false }

    /// Dummy implementation for making statement->somefunc() work in both Parser
    /// and PreParser.
    #[inline]
    pub unsafe fn arrow(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn new(code: PreParserStatementType) -> Self { Self { code } }
}

/// A PreParserBlock extends statement with a place to store the scope.
/// The scope is dropped as the block is returned as a statement.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserBlock {
    pub base: PreParserStatement,
    pub scope: *mut Scope,
}

impl PreParserBlock {
    #[inline]
    pub unsafe fn set_scope(this: *mut Self, scope: *mut Scope) { (*this).scope = scope; }

    #[inline]
    pub unsafe fn scope(self) -> *mut Scope { self.scope }

    #[inline]
    pub unsafe fn default() -> Self { Self::new(PreParserStatementType::UnknownStatement) }

    #[inline]
    pub unsafe fn null() -> Self { Self::new(PreParserStatementType::NullStatement) }

    /// Dummy implementation for making block->somefunc() work in both Parser and
    /// PreParser.
    #[inline]
    pub unsafe fn arrow(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn new(type_: PreParserStatementType) -> Self {
        Self { base: PreParserStatement::new(type_), scope: std::ptr::null_mut::<Scope>() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserFactory {
    /// For creating VariableProxy objects to track unresolved variables.
    pub ast_node_factory: AstNodeFactory,
}

impl PreParserFactory {
    #[inline]
    pub unsafe fn new(ast_value_factory: *mut AstValueFactory, zone: *mut Zone) -> Self {
        Self { ast_node_factory: AstNodeFactory::new(ast_value_factory, zone) }
    }

    #[inline]
    pub unsafe fn ast_node_factory(this: *mut Self) -> *mut AstNodeFactory { &raw mut (*this).ast_node_factory }

    #[inline]
    pub unsafe fn new_string_literal(
        this: *mut Self,
        identifier: *const PreParserIdentifier,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_number_literal(this: *mut Self, number: f64, pos: i32) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_undefined_literal(this: *mut Self, pos: i32) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_the_hole_literal(this: *mut Self) -> PreParserExpression { PreParserExpression::default() }

    #[inline]
    pub unsafe fn new_regexp_literal(
        this: *mut Self,
        js_pattern: *const AstRawString,
        js_flags: i32,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_array_literal(
        this: *mut Self,
        values: *const PreParserExpressionList,
        first_spread_index: i32,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::array_literal()
    }

    #[inline]
    pub unsafe fn new_class_literal_property(
        this: *mut Self,
        key: *const PreParserExpression,
        value: *const PreParserExpression,
        kind: ClassLiteralPropertyKind,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_object_literal_property_object_literal_property_kind(
        this: *mut Self,
        key: *const PreParserExpression,
        value: *const PreParserExpression,
        kind: ObjectLiteralPropertyKind,
        is_computed_name: bool,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_object_literal_property(
        this: *mut Self,
        key: *const PreParserExpression,
        value: *const PreParserExpression,
        is_computed_name: bool,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_object_literal(
        this: *mut Self,
        properties: *const PreParserExpressionList,
        boilerplate_properties: i32,
        pos: i32,
        has_rest_property: bool,
    ) -> PreParserExpression {
        PreParserExpression::object_literal()
    }

    #[inline]
    pub unsafe fn new_optional_chain(this: *mut Self, expr: PreParserExpression) -> PreParserExpression {
        // Needed to track `delete a?.#b` early errors
        if expr.is_private_reference() {
            return PreParserExpression::optional_chain_private_reference();
        }
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_property(
        this: *mut Self,
        obj: *const PreParserExpression,
        key: PreParserExpression,
        pos: i32,
    ) -> PreParserExpression {
        if key.is_identifier() && key.as_identifier().is_private_name() {
            if (*obj).is_this() {
                return PreParserExpression::this_private_reference();
            }
            return PreParserExpression::private_reference();
        }
        if (*obj).is_this() {
            return PreParserExpression::this_property();
        }
        PreParserExpression::property()
    }

    #[inline]
    pub unsafe fn new_unary_operation(
        this: *mut Self,
        op: TokenValue,
        expression: *const PreParserExpression,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_binary_operation(
        this: *mut Self,
        op: TokenValue,
        left: *const PreParserExpression,
        right: *const PreParserExpression,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_compare_operation(
        this: *mut Self,
        op: TokenValue,
        left: *const PreParserExpression,
        right: *const PreParserExpression,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_assignment(
        this: *mut Self,
        op: TokenValue,
        left: *const PreParserExpression,
        right: *const PreParserExpression,
        pos: i32,
    ) -> PreParserExpression {
        // Identifiers need to be tracked since this might be a parameter with a
        // default value inside an arrow function parameter list.
        PreParserExpression::assignment()
    }

    #[inline]
    pub unsafe fn new_yield(
        this: *mut Self,
        expression: *const PreParserExpression,
        pos: i32,
        on_abrupt_resume: OnAbruptResume,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_await(this: *mut Self, expression: *const PreParserExpression, pos: i32) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_yield_star(
        this: *mut Self,
        iterable: *const PreParserExpression,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_conditional_chain(this: *mut Self, initial_size: usize, pos: i32) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_conditional(
        this: *mut Self,
        condition: *const PreParserExpression,
        then_expression: *const PreParserExpression,
        else_expression: *const PreParserExpression,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_count_operation(
        this: *mut Self,
        op: TokenValue,
        is_prefix: bool,
        expression: *const PreParserExpression,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_call(
        this: *mut Self,
        expression: PreParserExpression,
        arguments: *const PreParserExpressionList,
        pos: i32,
        has_spread: bool,
        eval_scope_info_index: i32,
    ) -> PreParserExpression {
        if eval_scope_info_index > 0 {
            return PreParserExpression::call_eval();
        }
        PreParserExpression::call()
    }

    #[inline]
    pub unsafe fn new_call_new(
        this: *mut Self,
        expression: *const PreParserExpression,
        arguments: *const PreParserExpressionList,
        pos: i32,
        has_spread: bool,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_return_statement(
        this: *mut Self,
        expression: *const PreParserExpression,
        pos: i32,
    ) -> PreParserStatement {
        PreParserStatement::jump()
    }

    #[inline]
    pub unsafe fn new_async_return_statement(
        this: *mut Self,
        expression: *const PreParserExpression,
        pos: i32,
    ) -> PreParserStatement {
        PreParserStatement::jump()
    }

    #[inline]
    pub unsafe fn new_function_literal(
        this: *mut Self,
        name: *const PreParserIdentifier,
        scope: *mut Scope,
        body: PreParserScopedStatementList,
        expected_property_count: i32,
        parameter_count: i32,
        function_length: i32,
        has_duplicate_parameters: ParameterFlag,
        function_syntax_kind: FunctionSyntaxKind,
        eager_compile_hint: EagerCompileHint,
        position: i32,
        has_braces: bool,
        function_literal_id: i32,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_spread(
        this: *mut Self,
        expression: *const PreParserExpression,
        pos: i32,
        expr_pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_empty_parentheses(this: *mut Self, pos: i32) -> PreParserExpression {
        let mut result = PreParserExpression::default();
        PreParserExpression::mark_parenthesized(&raw mut result);
        result
    }

    #[inline]
    pub unsafe fn empty_statement(this: *mut Self) -> PreParserStatement { PreParserStatement::default() }

    #[inline]
    pub unsafe fn new_block(this: *mut Self, capacity: i32, ignore_completion_value: bool) -> PreParserBlock {
        PreParserBlock::default()
    }

    #[inline]
    pub unsafe fn new_block_bool(this: *mut Self, ignore_completion_value: bool, is_breakable: bool) -> PreParserBlock {
        PreParserBlock::default()
    }

    #[inline]
    pub unsafe fn new_block_bool_pre_parser_scoped_statement_list(
        this: *mut Self,
        ignore_completion_value: bool,
        list: PreParserScopedStatementList,
    ) -> PreParserBlock {
        PreParserBlock::default()
    }

    #[inline]
    pub unsafe fn new_debugger_statement(this: *mut Self, pos: i32) -> PreParserStatement {
        PreParserStatement::default()
    }

    #[inline]
    pub unsafe fn new_expression_statement(this: *mut Self, expr: PreParserExpression, pos: i32) -> PreParserStatement {
        PreParserStatement::expression_statement(expr)
    }

    #[inline]
    pub unsafe fn new_if_statement(
        this: *mut Self,
        condition: *const PreParserExpression,
        mut then_statement: PreParserStatement,
        mut else_statement: PreParserStatement,
        pos: i32,
    ) -> PreParserStatement {
        // This must return a jump statement iff both clauses are jump statements.
        *if PreParserStatement::is_jump_statement(&raw mut else_statement) {
            &raw mut then_statement
        } else {
            &raw mut else_statement
        }
    }

    #[inline]
    pub unsafe fn new_break_statement(this: *mut Self, target: PreParserStatement, pos: i32) -> PreParserStatement {
        PreParserStatement::jump()
    }

    #[inline]
    pub unsafe fn new_continue_statement(this: *mut Self, target: PreParserStatement, pos: i32) -> PreParserStatement {
        PreParserStatement::jump()
    }

    #[inline]
    pub unsafe fn new_with_statement(
        this: *mut Self,
        scope: *mut Scope,
        expression: *const PreParserExpression,
        statement: PreParserStatement,
        pos: i32,
    ) -> PreParserStatement {
        PreParserStatement::default()
    }

    #[inline]
    pub unsafe fn new_do_while_statement(this: *mut Self, pos: i32) -> PreParserStatement {
        PreParserStatement::iteration()
    }

    #[inline]
    pub unsafe fn new_while_statement(this: *mut Self, pos: i32) -> PreParserStatement {
        PreParserStatement::iteration()
    }

    #[inline]
    pub unsafe fn new_switch_statement(
        this: *mut Self,
        tag: *const PreParserExpression,
        pos: i32,
    ) -> PreParserStatement {
        PreParserStatement::default()
    }

    #[inline]
    pub unsafe fn new_for_statement(this: *mut Self, pos: i32) -> PreParserStatement { PreParserStatement::iteration() }

    #[inline]
    pub unsafe fn new_for_each_statement(this: *mut Self, visit_mode: VisitMode, pos: i32) -> PreParserStatement {
        PreParserStatement::iteration()
    }

    #[inline]
    pub unsafe fn new_for_of_statement(this: *mut Self, pos: i32, type_: IteratorType) -> PreParserStatement {
        PreParserStatement::iteration()
    }

    #[inline]
    pub unsafe fn new_import_call_expression(
        this: *mut Self,
        args: *const PreParserExpression,
        phase: ModuleImportPhase,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::import_call()
    }

    #[inline]
    pub unsafe fn new_import_call_expression_pre_parser_expression(
        this: *mut Self,
        specifier: *const PreParserExpression,
        phase: ModuleImportPhase,
        import_options: *const PreParserExpression,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::import_call()
    }
}

rt::forward!(PreParserFactory as parser_base::AstNodeFactory: ast_node_factory(this: *mut Self) -> *mut AstNodeFactory = Self::ast_node_factory);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserFormalParameters {
    pub scope: *mut DeclarationScope,
    pub has_rest: bool,
    pub is_simple: bool,
    pub function_length: i32,
    pub arity: i32,
    pub has_duplicate: bool,
    pub strict_parameter_error: bool,
}

impl PreParserFormalParameters {
    #[inline]
    pub unsafe fn new(scope: *mut DeclarationScope) -> Self {
        let mut this = Self {
            scope: std::ptr::null_mut::<DeclarationScope>(),
            has_rest: false,
            is_simple: false,
            function_length: 0,
            arity: 0,
            has_duplicate: false,
            strict_parameter_error: false,
        };
        *(&raw mut this as *mut FormalParametersBase) = FormalParametersBase::new(scope);
        this.has_duplicate = false;
        this.strict_parameter_error = false;
        this
    }

    #[inline]
    pub unsafe fn set_has_duplicate(this: *mut Self) { (*this).has_duplicate = true; }

    #[inline]
    pub unsafe fn set_strict_parameter_error(this: *mut Self, loc: ScannerLocation, message: MessageTemplate) {
        (*this).strict_parameter_error = loc.is_valid();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserFuncNameInferrer {
    pub _empty: u8,
}

impl PreParserFuncNameInferrer {
    #[inline]
    pub unsafe fn new(avf: *mut AstValueFactory) -> Self { Self { _empty: 0 } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserSourceRange {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserPropertyList {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserTypesPreParser {
    pub _empty: u8,
}

// Preparsing checks a JavaScript program and emits preparse-data that helps
// a later parsing to be faster.
// See preparse-data-format.h for the data format.

/// The PreParser checks that the syntax follows the grammar for JavaScript,
/// and collects some information about the program along the way.
/// The grammar check is only performed in order to understand the program
/// sufficiently to deduce some information about it, that can be used
/// to speed up later parsing. Finding errors is not the goal of pre-parsing,
/// rather it is to speed up properly written and correct programs.
/// That means that contextual checks (like a label being declared where
/// it is used) are generally omitted.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParser {
    pub base: ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
    // Preparser's private field members.
    pub use_counts: *mut i32,
    pub log: PreParserLogger,
    pub preparse_data_builder: *mut PreparseDataBuilder,
    pub preparse_data_builder_buffer: vector<*mut rt::c_void, allocator<*mut rt::c_void>>,
}

impl PreParser {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::destroy(&raw mut (*this).preparse_data_builder_buffer);
        <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::destroy(
            this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
        );
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PreParseResult {
    PreParseStackOverflow,
    PreParseNotIdentifiableError,
    PreParseSuccess,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateLiteralState {
    pub _empty: u8,
}

impl PreParser {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        zone: *mut Zone,
        scanner: *mut Scanner,
        stack_limit: usize,
        ast_value_factory: *mut AstValueFactory,
        pending_error_handler: *mut PendingCompilationErrorHandler,
        runtime_call_stats: *mut RuntimeCallStats,
        v8_file_logger: *mut V8FileLogger,
        flags: UnoptimizedCompileFlags,
        parsing_on_main_thread: bool,
    ) {
        <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::construct(
            this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            zone,
            scanner,
            stack_limit,
            ast_value_factory,
            pending_error_handler,
            runtime_call_stats,
            v8_file_logger,
            flags,
            parsing_on_main_thread,
            /* compile_hints_magic_enabled= */ false,
            /* compile_hints_per_function_magic_enabled= */ false,
        );
        (*this).use_counts = std::ptr::null_mut::<i32>();
        (*this).log = PreParserLogger::new();
        (*this).preparse_data_builder = std::ptr::null_mut::<PreparseDataBuilder>();
        (*this).preparse_data_builder_buffer = vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::new();
        vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::reserve(
            &raw mut (*this).preparse_data_builder_buffer,
            16,
        );
    }

    #[inline]
    pub unsafe fn logger(this: *mut Self) -> *mut PreParserLogger { &raw mut (*this).log }

    #[inline]
    pub unsafe fn preparse_data_builder(this: *const Self) -> *mut PreparseDataBuilder { (*this).preparse_data_builder }

    #[inline]
    pub unsafe fn set_preparse_data_builder(this: *mut Self, preparse_data_builder: *mut PreparseDataBuilder) {
        (*this).preparse_data_builder = preparse_data_builder;
    }

    #[inline]
    pub unsafe fn preparse_data_builder_buffer(
        this: *mut Self,
    ) -> *mut vector<*mut rt::c_void, allocator<*mut rt::c_void>> {
        &raw mut (*this).preparse_data_builder_buffer
    }

    // These types form an algebra over syntactic categories that is just
    // rich enough to let us recognize and propagate the constructs that
    // are either being counted in the preparser data, or is important
    // to throw the correct syntax error exceptions.

    // All ParseXXX functions take as the last argument an *ok parameter
    // which is set to false if parsing failed; it is unchanged otherwise.
    // By making the 'exception handling' explicit, we are forced to check
    // for failure at the call sites.

    /// Indicates that we won't switch from the preparser to the preparser; we'll
    /// just stay where we are.
    #[inline]
    pub unsafe fn allows_lazy_parsing_without_unresolved_variables(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn parse_lazily(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn pending_error_handler(this: *mut Self) -> *mut PendingCompilationErrorHandler {
        (*this).base.pending_error_handler
    }

    #[inline(always)]
    pub unsafe fn skip_function(
        this: *mut Self,
        function_literal_id: i32,
        name: *const AstRawString,
        kind: FunctionKind,
        function_syntax_kind: FunctionSyntaxKind,
        function_scope: *mut DeclarationScope,
        num_parameters: *mut i32,
        function_length: *mut i32,
        produced_preparse_data: *mut *mut ProducedPreparseData,
    ) -> bool {
        unreachable!()
    }

    #[inline]
    pub unsafe fn initialize_object_literal(this: *mut Self, literal: PreParserExpression) -> PreParserExpression {
        literal
    }

    #[inline]
    pub unsafe fn has_checked_syntax(this: *mut Self) -> bool { false }

    #[inline(always)]
    pub unsafe fn open_template_literal(this: *mut Self, pos: i32) -> TemplateLiteralState {
        rt::zeroed!(TemplateLiteralState)
    }

    #[inline(always)]
    pub unsafe fn close_template_literal(
        this: *mut Self,
        state: *mut TemplateLiteralState,
        start: i32,
        tag: *const PreParserExpression,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline(always)]
    pub unsafe fn is_private_reference(this: *mut Self, expression: PreParserExpression) -> bool {
        expression.is_private_reference()
    }

    #[inline(always)]
    pub unsafe fn set_language_mode(this: *mut Self, scope: *mut Scope, mode: LanguageMode) {
        Scope::set_language_mode(scope, mode);
    }

    #[inline(always)]
    pub unsafe fn rewrite_switch_statement(
        this: *mut Self,
        switch_statement: PreParserStatement,
        scope: *mut Scope,
    ) -> PreParserStatement {
        PreParserStatement::default()
    }

    #[inline]
    pub unsafe fn declare_variable(
        this: *mut Self,
        name: *const AstRawString,
        kind: VariableKind,
        mode: VariableMode,
        init: InitializationFlag,
        scope: *mut Scope,
        was_added: *mut bool,
        position: i32,
    ) -> *mut Variable {
        Self::declare_variable_name(this, name, mode, scope, was_added, position, kind)
    }

    #[inline]
    pub unsafe fn declare_and_bind_variable(
        this: *mut Self,
        proxy: *const VariableProxy,
        kind: VariableKind,
        mode: VariableMode,
        scope: *mut Scope,
        was_added: *mut bool,
        initializer_position: i32,
        binding_mode: BindingMode,
    ) {
        let var = Self::declare_variable_name(
            this,
            VariableProxy::raw_name(proxy),
            mode,
            scope,
            was_added,
            (*proxy).base.base.position(),
            kind,
        );
        Variable::set_initializer_position(var, initializer_position);
        // Don't bother actually binding the proxy.
    }

    #[inline]
    pub unsafe fn declare_private_variable_name(
        this: *mut Self,
        name: *const AstRawString,
        scope: *mut ClassScope,
        mode: VariableMode,
        is_static_flag: IsStaticFlag,
        was_added: *mut bool,
    ) -> *mut Variable {
        ClassScope::declare_private_name(scope, name, mode, is_static_flag, was_added)
    }

    #[inline]
    pub unsafe fn declare_variable_name(
        this: *mut Self,
        name: *const AstRawString,
        mode: VariableMode,
        mut scope: *mut Scope,
        was_added: *mut bool,
        position: i32,
        kind: VariableKind,
    ) -> *mut Variable {
        let mut var = Scope::declare_variable_name(scope, name, mode, was_added, kind);
        if var.is_null() {
            Self::report_unidentifiable_error(this);
            if !is_lexical_variable_mode(mode) {
                scope = Scope::get_declaration_scope(scope) as *mut Scope;
            }
            var = Scope::lookup_local(scope, name);
        } else if Variable::scope(var) != scope {
            let nested_declaration = &raw mut (*AstNodeFactory::new_nested_variable_declaration(
                PreParserFactory::ast_node_factory(<ParserBase<
                    Self,
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    ParserTypesPreParser,
                >>::factory(
                    this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
                )),
                scope,
                position,
            ))
            .base
            .base;
            Declaration::set_var(nested_declaration, var);
            <ThreadedListBase<Declaration>>::add(Scope::declarations(Variable::scope(var)), nested_declaration);
        }
        var
    }

    #[inline(always)]
    pub unsafe fn report_var_redeclaration_in(this: *mut Self, name: *const AstRawString, scope: *mut Scope) {
        Self::report_unidentifiable_error(this);
    }

    #[inline(always)]
    pub unsafe fn rewrite_try_statement(
        this: *mut Self,
        try_block: PreParserStatement,
        catch_block: PreParserStatement,
        catch_range: PreParserSourceRange,
        finally_block: PreParserStatement,
        finally_range: PreParserSourceRange,
        catch_info: *const CatchInfo<Self>,
        pos: i32,
    ) -> PreParserStatement {
        PreParserStatement::default()
    }

    #[inline(always)]
    pub unsafe fn report_unexpected_token_at(this: *mut Self, location: ScannerLocation, token: TokenValue) {
        Self::report_unidentifiable_error(this);
    }

    #[inline(always)]
    pub unsafe fn parse_generator_function_body(
        this: *mut Self,
        pos: i32,
        kind: FunctionKind,
        body: *mut PreParserScopedStatementList,
    ) {
        <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_statement_list(
            this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            body,
            TokenValue::RightBrace,
        );
    }

    #[inline(always)]
    pub unsafe fn parse_async_generator_function_body(
        this: *mut Self,
        pos: i32,
        kind: FunctionKind,
        body: *mut PreParserScopedStatementList,
    ) {
        <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_statement_list(
            this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            body,
            TokenValue::RightBrace,
        );
    }

    #[inline(always)]
    pub unsafe fn declare_function_name_var(
        this: *mut Self,
        function_name: *const AstRawString,
        function_syntax_kind: FunctionSyntaxKind,
        function_scope: *mut DeclarationScope,
    ) {
        if matches!(function_syntax_kind, FunctionSyntaxKind::NamedExpression)
            && Scope::lookup_local(function_scope as *mut Scope, function_name).is_null()
        {
            DeclarationScope::declare_function_var(function_scope, function_name, std::ptr::null_mut::<Scope>());
        }
    }

    #[inline(always)]
    pub unsafe fn declare_function_name_var_pre_parser_identifier(
        this: *mut Self,
        function_name: PreParserIdentifier,
        function_syntax_kind: FunctionSyntaxKind,
        function_scope: *mut DeclarationScope,
    ) {
        Self::declare_function_name_var(this, function_name.string, function_syntax_kind, function_scope);
    }

    #[inline(always)]
    pub unsafe fn declare_function(
        this: *mut Self,
        variable_name: PreParserIdentifier,
        function: *const PreParserExpression,
        mode: VariableMode,
        kind: VariableKind,
        beg_pos: i32,
        end_pos: i32,
        names: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        let mut was_added = false;
        let var = Self::declare_variable_name(
            this,
            variable_name.string,
            mode,
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::scope(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            ),
            &raw mut was_added,
            beg_pos,
            kind,
        );
        if matches!(kind, VariableKind::SLOPPY_BLOCK_FUNCTION_VARIABLE) {
            let init: TokenValue = if <ParserBase<
                Self,
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
            >>::loop_nesting_depth(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            ) > 0
            {
                TokenValue::Assign
            } else {
                TokenValue::Init
            };
            let statement = AstNodeFactory::new_sloppy_block_function_statement(
                PreParserFactory::ast_node_factory(<ParserBase<
                    Self,
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    ParserTypesPreParser,
                >>::factory(
                    this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
                )),
                end_pos,
                var,
                init,
            );
            DeclarationScope::declare_sloppy_block_function(<ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::get_declaration_scope(this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>), statement);
        }
        PreParserStatement::default()
    }

    #[inline(always)]
    pub unsafe fn declare_class(
        this: *mut Self,
        variable_name: PreParserIdentifier,
        value: *const PreParserExpression,
        names: *mut ZoneList<*const AstRawString>,
        class_token_pos: i32,
        end_pos: i32,
    ) -> PreParserStatement {
        // Preparser shouldn't be used in contexts where we need to track the names.
        let mut was_added = false;
        Self::declare_variable_name(
            this,
            variable_name.string,
            VariableMode::Let,
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::scope(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            ),
            &raw mut was_added,
            NO_SOURCE_POSITION,
            VariableKind::NORMAL_VARIABLE,
        );
        PreParserStatement::default()
    }

    #[inline(always)]
    pub unsafe fn declare_class_variable(
        this: *mut Self,
        scope: *mut ClassScope,
        name: PreParserIdentifier,
        class_info: *mut ClassInfo<Self>,
        class_token_pos: i32,
    ) {
        // Declare a special class variable for anonymous classes with the dot
        // if we need to save it for static private method access.
        ClassScope::declare_class_variable(
            scope,
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::ast_value_factory(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            ),
            name.string,
            class_token_pos,
        );
    }

    #[inline(always)]
    pub unsafe fn declare_public_class_field(
        this: *mut Self,
        scope: *mut ClassScope,
        property: *const PreParserExpression,
        is_static: bool,
        is_computed_name: bool,
        class_info: *mut ClassInfo<Self>,
    ) {
        if is_computed_name {
            let mut was_added = false;
            Self::declare_variable_name(this, <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::class_field_variable_name(this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>, <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::ast_value_factory(this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>), (*class_info).computed_field_count), VariableMode::Const, scope as *mut Scope, &raw mut was_added, NO_SOURCE_POSITION, VariableKind::NORMAL_VARIABLE);
        }
    }

    #[inline(always)]
    pub unsafe fn declare_private_class_member(
        this: *mut Self,
        scope: *mut ClassScope,
        property_name: *const PreParserIdentifier,
        property: *const PreParserExpression,
        kind: ClassLiteralPropertyKind,
        is_static: bool,
        class_info: *mut ClassInfo<Self>,
    ) {
        let mut was_added = false;
        Self::declare_private_variable_name(
            this,
            (*property_name).string,
            scope,
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::get_variable_mode(
                this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
                kind,
            ),
            if is_static { IsStaticFlag::Static } else { IsStaticFlag::NotStatic },
            &raw mut was_added,
        );
        if !was_added {
            let loc = ScannerLocation::with_b(
                <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::position(
                    this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
                ),
                <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::end_position(
                    this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
                ),
            );
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::report_message_at::<
                AstRawString,
            >(
                this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
                loc,
                MessageTemplate::VarRedeclaration,
                (*property_name).string,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn add_synthetic_function_declaration(this: *mut Self, kind: FunctionKind, pos: i32) {
        // Creating and disposing of a FunctionState makes tracking of
        // next_function_is_likely_called match what Parser does. TODO(marja):
        // Make the lazy function + next_function_is_likely_called + default ctor
        // logic less surprising. Default ctors shouldn't affect the laziness of
        // functions.
        let function_scope =
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::new_function_scope(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
                kind,
                std::ptr::null_mut::<Zone>(),
            );
        Self::set_language_mode(this, function_scope as *mut Scope, LanguageMode::Strict);
        Scope::set_start_position(function_scope as *mut Scope, pos);
        Scope::set_end_position(function_scope as *mut Scope, pos);
        rt::object!(
            ParserBaseFunctionState<Self>,
            function_state = <ParserBaseFunctionState<Self>>::construct(
                &raw mut (*this).base.function_state,
                &raw mut (*this).base.scope,
                function_scope
            )
        );
        <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::get_next_info_id(
            this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
        );
    }

    #[inline(always)]
    pub unsafe fn rewrite_class_literal(
        this: *mut Self,
        scope: *mut ClassScope,
        name: *const PreParserIdentifier,
        class_info: *mut ClassInfo<Self>,
        pos: i32,
    ) -> PreParserExpression {
        let has_default_constructor = !(*class_info).has_seen_constructor;
        // Account for the default constructor.
        if has_default_constructor {
            let has_extends = !(*class_info).extends.is_null();
            let kind: FunctionKind = if has_extends {
                FunctionKind::DefaultDerivedConstructor
            } else {
                FunctionKind::DefaultBaseConstructor
            };
            Self::add_synthetic_function_declaration(this, kind, pos);
        }
        PreParserExpression::default()
    }

    #[inline(always)]
    pub unsafe fn declare_native(this: *mut Self, name: *const PreParserIdentifier, pos: i32) -> PreParserStatement {
        PreParserStatement::default()
    }

    /// Helper functions for recursive descent.
    #[inline(always)]
    pub unsafe fn is_eval(this: *const Self, identifier: PreParserIdentifier) -> bool { identifier.is_eval() }

    #[inline(always)]
    pub unsafe fn is_arguments(this: *const Self, identifier: PreParserIdentifier) -> bool { identifier.is_arguments() }

    #[inline(always)]
    pub unsafe fn is_eval_or_arguments(this: *const Self, identifier: PreParserIdentifier) -> bool {
        identifier.is_eval_or_arguments()
    }

    /// Returns true if the expression is of type "this.foo".
    #[inline(always)]
    pub unsafe fn is_this_property(expression: PreParserExpression) -> bool { expression.is_this_property() }

    #[inline(always)]
    pub unsafe fn is_identifier(expression: PreParserExpression) -> bool { expression.is_identifier() }

    #[inline(always)]
    pub unsafe fn as_identifier(expression: PreParserExpression) -> PreParserIdentifier { expression.as_identifier() }

    #[inline(always)]
    pub unsafe fn is_constructor(this: *const Self, identifier: PreParserIdentifier) -> bool {
        identifier.is_constructor()
    }

    #[inline(always)]
    pub unsafe fn is_boilerplate_property(property: *const PreParserExpression) -> bool {
        // PreParser doesn't count boilerplate properties.
        false
    }

    #[inline(always)]
    pub unsafe fn parsing_extension(this: *const Self) -> bool {
        // Preparsing is disabled for extensions (because the extension
        // details aren't passed to lazily compiled functions), so we
        // don't accept "native function" in the preparser and there is
        // no need to keep track of "native".
        false
    }

    #[inline(always)]
    pub unsafe fn is_native(this: *const Self, expr: *const PreParserExpression) -> bool {
        // Preparsing is disabled for extensions (because the extension
        // details aren't passed to lazily compiled functions), so we
        // don't accept "native function" in the preparser and there is
        // no need to keep track of "native".
        false
    }

    #[inline(always)]
    pub unsafe fn is_array_index(string: *const PreParserIdentifier, index: *mut u32) -> bool { false }

    #[inline(always)]
    pub unsafe fn is_string_literal(this: *const Self, mut statement: PreParserStatement) -> bool {
        PreParserStatement::is_string_literal(&raw mut statement)
    }

    #[inline(always)]
    pub unsafe fn shortcut_literal_binary_expression(
        this: *mut Self,
        x: *mut PreParserExpression,
        y: *const PreParserExpression,
        op: TokenValue,
        pos: i32,
    ) -> bool {
        false
    }

    #[inline(always)]
    pub unsafe fn collapse_nary_expression(
        this: *mut Self,
        x: *mut PreParserExpression,
        y: PreParserExpression,
        op: TokenValue,
        pos: i32,
        range: PreParserSourceRange,
    ) -> bool {
        PreParserExpression::clear_parenthesized(x);
        false
    }

    #[inline(always)]
    pub unsafe fn build_unary_expression(
        this: *mut Self,
        expression: *const PreParserExpression,
        op: TokenValue,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline(always)]
    pub unsafe fn build_initialization_block(
        this: *mut Self,
        parsing_result: *mut DeclarationParsingResult<Self>,
    ) -> PreParserStatement {
        PreParserStatement::default()
    }

    #[inline(always)]
    pub unsafe fn rewrite_for_var_in_legacy(this: *mut Self, for_info: *const ForInfo<Self>) -> PreParserBlock {
        PreParserBlock::null()
    }

    #[inline(always)]
    pub unsafe fn create_for_each_statement_tdz(
        this: *mut Self,
        init_block: PreParserBlock,
        for_info: *const ForInfo<Self>,
    ) -> PreParserBlock {
        if is_lexical_variable_mode((*for_info).parsing_result.descriptor.mode) {
            for name in rt::values(
                ZoneList::<*const AstRawString>::begin(&raw const (*for_info).bound_names),
                ZoneList::<*const AstRawString>::end(&raw const (*for_info).bound_names),
            ) {
                let mut was_added = false;
                Self::declare_variable_name(
                    this,
                    name,
                    VariableMode::Let,
                    <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::scope(
                        this as *const ParserBase<
                            Self,
                            PreParserFuncNameInferrer,
                            PreParserFactory,
                            ParserTypesPreParser,
                        >,
                    ),
                    &raw mut was_added,
                    NO_SOURCE_POSITION,
                    VariableKind::NORMAL_VARIABLE,
                );
            }
            return PreParserBlock::default();
        }
        init_block
    }

    #[inline(always)]
    pub unsafe fn desugar_let_bindings_in_for_statement(
        this: *mut Self,
        loop_: PreParserStatement,
        init: PreParserStatement,
        cond: *const PreParserExpression,
        next: PreParserStatement,
        body: PreParserStatement,
        inner_scope: *mut Scope,
        for_info: *const ForInfo<Self>,
    ) -> PreParserStatement {
        // See Parser::desugar_let_bindings_in_for_statement.
        for name in rt::values(
            ZoneList::<*const AstRawString>::begin(&raw const (*for_info).bound_names),
            ZoneList::<*const AstRawString>::end(&raw const (*for_info).bound_names),
        ) {
            let mut was_added = false;
            Self::declare_variable_name(
                this,
                name,
                VariableMode::Let,
                inner_scope,
                &raw mut was_added,
                NO_SOURCE_POSITION,
                VariableKind::NORMAL_VARIABLE,
            );
        }
        loop_
    }

    #[inline(always)]
    pub unsafe fn insert_sloppy_block_function_var_bindings(this: *mut Self, scope: *mut DeclarationScope) {
        DeclarationScope::hoist_sloppy_block_functions(scope, std::ptr::null_mut::<AstNodeFactory>());
    }

    #[inline(always)]
    pub unsafe fn new_throw_reference_error(
        this: *mut Self,
        message: MessageTemplate,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline(always)]
    pub unsafe fn pre_parser_identifier_to_ast_raw_string(
        this: *mut Self,
        x: PreParserIdentifier,
    ) -> *const AstRawString {
        x.string
    }

    #[inline(always)]
    pub unsafe fn report_unidentifiable_error(this: *mut Self) {
        PendingCompilationErrorHandler::set_unidentifiable_error(Self::pending_error_handler(this));
        Scanner::set_parser_error(
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::scanner(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            ),
        );
    }

    #[inline]
    pub unsafe fn get_raw_name_from_identifier(this: *mut Self, arg: PreParserIdentifier) -> *const AstRawString {
        arg.string
    }

    #[inline]
    pub unsafe fn as_iteration_statement(this: *mut Self, s: PreParserStatement) -> PreParserStatement { s }

    /// "null" return type creators.
    #[inline(always)]
    pub unsafe fn null_identifier() -> PreParserIdentifier { PreParserIdentifier::null() }

    #[inline(always)]
    pub unsafe fn null_expression() -> PreParserExpression { PreParserExpression::null() }

    #[inline(always)]
    pub unsafe fn failure_expression() -> PreParserExpression { PreParserExpression::failure() }

    #[inline(always)]
    pub unsafe fn null_literal_property() -> PreParserExpression { PreParserExpression::null() }

    #[inline(always)]
    pub unsafe fn null_statement() -> PreParserStatement { PreParserStatement::null() }

    #[inline(always)]
    pub unsafe fn null_block() -> PreParserBlock { PreParserBlock::null() }

    #[inline(always)]
    pub unsafe fn is_null_pre_parser_block(mut subject: PreParserBlock) -> bool {
        PreParserStatement::is_null(&raw mut subject as *mut PreParserStatement)
    }

    #[inline(always)]
    pub unsafe fn is_null_pre_parser_expression(subject: PreParserExpression) -> bool { subject.is_null() }

    #[inline(always)]
    pub unsafe fn is_null_pre_parser_identifier(subject: PreParserIdentifier) -> bool { subject.is_null() }

    #[inline(always)]
    pub unsafe fn is_null_pre_parser_statement(mut subject: PreParserStatement) -> bool {
        PreParserStatement::is_null(&raw mut subject)
    }

    #[inline(always)]
    pub unsafe fn is_iteration_statement(mut subject: PreParserStatement) -> bool {
        PreParserStatement::is_iteration_statement(&raw mut subject)
    }

    #[inline(always)]
    pub unsafe fn empty_identifier_string(this: *const Self) -> PreParserIdentifier {
        let mut result = PreParserIdentifier::default();
        result.string = AstValueFactory::empty_string(<ParserBase<
            Self,
            PreParserFuncNameInferrer,
            PreParserFactory,
            ParserTypesPreParser,
        >>::ast_value_factory(
            this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
        ));
        result
    }

    #[inline(always)]
    pub unsafe fn is_empty_identifier(this: *mut Self, subject: PreParserIdentifier) -> bool {
        AstRawString::is_empty(subject.string)
    }

    /// Producing data during the recursive descent.
    #[inline]
    pub unsafe fn get_symbol(this: *const Self) -> PreParserIdentifier { PreParserIdentifier::default() }

    #[inline(always)]
    pub unsafe fn get_number_as_symbol(this: *const Self) -> PreParserIdentifier { PreParserIdentifier::default() }

    #[inline(always)]
    pub unsafe fn get_bigint_as_symbol(this: *const Self) -> PreParserIdentifier { PreParserIdentifier::default() }

    #[inline(always)]
    pub unsafe fn this_expression(this: *mut Self) -> PreParserExpression {
        <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::use_this(
            this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
        );
        PreParserExpression::this_()
    }

    #[inline(always)]
    pub unsafe fn new_this_expression(this: *mut Self, pos: i32) -> PreParserExpression {
        <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::use_this(
            this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
        );
        PreParserExpression::this_()
    }

    #[inline(always)]
    pub unsafe fn new_super_property_reference(this: *mut Self, pos: i32) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline(always)]
    pub unsafe fn new_super_call_reference(this: *mut Self, pos: i32) -> PreParserExpression {
        Scope::new_unresolved(
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::scope(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            ),
            PreParserFactory::ast_node_factory(<ParserBase<
                Self,
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
            >>::factory(
                this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            )),
            AstValueFactory::dot_this_function_string(<ParserBase<
                Self,
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
            >>::ast_value_factory(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            )),
            pos,
            VariableKind::NORMAL_VARIABLE,
        );
        Scope::new_unresolved(
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::scope(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            ),
            PreParserFactory::ast_node_factory(<ParserBase<
                Self,
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
            >>::factory(
                this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            )),
            AstValueFactory::dot_new_target_string(<ParserBase<
                Self,
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
            >>::ast_value_factory(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            )),
            pos,
            VariableKind::NORMAL_VARIABLE,
        );
        PreParserExpression::super_call_reference()
    }

    #[inline(always)]
    pub unsafe fn new_target_expression(this: *mut Self, pos: i32) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline(always)]
    pub unsafe fn import_meta_expression(this: *mut Self, pos: i32) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline(always)]
    pub unsafe fn expression_from_literal(this: *mut Self, token: TokenValue, pos: i32) -> PreParserExpression {
        if !matches!(token, TokenValue::String) {
            return PreParserExpression::default();
        }
        PreParserExpression::string_literal()
    }

    #[inline(always)]
    pub unsafe fn expression_from_private_name(
        this: *mut Self,
        private_name_scope: *mut PrivateNameScopeIterator,
        name: *const PreParserIdentifier,
        start_position: i32,
    ) -> PreParserExpression {
        let proxy = AstNodeFactory::new_variable_proxy_ast_raw_string(
            PreParserFactory::ast_node_factory(<ParserBase<
                Self,
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
            >>::factory(
                this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            )),
            (*name).string,
            VariableKind::NORMAL_VARIABLE,
            start_position,
        );
        PrivateNameScopeIterator::add_unresolved_private_name(private_name_scope, proxy);
        PreParserExpression::from_identifier(*name)
    }

    #[inline]
    pub unsafe fn expression_from_identifier(
        this: *mut Self,
        name: *const PreParserIdentifier,
        start_position: i32,
    ) -> PreParserExpression {
        <ExpressionScope<ParserTypesPreParser>>::new_variable::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            PreParserFormalParameters,
            PreParserStatement,
        >(
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::expression_scope(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            ),
            (*name).string,
            start_position,
        );
        PreParserExpression::from_identifier(*name)
    }

    #[inline(always)]
    pub unsafe fn declare_identifier(this: *mut Self, name: PreParserIdentifier, start_position: i32) {
        <ExpressionScope<ParserTypesPreParser>>::declare(
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::expression_scope(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            ),
            name.string,
            start_position,
        );
    }

    #[inline(always)]
    pub unsafe fn declare_catch_variable_name(
        this: *mut Self,
        scope: *mut Scope,
        identifier: PreParserIdentifier,
    ) -> *mut Variable {
        Scope::declare_catch_variable_name(scope, identifier.string)
    }

    #[inline(always)]
    pub unsafe fn new_class_property_list(this: *const Self, size: i32) -> PreParserPropertyList {
        rt::zeroed!(PreParserPropertyList)
    }

    #[inline(always)]
    pub unsafe fn new_class_static_element_list(this: *const Self, size: i32) -> PreParserPropertyList {
        rt::zeroed!(PreParserPropertyList)
    }

    #[inline(always)]
    pub unsafe fn new_class_literal_property_with_accessor_info(
        this: *mut Self,
        scope: *mut ClassScope,
        class_info: *mut ClassInfo<Self>,
        name: *const PreParserIdentifier,
        key: *const PreParserExpression,
        value: *const PreParserExpression,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
        pos: i32,
    ) -> PreParserExpression {
        // Declare the accessor storage name variable and generated getter and
        // setter.
        let mut was_added = false;
        Self::declare_variable_name(this, <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::auto_accessor_variable_name(this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>, <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::ast_value_factory(this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>), {
            let v = (*class_info).autoaccessor_count;
            (*class_info).autoaccessor_count = v.wrapping_add(1);
            v
        }), VariableMode::Const, scope as *mut Scope, &raw mut was_added, NO_SOURCE_POSITION, VariableKind::NORMAL_VARIABLE);
        let mut kind: FunctionKind =
            if is_static { FunctionKind::StaticGetterFunction } else { FunctionKind::GetterFunction };
        Self::add_synthetic_function_declaration(this, kind, pos.wrapping_add(1));
        kind = if is_static { FunctionKind::StaticSetterFunction } else { FunctionKind::SetterFunction };
        Self::add_synthetic_function_declaration(this, kind, pos.wrapping_add(2));
        PreParserFactory::new_class_literal_property(
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::factory(
                this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            ),
            key,
            value,
            ClassLiteralPropertyKind::AUTO_ACCESSOR,
            is_static,
            is_computed_name,
            is_private,
        )
    }

    #[inline(always)]
    pub unsafe fn new_v8_intrinsic(
        this: *mut Self,
        name: *const PreParserIdentifier,
        arguments: *const PreParserExpressionList,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline(always)]
    pub unsafe fn new_throw_statement(
        this: *mut Self,
        exception: *const PreParserExpression,
        pos: i32,
    ) -> PreParserStatement {
        PreParserStatement::jump()
    }

    #[inline(always)]
    pub unsafe fn add_formal_parameter(
        this: *mut Self,
        parameters: *mut PreParserFormalParameters,
        pattern: *const PreParserExpression,
        initializer: *const PreParserExpression,
        initializer_end_position: i32,
        is_rest: bool,
    ) {
        let scope = (*parameters).scope;
        DeclarationScope::record_parameter(scope, is_rest);
        FormalParametersBase::update_arity_and_function_length(
            parameters as *mut FormalParametersBase,
            !(*initializer).is_null(),
            is_rest,
        );
    }

    #[inline(always)]
    pub unsafe fn reindex_computed_member_name(
        this: *mut Self,
        expression: *const PreParserExpression,
        scope: *const AllowReindexScope,
    ) {
    }

    #[inline(always)]
    pub unsafe fn declare_formal_parameters(this: *mut Self, parameters: *const PreParserFormalParameters) {
        if !(*parameters).is_simple {
            DeclarationScope::set_has_non_simple_parameters((*parameters).scope);
        }
    }

    #[inline(always)]
    pub unsafe fn expression_list_to_expression(
        this: *mut Self,
        args: *const PreParserExpressionList,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline(always)]
    pub unsafe fn count_usage(this: *mut Self, feature: UseCounterFeature) {
        if !(*this).use_counts.is_null() {
            let p = (*this).use_counts.offset(feature as isize);
            *p = (*p).wrapping_add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn parsing_dynamic_function_declaration(this: *const Self) -> bool { false }

    #[inline(always)]
    pub unsafe fn get_embedder_compile_hint(
        this: *mut Self,
        current_compile_hint: EagerCompileHint,
        position: i32,
    ) -> EagerCompileHint {
        current_compile_hint
    }
}

impl rt::Destroy for PreParser {
    #[inline(always)]
    unsafe fn destroy(this: *mut PreParser) { PreParser::destroy(this) }
}

rt::forward!(PreParser as HasCheckedSyntax: has_checked_syntax(this: *mut Self) -> bool = Self::has_checked_syntax);
rt::forward!(PreParser as SetLanguageMode: set_language_mode(this: *mut Self, scope: *mut Scope, mode: LanguageMode) = Self::set_language_mode);
rt::forward!(PreParser as IsEval<PreParserIdentifier>: is_eval(this: *const Self, identifier: PreParserIdentifier) -> bool = Self::is_eval);
rt::forward!(PreParser as IsArguments<PreParserIdentifier>: is_arguments(this: *const Self, identifier: PreParserIdentifier) -> bool = Self::is_arguments);
rt::forward!(PreParser as IsEvalOrArguments<PreParserIdentifier>: is_eval_or_arguments(this: *const Self, identifier: PreParserIdentifier) -> bool = Self::is_eval_or_arguments);
rt::forward!(PreParser as IsIdentifier<PreParserExpression>: is_identifier(expression: PreParserExpression) -> bool = Self::is_identifier);
rt::forward!(PreParser as AsIdentifier<PreParserExpression, PreParserIdentifier>: as_identifier(expression: PreParserExpression) -> PreParserIdentifier = Self::as_identifier);
rt::forward!(PreParser as BuildInitializationBlock<PreParserExpression, PreParserStatement>: build_initialization_block(this: *mut Self, parsing_result: *mut DeclarationParsingResult<PreParser>) -> PreParserStatement = Self::build_initialization_block);
rt::forward!(PreParser as IsNull<PreParserIdentifier>: is_null(subject: PreParserIdentifier) -> bool = Self::is_null_pre_parser_identifier);
rt::forward!(PreParser as EmptyIdentifierString<PreParserIdentifier>: empty_identifier_string(this: *const Self) -> PreParserIdentifier = Self::empty_identifier_string);
rt::forward!(PreParser as GetSymbol<PreParserIdentifier>: get_symbol(this: *const Self) -> PreParserIdentifier = Self::get_symbol);
rt::forward!(PreParser as CountUsage: count_usage(this: *mut Self, feature: UseCounterFeature) = Self::count_usage);

pub unsafe fn get_identifier_helper(
    scanner: *mut Scanner,
    string: *const AstRawString,
    avf: *mut AstValueFactory,
) -> PreParserIdentifier {
    // These symbols require slightly different treatement:
    // - regular keywords (async, etc.; treated in 1st switch.)
    // - 'contextual' keywords (and may contain escaped; treated in 2nd switch.)
    // - 'contextual' keywords, but may not be escaped (3rd switch).
    match Scanner::current_token(scanner) {
        TokenValue::Async => return PreParserIdentifier::async_(),
        TokenValue::PrivateName => return PreParserIdentifier::private_name(),
        _ => {}
    }
    if string == AstValueFactory::constructor_string(avf) {
        return PreParserIdentifier::constructor();
    }
    if string == AstValueFactory::eval_string(avf) {
        return PreParserIdentifier::eval();
    }
    if string == AstValueFactory::arguments_string(avf) {
        return PreParserIdentifier::arguments();
    }
    PreParserIdentifier::default()
}

impl PreParser {
    pub unsafe fn get_identifier(this: *const Self) -> PreParserIdentifier {
        let result = Scanner::current_symbol(
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::scanner(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            ),
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::ast_value_factory(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            ),
        );
        let mut symbol = get_identifier_helper(
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::scanner(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            ),
            result,
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::ast_value_factory(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            ),
        );
        symbol.string = result;
        symbol
    }
}

rt::forward!(PreParser as GetIdentifier<PreParserIdentifier>: get_identifier(this: *const Self) -> PreParserIdentifier = Self::get_identifier);

impl PreParser {
    pub unsafe fn pre_parse_program(this: *mut Self) -> PreParseResult {
        let mut scope =
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::new_script_scope(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
                REPLMode::No,
            );
        // ModuleDeclarationInstantiation for Source Text Module Records creates a
        // new Module Environment Record whose outer lexical environment record is
        // the global scope.
        if (*<ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::flags(
            this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
        ))
        .is_module()
        {
            scope =
                <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::new_module_scope(
                    this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
                    scope,
                ) as *mut DeclarationScope;
        }
        rt::object!(
            ParserBaseFunctionState<Self>,
            top_scope = <ParserBaseFunctionState<Self>>::construct(
                &raw mut (*this).base.function_state,
                &raw mut (*this).base.scope,
                scope
            )
        );
        (*this).base.original_scope = (*this).base.scope;
        let start_position =
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::peek_position(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            );
        let mut body = PreParserScopedStatementList::new(<ParserBase<
            Self,
            PreParserFuncNameInferrer,
            PreParserFactory,
            ParserTypesPreParser,
        >>::pointer_buffer(
            this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
        ));
        <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_statement_list(
            this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            &raw mut body,
            TokenValue::Eos,
        );
        <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::check_conflicting_var_declarations(this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>, scope);
        (*this).base.original_scope = std::ptr::null_mut::<Scope>();
        if <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::stack_overflow(
            this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
        ) {
            return PreParseResult::PreParseStackOverflow;
        }
        if is_strict(
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::language_mode(
                this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            ),
        ) {
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::check_strict_octal_literal(this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>, start_position, (*Scanner::location(<ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::scanner(this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>))).end_pos);
        }
        PreParseResult::PreParseSuccess
    }
}

impl PreParserFormalParameters {
    pub unsafe fn validate_duplicate(this: *const Self, preparser: *mut PreParser) {
        if (*this).has_duplicate {
            PreParser::report_unidentifiable_error(preparser);
        }
    }
}

rt::forward!(PreParserFormalParameters as ValidateDuplicate<PreParser>: validate_duplicate(this: *const Self, preparser: *mut PreParser) = Self::validate_duplicate);

impl PreParserFormalParameters {
    pub unsafe fn validate_strict_mode(this: *const Self, preparser: *mut PreParser) {
        if (*this).strict_parameter_error {
            PreParser::report_unidentifiable_error(preparser);
        }
    }
}

rt::forward!(PreParserFormalParameters as ValidateStrictMode<PreParser>: validate_strict_mode(this: *const Self, preparser: *mut PreParser) = Self::validate_strict_mode);

impl PreParser {
    /// Parses a single function literal, from the opening parentheses before
    /// parameters to the closing brace after the body.
    /// Returns a FunctionEntry describing the body of the function in enough
    /// detail that it can be lazily compiled.
    /// The scanner is expected to have matched the "function" or "function*"
    /// keyword and parameters, and have consumed the initial '{'.
    /// At return, unless an error occurred, the scanner is positioned before the
    /// the final '}'.
    pub unsafe fn pre_parse_function(
        this: *mut Self,
        function_literal_id: i32,
        function_name: *const AstRawString,
        kind: FunctionKind,
        function_syntax_kind: FunctionSyntaxKind,
        function_scope: *mut DeclarationScope,
        use_counts: *mut i32,
        produced_preparse_data: *mut *mut ProducedPreparseData,
    ) -> PreParseResult {
        (*this).use_counts = use_counts;
        let mut formals = PreParserFormalParameters::new(function_scope);
        <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::reset_info_id(
            this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            function_literal_id,
        );
        // The caller passes the function_scope which is not yet inserted into the
        // scope stack. All scopes above the function_scope are ignored by the
        // PreParser.
        rt::object!(
            ParserBaseFunctionState<Self>,
            function_state = <ParserBaseFunctionState<Self>>::construct(
                &raw mut (*this).base.function_state,
                &raw mut (*this).base.scope,
                function_scope
            )
        );
        // Start collecting data for a new function which might contain skippable
        // functions.
        rt::scoped!(DataGatheringScope, preparse_data_builder_scope = DataGatheringScope::new(this));
        if is_arrow_function(kind) {
            formals.is_simple = DeclarationScope::has_simple_parameters(function_scope);
        } else {
            DataGatheringScope::start(&raw mut preparse_data_builder_scope, function_scope);
            // Parse non-arrow function parameters. For arrow functions, the parameters
            // have already been parsed.
            rt::object!(
                ParameterDeclarationParsingScope<ParserTypesPreParser>,
                formals_scope = <ParameterDeclarationParsingScope<ParserTypesPreParser>>::construct::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    PreParserFormalParameters,
                    PreParserStatement,
                >(this)
            );
            // We return PreParseSuccess in failure cases too - errors are retrieved
            // separately by Parser::SkipLazyFunctionBody.
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_formal_parameter_list(this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>, &raw mut formals);
            if <ParameterDeclarationParsingScope<ParserTypesPreParser>>::has_duplicate(formals_scope) {
                PreParserFormalParameters::set_has_duplicate(&raw mut formals);
            }
            if !formals.is_simple {
                Self::build_parameter_initialization_block(this, &raw const formals);
            }
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::expect(
                this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
                TokenValue::RightParen,
            );
            let formals_end_position = (*Scanner::location(<ParserBase<
                Self,
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
            >>::scanner(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            )))
            .end_pos;
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::check_arity_restrictions(this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>, formals.arity, kind, formals.has_rest, Scope::start_position(function_scope as *const Scope), formals_end_position);
        }
        <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::expect(
            this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            TokenValue::LeftBrace,
        );
        let mut inner_scope = function_scope;
        if !formals.is_simple {
            inner_scope = <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::new_varblock_scope(this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>);
            Scope::set_start_position(
                inner_scope as *mut Scope,
                <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::position(
                    this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
                ),
            );
        }
        {
            let _block_state =
                rt::scoped(ParserBaseBlockState::<Self>::new(&raw mut (*this).base.scope, inner_scope as *mut Scope));
            Self::parse_statement_list_and_log_function(this, function_literal_id, &raw mut formals);
        }
        let mut allow_duplicate_parameters = false;
        <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::check_conflicting_var_declarations(this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>, inner_scope);
        if formals.is_simple {
            if !<ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::has_error(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            ) && is_sloppy(Scope::language_mode(function_scope as *const Scope))
            {
                DeclarationScope::hoist_sloppy_block_functions(function_scope, std::ptr::null_mut::<AstNodeFactory>());
            }
            allow_duplicate_parameters =
                is_sloppy(Scope::language_mode(function_scope as *const Scope)) && !is_concise_method(kind);
        } else {
            Self::set_language_mode(
                this,
                function_scope as *mut Scope,
                Scope::language_mode(inner_scope as *const Scope),
            );
            if !<ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::has_error(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            ) {
                if is_sloppy(Scope::language_mode(inner_scope as *const Scope)) {
                    DeclarationScope::hoist_sloppy_block_functions(inner_scope, std::ptr::null_mut::<AstNodeFactory>());
                }
                Scope::set_end_position(
                    inner_scope as *mut Scope,
                    (*Scanner::peek_location(<ParserBase<
                        Self,
                        PreParserFuncNameInferrer,
                        PreParserFactory,
                        ParserTypesPreParser,
                    >>::scanner(
                        this as *const ParserBase<
                            Self,
                            PreParserFuncNameInferrer,
                            PreParserFactory,
                            ParserTypesPreParser,
                        >,
                    )))
                    .end_pos,
                );
                if !Scope::finalize_block_scope(inner_scope as *mut Scope).is_null() {
                    let conflict = Scope::find_variable_declared_in(
                        inner_scope as *mut Scope,
                        function_scope as *mut Scope,
                        VariableMode::LAST_LEXICAL_VARIABLE_MODE,
                    );
                    if !conflict.is_null() {
                        Self::report_var_redeclaration_in(this, conflict, inner_scope as *mut Scope);
                    }
                }
            }
        }
        (*this).use_counts = std::ptr::null_mut::<i32>();
        if <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::stack_overflow(
            this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
        ) {
            return PreParseResult::PreParseStackOverflow;
        }
        if !is_arrow_function(kind) {
            // Validate parameter names. We can do this only after parsing the
            // function, since the function can declare itself strict.
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::validate_formal_parameters(this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>, <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::language_mode(this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>), &raw const formals, allow_duplicate_parameters);
        }
        if PendingCompilationErrorHandler::has_error_unidentifiable_by_preparser(Self::pending_error_handler(this)) {
            return PreParseResult::PreParseNotIdentifiableError;
        } else if !<ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::has_error(
            this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
        ) {
            if !is_arrow_function(kind) {
                // Declare arguments after parsing the function since lexical
                // 'arguments' masks the arguments object. Declare arguments before
                // declaring the function var since the arguments object masks 'function
                // arguments'.
                DeclarationScope::declare_arguments(function_scope, <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::ast_value_factory(this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>));
                Self::declare_function_name_var(this, function_name, function_syntax_kind, function_scope);
                if PreparseDataBuilder::has_data((*this).preparse_data_builder) {
                    *produced_preparse_data = ProducedPreparseData::for_((*this).preparse_data_builder, <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::main_zone(this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>));
                }
            }
            if PendingCompilationErrorHandler::has_error_unidentifiable_by_preparser(Self::pending_error_handler(this))
            {
                return PreParseResult::PreParseNotIdentifiableError;
            }
        }
        if is_strict(Scope::language_mode(function_scope as *const Scope)) {
            let end_pos = (*Scanner::location(<ParserBase<
                Self,
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
            >>::scanner(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            )))
            .end_pos;
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::check_strict_octal_literal(this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>, Scope::start_position(function_scope as *const Scope), end_pos);
        }
        PreParseResult::PreParseSuccess
    }

    // Preparsing checks a JavaScript program and emits preparse-data that helps
    // a later parsing to be faster.
    // See preparser-data.h for the data.

    // The PreParser checks that the syntax follows the grammar for JavaScript,
    // and collects some information about the program along the way.
    // The grammar check is only performed in order to understand the program
    // sufficiently to deduce some information about it, that can be used
    // to speed up later parsing. Finding errors is not the goal of pre-parsing,
    // rather it is to speed up properly written and correct programs.
    // That means that contextual checks (like a label being declared where
    // it is used) are generally omitted.

    pub unsafe fn parse_function_literal(
        this: *mut Self,
        function_name: PreParserIdentifier,
        function_name_location: ScannerLocation,
        function_name_validity: FunctionNameValidity,
        kind: FunctionKind,
        function_token_pos: i32,
        function_syntax_kind: FunctionSyntaxKind,
        mut language_mode: LanguageMode,
        arguments_for_wrapped_function: *mut ZoneList<*const AstRawString>,
    ) -> PreParserExpression {
        let _function_parsing_scope = rt::scoped(FunctionParsingScope::<Self, ParserTypesPreParser>::new::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            PreParserFormalParameters,
            PreParserStatement,
        >(this));
        // Wrapped functions are not parsed in the preparser.
        let mut timer = ElapsedTimer::new();
        if V8_FLAGS.log_function_events.to_bool() {
            ElapsedTimer::start(&raw mut timer);
        }
        let function_scope =
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::new_function_scope(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
                kind,
                std::ptr::null_mut::<Zone>(),
            );
        Scope::set_language_mode(function_scope as *mut Scope, language_mode);
        if matches!(function_syntax_kind, FunctionSyntaxKind::Declaration) {
            Scope::set_is_hoisted_in_context(function_scope as *mut Scope, true);
        }
        let function_literal_id =
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::get_next_info_id(
                this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            );
        // Start collecting data for a new function which might contain skippable
        // functions.
        let skippable_function: bool;
        {
            rt::scoped!(DataGatheringScope, preparse_data_builder_scope = DataGatheringScope::new(this));
            skippable_function =
                !<ParserBaseFunctionState<Self>>::next_function_is_likely_called((*this).base.function_state)
                    && !(*this).preparse_data_builder.is_null();
            if skippable_function {
                DataGatheringScope::start(&raw mut preparse_data_builder_scope, function_scope);
            }
            rt::object!(
                ParserBaseFunctionState<Self>,
                function_state = <ParserBaseFunctionState<Self>>::construct(
                    &raw mut (*this).base.function_state,
                    &raw mut (*this).base.scope,
                    function_scope
                )
            );
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::expect(
                this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
                TokenValue::LeftParen,
            );
            let start_position =
                <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::position(
                    this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
                );
            Scope::set_start_position(function_scope as *mut Scope, start_position);
            let mut formals = PreParserFormalParameters::new(function_scope);
            {
                rt::object!(
                    ParameterDeclarationParsingScope<ParserTypesPreParser>,
                    formals_scope = <ParameterDeclarationParsingScope<ParserTypesPreParser>>::construct::<
                        PreParserFuncNameInferrer,
                        PreParserFactory,
                        PreParserFormalParameters,
                        PreParserStatement,
                    >(this)
                );
                <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_formal_parameter_list(this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>, &raw mut formals);
                if <ParameterDeclarationParsingScope<ParserTypesPreParser>>::has_duplicate(formals_scope) {
                    PreParserFormalParameters::set_has_duplicate(&raw mut formals);
                }
            }
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::expect(
                this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
                TokenValue::RightParen,
            );
            let formals_end_position = (*Scanner::location(<ParserBase<
                Self,
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
            >>::scanner(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            )))
            .end_pos;
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::check_arity_restrictions(this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>, formals.arity, kind, formals.has_rest, start_position, formals_end_position);
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::expect(
                this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
                TokenValue::LeftBrace,
            );
            // Parse function body.
            let mut body = PreParserScopedStatementList::new(<ParserBase<
                Self,
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
            >>::pointer_buffer(
                this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            ));
            let pos: i32 = if function_token_pos == NO_SOURCE_POSITION {
                <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::peek_position(
                    this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
                )
            } else {
                function_token_pos
            };
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_function_body(
                this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
                &raw mut body,
                function_name,
                pos,
                &raw const formals,
                kind,
                function_syntax_kind,
                FunctionBodyType::Block,
            );
            // Parsing the body may change the language mode in our scope.
            language_mode = Scope::language_mode(function_scope as *const Scope);
            // Validate name and parameter names. We can do this only after parsing the
            // function, since the function can declare itself strict.
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::check_function_name::<
                PreParserIdentifier,
            >(
                this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
                language_mode,
                function_name,
                function_name_validity,
                &raw const function_name_location,
            );
            if is_strict(language_mode) {
                <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::check_strict_octal_literal(this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>, start_position, <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::end_position(this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>));
            }
            if skippable_function {
                DataGatheringScope::set_skippable_function(&raw mut preparse_data_builder_scope, function_scope, formals.function_length, <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::get_last_info_id(this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>).wrapping_sub(function_literal_id));
            }
        }
        if V8_FLAGS.log_function_events.to_bool() {
            let ms = TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            let event_name: *const i8 = c"preparse-resolution".as_ptr();
            // We might not always get a function name here. However, it can be easily
            // reconstructed from the script id and the byte range in the log processor.
            let mut name: *const i8 = rt::EMPTY.as_ptr();
            let mut name_byte_length: usize = 0;
            let mut is_one_byte = true;
            let string = function_name.string;
            if !string.is_null() {
                name = AstRawString::raw_data(string) as *const i8;
                name_byte_length = AstRawString::byte_length(string) as usize;
                is_one_byte = AstRawString::is_one_byte(string);
            }
            V8FileLogger::function_event_str(
                (*this).base.v8_file_logger,
                event_name,
                (*<ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::flags(
                    this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
                ))
                .script_id(),
                ms,
                Scope::start_position(function_scope as *const Scope),
                Scope::end_position(function_scope as *const Scope),
                name,
                name_byte_length,
                is_one_byte,
            );
        }
        PreParserExpression::default()
    }

    pub unsafe fn parse_statement_list_and_log_function(
        this: *mut Self,
        function_literal_id: i32,
        formals: *mut PreParserFormalParameters,
    ) {
        let mut body = PreParserScopedStatementList::new(<ParserBase<
            Self,
            PreParserFuncNameInferrer,
            PreParserFactory,
            ParserTypesPreParser,
        >>::pointer_buffer(
            this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
        ));
        <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_statement_list(
            this as *mut ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            &raw mut body,
            TokenValue::RightBrace,
        );
        // Position right after terminal '}'.
        let body_end = (*Scanner::peek_location(<ParserBase<
            Self,
            PreParserFuncNameInferrer,
            PreParserFactory,
            ParserTypesPreParser,
        >>::scanner(
            this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
        )))
        .end_pos;
        PreParserLogger::log_function(
            &raw mut (*this).log,
            body_end,
            FormalParametersBase::num_parameters(formals as *const FormalParametersBase),
            (*formals).function_length,
            <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::get_last_info_id(
                this as *const ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
            )
            .wrapping_sub(function_literal_id),
        );
    }

    pub unsafe fn build_parameter_initialization_block(
        this: *mut Self,
        parameters: *const PreParserFormalParameters,
    ) -> PreParserBlock {
        PreParserBlock::default()
    }

    pub unsafe fn identifier_equals(
        this: *mut Self,
        identifier: *const PreParserIdentifier,
        other: *const AstRawString,
    ) -> bool {
        (*identifier).string == other
    }
}

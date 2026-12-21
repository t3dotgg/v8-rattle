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
    AstNodeFactory, BindingMode, ClassLiteralPropertyKind, EagerCompileHint, IteratorType, ObjectLiteralPropertyKind,
    OnAbruptResume, ParameterFlag, VariableProxy, VisitMode,
};
use crate::src::ast::ast_function_literal_id_reindexer::AllowReindexScope;
use crate::src::ast::ast_value_factory::{AstRawString, AstValueFactory};
use crate::src::ast::scopes::{
    ClassScope, DeclarationScope, FreeVariables, FreeVariablesReference, PrivateNameScopeIterator, Scope,
};
use crate::src::ast::variables::Variable;
use crate::src::base::bit_field::{BIT_FIELD_SHIFT_3, BitField};
use crate::src::base::bounds::is_in_range_pre_parser_identifier_type;
use crate::src::base::logging::unreachable;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::vector::vector_of_vector_2;
use crate::src::common::globals::{
    InitializationFlag, IsStaticFlag, LanguageMode, NO_SOURCE_POSITION, REPLMode, ScopeType, VariableKind,
    VariableMode, is_lexical_variable_mode, is_sloppy, is_strict,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::function_kind;
use crate::src::objects::function_kind::{FunctionKind, is_arrow_function, is_concise_method};
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::parsing::expression_scope::{
    ExpressionParsingScope, ExpressionScopeScopeType, ParameterDeclarationParsingScope,
};
use crate::src::parsing::parallel_preparser::{FunctionScout, ParallelPreparser, PreparsedFunction, PreparsedFunctionStart};
use crate::src::parsing::parse_info::UnoptimizedCompileFlags;
use crate::src::parsing::parser_base::{
    CatchInfo, ClassInfo, DeclarationParsingResult, ForInfo, FormalParametersBase, FunctionBodyType,
    FunctionNameValidity, FunctionParsingScope, ParserBase, ParserBaseBlockState, ParserBaseFunctionState,
};
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::src::parsing::preparse_data::{DataGatheringScope, PreparseDataBuilder, ProducedPreparseData};
use crate::src::parsing::preparser_logger::PreParserLogger;
use crate::src::parsing::scanner::{Scanner, ScannerLocation};
use crate::src::parsing::token::TokenValue;
use crate::src::zone::zone::{Zone, ZoneSnapshot};
use crate::src::zone::zone_list::ZoneList;
use rt::{Place as _, Ptr, Text as _};
#[cfg(feature = "dchecks")]
use crate::{src::common::globals::is_private_method_or_accessor_variable_mode};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserIdentifier {
    pub string: Ptr<AstRawString>,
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
    pub unsafe fn new() -> Self { Self { string: Ptr::null(), type_: PreParserIdentifierType::UnknownIdentifier } }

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
    pub unsafe fn with_type(type_: PreParserIdentifierType) -> Self { Self { string: Ptr::null(), type_ } }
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
    // DCHECK(is_identifier());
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
    pub unsafe fn mark_parenthesized(&self) {
        self.m().code = <BitField<bool, 3, 1>>::update::<{ <BitField<bool, 3, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_3 }>(
            self.code, true,
        );
    }

    #[inline]
    pub unsafe fn clear_parenthesized(&self) {
        self.m().code = <BitField<bool, 3, 1>>::update::<{ <BitField<bool, 3, 1>>::MASK_BOOL }, 0, { BIT_FIELD_SHIFT_3 }>(
            self.code, false,
        );
    }

    #[inline]
    pub unsafe fn as_call(&self) -> Ptr<Self> { self.p() }

    /// Dummy implementation for making expression->somefunc() work in both Parser
    /// and PreParser.
    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<Self> { self.p() }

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
    pub unsafe fn new(buffer: Ptr<vector<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>>) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn add(&self, element: Ptr<PreParserStatement>) {}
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
    pub unsafe fn new(buffer: Ptr<vector<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>>) -> Self { Self { length: 0 } }

    #[inline]
    pub unsafe fn length(self) -> i32 { self.length }

    #[inline]
    pub unsafe fn add(&self, expression: Ptr<PreParserExpression>) { self.m().length = self.length.wrapping_add(1); }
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
    pub unsafe fn is_string_literal(&self) -> bool {
        matches!(self.code, PreParserStatementType::StringLiteralExpressionStatement)
    }

    #[inline]
    pub unsafe fn is_jump_statement(&self) -> bool { matches!(self.code, PreParserStatementType::JumpStatement) }

    #[inline]
    pub unsafe fn is_null(&self) -> bool { matches!(self.code, PreParserStatementType::NullStatement) }

    #[inline]
    pub unsafe fn is_iteration_statement(&self) -> bool {
        matches!(self.code, PreParserStatementType::IterationStatement)
    }

    #[inline]
    // DCHECK(!is_null());
    pub unsafe fn is_empty_statement(&self) -> bool { false }

    /// Dummy implementation for making statement->somefunc() work in both Parser
    /// and PreParser.
    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<Self> { self.p() }

    #[inline]
    pub unsafe fn new(code: PreParserStatementType) -> Self { Self { code } }
}

/// A PreParserBlock extends statement with a place to store the scope.
/// The scope is dropped as the block is returned as a statement.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserBlock {
    pub base: PreParserStatement,
    pub scope: Ptr<Scope>,
}

rt::derives!(PreParserBlock, base: PreParserStatement);

impl PreParserBlock {
    #[inline]
    pub unsafe fn set_scope(&self, scope: Ptr<Scope>) { self.m().scope = scope; }

    #[inline]
    pub unsafe fn scope(self) -> Ptr<Scope> { self.scope }

    #[inline]
    pub unsafe fn default() -> Self { Self::new(PreParserStatementType::UnknownStatement) }

    #[inline]
    pub unsafe fn null() -> Self { Self::new(PreParserStatementType::NullStatement) }

    /// Dummy implementation for making block->somefunc() work in both Parser and
    /// PreParser.
    #[inline]
    pub unsafe fn arrow(&self) -> Ptr<Self> { self.p() }

    #[inline]
    pub unsafe fn new(type_: PreParserStatementType) -> Self {
        Self { base: PreParserStatement::new(type_), scope: Ptr::null() }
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
    pub unsafe fn new(ast_value_factory: Ptr<AstValueFactory>, zone: Ptr<Zone>) -> Self {
        Self { ast_node_factory: AstNodeFactory::new(ast_value_factory, zone) }
    }

    #[inline]
    pub unsafe fn ast_node_factory(&self) -> Ptr<AstNodeFactory> { self.ast_node_factory.p() }

    #[inline]
    pub unsafe fn new_string_literal(&self, identifier: Ptr<PreParserIdentifier>, pos: i32) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_number_literal(&self, number: f64, pos: i32) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_undefined_literal(&self, pos: i32) -> PreParserExpression { PreParserExpression::default() }

    #[inline]
    pub unsafe fn new_the_hole_literal(&self) -> PreParserExpression { PreParserExpression::default() }

    #[inline]
    pub unsafe fn new_regexp_literal(
        &self,
        js_pattern: Ptr<AstRawString>,
        js_flags: i32,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_array_literal(
        &self,
        values: Ptr<PreParserExpressionList>,
        first_spread_index: i32,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::array_literal()
    }

    #[inline]
    pub unsafe fn new_class_literal_property(
        &self,
        key: Ptr<PreParserExpression>,
        value: Ptr<PreParserExpression>,
        kind: ClassLiteralPropertyKind,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_object_literal_property_object_literal_property_kind(
        &self,
        key: Ptr<PreParserExpression>,
        value: Ptr<PreParserExpression>,
        kind: ObjectLiteralPropertyKind,
        is_computed_name: bool,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_object_literal_property(
        &self,
        key: Ptr<PreParserExpression>,
        value: Ptr<PreParserExpression>,
        is_computed_name: bool,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_object_literal(
        &self,
        properties: Ptr<PreParserExpressionList>,
        boilerplate_properties: i32,
        pos: i32,
        has_rest_property: bool,
    ) -> PreParserExpression {
        PreParserExpression::object_literal()
    }

    #[inline]
    pub unsafe fn new_optional_chain(&self, expr: PreParserExpression) -> PreParserExpression {
        // Needed to track `delete a?.#b` early errors
        if expr.is_private_reference() {
            return PreParserExpression::optional_chain_private_reference();
        }
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_property(
        &self,
        obj: Ptr<PreParserExpression>,
        key: PreParserExpression,
        pos: i32,
    ) -> PreParserExpression {
        if key.is_identifier() && key.as_identifier().is_private_name() {
            if obj.is_this() {
                return PreParserExpression::this_private_reference();
            }
            return PreParserExpression::private_reference();
        }
        if obj.is_this() {
            return PreParserExpression::this_property();
        }
        PreParserExpression::property()
    }

    #[inline]
    pub unsafe fn new_unary_operation(
        &self,
        op: TokenValue,
        expression: Ptr<PreParserExpression>,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_binary_operation(
        &self,
        op: TokenValue,
        left: Ptr<PreParserExpression>,
        right: Ptr<PreParserExpression>,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_compare_operation(
        &self,
        op: TokenValue,
        left: Ptr<PreParserExpression>,
        right: Ptr<PreParserExpression>,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_assignment(
        &self,
        op: TokenValue,
        left: Ptr<PreParserExpression>,
        right: Ptr<PreParserExpression>,
        pos: i32,
    ) -> PreParserExpression {
        // Identifiers need to be tracked since this might be a parameter with a
        // default value inside an arrow function parameter list.
        PreParserExpression::assignment()
    }

    #[inline]
    pub unsafe fn new_yield(
        &self,
        expression: Ptr<PreParserExpression>,
        pos: i32,
        on_abrupt_resume: OnAbruptResume,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_await(&self, expression: Ptr<PreParserExpression>, pos: i32) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_yield_star(&self, iterable: Ptr<PreParserExpression>, pos: i32) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_conditional_chain(&self, initial_size: usize, pos: i32) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_conditional(
        &self,
        condition: Ptr<PreParserExpression>,
        then_expression: Ptr<PreParserExpression>,
        else_expression: Ptr<PreParserExpression>,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_count_operation(
        &self,
        op: TokenValue,
        is_prefix: bool,
        expression: Ptr<PreParserExpression>,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_call(
        &self,
        expression: PreParserExpression,
        arguments: Ptr<PreParserExpressionList>,
        pos: i32,
        has_spread: bool,
        eval_scope_info_index: i32,
    ) -> PreParserExpression {
        if eval_scope_info_index > 0 {
            rt::dcheck!(expression.is_identifier() && expression.as_identifier().is_eval());
            // DCHECK(!optional_chain);
            return PreParserExpression::call_eval();
        }
        PreParserExpression::call()
    }

    #[inline]
    pub unsafe fn new_call_new(
        &self,
        expression: Ptr<PreParserExpression>,
        arguments: Ptr<PreParserExpressionList>,
        pos: i32,
        has_spread: bool,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_return_statement(&self, expression: Ptr<PreParserExpression>, pos: i32) -> PreParserStatement {
        PreParserStatement::jump()
    }

    #[inline]
    pub unsafe fn new_async_return_statement(
        &self,
        expression: Ptr<PreParserExpression>,
        pos: i32,
    ) -> PreParserStatement {
        PreParserStatement::jump()
    }

    #[inline]
    // DCHECK_NULL(produced_preparse_data);
    pub unsafe fn new_function_literal(
        &self,
        name: Ptr<PreParserIdentifier>,
        scope: Ptr<Scope>,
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
        &self,
        expression: Ptr<PreParserExpression>,
        pos: i32,
        expr_pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline]
    pub unsafe fn new_empty_parentheses(&self, pos: i32) -> PreParserExpression {
        let result = PreParserExpression::default();
        result.mark_parenthesized();
        result
    }

    #[inline]
    pub unsafe fn empty_statement(&self) -> PreParserStatement { PreParserStatement::default() }

    #[inline]
    pub unsafe fn new_block(&self, capacity: i32, ignore_completion_value: bool) -> PreParserBlock {
        PreParserBlock::default()
    }

    #[inline]
    pub unsafe fn new_block_bool(&self, ignore_completion_value: bool, is_breakable: bool) -> PreParserBlock {
        PreParserBlock::default()
    }

    #[inline]
    pub unsafe fn new_block_bool_pre_parser_scoped_statement_list(
        &self,
        ignore_completion_value: bool,
        list: PreParserScopedStatementList,
    ) -> PreParserBlock {
        PreParserBlock::default()
    }

    #[inline]
    pub unsafe fn new_debugger_statement(&self, pos: i32) -> PreParserStatement { PreParserStatement::default() }

    #[inline]
    pub unsafe fn new_expression_statement(&self, expr: PreParserExpression, pos: i32) -> PreParserStatement {
        PreParserStatement::expression_statement(expr)
    }

    #[inline]
    pub unsafe fn new_if_statement(
        &self,
        condition: Ptr<PreParserExpression>,
        mut then_statement: PreParserStatement,
        mut else_statement: PreParserStatement,
        pos: i32,
    ) -> PreParserStatement {
        // This must return a jump statement iff both clauses are jump statements.
        *if else_statement.is_jump_statement() { then_statement.p() } else { else_statement.p() }
    }

    #[inline]
    pub unsafe fn new_break_statement(&self, target: PreParserStatement, pos: i32) -> PreParserStatement {
        PreParserStatement::jump()
    }

    #[inline]
    pub unsafe fn new_continue_statement(&self, target: PreParserStatement, pos: i32) -> PreParserStatement {
        PreParserStatement::jump()
    }

    #[inline]
    pub unsafe fn new_with_statement(
        &self,
        scope: Ptr<Scope>,
        expression: Ptr<PreParserExpression>,
        statement: PreParserStatement,
        pos: i32,
    ) -> PreParserStatement {
        PreParserStatement::default()
    }

    #[inline]
    pub unsafe fn new_do_while_statement(&self, pos: i32) -> PreParserStatement { PreParserStatement::iteration() }

    #[inline]
    pub unsafe fn new_while_statement(&self, pos: i32) -> PreParserStatement { PreParserStatement::iteration() }

    #[inline]
    pub unsafe fn new_switch_statement(&self, tag: Ptr<PreParserExpression>, pos: i32) -> PreParserStatement {
        PreParserStatement::default()
    }

    #[inline]
    pub unsafe fn new_for_statement(&self, pos: i32) -> PreParserStatement { PreParserStatement::iteration() }

    #[inline]
    pub unsafe fn new_for_each_statement(&self, visit_mode: VisitMode, pos: i32) -> PreParserStatement {
        PreParserStatement::iteration()
    }

    #[inline]
    pub unsafe fn new_for_of_statement(&self, pos: i32, type_: IteratorType) -> PreParserStatement {
        PreParserStatement::iteration()
    }

    #[inline]
    pub unsafe fn new_import_call_expression(
        &self,
        args: Ptr<PreParserExpression>,
        phase: ModuleImportPhase,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::import_call()
    }

    #[inline]
    pub unsafe fn new_import_call_expression_pre_parser_expression(
        &self,
        specifier: Ptr<PreParserExpression>,
        phase: ModuleImportPhase,
        import_options: Ptr<PreParserExpression>,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::import_call()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserFormalParameters {
    pub scope: Ptr<DeclarationScope>,
    pub has_rest: bool,
    pub is_simple: bool,
    pub function_length: i32,
    pub arity: i32,
    pub has_duplicate: bool,
    pub strict_parameter_error: bool,
}

impl PreParserFormalParameters {
    #[inline]
    pub unsafe fn new(scope: Ptr<DeclarationScope>) -> Self {
        let mut this = Self {
            scope: Ptr::null(),
            has_rest: false,
            is_simple: false,
            function_length: 0,
            arity: 0,
            has_duplicate: false,
            strict_parameter_error: false,
        };
        *this.p().cast::<FormalParametersBase>().m() = FormalParametersBase::new(scope);
        this.has_duplicate = false;
        this.strict_parameter_error = false;
        this
    }

    #[inline]
    pub unsafe fn set_has_duplicate(&self) { self.m().has_duplicate = true; }

    #[inline]
    pub unsafe fn set_strict_parameter_error(&self, loc: ScannerLocation, message: MessageTemplate) {
        self.m().strict_parameter_error = loc.is_valid();
    }
}

rt::derives!(PreParserFormalParameters as FormalParametersBase);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserFuncNameInferrer {
    pub _empty: u8,
}

impl PreParserFuncNameInferrer {
    #[inline]
    pub unsafe fn new(avf: Ptr<AstValueFactory>) -> Self { Self { _empty: 0 } }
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
    pub base: ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory>,
    // Preparser's private field members.
    pub use_counts: Ptr<i32>,
    pub log: PreParserLogger,
    pub preparse_data_builder: Ptr<PreparseDataBuilder>,
    pub preparse_data_builder_buffer: vector<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>,
    pub preparse_data_buffer: vector<u8, allocator<u8>>,
    pub free_variables: FreeVariables,
    /// How many references to private names there were so far.
    pub private_name_count: i32,
    /// At most one of them is there.
    pub scout: Ptr<FunctionScout>,
    pub parallel_preparser: Ptr<ParallelPreparser>,
}

rt::derives!(PreParser, base: ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory>);

impl PreParser {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.free_variables.destroy();
        self.preparse_data_buffer.destroy();
        self.preparse_data_builder_buffer.destroy();
        <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory>>::destroy(self);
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
        &self,
        zone: Ptr<Zone>,
        scanner: Ptr<Scanner>,
        stack_limit: usize,
        ast_value_factory: Ptr<AstValueFactory>,
        pending_error_handler: Ptr<PendingCompilationErrorHandler>,
        runtime_call_stats: Ptr<RuntimeCallStats>,
        v8_file_logger: Ptr<V8FileLogger>,
        flags: UnoptimizedCompileFlags,
        parsing_on_main_thread: bool,
    ) {
        <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory>>::construct(
            self,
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
        self.m().use_counts = Ptr::null();
        self.m().log = PreParserLogger::new();
        self.m().preparse_data_builder = Ptr::null();
        self.m().preparse_data_builder_buffer = vector::<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>::new();
        self.m().preparse_data_buffer = vector::<u8, allocator<u8>>::new();
        self.free_variables.construct();
        self.m().private_name_count = 0;
        self.m().scout = Ptr::null();
        self.m().parallel_preparser = Ptr::null();
        self.preparse_data_builder_buffer.reserve(16);
        self.preparse_data_buffer.reserve(128);
    }

    #[inline]
    pub unsafe fn logger(&self) -> Ptr<PreParserLogger> { self.log.p() }

    /// Takes functions from there. Can be nullptr.
    #[inline]
    pub unsafe fn set_parallel_preparser(&self, parallel_preparser: Ptr<ParallelPreparser>) {
        self.m().parallel_preparser = parallel_preparser;
    }

    #[inline]
    pub unsafe fn preparse_data_builder(&self) -> Ptr<PreparseDataBuilder> { self.preparse_data_builder }

    #[inline]
    pub unsafe fn set_preparse_data_builder(&self, preparse_data_builder: Ptr<PreparseDataBuilder>) {
        self.m().preparse_data_builder = preparse_data_builder;
    }

    #[inline]
    pub unsafe fn preparse_data_builder_buffer(&self) -> Ptr<vector<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>> {
        self.preparse_data_builder_buffer.p()
    }

    #[inline]
    pub unsafe fn free_variables(&self) -> Ptr<FreeVariables> { self.free_variables.p() }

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
    pub unsafe fn allows_lazy_parsing_without_unresolved_variables(&self) -> bool { false }

    #[inline]
    pub unsafe fn can_skip_inner_arrow_function(
        &self,
        parameters: Ptr<PreParserFormalParameters>,
        can_preparse: bool,
    ) -> bool {
        false
    }

    #[inline]
    pub unsafe fn parse_lazily(&self) -> bool { false }

    #[inline]
    pub unsafe fn pending_error_handler(&self) -> Ptr<PendingCompilationErrorHandler> { self.pending_error_handler }

    #[inline(always)]
    pub unsafe fn skip_function(
        &self,
        function_literal_id: i32,
        name: Ptr<AstRawString>,
        kind: FunctionKind,
        function_syntax_kind: FunctionSyntaxKind,
        function_scope: Ptr<DeclarationScope>,
        num_parameters: Ptr<i32>,
        function_length: Ptr<i32>,
        produced_preparse_data: Ptr<Ptr<ProducedPreparseData>>,
    ) -> bool {
        unreachable!()
    }

    #[inline]
    pub unsafe fn initialize_object_literal(&self, literal: PreParserExpression) -> PreParserExpression { literal }

    /// Goes past the next methods of a class, at most {max_count}, if other
    /// threads preparse them, and if their heads are simple enough. Returns how
    /// many there were. For the scout that's only 0 or not.
    #[inline(always)]
    pub unsafe fn skip_methods_of_other_threads(&self, max_count: i32, has_extends: bool) -> i32 {
        if self.parallel_preparser.is_null() && self.scout.is_null() {
            return 0;
        }
        self.skip_methods(max_count, has_extends)
    }

    #[inline]
    pub unsafe fn has_checked_syntax(&self) -> bool { false }

    #[inline(always)]
    pub unsafe fn open_template_literal(&self, pos: i32) -> TemplateLiteralState { rt::zeroed!(TemplateLiteralState) }

    #[inline(always)]
    pub unsafe fn close_template_literal(
        &self,
        state: Ptr<TemplateLiteralState>,
        start: i32,
        tag: Ptr<PreParserExpression>,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline(always)]
    pub unsafe fn is_private_reference(&self, expression: PreParserExpression) -> bool {
        expression.is_private_reference()
    }

    #[inline(always)]
    pub unsafe fn set_language_mode(&self, scope: Ptr<Scope>, mode: LanguageMode) { scope.set_language_mode(mode); }

    #[inline(always)]
    pub unsafe fn rewrite_switch_statement(
        &self,
        switch_statement: PreParserStatement,
        scope: Ptr<Scope>,
    ) -> PreParserStatement {
        PreParserStatement::default()
    }

    #[inline]
    pub unsafe fn declare_variable(
        &self,
        name: Ptr<AstRawString>,
        kind: VariableKind,
        mode: VariableMode,
        init: InitializationFlag,
        scope: Ptr<Scope>,
        was_added: Ptr<bool>,
        position: i32,
    ) -> Ptr<Variable> {
        self.declare_variable_name(name, mode, scope, was_added, position, kind)
    }

    #[inline]
    pub unsafe fn declare_and_bind_variable(
        &self,
        proxy: Ptr<VariableProxy>,
        kind: VariableKind,
        mode: VariableMode,
        scope: Ptr<Scope>,
        was_added: Ptr<bool>,
        initializer_position: i32,
        binding_mode: BindingMode,
    ) {
        let var = self.declare_variable_name(proxy.raw_name(), mode, scope, was_added, proxy.position(), kind);
        var.set_initializer_position(initializer_position);
        // Don't bother actually binding the proxy.
    }

    #[inline]
    // DCHECK(is_immutable_lexical_or_private_variable_mode(mode));
    pub unsafe fn declare_private_variable_name(
        &self,
        name: Ptr<AstRawString>,
        scope: Ptr<ClassScope>,
        mode: VariableMode,
        is_static_flag: IsStaticFlag,
        was_added: Ptr<bool>,
    ) -> Ptr<Variable> {
        scope.declare_private_name(name, mode, is_static_flag, was_added)
    }

    #[inline]
    pub unsafe fn declare_variable_name(
        &self,
        name: Ptr<AstRawString>,
        mode: VariableMode,
        mut scope: Ptr<Scope>,
        was_added: Ptr<bool>,
        position: i32,
        kind: VariableKind,
    ) -> Ptr<Variable> {
        rt::dcheck!(!is_private_method_or_accessor_variable_mode(mode));
        let mut var = scope.declare_variable_name(name, mode, was_added, kind);
        if var.is_null() {
            self.report_unidentifiable_error();
            if !is_lexical_variable_mode(mode) {
                scope = scope.get_declaration_scope().cast();
            }
            var = scope.lookup_local(name);
        } else if var.scope() != scope {
            rt::dcheck!(NO_SOURCE_POSITION != position);
            rt::dcheck!(matches!(mode, VariableMode::Var));
            let nested_declaration =
                self.factory().ast_node_factory().new_nested_variable_declaration(scope, position).base.base.p();
            nested_declaration.set_var(var);
            (*var.scope().declarations()).add(nested_declaration);
        }
        var
    }

    #[inline(always)]
    pub unsafe fn report_var_redeclaration_in(&self, name: Ptr<AstRawString>, scope: Ptr<Scope>) {
        self.report_unidentifiable_error();
    }

    #[inline(always)]
    pub unsafe fn rewrite_try_statement(
        &self,
        try_block: PreParserStatement,
        catch_block: PreParserStatement,
        catch_range: PreParserSourceRange,
        finally_block: PreParserStatement,
        finally_range: PreParserSourceRange,
        catch_info: Ptr<CatchInfo<Self>>,
        pos: i32,
    ) -> PreParserStatement {
        PreParserStatement::default()
    }

    #[inline(always)]
    pub unsafe fn report_unexpected_token_at(&self, location: ScannerLocation, token: TokenValue) {
        self.report_unidentifiable_error();
    }

    #[inline(always)]
    pub unsafe fn parse_generator_function_body(
        &self,
        pos: i32,
        kind: FunctionKind,
        body: Ptr<PreParserScopedStatementList>,
    ) {
        self.parse_statement_list(body, TokenValue::RightBrace);
    }

    #[inline(always)]
    pub unsafe fn parse_async_generator_function_body(
        &self,
        pos: i32,
        kind: FunctionKind,
        body: Ptr<PreParserScopedStatementList>,
    ) {
        self.parse_statement_list(body, TokenValue::RightBrace);
    }

    #[inline(always)]
    pub unsafe fn declare_function_name_var(
        &self,
        function_name: Ptr<AstRawString>,
        function_syntax_kind: FunctionSyntaxKind,
        function_scope: Ptr<DeclarationScope>,
    ) {
        if matches!(function_syntax_kind, FunctionSyntaxKind::NamedExpression)
            && function_scope.lookup_local(function_name).is_null()
        {
            // DCHECK_EQ(function_scope, scope());
            function_scope.declare_function_var(function_name, Ptr::null());
        }
    }

    #[inline(always)]
    pub unsafe fn declare_function_name_var_pre_parser_identifier(
        &self,
        function_name: PreParserIdentifier,
        function_syntax_kind: FunctionSyntaxKind,
        function_scope: Ptr<DeclarationScope>,
    ) {
        self.declare_function_name_var(function_name.string, function_syntax_kind, function_scope);
    }

    #[inline(always)]
    pub unsafe fn declare_function(
        &self,
        variable_name: PreParserIdentifier,
        function: Ptr<PreParserExpression>,
        mode: VariableMode,
        kind: VariableKind,
        beg_pos: i32,
        end_pos: i32,
        names: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) -> PreParserStatement {
        rt::dcheck!(names.is_null());
        let mut was_added = false;
        let var = self.declare_variable_name(variable_name.string, mode, self.scope(), was_added.p(), beg_pos, kind);
        if matches!(kind, VariableKind::SLOPPY_BLOCK_FUNCTION_VARIABLE) {
            let init: TokenValue = if self.loop_nesting_depth() > 0 { TokenValue::Assign } else { TokenValue::Init };
            let statement = self.factory().ast_node_factory().new_sloppy_block_function_statement(end_pos, var, init);
            self.get_declaration_scope().declare_sloppy_block_function(statement);
        }
        PreParserStatement::default()
    }

    #[inline(always)]
    pub unsafe fn declare_class(
        &self,
        variable_name: PreParserIdentifier,
        value: Ptr<PreParserExpression>,
        names: Ptr<ZoneList<Ptr<AstRawString>>>,
        class_token_pos: i32,
        end_pos: i32,
    ) -> PreParserStatement {
        // Preparser shouldn't be used in contexts where we need to track the names.
        rt::dcheck!(names.is_null());
        let mut was_added = false;
        self.declare_variable_name(
            variable_name.string,
            VariableMode::Let,
            self.scope(),
            was_added.p(),
            NO_SOURCE_POSITION,
            VariableKind::NORMAL_VARIABLE,
        );
        PreParserStatement::default()
    }

    #[inline(always)]
    pub unsafe fn declare_class_variable(
        &self,
        scope: Ptr<ClassScope>,
        name: PreParserIdentifier,
        class_info: Ptr<ClassInfo<Self>>,
        class_token_pos: i32,
    ) {
        rt::dcheck!(!self.is_empty_identifier(name) || class_info.is_anonymous());
        // Declare a special class variable for anonymous classes with the dot
        // if we need to save it for static private method access.
        scope.declare_class_variable(self.ast_value_factory(), name.string, class_token_pos);
    }

    #[inline(always)]
    pub unsafe fn declare_public_class_field(
        &self,
        scope: Ptr<ClassScope>,
        property: Ptr<PreParserExpression>,
        is_static: bool,
        is_computed_name: bool,
        class_info: Ptr<ClassInfo<Self>>,
    ) {
        if is_computed_name {
            let mut was_added = false;
            self.declare_variable_name(
                self.class_field_variable_name(self.ast_value_factory(), class_info.computed_field_count),
                VariableMode::Const,
                scope.cast(),
                was_added.p(),
                NO_SOURCE_POSITION,
                VariableKind::NORMAL_VARIABLE,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn declare_private_class_member(
        &self,
        scope: Ptr<ClassScope>,
        property_name: Ptr<PreParserIdentifier>,
        property: Ptr<PreParserExpression>,
        kind: ClassLiteralPropertyKind,
        is_static: bool,
        class_info: Ptr<ClassInfo<Self>>,
    ) {
        let mut was_added = false;
        self.declare_private_variable_name(
            property_name.string,
            scope,
            self.get_variable_mode(kind),
            if is_static { IsStaticFlag::Static } else { IsStaticFlag::NotStatic },
            was_added.p(),
        );
        if !was_added {
            let loc = ScannerLocation::with_beg_pos(self.position(), self.end_position());
            self.report_message_at::<AstRawString>(loc, MessageTemplate::VarRedeclaration, property_name.string);
        }
    }

    #[inline(always)]
    pub unsafe fn add_synthetic_function_declaration(&self, kind: FunctionKind, pos: i32) {
        // Creating and disposing of a FunctionState makes tracking of
        // next_function_is_likely_called match what Parser does. TODO(marja):
        // Make the lazy function + next_function_is_likely_called + default ctor
        // logic less surprising. Default ctors shouldn't affect the laziness of
        // functions.
        let function_scope = self.new_function_scope(kind, Ptr::null());
        self.set_language_mode(function_scope.cast(), LanguageMode::Strict);
        function_scope.set_start_position(pos);
        function_scope.set_end_position(pos);
        rt::object!(
            ParserBaseFunctionState<Self>,
            function_state =
                <ParserBaseFunctionState<Self>>::construct(self.function_state.p(), self.scope.p(), function_scope)
        );
        self.get_next_info_id();
    }

    #[inline(always)]
    pub unsafe fn rewrite_class_literal(
        &self,
        scope: Ptr<ClassScope>,
        name: Ptr<PreParserIdentifier>,
        class_info: Ptr<ClassInfo<Self>>,
        pos: i32,
    ) -> PreParserExpression {
        let has_default_constructor = !class_info.has_seen_constructor;
        // Account for the default constructor.
        if has_default_constructor {
            let has_extends = !class_info.extends.is_null();
            let kind: FunctionKind = if has_extends {
                FunctionKind::DefaultDerivedConstructor
            } else {
                FunctionKind::DefaultBaseConstructor
            };
            self.add_synthetic_function_declaration(kind, pos);
        }
        PreParserExpression::default()
    }

    #[inline(always)]
    pub unsafe fn declare_native(&self, name: Ptr<PreParserIdentifier>, pos: i32) -> PreParserStatement {
        PreParserStatement::default()
    }

    /// Helper functions for recursive descent.
    #[inline(always)]
    pub unsafe fn is_eval(&self, identifier: PreParserIdentifier) -> bool { identifier.is_eval() }

    #[inline(always)]
    pub unsafe fn is_arguments(&self, identifier: PreParserIdentifier) -> bool { identifier.is_arguments() }

    #[inline(always)]
    pub unsafe fn is_eval_or_arguments(&self, identifier: PreParserIdentifier) -> bool {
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
    pub unsafe fn is_constructor(&self, identifier: PreParserIdentifier) -> bool { identifier.is_constructor() }

    #[inline(always)]
    pub unsafe fn is_boilerplate_property(property: Ptr<PreParserExpression>) -> bool {
        // PreParser doesn't count boilerplate properties.
        false
    }

    #[inline(always)]
    pub unsafe fn parsing_extension(&self) -> bool {
        // Preparsing is disabled for extensions (because the extension
        // details aren't passed to lazily compiled functions), so we
        // don't accept "native function" in the preparser and there is
        // no need to keep track of "native".
        false
    }

    #[inline(always)]
    pub unsafe fn is_native(&self, expr: Ptr<PreParserExpression>) -> bool {
        // Preparsing is disabled for extensions (because the extension
        // details aren't passed to lazily compiled functions), so we
        // don't accept "native function" in the preparser and there is
        // no need to keep track of "native".
        false
    }

    #[inline(always)]
    pub unsafe fn is_array_index(string: Ptr<PreParserIdentifier>, index: Ptr<u32>) -> bool { false }

    #[inline(always)]
    pub unsafe fn is_string_literal(&self, statement: PreParserStatement) -> bool { statement.is_string_literal() }

    #[inline(always)]
    pub unsafe fn shortcut_literal_binary_expression(
        &self,
        x: Ptr<PreParserExpression>,
        y: Ptr<PreParserExpression>,
        op: TokenValue,
        pos: i32,
    ) -> bool {
        false
    }

    #[inline(always)]
    pub unsafe fn collapse_nary_expression(
        &self,
        x: Ptr<PreParserExpression>,
        y: PreParserExpression,
        op: TokenValue,
        pos: i32,
        range: PreParserSourceRange,
    ) -> bool {
        x.clear_parenthesized();
        false
    }

    #[inline(always)]
    pub unsafe fn build_unary_expression(
        &self,
        expression: Ptr<PreParserExpression>,
        op: TokenValue,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline(always)]
    pub unsafe fn build_initialization_block(
        &self,
        parsing_result: Ptr<DeclarationParsingResult<Self>>,
    ) -> PreParserStatement {
        PreParserStatement::default()
    }

    #[inline(always)]
    pub unsafe fn rewrite_for_var_in_legacy(&self, for_info: Ptr<ForInfo<Self>>) -> PreParserBlock {
        PreParserBlock::null()
    }

    #[inline(always)]
    pub unsafe fn create_for_each_statement_tdz(
        &self,
        init_block: PreParserBlock,
        for_info: Ptr<ForInfo<Self>>,
    ) -> PreParserBlock {
        if is_lexical_variable_mode(for_info.parsing_result.descriptor.mode) {
            for name in rt::values(for_info.bound_names.begin(), for_info.bound_names.end()) {
                let mut was_added = false;
                self.declare_variable_name(
                    name,
                    VariableMode::Let,
                    self.scope(),
                    was_added.p(),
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
        &self,
        loop_: PreParserStatement,
        init: PreParserStatement,
        cond: Ptr<PreParserExpression>,
        next: PreParserStatement,
        body: PreParserStatement,
        inner_scope: Ptr<Scope>,
        for_info: Ptr<ForInfo<Self>>,
    ) -> PreParserStatement {
        // See Parser::desugar_let_bindings_in_for_statement.
        // DCHECK_GT(for_info.bound_names.length(), 0);
        rt::dcheck!(matches!(for_info.parsing_result.descriptor.mode, VariableMode::Let));
        for name in rt::values(for_info.bound_names.begin(), for_info.bound_names.end()) {
            let mut was_added = false;
            self.declare_variable_name(
                name,
                VariableMode::Let,
                inner_scope,
                was_added.p(),
                NO_SOURCE_POSITION,
                VariableKind::NORMAL_VARIABLE,
            );
        }
        loop_
    }

    #[inline(always)]
    pub unsafe fn insert_sloppy_block_function_var_bindings(&self, scope: Ptr<DeclarationScope>) {
        scope.hoist_sloppy_block_functions(Ptr::null());
    }

    #[inline(always)]
    pub unsafe fn new_throw_reference_error(&self, message: MessageTemplate, pos: i32) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline(always)]
    pub unsafe fn pre_parser_identifier_to_ast_raw_string(&self, x: PreParserIdentifier) -> Ptr<AstRawString> {
        x.string
    }

    #[inline(always)]
    pub unsafe fn report_unidentifiable_error(&self) {
        self.pending_error_handler().set_unidentifiable_error();
        self.scanner().set_parser_error();
    }

    #[inline]
    pub unsafe fn get_raw_name_from_identifier(&self, arg: PreParserIdentifier) -> Ptr<AstRawString> { arg.string }

    #[inline]
    pub unsafe fn as_iteration_statement(&self, s: PreParserStatement) -> PreParserStatement { s }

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
    pub unsafe fn is_null_pre_parser_block(mut subject: PreParserBlock) -> bool { subject.is_null() }

    #[inline(always)]
    pub unsafe fn is_null_pre_parser_expression(subject: PreParserExpression) -> bool { subject.is_null() }

    #[inline(always)]
    pub unsafe fn is_null_pre_parser_identifier(subject: PreParserIdentifier) -> bool { subject.is_null() }

    #[inline(always)]
    pub unsafe fn is_null_pre_parser_statement(subject: PreParserStatement) -> bool { subject.is_null() }

    #[inline(always)]
    pub unsafe fn is_iteration_statement(subject: PreParserStatement) -> bool { subject.is_iteration_statement() }

    #[inline(always)]
    pub unsafe fn empty_identifier_string(&self) -> PreParserIdentifier {
        let mut result = PreParserIdentifier::default();
        result.string = self.ast_value_factory().empty_string();
        result
    }

    #[inline(always)]
    pub unsafe fn is_empty_identifier(&self, subject: PreParserIdentifier) -> bool { subject.string.is_empty() }

    /// Producing data during the recursive descent.
    #[inline]
    pub unsafe fn get_symbol(&self) -> PreParserIdentifier { PreParserIdentifier::default() }

    #[inline(always)]
    pub unsafe fn get_number_as_symbol(&self) -> PreParserIdentifier { PreParserIdentifier::default() }

    #[inline(always)]
    pub unsafe fn get_bigint_as_symbol(&self) -> PreParserIdentifier { PreParserIdentifier::default() }

    #[inline(always)]
    pub unsafe fn this_expression(&self) -> PreParserExpression {
        self.use_this();
        PreParserExpression::this_()
    }

    #[inline(always)]
    pub unsafe fn new_this_expression(&self, pos: i32) -> PreParserExpression {
        self.use_this();
        PreParserExpression::this_()
    }

    #[inline(always)]
    pub unsafe fn new_super_property_reference(&self, pos: i32) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline(always)]
    pub unsafe fn new_super_call_reference(&self, pos: i32) -> PreParserExpression {
        self.scope().new_unresolved(
            self.factory().ast_node_factory(),
            self.ast_value_factory().dot_this_function_string(),
            pos,
            VariableKind::NORMAL_VARIABLE,
        );
        self.scope().new_unresolved(
            self.factory().ast_node_factory(),
            self.ast_value_factory().dot_new_target_string(),
            pos,
            VariableKind::NORMAL_VARIABLE,
        );
        PreParserExpression::super_call_reference()
    }

    #[inline(always)]
    pub unsafe fn new_target_expression(&self, pos: i32) -> PreParserExpression {
        self.scope().new_unresolved(
            self.factory().ast_node_factory(),
            self.ast_value_factory().dot_new_target_string(),
            pos,
            VariableKind::NORMAL_VARIABLE,
        );
        PreParserExpression::default()
    }

    #[inline(always)]
    pub unsafe fn import_meta_expression(&self, pos: i32) -> PreParserExpression { PreParserExpression::default() }

    #[inline(always)]
    pub unsafe fn expression_from_literal(&self, token: TokenValue, pos: i32) -> PreParserExpression {
        if !matches!(token, TokenValue::String) {
            return PreParserExpression::default();
        }
        PreParserExpression::string_literal()
    }

    #[inline(always)]
    pub unsafe fn expression_from_private_name(
        &self,
        private_name_scope: Ptr<PrivateNameScopeIterator>,
        name: Ptr<PreParserIdentifier>,
        start_position: i32,
    ) -> PreParserExpression {
        let proxy = self.factory().ast_node_factory().new_variable_proxy_ast_raw_string(
            name.string,
            VariableKind::NORMAL_VARIABLE,
            start_position,
        );
        private_name_scope.add_unresolved_private_name(proxy);
        self.m().private_name_count = self.private_name_count.wrapping_add(1);
        PreParserExpression::from_identifier(*name)
    }

    #[inline]
    pub unsafe fn expression_from_identifier(
        &self,
        name: Ptr<PreParserIdentifier>,
        start_position: i32,
    ) -> PreParserExpression {
        self.expression_scope()
            .new_variable::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(
                name.string,
                start_position,
            );
        PreParserExpression::from_identifier(*name)
    }

    #[inline(always)]
    pub unsafe fn declare_identifier(&self, name: PreParserIdentifier, start_position: i32) {
        self.expression_scope().declare(name.string, start_position);
    }

    #[inline(always)]
    pub unsafe fn declare_catch_variable_name(
        &self,
        scope: Ptr<Scope>,
        identifier: PreParserIdentifier,
    ) -> Ptr<Variable> {
        scope.declare_catch_variable_name(identifier.string)
    }

    #[inline(always)]
    pub unsafe fn new_class_property_list(&self, size: i32) -> PreParserPropertyList {
        rt::zeroed!(PreParserPropertyList)
    }

    #[inline(always)]
    pub unsafe fn new_class_static_element_list(&self, size: i32) -> PreParserPropertyList {
        rt::zeroed!(PreParserPropertyList)
    }

    #[inline(always)]
    pub unsafe fn new_class_literal_property_with_accessor_info(
        &self,
        scope: Ptr<ClassScope>,
        class_info: Ptr<ClassInfo<Self>>,
        name: Ptr<PreParserIdentifier>,
        key: Ptr<PreParserExpression>,
        value: Ptr<PreParserExpression>,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
        pos: i32,
    ) -> PreParserExpression {
        // Declare the accessor storage name variable and generated getter and
        // setter.
        let mut was_added = false;
        self.declare_variable_name(
            self.auto_accessor_variable_name(self.ast_value_factory(), {
                let v = class_info.autoaccessor_count;
                class_info.m().autoaccessor_count = v.wrapping_add(1);
                v
            }),
            VariableMode::Const,
            scope.cast(),
            was_added.p(),
            NO_SOURCE_POSITION,
            VariableKind::NORMAL_VARIABLE,
        );
        rt::dcheck!(was_added);
        let mut kind: FunctionKind =
            if is_static { FunctionKind::StaticGetterFunction } else { FunctionKind::GetterFunction };
        self.add_synthetic_function_declaration(kind, pos.wrapping_add(1));
        kind = if is_static { FunctionKind::StaticSetterFunction } else { FunctionKind::SetterFunction };
        self.add_synthetic_function_declaration(kind, pos.wrapping_add(2));
        self.factory().new_class_literal_property(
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
        &self,
        name: Ptr<PreParserIdentifier>,
        arguments: Ptr<PreParserExpressionList>,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline(always)]
    pub unsafe fn new_throw_statement(&self, exception: Ptr<PreParserExpression>, pos: i32) -> PreParserStatement {
        PreParserStatement::jump()
    }

    #[inline(always)]
    pub unsafe fn add_formal_parameter(
        &self,
        parameters: Ptr<PreParserFormalParameters>,
        pattern: Ptr<PreParserExpression>,
        initializer: Ptr<PreParserExpression>,
        initializer_end_position: i32,
        is_rest: bool,
    ) {
        let scope = parameters.scope;
        scope.record_parameter(is_rest);
        parameters.update_arity_and_function_length(!(*initializer).is_null(), is_rest);
    }

    #[inline(always)]
    pub unsafe fn reindex_computed_member_name(
        &self,
        expression: Ptr<PreParserExpression>,
        scope: Ptr<AllowReindexScope>,
    ) {
    }

    #[inline(always)]
    pub unsafe fn declare_formal_parameters(&self, parameters: Ptr<PreParserFormalParameters>) {
        if !parameters.is_simple {
            parameters.scope.set_has_non_simple_parameters();
        }
    }

    #[inline(always)]
    pub unsafe fn expression_list_to_expression(&self, args: Ptr<PreParserExpressionList>) -> PreParserExpression {
        PreParserExpression::default()
    }

    #[inline(always)]
    pub unsafe fn count_usage(&self, feature: UseCounterFeature) {
        if !self.use_counts.is_null() {
            let p = self.use_counts.offset(feature as isize);
            *p.m() = (*p).wrapping_add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn parsing_dynamic_function_declaration(&self) -> bool { false }

    #[inline(always)]
    pub unsafe fn get_embedder_compile_hint(
        &self,
        current_compile_hint: EagerCompileHint,
        position: i32,
    ) -> EagerCompileHint {
        current_compile_hint
    }
}

impl rt::Destroy for PreParser {
    #[inline(always)]
    unsafe fn destroy(this: *mut PreParser) { PreParser::destroy(&*this) }
}

pub unsafe fn get_identifier_helper(
    scanner: Ptr<Scanner>,
    string: Ptr<AstRawString>,
    avf: Ptr<AstValueFactory>,
) -> PreParserIdentifier {
    // These symbols require slightly different treatement:
    // - regular keywords (async, etc.; treated in 1st switch.)
    // - 'contextual' keywords (and may contain escaped; treated in 2nd switch.)
    // - 'contextual' keywords, but may not be escaped (3rd switch).
    match scanner.current_token() {
        TokenValue::Async => return PreParserIdentifier::async_(),
        TokenValue::PrivateName => return PreParserIdentifier::private_name(),
        _ => {}
    }
    if string == avf.constructor_string() {
        return PreParserIdentifier::constructor();
    }
    if string == avf.eval_string() {
        return PreParserIdentifier::eval();
    }
    if string == avf.arguments_string() {
        return PreParserIdentifier::arguments();
    }
    PreParserIdentifier::default()
}

impl PreParser {
    pub unsafe fn get_identifier(&self) -> PreParserIdentifier {
        let result = self.scanner().current_symbol(self.ast_value_factory());
        let mut symbol = get_identifier_helper(self.scanner(), result, self.ast_value_factory());
        rt::dcheck!(!result.is_null());
        symbol.string = result;
        symbol
    }

    pub unsafe fn pre_parse_program(&self) -> PreParseResult {
        rt::dcheck!(self.scope.is_null());
        let mut scope = self.new_script_scope(REPLMode::No);
        // ModuleDeclarationInstantiation for Source Text Module Records creates a
        // new Module Environment Record whose outer lexical environment record is
        // the global scope.
        if self.flags().is_module() {
            scope = self.new_module_scope(scope).cast();
        }
        rt::object!(
            ParserBaseFunctionState<Self>,
            top_scope = <ParserBaseFunctionState<Self>>::construct(self.function_state.p(), self.scope.p(), scope)
        );
        self.m().original_scope = self.scope;
        let start_position = self.peek_position();
        let mut body = PreParserScopedStatementList::new(self.pointer_buffer());
        self.parse_statement_list(body.p(), TokenValue::Eos);
        self.check_conflicting_var_declarations(scope);
        self.m().original_scope = Ptr::null();
        if self.stack_overflow() {
            return PreParseResult::PreParseStackOverflow;
        }
        if is_strict(self.language_mode()) {
            self.check_strict_octal_literal(start_position, self.scanner().location().end_pos);
        }
        PreParseResult::PreParseSuccess
    }
}

impl PreParserFormalParameters {
    pub unsafe fn validate_duplicate(&self, preparser: Ptr<PreParser>) {
        if self.has_duplicate {
            preparser.report_unidentifiable_error();
        }
    }

    pub unsafe fn validate_strict_mode(&self, preparser: Ptr<PreParser>) {
        if self.strict_parameter_error {
            preparser.report_unidentifiable_error();
        }
    }
}

impl PreParser {
    /// Parses a single function literal, from the opening parentheses before
    /// parameters to the closing brace after the body.
    /// Returns a FunctionEntry describing the body of the function in enough
    /// detail that it can be lazily compiled.
    /// The scanner is expected to have matched the "function" or "function*"
    /// keyword and parameters, and have consumed the initial '{'.
    /// At return, unless an error occurred, the scanner is positioned before the
    /// the final '}'.
    pub unsafe fn pre_parse_function_i32(
        &self,
        function_literal_id: i32,
        function_name: Ptr<AstRawString>,
        kind: FunctionKind,
        function_syntax_kind: FunctionSyntaxKind,
        function_scope: Ptr<DeclarationScope>,
        use_counts: Ptr<i32>,
        produced_preparse_data: Ptr<Ptr<ProducedPreparseData>>,
    ) -> PreParseResult {
        rt::dcheck!(matches!(Scope::scope_type(&*function_scope), ScopeType::FUNCTION_SCOPE));
        self.m().use_counts = use_counts;
        // The zone was reset after the last function.
        self.free_variables.forget_scope();
        let mut formals = PreParserFormalParameters::new(function_scope);
        self.reset_info_id(function_literal_id);
        // The caller passes the function_scope which is not yet inserted into the
        // scope stack. All scopes above the function_scope are ignored by the
        // PreParser.
        rt::dcheck!(self.function_state.is_null());
        rt::dcheck!(self.scope.is_null());
        rt::object!(
            ParserBaseFunctionState<Self>,
            function_state =
                <ParserBaseFunctionState<Self>>::construct(self.function_state.p(), self.scope.p(), function_scope)
        );
        // Start collecting data for a new function which might contain skippable
        // functions.
        rt::scoped!(DataGatheringScope, preparse_data_builder_scope = DataGatheringScope::new(self.p()));
        if is_arrow_function(kind) {
            formals.is_simple = function_scope.has_simple_parameters();
            // Functions in the head would be missing.
            if formals.is_simple {
                preparse_data_builder_scope.start(function_scope);
            }
        } else {
            preparse_data_builder_scope.start(function_scope);
            // Parse non-arrow function parameters. For arrow functions, the parameters
            // have already been parsed.
            rt::object!(
                ParameterDeclarationParsingScope<ParserTypesPreParser>,
                formals_scope = <ParameterDeclarationParsingScope<ParserTypesPreParser>>::construct(self.p())
            );
            // We return PreParseSuccess in failure cases too - errors are retrieved
            // separately by Parser::SkipLazyFunctionBody.
            self.parse_formal_parameter_list(formals.p());
            if formals_scope.has_duplicate() {
                formals.set_has_duplicate();
            }
            if !formals.is_simple {
                self.build_parameter_initialization_block(formals.p());
            }
            self.expect(TokenValue::RightParen);
            let formals_end_position = self.scanner().location().end_pos;
            self.check_arity_restrictions(
                formals.arity,
                kind,
                formals.has_rest,
                function_scope.start_position(),
                formals_end_position,
            );
        }
        self.expect(TokenValue::LeftBrace);
        let mut inner_scope = function_scope;
        if !formals.is_simple {
            inner_scope = self.new_varblock_scope();
            inner_scope.set_start_position(self.position());
        }
        {
            let _block_state = rt::scoped(ParserBaseBlockState::<Self>::new(self.scope.p(), inner_scope.cast()));
            self.parse_statement_list_and_log_function(function_literal_id, formals.p());
        }
        let mut allow_duplicate_parameters = false;
        self.check_conflicting_var_declarations(inner_scope);
        if formals.is_simple {
            if !self.has_error() && is_sloppy(function_scope.language_mode()) {
                function_scope.hoist_sloppy_block_functions(Ptr::null());
            }
            allow_duplicate_parameters = is_sloppy(function_scope.language_mode()) && !is_concise_method(kind);
        } else {
            self.set_language_mode(function_scope.cast(), inner_scope.language_mode());
            if !self.has_error() {
                if is_sloppy(inner_scope.language_mode()) {
                    inner_scope.hoist_sloppy_block_functions(Ptr::null());
                }
                inner_scope.set_end_position(self.scanner().peek_location().end_pos);
                if !inner_scope.finalize_block_scope().is_null() {
                    let conflict = inner_scope
                        .find_variable_declared_in(function_scope.cast(), VariableMode::LAST_LEXICAL_VARIABLE_MODE);
                    if !conflict.is_null() {
                        self.report_var_redeclaration_in(conflict, inner_scope.cast());
                    }
                }
            }
        }
        self.m().use_counts = Ptr::null();
        if self.stack_overflow() {
            return PreParseResult::PreParseStackOverflow;
        }
        if !is_arrow_function(kind) {
            // Validate parameter names. We can do this only after parsing the
            // function, since the function can declare itself strict.
            self.validate_formal_parameters(self.language_mode(), formals.p(), allow_duplicate_parameters);
        }
        if self.pending_error_handler().has_error_unidentifiable_by_preparser() {
            return PreParseResult::PreParseNotIdentifiableError;
        } else if !self.has_error() {
            // DCHECK_EQ(Token::RightBrace, scanner()->peek());
            if !is_arrow_function(kind) {
                // Declare arguments after parsing the function since lexical
                // 'arguments' masks the arguments object. Declare arguments before
                // declaring the function var since the arguments object masks 'function
                // arguments'.
                function_scope.declare_arguments(self.ast_value_factory());
                self.declare_function_name_var(function_name, function_syntax_kind, function_scope);
            }
            if !self.preparse_data_builder.is_null() && self.preparse_data_builder.has_data() {
                *produced_preparse_data.m() = ProducedPreparseData::for_(self.preparse_data_builder, self.main_zone());
            }
            if self.pending_error_handler().has_error_unidentifiable_by_preparser() {
                return PreParseResult::PreParseNotIdentifiableError;
            }
        }
        if is_strict(function_scope.language_mode()) {
            let end_pos = self.scanner().location().end_pos;
            self.check_strict_octal_literal(function_scope.start_position(), end_pos);
        }
        rt::dcheck!(!self.pending_error_handler().has_error_unidentifiable_by_preparser());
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
        &self,
        function_name: PreParserIdentifier,
        function_name_location: ScannerLocation,
        function_name_validity: FunctionNameValidity,
        kind: FunctionKind,
        function_token_pos: i32,
        function_syntax_kind: FunctionSyntaxKind,
        mut language_mode: LanguageMode,
        arguments_for_wrapped_function: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) -> PreParserExpression {
        if (!self.parallel_preparser.is_null() || !self.scout.is_null())
            && self.skip_function_of_other_thread(
                function_name.p(),
                function_name_location.p(),
                function_name_validity,
                kind,
                function_syntax_kind,
                language_mode,
            )
        {
            return PreParserExpression::default();
        }
        let maybe_in_arrowhead = self.maybe_parsing_arrowhead();
        let function_start = self.zone().snapshot();
        let private_names_at_start = self.private_name_count;
        let _function_parsing_scope = rt::scoped(FunctionParsingScope::<Self, ParserTypesPreParser>::new(self.p()));
        // Wrapped functions are not parsed in the preparser.
        rt::dcheck!(arguments_for_wrapped_function.is_null());
        rt::dcheck!(!matches!(function_syntax_kind, FunctionSyntaxKind::Wrapped));
        let timer = ElapsedTimer::new();
        if V8_FLAGS.log_function_events.to_value() {
            timer.start();
        }
        let function_scope = self.new_function_scope(kind, Ptr::null());
        function_scope.set_language_mode(language_mode);
        if matches!(function_syntax_kind, FunctionSyntaxKind::Declaration) {
            function_scope.set_is_hoisted_in_context(true);
        }
        let function_literal_id = self.get_next_info_id();
        // Start collecting data for a new function which might contain skippable
        // functions.
        let skippable_function: bool;
        {
            rt::scoped!(DataGatheringScope, preparse_data_builder_scope = DataGatheringScope::new(self.p()));
            skippable_function =
                !self.function_state.next_function_is_likely_called() && !self.preparse_data_builder.is_null();
            if skippable_function {
                preparse_data_builder_scope.start(function_scope);
            }
            rt::object!(
                ParserBaseFunctionState<Self>,
                function_state =
                    <ParserBaseFunctionState<Self>>::construct(self.function_state.p(), self.scope.p(), function_scope)
            );
            self.expect(TokenValue::LeftParen);
            let start_position = self.position();
            function_scope.set_start_position(start_position);
            let mut formals = PreParserFormalParameters::new(function_scope);
            {
                rt::object!(
                    ParameterDeclarationParsingScope<ParserTypesPreParser>,
                    formals_scope = <ParameterDeclarationParsingScope<ParserTypesPreParser>>::construct(self.p())
                );
                self.parse_formal_parameter_list(formals.p());
                if formals_scope.has_duplicate() {
                    formals.set_has_duplicate();
                }
            }
            self.expect(TokenValue::RightParen);
            let formals_end_position = self.scanner().location().end_pos;
            self.check_arity_restrictions(formals.arity, kind, formals.has_rest, start_position, formals_end_position);
            self.expect(TokenValue::LeftBrace);
            // Parse function body.
            let mut body = PreParserScopedStatementList::new(self.pointer_buffer());
            let pos: i32 =
                if function_token_pos == NO_SOURCE_POSITION { self.peek_position() } else { function_token_pos };
            self.parse_function_body(
                body.p(),
                function_name,
                pos,
                formals.p(),
                kind,
                function_syntax_kind,
                FunctionBodyType::Block,
            );
            // Parsing the body may change the language mode in our scope.
            language_mode = function_scope.language_mode();
            // Validate name and parameter names. We can do this only after parsing the
            // function, since the function can declare itself strict.
            self.check_function_name(language_mode, function_name, function_name_validity, function_name_location.p());
            if is_strict(language_mode) {
                self.check_strict_octal_literal(start_position, self.end_position());
            }
            if skippable_function {
                preparse_data_builder_scope.set_skippable_function(
                    function_scope,
                    formals.function_length,
                    self.get_last_info_id().wrapping_sub(function_literal_id),
                );
            }
        }
        if V8_FLAGS.log_function_events.to_value() {
            let ms = timer.elapsed().in_milliseconds_f();
            let event_name = c"preparse-resolution".p();
            // We might not always get a function name here. However, it can be easily
            // reconstructed from the script id and the byte range in the log processor.
            let mut name = Ptr::new(rt::EMPTY.as_ptr());
            let mut name_byte_length: usize = 0;
            let mut is_one_byte = true;
            let string = function_name.string;
            if !string.is_null() {
                name = string.raw_data().cast();
                name_byte_length = string.byte_length() as usize;
                is_one_byte = string.is_one_byte();
            }
            self.v8_file_logger.function_event_str(
                event_name,
                self.flags().script_id(),
                ms,
                function_scope.start_position(),
                function_scope.end_position(),
                name,
                name_byte_length,
                is_one_byte,
            );
        }
        // The scope of a function that isn't skippable is part of the data of the
        // function around it, if that one has data.
        if skippable_function || self.preparse_data_builder.is_null() {
            self.finish_inner_function(function_scope, function_start.p(), private_names_at_start, maybe_in_arrowhead);
        }
        PreParserExpression::default()
    }

    /// The next token is the arrow.
    pub unsafe fn parse_arrow_function_literal(
        &self,
        parameters: Ptr<PreParserFormalParameters>,
        function_literal_id: i32,
        could_be_immediately_invoked: bool,
    ) -> PreParserExpression {
        // Only arrow functions with a block as their body can be skipped, see also
        // Parser::can_skip_inner_arrow_function. A line terminator in front of the arrow
        // is an error.
        if could_be_immediately_invoked
            || !parameters.is_simple
            || !matches!(self.peek(), TokenValue::Arrow)
            || self.scanner().has_line_terminator_before_next()
            || !matches!(self.peek_ahead(), TokenValue::LeftBrace)
        {
            return <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory>>::parse_arrow_function_literal(
                self,
                parameters,
                function_literal_id,
                could_be_immediately_invoked,
            );
        }
        if (!self.parallel_preparser.is_null() || !self.scout.is_null())
            && self.skip_arrow_function_of_other_thread(parameters)
        {
            return PreParserExpression::default();
        }
        let function_scope = parameters.scope;
        let maybe_in_arrowhead = self.maybe_parsing_arrowhead();
        let body_start = self.zone().snapshot();
        let private_names_at_start = self.private_name_count;
        let result: PreParserExpression;
        {
            rt::scoped!(DataGatheringScope, preparse_data_builder_scope = DataGatheringScope::new(self.p()));
            let skippable_function = !self.preparse_data_builder.is_null();
            if skippable_function {
                preparse_data_builder_scope.start(function_scope);
            }
            result = <ParserBase<Self, PreParserFuncNameInferrer, PreParserFactory>>::parse_arrow_function_literal(
                self,
                parameters,
                function_literal_id,
                could_be_immediately_invoked,
            );
            if skippable_function {
                // Nobody asks for the length: whoever skips the function knows its head.
                preparse_data_builder_scope.set_skippable_function(
                    function_scope,
                    function_scope.num_parameters(),
                    self.get_last_info_id().wrapping_sub(function_literal_id),
                );
            }
        }
        self.finish_inner_function(function_scope, body_start.p(), private_names_at_start, maybe_in_arrowhead);
        result
    }

    /// Called at the end of a function inside of the function that is preparsed, if
    /// nothing but the names of its free variables is needed from it any more.
    /// Gives the memory back that the zone needed since {function_start}.
    pub unsafe fn finish_inner_function(
        &self,
        function_scope: Ptr<DeclarationScope>,
        function_start: Ptr<ZoneSnapshot>,
        private_names_at_start: i32,
        maybe_in_arrowhead: bool,
    ) {
        if self.has_error() {
            return;
        }
        // Scope::lookup_sloppy_eval has to see the variables outside of the function.
        if function_scope.sloppy_eval_can_extend_vars() {
            return;
        }
        let outer_scope = function_scope.outer_scope();
        // If this turns out to be in the head of an arrow function, the scope of that
        // function has to learn about the eval call, see Scope::Snapshot::reparent.
        if maybe_in_arrowhead && function_scope.inner_scope_calls_eval() {
            return;
        }
        // In the heritage of a class, Scope::finalize_block_scope can still change what
        // is saved about the function.
        let mut scope = function_scope.cast::<Scope>();
        loop {
            if scope.private_name_lookup_skips_outer_class() {
                return;
            }
            if scope.is_function_scope() && scope != function_scope.cast() {
                break;
            }
            if scope.is_script_scope() || scope.is_module_scope() {
                break;
            }
            scope = scope.outer_scope();
        }
        function_scope.analyze_inner_function(self.free_variables.p(), self.preparse_data_buffer.p(), self.main_zone());
        // The class around the function has a list of all private names that aren't
        // resolved yet. Tests let the PreParser use a zone that also has the names.
        if self.private_name_count == private_names_at_start && self.zone() != self.main_zone() {
            function_start.restore(self.zone());
        }
        self.free_variables.move_to_scope(outer_scope, self.factory().ast_node_factory(), maybe_in_arrowhead);
    }

    /// For pre_parse_function: the scope of the function, once the scanner is where
    /// it can go on. Returns nullptr if there is an error, or if the source ends
    /// early.
    pub unsafe fn start_function(
        &self,
        function: Ptr<PreparsedFunction>,
        outer_scope: Ptr<ClassScope>,
    ) -> Ptr<DeclarationScope> {
        let function_scope = self.zone().make_declaration_scope_scope(
            self.zone(),
            outer_scope.cast(),
            ScopeType::FUNCTION_SCOPE,
            function.start.kind,
        );
        function_scope.declare_default_function_variables(self.ast_value_factory());
        function_scope.set_language_mode(function.start.language_mode);
        function_scope.set_start_position(function.start.position);
        if self.check(TokenValue::LeftParen) { function_scope } else { Ptr::null() }
    }

    pub unsafe fn start_arrow_function(
        &self,
        function: Ptr<PreparsedFunction>,
        outer_scope: Ptr<ClassScope>,
    ) -> Ptr<DeclarationScope> {
        let script_scope = outer_scope.outer_scope().as_declaration_scope_mut();
        script_scope.set_language_mode(function.start.language_mode);
        outer_scope.set_language_mode(function.start.language_mode);
        // The head is an expression until the arrow comes. That declares the
        // parameters.
        rt::object!(
            ParserBaseFunctionState<Self>,
            function_state =
                <ParserBaseFunctionState<Self>>::construct(self.function_state.p(), self.scope.p(), script_scope)
        );
        let _block_state = rt::scoped(ParserBaseBlockState::<Self>::new(self.scope.p(), outer_scope.cast()));
        rt::object!(
            ExpressionParsingScope<ParserTypesPreParser>,
            expression_scope = <ExpressionParsingScope<ParserTypesPreParser>>::construct::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(self.p(), ExpressionScopeScopeType::Expression)
        );
        self.parse_conditional_expression::<PreParserExpression>();
        expression_scope.validate_expression();
        let function_scope = self.take_next_arrow_function_scope();
        if self.has_error() || function_scope.is_null() || !self.check(TokenValue::Arrow) {
            return Ptr::null();
        }
        rt::dcheck!(function_scope.function_kind() == function.start.kind);
        rt::dcheck!(function_scope.has_simple_parameters());
        function_scope.set_start_position(function.start.position);
        function_scope
    }

    /// Preparses a function without knowing anything about the scopes around it.
    /// The scanner can be anywhere. Returns false if it has to be done where they
    /// are known, because of an error or something else that is rare.
    pub unsafe fn pre_parse_function(&self, function: Ptr<PreparsedFunction>) -> bool {
        // If the function needs something from the scopes around it, it ends up here.
        let script_scope = self.new_script_scope(REPLMode::No);
        let class_scope = self.new_class_scope(script_scope.cast(), true);
        let name: Ptr<AstRawString> =
            if function.name.is_null() { Ptr::null() } else { self.ast_value_factory().copy(function.name) };
        let mut use_counts: [i32; UseCounterFeature::UseCounterFeatureCount as usize] =
            [0; UseCounterFeature::UseCounterFeatureCount as usize];
        self.set_allow_eval_cache(true);
        self.scanner().forget_special_comments();
        self.scanner().seek_next(function.start.position as usize);
        let function_scope: Ptr<DeclarationScope> = if function_kind::is_arrow_function(function.start.kind) {
            self.start_arrow_function(function, class_scope)
        } else {
            self.start_function(function, class_scope)
        };
        // The source ends early when nobody needs the result any more.
        if function_scope.is_null() {
            return false;
        }
        let function_literal_id: i32 = 0;
        function.m().produced_preparse_data = Ptr::null();
        let result = self.pre_parse_function_i32(
            function_literal_id,
            name,
            function.start.kind,
            function.start.syntax_kind,
            function_scope,
            use_counts.p().cast(),
            function.produced_preparse_data.p(),
        );
        if !matches!(result, PreParseResult::PreParseSuccess)
            || self.has_error()
            || self.pending_error_handler().has_pending_warnings()
        {
            return false;
        }
        // Scopes outside have to know about calls of eval, and the scanner of the
        // program about these comments.
        if class_scope.inner_scope_calls_eval() || self.scanner().has_special_comments() {
            return false;
        }
        function_scope.set_end_position(self.log.end());
        function_scope.analyze_inner_function(self.free_variables.p(), self.preparse_data_buffer.p(), self.main_zone());
        function.m().free_variables = self.free_variables.move_to(self.main_zone());
        let private_names = class_scope.unresolved_private_names();
        if !private_names.is_null() {
            let begin = private_names.begin_mut_variable_proxy();
            let end = private_names.end_mut();
            while !begin.eq(end) {
                let proxy = *begin.deref();
                self.free_variables.add(proxy);
                begin.inc();
            }
            function.m().private_names = self.free_variables.move_to(self.main_zone());
        }
        rt::scoped!(vector<UseCounterFeature, allocator<UseCounterFeature>>, use_counters = vector::<UseCounterFeature, allocator<UseCounterFeature>>::new());
        for i in 0..UseCounterFeature::UseCounterFeatureCount as i32 {
            if *use_counts.p().cast::<i32>().offset(i as isize) == 0 {
                continue;
            }
            use_counters.push_back_move(UseCounterFeature::from_raw(i as u32));
        }
        function.m().use_counters = self.main_zone().clone_vector(vector_of_vector_2(use_counters.p())).to_vector();
        function.m().language_mode = function_scope.language_mode();
        function.m().uses_outer_this = function_scope.uses_outer_this();
        function.m().uses_super_property = function_scope.uses_super_property();
        function.m().needs_private_name_context_chain_recalc = function_scope.needs_private_name_context_chain_recalc();
        function.m().allow_eval_cache = self.allow_eval_cache();
        function.m().end_position = self.log.end();
        // Nobody asks for these of an arrow function: who skips one knows its head.
        let is_arrow_function = function_scope.is_arrow_scope();
        function.m().num_parameters = function_scope.num_parameters();
        function.m().function_length =
            if is_arrow_function { function.num_parameters } else { self.log.function_length() };
        function.m().num_inner_infos = self.log.num_inner_infos();
        function.m().preparse_data_builder = function_scope.preparse_data_builder();
        rt::dcheck!(!!is_arrow_function || function.num_parameters == self.log.num_parameters());
        function.preparse_data_builder.set_skippable_function(
            function_scope,
            function.function_length,
            function.num_inner_infos,
        );
        true
    }

    /// Preparses the program, but leaves most functions to {scout}.
    pub unsafe fn find_functions(&self, scout: Ptr<FunctionScout>, language_mode: LanguageMode) {
        rt::dcheck!(self.scope.is_null());
        let mut scope = self.new_script_scope(REPLMode::No);
        if self.flags().is_module() {
            scope = self.new_module_scope(scope).cast();
        }
        if is_strict(language_mode) {
            scope.set_language_mode(language_mode);
        }
        self.m().scout = scout;
        rt::object!(
            ParserBaseFunctionState<Self>,
            top_scope = <ParserBaseFunctionState<Self>>::construct(self.function_state.p(), self.scope.p(), scope)
        );
        self.m().original_scope = self.scope;
        let mut body = PreParserScopedStatementList::new(self.pointer_buffer());
        self.parse_statement_list(body.p(), TokenValue::Eos);
        self.m().original_scope = Ptr::null();
        self.m().scout = Ptr::null();
    }

    /// Whether another thread preparses, or has preparsed, the next function,
    /// which the parser is then past.
    pub unsafe fn skip_function_of_other_thread(
        &self,
        function_name: Ptr<PreParserIdentifier>,
        function_name_location: Ptr<ScannerLocation>,
        function_name_validity: FunctionNameValidity,
        kind: FunctionKind,
        function_syntax_kind: FunctionSyntaxKind,
        language_mode: LanguageMode,
    ) -> bool {
        if self.function_state.next_function_is_likely_called() {
            return false;
        }
        if !matches!(self.peek(), TokenValue::LeftParen) {
            return false;
        }
        let start = PreparsedFunctionStart {
            position: self.peek_position(),
            kind,
            syntax_kind: function_syntax_kind,
            language_mode,
        };
        if !self.scout.is_null() {
            return self.skip_function_left_by_scout(self.scout.leave(start.p(), function_name.string, start.position));
        }
        let function = self.parallel_preparser.find(start.p(), function_name.string);
        if function.is_null() || !function.fits_into(self.scope()) {
            return false;
        }
        // This has to leave everything as parse_function_literal does.
        self.function_state.skip_function();
        self.function_state.record_function_or_eval_call();
        self.get_next_info_id();
        self.consume(TokenValue::LeftParen);
        self.use_result_of_other_thread(function);
        self.scanner().seek_forward(function.end_position.wrapping_sub(1));
        self.expect(TokenValue::RightBrace);
        self.check_function_name(
            function.language_mode,
            *function_name,
            function_name_validity,
            function_name_location,
        );
        true
    }

    /// The same for an arrow function, when the next token is the arrow.
    pub unsafe fn skip_arrow_function_of_other_thread(&self, parameters: Ptr<PreParserFormalParameters>) -> bool {
        let function_scope = parameters.scope;
        let start = PreparsedFunctionStart {
            position: function_scope.start_position(),
            kind: function_scope.function_kind(),
            syntax_kind: FunctionSyntaxKind::AnonymousExpression,
            language_mode: self.language_mode(),
        };
        if !self.scout.is_null() {
            return self.skip_function_left_by_scout(self.scout.leave(
                start.p(),
                Ptr::null(),
                self.scanner().peek_ahead_location().beg_pos,
            ));
        }
        let function = self.parallel_preparser.find(start.p(), Ptr::null());
        if function.is_null() || !function.fits_into(self.scope()) {
            return false;
        }
        // This has to leave everything as parse_arrow_function_literal does.
        self.function_state.skip_function();
        self.consume(TokenValue::Arrow);
        if function.uses_outer_this {
            function_scope.record_outer_this_usage();
        }
        self.scope().remove_inner_scope(function_scope.cast());
        self.use_result_of_other_thread(function);
        self.scanner().seek_forward(function.end_position.wrapping_sub(1));
        self.expect(TokenValue::RightBrace);
        // The function can declare itself strict.
        self.validate_formal_parameters(function.language_mode, parameters, false);
        true
    }

    pub unsafe fn skip_methods(&self, max_count: i32, has_extends: bool) -> i32 {
        // A static block can have ended with an error. Then the scanner is at the end
        // of the source.
        if self.has_error() {
            return 0;
        }
        let start_position = self.peek_position();
        if !self.scout.is_null() {
            let end_position = self.scout.leave_methods(start_position, has_extends);
            if end_position == start_position {
                return 0;
            }
            self.skip_function_left_by_scout(end_position);
            return 1;
        }
        if self.function_state.next_function_is_likely_called() {
            return 0;
        }
        let mut count: i32 = 0;
        let mut position = start_position;
        while count < max_count {
            let head = self.parallel_preparser.read_method_head(position);
            // There can be only one constructor. The parser looks after that.
            if !head.base.has_value() || head.is_constructor {
                break;
            }
            let function = self.parallel_preparser.find(
                Ptr::to(&mut PreparsedFunctionStart {
                    position: head.position,
                    kind: head.kind,
                    syntax_kind: FunctionSyntaxKind::AccessorOrMethod,
                    language_mode: LanguageMode::Strict,
                }),
                Ptr::null(),
            );
            if function.is_null() || !function.fits_into(self.scope()) {
                break;
            }
            // This has to leave everything as parse_class_property_definition does.
            self.function_state.skip_function();
            self.function_state.record_function_or_eval_call();
            self.get_next_info_id();
            self.use_result_of_other_thread(function);
            position = function.end_position;
            count += 1;
        }
        if count != 0 {
            self.scanner().seek_next(position.wrapping_sub(1) as usize);
            self.expect(TokenValue::RightBrace);
        }
        count
    }

    /// Goes past a function that the scout has left to other threads. Returns
    /// false if it didn't, so if {end_position} is 0.
    pub unsafe fn skip_function_left_by_scout(&self, end_position: i32) -> bool {
        if end_position == 0 {
            return false;
        }
        self.function_state.skip_function();
        // If the scout is wrong, this can also be in front of the next token, in a
        // HTML comment. seek_forward can't go there.
        self.scanner().seek_next(end_position.wrapping_sub(1) as usize);
        self.expect(TokenValue::RightBrace);
        true
    }

    /// Brings to the scopes around the function what they have to know about it.
    pub unsafe fn use_result_of_other_thread(&self, function: Ptr<PreparsedFunction>) {
        self.skip_infos(function.num_inner_infos);
        if function.uses_super_property {
            // DCHECK(scope()->is_home_object_scope());
            self.scope().set_needs_home_object();
        }
        if function.needs_private_name_context_chain_recalc {
            self.scope().get_closure_scope_mut().record_needs_private_name_context_chain_recalc();
        }
        if !function.allow_eval_cache {
            self.set_allow_eval_cache(false);
        }
        for feature in rt::values(function.use_counters.begin(), function.use_counters.end()) {
            self.count_usage(feature);
        }
        if !self.preparse_data_builder.is_null() {
            self.preparse_data_builder.add_skippable_function(function.preparse_data_builder);
        }
        self.scope().set_has_removed_inner_function();
        if !function.private_names.empty() {
            rt::local!(private_name_scope_iter = PrivateNameScopeIterator::construct(self.scope()));
            for reference in rt::each(function.private_names.begin(), function.private_names.end()) {
                private_name_scope_iter.add_unresolved_private_name(
                    self.new_raw_variable(self.ast_value_factory().copy(reference.name), reference.position),
                );
                self.m().private_name_count = self.private_name_count.wrapping_add(1);
            }
        }
        for reference in rt::each(function.free_variables.begin(), function.free_variables.end()) {
            self.free_variables.add_free_variables_reference(FreeVariablesReference {
                name: self.ast_value_factory().copy(reference.name),
                position: reference.position,
                is_assigned: reference.is_assigned,
            });
        }
        self.free_variables.move_to_scope(
            self.scope(),
            self.factory().ast_node_factory(),
            self.maybe_parsing_arrowhead(),
        );
    }

    pub unsafe fn parse_statement_list_and_log_function(
        &self,
        function_literal_id: i32,
        formals: Ptr<PreParserFormalParameters>,
    ) {
        let mut body = PreParserScopedStatementList::new(self.pointer_buffer());
        self.parse_statement_list(body.p(), TokenValue::RightBrace);
        // Position right after terminal '}'.
        // DCHECK_IMPLIES(!has_error(), scanner()->peek() == Token::RightBrace);
        let body_end = self.scanner().peek_location().end_pos;
        // DCHECK_EQ(this->scope()->is_function_scope(), formals->is_simple);
        self.log.log_function(
            body_end,
            formals.num_parameters(),
            formals.function_length,
            self.get_last_info_id().wrapping_sub(function_literal_id),
        );
    }

    // DCHECK(!parameters.is_simple);
    // DCHECK(scope()->is_function_scope());
    pub unsafe fn build_parameter_initialization_block(
        &self,
        parameters: Ptr<PreParserFormalParameters>,
    ) -> PreParserBlock {
        PreParserBlock::default()
    }

    pub unsafe fn identifier_equals(&self, identifier: Ptr<PreParserIdentifier>, other: Ptr<AstRawString>) -> bool {
        identifier.string == other
    }
}

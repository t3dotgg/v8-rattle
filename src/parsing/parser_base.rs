// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/parser-base.h

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_isolate::UseCounterFeature;
use crate::include::v8_maybe::Destroy;
use crate::lib::memory::{UniquePtrBlockState, UniquePtrBlockState_2, allocator};
use crate::lib::optional::{
    OptionalAllowReindexScope, OptionalMoveBaseBlockState, OptionalMoveBaseBlockState_2, optional, optional_2,
};
use crate::lib::string::{add_str, string};
use crate::lib::vector::{
    VectorDeclarationParsingResultDeclaration, VectorDeclarationParsingResultDeclaration_2, VectorVariableProxy, vector,
};
use crate::src::ast::ast;
use crate::src::ast::ast::{
    AstNode, Block, BreakableStatement, Call, CaseClause, ClassLiteralProperty, ClassLiteralPropertyKind,
    ClassLiteralStaticElement, Declaration, DoWhileStatement, EagerCompileHint, Expression, ForEachStatement,
    ForStatement, FunctionLiteral, IterationStatement, IteratorType, LiteralProperty, ObjectLiteralProperty,
    ObjectLiteralPropertyKind, OnAbruptResume, ParameterFlag, ReturnStatement, Statement, SwitchStatement,
    VariableProxy, VisitMode, WhileStatement,
};
use crate::src::ast::ast_function_literal_id_reindexer::AllowReindexScope;
use crate::src::ast::ast_source_ranges::SourceRange;
use crate::src::ast::ast_value_factory::{AstRawString, AstValueFactory};
use crate::src::ast::modules::SourceTextModuleDescriptor;
use crate::src::ast::scopes::{
    ClassScope, DeclarationScope, HeritageParsingScope, ModuleScope, PrivateNameScopeIterator, Scope, ScopeSnapshot,
};
use crate::src::ast::variables::{ForceHoleInitializationFlag, Variable};
use crate::src::base::bit_field::BitField;
use crate::src::base::bounds::{is_in_range_parse_property_kind, is_in_range_token_value};
use crate::src::base::flags::{Flags, ParseFunctionFlags, bitand_4};
use crate::src::base::logging::{check, unreachable};
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::pointer_with_payload::{PointerWithPayload, PointerWithPayloadFunctionState};
use crate::src::base::strong_alias::InferName;
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    FUNCTION_LITERAL_ID_TOP_LEVEL, InitializationFlag, IsStaticFlag, LanguageMode, MAX_INT, NO_SOURCE_POSITION,
    ParsingWhileDebugging, REPLMode, ScopeType, VariableKind, VariableMode, immutable_lexical_variable_mode_to_string,
    is_immutable_lexical_variable_mode, is_lexical_variable_mode, is_sloppy, is_strict,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::flags::flags::V8_FLAGS;
use crate::src::handles::handles::New;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::code::Code;
use crate::src::objects::function_kind::{
    FunctionKind, is_accessor_function, is_arrow_function, is_async_function, is_async_generator_function,
    is_class_constructor, is_class_static_initializer_function, is_concise_method, is_derived_constructor,
    is_generator_function, is_getter_function, is_module, is_resumable_function, is_setter_function,
};
use crate::src::objects::function_syntax_kind::FunctionSyntaxKind;
use crate::src::parsing::expression_scope;
use crate::src::parsing::expression_scope::{
    AccumulationScope, ArrowHeadParsingScope, ExpressionParsingScope, ExpressionScope, ExpressionScopeScopeType,
    VariableDeclarationParsingScope,
};
use crate::src::parsing::func_name_inferrer::{FuncNameInferrer, FuncNameInferrerState};
use crate::src::parsing::parse_info::UnoptimizedCompileFlags;
use crate::src::parsing::parser::{Parser, ParserFormalParameters, ParserTypesParser};
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::src::parsing::preparse_data::ProducedPreparseData;
use crate::src::parsing::preparser::{
    ParserTypesPreParser, PreParser, PreParserBlock, PreParserExpression, PreParserExpressionList, PreParserFactory,
    PreParserFormalParameters, PreParserFuncNameInferrer, PreParserIdentifier, PreParserPropertyList,
    PreParserScopedStatementList, PreParserSourceRange, PreParserStatement,
};
use crate::src::parsing::scanner::{Scanner, ScannerLocation};
use crate::src::parsing::token::{Token, TokenValue};
use crate::src::regexp::regexp::RegExp;
use crate::src::regexp::regexp_error::{Error, error_is_stack_overflow, error_string};
use crate::src::utils::scoped_list::{ScopedList, ScopedListVariableProxy};
use crate::src::utils::utils::get_current_stack_position;
use crate::src::zone::zone::{Zone, ZoneScope};
use crate::src::zone::zone_containers::IntVector;
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::libc__::src::src::string::to_string;

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FunctionNameValidity {
    FunctionNameIsStrictReserved,
    SkipFunctionNameCheck,
    FunctionNameValidityUnknown,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AllowLabelledFunctionStatement {
    AllowLabelledFunctionStatement,
    DisallowLabelledFunctionStatement,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ParsingArrowHeadFlag {
    CertainlyNotArrowHead,
    MaybeArrowHead,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ParseFunctionFlag {
    IsNormal = 0,
    IsGenerator = 1 << 0,
    IsAsync = 1 << 1,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FormalParametersBase {
    pub scope: *mut DeclarationScope,
    pub has_rest: bool,
    pub is_simple: bool,
    pub function_length: i32,
    pub arity: i32,
}

impl FormalParametersBase {
    #[inline]
    pub unsafe fn new(scope: *mut DeclarationScope) -> Self {
        Self { scope, has_rest: false, is_simple: true, function_length: 0, arity: 0 }
    }

    #[inline]
    pub unsafe fn num_parameters(this: *const Self) -> i32 {
        // Don't include the rest parameter into the function's formal parameter
        // count (esp. the SharedFunctionInfo::internal_formal_parameter_count,
        // which says whether we need to create an inlined arguments frame).
        (*this).arity.wrapping_sub((*this).has_rest as i32)
    }

    #[inline]
    pub unsafe fn update_arity_and_function_length(this: *mut Self, is_optional: bool, is_rest: bool) {
        if !is_optional && !is_rest && (*this).function_length == (*this).arity {
            (*this).function_length = (*this).function_length.wrapping_add(1);
        }
        (*this).arity = (*this).arity.wrapping_add(1);
    }
}

/// Stack-allocated scope to collect source ranges from the parser.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceRangeScope {
    pub scanner: *const Scanner,
    pub range: *mut SourceRange,
}

impl SourceRangeScope {
    #[inline]
    pub unsafe fn new(scanner: *const Scanner, range: *mut SourceRange) -> Self {
        let this = Self { scanner, range };
        (*this.range).start = (*Scanner::peek_location(scanner)).beg_pos;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).range).end = (*Scanner::location((*this).scanner)).end_pos; }
}

impl rt::Destroy for SourceRangeScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourceRangeScope) { SourceRangeScope::destroy(this) }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ParsePropertyKind {
    AutoAccessorClassField,
    AccessorGetter,
    AccessorSetter,
    Value,
    Shorthand,
    Assign,
    Method,
    ClassField,
    ShorthandOrClassField,
    Spread,
    NotSet,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserBase<
    Impl,
    T = PreParserFuncNameInferrer,
    U = ast::AstNodeFactory,
    V = ParserTypesParser,
    W = PreParserFormalParameters,
    X = PreParserStatement,
> {
    // Parser base's protected field members.
    /// Scope stack.
    pub scope: *mut Scope,
    /// Stack of scopes for object literals we're currently parsing.
    pub object_literal_scope: *mut Scope,
    /// The top scope for the current parsing item.
    pub original_scope: *mut Scope,
    /// Function state stack.
    pub function_state: *mut ParserBaseFunctionState<Impl, X>,
    pub fni: T,
    /// Not owned.
    pub ast_value_factory: *mut AstValueFactory,
    pub ast_node_factory: U,
    pub max_drift: i32,
    pub runtime_call_stats: *mut RuntimeCallStats,
    pub v8_file_logger: *mut V8FileLogger,
    pub parsing_on_main_thread: bool,
    pub stack_limit: usize,
    pub pending_error_handler: *mut PendingCompilationErrorHandler,
    pub zone: *mut Zone,
    pub expression_scope: *mut ExpressionScope<V, Impl>,
    pub pointer_buffer: vector<*mut rt::c_void, allocator<*mut rt::c_void>>,
    pub variable_buffer: VectorVariableProxy,
    pub scanner: *mut Scanner,
    pub flags: UnoptimizedCompileFlags,
    pub info_id: i32,
    pub bits: u8,
    pub default_eager_compile_hint: EagerCompileHint,
    pub compile_hints_magic_enabled: bool,
    pub compile_hints_per_function_magic_enabled: bool,
    pub parameters: *mut W,
    pub next_arrow_function_info: NextArrowFunctionInfo<Impl>,
    /// The position of the token following the start parenthesis in the production
    /// PrimaryExpression :: '(' Expression ')'
    pub position_after_last_primary_expression_open_parenthesis: i32,
    pub accept_in: bool,
    pub allow_eval_cache: bool,
    pub _of: std::marker::PhantomData<V>,
}

impl<Impl: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ParserBase<Impl, T, U, V, W, X> {
    #[inline(always)]
    pub unsafe fn has_module_in_scope_chain_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_module_in_scope_chain_bits(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 0, 1, value as u8)
    }
}

pub type ParserBaseParser = ParserBase<
    Parser,
    FuncNameInferrer,
    ast::AstNodeFactory,
    ParserTypesParser,
    ParserFormalParameters,
    *mut BreakableStatement,
>;

impl ParserBaseParser {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorVariableProxy::destroy(&raw mut (*this).variable_buffer);
        vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::destroy(&raw mut (*this).pointer_buffer);
        FuncNameInferrer::destroy(&raw mut (*this).fni);
    }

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
        compile_hints_magic_enabled: bool,
        compile_hints_per_function_magic_enabled: bool,
    ) {
        (*this).scope = std::ptr::null_mut::<Scope>();
        (*this).object_literal_scope = std::ptr::null_mut::<Scope>();
        (*this).original_scope = std::ptr::null_mut::<Scope>();
        (*this).function_state = std::ptr::null_mut::<ParserBaseFunctionState<Parser, *mut BreakableStatement>>();
        FuncNameInferrer::construct(&raw mut (*this).fni, ast_value_factory);
        (*this).ast_value_factory = ast_value_factory;
        (*this).ast_node_factory = ast::AstNodeFactory::new(ast_value_factory, zone);
        (*this).max_drift = 0;
        (*this).runtime_call_stats = runtime_call_stats;
        (*this).v8_file_logger = v8_file_logger;
        (*this).parsing_on_main_thread = parsing_on_main_thread;
        (*this).stack_limit = stack_limit;
        (*this).pending_error_handler = pending_error_handler;
        (*this).zone = zone;
        (*this).expression_scope = std::ptr::null_mut::<ExpressionScope<ParserTypesParser, Parser>>();
        (*this).pointer_buffer = vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::new();
        (*this).variable_buffer = VectorVariableProxy::new();
        (*this).scanner = scanner;
        (*this).flags = flags;
        (*this).info_id = 0;
        (*this).bits = 0;
        (*this).set_has_module_in_scope_chain_bits((*this).flags.is_module());
        (*this).default_eager_compile_hint = EagerCompileHint::ShouldLazyCompile;
        (*this).compile_hints_magic_enabled = compile_hints_magic_enabled;
        (*this).compile_hints_per_function_magic_enabled = compile_hints_per_function_magic_enabled;
        (*this).next_arrow_function_info = NextArrowFunctionInfo::<Parser>::new();
        (*this).position_after_last_primary_expression_open_parenthesis = -1;
        (*this).accept_in = true;
        (*this).allow_eval_cache = true;
        vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::reserve(&raw mut (*this).pointer_buffer, 32);
        VectorVariableProxy::reserve(&raw mut (*this).variable_buffer, 32);
    }

    #[inline]
    pub unsafe fn set_default_eager_compile_hint(this: *mut Self, eager_compile_hint: EagerCompileHint) {
        (*this).default_eager_compile_hint = eager_compile_hint;
    }

    #[inline]
    pub unsafe fn default_eager_compile_hint(this: *const Self) -> EagerCompileHint {
        (*this).default_eager_compile_hint
    }

    #[inline]
    pub unsafe fn skip_infos(this: *mut Self, delta: i32) { (*this).info_id = (*this).info_id.wrapping_add(delta); }

    #[inline]
    pub unsafe fn lookup_break_target(this: *mut Self, label: *const AstRawString) -> *mut BreakableStatement {
        let anonymous = Parser::is_null_ast_raw_string(label);
        let mut t = Self::target_stack(this) as *const ParserBaseTarget<Parser, *mut BreakableStatement>;
        while !t.is_null() {
            if (anonymous && ParserBaseTarget::<Parser, *mut BreakableStatement>::is_target_for_anonymous(t))
                || (!anonymous
                    && Self::contains_label(
                        this,
                        ParserBaseTarget::<Parser, *mut BreakableStatement>::labels(t),
                        Parser::get_raw_name_from_identifier(Self::impl_(this), label),
                    ))
            {
                return ParserBaseTarget::<Parser, *mut BreakableStatement>::statement(t);
            }
            t = ParserBaseTarget::<Parser, *mut BreakableStatement>::previous(t);
        }
        std::ptr::null_mut::<BreakableStatement>()
    }

    #[inline]
    pub unsafe fn lookup_continue_target(this: *mut Self, label: *const AstRawString) -> *mut IterationStatement {
        let anonymous = Parser::is_null_ast_raw_string(label);
        let mut t = Self::target_stack(this) as *const ParserBaseTarget<Parser, *mut BreakableStatement>;
        while !t.is_null() {
            'next: {
                if !ParserBaseTarget::<Parser, *mut BreakableStatement>::is_iteration(t) {
                    break 'next;
                }
                if anonymous
                    || Self::contains_label(
                        this,
                        ParserBaseTarget::<Parser, *mut BreakableStatement>::own_labels(t),
                        Parser::get_raw_name_from_identifier(Self::impl_(this), label),
                    )
                {
                    return Parser::as_iteration_statement(
                        Self::impl_(this),
                        ParserBaseTarget::<Parser, *mut BreakableStatement>::statement(t),
                    );
                }
            }
            t = ParserBaseTarget::<Parser, *mut BreakableStatement>::previous(t);
        }
        std::ptr::null_mut::<IterationStatement>()
    }

    #[inline]
    pub unsafe fn new_eval_scope(this: *const Self, parent: *mut Scope) -> *mut DeclarationScope {
        Zone::make_declaration_scope_scope(
            Self::zone(this),
            Self::zone(this),
            parent,
            ScopeType::EVAL_SCOPE,
            FunctionKind::NormalFunction,
        )
    }

    #[inline(always)]
    pub unsafe fn get_closure_scope(this: *const Self) -> *mut DeclarationScope {
        Scope::get_closure_scope_mut(Self::scope(this))
    }

    #[inline]
    pub unsafe fn new_unresolved(this: *mut Self, name: *const AstRawString) -> *mut VariableProxy {
        Scope::new_unresolved(
            Self::scope(this),
            ast::AstNodeFactory::ast_node_factory(Self::factory(this)),
            name,
            (*Scanner::location(Self::scanner(this))).beg_pos,
            VariableKind::NORMAL_VARIABLE,
        )
    }

    #[inline]
    pub unsafe fn new_unresolved_with_begin_pos(
        this: *mut Self,
        name: *const AstRawString,
        begin_pos: i32,
        kind: VariableKind,
    ) -> *mut VariableProxy {
        Scope::new_unresolved(
            Self::scope(this),
            ast::AstNodeFactory::ast_node_factory(Self::factory(this)),
            name,
            begin_pos,
            kind,
        )
    }

    /// Returns the position past the following semicolon (if it exists), and the
    /// position past the end of the current token otherwise.
    #[inline]
    pub unsafe fn position_after_semicolon(this: *mut Self) -> i32 {
        if matches!(Self::peek(this), TokenValue::Semicolon) {
            Self::peek_end_position(this)
        } else {
            Self::end_position(this)
        }
    }

    #[inline(never)]
    pub unsafe fn report_message_at_parser(
        this: *mut Self,
        source_location: ScannerLocation,
        message: MessageTemplate,
    ) {
        PendingCompilationErrorHandler::report_message_at(
            Self::pending_error_handler_mut(Self::impl_(this) as *mut Self),
            source_location.beg_pos,
            source_location.end_pos,
            message,
            std::ptr::null::<i8>(),
        );
        Scanner::set_parser_error(Self::scanner(this));
    }

    #[inline(never)]
    pub unsafe fn report_message_at_ast_raw_string(
        this: *mut Self,
        source_location: ScannerLocation,
        message: MessageTemplate,
        args: *const AstRawString,
        args_2: *const AstRawString,
        args_3: *const i8,
    ) {
        PendingCompilationErrorHandler::report_message_at_ast_raw_string_with_arg1_ast_raw_string(
            Self::pending_error_handler_mut(Self::impl_(this) as *mut Self),
            source_location.beg_pos,
            source_location.end_pos,
            message,
            args,
            args_2,
            args_3,
        );
        Scanner::set_parser_error(Self::scanner(this));
    }

    #[inline(always)]
    pub unsafe fn parse_identifier(this: *mut Self) -> *const AstRawString {
        Self::parse_identifier_with_function_kind::<*const AstRawString>(
            this,
            ParserBaseFunctionState::<Parser, *mut BreakableStatement>::kind((*this).function_state),
        )
    }

    #[inline]
    pub unsafe fn parse_statement(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
        Self::parse_statement_with_allow_function(
            this,
            labels,
            own_labels,
            AllowLabelledFunctionStatement::DisallowLabelledFunctionStatement,
        )
    }

    /// Convenience method which determines the type of return statement to emit
    /// depending on the current function type.
    #[inline]
    pub unsafe fn build_return_statement(
        this: *mut Self,
        mut expr: *mut Expression,
        pos: i32,
        end_pos: i32,
    ) -> *mut Statement {
        if Parser::is_null::<Expression>(expr) {
            expr =
                ast::AstNodeFactory::new_undefined_literal(Self::factory(this), NO_SOURCE_POSITION) as *mut Expression;
        } else if Self::is_async_generator(this) {
            // In async generators, if there is an explicit operand to the return
            // statement, await the operand.
            expr = &raw mut (*ast::AstNodeFactory::new_await(Self::factory(this), expr, NO_SOURCE_POSITION)).base.base;
            ParserBaseFunctionState::<Parser, *mut BreakableStatement>::add_suspend((*this).function_state);
        }
        if Self::is_async_function(this) {
            return &raw mut (*ast::AstNodeFactory::new_async_return_statement(
                Self::factory(this),
                expr,
                pos,
                end_pos,
            ))
            .base
            .base;
        }
        &raw mut (*ast::AstNodeFactory::new_return_statement(Self::factory(this), expr, pos, end_pos)).base.base
    }

    #[inline]
    pub unsafe fn module(this: *const Self) -> *mut SourceTextModuleDescriptor {
        ModuleScope::module(Scope::as_module_scope_mut(Self::scope(this)))
    }

    #[inline(always)]
    pub unsafe fn max_drift(this: *const Self) -> i32 { (*this).max_drift }

    #[inline]
    pub unsafe fn maybe_parsing_arrowhead(this: *const Self) -> bool {
        !(*this).expression_scope.is_null()
            && ExpressionScope::<ParserTypesParser, Parser>::has_possible_arrow_parameter_in_scope_chain(
                (*this).expression_scope,
            )
    }

    #[inline(never)]
    pub unsafe fn report_unexpected_token(this: *mut Self, token: TokenValue) {
        Parser::report_unexpected_token_at(
            Self::impl_(this),
            *Scanner::location((*this).scanner),
            token,
            MessageTemplate::UnexpectedToken,
        );
    }

    pub unsafe fn parse_property_or_private_property_name(
        this: *mut Self,
        is_property_access: bool,
    ) -> *mut Expression {
        let mut pos = Self::position(this);
        let next = Self::next(this);
        if !is_property_access {
            pos = Self::position(this);
        }
        let name: *const AstRawString;
        let key: *mut Expression;
        if Token::is_property_name(next) {
            name = Parser::get_symbol(Self::impl_(this));
            key = ast::AstNodeFactory::new_string_literal(Self::factory(this), name, pos) as *mut Expression;
        } else if matches!(next, TokenValue::PrivateName) {
            // In the case of a top level function, we completely skip
            // analysing it's scope, meaning, we don't have a chance to
            // resolve private names and find that they are not enclosed in a
            // class body.
            //
            // Here, we check if this is a new private name reference in a top
            // level function and throw an error if so.
            rt::local!(private_name_scope_iter = PrivateNameScopeIterator::construct(Self::scope(this)));
            // Parse the identifier so that we can display it in the error message
            name = Parser::get_identifier(Self::impl_(this));
            // In debug-evaluate, we relax the private name resolution to enable
            // evaluation of obj.#member outside the class bodies in top-level scopes.
            if PrivateNameScopeIterator::done(private_name_scope_iter)
                && !Self::is_extraordinary_private_name_access_allowed(this)
            {
                Self::report_message_at::<AstRawString>(
                    Self::impl_(this) as *mut Self,
                    ScannerLocation::with_b(pos, pos.wrapping_add(1)),
                    MessageTemplate::InvalidPrivateFieldResolution,
                    Parser::get_raw_name_from_identifier(Self::impl_(this), name),
                );
                return Parser::failure_expression(Self::impl_(this));
            }
            key = Parser::expression_from_private_name(Self::impl_(this), private_name_scope_iter, name, pos)
                as *mut Expression;
        } else {
            Self::report_unexpected_token(this, next);
            return Parser::failure_expression(Self::impl_(this));
        }
        if is_property_access {
            Parser::push_literal_name(Self::impl_(this), name);
        }
        key
    }

    pub unsafe fn parse_regexp_literal(this: *mut Self) -> *mut Expression {
        let pos = Self::peek_position(this);
        if !Scanner::scan_regexp_pattern(Self::scanner(this)) {
            Self::next(this);
            Self::report_message(this, MessageTemplate::UnterminatedRegExp);
            return Parser::failure_expression(Self::impl_(this));
        }
        let pattern = Self::get_next_symbol_for_regexp_literal(this);
        let mut flags = Scanner::scan_regexp_flags(Self::scanner(this));
        let flags_as_ast_raw_string = Self::get_next_symbol_for_regexp_literal(this);
        if !flags.base.base.base.base.base.has_value()
            || !Self::validate_regexp_flags(this, *optional::<Flags<i32, i32, i32>>::value_mut(&raw mut flags))
        {
            Self::next(this);
            Self::report_message(this, MessageTemplate::MalformedRegExpFlags);
            return Parser::failure_expression(Self::impl_(this));
        }
        Self::next(this);
        let mut regexp_error = Error::None;
        if !Self::validate_regexp_literal(
            this,
            pattern,
            *optional::<Flags<i32, i32, i32>>::value_mut(&raw mut flags),
            &raw mut regexp_error,
        ) {
            if error_is_stack_overflow(regexp_error) {
                Self::set_stack_overflow(this);
            }
            Self::report_message_ast_raw_string(
                this,
                MessageTemplate::MalformedRegExp,
                pattern,
                flags_as_ast_raw_string,
                error_string(regexp_error),
            );
            return Parser::failure_expression(Self::impl_(this));
        }
        &raw mut (*ast::AstNodeFactory::new_regexp_literal(
            Self::factory(this),
            pattern,
            (*optional::<Flags<i32, i32, i32>>::value_mut(&raw mut flags)).to_i32(),
            pos,
        ))
        .base
        .base
    }

    pub unsafe fn parse_binding_pattern(this: *mut Self) -> *mut Expression {
        // Pattern ::
        //   Identifier
        //   ArrayLiteral
        //   ObjectLiteral

        let beg_pos = Self::peek_position(this);
        let token = Self::peek(this);
        if Token::is_any_identifier(token) {
            let name = Self::parse_and_classify_identifier::<*const AstRawString>(this, Self::next(this));
            return Parser::expression_from_identifier(Self::impl_(this), name, beg_pos, InferName::new(true))
                as *mut Expression;
        }
        Self::check_stack_overflow(this);
        let result: *mut Expression = if matches!(token, TokenValue::LeftBracket) {
            Self::parse_array_literal(this)
        } else if matches!(token, TokenValue::LeftBrace) {
            Self::parse_object_literal(this)
        } else {
            Self::report_unexpected_token(this, Self::next(this));
            return Parser::failure_expression(Self::impl_(this));
        };
        result
    }

    pub unsafe fn parse_primary_expression(this: *mut Self) -> *mut Expression {
        Self::check_stack_overflow(this);
        // PrimaryExpression ::
        //   'this'
        //   'null'
        //   'true'
        //   'false'
        //   Identifier
        //   Number
        //   String
        //   ArrayLiteral
        //   ObjectLiteral
        //   RegExpLiteral
        //   ClassLiteral
        //   '(' Expression ')'
        //   TemplateLiteral
        //   do Block
        //   AsyncFunctionLiteral

        let mut beg_pos = Self::peek_position(this);
        let mut token = Self::peek(this);
        if Token::is_any_identifier(token) {
            Self::consume(this, token);
            let mut kind = FunctionKind::ArrowFunction;
            if matches!(token, TokenValue::Async) && !Scanner::has_line_terminator_before_next(Self::scanner(this)) {
                // async function ...
                if matches!(Self::peek(this), TokenValue::Function) {
                    return Self::parse_async_function_literal(this);
                }
                // async Identifier => ...
                if Self::peek_any_identifier(this) && matches!(Self::peek_ahead(this), TokenValue::Arrow) {
                    token = Self::next(this);
                    beg_pos = Self::position(this);
                    kind = FunctionKind::AsyncArrowFunction;
                }
            }
            if matches!(Self::peek(this), TokenValue::Arrow) {
                rt::object!(ArrowHeadParsingScope<ParserTypesParser, Parser>, parsing_scope = ArrowHeadParsingScope::<ParserTypesParser, Parser>::construct::<FuncNameInferrer, ast::AstNodeFactory, ParserFormalParameters, *mut BreakableStatement>(Self::impl_(this), kind, Self::peek_next_info_id(this)));
                let name = Self::parse_and_classify_identifier::<*const AstRawString>(this, token);
                Self::classify_parameter::<*const AstRawString>(this, name, beg_pos, Self::end_position(this));
                let result = Parser::expression_from_identifier(Self::impl_(this), name, beg_pos, InferName::new(false))
                    as *mut Expression;
                ExpressionParsingScope::<ParserTypesParser, Parser>::set_initializers(
                    parsing_scope as *mut ExpressionParsingScope<ParserTypesParser, Parser>,
                    0,
                    Self::peek_position(this),
                );
                (*this).next_arrow_function_info.scope =
                    ArrowHeadParsingScope::<ParserTypesParser, Parser>::validate_and_create_scope(parsing_scope);
                (*this).next_arrow_function_info.function_literal_id =
                    ArrowHeadParsingScope::<ParserTypesParser, Parser>::function_literal_id(parsing_scope);
                (*this).next_arrow_function_info.could_be_immediately_invoked =
                    (*this).position_after_last_primary_expression_open_parenthesis == beg_pos;
                return result;
            }
            let name = Self::parse_and_classify_identifier::<*const AstRawString>(this, token);
            return Parser::expression_from_identifier(Self::impl_(this), name, beg_pos, InferName::new(true))
                as *mut Expression;
        }
        if Token::is_literal(token) {
            return Parser::expression_from_literal(Self::impl_(this), Self::next(this), beg_pos);
        }
        match token {
            TokenValue::New => return Self::parse_member_with_present_new_prefixes_expression(this),
            TokenValue::This => {
                Self::consume(this, TokenValue::This);
                // Not necessary for this.x, this.x(), this?.x and this?.x() to
                // store the source position for ThisExpression.
                if matches!(Self::peek(this), TokenValue::Period)
                    || matches!(Self::peek(this), TokenValue::QuestionPeriod)
                {
                    return Parser::this_expression(Self::impl_(this)) as *mut Expression;
                }
                return Parser::new_this_expression(Self::impl_(this), beg_pos) as *mut Expression;
            }
            TokenValue::AssignDiv | TokenValue::Div => return Self::parse_regexp_literal(this),
            TokenValue::Function => return Self::parse_function_expression(this),
            TokenValue::Super => return Self::parse_super_expression(this),
            TokenValue::Import => return Self::parse_import_expressions(this),
            TokenValue::LeftBracket => return Self::parse_array_literal(this),
            TokenValue::LeftBrace => return Self::parse_object_literal(this),
            TokenValue::LeftParen => {
                Self::consume(this, TokenValue::LeftParen);
                if Self::check(this, TokenValue::RightParen) {
                    // clear last next_arrow_function_info tracked strict parameters error.
                    NextArrowFunctionInfo::<Parser>::clear_strict_parameter_error(
                        &raw mut (*this).next_arrow_function_info,
                    );
                    // ()=>x.  The continuation that consumes the => is in
                    // ParseAssignmentExpressionCoverGrammar.
                    if !matches!(Self::peek(this), TokenValue::Arrow) {
                        Self::report_unexpected_token(this, TokenValue::RightParen);
                    }
                    (*this).next_arrow_function_info.scope =
                        Self::new_function_scope(this, FunctionKind::ArrowFunction, std::ptr::null_mut::<Zone>());
                    (*this).next_arrow_function_info.function_literal_id = Self::peek_next_info_id(this);
                    (*this).next_arrow_function_info.could_be_immediately_invoked =
                        (*this).position_after_last_primary_expression_open_parenthesis == beg_pos;
                    return ast::AstNodeFactory::new_empty_parentheses(Self::factory(this), beg_pos) as *mut Expression;
                }
                rt::scoped!(ScopeSnapshot, scope_snapshot = ScopeSnapshot::new(Self::scope(this)));
                let could_be_immediately_invoked_arrow_function =
                    (*this).position_after_last_primary_expression_open_parenthesis == beg_pos;
                rt::object!(ArrowHeadParsingScope<ParserTypesParser, Parser>, maybe_arrow = ArrowHeadParsingScope::<ParserTypesParser, Parser>::construct::<FuncNameInferrer, ast::AstNodeFactory, ParserFormalParameters, *mut BreakableStatement>(Self::impl_(this), FunctionKind::ArrowFunction, Self::peek_next_info_id(this)));
                (*this).position_after_last_primary_expression_open_parenthesis = Self::peek_position(this);
                // Heuristically try to detect immediately called functions before
                // seeing the call parentheses.
                if matches!(Self::peek(this), TokenValue::Function)
                    || (matches!(Self::peek(this), TokenValue::Async)
                        && matches!(Self::peek_ahead(this), TokenValue::Function))
                {
                    ParserBaseFunctionState::<Parser, *mut BreakableStatement>::set_next_function_is_likely_called(
                        (*this).function_state,
                    );
                }
                let _scope = rt::scoped(AcceptINScopeParser::new(this, true));
                let expr = Self::parse_expression_cover_grammar(this);
                Expression::mark_parenthesized(expr);
                Self::expect(this, TokenValue::RightParen);
                if matches!(Self::peek(this), TokenValue::Arrow) {
                    (*this).next_arrow_function_info.scope =
                        ArrowHeadParsingScope::<ParserTypesParser, Parser>::validate_and_create_scope(maybe_arrow);
                    (*this).next_arrow_function_info.function_literal_id =
                        ArrowHeadParsingScope::<ParserTypesParser, Parser>::function_literal_id(maybe_arrow);
                    (*this).next_arrow_function_info.could_be_immediately_invoked =
                        could_be_immediately_invoked_arrow_function;
                    ScopeSnapshot::reparent(&raw mut scope_snapshot, (*this).next_arrow_function_info.scope);
                } else {
                    ArrowHeadParsingScope::<ParserTypesParser, Parser>::validate_expression::<
                        FuncNameInferrer,
                        ast::AstNodeFactory,
                        ParserFormalParameters,
                        *mut BreakableStatement,
                    >(maybe_arrow);
                }
                return expr;
            }
            TokenValue::Class => {
                return Self::parse_class_expression::<*mut Expression, *const AstRawString>(this, Self::scope(this));
            }
            TokenValue::TemplateSpan | TokenValue::TemplateTail => {
                return Self::parse_template_literal(this, std::ptr::null_mut::<Expression>(), beg_pos, false);
            }
            TokenValue::Mod => {
                if (*Self::flags(this)).allow_natives_syntax() {
                    return Self::parse_v8_intrinsic(this);
                }
            }
            _ => {}
        }
        Self::report_unexpected_token(this, Self::next(this));
        Parser::failure_expression(Self::impl_(this))
    }

    /// These methods do not wrap the parsing of the expression inside a new
    /// expression_scope; they use the outer expression_scope instead. They should
    /// be used whenever we're parsing something with the "cover" grammar that
    /// recognizes both patterns and non-patterns (which roughly corresponds to
    /// what's inside the parentheses generated by the symbol
    /// "CoverParenthesizedExpressionAndArrowParameterList" in the ES 2017
    /// specification).
    pub unsafe fn parse_expression_cover_grammar(this: *mut Self) -> *mut Expression {
        // Expression ::
        //   AssignmentExpression
        //   Expression ',' AssignmentExpression

        rt::scoped!(ScopedList<*mut Expression>, list = <ScopedList<*mut Expression>>::new(Self::pointer_buffer(this)));
        let mut expression = std::ptr::null_mut::<Expression>();
        rt::scoped!(AccumulationScope<ParserTypesParser, Parser>, accumulation_scope = AccumulationScope::<ParserTypesParser, Parser>::new(Self::expression_scope(this)));
        let mut variable_index: i32 = 0;
        loop {
            if matches!(Self::peek(this), TokenValue::Ellipsis)
                && ExpressionScope::<ParserTypesParser, Parser>::can_be_arrow_parameter_declaration(
                    Self::expression_scope(this),
                )
            {
                return Self::parse_arrow_parameters_with_rest(
                    this,
                    &raw mut list,
                    &raw mut accumulation_scope,
                    variable_index,
                );
            }
            let expr_pos = Self::peek_position(this);
            expression = Self::parse_assignment_expression_cover_grammar(this);
            Self::classify_arrow_parameter(this, &raw mut accumulation_scope, expr_pos, expression);
            if ExpressionScope::<ParserTypesParser, Parser>::can_be_arrow_parameter_declaration(Self::expression_scope(
                this,
            )) {
                variable_index = ExpressionScope::<ParserTypesParser, Parser>::set_initializers(
                    Self::expression_scope(this),
                    variable_index,
                    Self::peek_position(this),
                );
            }
            <ScopedList<*mut Expression>>::add(&raw mut list, expression);
            if !Self::check(this, TokenValue::Comma) {
                break;
            }
            if ExpressionScope::<ParserTypesParser, Parser>::can_be_arrow_parameter_declaration(Self::expression_scope(
                this,
            )) && matches!(Self::peek(this), TokenValue::RightParen)
                && matches!(Self::peek_ahead(this), TokenValue::Arrow)
            {
                // a trailing comma is allowed at the end of an arrow parameter list
                break;
            }
            // Pass on the 'set_next_function_is_likely_called' flag if we have
            // several function literals separated by comma.
            if matches!(Self::peek(this), TokenValue::Function)
                && ParserBaseFunctionState::<Parser, *mut BreakableStatement>::previous_function_was_likely_called(
                    (*this).function_state,
                )
            {
                ParserBaseFunctionState::<Parser, *mut BreakableStatement>::set_next_function_is_likely_called(
                    (*this).function_state,
                );
            }
        }
        // Return the single element if the list is empty. We need to do this because
        // callers of this function care about the type of the result if there was
        // only a single assignment expression. The preparser would lose this
        // information otherwise.
        if <ScopedList<*mut Expression>>::length(&raw const list) == 1 {
            return expression;
        }
        Parser::expression_list_to_expression(Self::impl_(this), &raw const list)
    }

    pub unsafe fn parse_arrow_parameters_with_rest(
        this: *mut Self,
        list: *mut ScopedList<*mut Expression>,
        accumulation_scope: *mut AccumulationScope<ParserTypesParser, Parser>,
        seen_variables: i32,
    ) -> *mut Expression {
        Self::consume(this, TokenValue::Ellipsis);
        let ellipsis = *Scanner::location(Self::scanner(this));
        let pattern_pos = Self::peek_position(this);
        let pattern = Self::parse_binding_pattern(this);
        if !(*pattern).base.is_failure_expression() {
            Self::classify_arrow_parameter(this, accumulation_scope, pattern_pos, pattern);
        }
        ExpressionScope::<ParserTypesParser, Parser>::record_non_simple_parameter(Self::expression_scope(this));
        if matches!(Self::peek(this), TokenValue::Assign) {
            Self::report_message(this, MessageTemplate::RestDefaultInitializer);
        } else if matches!(Self::peek(this), TokenValue::Comma) {
            Self::report_message(this, MessageTemplate::ParamAfterRest);
        }
        if Self::has_error(this) {
            AccumulationScope::<ParserTypesParser, Parser>::validate_declaration::<
                FuncNameInferrer,
                ast::AstNodeFactory,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(accumulation_scope);
            return Parser::failure_expression(Self::impl_(this));
        }
        let spread = ast::AstNodeFactory::new_spread(Self::factory(this), pattern, ellipsis.beg_pos, pattern_pos)
            as *mut Expression;
        ExpressionScope::<ParserTypesParser, Parser>::set_initializers(
            Self::expression_scope(this),
            seen_variables,
            Self::peek_position(this),
        );
        // 'x, y, ...z' in CoverParenthesizedExpressionAndArrowParameterList only
        // as the formal parameters of'(x, y, ...z) => foo', and is not itself a
        // valid expression.
        if !matches!(Self::peek(this), TokenValue::RightParen) || !matches!(Self::peek_ahead(this), TokenValue::Arrow) {
            Parser::report_unexpected_token_at(
                Self::impl_(this),
                ellipsis,
                TokenValue::Ellipsis,
                MessageTemplate::UnexpectedToken,
            );
            return Parser::failure_expression(Self::impl_(this));
        }
        <ScopedList<*mut Expression>>::add(list, spread);
        Parser::expression_list_to_expression(Self::impl_(this), list)
    }

    pub unsafe fn parse_array_literal(this: *mut Self) -> *mut Expression {
        // ArrayLiteral ::
        //   '[' Expression? (',' Expression?)* ']'

        let pos = Self::peek_position(this);
        rt::scoped!(
            ScopedList<*mut Expression>,
            values = <ScopedList<*mut Expression>>::new(Self::pointer_buffer(this))
        );
        let mut first_spread_index: i32 = -1;
        Self::consume(this, TokenValue::LeftBracket);
        rt::scoped!(AccumulationScope<ParserTypesParser, Parser>, accumulation_scope = AccumulationScope::<ParserTypesParser, Parser>::new(Self::expression_scope(this)));
        while !Self::check(this, TokenValue::RightBracket) {
            let elem: *mut Expression;
            if matches!(Self::peek(this), TokenValue::Comma) {
                elem = ast::AstNodeFactory::new_the_hole_literal(Self::factory(this)) as *mut Expression;
            } else if Self::check(this, TokenValue::Ellipsis) {
                let start_pos = Self::position(this);
                let expr_pos = Self::peek_position(this);
                let argument = Self::parse_possible_destructuring_sub_pattern(this, &raw mut accumulation_scope);
                elem = ast::AstNodeFactory::new_spread(Self::factory(this), argument, start_pos, expr_pos)
                    as *mut Expression;
                if first_spread_index < 0 {
                    first_spread_index = <ScopedList<*mut Expression>>::length(&raw const values);
                }
                if (*argument).base.is_assignment() {
                    ExpressionScope::<ParserTypesParser, Parser>::record_pattern_error::<
                        FuncNameInferrer,
                        ast::AstNodeFactory,
                        ParserFormalParameters,
                        *mut BreakableStatement,
                    >(
                        Self::expression_scope(this),
                        &ScannerLocation::with_b(start_pos, Self::end_position(this)),
                        MessageTemplate::InvalidDestructuringTarget,
                    );
                }
                if matches!(Self::peek(this), TokenValue::Comma) {
                    ExpressionScope::<ParserTypesParser, Parser>::record_pattern_error::<
                        FuncNameInferrer,
                        ast::AstNodeFactory,
                        ParserFormalParameters,
                        *mut BreakableStatement,
                    >(
                        Self::expression_scope(this),
                        &ScannerLocation::with_b(start_pos, Self::end_position(this)),
                        MessageTemplate::ElementAfterRest,
                    );
                }
            } else if Token::is_literal(Self::peek(this))
                && Scanner::has_immediate_comma_or_right_bracket(Self::scanner(this))
            {
                let begin = Self::peek_position(this);
                elem = Parser::expression_from_literal(Self::impl_(this), Self::next(this), begin);
                ExpressionScope::<ParserTypesParser, Parser>::record_pattern_error::<
                    FuncNameInferrer,
                    ast::AstNodeFactory,
                    ParserFormalParameters,
                    *mut BreakableStatement,
                >(
                    Self::expression_scope(this),
                    &ScannerLocation::with_b(begin, Self::end_position(this)),
                    MessageTemplate::InvalidDestructuringTarget,
                );
            } else {
                elem = Self::parse_possible_destructuring_sub_pattern(this, &raw mut accumulation_scope);
            }
            <ScopedList<*mut Expression>>::add(&raw mut values, elem);
            if !matches!(Self::peek(this), TokenValue::RightBracket) {
                Self::expect(this, TokenValue::Comma);
                if (*elem).base.is_failure_expression() {
                    return elem;
                }
            }
        }
        &raw mut (*ast::AstNodeFactory::new_array_literal(
            Self::factory(this),
            &raw const values,
            first_spread_index,
            pos,
        ))
        .base
        .base
        .base
    }

    pub unsafe fn parse_property(
        this: *mut Self,
        prop_info: *mut ParsePropertyInfo<Parser, ParserTypesParser, *const AstRawString>,
    ) -> *mut Expression {
        if Self::check(this, TokenValue::Async) {
            let token = Self::peek(this);
            if (!matches!(token, TokenValue::Mul)
                && ParsePropertyInfo::<Parser, ParserTypesParser, *const AstRawString>::parse_property_kind_from_token(
                    prop_info, token,
                ))
                || Scanner::has_line_terminator_before_next(Self::scanner(this))
            {
                (*prop_info).name = Parser::get_identifier(Self::impl_(this));
                Parser::push_literal_name(Self::impl_(this), (*prop_info).name);
                return ast::AstNodeFactory::new_string_literal(
                    Self::factory(this),
                    (*prop_info).name,
                    Self::position(this),
                ) as *mut Expression;
            }
            (*prop_info).function_flags = ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsAsync);
            (*prop_info).kind = ParsePropertyKind::Method;
        }
        if Self::check(this, TokenValue::Mul) {
            ParseFunctionFlags::bitor_assign(&raw mut (*prop_info).function_flags, ParseFunctionFlag::IsGenerator);
            (*prop_info).kind = ParsePropertyKind::Method;
        }
        if matches!((*prop_info).kind, ParsePropertyKind::NotSet)
            && is_in_range_token_value(Self::peek(this), TokenValue::Get, TokenValue::Set)
        {
            let token = Self::next(this);
            if ParsePropertyInfo::<Parser, ParserTypesParser, *const AstRawString>::parse_property_kind_from_token(
                prop_info,
                Self::peek(this),
            ) {
                (*prop_info).name = Parser::get_identifier(Self::impl_(this));
                Parser::push_literal_name(Self::impl_(this), (*prop_info).name);
                return ast::AstNodeFactory::new_string_literal(
                    Self::factory(this),
                    (*prop_info).name,
                    Self::position(this),
                ) as *mut Expression;
            }
            if matches!(token, TokenValue::Get) {
                (*prop_info).kind = ParsePropertyKind::AccessorGetter;
            } else if matches!(token, TokenValue::Set) {
                (*prop_info).kind = ParsePropertyKind::AccessorSetter;
            }
        }
        let pos = Self::peek_position(this);
        // For non computed property names we normalize the name a bit:
        //
        //   "12" -> 12
        //   12.3 -> "12.3"
        //   12.30 -> "12.3"
        //   identifier -> "identifier"
        //
        // This is important because we use the property name as a key in a hash
        // table when we compute constant properties.
        let mut index: u32 = 0;
        let on = Self::peek(this);
        let is_array_index: bool;
        match on {
            TokenValue::PrivateName => {
                (*prop_info).is_private = true;
                is_array_index = false;
                Self::consume(this, TokenValue::PrivateName);
                if matches!((*prop_info).kind, ParsePropertyKind::NotSet) {
                    ParsePropertyInfo::<Parser, ParserTypesParser, *const AstRawString>::parse_property_kind_from_token(
                        prop_info,
                        Self::peek(this),
                    );
                }
                (*prop_info).name = Parser::get_identifier(Self::impl_(this));
                if matches!((*prop_info).position, PropertyPosition::ObjectLiteral) {
                    Self::report_unexpected_token(this, TokenValue::PrivateName);
                    (*prop_info).kind = ParsePropertyKind::NotSet;
                    return Parser::failure_expression(Self::impl_(this));
                }
            }
            TokenValue::String => {
                Self::consume(this, TokenValue::String);
                (*prop_info).name = if matches!(Self::peek(this), TokenValue::Colon) {
                    Parser::get_symbol(Self::impl_(this))
                } else {
                    Parser::get_identifier(Self::impl_(this))
                };
                is_array_index = Parser::is_array_index((*prop_info).name, &raw mut index);
            }
            TokenValue::Smi => {
                Self::consume(this, TokenValue::Smi);
                index = Scanner::smi_value(Self::scanner(this));
                is_array_index = true;
                // Token::Smi were scanned from their canonical representation.
                (*prop_info).name = Parser::get_symbol(Self::impl_(this));
            }
            TokenValue::Number => {
                Self::consume(this, TokenValue::Number);
                (*prop_info).name = Parser::get_number_as_symbol(Self::impl_(this));
                is_array_index = Parser::is_array_index((*prop_info).name, &raw mut index);
            }
            TokenValue::BigInt => {
                Self::consume(this, TokenValue::BigInt);
                (*prop_info).name = Parser::get_bigint_as_symbol(Self::impl_(this));
                is_array_index = Parser::is_array_index((*prop_info).name, &raw mut index);
            }
            TokenValue::LeftBracket => {
                (*prop_info).name = std::ptr::null::<AstRawString>();
                (*prop_info).is_computed_name = true;
                Self::consume(this, TokenValue::LeftBracket);
                let _scope = rt::scoped(AcceptINScopeParser::new(this, true));
                OptionalAllowReindexScope::emplace::<i32>(
                    &raw mut (*prop_info).allow_reindex_scope,
                    &mut &raw mut (*this).max_drift,
                );
                let expression = Self::parse_assignment_expression::<*mut Expression>(this);
                Self::expect(this, TokenValue::RightBracket);
                if matches!((*prop_info).kind, ParsePropertyKind::NotSet) {
                    ParsePropertyInfo::<Parser, ParserTypesParser, *const AstRawString>::parse_property_kind_from_token(
                        prop_info,
                        Self::peek(this),
                    );
                }
                return expression;
            }
            _ => {
                if on == TokenValue::Ellipsis {
                    if matches!((*prop_info).kind, ParsePropertyKind::NotSet) {
                        (*prop_info).name = std::ptr::null::<AstRawString>();
                        Self::consume(this, TokenValue::Ellipsis);
                        let start_pos = Self::peek_position(this);
                        let expression =
                            Self::parse_possible_destructuring_sub_pattern(this, (*prop_info).accumulation_scope);
                        (*prop_info).kind = ParsePropertyKind::Spread;
                        if !Parser::is_identifier(expression) && !(*expression).base.is_property() {
                            if !(*prop_info).accumulation_scope.is_null() {
                                AccumulationScope::<ParserTypesParser, Parser>::validate_expression::<
                                    FuncNameInferrer,
                                    ast::AstNodeFactory,
                                    ParserFormalParameters,
                                    *mut BreakableStatement,
                                >((*prop_info).accumulation_scope);
                            }
                            ExpressionScope::<ParserTypesParser, Parser>::record_declaration_error::<
                                FuncNameInferrer,
                                ast::AstNodeFactory,
                                ParserFormalParameters,
                                *mut BreakableStatement,
                            >(
                                Self::expression_scope(this),
                                &ScannerLocation::with_b(start_pos, Self::end_position(this)),
                                MessageTemplate::InvalidRestBindingPattern,
                            );
                            ExpressionScope::<ParserTypesParser, Parser>::record_pattern_error::<
                                FuncNameInferrer,
                                ast::AstNodeFactory,
                                ParserFormalParameters,
                                *mut BreakableStatement,
                            >(
                                Self::expression_scope(this),
                                &ScannerLocation::with_b(start_pos, Self::end_position(this)),
                                MessageTemplate::InvalidRestAssignmentPattern,
                            );
                        }
                        if matches!(Self::peek(this), TokenValue::Comma) {
                            ExpressionScope::<ParserTypesParser, Parser>::record_pattern_error::<
                                FuncNameInferrer,
                                ast::AstNodeFactory,
                                ParserFormalParameters,
                                *mut BreakableStatement,
                            >(
                                Self::expression_scope(this),
                                Scanner::location(Self::scanner(this)),
                                MessageTemplate::ElementAfterRest,
                            );
                        }
                        return expression;
                    }
                }
                (*prop_info).name = Self::parse_property_name::<*const AstRawString>(this);
                is_array_index = false;
            }
        }
        if matches!((*prop_info).kind, ParsePropertyKind::NotSet) {
            ParsePropertyInfo::<Parser, ParserTypesParser, *const AstRawString>::parse_property_kind_from_token(
                prop_info,
                Self::peek(this),
            );
        }
        Parser::push_literal_name(Self::impl_(this), (*prop_info).name);
        (if is_array_index {
            ast::AstNodeFactory::new_number_literal(Self::factory(this), index as f64, pos)
        } else {
            ast::AstNodeFactory::new_string_literal(Self::factory(this), (*prop_info).name, pos)
        }) as *mut Expression
    }

    #[inline(always)]
    pub unsafe fn verify_can_have_auto_accessor_or_throw(
        this: *mut Self,
        prop_info: *mut ParsePropertyInfo<Parser, ParserTypesParser, *const AstRawString>,
        name_expression: *mut Expression,
        name_token_position: i32,
    ) -> bool {
        match (*prop_info).kind {
            ParsePropertyKind::Assign
            | ParsePropertyKind::ClassField
            | ParsePropertyKind::ShorthandOrClassField
            | ParsePropertyKind::NotSet => {
                (*prop_info).kind = ParsePropertyKind::AutoAccessorClassField;
                true
            }
            _ => {
                Parser::report_unexpected_token_at(
                    Self::impl_(this),
                    ScannerLocation::with_b(
                        name_token_position,
                        if (*name_expression).base.position() < name_token_position {
                            name_token_position
                        } else {
                            (*name_expression).base.position()
                        },
                    ),
                    TokenValue::Accessor,
                    MessageTemplate::UnexpectedToken,
                );
                false
            }
        }
    }

    #[inline(always)]
    pub unsafe fn parse_current_symbol_as_class_field_or_method(
        this: *mut Self,
        prop_info: *mut ParsePropertyInfo<Parser, ParserTypesParser, *const AstRawString>,
        name_expression: *mut *mut Expression,
    ) -> bool {
        if matches!(Self::peek(this), TokenValue::LeftParen) {
            (*prop_info).kind = ParsePropertyKind::Method;
            (*prop_info).name = Parser::get_identifier(Self::impl_(this));
            *name_expression =
                ast::AstNodeFactory::new_string_literal(Self::factory(this), (*prop_info).name, Self::position(this))
                    as *mut Expression;
            return true;
        }
        if matches!(Self::peek(this), TokenValue::Assign) || Token::is_auto_semicolon(Self::peek(this)) {
            (*prop_info).name = Parser::get_identifier(Self::impl_(this));
            *name_expression =
                ast::AstNodeFactory::new_string_literal(Self::factory(this), (*prop_info).name, Self::position(this))
                    as *mut Expression;
            return true;
        }
        false
    }

    #[inline(always)]
    pub unsafe fn parse_accessor_property_or_auto_accessors(
        this: *mut Self,
        prop_info: *mut ParsePropertyInfo<Parser, ParserTypesParser, *const AstRawString>,
        name_expression: *mut *mut Expression,
        name_token_position: *mut i32,
    ) -> bool {
        // accessor [no LineTerminator here] ClassElementName[?Yield, ?Await]
        // Initializer[~In, ?Yield, ?Await]opt ;
        Self::consume(this, TokenValue::Accessor);
        *name_token_position = (*Scanner::peek_location(Self::scanner(this))).beg_pos;
        // Ordinary fields and methods named "accessor" allow a line terminator.
        if Self::parse_current_symbol_as_class_field_or_method(this, prop_info, name_expression) {
            return true;
        }
        // If there is a line terminator here, it cannot be an auto-accessor.
        if Scanner::has_line_terminator_before_next(Self::scanner(this))
            || Scanner::literal_contains_escapes(Self::scanner(this))
        {
            (*prop_info).kind = ParsePropertyKind::ClassField;
            (*prop_info).name = Parser::get_identifier(Self::impl_(this));
            *name_expression =
                ast::AstNodeFactory::new_string_literal(Self::factory(this), (*prop_info).name, Self::position(this))
                    as *mut Expression;
            return true;
        }
        *name_expression = Self::parse_property(this, prop_info);
        Self::verify_can_have_auto_accessor_or_throw(this, prop_info, *name_expression, *name_token_position)
    }

    pub unsafe fn parse_class_property_definition(
        this: *mut Self,
        class_info: *mut ClassInfoParser,
        prop_info: *mut ParsePropertyInfo<Parser, ParserTypesParser, *const AstRawString>,
        has_extends: bool,
    ) -> *mut ClassLiteralProperty {
        let next_info_id = Self::peek_next_info_id(this);
        let name_token = Self::peek(this);
        let property_beg_pos = Self::peek_position(this);
        let mut name_token_position = property_beg_pos;
        let mut name_expression = std::ptr::null_mut::<Expression>();
        if matches!(name_token, TokenValue::Static) {
            Self::consume(this, TokenValue::Static);
            name_token_position = (*Scanner::peek_location(Self::scanner(this))).beg_pos;
            if !Self::parse_current_symbol_as_class_field_or_method(this, prop_info, &raw mut name_expression) {
                (*prop_info).is_static = true;
                if V8_FLAGS.js_decorators.to_bool() && matches!(Self::peek(this), TokenValue::Accessor) {
                    if !Self::parse_accessor_property_or_auto_accessors(
                        this,
                        prop_info,
                        &raw mut name_expression,
                        &raw mut name_token_position,
                    ) {
                        return std::ptr::null_mut::<ClassLiteralProperty>();
                    }
                } else {
                    name_expression = Self::parse_property(this, prop_info);
                }
            }
        } else if V8_FLAGS.js_decorators.to_bool() && matches!(name_token, TokenValue::Accessor) {
            if !Self::parse_accessor_property_or_auto_accessors(
                this,
                prop_info,
                &raw mut name_expression,
                &raw mut name_token_position,
            ) {
                return std::ptr::null_mut::<ClassLiteralProperty>();
            }
        } else {
            name_expression = Self::parse_property(this, prop_info);
        }
        match (*prop_info).kind {
            ParsePropertyKind::Assign
            | ParsePropertyKind::AutoAccessorClassField
            | ParsePropertyKind::ClassField
            | ParsePropertyKind::ShorthandOrClassField
            | ParsePropertyKind::NotSet => {
                // This case is a name followed by a
                // name or other property. Here we have
                // to assume that's an uninitialized
                // field followed by a linebreak
                // followed by a property, with ASI
                // adding the semicolon. If not, there
                // will be a syntax error after parsing
                // the first name as an uninitialized
                // field.
                if (*prop_info).is_computed_name {
                    if !Self::has_error(this)
                        && next_info_id != Self::peek_next_info_id(this)
                        && !if (*prop_info).is_static {
                            ClassInfoParser::has_static_elements(class_info)
                        } else {
                            ClassInfoParser::has_instance_members(class_info)
                        }
                    {
                        Parser::reindex_computed_member_name(
                            Self::impl_(this),
                            name_expression,
                            OptionalAllowReindexScope::deref_mut(&raw mut (*prop_info).allow_reindex_scope),
                        );
                    }
                } else {
                    Self::check_class_field_name(this, (*prop_info).name, (*prop_info).is_static);
                }
                let value = Self::parse_member_initializer(
                    this,
                    class_info,
                    property_beg_pos,
                    next_info_id,
                    (*prop_info).is_static,
                );
                Self::expect_semicolon(this);
                let result: *mut ClassLiteralProperty =
                    if matches!((*prop_info).kind, ParsePropertyKind::AutoAccessorClassField) {
                        // Declare the auto-accessor synthetic getter and setter here where we
                        // have access to the property position in parsing and preparsing.
                        Parser::new_class_literal_property_with_accessor_info(
                            Self::impl_(this),
                            Scope::as_class_scope_mut(Self::scope(this)),
                            class_info,
                            (*prop_info).name,
                            name_expression,
                            value,
                            (*prop_info).is_static,
                            (*prop_info).is_computed_name,
                            (*prop_info).is_private,
                            property_beg_pos,
                        )
                    } else {
                        (*prop_info).kind = ParsePropertyKind::ClassField;
                        ast::AstNodeFactory::new_class_literal_property(
                            Self::factory(this),
                            name_expression,
                            value,
                            ClassLiteralPropertyKind::FIELD,
                            (*prop_info).is_static,
                            (*prop_info).is_computed_name,
                            (*prop_info).is_private,
                        )
                    };
                Parser::set_function_name_from_property_name(
                    Self::impl_(this),
                    result as *mut LiteralProperty,
                    (*prop_info).name,
                    std::ptr::null::<AstRawString>(),
                );
                result
            }
            ParsePropertyKind::Method => {
                // MethodDefinition
                //    property_name '(' StrictFormalParameters ')' '{' FunctionBody '}'
                //    '*' property_name '(' StrictFormalParameters ')' '{' FunctionBody '}'
                //    async property_name '(' StrictFormalParameters ')'
                //        '{' FunctionBody '}'
                //    async '*' property_name '(' StrictFormalParameters ')'
                //        '{' FunctionBody '}'

                if !(*prop_info).is_computed_name {
                    Self::check_class_method_name(
                        this,
                        (*prop_info).name,
                        ParsePropertyKind::Method,
                        (*prop_info).function_flags,
                        (*prop_info).is_static,
                        &raw mut (*class_info).has_seen_constructor,
                    );
                }
                let mut kind = Self::method_kind_for(this, (*prop_info).is_static, (*prop_info).function_flags);
                if !(*prop_info).is_static && Parser::is_constructor(Self::impl_(this), (*prop_info).name) {
                    (*class_info).has_seen_constructor = true;
                    kind = if has_extends { FunctionKind::DerivedConstructor } else { FunctionKind::BaseConstructor };
                }
                let value = Parser::parse_function_literal(
                    Self::impl_(this),
                    (*prop_info).name,
                    *Scanner::location(Self::scanner(this)),
                    FunctionNameValidity::SkipFunctionNameCheck,
                    kind,
                    name_token_position,
                    FunctionSyntaxKind::AccessorOrMethod,
                    Self::language_mode(this),
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                ) as *mut Expression;
                let result = ast::AstNodeFactory::new_class_literal_property(
                    Self::factory(this),
                    name_expression,
                    value,
                    ClassLiteralPropertyKind::METHOD,
                    (*prop_info).is_static,
                    (*prop_info).is_computed_name,
                    (*prop_info).is_private,
                );
                Parser::set_function_name_from_property_name(
                    Self::impl_(this),
                    result as *mut LiteralProperty,
                    (*prop_info).name,
                    std::ptr::null::<AstRawString>(),
                );
                result
            }
            ParsePropertyKind::AccessorGetter | ParsePropertyKind::AccessorSetter => {
                let is_get = matches!((*prop_info).kind, ParsePropertyKind::AccessorGetter);
                if !(*prop_info).is_computed_name {
                    Self::check_class_method_name(
                        this,
                        (*prop_info).name,
                        (*prop_info).kind,
                        ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsNormal),
                        (*prop_info).is_static,
                        &raw mut (*class_info).has_seen_constructor,
                    );
                    // Make sure the name expression is a string since we need a Name for
                    // runtime_define_accessor_property_unchecked and since we can determine
                    // this statically we can skip the extra runtime check.
                    name_expression = ast::AstNodeFactory::new_string_literal(
                        Self::factory(this),
                        (*prop_info).name,
                        (*name_expression).base.position(),
                    ) as *mut Expression;
                }
                let mut kind = FunctionKind::NormalFunction;
                if (*prop_info).is_static {
                    kind = if is_get { FunctionKind::StaticGetterFunction } else { FunctionKind::StaticSetterFunction };
                } else {
                    kind = if is_get { FunctionKind::GetterFunction } else { FunctionKind::SetterFunction };
                }
                let value = Parser::parse_function_literal(
                    Self::impl_(this),
                    (*prop_info).name,
                    *Scanner::location(Self::scanner(this)),
                    FunctionNameValidity::SkipFunctionNameCheck,
                    kind,
                    name_token_position,
                    FunctionSyntaxKind::AccessorOrMethod,
                    Self::language_mode(this),
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                );
                let property_kind: ClassLiteralPropertyKind =
                    if is_get { ClassLiteralPropertyKind::GETTER } else { ClassLiteralPropertyKind::SETTER };
                let result = ast::AstNodeFactory::new_class_literal_property(
                    Self::factory(this),
                    name_expression,
                    value as *mut Expression,
                    property_kind,
                    (*prop_info).is_static,
                    (*prop_info).is_computed_name,
                    (*prop_info).is_private,
                );
                let prefix: *const AstRawString = if is_get {
                    AstValueFactory::get_space_string(Self::ast_value_factory(this))
                } else {
                    AstValueFactory::set_space_string(Self::ast_value_factory(this))
                };
                Parser::set_function_name_from_property_name(
                    Self::impl_(this),
                    result as *mut LiteralProperty,
                    (*prop_info).name,
                    prefix,
                );
                result
            }
            ParsePropertyKind::Value | ParsePropertyKind::Shorthand | ParsePropertyKind::Spread => {
                Parser::report_unexpected_token_at(
                    Self::impl_(this),
                    ScannerLocation::with_b(
                        name_token_position,
                        if (*name_expression).base.position() < name_token_position {
                            name_token_position
                        } else {
                            (*name_expression).base.position()
                        },
                    ),
                    name_token,
                    MessageTemplate::UnexpectedToken,
                );
                std::ptr::null_mut::<ClassLiteralProperty>()
            }
        }
    }

    pub unsafe fn parse_member_initializer(
        this: *mut Self,
        class_info: *mut ClassInfoParser,
        beg_pos: i32,
        info_id: i32,
        is_static: bool,
    ) -> *mut Expression {
        let _body_parsing_scope = rt::scoped(<FunctionParsingScope<Parser>>::new::<
            FuncNameInferrer,
            ast::AstNodeFactory,
            ParserFormalParameters,
            *mut BreakableStatement,
        >(Self::impl_(this)));
        let initializer_scope: *mut DeclarationScope = if is_static {
            ClassInfoParser::ensure_static_elements_scope::<
                FuncNameInferrer,
                ast::AstNodeFactory,
                ParserTypesParser,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(class_info, this, beg_pos, info_id)
        } else {
            ClassInfoParser::ensure_instance_members_scope::<
                FuncNameInferrer,
                ast::AstNodeFactory,
                ParserTypesParser,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(class_info, this, beg_pos, info_id)
        };
        if Self::check(this, TokenValue::Assign) {
            rt::object!(
                initializer_state = ParserBaseFunctionState::<Parser, *mut BreakableStatement>::construct(
                    &raw mut (*this).function_state,
                    &raw mut (*this).scope,
                    initializer_scope
                )
            );
            let _scope = rt::scoped(AcceptINScopeParser::new(this, true));
            let result = Self::parse_assignment_expression::<*mut Expression>(this);
            Scope::set_end_position(initializer_scope as *mut Scope, Self::end_position(this));
            return result;
        }
        Scope::set_end_position(initializer_scope as *mut Scope, Self::end_position(this));
        ast::AstNodeFactory::new_undefined_literal(Self::factory(this), NO_SOURCE_POSITION) as *mut Expression
    }

    pub unsafe fn parse_object_property_definition(
        this: *mut Self,
        prop_info: *mut ParsePropertyInfo<Parser, ParserTypesParser, *const AstRawString>,
        has_seen_proto: *mut bool,
    ) -> *mut ObjectLiteralProperty {
        let name_token = Self::peek(this);
        let next_loc = *Scanner::peek_location(Self::scanner(this));
        let mut name_expression = Self::parse_property(this, prop_info);
        let name = (*prop_info).name;
        let function_flags = (*prop_info).function_flags;
        match (*prop_info).kind {
            ParsePropertyKind::Spread => {
                (*prop_info).is_computed_name = true;
                (*prop_info).is_rest = true;
                ast::AstNodeFactory::new_object_literal_property_object_literal_property_kind(
                    Self::factory(this),
                    ast::AstNodeFactory::new_the_hole_literal(Self::factory(this)) as *mut Expression,
                    name_expression,
                    ObjectLiteralPropertyKind::SPREAD,
                    true,
                )
            }
            ParsePropertyKind::Value => {
                if !(*prop_info).is_computed_name
                    && Scanner::current_literal_equals(Self::scanner(this), rt::literal(b"__proto__\0"))
                {
                    if *has_seen_proto {
                        ExpressionScope::<ParserTypesParser, Parser>::record_expression_error(
                            Self::expression_scope(this),
                            Scanner::location(Self::scanner(this)),
                            MessageTemplate::DuplicateProto,
                        );
                    }
                    *has_seen_proto = true;
                }
                Self::consume(this, TokenValue::Colon);
                let mut value = Self::parse_possible_destructuring_sub_pattern(this, (*prop_info).accumulation_scope);
                let result = ast::AstNodeFactory::new_object_literal_property(
                    Self::factory(this),
                    name_expression,
                    value,
                    (*prop_info).is_computed_name,
                );
                Parser::set_function_name_from_property_name_object_literal_property(
                    Self::impl_(this),
                    result,
                    name,
                    std::ptr::null::<AstRawString>(),
                );
                result
            }
            ParsePropertyKind::Assign | ParsePropertyKind::ShorthandOrClassField | ParsePropertyKind::Shorthand => {
                // PropertyDefinition
                //    IdentifierReference
                //    CoverInitializedName
                //
                // CoverInitializedName
                //    IdentifierReference Initializer?
                if !Self::classify_property_identifier::<*const AstRawString>(this, name_token, prop_info) {
                    return std::ptr::null_mut::<ObjectLiteralProperty>();
                }
                let lhs =
                    Parser::expression_from_identifier(Self::impl_(this), name, next_loc.beg_pos, InferName::new(true))
                        as *mut Expression;
                if !Self::is_assignable_identifier::<*mut Expression, *const AstRawString>(this, lhs) {
                    ExpressionScope::<ParserTypesParser, Parser>::record_pattern_error::<
                        FuncNameInferrer,
                        ast::AstNodeFactory,
                        ParserFormalParameters,
                        *mut BreakableStatement,
                    >(
                        Self::expression_scope(this), &raw const next_loc, MessageTemplate::StrictEvalArguments
                    );
                }
                let value: *mut Expression;
                if matches!(Self::peek(this), TokenValue::Assign) {
                    Self::consume(this, TokenValue::Assign);
                    {
                        let _scope = rt::scoped(AcceptINScopeParser::new(this, true));
                        let rhs = Self::parse_assignment_expression::<*mut Expression>(this);
                        value = ast::AstNodeFactory::new_assignment(
                            Self::factory(this),
                            TokenValue::Assign,
                            lhs,
                            rhs,
                            NO_SOURCE_POSITION,
                        ) as *mut Expression;
                        Parser::set_function_name_from_identifier_ref(Self::impl_(this), rhs, lhs);
                    }
                    ExpressionScope::<ParserTypesParser, Parser>::record_expression_error(
                        Self::expression_scope(this),
                        &ScannerLocation::with_b(next_loc.beg_pos, Self::end_position(this)),
                        MessageTemplate::InvalidCoverInitializedName,
                    );
                } else {
                    value = lhs;
                }
                let result = ast::AstNodeFactory::new_object_literal_property_object_literal_property_kind(
                    Self::factory(this),
                    name_expression,
                    value,
                    ObjectLiteralPropertyKind::COMPUTED,
                    false,
                );
                Parser::set_function_name_from_property_name_object_literal_property(
                    Self::impl_(this),
                    result,
                    name,
                    std::ptr::null::<AstRawString>(),
                );
                result
            }
            ParsePropertyKind::Method => {
                // MethodDefinition
                //    property_name '(' StrictFormalParameters ')' '{' FunctionBody '}'
                //    '*' property_name '(' StrictFormalParameters ')' '{' FunctionBody '}'

                ExpressionScope::<ParserTypesParser, Parser>::record_pattern_error::<
                    FuncNameInferrer,
                    ast::AstNodeFactory,
                    ParserFormalParameters,
                    *mut BreakableStatement,
                >(
                    Self::expression_scope(this),
                    &ScannerLocation::with_b(next_loc.beg_pos, Self::end_position(this)),
                    MessageTemplate::InvalidDestructuringTarget,
                );
                rt::scoped!(UniquePtrBlockState, block_state = UniquePtrBlockState::new());
                if !(*this).object_literal_scope.is_null() {
                    UniquePtrBlockState::reset::<()>(
                        &raw mut block_state,
                        rt::new_at(
                            rt::operator_new(size_of::<ParserBaseBlockState<Parser>>())
                                as *mut ParserBaseBlockState<Parser>,
                            ParserBaseBlockState::<Parser>::new(&raw mut (*this).scope, (*this).object_literal_scope),
                        ),
                    );
                }
                let is_static = false;
                let kind = Self::method_kind_for(this, is_static, function_flags);
                let mut value = Parser::parse_function_literal(
                    Self::impl_(this),
                    name,
                    *Scanner::location(Self::scanner(this)),
                    FunctionNameValidity::SkipFunctionNameCheck,
                    kind,
                    next_loc.beg_pos,
                    FunctionSyntaxKind::AccessorOrMethod,
                    Self::language_mode(this),
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                ) as *mut Expression;
                let result = ast::AstNodeFactory::new_object_literal_property_object_literal_property_kind(
                    Self::factory(this),
                    name_expression,
                    value,
                    ObjectLiteralPropertyKind::COMPUTED,
                    (*prop_info).is_computed_name,
                );
                Parser::set_function_name_from_property_name_object_literal_property(
                    Self::impl_(this),
                    result,
                    name,
                    std::ptr::null::<AstRawString>(),
                );
                result
            }
            ParsePropertyKind::AccessorGetter | ParsePropertyKind::AccessorSetter => {
                let is_get = matches!((*prop_info).kind, ParsePropertyKind::AccessorGetter);
                ExpressionScope::<ParserTypesParser, Parser>::record_pattern_error::<
                    FuncNameInferrer,
                    ast::AstNodeFactory,
                    ParserFormalParameters,
                    *mut BreakableStatement,
                >(
                    Self::expression_scope(this),
                    &ScannerLocation::with_b(next_loc.beg_pos, Self::end_position(this)),
                    MessageTemplate::InvalidDestructuringTarget,
                );
                if !(*prop_info).is_computed_name {
                    // Make sure the name expression is a string since we need a Name for
                    // runtime_define_accessor_property_unchecked and since we can determine
                    // this statically we can skip the extra runtime check.
                    name_expression = ast::AstNodeFactory::new_string_literal(
                        Self::factory(this),
                        name,
                        (*name_expression).base.position(),
                    ) as *mut Expression;
                }
                rt::scoped!(UniquePtrBlockState, block_state = UniquePtrBlockState::new());
                if !(*this).object_literal_scope.is_null() {
                    UniquePtrBlockState::reset::<()>(
                        &raw mut block_state,
                        rt::new_at(
                            rt::operator_new(size_of::<ParserBaseBlockState<Parser>>())
                                as *mut ParserBaseBlockState<Parser>,
                            ParserBaseBlockState::<Parser>::new(&raw mut (*this).scope, (*this).object_literal_scope),
                        ),
                    );
                }
                let kind: FunctionKind =
                    if is_get { FunctionKind::GetterFunction } else { FunctionKind::SetterFunction };
                let mut value = Parser::parse_function_literal(
                    Self::impl_(this),
                    name,
                    *Scanner::location(Self::scanner(this)),
                    FunctionNameValidity::SkipFunctionNameCheck,
                    kind,
                    next_loc.beg_pos,
                    FunctionSyntaxKind::AccessorOrMethod,
                    Self::language_mode(this),
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                );
                let result = ast::AstNodeFactory::new_object_literal_property_object_literal_property_kind(
                    Self::factory(this),
                    name_expression,
                    value as *mut Expression,
                    if is_get { ObjectLiteralPropertyKind::GETTER } else { ObjectLiteralPropertyKind::SETTER },
                    (*prop_info).is_computed_name,
                );
                let prefix: *const AstRawString = if is_get {
                    AstValueFactory::get_space_string(Self::ast_value_factory(this))
                } else {
                    AstValueFactory::set_space_string(Self::ast_value_factory(this))
                };
                Parser::set_function_name_from_property_name_object_literal_property(
                    Self::impl_(this),
                    result,
                    name,
                    prefix,
                );
                result
            }
            ParsePropertyKind::AutoAccessorClassField | ParsePropertyKind::ClassField | ParsePropertyKind::NotSet => {
                Self::report_unexpected_token(this, Self::next(this));
                std::ptr::null_mut::<ObjectLiteralProperty>()
            }
        }
    }

    pub unsafe fn parse_object_literal(this: *mut Self) -> *mut Expression {
        // ObjectLiteral ::
        // '{' (PropertyDefinition (',' PropertyDefinition)* ','? )? '}'

        let pos = Self::peek_position(this);
        rt::scoped!(
            ScopedList<*mut ObjectLiteralProperty>,
            properties = <ScopedList<*mut ObjectLiteralProperty>>::new(Self::pointer_buffer(this))
        );
        let mut number_of_boilerplate_properties: i32 = 0;
        let mut has_computed_names = false;
        let mut has_rest_property = false;
        let mut has_seen_proto = false;
        Self::consume(this, TokenValue::LeftBrace);
        rt::scoped!(AccumulationScope<ParserTypesParser, Parser>, accumulation_scope = AccumulationScope::<ParserTypesParser, Parser>::new(Self::expression_scope(this)));
        // If methods appear inside the object literal, we'll enter this scope.
        let mut block_scope = Self::new_block_scope_for_object_literal(this);
        Scope::set_start_position(block_scope, pos);
        let _object_literal_scope_state =
            rt::scoped(ParserBaseBlockState::<Parser>::new(&raw mut (*this).object_literal_scope, block_scope));
        while !Self::check(this, TokenValue::RightBrace) {
            let _fni_state = rt::scoped(FuncNameInferrerState::new(&raw mut (*this).fni));
            rt::scoped!(ParsePropertyInfo<Parser, ParserTypesParser, *const AstRawString>, prop_info = ParsePropertyInfo::<Parser, ParserTypesParser, *const AstRawString>::new(this, &raw mut accumulation_scope));
            prop_info.position = PropertyPosition::ObjectLiteral;
            let property = Self::parse_object_property_definition(this, &raw mut prop_info, &raw mut has_seen_proto);
            if Parser::is_null::<ObjectLiteralProperty>(property) {
                return Parser::failure_expression(Self::impl_(this));
            }
            if prop_info.is_computed_name {
                has_computed_names = true;
            }
            if prop_info.is_rest {
                has_rest_property = true;
            }
            if Parser::is_boilerplate_property(property) && !has_computed_names {
                // Count CONSTANT or COMPUTED properties to maintain the enumeration
                // order.
                number_of_boilerplate_properties = number_of_boilerplate_properties.wrapping_add(1);
            }
            <ScopedList<*mut ObjectLiteralProperty>>::add(&raw mut properties, property);
            if !matches!(Self::peek(this), TokenValue::RightBrace) {
                Self::expect(this, TokenValue::Comma);
            }
            FuncNameInferrer::infer(&raw mut (*this).fni);
        }
        let mut home_object: *mut Variable = std::ptr::null_mut::<Variable>();
        if Scope::needs_home_object(block_scope) {
            home_object = Scope::declare_home_object_variable(block_scope, Self::ast_value_factory(this));
            Scope::set_end_position(block_scope, Self::end_position(this));
        } else {
            block_scope = Scope::finalize_block_scope(block_scope);
        }
        // In pattern rewriter, we rewrite rest property to call out to a
        // runtime function passing all the other properties as arguments to
        // this runtime function. Here, we make sure that the number of
        // properties is less than number of arguments allowed for a runtime
        // call.
        if has_rest_property
            && <ScopedList<*mut ObjectLiteralProperty>>::length(&raw const properties) > Code::MAX_ARGUMENTS
        {
            ExpressionScope::<ParserTypesParser, Parser>::record_pattern_error::<
                FuncNameInferrer,
                ast::AstNodeFactory,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(
                Self::expression_scope(this),
                &ScannerLocation::with_b(pos, Self::position(this)),
                MessageTemplate::TooManyArguments,
            );
        }
        &raw mut (*Parser::initialize_object_literal(
            Self::impl_(this),
            ast::AstNodeFactory::new_object_literal(
                Self::factory(this),
                &raw const properties,
                number_of_boilerplate_properties as u32,
                pos,
                has_rest_property,
                home_object,
            ),
        ))
        .base
        .base
        .base
    }

    pub unsafe fn parse_arguments(
        this: *mut Self,
        args: *mut ScopedList<*mut Expression>,
        has_spread: *mut bool,
        maybe_arrow: ParsingArrowHeadFlag,
    ) {
        // Arguments ::
        //   '(' (AssignmentExpression)*[','] ')'

        *has_spread = false;
        Self::consume(this, TokenValue::LeftParen);
        rt::scoped!(AccumulationScope<ParserTypesParser, Parser>, accumulation_scope = AccumulationScope::<ParserTypesParser, Parser>::new(Self::expression_scope(this)));
        let mut variable_index: i32 = 0;
        while !matches!(Self::peek(this), TokenValue::RightParen) {
            let start_pos = Self::peek_position(this);
            let is_spread = Self::check(this, TokenValue::Ellipsis);
            let expr_pos = Self::peek_position(this);
            let _scope = rt::scoped(AcceptINScopeParser::new(this, true));
            let mut argument = Self::parse_assignment_expression_cover_grammar(this);
            if matches!(maybe_arrow, ParsingArrowHeadFlag::MaybeArrowHead) {
                Self::classify_arrow_parameter(this, &raw mut accumulation_scope, expr_pos, argument);
                if is_spread {
                    ExpressionScope::<ParserTypesParser, Parser>::record_non_simple_parameter(Self::expression_scope(
                        this,
                    ));
                    if (*argument).base.is_assignment() {
                        ExpressionScope::<ParserTypesParser, Parser>::record_declaration_error::<
                            FuncNameInferrer,
                            ast::AstNodeFactory,
                            ParserFormalParameters,
                            *mut BreakableStatement,
                        >(
                            Self::expression_scope(this),
                            Scanner::location(Self::scanner(this)),
                            MessageTemplate::RestDefaultInitializer,
                        );
                    }
                    if matches!(Self::peek(this), TokenValue::Comma) {
                        ExpressionScope::<ParserTypesParser, Parser>::record_declaration_error::<
                            FuncNameInferrer,
                            ast::AstNodeFactory,
                            ParserFormalParameters,
                            *mut BreakableStatement,
                        >(
                            Self::expression_scope(this),
                            Scanner::peek_location(Self::scanner(this)),
                            MessageTemplate::ParamAfterRest,
                        );
                    }
                }
                variable_index = ExpressionScope::<ParserTypesParser, Parser>::set_initializers(
                    Self::expression_scope(this),
                    variable_index,
                    Self::peek_position(this),
                );
            } else {
                AccumulationScope::<ParserTypesParser, Parser>::validate_expression::<
                    FuncNameInferrer,
                    ast::AstNodeFactory,
                    ParserFormalParameters,
                    *mut BreakableStatement,
                >(&raw mut accumulation_scope);
            }
            if is_spread {
                *has_spread = true;
                argument = ast::AstNodeFactory::new_spread(Self::factory(this), argument, start_pos, expr_pos)
                    as *mut Expression;
            }
            <ScopedList<*mut Expression>>::add(args, argument);
            if !Self::check(this, TokenValue::Comma) {
                break;
            }
        }
        // receiver
        if <ScopedList<*mut Expression>>::length(args).wrapping_add(1) > Code::MAX_ARGUMENTS {
            Self::report_message(this, MessageTemplate::TooManyArguments);
            return;
        }
        let location = *Scanner::location((*this).scanner);
        if !Self::check(this, TokenValue::RightParen) {
            Self::report_message_at_parser(
                Self::impl_(this) as *mut Self,
                location,
                MessageTemplate::UnterminatedArgList,
            );
        }
    }

    pub unsafe fn parse_conditional_chain_assignment_expression_cover_grammar(
        this: *mut Self,
        else_found: *mut bool,
    ) -> *mut Expression {
        // AssignmentExpression ::
        //   ArrowFunction
        //   YieldExpression
        //   LeftHandSideExpression AssignmentOperator AssignmentExpression
        let lhs_beg_pos = Self::peek_position(this);
        if matches!(Self::peek(this), TokenValue::Yield) && Self::is_generator(this) {
            *else_found = true;
            return Self::parse_yield_expression(this);
        }
        let _fni_state = rt::scoped(FuncNameInferrerState::new(&raw mut (*this).fni));
        let lhs_variable_index =
            ExpressionScope::<ParserTypesParser, Parser>::variable_list_length(Self::expression_scope(this));
        let expression = Self::parse_logical_expression::<*mut Expression>(this);
        let op = Self::peek(this);
        if !Token::is_arrow_or_assignment_op(op) {
            *else_found = !matches!(op, TokenValue::Conditional);
            return expression;
        }
        *else_found = true;
        Self::parse_assignment_expression_cover_grammar_continuation(this, lhs_beg_pos, lhs_variable_index, expression)
    }

    /// Precedence = 2
    pub unsafe fn parse_assignment_expression_cover_grammar(this: *mut Self) -> *mut Expression {
        // AssignmentExpression ::
        //   ConditionalExpression
        //   ArrowFunction
        //   YieldExpression
        //   LeftHandSideExpression AssignmentOperator AssignmentExpression
        let lhs_beg_pos = Self::peek_position(this);
        if matches!(Self::peek(this), TokenValue::Yield) && Self::is_generator(this) {
            return Self::parse_yield_expression(this);
        }
        let _fni_state = rt::scoped(FuncNameInferrerState::new(&raw mut (*this).fni));
        let lhs_variable_index =
            ExpressionScope::<ParserTypesParser, Parser>::variable_list_length(Self::expression_scope(this));
        let expression = Self::parse_conditional_expression::<*mut Expression>(this);
        let op = Self::peek(this);
        if !Token::is_arrow_or_assignment_op(op) {
            return expression;
        }
        Self::parse_assignment_expression_cover_grammar_continuation(this, lhs_beg_pos, lhs_variable_index, expression)
    }

    /// Precedence = 2
    pub unsafe fn parse_assignment_expression_cover_grammar_continuation(
        this: *mut Self,
        lhs_beg_pos: i32,
        lhs_variable_index: i32,
        mut expression: *mut Expression,
    ) -> *mut Expression {
        // AssignmentExpression ::
        //   ConditionalExpression
        //   ArrowFunction
        //   YieldExpression
        //   LeftHandSideExpression AssignmentOperator AssignmentExpression
        let op = Self::peek(this);
        // Arrow functions.
        if matches!(op, TokenValue::Arrow) {
            let loc = ScannerLocation::with_b(lhs_beg_pos, Self::end_position(this));
            if !Parser::is_identifier(expression) && !(*expression).is_parenthesized() {
                Self::report_message_at_parser(
                    Self::impl_(this) as *mut Self,
                    ScannerLocation::with_b(
                        if (*expression).base.position() == NO_SOURCE_POSITION {
                            lhs_beg_pos
                        } else {
                            (*expression).base.position()
                        },
                        Self::position(this),
                    ),
                    MessageTemplate::MalformedArrowFunParamList,
                );
                return Parser::failure_expression(Self::impl_(this));
            }
            let scope = (*this).next_arrow_function_info.scope;
            let function_literal_id = (*this).next_arrow_function_info.function_literal_id;
            Scope::set_start_position(scope as *mut Scope, lhs_beg_pos);
            rt::local!(parameters = ParserFormalParameters::construct(scope));
            ParserFormalParameters::set_strict_parameter_error(
                parameters,
                &raw const (*this).next_arrow_function_info.strict_parameter_error_location,
                (*this).next_arrow_function_info.strict_parameter_error_message,
            );
            (*parameters).base.is_simple = DeclarationScope::has_simple_parameters(scope);
            let could_be_immediately_invoked = (*this).next_arrow_function_info.could_be_immediately_invoked;
            NextArrowFunctionInfo::<Parser>::reset(&raw mut (*this).next_arrow_function_info);
            Parser::declare_arrow_function_formal_parameters(Self::impl_(this), parameters, expression, &raw const loc);
            // function_literal_id was reserved for the arrow function, but not actaully
            // allocated. This comparison allocates a function literal id for the arrow
            // function, and checks whether it's still the function id we wanted. If
            // not, we'll reindex the arrow function formal parameters to shift them all
            // 1 down to make space for the arrow function.
            if function_literal_id != Self::get_next_info_id(this) {
                rt::scoped!(AllowReindexScope, dummy_scope = AllowReindexScope::new(std::ptr::null_mut::<i32>()));
                Parser::reindex_arrow_function_formal_parameters(Self::impl_(this), parameters, &raw const dummy_scope);
            }
            expression =
                Self::parse_arrow_function_literal(this, parameters, function_literal_id, could_be_immediately_invoked);
            return expression;
        }
        if Self::is_assignable_identifier::<*mut Expression, *const AstRawString>(
            Self::impl_(this) as *mut Self,
            expression,
        ) {
            if (*expression).is_parenthesized() {
                ExpressionScope::<ParserTypesParser, Parser>::record_declaration_error::<
                    FuncNameInferrer,
                    ast::AstNodeFactory,
                    ParserFormalParameters,
                    *mut BreakableStatement,
                >(
                    Self::expression_scope(this),
                    &ScannerLocation::with_b(lhs_beg_pos, Self::end_position(this)),
                    MessageTemplate::InvalidDestructuringTarget,
                );
            }
            ExpressionScope::<ParserTypesParser, Parser>::mark_identifier_as_assigned(Self::expression_scope(this));
        } else if (*expression).base.is_property() {
            ExpressionScope::<ParserTypesParser, Parser>::record_declaration_error::<
                FuncNameInferrer,
                ast::AstNodeFactory,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(
                Self::expression_scope(this),
                &ScannerLocation::with_b(lhs_beg_pos, Self::end_position(this)),
                MessageTemplate::InvalidPropertyBindingPattern,
            );
            ExpressionScope::<ParserTypesParser, Parser>::validate_as_expression::<
                FuncNameInferrer,
                ast::AstNodeFactory,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(Self::expression_scope(this));
            ExpressionScope::<ParserTypesParser, Parser>::discard_variables_since::<
                FuncNameInferrer,
                ast::AstNodeFactory,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(Self::expression_scope(this), lhs_variable_index);
        } else if Expression::is_pattern(expression) && matches!(op, TokenValue::Assign) {
            // Destructuring assignmment.
            if (*expression).is_parenthesized() {
                let loc = ScannerLocation::with_b(lhs_beg_pos, Self::end_position(this));
                if ExpressionScope::<ParserTypesParser, Parser>::is_certainly_declaration(Self::expression_scope(this))
                {
                    Self::report_message_at_parser(
                        Self::impl_(this) as *mut Self,
                        loc,
                        MessageTemplate::InvalidDestructuringTarget,
                    );
                } else {
                    // Syntax Error if LHS is neither object literal nor an array literal
                    // (Parenthesized literals are
                    // CoverParenthesizedExpressionAndArrowParameterList).
                    // https://tc39.es/ecma262/#sec-assignment-operators-static-semantics-early-errors
                    Self::report_message_at_parser(
                        Self::impl_(this) as *mut Self,
                        loc,
                        MessageTemplate::InvalidLhsInAssignment,
                    );
                }
            }
            ExpressionScope::<ParserTypesParser, Parser>::validate_as_pattern::<*mut Expression>(
                Self::expression_scope(this),
                expression,
                lhs_beg_pos,
                Self::end_position(this),
                lhs_variable_index,
            );
        } else {
            ExpressionScope::<ParserTypesParser, Parser>::validate_as_expression::<
                FuncNameInferrer,
                ast::AstNodeFactory,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(Self::expression_scope(this));
            // For web compatibility reasons, throw early errors only for logical
            // assignment, not for regular assignment.
            let early_error = Token::is_logical_assignment_op(op);
            expression = Self::rewrite_invalid_reference_expression(
                this,
                expression,
                lhs_beg_pos,
                Self::end_position(this),
                MessageTemplate::InvalidLhsInAssignment,
                early_error,
            );
        }
        Self::consume(this, op);
        let op_position = Self::position(this);
        let right = Self::parse_assignment_expression::<*mut Expression>(this);
        // Anonymous function name inference applies to =, ||=, &&=, and ??=.
        if matches!(op, TokenValue::Assign) || Token::is_logical_assignment_op(op) {
            // Check if the right hand side is a call to avoid inferring a
            // name if we're dealing with "a = function(){...}();"-like
            // expression.
            if (*right).base.is_call() || (*right).base.is_call_new() {
                FuncNameInferrer::remove_last_function(&raw mut (*this).fni);
            } else {
                FuncNameInferrer::infer(&raw mut (*this).fni);
            }
            Parser::set_function_name_from_identifier_ref(Self::impl_(this), right, expression);
        } else {
            FuncNameInferrer::remove_last_function(&raw mut (*this).fni);
        }
        if matches!(op, TokenValue::Assign) {
            // We try to estimate the set of properties set by constructors. We define a
            // new property whenever there is an assignment to a property of 'this'. We
            // should probably only add properties if we haven't seen them before.
            // Otherwise we'll probably overestimate the number of properties.
            if Parser::is_this_property(expression) {
                ParserBaseFunctionState::<Parser, *mut BreakableStatement>::add_property((*this).function_state);
            }
        } else {
            if Token::is_logical_assignment_op(op) {
                Parser::count_usage(Self::impl_(this), UseCounterFeature::LogicalAssignment);
            }
            // Only initializers (i.e. no compound assignments) are allowed in patterns.
            ExpressionScope::<ParserTypesParser, Parser>::record_pattern_error::<
                FuncNameInferrer,
                ast::AstNodeFactory,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(
                Self::expression_scope(this),
                &ScannerLocation::with_b(lhs_beg_pos, Self::end_position(this)),
                MessageTemplate::InvalidDestructuringTarget,
            );
        }
        ast::AstNodeFactory::new_assignment(Self::factory(this), op, expression, right, op_position) as *mut Expression
    }

    #[inline(never)]
    pub unsafe fn parse_yield_expression(this: *mut Self) -> *mut Expression {
        // YieldExpression ::
        //   'yield' ([no line terminator] '*'? AssignmentExpression)?
        let pos = Self::peek_position(this);
        ExpressionScope::<ParserTypesParser, Parser>::record_parameter_initializer_error::<
            FuncNameInferrer,
            ast::AstNodeFactory,
            ParserFormalParameters,
            *mut BreakableStatement,
        >(
            Self::expression_scope(this), Scanner::peek_location(Self::scanner(this)), MessageTemplate::YieldInParameter
        );
        Self::consume(this, TokenValue::Yield);
        if Scanner::literal_contains_escapes(Self::scanner(this)) {
            Self::report_unexpected_token(Self::impl_(this) as *mut Self, TokenValue::EscapedKeyword);
        }
        Self::check_stack_overflow(this);
        // The following initialization is necessary.
        let mut expression: *mut Expression = std::ptr::null_mut::<Expression>();
        let mut delegating = false; // yield*
        if !Scanner::has_line_terminator_before_next(Self::scanner(this)) {
            if Self::check(this, TokenValue::Mul) {
                delegating = true;
            }
            let on = Self::peek(this);
            'switch: {
                if matches!(
                    on,
                    TokenValue::Eos
                        | TokenValue::Semicolon
                        | TokenValue::RightBrace
                        | TokenValue::RightBracket
                        | TokenValue::RightParen
                        | TokenValue::Colon
                        | TokenValue::Comma
                        | TokenValue::In
                ) {
                    // The above set of tokens is the complete set of tokens that can appear
                    // after an AssignmentExpression, and none of them can start an
                    // AssignmentExpression.  This allows us to avoid looking for an RHS for
                    // a regular yield, given only one look-ahead token.
                    if !delegating {
                        break 'switch;
                    }
                }
                expression = Self::parse_assignment_expression::<*mut Expression>(this);
            }
        }
        if delegating {
            let yieldstar =
                &raw mut (*ast::AstNodeFactory::new_yield_star(Self::factory(this), expression, pos)).base.base;
            Parser::record_suspend_source_range(Self::impl_(this), yieldstar, Self::position_after_semicolon(this));
            ParserBaseFunctionState::<Parser, *mut BreakableStatement>::add_suspend((*this).function_state);
            if is_async_generator_function(ParserBaseFunctionState::<Parser, *mut BreakableStatement>::kind(
                (*this).function_state,
            )) {
                // return, iterator_close and delegated_iterator_output suspend ids.
                ParserBaseFunctionState::<Parser, *mut BreakableStatement>::add_suspend((*this).function_state);
                ParserBaseFunctionState::<Parser, *mut BreakableStatement>::add_suspend((*this).function_state);
                ParserBaseFunctionState::<Parser, *mut BreakableStatement>::add_suspend((*this).function_state);
            }
            return yieldstar;
        }
        // Hackily disambiguate o from o.next and o [Symbol.iterator]().
        // TODO(verwaest): Come up with a better solution.
        let yield_ =
            ast::AstNodeFactory::new_yield(Self::factory(this), expression, pos, OnAbruptResume::OnExceptionThrow)
                as *mut Expression;
        Parser::record_suspend_source_range(Self::impl_(this), yield_, Self::position_after_semicolon(this));
        ParserBaseFunctionState::<Parser, *mut BreakableStatement>::add_suspend((*this).function_state);
        yield_
    }

    #[inline(never)]
    pub unsafe fn parse_coalesce_expression(this: *mut Self, mut expression: *mut Expression) -> *mut Expression {
        // CoalesceExpression ::
        //   CoalesceExpressionHead ?? BitwiseORExpression
        //
        //   CoalesceExpressionHead ::
        //     CoalesceExpression
        //     BitwiseORExpression

        // We create a binary operation for the first nullish, otherwise collapse
        // into an nary expresion.
        let mut first_nullish = true;
        while matches!(Self::peek(this), TokenValue::Nullish) {
            let mut right_range = SourceRange::new();
            let pos: i32;
            let y: *mut Expression;
            {
                let _right_range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut right_range));
                Self::consume(this, TokenValue::Nullish);
                pos = Self::peek_position(this);
                // Parse BitwiseOR or higher.
                y = Self::parse_binary_expression(this, 6);
            }
            if first_nullish {
                Parser::count_usage(Self::impl_(this), UseCounterFeature::NullishCoalescing);
                expression = ast::AstNodeFactory::new_binary_operation(
                    Self::factory(this),
                    TokenValue::Nullish,
                    expression,
                    y,
                    pos,
                ) as *mut Expression;
                Parser::record_binary_operation_source_range(Self::impl_(this), expression, &raw const right_range);
                first_nullish = false;
            } else {
                Parser::collapse_nary_expression(
                    Self::impl_(this),
                    &raw mut expression,
                    y,
                    TokenValue::Nullish,
                    pos,
                    &raw const right_range,
                );
            }
        }
        expression
    }

    #[inline(never)]
    pub unsafe fn parse_conditional_chain_expression(
        this: *mut Self,
        mut condition: *mut Expression,
        mut condition_pos: i32,
    ) -> *mut Expression {
        // ConditionalChainExpression ::
        // ConditionalExpression_1 ? AssignmentExpression_1 :
        // ConditionalExpression_2 ? AssignmentExpression_2 :
        // ConditionalExpression_3 ? AssignmentExpression_3 :
        // ...
        // ConditionalExpression_n ? AssignmentExpression_n

        let mut expr: *mut Expression = std::ptr::null_mut::<Expression>();
        let mut else_expression: *mut Expression = std::ptr::null_mut::<Expression>();
        let mut else_found = false;
        let mut else_ranges_beg_pos = IntVector::new(Self::zone(Self::impl_(this) as *const Self));
        loop {
            let mut then_range = SourceRange::new();
            let then_expression: *mut Expression = {
                let _range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut then_range));
                Self::consume(this, TokenValue::Conditional);
                // In parsing the first assignment expression in conditional
                // expressions we always accept the 'in' keyword; see ECMA-262,
                // section 11.12, page 58.
                let _scope = rt::scoped(AcceptINScopeParser::new(this, true));
                Self::parse_assignment_expression::<*mut Expression>(this)
            };
            IntVector::emplace_back_i32(
                &raw mut else_ranges_beg_pos,
                &raw const (*Scanner::peek_location(Self::scanner(this))).beg_pos,
            );
            let condition_or_else_pos = Self::peek_position(this);
            let mut condition_or_else_range = SourceRange::new();
            let condition_or_else_expression: *mut Expression = {
                let _condition_or_else_range_scope =
                    rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut condition_or_else_range));
                Self::expect(this, TokenValue::Colon);
                Self::parse_conditional_chain_assignment_expression::<*mut Expression>(this, &raw mut else_found)
            };
            if else_found {
                else_expression = condition_or_else_expression;
                if Parser::is_null::<Expression>(expr) {
                    // When we have a single conditional expression, we don't create a
                    // conditional chain expression. Instead, we just return a conditional
                    // expression.
                    let else_range = condition_or_else_range;
                    expr = ast::AstNodeFactory::new_conditional(
                        Self::factory(this),
                        condition,
                        then_expression,
                        else_expression,
                        condition_pos,
                    ) as *mut Expression;
                    Parser::record_conditional_source_range(
                        Self::impl_(this),
                        expr,
                        &raw const then_range,
                        &raw const else_range,
                    );
                    return expr;
                }
            }
            if Parser::is_null::<Expression>(expr) {
                // For the first conditional expression, we create a conditional chain.
                expr = ast::AstNodeFactory::new_conditional_chain(Self::factory(this), 1, condition_pos)
                    as *mut Expression;
            }
            Parser::collapse_conditional_chain(
                Self::impl_(this),
                &raw mut expr,
                condition,
                then_expression,
                else_expression,
                condition_pos,
                &raw const then_range,
            );
            if !else_found {
                condition = condition_or_else_expression;
                condition_pos = condition_or_else_pos;
            }
            if else_found {
                break;
            }
        }
        let end_pos = (*Scanner::location(Self::scanner(this))).end_pos;
        for else_range_beg_pos in rt::each(
            IntVector::begin_mut(&raw mut else_ranges_beg_pos),
            IntVector::end_mut(&raw mut else_ranges_beg_pos),
        ) {
            Parser::append_conditional_chain_else(
                Self::impl_(this),
                &raw mut expr,
                &SourceRange::with_start(*else_range_beg_pos, end_pos),
            );
        }
        expr
    }

    /// Precedence >= 4
    pub unsafe fn parse_binary_continuation(
        this: *mut Self,
        mut x: *mut Expression,
        prec: i32,
        mut prec1: i32,
    ) -> *mut Expression {
        loop {
            // prec1 >= 4
            while Token::precedence(Self::peek(this), (*this).accept_in) == prec1 {
                let mut right_range = SourceRange::new();
                let pos = Self::peek_position(this);
                let mut op = TokenValue::TemplateSpan;
                let y: *mut Expression = {
                    let _right_range_scope =
                        rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut right_range));
                    op = Self::next(this);
                    let is_right_associative = matches!(op, TokenValue::Exp);
                    let next_prec: i32 = if is_right_associative { prec1 } else { prec1.wrapping_add(1) };
                    Self::parse_binary_expression(this, next_prec)
                };
                // For now we distinguish between comparisons and other binary
                // operations.  (We could combine the two and get rid of this
                // code and AST node eventually.)
                if Token::is_compare_op(op) {
                    // We have a comparison.
                    let mut cmp = op;
                    match op {
                        TokenValue::NotEq => {
                            cmp = TokenValue::Eq;
                        }
                        TokenValue::NotEqStrict => {
                            cmp = TokenValue::EqStrict;
                        }
                        _ => {}
                    }
                    x = ast::AstNodeFactory::new_compare_operation(Self::factory(this), cmp, x, y, pos)
                        as *mut Expression;
                    if cmp != op {
                        // The comparison was negated - add a Not.
                        x = ast::AstNodeFactory::new_unary_operation(Self::factory(this), TokenValue::Not, x, pos)
                            as *mut Expression;
                    }
                } else if !Parser::shortcut_literal_binary_expression(Self::impl_(this), &raw mut x, y, op, pos)
                    && !Parser::collapse_nary_expression(
                        Self::impl_(this),
                        &raw mut x,
                        y,
                        op,
                        pos,
                        &raw const right_range,
                    )
                {
                    // We have a "normal" binary operation.
                    x = ast::AstNodeFactory::new_binary_operation(Self::factory(this), op, x, y, pos)
                        as *mut Expression;
                    if matches!(op, TokenValue::Or | TokenValue::And) {
                        Parser::record_binary_operation_source_range(Self::impl_(this), x, &raw const right_range);
                    }
                }
            }
            prec1 = prec1.wrapping_sub(1);
            if prec1 < prec {
                break;
            }
        }
        x
    }

    /// Precedence >= 4
    #[inline(always)]
    pub unsafe fn parse_binary_expression(this: *mut Self, prec: i32) -> *mut Expression {
        // "#foo in ShiftExpression" needs to be parsed separately, since private
        // identifiers are not valid PrimaryExpressions.
        if matches!(Self::peek(this), TokenValue::PrivateName) {
            let x = Self::parse_property_or_private_property_name(this, false);
            let prec1 = Token::precedence(Self::peek(this), (*this).accept_in);
            if !matches!(Self::peek(this), TokenValue::In) || prec1 < prec {
                Self::report_unexpected_token(this, TokenValue::PrivateName);
                return Parser::failure_expression(Self::impl_(this));
            }
            return Self::parse_binary_continuation(this, x, prec, prec1);
        }
        let x = Self::parse_unary_expression::<*mut Expression>(this);
        let prec1 = Token::precedence(Self::peek(this), (*this).accept_in);
        if prec1 >= prec {
            return Self::parse_binary_continuation(this, x, prec, prec1);
        }
        x
    }

    #[inline(never)]
    pub unsafe fn parse_unary_or_prefix_expression(this: *mut Self) -> *mut Expression {
        let op = Self::next(this);
        let pos = Self::position(this);
        // Assume "! function ..." indicates the function is likely to be called.
        if matches!(op, TokenValue::Not) && matches!(Self::peek(this), TokenValue::Function) {
            ParserBaseFunctionState::<Parser, *mut BreakableStatement>::set_next_function_is_likely_called(
                (*this).function_state,
            );
        }
        Self::check_stack_overflow(this);
        let expression_position = Self::peek_position(this);
        let mut expression = Self::parse_unary_expression::<*mut Expression>(this);
        if Token::is_unary_op(op) {
            if matches!(op, TokenValue::Delete) {
                if Parser::is_identifier(expression) && is_strict(Self::language_mode(this)) {
                    // "delete identifier" is a syntax error in strict mode.
                    Self::report_message(this, MessageTemplate::StrictDelete);
                    return Parser::failure_expression(Self::impl_(this));
                }
                if Parser::is_private_reference(expression) {
                    Self::report_message(this, MessageTemplate::DeletePrivateField);
                    return Parser::failure_expression(Self::impl_(this));
                }
            }
            if matches!(Self::peek(this), TokenValue::Exp) {
                Self::report_message_at_parser(
                    Self::impl_(this) as *mut Self,
                    ScannerLocation::with_b(pos, Self::peek_end_position(this)),
                    MessageTemplate::UnexpectedTokenUnaryExponentiation,
                );
                return Parser::failure_expression(Self::impl_(this));
            }
            // Allow the parser's implementation to rewrite the expression.
            return Parser::build_unary_expression(Self::impl_(this), expression, op, pos);
        }
        if Self::is_valid_reference_expression(this, expression) {
            if Parser::is_identifier(expression) {
                ExpressionScope::<ParserTypesParser, Parser>::mark_identifier_as_assigned(Self::expression_scope(this));
            }
        } else {
            ExpressionScope::<ParserTypesParser, Parser>::validate_as_expression::<
                FuncNameInferrer,
                ast::AstNodeFactory,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(Self::expression_scope(this));
            let early_error = false;
            expression = Self::rewrite_invalid_reference_expression(
                this,
                expression,
                expression_position,
                Self::end_position(this),
                MessageTemplate::InvalidLhsInPrefixOp,
                early_error,
            );
        }
        // prefix
        ast::AstNodeFactory::new_count_operation(Self::factory(this), op, true, expression, Self::position(this))
            as *mut Expression
    }

    #[inline(never)]
    pub unsafe fn parse_await_expression(this: *mut Self) -> *mut Expression {
        if is_module(ParserBaseFunctionState::<Parser, *mut BreakableStatement>::kind((*this).function_state)) {
            Parser::count_usage(Self::impl_(this), UseCounterFeature::TopLevelAwait);
        }
        ExpressionScope::<ParserTypesParser, Parser>::record_parameter_initializer_error::<
            FuncNameInferrer,
            ast::AstNodeFactory,
            ParserFormalParameters,
            *mut BreakableStatement,
        >(
            Self::expression_scope(this),
            Scanner::peek_location(Self::scanner(this)),
            MessageTemplate::AwaitExpressionFormalParameter,
        );
        let await_pos = Self::peek_position(this);
        Self::consume(this, TokenValue::Await);
        if Scanner::literal_contains_escapes(Self::scanner(this)) {
            Self::report_unexpected_token(Self::impl_(this) as *mut Self, TokenValue::EscapedKeyword);
        }
        Self::check_stack_overflow(this);
        let value = Self::parse_unary_expression::<*mut Expression>(this);
        // 'await' is a unary operator according to the spec, even though it's treated
        // specially in the parser.
        if matches!(Self::peek(this), TokenValue::Exp) {
            Self::report_message_at_parser(
                Self::impl_(this) as *mut Self,
                ScannerLocation::with_b(await_pos, Self::peek_end_position(this)),
                MessageTemplate::UnexpectedTokenUnaryExponentiation,
            );
            return Parser::failure_expression(Self::impl_(this));
        }
        let expr = &raw mut (*ast::AstNodeFactory::new_await(Self::factory(this), value, await_pos)).base.base;
        ParserBaseFunctionState::<Parser, *mut BreakableStatement>::add_suspend((*this).function_state);
        Parser::record_suspend_source_range(Self::impl_(this), expr, Self::position_after_semicolon(this));
        expr
    }

    #[inline(never)]
    pub unsafe fn parse_postfix_continuation(
        this: *mut Self,
        mut expression: *mut Expression,
        lhs_beg_pos: i32,
    ) -> *mut Expression {
        if !Self::is_valid_reference_expression(this, expression) {
            ExpressionScope::<ParserTypesParser, Parser>::validate_as_expression::<
                FuncNameInferrer,
                ast::AstNodeFactory,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(Self::expression_scope(this));
            let early_error = false;
            expression = Self::rewrite_invalid_reference_expression(
                this,
                expression,
                lhs_beg_pos,
                Self::end_position(this),
                MessageTemplate::InvalidLhsInPostfixOp,
                early_error,
            );
        }
        if Parser::is_identifier(expression) {
            ExpressionScope::<ParserTypesParser, Parser>::mark_identifier_as_assigned(Self::expression_scope(this));
        }
        let next = Self::next(this);
        // postfix
        ast::AstNodeFactory::new_count_operation(Self::factory(this), next, false, expression, Self::position(this))
            as *mut Expression
    }

    pub unsafe fn parse_left_hand_side_continuation(this: *mut Self, mut result: *mut Expression) -> *mut Expression {
        if matches!(Self::peek(this), TokenValue::LeftParen)
            && Parser::is_identifier(result)
            && matches!(Scanner::current_token(Self::scanner(this)), TokenValue::Async)
            && !Scanner::has_line_terminator_before_next(Self::scanner(this))
        {
            let mut pos = Self::position(this);
            rt::scoped!(
                ScopedList<*mut Expression>,
                args = <ScopedList<*mut Expression>>::new(Self::pointer_buffer(this))
            );
            let mut has_spread = false;
            {
                rt::object!(ArrowHeadParsingScope<ParserTypesParser, Parser>, maybe_arrow = ArrowHeadParsingScope::<ParserTypesParser, Parser>::construct::<FuncNameInferrer, ast::AstNodeFactory, ParserFormalParameters, *mut BreakableStatement>(Self::impl_(this), FunctionKind::AsyncArrowFunction, Self::peek_next_info_id(this)));
                rt::scoped!(ScopeSnapshot, scope_snapshot = ScopeSnapshot::new(Self::scope(this)));
                Self::parse_arguments(this, &raw mut args, &raw mut has_spread, ParsingArrowHeadFlag::MaybeArrowHead);
                if matches!(Self::peek(this), TokenValue::Arrow) {
                    FuncNameInferrer::remove_async_keyword_from_end(&raw mut (*this).fni);
                    (*this).next_arrow_function_info.scope =
                        ArrowHeadParsingScope::<ParserTypesParser, Parser>::validate_and_create_scope(maybe_arrow);
                    (*this).next_arrow_function_info.function_literal_id =
                        ArrowHeadParsingScope::<ParserTypesParser, Parser>::function_literal_id(maybe_arrow);
                    ScopeSnapshot::reparent(&raw mut scope_snapshot, (*this).next_arrow_function_info.scope);
                } else {
                    result = &raw mut (*ast::AstNodeFactory::new_call(
                        Self::factory(this),
                        result,
                        &raw const args,
                        pos,
                        has_spread,
                        0,
                        false,
                    ))
                    .base
                    .base;
                    ArrowHeadParsingScope::<ParserTypesParser, Parser>::validate_expression::<
                        FuncNameInferrer,
                        ast::AstNodeFactory,
                        ParserFormalParameters,
                        *mut BreakableStatement,
                    >(maybe_arrow);
                    FuncNameInferrer::remove_last_function(&raw mut (*this).fni);
                }
            }
            if matches!(Self::peek(this), TokenValue::Arrow) {
                ExpressionScope::<ParserTypesParser, Parser>::remove_async_keyword::<
                    FuncNameInferrer,
                    ast::AstNodeFactory,
                    ParserFormalParameters,
                    *mut BreakableStatement,
                >(Self::expression_scope(this));
                // async () => ...
                if <ScopedList<*mut Expression>>::length(&raw const args) == 0 {
                    return ast::AstNodeFactory::new_empty_parentheses(Self::factory(this), pos) as *mut Expression;
                }
                // async ( Arguments ) => ...
                result = Parser::expression_list_to_expression(Self::impl_(this), &raw const args);
                Expression::mark_parenthesized(result);
                return result;
            }
            if !Token::is_property_or_call(Self::peek(this)) {
                return result;
            }
        }
        let mut optional_chaining = false;
        let mut is_optional = false;
        let mut optional_link_begin: i32 = 0;
        loop {
            'next: {
                match Self::peek(this) {
                    TokenValue::QuestionPeriod => {
                        if is_optional {
                            Self::report_unexpected_token(this, Self::peek(this));
                            return Parser::failure_expression(Self::impl_(this));
                        }
                        // Include the ?. in the source range position.
                        optional_link_begin = (*Scanner::peek_location(Self::scanner(this))).beg_pos;
                        Self::consume(this, TokenValue::QuestionPeriod);
                        is_optional = true;
                        optional_chaining = true;
                        if Token::is_property_or_call(Self::peek(this)) {
                            break 'next;
                        }
                        let mut pos = Self::position(this);
                        let key = Self::parse_property_or_private_property_name(this, true);
                        result = ast::AstNodeFactory::new_property(Self::factory(this), result, key, pos, is_optional)
                            as *mut Expression;
                    }
                    // Property
                    TokenValue::LeftBracket => {
                        Self::consume(this, TokenValue::LeftBracket);
                        let mut pos = Self::position(this);
                        let index = Self::parse_expression::<*mut Expression>(this);
                        result = ast::AstNodeFactory::new_property(Self::factory(this), result, index, pos, is_optional)
                            as *mut Expression;
                        Self::expect(this, TokenValue::RightBracket);
                    }
                    // Property
                    TokenValue::Period => {
                        if is_optional {
                            Self::report_unexpected_token(this, Self::next(this));
                            return Parser::failure_expression(Self::impl_(this));
                        }
                        Self::consume(this, TokenValue::Period);
                        let mut pos = Self::position(this);
                        let key = Self::parse_property_or_private_property_name(this, true);
                        result = ast::AstNodeFactory::new_property(Self::factory(this), result, key, pos, is_optional)
                            as *mut Expression;
                    }
                    // Call
                    TokenValue::LeftParen => {
                        let pos: i32;
                        if Token::is_callable(Scanner::current_token(Self::scanner(this))) {
                            // For call of an identifier we want to report position of
                            // the identifier as position of the call in the stack trace.
                            pos = Self::position(this);
                        } else {
                            // For other kinds of calls we record position of the parenthesis as
                            // position of the call. Note that this is extremely important for
                            // expressions of the form function(){...}() for which call position
                            // should not point to the closing brace otherwise it will intersect
                            // with positions recorded for function literal and confuse debugger.
                            pos = Self::peek_position(this);
                            // Also the trailing parenthesis are a hint that the function will
                            // be called immediately. If we happen to have parsed a preceding
                            // function literal eagerly, we can also compile it eagerly.
                            if (*result).base.is_function_literal() {
                                FunctionLiteral::set_should_eager_compile(AstNode::as_function_literal_mut(
                                    result as *mut AstNode,
                                ));
                            }
                        }
                        let mut has_spread = false;
                        rt::scoped!(
                            ScopedList<*mut Expression>,
                            args = <ScopedList<*mut Expression>>::new(Self::pointer_buffer(this))
                        );
                        Self::parse_arguments(
                            this,
                            &raw mut args,
                            &raw mut has_spread,
                            ParsingArrowHeadFlag::CertainlyNotArrowHead,
                        );
                        // Keep track of eval() calls since they disable all local variable
                        // optimizations.
                        // The calls that need special treatment are the
                        // direct eval calls. These calls are all of the form eval(...), with
                        // no explicit receiver.
                        // These calls are marked as potentially direct eval calls. Whether
                        // they are actually direct calls to eval is determined at run time.
                        let mut eval_scope_info_index: i32 = 0;
                        if Self::check_possible_eval_call::<*mut Expression, *const AstRawString>(
                            this,
                            result,
                            is_optional,
                            Self::scope(this),
                        ) {
                            eval_scope_info_index = Self::get_next_info_id(this);
                            if !BitField::<u32, 11, 20, u32>::is_valid::<{ BitField::<u32, 11, 20, u32>::MAX }>(
                                eval_scope_info_index.wrapping_add((*this).max_drift) as u32,
                            ) {
                                Self::report_message(this, MessageTemplate::TooManyEvals);
                                return Parser::failure_expression(Self::impl_(this));
                            }
                        }
                        result = &raw mut (*ast::AstNodeFactory::new_call(
                            Self::factory(this),
                            result,
                            &raw const args,
                            pos,
                            has_spread,
                            eval_scope_info_index,
                            is_optional,
                        ))
                        .base
                        .base;
                        FuncNameInferrer::remove_last_function(&raw mut (*this).fni);
                    }
                    _ => {
                        // Template literals in/after an Optional Chain not supported:
                        if optional_chaining {
                            Self::report_message_at_parser(
                                Self::impl_(this) as *mut Self,
                                *Scanner::peek_location(Self::scanner(this)),
                                MessageTemplate::OptionalChainingNoTemplate,
                            );
                            return Parser::failure_expression(Self::impl_(this));
                        }
                        // Tagged Template
                        result = Self::parse_template_literal(this, result, Self::position(this), true);
                    }
                }
                if is_optional {
                    let chain_link_range = SourceRange::with_start(optional_link_begin, Self::end_position(this));
                    Parser::record_expression_source_range(Self::impl_(this), result, &raw const chain_link_range);
                    is_optional = false;
                }
            }
            if !Token::is_property_or_call(Self::peek(this)) {
                break;
            }
        }
        if optional_chaining {
            return ast::AstNodeFactory::new_optional_chain(Self::factory(this), result) as *mut Expression;
        }
        result
    }

    pub unsafe fn parse_member_with_present_new_prefixes_expression(this: *mut Self) -> *mut Expression {
        // NewExpression ::
        //   ('new')+ MemberExpression
        //
        // new_target ::
        //   'new' '.' 'target'
        //
        // ImportMeta :
        //    import . meta

        // The grammar for new expressions is pretty warped. We can have several 'new'
        // keywords following each other, and then a MemberExpression. When we see '('
        // after the MemberExpression, it's associated with the rightmost unassociated
        // 'new' to create a NewExpression with arguments. However, a NewExpression
        // can also occur without arguments.

        // Examples of new expression:
        // new foo.bar().baz means (new (foo.bar)()).baz
        // new foo()() means (new foo())()
        // new new foo()() means (new (new foo())())
        // new new foo means new (new foo)
        // new new foo() means new (new foo())
        // new new foo().bar().baz means (new (new foo()).bar()).baz
        // new super.x means new (super.x)
        // new import.meta.foo means (new (import.meta.foo)())
        Self::consume(this, TokenValue::New);
        let new_pos = Self::position(this);
        Self::check_stack_overflow(this);
        let mut result: *mut Expression;
        if matches!(Self::peek(this), TokenValue::Import) {
            result = Self::parse_import_expressions(this);
            if (*result).base.is_import_call_expression() {
                // new import() and new import.source() are never allowed.
                // new import().prop and new import.source().prop are not allowed as well.
                Self::report_message_at_parser(
                    Self::impl_(this) as *mut Self,
                    *Scanner::location(Self::scanner(this)),
                    MessageTemplate::ImportCallNotNewExpression,
                );
                return Parser::failure_expression(Self::impl_(this));
            }
            // import.meta is a valid MemberExpression.
            result = Self::parse_member_expression_continuation::<*mut Expression>(this, result);
        } else if matches!(Self::peek(this), TokenValue::Period) {
            result = Self::parse_new_target_expression(this);
            return Self::parse_member_expression_continuation::<*mut Expression>(this, result);
        } else {
            result = Self::parse_member_expression::<*mut Expression>(this);
            if (*result).base.is_super_call_reference() {
                // new super() is never allowed
                Self::report_message_at_parser(
                    Self::impl_(this) as *mut Self,
                    *Scanner::location(Self::scanner(this)),
                    MessageTemplate::UnexpectedSuper,
                );
                return Parser::failure_expression(Self::impl_(this));
            }
        }
        if matches!(Self::peek(this), TokenValue::LeftParen) {
            // NewExpression with arguments.
            {
                rt::scoped!(
                    ScopedList<*mut Expression>,
                    args = <ScopedList<*mut Expression>>::new(Self::pointer_buffer(this))
                );
                let mut has_spread = false;
                Self::parse_arguments(
                    this,
                    &raw mut args,
                    &raw mut has_spread,
                    ParsingArrowHeadFlag::CertainlyNotArrowHead,
                );
                result = &raw mut (*ast::AstNodeFactory::new_call_new(
                    Self::factory(this),
                    result,
                    &raw const args,
                    new_pos,
                    has_spread,
                ))
                .base
                .base;
            }
            // The expression can still continue with . or [ after the arguments.
            return Self::parse_member_expression_continuation::<*mut Expression>(this, result);
        }
        if matches!(Self::peek(this), TokenValue::QuestionPeriod) {
            Self::report_message_at_parser(
                Self::impl_(this) as *mut Self,
                *Scanner::peek_location(Self::scanner(this)),
                MessageTemplate::OptionalChainingNoNew,
            );
            return Parser::failure_expression(Self::impl_(this));
        }
        // NewExpression without arguments.
        rt::scoped!(ScopedList<*mut Expression>, args = <ScopedList<*mut Expression>>::new(Self::pointer_buffer(this)));
        &raw mut (*ast::AstNodeFactory::new_call_new(Self::factory(this), result, &raw const args, new_pos, false))
            .base
            .base
    }

    pub unsafe fn parse_function_expression(this: *mut Self) -> *mut Expression {
        Self::consume(this, TokenValue::Function);
        let function_token_position = Self::position(this);
        let function_kind: FunctionKind = if Self::check(this, TokenValue::Mul) {
            FunctionKind::GeneratorFunction
        } else {
            FunctionKind::NormalFunction
        };
        let mut name: *const AstRawString = std::ptr::null::<AstRawString>();
        let is_strict_reserved_name = Token::is_strict_reserved_word(Self::peek(this));
        let mut function_name_location = ScannerLocation::invalid();
        let mut function_syntax_kind = FunctionSyntaxKind::AnonymousExpression;
        if Parser::parsing_dynamic_function_declaration(Self::impl_(this)) {
            // We don't want dynamic functions to actually declare their name
            // "anonymous". We just want that name in the toString().
            Self::consume(this, TokenValue::Identifier);
        } else if Self::peek_any_identifier(this) {
            name = Self::parse_identifier_with_function_kind::<*const AstRawString>(this, function_kind);
            function_name_location = *Scanner::location(Self::scanner(this));
            function_syntax_kind = FunctionSyntaxKind::NamedExpression;
        }
        let result = Parser::parse_function_literal(
            Self::impl_(this),
            name,
            function_name_location,
            if is_strict_reserved_name {
                FunctionNameValidity::FunctionNameIsStrictReserved
            } else {
                FunctionNameValidity::FunctionNameValidityUnknown
            },
            function_kind,
            function_token_position,
            function_syntax_kind,
            Self::language_mode(this),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
        );
        // TODO(verwaest): FailureFunctionLiteral?
        if Parser::is_null::<FunctionLiteral>(result) {
            return Parser::failure_expression(Self::impl_(this));
        }
        result as *mut Expression
    }

    pub unsafe fn parse_import_expressions(this: *mut Self) -> *mut Expression {
        // import_call[Yield, Await] :
        //   import ( AssignmentExpression[+In, ?Yield, ?Await] )
        //   import . source ( AssignmentExpression[+In, ?Yield, ?Await] )
        //   import . defer ( AssignmentExpression[+In, ?Yield, ?Await] )
        //
        // ImportMeta : import . meta

        Self::consume(this, TokenValue::Import);
        let pos = Self::position(this);
        let mut phase = ModuleImportPhase::Evaluation;
        // Distinguish import meta and import phase calls.
        if Self::check(this, TokenValue::Period) {
            if V8_FLAGS.js_source_phase_imports.to_bool()
                && Self::check_contextual_keyword(this, AstValueFactory::source_string(Self::ast_value_factory(this)))
            {
                phase = ModuleImportPhase::Source;
            } else if V8_FLAGS.js_defer_import_eval.to_bool()
                && Self::check_contextual_keyword(this, AstValueFactory::defer_string(Self::ast_value_factory(this)))
            {
                phase = ModuleImportPhase::Defer;
            } else {
                Self::expect_contextual_keyword(
                    this,
                    AstValueFactory::meta_string(Self::ast_value_factory(this)),
                    c"import.meta".as_ptr(),
                    pos,
                );
                if !Self::has_module_in_scope_chain(this) && !Self::is_parsing_while_debugging(this) {
                    Self::report_message_at_parser(
                        Self::impl_(this) as *mut Self,
                        *Scanner::location(Self::scanner(this)),
                        MessageTemplate::ImportMetaOutsideModule,
                    );
                    return Parser::failure_expression(Self::impl_(this));
                }
                return Parser::import_meta_expression(Self::impl_(this), pos);
            }
        }
        if !matches!(Self::peek(this), TokenValue::LeftParen) {
            if !(*Self::flags(this)).is_module() {
                Self::report_message_at_parser(
                    Self::impl_(this) as *mut Self,
                    *Scanner::location(Self::scanner(this)),
                    MessageTemplate::ImportOutsideModule,
                );
            } else {
                Self::report_unexpected_token(this, Self::next(this));
            }
            return Parser::failure_expression(Self::impl_(this));
        }
        Self::consume(this, TokenValue::LeftParen);
        if matches!(Self::peek(this), TokenValue::RightParen) {
            Self::report_message_at_parser(
                Self::impl_(this) as *mut Self,
                *Scanner::location(Self::scanner(this)),
                MessageTemplate::ImportMissingSpecifier,
            );
            return Parser::failure_expression(Self::impl_(this));
        }
        let _scope = rt::scoped(AcceptINScopeParser::new(this, true));
        let specifier = Self::parse_assignment_expression::<*mut Expression>(this);
        // TODO(42204365): Enable import attributes with source phase import once
        // specified.
        if V8_FLAGS.harmony_import_attributes.to_bool()
            && !matches!(phase, ModuleImportPhase::Source)
            && Self::check(this, TokenValue::Comma)
        {
            if Self::check(this, TokenValue::RightParen) {
                // A trailing comma allowed after the specifier.
                return ast::AstNodeFactory::new_import_call_expression(Self::factory(this), specifier, phase, pos)
                    as *mut Expression;
            } else {
                let import_options = Self::parse_assignment_expression::<*mut Expression>(this);
                // A trailing comma is allowed after the import
                // attributes.
                Self::check(this, TokenValue::Comma);
                Self::expect(this, TokenValue::RightParen);
                return ast::AstNodeFactory::new_import_call_expression_expression(
                    Self::factory(this),
                    specifier,
                    phase,
                    import_options,
                    pos,
                ) as *mut Expression;
            }
        }
        Self::expect(this, TokenValue::RightParen);
        ast::AstNodeFactory::new_import_call_expression(Self::factory(this), specifier, phase, pos) as *mut Expression
    }

    pub unsafe fn parse_super_expression(this: *mut Self) -> *mut Expression {
        Self::consume(this, TokenValue::Super);
        let pos = Self::position(this);
        let scope = Self::get_receiver_scope(this);
        let kind = DeclarationScope::function_kind(scope);
        if is_concise_method(kind) || is_accessor_function(kind) || is_class_constructor(kind) {
            if Token::is_property(Self::peek(this)) {
                if matches!(Self::peek(this), TokenValue::Period)
                    && matches!(Self::peek_ahead(this), TokenValue::PrivateName)
                {
                    Self::consume(this, TokenValue::Period);
                    Self::consume(this, TokenValue::PrivateName);
                    Self::report_message(Self::impl_(this) as *mut Self, MessageTemplate::UnexpectedPrivateField);
                    return Parser::failure_expression(Self::impl_(this));
                }
                DeclarationScope::record_super_property_usage(scope);
                Self::use_this(this);
                return Parser::new_super_property_reference(Self::impl_(this), pos);
            }
            if matches!(Self::peek(this), TokenValue::QuestionPeriod) {
                Self::consume(this, TokenValue::QuestionPeriod);
                Self::report_message(Self::impl_(this) as *mut Self, MessageTemplate::OptionalChainingNoSuper);
                return Parser::failure_expression(Self::impl_(this));
            }
            // super() is only allowed in derived constructor. new super() is never
            // allowed; it's reported as an error by
            // parse_member_with_present_new_prefixes_expression.
            if matches!(Self::peek(this), TokenValue::LeftParen)
                && (is_derived_constructor(kind)
                    || Scope::from_scope_info(Scope::get_closure_scope_mut(Self::scope(this)) as *const Scope))
            {
                // TODO(rossberg): This might not be the correct FunctionState for the
                // method here.
                ExpressionScope::<ParserTypesParser, Parser>::record_this_use(Self::expression_scope(this));
                Self::use_this(this);
                return Parser::new_super_call_reference(Self::impl_(this), pos) as *mut Expression;
            }
        } else if Scope::from_scope_info(Scope::get_closure_scope_mut(Self::scope(this)) as *const Scope) {
            if Token::is_property(Self::peek(this)) {
                return Parser::new_super_property_reference(Self::impl_(this), pos);
            }
            if matches!(Self::peek(this), TokenValue::LeftParen) {
                return Parser::new_super_call_reference(Self::impl_(this), pos) as *mut Expression;
            }
        }
        Self::report_message_at_parser(
            Self::impl_(this) as *mut Self,
            *Scanner::location(Self::scanner(this)),
            MessageTemplate::UnexpectedSuper,
        );
        Parser::failure_expression(Self::impl_(this))
    }

    pub unsafe fn parse_new_target_expression(this: *mut Self) -> *mut Expression {
        let pos = Self::position(this);
        Self::consume(this, TokenValue::Period);
        Self::expect_contextual_keyword(
            this,
            AstValueFactory::target_string(Self::ast_value_factory(this)),
            c"new.target".as_ptr(),
            pos,
        );
        if !Scope::is_function_scope(Self::get_receiver_scope(this) as *const Scope)
            && !Scope::from_scope_info(Scope::get_closure_scope_mut(Self::scope(this)) as *const Scope)
        {
            Self::report_message_at_parser(
                Self::impl_(this) as *mut Self,
                *Scanner::location(Self::scanner(this)),
                MessageTemplate::UnexpectedNewTarget,
            );
            return Parser::failure_expression(Self::impl_(this));
        }
        Parser::new_target_expression(Self::impl_(this), pos)
    }

    pub unsafe fn do_parse_member_expression_continuation(
        this: *mut Self,
        mut expression: *mut Expression,
    ) -> *mut Expression {
        // Parses this part of MemberExpression:
        // ('[' Expression ']' | '.' Identifier | TemplateLiteral)*
        loop {
            match Self::peek(this) {
                TokenValue::LeftBracket => {
                    Self::consume(this, TokenValue::LeftBracket);
                    let mut pos = Self::position(this);
                    let index = Self::parse_expression::<*mut Expression>(this);
                    expression = ast::AstNodeFactory::new_property(Self::factory(this), expression, index, pos, false)
                        as *mut Expression;
                    Parser::push_property_name(Self::impl_(this), index);
                    Self::expect(this, TokenValue::RightBracket);
                }
                TokenValue::Period => {
                    Self::consume(this, TokenValue::Period);
                    let mut pos = Self::peek_position(this);
                    let key = Self::parse_property_or_private_property_name(this, true);
                    expression = ast::AstNodeFactory::new_property(Self::factory(this), expression, key, pos, false)
                        as *mut Expression;
                }
                _ => {
                    let pos: i32;
                    if matches!(Scanner::current_token(Self::scanner(this)), TokenValue::Identifier) {
                        pos = Self::position(this);
                    } else {
                        pos = Self::peek_position(this);
                        if (*expression).base.is_function_literal() {
                            // If the tag function looks like an IIFE, set_parenthesized() to
                            // force eager compilation.
                            FunctionLiteral::set_should_eager_compile(AstNode::as_function_literal_mut(
                                expression as *mut AstNode,
                            ));
                        }
                    }
                    expression = Self::parse_template_literal(this, expression, pos, true);
                }
            }
            if !Token::is_member(Self::peek(this)) {
                break;
            }
        }
        expression
    }

    #[inline(always)]
    pub unsafe fn parse_formal_parameter(this: *mut Self, parameters: *mut ParserFormalParameters) {
        // FormalParameter[Yield,GeneratorParameter] :
        //   BindingElement[?Yield, ?GeneratorParameter]
        let _fni_state = rt::scoped(FuncNameInferrerState::new(&raw mut (*this).fni));
        let pos = Self::peek_position(this);
        let mut declaration_it = <ThreadedListBase<Declaration>>::end_mut(Scope::declarations(Self::scope(this)));
        let pattern = Self::parse_binding_pattern(this);
        if Parser::is_identifier(pattern) {
            Self::classify_parameter::<*const AstRawString>(
                this,
                Parser::as_identifier(pattern),
                pos,
                Self::end_position(this),
            );
        } else {
            (*parameters).base.is_simple = false;
        }
        let mut initializer: *mut Expression = std::ptr::null_mut::<Expression>();
        if Self::check(this, TokenValue::Assign) {
            (*parameters).base.is_simple = false;
            if (*parameters).base.has_rest {
                Self::report_message(this, MessageTemplate::RestDefaultInitializer);
                return;
            }
            let _accept_in_scope = rt::scoped(AcceptINScopeParser::new(this, true));
            initializer = Self::parse_assignment_expression::<*mut Expression>(this);
            Parser::set_function_name_from_identifier_ref(Self::impl_(this), initializer, pattern);
        }
        let declaration_end = <ThreadedListBase<Declaration>>::end_mut(Scope::declarations(Self::scope(this)));
        let initializer_end = Self::end_position(this);
        while !declaration_it.eq(declaration_end) {
            Variable::set_initializer_position(
                Declaration::var(<ThreadedListBaseIterator<Declaration>>::arrow(&raw mut declaration_it)),
                initializer_end,
            );
            <ThreadedListBaseIterator<Declaration>>::inc(&raw mut declaration_it);
        }
        Parser::add_formal_parameter(
            Self::impl_(this),
            parameters,
            pattern,
            initializer,
            Self::end_position(this),
            (*parameters).base.has_rest,
        );
    }

    pub unsafe fn parse_formal_parameter_list(this: *mut Self, parameters: *mut ParserFormalParameters) {
        // FormalParameters[Yield] :
        //   [empty]
        //   FunctionRestParameter[?Yield]
        //   FormalParameterList[?Yield]
        //   FormalParameterList[?Yield] ,
        //   FormalParameterList[?Yield] , FunctionRestParameter[?Yield]
        //
        // FormalParameterList[Yield] :
        //   FormalParameter[?Yield]
        //   FormalParameterList[?Yield] , FormalParameter[?Yield]
        let _scope = rt::scoped(ParameterParsingScope::<Parser, ParserFormalParameters>::new::<
            FuncNameInferrer,
            ast::AstNodeFactory,
            ParserTypesParser,
            *mut BreakableStatement,
        >(Self::impl_(this), parameters));
        if !matches!(Self::peek(this), TokenValue::RightParen) {
            loop {
                (*parameters).base.has_rest = Self::check(this, TokenValue::Ellipsis);
                Self::parse_formal_parameter(this, parameters);
                if (*parameters).base.has_rest {
                    (*parameters).base.is_simple = false;
                    if matches!(Self::peek(this), TokenValue::Comma) {
                        Self::report_message_at_parser(
                            Self::impl_(this) as *mut Self,
                            *Scanner::peek_location(Self::scanner(this)),
                            MessageTemplate::ParamAfterRest,
                        );
                        return;
                    }
                    break;
                }
                if !Self::check(this, TokenValue::Comma) {
                    break;
                }
                if matches!(Self::peek(this), TokenValue::RightParen) {
                    // allow the trailing comma
                    break;
                }
            }
        }
        // receiver
        if (*parameters).base.arity.wrapping_add(1) > Code::MAX_ARGUMENTS {
            Self::report_message(this, MessageTemplate::TooManyParameters);
            return;
        }
        Parser::declare_formal_parameters(Self::impl_(this), parameters);
    }

    pub unsafe fn parse_variable_declarations(
        this: *mut Self,
        var_context: VariableDeclarationContext,
        parsing_result: *mut DeclarationParsingResult<Parser, *mut Expression>,
        names: *mut ZoneList<*const AstRawString>,
    ) {
        // VariableDeclarations ::
        //   ('var' | 'const' | 'let' | 'using' | 'await using') (Identifier ('='
        //   AssignmentExpression)?)+[',']
        //
        // ES6:
        // FIXME(marja, nikolaos): Add an up-to-date comment about ES6 variable
        // declaration syntax.

        (*parsing_result).descriptor.kind = VariableKind::NORMAL_VARIABLE;
        (*parsing_result).descriptor.declaration_pos = Self::peek_position(this);
        (*parsing_result).descriptor.initialization_pos = Self::peek_position(this);
        let mut target_scope = Self::scope(this);
        match Self::peek(this) {
            TokenValue::Var => {
                (*parsing_result).descriptor.mode = VariableMode::Var;
                target_scope = Scope::get_declaration_scope(Self::scope(this)) as *mut Scope;
                Self::consume(this, TokenValue::Var);
            }
            TokenValue::Const => {
                Self::consume(this, TokenValue::Const);
                (*parsing_result).descriptor.mode = VariableMode::Const;
            }
            TokenValue::Let => {
                Self::consume(this, TokenValue::Let);
                (*parsing_result).descriptor.mode = VariableMode::Let;
            }
            TokenValue::Using => {
                // using [no LineTerminator here] BindingList[?In, ?Yield, ?Await,
                // ~Pattern] ;
                Self::consume(this, TokenValue::Using);
                Parser::count_usage(Self::impl_(this), UseCounterFeature::ExplicitResourceManagement);
                (*parsing_result).descriptor.mode = VariableMode::Using;
            }
            TokenValue::Await => {
                // CoverAwaitExpressionAndAwaitUsingDeclarationHead[?Yield] [no
                // LineTerminator here] BindingList[?In, ?Yield, +Await, ~Pattern];
                Self::consume(this, TokenValue::Await);
                if Scanner::literal_contains_escapes(Self::scanner(this)) {
                    Self::report_unexpected_token(Self::impl_(this) as *mut Self, TokenValue::EscapedKeyword);
                }
                Self::consume(this, TokenValue::Using);
                Parser::count_usage(Self::impl_(this), UseCounterFeature::ExplicitResourceManagement);
                (*parsing_result).descriptor.mode = VariableMode::AwaitUsing;
                if !Scope::has_await_using_declaration(target_scope) {
                    ParserBaseFunctionState::<Parser, *mut BreakableStatement>::add_suspend((*this).function_state);
                }
            }
            _ => {
                // by current callers
                unreachable!();
            }
        }
        rt::object!(VariableDeclarationParsingScope<ParserTypesParser, Parser>, declaration = VariableDeclarationParsingScope::<ParserTypesParser, Parser>::construct::<FuncNameInferrer, ast::AstNodeFactory, ParserFormalParameters, *mut BreakableStatement>(Self::impl_(this), (*parsing_result).descriptor.mode, names));
        let mut declaration_it = <ThreadedListBase<Declaration>>::end_mut(Scope::declarations(target_scope));
        let bindings_start = Self::peek_position(this);
        loop {
            {
                // Parse binding pattern.
                let _fni_state = rt::scoped(FuncNameInferrerState::new(&raw mut (*this).fni));
                let decl_pos = Self::peek_position(this);
                // Check for an identifier first, so that we can elide the pattern in cases
                // where there is no initializer (and so no proxy needs to be created).
                let name: *const AstRawString;
                let pattern: *mut Expression;
                if Token::is_any_identifier(Self::peek(this)) {
                    name = Self::parse_and_classify_identifier::<*const AstRawString>(this, Self::next(this));
                    if is_strict(Self::language_mode(this)) && Parser::is_eval_or_arguments(Self::impl_(this), name) {
                        Self::report_message_at_parser(
                            Self::impl_(this) as *mut Self,
                            *Scanner::location(Self::scanner(this)),
                            MessageTemplate::StrictEvalArguments,
                        );
                        return;
                    }
                    if matches!(Self::peek(this), TokenValue::Assign)
                        || (matches!(var_context, VariableDeclarationContext::ForStatement)
                            && Self::peek_in_or_of(this))
                        || matches!((*parsing_result).descriptor.mode, VariableMode::Let)
                    {
                        // Assignments need the variable expression for the assignment LHS, and
                        // for of/in will need it later, so create the expression now.
                        pattern =
                            Parser::expression_from_identifier(Self::impl_(this), name, decl_pos, InferName::new(true))
                                as *mut Expression;
                    } else {
                        // Otherwise, elide the variable expression and just declare it.
                        Parser::declare_identifier(Self::impl_(this), name, decl_pos);
                        pattern = std::ptr::null_mut::<Expression>();
                    }
                } else if !matches!((*parsing_result).descriptor.mode, VariableMode::Using | VariableMode::AwaitUsing) {
                    name = std::ptr::null::<AstRawString>();
                    pattern = Self::parse_binding_pattern(this);
                } else {
                    // `using` declarations should have an identifier.
                    Self::report_message_at_i8::<6>(
                        Self::impl_(this) as *mut Self,
                        *Scanner::peek_location((*this).scanner),
                        MessageTemplate::DeclarationMissingInitializer,
                        rt::literal(b"using\0"),
                    );
                    return;
                }
                let mut variable_loc = *Scanner::location(Self::scanner(this));
                let mut value: *mut Expression = std::ptr::null_mut::<Expression>();
                let mut value_beg_pos = NO_SOURCE_POSITION;
                if Self::check(this, TokenValue::Assign) {
                    {
                        value_beg_pos = Self::peek_position(this);
                        let _scope = rt::scoped(AcceptINScopeParser::new(
                            this,
                            !matches!(var_context, VariableDeclarationContext::ForStatement),
                        ));
                        value = Self::parse_assignment_expression::<*mut Expression>(this);
                    }
                    variable_loc.end_pos = Self::end_position(this);
                    if !(*parsing_result).first_initializer_loc.is_valid() {
                        (*parsing_result).first_initializer_loc = variable_loc;
                    }
                    // Don't infer if it is "a = function(){...}();"-like expression.
                    if Parser::is_identifier(pattern) {
                        if !(*value).base.is_call() && !(*value).base.is_call_new() {
                            FuncNameInferrer::infer(&raw mut (*this).fni);
                        } else {
                            FuncNameInferrer::remove_last_function(&raw mut (*this).fni);
                        }
                    }
                    Parser::set_function_name_from_identifier_ref(Self::impl_(this), value, pattern);
                } else if !matches!(var_context, VariableDeclarationContext::ForStatement) || !Self::peek_in_or_of(this)
                {
                    // ES6 'const' and binding patterns require initializers.
                    if is_immutable_lexical_variable_mode((*parsing_result).descriptor.mode)
                        || Parser::is_null_ast_raw_string(name)
                    {
                        Self::report_message_at::<i8>(
                            Self::impl_(this) as *mut Self,
                            ScannerLocation::with_b(decl_pos, Self::end_position(this)),
                            MessageTemplate::DeclarationMissingInitializer,
                            if Parser::is_null_ast_raw_string(name) {
                                c"destructuring".as_ptr()
                            } else {
                                immutable_lexical_variable_mode_to_string((*parsing_result).descriptor.mode)
                            },
                        );
                        return;
                    }
                    // 'let x' initializes 'x' to undefined.
                    if matches!((*parsing_result).descriptor.mode, VariableMode::Let) {
                        value = ast::AstNodeFactory::new_undefined_literal(Self::factory(this), Self::position(this))
                            as *mut Expression;
                    }
                }
                let initializer_position = Self::end_position(this);
                let declaration_end = <ThreadedListBase<Declaration>>::end_mut(Scope::declarations(target_scope));
                while !declaration_it.eq(declaration_end) {
                    Variable::set_initializer_position(
                        Declaration::var(<ThreadedListBaseIterator<Declaration>>::arrow(&raw mut declaration_it)),
                        initializer_position,
                    );
                    <ThreadedListBaseIterator<Declaration>>::inc(&raw mut declaration_it);
                }
                // Patterns should be elided iff. they don't have an initializer.
                let mut decl = DeclarationParsingResultDeclaration::<Parser, *mut Expression>::new(pattern, value);
                decl.value_beg_pos = value_beg_pos;
                VectorDeclarationParsingResultDeclaration::push_back_copy_6(
                    &raw mut (*parsing_result).declarations,
                    &raw const decl,
                );
            }
            if !Self::check(this, TokenValue::Comma) {
                break;
            }
        }
        (*parsing_result).bindings_loc = ScannerLocation::with_b(bindings_start, Self::end_position(this));
    }

    pub unsafe fn parse_function_declaration(this: *mut Self) -> *mut Statement {
        Self::consume(this, TokenValue::Function);
        let pos = Self::position(this);
        let flags = ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsNormal);
        if Self::check(this, TokenValue::Mul) {
            Self::report_message_at_parser(
                Self::impl_(this) as *mut Self,
                *Scanner::location(Self::scanner(this)),
                MessageTemplate::GeneratorInSingleStatementContext,
            );
            return std::ptr::null_mut::<Statement>();
        }
        Self::parse_hoistable_declaration_i32(
            this,
            pos,
            flags,
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            false,
        )
    }

    pub unsafe fn parse_hoistable_declaration_i32(
        this: *mut Self,
        pos: i32,
        mut flags: ParseFunctionFlags,
        names: *mut ZoneList<*const AstRawString>,
        default_export: bool,
    ) -> *mut Statement {
        Self::check_stack_overflow(this);
        // FunctionDeclaration ::
        //   'function' Identifier '(' FormalParameters ')' '{' FunctionBody '}'
        //   'function' '(' FormalParameters ')' '{' FunctionBody '}'
        // GeneratorDeclaration ::
        //   'function' '*' Identifier '(' FormalParameters ')' '{' FunctionBody '}'
        //   'function' '*' '(' FormalParameters ')' '{' FunctionBody '}'
        //
        // The anonymous forms are allowed iff [default_export] is true.
        //
        // 'function' and '*' (if present) have been consumed by the caller.

        if bitand_4::<ParseFunctionFlag, u8>(flags, ParseFunctionFlag::IsAsync).to_u8() != 0
            && Self::check(this, TokenValue::Mul)
        {
            // Async generator
            ParseFunctionFlags::bitor_assign(&raw mut flags, ParseFunctionFlag::IsGenerator);
        }
        let mut name = std::ptr::null::<AstRawString>();
        let mut name_validity = FunctionNameValidity::FunctionNameIsStrictReserved;
        let mut variable_name = std::ptr::null::<AstRawString>();
        if matches!(Self::peek(this), TokenValue::LeftParen) {
            if default_export {
                Parser::get_default_strings(Self::impl_(this), &raw mut name, &raw mut variable_name);
                name_validity = FunctionNameValidity::SkipFunctionNameCheck;
            } else {
                Self::report_message(this, MessageTemplate::MissingFunctionName);
                return std::ptr::null_mut::<Statement>();
            }
        } else {
            let is_strict_reserved = Token::is_strict_reserved_word(Self::peek(this));
            name = Self::parse_identifier(this);
            name_validity = if is_strict_reserved {
                FunctionNameValidity::FunctionNameIsStrictReserved
            } else {
                FunctionNameValidity::FunctionNameValidityUnknown
            };
            variable_name = name;
        }
        let _fni_state = rt::scoped(FuncNameInferrerState::new(&raw mut (*this).fni));
        Parser::push_enclosing_name(Self::impl_(this), name);
        let function_kind = Self::function_kind_for(this, flags);
        let function = Parser::parse_function_literal(
            Self::impl_(this),
            name,
            *Scanner::location(Self::scanner(this)),
            name_validity,
            function_kind,
            pos,
            FunctionSyntaxKind::Declaration,
            Self::language_mode(this),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
        );
        // In ES6, a function behaves as a lexical binding, except in
        // a script scope, or the initial scope of eval or another function.
        let mode: VariableMode =
            if !Scope::is_declaration_scope(Self::scope(this)) || Scope::is_module_scope(Self::scope(this)) {
                VariableMode::Let
            } else {
                VariableMode::Var
            };
        // Async functions don't undergo sloppy mode block scoped hoisting, and don't
        // allow duplicates in a block. Both are represented by the
        // sloppy_block_functions. Don't add them to the map for async functions.
        // Generators are also supposed to be prohibited; currently doing this behind
        // a flag and UseCounting violations to assess web compatibility.
        let kind: VariableKind = if is_sloppy(Self::language_mode(this))
            && !Scope::is_declaration_scope(Self::scope(this))
            && flags.eq_2(ParseFunctionFlag::IsNormal)
        {
            VariableKind::SLOPPY_BLOCK_FUNCTION_VARIABLE
        } else {
            VariableKind::NORMAL_VARIABLE
        };
        Parser::declare_function(
            Self::impl_(this),
            variable_name,
            function,
            mode,
            kind,
            pos,
            Self::end_position(this),
            names,
        )
    }

    pub unsafe fn parse_class_declaration(
        this: *mut Self,
        names: *mut ZoneList<*const AstRawString>,
        default_export: bool,
    ) -> *mut Statement {
        // ClassDeclaration ::
        //   'class' Identifier ('extends' LeftHandExpression)? '{' ClassBody '}'
        //   'class' ('extends' LeftHandExpression)? '{' ClassBody '}'
        //
        // The anonymous form is allowed iff [default_export] is true.
        //
        // 'class' is expected to be consumed by the caller.
        //
        // A ClassDeclaration
        //
        //   class C { ... }
        //
        // has the same semantics as:
        //
        //   let C = class C { ... };
        //
        // so rewrite it as such.

        let class_token_pos = Self::position(this);
        let mut name = Parser::empty_identifier_string(Self::impl_(this));
        let is_strict_reserved = Token::is_strict_reserved_word(Self::peek(this));
        let mut variable_name: *const AstRawString = std::ptr::null::<AstRawString>();
        if default_export
            && (matches!(Self::peek(this), TokenValue::Extends) || matches!(Self::peek(this), TokenValue::LeftBrace))
        {
            Parser::get_default_strings(Self::impl_(this), &raw mut name, &raw mut variable_name);
        } else {
            name = Self::parse_identifier(this);
            variable_name = name;
        }
        rt::object!(ExpressionParsingScope<ParserTypesParser, Parser>, no_expression_scope = ExpressionParsingScope::<ParserTypesParser, Parser>::construct::<FuncNameInferrer, ast::AstNodeFactory, ParserFormalParameters, *mut BreakableStatement>(Self::impl_(this), ExpressionScopeScopeType::Expression));
        let value = Self::parse_class_literal(
            this,
            Self::scope(this),
            name,
            *Scanner::location(Self::scanner(this)),
            is_strict_reserved,
            class_token_pos,
        );
        ExpressionParsingScope::<ParserTypesParser, Parser>::validate_expression::<
            FuncNameInferrer,
            ast::AstNodeFactory,
            ParserFormalParameters,
            *mut BreakableStatement,
        >(no_expression_scope);
        let end_pos = Self::position(this);
        Parser::declare_class(Self::impl_(this), variable_name, value, names, class_token_pos, end_pos)
    }

    /// Language extension which is only enabled for source files loaded
    /// through the API's extension mechanism.  A native function
    /// declaration is resolved by looking up the function through a
    /// callback provided by the extension.
    pub unsafe fn parse_native_declaration(this: *mut Self) -> *mut Statement {
        ParserBaseFunctionState::<Parser, *mut BreakableStatement>::disable_optimization(
            (*this).function_state,
            BailoutReason::NativeFunctionLiteral,
        );
        let pos = Self::peek_position(this);
        Self::consume(this, TokenValue::Function);
        // Allow "eval" or "arguments" for backward compatibility.
        let name = Self::parse_identifier(this);
        Self::expect(this, TokenValue::LeftParen);
        if !matches!(Self::peek(this), TokenValue::RightParen) {
            loop {
                Self::parse_identifier(this);
                if !Self::check(this, TokenValue::Comma) {
                    break;
                }
            }
        }
        Self::expect(this, TokenValue::RightParen);
        Self::expect(this, TokenValue::Semicolon);
        Parser::declare_native(Self::impl_(this), name, pos)
    }

    /// Consumes the ending }.
    pub unsafe fn parse_function_body(
        this: *mut Self,
        body: *mut ScopedList<*mut Statement>,
        function_name: *const AstRawString,
        pos: i32,
        parameters: *const ParserFormalParameters,
        kind: FunctionKind,
        function_syntax_kind: FunctionSyntaxKind,
        body_type: FunctionBodyType,
    ) {
        Self::check_stack_overflow(this);
        if is_resumable_function(kind) {
            Parser::prepare_generator_variables(Self::impl_(this));
        }
        let function_scope = (*parameters).base.scope;
        let mut inner_scope = function_scope;
        // Building the parameter initialization block declares the parameters.
        // TODO(verwaest): Rely on ArrowHeadParsingScope instead.
        if !(*parameters).base.is_simple {
            if Self::has_error(this) {
                return;
            }
            <ScopedList<*mut Statement>>::add(
                body,
                &raw mut (*Parser::build_parameter_initialization_block(Self::impl_(this), parameters)).base.base,
            );
            if Self::has_error(this) {
                return;
            }
            inner_scope = Self::new_varblock_scope(this);
            Scope::set_start_position(inner_scope as *mut Scope, Self::position(this));
        }
        rt::scoped!(
            ScopedList<*mut Statement>,
            inner_body = <ScopedList<*mut Statement>>::new(Self::pointer_buffer(this))
        );
        {
            let _block_state =
                rt::scoped(ParserBaseBlockState::<Parser>::new(&raw mut (*this).scope, inner_scope as *mut Scope));
            if matches!(body_type, FunctionBodyType::Expression) {
                let expression = Self::parse_assignment_expression::<*mut Expression>(this);
                <ScopedList<*mut Statement>>::add(
                    &raw mut inner_body,
                    Self::build_return_statement(
                        this,
                        expression,
                        (*expression).base.position(),
                        ReturnStatement::FUNCTION_LITERAL_RETURN_POSITION,
                    ),
                );
            } else {
                let _scope = rt::scoped(AcceptINScopeParser::new(this, true));
                // If we are parsing the source as if it is wrapped in a function, the
                // source ends without a closing brace.
                let closing_token: TokenValue = if matches!(function_syntax_kind, FunctionSyntaxKind::Wrapped) {
                    TokenValue::Eos
                } else {
                    TokenValue::RightBrace
                };
                if is_async_generator_function(kind) {
                    Parser::parse_async_generator_function_body(Self::impl_(this), pos, kind, &raw mut inner_body);
                } else if is_generator_function(kind) {
                    Parser::parse_generator_function_body(Self::impl_(this), pos, kind, &raw mut inner_body);
                } else {
                    Self::parse_statement_list(this, &raw mut inner_body, closing_token);
                    if is_async_function(kind) {
                        Scope::set_end_position(inner_scope as *mut Scope, Self::end_position(this));
                    }
                }
                if is_derived_constructor(kind) {
                    // Derived constructors are implemented by returning `this` when the
                    // original return value is undefined, so always use `this`.
                    rt::object!(ExpressionParsingScope<ParserTypesParser, Parser>, expression_scope = ExpressionParsingScope::<ParserTypesParser, Parser>::construct::<FuncNameInferrer, ast::AstNodeFactory, ParserFormalParameters, *mut BreakableStatement>(Self::impl_(this), ExpressionScopeScopeType::Expression));
                    Self::use_this(this);
                    ExpressionParsingScope::<ParserTypesParser, Parser>::validate_expression::<
                        FuncNameInferrer,
                        ast::AstNodeFactory,
                        ParserFormalParameters,
                        *mut BreakableStatement,
                    >(expression_scope);
                }
                if is_strict(Self::language_mode(this)) {
                    Self::check_strict_octal_literal(
                        this,
                        Scope::start_position(function_scope as *const Scope),
                        Self::peek_end_position(this),
                    );
                }
                Self::expect(this, closing_token);
            }
        }
        Scope::set_end_position(Self::scope(this), Self::end_position(this));
        let mut allow_duplicate_parameters = false;
        Self::check_conflicting_var_declarations(this, inner_scope);
        if (*parameters).base.is_simple {
            if is_sloppy(Scope::language_mode(function_scope as *const Scope)) {
                Parser::insert_sloppy_block_function_var_bindings(Self::impl_(this), function_scope);
            }
            allow_duplicate_parameters =
                is_sloppy(Scope::language_mode(function_scope as *const Scope)) && !is_concise_method(kind);
        } else {
            Parser::set_language_mode(
                Self::impl_(this),
                function_scope as *mut Scope,
                Scope::language_mode(inner_scope as *const Scope),
            );
            if is_sloppy(Scope::language_mode(inner_scope as *const Scope)) {
                Parser::insert_sloppy_block_function_var_bindings(Self::impl_(this), inner_scope);
            }
            Scope::set_end_position(inner_scope as *mut Scope, Self::end_position(this));
            if !Scope::finalize_block_scope(inner_scope as *mut Scope).is_null() {
                let inner_block =
                    ast::AstNodeFactory::new_block_bool_statement(Self::factory(this), true, &raw const inner_body);
                <ScopedList<*mut Statement>>::rewind(&raw mut inner_body, 0);
                <ScopedList<*mut Statement>>::add(&raw mut inner_body, &raw mut (*inner_block).base.base);
                Block::set_scope(inner_block, inner_scope as *mut Scope);
                Parser::record_block_source_range(
                    Self::impl_(this),
                    inner_block,
                    Scope::end_position(Self::scope(this)),
                );
                if !Parser::has_checked_syntax(Self::impl_(this)) {
                    let conflict = Scope::find_variable_declared_in(
                        inner_scope as *mut Scope,
                        function_scope as *mut Scope,
                        VariableMode::LAST_LEXICAL_VARIABLE_MODE,
                    );
                    if !conflict.is_null() {
                        Parser::report_var_redeclaration_in(Self::impl_(this), conflict, inner_scope as *mut Scope);
                    }
                }
                // According to
                // https://tc39.es/ecma262/#sec-functiondeclarationinstantiation step
                // 27,28 when hasParameterExpressions is true, we need bind var declared
                // arguments to "arguments exotic object", so we here first declare
                // "arguments exotic object", then var declared arguments will be
                // initialized with "arguments exotic object"
                if !is_arrow_function(kind) {
                    DeclarationScope::declare_arguments(function_scope, Self::ast_value_factory(this));
                }
                Parser::insert_shadowing_var_binding_initializers(Self::impl_(this), inner_block);
            }
        }
        Self::validate_formal_parameters(this, Self::language_mode(this), parameters, allow_duplicate_parameters);
        if !is_arrow_function(kind) {
            DeclarationScope::declare_arguments(function_scope, Self::ast_value_factory(this));
        }
        Parser::declare_function_name_var(Self::impl_(this), function_name, function_syntax_kind, function_scope);
        <ScopedList<*mut Statement>>::merge_into(&raw mut inner_body, body);
    }

    pub unsafe fn parse_arrow_function_literal(
        this: *mut Self,
        formal_parameters: *const ParserFormalParameters,
        function_literal_id: i32,
        could_be_immediately_invoked: bool,
    ) -> *mut Expression {
        let mut timer = ElapsedTimer::new();
        if V8_FLAGS.log_function_events.to_bool() {
            ElapsedTimer::start(&raw mut timer);
        }
        if !Parser::has_checked_syntax(Self::impl_(this)) && Scanner::has_line_terminator_before_next((*this).scanner) {
            // No line terminator allowed between the parameters and the arrow:
            // ArrowFunction[In, Yield, Await] :
            //   ArrowParameters[?Yield, ?Await] [no LineTerminator here] =>
            //   ConciseBody[?In]
            // If the next token is not `=>`, it's a syntax error anyway.
            Parser::report_unexpected_token_at(
                Self::impl_(this),
                *Scanner::peek_location((*this).scanner),
                TokenValue::Arrow,
                MessageTemplate::UnexpectedToken,
            );
            return Parser::failure_expression(Self::impl_(this));
        }
        let mut expected_property_count: i32 = 0;
        let kind = DeclarationScope::function_kind((*formal_parameters).base.scope);
        let compile_hint_position = Scope::start_position((*formal_parameters).base.scope as *const Scope);
        let mut eager_compile_hint: EagerCompileHint = if could_be_immediately_invoked
            || ((*this).compile_hints_magic_enabled && Scanner::saw_magic_comment_compile_hints_all((*this).scanner))
            || ((*this).compile_hints_per_function_magic_enabled
                && Scanner::has_per_function_compile_hint((*this).scanner, compile_hint_position))
        {
            EagerCompileHint::ShouldEagerCompile
        } else {
            (*this).default_eager_compile_hint
        };
        eager_compile_hint =
            Parser::get_embedder_compile_hint(Self::impl_(this), eager_compile_hint, compile_hint_position);
        let can_preparse = Parser::parse_lazily(Self::impl_(this))
            && matches!(eager_compile_hint, EagerCompileHint::ShouldLazyCompile);
        // TODO(marja): consider lazy-parsing inner arrow functions too. is_this
        // handling in Scope::resolve_variable needs to change.
        let is_lazy_top_level_function =
            can_preparse && Parser::allows_lazy_parsing_without_unresolved_variables(Self::impl_(this));
        let mut has_braces = true;
        let mut produced_preparse_data: *mut ProducedPreparseData = std::ptr::null_mut::<ProducedPreparseData>();
        rt::scoped!(ScopedList<*mut Statement>, body = <ScopedList<*mut Statement>>::new(Self::pointer_buffer(this)));
        let suspend_count: i32 = {
            rt::object!(
                function_state = ParserBaseFunctionState::<Parser, *mut BreakableStatement>::construct(
                    &raw mut (*this).function_state,
                    &raw mut (*this).scope,
                    (*formal_parameters).base.scope
                )
            );
            Self::consume(this, TokenValue::Arrow);
            if matches!(Self::peek(this), TokenValue::LeftBrace) {
                // Multiple statement body
                if is_lazy_top_level_function {
                    // FIXME(marja): Arrow function parameters will be parsed even if the
                    // body is preparsed; move relevant parts of parameter handling to
                    // simulate consistent parameter handling.

                    // Building the parameter initialization block declares the parameters.
                    // TODO(verwaest): Rely on ArrowHeadParsingScope instead.
                    if !(*formal_parameters).base.is_simple {
                        Parser::build_parameter_initialization_block(Self::impl_(this), formal_parameters);
                        if Self::has_error(this) {
                            return Parser::failure_expression(Self::impl_(this));
                        }
                    }
                    // For arrow functions, we don't need to retrieve data about function
                    // parameters.
                    let mut dummy_num_parameters: i32 = -1;
                    let mut dummy_function_length: i32 = -1;
                    let did_preparse_successfully = Parser::skip_function(
                        Self::impl_(this),
                        function_literal_id,
                        std::ptr::null::<AstRawString>(),
                        kind,
                        FunctionSyntaxKind::AnonymousExpression,
                        (*formal_parameters).base.scope,
                        &raw mut dummy_num_parameters,
                        &raw mut dummy_function_length,
                        &raw mut produced_preparse_data,
                    );
                    if did_preparse_successfully {
                        // Validate parameter names. We can do this only after preparsing the
                        // function, since the function can declare itself strict.
                        Self::validate_formal_parameters(this, Self::language_mode(this), formal_parameters, false);
                    } else {
                        // In case we did not sucessfully preparse the function because of an
                        // unidentified error we do a full reparse to return the error.
                        // Parse again in the outer scope, since the language mode may change.
                        let _block_state = rt::scoped(ParserBaseBlockState::<Parser>::new(
                            &raw mut (*this).scope,
                            Scope::outer_scope(Self::scope(this)),
                        ));
                        let expression = Self::parse_conditional_expression::<*mut Expression>(this);
                        // Reparsing the head may have caused a stack overflow.
                        if Self::has_error(this) {
                            return Parser::failure_expression(Self::impl_(this));
                        }
                        let function_scope = (*this).next_arrow_function_info.scope;
                        Scope::set_start_position(
                            function_scope as *mut Scope,
                            Scope::start_position((*formal_parameters).base.scope as *const Scope),
                        );
                        rt::object!(
                            inner_function_state =
                                ParserBaseFunctionState::<Parser, *mut BreakableStatement>::construct(
                                    &raw mut (*this).function_state,
                                    &raw mut (*this).scope,
                                    function_scope
                                )
                        );
                        let loc = ScannerLocation::with_b(
                            Scope::start_position(function_scope as *const Scope),
                            Self::end_position(this),
                        );
                        rt::local!(parameters = ParserFormalParameters::construct(function_scope));
                        ParserFormalParameters::set_strict_parameter_error(
                            parameters,
                            &raw const (*this).next_arrow_function_info.strict_parameter_error_location,
                            (*this).next_arrow_function_info.strict_parameter_error_message,
                        );
                        (*parameters).base.is_simple = DeclarationScope::has_simple_parameters(function_scope);
                        Parser::declare_arrow_function_formal_parameters(
                            Self::impl_(this),
                            parameters,
                            expression,
                            &raw const loc,
                        );
                        NextArrowFunctionInfo::<Parser>::reset(&raw mut (*this).next_arrow_function_info);
                        Self::consume(this, TokenValue::Arrow);
                        Self::consume(this, TokenValue::LeftBrace);
                        let _body_parsing_scope = rt::scoped(<FunctionParsingScope<Parser>>::new::<
                            FuncNameInferrer,
                            ast::AstNodeFactory,
                            ParserFormalParameters,
                            *mut BreakableStatement,
                        >(Self::impl_(this)));
                        Self::parse_function_body(
                            this,
                            &raw mut body,
                            std::ptr::null::<AstRawString>(),
                            NO_SOURCE_POSITION,
                            parameters,
                            kind,
                            FunctionSyntaxKind::AnonymousExpression,
                            FunctionBodyType::Block,
                        );
                        check!(Self::has_error(this), c"has_error()");
                        return Parser::failure_expression(Self::impl_(this));
                    }
                } else {
                    Self::consume(this, TokenValue::LeftBrace);
                    let _body_parsing_scope = rt::scoped(<FunctionParsingScope<Parser>>::new::<
                        FuncNameInferrer,
                        ast::AstNodeFactory,
                        ParserFormalParameters,
                        *mut BreakableStatement,
                    >(Self::impl_(this)));
                    Self::parse_function_body(
                        this,
                        &raw mut body,
                        std::ptr::null::<AstRawString>(),
                        NO_SOURCE_POSITION,
                        formal_parameters,
                        kind,
                        FunctionSyntaxKind::AnonymousExpression,
                        FunctionBodyType::Block,
                    );
                    expected_property_count =
                        ParserBaseFunctionState::<Parser, *mut BreakableStatement>::expected_property_count(
                            function_state,
                        );
                }
            } else {
                // Single-expression body
                has_braces = false;
                let _body_parsing_scope = rt::scoped(<FunctionParsingScope<Parser>>::new::<
                    FuncNameInferrer,
                    ast::AstNodeFactory,
                    ParserFormalParameters,
                    *mut BreakableStatement,
                >(Self::impl_(this)));
                Self::parse_function_body(
                    this,
                    &raw mut body,
                    std::ptr::null::<AstRawString>(),
                    NO_SOURCE_POSITION,
                    formal_parameters,
                    kind,
                    FunctionSyntaxKind::AnonymousExpression,
                    FunctionBodyType::Expression,
                );
                expected_property_count =
                    ParserBaseFunctionState::<Parser, *mut BreakableStatement>::expected_property_count(function_state);
            }
            Scope::set_end_position((*formal_parameters).base.scope as *mut Scope, Self::end_position(this));
            // Validate strict mode.
            if is_strict(Self::language_mode(this)) {
                Self::check_strict_octal_literal(
                    this,
                    Scope::start_position((*formal_parameters).base.scope as *const Scope),
                    Self::end_position(this),
                );
            }
            ParserBaseFunctionState::<Parser, *mut BreakableStatement>::suspend_count(function_state)
        };
        let function_literal = ast::AstNodeFactory::new_function_literal(
            Self::factory(this),
            Parser::empty_identifier_string(Self::impl_(this)),
            (*formal_parameters).base.scope,
            &raw const body,
            expected_property_count,
            FormalParametersBase::num_parameters(formal_parameters as *const FormalParametersBase),
            (*formal_parameters).base.function_length,
            ParameterFlag::NoDuplicateParameters,
            FunctionSyntaxKind::AnonymousExpression,
            eager_compile_hint,
            Scope::start_position((*formal_parameters).base.scope as *const Scope),
            has_braces,
            function_literal_id,
            produced_preparse_data,
        );
        FunctionLiteral::set_suspend_count(function_literal, suspend_count);
        FunctionLiteral::set_function_token_position(
            function_literal,
            Scope::start_position((*formal_parameters).base.scope as *const Scope),
        );
        Parser::record_function_literal_source_range(Self::impl_(this), function_literal);
        Parser::add_function_for_name_inference(Self::impl_(this), function_literal);
        if V8_FLAGS.log_function_events.to_bool() {
            let scope = (*formal_parameters).base.scope as *mut Scope;
            let ms = TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            let event_name: *const i8 =
                if is_lazy_top_level_function { c"preparse-no-resolution".as_ptr() } else { c"parse".as_ptr() };
            let name: *const i8 = c"arrow function".as_ptr();
            V8FileLogger::function_event_str(
                (*this).v8_file_logger,
                event_name,
                (*Self::flags(this)).script_id(),
                ms,
                Scope::start_position(scope),
                Scope::end_position(scope),
                name,
                rt::strlen(name),
                true,
            );
        }
        function_literal as *mut Expression
    }

    pub unsafe fn parse_class_literal(
        this: *mut Self,
        outer_scope: *mut Scope,
        name: *const AstRawString,
        class_name_location: ScannerLocation,
        name_is_strict_reserved: bool,
        class_token_pos: i32,
    ) -> *mut Expression {
        let is_anonymous = Parser::is_empty_identifier(Self::impl_(this), name);
        // All parts of a ClassDeclaration and ClassExpression are strict code.
        if !Parser::has_checked_syntax(Self::impl_(this)) && !is_anonymous {
            if name_is_strict_reserved {
                Self::report_message_at_parser(
                    Self::impl_(this) as *mut Self,
                    class_name_location,
                    MessageTemplate::UnexpectedStrictReserved,
                );
                return Parser::failure_expression(Self::impl_(this));
            }
            if Parser::is_eval_or_arguments(Self::impl_(this), name) {
                Self::report_message_at_parser(
                    Self::impl_(this) as *mut Self,
                    class_name_location,
                    MessageTemplate::StrictEvalArguments,
                );
                return Parser::failure_expression(Self::impl_(this));
            }
        }
        let class_scope = Self::new_class_scope(this, outer_scope, is_anonymous);
        let _block_state =
            rt::scoped(ParserBaseBlockState::<Parser>::new(&raw mut (*this).scope, class_scope as *mut Scope));
        Self::raise_language_mode(this, LanguageMode::Strict);
        let _object_literal_scope_state = rt::scoped(ParserBaseBlockState::<Parser>::new(
            &raw mut (*this).object_literal_scope,
            std::ptr::null_mut::<Scope>(),
        ));
        let mut class_info = ClassInfoParser::new(this);
        class_info.set_is_anonymous(is_anonymous);
        Scope::set_start_position(Self::scope(this), class_token_pos);
        if Self::check(this, TokenValue::Extends) {
            let _heritage = rt::scoped(HeritageParsingScope::new(class_scope));
            let _fni_state = rt::scoped(FuncNameInferrerState::new(&raw mut (*this).fni));
            rt::object!(ExpressionParsingScope<ParserTypesParser, Parser>, scope = ExpressionParsingScope::<ParserTypesParser, Parser>::construct::<FuncNameInferrer, ast::AstNodeFactory, ParserFormalParameters, *mut BreakableStatement>(Self::impl_(this), ExpressionScopeScopeType::Expression));
            class_info.extends = Self::parse_left_hand_side_expression::<*mut Expression>(this);
            ExpressionParsingScope::<ParserTypesParser, Parser>::validate_expression::<
                FuncNameInferrer,
                ast::AstNodeFactory,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(scope);
        }
        Self::expect(this, TokenValue::LeftBrace);
        Self::parse_class_literal_body(this, &raw mut class_info, name, class_token_pos, TokenValue::RightBrace);
        Self::check_strict_octal_literal(
            this,
            Scope::start_position(Self::scope(this)),
            Scope::end_position(Self::scope(this)),
        );
        let unresolvable = ClassScope::resolve_private_names_partially(class_scope);
        if !unresolvable.is_null() {
            Self::report_message_at::<AstRawString>(
                Self::impl_(this) as *mut Self,
                ScannerLocation::with_b(
                    (*unresolvable).base.base.position(),
                    (*unresolvable).base.base.position().wrapping_add(1),
                ),
                MessageTemplate::InvalidPrivateFieldResolution,
                VariableProxy::raw_name(unresolvable),
            );
            return Parser::failure_expression(Self::impl_(this));
        }
        if class_info.requires_brand() {
            ClassScope::declare_brand_variable(
                class_scope,
                Self::ast_value_factory(this),
                IsStaticFlag::NotStatic,
                NO_SOURCE_POSITION,
            );
        }
        if Scope::needs_home_object(class_scope as *const Scope) {
            class_info.home_object_variable =
                Scope::declare_home_object_variable(class_scope as *mut Scope, Self::ast_value_factory(this));
            class_info.static_home_object_variable =
                Scope::declare_static_home_object_variable(class_scope as *mut Scope, Self::ast_value_factory(this));
        }
        let should_save_class_variable = ClassScope::should_save_class_variable(class_scope);
        if !class_info.is_anonymous() || should_save_class_variable {
            Parser::declare_class_variable(Self::impl_(this), class_scope, name, &raw mut class_info, class_token_pos);
            if should_save_class_variable {
                Variable::set_is_used(ClassScope::class_variable(class_scope));
                Variable::force_context_allocation(ClassScope::class_variable(class_scope));
                // Static brand checks elide the hole check and can observe `the_hole`
                // before the class is initialized. Mark as assigned so `the_hole` is not
                // propagated across initialization.
                Variable::set_maybe_assigned(ClassScope::class_variable(class_scope));
            }
        }
        Parser::rewrite_class_literal(Self::impl_(this), class_scope, name, &raw mut class_info, class_token_pos)
    }

    pub unsafe fn parse_class_literal_body(
        this: *mut Self,
        class_info: *mut ClassInfoParser,
        name: *const AstRawString,
        class_token_pos: i32,
        end_token: TokenValue,
    ) {
        let has_extends = !Parser::is_null::<Expression>((*class_info).extends);
        // 3 reserved arguments: class_boilerplate, constructor, super_class
        let mut expected_define_class_args: i32 = 3;
        while Self::peek(this) != end_token {
            if Self::check(this, TokenValue::Semicolon) {
                continue;
            }
            // Either we're parsing a `static { }` initialization block or a property.
            if matches!(Self::peek(this), TokenValue::Static) && matches!(Self::peek_ahead(this), TokenValue::LeftBrace)
            {
                let static_block = Self::parse_class_static_block::<
                    *mut Expression,
                    *mut ZoneList<*mut ClassLiteralProperty>,
                    *mut ZoneList<*mut ClassLiteralStaticElement>,
                    *mut FunctionLiteral,
                    *mut Block,
                >(this, class_info);
                Parser::add_class_static_block(Self::impl_(this), static_block, class_info);
                continue;
            }
            let _fni_state = rt::scoped(FuncNameInferrerState::new(&raw mut (*this).fni));
            // If we haven't seen the constructor yet, it potentially is the next
            // property.
            let mut is_constructor = !(*class_info).has_seen_constructor;
            rt::scoped!(ParsePropertyInfo<Parser, ParserTypesParser, *const AstRawString>, prop_info = ParsePropertyInfo::<Parser, ParserTypesParser, *const AstRawString>::new(this, std::ptr::null_mut::<AccumulationScope<ParserTypesParser, Parser>>()));
            prop_info.position = PropertyPosition::ClassLiteral;
            let property = Self::parse_class_property_definition(this, class_info, &raw mut prop_info, has_extends);
            if Self::has_error(this) {
                return;
            }
            let property_kind = Self::class_property_kind_for(this, prop_info.kind);
            if !(*class_info).has_static_computed_names() && prop_info.is_static && prop_info.is_computed_name {
                (*class_info).set_has_static_computed_names(true);
            }
            is_constructor &= (*class_info).has_seen_constructor;
            let is_field = matches!(property_kind, ClassLiteralPropertyKind::FIELD);
            if prop_info.is_private {
                (*class_info).set_requires_brand((*class_info).requires_brand() | (!is_field && !prop_info.is_static));
                (*class_info).set_has_static_private_methods_or_accessors(
                    (*class_info).has_static_private_methods_or_accessors() | (prop_info.is_static && !is_field),
                );
                Parser::declare_private_class_member(
                    Self::impl_(this),
                    Scope::as_class_scope_mut(Self::scope(this)),
                    prop_info.name,
                    property,
                    property_kind,
                    prop_info.is_static,
                    class_info,
                );
                Parser::infer_function_name(Self::impl_(this));
                continue;
            }
            if prop_info.is_computed_name {
                expected_define_class_args = expected_define_class_args.wrapping_add(1);
            }
            if !is_field {
                if matches!(property_kind, ClassLiteralPropertyKind::AUTO_ACCESSOR) {
                    expected_define_class_args = expected_define_class_args.wrapping_add(2);
                } else {
                    expected_define_class_args = expected_define_class_args.wrapping_add(1);
                }
            }
            if expected_define_class_args > Code::MAX_ARGUMENTS {
                Self::report_message_at_parser(
                    Self::impl_(this) as *mut Self,
                    ScannerLocation::with_b(class_token_pos, Self::position(this)),
                    MessageTemplate::TooManyArguments,
                );
                return;
            }
            if is_field {
                // If we're reparsing, we might not have a class scope. We only need a
                // class scope if we have a computed name though, and in that case we're
                // certain that the current scope must be a class scope.
                let mut class_scope: *mut ClassScope = std::ptr::null_mut::<ClassScope>();
                if prop_info.is_computed_name {
                    (*class_info).computed_field_count = (*class_info).computed_field_count.wrapping_add(1);
                    class_scope = Scope::as_class_scope_mut(Self::scope(this));
                }
                Parser::declare_public_class_field(
                    Self::impl_(this),
                    class_scope,
                    property,
                    prop_info.is_static,
                    prop_info.is_computed_name,
                    class_info,
                );
                Parser::infer_function_name(Self::impl_(this));
                continue;
            }
            if matches!(property_kind, ClassLiteralPropertyKind::AUTO_ACCESSOR) {
                // Private auto-accessors are handled above with the other private
                // properties.
                Parser::add_instance_field_or_static_element(
                    Self::impl_(this),
                    property,
                    class_info,
                    prop_info.is_static,
                );
            }
            Parser::declare_public_class_method(Self::impl_(this), name, property, is_constructor, class_info);
            Parser::infer_function_name(Self::impl_(this));
        }
        if matches!(end_token, TokenValue::RightBrace) {
            Self::check_strict_octal_literal(
                this,
                Scope::start_position(Self::scope(this)),
                Self::peek_end_position(this),
            );
        }
        Self::expect(this, end_token);
        Scope::set_end_position(Self::scope(this), Self::end_position(this));
    }

    pub unsafe fn parse_async_function_literal(this: *mut Self) -> *mut Expression {
        // AsyncFunctionLiteral ::
        //   async [no LineTerminator here] function ( FormalParameters[Await] )
        //       { AsyncFunctionBody }
        //
        //   async [no LineTerminator here] function BindingIdentifier[Await]
        //       ( FormalParameters[Await] ) { AsyncFunctionBody }
        let pos = Self::position(this);
        Self::consume(this, TokenValue::Function);
        let mut name: *const AstRawString = std::ptr::null::<AstRawString>();
        let mut syntax_kind = FunctionSyntaxKind::AnonymousExpression;
        let mut flags = ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsAsync);
        if Self::check(this, TokenValue::Mul) {
            ParseFunctionFlags::bitor_assign(&raw mut flags, ParseFunctionFlag::IsGenerator);
        }
        let kind = Self::function_kind_for(this, flags);
        let is_strict_reserved = Token::is_strict_reserved_word(Self::peek(this));
        if Parser::parsing_dynamic_function_declaration(Self::impl_(this)) {
            // We don't want dynamic functions to actually declare their name
            // "anonymous". We just want that name in the toString().

            // Consuming token we did not peek yet, which could lead to a Illegal token
            // in the case of a stackoverflow.
            Self::consume(this, TokenValue::Identifier);
        } else if Self::peek_any_identifier(this) {
            syntax_kind = FunctionSyntaxKind::NamedExpression;
            name = Self::parse_identifier_with_function_kind::<*const AstRawString>(this, kind);
        }
        let result = Parser::parse_function_literal(
            Self::impl_(this),
            name,
            *Scanner::location(Self::scanner(this)),
            if is_strict_reserved {
                FunctionNameValidity::FunctionNameIsStrictReserved
            } else {
                FunctionNameValidity::FunctionNameValidityUnknown
            },
            kind,
            pos,
            syntax_kind,
            Self::language_mode(this),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
        );
        if Parser::is_null::<FunctionLiteral>(result) {
            return Parser::failure_expression(Self::impl_(this));
        }
        result as *mut Expression
    }

    pub unsafe fn parse_template_literal(
        this: *mut Self,
        tag: *mut Expression,
        start: i32,
        tagged: bool,
    ) -> *mut Expression {
        // A TemplateLiteral is made up of 0 or more TemplateSpan tokens (literal
        // text followed by a substitution expression), finalized by a single
        // TemplateTail.
        //
        // In terms of draft language, TemplateSpan may be either the TemplateHead or
        // TemplateMiddle productions, while TemplateTail is either TemplateTail, or
        // NoSubstitutionTemplate.
        //
        // When parsing a TemplateLiteral, we must have scanned either an initial
        // TemplateSpan, or a TemplateTail.
        if tagged {
            // TaggedTemplate expressions prevent the eval compilation cache from being
            // used. This flag is only used if an eval is being parsed.
            Self::set_allow_eval_cache(this, false);
        }
        let forbid_illegal_escapes = !tagged;
        // If we reach a TemplateTail first, we are parsing a NoSubstitutionTemplate.
        // In this case we may simply consume the token and build a template with a
        // single TemplateSpan and no expressions.
        if matches!(Self::peek(this), TokenValue::TemplateTail) {
            Self::consume(this, TokenValue::TemplateTail);
            let mut pos = Self::position(this);
            let mut ts = Parser::open_template_literal(Self::impl_(this), pos);
            let mut is_valid = Self::check_template_escapes(this, forbid_illegal_escapes);
            Parser::add_template_span(Self::impl_(this), &raw mut ts, is_valid, true);
            return Parser::close_template_literal(Self::impl_(this), &raw mut ts, start, tag);
        }
        Self::consume(this, TokenValue::TemplateSpan);
        let mut pos = Self::position(this);
        let mut ts = Parser::open_template_literal(Self::impl_(this), pos);
        let mut is_valid = Self::check_template_escapes(this, forbid_illegal_escapes);
        Parser::add_template_span(Self::impl_(this), &raw mut ts, is_valid, false);
        let mut next = TokenValue::TemplateSpan;
        // If we open with a TemplateSpan, we must scan the subsequent expression,
        // and repeat if the following token is a TemplateSpan as well (in this
        // case, representing a TemplateMiddle).
        let mut arguments_count: i32 = 1; // For `template_object`
        loop {
            next = Self::peek(this);
            let expr_pos = Self::peek_position(this);
            let expression = Self::parse_expression::<*mut Expression>(this);
            arguments_count = arguments_count.wrapping_add(1);
            // receiver
            if tagged && arguments_count.wrapping_add(1) > Code::MAX_ARGUMENTS {
                Self::report_message_at_parser(
                    Self::impl_(this) as *mut Self,
                    ScannerLocation::with_b(expr_pos, Self::peek_position(this)),
                    MessageTemplate::TooManyArguments,
                );
                return Parser::failure_expression(Self::impl_(this));
            }
            Parser::add_template_expression(Self::impl_(this), &raw mut ts, expression);
            if !matches!(Self::peek(this), TokenValue::RightBrace) {
                Self::report_message_at_parser(
                    Self::impl_(this) as *mut Self,
                    ScannerLocation::with_b(expr_pos, Self::peek_position(this)),
                    MessageTemplate::UnterminatedTemplateExpr,
                );
                return Parser::failure_expression(Self::impl_(this));
            }
            // If we didn't die parsing that expression, our next token should be a
            // TemplateSpan or TemplateTail.
            next = Scanner::scan_template_continuation(Self::scanner(this));
            Self::next(this);
            pos = Self::position(this);
            is_valid = Self::check_template_escapes(this, forbid_illegal_escapes);
            Parser::add_template_span(
                Self::impl_(this),
                &raw mut ts,
                is_valid,
                matches!(next, TokenValue::TemplateTail),
            );
            if !matches!(next, TokenValue::TemplateSpan) {
                break;
            }
        }
        // Once we've reached a TemplateTail, we can close the TemplateLiteral.
        Parser::close_template_literal(Self::impl_(this), &raw mut ts, start, tag)
    }

    /// Checks if the expression is a valid reference expression (e.g., on the
    /// left-hand side of assignments). Although ruled out by ECMA as early errors,
    /// we allow calls for web compatibility and rewrite them to a runtime throw.
    /// Modern language features can be exempted from this hack by passing
    /// early_error = true.
    pub unsafe fn rewrite_invalid_reference_expression(
        this: *mut Self,
        expression: *mut Expression,
        beg_pos: i32,
        end_pos: i32,
        message: MessageTemplate,
        early_error: bool,
    ) -> *mut Expression {
        if Parser::is_identifier(expression) {
            Self::report_message_at_parser(
                this,
                ScannerLocation::with_b(beg_pos, end_pos),
                MessageTemplate::StrictEvalArguments,
            );
            return Parser::failure_expression(Self::impl_(this));
        }
        if (*expression).base.is_call()
            && !Call::is_tagged_template(AstNode::as_call(expression as *mut AstNode))
            && !early_error
            && is_sloppy(Self::language_mode(this))
        {
            ExpressionScope::<ParserTypesParser, Parser>::record_pattern_error::<
                FuncNameInferrer,
                ast::AstNodeFactory,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(
                Self::expression_scope(this),
                &ScannerLocation::with_b(beg_pos, end_pos),
                MessageTemplate::InvalidDestructuringTarget,
            );
            // If it is a call, make it a runtime error for legacy web compatibility.
            // Bug: https://bugs.chromium.org/p/v8/issues/detail?id=4480
            // Rewrite `expr' to `expr[throw reference_error]'.
            Parser::count_usage(Self::impl_(this), UseCounterFeature::AssigmentExpressionLHSIsCallInSloppy);
            let error = Parser::new_throw_reference_error(Self::impl_(this), message, beg_pos);
            return ast::AstNodeFactory::new_property(Self::factory(this), expression, error, beg_pos, false)
                as *mut Expression;
        }
        // Tagged templates and other modern language features (which pass early_error
        // = true) are exempt from the web compatibility hack. Throw a regular early
        // error.
        Self::report_message_at_parser(this, ScannerLocation::with_b(beg_pos, end_pos), message);
        Parser::failure_expression(Self::impl_(this))
    }

    pub unsafe fn classify_arrow_parameter(
        this: *mut Self,
        accumulation_scope: *mut AccumulationScope<ParserTypesParser, Parser>,
        position: i32,
        parameter: *mut Expression,
    ) {
        if (*parameter).is_parenthesized()
            || !(Parser::is_identifier(parameter)
                || Expression::is_pattern(parameter)
                || (*parameter).base.is_assignment())
        {
            AccumulationScope::<ParserTypesParser, Parser>::validate_expression::<
                FuncNameInferrer,
                ast::AstNodeFactory,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(accumulation_scope);
            ExpressionScope::<ParserTypesParser, Parser>::record_declaration_error::<
                FuncNameInferrer,
                ast::AstNodeFactory,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(
                Self::expression_scope(this),
                &ScannerLocation::with_b(position, Self::end_position(this)),
                MessageTemplate::InvalidDestructuringTarget,
            );
            return;
        }
        AccumulationScope::<ParserTypesParser, Parser>::accumulate(accumulation_scope);
        if Parser::is_identifier(parameter) {
            Self::classify_parameter::<*const AstRawString>(
                this,
                Parser::as_identifier(parameter),
                position,
                Self::end_position(this),
            );
        } else {
            ExpressionScope::<ParserTypesParser, Parser>::record_non_simple_parameter(Self::expression_scope(this));
        }
    }

    pub unsafe fn is_valid_reference_expression(this: *mut Self, expression: *mut Expression) -> bool {
        Self::is_assignable_identifier::<*mut Expression, *const AstRawString>(this, expression)
            || (*expression).base.is_property()
    }

    pub unsafe fn parse_possible_destructuring_sub_pattern(
        this: *mut Self,
        scope: *mut AccumulationScope<ParserTypesParser, Parser>,
    ) -> *mut Expression {
        if !scope.is_null() {
            AccumulationScope::<ParserTypesParser, Parser>::accumulate(scope);
        }
        let begin = Self::peek_position(this);
        let _accept_in_scope = rt::scoped(AcceptINScopeParser::new(this, true));
        let variable_index =
            ExpressionScope::<ParserTypesParser, Parser>::variable_list_length(Self::expression_scope(this));
        let result = Self::parse_assignment_expression_cover_grammar(this);
        // Parenthesized identifiers and property references are allowed as part of
        // a larger assignment pattern, even though parenthesized patterns
        // themselves are not allowed, e.g., "[(x)] = []". Only accumulate
        // assignment pattern errors if the parsed expression is more complex.
        if Parser::is_identifier(result) {
            if (*result).is_parenthesized() {
                ExpressionScope::<ParserTypesParser, Parser>::record_declaration_error::<
                    FuncNameInferrer,
                    ast::AstNodeFactory,
                    ParserFormalParameters,
                    *mut BreakableStatement,
                >(
                    Self::expression_scope(this),
                    &ScannerLocation::with_b(begin, Self::end_position(this)),
                    MessageTemplate::InvalidDestructuringTarget,
                );
            }
            if !Self::is_assignable_identifier::<*mut Expression, *const AstRawString>(this, result) {
                ExpressionScope::<ParserTypesParser, Parser>::record_pattern_error::<
                    FuncNameInferrer,
                    ast::AstNodeFactory,
                    ParserFormalParameters,
                    *mut BreakableStatement,
                >(
                    Self::expression_scope(this),
                    &ScannerLocation::with_b(begin, Self::end_position(this)),
                    MessageTemplate::StrictEvalArguments,
                );
            }
            let identifier = Parser::as_identifier(result);
            Self::classify_parameter::<*const AstRawString>(this, identifier, begin, Self::end_position(this));
        } else if (*result).base.is_property() {
            ExpressionScope::<ParserTypesParser, Parser>::record_declaration_error::<
                FuncNameInferrer,
                ast::AstNodeFactory,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(
                Self::expression_scope(this),
                &ScannerLocation::with_b(begin, Self::end_position(this)),
                MessageTemplate::InvalidPropertyBindingPattern,
            );
            if !scope.is_null() {
                AccumulationScope::<ParserTypesParser, Parser>::validate_expression::<
                    FuncNameInferrer,
                    ast::AstNodeFactory,
                    ParserFormalParameters,
                    *mut BreakableStatement,
                >(scope);
            }
            ExpressionScope::<ParserTypesParser, Parser>::discard_variables_since::<
                FuncNameInferrer,
                ast::AstNodeFactory,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(Self::expression_scope(this), variable_index);
        } else if (*result).is_parenthesized() || (!Expression::is_pattern(result) && !(*result).base.is_assignment()) {
            if !scope.is_null() {
                AccumulationScope::<ParserTypesParser, Parser>::validate_expression::<
                    FuncNameInferrer,
                    ast::AstNodeFactory,
                    ParserFormalParameters,
                    *mut BreakableStatement,
                >(scope);
            }
            ExpressionScope::<ParserTypesParser, Parser>::record_pattern_error::<
                FuncNameInferrer,
                ast::AstNodeFactory,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(
                Self::expression_scope(this),
                &ScannerLocation::with_b(begin, Self::end_position(this)),
                MessageTemplate::InvalidDestructuringTarget,
            );
        }
        result
    }

    /// Magical syntax support.
    pub unsafe fn parse_v8_intrinsic(this: *mut Self) -> *mut Expression {
        // CallRuntime ::
        //   '%' Identifier Arguments

        let pos = Self::peek_position(this);
        Self::consume(this, TokenValue::Mod);
        // Allow "eval" or "arguments" for backward compatibility.
        let name = Self::parse_identifier(this);
        if !matches!(Self::peek(this), TokenValue::LeftParen) {
            Self::report_unexpected_token(Self::impl_(this) as *mut Self, Self::peek(this));
            return Parser::failure_expression(Self::impl_(this));
        }
        let mut has_spread = false;
        rt::scoped!(ScopedList<*mut Expression>, args = <ScopedList<*mut Expression>>::new(Self::pointer_buffer(this)));
        Self::parse_arguments(this, &raw mut args, &raw mut has_spread, ParsingArrowHeadFlag::CertainlyNotArrowHead);
        if has_spread {
            Self::report_message_at_parser(
                this,
                ScannerLocation::with_b(pos, Self::position(this)),
                MessageTemplate::IntrinsicWithSpread,
            );
            return Parser::failure_expression(Self::impl_(this));
        }
        Parser::new_v8_intrinsic(Self::impl_(this), name, &raw const args, pos)
    }

    /// TODO(nikolaos, marja): The first argument should not really be passed
    /// by value. The method is expected to add the parsed statements to the
    /// list. This works because in the case of the parser, StatementListT is
    /// a pointer whereas the preparser does not really modify the body.
    #[inline(always)]
    pub unsafe fn parse_statement_list(this: *mut Self, body: *mut ScopedList<*mut Statement>, end_token: TokenValue) {
        // StatementList ::
        //   (StatementListItem)* <end_token>
        while matches!(Self::peek(this), TokenValue::String) {
            let mut use_strict = false;
            let token_loc = *Scanner::peek_location(Self::scanner(this));
            if Scanner::next_literal_exactly_equals(Self::scanner(this), rt::literal(b"use strict\0")) {
                use_strict = true;
            }
            let stat = Self::parse_statement_list_item::<*mut Statement, *mut Expression>(this);
            if Parser::is_null::<Statement>(stat) {
                return;
            }
            <ScopedList<*mut Statement>>::add(body, stat);
            if !Parser::is_string_literal(Self::impl_(this), stat, std::ptr::null::<AstRawString>()) {
                break;
            }
            if use_strict {
                // Directive "use strict" (ES5 14.1).
                Self::raise_language_mode(this, LanguageMode::Strict);
                if !Scope::has_simple_parameters(Self::scope(this)) {
                    // TC39 deemed "use strict" directives to be an error when occurring
                    // in the body of a function with non-simple parameter list, on
                    // 29/7/2015. See:
                    // https://github.com/tc39/notes/blob/main/meetings/2015-07/july-29.md#conclusionresolution
                    Self::report_message_at_i8::<11>(
                        Self::impl_(this) as *mut Self,
                        token_loc,
                        MessageTemplate::IllegalLanguageModeDirective,
                        rt::literal(b"use strict\0"),
                    );
                    return;
                }
            } else {
                // Possibly an unknown directive.
                // Should not change mode, but will increment usage counters
                // as appropriate. Ditto usages below.
                Self::raise_language_mode(this, LanguageMode::Sloppy);
            }
        }
        while Self::peek(this) != end_token {
            let stat = Self::parse_statement_list_item::<*mut Statement, *mut Expression>(this);
            if Parser::is_null::<Statement>(stat) {
                return;
            }
            if (*stat).base.is_empty_statement() {
                continue;
            }
            <ScopedList<*mut Statement>>::add(body, stat);
        }
    }

    pub unsafe fn parse_statement_with_allow_function(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
        allow_function: AllowLabelledFunctionStatement,
    ) -> *mut Statement {
        // Statement ::
        //   Block
        //   VariableStatement
        //   EmptyStatement
        //   ExpressionStatement
        //   IfStatement
        //   IterationStatement
        //   ContinueStatement
        //   BreakStatement
        //   ReturnStatement
        //   WithStatement
        //   LabelledStatement
        //   SwitchStatement
        //   ThrowStatement
        //   TryStatement
        //   DebuggerStatement

        // {own_labels} is always a subset of {labels}.
        // Note: Since labels can only be used by 'break' and 'continue'
        // statements, which themselves are only valid within blocks,
        // iterations or 'switch' statements (i.e., BreakableStatements),
        // labels can be simply ignored in all other cases; except for
        // trivial labeled break statements 'label: break label' which is
        // parsed into an empty statement.
        let on = Self::peek(this);
        match on {
            TokenValue::LeftBrace => &raw mut (*Self::parse_block::<*mut Block>(this, labels)).base.base,
            TokenValue::Semicolon => {
                Self::next(this);
                ast::AstNodeFactory::empty_statement(Self::factory(this)) as *mut Statement
            }
            TokenValue::If => Self::parse_if_statement(this, labels),
            TokenValue::Do => Self::parse_do_while_statement(this, labels, own_labels),
            TokenValue::While => Self::parse_while_statement(this, labels, own_labels),
            TokenValue::For => {
                if Self::is_await_allowed(this) && matches!(Self::peek_ahead(this), TokenValue::Await) {
                    return Self::parse_for_await_statement(this, labels, own_labels);
                }
                Self::parse_for_statement(this, labels, own_labels)
            }
            TokenValue::Continue => Self::parse_continue_statement(this),
            TokenValue::Break => Self::parse_break_statement(this, labels),
            TokenValue::Return => Self::parse_return_statement(this),
            TokenValue::Throw => Self::parse_throw_statement(this),
            TokenValue::Try => {
                // It is somewhat complicated to have labels on try-statements.
                // When breaking out of a try-finally statement, one must take
                // great care not to treat it as a fall-through. It is much easier
                // just to wrap the entire try-statement in a statement block and
                // put the labels there.
                if labels.is_null() {
                    return Self::parse_try_statement(this);
                }
                rt::scoped!(
                    ScopedList<*mut Statement>,
                    statements = <ScopedList<*mut Statement>>::new(Self::pointer_buffer(this))
                );
                let result = ast::AstNodeFactory::new_block_bool(Self::factory(this), false, true);
                rt::object!(ParserBaseTarget<Parser, *mut BreakableStatement>, target = ParserBaseTarget::<Parser, *mut BreakableStatement>::construct::<FuncNameInferrer, ast::AstNodeFactory, ParserTypesParser, ParserFormalParameters>(this, result as *mut BreakableStatement, labels, std::ptr::null_mut::<ZoneList<*const AstRawString>>(), TargetType::TARGET_FOR_NAMED_ONLY));
                let statement = Self::parse_try_statement(this);
                <ScopedList<*mut Statement>>::add(&raw mut statements, statement);
                Block::initialize_statements(result, &raw const statements, Self::zone(this));
                &raw mut (*result).base.base
            }
            TokenValue::With => Self::parse_with_statement(this, labels),
            TokenValue::Switch => Self::parse_switch_statement(this, labels),
            TokenValue::Function => {
                // FunctionDeclaration only allowed as a StatementListItem, not in
                // an arbitrary Statement position. Exceptions such as
                // https://tc39.es/ecma262/#sec-functiondeclarations-in-ifstatement-statement-clauses
                // are handled by calling parse_scoped_statement rather than
                // ParseStatement directly.
                Self::report_message_at_parser(
                    Self::impl_(this) as *mut Self,
                    *Scanner::peek_location(Self::scanner(this)),
                    if is_strict(Self::language_mode(this)) {
                        MessageTemplate::StrictFunction
                    } else {
                        MessageTemplate::SloppyFunction
                    },
                );
                std::ptr::null_mut::<Statement>()
            }
            TokenValue::Debugger => Self::parse_debugger_statement(this),
            TokenValue::Var => Self::parse_variable_statement::<*mut Statement, *mut Expression>(
                this,
                VariableDeclarationContext::Statement,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            ),
            _ => {
                if on == TokenValue::Async {
                    if !Parser::has_checked_syntax(Self::impl_(this))
                        && !Scanner::has_line_terminator_after_next(Self::scanner(this))
                        && matches!(Self::peek_ahead(this), TokenValue::Function)
                    {
                        Self::report_message_at_parser(
                            Self::impl_(this) as *mut Self,
                            *Scanner::peek_location(Self::scanner(this)),
                            MessageTemplate::AsyncFunctionInSingleStatementContext,
                        );
                        return std::ptr::null_mut::<Statement>();
                    }
                }
                Self::parse_expression_or_labelled_statement(this, labels, own_labels, allow_function)
            }
        }
    }

    pub unsafe fn parse_block_with_block_scope(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        block_scope: *mut Scope,
    ) -> *mut Block {
        // Block ::
        //   '{' StatementList '}'

        // Parse the statements and collect escaping labels.
        let body = ast::AstNodeFactory::new_block_bool(Self::factory(this), false, !labels.is_null());
        rt::scoped!(
            ScopedList<*mut Statement>,
            statements = <ScopedList<*mut Statement>>::new(Self::pointer_buffer(this))
        );
        Self::check_stack_overflow(this);
        {
            let _block_state = rt::scoped(ParserBaseBlockState::<Parser>::new(&raw mut (*this).scope, block_scope));
            Scope::set_start_position(Self::scope(this), Self::peek_position(this));
            rt::object!(ParserBaseTarget<Parser, *mut BreakableStatement>, target = ParserBaseTarget::<Parser, *mut BreakableStatement>::construct::<FuncNameInferrer, ast::AstNodeFactory, ParserTypesParser, ParserFormalParameters>(this, body as *mut BreakableStatement, labels, std::ptr::null_mut::<ZoneList<*const AstRawString>>(), TargetType::TARGET_FOR_NAMED_ONLY));
            Self::expect(this, TokenValue::LeftBrace);
            while !matches!(Self::peek(this), TokenValue::RightBrace) {
                let stat = Self::parse_statement_list_item::<*mut Statement, *mut Expression>(this);
                if Parser::is_null::<Statement>(stat) {
                    return body;
                }
                if (*stat).base.is_empty_statement() {
                    continue;
                }
                <ScopedList<*mut Statement>>::add(&raw mut statements, stat);
            }
            Self::expect(this, TokenValue::RightBrace);
            let end_pos = Self::end_position(this);
            Scope::set_end_position(Self::scope(this), end_pos);
            Parser::record_block_source_range(Self::impl_(this), body, end_pos);
            Block::set_scope(body, Scope::finalize_block_scope(Self::scope(this)));
        }
        Block::initialize_statements(body, &raw const statements, Self::zone(this));
        body
    }

    /// Parse a SubStatement in strict mode, or with an extra block scope in
    /// sloppy mode to handle
    /// https://tc39.es/ecma262/#sec-functiondeclarations-in-ifstatement-statement-clauses
    pub unsafe fn parse_scoped_statement(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
        if is_strict(Self::language_mode(this)) || !matches!(Self::peek(this), TokenValue::Function) {
            Self::parse_statement(this, labels, std::ptr::null_mut::<ZoneList<*const AstRawString>>())
        } else {
            // Make a block around the statement for a lexical binding
            // is introduced by a FunctionDeclaration.
            let _block_state =
                rt::scoped(ParserBaseBlockState::<Parser>::with_zone(Self::zone(this), &raw mut (*this).scope));
            Scope::set_start_position(Self::scope(this), (*Scanner::location(Self::scanner(this))).beg_pos);
            let block = ast::AstNodeFactory::new_block(Self::factory(this), 1, false);
            let body = Self::parse_function_declaration(this);
            ZoneList::<*mut Statement>::add_2(Block::statements(block), body, Self::zone(this));
            Scope::set_end_position(Self::scope(this), Self::end_position(this));
            Block::set_scope(block, Scope::finalize_block_scope(Self::scope(this)));
            &raw mut (*block).base.base
        }
    }

    pub unsafe fn parse_debugger_statement(this: *mut Self) -> *mut Statement {
        // In ECMA-262 'debugger' is defined as a reserved keyword. In some browser
        // contexts this is used as a statement which invokes the debugger as i a
        // break point is present.
        // DebuggerStatement ::
        //   'debugger' ';'

        let pos = Self::peek_position(this);
        Self::consume(this, TokenValue::Debugger);
        Self::expect_semicolon(this);
        ast::AstNodeFactory::new_debugger_statement(Self::factory(this), pos) as *mut Statement
    }

    pub unsafe fn parse_expression_or_labelled_statement(
        this: *mut Self,
        mut labels: *mut ZoneList<*const AstRawString>,
        mut own_labels: *mut ZoneList<*const AstRawString>,
        allow_function: AllowLabelledFunctionStatement,
    ) -> *mut Statement {
        // ExpressionStatement | LabelledStatement ::
        //   Expression ';'
        //   Identifier ':' Statement
        //
        // ExpressionStatement[Yield] :
        //   [lookahead notin {{, function, class, let [}] Expression[In, ?Yield] ;

        let pos = Self::peek_position(this);
        match Self::peek(this) {
            TokenValue::Function | TokenValue::LeftBrace => {
                // Always handled by the callers.
                unreachable!();
            }
            TokenValue::Class => {
                Self::report_unexpected_token(this, Self::next(this));
                return std::ptr::null_mut::<Statement>();
            }
            TokenValue::Let => 'switch: {
                let next_next = Self::peek_ahead(this);
                // "let" followed by either "[", "{" or an identifier means a lexical
                // declaration, which should not appear here.
                // However, ASI may insert a line break before an identifier or a brace.
                if !matches!(next_next, TokenValue::LeftBracket)
                    && (!matches!(next_next, TokenValue::LeftBrace | TokenValue::Identifier)
                        || Scanner::has_line_terminator_after_next((*this).scanner))
                {
                    break 'switch;
                }
                Self::report_message_at_parser(
                    Self::impl_(this) as *mut Self,
                    *Scanner::peek_location(Self::scanner(this)),
                    MessageTemplate::UnexpectedLexicalDeclaration,
                );
                return std::ptr::null_mut::<Statement>();
            }
            _ => {}
        }
        let starts_with_identifier = Self::peek_any_identifier(this);
        let expr: *mut Expression;
        {
            // Effectively inlines parse_expression, so potential labels can be extracted
            // from expression_scope.
            rt::object!(ExpressionParsingScope<ParserTypesParser, Parser>, expression_scope = ExpressionParsingScope::<ParserTypesParser, Parser>::construct::<FuncNameInferrer, ast::AstNodeFactory, ParserFormalParameters, *mut BreakableStatement>(Self::impl_(this), ExpressionScopeScopeType::Expression));
            let _scope = rt::scoped(AcceptINScopeParser::new(this, true));
            expr = Self::parse_expression_cover_grammar(this);
            ExpressionParsingScope::<ParserTypesParser, Parser>::validate_expression::<
                FuncNameInferrer,
                ast::AstNodeFactory,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(expression_scope);
            if matches!(Self::peek(this), TokenValue::Colon) && starts_with_identifier && Parser::is_identifier(expr) {
                // The whole expression was a single identifier, and not, e.g.,
                // something starting with an identifier or a parenthesized identifier.
                let label = (*ScopedListVariableProxy::at_mut(
                    ExpressionParsingScope::<ParserTypesParser, Parser>::variable_list(expression_scope),
                    0,
                ))
                .first;
                Self::declare_label(
                    Self::impl_(this) as *mut Self,
                    &raw mut labels,
                    &raw mut own_labels,
                    VariableProxy::raw_name(label),
                );
                // Remove the "ghost" variable that turned out to be a label from the top
                // scope. This way, we don't try to resolve it during the scope
                // processing.
                Scope::delete_unresolved(Self::scope(this), label);
                Self::consume(this, TokenValue::Colon);
                // https://tc39.es/ecma262/#sec-labelled-function-declarations Labelled
                // Function Declarations
                if matches!(Self::peek(this), TokenValue::Function)
                    && is_sloppy(Self::language_mode(this))
                    && matches!(allow_function, AllowLabelledFunctionStatement::AllowLabelledFunctionStatement)
                {
                    return Self::parse_function_declaration(this);
                }
                return Self::parse_statement_with_allow_function(this, labels, own_labels, allow_function);
            }
        }
        // We allow a native function declaration if we're parsing the source for an
        // extension. A native function declaration starts with "native function"
        // with no line-terminator between the two words.
        if Parser::parsing_extension(Self::impl_(this))
            && matches!(Self::peek(this), TokenValue::Function)
            && !Scanner::has_line_terminator_before_next(Self::scanner(this))
            && Parser::is_native(Self::impl_(this), expr)
            && !Scanner::literal_contains_escapes(Self::scanner(this))
        {
            return Self::parse_native_declaration(this);
        }
        // Parsed expression statement, followed by semicolon.
        Self::expect_semicolon(this);
        if (*expr).base.is_failure_expression() {
            return std::ptr::null_mut::<Statement>();
        }
        ast::AstNodeFactory::new_expression_statement(Self::factory(this), expr, pos) as *mut Statement
    }

    pub unsafe fn parse_if_statement(this: *mut Self, labels: *mut ZoneList<*const AstRawString>) -> *mut Statement {
        // IfStatement ::
        //   'if' '(' Expression ')' Statement ('else' Statement)?

        let pos = Self::peek_position(this);
        Self::consume(this, TokenValue::If);
        Self::expect(this, TokenValue::LeftParen);
        let condition = Self::parse_expression::<*mut Expression>(this);
        Self::expect(this, TokenValue::RightParen);
        let mut then_range = SourceRange::new();
        let mut else_range = SourceRange::new();
        let then_statement: *mut Statement = {
            let _range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut then_range));
            // Make a copy of {labels} to avoid conflicts with any
            // labels that may be applied to the else clause below.
            let labels_copy: *mut ZoneList<*const AstRawString> = if labels.is_null() {
                labels
            } else {
                Zone::make::<ZoneList<*const AstRawString>>(
                    Self::zone(this),
                    ZoneList::<*const AstRawString>::with_other(labels, Self::zone(this)),
                )
            };
            Self::parse_scoped_statement(this, labels_copy)
        };
        let else_statement: *mut Statement;
        if Self::check(this, TokenValue::Else) {
            else_statement = Self::parse_scoped_statement(this, labels);
            else_range = SourceRange::continuation_of(then_range, Self::end_position(this));
        } else {
            else_statement = ast::AstNodeFactory::empty_statement(Self::factory(this)) as *mut Statement;
        }
        let stmt =
            ast::AstNodeFactory::new_if_statement(Self::factory(this), condition, then_statement, else_statement, pos)
                as *mut Statement;
        Parser::record_if_statement_source_range(Self::impl_(this), stmt, &raw const then_range, &raw const else_range);
        stmt
    }

    pub unsafe fn parse_continue_statement(this: *mut Self) -> *mut Statement {
        // ContinueStatement ::
        //   'continue' Identifier? ';'

        let pos = Self::peek_position(this);
        Self::consume(this, TokenValue::Continue);
        let mut label: *const AstRawString = std::ptr::null::<AstRawString>();
        let tok = Self::peek(this);
        if !Scanner::has_line_terminator_before_next(Self::scanner(this)) && !Token::is_auto_semicolon(tok) {
            // ECMA allows "eval" or "arguments" as labels even in strict mode.
            label = Self::parse_identifier(this);
        }
        let target = Self::lookup_continue_target(this, label);
        if Parser::is_null::<IterationStatement>(target) {
            // Illegal continue statement.
            let mut message = MessageTemplate::IllegalContinue;
            let breakable_target = Self::lookup_break_target(this, label);
            if Parser::is_null_ast_raw_string(label) {
                message = MessageTemplate::NoIterationStatement;
            } else if Parser::is_null::<BreakableStatement>(breakable_target) {
                message = MessageTemplate::UnknownLabel;
            }
            Self::report_message_message_template(this, message, label);
            return std::ptr::null_mut::<Statement>();
        }
        Self::expect_semicolon(this);
        let stmt = &raw mut (*ast::AstNodeFactory::new_continue_statement(Self::factory(this), target, pos)).base.base;
        Parser::record_jump_statement_source_range(Self::impl_(this), stmt, Self::end_position(this));
        stmt
    }

    pub unsafe fn parse_break_statement(this: *mut Self, labels: *mut ZoneList<*const AstRawString>) -> *mut Statement {
        // BreakStatement ::
        //   'break' Identifier? ';'

        let pos = Self::peek_position(this);
        Self::consume(this, TokenValue::Break);
        let mut label: *const AstRawString = std::ptr::null::<AstRawString>();
        let tok = Self::peek(this);
        if !Scanner::has_line_terminator_before_next(Self::scanner(this)) && !Token::is_auto_semicolon(tok) {
            // ECMA allows "eval" or "arguments" as labels even in strict mode.
            label = Self::parse_identifier(this);
        }
        // Parse labeled break statements that target themselves into
        // empty statements, e.g. 'l1: l2: l3: break l2;'
        if !Parser::is_null_ast_raw_string(label)
            && Self::contains_label(
                Self::impl_(this) as *mut Self,
                labels,
                Parser::get_raw_name_from_identifier(Self::impl_(this), label),
            )
        {
            Self::expect_semicolon(this);
            return ast::AstNodeFactory::empty_statement(Self::factory(this)) as *mut Statement;
        }
        let target = Self::lookup_break_target(this, label);
        if Parser::is_null::<BreakableStatement>(target) {
            // Illegal break statement.
            let mut message = MessageTemplate::IllegalBreak;
            if !Parser::is_null_ast_raw_string(label) {
                message = MessageTemplate::UnknownLabel;
            }
            Self::report_message_message_template(this, message, label);
            return std::ptr::null_mut::<Statement>();
        }
        Self::expect_semicolon(this);
        let stmt = &raw mut (*ast::AstNodeFactory::new_break_statement(Self::factory(this), target, pos)).base.base;
        Parser::record_jump_statement_source_range(Self::impl_(this), stmt, Self::end_position(this));
        stmt
    }

    pub unsafe fn parse_return_statement(this: *mut Self) -> *mut Statement {
        // ReturnStatement ::
        //   'return' [no line terminator] Expression? ';'

        // Consume the return token. It is necessary to do that before
        // reporting any errors on it, because of the way errors are
        // reported (underlining).
        Self::consume(this, TokenValue::Return);
        let loc = *Scanner::location(Self::scanner(this));
        match Scope::scope_type(Self::get_declaration_scope(this) as *const Scope) {
            ScopeType::SCRIPT_SCOPE | ScopeType::REPL_MODE_SCOPE | ScopeType::EVAL_SCOPE | ScopeType::MODULE_SCOPE => {
                Self::report_message_at_parser(Self::impl_(this) as *mut Self, loc, MessageTemplate::IllegalReturn);
                return std::ptr::null_mut::<Statement>();
            }
            ScopeType::BLOCK_SCOPE => {
                // Class static blocks disallow return. They are their own var scopes and
                // have a varblock scope.
                if is_class_static_initializer_function(
                    ParserBaseFunctionState::<Parser, *mut BreakableStatement>::kind((*this).function_state),
                ) {
                    Self::report_message_at_parser(Self::impl_(this) as *mut Self, loc, MessageTemplate::IllegalReturn);
                    return std::ptr::null_mut::<Statement>();
                }
            }
            _ => {}
        }
        let tok = Self::peek(this);
        let mut return_value: *mut Expression = std::ptr::null_mut::<Expression>();
        if !Scanner::has_line_terminator_before_next(Self::scanner(this)) && !Token::is_auto_semicolon(tok) {
            return_value = Self::parse_expression::<*mut Expression>(this);
        }
        Self::expect_semicolon(this);
        let continuation_pos = Self::end_position(this);
        let stmt = Self::build_return_statement(this, return_value, loc.beg_pos, continuation_pos);
        Parser::record_jump_statement_source_range(Self::impl_(this), stmt, Self::end_position(this));
        stmt
    }

    pub unsafe fn parse_with_statement(this: *mut Self, labels: *mut ZoneList<*const AstRawString>) -> *mut Statement {
        // WithStatement ::
        //   'with' '(' Expression ')' Statement

        Self::consume(this, TokenValue::With);
        let pos = Self::position(this);
        if is_strict(Self::language_mode(this)) {
            Self::report_message(this, MessageTemplate::StrictWith);
            return std::ptr::null_mut::<Statement>();
        }
        Parser::count_usage(Self::impl_(this), UseCounterFeature::WithStatement);
        Self::expect(this, TokenValue::LeftParen);
        let expr = Self::parse_expression::<*mut Expression>(this);
        Self::expect(this, TokenValue::RightParen);
        let with_scope = Self::new_scope(this, ScopeType::WITH_SCOPE);
        let body: *mut Statement;
        {
            let _block_state = rt::scoped(ParserBaseBlockState::<Parser>::new(&raw mut (*this).scope, with_scope));
            Scope::set_start_position(with_scope, Self::position(this));
            body = Self::parse_statement(this, labels, std::ptr::null_mut::<ZoneList<*const AstRawString>>());
            Scope::set_end_position(with_scope, Self::end_position(this));
        }
        ast::AstNodeFactory::new_with_statement(Self::factory(this), with_scope, expr, body, pos) as *mut Statement
    }

    pub unsafe fn parse_do_while_statement(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
        // DoStatement ::
        //   'do' Statement 'while' '(' Expression ')' ';'
        let _loop_scope =
            rt::scoped(FunctionStateLoopScope::<Parser, *mut BreakableStatement>::new((*this).function_state));
        let loop_ = ast::AstNodeFactory::new_do_while_statement(Self::factory(this), Self::peek_position(this));
        rt::object!(ParserBaseTarget<Parser, *mut BreakableStatement>, target = ParserBaseTarget::<Parser, *mut BreakableStatement>::construct::<FuncNameInferrer, ast::AstNodeFactory, ParserTypesParser, ParserFormalParameters>(this, &raw mut (*loop_).base.base, labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS));
        let mut body_range = SourceRange::new();
        Self::consume(this, TokenValue::Do);
        Self::check_stack_overflow(this);
        let body: *mut Statement = {
            let _range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut body_range));
            Self::parse_statement(
                this,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            )
        };
        Self::expect(this, TokenValue::While);
        Self::expect(this, TokenValue::LeftParen);
        let cond = Self::parse_expression::<*mut Expression>(this);
        Self::expect(this, TokenValue::RightParen);
        // Allow do-statements to be terminated with and without
        // semi-colons. This allows code such as 'do;while(0)return' to
        // parse, which would not be the case if we had used the
        // expect_semicolon() functionality here.
        Self::check(this, TokenValue::Semicolon);
        DoWhileStatement::initialize(loop_, cond, body);
        Parser::record_iteration_statement_source_range(
            Self::impl_(this),
            loop_ as *mut IterationStatement,
            &raw const body_range,
        );
        &raw mut (*loop_).base.base.base
    }

    pub unsafe fn parse_while_statement(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
        // WhileStatement ::
        //   'while' '(' Expression ')' Statement
        let _loop_scope =
            rt::scoped(FunctionStateLoopScope::<Parser, *mut BreakableStatement>::new((*this).function_state));
        let loop_ = ast::AstNodeFactory::new_while_statement(Self::factory(this), Self::peek_position(this));
        rt::object!(ParserBaseTarget<Parser, *mut BreakableStatement>, target = ParserBaseTarget::<Parser, *mut BreakableStatement>::construct::<FuncNameInferrer, ast::AstNodeFactory, ParserTypesParser, ParserFormalParameters>(this, &raw mut (*loop_).base.base, labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS));
        let mut body_range = SourceRange::new();
        Self::consume(this, TokenValue::While);
        Self::expect(this, TokenValue::LeftParen);
        let cond = Self::parse_expression::<*mut Expression>(this);
        Self::expect(this, TokenValue::RightParen);
        let body: *mut Statement = {
            let _range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut body_range));
            Self::parse_statement(
                this,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            )
        };
        WhileStatement::initialize(loop_, cond, body);
        Parser::record_iteration_statement_source_range(
            Self::impl_(this),
            loop_ as *mut IterationStatement,
            &raw const body_range,
        );
        &raw mut (*loop_).base.base.base
    }

    pub unsafe fn parse_throw_statement(this: *mut Self) -> *mut Statement {
        // ThrowStatement ::
        //   'throw' Expression ';'

        Self::consume(this, TokenValue::Throw);
        let pos = Self::position(this);
        if Scanner::has_line_terminator_before_next(Self::scanner(this)) {
            Self::report_message(this, MessageTemplate::NewlineAfterThrow);
            return std::ptr::null_mut::<Statement>();
        }
        let exception = Self::parse_expression::<*mut Expression>(this);
        Self::expect_semicolon(this);
        let stmt = Parser::new_throw_statement(Self::impl_(this), exception, pos);
        Parser::record_throw_source_range(Self::impl_(this), stmt, Self::end_position(this));
        stmt
    }

    pub unsafe fn parse_switch_statement(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
        // SwitchStatement ::
        //   'switch' '(' Expression ')' '{' CaseClause* '}'
        // CaseClause ::
        //   'case' Expression ':' StatementList
        //   'default' ':' StatementList
        let switch_pos = Self::peek_position(this);
        Self::consume(this, TokenValue::Switch);
        Self::expect(this, TokenValue::LeftParen);
        let tag = Self::parse_expression::<*mut Expression>(this);
        Self::expect(this, TokenValue::RightParen);
        let switch_statement = ast::AstNodeFactory::new_switch_statement(Self::factory(this), tag, switch_pos);
        {
            let _cases_block_state =
                rt::scoped(ParserBaseBlockState::<Parser>::with_zone(Self::zone(this), &raw mut (*this).scope));
            Scope::set_start_position(Self::scope(this), Self::peek_position(this));
            Scope::set_nonlinear(Self::scope(this));
            rt::object!(ParserBaseTarget<Parser, *mut BreakableStatement>, target = ParserBaseTarget::<Parser, *mut BreakableStatement>::construct::<FuncNameInferrer, ast::AstNodeFactory, ParserTypesParser, ParserFormalParameters>(this, switch_statement as *mut BreakableStatement, labels, std::ptr::null_mut::<ZoneList<*const AstRawString>>(), TargetType::TARGET_FOR_ANONYMOUS));
            let mut default_seen = false;
            Self::expect(this, TokenValue::LeftBrace);
            while !matches!(Self::peek(this), TokenValue::RightBrace) {
                // An empty label indicates the default case.
                let mut label: *mut Expression = std::ptr::null_mut::<Expression>();
                rt::scoped!(
                    ScopedList<*mut Statement>,
                    statements = <ScopedList<*mut Statement>>::new(Self::pointer_buffer(this))
                );
                let mut clause_range = SourceRange::new();
                {
                    let _range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut clause_range));
                    if Self::check(this, TokenValue::Case) {
                        label = Self::parse_expression::<*mut Expression>(this);
                    } else {
                        Self::expect(this, TokenValue::Default);
                        if default_seen {
                            Self::report_message(this, MessageTemplate::MultipleDefaultsInSwitch);
                            return std::ptr::null_mut::<Statement>();
                        }
                        default_seen = true;
                    }
                    Self::expect(this, TokenValue::Colon);
                    while !matches!(Self::peek(this), TokenValue::Case)
                        && !matches!(Self::peek(this), TokenValue::Default)
                        && !matches!(Self::peek(this), TokenValue::RightBrace)
                    {
                        let stat = Self::parse_statement_list_item::<*mut Statement, *mut Expression>(this);
                        if Parser::is_null::<Statement>(stat) {
                            return stat;
                        }
                        if (*stat).base.is_empty_statement() {
                            continue;
                        }
                        <ScopedList<*mut Statement>>::add(&raw mut statements, stat);
                    }
                }
                let clause = ast::AstNodeFactory::new_case_clause(Self::factory(this), label, &raw const statements);
                Parser::record_case_clause_source_range(Self::impl_(this), clause, &raw const clause_range);
                ZoneList::<*mut CaseClause>::add_2(SwitchStatement::cases(switch_statement), clause, Self::zone(this));
            }
            Self::expect(this, TokenValue::RightBrace);
            let end_pos = Self::end_position(this);
            Scope::set_end_position(Self::scope(this), end_pos);
            Parser::record_switch_statement_source_range(
                Self::impl_(this),
                &raw mut (*switch_statement).base.base,
                end_pos,
            );
            let switch_scope = Scope::finalize_block_scope(Self::scope(this));
            if !switch_scope.is_null() {
                // Switch scopes are nonlinear, so we need to set the initializer position
                // to MAX_INT and force hole initialization for lexical variables to
                // prevent hole checks and TDZ hole initialization from being elided.
                let range = Scope::locals(switch_scope);
                let mut begin = <ThreadedListBase<Variable>>::begin_mut(range);
                let end = <ThreadedListBase<Variable>>::end_mut(range);
                while !begin.eq(end) {
                    let var = *<ThreadedListBaseIterator<Variable>>::deref(&raw mut begin);
                    Variable::set_initializer_position(var, MAX_INT);
                    if matches!(Variable::initialization_flag(var), InitializationFlag::NeedsInitialization) {
                        Variable::force_hole_initialization(
                            var,
                            ForceHoleInitializationFlag::HasHoleCheckUseInSameClosureScope,
                        );
                    }
                    <ThreadedListBaseIterator<Variable>>::inc(&raw mut begin);
                }
                return Parser::rewrite_switch_statement(Self::impl_(this), switch_statement, switch_scope);
            }
            &raw mut (*switch_statement).base.base
        }
    }

    #[inline(always)]
    pub unsafe fn parse_try_statement(this: *mut Self) -> *mut Statement {
        // TryStatement ::
        //   'try' Block Catch
        //   'try' Block Finally
        //   'try' Block Catch Finally
        //
        // Catch ::
        //   'catch' '(' Identifier ')' Block
        //
        // Finally ::
        //   'finally' Block

        Self::consume(this, TokenValue::Try);
        let pos = Self::position(this);
        let try_block = Self::parse_block::<*mut Block>(this, std::ptr::null_mut::<ZoneList<*const AstRawString>>());
        let mut catch_info = CatchInfo::<Parser, *mut Expression>::new(this);
        if !matches!(Self::peek(this), TokenValue::Catch) && !matches!(Self::peek(this), TokenValue::Finally) {
            Self::report_message(this, MessageTemplate::NoCatchOrFinally);
            return std::ptr::null_mut::<Statement>();
        }
        let mut catch_range = SourceRange::new();
        let mut finally_range = SourceRange::new();
        let mut catch_block: *mut Block = std::ptr::null_mut::<Block>();
        {
            let _catch_range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut catch_range));
            if Self::check(this, TokenValue::Catch) {
                let has_binding = Self::check(this, TokenValue::LeftParen);
                if has_binding {
                    catch_info.scope = Self::new_scope(this, ScopeType::CATCH_SCOPE);
                    Scope::set_start_position(catch_info.scope, Self::position(this));
                    {
                        let _catch_block_state =
                            rt::scoped(ParserBaseBlockState::<Parser>::new(&raw mut (*this).scope, catch_info.scope));
                        rt::scoped!(
                            ScopedList<*mut Statement>,
                            catch_statements = <ScopedList<*mut Statement>>::new(Self::pointer_buffer(this))
                        );
                        // Create a block scope to hold any lexical declarations created
                        // as part of destructuring the catch parameter.
                        {
                            let _catch_variable_block_state = rt::scoped(ParserBaseBlockState::<Parser>::with_zone(
                                Self::zone(this),
                                &raw mut (*this).scope,
                            ));
                            Scope::set_start_position(Self::scope(this), Self::peek_position(this));
                            if Self::peek_any_identifier(this) {
                                let identifier = Self::parse_non_restricted_identifier::<*const AstRawString>(this);
                                if Self::has_error(this) {
                                    return std::ptr::null_mut::<Statement>();
                                }
                                catch_info.variable = Parser::declare_catch_variable_name(
                                    Self::impl_(this),
                                    catch_info.scope,
                                    identifier,
                                );
                            } else {
                                catch_info.variable = Scope::declare_catch_variable_name(
                                    catch_info.scope,
                                    AstValueFactory::dot_catch_string(Self::ast_value_factory(this)),
                                );
                                let mut declaration_it =
                                    <ThreadedListBase<Declaration>>::end_mut(Scope::declarations(Self::scope(this)));
                                rt::object!(VariableDeclarationParsingScope<ParserTypesParser, Parser>, destructuring = VariableDeclarationParsingScope::<ParserTypesParser, Parser>::construct::<FuncNameInferrer, ast::AstNodeFactory, ParserFormalParameters, *mut BreakableStatement>(Self::impl_(this), VariableMode::Let, std::ptr::null_mut::<ZoneList<*const AstRawString>>()));
                                catch_info.pattern = Self::parse_binding_pattern(this);
                                let initializer_position = Self::end_position(this);
                                let declaration_end =
                                    <ThreadedListBase<Declaration>>::end_mut(Scope::declarations(Self::scope(this)));
                                while !declaration_it.eq(declaration_end) {
                                    Variable::set_initializer_position(
                                        Declaration::var(<ThreadedListBaseIterator<Declaration>>::arrow(
                                            &raw mut declaration_it,
                                        )),
                                        initializer_position,
                                    );
                                    <ThreadedListBaseIterator<Declaration>>::inc(&raw mut declaration_it);
                                }
                                if Self::has_error(this) {
                                    return std::ptr::null_mut::<Statement>();
                                }
                                <ScopedList<*mut Statement>>::add(
                                    &raw mut catch_statements,
                                    &raw mut (*Parser::rewrite_catch_pattern(Self::impl_(this), &raw mut catch_info))
                                        .base
                                        .base,
                                );
                            }
                            Self::expect(this, TokenValue::RightParen);
                            let inner_block = Self::parse_block::<*mut Block>(
                                this,
                                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                            );
                            <ScopedList<*mut Statement>>::add(
                                &raw mut catch_statements,
                                &raw mut (*inner_block).base.base,
                            );
                            // Check for `catch(e) { let e; }` and similar errors.
                            if !Parser::has_checked_syntax(Self::impl_(this)) {
                                let inner_scope = Block::scope(inner_block);
                                if !inner_scope.is_null() {
                                    let mut conflict: *const AstRawString = std::ptr::null::<AstRawString>();
                                    if Parser::is_null::<Expression>(catch_info.pattern) {
                                        let name = Variable::raw_name(catch_info.variable);
                                        if !Scope::lookup_local(inner_scope, name).is_null() {
                                            conflict = name;
                                        }
                                    } else {
                                        conflict = Scope::find_variable_declared_in(
                                            inner_scope,
                                            Self::scope(this),
                                            VariableMode::Var,
                                        );
                                    }
                                    if !conflict.is_null() {
                                        Parser::report_var_redeclaration_in(Self::impl_(this), conflict, inner_scope);
                                    }
                                }
                            }
                            Scope::set_end_position(Self::scope(this), Self::end_position(this));
                            catch_block = ast::AstNodeFactory::new_block_bool_statement(
                                Self::factory(this),
                                false,
                                &raw const catch_statements,
                            );
                            Block::set_scope(catch_block, Scope::finalize_block_scope(Self::scope(this)));
                        }
                    }
                    Scope::set_end_position(catch_info.scope, Self::end_position(this));
                } else {
                    catch_block =
                        Self::parse_block::<*mut Block>(this, std::ptr::null_mut::<ZoneList<*const AstRawString>>());
                }
            }
        }
        let mut finally_block: *mut Block = std::ptr::null_mut::<Block>();
        {
            let _range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut finally_range));
            if Self::check(this, TokenValue::Finally) {
                finally_block =
                    Self::parse_block::<*mut Block>(this, std::ptr::null_mut::<ZoneList<*const AstRawString>>());
            }
        }
        if Self::has_error(this) {
            return std::ptr::null_mut::<Statement>();
        }
        Parser::rewrite_try_statement(
            Self::impl_(this),
            try_block,
            catch_block,
            &raw const catch_range,
            finally_block,
            &raw const finally_range,
            &raw const catch_info,
            pos,
        )
    }

    pub unsafe fn parse_for_statement(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
        // Either a standard for loop
        //   for (<init>; <cond>; <next>) { ... }
        // or a for-each loop
        //   for (<each> of|in <iterable>) { ... }
        //
        // We parse a declaration/expression after the 'for (' and then read the first
        // expression/declaration before we know if this is a for or a for-each.
        let _loop_scope =
            rt::scoped(FunctionStateLoopScope::<Parser, *mut BreakableStatement>::new((*this).function_state));
        let stmt_pos = Self::peek_position(this);
        rt::scoped!(ForInfo<Parser, *mut Expression>, for_info = ForInfo::<Parser, *mut Expression>::new::<FuncNameInferrer, ast::AstNodeFactory, ParserTypesParser, ParserFormalParameters, *mut BreakableStatement>(this));
        Self::consume(this, TokenValue::For);
        Self::expect(this, TokenValue::LeftParen);
        let starts_with_let = matches!(Self::peek(this), TokenValue::Let);
        let starts_with_using_or_await_using_keyword = Self::if_starts_with_using_or_await_using_keyword(this);
        if matches!(Self::peek(this), TokenValue::Const)
            || (starts_with_let && Self::is_next_let_keyword(this))
            || starts_with_using_or_await_using_keyword
        {
            // The initializer contains lexical declarations,
            // so create an in-between scope.
            let _for_state =
                rt::scoped(ParserBaseBlockState::<Parser>::with_zone(Self::zone(this), &raw mut (*this).scope));
            Scope::set_start_position(Self::scope(this), Self::position(this));
            // Also record whether inner functions or evals are found inside
            // this loop, as this information is used to simplify the desugaring
            // if none are found.
            let _recording_scope = rt::scoped(FunctionOrEvalRecordingScope::<Parser, *mut BreakableStatement>::new(
                (*this).function_state,
            ));
            // Create an inner block scope which will be the parent scope of scopes
            // possibly created by ParseVariableDeclarations.
            let inner_block_scope = Self::new_scope(this, ScopeType::BLOCK_SCOPE);
            Scope::set_start_position(inner_block_scope, Self::end_position(this));
            {
                let _inner_state =
                    rt::scoped(ParserBaseBlockState::<Parser>::new(&raw mut (*this).scope, inner_block_scope));
                Self::parse_variable_declarations(
                    this,
                    VariableDeclarationContext::ForStatement,
                    &raw mut for_info.parsing_result,
                    &raw mut for_info.bound_names,
                );
            }
            for_info.position = Self::position(this);
            if Self::check_in_or_of(this, &raw mut for_info.mode) {
                Scope::set_is_hidden(Self::scope(this));
                if starts_with_using_or_await_using_keyword && matches!(for_info.mode, VisitMode::ENUMERATE) {
                    Self::report_message_at_parser(
                        Self::impl_(this) as *mut Self,
                        *Scanner::location(Self::scanner(this)),
                        MessageTemplate::InvalidUsingInForInLoop,
                    );
                }
                return Self::parse_for_each_statement_with_declarations(
                    this,
                    stmt_pos,
                    &raw mut for_info,
                    labels,
                    own_labels,
                    inner_block_scope,
                );
            }
            Self::expect(this, TokenValue::Semicolon);
            // Parse the remaining code in the inner block scope since the declaration
            // above was parsed there. We'll finalize the unnecessary outer block scope
            // after parsing the rest of the loop.
            let result: *mut Statement = {
                let _inner_state =
                    rt::scoped(ParserBaseBlockState::<Parser>::new(&raw mut (*this).scope, inner_block_scope));
                let mut init = Parser::build_initialization_block(Self::impl_(this), &raw mut for_info.parsing_result);
                Self::parse_standard_for_loop_with_lexical_declarations(
                    this,
                    stmt_pos,
                    init,
                    &raw mut for_info,
                    labels,
                    own_labels,
                )
            };
            Scope::finalize_block_scope(Self::scope(this));
            return result;
        }
        let mut init: *mut Statement = std::ptr::null_mut::<Statement>();
        if matches!(Self::peek(this), TokenValue::Var) {
            Self::parse_variable_declarations(
                this,
                VariableDeclarationContext::ForStatement,
                &raw mut for_info.parsing_result,
                &raw mut for_info.bound_names,
            );
            for_info.position = Self::position(this);
            if Self::check_in_or_of(this, &raw mut for_info.mode) {
                return Self::parse_for_each_statement_with_declarations(
                    this,
                    stmt_pos,
                    &raw mut for_info,
                    labels,
                    own_labels,
                    Self::scope(this),
                );
            }
            init = Parser::build_initialization_block(Self::impl_(this), &raw mut for_info.parsing_result);
        } else if !matches!(Self::peek(this), TokenValue::Semicolon) {
            // The initializer does not contain declarations.
            let next_loc = *Scanner::peek_location(Self::scanner(this));
            let lhs_beg_pos = next_loc.beg_pos;
            let lhs_end_pos: i32;
            let is_for_each: bool;
            let mut expression: *mut Expression;
            {
                rt::object!(ExpressionParsingScope<ParserTypesParser, Parser>, parsing_scope = ExpressionParsingScope::<ParserTypesParser, Parser>::construct::<FuncNameInferrer, ast::AstNodeFactory, ParserFormalParameters, *mut BreakableStatement>(Self::impl_(this), ExpressionScopeScopeType::Expression));
                let _scope = rt::scoped(AcceptINScopeParser::new(this, false));
                expression = Self::parse_expression_cover_grammar(this);
                // `for (async of` is disallowed but `for (async.x of` is allowed, so
                // check if the token is Async after parsing the expression.
                let expression_is_async = Parser::is_identifier(expression)
                    && matches!(Scanner::current_token(Self::scanner(this)), TokenValue::Async);
                // Initializer is reference followed by in/of.
                lhs_end_pos = Self::end_position(this);
                is_for_each = Self::check_in_or_of(this, &raw mut for_info.mode);
                if is_for_each {
                    if (starts_with_let || expression_is_async) && matches!(for_info.mode, VisitMode::ITERATE) {
                        Self::report_message_at_parser(
                            Self::impl_(this) as *mut Self,
                            next_loc,
                            if starts_with_let { MessageTemplate::ForOfLet } else { MessageTemplate::ForOfAsync },
                        );
                        return std::ptr::null_mut::<Statement>();
                    }
                    if Expression::is_pattern(expression) {
                        ExpressionParsingScope::<ParserTypesParser, Parser>::validate_pattern_with_expression(
                            parsing_scope,
                            expression,
                            lhs_beg_pos,
                            lhs_end_pos,
                            0,
                        );
                    } else {
                        expression =
                            ExpressionParsingScope::<ParserTypesParser, Parser>::validate_and_rewrite_reference(
                                parsing_scope,
                                expression,
                                lhs_beg_pos,
                                lhs_end_pos,
                            );
                    }
                } else {
                    ExpressionParsingScope::<ParserTypesParser, Parser>::validate_expression::<
                        FuncNameInferrer,
                        ast::AstNodeFactory,
                        ParserFormalParameters,
                        *mut BreakableStatement,
                    >(parsing_scope);
                }
            }
            if is_for_each {
                return Self::parse_for_each_statement_without_declarations(
                    this,
                    stmt_pos,
                    expression,
                    lhs_beg_pos,
                    lhs_end_pos,
                    &raw mut for_info,
                    labels,
                    own_labels,
                );
            }
            // Initializer is just an expression.
            init = ast::AstNodeFactory::new_expression_statement(Self::factory(this), expression, lhs_beg_pos)
                as *mut Statement;
        }
        Self::expect(this, TokenValue::Semicolon);
        // Standard 'for' loop, we have parsed the initializer at this point.
        let mut cond: *mut Expression = std::ptr::null_mut::<Expression>();
        let mut next: *mut Statement = std::ptr::null_mut::<Statement>();
        let mut body: *mut Statement = std::ptr::null_mut::<Statement>();
        let loop_ = Self::parse_standard_for_loop(
            this,
            stmt_pos,
            labels,
            own_labels,
            &raw mut cond,
            &raw mut next,
            &raw mut body,
        );
        if Self::has_error(this) {
            return std::ptr::null_mut::<Statement>();
        }
        ForStatement::initialize(loop_, init, cond, next, body);
        &raw mut (*loop_).base.base.base
    }

    pub unsafe fn parse_for_each_statement_with_declarations(
        this: *mut Self,
        stmt_pos: i32,
        for_info: *mut ForInfo<Parser, *mut Expression>,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
        inner_block_scope: *mut Scope,
    ) -> *mut Statement {
        // Just one declaration followed by in/of.
        if VectorDeclarationParsingResultDeclaration::size(&raw const (*for_info).parsing_result.declarations) != 1 {
            Self::report_message_at::<i8>(
                Self::impl_(this) as *mut Self,
                (*for_info).parsing_result.bindings_loc,
                MessageTemplate::ForInOfLoopMultiBindings,
                ForEachStatement::visit_mode_string((*for_info).mode),
            );
            return std::ptr::null_mut::<Statement>();
        }
        if (*for_info).parsing_result.first_initializer_loc.is_valid()
            && (is_strict(Self::language_mode(this))
                || matches!((*for_info).mode, VisitMode::ITERATE)
                || is_lexical_variable_mode((*for_info).parsing_result.descriptor.mode)
                || !Parser::is_identifier(
                    (*VectorDeclarationParsingResultDeclaration::index_mut(
                        &raw mut (*for_info).parsing_result.declarations,
                        0,
                    ))
                    .pattern,
                ))
        {
            Self::report_message_at::<i8>(
                Self::impl_(this) as *mut Self,
                (*for_info).parsing_result.first_initializer_loc,
                MessageTemplate::ForInOfLoopInitializer,
                ForEachStatement::visit_mode_string((*for_info).mode),
            );
            return std::ptr::null_mut::<Statement>();
        }
        let mut init_block = Parser::rewrite_for_var_in_legacy(Self::impl_(this), for_info);
        let loop_ = ast::AstNodeFactory::new_for_each_statement(Self::factory(this), (*for_info).mode, stmt_pos);
        rt::object!(ParserBaseTarget<Parser, *mut BreakableStatement>, target = ParserBaseTarget::<Parser, *mut BreakableStatement>::construct::<FuncNameInferrer, ast::AstNodeFactory, ParserTypesParser, ParserFormalParameters>(this, &raw mut (*loop_).base.base, labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS));
        let enumerable_block_scope = Self::new_scope(this, ScopeType::BLOCK_SCOPE);
        Scope::set_start_position(enumerable_block_scope, Self::position(this));
        Scope::set_is_hidden(enumerable_block_scope);
        let enumerable: *mut Expression = {
            let _block_state =
                rt::scoped(ParserBaseBlockState::<Parser>::new(&raw mut (*this).scope, enumerable_block_scope));
            if matches!((*for_info).mode, VisitMode::ITERATE) {
                Self::parse_assignment_expression::<*mut Expression>(this)
            } else {
                Self::parse_expression::<*mut Expression>(this)
            }
        };
        Scope::set_end_position(enumerable_block_scope, Self::end_position(this));
        Self::expect(this, TokenValue::RightParen);
        let mut each_variable: *mut Expression = std::ptr::null_mut::<Expression>();
        let mut body_block: *mut Block = std::ptr::null_mut::<Block>();
        {
            let _block_state =
                rt::scoped(ParserBaseBlockState::<Parser>::new(&raw mut (*this).scope, inner_block_scope));
            let mut body_range = SourceRange::new();
            let body: *mut Statement = {
                let _range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut body_range));
                Self::parse_statement(
                    this,
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                )
            };
            Parser::record_iteration_statement_source_range(
                Self::impl_(this),
                loop_ as *mut IterationStatement,
                &raw const body_range,
            );
            Parser::desugar_binding_in_for_each_statement(
                Self::impl_(this),
                for_info,
                &raw mut body_block,
                &raw mut each_variable,
            );
            ZoneList::<*mut Statement>::add_2(Block::statements(body_block), body, Self::zone(this));
            if is_lexical_variable_mode((*for_info).parsing_result.descriptor.mode) {
                Scope::set_end_position(Self::scope(this), Self::end_position(this));
                Block::set_scope(body_block, Scope::finalize_block_scope(Self::scope(this)));
            }
        }
        ForEachStatement::initialize(
            loop_,
            each_variable,
            enumerable,
            &raw mut (*body_block).base.base,
            enumerable_block_scope,
        );
        init_block = Parser::create_for_each_statement_tdz(Self::impl_(this), init_block, for_info);
        // Parsed for-in loop w/ variable declarations.
        if !Parser::is_null::<Block>(init_block) {
            ZoneList::<*mut Statement>::add_2(
                Block::statements(init_block),
                &raw mut (*loop_).base.base.base,
                Self::zone(this),
            );
            if is_lexical_variable_mode((*for_info).parsing_result.descriptor.mode) {
                Scope::set_end_position(Self::scope(this), Self::end_position(this));
                Block::set_scope(init_block, Scope::finalize_block_scope(Self::scope(this)));
            }
            return &raw mut (*init_block).base.base;
        }
        &raw mut (*loop_).base.base.base
    }

    pub unsafe fn parse_for_each_statement_without_declarations(
        this: *mut Self,
        stmt_pos: i32,
        expression: *mut Expression,
        lhs_beg_pos: i32,
        lhs_end_pos: i32,
        for_info: *mut ForInfo<Parser, *mut Expression>,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
        let loop_ = ast::AstNodeFactory::new_for_each_statement(Self::factory(this), (*for_info).mode, stmt_pos);
        rt::object!(ParserBaseTarget<Parser, *mut BreakableStatement>, target = ParserBaseTarget::<Parser, *mut BreakableStatement>::construct::<FuncNameInferrer, ast::AstNodeFactory, ParserTypesParser, ParserFormalParameters>(this, &raw mut (*loop_).base.base, labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS));
        let enumerable: *mut Expression = if matches!((*for_info).mode, VisitMode::ITERATE) {
            Self::parse_assignment_expression::<*mut Expression>(this)
        } else {
            Self::parse_expression::<*mut Expression>(this)
        };
        Self::expect(this, TokenValue::RightParen);
        let mut body_range = SourceRange::new();
        let body: *mut Statement = {
            let _range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut body_range));
            Self::parse_statement(
                this,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            )
        };
        Parser::record_iteration_statement_source_range(
            Self::impl_(this),
            loop_ as *mut IterationStatement,
            &raw const body_range,
        );
        if Self::has_error(this) {
            return std::ptr::null_mut::<Statement>();
        }
        ForEachStatement::initialize(loop_, expression, enumerable, body, std::ptr::null_mut::<Scope>());
        &raw mut (*loop_).base.base.base
    }

    /// Same as the above, but handles those cases where <init> is a
    /// lexical variable declaration.
    pub unsafe fn parse_standard_for_loop_with_lexical_declarations(
        this: *mut Self,
        stmt_pos: i32,
        init: *mut Statement,
        for_info: *mut ForInfo<Parser, *mut Expression>,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
        // The condition and the next statement of the for loop must be parsed
        // in a new scope when desugaring per-iteration let bindings.
        let is_let_with_bound_names = matches!((*for_info).parsing_result.descriptor.mode, VariableMode::Let)
            && ZoneList::<*const AstRawString>::length(&raw const (*for_info).bound_names) > 0;
        let mut inner_scope: *mut Scope = std::ptr::null_mut::<Scope>();
        let mut cond: *mut Expression = std::ptr::null_mut::<Expression>();
        let mut next: *mut Statement = std::ptr::null_mut::<Statement>();
        let mut body: *mut Statement = std::ptr::null_mut::<Statement>();
        let loop_: *mut ForStatement;
        {
            rt::scoped!(
                optional_2<ParserBaseBlockState<Parser>, OptionalMoveBaseBlockState>,
                block_state = optional_2::<ParserBaseBlockState<Parser>, OptionalMoveBaseBlockState>::new()
            );
            if is_let_with_bound_names {
                inner_scope = Self::new_scope(this, ScopeType::BLOCK_SCOPE);
                optional_2::<ParserBaseBlockState<Parser>, OptionalMoveBaseBlockState>::emplace_0::<
                    *mut *mut Scope,
                    *mut Scope,
                    *mut *mut Scope,
                    *mut *mut Scope,
                >(&raw mut block_state, &mut &raw mut (*this).scope, &raw mut inner_scope);
                Scope::set_start_position(Self::scope(this), (*Scanner::location(Self::scanner(this))).beg_pos);
            }
            loop_ = Self::parse_standard_for_loop(
                this,
                stmt_pos,
                labels,
                own_labels,
                &raw mut cond,
                &raw mut next,
                &raw mut body,
            );
            if Self::has_error(this) {
                return std::ptr::null_mut::<Statement>();
            }
            if is_let_with_bound_names {
                Scope::set_end_position(Self::scope(this), Self::end_position(this));
            }
        }
        Scope::set_end_position(Self::scope(this), Self::end_position(this));
        if is_let_with_bound_names {
            if ParserBaseFunctionState::<Parser, *mut BreakableStatement>::contains_function_or_eval(
                (*this).function_state,
            ) {
                Scope::set_is_hidden(Self::scope(this));
                return Parser::desugar_let_bindings_in_for_statement(
                    Self::impl_(this),
                    loop_,
                    init,
                    cond,
                    next,
                    body,
                    inner_scope,
                    for_info,
                );
            } else {
                inner_scope = Scope::finalize_block_scope(inner_scope);
            }
        }
        let for_scope = Scope::finalize_block_scope(Self::scope(this));
        if !for_scope.is_null() {
            // Rewrite a for statement of the form
            //   for (const x = i; c; n) b
            //
            // into
            //
            //   {
            //     const x = i;
            //     for (; c; n) b
            //   }
            //
            let block = ast::AstNodeFactory::new_block(Self::factory(this), 2, false);
            ZoneList::<*mut Statement>::add_2(Block::statements(block), init, Self::zone(this));
            ZoneList::<*mut Statement>::add_2(
                Block::statements(block),
                &raw mut (*loop_).base.base.base,
                Self::zone(this),
            );
            Block::set_scope(block, for_scope);
            ForStatement::initialize(loop_, std::ptr::null_mut::<Statement>(), cond, next, body);
            return &raw mut (*block).base.base;
        }
        ForStatement::initialize(loop_, init, cond, next, body);
        &raw mut (*loop_).base.base.base
    }

    /// Parse a C-style for loop: 'for (<init>; <cond>; <next>) { ... }'
    /// "for (<init>;" is assumed to have been parser already.
    pub unsafe fn parse_standard_for_loop(
        this: *mut Self,
        stmt_pos: i32,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
        cond: *mut *mut Expression,
        next: *mut *mut Statement,
        body: *mut *mut Statement,
    ) -> *mut ForStatement {
        Self::check_stack_overflow(this);
        let loop_ = ast::AstNodeFactory::new_for_statement(Self::factory(this), stmt_pos);
        rt::object!(ParserBaseTarget<Parser, *mut BreakableStatement>, target = ParserBaseTarget::<Parser, *mut BreakableStatement>::construct::<FuncNameInferrer, ast::AstNodeFactory, ParserTypesParser, ParserFormalParameters>(this, &raw mut (*loop_).base.base, labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS));
        if !matches!(Self::peek(this), TokenValue::Semicolon) {
            *cond = Self::parse_expression::<*mut Expression>(this);
        }
        Self::expect(this, TokenValue::Semicolon);
        if !matches!(Self::peek(this), TokenValue::RightParen) {
            let exp = Self::parse_expression::<*mut Expression>(this);
            *next = ast::AstNodeFactory::new_expression_statement(Self::factory(this), exp, (*exp).base.position())
                as *mut Statement;
        }
        Self::expect(this, TokenValue::RightParen);
        let mut body_range = SourceRange::new();
        {
            let _range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut body_range));
            *body = Self::parse_statement(
                this,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            );
        }
        Parser::record_iteration_statement_source_range(
            Self::impl_(this),
            loop_ as *mut IterationStatement,
            &raw const body_range,
        );
        loop_
    }

    pub unsafe fn parse_for_await_statement(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
        // for await '(' ForDeclaration of AssignmentExpression ')'
        let _loop_scope =
            rt::scoped(FunctionStateLoopScope::<Parser, *mut BreakableStatement>::new((*this).function_state));
        let stmt_pos = Self::peek_position(this);
        rt::scoped!(ForInfo<Parser, *mut Expression>, for_info = ForInfo::<Parser, *mut Expression>::new::<FuncNameInferrer, ast::AstNodeFactory, ParserTypesParser, ParserFormalParameters, *mut BreakableStatement>(this));
        for_info.mode = VisitMode::ITERATE;
        // Create an in-between scope for let-bound iteration variables.
        let _for_state =
            rt::scoped(ParserBaseBlockState::<Parser>::with_zone(Self::zone(this), &raw mut (*this).scope));
        Self::expect(this, TokenValue::For);
        Self::expect(this, TokenValue::Await);
        if Scanner::literal_contains_escapes(Self::scanner(this)) {
            Self::report_unexpected_token(Self::impl_(this) as *mut Self, TokenValue::EscapedKeyword);
            return std::ptr::null_mut::<Statement>();
        }
        Self::expect(this, TokenValue::LeftParen);
        Scope::set_start_position(Self::scope(this), Self::position(this));
        Scope::set_is_hidden(Self::scope(this));
        let loop_ = ast::AstNodeFactory::new_for_of_statement(Self::factory(this), stmt_pos, IteratorType::Async);
        // Two suspends: one for next() and one for return()
        ParserBaseFunctionState::<Parser, *mut BreakableStatement>::add_suspend((*this).function_state);
        ParserBaseFunctionState::<Parser, *mut BreakableStatement>::add_suspend((*this).function_state);
        rt::object!(ParserBaseTarget<Parser, *mut BreakableStatement>, target = ParserBaseTarget::<Parser, *mut BreakableStatement>::construct::<FuncNameInferrer, ast::AstNodeFactory, ParserTypesParser, ParserFormalParameters>(this, &raw mut (*loop_).base.base.base, labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS));
        let mut each_variable: *mut Expression = std::ptr::null_mut::<Expression>();
        let mut has_declarations = false;
        let inner_block_scope = Self::new_scope(this, ScopeType::BLOCK_SCOPE);
        Scope::set_start_position(inner_block_scope, Self::peek_position(this));
        let starts_with_let = matches!(Self::peek(this), TokenValue::Let);
        if matches!(Self::peek(this), TokenValue::Var)
            || matches!(Self::peek(this), TokenValue::Const)
            || (starts_with_let && Self::is_next_let_keyword(this))
            || Self::if_starts_with_using_or_await_using_keyword(this)
        {
            // The initializer contains declarations
            // 'for' 'await' '(' ForDeclaration 'of' AssignmentExpression ')'
            //     Statement
            // 'for' 'await' '(' 'var' ForBinding 'of' AssignmentExpression ')'
            //     Statement
            has_declarations = true;
            {
                let _inner_state =
                    rt::scoped(ParserBaseBlockState::<Parser>::new(&raw mut (*this).scope, inner_block_scope));
                Self::parse_variable_declarations(
                    this,
                    VariableDeclarationContext::ForStatement,
                    &raw mut for_info.parsing_result,
                    &raw mut for_info.bound_names,
                );
            }
            for_info.position = Self::position(this);
            // Only a single declaration is allowed in for-await-of loops
            if VectorDeclarationParsingResultDeclaration::size(&raw const for_info.parsing_result.declarations) != 1 {
                Self::report_message_at_i8::<13>(
                    Self::impl_(this) as *mut Self,
                    for_info.parsing_result.bindings_loc,
                    MessageTemplate::ForInOfLoopMultiBindings,
                    rt::literal(b"for-await-of\0"),
                );
                return std::ptr::null_mut::<Statement>();
            }
            // for-await-of's declarations do not permit initializers.
            if for_info.parsing_result.first_initializer_loc.is_valid() {
                Self::report_message_at_i8::<13>(
                    Self::impl_(this) as *mut Self,
                    for_info.parsing_result.first_initializer_loc,
                    MessageTemplate::ForInOfLoopInitializer,
                    rt::literal(b"for-await-of\0"),
                );
                return std::ptr::null_mut::<Statement>();
            }
        } else {
            // The initializer does not contain declarations.
            // 'for' 'await' '(' LeftHandSideExpression 'of' AssignmentExpression ')'
            //     Statement
            if starts_with_let {
                Self::report_message_at_parser(
                    Self::impl_(this) as *mut Self,
                    *Scanner::peek_location(Self::scanner(this)),
                    MessageTemplate::ForOfLet,
                );
                return std::ptr::null_mut::<Statement>();
            }
            let lhs_beg_pos = Self::peek_position(this);
            let _inner_state =
                rt::scoped(ParserBaseBlockState::<Parser>::new(&raw mut (*this).scope, inner_block_scope));
            rt::object!(ExpressionParsingScope<ParserTypesParser, Parser>, parsing_scope = ExpressionParsingScope::<ParserTypesParser, Parser>::construct::<FuncNameInferrer, ast::AstNodeFactory, ParserFormalParameters, *mut BreakableStatement>(Self::impl_(this), ExpressionScopeScopeType::Expression));
            each_variable = Self::parse_left_hand_side_expression::<*mut Expression>(this);
            let lhs = each_variable;
            let lhs_end_pos = Self::end_position(this);
            if Expression::is_pattern(lhs) {
                ExpressionParsingScope::<ParserTypesParser, Parser>::validate_pattern_with_expression(
                    parsing_scope,
                    lhs,
                    lhs_beg_pos,
                    lhs_end_pos,
                    0,
                );
            } else {
                each_variable = ExpressionParsingScope::<ParserTypesParser, Parser>::validate_and_rewrite_reference(
                    parsing_scope,
                    lhs,
                    lhs_beg_pos,
                    lhs_end_pos,
                );
            }
        }
        Self::expect(this, TokenValue::Of);
        let iterable_block_scope = Self::new_scope(this, ScopeType::BLOCK_SCOPE);
        Scope::set_start_position(iterable_block_scope, Self::position(this));
        Scope::set_is_hidden(iterable_block_scope);
        let iterable: *mut Expression = {
            let _block_state =
                rt::scoped(ParserBaseBlockState::<Parser>::new(&raw mut (*this).scope, iterable_block_scope));
            Self::parse_assignment_expression::<*mut Expression>(this)
        };
        Scope::set_end_position(iterable_block_scope, Self::end_position(this));
        Self::expect(this, TokenValue::RightParen);
        let mut body: *mut Statement;
        {
            let _block_state =
                rt::scoped(ParserBaseBlockState::<Parser>::new(&raw mut (*this).scope, inner_block_scope));
            let mut body_range = SourceRange::new();
            {
                let _range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut body_range));
                body = Self::parse_statement(
                    this,
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                );
                Scope::set_end_position(Self::scope(this), Self::end_position(this));
            }
            Parser::record_iteration_statement_source_range(
                Self::impl_(this),
                &raw mut (*loop_).base.base,
                &raw const body_range,
            );
            if has_declarations {
                let mut body_block: *mut Block = std::ptr::null_mut::<Block>();
                Parser::desugar_binding_in_for_each_statement(
                    Self::impl_(this),
                    &raw mut for_info,
                    &raw mut body_block,
                    &raw mut each_variable,
                );
                ZoneList::<*mut Statement>::add_2(Block::statements(body_block), body, Self::zone(this));
                Block::set_scope(body_block, Scope::finalize_block_scope(Self::scope(this)));
                body = &raw mut (*body_block).base.base;
            } else {
                Scope::finalize_block_scope(Self::scope(this));
            }
        }
        ForEachStatement::initialize(
            loop_ as *mut ForEachStatement,
            each_variable,
            iterable,
            body,
            iterable_block_scope,
        );
        if !has_declarations {
            Scope::finalize_block_scope(Self::scope(this));
            return &raw mut (*loop_).base.base.base.base;
        }
        let init_block = Parser::create_for_each_statement_tdz(
            Self::impl_(this),
            std::ptr::null_mut::<Block>(),
            &raw const for_info,
        );
        Scope::set_end_position(Self::scope(this), Self::end_position(this));
        let for_scope = Scope::finalize_block_scope(Self::scope(this));
        // Parsed for-in loop w/ variable declarations.
        if !Parser::is_null::<Block>(init_block) {
            ZoneList::<*mut Statement>::add_2(
                Block::statements(init_block),
                &raw mut (*loop_).base.base.base.base,
                Self::zone(this),
            );
            Block::set_scope(init_block, for_scope);
            return &raw mut (*init_block).base.base;
        }
        &raw mut (*loop_).base.base.base.base
    }

    pub unsafe fn check_class_method_name(
        this: *mut Self,
        name: *const AstRawString,
        type_: ParsePropertyKind,
        flags: ParseFunctionFlags,
        is_static: bool,
        has_seen_constructor: *mut bool,
    ) {
        let avf = Self::ast_value_factory(this);
        if Parser::identifier_equals(Self::impl_(this), name, AstValueFactory::private_constructor_string(avf)) {
            Self::report_message(this, MessageTemplate::ConstructorIsPrivate);
        } else if is_static {
            if Parser::identifier_equals(Self::impl_(this), name, AstValueFactory::prototype_string(avf)) {
                Self::report_message(this, MessageTemplate::StaticPrototype);
                return;
            }
        } else if Parser::identifier_equals(Self::impl_(this), name, AstValueFactory::constructor_string(avf)) {
            if !flags.eq_2(ParseFunctionFlag::IsNormal) || Self::is_accessor(type_) {
                let msg: MessageTemplate =
                    if bitand_4::<ParseFunctionFlag, u8>(flags, ParseFunctionFlag::IsGenerator).to_u8() != 0 {
                        MessageTemplate::ConstructorIsGenerator
                    } else if bitand_4::<ParseFunctionFlag, u8>(flags, ParseFunctionFlag::IsAsync).to_u8() != 0 {
                        MessageTemplate::ConstructorIsAsync
                    } else {
                        MessageTemplate::ConstructorIsAccessor
                    };
                Self::report_message(this, msg);
                return;
            }
            if *has_seen_constructor {
                Self::report_message(this, MessageTemplate::DuplicateConstructor);
                return;
            }
            *has_seen_constructor = true;
            return;
        }
    }

    pub unsafe fn check_class_field_name(this: *mut Self, name: *const AstRawString, is_static: bool) {
        let avf = Self::ast_value_factory(this);
        if is_static && Parser::identifier_equals(Self::impl_(this), name, AstValueFactory::prototype_string(avf)) {
            Self::report_message(this, MessageTemplate::StaticPrototype);
            return;
        }
        if Parser::identifier_equals(Self::impl_(this), name, AstValueFactory::constructor_string(avf))
            || Parser::identifier_equals(Self::impl_(this), name, AstValueFactory::private_constructor_string(avf))
        {
            Self::report_message(this, MessageTemplate::ConstructorClassField);
        }
    }
}

impl ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorVariableProxy::destroy(&raw mut (*this).variable_buffer);
        vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::destroy(&raw mut (*this).pointer_buffer);
    }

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
        compile_hints_magic_enabled: bool,
        compile_hints_per_function_magic_enabled: bool,
    ) {
        (*this).scope = std::ptr::null_mut::<Scope>();
        (*this).object_literal_scope = std::ptr::null_mut::<Scope>();
        (*this).original_scope = std::ptr::null_mut::<Scope>();
        (*this).function_state = std::ptr::null_mut::<ParserBaseFunctionState<PreParser>>();
        _ = PreParserFuncNameInferrer::new(ast_value_factory);
        (*this).ast_value_factory = ast_value_factory;
        (*this).ast_node_factory = PreParserFactory::new(ast_value_factory, zone);
        (*this).max_drift = 0;
        (*this).runtime_call_stats = runtime_call_stats;
        (*this).v8_file_logger = v8_file_logger;
        (*this).parsing_on_main_thread = parsing_on_main_thread;
        (*this).stack_limit = stack_limit;
        (*this).pending_error_handler = pending_error_handler;
        (*this).zone = zone;
        (*this).expression_scope = std::ptr::null_mut::<ExpressionScope<ParserTypesPreParser>>();
        (*this).pointer_buffer = vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::new();
        (*this).variable_buffer = VectorVariableProxy::new();
        (*this).scanner = scanner;
        (*this).flags = flags;
        (*this).info_id = 0;
        (*this).bits = 0;
        (*this).set_has_module_in_scope_chain_bits((*this).flags.is_module());
        (*this).default_eager_compile_hint = EagerCompileHint::ShouldLazyCompile;
        (*this).compile_hints_magic_enabled = compile_hints_magic_enabled;
        (*this).compile_hints_per_function_magic_enabled = compile_hints_per_function_magic_enabled;
        (*this).next_arrow_function_info = NextArrowFunctionInfo::<PreParser>::new();
        (*this).position_after_last_primary_expression_open_parenthesis = -1;
        (*this).accept_in = true;
        (*this).allow_eval_cache = true;
        vector::<*mut rt::c_void, allocator<*mut rt::c_void>>::reserve(&raw mut (*this).pointer_buffer, 32);
        VectorVariableProxy::reserve(&raw mut (*this).variable_buffer, 32);
    }

    #[inline]
    pub unsafe fn lookup_break_target(this: *mut Self, label: PreParserIdentifier) -> PreParserStatement {
        let anonymous = PreParser::is_null_pre_parser_identifier(label);
        let mut t = Self::target_stack(this) as *const ParserBaseTarget<PreParser>;
        while !t.is_null() {
            if (anonymous && <ParserBaseTarget<PreParser>>::is_target_for_anonymous(t))
                || (!anonymous
                    && Self::contains_label(
                        this,
                        <ParserBaseTarget<PreParser>>::labels(t),
                        PreParser::get_raw_name_from_identifier(Self::impl_(this), label),
                    ))
            {
                return <ParserBaseTarget<PreParser>>::statement(t);
            }
            t = <ParserBaseTarget<PreParser>>::previous(t);
        }
        PreParser::null_statement()
    }

    #[inline]
    pub unsafe fn lookup_continue_target(this: *mut Self, label: PreParserIdentifier) -> PreParserStatement {
        let anonymous = PreParser::is_null_pre_parser_identifier(label);
        let mut t = Self::target_stack(this) as *const ParserBaseTarget<PreParser>;
        while !t.is_null() {
            'next: {
                if !<ParserBaseTarget<PreParser>>::is_iteration(t) {
                    break 'next;
                }
                if anonymous
                    || Self::contains_label(
                        this,
                        <ParserBaseTarget<PreParser>>::own_labels(t),
                        PreParser::get_raw_name_from_identifier(Self::impl_(this), label),
                    )
                {
                    return PreParser::as_iteration_statement(
                        Self::impl_(this),
                        <ParserBaseTarget<PreParser>>::statement(t),
                    );
                }
            }
            t = <ParserBaseTarget<PreParser>>::previous(t);
        }
        PreParser::null_statement()
    }

    /// Report syntax errors.
    #[inline(never)]
    pub unsafe fn report_message_pre_parser(this: *mut Self, message: MessageTemplate, args: PreParserIdentifier) {
        Self::report_message_at_with_arg0(this, *Scanner::location(Self::scanner(this)), message, args);
    }

    #[inline(never)]
    pub unsafe fn report_message_at_pre_parser(
        this: *mut Self,
        source_location: ScannerLocation,
        message: MessageTemplate,
    ) {
        PendingCompilationErrorHandler::report_message_at(
            PreParser::pending_error_handler(Self::impl_(this)),
            source_location.beg_pos,
            source_location.end_pos,
            message,
            std::ptr::null::<i8>(),
        );
        Scanner::set_parser_error(Self::scanner(this));
    }

    #[inline(never)]
    pub unsafe fn report_message_at_ast_raw_string(
        this: *mut Self,
        source_location: ScannerLocation,
        message: MessageTemplate,
        args: *const AstRawString,
        args_2: *const AstRawString,
        args_3: *const i8,
    ) {
        PendingCompilationErrorHandler::report_message_at_ast_raw_string_with_arg1_ast_raw_string(
            PreParser::pending_error_handler(Self::impl_(this)),
            source_location.beg_pos,
            source_location.end_pos,
            message,
            args,
            args_2,
            args_3,
        );
        Scanner::set_parser_error(Self::scanner(this));
    }

    #[inline(never)]
    pub unsafe fn report_message_at_with_arg0(
        this: *mut Self,
        source_location: ScannerLocation,
        message: MessageTemplate,
        arg0: PreParserIdentifier,
    ) {
        Self::report_message_at::<AstRawString>(
            this,
            source_location,
            message,
            PreParser::pre_parser_identifier_to_ast_raw_string(Self::impl_(this), arg0),
        );
    }

    #[inline(always)]
    pub unsafe fn parse_identifier(this: *mut Self) -> PreParserIdentifier {
        Self::parse_identifier_with_function_kind::<PreParserIdentifier>(
            this,
            <ParserBaseFunctionState<PreParser>>::kind((*this).function_state),
        )
    }

    #[inline]
    pub unsafe fn parse_statement(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        Self::parse_statement_with_allow_function(
            this,
            labels,
            own_labels,
            AllowLabelledFunctionStatement::DisallowLabelledFunctionStatement,
        )
    }

    #[inline]
    pub unsafe fn build_return_statement(
        this: *mut Self,
        mut expr: PreParserExpression,
        pos: i32,
    ) -> PreParserStatement {
        if PreParser::is_null_pre_parser_expression(expr) {
            expr = PreParserFactory::new_undefined_literal(Self::factory(this), NO_SOURCE_POSITION);
        } else if Self::is_async_generator(this) {
            // In async generators, if there is an explicit operand to the return
            // statement, await the operand.
            expr = PreParserFactory::new_await(Self::factory(this), &raw const expr, NO_SOURCE_POSITION);
            <ParserBaseFunctionState<PreParser>>::add_suspend((*this).function_state);
        }
        if Self::is_async_function(this) {
            return PreParserFactory::new_async_return_statement(Self::factory(this), &raw const expr, pos);
        }
        PreParserFactory::new_return_statement(Self::factory(this), &raw const expr, pos)
    }

    #[inline(always)]
    pub unsafe fn set_max_drift(this: *mut Self, drift: i32) { (*this).max_drift = drift; }

    #[inline(never)]
    pub unsafe fn report_unexpected_token(this: *mut Self, token: TokenValue) {
        PreParser::report_unexpected_token_at(Self::impl_(this), *Scanner::location((*this).scanner), token);
    }

    pub unsafe fn parse_property_or_private_property_name(
        this: *mut Self,
        is_property_access: bool,
    ) -> PreParserExpression {
        let mut pos = Self::position(this);
        let next = Self::next(this);
        if !is_property_access {
            pos = Self::position(this);
        }
        let name: PreParserIdentifier;
        let key: PreParserExpression;
        if Token::is_property_name(next) {
            name = PreParser::get_symbol(Self::impl_(this));
            key = PreParserFactory::new_string_literal(Self::factory(this), &raw const name, pos);
        } else if matches!(next, TokenValue::PrivateName) {
            // In the case of a top level function, we completely skip
            // analysing it's scope, meaning, we don't have a chance to
            // resolve private names and find that they are not enclosed in a
            // class body.
            //
            // Here, we check if this is a new private name reference in a top
            // level function and throw an error if so.
            rt::local!(private_name_scope_iter = PrivateNameScopeIterator::construct(Self::scope(this)));
            // Parse the identifier so that we can display it in the error message
            name = PreParser::get_identifier(Self::impl_(this));
            // In debug-evaluate, we relax the private name resolution to enable
            // evaluation of obj.#member outside the class bodies in top-level scopes.
            if PrivateNameScopeIterator::done(private_name_scope_iter)
                && !Self::is_extraordinary_private_name_access_allowed(this)
            {
                Self::report_message_at::<AstRawString>(
                    Self::impl_(this) as *mut Self,
                    ScannerLocation::with_b(pos, pos.wrapping_add(1)),
                    MessageTemplate::InvalidPrivateFieldResolution,
                    PreParser::get_raw_name_from_identifier(Self::impl_(this), name),
                );
                return PreParser::failure_expression();
            }
            key = PreParser::expression_from_private_name(
                Self::impl_(this),
                private_name_scope_iter,
                &raw const name,
                pos,
            );
        } else {
            Self::report_unexpected_token(this, next);
            return PreParser::failure_expression();
        }
        key
    }

    pub unsafe fn parse_regexp_literal(this: *mut Self) -> PreParserExpression {
        let pos = Self::peek_position(this);
        if !Scanner::scan_regexp_pattern(Self::scanner(this)) {
            Self::next(this);
            Self::report_message(this, MessageTemplate::UnterminatedRegExp);
            return PreParser::failure_expression();
        }
        let pattern = Self::get_next_symbol_for_regexp_literal(this);
        let mut flags = Scanner::scan_regexp_flags(Self::scanner(this));
        let flags_as_ast_raw_string = Self::get_next_symbol_for_regexp_literal(this);
        if !flags.base.base.base.base.base.has_value()
            || !Self::validate_regexp_flags(this, *optional::<Flags<i32, i32, i32>>::value_mut(&raw mut flags))
        {
            Self::next(this);
            Self::report_message(this, MessageTemplate::MalformedRegExpFlags);
            return PreParser::failure_expression();
        }
        Self::next(this);
        let mut regexp_error = Error::None;
        if !Self::validate_regexp_literal(
            this,
            pattern,
            *optional::<Flags<i32, i32, i32>>::value_mut(&raw mut flags),
            &raw mut regexp_error,
        ) {
            if error_is_stack_overflow(regexp_error) {
                Self::set_stack_overflow(this);
            }
            Self::report_message_ast_raw_string(
                this,
                MessageTemplate::MalformedRegExp,
                pattern,
                flags_as_ast_raw_string,
                error_string(regexp_error),
            );
            return PreParser::failure_expression();
        }
        PreParserFactory::new_regexp_literal(
            Self::factory(this),
            pattern,
            (*optional::<Flags<i32, i32, i32>>::value_mut(&raw mut flags)).to_i32(),
            pos,
        )
    }

    pub unsafe fn parse_binding_pattern(this: *mut Self) -> PreParserExpression {
        // Pattern ::
        //   Identifier
        //   ArrayLiteral
        //   ObjectLiteral

        let beg_pos = Self::peek_position(this);
        let token = Self::peek(this);
        if Token::is_any_identifier(token) {
            let name = Self::parse_and_classify_identifier::<PreParserIdentifier>(this, Self::next(this));
            return PreParser::expression_from_identifier(Self::impl_(this), &raw const name, beg_pos);
        }
        Self::check_stack_overflow(this);
        let result: PreParserExpression = if matches!(token, TokenValue::LeftBracket) {
            Self::parse_array_literal(this)
        } else if matches!(token, TokenValue::LeftBrace) {
            Self::parse_object_literal(this)
        } else {
            Self::report_unexpected_token(this, Self::next(this));
            return PreParser::failure_expression();
        };
        result
    }

    pub unsafe fn parse_primary_expression(this: *mut Self) -> PreParserExpression {
        Self::check_stack_overflow(this);
        // PrimaryExpression ::
        //   'this'
        //   'null'
        //   'true'
        //   'false'
        //   Identifier
        //   Number
        //   String
        //   ArrayLiteral
        //   ObjectLiteral
        //   RegExpLiteral
        //   ClassLiteral
        //   '(' Expression ')'
        //   TemplateLiteral
        //   do Block
        //   AsyncFunctionLiteral

        let mut beg_pos = Self::peek_position(this);
        let mut token = Self::peek(this);
        if Token::is_any_identifier(token) {
            Self::consume(this, token);
            let mut kind = FunctionKind::ArrowFunction;
            if matches!(token, TokenValue::Async) && !Scanner::has_line_terminator_before_next(Self::scanner(this)) {
                // async function ...
                if matches!(Self::peek(this), TokenValue::Function) {
                    return Self::parse_async_function_literal(this);
                }
                // async Identifier => ...
                if Self::peek_any_identifier(this) && matches!(Self::peek_ahead(this), TokenValue::Arrow) {
                    token = Self::next(this);
                    beg_pos = Self::position(this);
                    kind = FunctionKind::AsyncArrowFunction;
                }
            }
            if matches!(Self::peek(this), TokenValue::Arrow) {
                rt::object!(
                    ArrowHeadParsingScope<ParserTypesPreParser>,
                    parsing_scope = <ArrowHeadParsingScope<ParserTypesPreParser>>::construct::<
                        PreParserFuncNameInferrer,
                        PreParserFactory,
                        PreParserFormalParameters,
                        PreParserStatement,
                    >(Self::impl_(this), kind, Self::peek_next_info_id(this))
                );
                let name = Self::parse_and_classify_identifier::<PreParserIdentifier>(this, token);
                Self::classify_parameter::<PreParserIdentifier>(this, name, beg_pos, Self::end_position(this));
                let result = PreParser::expression_from_identifier(Self::impl_(this), &raw const name, beg_pos);
                <ExpressionParsingScope<ParserTypesPreParser>>::set_initializers(
                    parsing_scope as *mut ExpressionParsingScope<ParserTypesPreParser>,
                    0,
                    Self::peek_position(this),
                );
                (*this).next_arrow_function_info.scope =
                    <ArrowHeadParsingScope<ParserTypesPreParser>>::validate_and_create_scope(parsing_scope);
                (*this).next_arrow_function_info.function_literal_id =
                    <ArrowHeadParsingScope<ParserTypesPreParser>>::function_literal_id(parsing_scope);
                (*this).next_arrow_function_info.could_be_immediately_invoked =
                    (*this).position_after_last_primary_expression_open_parenthesis == beg_pos;
                return result;
            }
            let name = Self::parse_and_classify_identifier::<PreParserIdentifier>(this, token);
            return PreParser::expression_from_identifier(Self::impl_(this), &raw const name, beg_pos);
        }
        if Token::is_literal(token) {
            return PreParser::expression_from_literal(Self::impl_(this), Self::next(this), beg_pos);
        }
        match token {
            TokenValue::New => return Self::parse_member_with_present_new_prefixes_expression(this),
            TokenValue::This => {
                Self::consume(this, TokenValue::This);
                // Not necessary for this.x, this.x(), this?.x and this?.x() to
                // store the source position for ThisExpression.
                if matches!(Self::peek(this), TokenValue::Period)
                    || matches!(Self::peek(this), TokenValue::QuestionPeriod)
                {
                    return PreParser::this_expression(Self::impl_(this));
                }
                return PreParser::new_this_expression(Self::impl_(this), beg_pos);
            }
            TokenValue::AssignDiv | TokenValue::Div => return Self::parse_regexp_literal(this),
            TokenValue::Function => return Self::parse_function_expression(this),
            TokenValue::Super => return Self::parse_super_expression(this),
            TokenValue::Import => return Self::parse_import_expressions(this),
            TokenValue::LeftBracket => return Self::parse_array_literal(this),
            TokenValue::LeftBrace => return Self::parse_object_literal(this),
            TokenValue::LeftParen => {
                Self::consume(this, TokenValue::LeftParen);
                if Self::check(this, TokenValue::RightParen) {
                    // clear last next_arrow_function_info tracked strict parameters error.
                    NextArrowFunctionInfo::<PreParser>::clear_strict_parameter_error(
                        &raw mut (*this).next_arrow_function_info,
                    );
                    // ()=>x.  The continuation that consumes the => is in
                    // ParseAssignmentExpressionCoverGrammar.
                    if !matches!(Self::peek(this), TokenValue::Arrow) {
                        Self::report_unexpected_token(this, TokenValue::RightParen);
                    }
                    (*this).next_arrow_function_info.scope =
                        Self::new_function_scope(this, FunctionKind::ArrowFunction, std::ptr::null_mut::<Zone>());
                    (*this).next_arrow_function_info.function_literal_id = Self::peek_next_info_id(this);
                    (*this).next_arrow_function_info.could_be_immediately_invoked =
                        (*this).position_after_last_primary_expression_open_parenthesis == beg_pos;
                    return PreParserFactory::new_empty_parentheses(Self::factory(this), beg_pos);
                }
                rt::scoped!(ScopeSnapshot, scope_snapshot = ScopeSnapshot::new(Self::scope(this)));
                let could_be_immediately_invoked_arrow_function =
                    (*this).position_after_last_primary_expression_open_parenthesis == beg_pos;
                rt::object!(
                    ArrowHeadParsingScope<ParserTypesPreParser>,
                    maybe_arrow = <ArrowHeadParsingScope<ParserTypesPreParser>>::construct::<
                        PreParserFuncNameInferrer,
                        PreParserFactory,
                        PreParserFormalParameters,
                        PreParserStatement,
                    >(
                        Self::impl_(this), FunctionKind::ArrowFunction, Self::peek_next_info_id(this)
                    )
                );
                (*this).position_after_last_primary_expression_open_parenthesis = Self::peek_position(this);
                // Heuristically try to detect immediately called functions before
                // seeing the call parentheses.
                if matches!(Self::peek(this), TokenValue::Function)
                    || (matches!(Self::peek(this), TokenValue::Async)
                        && matches!(Self::peek_ahead(this), TokenValue::Function))
                {
                    <ParserBaseFunctionState<PreParser>>::set_next_function_is_likely_called((*this).function_state);
                }
                let _scope = rt::scoped(<AcceptINScope<
                    PreParser,
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    ParserTypesPreParser,
                >>::new(this, true));
                let mut expr = Self::parse_expression_cover_grammar(this);
                PreParserExpression::mark_parenthesized(PreParserExpression::arrow(&raw mut expr));
                Self::expect(this, TokenValue::RightParen);
                if matches!(Self::peek(this), TokenValue::Arrow) {
                    (*this).next_arrow_function_info.scope =
                        <ArrowHeadParsingScope<ParserTypesPreParser>>::validate_and_create_scope(maybe_arrow);
                    (*this).next_arrow_function_info.function_literal_id =
                        <ArrowHeadParsingScope<ParserTypesPreParser>>::function_literal_id(maybe_arrow);
                    (*this).next_arrow_function_info.could_be_immediately_invoked =
                        could_be_immediately_invoked_arrow_function;
                    ScopeSnapshot::reparent(&raw mut scope_snapshot, (*this).next_arrow_function_info.scope);
                } else {
                    <ArrowHeadParsingScope<ParserTypesPreParser>>::validate_expression::<
                        PreParserFuncNameInferrer,
                        PreParserFactory,
                        PreParserFormalParameters,
                        PreParserStatement,
                    >(maybe_arrow);
                }
                return expr;
            }
            TokenValue::Class => {
                return Self::parse_class_expression::<PreParserExpression, PreParserIdentifier>(
                    this,
                    Self::scope(this),
                );
            }
            TokenValue::TemplateSpan | TokenValue::TemplateTail => {
                return Self::parse_template_literal(this, PreParser::null_expression(), beg_pos, false);
            }
            TokenValue::Mod => {
                if (*Self::flags(this)).allow_natives_syntax() {
                    return Self::parse_v8_intrinsic(this);
                }
            }
            _ => {}
        }
        Self::report_unexpected_token(this, Self::next(this));
        PreParser::failure_expression()
    }

    pub unsafe fn parse_expression_cover_grammar(this: *mut Self) -> PreParserExpression {
        // Expression ::
        //   AssignmentExpression
        //   Expression ',' AssignmentExpression

        let mut list = PreParserExpressionList::new(Self::pointer_buffer(this));
        let mut expression = PreParserExpression::new();
        rt::scoped!(
            AccumulationScope<ParserTypesPreParser>,
            accumulation_scope = <AccumulationScope<ParserTypesPreParser>>::new(Self::expression_scope(this))
        );
        let mut variable_index: i32 = 0;
        loop {
            if matches!(Self::peek(this), TokenValue::Ellipsis)
                && <ExpressionScope<ParserTypesPreParser>>::can_be_arrow_parameter_declaration(Self::expression_scope(
                    this,
                ))
            {
                return Self::parse_arrow_parameters_with_rest(
                    this,
                    &raw mut list,
                    &raw mut accumulation_scope,
                    variable_index,
                );
            }
            let expr_pos = Self::peek_position(this);
            expression = Self::parse_assignment_expression_cover_grammar(this);
            Self::classify_arrow_parameter(this, &raw mut accumulation_scope, expr_pos, expression);
            if <ExpressionScope<ParserTypesPreParser>>::can_be_arrow_parameter_declaration(Self::expression_scope(this))
            {
                variable_index = <ExpressionScope<ParserTypesPreParser>>::set_initializers(
                    Self::expression_scope(this),
                    variable_index,
                    Self::peek_position(this),
                );
            }
            PreParserExpressionList::add(&raw mut list, &raw const expression);
            if !Self::check(this, TokenValue::Comma) {
                break;
            }
            if <ExpressionScope<ParserTypesPreParser>>::can_be_arrow_parameter_declaration(Self::expression_scope(this))
                && matches!(Self::peek(this), TokenValue::RightParen)
                && matches!(Self::peek_ahead(this), TokenValue::Arrow)
            {
                // a trailing comma is allowed at the end of an arrow parameter list
                break;
            }
            // Pass on the 'set_next_function_is_likely_called' flag if we have
            // several function literals separated by comma.
            if matches!(Self::peek(this), TokenValue::Function)
                && <ParserBaseFunctionState<PreParser>>::previous_function_was_likely_called((*this).function_state)
            {
                <ParserBaseFunctionState<PreParser>>::set_next_function_is_likely_called((*this).function_state);
            }
        }
        // Return the single element if the list is empty. We need to do this because
        // callers of this function care about the type of the result if there was
        // only a single assignment expression. The preparser would lose this
        // information otherwise.
        if list.length() == 1 {
            return expression;
        }
        PreParser::expression_list_to_expression(Self::impl_(this), &raw const list)
    }

    pub unsafe fn parse_arrow_parameters_with_rest(
        this: *mut Self,
        list: *mut PreParserExpressionList,
        accumulation_scope: *mut AccumulationScope<ParserTypesPreParser>,
        seen_variables: i32,
    ) -> PreParserExpression {
        Self::consume(this, TokenValue::Ellipsis);
        let ellipsis = *Scanner::location(Self::scanner(this));
        let pattern_pos = Self::peek_position(this);
        let mut pattern = Self::parse_binding_pattern(this);
        if !(*PreParserExpression::arrow(&raw mut pattern)).is_failure_expression() {
            Self::classify_arrow_parameter(this, accumulation_scope, pattern_pos, pattern);
        }
        <ExpressionScope<ParserTypesPreParser>>::record_non_simple_parameter(Self::expression_scope(this));
        if matches!(Self::peek(this), TokenValue::Assign) {
            Self::report_message(this, MessageTemplate::RestDefaultInitializer);
        } else if matches!(Self::peek(this), TokenValue::Comma) {
            Self::report_message(this, MessageTemplate::ParamAfterRest);
        }
        if Self::has_error(this) {
            <AccumulationScope<ParserTypesPreParser>>::validate_declaration::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(accumulation_scope);
            return PreParser::failure_expression();
        }
        let spread =
            PreParserFactory::new_spread(Self::factory(this), &raw const pattern, ellipsis.beg_pos, pattern_pos);
        <ExpressionScope<ParserTypesPreParser>>::set_initializers(
            Self::expression_scope(this),
            seen_variables,
            Self::peek_position(this),
        );
        // 'x, y, ...z' in CoverParenthesizedExpressionAndArrowParameterList only
        // as the formal parameters of'(x, y, ...z) => foo', and is not itself a
        // valid expression.
        if !matches!(Self::peek(this), TokenValue::RightParen) || !matches!(Self::peek_ahead(this), TokenValue::Arrow) {
            PreParser::report_unexpected_token_at(Self::impl_(this), ellipsis, TokenValue::Ellipsis);
            return PreParser::failure_expression();
        }
        PreParserExpressionList::add(list, &raw const spread);
        PreParser::expression_list_to_expression(Self::impl_(this), list)
    }

    pub unsafe fn parse_array_literal(this: *mut Self) -> PreParserExpression {
        // ArrayLiteral ::
        //   '[' Expression? (',' Expression?)* ']'

        let pos = Self::peek_position(this);
        let mut values = PreParserExpressionList::new(Self::pointer_buffer(this));
        let mut first_spread_index: i32 = -1;
        Self::consume(this, TokenValue::LeftBracket);
        rt::scoped!(
            AccumulationScope<ParserTypesPreParser>,
            accumulation_scope = <AccumulationScope<ParserTypesPreParser>>::new(Self::expression_scope(this))
        );
        while !Self::check(this, TokenValue::RightBracket) {
            let mut elem: PreParserExpression;
            if matches!(Self::peek(this), TokenValue::Comma) {
                elem = PreParserFactory::new_the_hole_literal(Self::factory(this));
            } else if Self::check(this, TokenValue::Ellipsis) {
                let start_pos = Self::position(this);
                let expr_pos = Self::peek_position(this);
                let mut argument = Self::parse_possible_destructuring_sub_pattern(this, &raw mut accumulation_scope);
                elem = PreParserFactory::new_spread(Self::factory(this), &raw const argument, start_pos, expr_pos);
                if first_spread_index < 0 {
                    first_spread_index = values.length();
                }
                if (*PreParserExpression::arrow(&raw mut argument)).is_assignment() {
                    <ExpressionScope<ParserTypesPreParser>>::record_pattern_error::<
                        PreParserFuncNameInferrer,
                        PreParserFactory,
                        PreParserFormalParameters,
                        PreParserStatement,
                    >(
                        Self::expression_scope(this),
                        &ScannerLocation::with_b(start_pos, Self::end_position(this)),
                        MessageTemplate::InvalidDestructuringTarget,
                    );
                }
                if matches!(Self::peek(this), TokenValue::Comma) {
                    <ExpressionScope<ParserTypesPreParser>>::record_pattern_error::<
                        PreParserFuncNameInferrer,
                        PreParserFactory,
                        PreParserFormalParameters,
                        PreParserStatement,
                    >(
                        Self::expression_scope(this),
                        &ScannerLocation::with_b(start_pos, Self::end_position(this)),
                        MessageTemplate::ElementAfterRest,
                    );
                }
            } else if Token::is_literal(Self::peek(this))
                && Scanner::has_immediate_comma_or_right_bracket(Self::scanner(this))
            {
                let begin = Self::peek_position(this);
                elem = PreParser::expression_from_literal(Self::impl_(this), Self::next(this), begin);
                <ExpressionScope<ParserTypesPreParser>>::record_pattern_error::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    PreParserFormalParameters,
                    PreParserStatement,
                >(
                    Self::expression_scope(this),
                    &ScannerLocation::with_b(begin, Self::end_position(this)),
                    MessageTemplate::InvalidDestructuringTarget,
                );
            } else {
                elem = Self::parse_possible_destructuring_sub_pattern(this, &raw mut accumulation_scope);
            }
            PreParserExpressionList::add(&raw mut values, &raw const elem);
            if !matches!(Self::peek(this), TokenValue::RightBracket) {
                Self::expect(this, TokenValue::Comma);
                if (*PreParserExpression::arrow(&raw mut elem)).is_failure_expression() {
                    return elem;
                }
            }
        }
        PreParserFactory::new_array_literal(Self::factory(this), &raw const values, first_spread_index, pos)
    }

    pub unsafe fn parse_property(
        this: *mut Self,
        prop_info: *mut ParsePropertyInfo<PreParser, ParserTypesPreParser>,
    ) -> PreParserExpression {
        if Self::check(this, TokenValue::Async) {
            let token = Self::peek(this);
            if (!matches!(token, TokenValue::Mul)
                && <ParsePropertyInfo<PreParser, ParserTypesPreParser>>::parse_property_kind_from_token(
                    prop_info, token,
                ))
                || Scanner::has_line_terminator_before_next(Self::scanner(this))
            {
                (*prop_info).name = PreParser::get_identifier(Self::impl_(this));
                return PreParserFactory::new_string_literal(
                    Self::factory(this),
                    &raw const (*prop_info).name,
                    Self::position(this),
                );
            }
            (*prop_info).function_flags = ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsAsync);
            (*prop_info).kind = ParsePropertyKind::Method;
        }
        if Self::check(this, TokenValue::Mul) {
            ParseFunctionFlags::bitor_assign(&raw mut (*prop_info).function_flags, ParseFunctionFlag::IsGenerator);
            (*prop_info).kind = ParsePropertyKind::Method;
        }
        if matches!((*prop_info).kind, ParsePropertyKind::NotSet)
            && is_in_range_token_value(Self::peek(this), TokenValue::Get, TokenValue::Set)
        {
            let token = Self::next(this);
            if <ParsePropertyInfo<PreParser, ParserTypesPreParser>>::parse_property_kind_from_token(
                prop_info,
                Self::peek(this),
            ) {
                (*prop_info).name = PreParser::get_identifier(Self::impl_(this));
                return PreParserFactory::new_string_literal(
                    Self::factory(this),
                    &raw const (*prop_info).name,
                    Self::position(this),
                );
            }
            if matches!(token, TokenValue::Get) {
                (*prop_info).kind = ParsePropertyKind::AccessorGetter;
            } else if matches!(token, TokenValue::Set) {
                (*prop_info).kind = ParsePropertyKind::AccessorSetter;
            }
        }
        let pos = Self::peek_position(this);
        // For non computed property names we normalize the name a bit:
        //
        //   "12" -> 12
        //   12.3 -> "12.3"
        //   12.30 -> "12.3"
        //   identifier -> "identifier"
        //
        // This is important because we use the property name as a key in a hash
        // table when we compute constant properties.
        let mut index: u32 = 0;
        let on = Self::peek(this);
        let is_array_index: bool;
        match on {
            TokenValue::PrivateName => {
                (*prop_info).is_private = true;
                is_array_index = false;
                Self::consume(this, TokenValue::PrivateName);
                if matches!((*prop_info).kind, ParsePropertyKind::NotSet) {
                    <ParsePropertyInfo<PreParser, ParserTypesPreParser>>::parse_property_kind_from_token(
                        prop_info,
                        Self::peek(this),
                    );
                }
                (*prop_info).name = PreParser::get_identifier(Self::impl_(this));
                if matches!((*prop_info).position, PropertyPosition::ObjectLiteral) {
                    Self::report_unexpected_token(this, TokenValue::PrivateName);
                    (*prop_info).kind = ParsePropertyKind::NotSet;
                    return PreParser::failure_expression();
                }
            }
            TokenValue::String => {
                Self::consume(this, TokenValue::String);
                (*prop_info).name = if matches!(Self::peek(this), TokenValue::Colon) {
                    PreParser::get_symbol(Self::impl_(this))
                } else {
                    PreParser::get_identifier(Self::impl_(this))
                };
                is_array_index = PreParser::is_array_index(&raw const (*prop_info).name, &raw mut index);
            }
            TokenValue::Smi => {
                Self::consume(this, TokenValue::Smi);
                index = Scanner::smi_value(Self::scanner(this));
                is_array_index = true;
                // Token::Smi were scanned from their canonical representation.
                (*prop_info).name = PreParser::get_symbol(Self::impl_(this));
            }
            TokenValue::Number => {
                Self::consume(this, TokenValue::Number);
                (*prop_info).name = PreParser::get_number_as_symbol(Self::impl_(this));
                is_array_index = PreParser::is_array_index(&raw const (*prop_info).name, &raw mut index);
            }
            TokenValue::BigInt => {
                Self::consume(this, TokenValue::BigInt);
                (*prop_info).name = PreParser::get_bigint_as_symbol(Self::impl_(this));
                is_array_index = PreParser::is_array_index(&raw const (*prop_info).name, &raw mut index);
            }
            TokenValue::LeftBracket => {
                (*prop_info).name = PreParser::null_identifier();
                (*prop_info).is_computed_name = true;
                Self::consume(this, TokenValue::LeftBracket);
                let _scope = rt::scoped(<AcceptINScope<
                    PreParser,
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    ParserTypesPreParser,
                >>::new(this, true));
                OptionalAllowReindexScope::emplace::<i32>(
                    &raw mut (*prop_info).allow_reindex_scope,
                    &mut &raw mut (*this).max_drift,
                );
                let mut expression = Self::parse_assignment_expression::<PreParserExpression>(this);
                Self::expect(this, TokenValue::RightBracket);
                if matches!((*prop_info).kind, ParsePropertyKind::NotSet) {
                    <ParsePropertyInfo<PreParser, ParserTypesPreParser>>::parse_property_kind_from_token(
                        prop_info,
                        Self::peek(this),
                    );
                }
                return expression;
            }
            _ => {
                if on == TokenValue::Ellipsis {
                    if matches!((*prop_info).kind, ParsePropertyKind::NotSet) {
                        (*prop_info).name = PreParser::null_identifier();
                        Self::consume(this, TokenValue::Ellipsis);
                        let start_pos = Self::peek_position(this);
                        let mut expression =
                            Self::parse_possible_destructuring_sub_pattern(this, (*prop_info).accumulation_scope);
                        (*prop_info).kind = ParsePropertyKind::Spread;
                        if !PreParser::is_identifier(expression)
                            && !(*PreParserExpression::arrow(&raw mut expression)).is_property()
                        {
                            if !(*prop_info).accumulation_scope.is_null() {
                                <AccumulationScope<ParserTypesPreParser>>::validate_expression::<
                                    PreParserFuncNameInferrer,
                                    PreParserFactory,
                                    PreParserFormalParameters,
                                    PreParserStatement,
                                >((*prop_info).accumulation_scope);
                            }
                            <ExpressionScope<ParserTypesPreParser>>::record_declaration_error::<
                                PreParserFuncNameInferrer,
                                PreParserFactory,
                                PreParserFormalParameters,
                                PreParserStatement,
                            >(
                                Self::expression_scope(this),
                                &ScannerLocation::with_b(start_pos, Self::end_position(this)),
                                MessageTemplate::InvalidRestBindingPattern,
                            );
                            <ExpressionScope<ParserTypesPreParser>>::record_pattern_error::<
                                PreParserFuncNameInferrer,
                                PreParserFactory,
                                PreParserFormalParameters,
                                PreParserStatement,
                            >(
                                Self::expression_scope(this),
                                &ScannerLocation::with_b(start_pos, Self::end_position(this)),
                                MessageTemplate::InvalidRestAssignmentPattern,
                            );
                        }
                        if matches!(Self::peek(this), TokenValue::Comma) {
                            <ExpressionScope<ParserTypesPreParser>>::record_pattern_error::<
                                PreParserFuncNameInferrer,
                                PreParserFactory,
                                PreParserFormalParameters,
                                PreParserStatement,
                            >(
                                Self::expression_scope(this),
                                Scanner::location(Self::scanner(this)),
                                MessageTemplate::ElementAfterRest,
                            );
                        }
                        return expression;
                    }
                }
                (*prop_info).name = Self::parse_property_name::<PreParserIdentifier>(this);
                is_array_index = false;
            }
        }
        if matches!((*prop_info).kind, ParsePropertyKind::NotSet) {
            <ParsePropertyInfo<PreParser, ParserTypesPreParser>>::parse_property_kind_from_token(
                prop_info,
                Self::peek(this),
            );
        }
        if is_array_index {
            PreParserFactory::new_number_literal(Self::factory(this), index as f64, pos)
        } else {
            PreParserFactory::new_string_literal(Self::factory(this), &raw const (*prop_info).name, pos)
        }
    }

    #[inline(always)]
    pub unsafe fn verify_can_have_auto_accessor_or_throw(
        this: *mut Self,
        prop_info: *mut ParsePropertyInfo<PreParser, ParserTypesPreParser>,
        mut name_expression: PreParserExpression,
        name_token_position: i32,
    ) -> bool {
        match (*prop_info).kind {
            ParsePropertyKind::Assign
            | ParsePropertyKind::ClassField
            | ParsePropertyKind::ShorthandOrClassField
            | ParsePropertyKind::NotSet => {
                (*prop_info).kind = ParsePropertyKind::AutoAccessorClassField;
                true
            }
            _ => {
                PreParser::report_unexpected_token_at(
                    Self::impl_(this),
                    ScannerLocation::with_b(
                        name_token_position,
                        if (*PreParserExpression::arrow(&raw mut name_expression)).position() < name_token_position {
                            name_token_position
                        } else {
                            (*PreParserExpression::arrow(&raw mut name_expression)).position()
                        },
                    ),
                    TokenValue::Accessor,
                );
                false
            }
        }
    }

    #[inline(always)]
    pub unsafe fn parse_current_symbol_as_class_field_or_method(
        this: *mut Self,
        prop_info: *mut ParsePropertyInfo<PreParser, ParserTypesPreParser>,
        name_expression: *mut PreParserExpression,
    ) -> bool {
        if matches!(Self::peek(this), TokenValue::LeftParen) {
            (*prop_info).kind = ParsePropertyKind::Method;
            (*prop_info).name = PreParser::get_identifier(Self::impl_(this));
            *name_expression = PreParserFactory::new_string_literal(
                Self::factory(this),
                &raw const (*prop_info).name,
                Self::position(this),
            );
            return true;
        }
        if matches!(Self::peek(this), TokenValue::Assign) || Token::is_auto_semicolon(Self::peek(this)) {
            (*prop_info).name = PreParser::get_identifier(Self::impl_(this));
            *name_expression = PreParserFactory::new_string_literal(
                Self::factory(this),
                &raw const (*prop_info).name,
                Self::position(this),
            );
            return true;
        }
        false
    }

    #[inline(always)]
    pub unsafe fn parse_accessor_property_or_auto_accessors(
        this: *mut Self,
        prop_info: *mut ParsePropertyInfo<PreParser, ParserTypesPreParser>,
        name_expression: *mut PreParserExpression,
        name_token_position: *mut i32,
    ) -> bool {
        // accessor [no LineTerminator here] ClassElementName[?Yield, ?Await]
        // Initializer[~In, ?Yield, ?Await]opt ;
        Self::consume(this, TokenValue::Accessor);
        *name_token_position = (*Scanner::peek_location(Self::scanner(this))).beg_pos;
        // Ordinary fields and methods named "accessor" allow a line terminator.
        if Self::parse_current_symbol_as_class_field_or_method(this, prop_info, name_expression) {
            return true;
        }
        // If there is a line terminator here, it cannot be an auto-accessor.
        if Scanner::has_line_terminator_before_next(Self::scanner(this))
            || Scanner::literal_contains_escapes(Self::scanner(this))
        {
            (*prop_info).kind = ParsePropertyKind::ClassField;
            (*prop_info).name = PreParser::get_identifier(Self::impl_(this));
            *name_expression = PreParserFactory::new_string_literal(
                Self::factory(this),
                &raw const (*prop_info).name,
                Self::position(this),
            );
            return true;
        }
        *name_expression = Self::parse_property(this, prop_info);
        Self::verify_can_have_auto_accessor_or_throw(this, prop_info, *name_expression, *name_token_position)
    }

    pub unsafe fn parse_class_property_definition(
        this: *mut Self,
        class_info: *mut ClassInfo<PreParser>,
        prop_info: *mut ParsePropertyInfo<PreParser, ParserTypesPreParser>,
        has_extends: bool,
    ) -> PreParserExpression {
        let next_info_id = Self::peek_next_info_id(this);
        let name_token = Self::peek(this);
        let property_beg_pos = Self::peek_position(this);
        let mut name_token_position = property_beg_pos;
        let mut name_expression = PreParserExpression::new();
        if matches!(name_token, TokenValue::Static) {
            Self::consume(this, TokenValue::Static);
            name_token_position = (*Scanner::peek_location(Self::scanner(this))).beg_pos;
            if !Self::parse_current_symbol_as_class_field_or_method(this, prop_info, &raw mut name_expression) {
                (*prop_info).is_static = true;
                if V8_FLAGS.js_decorators.to_bool() && matches!(Self::peek(this), TokenValue::Accessor) {
                    if !Self::parse_accessor_property_or_auto_accessors(
                        this,
                        prop_info,
                        &raw mut name_expression,
                        &raw mut name_token_position,
                    ) {
                        return PreParser::null_literal_property();
                    }
                } else {
                    name_expression = Self::parse_property(this, prop_info);
                }
            }
        } else if V8_FLAGS.js_decorators.to_bool() && matches!(name_token, TokenValue::Accessor) {
            if !Self::parse_accessor_property_or_auto_accessors(
                this,
                prop_info,
                &raw mut name_expression,
                &raw mut name_token_position,
            ) {
                return PreParser::null_literal_property();
            }
        } else {
            name_expression = Self::parse_property(this, prop_info);
        }
        match (*prop_info).kind {
            ParsePropertyKind::Assign
            | ParsePropertyKind::AutoAccessorClassField
            | ParsePropertyKind::ClassField
            | ParsePropertyKind::ShorthandOrClassField
            | ParsePropertyKind::NotSet => {
                // This case is a name followed by a
                // name or other property. Here we have
                // to assume that's an uninitialized
                // field followed by a linebreak
                // followed by a property, with ASI
                // adding the semicolon. If not, there
                // will be a syntax error after parsing
                // the first name as an uninitialized
                // field.
                if (*prop_info).is_computed_name {
                    if !Self::has_error(this)
                        && next_info_id != Self::peek_next_info_id(this)
                        && !if (*prop_info).is_static {
                            <ClassInfo<PreParser>>::has_static_elements(class_info)
                        } else {
                            <ClassInfo<PreParser>>::has_instance_members(class_info)
                        }
                    {
                        PreParser::reindex_computed_member_name(
                            Self::impl_(this),
                            &raw const name_expression,
                            OptionalAllowReindexScope::deref_mut(&raw mut (*prop_info).allow_reindex_scope),
                        );
                    }
                } else {
                    Self::check_class_field_name(this, (*prop_info).name, (*prop_info).is_static);
                }
                let value = Self::parse_member_initializer(
                    this,
                    class_info,
                    property_beg_pos,
                    next_info_id,
                    (*prop_info).is_static,
                );
                Self::expect_semicolon(this);
                let result: PreParserExpression =
                    if matches!((*prop_info).kind, ParsePropertyKind::AutoAccessorClassField) {
                        // Declare the auto-accessor synthetic getter and setter here where we
                        // have access to the property position in parsing and preparsing.
                        PreParser::new_class_literal_property_with_accessor_info(
                            Self::impl_(this),
                            Scope::as_class_scope_mut(Self::scope(this)),
                            class_info,
                            &raw const (*prop_info).name,
                            &raw const name_expression,
                            &raw const value,
                            (*prop_info).is_static,
                            (*prop_info).is_computed_name,
                            (*prop_info).is_private,
                            property_beg_pos,
                        )
                    } else {
                        (*prop_info).kind = ParsePropertyKind::ClassField;
                        PreParserFactory::new_class_literal_property(
                            Self::factory(this),
                            &raw const name_expression,
                            &raw const value,
                            ClassLiteralPropertyKind::FIELD,
                            (*prop_info).is_static,
                            (*prop_info).is_computed_name,
                            (*prop_info).is_private,
                        )
                    };
                result
            }
            ParsePropertyKind::Method => {
                // MethodDefinition
                //    property_name '(' StrictFormalParameters ')' '{' FunctionBody '}'
                //    '*' property_name '(' StrictFormalParameters ')' '{' FunctionBody '}'
                //    async property_name '(' StrictFormalParameters ')'
                //        '{' FunctionBody '}'
                //    async '*' property_name '(' StrictFormalParameters ')'
                //        '{' FunctionBody '}'

                if !(*prop_info).is_computed_name {
                    Self::check_class_method_name(
                        this,
                        (*prop_info).name,
                        ParsePropertyKind::Method,
                        (*prop_info).function_flags,
                        (*prop_info).is_static,
                        &raw mut (*class_info).has_seen_constructor,
                    );
                }
                let mut kind = Self::method_kind_for(this, (*prop_info).is_static, (*prop_info).function_flags);
                if !(*prop_info).is_static && PreParser::is_constructor(Self::impl_(this), (*prop_info).name) {
                    (*class_info).has_seen_constructor = true;
                    kind = if has_extends { FunctionKind::DerivedConstructor } else { FunctionKind::BaseConstructor };
                }
                let value = PreParser::parse_function_literal(
                    Self::impl_(this),
                    (*prop_info).name,
                    *Scanner::location(Self::scanner(this)),
                    FunctionNameValidity::SkipFunctionNameCheck,
                    kind,
                    name_token_position,
                    FunctionSyntaxKind::AccessorOrMethod,
                    Self::language_mode(this),
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                );
                let result = PreParserFactory::new_class_literal_property(
                    Self::factory(this),
                    &raw const name_expression,
                    &raw const value,
                    ClassLiteralPropertyKind::METHOD,
                    (*prop_info).is_static,
                    (*prop_info).is_computed_name,
                    (*prop_info).is_private,
                );
                result
            }
            ParsePropertyKind::AccessorGetter | ParsePropertyKind::AccessorSetter => {
                let is_get = matches!((*prop_info).kind, ParsePropertyKind::AccessorGetter);
                if !(*prop_info).is_computed_name {
                    Self::check_class_method_name(
                        this,
                        (*prop_info).name,
                        (*prop_info).kind,
                        ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsNormal),
                        (*prop_info).is_static,
                        &raw mut (*class_info).has_seen_constructor,
                    );
                    // Make sure the name expression is a string since we need a Name for
                    // runtime_define_accessor_property_unchecked and since we can determine
                    // this statically we can skip the extra runtime check.
                    name_expression = PreParserFactory::new_string_literal(
                        Self::factory(this),
                        &raw const (*prop_info).name,
                        (*PreParserExpression::arrow(&raw mut name_expression)).position(),
                    );
                }
                let mut kind = FunctionKind::NormalFunction;
                if (*prop_info).is_static {
                    kind = if is_get { FunctionKind::StaticGetterFunction } else { FunctionKind::StaticSetterFunction };
                } else {
                    kind = if is_get { FunctionKind::GetterFunction } else { FunctionKind::SetterFunction };
                }
                let value = PreParser::parse_function_literal(
                    Self::impl_(this),
                    (*prop_info).name,
                    *Scanner::location(Self::scanner(this)),
                    FunctionNameValidity::SkipFunctionNameCheck,
                    kind,
                    name_token_position,
                    FunctionSyntaxKind::AccessorOrMethod,
                    Self::language_mode(this),
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                );
                let property_kind: ClassLiteralPropertyKind =
                    if is_get { ClassLiteralPropertyKind::GETTER } else { ClassLiteralPropertyKind::SETTER };
                let result = PreParserFactory::new_class_literal_property(
                    Self::factory(this),
                    &raw const name_expression,
                    &raw const value,
                    property_kind,
                    (*prop_info).is_static,
                    (*prop_info).is_computed_name,
                    (*prop_info).is_private,
                );
                if is_get {
                    AstValueFactory::get_space_string(Self::ast_value_factory(this));
                } else {
                    AstValueFactory::set_space_string(Self::ast_value_factory(this));
                }
                result
            }
            ParsePropertyKind::Value | ParsePropertyKind::Shorthand | ParsePropertyKind::Spread => {
                PreParser::report_unexpected_token_at(
                    Self::impl_(this),
                    ScannerLocation::with_b(
                        name_token_position,
                        if (*PreParserExpression::arrow(&raw mut name_expression)).position() < name_token_position {
                            name_token_position
                        } else {
                            (*PreParserExpression::arrow(&raw mut name_expression)).position()
                        },
                    ),
                    name_token,
                );
                PreParser::null_literal_property()
            }
        }
    }

    pub unsafe fn parse_member_initializer(
        this: *mut Self,
        class_info: *mut ClassInfo<PreParser>,
        beg_pos: i32,
        info_id: i32,
        is_static: bool,
    ) -> PreParserExpression {
        let _body_parsing_scope = rt::scoped(FunctionParsingScope::<PreParser, ParserTypesPreParser>::new::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            PreParserFormalParameters,
            PreParserStatement,
        >(Self::impl_(this)));
        let initializer_scope: *mut DeclarationScope = if is_static {
            <ClassInfo<PreParser>>::ensure_static_elements_scope::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
                PreParserFormalParameters,
                PreParserStatement,
            >(class_info, this, beg_pos, info_id)
        } else {
            <ClassInfo<PreParser>>::ensure_instance_members_scope::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
                PreParserFormalParameters,
                PreParserStatement,
            >(class_info, this, beg_pos, info_id)
        };
        if Self::check(this, TokenValue::Assign) {
            rt::object!(
                ParserBaseFunctionState<PreParser>,
                initializer_state = <ParserBaseFunctionState<PreParser>>::construct(
                    &raw mut (*this).function_state,
                    &raw mut (*this).scope,
                    initializer_scope
                )
            );
            let _scope = rt::scoped(<AcceptINScope<
                PreParser,
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
            >>::new(this, true));
            let result = Self::parse_assignment_expression::<PreParserExpression>(this);
            Scope::set_end_position(initializer_scope as *mut Scope, Self::end_position(this));
            return result;
        }
        Scope::set_end_position(initializer_scope as *mut Scope, Self::end_position(this));
        PreParserFactory::new_undefined_literal(Self::factory(this), NO_SOURCE_POSITION)
    }

    pub unsafe fn parse_object_property_definition(
        this: *mut Self,
        prop_info: *mut ParsePropertyInfo<PreParser, ParserTypesPreParser>,
        has_seen_proto: *mut bool,
    ) -> PreParserExpression {
        let name_token = Self::peek(this);
        let next_loc = *Scanner::peek_location(Self::scanner(this));
        let mut name_expression = Self::parse_property(this, prop_info);
        let name = (*prop_info).name;
        let function_flags = (*prop_info).function_flags;
        match (*prop_info).kind {
            ParsePropertyKind::Spread => {
                (*prop_info).is_computed_name = true;
                (*prop_info).is_rest = true;
                PreParserFactory::new_object_literal_property_object_literal_property_kind(
                    Self::factory(this),
                    &PreParserFactory::new_the_hole_literal(Self::factory(this)),
                    &raw const name_expression,
                    ObjectLiteralPropertyKind::SPREAD,
                    true,
                )
            }
            ParsePropertyKind::Value => {
                if !(*prop_info).is_computed_name
                    && Scanner::current_literal_equals(Self::scanner(this), rt::literal(b"__proto__\0"))
                {
                    if *has_seen_proto {
                        <ExpressionScope<ParserTypesPreParser>>::record_expression_error(
                            Self::expression_scope(this),
                            Scanner::location(Self::scanner(this)),
                            MessageTemplate::DuplicateProto,
                        );
                    }
                    *has_seen_proto = true;
                }
                Self::consume(this, TokenValue::Colon);
                let mut value = Self::parse_possible_destructuring_sub_pattern(this, (*prop_info).accumulation_scope);
                let result = PreParserFactory::new_object_literal_property(
                    Self::factory(this),
                    &raw const name_expression,
                    &raw const value,
                    (*prop_info).is_computed_name,
                );
                result
            }
            ParsePropertyKind::Assign | ParsePropertyKind::ShorthandOrClassField | ParsePropertyKind::Shorthand => {
                // PropertyDefinition
                //    IdentifierReference
                //    CoverInitializedName
                //
                // CoverInitializedName
                //    IdentifierReference Initializer?
                if !Self::classify_property_identifier::<PreParserIdentifier>(this, name_token, prop_info) {
                    return PreParser::null_literal_property();
                }
                let lhs = PreParser::expression_from_identifier(Self::impl_(this), &raw const name, next_loc.beg_pos);
                if !Self::is_assignable_identifier::<PreParserExpression, PreParserIdentifier>(this, lhs) {
                    <ExpressionScope<ParserTypesPreParser>>::record_pattern_error::<
                        PreParserFuncNameInferrer,
                        PreParserFactory,
                        PreParserFormalParameters,
                        PreParserStatement,
                    >(
                        Self::expression_scope(this), &raw const next_loc, MessageTemplate::StrictEvalArguments
                    );
                }
                let value: PreParserExpression;
                if matches!(Self::peek(this), TokenValue::Assign) {
                    Self::consume(this, TokenValue::Assign);
                    {
                        let _scope = rt::scoped(<AcceptINScope<
                            PreParser,
                            PreParserFuncNameInferrer,
                            PreParserFactory,
                            ParserTypesPreParser,
                        >>::new(this, true));
                        let rhs = Self::parse_assignment_expression::<PreParserExpression>(this);
                        value = PreParserFactory::new_assignment(
                            Self::factory(this),
                            TokenValue::Assign,
                            &raw const lhs,
                            &raw const rhs,
                            NO_SOURCE_POSITION,
                        );
                    }
                    <ExpressionScope<ParserTypesPreParser>>::record_expression_error(
                        Self::expression_scope(this),
                        &ScannerLocation::with_b(next_loc.beg_pos, Self::end_position(this)),
                        MessageTemplate::InvalidCoverInitializedName,
                    );
                } else {
                    value = lhs;
                }
                let result = PreParserFactory::new_object_literal_property_object_literal_property_kind(
                    Self::factory(this),
                    &raw const name_expression,
                    &raw const value,
                    ObjectLiteralPropertyKind::COMPUTED,
                    false,
                );
                result
            }
            ParsePropertyKind::Method => {
                // MethodDefinition
                //    property_name '(' StrictFormalParameters ')' '{' FunctionBody '}'
                //    '*' property_name '(' StrictFormalParameters ')' '{' FunctionBody '}'

                <ExpressionScope<ParserTypesPreParser>>::record_pattern_error::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    PreParserFormalParameters,
                    PreParserStatement,
                >(
                    Self::expression_scope(this),
                    &ScannerLocation::with_b(next_loc.beg_pos, Self::end_position(this)),
                    MessageTemplate::InvalidDestructuringTarget,
                );
                rt::scoped!(UniquePtrBlockState_2, block_state = UniquePtrBlockState_2::new());
                if !(*this).object_literal_scope.is_null() {
                    UniquePtrBlockState_2::reset::<()>(
                        &raw mut block_state,
                        rt::new_at(
                            rt::operator_new(size_of::<ParserBaseBlockState<PreParser>>())
                                as *mut ParserBaseBlockState<PreParser>,
                            ParserBaseBlockState::<PreParser>::new(
                                &raw mut (*this).scope,
                                (*this).object_literal_scope,
                            ),
                        ),
                    );
                }
                let is_static = false;
                let kind = Self::method_kind_for(this, is_static, function_flags);
                let mut value = PreParser::parse_function_literal(
                    Self::impl_(this),
                    name,
                    *Scanner::location(Self::scanner(this)),
                    FunctionNameValidity::SkipFunctionNameCheck,
                    kind,
                    next_loc.beg_pos,
                    FunctionSyntaxKind::AccessorOrMethod,
                    Self::language_mode(this),
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                );
                let result = PreParserFactory::new_object_literal_property_object_literal_property_kind(
                    Self::factory(this),
                    &raw const name_expression,
                    &raw const value,
                    ObjectLiteralPropertyKind::COMPUTED,
                    (*prop_info).is_computed_name,
                );
                result
            }
            ParsePropertyKind::AccessorGetter | ParsePropertyKind::AccessorSetter => {
                let is_get = matches!((*prop_info).kind, ParsePropertyKind::AccessorGetter);
                <ExpressionScope<ParserTypesPreParser>>::record_pattern_error::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    PreParserFormalParameters,
                    PreParserStatement,
                >(
                    Self::expression_scope(this),
                    &ScannerLocation::with_b(next_loc.beg_pos, Self::end_position(this)),
                    MessageTemplate::InvalidDestructuringTarget,
                );
                if !(*prop_info).is_computed_name {
                    // Make sure the name expression is a string since we need a Name for
                    // runtime_define_accessor_property_unchecked and since we can determine
                    // this statically we can skip the extra runtime check.
                    name_expression = PreParserFactory::new_string_literal(
                        Self::factory(this),
                        &raw const name,
                        (*PreParserExpression::arrow(&raw mut name_expression)).position(),
                    );
                }
                rt::scoped!(UniquePtrBlockState_2, block_state = UniquePtrBlockState_2::new());
                if !(*this).object_literal_scope.is_null() {
                    UniquePtrBlockState_2::reset::<()>(
                        &raw mut block_state,
                        rt::new_at(
                            rt::operator_new(size_of::<ParserBaseBlockState<PreParser>>())
                                as *mut ParserBaseBlockState<PreParser>,
                            ParserBaseBlockState::<PreParser>::new(
                                &raw mut (*this).scope,
                                (*this).object_literal_scope,
                            ),
                        ),
                    );
                }
                let kind: FunctionKind =
                    if is_get { FunctionKind::GetterFunction } else { FunctionKind::SetterFunction };
                let mut value = PreParser::parse_function_literal(
                    Self::impl_(this),
                    name,
                    *Scanner::location(Self::scanner(this)),
                    FunctionNameValidity::SkipFunctionNameCheck,
                    kind,
                    next_loc.beg_pos,
                    FunctionSyntaxKind::AccessorOrMethod,
                    Self::language_mode(this),
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                );
                let result = PreParserFactory::new_object_literal_property_object_literal_property_kind(
                    Self::factory(this),
                    &raw const name_expression,
                    &raw const value,
                    if is_get { ObjectLiteralPropertyKind::GETTER } else { ObjectLiteralPropertyKind::SETTER },
                    (*prop_info).is_computed_name,
                );
                if is_get {
                    AstValueFactory::get_space_string(Self::ast_value_factory(this));
                } else {
                    AstValueFactory::set_space_string(Self::ast_value_factory(this));
                }
                result
            }
            ParsePropertyKind::AutoAccessorClassField | ParsePropertyKind::ClassField | ParsePropertyKind::NotSet => {
                Self::report_unexpected_token(this, Self::next(this));
                PreParser::null_literal_property()
            }
        }
    }

    pub unsafe fn parse_object_literal(this: *mut Self) -> PreParserExpression {
        // ObjectLiteral ::
        // '{' (PropertyDefinition (',' PropertyDefinition)* ','? )? '}'

        let pos = Self::peek_position(this);
        let mut properties = PreParserExpressionList::new(Self::pointer_buffer(this));
        let mut number_of_boilerplate_properties: i32 = 0;
        let mut has_computed_names = false;
        let mut has_rest_property = false;
        let mut has_seen_proto = false;
        Self::consume(this, TokenValue::LeftBrace);
        rt::scoped!(
            AccumulationScope<ParserTypesPreParser>,
            accumulation_scope = <AccumulationScope<ParserTypesPreParser>>::new(Self::expression_scope(this))
        );
        // If methods appear inside the object literal, we'll enter this scope.
        let mut block_scope = Self::new_block_scope_for_object_literal(this);
        Scope::set_start_position(block_scope, pos);
        let _object_literal_scope_state =
            rt::scoped(ParserBaseBlockState::<PreParser>::new(&raw mut (*this).object_literal_scope, block_scope));
        while !Self::check(this, TokenValue::RightBrace) {
            rt::scoped!(ParsePropertyInfo<PreParser, ParserTypesPreParser>, prop_info = <ParsePropertyInfo<PreParser, ParserTypesPreParser>>::new(this, &raw mut accumulation_scope));
            prop_info.position = PropertyPosition::ObjectLiteral;
            let property = Self::parse_object_property_definition(this, &raw mut prop_info, &raw mut has_seen_proto);
            if PreParser::is_null_pre_parser_expression(property) {
                return PreParser::failure_expression();
            }
            if prop_info.is_computed_name {
                has_computed_names = true;
            }
            if prop_info.is_rest {
                has_rest_property = true;
            }
            if PreParser::is_boilerplate_property(&raw const property) && !has_computed_names {
                // Count CONSTANT or COMPUTED properties to maintain the enumeration
                // order.
                number_of_boilerplate_properties = number_of_boilerplate_properties.wrapping_add(1);
            }
            PreParserExpressionList::add(&raw mut properties, &raw const property);
            if !matches!(Self::peek(this), TokenValue::RightBrace) {
                Self::expect(this, TokenValue::Comma);
            }
        }
        let mut home_object: *mut Variable = std::ptr::null_mut::<Variable>();
        if Scope::needs_home_object(block_scope) {
            home_object = Scope::declare_home_object_variable(block_scope, Self::ast_value_factory(this));
            Scope::set_end_position(block_scope, Self::end_position(this));
        } else {
            block_scope = Scope::finalize_block_scope(block_scope);
        }
        // In pattern rewriter, we rewrite rest property to call out to a
        // runtime function passing all the other properties as arguments to
        // this runtime function. Here, we make sure that the number of
        // properties is less than number of arguments allowed for a runtime
        // call.
        if has_rest_property && properties.length() > Code::MAX_ARGUMENTS {
            <ExpressionScope<ParserTypesPreParser>>::record_pattern_error::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(
                Self::expression_scope(this),
                &ScannerLocation::with_b(pos, Self::position(this)),
                MessageTemplate::TooManyArguments,
            );
        }
        PreParser::initialize_object_literal(
            Self::impl_(this),
            PreParserFactory::new_object_literal(
                Self::factory(this),
                &raw const properties,
                number_of_boilerplate_properties,
                pos,
                has_rest_property,
            ),
        )
    }

    pub unsafe fn parse_arguments(
        this: *mut Self,
        args: *mut PreParserExpressionList,
        has_spread: *mut bool,
        maybe_arrow: ParsingArrowHeadFlag,
    ) {
        // Arguments ::
        //   '(' (AssignmentExpression)*[','] ')'

        *has_spread = false;
        Self::consume(this, TokenValue::LeftParen);
        rt::scoped!(
            AccumulationScope<ParserTypesPreParser>,
            accumulation_scope = <AccumulationScope<ParserTypesPreParser>>::new(Self::expression_scope(this))
        );
        let mut variable_index: i32 = 0;
        while !matches!(Self::peek(this), TokenValue::RightParen) {
            let start_pos = Self::peek_position(this);
            let is_spread = Self::check(this, TokenValue::Ellipsis);
            let expr_pos = Self::peek_position(this);
            let _scope = rt::scoped(<AcceptINScope<
                PreParser,
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
            >>::new(this, true));
            let mut argument = Self::parse_assignment_expression_cover_grammar(this);
            if matches!(maybe_arrow, ParsingArrowHeadFlag::MaybeArrowHead) {
                Self::classify_arrow_parameter(this, &raw mut accumulation_scope, expr_pos, argument);
                if is_spread {
                    <ExpressionScope<ParserTypesPreParser>>::record_non_simple_parameter(Self::expression_scope(this));
                    if (*PreParserExpression::arrow(&raw mut argument)).is_assignment() {
                        <ExpressionScope<ParserTypesPreParser>>::record_declaration_error::<
                            PreParserFuncNameInferrer,
                            PreParserFactory,
                            PreParserFormalParameters,
                            PreParserStatement,
                        >(
                            Self::expression_scope(this),
                            Scanner::location(Self::scanner(this)),
                            MessageTemplate::RestDefaultInitializer,
                        );
                    }
                    if matches!(Self::peek(this), TokenValue::Comma) {
                        <ExpressionScope<ParserTypesPreParser>>::record_declaration_error::<
                            PreParserFuncNameInferrer,
                            PreParserFactory,
                            PreParserFormalParameters,
                            PreParserStatement,
                        >(
                            Self::expression_scope(this),
                            Scanner::peek_location(Self::scanner(this)),
                            MessageTemplate::ParamAfterRest,
                        );
                    }
                }
                variable_index = <ExpressionScope<ParserTypesPreParser>>::set_initializers(
                    Self::expression_scope(this),
                    variable_index,
                    Self::peek_position(this),
                );
            } else {
                <AccumulationScope<ParserTypesPreParser>>::validate_expression::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    PreParserFormalParameters,
                    PreParserStatement,
                >(&raw mut accumulation_scope);
            }
            if is_spread {
                *has_spread = true;
                argument = PreParserFactory::new_spread(Self::factory(this), &raw const argument, start_pos, expr_pos);
            }
            PreParserExpressionList::add(args, &raw const argument);
            if !Self::check(this, TokenValue::Comma) {
                break;
            }
        }
        // receiver
        if (*args).length().wrapping_add(1) > Code::MAX_ARGUMENTS {
            Self::report_message(this, MessageTemplate::TooManyArguments);
            return;
        }
        let location = *Scanner::location((*this).scanner);
        if !Self::check(this, TokenValue::RightParen) {
            Self::report_message_at_pre_parser(
                Self::impl_(this) as *mut Self,
                location,
                MessageTemplate::UnterminatedArgList,
            );
        }
    }

    pub unsafe fn parse_conditional_chain_assignment_expression_cover_grammar(
        this: *mut Self,
        else_found: *mut bool,
    ) -> PreParserExpression {
        // AssignmentExpression ::
        //   ArrowFunction
        //   YieldExpression
        //   LeftHandSideExpression AssignmentOperator AssignmentExpression
        let lhs_beg_pos = Self::peek_position(this);
        if matches!(Self::peek(this), TokenValue::Yield) && Self::is_generator(this) {
            *else_found = true;
            return Self::parse_yield_expression(this);
        }
        let lhs_variable_index =
            <ExpressionScope<ParserTypesPreParser>>::variable_list_length(Self::expression_scope(this));
        let expression = Self::parse_logical_expression::<PreParserExpression>(this);
        let op = Self::peek(this);
        if !Token::is_arrow_or_assignment_op(op) {
            *else_found = !matches!(op, TokenValue::Conditional);
            return expression;
        }
        *else_found = true;
        Self::parse_assignment_expression_cover_grammar_continuation(this, lhs_beg_pos, lhs_variable_index, expression)
    }

    pub unsafe fn parse_assignment_expression_cover_grammar(this: *mut Self) -> PreParserExpression {
        // AssignmentExpression ::
        //   ConditionalExpression
        //   ArrowFunction
        //   YieldExpression
        //   LeftHandSideExpression AssignmentOperator AssignmentExpression
        let lhs_beg_pos = Self::peek_position(this);
        if matches!(Self::peek(this), TokenValue::Yield) && Self::is_generator(this) {
            return Self::parse_yield_expression(this);
        }
        let lhs_variable_index =
            <ExpressionScope<ParserTypesPreParser>>::variable_list_length(Self::expression_scope(this));
        let expression = Self::parse_conditional_expression::<PreParserExpression>(this);
        let op = Self::peek(this);
        if !Token::is_arrow_or_assignment_op(op) {
            return expression;
        }
        Self::parse_assignment_expression_cover_grammar_continuation(this, lhs_beg_pos, lhs_variable_index, expression)
    }

    pub unsafe fn parse_assignment_expression_cover_grammar_continuation(
        this: *mut Self,
        lhs_beg_pos: i32,
        lhs_variable_index: i32,
        mut expression: PreParserExpression,
    ) -> PreParserExpression {
        // AssignmentExpression ::
        //   ConditionalExpression
        //   ArrowFunction
        //   YieldExpression
        //   LeftHandSideExpression AssignmentOperator AssignmentExpression
        let op = Self::peek(this);
        // Arrow functions.
        if matches!(op, TokenValue::Arrow) {
            if !PreParser::is_identifier(expression)
                && !(*PreParserExpression::arrow(&raw mut expression)).is_parenthesized()
            {
                Self::report_message_at_pre_parser(
                    Self::impl_(this) as *mut Self,
                    ScannerLocation::with_b(
                        if (*PreParserExpression::arrow(&raw mut expression)).position() == NO_SOURCE_POSITION {
                            lhs_beg_pos
                        } else {
                            (*PreParserExpression::arrow(&raw mut expression)).position()
                        },
                        Self::position(this),
                    ),
                    MessageTemplate::MalformedArrowFunParamList,
                );
                return PreParser::failure_expression();
            }
            let scope = (*this).next_arrow_function_info.scope;
            let function_literal_id = (*this).next_arrow_function_info.function_literal_id;
            Scope::set_start_position(scope as *mut Scope, lhs_beg_pos);
            let mut parameters = PreParserFormalParameters::new(scope);
            PreParserFormalParameters::set_strict_parameter_error(
                &raw mut parameters,
                (*this).next_arrow_function_info.strict_parameter_error_location,
                (*this).next_arrow_function_info.strict_parameter_error_message,
            );
            parameters.is_simple = DeclarationScope::has_simple_parameters(scope);
            let could_be_immediately_invoked = (*this).next_arrow_function_info.could_be_immediately_invoked;
            NextArrowFunctionInfo::<PreParser>::reset(&raw mut (*this).next_arrow_function_info);
            // function_literal_id was reserved for the arrow function, but not actaully
            // allocated. This comparison allocates a function literal id for the arrow
            // function, and checks whether it's still the function id we wanted. If
            // not, we'll reindex the arrow function formal parameters to shift them all
            // 1 down to make space for the arrow function.
            if function_literal_id != Self::get_next_info_id(this) {
                rt::scoped!(AllowReindexScope, dummy_scope = AllowReindexScope::new(std::ptr::null_mut::<i32>()));
            }
            expression = Self::parse_arrow_function_literal(
                this,
                &raw const parameters,
                function_literal_id,
                could_be_immediately_invoked,
            );
            return expression;
        }
        if Self::is_assignable_identifier::<PreParserExpression, PreParserIdentifier>(
            Self::impl_(this) as *mut Self,
            expression,
        ) {
            if (*PreParserExpression::arrow(&raw mut expression)).is_parenthesized() {
                <ExpressionScope<ParserTypesPreParser>>::record_declaration_error::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    PreParserFormalParameters,
                    PreParserStatement,
                >(
                    Self::expression_scope(this),
                    &ScannerLocation::with_b(lhs_beg_pos, Self::end_position(this)),
                    MessageTemplate::InvalidDestructuringTarget,
                );
            }
            <ExpressionScope<ParserTypesPreParser>>::mark_identifier_as_assigned(Self::expression_scope(this));
        } else if (*PreParserExpression::arrow(&raw mut expression)).is_property() {
            <ExpressionScope<ParserTypesPreParser>>::record_declaration_error::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(
                Self::expression_scope(this),
                &ScannerLocation::with_b(lhs_beg_pos, Self::end_position(this)),
                MessageTemplate::InvalidPropertyBindingPattern,
            );
            <ExpressionScope<ParserTypesPreParser>>::validate_as_expression::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(Self::expression_scope(this));
            <ExpressionScope<ParserTypesPreParser>>::discard_variables_since::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(Self::expression_scope(this), lhs_variable_index);
        } else if (*PreParserExpression::arrow(&raw mut expression)).is_pattern() && matches!(op, TokenValue::Assign) {
            // Destructuring assignmment.
            if (*PreParserExpression::arrow(&raw mut expression)).is_parenthesized() {
                let loc = ScannerLocation::with_b(lhs_beg_pos, Self::end_position(this));
                if <ExpressionScope<ParserTypesPreParser>>::is_certainly_declaration(Self::expression_scope(this)) {
                    Self::report_message_at_pre_parser(
                        Self::impl_(this) as *mut Self,
                        loc,
                        MessageTemplate::InvalidDestructuringTarget,
                    );
                } else {
                    // Syntax Error if LHS is neither object literal nor an array literal
                    // (Parenthesized literals are
                    // CoverParenthesizedExpressionAndArrowParameterList).
                    // https://tc39.es/ecma262/#sec-assignment-operators-static-semantics-early-errors
                    Self::report_message_at_pre_parser(
                        Self::impl_(this) as *mut Self,
                        loc,
                        MessageTemplate::InvalidLhsInAssignment,
                    );
                }
            }
            <ExpressionScope<ParserTypesPreParser>>::validate_as_pattern::<PreParserExpression>(
                Self::expression_scope(this),
                expression,
                lhs_beg_pos,
                Self::end_position(this),
                lhs_variable_index,
            );
        } else {
            <ExpressionScope<ParserTypesPreParser>>::validate_as_expression::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(Self::expression_scope(this));
            // For web compatibility reasons, throw early errors only for logical
            // assignment, not for regular assignment.
            let early_error = Token::is_logical_assignment_op(op);
            expression = Self::rewrite_invalid_reference_expression(
                this,
                expression,
                lhs_beg_pos,
                Self::end_position(this),
                MessageTemplate::InvalidLhsInAssignment,
                early_error,
            );
        }
        Self::consume(this, op);
        let op_position = Self::position(this);
        let mut right = Self::parse_assignment_expression::<PreParserExpression>(this);
        // Anonymous function name inference applies to =, ||=, &&=, and ??=.
        if matches!(op, TokenValue::Assign) || Token::is_logical_assignment_op(op) {
            // Check if the right hand side is a call to avoid inferring a
            // name if we're dealing with "a = function(){...}();"-like
            // expression.
            if (*PreParserExpression::arrow(&raw mut right)).is_call()
                || (*PreParserExpression::arrow(&raw mut right)).is_call_new()
            {}
        }
        if matches!(op, TokenValue::Assign) {
            // We try to estimate the set of properties set by constructors. We define a
            // new property whenever there is an assignment to a property of 'this'. We
            // should probably only add properties if we haven't seen them before.
            // Otherwise we'll probably overestimate the number of properties.
            if PreParser::is_this_property(expression) {
                <ParserBaseFunctionState<PreParser>>::add_property((*this).function_state);
            }
        } else {
            if Token::is_logical_assignment_op(op) {
                PreParser::count_usage(Self::impl_(this), UseCounterFeature::LogicalAssignment);
            }
            // Only initializers (i.e. no compound assignments) are allowed in patterns.
            <ExpressionScope<ParserTypesPreParser>>::record_pattern_error::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(
                Self::expression_scope(this),
                &ScannerLocation::with_b(lhs_beg_pos, Self::end_position(this)),
                MessageTemplate::InvalidDestructuringTarget,
            );
        }
        PreParserFactory::new_assignment(Self::factory(this), op, &raw const expression, &raw const right, op_position)
    }

    #[inline(never)]
    pub unsafe fn parse_yield_expression(this: *mut Self) -> PreParserExpression {
        // YieldExpression ::
        //   'yield' ([no line terminator] '*'? AssignmentExpression)?
        let pos = Self::peek_position(this);
        <ExpressionScope<ParserTypesPreParser>>::record_parameter_initializer_error::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            PreParserFormalParameters,
            PreParserStatement,
        >(
            Self::expression_scope(this), Scanner::peek_location(Self::scanner(this)), MessageTemplate::YieldInParameter
        );
        Self::consume(this, TokenValue::Yield);
        if Scanner::literal_contains_escapes(Self::scanner(this)) {
            Self::report_unexpected_token(Self::impl_(this) as *mut Self, TokenValue::EscapedKeyword);
        }
        Self::check_stack_overflow(this);
        // The following initialization is necessary.
        let mut expression = PreParser::null_expression();
        let mut delegating = false; // yield*
        if !Scanner::has_line_terminator_before_next(Self::scanner(this)) {
            if Self::check(this, TokenValue::Mul) {
                delegating = true;
            }
            let on = Self::peek(this);
            'switch: {
                if matches!(
                    on,
                    TokenValue::Eos
                        | TokenValue::Semicolon
                        | TokenValue::RightBrace
                        | TokenValue::RightBracket
                        | TokenValue::RightParen
                        | TokenValue::Colon
                        | TokenValue::Comma
                        | TokenValue::In
                ) {
                    // The above set of tokens is the complete set of tokens that can appear
                    // after an AssignmentExpression, and none of them can start an
                    // AssignmentExpression.  This allows us to avoid looking for an RHS for
                    // a regular yield, given only one look-ahead token.
                    if !delegating {
                        break 'switch;
                    }
                }
                expression = Self::parse_assignment_expression::<PreParserExpression>(this);
            }
        }
        if delegating {
            let yieldstar = PreParserFactory::new_yield_star(Self::factory(this), &raw const expression, pos);
            <ParserBaseFunctionState<PreParser>>::add_suspend((*this).function_state);
            if is_async_generator_function(<ParserBaseFunctionState<PreParser>>::kind((*this).function_state)) {
                // return, iterator_close and delegated_iterator_output suspend ids.
                <ParserBaseFunctionState<PreParser>>::add_suspend((*this).function_state);
                <ParserBaseFunctionState<PreParser>>::add_suspend((*this).function_state);
                <ParserBaseFunctionState<PreParser>>::add_suspend((*this).function_state);
            }
            return yieldstar;
        }
        // Hackily disambiguate o from o.next and o [Symbol.iterator]().
        // TODO(verwaest): Come up with a better solution.
        let yield_ = PreParserFactory::new_yield(
            Self::factory(this),
            &raw const expression,
            pos,
            OnAbruptResume::OnExceptionThrow,
        );
        <ParserBaseFunctionState<PreParser>>::add_suspend((*this).function_state);
        yield_
    }

    #[inline(never)]
    pub unsafe fn parse_coalesce_expression(
        this: *mut Self,
        mut expression: PreParserExpression,
    ) -> PreParserExpression {
        // CoalesceExpression ::
        //   CoalesceExpressionHead ?? BitwiseORExpression
        //
        //   CoalesceExpressionHead ::
        //     CoalesceExpression
        //     BitwiseORExpression

        // We create a binary operation for the first nullish, otherwise collapse
        // into an nary expresion.
        let mut first_nullish = true;
        while matches!(Self::peek(this), TokenValue::Nullish) {
            let right_range = rt::room!(PreParserSourceRange);
            Self::consume(this, TokenValue::Nullish);
            let pos = Self::peek_position(this);
            // Parse BitwiseOR or higher.
            let y = Self::parse_binary_expression(this, 6);
            if first_nullish {
                PreParser::count_usage(Self::impl_(this), UseCounterFeature::NullishCoalescing);
                expression = PreParserFactory::new_binary_operation(
                    Self::factory(this),
                    TokenValue::Nullish,
                    &raw const expression,
                    &raw const y,
                    pos,
                );
                first_nullish = false;
            } else {
                PreParser::collapse_nary_expression(
                    Self::impl_(this),
                    &raw mut expression,
                    y,
                    TokenValue::Nullish,
                    pos,
                    right_range,
                );
            }
        }
        expression
    }

    #[inline(never)]
    pub unsafe fn parse_conditional_chain_expression(
        this: *mut Self,
        mut condition: PreParserExpression,
        mut condition_pos: i32,
    ) -> PreParserExpression {
        // ConditionalChainExpression ::
        // ConditionalExpression_1 ? AssignmentExpression_1 :
        // ConditionalExpression_2 ? AssignmentExpression_2 :
        // ConditionalExpression_3 ? AssignmentExpression_3 :
        // ...
        // ConditionalExpression_n ? AssignmentExpression_n

        let mut expr = PreParser::null_expression();
        let mut else_expression = PreParser::null_expression();
        let mut else_found = false;
        let mut else_ranges_beg_pos = IntVector::new(Self::zone(Self::impl_(this) as *const Self));
        loop {
            {
                let then_range = rt::room!(PreParserSourceRange);
                let then_expression: PreParserExpression = {
                    Self::consume(this, TokenValue::Conditional);
                    // In parsing the first assignment expression in conditional
                    // expressions we always accept the 'in' keyword; see ECMA-262,
                    // section 11.12, page 58.
                    let _scope = rt::scoped(<AcceptINScope<
                        PreParser,
                        PreParserFuncNameInferrer,
                        PreParserFactory,
                        ParserTypesPreParser,
                    >>::new(this, true));
                    Self::parse_assignment_expression::<PreParserExpression>(this)
                };
                IntVector::emplace_back_i32(
                    &raw mut else_ranges_beg_pos,
                    &raw const (*Scanner::peek_location(Self::scanner(this))).beg_pos,
                );
                let condition_or_else_pos = Self::peek_position(this);
                let condition_or_else_range: PreParserSourceRange = rt::zeroed!(PreParserSourceRange);
                Self::expect(this, TokenValue::Colon);
                let condition_or_else_expression = Self::parse_conditional_chain_assignment_expression::<
                    PreParserExpression,
                >(this, &raw mut else_found);
                if else_found {
                    else_expression = condition_or_else_expression;
                    if PreParser::is_null_pre_parser_expression(expr) {
                        // When we have a single conditional expression, we don't create a
                        // conditional chain expression. Instead, we just return a conditional
                        // expression.
                        expr = PreParserFactory::new_conditional(
                            Self::factory(this),
                            &raw const condition,
                            &raw const then_expression,
                            &raw const else_expression,
                            condition_pos,
                        );
                        return expr;
                    }
                }
                if PreParser::is_null_pre_parser_expression(expr) {
                    // For the first conditional expression, we create a conditional chain.
                    expr = PreParserFactory::new_conditional_chain(Self::factory(this), 1, condition_pos);
                }
                if !else_found {
                    condition = condition_or_else_expression;
                    condition_pos = condition_or_else_pos;
                }
            }
            if else_found {
                break;
            }
        }
        Scanner::location(Self::scanner(this));
        for else_range_beg_pos in rt::each(
            IntVector::begin_mut(&raw mut else_ranges_beg_pos),
            IntVector::end_mut(&raw mut else_ranges_beg_pos),
        ) {}
        expr
    }

    pub unsafe fn parse_binary_continuation(
        this: *mut Self,
        mut x: PreParserExpression,
        prec: i32,
        mut prec1: i32,
    ) -> PreParserExpression {
        loop {
            // prec1 >= 4
            while Token::precedence(Self::peek(this), (*this).accept_in) == prec1 {
                let right_range = rt::room!(PreParserSourceRange);
                let pos = Self::peek_position(this);
                let mut op = TokenValue::TemplateSpan;
                op = Self::next(this);
                let is_right_associative = matches!(op, TokenValue::Exp);
                let next_prec: i32 = if is_right_associative { prec1 } else { prec1.wrapping_add(1) };
                let y = Self::parse_binary_expression(this, next_prec);
                // For now we distinguish between comparisons and other binary
                // operations.  (We could combine the two and get rid of this
                // code and AST node eventually.)
                if Token::is_compare_op(op) {
                    // We have a comparison.
                    let mut cmp = op;
                    match op {
                        TokenValue::NotEq => {
                            cmp = TokenValue::Eq;
                        }
                        TokenValue::NotEqStrict => {
                            cmp = TokenValue::EqStrict;
                        }
                        _ => {}
                    }
                    x = PreParserFactory::new_compare_operation(
                        Self::factory(this),
                        cmp,
                        &raw const x,
                        &raw const y,
                        pos,
                    );
                    if cmp != op {
                        // The comparison was negated - add a Not.
                        x = PreParserFactory::new_unary_operation(
                            Self::factory(this),
                            TokenValue::Not,
                            &raw const x,
                            pos,
                        );
                    }
                } else if !PreParser::shortcut_literal_binary_expression(
                    Self::impl_(this),
                    &raw mut x,
                    &raw const y,
                    op,
                    pos,
                ) && !PreParser::collapse_nary_expression(
                    Self::impl_(this),
                    &raw mut x,
                    y,
                    op,
                    pos,
                    right_range,
                ) {
                    // We have a "normal" binary operation.
                    x = PreParserFactory::new_binary_operation(
                        Self::factory(this),
                        op,
                        &raw const x,
                        &raw const y,
                        pos,
                    );
                }
            }
            prec1 = prec1.wrapping_sub(1);
            if prec1 < prec {
                break;
            }
        }
        x
    }

    #[inline(always)]
    pub unsafe fn parse_binary_expression(this: *mut Self, prec: i32) -> PreParserExpression {
        // "#foo in ShiftExpression" needs to be parsed separately, since private
        // identifiers are not valid PrimaryExpressions.
        if matches!(Self::peek(this), TokenValue::PrivateName) {
            let x = Self::parse_property_or_private_property_name(this, false);
            let prec1 = Token::precedence(Self::peek(this), (*this).accept_in);
            if !matches!(Self::peek(this), TokenValue::In) || prec1 < prec {
                Self::report_unexpected_token(this, TokenValue::PrivateName);
                return PreParser::failure_expression();
            }
            return Self::parse_binary_continuation(this, x, prec, prec1);
        }
        let x = Self::parse_unary_expression::<PreParserExpression>(this);
        let prec1 = Token::precedence(Self::peek(this), (*this).accept_in);
        if prec1 >= prec {
            return Self::parse_binary_continuation(this, x, prec, prec1);
        }
        x
    }

    #[inline(never)]
    pub unsafe fn parse_unary_or_prefix_expression(this: *mut Self) -> PreParserExpression {
        let op = Self::next(this);
        let pos = Self::position(this);
        // Assume "! function ..." indicates the function is likely to be called.
        if matches!(op, TokenValue::Not) && matches!(Self::peek(this), TokenValue::Function) {
            <ParserBaseFunctionState<PreParser>>::set_next_function_is_likely_called((*this).function_state);
        }
        Self::check_stack_overflow(this);
        let expression_position = Self::peek_position(this);
        let mut expression = Self::parse_unary_expression::<PreParserExpression>(this);
        if Token::is_unary_op(op) {
            if matches!(op, TokenValue::Delete) {
                if PreParser::is_identifier(expression) && is_strict(Self::language_mode(this)) {
                    // "delete identifier" is a syntax error in strict mode.
                    Self::report_message(this, MessageTemplate::StrictDelete);
                    return PreParser::failure_expression();
                }
                if PreParser::is_private_reference(Self::impl_(this), expression) {
                    Self::report_message(this, MessageTemplate::DeletePrivateField);
                    return PreParser::failure_expression();
                }
            }
            if matches!(Self::peek(this), TokenValue::Exp) {
                Self::report_message_at_pre_parser(
                    Self::impl_(this) as *mut Self,
                    ScannerLocation::with_b(pos, Self::peek_end_position(this)),
                    MessageTemplate::UnexpectedTokenUnaryExponentiation,
                );
                return PreParser::failure_expression();
            }
            // Allow the parser's implementation to rewrite the expression.
            return PreParser::build_unary_expression(Self::impl_(this), &raw const expression, op, pos);
        }
        if Self::is_valid_reference_expression(this, expression) {
            if PreParser::is_identifier(expression) {
                <ExpressionScope<ParserTypesPreParser>>::mark_identifier_as_assigned(Self::expression_scope(this));
            }
        } else {
            <ExpressionScope<ParserTypesPreParser>>::validate_as_expression::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(Self::expression_scope(this));
            let early_error = false;
            expression = Self::rewrite_invalid_reference_expression(
                this,
                expression,
                expression_position,
                Self::end_position(this),
                MessageTemplate::InvalidLhsInPrefixOp,
                early_error,
            );
        }
        // prefix
        PreParserFactory::new_count_operation(
            Self::factory(this),
            op,
            true,
            &raw const expression,
            Self::position(this),
        )
    }

    #[inline(never)]
    pub unsafe fn parse_await_expression(this: *mut Self) -> PreParserExpression {
        if is_module(<ParserBaseFunctionState<PreParser>>::kind((*this).function_state)) {
            PreParser::count_usage(Self::impl_(this), UseCounterFeature::TopLevelAwait);
        }
        <ExpressionScope<ParserTypesPreParser>>::record_parameter_initializer_error::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            PreParserFormalParameters,
            PreParserStatement,
        >(
            Self::expression_scope(this),
            Scanner::peek_location(Self::scanner(this)),
            MessageTemplate::AwaitExpressionFormalParameter,
        );
        let await_pos = Self::peek_position(this);
        Self::consume(this, TokenValue::Await);
        if Scanner::literal_contains_escapes(Self::scanner(this)) {
            Self::report_unexpected_token(Self::impl_(this) as *mut Self, TokenValue::EscapedKeyword);
        }
        Self::check_stack_overflow(this);
        let value = Self::parse_unary_expression::<PreParserExpression>(this);
        // 'await' is a unary operator according to the spec, even though it's treated
        // specially in the parser.
        if matches!(Self::peek(this), TokenValue::Exp) {
            Self::report_message_at_pre_parser(
                Self::impl_(this) as *mut Self,
                ScannerLocation::with_b(await_pos, Self::peek_end_position(this)),
                MessageTemplate::UnexpectedTokenUnaryExponentiation,
            );
            return PreParser::failure_expression();
        }
        let expr = PreParserFactory::new_await(Self::factory(this), &raw const value, await_pos);
        <ParserBaseFunctionState<PreParser>>::add_suspend((*this).function_state);
        expr
    }

    #[inline(never)]
    pub unsafe fn parse_postfix_continuation(
        this: *mut Self,
        mut expression: PreParserExpression,
        lhs_beg_pos: i32,
    ) -> PreParserExpression {
        if !Self::is_valid_reference_expression(this, expression) {
            <ExpressionScope<ParserTypesPreParser>>::validate_as_expression::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(Self::expression_scope(this));
            let early_error = false;
            expression = Self::rewrite_invalid_reference_expression(
                this,
                expression,
                lhs_beg_pos,
                Self::end_position(this),
                MessageTemplate::InvalidLhsInPostfixOp,
                early_error,
            );
        }
        if PreParser::is_identifier(expression) {
            <ExpressionScope<ParserTypesPreParser>>::mark_identifier_as_assigned(Self::expression_scope(this));
        }
        let next = Self::next(this);
        // postfix
        PreParserFactory::new_count_operation(
            Self::factory(this),
            next,
            false,
            &raw const expression,
            Self::position(this),
        )
    }

    pub unsafe fn parse_left_hand_side_continuation(
        this: *mut Self,
        mut result: PreParserExpression,
    ) -> PreParserExpression {
        if matches!(Self::peek(this), TokenValue::LeftParen)
            && PreParser::is_identifier(result)
            && matches!(Scanner::current_token(Self::scanner(this)), TokenValue::Async)
            && !Scanner::has_line_terminator_before_next(Self::scanner(this))
        {
            let mut pos = Self::position(this);
            let mut args = PreParserExpressionList::new(Self::pointer_buffer(this));
            let mut has_spread = false;
            {
                rt::object!(
                    ArrowHeadParsingScope<ParserTypesPreParser>,
                    maybe_arrow = <ArrowHeadParsingScope<ParserTypesPreParser>>::construct::<
                        PreParserFuncNameInferrer,
                        PreParserFactory,
                        PreParserFormalParameters,
                        PreParserStatement,
                    >(
                        Self::impl_(this), FunctionKind::AsyncArrowFunction, Self::peek_next_info_id(this)
                    )
                );
                rt::scoped!(ScopeSnapshot, scope_snapshot = ScopeSnapshot::new(Self::scope(this)));
                Self::parse_arguments(this, &raw mut args, &raw mut has_spread, ParsingArrowHeadFlag::MaybeArrowHead);
                if matches!(Self::peek(this), TokenValue::Arrow) {
                    (*this).next_arrow_function_info.scope =
                        <ArrowHeadParsingScope<ParserTypesPreParser>>::validate_and_create_scope(maybe_arrow);
                    (*this).next_arrow_function_info.function_literal_id =
                        <ArrowHeadParsingScope<ParserTypesPreParser>>::function_literal_id(maybe_arrow);
                    ScopeSnapshot::reparent(&raw mut scope_snapshot, (*this).next_arrow_function_info.scope);
                } else {
                    result =
                        PreParserFactory::new_call(Self::factory(this), result, &raw const args, pos, has_spread, 0);
                    <ArrowHeadParsingScope<ParserTypesPreParser>>::validate_expression::<
                        PreParserFuncNameInferrer,
                        PreParserFactory,
                        PreParserFormalParameters,
                        PreParserStatement,
                    >(maybe_arrow);
                }
            }
            if matches!(Self::peek(this), TokenValue::Arrow) {
                <ExpressionScope<ParserTypesPreParser>>::remove_async_keyword::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    PreParserFormalParameters,
                    PreParserStatement,
                >(Self::expression_scope(this));
                // async () => ...
                if args.length() == 0 {
                    return PreParserFactory::new_empty_parentheses(Self::factory(this), pos);
                }
                // async ( Arguments ) => ...
                result = PreParser::expression_list_to_expression(Self::impl_(this), &raw const args);
                PreParserExpression::mark_parenthesized(PreParserExpression::arrow(&raw mut result));
                return result;
            }
            if !Token::is_property_or_call(Self::peek(this)) {
                return result;
            }
        }
        let mut optional_chaining = false;
        let mut is_optional = false;
        let mut optional_link_begin: i32 = 0;
        loop {
            'next: {
                match Self::peek(this) {
                    TokenValue::QuestionPeriod => {
                        if is_optional {
                            Self::report_unexpected_token(this, Self::peek(this));
                            return PreParser::failure_expression();
                        }
                        // Include the ?. in the source range position.
                        optional_link_begin = (*Scanner::peek_location(Self::scanner(this))).beg_pos;
                        Self::consume(this, TokenValue::QuestionPeriod);
                        is_optional = true;
                        optional_chaining = true;
                        if Token::is_property_or_call(Self::peek(this)) {
                            break 'next;
                        }
                        let mut pos = Self::position(this);
                        let key = Self::parse_property_or_private_property_name(this, true);
                        result = PreParserFactory::new_property(Self::factory(this), &raw const result, key, pos);
                    }
                    // Property
                    TokenValue::LeftBracket => {
                        Self::consume(this, TokenValue::LeftBracket);
                        let mut pos = Self::position(this);
                        let index = Self::parse_expression::<PreParserExpression>(this);
                        result = PreParserFactory::new_property(Self::factory(this), &raw const result, index, pos);
                        Self::expect(this, TokenValue::RightBracket);
                    }
                    // Property
                    TokenValue::Period => {
                        if is_optional {
                            Self::report_unexpected_token(this, Self::next(this));
                            return PreParser::failure_expression();
                        }
                        Self::consume(this, TokenValue::Period);
                        let mut pos = Self::position(this);
                        let key = Self::parse_property_or_private_property_name(this, true);
                        result = PreParserFactory::new_property(Self::factory(this), &raw const result, key, pos);
                    }
                    // Call
                    TokenValue::LeftParen => {
                        let pos: i32;
                        if Token::is_callable(Scanner::current_token(Self::scanner(this))) {
                            // For call of an identifier we want to report position of
                            // the identifier as position of the call in the stack trace.
                            pos = Self::position(this);
                        } else {
                            // For other kinds of calls we record position of the parenthesis as
                            // position of the call. Note that this is extremely important for
                            // expressions of the form function(){...}() for which call position
                            // should not point to the closing brace otherwise it will intersect
                            // with positions recorded for function literal and confuse debugger.
                            pos = Self::peek_position(this);
                            // Also the trailing parenthesis are a hint that the function will
                            // be called immediately. If we happen to have parsed a preceding
                            // function literal eagerly, we can also compile it eagerly.
                            (*PreParserExpression::arrow(&raw mut result)).is_function_literal();
                        }
                        let mut has_spread = false;
                        let mut args = PreParserExpressionList::new(Self::pointer_buffer(this));
                        Self::parse_arguments(
                            this,
                            &raw mut args,
                            &raw mut has_spread,
                            ParsingArrowHeadFlag::CertainlyNotArrowHead,
                        );
                        // Keep track of eval() calls since they disable all local variable
                        // optimizations.
                        // The calls that need special treatment are the
                        // direct eval calls. These calls are all of the form eval(...), with
                        // no explicit receiver.
                        // These calls are marked as potentially direct eval calls. Whether
                        // they are actually direct calls to eval is determined at run time.
                        let mut eval_scope_info_index: i32 = 0;
                        if Self::check_possible_eval_call::<PreParserExpression, PreParserIdentifier>(
                            this,
                            result,
                            is_optional,
                            Self::scope(this),
                        ) {
                            eval_scope_info_index = Self::get_next_info_id(this);
                            if !BitField::<u32, 11, 20, u32>::is_valid::<{ BitField::<u32, 11, 20, u32>::MAX }>(
                                eval_scope_info_index.wrapping_add((*this).max_drift) as u32,
                            ) {
                                Self::report_message(this, MessageTemplate::TooManyEvals);
                                return PreParser::failure_expression();
                            }
                        }
                        result = PreParserFactory::new_call(
                            Self::factory(this),
                            result,
                            &raw const args,
                            pos,
                            has_spread,
                            eval_scope_info_index,
                        );
                    }
                    _ => {
                        // Template literals in/after an Optional Chain not supported:
                        if optional_chaining {
                            Self::report_message_at_pre_parser(
                                Self::impl_(this) as *mut Self,
                                *Scanner::peek_location(Self::scanner(this)),
                                MessageTemplate::OptionalChainingNoTemplate,
                            );
                            return PreParser::failure_expression();
                        }
                        // Tagged Template
                        result = Self::parse_template_literal(this, result, Self::position(this), true);
                    }
                }
                if is_optional {
                    is_optional = false;
                }
            }
            if !Token::is_property_or_call(Self::peek(this)) {
                break;
            }
        }
        if optional_chaining {
            return PreParserFactory::new_optional_chain(Self::factory(this), result);
        }
        result
    }

    pub unsafe fn parse_member_with_present_new_prefixes_expression(this: *mut Self) -> PreParserExpression {
        // NewExpression ::
        //   ('new')+ MemberExpression
        //
        // new_target ::
        //   'new' '.' 'target'
        //
        // ImportMeta :
        //    import . meta

        // The grammar for new expressions is pretty warped. We can have several 'new'
        // keywords following each other, and then a MemberExpression. When we see '('
        // after the MemberExpression, it's associated with the rightmost unassociated
        // 'new' to create a NewExpression with arguments. However, a NewExpression
        // can also occur without arguments.

        // Examples of new expression:
        // new foo.bar().baz means (new (foo.bar)()).baz
        // new foo()() means (new foo())()
        // new new foo()() means (new (new foo())())
        // new new foo means new (new foo)
        // new new foo() means new (new foo())
        // new new foo().bar().baz means (new (new foo()).bar()).baz
        // new super.x means new (super.x)
        // new import.meta.foo means (new (import.meta.foo)())
        Self::consume(this, TokenValue::New);
        let new_pos = Self::position(this);
        Self::check_stack_overflow(this);
        let mut result: PreParserExpression;
        if matches!(Self::peek(this), TokenValue::Import) {
            result = Self::parse_import_expressions(this);
            if (*PreParserExpression::arrow(&raw mut result)).is_import_call_expression() {
                // new import() and new import.source() are never allowed.
                // new import().prop and new import.source().prop are not allowed as well.
                Self::report_message_at_pre_parser(
                    Self::impl_(this) as *mut Self,
                    *Scanner::location(Self::scanner(this)),
                    MessageTemplate::ImportCallNotNewExpression,
                );
                return PreParser::failure_expression();
            }
            // import.meta is a valid MemberExpression.
            result = Self::parse_member_expression_continuation::<PreParserExpression>(this, result);
        } else if matches!(Self::peek(this), TokenValue::Period) {
            result = Self::parse_new_target_expression(this);
            return Self::parse_member_expression_continuation::<PreParserExpression>(this, result);
        } else {
            result = Self::parse_member_expression::<PreParserExpression>(this);
            if (*PreParserExpression::arrow(&raw mut result)).is_super_call_reference() {
                // new super() is never allowed
                Self::report_message_at_pre_parser(
                    Self::impl_(this) as *mut Self,
                    *Scanner::location(Self::scanner(this)),
                    MessageTemplate::UnexpectedSuper,
                );
                return PreParser::failure_expression();
            }
        }
        if matches!(Self::peek(this), TokenValue::LeftParen) {
            // NewExpression with arguments.
            let mut args = PreParserExpressionList::new(Self::pointer_buffer(this));
            let mut has_spread = false;
            Self::parse_arguments(
                this,
                &raw mut args,
                &raw mut has_spread,
                ParsingArrowHeadFlag::CertainlyNotArrowHead,
            );
            result = PreParserFactory::new_call_new(
                Self::factory(this),
                &raw const result,
                &raw const args,
                new_pos,
                has_spread,
            );
            // The expression can still continue with . or [ after the arguments.
            return Self::parse_member_expression_continuation::<PreParserExpression>(this, result);
        }
        if matches!(Self::peek(this), TokenValue::QuestionPeriod) {
            Self::report_message_at_pre_parser(
                Self::impl_(this) as *mut Self,
                *Scanner::peek_location(Self::scanner(this)),
                MessageTemplate::OptionalChainingNoNew,
            );
            return PreParser::failure_expression();
        }
        // NewExpression without arguments.
        let mut args = PreParserExpressionList::new(Self::pointer_buffer(this));
        PreParserFactory::new_call_new(Self::factory(this), &raw const result, &raw const args, new_pos, false)
    }

    pub unsafe fn parse_function_expression(this: *mut Self) -> PreParserExpression {
        Self::consume(this, TokenValue::Function);
        let function_token_position = Self::position(this);
        let function_kind: FunctionKind = if Self::check(this, TokenValue::Mul) {
            FunctionKind::GeneratorFunction
        } else {
            FunctionKind::NormalFunction
        };
        let mut name = PreParser::null_identifier();
        let is_strict_reserved_name = Token::is_strict_reserved_word(Self::peek(this));
        let mut function_name_location = ScannerLocation::invalid();
        let mut function_syntax_kind = FunctionSyntaxKind::AnonymousExpression;
        if PreParser::parsing_dynamic_function_declaration(Self::impl_(this)) {
            // We don't want dynamic functions to actually declare their name
            // "anonymous". We just want that name in the toString().
            Self::consume(this, TokenValue::Identifier);
        } else if Self::peek_any_identifier(this) {
            name = Self::parse_identifier_with_function_kind::<PreParserIdentifier>(this, function_kind);
            function_name_location = *Scanner::location(Self::scanner(this));
            function_syntax_kind = FunctionSyntaxKind::NamedExpression;
        }
        let result = PreParser::parse_function_literal(
            Self::impl_(this),
            name,
            function_name_location,
            if is_strict_reserved_name {
                FunctionNameValidity::FunctionNameIsStrictReserved
            } else {
                FunctionNameValidity::FunctionNameValidityUnknown
            },
            function_kind,
            function_token_position,
            function_syntax_kind,
            Self::language_mode(this),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
        );
        // TODO(verwaest): FailureFunctionLiteral?
        if PreParser::is_null_pre_parser_expression(result) {
            return PreParser::failure_expression();
        }
        result
    }

    pub unsafe fn parse_import_expressions(this: *mut Self) -> PreParserExpression {
        // import_call[Yield, Await] :
        //   import ( AssignmentExpression[+In, ?Yield, ?Await] )
        //   import . source ( AssignmentExpression[+In, ?Yield, ?Await] )
        //   import . defer ( AssignmentExpression[+In, ?Yield, ?Await] )
        //
        // ImportMeta : import . meta

        Self::consume(this, TokenValue::Import);
        let pos = Self::position(this);
        let mut phase = ModuleImportPhase::Evaluation;
        // Distinguish import meta and import phase calls.
        if Self::check(this, TokenValue::Period) {
            if V8_FLAGS.js_source_phase_imports.to_bool()
                && Self::check_contextual_keyword(this, AstValueFactory::source_string(Self::ast_value_factory(this)))
            {
                phase = ModuleImportPhase::Source;
            } else if V8_FLAGS.js_defer_import_eval.to_bool()
                && Self::check_contextual_keyword(this, AstValueFactory::defer_string(Self::ast_value_factory(this)))
            {
                phase = ModuleImportPhase::Defer;
            } else {
                Self::expect_contextual_keyword(
                    this,
                    AstValueFactory::meta_string(Self::ast_value_factory(this)),
                    c"import.meta".as_ptr(),
                    pos,
                );
                if !Self::has_module_in_scope_chain(this) && !Self::is_parsing_while_debugging(this) {
                    Self::report_message_at_pre_parser(
                        Self::impl_(this) as *mut Self,
                        *Scanner::location(Self::scanner(this)),
                        MessageTemplate::ImportMetaOutsideModule,
                    );
                    return PreParser::failure_expression();
                }
                return PreParser::import_meta_expression(Self::impl_(this), pos);
            }
        }
        if !matches!(Self::peek(this), TokenValue::LeftParen) {
            if !(*Self::flags(this)).is_module() {
                Self::report_message_at_pre_parser(
                    Self::impl_(this) as *mut Self,
                    *Scanner::location(Self::scanner(this)),
                    MessageTemplate::ImportOutsideModule,
                );
            } else {
                Self::report_unexpected_token(this, Self::next(this));
            }
            return PreParser::failure_expression();
        }
        Self::consume(this, TokenValue::LeftParen);
        if matches!(Self::peek(this), TokenValue::RightParen) {
            Self::report_message_at_pre_parser(
                Self::impl_(this) as *mut Self,
                *Scanner::location(Self::scanner(this)),
                MessageTemplate::ImportMissingSpecifier,
            );
            return PreParser::failure_expression();
        }
        let _scope = rt::scoped(<AcceptINScope<
            PreParser,
            PreParserFuncNameInferrer,
            PreParserFactory,
            ParserTypesPreParser,
        >>::new(this, true));
        let specifier = Self::parse_assignment_expression::<PreParserExpression>(this);
        // TODO(42204365): Enable import attributes with source phase import once
        // specified.
        if V8_FLAGS.harmony_import_attributes.to_bool()
            && !matches!(phase, ModuleImportPhase::Source)
            && Self::check(this, TokenValue::Comma)
        {
            if Self::check(this, TokenValue::RightParen) {
                // A trailing comma allowed after the specifier.
                return PreParserFactory::new_import_call_expression(
                    Self::factory(this),
                    &raw const specifier,
                    phase,
                    pos,
                );
            } else {
                let import_options = Self::parse_assignment_expression::<PreParserExpression>(this);
                // A trailing comma is allowed after the import
                // attributes.
                Self::check(this, TokenValue::Comma);
                Self::expect(this, TokenValue::RightParen);
                return PreParserFactory::new_import_call_expression_pre_parser_expression(
                    Self::factory(this),
                    &raw const specifier,
                    phase,
                    &raw const import_options,
                    pos,
                );
            }
        }
        Self::expect(this, TokenValue::RightParen);
        PreParserFactory::new_import_call_expression(Self::factory(this), &raw const specifier, phase, pos)
    }

    pub unsafe fn parse_super_expression(this: *mut Self) -> PreParserExpression {
        Self::consume(this, TokenValue::Super);
        let pos = Self::position(this);
        let scope = Self::get_receiver_scope(this);
        let kind = DeclarationScope::function_kind(scope);
        if is_concise_method(kind) || is_accessor_function(kind) || is_class_constructor(kind) {
            if Token::is_property(Self::peek(this)) {
                if matches!(Self::peek(this), TokenValue::Period)
                    && matches!(Self::peek_ahead(this), TokenValue::PrivateName)
                {
                    Self::consume(this, TokenValue::Period);
                    Self::consume(this, TokenValue::PrivateName);
                    Self::report_message(Self::impl_(this) as *mut Self, MessageTemplate::UnexpectedPrivateField);
                    return PreParser::failure_expression();
                }
                DeclarationScope::record_super_property_usage(scope);
                Self::use_this(this);
                return PreParser::new_super_property_reference(Self::impl_(this), pos);
            }
            if matches!(Self::peek(this), TokenValue::QuestionPeriod) {
                Self::consume(this, TokenValue::QuestionPeriod);
                Self::report_message(Self::impl_(this) as *mut Self, MessageTemplate::OptionalChainingNoSuper);
                return PreParser::failure_expression();
            }
            // super() is only allowed in derived constructor. new super() is never
            // allowed; it's reported as an error by
            // parse_member_with_present_new_prefixes_expression.
            if matches!(Self::peek(this), TokenValue::LeftParen)
                && (is_derived_constructor(kind)
                    || Scope::from_scope_info(Scope::get_closure_scope_mut(Self::scope(this)) as *const Scope))
            {
                // TODO(rossberg): This might not be the correct FunctionState for the
                // method here.
                <ExpressionScope<ParserTypesPreParser>>::record_this_use(Self::expression_scope(this));
                Self::use_this(this);
                return PreParser::new_super_call_reference(Self::impl_(this), pos);
            }
        } else if Scope::from_scope_info(Scope::get_closure_scope_mut(Self::scope(this)) as *const Scope) {
            if Token::is_property(Self::peek(this)) {
                return PreParser::new_super_property_reference(Self::impl_(this), pos);
            }
            if matches!(Self::peek(this), TokenValue::LeftParen) {
                return PreParser::new_super_call_reference(Self::impl_(this), pos);
            }
        }
        Self::report_message_at_pre_parser(
            Self::impl_(this) as *mut Self,
            *Scanner::location(Self::scanner(this)),
            MessageTemplate::UnexpectedSuper,
        );
        PreParser::failure_expression()
    }

    pub unsafe fn parse_new_target_expression(this: *mut Self) -> PreParserExpression {
        let pos = Self::position(this);
        Self::consume(this, TokenValue::Period);
        Self::expect_contextual_keyword(
            this,
            AstValueFactory::target_string(Self::ast_value_factory(this)),
            c"new.target".as_ptr(),
            pos,
        );
        if !Scope::is_function_scope(Self::get_receiver_scope(this) as *const Scope)
            && !Scope::from_scope_info(Scope::get_closure_scope_mut(Self::scope(this)) as *const Scope)
        {
            Self::report_message_at_pre_parser(
                Self::impl_(this) as *mut Self,
                *Scanner::location(Self::scanner(this)),
                MessageTemplate::UnexpectedNewTarget,
            );
            return PreParser::failure_expression();
        }
        PreParser::new_target_expression(Self::impl_(this), pos)
    }

    pub unsafe fn do_parse_member_expression_continuation(
        this: *mut Self,
        mut expression: PreParserExpression,
    ) -> PreParserExpression {
        // Parses this part of MemberExpression:
        // ('[' Expression ']' | '.' Identifier | TemplateLiteral)*
        loop {
            match Self::peek(this) {
                TokenValue::LeftBracket => {
                    Self::consume(this, TokenValue::LeftBracket);
                    let mut pos = Self::position(this);
                    let index = Self::parse_expression::<PreParserExpression>(this);
                    expression = PreParserFactory::new_property(Self::factory(this), &raw const expression, index, pos);
                    Self::expect(this, TokenValue::RightBracket);
                }
                TokenValue::Period => {
                    Self::consume(this, TokenValue::Period);
                    let mut pos = Self::peek_position(this);
                    let key = Self::parse_property_or_private_property_name(this, true);
                    expression = PreParserFactory::new_property(Self::factory(this), &raw const expression, key, pos);
                }
                _ => {
                    let pos: i32;
                    if matches!(Scanner::current_token(Self::scanner(this)), TokenValue::Identifier) {
                        pos = Self::position(this);
                    } else {
                        pos = Self::peek_position(this);
                        if (*PreParserExpression::arrow(&raw mut expression)).is_function_literal() {
                            // If the tag function looks like an IIFE, set_parenthesized() to
                            // force eager compilation.
                        }
                    }
                    expression = Self::parse_template_literal(this, expression, pos, true);
                }
            }
            if !Token::is_member(Self::peek(this)) {
                break;
            }
        }
        expression
    }

    #[inline(always)]
    pub unsafe fn parse_formal_parameter(this: *mut Self, parameters: *mut PreParserFormalParameters) {
        // FormalParameter[Yield,GeneratorParameter] :
        //   BindingElement[?Yield, ?GeneratorParameter]
        let pos = Self::peek_position(this);
        let mut declaration_it = <ThreadedListBase<Declaration>>::end_mut(Scope::declarations(Self::scope(this)));
        let pattern = Self::parse_binding_pattern(this);
        if PreParser::is_identifier(pattern) {
            Self::classify_parameter::<PreParserIdentifier>(
                this,
                PreParser::as_identifier(pattern),
                pos,
                Self::end_position(this),
            );
        } else {
            (*parameters).is_simple = false;
        }
        let mut initializer = PreParser::null_expression();
        if Self::check(this, TokenValue::Assign) {
            (*parameters).is_simple = false;
            if (*parameters).has_rest {
                Self::report_message(this, MessageTemplate::RestDefaultInitializer);
                return;
            }
            let _accept_in_scope = rt::scoped(<AcceptINScope<
                PreParser,
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
            >>::new(this, true));
            initializer = Self::parse_assignment_expression::<PreParserExpression>(this);
        }
        let declaration_end = <ThreadedListBase<Declaration>>::end_mut(Scope::declarations(Self::scope(this)));
        let initializer_end = Self::end_position(this);
        while !declaration_it.eq(declaration_end) {
            Variable::set_initializer_position(
                Declaration::var(<ThreadedListBaseIterator<Declaration>>::arrow(&raw mut declaration_it)),
                initializer_end,
            );
            <ThreadedListBaseIterator<Declaration>>::inc(&raw mut declaration_it);
        }
        PreParser::add_formal_parameter(
            Self::impl_(this),
            parameters,
            &raw const pattern,
            &raw const initializer,
            Self::end_position(this),
            (*parameters).has_rest,
        );
    }

    pub unsafe fn parse_formal_parameter_list(this: *mut Self, parameters: *mut PreParserFormalParameters) {
        // FormalParameters[Yield] :
        //   [empty]
        //   FunctionRestParameter[?Yield]
        //   FormalParameterList[?Yield]
        //   FormalParameterList[?Yield] ,
        //   FormalParameterList[?Yield] , FunctionRestParameter[?Yield]
        //
        // FormalParameterList[Yield] :
        //   FormalParameter[?Yield]
        //   FormalParameterList[?Yield] , FormalParameter[?Yield]
        let _scope = rt::scoped(<ParameterParsingScope<PreParser>>::new::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            ParserTypesPreParser,
            PreParserStatement,
        >(Self::impl_(this), parameters));
        if !matches!(Self::peek(this), TokenValue::RightParen) {
            loop {
                (*parameters).has_rest = Self::check(this, TokenValue::Ellipsis);
                Self::parse_formal_parameter(this, parameters);
                if (*parameters).has_rest {
                    (*parameters).is_simple = false;
                    if matches!(Self::peek(this), TokenValue::Comma) {
                        Self::report_message_at_pre_parser(
                            Self::impl_(this) as *mut Self,
                            *Scanner::peek_location(Self::scanner(this)),
                            MessageTemplate::ParamAfterRest,
                        );
                        return;
                    }
                    break;
                }
                if !Self::check(this, TokenValue::Comma) {
                    break;
                }
                if matches!(Self::peek(this), TokenValue::RightParen) {
                    // allow the trailing comma
                    break;
                }
            }
        }
        // receiver
        if (*parameters).arity.wrapping_add(1) > Code::MAX_ARGUMENTS {
            Self::report_message(this, MessageTemplate::TooManyParameters);
            return;
        }
        PreParser::declare_formal_parameters(Self::impl_(this), parameters);
    }

    pub unsafe fn parse_variable_declarations(
        this: *mut Self,
        var_context: VariableDeclarationContext,
        parsing_result: *mut DeclarationParsingResult<PreParser>,
        names: *mut ZoneList<*const AstRawString>,
    ) {
        // VariableDeclarations ::
        //   ('var' | 'const' | 'let' | 'using' | 'await using') (Identifier ('='
        //   AssignmentExpression)?)+[',']
        //
        // ES6:
        // FIXME(marja, nikolaos): Add an up-to-date comment about ES6 variable
        // declaration syntax.

        (*parsing_result).descriptor.kind = VariableKind::NORMAL_VARIABLE;
        (*parsing_result).descriptor.declaration_pos = Self::peek_position(this);
        (*parsing_result).descriptor.initialization_pos = Self::peek_position(this);
        let mut target_scope = Self::scope(this);
        match Self::peek(this) {
            TokenValue::Var => {
                (*parsing_result).descriptor.mode = VariableMode::Var;
                target_scope = Scope::get_declaration_scope(Self::scope(this)) as *mut Scope;
                Self::consume(this, TokenValue::Var);
            }
            TokenValue::Const => {
                Self::consume(this, TokenValue::Const);
                (*parsing_result).descriptor.mode = VariableMode::Const;
            }
            TokenValue::Let => {
                Self::consume(this, TokenValue::Let);
                (*parsing_result).descriptor.mode = VariableMode::Let;
            }
            TokenValue::Using => {
                // using [no LineTerminator here] BindingList[?In, ?Yield, ?Await,
                // ~Pattern] ;
                Self::consume(this, TokenValue::Using);
                PreParser::count_usage(Self::impl_(this), UseCounterFeature::ExplicitResourceManagement);
                (*parsing_result).descriptor.mode = VariableMode::Using;
            }
            TokenValue::Await => {
                // CoverAwaitExpressionAndAwaitUsingDeclarationHead[?Yield] [no
                // LineTerminator here] BindingList[?In, ?Yield, +Await, ~Pattern];
                Self::consume(this, TokenValue::Await);
                if Scanner::literal_contains_escapes(Self::scanner(this)) {
                    Self::report_unexpected_token(Self::impl_(this) as *mut Self, TokenValue::EscapedKeyword);
                }
                Self::consume(this, TokenValue::Using);
                PreParser::count_usage(Self::impl_(this), UseCounterFeature::ExplicitResourceManagement);
                (*parsing_result).descriptor.mode = VariableMode::AwaitUsing;
                if !Scope::has_await_using_declaration(target_scope) {
                    <ParserBaseFunctionState<PreParser>>::add_suspend((*this).function_state);
                }
            }
            _ => {
                // by current callers
                unreachable!();
            }
        }
        rt::object!(
            VariableDeclarationParsingScope<ParserTypesPreParser>,
            declaration = <VariableDeclarationParsingScope<ParserTypesPreParser>>::construct::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(Self::impl_(this), (*parsing_result).descriptor.mode, names)
        );
        let mut declaration_it = <ThreadedListBase<Declaration>>::end_mut(Scope::declarations(target_scope));
        let bindings_start = Self::peek_position(this);
        loop {
            // Parse binding pattern.
            let decl_pos = Self::peek_position(this);
            // Check for an identifier first, so that we can elide the pattern in cases
            // where there is no initializer (and so no proxy needs to be created).
            let name: PreParserIdentifier;
            let pattern: PreParserExpression;
            if Token::is_any_identifier(Self::peek(this)) {
                name = Self::parse_and_classify_identifier::<PreParserIdentifier>(this, Self::next(this));
                if is_strict(Self::language_mode(this)) && PreParser::is_eval_or_arguments(Self::impl_(this), name) {
                    Self::report_message_at_pre_parser(
                        Self::impl_(this) as *mut Self,
                        *Scanner::location(Self::scanner(this)),
                        MessageTemplate::StrictEvalArguments,
                    );
                    return;
                }
                if matches!(Self::peek(this), TokenValue::Assign)
                    || (matches!(var_context, VariableDeclarationContext::ForStatement) && Self::peek_in_or_of(this))
                    || matches!((*parsing_result).descriptor.mode, VariableMode::Let)
                {
                    // Assignments need the variable expression for the assignment LHS, and
                    // for of/in will need it later, so create the expression now.
                    pattern = PreParser::expression_from_identifier(Self::impl_(this), &raw const name, decl_pos);
                } else {
                    // Otherwise, elide the variable expression and just declare it.
                    PreParser::declare_identifier(Self::impl_(this), name, decl_pos);
                    pattern = PreParser::null_expression();
                }
            } else if !matches!((*parsing_result).descriptor.mode, VariableMode::Using | VariableMode::AwaitUsing) {
                name = PreParser::null_identifier();
                pattern = Self::parse_binding_pattern(this);
            } else {
                // `using` declarations should have an identifier.
                Self::report_message_at_i8::<6>(
                    Self::impl_(this) as *mut Self,
                    *Scanner::peek_location((*this).scanner),
                    MessageTemplate::DeclarationMissingInitializer,
                    rt::literal(b"using\0"),
                );
                return;
            }
            let mut variable_loc = *Scanner::location(Self::scanner(this));
            let mut value = PreParser::null_expression();
            let mut value_beg_pos = NO_SOURCE_POSITION;
            if Self::check(this, TokenValue::Assign) {
                {
                    value_beg_pos = Self::peek_position(this);
                    let _scope = rt::scoped(<AcceptINScope<
                        PreParser,
                        PreParserFuncNameInferrer,
                        PreParserFactory,
                        ParserTypesPreParser,
                    >>::new(
                        this, !matches!(var_context, VariableDeclarationContext::ForStatement)
                    ));
                    value = Self::parse_assignment_expression::<PreParserExpression>(this);
                }
                variable_loc.end_pos = Self::end_position(this);
                if !(*parsing_result).first_initializer_loc.is_valid() {
                    (*parsing_result).first_initializer_loc = variable_loc;
                }
                // Don't infer if it is "a = function(){...}();"-like expression.
                if PreParser::is_identifier(pattern) {
                    if !(*PreParserExpression::arrow(&raw mut value)).is_call()
                        && !(*PreParserExpression::arrow(&raw mut value)).is_call_new()
                    {}
                }
            } else if !matches!(var_context, VariableDeclarationContext::ForStatement) || !Self::peek_in_or_of(this) {
                // ES6 'const' and binding patterns require initializers.
                if is_immutable_lexical_variable_mode((*parsing_result).descriptor.mode)
                    || PreParser::is_null_pre_parser_identifier(name)
                {
                    Self::report_message_at::<i8>(
                        Self::impl_(this) as *mut Self,
                        ScannerLocation::with_b(decl_pos, Self::end_position(this)),
                        MessageTemplate::DeclarationMissingInitializer,
                        if PreParser::is_null_pre_parser_identifier(name) {
                            c"destructuring".as_ptr()
                        } else {
                            immutable_lexical_variable_mode_to_string((*parsing_result).descriptor.mode)
                        },
                    );
                    return;
                }
                // 'let x' initializes 'x' to undefined.
                if matches!((*parsing_result).descriptor.mode, VariableMode::Let) {
                    value = PreParserFactory::new_undefined_literal(Self::factory(this), Self::position(this));
                }
            }
            let initializer_position = Self::end_position(this);
            let declaration_end = <ThreadedListBase<Declaration>>::end_mut(Scope::declarations(target_scope));
            while !declaration_it.eq(declaration_end) {
                Variable::set_initializer_position(
                    Declaration::var(<ThreadedListBaseIterator<Declaration>>::arrow(&raw mut declaration_it)),
                    initializer_position,
                );
                <ThreadedListBaseIterator<Declaration>>::inc(&raw mut declaration_it);
            }
            // Patterns should be elided iff. they don't have an initializer.
            let mut decl = <DeclarationParsingResultDeclaration<PreParser>>::new(pattern, value);
            decl.value_beg_pos = value_beg_pos;
            VectorDeclarationParsingResultDeclaration_2::push_back_copy(&raw mut (*parsing_result).declarations, decl);
            if !Self::check(this, TokenValue::Comma) {
                break;
            }
        }
        (*parsing_result).bindings_loc = ScannerLocation::with_b(bindings_start, Self::end_position(this));
    }

    pub unsafe fn parse_function_declaration(this: *mut Self) -> PreParserStatement {
        Self::consume(this, TokenValue::Function);
        let pos = Self::position(this);
        let flags = ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsNormal);
        if Self::check(this, TokenValue::Mul) {
            Self::report_message_at_pre_parser(
                Self::impl_(this) as *mut Self,
                *Scanner::location(Self::scanner(this)),
                MessageTemplate::GeneratorInSingleStatementContext,
            );
            return PreParser::null_statement();
        }
        Self::parse_hoistable_declaration_i32(
            this,
            pos,
            flags,
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            false,
        )
    }

    pub unsafe fn parse_hoistable_declaration_i32(
        this: *mut Self,
        pos: i32,
        mut flags: ParseFunctionFlags,
        names: *mut ZoneList<*const AstRawString>,
        default_export: bool,
    ) -> PreParserStatement {
        Self::check_stack_overflow(this);
        // FunctionDeclaration ::
        //   'function' Identifier '(' FormalParameters ')' '{' FunctionBody '}'
        //   'function' '(' FormalParameters ')' '{' FunctionBody '}'
        // GeneratorDeclaration ::
        //   'function' '*' Identifier '(' FormalParameters ')' '{' FunctionBody '}'
        //   'function' '*' '(' FormalParameters ')' '{' FunctionBody '}'
        //
        // The anonymous forms are allowed iff [default_export] is true.
        //
        // 'function' and '*' (if present) have been consumed by the caller.

        if bitand_4::<ParseFunctionFlag, u8>(flags, ParseFunctionFlag::IsAsync).to_u8() != 0
            && Self::check(this, TokenValue::Mul)
        {
            // Async generator
            ParseFunctionFlags::bitor_assign(&raw mut flags, ParseFunctionFlag::IsGenerator);
        }
        let mut name = PreParserIdentifier::new();
        let mut name_validity = FunctionNameValidity::FunctionNameIsStrictReserved;
        let mut variable_name = PreParserIdentifier::new();
        if matches!(Self::peek(this), TokenValue::LeftParen) {
            if default_export {
                name_validity = FunctionNameValidity::SkipFunctionNameCheck;
            } else {
                Self::report_message(this, MessageTemplate::MissingFunctionName);
                return PreParser::null_statement();
            }
        } else {
            let is_strict_reserved = Token::is_strict_reserved_word(Self::peek(this));
            name = Self::parse_identifier(this);
            name_validity = if is_strict_reserved {
                FunctionNameValidity::FunctionNameIsStrictReserved
            } else {
                FunctionNameValidity::FunctionNameValidityUnknown
            };
            variable_name = name;
        }
        let function_kind = Self::function_kind_for(this, flags);
        let function = PreParser::parse_function_literal(
            Self::impl_(this),
            name,
            *Scanner::location(Self::scanner(this)),
            name_validity,
            function_kind,
            pos,
            FunctionSyntaxKind::Declaration,
            Self::language_mode(this),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
        );
        // In ES6, a function behaves as a lexical binding, except in
        // a script scope, or the initial scope of eval or another function.
        let mode: VariableMode =
            if !Scope::is_declaration_scope(Self::scope(this)) || Scope::is_module_scope(Self::scope(this)) {
                VariableMode::Let
            } else {
                VariableMode::Var
            };
        // Async functions don't undergo sloppy mode block scoped hoisting, and don't
        // allow duplicates in a block. Both are represented by the
        // sloppy_block_functions. Don't add them to the map for async functions.
        // Generators are also supposed to be prohibited; currently doing this behind
        // a flag and UseCounting violations to assess web compatibility.
        let kind: VariableKind = if is_sloppy(Self::language_mode(this))
            && !Scope::is_declaration_scope(Self::scope(this))
            && flags.eq_2(ParseFunctionFlag::IsNormal)
        {
            VariableKind::SLOPPY_BLOCK_FUNCTION_VARIABLE
        } else {
            VariableKind::NORMAL_VARIABLE
        };
        PreParser::declare_function(
            Self::impl_(this),
            variable_name,
            &raw const function,
            mode,
            kind,
            pos,
            Self::end_position(this),
            names,
        )
    }

    pub unsafe fn parse_class_declaration(
        this: *mut Self,
        names: *mut ZoneList<*const AstRawString>,
        default_export: bool,
    ) -> PreParserStatement {
        // ClassDeclaration ::
        //   'class' Identifier ('extends' LeftHandExpression)? '{' ClassBody '}'
        //   'class' ('extends' LeftHandExpression)? '{' ClassBody '}'
        //
        // The anonymous form is allowed iff [default_export] is true.
        //
        // 'class' is expected to be consumed by the caller.
        //
        // A ClassDeclaration
        //
        //   class C { ... }
        //
        // has the same semantics as:
        //
        //   let C = class C { ... };
        //
        // so rewrite it as such.

        let class_token_pos = Self::position(this);
        let mut name = PreParser::empty_identifier_string(Self::impl_(this));
        let is_strict_reserved = Token::is_strict_reserved_word(Self::peek(this));
        let mut variable_name = PreParser::null_identifier();
        if !(default_export
            && (matches!(Self::peek(this), TokenValue::Extends) || matches!(Self::peek(this), TokenValue::LeftBrace)))
        {
            name = Self::parse_identifier(this);
            variable_name = name;
        }
        rt::object!(
            ExpressionParsingScope<ParserTypesPreParser>,
            no_expression_scope = <ExpressionParsingScope<ParserTypesPreParser>>::construct::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(Self::impl_(this), ExpressionScopeScopeType::Expression)
        );
        let value = Self::parse_class_literal(
            this,
            Self::scope(this),
            name,
            *Scanner::location(Self::scanner(this)),
            is_strict_reserved,
            class_token_pos,
        );
        <ExpressionParsingScope<ParserTypesPreParser>>::validate_expression::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            PreParserFormalParameters,
            PreParserStatement,
        >(no_expression_scope);
        let end_pos = Self::position(this);
        PreParser::declare_class(Self::impl_(this), variable_name, &raw const value, names, class_token_pos, end_pos)
    }

    pub unsafe fn parse_native_declaration(this: *mut Self) -> PreParserStatement {
        <ParserBaseFunctionState<PreParser>>::disable_optimization(
            (*this).function_state,
            BailoutReason::NativeFunctionLiteral,
        );
        let pos = Self::peek_position(this);
        Self::consume(this, TokenValue::Function);
        // Allow "eval" or "arguments" for backward compatibility.
        let name = Self::parse_identifier(this);
        Self::expect(this, TokenValue::LeftParen);
        if !matches!(Self::peek(this), TokenValue::RightParen) {
            loop {
                Self::parse_identifier(this);
                if !Self::check(this, TokenValue::Comma) {
                    break;
                }
            }
        }
        Self::expect(this, TokenValue::RightParen);
        Self::expect(this, TokenValue::Semicolon);
        PreParser::declare_native(Self::impl_(this), &raw const name, pos)
    }

    pub unsafe fn parse_function_body(
        this: *mut Self,
        body: *mut PreParserScopedStatementList,
        function_name: PreParserIdentifier,
        pos: i32,
        parameters: *const PreParserFormalParameters,
        kind: FunctionKind,
        function_syntax_kind: FunctionSyntaxKind,
        body_type: FunctionBodyType,
    ) {
        Self::check_stack_overflow(this);
        is_resumable_function(kind);
        let function_scope = (*parameters).scope;
        let mut inner_scope = function_scope;
        // Building the parameter initialization block declares the parameters.
        // TODO(verwaest): Rely on ArrowHeadParsingScope instead.
        if !(*parameters).is_simple {
            if Self::has_error(this) {
                return;
            }
            PreParserScopedStatementList::add(
                body,
                &PreParser::build_parameter_initialization_block(Self::impl_(this), parameters).base,
            );
            if Self::has_error(this) {
                return;
            }
            inner_scope = Self::new_varblock_scope(this);
            Scope::set_start_position(inner_scope as *mut Scope, Self::position(this));
        }
        let mut inner_body = PreParserScopedStatementList::new(Self::pointer_buffer(this));
        {
            let _block_state =
                rt::scoped(ParserBaseBlockState::<PreParser>::new(&raw mut (*this).scope, inner_scope as *mut Scope));
            if matches!(body_type, FunctionBodyType::Expression) {
                let mut expression = Self::parse_assignment_expression::<PreParserExpression>(this);
                PreParserScopedStatementList::add(
                    &raw mut inner_body,
                    &Self::build_return_statement(
                        this,
                        expression,
                        (*PreParserExpression::arrow(&raw mut expression)).position(),
                    ),
                );
            } else {
                let _scope = rt::scoped(<AcceptINScope<
                    PreParser,
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    ParserTypesPreParser,
                >>::new(this, true));
                // If we are parsing the source as if it is wrapped in a function, the
                // source ends without a closing brace.
                let closing_token: TokenValue = if matches!(function_syntax_kind, FunctionSyntaxKind::Wrapped) {
                    TokenValue::Eos
                } else {
                    TokenValue::RightBrace
                };
                if is_async_generator_function(kind) {
                    PreParser::parse_async_generator_function_body(Self::impl_(this), pos, kind, &raw mut inner_body);
                } else if is_generator_function(kind) {
                    PreParser::parse_generator_function_body(Self::impl_(this), pos, kind, &raw mut inner_body);
                } else {
                    Self::parse_statement_list(this, &raw mut inner_body, closing_token);
                    if is_async_function(kind) {
                        Scope::set_end_position(inner_scope as *mut Scope, Self::end_position(this));
                    }
                }
                if is_derived_constructor(kind) {
                    // Derived constructors are implemented by returning `this` when the
                    // original return value is undefined, so always use `this`.
                    rt::object!(
                        ExpressionParsingScope<ParserTypesPreParser>,
                        expression_scope =
                            <ExpressionParsingScope<ParserTypesPreParser>>::construct::<
                                PreParserFuncNameInferrer,
                                PreParserFactory,
                                PreParserFormalParameters,
                                PreParserStatement,
                            >(Self::impl_(this), ExpressionScopeScopeType::Expression)
                    );
                    Self::use_this(this);
                    <ExpressionParsingScope<ParserTypesPreParser>>::validate_expression::<
                        PreParserFuncNameInferrer,
                        PreParserFactory,
                        PreParserFormalParameters,
                        PreParserStatement,
                    >(expression_scope);
                }
                if is_strict(Self::language_mode(this)) {
                    Self::check_strict_octal_literal(
                        this,
                        Scope::start_position(function_scope as *const Scope),
                        Self::peek_end_position(this),
                    );
                }
                Self::expect(this, closing_token);
            }
        }
        Scope::set_end_position(Self::scope(this), Self::end_position(this));
        let mut allow_duplicate_parameters = false;
        Self::check_conflicting_var_declarations(this, inner_scope);
        if (*parameters).is_simple {
            if is_sloppy(Scope::language_mode(function_scope as *const Scope)) {
                PreParser::insert_sloppy_block_function_var_bindings(Self::impl_(this), function_scope);
            }
            allow_duplicate_parameters =
                is_sloppy(Scope::language_mode(function_scope as *const Scope)) && !is_concise_method(kind);
        } else {
            PreParser::set_language_mode(
                Self::impl_(this),
                function_scope as *mut Scope,
                Scope::language_mode(inner_scope as *const Scope),
            );
            if is_sloppy(Scope::language_mode(inner_scope as *const Scope)) {
                PreParser::insert_sloppy_block_function_var_bindings(Self::impl_(this), inner_scope);
            }
            Scope::set_end_position(inner_scope as *mut Scope, Self::end_position(this));
            if !Scope::finalize_block_scope(inner_scope as *mut Scope).is_null() {
                let mut inner_block = PreParserFactory::new_block_bool_pre_parser_scoped_statement_list(
                    Self::factory(this),
                    true,
                    inner_body,
                );
                PreParserBlock::set_scope(PreParserBlock::arrow(&raw mut inner_block), inner_scope as *mut Scope);
                if !PreParser::has_checked_syntax(Self::impl_(this)) {
                    let conflict = Scope::find_variable_declared_in(
                        inner_scope as *mut Scope,
                        function_scope as *mut Scope,
                        VariableMode::LAST_LEXICAL_VARIABLE_MODE,
                    );
                    if !conflict.is_null() {
                        PreParser::report_var_redeclaration_in(Self::impl_(this), conflict, inner_scope as *mut Scope);
                    }
                }
                // According to
                // https://tc39.es/ecma262/#sec-functiondeclarationinstantiation step
                // 27,28 when hasParameterExpressions is true, we need bind var declared
                // arguments to "arguments exotic object", so we here first declare
                // "arguments exotic object", then var declared arguments will be
                // initialized with "arguments exotic object"
                if !is_arrow_function(kind) {
                    DeclarationScope::declare_arguments(function_scope, Self::ast_value_factory(this));
                }
            }
        }
        Self::validate_formal_parameters(this, Self::language_mode(this), parameters, allow_duplicate_parameters);
        if !is_arrow_function(kind) {
            DeclarationScope::declare_arguments(function_scope, Self::ast_value_factory(this));
        }
        PreParser::declare_function_name_var_pre_parser_identifier(
            Self::impl_(this),
            function_name,
            function_syntax_kind,
            function_scope,
        );
    }

    pub unsafe fn parse_arrow_function_literal(
        this: *mut Self,
        formal_parameters: *const PreParserFormalParameters,
        function_literal_id: i32,
        could_be_immediately_invoked: bool,
    ) -> PreParserExpression {
        let mut timer = ElapsedTimer::new();
        if V8_FLAGS.log_function_events.to_bool() {
            ElapsedTimer::start(&raw mut timer);
        }
        if !PreParser::has_checked_syntax(Self::impl_(this))
            && Scanner::has_line_terminator_before_next((*this).scanner)
        {
            // No line terminator allowed between the parameters and the arrow:
            // ArrowFunction[In, Yield, Await] :
            //   ArrowParameters[?Yield, ?Await] [no LineTerminator here] =>
            //   ConciseBody[?In]
            // If the next token is not `=>`, it's a syntax error anyway.
            PreParser::report_unexpected_token_at(
                Self::impl_(this),
                *Scanner::peek_location((*this).scanner),
                TokenValue::Arrow,
            );
            return PreParser::failure_expression();
        }
        let mut expected_property_count: i32 = 0;
        let kind = DeclarationScope::function_kind((*formal_parameters).scope);
        let compile_hint_position = Scope::start_position((*formal_parameters).scope as *const Scope);
        let mut eager_compile_hint: EagerCompileHint = if could_be_immediately_invoked
            || ((*this).compile_hints_magic_enabled && Scanner::saw_magic_comment_compile_hints_all((*this).scanner))
            || ((*this).compile_hints_per_function_magic_enabled
                && Scanner::has_per_function_compile_hint((*this).scanner, compile_hint_position))
        {
            EagerCompileHint::ShouldEagerCompile
        } else {
            (*this).default_eager_compile_hint
        };
        eager_compile_hint =
            PreParser::get_embedder_compile_hint(Self::impl_(this), eager_compile_hint, compile_hint_position);
        let can_preparse = PreParser::parse_lazily(Self::impl_(this))
            && matches!(eager_compile_hint, EagerCompileHint::ShouldLazyCompile);
        // TODO(marja): consider lazy-parsing inner arrow functions too. is_this
        // handling in Scope::resolve_variable needs to change.
        let is_lazy_top_level_function =
            can_preparse && PreParser::allows_lazy_parsing_without_unresolved_variables(Self::impl_(this));
        let mut has_braces = true;
        let mut produced_preparse_data: *mut ProducedPreparseData = std::ptr::null_mut::<ProducedPreparseData>();
        let mut body = PreParserScopedStatementList::new(Self::pointer_buffer(this));
        let suspend_count: i32 = {
            rt::object!(
                ParserBaseFunctionState<PreParser>,
                function_state = <ParserBaseFunctionState<PreParser>>::construct(
                    &raw mut (*this).function_state,
                    &raw mut (*this).scope,
                    (*formal_parameters).scope
                )
            );
            Self::consume(this, TokenValue::Arrow);
            if matches!(Self::peek(this), TokenValue::LeftBrace) {
                // Multiple statement body
                if is_lazy_top_level_function {
                    // FIXME(marja): Arrow function parameters will be parsed even if the
                    // body is preparsed; move relevant parts of parameter handling to
                    // simulate consistent parameter handling.

                    // Building the parameter initialization block declares the parameters.
                    // TODO(verwaest): Rely on ArrowHeadParsingScope instead.
                    if !(*formal_parameters).is_simple {
                        PreParser::build_parameter_initialization_block(Self::impl_(this), formal_parameters);
                        if Self::has_error(this) {
                            return PreParser::failure_expression();
                        }
                    }
                    // For arrow functions, we don't need to retrieve data about function
                    // parameters.
                    let mut dummy_num_parameters: i32 = -1;
                    let mut dummy_function_length: i32 = -1;
                    let did_preparse_successfully = PreParser::skip_function(
                        Self::impl_(this),
                        function_literal_id,
                        std::ptr::null::<AstRawString>(),
                        kind,
                        FunctionSyntaxKind::AnonymousExpression,
                        (*formal_parameters).scope,
                        &raw mut dummy_num_parameters,
                        &raw mut dummy_function_length,
                        &raw mut produced_preparse_data,
                    );
                    if did_preparse_successfully {
                        // Validate parameter names. We can do this only after preparsing the
                        // function, since the function can declare itself strict.
                        Self::validate_formal_parameters(this, Self::language_mode(this), formal_parameters, false);
                    } else {
                        // In case we did not sucessfully preparse the function because of an
                        // unidentified error we do a full reparse to return the error.
                        // Parse again in the outer scope, since the language mode may change.
                        let _block_state = rt::scoped(ParserBaseBlockState::<PreParser>::new(
                            &raw mut (*this).scope,
                            Scope::outer_scope(Self::scope(this)),
                        ));
                        Self::parse_conditional_expression::<PreParserExpression>(this);
                        // Reparsing the head may have caused a stack overflow.
                        if Self::has_error(this) {
                            return PreParser::failure_expression();
                        }
                        let function_scope = (*this).next_arrow_function_info.scope;
                        Scope::set_start_position(
                            function_scope as *mut Scope,
                            Scope::start_position((*formal_parameters).scope as *const Scope),
                        );
                        rt::object!(
                            ParserBaseFunctionState<PreParser>,
                            inner_function_state = <ParserBaseFunctionState<PreParser>>::construct(
                                &raw mut (*this).function_state,
                                &raw mut (*this).scope,
                                function_scope
                            )
                        );
                        let mut parameters = PreParserFormalParameters::new(function_scope);
                        PreParserFormalParameters::set_strict_parameter_error(
                            &raw mut parameters,
                            (*this).next_arrow_function_info.strict_parameter_error_location,
                            (*this).next_arrow_function_info.strict_parameter_error_message,
                        );
                        parameters.is_simple = DeclarationScope::has_simple_parameters(function_scope);
                        NextArrowFunctionInfo::<PreParser>::reset(&raw mut (*this).next_arrow_function_info);
                        Self::consume(this, TokenValue::Arrow);
                        Self::consume(this, TokenValue::LeftBrace);
                        let _body_parsing_scope =
                            rt::scoped(FunctionParsingScope::<PreParser, ParserTypesPreParser>::new::<
                                PreParserFuncNameInferrer,
                                PreParserFactory,
                                PreParserFormalParameters,
                                PreParserStatement,
                            >(Self::impl_(this)));
                        Self::parse_function_body(
                            this,
                            &raw mut body,
                            PreParser::null_identifier(),
                            NO_SOURCE_POSITION,
                            &raw const parameters,
                            kind,
                            FunctionSyntaxKind::AnonymousExpression,
                            FunctionBodyType::Block,
                        );
                        check!(Self::has_error(this), c"has_error()");
                        return PreParser::failure_expression();
                    }
                } else {
                    Self::consume(this, TokenValue::LeftBrace);
                    let _body_parsing_scope =
                        rt::scoped(FunctionParsingScope::<PreParser, ParserTypesPreParser>::new::<
                            PreParserFuncNameInferrer,
                            PreParserFactory,
                            PreParserFormalParameters,
                            PreParserStatement,
                        >(Self::impl_(this)));
                    Self::parse_function_body(
                        this,
                        &raw mut body,
                        PreParser::null_identifier(),
                        NO_SOURCE_POSITION,
                        formal_parameters,
                        kind,
                        FunctionSyntaxKind::AnonymousExpression,
                        FunctionBodyType::Block,
                    );
                    expected_property_count =
                        <ParserBaseFunctionState<PreParser>>::expected_property_count(function_state);
                }
            } else {
                // Single-expression body
                has_braces = false;
                let _body_parsing_scope = rt::scoped(FunctionParsingScope::<PreParser, ParserTypesPreParser>::new::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    PreParserFormalParameters,
                    PreParserStatement,
                >(Self::impl_(this)));
                Self::parse_function_body(
                    this,
                    &raw mut body,
                    PreParser::null_identifier(),
                    NO_SOURCE_POSITION,
                    formal_parameters,
                    kind,
                    FunctionSyntaxKind::AnonymousExpression,
                    FunctionBodyType::Expression,
                );
                expected_property_count = <ParserBaseFunctionState<PreParser>>::expected_property_count(function_state);
            }
            Scope::set_end_position((*formal_parameters).scope as *mut Scope, Self::end_position(this));
            // Validate strict mode.
            if is_strict(Self::language_mode(this)) {
                Self::check_strict_octal_literal(
                    this,
                    Scope::start_position((*formal_parameters).scope as *const Scope),
                    Self::end_position(this),
                );
            }
            <ParserBaseFunctionState<PreParser>>::suspend_count(function_state)
        };
        let function_literal = PreParserFactory::new_function_literal(
            Self::factory(this),
            &PreParser::empty_identifier_string(Self::impl_(this)),
            (*formal_parameters).scope as *mut Scope,
            body,
            expected_property_count,
            FormalParametersBase::num_parameters(formal_parameters as *const FormalParametersBase),
            (*formal_parameters).function_length,
            ParameterFlag::NoDuplicateParameters,
            FunctionSyntaxKind::AnonymousExpression,
            eager_compile_hint,
            Scope::start_position((*formal_parameters).scope as *const Scope),
            has_braces,
            function_literal_id,
        );
        if V8_FLAGS.log_function_events.to_bool() {
            let scope = (*formal_parameters).scope as *mut Scope;
            let ms = TimeDelta::in_milliseconds_f(&ElapsedTimer::elapsed(&raw const timer));
            let event_name: *const i8 =
                if is_lazy_top_level_function { c"preparse-no-resolution".as_ptr() } else { c"parse".as_ptr() };
            let name: *const i8 = c"arrow function".as_ptr();
            V8FileLogger::function_event_str(
                (*this).v8_file_logger,
                event_name,
                (*Self::flags(this)).script_id(),
                ms,
                Scope::start_position(scope),
                Scope::end_position(scope),
                name,
                rt::strlen(name),
                true,
            );
        }
        function_literal
    }

    pub unsafe fn parse_class_literal(
        this: *mut Self,
        outer_scope: *mut Scope,
        name: PreParserIdentifier,
        class_name_location: ScannerLocation,
        name_is_strict_reserved: bool,
        class_token_pos: i32,
    ) -> PreParserExpression {
        let is_anonymous = PreParser::is_empty_identifier(Self::impl_(this), name);
        // All parts of a ClassDeclaration and ClassExpression are strict code.
        if !PreParser::has_checked_syntax(Self::impl_(this)) && !is_anonymous {
            if name_is_strict_reserved {
                Self::report_message_at_pre_parser(
                    Self::impl_(this) as *mut Self,
                    class_name_location,
                    MessageTemplate::UnexpectedStrictReserved,
                );
                return PreParser::failure_expression();
            }
            if PreParser::is_eval_or_arguments(Self::impl_(this), name) {
                Self::report_message_at_pre_parser(
                    Self::impl_(this) as *mut Self,
                    class_name_location,
                    MessageTemplate::StrictEvalArguments,
                );
                return PreParser::failure_expression();
            }
        }
        let class_scope = Self::new_class_scope(this, outer_scope, is_anonymous);
        let _block_state =
            rt::scoped(ParserBaseBlockState::<PreParser>::new(&raw mut (*this).scope, class_scope as *mut Scope));
        Self::raise_language_mode(this, LanguageMode::Strict);
        let _object_literal_scope_state = rt::scoped(ParserBaseBlockState::<PreParser>::new(
            &raw mut (*this).object_literal_scope,
            std::ptr::null_mut::<Scope>(),
        ));
        let mut class_info = <ClassInfo<PreParser>>::new(this);
        class_info.set_is_anonymous(is_anonymous);
        Scope::set_start_position(Self::scope(this), class_token_pos);
        if Self::check(this, TokenValue::Extends) {
            let _heritage = rt::scoped(HeritageParsingScope::new(class_scope));
            rt::object!(
                ExpressionParsingScope<ParserTypesPreParser>,
                scope = <ExpressionParsingScope<ParserTypesPreParser>>::construct::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    PreParserFormalParameters,
                    PreParserStatement,
                >(Self::impl_(this), ExpressionScopeScopeType::Expression)
            );
            class_info.extends = Self::parse_left_hand_side_expression::<PreParserExpression>(this);
            <ExpressionParsingScope<ParserTypesPreParser>>::validate_expression::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(scope);
        }
        Self::expect(this, TokenValue::LeftBrace);
        Self::parse_class_literal_body(this, &raw mut class_info, name, class_token_pos, TokenValue::RightBrace);
        Self::check_strict_octal_literal(
            this,
            Scope::start_position(Self::scope(this)),
            Scope::end_position(Self::scope(this)),
        );
        let unresolvable = ClassScope::resolve_private_names_partially(class_scope);
        if !unresolvable.is_null() {
            Self::report_message_at::<AstRawString>(
                Self::impl_(this) as *mut Self,
                ScannerLocation::with_b(
                    (*unresolvable).base.base.position(),
                    (*unresolvable).base.base.position().wrapping_add(1),
                ),
                MessageTemplate::InvalidPrivateFieldResolution,
                VariableProxy::raw_name(unresolvable),
            );
            return PreParser::failure_expression();
        }
        if class_info.requires_brand() {
            ClassScope::declare_brand_variable(
                class_scope,
                Self::ast_value_factory(this),
                IsStaticFlag::NotStatic,
                NO_SOURCE_POSITION,
            );
        }
        if Scope::needs_home_object(class_scope as *const Scope) {
            class_info.home_object_variable =
                Scope::declare_home_object_variable(class_scope as *mut Scope, Self::ast_value_factory(this));
            class_info.static_home_object_variable =
                Scope::declare_static_home_object_variable(class_scope as *mut Scope, Self::ast_value_factory(this));
        }
        let should_save_class_variable = ClassScope::should_save_class_variable(class_scope);
        if !class_info.is_anonymous() || should_save_class_variable {
            PreParser::declare_class_variable(
                Self::impl_(this),
                class_scope,
                name,
                &raw mut class_info,
                class_token_pos,
            );
            if should_save_class_variable {
                Variable::set_is_used(ClassScope::class_variable(class_scope));
                Variable::force_context_allocation(ClassScope::class_variable(class_scope));
                // Static brand checks elide the hole check and can observe `the_hole`
                // before the class is initialized. Mark as assigned so `the_hole` is not
                // propagated across initialization.
                Variable::set_maybe_assigned(ClassScope::class_variable(class_scope));
            }
        }
        PreParser::rewrite_class_literal(
            Self::impl_(this),
            class_scope,
            &raw const name,
            &raw mut class_info,
            class_token_pos,
        )
    }

    pub unsafe fn parse_class_literal_body(
        this: *mut Self,
        class_info: *mut ClassInfo<PreParser>,
        name: PreParserIdentifier,
        class_token_pos: i32,
        end_token: TokenValue,
    ) {
        let has_extends = !PreParser::is_null_pre_parser_expression((*class_info).extends);
        // 3 reserved arguments: class_boilerplate, constructor, super_class
        let mut expected_define_class_args: i32 = 3;
        while Self::peek(this) != end_token {
            if Self::check(this, TokenValue::Semicolon) {
                continue;
            }
            // Either we're parsing a `static { }` initialization block or a property.
            if matches!(Self::peek(this), TokenValue::Static) && matches!(Self::peek_ahead(this), TokenValue::LeftBrace)
            {
                Self::parse_class_static_block::<
                    PreParserExpression,
                    PreParserPropertyList,
                    PreParserPropertyList,
                    PreParserExpression,
                    PreParserBlock,
                >(this, class_info);
                continue;
            }
            // If we haven't seen the constructor yet, it potentially is the next
            // property.
            let mut is_constructor = !(*class_info).has_seen_constructor;
            rt::scoped!(ParsePropertyInfo<PreParser, ParserTypesPreParser>, prop_info = <ParsePropertyInfo<PreParser, ParserTypesPreParser>>::new(this, std::ptr::null_mut::<AccumulationScope<ParserTypesPreParser>>()));
            prop_info.position = PropertyPosition::ClassLiteral;
            let property = Self::parse_class_property_definition(this, class_info, &raw mut prop_info, has_extends);
            if Self::has_error(this) {
                return;
            }
            let property_kind = Self::class_property_kind_for(this, prop_info.kind);
            if !(*class_info).has_static_computed_names() && prop_info.is_static && prop_info.is_computed_name {
                (*class_info).set_has_static_computed_names(true);
            }
            is_constructor &= (*class_info).has_seen_constructor;
            let is_field = matches!(property_kind, ClassLiteralPropertyKind::FIELD);
            if prop_info.is_private {
                (*class_info).set_requires_brand((*class_info).requires_brand() | (!is_field && !prop_info.is_static));
                (*class_info).set_has_static_private_methods_or_accessors(
                    (*class_info).has_static_private_methods_or_accessors() | (prop_info.is_static && !is_field),
                );
                PreParser::declare_private_class_member(
                    Self::impl_(this),
                    Scope::as_class_scope_mut(Self::scope(this)),
                    &raw const prop_info.name,
                    &raw const property,
                    property_kind,
                    prop_info.is_static,
                    class_info,
                );
                continue;
            }
            if prop_info.is_computed_name {
                expected_define_class_args = expected_define_class_args.wrapping_add(1);
            }
            if !is_field {
                if matches!(property_kind, ClassLiteralPropertyKind::AUTO_ACCESSOR) {
                    expected_define_class_args = expected_define_class_args.wrapping_add(2);
                } else {
                    expected_define_class_args = expected_define_class_args.wrapping_add(1);
                }
            }
            if expected_define_class_args > Code::MAX_ARGUMENTS {
                Self::report_message_at_pre_parser(
                    Self::impl_(this) as *mut Self,
                    ScannerLocation::with_b(class_token_pos, Self::position(this)),
                    MessageTemplate::TooManyArguments,
                );
                return;
            }
            if is_field {
                // If we're reparsing, we might not have a class scope. We only need a
                // class scope if we have a computed name though, and in that case we're
                // certain that the current scope must be a class scope.
                let mut class_scope: *mut ClassScope = std::ptr::null_mut::<ClassScope>();
                if prop_info.is_computed_name {
                    (*class_info).computed_field_count = (*class_info).computed_field_count.wrapping_add(1);
                    class_scope = Scope::as_class_scope_mut(Self::scope(this));
                }
                PreParser::declare_public_class_field(
                    Self::impl_(this),
                    class_scope,
                    &raw const property,
                    prop_info.is_static,
                    prop_info.is_computed_name,
                    class_info,
                );
                continue;
            }
            if matches!(property_kind, ClassLiteralPropertyKind::AUTO_ACCESSOR) {
                // Private auto-accessors are handled above with the other private
                // properties.
            }
        }
        if matches!(end_token, TokenValue::RightBrace) {
            Self::check_strict_octal_literal(
                this,
                Scope::start_position(Self::scope(this)),
                Self::peek_end_position(this),
            );
        }
        Self::expect(this, end_token);
        Scope::set_end_position(Self::scope(this), Self::end_position(this));
    }

    pub unsafe fn parse_async_function_literal(this: *mut Self) -> PreParserExpression {
        // AsyncFunctionLiteral ::
        //   async [no LineTerminator here] function ( FormalParameters[Await] )
        //       { AsyncFunctionBody }
        //
        //   async [no LineTerminator here] function BindingIdentifier[Await]
        //       ( FormalParameters[Await] ) { AsyncFunctionBody }
        let pos = Self::position(this);
        Self::consume(this, TokenValue::Function);
        let mut name = PreParser::null_identifier();
        let mut syntax_kind = FunctionSyntaxKind::AnonymousExpression;
        let mut flags = ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsAsync);
        if Self::check(this, TokenValue::Mul) {
            ParseFunctionFlags::bitor_assign(&raw mut flags, ParseFunctionFlag::IsGenerator);
        }
        let kind = Self::function_kind_for(this, flags);
        let is_strict_reserved = Token::is_strict_reserved_word(Self::peek(this));
        if PreParser::parsing_dynamic_function_declaration(Self::impl_(this)) {
            // We don't want dynamic functions to actually declare their name
            // "anonymous". We just want that name in the toString().

            // Consuming token we did not peek yet, which could lead to a Illegal token
            // in the case of a stackoverflow.
            Self::consume(this, TokenValue::Identifier);
        } else if Self::peek_any_identifier(this) {
            syntax_kind = FunctionSyntaxKind::NamedExpression;
            name = Self::parse_identifier_with_function_kind::<PreParserIdentifier>(this, kind);
        }
        let result = PreParser::parse_function_literal(
            Self::impl_(this),
            name,
            *Scanner::location(Self::scanner(this)),
            if is_strict_reserved {
                FunctionNameValidity::FunctionNameIsStrictReserved
            } else {
                FunctionNameValidity::FunctionNameValidityUnknown
            },
            kind,
            pos,
            syntax_kind,
            Self::language_mode(this),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
        );
        if PreParser::is_null_pre_parser_expression(result) {
            return PreParser::failure_expression();
        }
        result
    }

    pub unsafe fn parse_template_literal(
        this: *mut Self,
        tag: PreParserExpression,
        start: i32,
        tagged: bool,
    ) -> PreParserExpression {
        // A TemplateLiteral is made up of 0 or more TemplateSpan tokens (literal
        // text followed by a substitution expression), finalized by a single
        // TemplateTail.
        //
        // In terms of draft language, TemplateSpan may be either the TemplateHead or
        // TemplateMiddle productions, while TemplateTail is either TemplateTail, or
        // NoSubstitutionTemplate.
        //
        // When parsing a TemplateLiteral, we must have scanned either an initial
        // TemplateSpan, or a TemplateTail.
        if tagged {
            // TaggedTemplate expressions prevent the eval compilation cache from being
            // used. This flag is only used if an eval is being parsed.
            Self::set_allow_eval_cache(this, false);
        }
        let forbid_illegal_escapes = !tagged;
        // If we reach a TemplateTail first, we are parsing a NoSubstitutionTemplate.
        // In this case we may simply consume the token and build a template with a
        // single TemplateSpan and no expressions.
        if matches!(Self::peek(this), TokenValue::TemplateTail) {
            Self::consume(this, TokenValue::TemplateTail);
            let mut pos = Self::position(this);
            let mut ts = PreParser::open_template_literal(Self::impl_(this), pos);
            Self::check_template_escapes(this, forbid_illegal_escapes);
            return PreParser::close_template_literal(Self::impl_(this), &raw mut ts, start, &raw const tag);
        }
        Self::consume(this, TokenValue::TemplateSpan);
        let mut pos = Self::position(this);
        let mut ts = PreParser::open_template_literal(Self::impl_(this), pos);
        let mut is_valid = Self::check_template_escapes(this, forbid_illegal_escapes);
        let mut next = TokenValue::TemplateSpan;
        // If we open with a TemplateSpan, we must scan the subsequent expression,
        // and repeat if the following token is a TemplateSpan as well (in this
        // case, representing a TemplateMiddle).
        let mut arguments_count: i32 = 1; // For `template_object`
        loop {
            next = Self::peek(this);
            let expr_pos = Self::peek_position(this);
            Self::parse_expression::<PreParserExpression>(this);
            arguments_count = arguments_count.wrapping_add(1);
            // receiver
            if tagged && arguments_count.wrapping_add(1) > Code::MAX_ARGUMENTS {
                Self::report_message_at_pre_parser(
                    Self::impl_(this) as *mut Self,
                    ScannerLocation::with_b(expr_pos, Self::peek_position(this)),
                    MessageTemplate::TooManyArguments,
                );
                return PreParser::failure_expression();
            }
            if !matches!(Self::peek(this), TokenValue::RightBrace) {
                Self::report_message_at_pre_parser(
                    Self::impl_(this) as *mut Self,
                    ScannerLocation::with_b(expr_pos, Self::peek_position(this)),
                    MessageTemplate::UnterminatedTemplateExpr,
                );
                return PreParser::failure_expression();
            }
            // If we didn't die parsing that expression, our next token should be a
            // TemplateSpan or TemplateTail.
            next = Scanner::scan_template_continuation(Self::scanner(this));
            Self::next(this);
            pos = Self::position(this);
            is_valid = Self::check_template_escapes(this, forbid_illegal_escapes);
            if !matches!(next, TokenValue::TemplateSpan) {
                break;
            }
        }
        // Once we've reached a TemplateTail, we can close the TemplateLiteral.
        PreParser::close_template_literal(Self::impl_(this), &raw mut ts, start, &raw const tag)
    }

    pub unsafe fn rewrite_invalid_reference_expression(
        this: *mut Self,
        mut expression: PreParserExpression,
        beg_pos: i32,
        end_pos: i32,
        message: MessageTemplate,
        early_error: bool,
    ) -> PreParserExpression {
        if PreParser::is_identifier(expression) {
            Self::report_message_at_pre_parser(
                this,
                ScannerLocation::with_b(beg_pos, end_pos),
                MessageTemplate::StrictEvalArguments,
            );
            return PreParser::failure_expression();
        }
        if (*PreParserExpression::arrow(&raw mut expression)).is_call()
            && !(*PreParserExpression::as_call(PreParserExpression::arrow(&raw mut expression))).is_tagged_template()
            && !early_error
            && is_sloppy(Self::language_mode(this))
        {
            <ExpressionScope<ParserTypesPreParser>>::record_pattern_error::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(
                Self::expression_scope(this),
                &ScannerLocation::with_b(beg_pos, end_pos),
                MessageTemplate::InvalidDestructuringTarget,
            );
            // If it is a call, make it a runtime error for legacy web compatibility.
            // Bug: https://bugs.chromium.org/p/v8/issues/detail?id=4480
            // Rewrite `expr' to `expr[throw reference_error]'.
            PreParser::count_usage(Self::impl_(this), UseCounterFeature::AssigmentExpressionLHSIsCallInSloppy);
            let error = PreParser::new_throw_reference_error(Self::impl_(this), message, beg_pos);
            return PreParserFactory::new_property(Self::factory(this), &raw const expression, error, beg_pos);
        }
        // Tagged templates and other modern language features (which pass early_error
        // = true) are exempt from the web compatibility hack. Throw a regular early
        // error.
        Self::report_message_at_pre_parser(this, ScannerLocation::with_b(beg_pos, end_pos), message);
        PreParser::failure_expression()
    }

    pub unsafe fn classify_arrow_parameter(
        this: *mut Self,
        accumulation_scope: *mut AccumulationScope<ParserTypesPreParser>,
        position: i32,
        mut parameter: PreParserExpression,
    ) {
        if (*PreParserExpression::arrow(&raw mut parameter)).is_parenthesized()
            || !(PreParser::is_identifier(parameter)
                || (*PreParserExpression::arrow(&raw mut parameter)).is_pattern()
                || (*PreParserExpression::arrow(&raw mut parameter)).is_assignment())
        {
            <AccumulationScope<ParserTypesPreParser>>::validate_expression::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(accumulation_scope);
            <ExpressionScope<ParserTypesPreParser>>::record_declaration_error::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(
                Self::expression_scope(this),
                &ScannerLocation::with_b(position, Self::end_position(this)),
                MessageTemplate::InvalidDestructuringTarget,
            );
            return;
        }
        <AccumulationScope<ParserTypesPreParser>>::accumulate(accumulation_scope);
        if PreParser::is_identifier(parameter) {
            Self::classify_parameter::<PreParserIdentifier>(
                this,
                PreParser::as_identifier(parameter),
                position,
                Self::end_position(this),
            );
        } else {
            <ExpressionScope<ParserTypesPreParser>>::record_non_simple_parameter(Self::expression_scope(this));
        }
    }

    pub unsafe fn is_valid_reference_expression(this: *mut Self, mut expression: PreParserExpression) -> bool {
        Self::is_assignable_identifier::<PreParserExpression, PreParserIdentifier>(this, expression)
            || (*PreParserExpression::arrow(&raw mut expression)).is_property()
    }

    pub unsafe fn parse_possible_destructuring_sub_pattern(
        this: *mut Self,
        scope: *mut AccumulationScope<ParserTypesPreParser>,
    ) -> PreParserExpression {
        if !scope.is_null() {
            <AccumulationScope<ParserTypesPreParser>>::accumulate(scope);
        }
        let begin = Self::peek_position(this);
        let _accept_in_scope = rt::scoped(<AcceptINScope<
            PreParser,
            PreParserFuncNameInferrer,
            PreParserFactory,
            ParserTypesPreParser,
        >>::new(this, true));
        let variable_index =
            <ExpressionScope<ParserTypesPreParser>>::variable_list_length(Self::expression_scope(this));
        let mut result = Self::parse_assignment_expression_cover_grammar(this);
        // Parenthesized identifiers and property references are allowed as part of
        // a larger assignment pattern, even though parenthesized patterns
        // themselves are not allowed, e.g., "[(x)] = []". Only accumulate
        // assignment pattern errors if the parsed expression is more complex.
        if PreParser::is_identifier(result) {
            if (*PreParserExpression::arrow(&raw mut result)).is_parenthesized() {
                <ExpressionScope<ParserTypesPreParser>>::record_declaration_error::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    PreParserFormalParameters,
                    PreParserStatement,
                >(
                    Self::expression_scope(this),
                    &ScannerLocation::with_b(begin, Self::end_position(this)),
                    MessageTemplate::InvalidDestructuringTarget,
                );
            }
            if !Self::is_assignable_identifier::<PreParserExpression, PreParserIdentifier>(this, result) {
                <ExpressionScope<ParserTypesPreParser>>::record_pattern_error::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    PreParserFormalParameters,
                    PreParserStatement,
                >(
                    Self::expression_scope(this),
                    &ScannerLocation::with_b(begin, Self::end_position(this)),
                    MessageTemplate::StrictEvalArguments,
                );
            }
            let identifier = PreParser::as_identifier(result);
            Self::classify_parameter::<PreParserIdentifier>(this, identifier, begin, Self::end_position(this));
        } else if (*PreParserExpression::arrow(&raw mut result)).is_property() {
            <ExpressionScope<ParserTypesPreParser>>::record_declaration_error::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(
                Self::expression_scope(this),
                &ScannerLocation::with_b(begin, Self::end_position(this)),
                MessageTemplate::InvalidPropertyBindingPattern,
            );
            if !scope.is_null() {
                <AccumulationScope<ParserTypesPreParser>>::validate_expression::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    PreParserFormalParameters,
                    PreParserStatement,
                >(scope);
            }
            <ExpressionScope<ParserTypesPreParser>>::discard_variables_since::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(Self::expression_scope(this), variable_index);
        } else if (*PreParserExpression::arrow(&raw mut result)).is_parenthesized()
            || (!(*PreParserExpression::arrow(&raw mut result)).is_pattern()
                && !(*PreParserExpression::arrow(&raw mut result)).is_assignment())
        {
            if !scope.is_null() {
                <AccumulationScope<ParserTypesPreParser>>::validate_expression::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    PreParserFormalParameters,
                    PreParserStatement,
                >(scope);
            }
            <ExpressionScope<ParserTypesPreParser>>::record_pattern_error::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(
                Self::expression_scope(this),
                &ScannerLocation::with_b(begin, Self::end_position(this)),
                MessageTemplate::InvalidDestructuringTarget,
            );
        }
        result
    }

    pub unsafe fn parse_v8_intrinsic(this: *mut Self) -> PreParserExpression {
        // CallRuntime ::
        //   '%' Identifier Arguments

        let pos = Self::peek_position(this);
        Self::consume(this, TokenValue::Mod);
        // Allow "eval" or "arguments" for backward compatibility.
        let name = Self::parse_identifier(this);
        if !matches!(Self::peek(this), TokenValue::LeftParen) {
            Self::report_unexpected_token(Self::impl_(this) as *mut Self, Self::peek(this));
            return PreParser::failure_expression();
        }
        let mut has_spread = false;
        let mut args = PreParserExpressionList::new(Self::pointer_buffer(this));
        Self::parse_arguments(this, &raw mut args, &raw mut has_spread, ParsingArrowHeadFlag::CertainlyNotArrowHead);
        if has_spread {
            Self::report_message_at_pre_parser(
                this,
                ScannerLocation::with_b(pos, Self::position(this)),
                MessageTemplate::IntrinsicWithSpread,
            );
            return PreParser::failure_expression();
        }
        PreParser::new_v8_intrinsic(Self::impl_(this), &raw const name, &raw const args, pos)
    }

    #[inline(always)]
    pub unsafe fn parse_statement_list(
        this: *mut Self,
        body: *mut PreParserScopedStatementList,
        end_token: TokenValue,
    ) {
        // StatementList ::
        //   (StatementListItem)* <end_token>
        while matches!(Self::peek(this), TokenValue::String) {
            let mut use_strict = false;
            let token_loc = *Scanner::peek_location(Self::scanner(this));
            if Scanner::next_literal_exactly_equals(Self::scanner(this), rt::literal(b"use strict\0")) {
                use_strict = true;
            }
            let mut stat = Self::parse_statement_list_item::<PreParserStatement, PreParserExpression>(this);
            if PreParser::is_null_pre_parser_statement(stat) {
                return;
            }
            if !PreParser::is_string_literal(Self::impl_(this), stat) {
                break;
            }
            if use_strict {
                // Directive "use strict" (ES5 14.1).
                Self::raise_language_mode(this, LanguageMode::Strict);
                if !Scope::has_simple_parameters(Self::scope(this)) {
                    // TC39 deemed "use strict" directives to be an error when occurring
                    // in the body of a function with non-simple parameter list, on
                    // 29/7/2015. See:
                    // https://github.com/tc39/notes/blob/main/meetings/2015-07/july-29.md#conclusionresolution
                    Self::report_message_at_i8::<11>(
                        Self::impl_(this) as *mut Self,
                        token_loc,
                        MessageTemplate::IllegalLanguageModeDirective,
                        rt::literal(b"use strict\0"),
                    );
                    return;
                }
            } else {
                // Possibly an unknown directive.
                // Should not change mode, but will increment usage counters
                // as appropriate. Ditto usages below.
                Self::raise_language_mode(this, LanguageMode::Sloppy);
            }
        }
        while Self::peek(this) != end_token {
            let mut stat = Self::parse_statement_list_item::<PreParserStatement, PreParserExpression>(this);
            if PreParser::is_null_pre_parser_statement(stat) {
                return;
            }
            if PreParserStatement::is_empty_statement(PreParserStatement::arrow(&raw mut stat)) {}
        }
    }

    pub unsafe fn parse_statement_with_allow_function(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
        allow_function: AllowLabelledFunctionStatement,
    ) -> PreParserStatement {
        // Statement ::
        //   Block
        //   VariableStatement
        //   EmptyStatement
        //   ExpressionStatement
        //   IfStatement
        //   IterationStatement
        //   ContinueStatement
        //   BreakStatement
        //   ReturnStatement
        //   WithStatement
        //   LabelledStatement
        //   SwitchStatement
        //   ThrowStatement
        //   TryStatement
        //   DebuggerStatement

        // {own_labels} is always a subset of {labels}.
        // Note: Since labels can only be used by 'break' and 'continue'
        // statements, which themselves are only valid within blocks,
        // iterations or 'switch' statements (i.e., BreakableStatements),
        // labels can be simply ignored in all other cases; except for
        // trivial labeled break statements 'label: break label' which is
        // parsed into an empty statement.
        let on = Self::peek(this);
        match on {
            TokenValue::LeftBrace => Self::parse_block::<PreParserBlock>(this, labels).base,
            TokenValue::Semicolon => {
                Self::next(this);
                PreParserFactory::empty_statement(Self::factory(this))
            }
            TokenValue::If => Self::parse_if_statement(this, labels),
            TokenValue::Do => Self::parse_do_while_statement(this, labels, own_labels),
            TokenValue::While => Self::parse_while_statement(this, labels, own_labels),
            TokenValue::For => {
                if Self::is_await_allowed(this) && matches!(Self::peek_ahead(this), TokenValue::Await) {
                    return Self::parse_for_await_statement(this, labels, own_labels);
                }
                Self::parse_for_statement(this, labels, own_labels)
            }
            TokenValue::Continue => Self::parse_continue_statement(this),
            TokenValue::Break => Self::parse_break_statement(this, labels),
            TokenValue::Return => Self::parse_return_statement(this),
            TokenValue::Throw => Self::parse_throw_statement(this),
            TokenValue::Try => {
                // It is somewhat complicated to have labels on try-statements.
                // When breaking out of a try-finally statement, one must take
                // great care not to treat it as a fall-through. It is much easier
                // just to wrap the entire try-statement in a statement block and
                // put the labels there.
                if labels.is_null() {
                    return Self::parse_try_statement(this);
                }
                let result = PreParserFactory::new_block_bool(Self::factory(this), false, true);
                rt::object!(
                    ParserBaseTarget<PreParser>,
                    target = <ParserBaseTarget<PreParser>>::construct::<
                        PreParserFuncNameInferrer,
                        PreParserFactory,
                        ParserTypesPreParser,
                        PreParserFormalParameters,
                    >(
                        this,
                        result.base,
                        labels,
                        std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                        TargetType::TARGET_FOR_NAMED_ONLY
                    )
                );
                Self::parse_try_statement(this);
                result.base
            }
            TokenValue::With => Self::parse_with_statement(this, labels),
            TokenValue::Switch => Self::parse_switch_statement(this, labels),
            TokenValue::Function => {
                // FunctionDeclaration only allowed as a StatementListItem, not in
                // an arbitrary Statement position. Exceptions such as
                // https://tc39.es/ecma262/#sec-functiondeclarations-in-ifstatement-statement-clauses
                // are handled by calling parse_scoped_statement rather than
                // ParseStatement directly.
                Self::report_message_at_pre_parser(
                    Self::impl_(this) as *mut Self,
                    *Scanner::peek_location(Self::scanner(this)),
                    if is_strict(Self::language_mode(this)) {
                        MessageTemplate::StrictFunction
                    } else {
                        MessageTemplate::SloppyFunction
                    },
                );
                PreParser::null_statement()
            }
            TokenValue::Debugger => Self::parse_debugger_statement(this),
            TokenValue::Var => Self::parse_variable_statement::<PreParserStatement, PreParserExpression>(
                this,
                VariableDeclarationContext::Statement,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            ),
            _ => {
                if on == TokenValue::Async {
                    if !PreParser::has_checked_syntax(Self::impl_(this))
                        && !Scanner::has_line_terminator_after_next(Self::scanner(this))
                        && matches!(Self::peek_ahead(this), TokenValue::Function)
                    {
                        Self::report_message_at_pre_parser(
                            Self::impl_(this) as *mut Self,
                            *Scanner::peek_location(Self::scanner(this)),
                            MessageTemplate::AsyncFunctionInSingleStatementContext,
                        );
                        return PreParser::null_statement();
                    }
                }
                Self::parse_expression_or_labelled_statement(this, labels, own_labels, allow_function)
            }
        }
    }

    pub unsafe fn parse_block_with_block_scope(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        block_scope: *mut Scope,
    ) -> PreParserBlock {
        // Block ::
        //   '{' StatementList '}'

        // Parse the statements and collect escaping labels.
        let mut body = PreParserFactory::new_block_bool(Self::factory(this), false, !labels.is_null());
        Self::check_stack_overflow(this);
        {
            let _block_state = rt::scoped(ParserBaseBlockState::<PreParser>::new(&raw mut (*this).scope, block_scope));
            Scope::set_start_position(Self::scope(this), Self::peek_position(this));
            rt::object!(
                ParserBaseTarget<PreParser>,
                target = <ParserBaseTarget<PreParser>>::construct::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    ParserTypesPreParser,
                    PreParserFormalParameters,
                >(
                    this,
                    body.base,
                    labels,
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    TargetType::TARGET_FOR_NAMED_ONLY
                )
            );
            Self::expect(this, TokenValue::LeftBrace);
            while !matches!(Self::peek(this), TokenValue::RightBrace) {
                let mut stat = Self::parse_statement_list_item::<PreParserStatement, PreParserExpression>(this);
                if PreParser::is_null_pre_parser_statement(stat) {
                    return body;
                }
                if PreParserStatement::is_empty_statement(PreParserStatement::arrow(&raw mut stat)) {}
            }
            Self::expect(this, TokenValue::RightBrace);
            let end_pos = Self::end_position(this);
            Scope::set_end_position(Self::scope(this), end_pos);
            PreParserBlock::set_scope(
                PreParserBlock::arrow(&raw mut body),
                Scope::finalize_block_scope(Self::scope(this)),
            );
        }
        body
    }

    pub unsafe fn parse_scoped_statement(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        if is_strict(Self::language_mode(this)) || !matches!(Self::peek(this), TokenValue::Function) {
            Self::parse_statement(this, labels, std::ptr::null_mut::<ZoneList<*const AstRawString>>())
        } else {
            // Make a block around the statement for a lexical binding
            // is introduced by a FunctionDeclaration.
            let _block_state =
                rt::scoped(ParserBaseBlockState::<PreParser>::with_zone(Self::zone(this), &raw mut (*this).scope));
            Scope::set_start_position(Self::scope(this), (*Scanner::location(Self::scanner(this))).beg_pos);
            let mut block = PreParserFactory::new_block(Self::factory(this), 1, false);
            Self::parse_function_declaration(this);
            Scope::set_end_position(Self::scope(this), Self::end_position(this));
            PreParserBlock::set_scope(
                PreParserBlock::arrow(&raw mut block),
                Scope::finalize_block_scope(Self::scope(this)),
            );
            block.base
        }
    }

    pub unsafe fn parse_debugger_statement(this: *mut Self) -> PreParserStatement {
        // In ECMA-262 'debugger' is defined as a reserved keyword. In some browser
        // contexts this is used as a statement which invokes the debugger as i a
        // break point is present.
        // DebuggerStatement ::
        //   'debugger' ';'

        let pos = Self::peek_position(this);
        Self::consume(this, TokenValue::Debugger);
        Self::expect_semicolon(this);
        PreParserFactory::new_debugger_statement(Self::factory(this), pos)
    }

    pub unsafe fn parse_expression_or_labelled_statement(
        this: *mut Self,
        mut labels: *mut ZoneList<*const AstRawString>,
        mut own_labels: *mut ZoneList<*const AstRawString>,
        allow_function: AllowLabelledFunctionStatement,
    ) -> PreParserStatement {
        // ExpressionStatement | LabelledStatement ::
        //   Expression ';'
        //   Identifier ':' Statement
        //
        // ExpressionStatement[Yield] :
        //   [lookahead notin {{, function, class, let [}] Expression[In, ?Yield] ;

        let pos = Self::peek_position(this);
        match Self::peek(this) {
            TokenValue::Function | TokenValue::LeftBrace => {
                // Always handled by the callers.
                unreachable!();
            }
            TokenValue::Class => {
                Self::report_unexpected_token(this, Self::next(this));
                return PreParser::null_statement();
            }
            TokenValue::Let => 'switch: {
                let next_next = Self::peek_ahead(this);
                // "let" followed by either "[", "{" or an identifier means a lexical
                // declaration, which should not appear here.
                // However, ASI may insert a line break before an identifier or a brace.
                if !matches!(next_next, TokenValue::LeftBracket)
                    && (!matches!(next_next, TokenValue::LeftBrace | TokenValue::Identifier)
                        || Scanner::has_line_terminator_after_next((*this).scanner))
                {
                    break 'switch;
                }
                Self::report_message_at_pre_parser(
                    Self::impl_(this) as *mut Self,
                    *Scanner::peek_location(Self::scanner(this)),
                    MessageTemplate::UnexpectedLexicalDeclaration,
                );
                return PreParser::null_statement();
            }
            _ => {}
        }
        let starts_with_identifier = Self::peek_any_identifier(this);
        let mut expr: PreParserExpression;
        {
            // Effectively inlines parse_expression, so potential labels can be extracted
            // from expression_scope.
            rt::object!(
                ExpressionParsingScope<ParserTypesPreParser>,
                expression_scope = <ExpressionParsingScope<ParserTypesPreParser>>::construct::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    PreParserFormalParameters,
                    PreParserStatement,
                >(Self::impl_(this), ExpressionScopeScopeType::Expression)
            );
            let _scope = rt::scoped(<AcceptINScope<
                PreParser,
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
            >>::new(this, true));
            expr = Self::parse_expression_cover_grammar(this);
            <ExpressionParsingScope<ParserTypesPreParser>>::validate_expression::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(expression_scope);
            if matches!(Self::peek(this), TokenValue::Colon) && starts_with_identifier && PreParser::is_identifier(expr)
            {
                // The whole expression was a single identifier, and not, e.g.,
                // something starting with an identifier or a parenthesized identifier.
                let label = (*ScopedListVariableProxy::at_mut(
                    <ExpressionParsingScope<ParserTypesPreParser>>::variable_list(expression_scope),
                    0,
                ))
                .first;
                Self::declare_label(
                    Self::impl_(this) as *mut Self,
                    &raw mut labels,
                    &raw mut own_labels,
                    VariableProxy::raw_name(label),
                );
                // Remove the "ghost" variable that turned out to be a label from the top
                // scope. This way, we don't try to resolve it during the scope
                // processing.
                Scope::delete_unresolved(Self::scope(this), label);
                Self::consume(this, TokenValue::Colon);
                // https://tc39.es/ecma262/#sec-labelled-function-declarations Labelled
                // Function Declarations
                if matches!(Self::peek(this), TokenValue::Function)
                    && is_sloppy(Self::language_mode(this))
                    && matches!(allow_function, AllowLabelledFunctionStatement::AllowLabelledFunctionStatement)
                {
                    return Self::parse_function_declaration(this);
                }
                return Self::parse_statement_with_allow_function(this, labels, own_labels, allow_function);
            }
        }
        // We allow a native function declaration if we're parsing the source for an
        // extension. A native function declaration starts with "native function"
        // with no line-terminator between the two words.
        if PreParser::parsing_extension(Self::impl_(this))
            && matches!(Self::peek(this), TokenValue::Function)
            && !Scanner::has_line_terminator_before_next(Self::scanner(this))
            && PreParser::is_native(Self::impl_(this), &raw const expr)
            && !Scanner::literal_contains_escapes(Self::scanner(this))
        {
            return Self::parse_native_declaration(this);
        }
        // Parsed expression statement, followed by semicolon.
        Self::expect_semicolon(this);
        if (*PreParserExpression::arrow(&raw mut expr)).is_failure_expression() {
            return PreParser::null_statement();
        }
        PreParserFactory::new_expression_statement(Self::factory(this), expr, pos)
    }

    pub unsafe fn parse_if_statement(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        // IfStatement ::
        //   'if' '(' Expression ')' Statement ('else' Statement)?

        let pos = Self::peek_position(this);
        Self::consume(this, TokenValue::If);
        Self::expect(this, TokenValue::LeftParen);
        let condition = Self::parse_expression::<PreParserExpression>(this);
        Self::expect(this, TokenValue::RightParen);
        let then_range = rt::room!(PreParserSourceRange);
        let else_range = rt::room!(PreParserSourceRange);
        // Make a copy of {labels} to avoid conflicts with any
        // labels that may be applied to the else clause below.
        let labels_copy: *mut ZoneList<*const AstRawString> = if labels.is_null() {
            labels
        } else {
            Zone::make::<ZoneList<*const AstRawString>>(
                Self::zone(this),
                ZoneList::<*const AstRawString>::with_other(labels, Self::zone(this)),
            )
        };
        let then_statement = Self::parse_scoped_statement(this, labels_copy);
        let else_statement: PreParserStatement = if Self::check(this, TokenValue::Else) {
            Self::parse_scoped_statement(this, labels)
        } else {
            PreParserFactory::empty_statement(Self::factory(this))
        };
        let stmt = PreParserFactory::new_if_statement(
            Self::factory(this),
            &raw const condition,
            then_statement,
            else_statement,
            pos,
        );
        stmt
    }

    pub unsafe fn parse_continue_statement(this: *mut Self) -> PreParserStatement {
        // ContinueStatement ::
        //   'continue' Identifier? ';'

        let pos = Self::peek_position(this);
        Self::consume(this, TokenValue::Continue);
        let mut label = PreParser::null_identifier();
        let tok = Self::peek(this);
        if !Scanner::has_line_terminator_before_next(Self::scanner(this)) && !Token::is_auto_semicolon(tok) {
            // ECMA allows "eval" or "arguments" as labels even in strict mode.
            label = Self::parse_identifier(this);
        }
        let target = Self::lookup_continue_target(this, label);
        if PreParser::is_null_pre_parser_statement(target) {
            // Illegal continue statement.
            let mut message = MessageTemplate::IllegalContinue;
            let breakable_target = Self::lookup_break_target(this, label);
            if PreParser::is_null_pre_parser_identifier(label) {
                message = MessageTemplate::NoIterationStatement;
            } else if PreParser::is_null_pre_parser_statement(breakable_target) {
                message = MessageTemplate::UnknownLabel;
            }
            Self::report_message_pre_parser(this, message, label);
            return PreParser::null_statement();
        }
        Self::expect_semicolon(this);
        let stmt = PreParserFactory::new_continue_statement(Self::factory(this), target, pos);
        stmt
    }

    pub unsafe fn parse_break_statement(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        // BreakStatement ::
        //   'break' Identifier? ';'

        let pos = Self::peek_position(this);
        Self::consume(this, TokenValue::Break);
        let mut label = PreParser::null_identifier();
        let tok = Self::peek(this);
        if !Scanner::has_line_terminator_before_next(Self::scanner(this)) && !Token::is_auto_semicolon(tok) {
            // ECMA allows "eval" or "arguments" as labels even in strict mode.
            label = Self::parse_identifier(this);
        }
        // Parse labeled break statements that target themselves into
        // empty statements, e.g. 'l1: l2: l3: break l2;'
        if !PreParser::is_null_pre_parser_identifier(label)
            && Self::contains_label(
                Self::impl_(this) as *mut Self,
                labels,
                PreParser::get_raw_name_from_identifier(Self::impl_(this), label),
            )
        {
            Self::expect_semicolon(this);
            return PreParserFactory::empty_statement(Self::factory(this));
        }
        let target = Self::lookup_break_target(this, label);
        if PreParser::is_null_pre_parser_statement(target) {
            // Illegal break statement.
            let mut message = MessageTemplate::IllegalBreak;
            if !PreParser::is_null_pre_parser_identifier(label) {
                message = MessageTemplate::UnknownLabel;
            }
            Self::report_message_pre_parser(this, message, label);
            return PreParser::null_statement();
        }
        Self::expect_semicolon(this);
        let stmt = PreParserFactory::new_break_statement(Self::factory(this), target, pos);
        stmt
    }

    pub unsafe fn parse_return_statement(this: *mut Self) -> PreParserStatement {
        // ReturnStatement ::
        //   'return' [no line terminator] Expression? ';'

        // Consume the return token. It is necessary to do that before
        // reporting any errors on it, because of the way errors are
        // reported (underlining).
        Self::consume(this, TokenValue::Return);
        let loc = *Scanner::location(Self::scanner(this));
        match Scope::scope_type(Self::get_declaration_scope(this) as *const Scope) {
            ScopeType::SCRIPT_SCOPE | ScopeType::REPL_MODE_SCOPE | ScopeType::EVAL_SCOPE | ScopeType::MODULE_SCOPE => {
                Self::report_message_at_pre_parser(Self::impl_(this) as *mut Self, loc, MessageTemplate::IllegalReturn);
                return PreParser::null_statement();
            }
            ScopeType::BLOCK_SCOPE => {
                // Class static blocks disallow return. They are their own var scopes and
                // have a varblock scope.
                if is_class_static_initializer_function(<ParserBaseFunctionState<PreParser>>::kind(
                    (*this).function_state,
                )) {
                    Self::report_message_at_pre_parser(
                        Self::impl_(this) as *mut Self,
                        loc,
                        MessageTemplate::IllegalReturn,
                    );
                    return PreParser::null_statement();
                }
            }
            _ => {}
        }
        let tok = Self::peek(this);
        let mut return_value = PreParser::null_expression();
        if !Scanner::has_line_terminator_before_next(Self::scanner(this)) && !Token::is_auto_semicolon(tok) {
            return_value = Self::parse_expression::<PreParserExpression>(this);
        }
        Self::expect_semicolon(this);
        let stmt = Self::build_return_statement(this, return_value, loc.beg_pos);
        stmt
    }

    pub unsafe fn parse_with_statement(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        // WithStatement ::
        //   'with' '(' Expression ')' Statement

        Self::consume(this, TokenValue::With);
        let pos = Self::position(this);
        if is_strict(Self::language_mode(this)) {
            Self::report_message(this, MessageTemplate::StrictWith);
            return PreParser::null_statement();
        }
        PreParser::count_usage(Self::impl_(this), UseCounterFeature::WithStatement);
        Self::expect(this, TokenValue::LeftParen);
        let expr = Self::parse_expression::<PreParserExpression>(this);
        Self::expect(this, TokenValue::RightParen);
        let with_scope = Self::new_scope(this, ScopeType::WITH_SCOPE);
        let body: PreParserStatement;
        {
            let _block_state = rt::scoped(ParserBaseBlockState::<PreParser>::new(&raw mut (*this).scope, with_scope));
            Scope::set_start_position(with_scope, Self::position(this));
            body = Self::parse_statement(this, labels, std::ptr::null_mut::<ZoneList<*const AstRawString>>());
            Scope::set_end_position(with_scope, Self::end_position(this));
        }
        PreParserFactory::new_with_statement(Self::factory(this), with_scope, &raw const expr, body, pos)
    }

    pub unsafe fn parse_do_while_statement(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        // DoStatement ::
        //   'do' Statement 'while' '(' Expression ')' ';'
        let _loop_scope = rt::scoped(<FunctionStateLoopScope<PreParser>>::new((*this).function_state));
        let loop_ = PreParserFactory::new_do_while_statement(Self::factory(this), Self::peek_position(this));
        rt::object!(
            ParserBaseTarget<PreParser>,
            target = <ParserBaseTarget<PreParser>>::construct::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
                PreParserFormalParameters,
            >(this, loop_, labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS)
        );
        let body_range = rt::room!(PreParserSourceRange);
        Self::consume(this, TokenValue::Do);
        Self::check_stack_overflow(this);
        let body = Self::parse_statement(
            this,
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
        );
        Self::expect(this, TokenValue::While);
        Self::expect(this, TokenValue::LeftParen);
        Self::parse_expression::<PreParserExpression>(this);
        Self::expect(this, TokenValue::RightParen);
        // Allow do-statements to be terminated with and without
        // semi-colons. This allows code such as 'do;while(0)return' to
        // parse, which would not be the case if we had used the
        // expect_semicolon() functionality here.
        Self::check(this, TokenValue::Semicolon);
        loop_
    }

    pub unsafe fn parse_while_statement(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        // WhileStatement ::
        //   'while' '(' Expression ')' Statement
        let _loop_scope = rt::scoped(<FunctionStateLoopScope<PreParser>>::new((*this).function_state));
        let loop_ = PreParserFactory::new_while_statement(Self::factory(this), Self::peek_position(this));
        rt::object!(
            ParserBaseTarget<PreParser>,
            target = <ParserBaseTarget<PreParser>>::construct::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
                PreParserFormalParameters,
            >(this, loop_, labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS)
        );
        let body_range = rt::room!(PreParserSourceRange);
        Self::consume(this, TokenValue::While);
        Self::expect(this, TokenValue::LeftParen);
        Self::parse_expression::<PreParserExpression>(this);
        Self::expect(this, TokenValue::RightParen);
        let body = Self::parse_statement(
            this,
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
        );
        loop_
    }

    pub unsafe fn parse_throw_statement(this: *mut Self) -> PreParserStatement {
        // ThrowStatement ::
        //   'throw' Expression ';'

        Self::consume(this, TokenValue::Throw);
        let pos = Self::position(this);
        if Scanner::has_line_terminator_before_next(Self::scanner(this)) {
            Self::report_message(this, MessageTemplate::NewlineAfterThrow);
            return PreParser::null_statement();
        }
        let exception = Self::parse_expression::<PreParserExpression>(this);
        Self::expect_semicolon(this);
        let stmt = PreParser::new_throw_statement(Self::impl_(this), &raw const exception, pos);
        stmt
    }

    pub unsafe fn parse_switch_statement(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        // SwitchStatement ::
        //   'switch' '(' Expression ')' '{' CaseClause* '}'
        // CaseClause ::
        //   'case' Expression ':' StatementList
        //   'default' ':' StatementList
        let switch_pos = Self::peek_position(this);
        Self::consume(this, TokenValue::Switch);
        Self::expect(this, TokenValue::LeftParen);
        let tag = Self::parse_expression::<PreParserExpression>(this);
        Self::expect(this, TokenValue::RightParen);
        let switch_statement = PreParserFactory::new_switch_statement(Self::factory(this), &raw const tag, switch_pos);
        {
            let _cases_block_state =
                rt::scoped(ParserBaseBlockState::<PreParser>::with_zone(Self::zone(this), &raw mut (*this).scope));
            Scope::set_start_position(Self::scope(this), Self::peek_position(this));
            Scope::set_nonlinear(Self::scope(this));
            rt::object!(
                ParserBaseTarget<PreParser>,
                target = <ParserBaseTarget<PreParser>>::construct::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    ParserTypesPreParser,
                    PreParserFormalParameters,
                >(
                    this,
                    switch_statement,
                    labels,
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    TargetType::TARGET_FOR_ANONYMOUS
                )
            );
            let mut default_seen = false;
            Self::expect(this, TokenValue::LeftBrace);
            while !matches!(Self::peek(this), TokenValue::RightBrace) {
                // An empty label indicates the default case.
                let mut label = PreParser::null_expression();
                let clause_range = rt::room!(PreParserSourceRange);
                if Self::check(this, TokenValue::Case) {
                    label = Self::parse_expression::<PreParserExpression>(this);
                } else {
                    Self::expect(this, TokenValue::Default);
                    if default_seen {
                        Self::report_message(this, MessageTemplate::MultipleDefaultsInSwitch);
                        return PreParser::null_statement();
                    }
                    default_seen = true;
                }
                Self::expect(this, TokenValue::Colon);
                while !matches!(Self::peek(this), TokenValue::Case)
                    && !matches!(Self::peek(this), TokenValue::Default)
                    && !matches!(Self::peek(this), TokenValue::RightBrace)
                {
                    let mut stat = Self::parse_statement_list_item::<PreParserStatement, PreParserExpression>(this);
                    if PreParser::is_null_pre_parser_statement(stat) {
                        return stat;
                    }
                    if PreParserStatement::is_empty_statement(PreParserStatement::arrow(&raw mut stat)) {}
                }
            }
            Self::expect(this, TokenValue::RightBrace);
            let end_pos = Self::end_position(this);
            Scope::set_end_position(Self::scope(this), end_pos);
            let switch_scope = Scope::finalize_block_scope(Self::scope(this));
            if !switch_scope.is_null() {
                // Switch scopes are nonlinear, so we need to set the initializer position
                // to MAX_INT and force hole initialization for lexical variables to
                // prevent hole checks and TDZ hole initialization from being elided.
                let range = Scope::locals(switch_scope);
                let mut begin = <ThreadedListBase<Variable>>::begin_mut(range);
                let end = <ThreadedListBase<Variable>>::end_mut(range);
                while !begin.eq(end) {
                    let var = *<ThreadedListBaseIterator<Variable>>::deref(&raw mut begin);
                    Variable::set_initializer_position(var, MAX_INT);
                    if matches!(Variable::initialization_flag(var), InitializationFlag::NeedsInitialization) {
                        Variable::force_hole_initialization(
                            var,
                            ForceHoleInitializationFlag::HasHoleCheckUseInSameClosureScope,
                        );
                    }
                    <ThreadedListBaseIterator<Variable>>::inc(&raw mut begin);
                }
                return PreParser::rewrite_switch_statement(Self::impl_(this), switch_statement, switch_scope);
            }
            switch_statement
        }
    }

    #[inline(always)]
    pub unsafe fn parse_try_statement(this: *mut Self) -> PreParserStatement {
        // TryStatement ::
        //   'try' Block Catch
        //   'try' Block Finally
        //   'try' Block Catch Finally
        //
        // Catch ::
        //   'catch' '(' Identifier ')' Block
        //
        // Finally ::
        //   'finally' Block

        Self::consume(this, TokenValue::Try);
        let pos = Self::position(this);
        let try_block =
            Self::parse_block::<PreParserBlock>(this, std::ptr::null_mut::<ZoneList<*const AstRawString>>());
        let mut catch_info = <CatchInfo<PreParser>>::new(this);
        if !matches!(Self::peek(this), TokenValue::Catch) && !matches!(Self::peek(this), TokenValue::Finally) {
            Self::report_message(this, MessageTemplate::NoCatchOrFinally);
            return PreParser::null_statement();
        }
        let catch_range = rt::room!(PreParserSourceRange);
        let finally_range = rt::room!(PreParserSourceRange);
        let mut catch_block = PreParser::null_block();
        if Self::check(this, TokenValue::Catch) {
            let has_binding = Self::check(this, TokenValue::LeftParen);
            if has_binding {
                catch_info.scope = Self::new_scope(this, ScopeType::CATCH_SCOPE);
                Scope::set_start_position(catch_info.scope, Self::position(this));
                {
                    let _catch_block_state =
                        rt::scoped(ParserBaseBlockState::<PreParser>::new(&raw mut (*this).scope, catch_info.scope));
                    let catch_statements = PreParserScopedStatementList::new(Self::pointer_buffer(this));
                    // Create a block scope to hold any lexical declarations created
                    // as part of destructuring the catch parameter.
                    {
                        let _catch_variable_block_state = rt::scoped(ParserBaseBlockState::<PreParser>::with_zone(
                            Self::zone(this),
                            &raw mut (*this).scope,
                        ));
                        Scope::set_start_position(Self::scope(this), Self::peek_position(this));
                        if Self::peek_any_identifier(this) {
                            let identifier = Self::parse_non_restricted_identifier::<PreParserIdentifier>(this);
                            if Self::has_error(this) {
                                return PreParser::null_statement();
                            }
                            catch_info.variable =
                                PreParser::declare_catch_variable_name(Self::impl_(this), catch_info.scope, identifier);
                        } else {
                            catch_info.variable = Scope::declare_catch_variable_name(
                                catch_info.scope,
                                AstValueFactory::dot_catch_string(Self::ast_value_factory(this)),
                            );
                            let mut declaration_it =
                                <ThreadedListBase<Declaration>>::end_mut(Scope::declarations(Self::scope(this)));
                            rt::object!(
                                VariableDeclarationParsingScope<ParserTypesPreParser>,
                                destructuring = <VariableDeclarationParsingScope<ParserTypesPreParser>>::construct::<
                                    PreParserFuncNameInferrer,
                                    PreParserFactory,
                                    PreParserFormalParameters,
                                    PreParserStatement,
                                >(
                                    Self::impl_(this),
                                    VariableMode::Let,
                                    std::ptr::null_mut::<ZoneList<*const AstRawString>>()
                                )
                            );
                            catch_info.pattern = Self::parse_binding_pattern(this);
                            let initializer_position = Self::end_position(this);
                            let declaration_end =
                                <ThreadedListBase<Declaration>>::end_mut(Scope::declarations(Self::scope(this)));
                            while !declaration_it.eq(declaration_end) {
                                Variable::set_initializer_position(
                                    Declaration::var(<ThreadedListBaseIterator<Declaration>>::arrow(
                                        &raw mut declaration_it,
                                    )),
                                    initializer_position,
                                );
                                <ThreadedListBaseIterator<Declaration>>::inc(&raw mut declaration_it);
                            }
                            if Self::has_error(this) {
                                return PreParser::null_statement();
                            }
                        }
                        Self::expect(this, TokenValue::RightParen);
                        let mut inner_block = Self::parse_block::<PreParserBlock>(
                            this,
                            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                        );
                        // Check for `catch(e) { let e; }` and similar errors.
                        if !PreParser::has_checked_syntax(Self::impl_(this)) {
                            let inner_scope = (*PreParserBlock::arrow(&raw mut inner_block)).scope();
                            if !inner_scope.is_null() {
                                let mut conflict: *const AstRawString = std::ptr::null::<AstRawString>();
                                if PreParser::is_null_pre_parser_expression(catch_info.pattern) {
                                    let name = Variable::raw_name(catch_info.variable);
                                    if !Scope::lookup_local(inner_scope, name).is_null() {
                                        conflict = name;
                                    }
                                } else {
                                    conflict = Scope::find_variable_declared_in(
                                        inner_scope,
                                        Self::scope(this),
                                        VariableMode::Var,
                                    );
                                }
                                if !conflict.is_null() {
                                    PreParser::report_var_redeclaration_in(Self::impl_(this), conflict, inner_scope);
                                }
                            }
                        }
                        Scope::set_end_position(Self::scope(this), Self::end_position(this));
                        catch_block = PreParserFactory::new_block_bool_pre_parser_scoped_statement_list(
                            Self::factory(this),
                            false,
                            catch_statements,
                        );
                        PreParserBlock::set_scope(
                            PreParserBlock::arrow(&raw mut catch_block),
                            Scope::finalize_block_scope(Self::scope(this)),
                        );
                    }
                }
                Scope::set_end_position(catch_info.scope, Self::end_position(this));
            } else {
                catch_block =
                    Self::parse_block::<PreParserBlock>(this, std::ptr::null_mut::<ZoneList<*const AstRawString>>());
            }
        }
        let mut finally_block = PreParser::null_block();
        if Self::check(this, TokenValue::Finally) {
            finally_block =
                Self::parse_block::<PreParserBlock>(this, std::ptr::null_mut::<ZoneList<*const AstRawString>>());
        }
        if Self::has_error(this) {
            return PreParser::null_statement();
        }
        PreParser::rewrite_try_statement(
            Self::impl_(this),
            try_block.base,
            catch_block.base,
            catch_range,
            finally_block.base,
            finally_range,
            &raw const catch_info,
            pos,
        )
    }

    pub unsafe fn parse_for_statement(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        // Either a standard for loop
        //   for (<init>; <cond>; <next>) { ... }
        // or a for-each loop
        //   for (<each> of|in <iterable>) { ... }
        //
        // We parse a declaration/expression after the 'for (' and then read the first
        // expression/declaration before we know if this is a for or a for-each.
        let _loop_scope = rt::scoped(<FunctionStateLoopScope<PreParser>>::new((*this).function_state));
        let stmt_pos = Self::peek_position(this);
        rt::scoped!(
            ForInfo<PreParser>,
            for_info = <ForInfo<PreParser>>::new::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
                PreParserFormalParameters,
                PreParserStatement,
            >(this)
        );
        Self::consume(this, TokenValue::For);
        Self::expect(this, TokenValue::LeftParen);
        let starts_with_let = matches!(Self::peek(this), TokenValue::Let);
        let starts_with_using_or_await_using_keyword = Self::if_starts_with_using_or_await_using_keyword(this);
        if matches!(Self::peek(this), TokenValue::Const)
            || (starts_with_let && Self::is_next_let_keyword(this))
            || starts_with_using_or_await_using_keyword
        {
            // The initializer contains lexical declarations,
            // so create an in-between scope.
            let _for_state =
                rt::scoped(ParserBaseBlockState::<PreParser>::with_zone(Self::zone(this), &raw mut (*this).scope));
            Scope::set_start_position(Self::scope(this), Self::position(this));
            // Also record whether inner functions or evals are found inside
            // this loop, as this information is used to simplify the desugaring
            // if none are found.
            let _recording_scope = rt::scoped(<FunctionOrEvalRecordingScope<PreParser>>::new((*this).function_state));
            // Create an inner block scope which will be the parent scope of scopes
            // possibly created by ParseVariableDeclarations.
            let inner_block_scope = Self::new_scope(this, ScopeType::BLOCK_SCOPE);
            Scope::set_start_position(inner_block_scope, Self::end_position(this));
            {
                let _inner_state =
                    rt::scoped(ParserBaseBlockState::<PreParser>::new(&raw mut (*this).scope, inner_block_scope));
                Self::parse_variable_declarations(
                    this,
                    VariableDeclarationContext::ForStatement,
                    &raw mut for_info.parsing_result,
                    &raw mut for_info.bound_names,
                );
            }
            for_info.position = Self::position(this);
            if Self::check_in_or_of(this, &raw mut for_info.mode) {
                Scope::set_is_hidden(Self::scope(this));
                if starts_with_using_or_await_using_keyword && matches!(for_info.mode, VisitMode::ENUMERATE) {
                    Self::report_message_at_pre_parser(
                        Self::impl_(this) as *mut Self,
                        *Scanner::location(Self::scanner(this)),
                        MessageTemplate::InvalidUsingInForInLoop,
                    );
                }
                return Self::parse_for_each_statement_with_declarations(
                    this,
                    stmt_pos,
                    &raw mut for_info,
                    labels,
                    own_labels,
                    inner_block_scope,
                );
            }
            Self::expect(this, TokenValue::Semicolon);
            // Parse the remaining code in the inner block scope since the declaration
            // above was parsed there. We'll finalize the unnecessary outer block scope
            // after parsing the rest of the loop.
            let result: PreParserStatement = {
                let _inner_state =
                    rt::scoped(ParserBaseBlockState::<PreParser>::new(&raw mut (*this).scope, inner_block_scope));
                let mut init =
                    PreParser::build_initialization_block(Self::impl_(this), &raw mut for_info.parsing_result);
                Self::parse_standard_for_loop_with_lexical_declarations(
                    this,
                    stmt_pos,
                    init,
                    &raw mut for_info,
                    labels,
                    own_labels,
                )
            };
            Scope::finalize_block_scope(Self::scope(this));
            return result;
        }
        let mut init = PreParser::null_statement();
        if matches!(Self::peek(this), TokenValue::Var) {
            Self::parse_variable_declarations(
                this,
                VariableDeclarationContext::ForStatement,
                &raw mut for_info.parsing_result,
                &raw mut for_info.bound_names,
            );
            for_info.position = Self::position(this);
            if Self::check_in_or_of(this, &raw mut for_info.mode) {
                return Self::parse_for_each_statement_with_declarations(
                    this,
                    stmt_pos,
                    &raw mut for_info,
                    labels,
                    own_labels,
                    Self::scope(this),
                );
            }
            init = PreParser::build_initialization_block(Self::impl_(this), &raw mut for_info.parsing_result);
        } else if !matches!(Self::peek(this), TokenValue::Semicolon) {
            // The initializer does not contain declarations.
            let next_loc = *Scanner::peek_location(Self::scanner(this));
            let lhs_beg_pos = next_loc.beg_pos;
            let lhs_end_pos: i32;
            let is_for_each: bool;
            let mut expression: PreParserExpression;
            {
                rt::object!(
                    ExpressionParsingScope<ParserTypesPreParser>,
                    parsing_scope = <ExpressionParsingScope<ParserTypesPreParser>>::construct::<
                        PreParserFuncNameInferrer,
                        PreParserFactory,
                        PreParserFormalParameters,
                        PreParserStatement,
                    >(Self::impl_(this), ExpressionScopeScopeType::Expression)
                );
                let _scope = rt::scoped(<AcceptINScope<
                    PreParser,
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    ParserTypesPreParser,
                >>::new(this, false));
                expression = Self::parse_expression_cover_grammar(this);
                // `for (async of` is disallowed but `for (async.x of` is allowed, so
                // check if the token is Async after parsing the expression.
                let expression_is_async = PreParser::is_identifier(expression)
                    && matches!(Scanner::current_token(Self::scanner(this)), TokenValue::Async);
                // Initializer is reference followed by in/of.
                lhs_end_pos = Self::end_position(this);
                is_for_each = Self::check_in_or_of(this, &raw mut for_info.mode);
                if is_for_each {
                    if (starts_with_let || expression_is_async) && matches!(for_info.mode, VisitMode::ITERATE) {
                        Self::report_message_at_pre_parser(
                            Self::impl_(this) as *mut Self,
                            next_loc,
                            if starts_with_let { MessageTemplate::ForOfLet } else { MessageTemplate::ForOfAsync },
                        );
                        return PreParser::null_statement();
                    }
                    if (*PreParserExpression::arrow(&raw mut expression)).is_pattern() {
                        <ExpressionParsingScope<ParserTypesPreParser>>::validate_pattern_with_expression(
                            parsing_scope,
                            expression,
                            lhs_beg_pos,
                            lhs_end_pos,
                            0,
                        );
                    } else {
                        expression = <ExpressionParsingScope<ParserTypesPreParser>>::validate_and_rewrite_reference(
                            parsing_scope,
                            expression,
                            lhs_beg_pos,
                            lhs_end_pos,
                        );
                    }
                } else {
                    <ExpressionParsingScope<ParserTypesPreParser>>::validate_expression::<
                        PreParserFuncNameInferrer,
                        PreParserFactory,
                        PreParserFormalParameters,
                        PreParserStatement,
                    >(parsing_scope);
                }
            }
            if is_for_each {
                return Self::parse_for_each_statement_without_declarations(
                    this,
                    stmt_pos,
                    expression,
                    lhs_beg_pos,
                    lhs_end_pos,
                    &raw mut for_info,
                    labels,
                    own_labels,
                );
            }
            // Initializer is just an expression.
            init = PreParserFactory::new_expression_statement(Self::factory(this), expression, lhs_beg_pos);
        }
        Self::expect(this, TokenValue::Semicolon);
        // Standard 'for' loop, we have parsed the initializer at this point.
        let mut cond = PreParser::null_expression();
        let mut next = PreParser::null_statement();
        let mut body = PreParser::null_statement();
        let loop_ = Self::parse_standard_for_loop(
            this,
            stmt_pos,
            labels,
            own_labels,
            &raw mut cond,
            &raw mut next,
            &raw mut body,
        );
        if Self::has_error(this) {
            return PreParser::null_statement();
        }
        loop_
    }

    pub unsafe fn parse_for_each_statement_with_declarations(
        this: *mut Self,
        stmt_pos: i32,
        for_info: *mut ForInfo<PreParser>,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
        inner_block_scope: *mut Scope,
    ) -> PreParserStatement {
        // Just one declaration followed by in/of.
        if VectorDeclarationParsingResultDeclaration_2::size(&raw const (*for_info).parsing_result.declarations) != 1 {
            Self::report_message_at::<i8>(
                Self::impl_(this) as *mut Self,
                (*for_info).parsing_result.bindings_loc,
                MessageTemplate::ForInOfLoopMultiBindings,
                ForEachStatement::visit_mode_string((*for_info).mode),
            );
            return PreParser::null_statement();
        }
        if (*for_info).parsing_result.first_initializer_loc.is_valid()
            && (is_strict(Self::language_mode(this))
                || matches!((*for_info).mode, VisitMode::ITERATE)
                || is_lexical_variable_mode((*for_info).parsing_result.descriptor.mode)
                || !PreParser::is_identifier(
                    (*VectorDeclarationParsingResultDeclaration_2::index_mut(
                        &raw mut (*for_info).parsing_result.declarations,
                        0,
                    ))
                    .pattern,
                ))
        {
            Self::report_message_at::<i8>(
                Self::impl_(this) as *mut Self,
                (*for_info).parsing_result.first_initializer_loc,
                MessageTemplate::ForInOfLoopInitializer,
                ForEachStatement::visit_mode_string((*for_info).mode),
            );
            return PreParser::null_statement();
        }
        let mut init_block = PreParser::rewrite_for_var_in_legacy(Self::impl_(this), for_info);
        let loop_ = PreParserFactory::new_for_each_statement(Self::factory(this), (*for_info).mode, stmt_pos);
        rt::object!(
            ParserBaseTarget<PreParser>,
            target = <ParserBaseTarget<PreParser>>::construct::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
                PreParserFormalParameters,
            >(this, loop_, labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS)
        );
        let enumerable_block_scope = Self::new_scope(this, ScopeType::BLOCK_SCOPE);
        Scope::set_start_position(enumerable_block_scope, Self::position(this));
        Scope::set_is_hidden(enumerable_block_scope);
        let enumerable: PreParserExpression = {
            let _block_state =
                rt::scoped(ParserBaseBlockState::<PreParser>::new(&raw mut (*this).scope, enumerable_block_scope));
            if matches!((*for_info).mode, VisitMode::ITERATE) {
                Self::parse_assignment_expression::<PreParserExpression>(this)
            } else {
                Self::parse_expression::<PreParserExpression>(this)
            }
        };
        Scope::set_end_position(enumerable_block_scope, Self::end_position(this));
        Self::expect(this, TokenValue::RightParen);
        let mut body_block = PreParser::null_block();
        {
            let _block_state =
                rt::scoped(ParserBaseBlockState::<PreParser>::new(&raw mut (*this).scope, inner_block_scope));
            let body_range = rt::room!(PreParserSourceRange);
            let body = Self::parse_statement(
                this,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            );
            if is_lexical_variable_mode((*for_info).parsing_result.descriptor.mode) {
                Scope::set_end_position(Self::scope(this), Self::end_position(this));
                PreParserBlock::set_scope(
                    PreParserBlock::arrow(&raw mut body_block),
                    Scope::finalize_block_scope(Self::scope(this)),
                );
            }
        }
        init_block = PreParser::create_for_each_statement_tdz(Self::impl_(this), init_block, for_info);
        // Parsed for-in loop w/ variable declarations.
        if !PreParser::is_null_pre_parser_block(init_block) {
            if is_lexical_variable_mode((*for_info).parsing_result.descriptor.mode) {
                Scope::set_end_position(Self::scope(this), Self::end_position(this));
                PreParserBlock::set_scope(
                    PreParserBlock::arrow(&raw mut init_block),
                    Scope::finalize_block_scope(Self::scope(this)),
                );
            }
            return init_block.base;
        }
        loop_
    }

    pub unsafe fn parse_for_each_statement_without_declarations(
        this: *mut Self,
        stmt_pos: i32,
        expression: PreParserExpression,
        lhs_beg_pos: i32,
        lhs_end_pos: i32,
        for_info: *mut ForInfo<PreParser>,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        let loop_ = PreParserFactory::new_for_each_statement(Self::factory(this), (*for_info).mode, stmt_pos);
        rt::object!(
            ParserBaseTarget<PreParser>,
            target = <ParserBaseTarget<PreParser>>::construct::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
                PreParserFormalParameters,
            >(this, loop_, labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS)
        );
        let enumerable: PreParserExpression = if matches!((*for_info).mode, VisitMode::ITERATE) {
            Self::parse_assignment_expression::<PreParserExpression>(this)
        } else {
            Self::parse_expression::<PreParserExpression>(this)
        };
        Self::expect(this, TokenValue::RightParen);
        let body_range = rt::room!(PreParserSourceRange);
        let body = Self::parse_statement(
            this,
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
        );
        if Self::has_error(this) {
            return PreParser::null_statement();
        }
        loop_
    }

    pub unsafe fn parse_standard_for_loop_with_lexical_declarations(
        this: *mut Self,
        stmt_pos: i32,
        init: PreParserStatement,
        for_info: *mut ForInfo<PreParser>,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        // The condition and the next statement of the for loop must be parsed
        // in a new scope when desugaring per-iteration let bindings.
        let is_let_with_bound_names = matches!((*for_info).parsing_result.descriptor.mode, VariableMode::Let)
            && ZoneList::<*const AstRawString>::length(&raw const (*for_info).bound_names) > 0;
        let mut inner_scope: *mut Scope = std::ptr::null_mut::<Scope>();
        let mut cond = PreParser::null_expression();
        let mut next = PreParser::null_statement();
        let mut body = PreParser::null_statement();
        let loop_: PreParserStatement;
        {
            rt::scoped!(
                optional_2<ParserBaseBlockState<PreParser>, OptionalMoveBaseBlockState_2>,
                block_state = optional_2::<ParserBaseBlockState<PreParser>, OptionalMoveBaseBlockState_2>::new()
            );
            if is_let_with_bound_names {
                inner_scope = Self::new_scope(this, ScopeType::BLOCK_SCOPE);
                optional_2::<ParserBaseBlockState<PreParser>, OptionalMoveBaseBlockState_2>::emplace_0::<
                    *mut *mut Scope,
                    *mut Scope,
                    *mut *mut Scope,
                    *mut *mut Scope,
                >(&raw mut block_state, &mut &raw mut (*this).scope, &raw mut inner_scope);
                Scope::set_start_position(Self::scope(this), (*Scanner::location(Self::scanner(this))).beg_pos);
            }
            loop_ = Self::parse_standard_for_loop(
                this,
                stmt_pos,
                labels,
                own_labels,
                &raw mut cond,
                &raw mut next,
                &raw mut body,
            );
            if Self::has_error(this) {
                return PreParser::null_statement();
            }
            if is_let_with_bound_names {
                Scope::set_end_position(Self::scope(this), Self::end_position(this));
            }
        }
        Scope::set_end_position(Self::scope(this), Self::end_position(this));
        if is_let_with_bound_names {
            if <ParserBaseFunctionState<PreParser>>::contains_function_or_eval((*this).function_state) {
                Scope::set_is_hidden(Self::scope(this));
                return PreParser::desugar_let_bindings_in_for_statement(
                    Self::impl_(this),
                    loop_,
                    init,
                    &raw const cond,
                    next,
                    body,
                    inner_scope,
                    for_info,
                );
            } else {
                inner_scope = Scope::finalize_block_scope(inner_scope);
            }
        }
        let for_scope = Scope::finalize_block_scope(Self::scope(this));
        if !for_scope.is_null() {
            // Rewrite a for statement of the form
            //   for (const x = i; c; n) b
            //
            // into
            //
            //   {
            //     const x = i;
            //     for (; c; n) b
            //   }
            //
            let mut block = PreParserFactory::new_block(Self::factory(this), 2, false);
            PreParserBlock::set_scope(PreParserBlock::arrow(&raw mut block), for_scope);
            return block.base;
        }
        loop_
    }

    pub unsafe fn parse_standard_for_loop(
        this: *mut Self,
        stmt_pos: i32,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
        cond: *mut PreParserExpression,
        next: *mut PreParserStatement,
        body: *mut PreParserStatement,
    ) -> PreParserStatement {
        Self::check_stack_overflow(this);
        let loop_ = PreParserFactory::new_for_statement(Self::factory(this), stmt_pos);
        rt::object!(
            ParserBaseTarget<PreParser>,
            target = <ParserBaseTarget<PreParser>>::construct::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
                PreParserFormalParameters,
            >(this, loop_, labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS)
        );
        if !matches!(Self::peek(this), TokenValue::Semicolon) {
            *cond = Self::parse_expression::<PreParserExpression>(this);
        }
        Self::expect(this, TokenValue::Semicolon);
        if !matches!(Self::peek(this), TokenValue::RightParen) {
            let mut exp = Self::parse_expression::<PreParserExpression>(this);
            *next = PreParserFactory::new_expression_statement(
                Self::factory(this),
                exp,
                (*PreParserExpression::arrow(&raw mut exp)).position(),
            );
        }
        Self::expect(this, TokenValue::RightParen);
        let body_range = rt::room!(PreParserSourceRange);
        *body = Self::parse_statement(
            this,
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
        );
        loop_
    }

    pub unsafe fn parse_for_await_statement(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        // for await '(' ForDeclaration of AssignmentExpression ')'
        let _loop_scope = rt::scoped(<FunctionStateLoopScope<PreParser>>::new((*this).function_state));
        let stmt_pos = Self::peek_position(this);
        rt::scoped!(
            ForInfo<PreParser>,
            for_info = <ForInfo<PreParser>>::new::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
                PreParserFormalParameters,
                PreParserStatement,
            >(this)
        );
        for_info.mode = VisitMode::ITERATE;
        // Create an in-between scope for let-bound iteration variables.
        let _for_state =
            rt::scoped(ParserBaseBlockState::<PreParser>::with_zone(Self::zone(this), &raw mut (*this).scope));
        Self::expect(this, TokenValue::For);
        Self::expect(this, TokenValue::Await);
        if Scanner::literal_contains_escapes(Self::scanner(this)) {
            Self::report_unexpected_token(Self::impl_(this) as *mut Self, TokenValue::EscapedKeyword);
            return PreParser::null_statement();
        }
        Self::expect(this, TokenValue::LeftParen);
        Scope::set_start_position(Self::scope(this), Self::position(this));
        Scope::set_is_hidden(Self::scope(this));
        let loop_ = PreParserFactory::new_for_of_statement(Self::factory(this), stmt_pos, IteratorType::Async);
        // Two suspends: one for next() and one for return()
        <ParserBaseFunctionState<PreParser>>::add_suspend((*this).function_state);
        <ParserBaseFunctionState<PreParser>>::add_suspend((*this).function_state);
        rt::object!(
            ParserBaseTarget<PreParser>,
            target = <ParserBaseTarget<PreParser>>::construct::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
                PreParserFormalParameters,
            >(this, loop_, labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS)
        );
        let mut each_variable = PreParser::null_expression();
        let mut has_declarations = false;
        let inner_block_scope = Self::new_scope(this, ScopeType::BLOCK_SCOPE);
        Scope::set_start_position(inner_block_scope, Self::peek_position(this));
        let starts_with_let = matches!(Self::peek(this), TokenValue::Let);
        if matches!(Self::peek(this), TokenValue::Var)
            || matches!(Self::peek(this), TokenValue::Const)
            || (starts_with_let && Self::is_next_let_keyword(this))
            || Self::if_starts_with_using_or_await_using_keyword(this)
        {
            // The initializer contains declarations
            // 'for' 'await' '(' ForDeclaration 'of' AssignmentExpression ')'
            //     Statement
            // 'for' 'await' '(' 'var' ForBinding 'of' AssignmentExpression ')'
            //     Statement
            has_declarations = true;
            {
                let _inner_state =
                    rt::scoped(ParserBaseBlockState::<PreParser>::new(&raw mut (*this).scope, inner_block_scope));
                Self::parse_variable_declarations(
                    this,
                    VariableDeclarationContext::ForStatement,
                    &raw mut for_info.parsing_result,
                    &raw mut for_info.bound_names,
                );
            }
            for_info.position = Self::position(this);
            // Only a single declaration is allowed in for-await-of loops
            if VectorDeclarationParsingResultDeclaration_2::size(&raw const for_info.parsing_result.declarations) != 1 {
                Self::report_message_at_i8::<13>(
                    Self::impl_(this) as *mut Self,
                    for_info.parsing_result.bindings_loc,
                    MessageTemplate::ForInOfLoopMultiBindings,
                    rt::literal(b"for-await-of\0"),
                );
                return PreParser::null_statement();
            }
            // for-await-of's declarations do not permit initializers.
            if for_info.parsing_result.first_initializer_loc.is_valid() {
                Self::report_message_at_i8::<13>(
                    Self::impl_(this) as *mut Self,
                    for_info.parsing_result.first_initializer_loc,
                    MessageTemplate::ForInOfLoopInitializer,
                    rt::literal(b"for-await-of\0"),
                );
                return PreParser::null_statement();
            }
        } else {
            // The initializer does not contain declarations.
            // 'for' 'await' '(' LeftHandSideExpression 'of' AssignmentExpression ')'
            //     Statement
            if starts_with_let {
                Self::report_message_at_pre_parser(
                    Self::impl_(this) as *mut Self,
                    *Scanner::peek_location(Self::scanner(this)),
                    MessageTemplate::ForOfLet,
                );
                return PreParser::null_statement();
            }
            let lhs_beg_pos = Self::peek_position(this);
            let _inner_state =
                rt::scoped(ParserBaseBlockState::<PreParser>::new(&raw mut (*this).scope, inner_block_scope));
            rt::object!(
                ExpressionParsingScope<ParserTypesPreParser>,
                parsing_scope = <ExpressionParsingScope<ParserTypesPreParser>>::construct::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    PreParserFormalParameters,
                    PreParserStatement,
                >(Self::impl_(this), ExpressionScopeScopeType::Expression)
            );
            each_variable = Self::parse_left_hand_side_expression::<PreParserExpression>(this);
            let mut lhs = each_variable;
            let lhs_end_pos = Self::end_position(this);
            if (*PreParserExpression::arrow(&raw mut lhs)).is_pattern() {
                <ExpressionParsingScope<ParserTypesPreParser>>::validate_pattern_with_expression(
                    parsing_scope,
                    lhs,
                    lhs_beg_pos,
                    lhs_end_pos,
                    0,
                );
            } else {
                each_variable = <ExpressionParsingScope<ParserTypesPreParser>>::validate_and_rewrite_reference(
                    parsing_scope,
                    lhs,
                    lhs_beg_pos,
                    lhs_end_pos,
                );
            }
        }
        Self::expect(this, TokenValue::Of);
        let iterable_block_scope = Self::new_scope(this, ScopeType::BLOCK_SCOPE);
        Scope::set_start_position(iterable_block_scope, Self::position(this));
        Scope::set_is_hidden(iterable_block_scope);
        let iterable: PreParserExpression = {
            let _block_state =
                rt::scoped(ParserBaseBlockState::<PreParser>::new(&raw mut (*this).scope, iterable_block_scope));
            Self::parse_assignment_expression::<PreParserExpression>(this)
        };
        Scope::set_end_position(iterable_block_scope, Self::end_position(this));
        Self::expect(this, TokenValue::RightParen);
        let mut body: PreParserStatement;
        {
            let _block_state =
                rt::scoped(ParserBaseBlockState::<PreParser>::new(&raw mut (*this).scope, inner_block_scope));
            let body_range = rt::room!(PreParserSourceRange);
            body = Self::parse_statement(
                this,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            );
            Scope::set_end_position(Self::scope(this), Self::end_position(this));
            if has_declarations {
                let mut body_block = PreParser::null_block();
                PreParserBlock::set_scope(
                    PreParserBlock::arrow(&raw mut body_block),
                    Scope::finalize_block_scope(Self::scope(this)),
                );
                body = body_block.base;
            } else {
                Scope::finalize_block_scope(Self::scope(this));
            }
        }
        if !has_declarations {
            Scope::finalize_block_scope(Self::scope(this));
            return loop_;
        }
        let mut init_block =
            PreParser::create_for_each_statement_tdz(Self::impl_(this), PreParser::null_block(), &raw const for_info);
        Scope::set_end_position(Self::scope(this), Self::end_position(this));
        let for_scope = Scope::finalize_block_scope(Self::scope(this));
        // Parsed for-in loop w/ variable declarations.
        if !PreParser::is_null_pre_parser_block(init_block) {
            PreParserBlock::set_scope(PreParserBlock::arrow(&raw mut init_block), for_scope);
            return init_block.base;
        }
        loop_
    }

    pub unsafe fn check_class_method_name(
        this: *mut Self,
        name: PreParserIdentifier,
        type_: ParsePropertyKind,
        flags: ParseFunctionFlags,
        is_static: bool,
        has_seen_constructor: *mut bool,
    ) {
        let avf = Self::ast_value_factory(this);
        if PreParser::identifier_equals(
            Self::impl_(this),
            &raw const name,
            AstValueFactory::private_constructor_string(avf),
        ) {
            Self::report_message(this, MessageTemplate::ConstructorIsPrivate);
        } else if is_static {
            if PreParser::identifier_equals(Self::impl_(this), &raw const name, AstValueFactory::prototype_string(avf))
            {
                Self::report_message(this, MessageTemplate::StaticPrototype);
                return;
            }
        } else if PreParser::identifier_equals(
            Self::impl_(this),
            &raw const name,
            AstValueFactory::constructor_string(avf),
        ) {
            if !flags.eq_2(ParseFunctionFlag::IsNormal) || Self::is_accessor(type_) {
                let msg: MessageTemplate =
                    if bitand_4::<ParseFunctionFlag, u8>(flags, ParseFunctionFlag::IsGenerator).to_u8() != 0 {
                        MessageTemplate::ConstructorIsGenerator
                    } else if bitand_4::<ParseFunctionFlag, u8>(flags, ParseFunctionFlag::IsAsync).to_u8() != 0 {
                        MessageTemplate::ConstructorIsAsync
                    } else {
                        MessageTemplate::ConstructorIsAccessor
                    };
                Self::report_message(this, msg);
                return;
            }
            if *has_seen_constructor {
                Self::report_message(this, MessageTemplate::DuplicateConstructor);
                return;
            }
            *has_seen_constructor = true;
            return;
        }
    }

    pub unsafe fn check_class_field_name(this: *mut Self, name: PreParserIdentifier, is_static: bool) {
        let avf = Self::ast_value_factory(this);
        if is_static
            && PreParser::identifier_equals(Self::impl_(this), &raw const name, AstValueFactory::prototype_string(avf))
        {
            Self::report_message(this, MessageTemplate::StaticPrototype);
            return;
        }
        if PreParser::identifier_equals(Self::impl_(this), &raw const name, AstValueFactory::constructor_string(avf))
            || PreParser::identifier_equals(
                Self::impl_(this),
                &raw const name,
                AstValueFactory::private_constructor_string(avf),
            )
        {
            Self::report_message(this, MessageTemplate::ConstructorClassField);
        }
    }
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VariableDeclarationContext {
    StatementListItem,
    Statement,
    ForStatement,
}

/// ---------------------------------------------------------------------------
/// BlockState and FunctionState implement the parser's scope stack.
/// The parser's current scope is in scope. BlockState and FunctionState
/// constructors push on the scope stack and the destructors pop. They are also
/// used to hold the parser's per-funcion state.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserBaseBlockState<Impl> {
    pub scope_stack: *mut *mut Scope,
    pub outer_scope: *mut Scope,
    pub _of: std::marker::PhantomData<Impl>,
}

impl<Impl: Copy> ParserBaseBlockState<Impl> {
    #[inline]
    pub unsafe fn new(scope_stack: *mut *mut Scope, scope: *mut Scope) -> Self {
        let this = Self { scope_stack, outer_scope: *scope_stack, _of: std::marker::PhantomData };
        *this.scope_stack = scope;
        this
    }

    #[inline]
    pub unsafe fn with_zone(zone: *mut Zone, scope_stack: *mut *mut Scope) -> Self {
        Self::new(scope_stack, Zone::make_scope_scope(zone, zone, *scope_stack, ScopeType::BLOCK_SCOPE))
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { *(*this).scope_stack = (*this).outer_scope; }
}

impl<Impl: Copy> rt::Destroy for ParserBaseBlockState<Impl> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserBaseBlockState<Impl>) { ParserBaseBlockState::<Impl>::destroy(this) }
}

// ---------------------------------------------------------------------------
// Target is a support class to facilitate manipulation of the
// Parser's target_stack (the stack of potential 'break' and
// 'continue' statement targets). Upon construction, a new target is
// added; it is removed upon destruction.

/// |labels| is a list of all labels that can be used as a target for break.
/// |own_labels| is a list of all labels that an iteration statement is
/// directly prefixed with, i.e. all the labels that a continue statement in
/// the body can use to continue this iteration statement. This is always a
/// subset of |labels|.
///
/// Example: "l1: { l2: if (b) l3: l4: for (;;) s }"
/// labels() of the Block will be l1.
/// labels() of the ForStatement will be l2, l3, l4.
/// own_labels() of the ForStatement will be l3, l4.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserBaseTarget<Impl, T = PreParserStatement> {
    pub stack: *mut *mut ParserBaseTarget<Impl, T>,
    pub statement: T,
    pub labels: *const ZoneList<*const AstRawString>,
    pub own_labels: *const ZoneList<*const AstRawString>,
    pub target_type: TargetType,
    pub previous: *mut ParserBaseTarget<Impl, T>,
    pub _of: std::marker::PhantomData<Impl>,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum TargetType {
    TARGET_FOR_ANONYMOUS,
    TARGET_FOR_NAMED_ONLY,
}

impl<Impl: Copy, T: Copy> ParserBaseTarget<Impl, T> {
    #[inline]
    pub unsafe fn construct<U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        parser: *mut ParserBase<Impl, U, V, W, X, T>,
        statement: T,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
        target_type: TargetType,
    ) {
        (*this).stack = ParserBaseFunctionState::<Impl, T>::target_stack_address((*parser).function_state);
        (*this).statement = statement;
        (*this).labels = labels;
        (*this).own_labels = own_labels;
        (*this).target_type = target_type;
        (*this).previous = *(*this).stack;
        *(*this).stack = this;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { *(*this).stack = (*this).previous; }

    #[inline]
    pub unsafe fn previous(this: *const Self) -> *const Self { (*this).previous }

    #[inline]
    pub unsafe fn statement(this: *const Self) -> T { (*this).statement }

    #[inline]
    pub unsafe fn labels(this: *const Self) -> *const ZoneList<*const AstRawString> { (*this).labels }

    #[inline]
    pub unsafe fn own_labels(this: *const Self) -> *const ZoneList<*const AstRawString> { (*this).own_labels }

    #[inline]
    pub unsafe fn is_target_for_anonymous(this: *const Self) -> bool {
        matches!((*this).target_type, TargetType::TARGET_FOR_ANONYMOUS)
    }
}

impl ParserBaseTarget<Parser, *mut BreakableStatement> {
    #[inline]
    pub unsafe fn is_iteration(this: *const Self) -> bool {
        Parser::is_iteration_statement((*this).statement as *mut Statement)
    }
}

impl ParserBaseTarget<PreParser> {
    #[inline]
    pub unsafe fn is_iteration(this: *const Self) -> bool { PreParser::is_iteration_statement((*this).statement) }
}

impl<Impl: Copy, T: Copy> rt::Destroy for ParserBaseTarget<Impl, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserBaseTarget<Impl, T>) { ParserBaseTarget::<Impl, T>::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserBaseFunctionState<Impl, T = PreParserStatement> {
    pub base: ParserBaseBlockState<Impl>,
    /// Properties count estimation.
    pub expected_property_count: i32,
    /// How many suspends are needed for this function.
    pub suspend_count: i32,
    /// How deeply nested we currently are in this function.
    pub loop_nesting_depth: i32,
    pub function_state_stack: *mut *mut ParserBaseFunctionState<Impl, T>,
    pub outer_function_state: *mut ParserBaseFunctionState<Impl, T>,
    pub scope: *mut DeclarationScope,
    pub kind: FunctionKind,
    pub target_stack: *mut ParserBaseTarget<Impl, T>,
    /// A reason, if any, why this function should not be optimized.
    pub dont_optimize_reason: BailoutReason,
    /// Record whether the next (=== immediately following) function literal is
    /// preceded by a parenthesis / exclamation mark. Also record the previous
    /// state.
    /// These are managed by the FunctionState constructor; the caller may only
    /// call set_next_function_is_likely_called.
    pub next_function_is_likely_called: bool,
    pub previous_function_was_likely_called: bool,
    /// Track if a function or eval occurs within this FunctionState
    pub contains_function_or_eval: bool,
    pub _of: std::marker::PhantomData<Impl>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionOrEvalRecordingScope<Impl, T = PreParserStatement> {
    pub state_and_prev_value: PointerWithPayload<ParserBaseFunctionState<Impl, T>, bool, 1>,
    pub _of: std::marker::PhantomData<(Impl, T)>,
}

impl<Impl: Copy, T: Copy> FunctionOrEvalRecordingScope<Impl, T> {
    #[inline]
    pub unsafe fn new(state: *mut ParserBaseFunctionState<Impl, T>) -> Self {
        let this = Self {
            state_and_prev_value:
                PointerWithPayload::<ParserBaseFunctionState<Impl, T>, bool, 1>::with_pointer_and_payload::<
                    *mut ParserBaseFunctionState<Impl, T>,
                >(state, (*state).contains_function_or_eval),
            _of: std::marker::PhantomData,
        };
        (*state).contains_function_or_eval = false;
        this
    }

    #[inline]
    pub unsafe fn destroy<const N: usize>(this: *mut Self) {
        let found = (*(*this).state_and_prev_value.arrow::<N>()).contains_function_or_eval;
        if !found {
            (*(*this).state_and_prev_value.arrow::<N>()).contains_function_or_eval =
                (*this).state_and_prev_value.get_payload();
        }
    }
}

impl rt::Destroy for FunctionOrEvalRecordingScope<Parser, *mut BreakableStatement> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionOrEvalRecordingScope<Parser, *mut BreakableStatement>) {
        FunctionOrEvalRecordingScope::<Parser, *mut BreakableStatement>::destroy::<
            { PointerWithPayloadFunctionState::POINTER_MASK },
        >(this)
    }
}

impl rt::Destroy for FunctionOrEvalRecordingScope<PreParser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionOrEvalRecordingScope<PreParser>) {
        <FunctionOrEvalRecordingScope<PreParser>>::destroy::<
            { PointerWithPayload::<ParserBaseFunctionState<PreParser>, bool, 1>::POINTER_MASK },
        >(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionStateLoopScope<Impl, T = PreParserStatement> {
    pub function_state: *mut ParserBaseFunctionState<Impl, T>,
    pub _of: std::marker::PhantomData<Impl>,
}

impl<Impl: Copy, T: Copy> FunctionStateLoopScope<Impl, T> {
    #[inline]
    pub unsafe fn new(function_state: *mut ParserBaseFunctionState<Impl, T>) -> Self {
        let this = Self { function_state, _of: std::marker::PhantomData };
        (*this.function_state).loop_nesting_depth = (*this.function_state).loop_nesting_depth.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        (*(*this).function_state).loop_nesting_depth = (*(*this).function_state).loop_nesting_depth.wrapping_sub(1);
    }
}

impl<Impl: Copy, T: Copy> rt::Destroy for FunctionStateLoopScope<Impl, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionStateLoopScope<Impl, T>) { FunctionStateLoopScope::<Impl, T>::destroy(this) }
}

impl<Impl: Copy, T: Copy> ParserBaseFunctionState<Impl, T> {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        function_state_stack: *mut *mut Self,
        scope_stack: *mut *mut Scope,
        scope: *mut DeclarationScope,
    ) {
        Self::construct_with_kind(
            this,
            function_state_stack,
            scope_stack,
            scope,
            DeclarationScope::function_kind(scope),
        );
    }

    #[inline]
    pub unsafe fn add_property(this: *mut Self) {
        (*this).expected_property_count = (*this).expected_property_count.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn expected_property_count(this: *mut Self) -> i32 { (*this).expected_property_count }

    #[inline]
    pub unsafe fn disable_optimization(this: *mut Self, reason: BailoutReason) {
        (*this).dont_optimize_reason = reason;
    }

    #[inline]
    pub unsafe fn add_suspend(this: *mut Self) { (*this).suspend_count = (*this).suspend_count.wrapping_add(1); }

    #[inline]
    pub unsafe fn suspend_count(this: *const Self) -> i32 { (*this).suspend_count }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> FunctionKind { (*this).kind }

    #[inline]
    pub unsafe fn next_function_is_likely_called(this: *const Self) -> bool { (*this).next_function_is_likely_called }

    #[inline]
    pub unsafe fn previous_function_was_likely_called(this: *const Self) -> bool {
        (*this).previous_function_was_likely_called
    }

    #[inline]
    pub unsafe fn set_next_function_is_likely_called(this: *mut Self) {
        (*this).next_function_is_likely_called = !V8_FLAGS.max_lazy.to_bool();
    }

    #[inline]
    pub unsafe fn record_function_or_eval_call(this: *mut Self) { (*this).contains_function_or_eval = true; }

    #[inline]
    pub unsafe fn contains_function_or_eval(this: *const Self) -> bool { (*this).contains_function_or_eval }

    #[inline]
    pub unsafe fn loop_nesting_depth(this: *const Self) -> i32 { (*this).loop_nesting_depth }

    #[inline]
    pub unsafe fn target_stack_address(this: *mut Self) -> *mut *mut ParserBaseTarget<Impl, T> {
        &raw mut (*this).target_stack
    }

    pub unsafe fn construct_with_kind(
        this: *mut Self,
        function_state_stack: *mut *mut Self,
        scope_stack: *mut *mut Scope,
        scope: *mut DeclarationScope,
        kind: FunctionKind,
    ) {
        *(this as *mut ParserBaseBlockState<Impl>) =
            ParserBaseBlockState::<Impl>::new(scope_stack, scope as *mut Scope);
        (*this).expected_property_count = 0;
        (*this).suspend_count = 0;
        (*this).loop_nesting_depth = 0;
        (*this).function_state_stack = function_state_stack;
        (*this).outer_function_state = *function_state_stack;
        (*this).scope = scope;
        (*this).kind = kind;
        (*this).target_stack = std::ptr::null_mut::<ParserBaseTarget<Impl, T>>();
        (*this).dont_optimize_reason = BailoutReason::NoReason;
        (*this).next_function_is_likely_called = false;
        (*this).previous_function_was_likely_called = false;
        (*this).contains_function_or_eval = false;
        *function_state_stack = this;
        if !(*this).outer_function_state.is_null() {
            (*(*this).outer_function_state).previous_function_was_likely_called =
                (*(*this).outer_function_state).next_function_is_likely_called;
            (*(*this).outer_function_state).next_function_is_likely_called = false;
        }
    }

    pub unsafe fn destroy(this: *mut Self) {
        *(*this).function_state_stack = (*this).outer_function_state;
        ParserBaseBlockState::<Impl>::destroy(this as *mut ParserBaseBlockState<Impl>);
    }
}

impl ParserBaseFunctionState<Parser, *mut BreakableStatement> {
    #[inline]
    pub unsafe fn scope(this: *const Self) -> *mut DeclarationScope {
        Scope::as_declaration_scope_mut((*this).scope as *mut Scope)
    }
}

impl<Impl: Copy, T: Copy> rt::Destroy for ParserBaseFunctionState<Impl, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserBaseFunctionState<Impl, T>) { ParserBaseFunctionState::<Impl, T>::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarationDescriptor<Impl> {
    pub mode: VariableMode,
    pub kind: VariableKind,
    pub declaration_pos: i32,
    pub initialization_pos: i32,
    pub _of: std::marker::PhantomData<Impl>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarationParsingResult<Impl, T = PreParserExpression> {
    pub descriptor: DeclarationDescriptor<Impl>,
    pub declarations:
        vector<DeclarationParsingResultDeclaration<Impl, T>, allocator<DeclarationParsingResultDeclaration<Impl, T>>>,
    pub first_initializer_loc: ScannerLocation,
    pub bindings_loc: ScannerLocation,
    pub _of: std::marker::PhantomData<Impl>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarationParsingResultDeclaration<Impl, T = PreParserExpression> {
    pub pattern: T,
    pub initializer: T,
    pub value_beg_pos: i32,
    pub _of: std::marker::PhantomData<Impl>,
}

impl<Impl: Copy, T: Copy> DeclarationParsingResultDeclaration<Impl, T> {
    #[inline]
    pub unsafe fn new(pattern: T, initializer: T) -> Self {
        Self { pattern, initializer, value_beg_pos: NO_SOURCE_POSITION, _of: std::marker::PhantomData }
    }
}

impl<Impl: Copy, T: Copy> DeclarationParsingResult<Impl, T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            descriptor: rt::room::<DeclarationDescriptor<Impl>>(),
            declarations: vector::<
                DeclarationParsingResultDeclaration<Impl, T>,
                allocator<DeclarationParsingResultDeclaration<Impl, T>>,
            >::new(),
            first_initializer_loc: ScannerLocation::invalid(),
            bindings_loc: ScannerLocation::invalid(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<DeclarationParsingResultDeclaration<Impl, T>, allocator<DeclarationParsingResultDeclaration<Impl, T>>>::destroy(&raw mut (*this).declarations);
    }
}

impl<Impl: Copy, T: Copy> rt::Destroy for DeclarationParsingResult<Impl, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeclarationParsingResult<Impl, T>) {
        DeclarationParsingResult::<Impl, T>::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CatchInfo<Impl, T = PreParserExpression> {
    pub pattern: T,
    pub variable: *mut Variable,
    pub scope: *mut Scope,
    pub _of: std::marker::PhantomData<Impl>,
}

impl CatchInfo<Parser, *mut Expression> {
    #[inline]
    pub unsafe fn new(parser: *mut ParserBaseParser) -> Self {
        Self {
            pattern: std::ptr::null_mut::<Expression>(),
            variable: std::ptr::null_mut::<Variable>(),
            scope: std::ptr::null_mut::<Scope>(),
            _of: std::marker::PhantomData,
        }
    }
}

impl CatchInfo<PreParser> {
    #[inline]
    pub unsafe fn new(
        parser: *mut ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
    ) -> Self {
        Self {
            pattern: PreParser::null_expression(),
            variable: std::ptr::null_mut::<Variable>(),
            scope: std::ptr::null_mut::<Scope>(),
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInfo<Impl, T = PreParserExpression> {
    pub bound_names: ZoneList<*const AstRawString>,
    pub mode: VisitMode,
    pub position: i32,
    pub parsing_result: DeclarationParsingResult<Impl, T>,
    pub _of: std::marker::PhantomData<Impl>,
}

impl<Impl: Copy, T: Copy> ForInfo<Impl, T> {
    #[inline]
    pub unsafe fn new<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        parser: *mut ParserBase<Impl, U, V, W, X, Y>,
    ) -> Self {
        Self {
            bound_names: ZoneList::<*const AstRawString>::new(1, ParserBase::<Impl, U, V, W, X, Y>::zone(parser)),
            mode: VisitMode::ENUMERATE,
            position: NO_SOURCE_POSITION,
            parsing_result: DeclarationParsingResult::<Impl, T>::new(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        DeclarationParsingResult::<Impl, T>::destroy(&raw mut (*this).parsing_result);
    }
}

impl<Impl: Copy, T: Copy> rt::Destroy for ForInfo<Impl, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInfo<Impl, T>) { ForInfo::<Impl, T>::destroy(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassInfo<Impl, T = PreParserExpression, U = PreParserPropertyList, V = U, W = T> {
    pub extends: T,
    pub public_members: U,
    pub private_members: U,
    pub static_elements: V,
    pub instance_fields: U,
    pub constructor: W,
    pub static_elements_scope: *mut DeclarationScope,
    pub instance_members_scope: *mut DeclarationScope,
    pub home_object_variable: *mut Variable,
    pub static_home_object_variable: *mut Variable,
    pub autoaccessor_count: i32,
    pub static_elements_function_id: i32,
    pub instance_members_function_id: i32,
    pub computed_field_count: i32,
    pub has_seen_constructor: bool,
    pub bits: u8,
    pub _of: std::marker::PhantomData<Impl>,
}

impl<Impl: Copy, T: Copy, U: Copy, V: Copy, W: Copy> ClassInfo<Impl, T, U, V, W> {
    #[inline(always)]
    pub unsafe fn has_static_computed_names(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_static_computed_names(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 0, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn has_static_private_methods_or_accessors(&self) -> bool {
        rt::bits_get(&raw const self.bits, 1, 1) != 0
    }

    #[inline(always)]
    pub unsafe fn set_has_static_private_methods_or_accessors(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 1, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn has_static_blocks(&self) -> bool { rt::bits_get(&raw const self.bits, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_static_blocks(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 2, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn requires_brand(&self) -> bool { rt::bits_get(&raw const self.bits, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_requires_brand(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 3, 1, value as u8) }

    #[inline(always)]
    pub unsafe fn is_anonymous(&self) -> bool { rt::bits_get(&raw const self.bits, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_anonymous(&mut self, value: bool) { rt::bits_set(&raw mut self.bits, 4, 1, value as u8) }
}

impl ClassInfoParser {
    #[inline]
    pub unsafe fn new(parser: *mut ParserBaseParser) -> Self {
        Self {
            extends: std::ptr::null_mut::<Expression>(),
            public_members: Parser::new_class_property_list(ParserBaseParser::impl_(parser), 4),
            private_members: Parser::new_class_property_list(ParserBaseParser::impl_(parser), 4),
            static_elements: Parser::new_class_static_element_list(ParserBaseParser::impl_(parser), 4),
            instance_fields: Parser::new_class_property_list(ParserBaseParser::impl_(parser), 4),
            constructor: std::ptr::null_mut::<FunctionLiteral>(),
            static_elements_scope: std::ptr::null_mut::<DeclarationScope>(),
            instance_members_scope: std::ptr::null_mut::<DeclarationScope>(),
            home_object_variable: std::ptr::null_mut::<Variable>(),
            static_home_object_variable: std::ptr::null_mut::<Variable>(),
            autoaccessor_count: 0,
            static_elements_function_id: -1,
            instance_members_function_id: -1,
            computed_field_count: 0,
            has_seen_constructor: false,
            bits: 0,
            _of: std::marker::PhantomData,
        }
    }
}

impl ClassInfo<PreParser> {
    #[inline]
    pub unsafe fn new(
        parser: *mut ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
    ) -> Self {
        Self {
            extends: PreParser::null_expression(),
            public_members: PreParser::new_class_property_list(
                <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::impl_(
                    parser,
                ),
                4,
            ),
            private_members: PreParser::new_class_property_list(
                <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::impl_(
                    parser,
                ),
                4,
            ),
            static_elements: PreParser::new_class_static_element_list(
                <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::impl_(
                    parser,
                ),
                4,
            ),
            instance_fields: PreParser::new_class_property_list(
                <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::impl_(
                    parser,
                ),
                4,
            ),
            constructor: PreParser::null_expression(),
            static_elements_scope: std::ptr::null_mut::<DeclarationScope>(),
            instance_members_scope: std::ptr::null_mut::<DeclarationScope>(),
            home_object_variable: std::ptr::null_mut::<Variable>(),
            static_home_object_variable: std::ptr::null_mut::<Variable>(),
            autoaccessor_count: 0,
            static_elements_function_id: -1,
            instance_members_function_id: -1,
            computed_field_count: 0,
            has_seen_constructor: false,
            bits: 0,
            _of: std::marker::PhantomData,
        }
    }
}

impl<Impl: Copy, T: Copy, U: Copy, V: Copy, W: Copy> ClassInfo<Impl, T, U, V, W> {
    #[inline]
    pub unsafe fn has_static_elements(this: *const Self) -> bool { !(*this).static_elements_scope.is_null() }

    #[inline]
    pub unsafe fn has_instance_members(this: *const Self) -> bool { !(*this).instance_members_scope.is_null() }

    #[inline]
    pub unsafe fn ensure_static_elements_scope<X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        this: *mut Self,
        parser: *mut ParserBase<Impl, X, Y, Z, T2, T2_2>,
        beg_pos: i32,
        info_id: i32,
    ) -> *mut DeclarationScope {
        if !Self::has_static_elements(this) {
            let kind: FunctionKind = if Self::has_instance_members(this) {
                FunctionKind::ClassStaticInitializerFunctionPrecededByMember
            } else {
                FunctionKind::ClassStaticInitializerFunction
            };
            (*this).static_elements_scope =
                ParserBase::<Impl, X, Y, Z, T2, T2_2>::new_function_scope(parser, kind, std::ptr::null_mut::<Zone>());
            Scope::set_language_mode((*this).static_elements_scope as *mut Scope, LanguageMode::Strict);
            Scope::set_start_position((*this).static_elements_scope as *mut Scope, beg_pos);
            DeclarationScope::set_class_initializer_allows_await(
                (*this).static_elements_scope,
                ParserBase::<Impl, X, Y, Z, T2, T2_2>::is_await_allowed(parser),
            );
            (*this).static_elements_function_id = info_id;
            // Actually consume the id. The id that was passed in might be an
            // earlier id in case of computed property names.
            ParserBase::<Impl, X, Y, Z, T2, T2_2>::get_next_info_id(parser);
        }
        (*this).static_elements_scope
    }

    #[inline]
    pub unsafe fn ensure_instance_members_scope<X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        this: *mut Self,
        parser: *mut ParserBase<Impl, X, Y, Z, T2, T2_2>,
        beg_pos: i32,
        info_id: i32,
    ) -> *mut DeclarationScope {
        if !Self::has_instance_members(this) {
            let kind: FunctionKind = if Self::has_static_elements(this) {
                FunctionKind::ClassMembersInitializerFunctionPrecededByStatic
            } else {
                FunctionKind::ClassMembersInitializerFunction
            };
            (*this).instance_members_scope =
                ParserBase::<Impl, X, Y, Z, T2, T2_2>::new_function_scope(parser, kind, std::ptr::null_mut::<Zone>());
            Scope::set_language_mode((*this).instance_members_scope as *mut Scope, LanguageMode::Strict);
            Scope::set_start_position((*this).instance_members_scope as *mut Scope, beg_pos);
            DeclarationScope::set_class_initializer_allows_await(
                (*this).instance_members_scope,
                ParserBase::<Impl, X, Y, Z, T2, T2_2>::is_await_allowed(parser),
            );
            (*this).instance_members_function_id = info_id;
            // Actually consume the id. The id that was passed in might be an
            // earlier id in case of computed property names.
            ParserBase::<Impl, X, Y, Z, T2, T2_2>::get_next_info_id(parser);
        }
        (*this).instance_members_scope
    }
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PropertyPosition {
    ObjectLiteral,
    ClassLiteral,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParsePropertyInfo<Impl, T = ParserTypesParser, U = PreParserIdentifier> {
    pub accumulation_scope: *mut AccumulationScope<T, Impl>,
    pub name: U,
    pub position: PropertyPosition,
    pub function_flags: ParseFunctionFlags,
    pub kind: ParsePropertyKind,
    pub is_computed_name: bool,
    pub is_private: bool,
    pub is_static: bool,
    pub is_rest: bool,
    pub allow_reindex_scope: OptionalAllowReindexScope,
    pub _of: std::marker::PhantomData<T>,
}

impl ParsePropertyInfo<Parser, ParserTypesParser, *const AstRawString> {
    #[inline]
    pub unsafe fn new(
        parser: *mut ParserBaseParser,
        accumulation_scope: *mut AccumulationScope<ParserTypesParser, Parser>,
    ) -> Self {
        Self {
            accumulation_scope,
            name: std::ptr::null::<AstRawString>(),
            position: PropertyPosition::ClassLiteral,
            function_flags: ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsNormal),
            kind: ParsePropertyKind::NotSet,
            is_computed_name: false,
            is_private: false,
            is_static: false,
            is_rest: false,
            allow_reindex_scope: OptionalAllowReindexScope::new(),
            _of: std::marker::PhantomData,
        }
    }
}

impl ParsePropertyInfo<PreParser, ParserTypesPreParser> {
    #[inline]
    pub unsafe fn new(
        parser: *mut ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>,
        accumulation_scope: *mut AccumulationScope<ParserTypesPreParser>,
    ) -> Self {
        Self {
            accumulation_scope,
            name: PreParser::null_identifier(),
            position: PropertyPosition::ClassLiteral,
            function_flags: ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsNormal),
            kind: ParsePropertyKind::NotSet,
            is_computed_name: false,
            is_private: false,
            is_static: false,
            is_rest: false,
            allow_reindex_scope: OptionalAllowReindexScope::new(),
            _of: std::marker::PhantomData,
        }
    }
}

impl<Impl: Copy, T: Copy, U: Copy> ParsePropertyInfo<Impl, T, U> {
    #[inline]
    pub unsafe fn parse_property_kind_from_token(this: *mut Self, token: TokenValue) -> bool {
        // This returns true, setting the property kind, iff the given token is
        // one which must occur after a property name, indicating that the
        // previous token was in fact a name and not a modifier (like the "get" in
        // "get x").
        match token {
            TokenValue::Colon => {
                (*this).kind = ParsePropertyKind::Value;
                return true;
            }
            TokenValue::Comma => {
                (*this).kind = ParsePropertyKind::Shorthand;
                return true;
            }
            TokenValue::RightBrace => {
                (*this).kind = ParsePropertyKind::ShorthandOrClassField;
                return true;
            }
            TokenValue::Assign => {
                (*this).kind = ParsePropertyKind::Assign;
                return true;
            }
            TokenValue::LeftParen => {
                (*this).kind = ParsePropertyKind::Method;
                return true;
            }
            TokenValue::Mul | TokenValue::Semicolon | TokenValue::Eos => {
                (*this).kind = ParsePropertyKind::ClassField;
                return true;
            }
            _ => {}
        }
        false
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { OptionalAllowReindexScope::destroy(&raw mut (*this).allow_reindex_scope); }
}

impl<Impl: Copy, T: Copy, U: Copy> rt::Destroy for ParsePropertyInfo<Impl, T, U> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParsePropertyInfo<Impl, T, U>) { ParsePropertyInfo::<Impl, T, U>::destroy(this) }
}

/// Whether we're parsing a single-expression arrow function or something else.
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum FunctionBodyType {
    Expression,
    Block,
}

#[repr(u32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SubFunctionKind {
    Function,
    NonStaticMethod,
    StaticMethod,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AcceptINScope<
    Impl,
    T = PreParserFuncNameInferrer,
    U = ast::AstNodeFactory,
    V = ParserTypesParser,
    W = PreParserFormalParameters,
    X = PreParserStatement,
> {
    pub parser: *mut ParserBase<Impl, T, U, V, W, X>,
    pub previous_accept_in: bool,
    pub _of: std::marker::PhantomData<V>,
}

impl<Impl: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> AcceptINScope<Impl, T, U, V, W, X> {
    #[inline]
    pub unsafe fn new(parser: *mut ParserBase<Impl, T, U, V, W, X>, accept_in: bool) -> Self {
        let this = Self { parser, previous_accept_in: (*parser).accept_in, _of: std::marker::PhantomData };
        (*this.parser).accept_in = accept_in;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).parser).accept_in = (*this).previous_accept_in; }
}

impl<Impl: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> rt::Destroy for AcceptINScope<Impl, T, U, V, W, X> {
    #[inline(always)]
    unsafe fn destroy(this: *mut AcceptINScope<Impl, T, U, V, W, X>) {
        AcceptINScope::<Impl, T, U, V, W, X>::destroy(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterParsingScope<Impl, T = PreParserFormalParameters> {
    pub parser: *mut Impl,
    pub parent_parameters: *mut T,
}

impl<Impl: Copy, T: Copy> ParameterParsingScope<Impl, T> {
    #[inline]
    pub unsafe fn new<U: Copy, V: Copy, W: Copy, X: Copy>(parser: *mut Impl, parameters: *mut T) -> Self {
        let mut this = Self { parser, parent_parameters: std::ptr::null_mut::<T>() };
        this.parent_parameters = (*(this.parser as *mut ParserBase<Impl, U, V, W, T, X>)).parameters;
        (*(this.parser as *mut ParserBase<Impl, U, V, W, T, X>)).parameters = parameters;
        this
    }

    #[inline]
    pub unsafe fn destroy<U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self) {
        (*((*this).parser as *mut ParserBase<Impl, U, V, W, T, X>)).parameters = (*this).parent_parameters;
    }
}

impl rt::Destroy for ParameterParsingScope<Parser, ParserFormalParameters> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParameterParsingScope<Parser, ParserFormalParameters>) {
        ParameterParsingScope::<Parser, ParserFormalParameters>::destroy::<
            FuncNameInferrer,
            ast::AstNodeFactory,
            ParserTypesParser,
            *mut BreakableStatement,
        >(this)
    }
}

impl rt::Destroy for ParameterParsingScope<PreParser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParameterParsingScope<PreParser>) {
        <ParameterParsingScope<PreParser>>::destroy::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            ParserTypesPreParser,
            PreParserStatement,
        >(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionParsingScope<Impl, T = ParserTypesParser> {
    pub parser: *mut Impl,
    pub expression_scope: *mut ExpressionScope<T, Impl>,
    pub _of: std::marker::PhantomData<T>,
}

impl<Impl: Copy, T: Copy> FunctionParsingScope<Impl, T> {
    #[inline]
    pub unsafe fn new<U: Copy, V: Copy, W: Copy, X: Copy>(parser: *mut Impl) -> Self {
        let mut this = Self {
            parser,
            expression_scope: std::ptr::null_mut::<ExpressionScope<T, Impl>>(),
            _of: std::marker::PhantomData,
        };
        this.expression_scope = (*(this.parser as *mut ParserBase<Impl, U, V, T, W, X>)).expression_scope;
        (*(this.parser as *mut ParserBase<Impl, U, V, T, W, X>)).expression_scope =
            std::ptr::null_mut::<ExpressionScope<T, Impl>>();
        this
    }

    #[inline]
    pub unsafe fn destroy<U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self) {
        (*((*this).parser as *mut ParserBase<Impl, U, V, T, W, X>)).expression_scope = (*this).expression_scope;
    }
}

impl rt::Destroy for FunctionParsingScope<Parser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionParsingScope<Parser>) {
        <FunctionParsingScope<Parser>>::destroy::<
            FuncNameInferrer,
            ast::AstNodeFactory,
            ParserFormalParameters,
            *mut BreakableStatement,
        >(this)
    }
}

impl rt::Destroy for FunctionParsingScope<PreParser, ParserTypesPreParser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionParsingScope<PreParser, ParserTypesPreParser>) {
        FunctionParsingScope::<PreParser, ParserTypesPreParser>::destroy::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            PreParserFormalParameters,
            PreParserStatement,
        >(this)
    }
}

/// This struct is used to move information about the next arrow function from
/// the place where the arrow head was parsed to where the body will be parsed.
/// Nothing can be parsed between the head and the body, so it will be consumed
/// immediately after it's produced.
/// Preallocating the struct as part of the parser minimizes the cost of
/// supporting arrow functions on non-arrow expressions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NextArrowFunctionInfo<Impl> {
    pub strict_parameter_error_location: ScannerLocation,
    pub strict_parameter_error_message: MessageTemplate,
    pub scope: *mut DeclarationScope,
    pub function_literal_id: i32,
    pub could_be_immediately_invoked: bool,
    pub allow_reindex_scope: *const AllowReindexScope,
    pub _of: std::marker::PhantomData<Impl>,
}

impl<Impl: Copy> NextArrowFunctionInfo<Impl> {
    #[inline]
    pub unsafe fn reset(this: *mut Self) {
        (*this).scope = std::ptr::null_mut::<DeclarationScope>();
        (*this).function_literal_id = -1;
        Self::clear_strict_parameter_error(this);
        (*this).could_be_immediately_invoked = false;
        (*this).allow_reindex_scope = std::ptr::null::<AllowReindexScope>();
    }

    /// Tracks strict-mode parameter violations of sloppy-mode arrow heads in
    /// case the function ends up becoming strict mode. Only one global place to
    /// track this is necessary since arrow functions with none-simple parameters
    /// cannot become strict-mode later on.
    #[inline]
    pub unsafe fn clear_strict_parameter_error(this: *mut Self) {
        (*this).strict_parameter_error_location = ScannerLocation::invalid();
        (*this).strict_parameter_error_message = MessageTemplate::None;
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            strict_parameter_error_location: ScannerLocation::invalid(),
            strict_parameter_error_message: MessageTemplate::None,
            scope: std::ptr::null_mut::<DeclarationScope>(),
            function_literal_id: -1,
            could_be_immediately_invoked: false,
            allow_reindex_scope: std::ptr::null::<AllowReindexScope>(),
            _of: std::marker::PhantomData,
        }
    }
}

impl<Impl: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ParserBase<Impl, T, U, V, W, X> {
    /// All implementation-specific methods must be called through this.
    #[inline]
    pub unsafe fn impl_(this: *mut Self) -> *mut Impl { this as *mut Impl }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> *const UnoptimizedCompileFlags { &raw const (*this).flags }

    #[inline]
    pub unsafe fn has_module_in_scope_chain(this: *const Self) -> bool { (*this).has_module_in_scope_chain_bit() }

    /// DebugEvaluate code
    #[inline]
    pub unsafe fn is_parsing_while_debugging(this: *const Self) -> bool {
        matches!((*Self::flags(this)).parsing_while_debugging(), ParsingWhileDebugging::Yes)
    }

    #[inline]
    pub unsafe fn allow_eval_cache(this: *const Self) -> bool { (*this).allow_eval_cache }

    #[inline]
    pub unsafe fn set_allow_eval_cache(this: *mut Self, allow: bool) { (*this).allow_eval_cache = allow; }

    #[inline(always)]
    pub unsafe fn has_error(this: *const Self) -> bool { Scanner::has_parser_error(Self::scanner(this)) }

    #[inline]
    pub unsafe fn stack_limit(this: *const Self) -> usize { (*this).stack_limit }

    #[inline]
    pub unsafe fn loop_nesting_depth(this: *const Self) -> i32 {
        ParserBaseFunctionState::<Impl, X>::loop_nesting_depth((*this).function_state)
    }

    #[inline]
    pub unsafe fn peek_next_info_id(this: *mut Self) -> i32 { (*this).info_id.wrapping_add(1) }

    #[inline]
    pub unsafe fn get_next_info_id(this: *mut Self) -> i32 {
        (*this).info_id = (*this).info_id.wrapping_add(1);
        (*this).info_id
    }

    #[inline]
    pub unsafe fn get_last_info_id(this: *const Self) -> i32 { (*this).info_id }

    #[inline]
    pub unsafe fn reset_info_id(this: *mut Self, id: i32) { (*this).info_id = id; }

    /// The Zone where the parsing outputs are stored.
    #[inline]
    pub unsafe fn main_zone(this: *const Self) -> *mut Zone {
        AstValueFactory::single_parse_zone(Self::ast_value_factory(this))
    }

    /// The current Zone, which might be the main zone or a temporary Zone.
    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn target_stack(this: *mut Self) -> *mut ParserBaseTarget<Impl, X> {
        *ParserBaseFunctionState::<Impl, X>::target_stack_address((*this).function_state)
    }

    #[inline]
    pub unsafe fn declare_label(
        this: *mut Self,
        labels: *mut *mut ZoneList<*const AstRawString>,
        own_labels: *mut *mut ZoneList<*const AstRawString>,
        label: *const AstRawString,
    ) where
        Self: ReportMessageAt<AstRawString, *const AstRawString>,
    {
        if Self::contains_label(this, *labels, label) || Self::target_stack_contains_label(this, label) {
            Self::report_message_message_template(this, MessageTemplate::LabelRedeclaration, label);
            return;
        }
        // Add {label} to both {labels} and {own_labels}.
        if (*labels).is_null() {
            *labels = Zone::make::<ZoneList<*const AstRawString>>(
                Self::zone(this),
                ZoneList::<*const AstRawString>::new(1, Self::zone(this)),
            );
            *own_labels = Zone::make::<ZoneList<*const AstRawString>>(
                Self::zone(this),
                ZoneList::<*const AstRawString>::new(1, Self::zone(this)),
            );
        } else if (*own_labels).is_null() {
            *own_labels = Zone::make::<ZoneList<*const AstRawString>>(
                Self::zone(this),
                ZoneList::<*const AstRawString>::new(1, Self::zone(this)),
            );
        }
        ZoneList::<*const AstRawString>::add_2(*labels, label, Self::zone(this));
        ZoneList::<*const AstRawString>::add_2(*own_labels, label, Self::zone(this));
    }

    #[inline]
    pub unsafe fn contains_label(
        this: *mut Self,
        labels: *const ZoneList<*const AstRawString>,
        label: *const AstRawString,
    ) -> bool {
        if !labels.is_null() {
            let mut i = ZoneList::<*const AstRawString>::length(labels);
            while {
                let v = i;
                i = v.wrapping_sub(1);
                v
            } > 0
            {
                if *ZoneList::<*const AstRawString>::at(labels, i) == label {
                    return true;
                }
            }
        }
        false
    }

    #[inline]
    pub unsafe fn target_stack_contains_label(this: *mut Self, label: *const AstRawString) -> bool {
        let mut t = Self::target_stack(this) as *const ParserBaseTarget<Impl, X>;
        while !t.is_null() {
            if Self::contains_label(this, ParserBaseTarget::<Impl, X>::labels(t), label) {
                return true;
            }
            t = ParserBaseTarget::<Impl, X>::previous(t);
        }
        false
    }

    #[inline]
    pub unsafe fn class_property_kind_for(this: *mut Self, kind: ParsePropertyKind) -> ClassLiteralPropertyKind {
        match kind {
            ParsePropertyKind::AutoAccessorClassField => ClassLiteralPropertyKind::AUTO_ACCESSOR,
            ParsePropertyKind::AccessorGetter => ClassLiteralPropertyKind::GETTER,
            ParsePropertyKind::AccessorSetter => ClassLiteralPropertyKind::SETTER,
            ParsePropertyKind::Method => ClassLiteralPropertyKind::METHOD,
            ParsePropertyKind::ClassField => ClassLiteralPropertyKind::FIELD,
            _ => {
                // Only returns for deterministic kinds
                unreachable!()
            }
        }
    }

    #[inline]
    pub unsafe fn get_variable_mode(this: *mut Self, kind: ClassLiteralPropertyKind) -> VariableMode {
        match kind {
            ClassLiteralPropertyKind::FIELD => VariableMode::Const,
            ClassLiteralPropertyKind::METHOD => VariableMode::PrivateMethod,
            ClassLiteralPropertyKind::GETTER => VariableMode::PrivateGetterOnly,
            ClassLiteralPropertyKind::SETTER => VariableMode::PrivateSetterOnly,
            ClassLiteralPropertyKind::AUTO_ACCESSOR => VariableMode::PrivateGetterAndSetter,
        }
    }

    #[inline]
    pub unsafe fn class_field_variable_name(
        this: *mut Self,
        ast_value_factory: *mut AstValueFactory,
        index: i32,
    ) -> *const AstRawString {
        let mut name = rt::room!(string);
        {
            rt::temp!(t, string);
            add_str(&raw mut name, c".class-field-".as_ptr(), {
                to_string(t.p(), index);
                t.live()
            });
        }
        let _name = rt::guard(&raw mut name);
        AstValueFactory::get_one_byte_string_str(ast_value_factory, string::c_str(&raw const name))
    }

    #[inline]
    pub unsafe fn auto_accessor_variable_name(
        this: *mut Self,
        ast_value_factory: *mut AstValueFactory,
        index: i32,
    ) -> *const AstRawString {
        let mut name = rt::room!(string);
        {
            rt::temp!(t, string);
            add_str(&raw mut name, c".accessor-storage-".as_ptr(), {
                to_string(t.p(), index);
                t.live()
            });
        }
        let _name = rt::guard(&raw mut name);
        AstValueFactory::get_one_byte_string_str(ast_value_factory, string::c_str(&raw const name))
    }

    #[inline]
    pub unsafe fn new_script_scope(this: *const Self, repl_mode: REPLMode) -> *mut DeclarationScope {
        Zone::make_declaration_scope_ast_value_factory(
            Self::zone(this),
            Self::zone(this),
            Self::ast_value_factory(this),
            repl_mode,
        )
    }

    #[inline]
    pub unsafe fn new_varblock_scope(this: *const Self) -> *mut DeclarationScope {
        Zone::make_declaration_scope_scope(
            Self::zone(this),
            Self::zone(this),
            Self::scope(this),
            ScopeType::BLOCK_SCOPE,
            FunctionKind::NormalFunction,
        )
    }

    #[inline]
    pub unsafe fn new_module_scope(this: *const Self, parent: *mut DeclarationScope) -> *mut ModuleScope {
        Zone::make_module_scope_declaration_scope(Self::zone(this), parent, Self::ast_value_factory(this))
    }

    #[inline]
    pub unsafe fn new_class_scope(this: *const Self, parent: *mut Scope, is_anonymous: bool) -> *mut ClassScope {
        Zone::make_class_scope_zone(Self::zone(this), Self::zone(this), parent, is_anonymous)
    }

    #[inline]
    pub unsafe fn new_block_scope_for_object_literal(this: *mut Self) -> *mut Scope {
        let scope = Self::new_scope(this, ScopeType::BLOCK_SCOPE);
        Scope::set_is_block_scope_for_object_literal(scope);
        scope
    }

    #[inline]
    pub unsafe fn new_scope(this: *const Self, scope_type: ScopeType) -> *mut Scope {
        Self::new_scope_with_parent(this, Self::scope(this), scope_type)
    }

    /// This constructor should only be used when absolutely necessary. Most scopes
    /// should automatically use scope() as parent, and be fine with
    /// new_scope(ScopeType) above.
    #[inline]
    pub unsafe fn new_scope_with_parent(this: *const Self, parent: *mut Scope, scope_type: ScopeType) -> *mut Scope {
        // Must always use the specific constructors for the blocklisted scope
        // types.
        Zone::make_scope_scope(Self::zone(this), Self::zone(this), parent, scope_type)
    }

    /// Creates a function scope that always allocates in zone(). The function
    /// scope itself is either allocated in zone() or in target_zone if one is
    /// passed in.
    #[inline]
    pub unsafe fn new_function_scope(
        this: *const Self,
        kind: FunctionKind,
        mut parse_zone: *mut Zone,
    ) -> *mut DeclarationScope {
        if parse_zone.is_null() {
            parse_zone = Self::zone(this);
        }
        let result = Zone::make_declaration_scope_scope(
            Self::zone(this),
            parse_zone,
            Self::scope(this),
            ScopeType::FUNCTION_SCOPE,
            kind,
        );
        // Record presence of an inner function scope
        ParserBaseFunctionState::<Impl, X>::record_function_or_eval_call((*this).function_state);
        // TODO(verwaest): Move into the DeclarationScope constructor.
        if !is_arrow_function(kind) {
            DeclarationScope::declare_default_function_variables(result, Self::ast_value_factory(this));
        }
        result
    }

    #[inline(always)]
    pub unsafe fn get_declaration_scope(this: *const Self) -> *mut DeclarationScope {
        Scope::get_declaration_scope(Self::scope(this))
    }

    #[inline]
    pub unsafe fn new_raw_variable(this: *mut Self, name: *const AstRawString, pos: i32) -> *mut VariableProxy
    where
        U: AstNodeFactory,
    {
        ast::AstNodeFactory::new_variable_proxy_ast_raw_string(
            <U as AstNodeFactory>::ast_node_factory(Self::factory(this)),
            name,
            VariableKind::NORMAL_VARIABLE,
            pos,
        )
    }

    #[inline]
    pub unsafe fn scanner(this: *const Self) -> *mut Scanner { (*this).scanner }

    #[inline]
    pub unsafe fn ast_value_factory(this: *const Self) -> *mut AstValueFactory { (*this).ast_value_factory }

    #[inline]
    pub unsafe fn position(this: *const Self) -> i32 { (*Scanner::location((*this).scanner)).beg_pos }

    #[inline]
    pub unsafe fn peek_position(this: *const Self) -> i32 { (*Scanner::peek_location((*this).scanner)).beg_pos }

    #[inline]
    pub unsafe fn end_position(this: *const Self) -> i32 { (*Scanner::location((*this).scanner)).end_pos }

    #[inline]
    pub unsafe fn peek_end_position(this: *const Self) -> i32 { (*Scanner::peek_location((*this).scanner)).end_pos }

    #[inline]
    pub unsafe fn stack_overflow(this: *const Self) -> bool {
        PendingCompilationErrorHandler::stack_overflow(Self::pending_error_handler(this))
    }

    #[inline]
    pub unsafe fn set_stack_overflow(this: *mut Self) {
        Scanner::set_parser_error((*this).scanner);
        PendingCompilationErrorHandler::set_stack_overflow(Self::pending_error_handler_mut(this));
    }

    #[inline]
    pub unsafe fn check_stack_overflow(this: *mut Self) {
        // Any further calls to Next or peek will return the illegal token.
        if get_current_stack_position() < (*this).stack_limit {
            Self::set_stack_overflow(this);
        }
    }

    #[inline(always)]
    pub unsafe fn peek(this: *mut Self) -> TokenValue { Scanner::peek(Self::scanner(this)) }

    #[inline(always)]
    pub unsafe fn peek_ahead_ahead(this: *mut Self) -> TokenValue { Scanner::peek_ahead_ahead(Self::scanner(this)) }

    #[inline(always)]
    pub unsafe fn peek_ahead(this: *mut Self) -> TokenValue { Scanner::peek_ahead(Self::scanner(this)) }

    #[inline(always)]
    pub unsafe fn next(this: *mut Self) -> TokenValue { Scanner::next_mut_2(Self::scanner(this)) }

    #[inline(always)]
    pub unsafe fn consume(this: *mut Self, token: TokenValue) { Scanner::next_mut_2(Self::scanner(this)); }

    #[inline(always)]
    pub unsafe fn check(this: *mut Self, token: TokenValue) -> bool {
        let next = Scanner::peek(Self::scanner(this));
        if next == token {
            Self::consume(this, next);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn expect(this: *mut Self, token: TokenValue)
    where
        Self: ReportUnexpectedToken,
    {
        let next = Self::next(this);
        if next != token {
            <Self as ReportUnexpectedToken>::report_unexpected_token(this, next);
        }
    }

    #[inline]
    pub unsafe fn expect_semicolon(this: *mut Self)
    where
        Self: expression_scope::ReportMessageAt + ReportUnexpectedToken,
    {
        // Check for automatic semicolon insertion according to
        // the rules given in ECMA-262, section 7.9, page 21.
        let tok = Self::peek(this);
        if matches!(tok, TokenValue::Semicolon) {
            Self::next(this);
            return;
        }
        if Scanner::has_line_terminator_before_next(Self::scanner(this)) || Token::is_auto_semicolon(tok) {
            return;
        }
        if matches!(Scanner::current_token(Self::scanner(this)), TokenValue::Await) && !Self::is_async_function(this) {
            if matches!((*Self::flags(this)).parsing_while_debugging(), ParsingWhileDebugging::Yes) {
                <Self as expression_scope::ReportMessageAt>::report_message_at(
                    this,
                    *Scanner::location(Self::scanner(this)),
                    MessageTemplate::AwaitNotInDebugEvaluate,
                );
            } else {
                <Self as expression_scope::ReportMessageAt>::report_message_at(
                    this,
                    *Scanner::location(Self::scanner(this)),
                    MessageTemplate::AwaitNotInAsyncContext,
                );
            }
            return;
        }
        <Self as ReportUnexpectedToken>::report_unexpected_token(this, Self::next(this));
    }

    #[inline]
    pub unsafe fn peek_any_identifier(this: *mut Self) -> bool { Token::is_any_identifier(Self::peek(this)) }

    #[inline]
    pub unsafe fn peek_contextual_keyword(this: *mut Self, name: *const AstRawString) -> bool {
        matches!(Self::peek(this), TokenValue::Identifier)
            && !Scanner::next_literal_contains_escapes(Self::scanner(this))
            && Scanner::next_symbol(Self::scanner(this), Self::ast_value_factory(this)) == name
    }

    #[inline]
    pub unsafe fn check_contextual_keyword(this: *mut Self, name: *const AstRawString) -> bool {
        if Self::peek_contextual_keyword(this, name) {
            Self::consume(this, TokenValue::Identifier);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn expect_contextual_keyword(this: *mut Self, name: *const AstRawString, fullname: *const i8, pos: i32)
    where
        Self: ReportUnexpectedToken + ReportMessageAt<i8, *const i8>,
    {
        Self::expect(this, TokenValue::Identifier);
        if Scanner::current_symbol(Self::scanner(this), Self::ast_value_factory(this)) != name {
            <Self as ReportUnexpectedToken>::report_unexpected_token(this, Scanner::current_token(Self::scanner(this)));
        }
        if Scanner::literal_contains_escapes(Self::scanner(this)) {
            let full: *const i8 = if fullname.is_null() { AstRawString::raw_data(name) as *const i8 } else { fullname };
            let start: i32 = if pos == -1 { Self::position(this) } else { pos };
            <Self as ReportMessageAt<i8, *const i8>>::report_message_at(
                Self::impl_(this) as *mut Self,
                ScannerLocation::with_b(start, Self::end_position(this)),
                MessageTemplate::InvalidEscapedMetaProperty,
                full,
            );
        }
    }

    #[inline]
    pub unsafe fn check_in_or_of(this: *mut Self, visit_mode: *mut VisitMode) -> bool {
        if Self::check(this, TokenValue::In) {
            *visit_mode = VisitMode::ENUMERATE;
            return true;
        } else if Self::check(this, TokenValue::Of) {
            *visit_mode = VisitMode::ITERATE;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn peek_in_or_of(this: *mut Self) -> bool {
        matches!(Self::peek(this), TokenValue::In) || matches!(Self::peek(this), TokenValue::Of)
    }

    /// Checks whether an octal literal was last seen between beg_pos and end_pos.
    /// Only called for strict mode strings.
    #[inline]
    pub unsafe fn check_strict_octal_literal(this: *mut Self, beg_pos: i32, end_pos: i32)
    where
        Self: expression_scope::ReportMessageAt,
        Impl: CountUsage,
    {
        let octal = Scanner::octal_position(Self::scanner(this));
        if octal.is_valid() && beg_pos <= octal.beg_pos && octal.end_pos <= end_pos {
            let message = Scanner::octal_message(Self::scanner(this));
            <Self as expression_scope::ReportMessageAt>::report_message_at(
                Self::impl_(this) as *mut Self,
                octal,
                message,
            );
            Scanner::clear_octal_position(Self::scanner(this));
            if matches!(message, MessageTemplate::StrictDecimalWithLeadingZero) {
                <Impl as CountUsage>::count_usage(
                    Self::impl_(this),
                    UseCounterFeature::DecimalWithLeadingZeroInStrictMode,
                );
            }
        }
    }

    /// Checks if an octal literal or an invalid hex or unicode escape sequence
    /// appears in the current template literal token. In the presence of such,
    /// either returns false or reports an error, depending on should_throw.
    /// Otherwise returns true.
    #[inline]
    pub unsafe fn check_template_escapes(this: *mut Self, should_throw: bool) -> bool
    where
        Self: expression_scope::ReportMessageAt,
    {
        if !Scanner::has_invalid_template_escape(Self::scanner(this)) {
            return true;
        }
        // Handle error case(s)
        if should_throw {
            <Self as expression_scope::ReportMessageAt>::report_message_at(
                Self::impl_(this) as *mut Self,
                Scanner::invalid_template_escape_location(Self::scanner(this)),
                Scanner::invalid_template_escape_message(Self::scanner(this)),
            );
        }
        Scanner::clear_invalid_template_escape_message(Self::scanner(this));
        should_throw
    }

    /// Checking the name of a function literal. This has to be done after parsing
    /// the function, since the function can declare itself strict.
    #[inline]
    pub unsafe fn check_function_name<Y: Copy>(
        this: *mut Self,
        language_mode: LanguageMode,
        function_name: Y,
        function_name_validity: FunctionNameValidity,
        function_name_loc: *const ScannerLocation,
    ) where
        Impl: IsNull<Y> + IsEvalOrArguments<Y>,
        Self: expression_scope::ReportMessageAt,
    {
        if <Impl as IsNull<Y>>::is_null(function_name) {
            return;
        }
        if matches!(function_name_validity, FunctionNameValidity::SkipFunctionNameCheck) {
            return;
        }
        // The function name needs to be checked in strict mode.
        if is_sloppy(language_mode) {
            return;
        }
        if <Impl as IsEvalOrArguments<Y>>::is_eval_or_arguments(Self::impl_(this), function_name) {
            <Self as expression_scope::ReportMessageAt>::report_message_at(
                Self::impl_(this) as *mut Self,
                *function_name_loc,
                MessageTemplate::StrictEvalArguments,
            );
            return;
        }
        if matches!(function_name_validity, FunctionNameValidity::FunctionNameIsStrictReserved) {
            <Self as expression_scope::ReportMessageAt>::report_message_at(
                Self::impl_(this) as *mut Self,
                *function_name_loc,
                MessageTemplate::UnexpectedStrictReserved,
            );
        }
    }

    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut U { &raw mut (*this).ast_node_factory }

    #[inline]
    pub unsafe fn get_receiver_scope(this: *const Self) -> *mut DeclarationScope {
        Scope::get_receiver_scope(Self::scope(this))
    }

    #[inline]
    pub unsafe fn language_mode(this: *mut Self) -> LanguageMode { Scope::language_mode(Self::scope(this)) }

    #[inline]
    pub unsafe fn raise_language_mode(this: *mut Self, mode: LanguageMode)
    where
        Impl: SetLanguageMode,
    {
        let old = Scope::language_mode(Self::scope(this));
        <Impl as SetLanguageMode>::set_language_mode(
            Self::impl_(this),
            Self::scope(this),
            if old as u8 > mode as u8 { old } else { mode },
        );
    }

    #[inline]
    pub unsafe fn is_generator(this: *const Self) -> bool {
        is_generator_function(ParserBaseFunctionState::<Impl, X>::kind((*this).function_state))
    }

    #[inline]
    pub unsafe fn is_async_function(this: *const Self) -> bool {
        is_async_function(ParserBaseFunctionState::<Impl, X>::kind((*this).function_state))
    }

    #[inline]
    pub unsafe fn is_async_generator(this: *const Self) -> bool {
        is_async_generator_function(ParserBaseFunctionState::<Impl, X>::kind((*this).function_state))
    }

    #[inline]
    pub unsafe fn is_await_allowed(this: *const Self) -> bool {
        Self::is_async_function(this) || is_module(ParserBaseFunctionState::<Impl, X>::kind((*this).function_state))
    }

    #[inline]
    pub unsafe fn is_await_as_identifier_disallowed(this: *const Self) -> bool {
        (*Self::flags(this)).is_module()
            || Self::is_await_as_identifier_disallowed_with_kind(
                this,
                ParserBaseFunctionState::<Impl, X>::kind((*this).function_state),
            )
    }

    #[inline]
    pub unsafe fn is_await_as_identifier_disallowed_with_kind(this: *const Self, kind: FunctionKind) -> bool {
        // 'await' is always disallowed as an identifier in module contexts. Callers
        // should short-circuit the module case instead of calling this.
        //
        // There is one special case: direct eval inside a module. In that case,
        // even though the eval script itself is parsed as a Script (not a Module,
        // i.e. flags().is_module() is false), thus allowing await as an identifier
        // by default, the immediate outer scope is a module scope.
        is_async_function(kind)
            || (is_class_static_initializer_function(kind)
                && matches!(
                    Scope::scope_type(Self::get_declaration_scope(this) as *const Scope),
                    ScopeType::BLOCK_SCOPE
                ))
    }

    #[inline]
    pub unsafe fn is_using_allowed(this: *const Self) -> bool {
        // UsingDeclaration and AwaitUsingDeclaration are Syntax Errors if the goal
        // symbol is Script. UsingDeclaration and AwaitUsingDeclaration are Syntax
        // Errors if they are not contained, either directly or indirectly, within a
        // Block, ForStatement, ForInOfStatement, FunctionBody, GeneratorBody,
        // AsyncGeneratorBody, AsyncFunctionBody, ClassStaticBlockBody, or
        // ClassBody. They are disallowed in 'bare' switch cases.
        // Unless the current scope's ScopeType is ScriptScope, the
        // current position is directly or indirectly within one of the productions
        // listed above since they open a new scope.
        ((!matches!(Scope::scope_type(Self::scope(this)), ScopeType::SCRIPT_SCOPE)
            && !matches!(Scope::scope_type(Self::scope(this)), ScopeType::EVAL_SCOPE))
            || matches!(Scope::scope_type(Self::scope(this)), ScopeType::REPL_MODE_SCOPE))
            && !Scope::is_nonlinear(Self::scope(this))
    }

    #[inline]
    pub unsafe fn is_next_using_keyword(this: *mut Self, is_await_using: bool) -> bool {
        // using and await using declarations in for-of statements must be followed
        // by a non-pattern ForBinding.
        //
        // `of`: for ( [lookahead ≠ using of] ForDeclaration[?Yield, ?Await, +Using]
        //       of AssignmentExpression[+In, ?Yield, ?Await] )
        let token_after_using: TokenValue =
            if is_await_using { Self::peek_ahead_ahead(this) } else { Self::peek_ahead(this) };
        match token_after_using {
            TokenValue::Identifier
            | TokenValue::Static
            | TokenValue::Let
            | TokenValue::Yield
            | TokenValue::Await
            | TokenValue::Get
            | TokenValue::Set
            | TokenValue::Using
            | TokenValue::Accessor
            | TokenValue::Async => true,
            TokenValue::Of => {
                if is_await_using {
                    true
                } else {
                    // In the case of synchronous `using`, `of` is disallowed as well
                    // with a negative lookahead for for-of loops. But, cursedly,
                    // `using of` is allowed as the initializer of C-style for loops,
                    // e.g. `for (using of = null;;)` parses.
                    let token_after_of = Self::peek_ahead_ahead(this);
                    matches!(token_after_of, TokenValue::Assign)
                }
            }
            TokenValue::FutureStrictReservedWord | TokenValue::EscapedStrictReservedWord => {
                is_sloppy(Self::language_mode(this))
            }
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn if_starts_with_using_or_await_using_keyword(this: *mut Self) -> bool {
        // ForDeclaration[Yield, Await, Using] : ...
        //    [+Using] using [no LineTerminator here] ForBinding[?Yield, ?Await,
        //    ~Pattern]
        //    [+Using, +Await] await [no LineTerminator here] using [no
        //    LineTerminator here] ForBinding[?Yield, +Await, ~Pattern]
        (matches!(Self::peek(this), TokenValue::Using)
            && !Scanner::has_line_terminator_after_next(Self::scanner(this))
            && Self::is_next_using_keyword(this, /* is_await_using */ false))
            || (Self::is_await_allowed(this)
                && matches!(Self::peek(this), TokenValue::Await)
                && !Scanner::has_line_terminator_after_next(Self::scanner(this))
                && matches!(Self::peek_ahead(this), TokenValue::Using)
                && !Scanner::has_line_terminator_after_next_next(Self::scanner(this))
                && Self::is_next_using_keyword(this, /* is_await_using */ true))
    }

    #[inline]
    pub unsafe fn pending_error_handler(this: *const Self) -> *const PendingCompilationErrorHandler {
        (*this).pending_error_handler
    }

    #[inline]
    pub unsafe fn pending_error_handler_mut(this: *mut Self) -> *mut PendingCompilationErrorHandler {
        (*this).pending_error_handler
    }

    #[inline(never)]
    pub unsafe fn report_message(this: *mut Self, message: MessageTemplate)
    where
        Self: expression_scope::ReportMessageAt,
    {
        <Self as expression_scope::ReportMessageAt>::report_message_at(
            this,
            *Scanner::location(Self::scanner(this)),
            message,
        );
    }

    #[inline(never)]
    pub unsafe fn report_message_ast_raw_string(
        this: *mut Self,
        message: MessageTemplate,
        args: *const AstRawString,
        args_2: *const AstRawString,
        args_3: *const i8,
    ) where
        Self: ReportMessageAtAstRawString,
    {
        <Self as ReportMessageAtAstRawString>::report_message_at(
            this,
            *Scanner::location(Self::scanner(this)),
            message,
            args,
            args_2,
            args_3,
        );
    }

    #[inline(never)]
    pub unsafe fn report_message_message_template(this: *mut Self, message: MessageTemplate, args: *const AstRawString)
    where
        Self: ReportMessageAt<AstRawString, *const AstRawString>,
    {
        <Self as ReportMessageAt<AstRawString, *const AstRawString>>::report_message_at(
            this,
            *Scanner::location(Self::scanner(this)),
            message,
            args,
        );
    }

    #[inline]
    pub unsafe fn validate_formal_parameters(
        this: *mut Self,
        language_mode: LanguageMode,
        parameters: *const W,
        allow_duplicates: bool,
    ) where
        W: ValidateDuplicate<Impl> + ValidateStrictMode<Impl>,
    {
        if !allow_duplicates {
            <W as ValidateDuplicate<Impl>>::validate_duplicate(parameters, Self::impl_(this));
        }
        if is_strict(language_mode) {
            <W as ValidateStrictMode<Impl>>::validate_strict_mode(parameters, Self::impl_(this));
        }
    }

    /// Needs to be called if the reference needs to be available from the current
    /// point. It causes the receiver to be context allocated if necessary.
    /// Returns the receiver variable that we're referencing.
    #[inline(always)]
    pub unsafe fn use_this(this: *mut Self) {
        let scope = Self::scope(this);
        let closure_scope = Scope::get_closure_scope_mut(scope);
        if Scope::from_scope_info(closure_scope as *const Scope) {
            return;
        }
        let receiver_scope = Scope::get_receiver_scope(closure_scope as *mut Scope);
        let var = DeclarationScope::receiver(receiver_scope);
        Variable::set_is_used(var);
        // It's possible that we're parsing the head of an arrow function, in
        // which case the arrow function's DeclarationScope hasn't been created yet.
        // Mark through the ExpressionScope for now.
        ExpressionScope::<V, Impl>::record_this_use(Self::expression_scope(this));
        if closure_scope != receiver_scope {
            DeclarationScope::set_has_this_reference(closure_scope, true);
            Variable::force_context_allocation(var);
        }
    }

    #[inline]
    pub unsafe fn get_next_symbol_for_regexp_literal(this: *const Self) -> *const AstRawString {
        Scanner::next_symbol(Self::scanner(this), Self::ast_value_factory(this))
    }

    #[inline]
    pub unsafe fn is_accessor(kind: ParsePropertyKind) -> bool {
        is_in_range_parse_property_kind(kind, ParsePropertyKind::AccessorGetter, ParsePropertyKind::AccessorSetter)
    }

    #[inline(always)]
    pub unsafe fn parse_member_expression_continuation<Y: Copy>(this: *mut Self, expression: Y) -> Y
    where
        Self: DoParseMemberExpressionContinuation<Y>,
    {
        if !Token::is_member(Self::peek(this)) {
            return expression;
        }
        <Self as DoParseMemberExpressionContinuation<Y>>::do_parse_member_expression_continuation(this, expression)
    }

    /// Check if the scope has conflicting var/let declarations from different
    /// scopes. This covers for example
    ///
    /// function f() { { { var x; } let x; } }
    /// function g() { { var x; let x; } }
    ///
    /// The var declarations are hoisted to the function scope, but originate from
    /// a scope where the name has also been let bound or the var declaration is
    /// hoisted over such a scope.
    #[inline]
    pub unsafe fn check_conflicting_var_declarations(this: *mut Self, scope: *mut DeclarationScope)
    where
        Impl: CountUsage,
        Self: ReportMessageAt<AstRawString, *const AstRawString>,
    {
        let mut allowed_catch_binding_var_redeclaration = false;
        let decl = DeclarationScope::check_conflicting_var_declarations(
            scope,
            &raw mut allowed_catch_binding_var_redeclaration,
        );
        if allowed_catch_binding_var_redeclaration {
            <Impl as CountUsage>::count_usage(Self::impl_(this), UseCounterFeature::VarRedeclaredCatchBinding);
        }
        if !decl.is_null() {
            // In ES6, conflicting variable bindings are early errors.
            let name = Variable::raw_name(Declaration::var(decl));
            let position = (*decl).base.position();
            let location: ScannerLocation = if position == NO_SOURCE_POSITION {
                ScannerLocation::invalid()
            } else {
                ScannerLocation::with_b(position, position.wrapping_add(1))
            };
            <Self as ReportMessageAt<AstRawString, *const AstRawString>>::report_message_at(
                Self::impl_(this) as *mut Self,
                location,
                MessageTemplate::VarRedeclaration,
                name,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn is_let(this: *const Self, identifier: *const AstRawString) -> bool {
        identifier == AstValueFactory::let_string(Self::ast_value_factory(this))
    }

    #[inline]
    pub unsafe fn is_assignable_identifier<Y: Copy, Z: Copy>(this: *mut Self, expression: Y) -> bool
    where
        Impl: IsIdentifier<Y> + IsEvalOrArguments<Z> + AsIdentifier<Y, Z>,
    {
        if !<Impl as IsIdentifier<Y>>::is_identifier(expression) {
            return false;
        }
        if is_strict(Self::language_mode(this))
            && <Impl as IsEvalOrArguments<Z>>::is_eval_or_arguments(
                Self::impl_(this),
                <Impl as AsIdentifier<Y, Z>>::as_identifier(expression),
            )
        {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn function_kind_for_impl(
        this: *mut Self,
        sub_function_kind: SubFunctionKind,
        flags: ParseFunctionFlags,
    ) -> FunctionKind
    where
        Impl: FunctionKinds,
    {
        *((&raw const (*(&raw const (*<Impl as FunctionKinds>::value().p())[0]).offset(sub_function_kind as isize))[0])
            .offset((bitand_4::<ParseFunctionFlag, u8>(flags, ParseFunctionFlag::IsGenerator).to_u8() != 0) as isize)
            as *const FunctionKind)
            .offset((bitand_4::<ParseFunctionFlag, u8>(flags, ParseFunctionFlag::IsAsync).to_u8() != 0) as isize)
    }

    #[inline]
    pub unsafe fn function_kind_for(this: *mut Self, flags: ParseFunctionFlags) -> FunctionKind
    where
        Impl: FunctionKinds,
    {
        Self::function_kind_for_impl(this, SubFunctionKind::Function, flags)
    }

    #[inline]
    pub unsafe fn method_kind_for(this: *mut Self, is_static: bool, flags: ParseFunctionFlags) -> FunctionKind
    where
        Impl: FunctionKinds,
    {
        Self::function_kind_for_impl(
            this,
            if is_static { SubFunctionKind::StaticMethod } else { SubFunctionKind::NonStaticMethod },
            flags,
        )
    }

    /// Keep track of eval() calls since they disable all local variable
    /// optimizations. This checks if expression is an eval call, and if yes,
    /// forwards the information to scope.
    #[inline]
    pub unsafe fn check_possible_eval_call<Y: Copy, Z: Copy>(
        this: *mut Self,
        expression: Y,
        is_optional_call: bool,
        scope: *mut Scope,
    ) -> bool
    where
        Impl: IsIdentifier<Y> + IsEval<Z> + AsIdentifier<Y, Z>,
    {
        if <Impl as IsIdentifier<Y>>::is_identifier(expression)
            && <Impl as IsEval<Z>>::is_eval(Self::impl_(this), <Impl as AsIdentifier<Y, Z>>::as_identifier(expression))
            && !is_optional_call
        {
            ParserBaseFunctionState::<Impl, X>::record_function_or_eval_call((*this).function_state);
            Scope::record_eval_call(scope);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn scope(this: *const Self) -> *mut Scope { (*this).scope }

    /// Stack of expression expression_scopes.
    /// The top of the stack is always pointed to by expression_scope().
    #[inline(always)]
    pub unsafe fn expression_scope(this: *const Self) -> *mut ExpressionScope<V, Impl> { (*this).expression_scope }

    #[inline]
    pub unsafe fn pointer_buffer(this: *mut Self) -> *mut vector<*mut rt::c_void, allocator<*mut rt::c_void>> {
        &raw mut (*this).pointer_buffer
    }

    #[inline]
    pub unsafe fn variable_buffer(this: *mut Self) -> *mut VectorVariableProxy { &raw mut (*this).variable_buffer }

    /// Parser base's private field members.
    #[inline]
    pub unsafe fn set_has_module_in_scope_chain(this: *mut Self) { (*this).set_has_module_in_scope_chain_bits(true); }

    /// Similar logic to parse_and_classify_identifier but the identifier is
    /// already parsed in prop_info. Returns false if this is an invalid
    /// identifier or an invalid use of the "arguments" keyword.
    #[inline(always)]
    pub unsafe fn classify_property_identifier<Y: Copy>(
        this: *mut Self,
        next: TokenValue,
        prop_info: *mut ParsePropertyInfo<Impl, V, Y>,
    ) -> bool
    where
        Impl: IsArguments<Y>,
        Self: expression_scope::ReportMessageAt + ReportUnexpectedToken,
    {
        // Updates made here must be reflected on parse_and_classify_identifier.
        if is_in_range_token_value(next, TokenValue::Identifier, TokenValue::Async) {
            if <Impl as IsArguments<Y>>::is_arguments(Self::impl_(this), (*prop_info).name)
                && Scope::should_ban_arguments(Self::scope(this))
            {
                Self::report_message(this, MessageTemplate::ArgumentsDisallowedInInitializerAndStaticBlock);
                return false;
            }
            return true;
        }
        if !Token::is_valid_identifier(
            next,
            Self::language_mode(this),
            Self::is_generator(this),
            Self::is_await_as_identifier_disallowed(this),
        ) {
            <Self as ReportUnexpectedToken>::report_unexpected_token(this, next);
            return false;
        }
        if matches!(next, TokenValue::Await) {
            ExpressionScope::<V, Impl>::record_async_arrow_parameters_error(
                Self::expression_scope(this),
                Scanner::location(Self::scanner(this)),
                MessageTemplate::AwaitBindingIdentifier,
            );
        }
        true
    }

    #[inline(always)]
    pub unsafe fn parse_and_classify_identifier<Y: Copy>(this: *mut Self, next: TokenValue) -> Y
    where
        Impl: GetIdentifier<Y> + IsArguments<Y> + EmptyIdentifierString<Y>,
        Self: expression_scope::ReportMessageAt + ReportUnexpectedToken,
        ExpressionScope<V, Impl>: RecordStrictModeParameterError,
    {
        // Updates made here must be reflected on classify_property_identifier.
        if is_in_range_token_value(next, TokenValue::Identifier, TokenValue::Async) {
            let name = <Impl as GetIdentifier<Y>>::get_identifier(Self::impl_(this));
            if <Impl as IsArguments<Y>>::is_arguments(Self::impl_(this), name)
                && Scope::should_ban_arguments(Self::scope(this))
            {
                Self::report_message(this, MessageTemplate::ArgumentsDisallowedInInitializerAndStaticBlock);
                return <Impl as EmptyIdentifierString<Y>>::empty_identifier_string(Self::impl_(this));
            }
            return name;
        }
        if !Token::is_valid_identifier(
            next,
            Self::language_mode(this),
            Self::is_generator(this),
            Self::is_await_as_identifier_disallowed(this),
        ) {
            <Self as ReportUnexpectedToken>::report_unexpected_token(this, next);
            return <Impl as EmptyIdentifierString<Y>>::empty_identifier_string(Self::impl_(this));
        }
        if matches!(next, TokenValue::Await) {
            ExpressionScope::<V, Impl>::record_async_arrow_parameters_error(
                Self::expression_scope(this),
                Scanner::location(Self::scanner(this)),
                MessageTemplate::AwaitBindingIdentifier,
            );
            return <Impl as GetIdentifier<Y>>::get_identifier(Self::impl_(this));
        }
        <ExpressionScope<V, Impl> as RecordStrictModeParameterError>::record_strict_mode_parameter_error(
            Self::expression_scope(this),
            Scanner::location(Self::scanner(this)),
            MessageTemplate::UnexpectedStrictReserved,
        );
        <Impl as GetIdentifier<Y>>::get_identifier(Self::impl_(this))
    }

    /// Parses an identifier or a strict mode future reserved word. Allows passing
    /// in function_kind for the case of parsing the identifier in a function
    /// expression, where the relevant "function_kind" bit is of the function being
    /// parsed, not the containing function.
    #[inline(always)]
    pub unsafe fn parse_identifier_with_function_kind<Y: Copy>(this: *mut Self, function_kind: FunctionKind) -> Y
    where
        Self: ReportUnexpectedToken,
        Impl: EmptyIdentifierString<Y> + GetIdentifier<Y>,
    {
        let next = Self::next(this);
        if !Token::is_valid_identifier(
            next,
            Self::language_mode(this),
            is_generator_function(function_kind),
            (*Self::flags(this)).is_module() || Self::is_await_as_identifier_disallowed_with_kind(this, function_kind),
        ) {
            <Self as ReportUnexpectedToken>::report_unexpected_token(this, next);
            return <Impl as EmptyIdentifierString<Y>>::empty_identifier_string(Self::impl_(this));
        }
        <Impl as GetIdentifier<Y>>::get_identifier(Self::impl_(this))
    }

    /// Same as above but additionally disallows 'eval' and 'arguments' in strict
    /// mode.
    pub unsafe fn parse_non_restricted_identifier<Y: Copy>(this: *mut Self) -> Y
    where
        Self: ParseIdentifier<Y> + expression_scope::ReportMessageAt,
        Impl: IsEvalOrArguments<Y>,
    {
        let result = <Self as ParseIdentifier<Y>>::parse_identifier(this);
        if is_strict(Self::language_mode(this))
            && <Impl as IsEvalOrArguments<Y>>::is_eval_or_arguments(Self::impl_(this), result)
        {
            <Self as expression_scope::ReportMessageAt>::report_message_at(
                Self::impl_(this) as *mut Self,
                *Scanner::location(Self::scanner(this)),
                MessageTemplate::StrictEvalArguments,
            );
        }
        result
    }

    /// This method should be used to ambiguously parse property names that can
    /// become destructuring identifiers.
    #[inline(always)]
    pub unsafe fn parse_property_name<Y: Copy>(this: *mut Self) -> Y
    where
        Impl: GetSymbol<Y> + GetIdentifier<Y> + EmptyIdentifierString<Y>,
        Self: ReportUnexpectedToken,
    {
        let next = Self::next(this);
        if Token::is_property_name(next) {
            if matches!(Self::peek(this), TokenValue::Colon) {
                return <Impl as GetSymbol<Y>>::get_symbol(Self::impl_(this));
            }
            return <Impl as GetIdentifier<Y>>::get_identifier(Self::impl_(this));
        }
        <Self as ReportUnexpectedToken>::report_unexpected_token(this, next);
        <Impl as EmptyIdentifierString<Y>>::empty_identifier_string(Self::impl_(this))
    }

    #[inline(always)]
    pub unsafe fn is_extraordinary_private_name_access_allowed(this: *const Self) -> bool {
        if !matches!((*Self::flags(this)).parsing_while_debugging(), ParsingWhileDebugging::Yes)
            && !(*Self::flags(this)).is_repl_mode()
        {
            return false;
        }
        let mut current_scope = Self::scope(this);
        while !current_scope.is_null() {
            match Scope::scope_type(current_scope) {
                ScopeType::CLASS_SCOPE
                | ScopeType::CATCH_SCOPE
                | ScopeType::BLOCK_SCOPE
                | ScopeType::WITH_SCOPE
                | ScopeType::SHADOW_REALM_SCOPE => return false,
                // Top-level scopes.
                ScopeType::REPL_MODE_SCOPE | ScopeType::SCRIPT_SCOPE | ScopeType::MODULE_SCOPE => return true,
                // Top-level wrapper function scopes.
                ScopeType::FUNCTION_SCOPE => return (*this).info_id == FUNCTION_LITERAL_ID_TOP_LEVEL,
                // Used by debug-evaluate. If the outer scope is top-level,
                // extraordinary private name access is allowed.
                ScopeType::EVAL_SCOPE => {
                    current_scope = Scope::outer_scope(current_scope);
                }
            }
        }
        unreachable!()
    }

    pub unsafe fn validate_regexp_flags(this: *mut Self, flags: Flags<i32, i32, i32>) -> bool {
        RegExp::verify_flags(flags)
    }

    pub unsafe fn validate_regexp_literal(
        this: *mut Self,
        pattern: *const AstRawString,
        flags: Flags<i32, i32, i32>,
        regexp_error: *mut Error,
    ) -> bool {
        if (*Self::flags(this)).is_lazy_compile() {
            // Lazy compilation implies this has already been validated.
            return true;
        }
        let no_gc = DisallowGarbageCollection::new();
        let _zone_scope = rt::scoped(ZoneScope::new(Self::zone(this))); // Free regexp parser memory after use.
        let d = AstRawString::raw_data(pattern);
        if AstRawString::is_one_byte(pattern) {
            RegExp::verify_syntax::<u8>(
                Self::zone(this),
                Self::stack_limit(this),
                d,
                AstRawString::length(pattern),
                flags,
                regexp_error,
                &raw const no_gc,
            )
        } else {
            RegExp::verify_syntax::<u16>(
                Self::zone(this),
                Self::stack_limit(this),
                d as *const u16,
                AstRawString::length(pattern),
                flags,
                regexp_error,
                &raw const no_gc,
            )
        }
    }

    /// Use when parsing an expression that is known to not be a pattern or part of
    /// a pattern.
    #[inline(always)]
    pub unsafe fn parse_expression<Y: Copy>(this: *mut Self) -> Y
    where
        ExpressionParsingScope<V, Impl>: rt::Destroy,
        Self: ParseExpressionCoverGrammar<Y> + expression_scope::ReportMessageAt,
    {
        rt::object!(ExpressionParsingScope<V, Impl>, expression_scope = ExpressionParsingScope::<V, Impl>::construct::<T, U, W, X>(Self::impl_(this), ExpressionScopeScopeType::Expression));
        let _scope = rt::scoped(AcceptINScope::<Impl, T, U, V, W, X>::new(this, true));
        let result = <Self as ParseExpressionCoverGrammar<Y>>::parse_expression_cover_grammar(this);
        ExpressionParsingScope::<V, Impl>::validate_expression::<T, U, W, X>(expression_scope);
        result
    }

    #[inline(always)]
    pub unsafe fn parse_conditional_chain_assignment_expression<Y: Copy>(this: *mut Self, else_found: *mut bool) -> Y
    where
        ExpressionParsingScope<V, Impl>: rt::Destroy,
        Self: ParseConditionalChainAssignmentExpressionCoverGrammar<Y> + expression_scope::ReportMessageAt,
    {
        rt::object!(ExpressionParsingScope<V, Impl>, expression_scope = ExpressionParsingScope::<V, Impl>::construct::<T, U, W, X>(Self::impl_(this), ExpressionScopeScopeType::Expression));
        let result = <Self as ParseConditionalChainAssignmentExpressionCoverGrammar<Y>>::parse_conditional_chain_assignment_expression_cover_grammar(this, else_found);
        ExpressionParsingScope::<V, Impl>::validate_expression::<T, U, W, X>(expression_scope);
        result
    }

    #[inline(always)]
    pub unsafe fn parse_assignment_expression<Y: Copy>(this: *mut Self) -> Y
    where
        ExpressionParsingScope<V, Impl>: rt::Destroy,
        Self: ParseAssignmentExpressionCoverGrammar<Y> + expression_scope::ReportMessageAt,
    {
        rt::object!(ExpressionParsingScope<V, Impl>, expression_scope = ExpressionParsingScope::<V, Impl>::construct::<T, U, W, X>(Self::impl_(this), ExpressionScopeScopeType::Expression));
        let result =
            <Self as ParseAssignmentExpressionCoverGrammar<Y>>::parse_assignment_expression_cover_grammar(this);
        ExpressionParsingScope::<V, Impl>::validate_expression::<T, U, W, X>(expression_scope);
        result
    }

    pub unsafe fn parse_class_static_block<Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>(
        this: *mut Self,
        class_info: *mut ClassInfo<Impl, Y, Z, T2, T2_2>,
    ) -> T2_3
    where
        FunctionParsingScope<Impl, V>: rt::Destroy,
        Self: ParseBlock<T2_3> + ReportMessageAt<AstRawString, *const AstRawString>,
        Impl: CountUsage,
    {
        Self::consume(this, TokenValue::Static);
        let initializer_scope = ClassInfo::<Impl, Y, Z, T2, T2_2>::ensure_static_elements_scope::<T, U, V, W, X>(
            class_info,
            this,
            Self::position(this),
            Self::peek_next_info_id(this),
        );
        rt::object!(
            initializer_state = ParserBaseFunctionState::<Impl, X>::construct(
                &raw mut (*this).function_state,
                &raw mut (*this).scope,
                initializer_scope
            )
        );
        let _body_parsing_scope = rt::scoped(FunctionParsingScope::<Impl, V>::new::<T, U, W, X>(Self::impl_(this)));
        let _accept_in = rt::scoped(AcceptINScope::<Impl, T, U, V, W, X>::new(this, true));
        // Each static block has its own var and lexical scope, so make a new var
        // block scope instead of using the synthetic members initializer function
        // scope.
        let static_block_var_scope = Self::new_varblock_scope(this);
        let static_block = <Self as ParseBlock<T2_3>>::parse_block(
            this,
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            static_block_var_scope as *mut Scope,
        );
        Self::check_conflicting_var_declarations(this, static_block_var_scope);
        Scope::set_end_position(initializer_scope as *mut Scope, Self::end_position(this));
        static_block
    }

    /// Precedence = 3
    #[inline(always)]
    pub unsafe fn parse_conditional_expression<Y: Copy>(this: *mut Self) -> Y
    where
        Self: ParseBinaryExpression<Y>
            + ParseBinaryContinuation<Y>
            + ParseCoalesceExpression<Y>
            + ParseConditionalChainExpression<Y>,
    {
        // ConditionalExpression ::
        //   LogicalExpression
        //   LogicalExpression '?' AssignmentExpression ':' AssignmentExpression
        //
        let pos = Self::peek_position(this);
        let expression = Self::parse_logical_expression::<Y>(this);
        if matches!(Self::peek(this), TokenValue::Conditional) {
            <Self as ParseConditionalChainExpression<Y>>::parse_conditional_chain_expression(this, expression, pos)
        } else {
            expression
        }
    }

    pub unsafe fn parse_logical_expression<Y: Copy>(this: *mut Self) -> Y
    where
        Self: ParseBinaryExpression<Y> + ParseBinaryContinuation<Y> + ParseCoalesceExpression<Y>,
    {
        // LogicalExpression ::
        //   LogicalORExpression
        //   CoalesceExpression

        // Both LogicalORExpression and CoalesceExpression start with BitwiseOR.
        // Parse for binary expressions >= 6 (BitwiseOR);
        let mut expression = <Self as ParseBinaryExpression<Y>>::parse_binary_expression(this, 6);
        if matches!(Self::peek(this), TokenValue::And) || matches!(Self::peek(this), TokenValue::Or) {
            // LogicalORExpression, pickup parsing where we left off.
            let prec1 = Token::precedence(Self::peek(this), (*this).accept_in);
            expression = <Self as ParseBinaryContinuation<Y>>::parse_binary_continuation(this, expression, 4, prec1);
        } else if matches!(Self::peek(this), TokenValue::Nullish) {
            expression = <Self as ParseCoalesceExpression<Y>>::parse_coalesce_expression(this, expression);
        }
        expression
    }

    #[inline(always)]
    pub unsafe fn parse_unary_expression<Y: Copy>(this: *mut Self) -> Y
    where
        Self: ParseUnaryOrPrefixExpression<Y>
            + ParseAwaitExpression<Y>
            + ParsePrimaryExpression<Y>
            + ParseLeftHandSideContinuation<Y>
            + ParsePostfixContinuation<Y>
            + DoParseMemberExpressionContinuation<Y>,
    {
        // UnaryExpression ::
        //   PostfixExpression
        //   'delete' UnaryExpression
        //   'void' UnaryExpression
        //   'typeof' UnaryExpression
        //   '++' UnaryExpression
        //   '--' UnaryExpression
        //   '+' UnaryExpression
        //   '-' UnaryExpression
        //   '~' UnaryExpression
        //   '!' UnaryExpression
        //   [+Await] AwaitExpression[?Yield]

        let op = Self::peek(this);
        if Token::is_unary_or_count_op(op) {
            return <Self as ParseUnaryOrPrefixExpression<Y>>::parse_unary_or_prefix_expression(this);
        }
        if Self::is_await_allowed(this) && matches!(op, TokenValue::Await) {
            return <Self as ParseAwaitExpression<Y>>::parse_await_expression(this);
        }
        Self::parse_postfix_expression::<Y>(this)
    }

    #[inline(always)]
    pub unsafe fn parse_postfix_expression<Y: Copy>(this: *mut Self) -> Y
    where
        Self: ParsePrimaryExpression<Y>
            + ParseLeftHandSideContinuation<Y>
            + ParsePostfixContinuation<Y>
            + DoParseMemberExpressionContinuation<Y>,
    {
        // PostfixExpression ::
        //   LeftHandSideExpression ('++' | '--')?

        let lhs_beg_pos = Self::peek_position(this);
        let expression = Self::parse_left_hand_side_expression::<Y>(this);
        if !Token::is_count_op(Self::peek(this)) || Scanner::has_line_terminator_before_next(Self::scanner(this)) {
            return expression;
        }
        <Self as ParsePostfixContinuation<Y>>::parse_postfix_continuation(this, expression, lhs_beg_pos)
    }

    #[inline(always)]
    pub unsafe fn parse_left_hand_side_expression<Y: Copy>(this: *mut Self) -> Y
    where
        Self: ParsePrimaryExpression<Y> + ParseLeftHandSideContinuation<Y> + DoParseMemberExpressionContinuation<Y>,
    {
        // LeftHandSideExpression ::
        //   (NewExpression | MemberExpression) ...

        let result = Self::parse_member_expression::<Y>(this);
        if !Token::is_property_or_call(Self::peek(this)) {
            return result;
        }
        <Self as ParseLeftHandSideContinuation<Y>>::parse_left_hand_side_continuation(this, result)
    }

    #[inline(always)]
    pub unsafe fn parse_member_expression<Y: Copy>(this: *mut Self) -> Y
    where
        Self: ParsePrimaryExpression<Y> + DoParseMemberExpressionContinuation<Y>,
    {
        // MemberExpression ::
        //   (PrimaryExpression | FunctionLiteral | ClassLiteral)
        //     ('[' Expression ']' | '.' Identifier | Arguments | TemplateLiteral)*
        //
        // CallExpression ::
        //   (SuperCall | import_call)
        //     ('[' Expression ']' | '.' Identifier | Arguments | TemplateLiteral)*
        //
        // The '[' Expression ']' and '.' Identifier parts are parsed by
        // parse_member_expression_continuation, and everything preceeding it is merged
        // into ParsePrimaryExpression.

        // Parse the initial primary or function expression.
        let result = <Self as ParsePrimaryExpression<Y>>::parse_primary_expression(this);
        Self::parse_member_expression_continuation::<Y>(this, result)
    }

    pub unsafe fn parse_hoistable_declaration<Y: Copy>(
        this: *mut Self,
        names: *mut ZoneList<*const AstRawString>,
        default_export: bool,
    ) -> Y
    where
        Self: ParseHoistableDeclaration<Y>,
    {
        Self::consume(this, TokenValue::Function);
        let pos = Self::position(this);
        let mut flags = ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsNormal);
        if Self::check(this, TokenValue::Mul) {
            ParseFunctionFlags::bitor_assign(&raw mut flags, ParseFunctionFlag::IsGenerator);
        }
        <Self as ParseHoistableDeclaration<Y>>::parse_hoistable_declaration(this, pos, flags, names, default_export)
    }

    pub unsafe fn parse_async_function_declaration<Y: Copy>(
        this: *mut Self,
        names: *mut ZoneList<*const AstRawString>,
        default_export: bool,
    ) -> Y
    where
        Self: ParseHoistableDeclaration<Y>,
    {
        // AsyncFunctionDeclaration ::
        //   async [no LineTerminator here] function BindingIdentifier[Await]
        //       ( FormalParameters[Await] ) { AsyncFunctionBody }
        let pos = Self::position(this);
        Self::consume(this, TokenValue::Function);
        let flags = ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsAsync);
        <Self as ParseHoistableDeclaration<Y>>::parse_hoistable_declaration(this, pos, flags, names, default_export)
    }

    pub unsafe fn check_arity_restrictions(
        this: *mut Self,
        param_count: i32,
        function_kind: FunctionKind,
        has_rest: bool,
        formals_start_pos: i32,
        formals_end_pos: i32,
    ) where
        Impl: HasCheckedSyntax,
        Self: expression_scope::ReportMessageAt,
    {
        if <Impl as HasCheckedSyntax>::has_checked_syntax(Self::impl_(this)) {
            return;
        }
        if is_getter_function(function_kind) {
            if param_count != 0 {
                <Self as expression_scope::ReportMessageAt>::report_message_at(
                    Self::impl_(this) as *mut Self,
                    ScannerLocation::with_b(formals_start_pos, formals_end_pos),
                    MessageTemplate::BadGetterArity,
                );
            }
        } else if is_setter_function(function_kind) {
            if param_count != 1 {
                <Self as expression_scope::ReportMessageAt>::report_message_at(
                    Self::impl_(this) as *mut Self,
                    ScannerLocation::with_b(formals_start_pos, formals_end_pos),
                    MessageTemplate::BadSetterArity,
                );
            }
            if has_rest {
                <Self as expression_scope::ReportMessageAt>::report_message_at(
                    Self::impl_(this) as *mut Self,
                    ScannerLocation::with_b(formals_start_pos, formals_end_pos),
                    MessageTemplate::BadSetterRestParameter,
                );
            }
        }
    }

    pub unsafe fn is_next_let_keyword(this: *mut Self) -> bool {
        let next_next = Self::peek_ahead(this);
        match next_next {
            // `let let;` is disallowed by static semantics, but the
            // token must be first interpreted as a keyword in order
            // for those semantics to apply. This ensures that ASI is
            // not honored when a LineTerminator separates the
            // tokens.
            TokenValue::LeftBrace
            | TokenValue::LeftBracket
            | TokenValue::Identifier
            | TokenValue::Static
            | TokenValue::Let
            | TokenValue::Yield
            | TokenValue::Await
            | TokenValue::Get
            | TokenValue::Set
            | TokenValue::Of
            | TokenValue::Using
            | TokenValue::Accessor
            | TokenValue::Async => true,
            TokenValue::FutureStrictReservedWord | TokenValue::EscapedStrictReservedWord => {
                // The early error rule for future reserved keywords
                // (https://tc39.es/ecma262/#sec-identifiers-static-semantics-early-errors)
                // uses the static semantics StringValue of IdentifierName, which
                // normalizes escape sequences. So, both escaped and unescaped future
                // reserved keywords are allowed as identifiers in sloppy mode.
                is_sloppy(Self::language_mode(this))
            }
            _ => false,
        }
    }

    pub unsafe fn parse_class_expression<Y: Copy, Z: Copy>(this: *mut Self, outer_scope: *mut Scope) -> Y
    where
        Impl: EmptyIdentifierString<Z> + GetIdentifier<Z> + IsArguments<Z>,
        Self: expression_scope::ReportMessageAt + ReportUnexpectedToken + ParseClassLiteral<Z, Y>,
        ExpressionScope<V, Impl>: RecordStrictModeParameterError,
    {
        Self::consume(this, TokenValue::Class);
        let class_token_pos = Self::position(this);
        let mut name = <Impl as EmptyIdentifierString<Z>>::empty_identifier_string(Self::impl_(this));
        let mut is_strict_reserved_name = false;
        let mut class_name_location = ScannerLocation::invalid();
        if Self::peek_any_identifier(this) {
            name = Self::parse_and_classify_identifier::<Z>(this, Self::next(this));
            class_name_location = *Scanner::location(Self::scanner(this));
            is_strict_reserved_name = Token::is_strict_reserved_word(Scanner::current_token(Self::scanner(this)));
        }
        <Self as ParseClassLiteral<Z, Y>>::parse_class_literal(
            this,
            outer_scope,
            name,
            class_name_location,
            is_strict_reserved_name,
            class_token_pos,
        )
    }

    pub unsafe fn classify_parameter<Y: Copy>(this: *mut Self, parameter: Y, begin: i32, end: i32)
    where
        Impl: IsEvalOrArguments<Y>,
        ExpressionScope<V, Impl>: RecordStrictModeParameterError,
    {
        if <Impl as IsEvalOrArguments<Y>>::is_eval_or_arguments(Self::impl_(this), parameter) {
            <ExpressionScope<V, Impl> as RecordStrictModeParameterError>::record_strict_mode_parameter_error(
                Self::expression_scope(this),
                &ScannerLocation::with_b(begin, end),
                MessageTemplate::StrictEvalArguments,
            );
        }
    }

    pub unsafe fn parse_statement_list_item<Y: Copy, Z: Copy>(this: *mut Self) -> Y
    where
        Self: ParseHoistableDeclaration<Y>
            + ParseClassDeclaration<Y>
            + ParseVariableDeclarations<Impl, Z>
            + expression_scope::ReportMessageAt
            + ReportUnexpectedToken
            + ParseStatement<Y>,
        Impl: BuildInitializationBlock<Z, Y>,
    {
        // ECMA 262 6th Edition
        // StatementListItem[Yield, Return] :
        //   Statement[?Yield, ?Return]
        //   Declaration[?Yield]
        //
        // Declaration[Yield] :
        //   HoistableDeclaration[?Yield]
        //   ClassDeclaration[?Yield]
        //   LexicalDeclaration[In, ?Yield]
        //
        // HoistableDeclaration[Yield, Default] :
        //   FunctionDeclaration[?Yield, ?Default]
        //   GeneratorDeclaration[?Yield, ?Default]
        //
        // LexicalDeclaration[In, Yield, Await] :
        //   LetOrConst BindingList[?In, ?Yield, ?Await, +Pattern] ;
        //   UsingDeclaration[?In, ?Yield, ?Await, ~Pattern];
        //   [+Await] AwaitUsingDeclaration[?In, ?Yield];

        match Self::peek(this) {
            TokenValue::Function => {
                return Self::parse_hoistable_declaration::<Y>(
                    this,
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    false,
                );
            }
            TokenValue::Class => {
                Self::consume(this, TokenValue::Class);
                return <Self as ParseClassDeclaration<Y>>::parse_class_declaration(
                    this,
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    false,
                );
            }
            TokenValue::Var | TokenValue::Const => {
                return Self::parse_variable_statement::<Y, Z>(
                    this,
                    VariableDeclarationContext::StatementListItem,
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                );
            }
            TokenValue::Let => {
                if Self::is_next_let_keyword(this) {
                    return Self::parse_variable_statement::<Y, Z>(
                        this,
                        VariableDeclarationContext::StatementListItem,
                        std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    );
                }
            }
            TokenValue::Using => 'switch: {
                if !Self::is_using_allowed(this) {
                    break 'switch;
                }
                if !Scanner::has_line_terminator_after_next(Self::scanner(this))
                    && Token::is_any_identifier(Self::peek_ahead(this))
                {
                    return Self::parse_variable_statement::<Y, Z>(
                        this,
                        VariableDeclarationContext::StatementListItem,
                        std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    );
                }
            }
            TokenValue::Await => 'switch: {
                if !Self::is_await_allowed(this) {
                    break 'switch;
                }
                if !Self::is_using_allowed(this) {
                    break 'switch;
                }
                if !Scanner::has_line_terminator_after_next(Self::scanner(this))
                    && matches!(Self::peek_ahead(this), TokenValue::Using)
                    && !Scanner::has_line_terminator_after_next_next(Self::scanner(this))
                    && Token::is_any_identifier(Self::peek_ahead_ahead(this))
                {
                    return Self::parse_variable_statement::<Y, Z>(
                        this,
                        VariableDeclarationContext::StatementListItem,
                        std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    );
                }
            }
            TokenValue::Async => {
                if matches!(Self::peek_ahead(this), TokenValue::Function)
                    && !Scanner::has_line_terminator_after_next(Self::scanner(this))
                {
                    Self::consume(this, TokenValue::Async);
                    return Self::parse_async_function_declaration::<Y>(
                        this,
                        std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                        false,
                    );
                }
            }
            _ => {}
        }
        <Self as ParseStatement<Y>>::parse_statement(
            this,
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            AllowLabelledFunctionStatement::AllowLabelledFunctionStatement,
        )
    }

    pub unsafe fn parse_block<Y: Copy>(this: *mut Self, labels: *mut ZoneList<*const AstRawString>) -> Y
    where
        Self: ParseBlock<Y>,
    {
        <Self as ParseBlock<Y>>::parse_block(this, labels, Self::new_scope(this, ScopeType::BLOCK_SCOPE))
    }

    pub unsafe fn parse_variable_statement<Y: Copy, Z: Copy>(
        this: *mut Self,
        var_context: VariableDeclarationContext,
        names: *mut ZoneList<*const AstRawString>,
    ) -> Y
    where
        Self: ParseVariableDeclarations<Impl, Z> + expression_scope::ReportMessageAt + ReportUnexpectedToken,
        Impl: BuildInitializationBlock<Z, Y>,
    {
        // VariableStatement ::
        //   VariableDeclarations ';'

        // The scope of a var declared variable anywhere inside a function
        // is the entire function (ECMA-262, 3rd, 10.1.3, and 12.2). Thus we can
        // transform a source-level var declaration into a (Function) Scope
        // declaration, and rewrite the source-level initialization into an assignment
        // statement. We use a block to collect multiple assignments.
        //
        // We mark the block as initializer block because we don't want the
        // rewriter to add a '.result' assignment to such a block (to get compliant
        // behavior for code such as print(eval('var x = 7')), and for cosmetic
        // reasons when pretty-printing. Also, unless an assignment (initialization)
        // is inside an initializer block, it is ignored.

        rt::scoped!(DeclarationParsingResult<Impl, Z>, parsing_result = DeclarationParsingResult::<Impl, Z>::new());
        <Self as ParseVariableDeclarations<Impl, Z>>::parse_variable_declarations(
            this,
            var_context,
            &raw mut parsing_result,
            names,
        );
        Self::expect_semicolon(this);
        <Impl as BuildInitializationBlock<Z, Y>>::build_initialization_block(Self::impl_(this), &raw mut parsing_result)
    }
}

impl ParserBaseParser {
    #[inline(never)]
    pub unsafe fn report_message_at_i8<const N: usize>(
        this: *mut Self,
        source_location: ScannerLocation,
        message: MessageTemplate,
        args: *const [i8; N],
    ) {
        PendingCompilationErrorHandler::report_message_at(
            Self::pending_error_handler_mut(Self::impl_(this) as *mut Self),
            source_location.beg_pos,
            source_location.end_pos,
            message,
            args as *const i8,
        );
        Scanner::set_parser_error(Self::scanner(this));
    }

    #[inline(never)]
    pub unsafe fn report_message_at<T: Copy>(
        this: *mut Self,
        source_location: ScannerLocation,
        message: MessageTemplate,
        args: *const T,
    ) where
        PendingCompilationErrorHandler: ReportMessageAtWithStartPosition<T>,
    {
        <PendingCompilationErrorHandler as ReportMessageAtWithStartPosition<T>>::report_message_at(
            Self::pending_error_handler_mut(Self::impl_(this) as *mut Self),
            source_location.beg_pos,
            source_location.end_pos,
            message,
            args,
        );
        Scanner::set_parser_error(Self::scanner(this));
    }
}

impl ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> {
    #[inline(never)]
    pub unsafe fn report_message_at_i8<const N: usize>(
        this: *mut Self,
        source_location: ScannerLocation,
        message: MessageTemplate,
        args: *const [i8; N],
    ) {
        PendingCompilationErrorHandler::report_message_at(
            PreParser::pending_error_handler(Self::impl_(this)),
            source_location.beg_pos,
            source_location.end_pos,
            message,
            args as *const i8,
        );
        Scanner::set_parser_error(Self::scanner(this));
    }

    #[inline(never)]
    pub unsafe fn report_message_at<T: Copy>(
        this: *mut Self,
        source_location: ScannerLocation,
        message: MessageTemplate,
        args: *const T,
    ) where
        PendingCompilationErrorHandler: ReportMessageAtWithStartPosition<T>,
    {
        <PendingCompilationErrorHandler as ReportMessageAtWithStartPosition<T>>::report_message_at(
            PreParser::pending_error_handler(Self::impl_(this)),
            source_location.beg_pos,
            source_location.end_pos,
            message,
            args,
        );
        Scanner::set_parser_error(Self::scanner(this));
    }
}

pub static FUNCTION_KINDS: rt::Const<[[[FunctionKind; 2]; 2]; 3]> = rt::Const::new([
    [
        [FunctionKind::NormalFunction, FunctionKind::AsyncFunction],
        [FunctionKind::GeneratorFunction, FunctionKind::AsyncGeneratorFunction],
    ],
    [
        [FunctionKind::ConciseMethod, FunctionKind::AsyncConciseMethod],
        [FunctionKind::ConciseGeneratorMethod, FunctionKind::AsyncConciseGeneratorMethod],
    ],
    [
        [FunctionKind::StaticConciseMethod, FunctionKind::StaticAsyncConciseMethod],
        [FunctionKind::StaticConciseGeneratorMethod, FunctionKind::StaticAsyncConciseGeneratorMethod],
    ],
]);

impl<Impl: Copy> New<*mut *mut Scope, *mut Scope> for ParserBaseBlockState<Impl> {
    #[inline(always)]
    unsafe fn new(scope_stack: *mut *mut Scope, scope: *mut Scope) -> Self {
        ParserBaseBlockState::<Impl>::new(scope_stack, scope)
    }
}

impl<Impl: Copy> Destroy<(), (), (), 0, 0, 0> for ParserBaseBlockState<Impl> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ParserBaseBlockState::<Impl>::destroy(this) }
}

pub type ClassInfoParser = ClassInfo<
    Parser,
    *mut Expression,
    *mut ZoneList<*mut ClassLiteralProperty>,
    *mut ZoneList<*mut ClassLiteralStaticElement>,
    *mut FunctionLiteral,
>;

pub trait AstNodeFactory: Sized {
    unsafe fn ast_node_factory(this: *mut Self) -> *mut ast::AstNodeFactory;
}

pub trait ReportUnexpectedToken: Sized {
    unsafe fn report_unexpected_token(this: *mut Self, token: TokenValue);
}

pub trait ReportMessageAt<T, Ts0>: Sized {
    unsafe fn report_message_at(this: *mut Self, source_location: ScannerLocation, message: MessageTemplate, args: Ts0);
}

pub trait CountUsage: Sized {
    unsafe fn count_usage(this: *mut Self, feature: UseCounterFeature);
}

pub trait IsEvalOrArguments<T>: Sized {
    unsafe fn is_eval_or_arguments(this: *const Self, identifier: T) -> bool;
}

pub trait IsNull<T>: Sized {
    unsafe fn is_null(subject: T) -> bool;
}

pub trait SetLanguageMode: Sized {
    unsafe fn set_language_mode(this: *mut Self, scope: *mut Scope, mode: LanguageMode);
}

pub trait ReportMessageAtAstRawString: Sized {
    unsafe fn report_message_at(
        this: *mut Self,
        source_location: ScannerLocation,
        message: MessageTemplate,
        args: *const AstRawString,
        args_2: *const AstRawString,
        args_3: *const i8,
    );
}

pub trait ReportMessageAtWithStartPosition<T>: Sized {
    unsafe fn report_message_at(
        this: *mut PendingCompilationErrorHandler,
        start_position: i32,
        end_position: i32,
        message: MessageTemplate,
        arg: *const T,
    );
}

rt::forward!(ParserBaseParser as expression_scope::ReportMessageAt: report_message_at(this: *mut Self, source_location: ScannerLocation, message: MessageTemplate) = Self::report_message_at_parser);

impl<T: Copy> ReportMessageAt<T, *const T> for ParserBaseParser
where
    PendingCompilationErrorHandler: ReportMessageAtWithStartPosition<T>,
{
    #[inline(always)]
    unsafe fn report_message_at(
        this: *mut Self,
        source_location: ScannerLocation,
        message: MessageTemplate,
        args: *const T,
    ) {
        ParserBaseParser::report_message_at::<T>(this, source_location, message, args)
    }
}

rt::forward!(ParserBaseParser as ReportMessageAtAstRawString: report_message_at(this: *mut Self, source_location: ScannerLocation, message: MessageTemplate, args: *const AstRawString, args_2: *const AstRawString, args_3: *const i8) = Self::report_message_at_ast_raw_string);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as expression_scope::ReportMessageAt: report_message_at(this: *mut Self, source_location: ScannerLocation, message: MessageTemplate) = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::report_message_at_pre_parser);

impl<T: Copy> ReportMessageAt<T, *const T>
    for ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>
where
    PendingCompilationErrorHandler: ReportMessageAtWithStartPosition<T>,
{
    #[inline(always)]
    unsafe fn report_message_at(
        this: *mut Self,
        source_location: ScannerLocation,
        message: MessageTemplate,
        args: *const T,
    ) {
        <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::report_message_at::<T>(
            this,
            source_location,
            message,
            args,
        )
    }
}

rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as ReportMessageAtAstRawString: report_message_at(this: *mut Self, source_location: ScannerLocation, message: MessageTemplate, args: *const AstRawString, args_2: *const AstRawString, args_3: *const i8) = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::report_message_at_ast_raw_string);

pub trait ValidateDuplicate<T>: Sized {
    unsafe fn validate_duplicate(this: *const Self, preparser: *mut T);
}

pub trait ValidateStrictMode<T>: Sized {
    unsafe fn validate_strict_mode(this: *const Self, parser: *mut T);
}

rt::forward!(ParserBaseParser as ParseIdentifier<*const AstRawString>: parse_identifier(this: *mut Self) -> *const AstRawString = Self::parse_identifier);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as ParseIdentifier<PreParserIdentifier>: parse_identifier(this: *mut Self) -> PreParserIdentifier = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_identifier);

pub trait DoParseMemberExpressionContinuation<T>: Sized {
    unsafe fn do_parse_member_expression_continuation(this: *mut Self, expression: T) -> T;
}

pub trait IsIdentifier<T>: Sized {
    unsafe fn is_identifier(expression: T) -> bool;
}

pub trait AsIdentifier<T, U>: Sized {
    unsafe fn as_identifier(expression: T) -> U;
}

pub trait FunctionKinds: Sized {
    unsafe fn value() -> &'static rt::Const<[[[FunctionKind; 2]; 2]; 3]>;
}

rt::forward!(PreParser as FunctionKinds: value() -> &'static rt::Const<[[[FunctionKind; 2]; 2]; 3]> = &FUNCTION_KINDS);
rt::forward!(Parser as FunctionKinds: value() -> &'static rt::Const<[[[FunctionKind; 2]; 2]; 3]> = &FUNCTION_KINDS);

pub trait IsEval<T>: Sized {
    unsafe fn is_eval(this: *const Self, identifier: T) -> bool;
}

pub type AcceptINScopeParser = AcceptINScope<
    Parser,
    FuncNameInferrer,
    ast::AstNodeFactory,
    ParserTypesParser,
    ParserFormalParameters,
    *mut BreakableStatement,
>;

rt::forward!(ParserBaseParser as ReportUnexpectedToken: report_unexpected_token(this: *mut Self, token: TokenValue) = Self::report_unexpected_token);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as ReportUnexpectedToken: report_unexpected_token(this: *mut Self, token: TokenValue) = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::report_unexpected_token);

pub trait IsArguments<T>: Sized {
    unsafe fn is_arguments(this: *const Self, identifier: T) -> bool;
}

pub trait RecordStrictModeParameterError: Sized {
    unsafe fn record_strict_mode_parameter_error(
        this: *mut Self,
        loc: *const ScannerLocation,
        message: MessageTemplate,
    );
}

pub trait EmptyIdentifierString<T>: Sized {
    unsafe fn empty_identifier_string(this: *const Self) -> T;
}

pub trait GetIdentifier<T>: Sized {
    unsafe fn get_identifier(this: *const Self) -> T;
}

pub trait ParseIdentifier<T>: Sized {
    unsafe fn parse_identifier(this: *mut Self) -> T;
}

pub trait GetSymbol<T>: Sized {
    unsafe fn get_symbol(this: *const Self) -> T;
}

rt::forward!(ParserBaseParser as ParsePrimaryExpression<*mut Expression>: parse_primary_expression(this: *mut Self) -> *mut Expression = Self::parse_primary_expression);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as ParsePrimaryExpression<PreParserExpression>: parse_primary_expression(this: *mut Self) -> PreParserExpression = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_primary_expression);

pub trait ParseExpressionCoverGrammar<T>: Sized {
    unsafe fn parse_expression_cover_grammar(this: *mut Self) -> T;
}

pub trait ParseConditionalChainAssignmentExpressionCoverGrammar<T>: Sized {
    unsafe fn parse_conditional_chain_assignment_expression_cover_grammar(this: *mut Self, else_found: *mut bool) -> T;
}

pub trait ParseAssignmentExpressionCoverGrammar<T>: Sized {
    unsafe fn parse_assignment_expression_cover_grammar(this: *mut Self) -> T;
}

rt::forward!(ParserBaseParser as ParseExpressionCoverGrammar<*mut Expression>: parse_expression_cover_grammar(this: *mut Self) -> *mut Expression = Self::parse_expression_cover_grammar);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as ParseExpressionCoverGrammar<PreParserExpression>: parse_expression_cover_grammar(this: *mut Self) -> PreParserExpression = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_expression_cover_grammar);

pub trait ParseBlock<T>: Sized {
    unsafe fn parse_block(this: *mut Self, labels: *mut ZoneList<*const AstRawString>, block_scope: *mut Scope) -> T;
}

rt::forward!(ParserBaseParser as ParseConditionalChainAssignmentExpressionCoverGrammar<*mut Expression>: parse_conditional_chain_assignment_expression_cover_grammar(this: *mut Self, else_found: *mut bool) -> *mut Expression = Self::parse_conditional_chain_assignment_expression_cover_grammar);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as ParseConditionalChainAssignmentExpressionCoverGrammar<PreParserExpression>: parse_conditional_chain_assignment_expression_cover_grammar(this: *mut Self, else_found: *mut bool) -> PreParserExpression = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_conditional_chain_assignment_expression_cover_grammar);
rt::forward!(ParserBaseParser as ParseAssignmentExpressionCoverGrammar<*mut Expression>: parse_assignment_expression_cover_grammar(this: *mut Self) -> *mut Expression = Self::parse_assignment_expression_cover_grammar);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as ParseAssignmentExpressionCoverGrammar<PreParserExpression>: parse_assignment_expression_cover_grammar(this: *mut Self) -> PreParserExpression = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_assignment_expression_cover_grammar);

pub trait ParseConditionalChainExpression<T>: Sized {
    unsafe fn parse_conditional_chain_expression(this: *mut Self, condition: T, condition_pos: i32) -> T;
}

pub trait ParseCoalesceExpression<T>: Sized {
    unsafe fn parse_coalesce_expression(this: *mut Self, expression: T) -> T;
}

pub trait ParseBinaryContinuation<T>: Sized {
    unsafe fn parse_binary_continuation(this: *mut Self, x: T, prec: i32, prec1: i32) -> T;
}

pub trait ParseBinaryExpression<T>: Sized {
    unsafe fn parse_binary_expression(this: *mut Self, prec: i32) -> T;
}

rt::forward!(ParserBaseParser as ParseCoalesceExpression<*mut Expression>: parse_coalesce_expression(this: *mut Self, expression: *mut Expression) -> *mut Expression = Self::parse_coalesce_expression);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as ParseCoalesceExpression<PreParserExpression>: parse_coalesce_expression(this: *mut Self, expression: PreParserExpression) -> PreParserExpression = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_coalesce_expression);
rt::forward!(ParserBaseParser as ParseConditionalChainExpression<*mut Expression>: parse_conditional_chain_expression(this: *mut Self, condition: *mut Expression, condition_pos: i32) -> *mut Expression = Self::parse_conditional_chain_expression);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as ParseConditionalChainExpression<PreParserExpression>: parse_conditional_chain_expression(this: *mut Self, condition: PreParserExpression, condition_pos: i32) -> PreParserExpression = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_conditional_chain_expression);
rt::forward!(ParserBaseParser as ParseBinaryContinuation<*mut Expression>: parse_binary_continuation(this: *mut Self, x: *mut Expression, prec: i32, prec1: i32) -> *mut Expression = Self::parse_binary_continuation);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as ParseBinaryContinuation<PreParserExpression>: parse_binary_continuation(this: *mut Self, x: PreParserExpression, prec: i32, prec1: i32) -> PreParserExpression = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_binary_continuation);
rt::forward!(ParserBaseParser as ParseBinaryExpression<*mut Expression>: parse_binary_expression(this: *mut Self, prec: i32) -> *mut Expression = Self::parse_binary_expression);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as ParseBinaryExpression<PreParserExpression>: parse_binary_expression(this: *mut Self, prec: i32) -> PreParserExpression = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_binary_expression);
rt::forward!(ParserBaseParser as ParseUnaryOrPrefixExpression<*mut Expression>: parse_unary_or_prefix_expression(this: *mut Self) -> *mut Expression = Self::parse_unary_or_prefix_expression);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as ParseUnaryOrPrefixExpression<PreParserExpression>: parse_unary_or_prefix_expression(this: *mut Self) -> PreParserExpression = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_unary_or_prefix_expression);
rt::forward!(ParserBaseParser as ParseAwaitExpression<*mut Expression>: parse_await_expression(this: *mut Self) -> *mut Expression = Self::parse_await_expression);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as ParseAwaitExpression<PreParserExpression>: parse_await_expression(this: *mut Self) -> PreParserExpression = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_await_expression);

pub trait ParseUnaryOrPrefixExpression<T>: Sized {
    unsafe fn parse_unary_or_prefix_expression(this: *mut Self) -> T;
}

pub trait ParseAwaitExpression<T>: Sized {
    unsafe fn parse_await_expression(this: *mut Self) -> T;
}

pub trait ParsePostfixContinuation<T>: Sized {
    unsafe fn parse_postfix_continuation(this: *mut Self, expression: T, lhs_beg_pos: i32) -> T;
}

rt::forward!(ParserBaseParser as ParsePostfixContinuation<*mut Expression>: parse_postfix_continuation(this: *mut Self, expression: *mut Expression, lhs_beg_pos: i32) -> *mut Expression = Self::parse_postfix_continuation);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as ParsePostfixContinuation<PreParserExpression>: parse_postfix_continuation(this: *mut Self, expression: PreParserExpression, lhs_beg_pos: i32) -> PreParserExpression = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_postfix_continuation);

pub trait ParseLeftHandSideContinuation<T>: Sized {
    unsafe fn parse_left_hand_side_continuation(this: *mut Self, result: T) -> T;
}

rt::forward!(ParserBaseParser as ParseLeftHandSideContinuation<*mut Expression>: parse_left_hand_side_continuation(this: *mut Self, result: *mut Expression) -> *mut Expression = Self::parse_left_hand_side_continuation);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as ParseLeftHandSideContinuation<PreParserExpression>: parse_left_hand_side_continuation(this: *mut Self, result: PreParserExpression) -> PreParserExpression = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_left_hand_side_continuation);

pub trait ParsePrimaryExpression<T>: Sized {
    unsafe fn parse_primary_expression(this: *mut Self) -> T;
}

rt::forward!(ParserBaseParser as DoParseMemberExpressionContinuation<*mut Expression>: do_parse_member_expression_continuation(this: *mut Self, expression: *mut Expression) -> *mut Expression = Self::do_parse_member_expression_continuation);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as DoParseMemberExpressionContinuation<PreParserExpression>: do_parse_member_expression_continuation(this: *mut Self, expression: PreParserExpression) -> PreParserExpression = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::do_parse_member_expression_continuation);
rt::forward!(ParserBaseParser as ParseVariableDeclarations<Parser, *mut Expression>: parse_variable_declarations(this: *mut Self, var_context: VariableDeclarationContext, parsing_result: *mut DeclarationParsingResult<Parser, *mut Expression>, names: *mut ZoneList<*const AstRawString>) = Self::parse_variable_declarations);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as ParseVariableDeclarations<PreParser, PreParserExpression>: parse_variable_declarations(this: *mut Self, var_context: VariableDeclarationContext, parsing_result: *mut DeclarationParsingResult<PreParser>, names: *mut ZoneList<*const AstRawString>) = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_variable_declarations);

pub trait ParseHoistableDeclaration<T>: Sized {
    unsafe fn parse_hoistable_declaration(
        this: *mut Self,
        pos: i32,
        flags: ParseFunctionFlags,
        names: *mut ZoneList<*const AstRawString>,
        default_export: bool,
    ) -> T;
}

rt::forward!(ParserBaseParser as ParseHoistableDeclaration<*mut Statement>: parse_hoistable_declaration(this: *mut Self, pos: i32, flags: ParseFunctionFlags, names: *mut ZoneList<*const AstRawString>, default_export: bool) -> *mut Statement = Self::parse_hoistable_declaration_i32);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as ParseHoistableDeclaration<PreParserStatement>: parse_hoistable_declaration(this: *mut Self, pos: i32, flags: ParseFunctionFlags, names: *mut ZoneList<*const AstRawString>, default_export: bool) -> PreParserStatement = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_hoistable_declaration_i32);
rt::forward!(ParserBaseParser as ParseClassDeclaration<*mut Statement>: parse_class_declaration(this: *mut Self, names: *mut ZoneList<*const AstRawString>, default_export: bool) -> *mut Statement = Self::parse_class_declaration);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as ParseClassDeclaration<PreParserStatement>: parse_class_declaration(this: *mut Self, names: *mut ZoneList<*const AstRawString>, default_export: bool) -> PreParserStatement = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_class_declaration);

pub trait HasCheckedSyntax: Sized {
    unsafe fn has_checked_syntax(this: *mut Self) -> bool;
}

pub trait ParseClassLiteral<T, U>: Sized {
    unsafe fn parse_class_literal(
        this: *mut Self,
        outer_scope: *mut Scope,
        name: T,
        class_name_location: ScannerLocation,
        name_is_strict_reserved: bool,
        class_token_pos: i32,
    ) -> U;
}

rt::forward!(ParserBaseParser as ParseClassLiteral<*const AstRawString, *mut Expression>: parse_class_literal(this: *mut Self, outer_scope: *mut Scope, name: *const AstRawString, class_name_location: ScannerLocation, name_is_strict_reserved: bool, class_token_pos: i32) -> *mut Expression = Self::parse_class_literal);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as ParseClassLiteral<PreParserIdentifier, PreParserExpression>: parse_class_literal(this: *mut Self, outer_scope: *mut Scope, name: PreParserIdentifier, class_name_location: ScannerLocation, name_is_strict_reserved: bool, class_token_pos: i32) -> PreParserExpression = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_class_literal);

pub trait ParseClassDeclaration<T>: Sized {
    unsafe fn parse_class_declaration(
        this: *mut Self,
        names: *mut ZoneList<*const AstRawString>,
        default_export: bool,
    ) -> T;
}

pub trait ParseStatement<T>: Sized {
    unsafe fn parse_statement(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
        allow_function: AllowLabelledFunctionStatement,
    ) -> T;
}

rt::forward!(ParserBaseParser as ParseStatement<*mut Statement>: parse_statement(this: *mut Self, labels: *mut ZoneList<*const AstRawString>, own_labels: *mut ZoneList<*const AstRawString>, allow_function: AllowLabelledFunctionStatement) -> *mut Statement = Self::parse_statement_with_allow_function);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as ParseStatement<PreParserStatement>: parse_statement(this: *mut Self, labels: *mut ZoneList<*const AstRawString>, own_labels: *mut ZoneList<*const AstRawString>, allow_function: AllowLabelledFunctionStatement) -> PreParserStatement = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_statement_with_allow_function);
rt::forward!(ParserBaseParser as ParseBlock<*mut Block>: parse_block(this: *mut Self, labels: *mut ZoneList<*const AstRawString>, block_scope: *mut Scope) -> *mut Block = Self::parse_block_with_block_scope);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser> as ParseBlock<PreParserBlock>: parse_block(this: *mut Self, labels: *mut ZoneList<*const AstRawString>, block_scope: *mut Scope) -> PreParserBlock = <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory, ParserTypesPreParser>>::parse_block_with_block_scope);

pub trait ParseVariableDeclarations<Impl, T>: Sized {
    unsafe fn parse_variable_declarations(
        this: *mut Self,
        var_context: VariableDeclarationContext,
        parsing_result: *mut DeclarationParsingResult<Impl, T>,
        names: *mut ZoneList<*const AstRawString>,
    );
}

pub trait BuildInitializationBlock<T, U>: Sized {
    unsafe fn build_initialization_block(this: *mut Self, parsing_result: *mut DeclarationParsingResult<Self, T>) -> U;
}

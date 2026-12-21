// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/parser-base.h

use std::marker::PhantomData;
use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_isolate::UseCounterFeature;
use crate::lib::memory::{UniquePtrBlockState, UniquePtrBlockState_2, allocator};
use crate::lib::optional::{OptionalAllowReindexScope, OptionalMoveBaseBlockState, OptionalMoveBaseBlockState_2, optional};
use crate::lib::string::{add_str, string};
use crate::lib::vector::{VectorVariableProxy, vector};
use crate::src::ast::ast::{
    AstNodeFactory, Block, BreakableStatement, ClassLiteralProperty, ClassLiteralPropertyKind,
    ClassLiteralStaticElement, EagerCompileHint, Expression, ForEachStatement, ForStatement, FunctionLiteral,
    IterationStatement, IteratorType, ObjectLiteralProperty, ObjectLiteralPropertyKind, OnAbruptResume, ParameterFlag,
    ReturnStatement, Statement, VariableProxy, VisitMode,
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
use crate::src::base::pointer_with_payload::{PointerWithPayload, PointerWithPayloadFunctionState};
use crate::src::base::small_vector::NewWithObject;
use crate::src::base::strong_alias::InferName;
use crate::src::codegen::bailout_reason::BailoutReason;
use crate::src::common::assert_scope::DisallowGarbageCollection;
use crate::src::common::globals::{
    FUNCTION_LITERAL_ID_TOP_LEVEL, InitializationFlag, IsStaticFlag, LanguageMode, MAX_INT, NO_SOURCE_POSITION,
    ParsingWhileDebugging, REPLMode, ScopeType, VariableKind, VariableMode, immutable_lexical_variable_mode_to_string,
    is_immutable_lexical_variable_mode, is_lexical_variable_mode, is_sloppy, is_strict,
};
use crate::src::common::message_template::MessageTemplate;
use crate::src::flags::flags::V8_FLAGS;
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
    AccumulationScope, ArrowHeadParsingScope, Construct, ExpressionParsingScope, ExpressionScope,
    ExpressionScopeScopeType, NewRawVariable, ValidateExpression, VariableDeclarationParsingScope,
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
use crate::src::utils::scoped_list::ScopedList;
use crate::src::utils::utils::get_current_stack_position;
use crate::src::zone::zone::{Zone, ZoneScope};
use crate::src::zone::zone_containers::IntVector;
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::libc__::src::src::string::to_string;
use rt::{Place as _, Ptr, Text as _};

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
    pub scope: Ptr<DeclarationScope>,
    pub has_rest: bool,
    pub is_simple: bool,
    pub function_length: i32,
    pub arity: i32,
}

impl FormalParametersBase {
    #[inline]
    pub unsafe fn new(scope: Ptr<DeclarationScope>) -> Self {
        Self { scope, has_rest: false, is_simple: true, function_length: 0, arity: 0 }
    }

    #[inline]
    pub unsafe fn num_parameters(&self) -> i32 {
        // Don't include the rest parameter into the function's formal parameter
        // count (esp. the SharedFunctionInfo::internal_formal_parameter_count,
        // which says whether we need to create an inlined arguments frame).
        self.arity.wrapping_sub(self.has_rest as i32)
    }

    #[inline]
    pub unsafe fn update_arity_and_function_length(&self, is_optional: bool, is_rest: bool) {
        if !is_optional && !is_rest && self.function_length == self.arity {
            self.m().function_length = self.function_length.wrapping_add(1);
        }
        self.m().arity = self.arity.wrapping_add(1);
    }
}

/// Stack-allocated scope to collect source ranges from the parser.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct SourceRangeScope {
    pub scanner: Ptr<Scanner>,
    pub range: Ptr<SourceRange>,
}

impl SourceRangeScope {
    #[inline]
    pub unsafe fn new(scanner: Ptr<Scanner>, range: Ptr<SourceRange>) -> Self {
        let this = Self { scanner, range };
        this.range.m().start = scanner.peek_location().beg_pos;
        rt::dcheck!(this.range.start != NO_SOURCE_POSITION);
        rt::dcheck!(this.range.end == NO_SOURCE_POSITION);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        rt::dcheck!(NO_SOURCE_POSITION == self.range.end);
        self.range.m().end = self.scanner.location().end_pos;
        rt::dcheck!(self.range.end != NO_SOURCE_POSITION);
    }
}

impl rt::Destroy for SourceRangeScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourceRangeScope) { SourceRangeScope::destroy(&*this) }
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
    U = AstNodeFactory,
    V = ParserTypesPreParser,
    W = PreParserFormalParameters,
    X = PreParserStatement,
> {
    // Parser base's protected field members.
    /// Scope stack.
    pub scope: Ptr<Scope>,
    /// Stack of scopes for object literals we're currently parsing.
    pub object_literal_scope: Ptr<Scope>,
    /// The top scope for the current parsing item.
    pub original_scope: Ptr<Scope>,
    /// Function state stack.
    pub function_state: Ptr<ParserBaseFunctionState<Impl, X>>,
    pub fni: T,
    /// Not owned.
    pub ast_value_factory: Ptr<AstValueFactory>,
    pub ast_node_factory: U,
    pub max_drift: i32,
    pub runtime_call_stats: Ptr<RuntimeCallStats>,
    pub v8_file_logger: Ptr<V8FileLogger>,
    pub parsing_on_main_thread: bool,
    pub stack_limit: usize,
    pub pending_error_handler: Ptr<PendingCompilationErrorHandler>,
    pub zone: Ptr<Zone>,
    pub expression_scope: Ptr<ExpressionScope<V, Impl>>,
    pub pointer_buffer: vector<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>,
    pub variable_buffer: VectorVariableProxy,
    pub scanner: Ptr<Scanner>,
    pub flags: UnoptimizedCompileFlags,
    pub info_id: i32,
    pub bits: u8,
    pub default_eager_compile_hint: EagerCompileHint,
    pub compile_hints_magic_enabled: bool,
    pub compile_hints_per_function_magic_enabled: bool,
    pub parameters: Ptr<W>,
    pub next_arrow_function_info: NextArrowFunctionInfo<Impl>,
    /// The position of the token following the start parenthesis in the production
    /// PrimaryExpression :: '(' Expression ')'
    pub position_after_last_primary_expression_open_parenthesis: i32,
    pub accept_in: bool,
    pub allow_eval_cache: bool,
    pub _of: PhantomData<V>,
}

impl<Impl: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ParserBase<Impl, T, U, V, W, X> {
    #[inline(always)]
    pub unsafe fn has_module_in_scope_chain_bit(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_module_in_scope_chain_bits(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 0, 1, value as u8)
    }
}

pub type ParserBaseParser = ParserBase<
    Parser,
    FuncNameInferrer,
    AstNodeFactory,
    ParserTypesParser,
    ParserFormalParameters,
    Ptr<BreakableStatement>,
>;

impl ParserBaseParser {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.variable_buffer.destroy();
        self.pointer_buffer.destroy();
        self.fni.destroy();
    }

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
        compile_hints_magic_enabled: bool,
        compile_hints_per_function_magic_enabled: bool,
    ) {
        self.m().scope = Ptr::null();
        self.m().object_literal_scope = Ptr::null();
        self.m().original_scope = Ptr::null();
        self.m().function_state = Ptr::null();
        self.fni.construct(ast_value_factory);
        self.m().ast_value_factory = ast_value_factory;
        self.m().ast_node_factory = AstNodeFactory::new(ast_value_factory, zone);
        self.m().max_drift = 0;
        self.m().runtime_call_stats = runtime_call_stats;
        self.m().v8_file_logger = v8_file_logger;
        self.m().parsing_on_main_thread = parsing_on_main_thread;
        self.m().stack_limit = stack_limit;
        self.m().pending_error_handler = pending_error_handler;
        self.m().zone = zone;
        self.m().expression_scope = Ptr::null();
        self.m().pointer_buffer = vector::<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>::new();
        self.m().variable_buffer = VectorVariableProxy::new();
        self.m().scanner = scanner;
        self.m().flags = flags;
        self.m().info_id = 0;
        self.m().bits = 0;
        self.set_has_module_in_scope_chain_bits(self.flags.is_module());
        self.m().default_eager_compile_hint = EagerCompileHint::ShouldLazyCompile;
        self.m().compile_hints_magic_enabled = compile_hints_magic_enabled;
        self.m().compile_hints_per_function_magic_enabled = compile_hints_per_function_magic_enabled;
        self.m().next_arrow_function_info = NextArrowFunctionInfo::<Parser>::new();
        self.m().position_after_last_primary_expression_open_parenthesis = -1;
        self.m().accept_in = true;
        self.m().allow_eval_cache = true;
        self.pointer_buffer.reserve(32);
        self.variable_buffer.reserve(32);
    }

    #[inline]
    pub unsafe fn set_default_eager_compile_hint(&self, eager_compile_hint: EagerCompileHint) {
        self.m().default_eager_compile_hint = eager_compile_hint;
    }

    #[inline]
    pub unsafe fn default_eager_compile_hint(&self) -> EagerCompileHint { self.default_eager_compile_hint }

    #[inline]
    pub unsafe fn lookup_break_target(&self, label: Ptr<AstRawString>) -> Ptr<BreakableStatement> {
        let anonymous = Parser::is_null(label);
        let mut t = self.target_stack();
        while !t.is_null() {
            if (anonymous && t.is_target_for_anonymous())
                || (!anonymous && self.contains_label(t.labels(), self.impl_().get_raw_name_from_identifier(label)))
            {
                return t.statement();
            }
            t = t.previous();
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn lookup_continue_target(&self, label: Ptr<AstRawString>) -> Ptr<IterationStatement> {
        let anonymous = Parser::is_null(label);
        let mut t = self.target_stack();
        while !t.is_null() {
            'next: {
                if !t.is_iteration() {
                    break 'next;
                }
                // DCHECK(t->is_target_for_anonymous());
                if anonymous || self.contains_label(t.own_labels(), self.impl_().get_raw_name_from_identifier(label)) {
                    return self.impl_().as_iteration_statement(t.statement());
                }
            }
            t = t.previous();
        }
        Ptr::null()
    }

    #[inline]
    pub unsafe fn new_eval_scope(&self, parent: Ptr<Scope>) -> Ptr<DeclarationScope> {
        self.zone().make_declaration_scope_scope(
            self.zone(),
            parent,
            ScopeType::EVAL_SCOPE,
            FunctionKind::NormalFunction,
        )
    }

    #[inline]
    pub unsafe fn new_raw_variable(&self, name: Ptr<AstRawString>, pos: i32) -> Ptr<VariableProxy> {
        self.factory().ast_node_factory().new_variable_proxy_ast_raw_string(name, VariableKind::NORMAL_VARIABLE, pos)
    }

    #[inline]
    pub unsafe fn new_unresolved(&self, name: Ptr<AstRawString>) -> Ptr<VariableProxy> {
        self.scope().new_unresolved(
            self.factory().ast_node_factory(),
            name,
            self.scanner().location().beg_pos,
            VariableKind::NORMAL_VARIABLE,
        )
    }

    #[inline]
    pub unsafe fn new_unresolved_with_begin_pos(
        &self,
        name: Ptr<AstRawString>,
        begin_pos: i32,
        kind: VariableKind,
    ) -> Ptr<VariableProxy> {
        self.scope().new_unresolved(self.factory().ast_node_factory(), name, begin_pos, kind)
    }

    /// Returns the position past the following semicolon (if it exists), and the
    /// position past the end of the current token otherwise.
    #[inline]
    pub unsafe fn position_after_semicolon(&self) -> i32 {
        if matches!(self.peek(), TokenValue::Semicolon) { self.peek_end_position() } else { self.end_position() }
    }

    /// Checks whether an octal literal was last seen between beg_pos and end_pos.
    /// Only called for strict mode strings.
    #[inline]
    pub unsafe fn check_strict_octal_literal(&self, beg_pos: i32, end_pos: i32) {
        let octal = self.scanner().octal_position();
        if octal.is_valid() && beg_pos <= octal.beg_pos && octal.end_pos <= end_pos {
            let message = self.scanner().octal_message();
            // DCHECK_NE(message, MessageTemplate::kNone);
            self.impl_().report_message_at_parser(octal, message);
            self.scanner().clear_octal_position();
            if matches!(message, MessageTemplate::StrictDecimalWithLeadingZero) {
                self.impl_().count_usage(UseCounterFeature::DecimalWithLeadingZeroInStrictMode);
            }
        }
    }

    /// Checking the name of a function literal. This has to be done after parsing
    /// the function, since the function can declare itself strict.
    #[inline]
    pub unsafe fn check_function_name(
        &self,
        language_mode: LanguageMode,
        function_name: Ptr<AstRawString>,
        function_name_validity: FunctionNameValidity,
        function_name_loc: Ptr<ScannerLocation>,
    ) {
        if Parser::is_null(function_name) {
            return;
        }
        if matches!(function_name_validity, FunctionNameValidity::SkipFunctionNameCheck) {
            return;
        }
        // The function name needs to be checked in strict mode.
        if is_sloppy(language_mode) {
            return;
        }
        if self.impl_().is_eval_or_arguments(function_name) {
            self.impl_().report_message_at_parser(*function_name_loc, MessageTemplate::StrictEvalArguments);
            return;
        }
        if matches!(function_name_validity, FunctionNameValidity::FunctionNameIsStrictReserved) {
            self.impl_().report_message_at_parser(*function_name_loc, MessageTemplate::UnexpectedStrictReserved);
        }
    }

    #[inline]
    pub unsafe fn raise_language_mode(&self, mode: LanguageMode) {
        let old = self.scope().language_mode();
        self.impl_().set_language_mode(self.scope(), if old as u8 > mode as u8 { old } else { mode });
    }

    #[inline(never)]
    pub unsafe fn report_message_at_parser(&self, source_location: ScannerLocation, message: MessageTemplate) {
        self.impl_().pending_error_handler_mut().report_message_at(
            source_location.beg_pos,
            source_location.end_pos,
            message,
            Ptr::null(),
        );
        self.scanner().set_parser_error();
    }

    #[inline(never)]
    pub unsafe fn report_message_at_ast_raw_string(
        &self,
        source_location: ScannerLocation,
        message: MessageTemplate,
        args: Ptr<AstRawString>,
        args_2: Ptr<AstRawString>,
        args_3: Ptr<i8>,
    ) {
        self.impl_().pending_error_handler_mut().report_message_at_ast_raw_string_with_arg1_ast_raw_string(
            source_location.beg_pos,
            source_location.end_pos,
            message,
            args,
            args_2,
            args_3,
        );
        self.scanner().set_parser_error();
    }

    #[inline]
    pub unsafe fn validate_formal_parameters(
        &self,
        language_mode: LanguageMode,
        parameters: Ptr<ParserFormalParameters>,
        allow_duplicates: bool,
    ) {
        if !allow_duplicates {
            parameters.validate_duplicate(self.impl_());
        }
        if is_strict(language_mode) {
            parameters.validate_strict_mode(self.impl_());
        }
    }

    #[inline(always)]
    pub unsafe fn parse_identifier(&self) -> Ptr<AstRawString> {
        self.parse_identifier_with_function_kind(self.function_state.kind())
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
    pub unsafe fn check_conflicting_var_declarations(&self, scope: Ptr<DeclarationScope>) {
        let mut allowed_catch_binding_var_redeclaration = false;
        let decl = scope.check_conflicting_var_declarations(allowed_catch_binding_var_redeclaration.p());
        if allowed_catch_binding_var_redeclaration {
            self.impl_().count_usage(UseCounterFeature::VarRedeclaredCatchBinding);
        }
        if !decl.is_null() {
            // In ES6, conflicting variable bindings are early errors.
            let name = decl.var().raw_name();
            let position = decl.position();
            let location: ScannerLocation = if position == NO_SOURCE_POSITION {
                ScannerLocation::invalid()
            } else {
                ScannerLocation::with_beg_pos(position, position.wrapping_add(1))
            };
            self.impl_().report_message_at::<AstRawString>(location, MessageTemplate::VarRedeclaration, name);
        }
    }

    #[inline]
    pub unsafe fn parse_statement(
        &self,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) -> Ptr<Statement> {
        self.parse_statement_with_allow_function(
            labels,
            own_labels,
            AllowLabelledFunctionStatement::DisallowLabelledFunctionStatement,
        )
    }

    #[inline]
    pub unsafe fn is_assignable_identifier(&self, expression: Ptr<Expression>) -> bool {
        if !Parser::is_identifier(expression) {
            return false;
        }
        if is_strict(self.language_mode()) && self.impl_().is_eval_or_arguments(Parser::as_identifier(expression)) {
            return false;
        }
        true
    }

    /// Keep track of eval() calls since they disable all local variable
    /// optimizations. This checks if expression is an eval call, and if yes,
    /// forwards the information to scope.
    #[inline]
    pub unsafe fn check_possible_eval_call(
        &self,
        expression: Ptr<Expression>,
        is_optional_call: bool,
        scope: Ptr<Scope>,
    ) -> bool {
        if Parser::is_identifier(expression)
            && self.impl_().is_eval(Parser::as_identifier(expression))
            && !is_optional_call
        {
            self.function_state.record_function_or_eval_call();
            scope.record_eval_call();
            return true;
        }
        false
    }

    /// Convenience method which determines the type of return statement to emit
    /// depending on the current function type.
    #[inline]
    pub unsafe fn build_return_statement(&self, mut expr: Ptr<Expression>, pos: i32, end_pos: i32) -> Ptr<Statement> {
        if Parser::is_null(expr) {
            expr = self.factory().new_undefined_literal(NO_SOURCE_POSITION).cast();
        } else if self.is_async_generator() {
            // In async generators, if there is an explicit operand to the return
            // statement, await the operand.
            expr = self.factory().new_await(expr, NO_SOURCE_POSITION).base.base.p();
            self.function_state.add_suspend();
        }
        if self.is_async_function() {
            return self.factory().new_async_return_statement(expr, pos, end_pos).base.base.p();
        }
        self.factory().new_return_statement(expr, pos, end_pos).base.base.p()
    }

    #[inline]
    pub unsafe fn module(&self) -> Ptr<SourceTextModuleDescriptor> { self.scope().as_module_scope_mut().module() }

    #[inline(always)]
    pub unsafe fn max_drift(&self) -> i32 { self.max_drift }

    #[inline(never)]
    pub unsafe fn report_unexpected_token(&self, token: TokenValue) {
        self.impl_().report_unexpected_token_at(*self.scanner.location(), token, MessageTemplate::UnexpectedToken);
    }

    /// Similar logic to parse_and_classify_identifier but the identifier is
    /// already parsed in prop_info. Returns false if this is an invalid
    /// identifier or an invalid use of the "arguments" keyword.
    #[inline(always)]
    pub unsafe fn classify_property_identifier(
        &self,
        next: TokenValue,
        prop_info: Ptr<ParsePropertyInfo<Parser, ParserTypesParser, Ptr<AstRawString>>>,
    ) -> bool {
        // Updates made here must be reflected on parse_and_classify_identifier.
        if is_in_range_token_value(next, TokenValue::Identifier, TokenValue::Async) {
            if self.impl_().is_arguments(prop_info.name) && self.scope().should_ban_arguments() {
                self.report_message(MessageTemplate::ArgumentsDisallowedInInitializerAndStaticBlock);
                return false;
            }
            return true;
        }
        if !Token::is_valid_identifier(
            next,
            self.language_mode(),
            self.is_generator(),
            self.is_await_as_identifier_disallowed(),
        ) {
            self.report_unexpected_token(next);
            return false;
        }
        // DCHECK(!prop_info->is_computed_name);
        if matches!(next, TokenValue::Await) {
            // DCHECK(!is_async_function());
            self.expression_scope().record_async_arrow_parameters_error(
                self.scanner().location(),
                MessageTemplate::AwaitBindingIdentifier,
            );
        }
        true
    }

    #[inline(always)]
    pub unsafe fn parse_and_classify_identifier(&self, next: TokenValue) -> Ptr<AstRawString> {
        // Updates made here must be reflected on classify_property_identifier.
        // DCHECK_EQ(scanner()->current_token(), next);
        if is_in_range_token_value(next, TokenValue::Identifier, TokenValue::Async) {
            let name = self.impl_().get_identifier();
            if self.impl_().is_arguments(name) && self.scope().should_ban_arguments() {
                self.report_message(MessageTemplate::ArgumentsDisallowedInInitializerAndStaticBlock);
                return self.impl_().empty_identifier_string();
            }
            return name;
        }
        if !Token::is_valid_identifier(
            next,
            self.language_mode(),
            self.is_generator(),
            self.is_await_as_identifier_disallowed(),
        ) {
            self.report_unexpected_token(next);
            return self.impl_().empty_identifier_string();
        }
        if matches!(next, TokenValue::Await) {
            self.expression_scope().record_async_arrow_parameters_error(
                self.scanner().location(),
                MessageTemplate::AwaitBindingIdentifier,
            );
            return self.impl_().get_identifier();
        }
        // DCHECK(Token::is_strict_reserved_word(next));
        self.expression_scope()
            .record_strict_mode_parameter_error(self.scanner().location(), MessageTemplate::UnexpectedStrictReserved);
        self.impl_().get_identifier()
    }

    /// Parses an identifier or a strict mode future reserved word. Allows passing
    /// in function_kind for the case of parsing the identifier in a function
    /// expression, where the relevant "function_kind" bit is of the function being
    /// parsed, not the containing function.
    #[inline(always)]
    pub unsafe fn parse_identifier_with_function_kind(&self, function_kind: FunctionKind) -> Ptr<AstRawString> {
        let next = self.next();
        if !Token::is_valid_identifier(
            next,
            self.language_mode(),
            is_generator_function(function_kind),
            self.flags().is_module() || self.is_await_as_identifier_disallowed_with_kind(function_kind),
        ) {
            self.report_unexpected_token(next);
            return self.impl_().empty_identifier_string();
        }
        self.impl_().get_identifier()
    }

    /// Same as above but additionally disallows 'eval' and 'arguments' in strict
    /// mode.
    pub unsafe fn parse_non_restricted_identifier(&self) -> Ptr<AstRawString> {
        let result = self.parse_identifier();
        if is_strict(self.language_mode()) && self.impl_().is_eval_or_arguments(result) {
            self.impl_().report_message_at_parser(*self.scanner().location(), MessageTemplate::StrictEvalArguments);
        }
        result
    }

    /// This method should be used to ambiguously parse property names that can
    /// become destructuring identifiers.
    #[inline(always)]
    pub unsafe fn parse_property_name(&self) -> Ptr<AstRawString> {
        let next = self.next();
        if Token::is_property_name(next) {
            if matches!(self.peek(), TokenValue::Colon) {
                return self.impl_().get_symbol();
            }
            return self.impl_().get_identifier();
        }
        self.report_unexpected_token(next);
        self.impl_().empty_identifier_string()
    }

    pub unsafe fn parse_property_or_private_property_name(&self, is_property_access: bool) -> Ptr<Expression> {
        let mut pos = self.position();
        let next = self.next();
        if !is_property_access {
            pos = self.position();
        }
        let name: Ptr<AstRawString>;
        let key: Ptr<Expression>;
        if Token::is_property_name(next) {
            name = self.impl_().get_symbol();
            key = self.factory().new_string_literal(name, pos).cast();
        } else if matches!(next, TokenValue::PrivateName) {
            // In the case of a top level function, we completely skip
            // analysing it's scope, meaning, we don't have a chance to
            // resolve private names and find that they are not enclosed in a
            // class body.
            //
            // Here, we check if this is a new private name reference in a top
            // level function and throw an error if so.
            rt::local!(private_name_scope_iter = PrivateNameScopeIterator::construct(self.scope()));
            // Parse the identifier so that we can display it in the error message
            name = self.impl_().get_identifier();
            // In debug-evaluate, we relax the private name resolution to enable
            // evaluation of obj.#member outside the class bodies in top-level scopes.
            if private_name_scope_iter.done() && !self.is_extraordinary_private_name_access_allowed() {
                self.impl_().report_message_at::<AstRawString>(
                    ScannerLocation::with_beg_pos(pos, pos.wrapping_add(1)),
                    MessageTemplate::InvalidPrivateFieldResolution,
                    self.impl_().get_raw_name_from_identifier(name),
                );
                return self.impl_().failure_expression();
            }
            key = self.impl_().expression_from_private_name(private_name_scope_iter, name, pos).cast();
        } else {
            self.report_unexpected_token(next);
            return self.impl_().failure_expression();
        }
        if is_property_access {
            self.impl_().push_literal_name(name);
        }
        key
    }

    pub unsafe fn parse_regexp_literal(&self) -> Ptr<Expression> {
        let pos = self.peek_position();
        if !self.scanner().scan_regexp_pattern() {
            self.next();
            self.report_message(MessageTemplate::UnterminatedRegExp);
            return self.impl_().failure_expression();
        }
        let pattern = self.get_next_symbol_for_regexp_literal();
        let flags = self.scanner().scan_regexp_flags();
        let flags_as_ast_raw_string = self.get_next_symbol_for_regexp_literal();
        if !flags.base.has_value() || !self.validate_regexp_flags(*flags.value_mut()) {
            self.next();
            self.report_message(MessageTemplate::MalformedRegExpFlags);
            return self.impl_().failure_expression();
        }
        self.next();
        let mut regexp_error = Error::None;
        if !self.validate_regexp_literal(pattern, *flags.value_mut(), regexp_error.p()) {
            if error_is_stack_overflow(regexp_error) {
                self.set_stack_overflow();
            }
            self.report_message_ast_raw_string(
                MessageTemplate::MalformedRegExp,
                pattern,
                flags_as_ast_raw_string,
                error_string(regexp_error),
            );
            return self.impl_().failure_expression();
        }
        self.factory().new_regexp_literal(pattern, flags.value_mut().to_mask_type(), pos).base.base.p()
    }

    pub unsafe fn parse_binding_pattern(&self) -> Ptr<Expression> {
        // Pattern ::
        //   Identifier
        //   ArrayLiteral
        //   ObjectLiteral

        let beg_pos = self.peek_position();
        let token = self.peek();
        if Token::is_any_identifier(token) {
            let name = self.parse_and_classify_identifier(self.next());
            return self.impl_().expression_from_identifier(name, beg_pos, InferName::new(true)).cast();
        }
        self.check_stack_overflow();
        let result: Ptr<Expression> = if matches!(token, TokenValue::LeftBracket) {
            self.parse_array_literal()
        } else if matches!(token, TokenValue::LeftBrace) {
            self.parse_object_literal()
        } else {
            self.report_unexpected_token(self.next());
            return self.impl_().failure_expression();
        };
        result
    }

    pub unsafe fn parse_primary_expression(&self) -> Ptr<Expression> {
        self.check_stack_overflow();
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

        let mut beg_pos = self.peek_position();
        let mut token = self.peek();
        if Token::is_any_identifier(token) {
            self.consume(token);
            let mut kind = FunctionKind::ArrowFunction;
            let function_pos = beg_pos;
            if matches!(token, TokenValue::Async) && !self.scanner().has_line_terminator_before_next() {
                // async function ...
                if matches!(self.peek(), TokenValue::Function) {
                    return self.parse_async_function_literal();
                }
                // async Identifier => ...
                if self.peek_any_identifier() && matches!(self.peek_ahead(), TokenValue::Arrow) {
                    token = self.next();
                    beg_pos = self.position();
                    kind = FunctionKind::AsyncArrowFunction;
                }
            }
            if matches!(self.peek(), TokenValue::Arrow) {
                rt::object!(
                    parsing_scope = ArrowHeadParsingScope::<ParserTypesParser, Parser>::construct(
                        self.impl_(),
                        kind,
                        self.peek_next_info_id()
                    )
                );
                let name = self.parse_and_classify_identifier(token);
                self.classify_parameter(name, beg_pos, self.end_position());
                let result =
                    self.impl_().expression_from_identifier(name, beg_pos, InferName::new(false)).cast::<Expression>();
                parsing_scope
                    .cast::<ExpressionParsingScope<ParserTypesParser, Parser>>()
                    .set_initializers(0, self.peek_position());
                self.m().next_arrow_function_info.scope = parsing_scope.validate_and_create_scope();
                self.m().next_arrow_function_info.function_literal_id = parsing_scope.function_literal_id();
                self.m().next_arrow_function_info.could_be_immediately_invoked =
                    self.position_after_last_primary_expression_open_parenthesis == function_pos;
                return result;
            }
            let name = self.parse_and_classify_identifier(token);
            return self.impl_().expression_from_identifier(name, beg_pos, InferName::new(true)).cast();
        }
        if Token::is_literal(token) {
            return self.impl_().expression_from_literal(self.next(), beg_pos);
        }
        match token {
            TokenValue::New => return self.parse_member_with_present_new_prefixes_expression(),
            TokenValue::This => {
                self.consume(TokenValue::This);
                // Not necessary for this.x, this.x(), this?.x and this?.x() to
                // store the source position for ThisExpression.
                if matches!(self.peek(), TokenValue::Period) || matches!(self.peek(), TokenValue::QuestionPeriod) {
                    return self.impl_().this_expression().cast();
                }
                return self.impl_().new_this_expression(beg_pos).cast();
            }
            TokenValue::AssignDiv | TokenValue::Div => return self.parse_regexp_literal(),
            TokenValue::Function => return self.parse_function_expression(),
            TokenValue::Super => return self.parse_super_expression(),
            TokenValue::Import => return self.parse_import_expressions(),
            TokenValue::LeftBracket => return self.parse_array_literal(),
            TokenValue::LeftBrace => return self.parse_object_literal(),
            TokenValue::LeftParen => {
                self.consume(TokenValue::LeftParen);
                if self.check(TokenValue::RightParen) {
                    // clear last next_arrow_function_info tracked strict parameters error.
                    self.next_arrow_function_info.clear_strict_parameter_error();
                    // ()=>x.  The continuation that consumes the => is in
                    // ParseAssignmentExpressionCoverGrammar.
                    if !matches!(self.peek(), TokenValue::Arrow) {
                        self.report_unexpected_token(TokenValue::RightParen);
                    }
                    self.m().next_arrow_function_info.scope =
                        self.new_function_scope(FunctionKind::ArrowFunction, Ptr::null());
                    self.m().next_arrow_function_info.function_literal_id = self.peek_next_info_id();
                    self.m().next_arrow_function_info.could_be_immediately_invoked =
                        self.position_after_last_primary_expression_open_parenthesis == beg_pos;
                    return self.factory().new_empty_parentheses(beg_pos).cast();
                }
                rt::scoped!(ScopeSnapshot, scope_snapshot = ScopeSnapshot::new(self.scope()));
                let could_be_immediately_invoked_arrow_function =
                    self.position_after_last_primary_expression_open_parenthesis == beg_pos;
                rt::object!(
                    maybe_arrow = ArrowHeadParsingScope::<ParserTypesParser, Parser>::construct(
                        self.impl_(),
                        FunctionKind::ArrowFunction,
                        self.peek_next_info_id()
                    )
                );
                self.m().position_after_last_primary_expression_open_parenthesis = self.peek_position();
                // Heuristically try to detect immediately called functions before
                // seeing the call parentheses.
                if matches!(self.peek(), TokenValue::Function)
                    || (matches!(self.peek(), TokenValue::Async) && matches!(self.peek_ahead(), TokenValue::Function))
                {
                    self.function_state.set_next_function_is_likely_called();
                }
                let _scope = rt::scoped(AcceptINScopeParser::new(self.p(), true));
                let expr = self.parse_expression_cover_grammar();
                expr.mark_parenthesized();
                self.expect(TokenValue::RightParen);
                if matches!(self.peek(), TokenValue::Arrow) {
                    self.m().next_arrow_function_info.scope = maybe_arrow.validate_and_create_scope();
                    self.m().next_arrow_function_info.function_literal_id = maybe_arrow.function_literal_id();
                    self.m().next_arrow_function_info.could_be_immediately_invoked =
                        could_be_immediately_invoked_arrow_function;
                    scope_snapshot.reparent(self.next_arrow_function_info.scope);
                } else {
                    maybe_arrow.validate_expression();
                }
                return expr;
            }
            TokenValue::Class => return self.parse_class_expression(self.scope()),
            TokenValue::TemplateSpan | TokenValue::TemplateTail => {
                return self.parse_template_literal(Ptr::null(), beg_pos, false);
            }
            TokenValue::Mod => {
                if self.flags().allow_natives_syntax() {
                    return self.parse_v8_intrinsic();
                }
            }
            _ => {}
        }
        self.report_unexpected_token(self.next());
        self.impl_().failure_expression()
    }

    /// These methods do not wrap the parsing of the expression inside a new
    /// expression_scope; they use the outer expression_scope instead. They should
    /// be used whenever we're parsing something with the "cover" grammar that
    /// recognizes both patterns and non-patterns (which roughly corresponds to
    /// what's inside the parentheses generated by the symbol
    /// "CoverParenthesizedExpressionAndArrowParameterList" in the ES 2017
    /// specification).
    pub unsafe fn parse_expression_cover_grammar(&self) -> Ptr<Expression> {
        // Expression ::
        //   AssignmentExpression
        //   Expression ',' AssignmentExpression

        rt::scoped!(ScopedList<Ptr<Expression>>, list = <ScopedList<Ptr<Expression>>>::new(self.pointer_buffer()));
        let mut expression = Ptr::<Expression>::null();
        rt::scoped!(AccumulationScope<ParserTypesParser, Parser>, accumulation_scope = AccumulationScope::new(self.expression_scope()));
        let mut variable_index: i32 = 0;
        loop {
            if matches!(self.peek(), TokenValue::Ellipsis)
                && self.expression_scope().can_be_arrow_parameter_declaration()
            {
                return self.parse_arrow_parameters_with_rest(list.p(), accumulation_scope.p(), variable_index);
            }
            let expr_pos = self.peek_position();
            expression = self.parse_assignment_expression_cover_grammar();
            self.classify_arrow_parameter(accumulation_scope.p(), expr_pos, expression);
            if self.expression_scope().can_be_arrow_parameter_declaration() {
                variable_index = self.expression_scope().set_initializers(variable_index, self.peek_position());
            }
            list.add(expression);
            if !self.check(TokenValue::Comma) {
                break;
            }
            if self.expression_scope().can_be_arrow_parameter_declaration()
                && matches!(self.peek(), TokenValue::RightParen)
                && matches!(self.peek_ahead(), TokenValue::Arrow)
            {
                // a trailing comma is allowed at the end of an arrow parameter list
                break;
            }
            // Pass on the 'set_next_function_is_likely_called' flag if we have
            // several function literals separated by comma.
            if matches!(self.peek(), TokenValue::Function) && self.function_state.previous_function_was_likely_called()
            {
                self.function_state.set_next_function_is_likely_called();
            }
        }
        // Return the single element if the list is empty. We need to do this because
        // callers of this function care about the type of the result if there was
        // only a single assignment expression. The preparser would lose this
        // information otherwise.
        if list.length() == 1 {
            return expression;
        }
        self.impl_().expression_list_to_expression(list.p())
    }

    pub unsafe fn parse_arrow_parameters_with_rest(
        &self,
        list: Ptr<ScopedList<Ptr<Expression>>>,
        accumulation_scope: Ptr<AccumulationScope<ParserTypesParser, Parser>>,
        seen_variables: i32,
    ) -> Ptr<Expression> {
        self.consume(TokenValue::Ellipsis);
        let ellipsis = *self.scanner().location();
        let pattern_pos = self.peek_position();
        let pattern = self.parse_binding_pattern();
        if !pattern.is_failure_expression() {
            self.classify_arrow_parameter(accumulation_scope, pattern_pos, pattern);
        }
        self.expression_scope().record_non_simple_parameter();
        if matches!(self.peek(), TokenValue::Assign) {
            self.report_message(MessageTemplate::RestDefaultInitializer);
        } else if matches!(self.peek(), TokenValue::Comma) {
            self.report_message(MessageTemplate::ParamAfterRest);
        }
        if self.has_error() {
            accumulation_scope.validate_declaration::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>();
            return self.impl_().failure_expression();
        }
        let spread = self.factory().new_spread(pattern, ellipsis.beg_pos, pattern_pos).cast::<Expression>();
        self.expression_scope().set_initializers(seen_variables, self.peek_position());
        // 'x, y, ...z' in CoverParenthesizedExpressionAndArrowParameterList only
        // as the formal parameters of'(x, y, ...z) => foo', and is not itself a
        // valid expression.
        if !matches!(self.peek(), TokenValue::RightParen) || !matches!(self.peek_ahead(), TokenValue::Arrow) {
            self.impl_().report_unexpected_token_at(ellipsis, TokenValue::Ellipsis, MessageTemplate::UnexpectedToken);
            return self.impl_().failure_expression();
        }
        (*list).add(spread);
        self.impl_().expression_list_to_expression(list)
    }

    pub unsafe fn parse_array_literal(&self) -> Ptr<Expression> {
        // ArrayLiteral ::
        //   '[' Expression? (',' Expression?)* ']'

        let pos = self.peek_position();
        rt::scoped!(ScopedList<Ptr<Expression>>, values = <ScopedList<Ptr<Expression>>>::new(self.pointer_buffer()));
        let mut first_spread_index: i32 = -1;
        self.consume(TokenValue::LeftBracket);
        rt::scoped!(AccumulationScope<ParserTypesParser, Parser>, accumulation_scope = AccumulationScope::new(self.expression_scope()));
        while !self.check(TokenValue::RightBracket) {
            let elem: Ptr<Expression>;
            if matches!(self.peek(), TokenValue::Comma) {
                elem = self.factory().new_the_hole_literal().cast();
            } else if self.check(TokenValue::Ellipsis) {
                let start_pos = self.position();
                let expr_pos = self.peek_position();
                let argument = self.parse_possible_destructuring_sub_pattern(accumulation_scope.p());
                elem = self.factory().new_spread(argument, start_pos, expr_pos).cast();
                if first_spread_index < 0 {
                    first_spread_index = values.length();
                }
                if argument.is_assignment() {
                    self.expression_scope().record_pattern_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(Ptr::to(&mut ScannerLocation::with_beg_pos(start_pos, self.end_position())), MessageTemplate::InvalidDestructuringTarget);
                }
                if matches!(self.peek(), TokenValue::Comma) {
                    self.expression_scope().record_pattern_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(Ptr::to(&mut ScannerLocation::with_beg_pos(start_pos, self.end_position())), MessageTemplate::ElementAfterRest);
                }
            } else if Token::is_literal(self.peek()) && self.scanner().has_immediate_comma_or_right_bracket() {
                let begin = self.peek_position();
                elem = self.impl_().expression_from_literal(self.next(), begin);
                self.expression_scope().record_pattern_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(Ptr::to(&mut ScannerLocation::with_beg_pos(begin, self.end_position())), MessageTemplate::InvalidDestructuringTarget);
            } else {
                elem = self.parse_possible_destructuring_sub_pattern(accumulation_scope.p());
            }
            values.add(elem);
            if !matches!(self.peek(), TokenValue::RightBracket) {
                self.expect(TokenValue::Comma);
                if elem.is_failure_expression() {
                    return elem;
                }
            }
        }
        self.factory().new_array_literal(values.p(), first_spread_index, pos).base.base.base.p()
    }

    pub unsafe fn parse_property(
        &self,
        prop_info: Ptr<ParsePropertyInfo<Parser, ParserTypesParser, Ptr<AstRawString>>>,
    ) -> Ptr<Expression> {
        // DCHECK_EQ(prop_info->kind, ParsePropertyKind::NotSet);
        // DCHECK_EQ(prop_info->function_flags, ParseFunctionFlag::IsNormal);
        // DCHECK(!prop_info->is_computed_name);
        if self.check(TokenValue::Async) {
            let token = self.peek();
            if (!matches!(token, TokenValue::Mul) && prop_info.parse_property_kind_from_token(token))
                || self.scanner().has_line_terminator_before_next()
            {
                prop_info.m().name = self.impl_().get_identifier();
                self.impl_().push_literal_name(prop_info.name);
                return self.factory().new_string_literal(prop_info.name, self.position()).cast();
            }
            prop_info.m().function_flags =
                ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsAsync);
            prop_info.m().kind = ParsePropertyKind::Method;
        }
        if self.check(TokenValue::Mul) {
            prop_info.function_flags.bitor_assign(ParseFunctionFlag::IsGenerator);
            prop_info.m().kind = ParsePropertyKind::Method;
        }
        if matches!(prop_info.kind, ParsePropertyKind::NotSet)
            && is_in_range_token_value(self.peek(), TokenValue::Get, TokenValue::Set)
        {
            let token = self.next();
            if prop_info.parse_property_kind_from_token(self.peek()) {
                prop_info.m().name = self.impl_().get_identifier();
                self.impl_().push_literal_name(prop_info.name);
                return self.factory().new_string_literal(prop_info.name, self.position()).cast();
            }
            if matches!(token, TokenValue::Get) {
                prop_info.m().kind = ParsePropertyKind::AccessorGetter;
            } else if matches!(token, TokenValue::Set) {
                prop_info.m().kind = ParsePropertyKind::AccessorSetter;
            }
        }
        let pos = self.peek_position();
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
        let on = self.peek();
        let is_array_index: bool;
        match on {
            TokenValue::PrivateName => {
                prop_info.m().is_private = true;
                is_array_index = false;
                self.consume(TokenValue::PrivateName);
                if matches!(prop_info.kind, ParsePropertyKind::NotSet) {
                    prop_info.parse_property_kind_from_token(self.peek());
                }
                prop_info.m().name = self.impl_().get_identifier();
                if matches!(prop_info.position, PropertyPosition::ObjectLiteral) {
                    self.report_unexpected_token(TokenValue::PrivateName);
                    prop_info.m().kind = ParsePropertyKind::NotSet;
                    return self.impl_().failure_expression();
                }
            }
            TokenValue::String => {
                self.consume(TokenValue::String);
                prop_info.m().name = if matches!(self.peek(), TokenValue::Colon) {
                    self.impl_().get_symbol()
                } else {
                    self.impl_().get_identifier()
                };
                is_array_index = Parser::is_array_index(prop_info.name, index.p());
            }
            TokenValue::Smi => {
                self.consume(TokenValue::Smi);
                index = self.scanner().smi_value();
                is_array_index = true;
                // Token::Smi were scanned from their canonical representation.
                prop_info.m().name = self.impl_().get_symbol();
            }
            TokenValue::Number => {
                self.consume(TokenValue::Number);
                prop_info.m().name = self.impl_().get_number_as_symbol();
                is_array_index = Parser::is_array_index(prop_info.name, index.p());
            }
            TokenValue::BigInt => {
                self.consume(TokenValue::BigInt);
                prop_info.m().name = self.impl_().get_bigint_as_symbol();
                is_array_index = Parser::is_array_index(prop_info.name, index.p());
            }
            TokenValue::LeftBracket => {
                prop_info.m().name = Ptr::null();
                prop_info.m().is_computed_name = true;
                self.consume(TokenValue::LeftBracket);
                let _scope = rt::scoped(AcceptINScopeParser::new(self.p(), true));
                prop_info
                    .allow_reindex_scope
                    .emplace_with_arg_2::<Ptr<i32>, Ptr<i32>>(Ptr::to(&mut self.max_drift.p()));
                let expression = self.parse_assignment_expression::<Ptr<Expression>>();
                self.expect(TokenValue::RightBracket);
                if matches!(prop_info.kind, ParsePropertyKind::NotSet) {
                    prop_info.parse_property_kind_from_token(self.peek());
                }
                return expression;
            }
            _ => {
                if on == TokenValue::Ellipsis {
                    if matches!(prop_info.kind, ParsePropertyKind::NotSet) {
                        prop_info.m().name = Ptr::null();
                        self.consume(TokenValue::Ellipsis);
                        let start_pos = self.peek_position();
                        let expression = self.parse_possible_destructuring_sub_pattern(prop_info.accumulation_scope);
                        prop_info.m().kind = ParsePropertyKind::Spread;
                        if !Parser::is_identifier(expression) && !expression.is_property() {
                            if !prop_info.accumulation_scope.is_null() {
                                prop_info.accumulation_scope.validate_expression();
                            }
                            self.expression_scope().record_declaration_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(Ptr::to(&mut ScannerLocation::with_beg_pos(start_pos, self.end_position())), MessageTemplate::InvalidRestBindingPattern);
                            self.expression_scope().record_pattern_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(Ptr::to(&mut ScannerLocation::with_beg_pos(start_pos, self.end_position())), MessageTemplate::InvalidRestAssignmentPattern);
                        }
                        if matches!(self.peek(), TokenValue::Comma) {
                            self.expression_scope().record_pattern_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(self.scanner().location(), MessageTemplate::ElementAfterRest);
                        }
                        return expression;
                    }
                }
                prop_info.m().name = self.parse_property_name();
                is_array_index = false;
            }
        }
        if matches!(prop_info.kind, ParsePropertyKind::NotSet) {
            prop_info.parse_property_kind_from_token(self.peek());
        }
        self.impl_().push_literal_name(prop_info.name);
        (if is_array_index {
            self.factory().new_number_literal(index as f64, pos)
        } else {
            self.factory().new_string_literal(prop_info.name, pos)
        })
        .cast()
    }

    #[inline(always)]
    pub unsafe fn verify_can_have_auto_accessor_or_throw(
        &self,
        prop_info: Ptr<ParsePropertyInfo<Parser, ParserTypesParser, Ptr<AstRawString>>>,
        name_expression: Ptr<Expression>,
        name_token_position: i32,
    ) -> bool {
        match prop_info.kind {
            ParsePropertyKind::Assign
            | ParsePropertyKind::ClassField
            | ParsePropertyKind::ShorthandOrClassField
            | ParsePropertyKind::NotSet => {
                prop_info.m().kind = ParsePropertyKind::AutoAccessorClassField;
                true
            }
            _ => {
                self.impl_().report_unexpected_token_at(
                    ScannerLocation::with_beg_pos(
                        name_token_position,
                        if name_expression.position() < name_token_position {
                            name_token_position
                        } else {
                            name_expression.position()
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
        &self,
        prop_info: Ptr<ParsePropertyInfo<Parser, ParserTypesParser, Ptr<AstRawString>>>,
        name_expression: Ptr<Ptr<Expression>>,
    ) -> bool {
        if matches!(self.peek(), TokenValue::LeftParen) {
            prop_info.m().kind = ParsePropertyKind::Method;
            prop_info.m().name = self.impl_().get_identifier();
            *name_expression.m() = self.factory().new_string_literal(prop_info.name, self.position()).cast();
            return true;
        }
        if matches!(self.peek(), TokenValue::Assign) || Token::is_auto_semicolon(self.peek()) {
            prop_info.m().name = self.impl_().get_identifier();
            *name_expression.m() = self.factory().new_string_literal(prop_info.name, self.position()).cast();
            return true;
        }
        false
    }

    #[inline(always)]
    pub unsafe fn parse_accessor_property_or_auto_accessors(
        &self,
        prop_info: Ptr<ParsePropertyInfo<Parser, ParserTypesParser, Ptr<AstRawString>>>,
        name_expression: Ptr<Ptr<Expression>>,
        name_token_position: Ptr<i32>,
    ) -> bool {
        // accessor [no LineTerminator here] ClassElementName[?Yield, ?Await]
        // Initializer[~In, ?Yield, ?Await]opt ;
        self.consume(TokenValue::Accessor);
        *name_token_position.m() = self.scanner().peek_location().beg_pos;
        // Ordinary fields and methods named "accessor" allow a line terminator.
        if self.parse_current_symbol_as_class_field_or_method(prop_info, name_expression) {
            return true;
        }
        // If there is a line terminator here, it cannot be an auto-accessor.
        if self.scanner().has_line_terminator_before_next() || self.scanner().literal_contains_escapes() {
            prop_info.m().kind = ParsePropertyKind::ClassField;
            prop_info.m().name = self.impl_().get_identifier();
            *name_expression.m() = self.factory().new_string_literal(prop_info.name, self.position()).cast();
            return true;
        }
        *name_expression.m() = self.parse_property(prop_info);
        self.verify_can_have_auto_accessor_or_throw(prop_info, *name_expression, *name_token_position)
    }

    pub unsafe fn parse_class_property_definition(
        &self,
        class_info: Ptr<ClassInfoParser>,
        prop_info: Ptr<ParsePropertyInfo<Parser, ParserTypesParser, Ptr<AstRawString>>>,
        has_extends: bool,
    ) -> Ptr<ClassLiteralProperty> {
        // DCHECK_NOT_NULL(class_info);
        // DCHECK_EQ(prop_info->position, PropertyPosition::ClassLiteral);
        let next_info_id = self.peek_next_info_id();
        let name_token = self.peek();
        let property_beg_pos = self.peek_position();
        let mut name_token_position = property_beg_pos;
        let mut name_expression = Ptr::<Expression>::null();
        if matches!(name_token, TokenValue::Static) {
            self.consume(TokenValue::Static);
            name_token_position = self.scanner().peek_location().beg_pos;
            if !self.parse_current_symbol_as_class_field_or_method(prop_info, name_expression.p()) {
                prop_info.m().is_static = true;
                if V8_FLAGS.js_decorators.to_value() && matches!(self.peek(), TokenValue::Accessor) {
                    if !self.parse_accessor_property_or_auto_accessors(
                        prop_info,
                        name_expression.p(),
                        name_token_position.p(),
                    ) {
                        return Ptr::null();
                    }
                } else {
                    name_expression = self.parse_property(prop_info);
                }
            }
        } else if V8_FLAGS.js_decorators.to_value() && matches!(name_token, TokenValue::Accessor) {
            if !self.parse_accessor_property_or_auto_accessors(prop_info, name_expression.p(), name_token_position.p())
            {
                return Ptr::null();
            }
        } else {
            name_expression = self.parse_property(prop_info);
        }
        match prop_info.kind {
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
                // DCHECK_IMPLIES(prop_info->is_computed_name, !prop_info->is_private);
                if prop_info.is_computed_name {
                    if !self.has_error()
                        && next_info_id != self.peek_next_info_id()
                        && !if prop_info.is_static {
                            class_info.has_static_elements()
                        } else {
                            class_info.has_instance_members()
                        }
                    {
                        // DCHECK(prop_info->allow_reindex_scope.has_value());
                        self.impl_()
                            .reindex_computed_member_name(name_expression, prop_info.allow_reindex_scope.deref_mut());
                    }
                } else {
                    self.check_class_field_name(prop_info.name, prop_info.is_static);
                }
                let value =
                    self.parse_member_initializer(class_info, property_beg_pos, next_info_id, prop_info.is_static);
                self.expect_semicolon();
                let result: Ptr<ClassLiteralProperty> =
                    if matches!(prop_info.kind, ParsePropertyKind::AutoAccessorClassField) {
                        // Declare the auto-accessor synthetic getter and setter here where we
                        // have access to the property position in parsing and preparsing.
                        self.impl_().new_class_literal_property_with_accessor_info(
                            self.scope().as_class_scope_mut(),
                            class_info,
                            prop_info.name,
                            name_expression,
                            value,
                            prop_info.is_static,
                            prop_info.is_computed_name,
                            prop_info.is_private,
                            property_beg_pos,
                        )
                    } else {
                        prop_info.m().kind = ParsePropertyKind::ClassField;
                        self.factory().new_class_literal_property(
                            name_expression,
                            value,
                            ClassLiteralPropertyKind::FIELD,
                            prop_info.is_static,
                            prop_info.is_computed_name,
                            prop_info.is_private,
                        )
                    };
                self.impl_().set_function_name_from_property_name(result.cast(), prop_info.name, Ptr::null());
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

                if !prop_info.is_computed_name {
                    self.check_class_method_name(
                        prop_info.name,
                        ParsePropertyKind::Method,
                        prop_info.function_flags,
                        prop_info.is_static,
                        class_info.has_seen_constructor.p(),
                    );
                }
                let mut kind = self.method_kind_for(prop_info.is_static, prop_info.function_flags);
                if !prop_info.is_static && self.impl_().is_constructor(prop_info.name) {
                    class_info.m().has_seen_constructor = true;
                    kind = if has_extends { FunctionKind::DerivedConstructor } else { FunctionKind::BaseConstructor };
                }
                let value = self
                    .impl_()
                    .parse_function_literal(
                        prop_info.name,
                        *self.scanner().location(),
                        FunctionNameValidity::SkipFunctionNameCheck,
                        kind,
                        name_token_position,
                        FunctionSyntaxKind::AccessorOrMethod,
                        self.language_mode(),
                        Ptr::null(),
                    )
                    .cast::<Expression>();
                let result = self.factory().new_class_literal_property(
                    name_expression,
                    value,
                    ClassLiteralPropertyKind::METHOD,
                    prop_info.is_static,
                    prop_info.is_computed_name,
                    prop_info.is_private,
                );
                self.impl_().set_function_name_from_property_name(result.cast(), prop_info.name, Ptr::null());
                result
            }
            ParsePropertyKind::AccessorGetter | ParsePropertyKind::AccessorSetter => {
                // DCHECK_EQ(prop_info->function_flags, ParseFunctionFlag::IsNormal);
                let is_get = matches!(prop_info.kind, ParsePropertyKind::AccessorGetter);
                if !prop_info.is_computed_name {
                    self.check_class_method_name(
                        prop_info.name,
                        prop_info.kind,
                        ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsNormal),
                        prop_info.is_static,
                        class_info.has_seen_constructor.p(),
                    );
                    // Make sure the name expression is a string since we need a Name for
                    // runtime_define_accessor_property_unchecked and since we can determine
                    // this statically we can skip the extra runtime check.
                    name_expression =
                        self.factory().new_string_literal(prop_info.name, name_expression.position()).cast();
                }
                let mut kind = FunctionKind::NormalFunction;
                if prop_info.is_static {
                    kind = if is_get { FunctionKind::StaticGetterFunction } else { FunctionKind::StaticSetterFunction };
                } else {
                    kind = if is_get { FunctionKind::GetterFunction } else { FunctionKind::SetterFunction };
                }
                let value = self.impl_().parse_function_literal(
                    prop_info.name,
                    *self.scanner().location(),
                    FunctionNameValidity::SkipFunctionNameCheck,
                    kind,
                    name_token_position,
                    FunctionSyntaxKind::AccessorOrMethod,
                    self.language_mode(),
                    Ptr::null(),
                );
                let property_kind: ClassLiteralPropertyKind =
                    if is_get { ClassLiteralPropertyKind::GETTER } else { ClassLiteralPropertyKind::SETTER };
                let result = self.factory().new_class_literal_property(
                    name_expression,
                    value.cast(),
                    property_kind,
                    prop_info.is_static,
                    prop_info.is_computed_name,
                    prop_info.is_private,
                );
                let prefix: Ptr<AstRawString> = if is_get {
                    self.ast_value_factory().get_space_string()
                } else {
                    self.ast_value_factory().set_space_string()
                };
                self.impl_().set_function_name_from_property_name(result.cast(), prop_info.name, prefix);
                result
            }
            ParsePropertyKind::Value | ParsePropertyKind::Shorthand | ParsePropertyKind::Spread => {
                self.impl_().report_unexpected_token_at(
                    ScannerLocation::with_beg_pos(
                        name_token_position,
                        if name_expression.position() < name_token_position {
                            name_token_position
                        } else {
                            name_expression.position()
                        },
                    ),
                    name_token,
                    MessageTemplate::UnexpectedToken,
                );
                Ptr::null()
            }
        }
    }

    pub unsafe fn parse_member_initializer(
        &self,
        class_info: Ptr<ClassInfoParser>,
        beg_pos: i32,
        info_id: i32,
        is_static: bool,
    ) -> Ptr<Expression> {
        let _body_parsing_scope = rt::scoped(<FunctionParsingScope<Parser>>::new(self.impl_()));
        let initializer_scope: Ptr<DeclarationScope> = if is_static {
            class_info.ensure_static_elements_scope(self.p(), beg_pos, info_id)
        } else {
            class_info.ensure_instance_members_scope(self.p(), beg_pos, info_id)
        };
        if self.check(TokenValue::Assign) {
            rt::object!(
                initializer_state = ParserBaseFunctionState::<Parser, Ptr<BreakableStatement>>::construct(
                    self.function_state.p(),
                    self.scope.p(),
                    initializer_scope
                )
            );
            let _scope = rt::scoped(AcceptINScopeParser::new(self.p(), true));
            let result = self.parse_assignment_expression::<Ptr<Expression>>();
            initializer_scope.set_end_position(self.end_position());
            return result;
        }
        initializer_scope.set_end_position(self.end_position());
        self.factory().new_undefined_literal(NO_SOURCE_POSITION).cast()
    }

    pub unsafe fn parse_object_property_definition(
        &self,
        prop_info: Ptr<ParsePropertyInfo<Parser, ParserTypesParser, Ptr<AstRawString>>>,
        has_seen_proto: Ptr<bool>,
    ) -> Ptr<ObjectLiteralProperty> {
        // DCHECK_EQ(prop_info->position, PropertyPosition::ObjectLiteral);
        let name_token = self.peek();
        let next_loc = *self.scanner().peek_location();
        let mut name_expression = self.parse_property(prop_info);
        // DCHECK_IMPLIES(name_token == Token::PrivateName, has_error());
        let name = prop_info.name;
        let function_flags = prop_info.function_flags;
        match prop_info.kind {
            ParsePropertyKind::Spread => {
                // DCHECK_EQ(function_flags, ParseFunctionFlag::IsNormal);
                // DCHECK(!prop_info->is_computed_name);
                // DCHECK_EQ(Token::Ellipsis, name_token);
                prop_info.m().is_computed_name = true;
                prop_info.m().is_rest = true;
                self.factory().new_object_literal_property_object_literal_property_kind(
                    self.factory().new_the_hole_literal().cast(),
                    name_expression,
                    ObjectLiteralPropertyKind::SPREAD,
                    true,
                )
            }
            ParsePropertyKind::Value => {
                // DCHECK_EQ(function_flags, ParseFunctionFlag::IsNormal);
                if !prop_info.is_computed_name
                    && self.scanner().current_literal_equals(Ptr::new(rt::literal(b"__proto__\0")))
                {
                    if *has_seen_proto {
                        self.expression_scope()
                            .record_expression_error(self.scanner().location(), MessageTemplate::DuplicateProto);
                    }
                    *has_seen_proto.m() = true;
                }
                self.consume(TokenValue::Colon);
                let mut value = self.parse_possible_destructuring_sub_pattern(prop_info.accumulation_scope);
                let result =
                    self.factory().new_object_literal_property(name_expression, value, prop_info.is_computed_name);
                self.impl_().set_function_name_from_property_name_object_literal_property(result, name, Ptr::null());
                result
            }
            ParsePropertyKind::Assign | ParsePropertyKind::ShorthandOrClassField | ParsePropertyKind::Shorthand => {
                // PropertyDefinition
                //    IdentifierReference
                //    CoverInitializedName
                //
                // CoverInitializedName
                //    IdentifierReference Initializer?
                // DCHECK_EQ(function_flags, ParseFunctionFlag::IsNormal);
                if !self.classify_property_identifier(name_token, prop_info) {
                    return Ptr::null();
                }
                let lhs = self
                    .impl_()
                    .expression_from_identifier(name, next_loc.beg_pos, InferName::new(true))
                    .cast::<Expression>();
                if !self.is_assignable_identifier(lhs) {
                    self.expression_scope().record_pattern_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(next_loc.p(), MessageTemplate::StrictEvalArguments);
                }
                let value: Ptr<Expression>;
                if matches!(self.peek(), TokenValue::Assign) {
                    self.consume(TokenValue::Assign);
                    {
                        let _scope = rt::scoped(AcceptINScopeParser::new(self.p(), true));
                        let rhs = self.parse_assignment_expression::<Ptr<Expression>>();
                        value = self.factory().new_assignment(TokenValue::Assign, lhs, rhs, NO_SOURCE_POSITION).cast();
                        self.impl_().set_function_name_from_identifier_ref(rhs, lhs);
                    }
                    self.expression_scope().record_expression_error(
                        Ptr::to(&mut ScannerLocation::with_beg_pos(next_loc.beg_pos, self.end_position())),
                        MessageTemplate::InvalidCoverInitializedName,
                    );
                } else {
                    value = lhs;
                }
                let result = self.factory().new_object_literal_property_object_literal_property_kind(
                    name_expression,
                    value,
                    ObjectLiteralPropertyKind::COMPUTED,
                    false,
                );
                self.impl_().set_function_name_from_property_name_object_literal_property(result, name, Ptr::null());
                result
            }
            ParsePropertyKind::Method => {
                // MethodDefinition
                //    property_name '(' StrictFormalParameters ')' '{' FunctionBody '}'
                //    '*' property_name '(' StrictFormalParameters ')' '{' FunctionBody '}'

                self.expression_scope().record_pattern_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(Ptr::to(&mut ScannerLocation::with_beg_pos(next_loc.beg_pos, self.end_position())), MessageTemplate::InvalidDestructuringTarget);
                rt::scoped!(UniquePtrBlockState, block_state = UniquePtrBlockState::new());
                if !self.object_literal_scope.is_null() {
                    // DCHECK_EQ(object_literal_scope->outer_scope(), scope);
                    block_state.reset::<(), (), (), ()>(rt::new_at(
                        rt::operator_new(size_of::<ParserBaseBlockState<Parser>>())
                            .cast::<ParserBaseBlockState<Parser>>(),
                        ParserBaseBlockState::<Parser>::new(self.scope.p(), self.object_literal_scope),
                    ));
                }
                let is_static = false;
                let kind = self.method_kind_for(is_static, function_flags);
                let mut value = self
                    .impl_()
                    .parse_function_literal(
                        name,
                        *self.scanner().location(),
                        FunctionNameValidity::SkipFunctionNameCheck,
                        kind,
                        next_loc.beg_pos,
                        FunctionSyntaxKind::AccessorOrMethod,
                        self.language_mode(),
                        Ptr::null(),
                    )
                    .cast::<Expression>();
                let result = self.factory().new_object_literal_property_object_literal_property_kind(
                    name_expression,
                    value,
                    ObjectLiteralPropertyKind::COMPUTED,
                    prop_info.is_computed_name,
                );
                self.impl_().set_function_name_from_property_name_object_literal_property(result, name, Ptr::null());
                result
            }
            ParsePropertyKind::AccessorGetter | ParsePropertyKind::AccessorSetter => {
                // DCHECK_EQ(function_flags, ParseFunctionFlag::IsNormal);
                let is_get = matches!(prop_info.kind, ParsePropertyKind::AccessorGetter);
                self.expression_scope().record_pattern_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(Ptr::to(&mut ScannerLocation::with_beg_pos(next_loc.beg_pos, self.end_position())), MessageTemplate::InvalidDestructuringTarget);
                if !prop_info.is_computed_name {
                    // Make sure the name expression is a string since we need a Name for
                    // runtime_define_accessor_property_unchecked and since we can determine
                    // this statically we can skip the extra runtime check.
                    name_expression = self.factory().new_string_literal(name, name_expression.position()).cast();
                }
                rt::scoped!(UniquePtrBlockState, block_state = UniquePtrBlockState::new());
                if !self.object_literal_scope.is_null() {
                    // DCHECK_EQ(object_literal_scope->outer_scope(), scope);
                    block_state.reset::<(), (), (), ()>(rt::new_at(
                        rt::operator_new(size_of::<ParserBaseBlockState<Parser>>())
                            .cast::<ParserBaseBlockState<Parser>>(),
                        ParserBaseBlockState::<Parser>::new(self.scope.p(), self.object_literal_scope),
                    ));
                }
                let kind: FunctionKind =
                    if is_get { FunctionKind::GetterFunction } else { FunctionKind::SetterFunction };
                let mut value = self.impl_().parse_function_literal(
                    name,
                    *self.scanner().location(),
                    FunctionNameValidity::SkipFunctionNameCheck,
                    kind,
                    next_loc.beg_pos,
                    FunctionSyntaxKind::AccessorOrMethod,
                    self.language_mode(),
                    Ptr::null(),
                );
                let result = self.factory().new_object_literal_property_object_literal_property_kind(
                    name_expression,
                    value.cast(),
                    if is_get { ObjectLiteralPropertyKind::GETTER } else { ObjectLiteralPropertyKind::SETTER },
                    prop_info.is_computed_name,
                );
                let prefix: Ptr<AstRawString> = if is_get {
                    self.ast_value_factory().get_space_string()
                } else {
                    self.ast_value_factory().set_space_string()
                };
                self.impl_().set_function_name_from_property_name_object_literal_property(result, name, prefix);
                result
            }
            ParsePropertyKind::AutoAccessorClassField | ParsePropertyKind::ClassField | ParsePropertyKind::NotSet => {
                self.report_unexpected_token(self.next());
                Ptr::null()
            }
        }
    }

    pub unsafe fn parse_object_literal(&self) -> Ptr<Expression> {
        // ObjectLiteral ::
        // '{' (PropertyDefinition (',' PropertyDefinition)* ','? )? '}'

        let pos = self.peek_position();
        rt::scoped!(
            ScopedList<Ptr<ObjectLiteralProperty>>,
            properties = <ScopedList<Ptr<ObjectLiteralProperty>>>::new(self.pointer_buffer())
        );
        let mut number_of_boilerplate_properties: i32 = 0;
        let mut has_computed_names = false;
        let mut has_rest_property = false;
        let mut has_seen_proto = false;
        self.consume(TokenValue::LeftBrace);
        rt::scoped!(AccumulationScope<ParserTypesParser, Parser>, accumulation_scope = AccumulationScope::new(self.expression_scope()));
        // If methods appear inside the object literal, we'll enter this scope.
        let mut block_scope = self.new_block_scope_for_object_literal();
        block_scope.set_start_position(pos);
        let _object_literal_scope_state =
            rt::scoped(ParserBaseBlockState::<Parser>::new(self.object_literal_scope.p(), block_scope));
        while !self.check(TokenValue::RightBrace) {
            let _fni_state = rt::scoped(FuncNameInferrerState::new(self.fni.p()));
            rt::scoped!(ParsePropertyInfo<Parser, ParserTypesParser, Ptr<AstRawString>>, prop_info = ParsePropertyInfo::<Parser, ParserTypesParser, Ptr<AstRawString>>::new(self.p(), accumulation_scope.p()));
            prop_info.position = PropertyPosition::ObjectLiteral;
            let property = self.parse_object_property_definition(prop_info.p(), has_seen_proto.p());
            if Parser::is_null(property) {
                return self.impl_().failure_expression();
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
            properties.add(property);
            if !matches!(self.peek(), TokenValue::RightBrace) {
                self.expect(TokenValue::Comma);
            }
            self.fni.infer();
        }
        let mut home_object: Ptr<Variable> = Ptr::null();
        if block_scope.needs_home_object() {
            home_object = block_scope.declare_home_object_variable(self.ast_value_factory());
            block_scope.set_end_position(self.end_position());
        } else {
            block_scope = block_scope.finalize_block_scope();
            // DCHECK_NULL(block_scope);
        }
        // In pattern rewriter, we rewrite rest property to call out to a
        // runtime function passing all the other properties as arguments to
        // this runtime function. Here, we make sure that the number of
        // properties is less than number of arguments allowed for a runtime
        // call.
        if has_rest_property && properties.length() > Code::MAX_ARGUMENTS {
            self.expression_scope().record_pattern_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(Ptr::to(&mut ScannerLocation::with_beg_pos(pos, self.position())), MessageTemplate::TooManyArguments);
        }
        self.impl_()
            .initialize_object_literal(self.factory().new_object_literal(
                properties.p(),
                number_of_boilerplate_properties as u32,
                pos,
                has_rest_property,
                home_object,
            ))
            .base
            .base
            .base
            .p()
    }

    pub unsafe fn parse_arguments(
        &self,
        args: Ptr<ScopedList<Ptr<Expression>>>,
        has_spread: Ptr<bool>,
        maybe_arrow: ParsingArrowHeadFlag,
    ) {
        // Arguments ::
        //   '(' (AssignmentExpression)*[','] ')'

        *has_spread.m() = false;
        self.consume(TokenValue::LeftParen);
        rt::scoped!(AccumulationScope<ParserTypesParser, Parser>, accumulation_scope = AccumulationScope::new(self.expression_scope()));
        let mut variable_index: i32 = 0;
        while !matches!(self.peek(), TokenValue::RightParen) {
            let start_pos = self.peek_position();
            let is_spread = self.check(TokenValue::Ellipsis);
            let expr_pos = self.peek_position();
            let _scope = rt::scoped(AcceptINScopeParser::new(self.p(), true));
            let mut argument = self.parse_assignment_expression_cover_grammar();
            if matches!(maybe_arrow, ParsingArrowHeadFlag::MaybeArrowHead) {
                self.classify_arrow_parameter(accumulation_scope.p(), expr_pos, argument);
                if is_spread {
                    self.expression_scope().record_non_simple_parameter();
                    if argument.is_assignment() {
                        self.expression_scope().record_declaration_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(self.scanner().location(), MessageTemplate::RestDefaultInitializer);
                    }
                    if matches!(self.peek(), TokenValue::Comma) {
                        self.expression_scope().record_declaration_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(self.scanner().peek_location(), MessageTemplate::ParamAfterRest);
                    }
                }
                variable_index = self.expression_scope().set_initializers(variable_index, self.peek_position());
            } else {
                accumulation_scope.validate_expression();
            }
            if is_spread {
                *has_spread.m() = true;
                argument = self.factory().new_spread(argument, start_pos, expr_pos).cast();
            }
            (*args).add(argument);
            if !self.check(TokenValue::Comma) {
                break;
            }
        }
        // receiver
        if args.length().wrapping_add(1) > Code::MAX_ARGUMENTS {
            self.report_message(MessageTemplate::TooManyArguments);
            return;
        }
        let location = *self.scanner.location();
        if !self.check(TokenValue::RightParen) {
            self.impl_().report_message_at_parser(location, MessageTemplate::UnterminatedArgList);
        }
    }

    pub unsafe fn parse_conditional_chain_assignment_expression_cover_grammar(
        &self,
        else_found: Ptr<bool>,
    ) -> Ptr<Expression> {
        // AssignmentExpression ::
        //   ArrowFunction
        //   YieldExpression
        //   LeftHandSideExpression AssignmentOperator AssignmentExpression
        let lhs_beg_pos = self.peek_position();
        if matches!(self.peek(), TokenValue::Yield) && self.is_generator() {
            *else_found.m() = true;
            return self.parse_yield_expression();
        }
        let _fni_state = rt::scoped(FuncNameInferrerState::new(self.fni.p()));
        // DCHECK_IMPLIES(!has_error(), next_arrow_function_info.HasInitialState());
        let lhs_variable_index = self.expression_scope().variable_list_length();
        let expression = self.parse_logical_expression::<Ptr<Expression>>();
        let op = self.peek();
        if !Token::is_arrow_or_assignment_op(op) {
            *else_found.m() = !matches!(op, TokenValue::Conditional);
            return expression;
        }
        *else_found.m() = true;
        self.parse_assignment_expression_cover_grammar_continuation(lhs_beg_pos, lhs_variable_index, expression)
    }

    /// Precedence = 2
    pub unsafe fn parse_assignment_expression_cover_grammar(&self) -> Ptr<Expression> {
        // AssignmentExpression ::
        //   ConditionalExpression
        //   ArrowFunction
        //   YieldExpression
        //   LeftHandSideExpression AssignmentOperator AssignmentExpression
        let lhs_beg_pos = self.peek_position();
        if matches!(self.peek(), TokenValue::Yield) && self.is_generator() {
            return self.parse_yield_expression();
        }
        let _fni_state = rt::scoped(FuncNameInferrerState::new(self.fni.p()));
        // DCHECK_IMPLIES(!has_error(), next_arrow_function_info.HasInitialState());
        let lhs_variable_index = self.expression_scope().variable_list_length();
        let expression = self.parse_conditional_expression::<Ptr<Expression>>();
        let op = self.peek();
        if !Token::is_arrow_or_assignment_op(op) {
            return expression;
        }
        self.parse_assignment_expression_cover_grammar_continuation(lhs_beg_pos, lhs_variable_index, expression)
    }

    /// Precedence = 2
    pub unsafe fn parse_assignment_expression_cover_grammar_continuation(
        &self,
        lhs_beg_pos: i32,
        lhs_variable_index: i32,
        mut expression: Ptr<Expression>,
    ) -> Ptr<Expression> {
        // AssignmentExpression ::
        //   ConditionalExpression
        //   ArrowFunction
        //   YieldExpression
        //   LeftHandSideExpression AssignmentOperator AssignmentExpression
        let op = self.peek();
        // Arrow functions.
        if matches!(op, TokenValue::Arrow) {
            let loc = ScannerLocation::with_beg_pos(lhs_beg_pos, self.end_position());
            if !Parser::is_identifier(expression) && !expression.is_parenthesized() {
                self.impl_().report_message_at_parser(
                    ScannerLocation::with_beg_pos(
                        if expression.position() == NO_SOURCE_POSITION { lhs_beg_pos } else { expression.position() },
                        self.position(),
                    ),
                    MessageTemplate::MalformedArrowFunParamList,
                );
                return self.impl_().failure_expression();
            }
            let scope = self.next_arrow_function_info.scope;
            let function_literal_id = self.next_arrow_function_info.function_literal_id;
            scope.set_start_position(lhs_beg_pos);
            rt::local!(parameters = ParserFormalParameters::construct(scope));
            parameters.set_strict_parameter_error(
                self.next_arrow_function_info.strict_parameter_error_location.p(),
                self.next_arrow_function_info.strict_parameter_error_message,
            );
            parameters.m().is_simple = scope.has_simple_parameters();
            let could_be_immediately_invoked = self.next_arrow_function_info.could_be_immediately_invoked;
            self.next_arrow_function_info.reset();
            self.impl_().declare_arrow_function_formal_parameters(parameters, expression, loc.p());
            // function_literal_id was reserved for the arrow function, but not actaully
            // allocated. This comparison allocates a function literal id for the arrow
            // function, and checks whether it's still the function id we wanted. If
            // not, we'll reindex the arrow function formal parameters to shift them all
            // 1 down to make space for the arrow function.
            if function_literal_id != self.get_next_info_id() {
                rt::scoped!(AllowReindexScope, dummy_scope = AllowReindexScope::new(Ptr::null()));
                self.impl_().reindex_arrow_function_formal_parameters(parameters, dummy_scope.p());
            }
            expression = self.impl_().parse_arrow_function_literal(
                parameters,
                function_literal_id,
                could_be_immediately_invoked,
            );
            return expression;
        }
        if self.impl_().is_assignable_identifier(expression) {
            if expression.is_parenthesized() {
                self.expression_scope().record_declaration_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(Ptr::to(&mut ScannerLocation::with_beg_pos(lhs_beg_pos, self.end_position())), MessageTemplate::InvalidDestructuringTarget);
            }
            self.expression_scope().mark_identifier_as_assigned();
        } else if expression.is_property() {
            self.expression_scope().record_declaration_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(Ptr::to(&mut ScannerLocation::with_beg_pos(lhs_beg_pos, self.end_position())), MessageTemplate::InvalidPropertyBindingPattern);
            self.expression_scope().validate_as_expression();
            self.expression_scope().discard_variables_since::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(lhs_variable_index);
        } else if expression.is_pattern() && matches!(op, TokenValue::Assign) {
            // Destructuring assignmment.
            if expression.is_parenthesized() {
                let loc = ScannerLocation::with_beg_pos(lhs_beg_pos, self.end_position());
                if self.expression_scope().is_certainly_declaration() {
                    self.impl_().report_message_at_parser(loc, MessageTemplate::InvalidDestructuringTarget);
                } else {
                    // Syntax Error if LHS is neither object literal nor an array literal
                    // (Parenthesized literals are
                    // CoverParenthesizedExpressionAndArrowParameterList).
                    // https://tc39.es/ecma262/#sec-assignment-operators-static-semantics-early-errors
                    self.impl_().report_message_at_parser(loc, MessageTemplate::InvalidLhsInAssignment);
                }
            }
            self.expression_scope().validate_as_pattern(
                expression,
                lhs_beg_pos,
                self.end_position(),
                lhs_variable_index,
            );
        } else {
            // DCHECK(!is_valid_reference_expression(expression));
            self.expression_scope().validate_as_expression();
            // For web compatibility reasons, throw early errors only for logical
            // assignment, not for regular assignment.
            let early_error = Token::is_logical_assignment_op(op);
            expression = self.rewrite_invalid_reference_expression(
                expression,
                lhs_beg_pos,
                self.end_position(),
                MessageTemplate::InvalidLhsInAssignment,
                early_error,
            );
        }
        self.consume(op);
        let op_position = self.position();
        let right = self.parse_assignment_expression::<Ptr<Expression>>();
        // Anonymous function name inference applies to =, ||=, &&=, and ??=.
        if matches!(op, TokenValue::Assign) || Token::is_logical_assignment_op(op) {
            // Check if the right hand side is a call to avoid inferring a
            // name if we're dealing with "a = function(){...}();"-like
            // expression.
            if right.is_call() || right.is_call_new() {
                self.fni.remove_last_function();
            } else {
                self.fni.infer();
            }
            self.impl_().set_function_name_from_identifier_ref(right, expression);
        } else {
            self.fni.remove_last_function();
        }
        if matches!(op, TokenValue::Assign) {
            // We try to estimate the set of properties set by constructors. We define a
            // new property whenever there is an assignment to a property of 'this'. We
            // should probably only add properties if we haven't seen them before.
            // Otherwise we'll probably overestimate the number of properties.
            if Parser::is_this_property(expression) {
                self.function_state.add_property();
            }
        } else {
            if Token::is_logical_assignment_op(op) {
                self.impl_().count_usage(UseCounterFeature::LogicalAssignment);
            }
            // Only initializers (i.e. no compound assignments) are allowed in patterns.
            self.expression_scope().record_pattern_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(Ptr::to(&mut ScannerLocation::with_beg_pos(lhs_beg_pos, self.end_position())), MessageTemplate::InvalidDestructuringTarget);
        }
        self.factory().new_assignment(op, expression, right, op_position).cast()
    }

    #[inline(never)]
    pub unsafe fn parse_yield_expression(&self) -> Ptr<Expression> {
        // YieldExpression ::
        //   'yield' ([no line terminator] '*'? AssignmentExpression)?
        let pos = self.peek_position();
        self.expression_scope().record_parameter_initializer_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(self.scanner().peek_location(), MessageTemplate::YieldInParameter);
        self.consume(TokenValue::Yield);
        if self.scanner().literal_contains_escapes() {
            self.impl_().report_unexpected_token(TokenValue::EscapedKeyword);
        }
        self.check_stack_overflow();
        // The following initialization is necessary.
        let mut expression: Ptr<Expression> = Ptr::null();
        let mut delegating = false; // yield*
        if !self.scanner().has_line_terminator_before_next() {
            if self.check(TokenValue::Mul) {
                delegating = true;
            }
            let on = self.peek();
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
                expression = self.parse_assignment_expression::<Ptr<Expression>>();
            }
        }
        if delegating {
            let yieldstar = self.factory().new_yield_star(expression, pos).base.base.p();
            self.impl_().record_suspend_source_range(yieldstar, self.position_after_semicolon());
            self.function_state.add_suspend();
            if is_async_generator_function(self.function_state.kind()) {
                // return, iterator_close and delegated_iterator_output suspend ids.
                self.function_state.add_suspend();
                self.function_state.add_suspend();
                self.function_state.add_suspend();
            }
            return yieldstar;
        }
        // Hackily disambiguate o from o.next and o [Symbol.iterator]().
        // TODO(verwaest): Come up with a better solution.
        let yield_ = self.factory().new_yield(expression, pos, OnAbruptResume::OnExceptionThrow).cast::<Expression>();
        self.impl_().record_suspend_source_range(yield_, self.position_after_semicolon());
        self.function_state.add_suspend();
        yield_
    }

    #[inline(never)]
    pub unsafe fn parse_coalesce_expression(&self, mut expression: Ptr<Expression>) -> Ptr<Expression> {
        // CoalesceExpression ::
        //   CoalesceExpressionHead ?? BitwiseORExpression
        //
        //   CoalesceExpressionHead ::
        //     CoalesceExpression
        //     BitwiseORExpression

        // We create a binary operation for the first nullish, otherwise collapse
        // into an nary expresion.
        let mut first_nullish = true;
        while matches!(self.peek(), TokenValue::Nullish) {
            let mut right_range = SourceRange::new();
            let pos: i32;
            let y: Ptr<Expression>;
            {
                let _right_range_scope = rt::scoped(SourceRangeScope::new(self.scanner(), right_range.p()));
                self.consume(TokenValue::Nullish);
                pos = self.peek_position();
                // Parse BitwiseOR or higher.
                y = self.parse_binary_expression(6);
            }
            if first_nullish {
                self.impl_().count_usage(UseCounterFeature::NullishCoalescing);
                expression = self.factory().new_binary_operation(TokenValue::Nullish, expression, y, pos).cast();
                self.impl_().record_binary_operation_source_range(expression, right_range.p());
                first_nullish = false;
            } else {
                self.impl_().collapse_nary_expression(expression.p(), y, TokenValue::Nullish, pos, right_range.p());
            }
        }
        expression
    }

    #[inline(never)]
    pub unsafe fn parse_conditional_chain_expression(
        &self,
        mut condition: Ptr<Expression>,
        mut condition_pos: i32,
    ) -> Ptr<Expression> {
        // ConditionalChainExpression ::
        // ConditionalExpression_1 ? AssignmentExpression_1 :
        // ConditionalExpression_2 ? AssignmentExpression_2 :
        // ConditionalExpression_3 ? AssignmentExpression_3 :
        // ...
        // ConditionalExpression_n ? AssignmentExpression_n

        let mut expr: Ptr<Expression> = Ptr::null();
        let mut else_expression: Ptr<Expression> = Ptr::null();
        let mut else_found = false;
        let else_ranges_beg_pos = IntVector::new(self.impl_().zone());
        loop {
            let mut then_range = SourceRange::new();
            let then_expression: Ptr<Expression> = {
                let _range_scope = rt::scoped(SourceRangeScope::new(self.scanner(), then_range.p()));
                self.consume(TokenValue::Conditional);
                // In parsing the first assignment expression in conditional
                // expressions we always accept the 'in' keyword; see ECMA-262,
                // section 11.12, page 58.
                let _scope = rt::scoped(AcceptINScopeParser::new(self.p(), true));
                self.parse_assignment_expression::<Ptr<Expression>>()
            };
            else_ranges_beg_pos.emplace_back(self.scanner().peek_location().beg_pos.p());
            let condition_or_else_pos = self.peek_position();
            let mut condition_or_else_range = SourceRange::new();
            let condition_or_else_expression: Ptr<Expression> = {
                let _condition_or_else_range_scope =
                    rt::scoped(SourceRangeScope::new(self.scanner(), condition_or_else_range.p()));
                self.expect(TokenValue::Colon);
                self.parse_conditional_chain_assignment_expression::<Ptr<Expression>>(else_found.p())
            };
            if else_found {
                else_expression = condition_or_else_expression;
                if Parser::is_null(expr) {
                    // When we have a single conditional expression, we don't create a
                    // conditional chain expression. Instead, we just return a conditional
                    // expression.
                    let else_range = condition_or_else_range;
                    expr = self
                        .factory()
                        .new_conditional(condition, then_expression, else_expression, condition_pos)
                        .cast();
                    self.impl_().record_conditional_source_range(expr, then_range.p(), else_range.p());
                    return expr;
                }
            }
            if Parser::is_null(expr) {
                // For the first conditional expression, we create a conditional chain.
                expr = self.factory().new_conditional_chain(1, condition_pos).cast();
            }
            self.impl_().collapse_conditional_chain(
                expr.p(),
                condition,
                then_expression,
                else_expression,
                condition_pos,
                then_range.p(),
            );
            if !else_found {
                condition = condition_or_else_expression;
                condition_pos = condition_or_else_pos;
            }
            if else_found {
                break;
            }
        }
        let end_pos = self.scanner().location().end_pos;
        for else_range_beg_pos in rt::each(else_ranges_beg_pos.begin_mut(), else_ranges_beg_pos.end_mut()) {
            self.impl_().append_conditional_chain_else(
                expr.p(),
                Ptr::to(&mut SourceRange::with_start(*else_range_beg_pos, end_pos)),
            );
        }
        expr
    }

    /// Precedence >= 4
    pub unsafe fn parse_binary_continuation(
        &self,
        mut x: Ptr<Expression>,
        prec: i32,
        mut prec1: i32,
    ) -> Ptr<Expression> {
        loop {
            // prec1 >= 4
            while Token::precedence(self.peek(), self.accept_in) == prec1 {
                let mut right_range = SourceRange::new();
                let pos = self.peek_position();
                let mut op = TokenValue::TemplateSpan;
                let y: Ptr<Expression> = {
                    let _right_range_scope = rt::scoped(SourceRangeScope::new(self.scanner(), right_range.p()));
                    op = self.next();
                    let is_right_associative = matches!(op, TokenValue::Exp);
                    let next_prec: i32 = if is_right_associative { prec1 } else { prec1.wrapping_add(1) };
                    self.parse_binary_expression(next_prec)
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
                    x = self.factory().new_compare_operation(cmp, x, y, pos).cast();
                    if cmp != op {
                        // The comparison was negated - add a Not.
                        x = self.factory().new_unary_operation(TokenValue::Not, x, pos).cast();
                    }
                } else if !self.impl_().shortcut_literal_binary_expression(x.p(), y, op, pos)
                    && !self.impl_().collapse_nary_expression(x.p(), y, op, pos, right_range.p())
                {
                    // We have a "normal" binary operation.
                    x = self.factory().new_binary_operation(op, x, y, pos).cast();
                    if matches!(op, TokenValue::Or | TokenValue::And) {
                        self.impl_().record_binary_operation_source_range(x, right_range.p());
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
    pub unsafe fn parse_binary_expression(&self, prec: i32) -> Ptr<Expression> {
        // DCHECK_GE(prec, 4);
        // "#foo in ShiftExpression" needs to be parsed separately, since private
        // identifiers are not valid PrimaryExpressions.
        if matches!(self.peek(), TokenValue::PrivateName) {
            let x = self.parse_property_or_private_property_name(false);
            let prec1 = Token::precedence(self.peek(), self.accept_in);
            if !matches!(self.peek(), TokenValue::In) || prec1 < prec {
                self.report_unexpected_token(TokenValue::PrivateName);
                return self.impl_().failure_expression();
            }
            return self.parse_binary_continuation(x, prec, prec1);
        }
        let x = self.parse_unary_expression::<Ptr<Expression>>();
        let prec1 = Token::precedence(self.peek(), self.accept_in);
        if prec1 >= prec {
            return self.parse_binary_continuation(x, prec, prec1);
        }
        x
    }

    #[inline(never)]
    pub unsafe fn parse_unary_or_prefix_expression(&self) -> Ptr<Expression> {
        let op = self.next();
        let pos = self.position();
        // Assume "! function ..." indicates the function is likely to be called.
        if matches!(op, TokenValue::Not) && matches!(self.peek(), TokenValue::Function) {
            self.function_state.set_next_function_is_likely_called();
        }
        self.check_stack_overflow();
        let expression_position = self.peek_position();
        let mut expression = self.parse_unary_expression::<Ptr<Expression>>();
        if Token::is_unary_op(op) {
            if matches!(op, TokenValue::Delete) {
                if Parser::is_identifier(expression) && is_strict(self.language_mode()) {
                    // "delete identifier" is a syntax error in strict mode.
                    self.report_message(MessageTemplate::StrictDelete);
                    return self.impl_().failure_expression();
                }
                if Parser::is_private_reference(expression) {
                    self.report_message(MessageTemplate::DeletePrivateField);
                    return self.impl_().failure_expression();
                }
            }
            if matches!(self.peek(), TokenValue::Exp) {
                self.impl_().report_message_at_parser(
                    ScannerLocation::with_beg_pos(pos, self.peek_end_position()),
                    MessageTemplate::UnexpectedTokenUnaryExponentiation,
                );
                return self.impl_().failure_expression();
            }
            // Allow the parser's implementation to rewrite the expression.
            return self.impl_().build_unary_expression(expression, op, pos);
        }
        // DCHECK(Token::is_count_op(op));
        if self.is_valid_reference_expression(expression) {
            if Parser::is_identifier(expression) {
                self.expression_scope().mark_identifier_as_assigned();
            }
        } else {
            self.expression_scope().validate_as_expression();
            let early_error = false;
            expression = self.rewrite_invalid_reference_expression(
                expression,
                expression_position,
                self.end_position(),
                MessageTemplate::InvalidLhsInPrefixOp,
                early_error,
            );
        }
        // prefix
        self.factory().new_count_operation(op, true, expression, self.position()).cast()
    }

    #[inline(never)]
    pub unsafe fn parse_await_expression(&self) -> Ptr<Expression> {
        if is_module(self.function_state.kind()) {
            self.impl_().count_usage(UseCounterFeature::TopLevelAwait);
        }
        self.expression_scope().record_parameter_initializer_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(self.scanner().peek_location(), MessageTemplate::AwaitExpressionFormalParameter);
        let await_pos = self.peek_position();
        self.consume(TokenValue::Await);
        if self.scanner().literal_contains_escapes() {
            self.impl_().report_unexpected_token(TokenValue::EscapedKeyword);
        }
        self.check_stack_overflow();
        let value = self.parse_unary_expression::<Ptr<Expression>>();
        // 'await' is a unary operator according to the spec, even though it's treated
        // specially in the parser.
        if matches!(self.peek(), TokenValue::Exp) {
            self.impl_().report_message_at_parser(
                ScannerLocation::with_beg_pos(await_pos, self.peek_end_position()),
                MessageTemplate::UnexpectedTokenUnaryExponentiation,
            );
            return self.impl_().failure_expression();
        }
        let expr = self.factory().new_await(value, await_pos).base.base.p();
        self.function_state.add_suspend();
        self.impl_().record_suspend_source_range(expr, self.position_after_semicolon());
        expr
    }

    #[inline(never)]
    pub unsafe fn parse_postfix_continuation(
        &self,
        mut expression: Ptr<Expression>,
        lhs_beg_pos: i32,
    ) -> Ptr<Expression> {
        if !self.is_valid_reference_expression(expression) {
            self.expression_scope().validate_as_expression();
            let early_error = false;
            expression = self.rewrite_invalid_reference_expression(
                expression,
                lhs_beg_pos,
                self.end_position(),
                MessageTemplate::InvalidLhsInPostfixOp,
                early_error,
            );
        }
        if Parser::is_identifier(expression) {
            self.expression_scope().mark_identifier_as_assigned();
        }
        let next = self.next();
        // postfix
        self.factory().new_count_operation(next, false, expression, self.position()).cast()
    }

    pub unsafe fn parse_left_hand_side_continuation(&self, mut result: Ptr<Expression>) -> Ptr<Expression> {
        // DCHECK(Token::is_property_or_call(peek()));
        if matches!(self.peek(), TokenValue::LeftParen)
            && Parser::is_identifier(result)
            && matches!(self.scanner().current_token(), TokenValue::Async)
            && !self.scanner().has_line_terminator_before_next()
        {
            // DCHECK(impl()->is_async(impl()->as_identifier(result)));
            let mut pos = self.position();
            let is_first_in_parentheses = self.position_after_last_primary_expression_open_parenthesis == pos;
            rt::scoped!(ScopedList<Ptr<Expression>>, args = <ScopedList<Ptr<Expression>>>::new(self.pointer_buffer()));
            let mut has_spread = false;
            {
                rt::object!(
                    maybe_arrow = ArrowHeadParsingScope::<ParserTypesParser, Parser>::construct(
                        self.impl_(),
                        FunctionKind::AsyncArrowFunction,
                        self.peek_next_info_id()
                    )
                );
                rt::scoped!(ScopeSnapshot, scope_snapshot = ScopeSnapshot::new(self.scope()));
                self.parse_arguments(args.p(), has_spread.p(), ParsingArrowHeadFlag::MaybeArrowHead);
                if matches!(self.peek(), TokenValue::Arrow) {
                    self.fni.remove_async_keyword_from_end();
                    self.m().next_arrow_function_info.scope = maybe_arrow.validate_and_create_scope();
                    self.m().next_arrow_function_info.function_literal_id = maybe_arrow.function_literal_id();
                    self.m().next_arrow_function_info.could_be_immediately_invoked = is_first_in_parentheses;
                    scope_snapshot.reparent(self.next_arrow_function_info.scope);
                } else {
                    result = self.factory().new_call(result, args.p(), pos, has_spread, 0, false).base.base.p();
                    maybe_arrow.validate_expression();
                    self.fni.remove_last_function();
                }
            }
            if matches!(self.peek(), TokenValue::Arrow) {
                self.expression_scope().remove_async_keyword::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>();
                // async () => ...
                if args.length() == 0 {
                    return self.factory().new_empty_parentheses(pos).cast();
                }
                // async ( Arguments ) => ...
                result = self.impl_().expression_list_to_expression(args.p());
                result.mark_parenthesized();
                return result;
            }
            if !Token::is_property_or_call(self.peek()) {
                return result;
            }
        }
        let mut optional_chaining = false;
        let mut is_optional = false;
        let mut optional_link_begin: i32 = 0;
        loop {
            'next: {
                match self.peek() {
                    TokenValue::QuestionPeriod => {
                        if is_optional {
                            self.report_unexpected_token(self.peek());
                            return self.impl_().failure_expression();
                        }
                        // Include the ?. in the source range position.
                        optional_link_begin = self.scanner().peek_location().beg_pos;
                        self.consume(TokenValue::QuestionPeriod);
                        is_optional = true;
                        optional_chaining = true;
                        if Token::is_property_or_call(self.peek()) {
                            break 'next;
                        }
                        let mut pos = self.position();
                        let key = self.parse_property_or_private_property_name(true);
                        result = self.factory().new_property(result, key, pos, is_optional).cast();
                    }
                    // Property
                    TokenValue::LeftBracket => {
                        self.consume(TokenValue::LeftBracket);
                        let mut pos = self.position();
                        let index = self.parse_expression::<Ptr<Expression>>();
                        result = self.factory().new_property(result, index, pos, is_optional).cast();
                        self.expect(TokenValue::RightBracket);
                    }
                    // Property
                    TokenValue::Period => {
                        if is_optional {
                            self.report_unexpected_token(self.next());
                            return self.impl_().failure_expression();
                        }
                        self.consume(TokenValue::Period);
                        let mut pos = self.position();
                        let key = self.parse_property_or_private_property_name(true);
                        result = self.factory().new_property(result, key, pos, is_optional).cast();
                    }
                    // Call
                    TokenValue::LeftParen => {
                        let pos: i32;
                        if Token::is_callable(self.scanner().current_token()) {
                            // For call of an identifier we want to report position of
                            // the identifier as position of the call in the stack trace.
                            pos = self.position();
                        } else {
                            // For other kinds of calls we record position of the parenthesis as
                            // position of the call. Note that this is extremely important for
                            // expressions of the form function(){...}() for which call position
                            // should not point to the closing brace otherwise it will intersect
                            // with positions recorded for function literal and confuse debugger.
                            pos = self.peek_position();
                            // Also the trailing parenthesis are a hint that the function will
                            // be called immediately. If we happen to have parsed a preceding
                            // function literal eagerly, we can also compile it eagerly.
                            if result.is_function_literal() {
                                result.as_function_literal_mut().set_should_eager_compile();
                            }
                        }
                        let mut has_spread = false;
                        rt::scoped!(
                            ScopedList<Ptr<Expression>>,
                            args = <ScopedList<Ptr<Expression>>>::new(self.pointer_buffer())
                        );
                        self.parse_arguments(args.p(), has_spread.p(), ParsingArrowHeadFlag::CertainlyNotArrowHead);
                        // Keep track of eval() calls since they disable all local variable
                        // optimizations.
                        // The calls that need special treatment are the
                        // direct eval calls. These calls are all of the form eval(...), with
                        // no explicit receiver.
                        // These calls are marked as potentially direct eval calls. Whether
                        // they are actually direct calls to eval is determined at run time.
                        let mut eval_scope_info_index: i32 = 0;
                        if self.check_possible_eval_call(result, is_optional, self.scope()) {
                            eval_scope_info_index = self.get_next_info_id();
                            if !BitField::<u32, 11, 20, u32>::is_valid::<{ BitField::<u32, 11, 20, u32>::MAX }>(
                                eval_scope_info_index.wrapping_add(self.max_drift) as u32,
                            ) {
                                self.report_message(MessageTemplate::TooManyEvals);
                                return self.impl_().failure_expression();
                            }
                        }
                        result = self
                            .factory()
                            .new_call(result, args.p(), pos, has_spread, eval_scope_info_index, is_optional)
                            .base
                            .base
                            .p();
                        self.fni.remove_last_function();
                    }
                    _ => {
                        // Template literals in/after an Optional Chain not supported:
                        if optional_chaining {
                            self.impl_().report_message_at_parser(
                                *self.scanner().peek_location(),
                                MessageTemplate::OptionalChainingNoTemplate,
                            );
                            return self.impl_().failure_expression();
                        }
                        // Tagged Template
                        // DCHECK(Token::is_template(peek()));
                        result = self.parse_template_literal(result, self.position(), true);
                    }
                }
                if is_optional {
                    let chain_link_range = SourceRange::with_start(optional_link_begin, self.end_position());
                    self.impl_().record_expression_source_range(result, chain_link_range.p());
                    is_optional = false;
                }
            }
            if !Token::is_property_or_call(self.peek()) {
                break;
            }
        }
        if optional_chaining {
            return self.factory().new_optional_chain(result).cast();
        }
        result
    }

    pub unsafe fn parse_member_with_present_new_prefixes_expression(&self) -> Ptr<Expression> {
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
        self.consume(TokenValue::New);
        let new_pos = self.position();
        self.check_stack_overflow();
        let mut result: Ptr<Expression>;
        if matches!(self.peek(), TokenValue::Import) {
            result = self.parse_import_expressions();
            if result.is_import_call_expression() {
                // new import() and new import.source() are never allowed.
                // new import().prop and new import.source().prop are not allowed as well.
                self.impl_()
                    .report_message_at_parser(*self.scanner().location(), MessageTemplate::ImportCallNotNewExpression);
                return self.impl_().failure_expression();
            }
            // import.meta is a valid MemberExpression.
            result = self.parse_member_expression_continuation(result);
        } else if matches!(self.peek(), TokenValue::Period) {
            result = self.parse_new_target_expression();
            return self.parse_member_expression_continuation(result);
        } else {
            result = self.parse_member_expression::<Ptr<Expression>>();
            if result.is_super_call_reference() {
                // new super() is never allowed
                self.impl_().report_message_at_parser(*self.scanner().location(), MessageTemplate::UnexpectedSuper);
                return self.impl_().failure_expression();
            }
        }
        if matches!(self.peek(), TokenValue::LeftParen) {
            // NewExpression with arguments.
            {
                rt::scoped!(
                    ScopedList<Ptr<Expression>>,
                    args = <ScopedList<Ptr<Expression>>>::new(self.pointer_buffer())
                );
                let mut has_spread = false;
                self.parse_arguments(args.p(), has_spread.p(), ParsingArrowHeadFlag::CertainlyNotArrowHead);
                result = self.factory().new_call_new(result, args.p(), new_pos, has_spread).base.base.p();
            }
            // The expression can still continue with . or [ after the arguments.
            return self.parse_member_expression_continuation(result);
        }
        if matches!(self.peek(), TokenValue::QuestionPeriod) {
            self.impl_()
                .report_message_at_parser(*self.scanner().peek_location(), MessageTemplate::OptionalChainingNoNew);
            return self.impl_().failure_expression();
        }
        // NewExpression without arguments.
        rt::scoped!(ScopedList<Ptr<Expression>>, args = <ScopedList<Ptr<Expression>>>::new(self.pointer_buffer()));
        self.factory().new_call_new(result, args.p(), new_pos, false).base.base.p()
    }

    pub unsafe fn parse_function_expression(&self) -> Ptr<Expression> {
        self.consume(TokenValue::Function);
        let function_token_position = self.position();
        let function_kind: FunctionKind =
            if self.check(TokenValue::Mul) { FunctionKind::GeneratorFunction } else { FunctionKind::NormalFunction };
        let mut name: Ptr<AstRawString> = Ptr::null();
        let is_strict_reserved_name = Token::is_strict_reserved_word(self.peek());
        let mut function_name_location = ScannerLocation::invalid();
        let mut function_syntax_kind = FunctionSyntaxKind::AnonymousExpression;
        if self.impl_().parsing_dynamic_function_declaration() {
            // We don't want dynamic functions to actually declare their name
            // "anonymous". We just want that name in the toString().
            self.consume(TokenValue::Identifier);
        // DCHECK_IMPLIES(!has_error(), scanner()->current_symbol(ast_value_factory()) ==
        //     ast_value_factory()->anonymous_string());
        } else if self.peek_any_identifier() {
            name = self.parse_identifier_with_function_kind(function_kind);
            function_name_location = *self.scanner().location();
            function_syntax_kind = FunctionSyntaxKind::NamedExpression;
        }
        let result = self.impl_().parse_function_literal(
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
            self.language_mode(),
            Ptr::null(),
        );
        // TODO(verwaest): FailureFunctionLiteral?
        if Parser::is_null(result) {
            return self.impl_().failure_expression();
        }
        result.cast()
    }

    pub unsafe fn parse_import_expressions(&self) -> Ptr<Expression> {
        // import_call[Yield, Await] :
        //   import ( AssignmentExpression[+In, ?Yield, ?Await] )
        //   import . source ( AssignmentExpression[+In, ?Yield, ?Await] )
        //   import . defer ( AssignmentExpression[+In, ?Yield, ?Await] )
        //
        // ImportMeta : import . meta

        self.consume(TokenValue::Import);
        let pos = self.position();
        let mut phase = ModuleImportPhase::Evaluation;
        // Distinguish import meta and import phase calls.
        if self.check(TokenValue::Period) {
            if V8_FLAGS.js_source_phase_imports.to_value()
                && self.check_contextual_keyword(self.ast_value_factory().source_string())
            {
                phase = ModuleImportPhase::Source;
            } else if V8_FLAGS.js_defer_import_eval.to_value()
                && self.check_contextual_keyword(self.ast_value_factory().defer_string())
            {
                phase = ModuleImportPhase::Defer;
            } else {
                self.expect_contextual_keyword(self.ast_value_factory().meta_string(), c"import.meta".p(), pos);
                if !self.has_module_in_scope_chain() && !self.is_parsing_while_debugging() {
                    self.impl_()
                        .report_message_at_parser(*self.scanner().location(), MessageTemplate::ImportMetaOutsideModule);
                    return self.impl_().failure_expression();
                }
                return self.impl_().import_meta_expression(pos);
            }
        }
        if !matches!(self.peek(), TokenValue::LeftParen) {
            if !self.flags().is_module() {
                self.impl_().report_message_at_parser(*self.scanner().location(), MessageTemplate::ImportOutsideModule);
            } else {
                self.report_unexpected_token(self.next());
            }
            return self.impl_().failure_expression();
        }
        self.consume(TokenValue::LeftParen);
        if matches!(self.peek(), TokenValue::RightParen) {
            self.impl_().report_message_at_parser(*self.scanner().location(), MessageTemplate::ImportMissingSpecifier);
            return self.impl_().failure_expression();
        }
        let _scope = rt::scoped(AcceptINScopeParser::new(self.p(), true));
        let specifier = self.parse_assignment_expression::<Ptr<Expression>>();
        // DCHECK_IMPLIES(phase == ModuleImportPhase::Source, v8_flags.js_source_phase_imports);
        // TODO(42204365): Enable import attributes with source phase import once
        // specified.
        if V8_FLAGS.harmony_import_attributes.to_value()
            && !matches!(phase, ModuleImportPhase::Source)
            && self.check(TokenValue::Comma)
        {
            if self.check(TokenValue::RightParen) {
                // A trailing comma allowed after the specifier.
                return self.factory().new_import_call_expression(specifier, phase, pos).cast();
            } else {
                let import_options = self.parse_assignment_expression::<Ptr<Expression>>();
                // A trailing comma is allowed after the import
                // attributes.
                self.check(TokenValue::Comma);
                self.expect(TokenValue::RightParen);
                return self
                    .factory()
                    .new_import_call_expression_expression(specifier, phase, import_options, pos)
                    .cast();
            }
        }
        self.expect(TokenValue::RightParen);
        self.factory().new_import_call_expression(specifier, phase, pos).cast()
    }

    pub unsafe fn parse_super_expression(&self) -> Ptr<Expression> {
        self.consume(TokenValue::Super);
        let pos = self.position();
        let scope = self.get_receiver_scope();
        let kind = scope.function_kind();
        if is_concise_method(kind) || is_accessor_function(kind) || is_class_constructor(kind) {
            if Token::is_property(self.peek()) {
                if matches!(self.peek(), TokenValue::Period) && matches!(self.peek_ahead(), TokenValue::PrivateName) {
                    self.consume(TokenValue::Period);
                    self.consume(TokenValue::PrivateName);
                    self.impl_().report_message(MessageTemplate::UnexpectedPrivateField);
                    return self.impl_().failure_expression();
                }
                self.get_closure_scope().record_outer_super_property_usage();
                self.use_this();
                return self.impl_().new_super_property_reference(pos);
            }
            if matches!(self.peek(), TokenValue::QuestionPeriod) {
                self.consume(TokenValue::QuestionPeriod);
                self.impl_().report_message(MessageTemplate::OptionalChainingNoSuper);
                return self.impl_().failure_expression();
            }
            // super() is only allowed in derived constructor. new super() is never
            // allowed; it's reported as an error by
            // parse_member_with_present_new_prefixes_expression.
            if matches!(self.peek(), TokenValue::LeftParen)
                && (is_derived_constructor(kind) || self.scope().get_closure_scope_mut().from_scope_info())
            {
                // TODO(rossberg): This might not be the correct FunctionState for the
                // method here.
                self.expression_scope().record_this_use();
                self.use_this();
                return self.impl_().new_super_call_reference(pos).cast();
            }
        } else if self.scope().get_closure_scope_mut().from_scope_info() {
            if Token::is_property(self.peek()) {
                return self.impl_().new_super_property_reference(pos);
            }
            if matches!(self.peek(), TokenValue::LeftParen) {
                return self.impl_().new_super_call_reference(pos).cast();
            }
        }
        self.impl_().report_message_at_parser(*self.scanner().location(), MessageTemplate::UnexpectedSuper);
        self.impl_().failure_expression()
    }

    pub unsafe fn parse_new_target_expression(&self) -> Ptr<Expression> {
        let pos = self.position();
        self.consume(TokenValue::Period);
        self.expect_contextual_keyword(self.ast_value_factory().target_string(), c"new.target".p(), pos);
        if !self.get_receiver_scope().is_function_scope() && !self.scope().get_closure_scope_mut().from_scope_info() {
            self.impl_().report_message_at_parser(*self.scanner().location(), MessageTemplate::UnexpectedNewTarget);
            return self.impl_().failure_expression();
        }
        self.impl_().new_target_expression(pos)
    }

    pub unsafe fn do_parse_member_expression_continuation(&self, mut expression: Ptr<Expression>) -> Ptr<Expression> {
        // DCHECK(Token::is_member(peek()));
        // Parses this part of MemberExpression:
        // ('[' Expression ']' | '.' Identifier | TemplateLiteral)*
        loop {
            match self.peek() {
                TokenValue::LeftBracket => {
                    self.consume(TokenValue::LeftBracket);
                    let mut pos = self.position();
                    let index = self.parse_expression::<Ptr<Expression>>();
                    expression = self.factory().new_property(expression, index, pos, false).cast();
                    self.impl_().push_property_name(index);
                    self.expect(TokenValue::RightBracket);
                }
                TokenValue::Period => {
                    self.consume(TokenValue::Period);
                    let mut pos = self.peek_position();
                    let key = self.parse_property_or_private_property_name(true);
                    expression = self.factory().new_property(expression, key, pos, false).cast();
                }
                _ => {
                    // DCHECK(Token::is_template(peek()));
                    let pos: i32;
                    if matches!(self.scanner().current_token(), TokenValue::Identifier) {
                        pos = self.position();
                    } else {
                        pos = self.peek_position();
                        if expression.is_function_literal() {
                            // If the tag function looks like an IIFE, set_parenthesized() to
                            // force eager compilation.
                            expression.as_function_literal_mut().set_should_eager_compile();
                        }
                    }
                    expression = self.parse_template_literal(expression, pos, true);
                }
            }
            if !Token::is_member(self.peek()) {
                break;
            }
        }
        expression
    }

    #[inline(always)]
    pub unsafe fn parse_formal_parameter(&self, parameters: Ptr<ParserFormalParameters>) {
        // FormalParameter[Yield,GeneratorParameter] :
        //   BindingElement[?Yield, ?GeneratorParameter]
        let _fni_state = rt::scoped(FuncNameInferrerState::new(self.fni.p()));
        let pos = self.peek_position();
        let declaration_it = self.scope().declarations().end_mut();
        let pattern = self.parse_binding_pattern();
        if Parser::is_identifier(pattern) {
            self.classify_parameter(Parser::as_identifier(pattern), pos, self.end_position());
        } else {
            parameters.m().is_simple = false;
        }
        let mut initializer: Ptr<Expression> = Ptr::null();
        if self.check(TokenValue::Assign) {
            parameters.m().is_simple = false;
            if parameters.has_rest {
                self.report_message(MessageTemplate::RestDefaultInitializer);
                return;
            }
            let _accept_in_scope = rt::scoped(AcceptINScopeParser::new(self.p(), true));
            initializer = self.parse_assignment_expression::<Ptr<Expression>>();
            self.impl_().set_function_name_from_identifier_ref(initializer, pattern);
        }
        let declaration_end = self.scope().declarations().end_mut();
        let initializer_end = self.end_position();
        while !declaration_it.eq(declaration_end) {
            declaration_it.arrow().var().set_initializer_position(initializer_end);
            declaration_it.inc();
        }
        self.impl_().add_formal_parameter(parameters, pattern, initializer, self.end_position(), parameters.has_rest);
    }

    pub unsafe fn parse_formal_parameter_list(&self, parameters: Ptr<ParserFormalParameters>) {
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
        let _scope = rt::scoped(ParameterParsingScope::<Parser, ParserFormalParameters>::new(self.impl_(), parameters));
        // DCHECK_EQ(0, parameters->arity);
        if !matches!(self.peek(), TokenValue::RightParen) {
            loop {
                parameters.m().has_rest = self.check(TokenValue::Ellipsis);
                self.parse_formal_parameter(parameters);
                if parameters.has_rest {
                    parameters.m().is_simple = false;
                    if matches!(self.peek(), TokenValue::Comma) {
                        self.impl_()
                            .report_message_at_parser(*self.scanner().peek_location(), MessageTemplate::ParamAfterRest);
                        return;
                    }
                    break;
                }
                if !self.check(TokenValue::Comma) {
                    break;
                }
                if matches!(self.peek(), TokenValue::RightParen) {
                    // allow the trailing comma
                    break;
                }
            }
        }
        // receiver
        if parameters.arity.wrapping_add(1) > Code::MAX_ARGUMENTS {
            self.report_message(MessageTemplate::TooManyParameters);
            return;
        }
        self.impl_().declare_formal_parameters(parameters);
    }

    pub unsafe fn parse_variable_declarations(
        &self,
        var_context: VariableDeclarationContext,
        parsing_result: Ptr<DeclarationParsingResult<Parser, Ptr<Expression>>>,
        names: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) {
        // VariableDeclarations ::
        //   ('var' | 'const' | 'let' | 'using' | 'await using') (Identifier ('='
        //   AssignmentExpression)?)+[',']
        //
        // ES6:
        // FIXME(marja, nikolaos): Add an up-to-date comment about ES6 variable
        // declaration syntax.

        // DCHECK_NOT_NULL(parsing_result);
        parsing_result.m().descriptor.kind = VariableKind::NORMAL_VARIABLE;
        parsing_result.m().descriptor.declaration_pos = self.peek_position();
        parsing_result.m().descriptor.initialization_pos = self.peek_position();
        let mut target_scope = self.scope();
        match self.peek() {
            TokenValue::Var => {
                parsing_result.m().descriptor.mode = VariableMode::Var;
                target_scope = self.scope().get_declaration_scope().cast();
                self.consume(TokenValue::Var);
            }
            TokenValue::Const => {
                self.consume(TokenValue::Const);
                // DCHECK_NE(var_context, Statement);
                parsing_result.m().descriptor.mode = VariableMode::Const;
            }
            TokenValue::Let => {
                self.consume(TokenValue::Let);
                // DCHECK_NE(var_context, Statement);
                parsing_result.m().descriptor.mode = VariableMode::Let;
            }
            TokenValue::Using => {
                // using [no LineTerminator here] BindingList[?In, ?Yield, ?Await,
                // ~Pattern] ;
                self.consume(TokenValue::Using);
                // DCHECK_NE(var_context, Statement);
                // DCHECK(is_using_allowed());
                // DCHECK(!scanner()->has_line_terminator_before_next());
                // DCHECK(peek() != Token::LeftBracket && peek() != Token::LeftBrace);
                self.impl_().count_usage(UseCounterFeature::ExplicitResourceManagement);
                parsing_result.m().descriptor.mode = VariableMode::Using;
            }
            TokenValue::Await => {
                // CoverAwaitExpressionAndAwaitUsingDeclarationHead[?Yield] [no
                // LineTerminator here] BindingList[?In, ?Yield, +Await, ~Pattern];
                self.consume(TokenValue::Await);
                if self.scanner().literal_contains_escapes() {
                    self.impl_().report_unexpected_token(TokenValue::EscapedKeyword);
                }
                // DCHECK_NE(var_context, Statement);
                // DCHECK(is_using_allowed());
                // DCHECK(is_await_allowed());
                self.consume(TokenValue::Using);
                // DCHECK(!scanner()->has_line_terminator_before_next());
                // DCHECK(peek() != Token::LeftBracket && peek() != Token::LeftBrace);
                self.impl_().count_usage(UseCounterFeature::ExplicitResourceManagement);
                parsing_result.m().descriptor.mode = VariableMode::AwaitUsing;
                if !target_scope.has_await_using_declaration() {
                    self.function_state.add_suspend();
                }
            }
            _ => {
                // by current callers
                unreachable!();
            }
        }
        rt::object!(VariableDeclarationParsingScope<ParserTypesParser, Parser>, declaration = VariableDeclarationParsingScope::<ParserTypesParser, Parser>::construct::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(self.impl_(), parsing_result.descriptor.mode, names));
        let declaration_it = target_scope.declarations().end_mut();
        let bindings_start = self.peek_position();
        loop {
            {
                // Parse binding pattern.
                let _fni_state = rt::scoped(FuncNameInferrerState::new(self.fni.p()));
                let decl_pos = self.peek_position();
                // Check for an identifier first, so that we can elide the pattern in cases
                // where there is no initializer (and so no proxy needs to be created).
                let name: Ptr<AstRawString>;
                let pattern: Ptr<Expression>;
                if Token::is_any_identifier(self.peek()) {
                    name = self.parse_and_classify_identifier(self.next());
                    if is_strict(self.language_mode()) && self.impl_().is_eval_or_arguments(name) {
                        self.impl_()
                            .report_message_at_parser(*self.scanner().location(), MessageTemplate::StrictEvalArguments);
                        return;
                    }
                    if matches!(self.peek(), TokenValue::Assign)
                        || (matches!(var_context, VariableDeclarationContext::ForStatement) && self.peek_in_or_of())
                        || matches!(parsing_result.descriptor.mode, VariableMode::Let)
                    {
                        // Assignments need the variable expression for the assignment LHS, and
                        // for of/in will need it later, so create the expression now.
                        pattern = self.impl_().expression_from_identifier(name, decl_pos, InferName::new(true)).cast();
                    } else {
                        // Otherwise, elide the variable expression and just declare it.
                        self.impl_().declare_identifier(name, decl_pos);
                        pattern = Ptr::null();
                    }
                } else if !matches!(parsing_result.descriptor.mode, VariableMode::Using | VariableMode::AwaitUsing) {
                    name = Ptr::null();
                    pattern = self.parse_binding_pattern();
                // DCHECK(!impl()->is_identifier(pattern));
                } else {
                    // `using` declarations should have an identifier.
                    self.impl_().report_message_at_i8::<6>(
                        *self.scanner.peek_location(),
                        MessageTemplate::DeclarationMissingInitializer,
                        Ptr::new(rt::literal(b"using\0")),
                    );
                    return;
                }
                let mut variable_loc = *self.scanner().location();
                let mut value: Ptr<Expression> = Ptr::null();
                let mut value_beg_pos = NO_SOURCE_POSITION;
                if self.check(TokenValue::Assign) {
                    // DCHECK(!impl()->is_null(pattern));
                    {
                        value_beg_pos = self.peek_position();
                        let _scope = rt::scoped(AcceptINScopeParser::new(
                            self.p(),
                            !matches!(var_context, VariableDeclarationContext::ForStatement),
                        ));
                        value = self.parse_assignment_expression::<Ptr<Expression>>();
                    }
                    variable_loc.end_pos = self.end_position();
                    if !parsing_result.first_initializer_loc.is_valid() {
                        parsing_result.m().first_initializer_loc = variable_loc;
                    }
                    // Don't infer if it is "a = function(){...}();"-like expression.
                    if Parser::is_identifier(pattern) {
                        if !value.is_call() && !value.is_call_new() {
                            self.fni.infer();
                        } else {
                            self.fni.remove_last_function();
                        }
                    }
                    self.impl_().set_function_name_from_identifier_ref(value, pattern);
                } else if !matches!(var_context, VariableDeclarationContext::ForStatement) || !self.peek_in_or_of() {
                    // ES6 'const' and binding patterns require initializers.
                    if is_immutable_lexical_variable_mode(parsing_result.descriptor.mode) || Parser::is_null(name) {
                        self.impl_().report_message_at::<i8>(
                            ScannerLocation::with_beg_pos(decl_pos, self.end_position()),
                            MessageTemplate::DeclarationMissingInitializer,
                            if Parser::is_null(name) {
                                c"destructuring".p()
                            } else {
                                immutable_lexical_variable_mode_to_string(parsing_result.descriptor.mode)
                            },
                        );
                        return;
                    }
                    // 'let x' initializes 'x' to undefined.
                    if matches!(parsing_result.descriptor.mode, VariableMode::Let) {
                        value = self.factory().new_undefined_literal(self.position()).cast();
                    }
                }
                let initializer_position = self.end_position();
                let declaration_end = target_scope.declarations().end_mut();
                while !declaration_it.eq(declaration_end) {
                    declaration_it.arrow().var().set_initializer_position(initializer_position);
                    declaration_it.inc();
                }
                // Patterns should be elided iff. they don't have an initializer.
                // DCHECK_IMPLIES(impl()->is_null(pattern), impl()->is_null(value) || (var_context == ForStatement &&
                //     peek_in_or_of()));
                let mut decl = DeclarationParsingResultDeclaration::<Parser, Ptr<Expression>>::new(pattern, value);
                decl.value_beg_pos = value_beg_pos;
                parsing_result.declarations.push_back_copy_3(decl.p());
            }
            if !self.check(TokenValue::Comma) {
                break;
            }
        }
        parsing_result.m().bindings_loc = ScannerLocation::with_beg_pos(bindings_start, self.end_position());
    }

    pub unsafe fn parse_function_declaration(&self) -> Ptr<Statement> {
        self.consume(TokenValue::Function);
        let pos = self.position();
        let flags = ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsNormal);
        if self.check(TokenValue::Mul) {
            self.impl_().report_message_at_parser(
                *self.scanner().location(),
                MessageTemplate::GeneratorInSingleStatementContext,
            );
            return Ptr::null();
        }
        self.parse_hoistable_declaration_i32(pos, flags, Ptr::null(), false)
    }

    pub unsafe fn parse_hoistable_declaration_i32(
        &self,
        pos: i32,
        flags: ParseFunctionFlags,
        names: Ptr<ZoneList<Ptr<AstRawString>>>,
        default_export: bool,
    ) -> Ptr<Statement> {
        self.check_stack_overflow();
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

        // DCHECK_IMPLIES((flags & ParseFunctionFlag::IsAsync) != 0, (flags & ParseFunctionFlag::IsGenerator) == 0);
        if bitand_4(flags, ParseFunctionFlag::IsAsync).to_mask_type() != 0 && self.check(TokenValue::Mul) {
            // Async generator
            flags.bitor_assign(ParseFunctionFlag::IsGenerator);
        }
        let mut name = Ptr::<AstRawString>::null();
        let mut name_validity = FunctionNameValidity::FunctionNameIsStrictReserved;
        let mut variable_name = Ptr::<AstRawString>::null();
        if matches!(self.peek(), TokenValue::LeftParen) {
            if default_export {
                self.impl_().get_default_strings(name.p(), variable_name.p());
                name_validity = FunctionNameValidity::SkipFunctionNameCheck;
            } else {
                self.report_message(MessageTemplate::MissingFunctionName);
                return Ptr::null();
            }
        } else {
            let is_strict_reserved = Token::is_strict_reserved_word(self.peek());
            name = self.parse_identifier();
            name_validity = if is_strict_reserved {
                FunctionNameValidity::FunctionNameIsStrictReserved
            } else {
                FunctionNameValidity::FunctionNameValidityUnknown
            };
            variable_name = name;
        }
        let _fni_state = rt::scoped(FuncNameInferrerState::new(self.fni.p()));
        self.impl_().push_enclosing_name(name);
        let function_kind = self.function_kind_for(flags);
        let function = self.impl_().parse_function_literal(
            name,
            *self.scanner().location(),
            name_validity,
            function_kind,
            pos,
            FunctionSyntaxKind::Declaration,
            self.language_mode(),
            Ptr::null(),
        );
        // In ES6, a function behaves as a lexical binding, except in
        // a script scope, or the initial scope of eval or another function.
        let mode: VariableMode = if !self.scope().is_declaration_scope() || self.scope().is_module_scope() {
            VariableMode::Let
        } else {
            VariableMode::Var
        };
        // Async functions don't undergo sloppy mode block scoped hoisting, and don't
        // allow duplicates in a block. Both are represented by the
        // sloppy_block_functions. Don't add them to the map for async functions.
        // Generators are also supposed to be prohibited; currently doing this behind
        // a flag and UseCounting violations to assess web compatibility.
        let kind: VariableKind = if is_sloppy(self.language_mode())
            && !self.scope().is_declaration_scope()
            && flags.eq_2(ParseFunctionFlag::IsNormal)
        {
            VariableKind::SLOPPY_BLOCK_FUNCTION_VARIABLE
        } else {
            VariableKind::NORMAL_VARIABLE
        };
        self.impl_().declare_function(variable_name, function, mode, kind, pos, self.end_position(), names)
    }

    pub unsafe fn parse_class_declaration(
        &self,
        names: Ptr<ZoneList<Ptr<AstRawString>>>,
        default_export: bool,
    ) -> Ptr<Statement> {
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

        let class_token_pos = self.position();
        let mut name = self.impl_().empty_identifier_string();
        let is_strict_reserved = Token::is_strict_reserved_word(self.peek());
        let mut variable_name: Ptr<AstRawString> = Ptr::null();
        if default_export
            && (matches!(self.peek(), TokenValue::Extends) || matches!(self.peek(), TokenValue::LeftBrace))
        {
            self.impl_().get_default_strings(name.p(), variable_name.p());
        } else {
            name = self.parse_identifier();
            variable_name = name;
        }
        rt::object!(ExpressionParsingScope<ParserTypesParser, Parser>, no_expression_scope = ExpressionParsingScope::<ParserTypesParser, Parser>::construct::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(self.impl_(), ExpressionScopeScopeType::Expression));
        let value = self.parse_class_literal(
            self.scope(),
            name,
            *self.scanner().location(),
            is_strict_reserved,
            class_token_pos,
        );
        no_expression_scope.validate_expression();
        let end_pos = self.position();
        self.impl_().declare_class(variable_name, value, names, class_token_pos, end_pos)
    }

    /// Language extension which is only enabled for source files loaded
    /// through the API's extension mechanism.  A native function
    /// declaration is resolved by looking up the function through a
    /// callback provided by the extension.
    pub unsafe fn parse_native_declaration(&self) -> Ptr<Statement> {
        self.function_state.disable_optimization(BailoutReason::NativeFunctionLiteral);
        let pos = self.peek_position();
        self.consume(TokenValue::Function);
        // Allow "eval" or "arguments" for backward compatibility.
        let name = self.parse_identifier();
        self.expect(TokenValue::LeftParen);
        if !matches!(self.peek(), TokenValue::RightParen) {
            loop {
                self.parse_identifier();
                if !self.check(TokenValue::Comma) {
                    break;
                }
            }
        }
        self.expect(TokenValue::RightParen);
        self.expect(TokenValue::Semicolon);
        self.impl_().declare_native(name, pos)
    }

    /// Consumes the ending }.
    pub unsafe fn parse_function_body(
        &self,
        body: Ptr<ScopedList<Ptr<Statement>>>,
        function_name: Ptr<AstRawString>,
        pos: i32,
        parameters: Ptr<ParserFormalParameters>,
        kind: FunctionKind,
        function_syntax_kind: FunctionSyntaxKind,
        body_type: FunctionBodyType,
    ) {
        self.check_stack_overflow();
        if is_resumable_function(kind) {
            self.impl_().prepare_generator_variables();
        }
        let function_scope = parameters.scope;
        let mut inner_scope = function_scope;
        // Building the parameter initialization block declares the parameters.
        // TODO(verwaest): Rely on ArrowHeadParsingScope instead.
        if !parameters.is_simple {
            if self.has_error() {
                return;
            }
            (*body).add(self.impl_().build_parameter_initialization_block(parameters).base.base.p());
            if self.has_error() {
                return;
            }
            inner_scope = self.new_varblock_scope();
            inner_scope.set_start_position(self.position());
        }
        rt::scoped!(ScopedList<Ptr<Statement>>, inner_body = <ScopedList<Ptr<Statement>>>::new(self.pointer_buffer()));
        {
            let _block_state = rt::scoped(ParserBaseBlockState::<Parser>::new(self.scope.p(), inner_scope.cast()));
            if matches!(body_type, FunctionBodyType::Expression) {
                let expression = self.parse_assignment_expression::<Ptr<Expression>>();
                inner_body.add(self.build_return_statement(
                    expression,
                    expression.position(),
                    ReturnStatement::FUNCTION_LITERAL_RETURN_POSITION,
                ));
            } else {
                let _scope = rt::scoped(AcceptINScopeParser::new(self.p(), true));
                // DCHECK_EQ(FunctionBodyType::Block, body_type);
                // If we are parsing the source as if it is wrapped in a function, the
                // source ends without a closing brace.
                let closing_token: TokenValue = if matches!(function_syntax_kind, FunctionSyntaxKind::Wrapped) {
                    TokenValue::Eos
                } else {
                    TokenValue::RightBrace
                };
                if is_async_generator_function(kind) {
                    self.impl_().parse_async_generator_function_body(pos, kind, inner_body.p());
                } else if is_generator_function(kind) {
                    self.impl_().parse_generator_function_body(pos, kind, inner_body.p());
                } else {
                    self.parse_statement_list(inner_body.p(), closing_token);
                    if is_async_function(kind) {
                        inner_scope.set_end_position(self.end_position());
                    }
                }
                if is_derived_constructor(kind) {
                    // Derived constructors are implemented by returning `this` when the
                    // original return value is undefined, so always use `this`.
                    rt::object!(ExpressionParsingScope<ParserTypesParser, Parser>, expression_scope = ExpressionParsingScope::<ParserTypesParser, Parser>::construct::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(self.impl_(), ExpressionScopeScopeType::Expression));
                    self.use_this();
                    expression_scope.validate_expression();
                }
                if is_strict(self.language_mode()) {
                    self.check_strict_octal_literal(function_scope.start_position(), self.peek_end_position());
                }
                self.expect(closing_token);
            }
        }
        self.scope().set_end_position(self.end_position());
        let mut allow_duplicate_parameters = false;
        self.check_conflicting_var_declarations(inner_scope);
        if parameters.is_simple {
            // DCHECK_EQ(inner_scope, function_scope);
            if is_sloppy(function_scope.language_mode()) {
                self.impl_().insert_sloppy_block_function_var_bindings(function_scope);
            }
            allow_duplicate_parameters = is_sloppy(function_scope.language_mode()) && !is_concise_method(kind);
        } else {
            // DCHECK_NOT_NULL(inner_scope);
            // DCHECK_EQ(function_scope, scope());
            // DCHECK_EQ(function_scope, inner_scope->outer_scope());
            self.impl_().set_language_mode(function_scope.cast(), inner_scope.language_mode());
            if is_sloppy(inner_scope.language_mode()) {
                self.impl_().insert_sloppy_block_function_var_bindings(inner_scope);
            }
            inner_scope.set_end_position(self.end_position());
            if !inner_scope.finalize_block_scope().is_null() {
                let inner_block = self.factory().new_block_bool_statement(true, inner_body.p());
                inner_body.rewind(0);
                inner_body.add(inner_block.base.base.p());
                inner_block.set_scope(inner_scope.cast());
                self.impl_().record_block_source_range(inner_block, self.scope().end_position());
                if !self.impl_().has_checked_syntax() {
                    let conflict = inner_scope
                        .find_variable_declared_in(function_scope.cast(), VariableMode::LAST_LEXICAL_VARIABLE_MODE);
                    if !conflict.is_null() {
                        self.impl_().report_var_redeclaration_in(conflict, inner_scope.cast());
                    }
                }
                // According to
                // https://tc39.es/ecma262/#sec-functiondeclarationinstantiation step
                // 27,28 when hasParameterExpressions is true, we need bind var declared
                // arguments to "arguments exotic object", so we here first declare
                // "arguments exotic object", then var declared arguments will be
                // initialized with "arguments exotic object"
                if !is_arrow_function(kind) {
                    function_scope.declare_arguments(self.ast_value_factory());
                }
                self.impl_().insert_shadowing_var_binding_initializers(inner_block);
            }
        }
        self.validate_formal_parameters(self.language_mode(), parameters, allow_duplicate_parameters);
        if !is_arrow_function(kind) {
            function_scope.declare_arguments(self.ast_value_factory());
        }
        self.impl_().declare_function_name_var(function_name, function_syntax_kind, function_scope);
        inner_body.merge_into(body);
    }

    pub unsafe fn check_arity_restrictions(
        &self,
        param_count: i32,
        function_kind: FunctionKind,
        has_rest: bool,
        formals_start_pos: i32,
        formals_end_pos: i32,
    ) {
        if self.impl_().has_checked_syntax() {
            return;
        }
        if is_getter_function(function_kind) {
            if param_count != 0 {
                self.impl_().report_message_at_parser(
                    ScannerLocation::with_beg_pos(formals_start_pos, formals_end_pos),
                    MessageTemplate::BadGetterArity,
                );
            }
        } else if is_setter_function(function_kind) {
            if param_count != 1 {
                self.impl_().report_message_at_parser(
                    ScannerLocation::with_beg_pos(formals_start_pos, formals_end_pos),
                    MessageTemplate::BadSetterArity,
                );
            }
            if has_rest {
                self.impl_().report_message_at_parser(
                    ScannerLocation::with_beg_pos(formals_start_pos, formals_end_pos),
                    MessageTemplate::BadSetterRestParameter,
                );
            }
        }
    }

    pub unsafe fn parse_arrow_function_literal(
        &self,
        formal_parameters: Ptr<ParserFormalParameters>,
        function_literal_id: i32,
        could_be_immediately_invoked: bool,
    ) -> Ptr<Expression> {
        let timer = ElapsedTimer::new();
        if V8_FLAGS.log_function_events.to_value() {
            timer.start();
        }
        // DCHECK_IMPLIES(!has_error(), peek() == Token::Arrow);
        if !self.impl_().has_checked_syntax() && self.scanner.has_line_terminator_before_next() {
            // No line terminator allowed between the parameters and the arrow:
            // ArrowFunction[In, Yield, Await] :
            //   ArrowParameters[?Yield, ?Await] [no LineTerminator here] =>
            //   ConciseBody[?In]
            // If the next token is not `=>`, it's a syntax error anyway.
            self.impl_().report_unexpected_token_at(
                *self.scanner.peek_location(),
                TokenValue::Arrow,
                MessageTemplate::UnexpectedToken,
            );
            return self.impl_().failure_expression();
        }
        let mut expected_property_count: i32 = 0;
        let kind = formal_parameters.scope.function_kind();
        let compile_hint_position = formal_parameters.scope.start_position();
        let mut eager_compile_hint: EagerCompileHint = if could_be_immediately_invoked
            || (self.compile_hints_magic_enabled && self.scanner.saw_magic_comment_compile_hints_all())
            || (self.compile_hints_per_function_magic_enabled
                && self.scanner.has_per_function_compile_hint(compile_hint_position))
        {
            EagerCompileHint::ShouldEagerCompile
        } else {
            self.default_eager_compile_hint
        };
        eager_compile_hint = self.impl_().get_embedder_compile_hint(eager_compile_hint, compile_hint_position);
        let can_preparse =
            self.impl_().parse_lazily() && matches!(eager_compile_hint, EagerCompileHint::ShouldLazyCompile);
        let is_lazy_top_level_function =
            can_preparse && self.impl_().allows_lazy_parsing_without_unresolved_variables();
        let should_preparse =
            is_lazy_top_level_function || self.impl_().can_skip_inner_arrow_function(formal_parameters, can_preparse);
        let mut has_braces = true;
        let mut produced_preparse_data: Ptr<ProducedPreparseData> = Ptr::null();
        rt::scoped!(ScopedList<Ptr<Statement>>, body = <ScopedList<Ptr<Statement>>>::new(self.pointer_buffer()));
        let suspend_count: i32 = {
            rt::object!(
                function_state = ParserBaseFunctionState::<Parser, Ptr<BreakableStatement>>::construct(
                    self.function_state.p(),
                    self.scope.p(),
                    formal_parameters.scope
                )
            );
            self.consume(TokenValue::Arrow);
            if matches!(self.peek(), TokenValue::LeftBrace) {
                // Multiple statement body
                // DCHECK_EQ(scope(), formal_parameters.scope);
                if should_preparse {
                    // FIXME(marja): Arrow function parameters will be parsed even if the
                    // body is preparsed; move relevant parts of parameter handling to
                    // simulate consistent parameter handling.

                    // Building the parameter initialization block declares the parameters.
                    // TODO(verwaest): Rely on ArrowHeadParsingScope instead.
                    if !formal_parameters.is_simple {
                        self.impl_().build_parameter_initialization_block(formal_parameters);
                        if self.has_error() {
                            return self.impl_().failure_expression();
                        }
                    }
                    // For arrow functions, we don't need to retrieve data about function
                    // parameters.
                    let mut dummy_num_parameters: i32 = -1;
                    let mut dummy_function_length: i32 = -1;
                    // DCHECK(is_arrow_function(kind));
                    let did_preparse_successfully = self.impl_().skip_function(
                        function_literal_id,
                        Ptr::null(),
                        kind,
                        FunctionSyntaxKind::AnonymousExpression,
                        formal_parameters.scope,
                        dummy_num_parameters.p(),
                        dummy_function_length.p(),
                        produced_preparse_data.p(),
                    );
                    if did_preparse_successfully {
                        // The preparser stops in front of the token at which it found an
                        // error, a function that is parsed in full takes that token when it
                        // expects its closing brace. Take it here, too: an error that the
                        // parser reports at the current token must not replace the first one.
                        if !is_lazy_top_level_function && self.has_error() {
                            self.next();
                        }
                        // Validate parameter names. We can do this only after preparsing the
                        // function, since the function can declare itself strict.
                        self.validate_formal_parameters(self.language_mode(), formal_parameters, false);
                    } else {
                        // In case we did not sucessfully preparse the function because of an
                        // unidentified error we do a full reparse to return the error.
                        // Parse again in the outer scope, since the language mode may change.
                        let _block_state =
                            rt::scoped(ParserBaseBlockState::<Parser>::new(self.scope.p(), self.scope().outer_scope()));
                        let expression = self.parse_conditional_expression::<Ptr<Expression>>();
                        // Reparsing the head may have caused a stack overflow.
                        if self.has_error() {
                            return self.impl_().failure_expression();
                        }
                        let function_scope = self.next_arrow_function_info.scope;
                        function_scope.set_start_position(formal_parameters.scope.start_position());
                        rt::object!(
                            inner_function_state =
                                ParserBaseFunctionState::<Parser, Ptr<BreakableStatement>>::construct(
                                    self.function_state.p(),
                                    self.scope.p(),
                                    function_scope
                                )
                        );
                        let loc = ScannerLocation::with_beg_pos(function_scope.start_position(), self.end_position());
                        rt::local!(parameters = ParserFormalParameters::construct(function_scope));
                        parameters.set_strict_parameter_error(
                            self.next_arrow_function_info.strict_parameter_error_location.p(),
                            self.next_arrow_function_info.strict_parameter_error_message,
                        );
                        parameters.m().is_simple = function_scope.has_simple_parameters();
                        self.impl_().declare_arrow_function_formal_parameters(parameters, expression, loc.p());
                        self.next_arrow_function_info.reset();
                        self.consume(TokenValue::Arrow);
                        self.consume(TokenValue::LeftBrace);
                        let _body_parsing_scope = rt::scoped(<FunctionParsingScope<Parser>>::new(self.impl_()));
                        self.parse_function_body(
                            body.p(),
                            Ptr::null(),
                            NO_SOURCE_POSITION,
                            parameters,
                            kind,
                            FunctionSyntaxKind::AnonymousExpression,
                            FunctionBodyType::Block,
                        );
                        check!(self.has_error(), c"has_error()");
                        return self.impl_().failure_expression();
                    }
                } else {
                    self.consume(TokenValue::LeftBrace);
                    let _body_parsing_scope = rt::scoped(<FunctionParsingScope<Parser>>::new(self.impl_()));
                    self.parse_function_body(
                        body.p(),
                        Ptr::null(),
                        NO_SOURCE_POSITION,
                        formal_parameters,
                        kind,
                        FunctionSyntaxKind::AnonymousExpression,
                        FunctionBodyType::Block,
                    );
                    expected_property_count = function_state.expected_property_count();
                }
            } else {
                // Single-expression body
                has_braces = false;
                let _body_parsing_scope = rt::scoped(<FunctionParsingScope<Parser>>::new(self.impl_()));
                self.parse_function_body(
                    body.p(),
                    Ptr::null(),
                    NO_SOURCE_POSITION,
                    formal_parameters,
                    kind,
                    FunctionSyntaxKind::AnonymousExpression,
                    FunctionBodyType::Expression,
                );
                expected_property_count = function_state.expected_property_count();
            }
            formal_parameters.scope.set_end_position(self.end_position());
            // Validate strict mode.
            if is_strict(self.language_mode()) {
                self.check_strict_octal_literal(formal_parameters.scope.start_position(), self.end_position());
            }
            function_state.suspend_count()
        };
        let function_literal = self.factory().new_function_literal(
            self.impl_().empty_identifier_string(),
            formal_parameters.scope,
            body.p(),
            expected_property_count,
            formal_parameters.num_parameters(),
            formal_parameters.function_length,
            ParameterFlag::NoDuplicateParameters,
            FunctionSyntaxKind::AnonymousExpression,
            eager_compile_hint,
            formal_parameters.scope.start_position(),
            has_braces,
            function_literal_id,
            produced_preparse_data,
        );
        function_literal.set_suspend_count(suspend_count);
        function_literal.set_function_token_position(formal_parameters.scope.start_position());
        self.impl_().record_function_literal_source_range(function_literal);
        self.impl_().add_function_for_name_inference(function_literal);
        if V8_FLAGS.log_function_events.to_value() {
            let scope = formal_parameters.scope.cast::<Scope>();
            let ms = timer.elapsed().in_milliseconds_f();
            let event_name: Ptr<i8> = if is_lazy_top_level_function {
                c"preparse-no-resolution".p()
            } else if should_preparse && has_braces {
                c"preparse-resolution".p()
            } else {
                c"parse".p()
            };
            let name = c"arrow function".p();
            self.v8_file_logger.function_event_str(
                event_name,
                self.flags().script_id(),
                ms,
                scope.start_position(),
                scope.end_position(),
                name,
                rt::strlen(name),
                true,
            );
        }
        function_literal.cast()
    }

    pub unsafe fn parse_class_expression(&self, outer_scope: Ptr<Scope>) -> Ptr<Expression> {
        self.consume(TokenValue::Class);
        let class_token_pos = self.position();
        let mut name = self.impl_().empty_identifier_string();
        let mut is_strict_reserved_name = false;
        let mut class_name_location = ScannerLocation::invalid();
        if self.peek_any_identifier() {
            name = self.parse_and_classify_identifier(self.next());
            class_name_location = *self.scanner().location();
            is_strict_reserved_name = Token::is_strict_reserved_word(self.scanner().current_token());
        }
        self.parse_class_literal(outer_scope, name, class_name_location, is_strict_reserved_name, class_token_pos)
    }

    pub unsafe fn parse_class_literal(
        &self,
        outer_scope: Ptr<Scope>,
        name: Ptr<AstRawString>,
        class_name_location: ScannerLocation,
        name_is_strict_reserved: bool,
        class_token_pos: i32,
    ) -> Ptr<Expression> {
        let is_anonymous = self.impl_().is_empty_identifier(name);
        // All parts of a ClassDeclaration and ClassExpression are strict code.
        if !self.impl_().has_checked_syntax() && !is_anonymous {
            if name_is_strict_reserved {
                self.impl_().report_message_at_parser(class_name_location, MessageTemplate::UnexpectedStrictReserved);
                return self.impl_().failure_expression();
            }
            if self.impl_().is_eval_or_arguments(name) {
                self.impl_().report_message_at_parser(class_name_location, MessageTemplate::StrictEvalArguments);
                return self.impl_().failure_expression();
            }
        }
        let class_scope = self.new_class_scope(outer_scope, is_anonymous);
        let _block_state = rt::scoped(ParserBaseBlockState::<Parser>::new(self.scope.p(), class_scope.cast()));
        self.raise_language_mode(LanguageMode::Strict);
        let _object_literal_scope_state =
            rt::scoped(ParserBaseBlockState::<Parser>::new(self.object_literal_scope.p(), Ptr::null()));
        let mut class_info = ClassInfoParser::new(self.p());
        class_info.set_is_anonymous(is_anonymous);
        self.scope().set_start_position(class_token_pos);
        if self.check(TokenValue::Extends) {
            let _heritage = rt::scoped(HeritageParsingScope::new(class_scope));
            let _fni_state = rt::scoped(FuncNameInferrerState::new(self.fni.p()));
            rt::object!(ExpressionParsingScope<ParserTypesParser, Parser>, scope = ExpressionParsingScope::<ParserTypesParser, Parser>::construct::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(self.impl_(), ExpressionScopeScopeType::Expression));
            class_info.extends = self.parse_left_hand_side_expression::<Ptr<Expression>>();
            scope.validate_expression();
        }
        self.expect(TokenValue::LeftBrace);
        self.parse_class_literal_body(class_info.p(), name, class_token_pos, TokenValue::RightBrace);
        self.check_strict_octal_literal(self.scope().start_position(), self.scope().end_position());
        let unresolvable = class_scope.resolve_private_names_partially();
        if !unresolvable.is_null() {
            self.impl_().report_message_at::<AstRawString>(
                ScannerLocation::with_beg_pos(unresolvable.position(), unresolvable.position().wrapping_add(1)),
                MessageTemplate::InvalidPrivateFieldResolution,
                unresolvable.raw_name(),
            );
            return self.impl_().failure_expression();
        }
        if class_info.requires_brand() {
            class_scope.declare_brand_variable(self.ast_value_factory(), IsStaticFlag::NotStatic, NO_SOURCE_POSITION);
        }
        if class_scope.needs_home_object() {
            class_info.home_object_variable = class_scope.declare_home_object_variable(self.ast_value_factory());
            class_info.static_home_object_variable =
                class_scope.declare_static_home_object_variable(self.ast_value_factory());
        }
        let should_save_class_variable = class_scope.should_save_class_variable();
        if !class_info.is_anonymous() || should_save_class_variable {
            self.impl_().declare_class_variable(class_scope, name, class_info.p(), class_token_pos);
            if should_save_class_variable {
                class_scope.class_variable().set_is_used();
                class_scope.class_variable().force_context_allocation();
                // Static brand checks elide the hole check and can observe `the_hole`
                // before the class is initialized. Mark as assigned so `the_hole` is not
                // propagated across initialization.
                class_scope.class_variable().set_maybe_assigned();
            }
        }
        self.impl_().rewrite_class_literal(class_scope, name, class_info.p(), class_token_pos)
    }

    pub unsafe fn parse_class_literal_body(
        &self,
        class_info: Ptr<ClassInfoParser>,
        name: Ptr<AstRawString>,
        class_token_pos: i32,
        end_token: TokenValue,
    ) {
        let has_extends = !Parser::is_null(class_info.extends);
        // 3 reserved arguments: class_boilerplate, constructor, super_class
        let mut expected_define_class_args: i32 = 3;
        while self.peek() != end_token {
            if self.check(TokenValue::Semicolon) {
                continue;
            }
            // Other threads may be ahead with the next methods.
            let skipped_methods = Parser::skip_methods_of_other_threads(
                Code::MAX_ARGUMENTS.wrapping_sub(expected_define_class_args),
                has_extends,
            );
            if skipped_methods != 0 {
                expected_define_class_args = expected_define_class_args.wrapping_add(skipped_methods);
                continue;
            }
            // Either we're parsing a `static { }` initialization block or a property.
            if matches!(self.peek(), TokenValue::Static) && matches!(self.peek_ahead(), TokenValue::LeftBrace) {
                let static_block = self.parse_class_static_block::<_, _, _, _, Ptr<Block>>(class_info);
                self.impl_().add_class_static_block(static_block, class_info);
                continue;
            }
            let _fni_state = rt::scoped(FuncNameInferrerState::new(self.fni.p()));
            // If we haven't seen the constructor yet, it potentially is the next
            // property.
            let mut is_constructor = !class_info.has_seen_constructor;
            rt::scoped!(ParsePropertyInfo<Parser, ParserTypesParser, Ptr<AstRawString>>, prop_info = ParsePropertyInfo::<Parser, ParserTypesParser, Ptr<AstRawString>>::new(self.p(), Ptr::null()));
            prop_info.position = PropertyPosition::ClassLiteral;
            let property = self.parse_class_property_definition(class_info, prop_info.p(), has_extends);
            if self.has_error() {
                return;
            }
            let property_kind = self.class_property_kind_for(prop_info.kind);
            if !class_info.has_static_computed_names() && prop_info.is_static && prop_info.is_computed_name {
                class_info.set_has_static_computed_names(true);
            }
            is_constructor &= class_info.has_seen_constructor;
            let is_field = matches!(property_kind, ClassLiteralPropertyKind::FIELD);
            if prop_info.is_private {
                // DCHECK(!is_constructor);
                class_info.set_requires_brand(class_info.requires_brand() | (!is_field && !prop_info.is_static));
                class_info.set_has_static_private_methods_or_accessors(
                    class_info.has_static_private_methods_or_accessors() | (prop_info.is_static && !is_field),
                );
                self.impl_().declare_private_class_member(
                    self.scope().as_class_scope_mut(),
                    prop_info.name,
                    property,
                    property_kind,
                    prop_info.is_static,
                    class_info,
                );
                self.impl_().infer_function_name();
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
                self.impl_().report_message_at_parser(
                    ScannerLocation::with_beg_pos(class_token_pos, self.position()),
                    MessageTemplate::TooManyArguments,
                );
                return;
            }
            if is_field {
                // DCHECK(!prop_info.is_private);
                // If we're reparsing, we might not have a class scope. We only need a
                // class scope if we have a computed name though, and in that case we're
                // certain that the current scope must be a class scope.
                let mut class_scope: Ptr<ClassScope> = Ptr::null();
                if prop_info.is_computed_name {
                    class_info.m().computed_field_count = class_info.computed_field_count.wrapping_add(1);
                    class_scope = self.scope().as_class_scope_mut();
                }
                self.impl_().declare_public_class_field(
                    class_scope,
                    property,
                    prop_info.is_static,
                    prop_info.is_computed_name,
                    class_info,
                );
                self.impl_().infer_function_name();
                continue;
            }
            if matches!(property_kind, ClassLiteralPropertyKind::AUTO_ACCESSOR) {
                // Private auto-accessors are handled above with the other private
                // properties.
                // DCHECK(!prop_info.is_private);
                self.impl_().add_instance_field_or_static_element(property, class_info, prop_info.is_static);
            }
            self.impl_().declare_public_class_method(name, property, is_constructor, class_info);
            self.impl_().infer_function_name();
        }
        if matches!(end_token, TokenValue::RightBrace) {
            self.check_strict_octal_literal(self.scope().start_position(), self.peek_end_position());
        }
        self.expect(end_token);
        self.scope().set_end_position(self.end_position());
    }

    pub unsafe fn parse_async_function_literal(&self) -> Ptr<Expression> {
        // AsyncFunctionLiteral ::
        //   async [no LineTerminator here] function ( FormalParameters[Await] )
        //       { AsyncFunctionBody }
        //
        //   async [no LineTerminator here] function BindingIdentifier[Await]
        //       ( FormalParameters[Await] ) { AsyncFunctionBody }
        // DCHECK_EQ(scanner()->current_token(), Token::Async);
        let pos = self.position();
        self.consume(TokenValue::Function);
        let mut name: Ptr<AstRawString> = Ptr::null();
        let mut syntax_kind = FunctionSyntaxKind::AnonymousExpression;
        let flags = ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsAsync);
        if self.check(TokenValue::Mul) {
            flags.bitor_assign(ParseFunctionFlag::IsGenerator);
        }
        let kind = self.function_kind_for(flags);
        let is_strict_reserved = Token::is_strict_reserved_word(self.peek());
        if self.impl_().parsing_dynamic_function_declaration() {
            // We don't want dynamic functions to actually declare their name
            // "anonymous". We just want that name in the toString().

            // Consuming token we did not peek yet, which could lead to a Illegal token
            // in the case of a stackoverflow.
            self.consume(TokenValue::Identifier);
        // DCHECK_IMPLIES(!has_error(), scanner()->current_symbol(ast_value_factory()) ==
        //     ast_value_factory()->anonymous_string());
        } else if self.peek_any_identifier() {
            syntax_kind = FunctionSyntaxKind::NamedExpression;
            name = self.parse_identifier_with_function_kind(kind);
        }
        let result = self.impl_().parse_function_literal(
            name,
            *self.scanner().location(),
            if is_strict_reserved {
                FunctionNameValidity::FunctionNameIsStrictReserved
            } else {
                FunctionNameValidity::FunctionNameValidityUnknown
            },
            kind,
            pos,
            syntax_kind,
            self.language_mode(),
            Ptr::null(),
        );
        if Parser::is_null(result) {
            return self.impl_().failure_expression();
        }
        result.cast()
    }

    pub unsafe fn parse_template_literal(&self, tag: Ptr<Expression>, start: i32, tagged: bool) -> Ptr<Expression> {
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
        // DCHECK(peek() == Token::TemplateSpan || peek() == Token::TemplateTail);
        if tagged {
            // TaggedTemplate expressions prevent the eval compilation cache from being
            // used. This flag is only used if an eval is being parsed.
            self.set_allow_eval_cache(false);
        }
        let forbid_illegal_escapes = !tagged;
        // If we reach a TemplateTail first, we are parsing a NoSubstitutionTemplate.
        // In this case we may simply consume the token and build a template with a
        // single TemplateSpan and no expressions.
        if matches!(self.peek(), TokenValue::TemplateTail) {
            self.consume(TokenValue::TemplateTail);
            let mut pos = self.position();
            let mut ts = self.impl_().open_template_literal(pos);
            let mut is_valid = self.check_template_escapes(forbid_illegal_escapes);
            self.impl_().add_template_span(ts.p(), is_valid, true);
            return self.impl_().close_template_literal(ts.p(), start, tag);
        }
        self.consume(TokenValue::TemplateSpan);
        let mut pos = self.position();
        let mut ts = self.impl_().open_template_literal(pos);
        let mut is_valid = self.check_template_escapes(forbid_illegal_escapes);
        self.impl_().add_template_span(ts.p(), is_valid, false);
        let mut next = TokenValue::TemplateSpan;
        // If we open with a TemplateSpan, we must scan the subsequent expression,
        // and repeat if the following token is a TemplateSpan as well (in this
        // case, representing a TemplateMiddle).
        let mut arguments_count: i32 = 1; // For `template_object`
        loop {
            next = self.peek();
            let expr_pos = self.peek_position();
            let expression = self.parse_expression::<Ptr<Expression>>();
            arguments_count = arguments_count.wrapping_add(1);
            // receiver
            if tagged && arguments_count.wrapping_add(1) > Code::MAX_ARGUMENTS {
                self.impl_().report_message_at_parser(
                    ScannerLocation::with_beg_pos(expr_pos, self.peek_position()),
                    MessageTemplate::TooManyArguments,
                );
                return self.impl_().failure_expression();
            }
            self.impl_().add_template_expression(ts.p(), expression);
            if !matches!(self.peek(), TokenValue::RightBrace) {
                self.impl_().report_message_at_parser(
                    ScannerLocation::with_beg_pos(expr_pos, self.peek_position()),
                    MessageTemplate::UnterminatedTemplateExpr,
                );
                return self.impl_().failure_expression();
            }
            // If we didn't die parsing that expression, our next token should be a
            // TemplateSpan or TemplateTail.
            next = self.scanner().scan_template_continuation();
            self.next();
            pos = self.position();
            is_valid = self.check_template_escapes(forbid_illegal_escapes);
            self.impl_().add_template_span(ts.p(), is_valid, matches!(next, TokenValue::TemplateTail));
            if !matches!(next, TokenValue::TemplateSpan) {
                break;
            }
        }
        // DCHECK_IMPLIES(!has_error(), next == Token::TemplateTail);
        // Once we've reached a TemplateTail, we can close the TemplateLiteral.
        self.impl_().close_template_literal(ts.p(), start, tag)
    }

    /// Checks if the expression is a valid reference expression (e.g., on the
    /// left-hand side of assignments). Although ruled out by ECMA as early errors,
    /// we allow calls for web compatibility and rewrite them to a runtime throw.
    /// Modern language features can be exempted from this hack by passing
    /// early_error = true.
    pub unsafe fn rewrite_invalid_reference_expression(
        &self,
        expression: Ptr<Expression>,
        beg_pos: i32,
        end_pos: i32,
        message: MessageTemplate,
        early_error: bool,
    ) -> Ptr<Expression> {
        // DCHECK(!is_valid_reference_expression(expression));
        if Parser::is_identifier(expression) {
            // DCHECK(is_strict(language_mode()));
            // DCHECK(impl()->is_eval_or_arguments(impl()->as_identifier(expression)));
            self.report_message_at_parser(
                ScannerLocation::with_beg_pos(beg_pos, end_pos),
                MessageTemplate::StrictEvalArguments,
            );
            return self.impl_().failure_expression();
        }
        if expression.is_call()
            && !expression.as_call().is_tagged_template()
            && !early_error
            && is_sloppy(self.language_mode())
        {
            self.expression_scope().record_pattern_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(Ptr::to(&mut ScannerLocation::with_beg_pos(beg_pos, end_pos)), MessageTemplate::InvalidDestructuringTarget);
            // If it is a call, make it a runtime error for legacy web compatibility.
            // Bug: https://bugs.chromium.org/p/v8/issues/detail?id=4480
            // Rewrite `expr' to `expr[throw reference_error]'.
            self.impl_().count_usage(UseCounterFeature::AssigmentExpressionLHSIsCallInSloppy);
            let error = self.impl_().new_throw_reference_error(message, beg_pos);
            return self.factory().new_property(expression, error, beg_pos, false).cast();
        }
        // Tagged templates and other modern language features (which pass early_error
        // = true) are exempt from the web compatibility hack. Throw a regular early
        // error.
        self.report_message_at_parser(ScannerLocation::with_beg_pos(beg_pos, end_pos), message);
        self.impl_().failure_expression()
    }

    pub unsafe fn classify_parameter(&self, parameter: Ptr<AstRawString>, begin: i32, end: i32) {
        if self.impl_().is_eval_or_arguments(parameter) {
            self.expression_scope().record_strict_mode_parameter_error(
                Ptr::to(&mut ScannerLocation::with_beg_pos(begin, end)),
                MessageTemplate::StrictEvalArguments,
            );
        }
    }

    pub unsafe fn classify_arrow_parameter(
        &self,
        accumulation_scope: Ptr<AccumulationScope<ParserTypesParser, Parser>>,
        position: i32,
        parameter: Ptr<Expression>,
    ) {
        if parameter.is_parenthesized()
            || !(Parser::is_identifier(parameter) || parameter.is_pattern() || parameter.is_assignment())
        {
            accumulation_scope.validate_expression();
            self.expression_scope().record_declaration_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(Ptr::to(&mut ScannerLocation::with_beg_pos(position, self.end_position())), MessageTemplate::InvalidDestructuringTarget);
            return;
        }
        accumulation_scope.accumulate();
        if Parser::is_identifier(parameter) {
            self.classify_parameter(Parser::as_identifier(parameter), position, self.end_position());
        } else {
            self.expression_scope().record_non_simple_parameter();
        }
    }

    pub unsafe fn is_valid_reference_expression(&self, expression: Ptr<Expression>) -> bool {
        self.is_assignable_identifier(expression) || expression.is_property()
    }

    pub unsafe fn parse_possible_destructuring_sub_pattern(
        &self,
        scope: Ptr<AccumulationScope<ParserTypesParser, Parser>>,
    ) -> Ptr<Expression> {
        if !scope.is_null() {
            scope.accumulate();
        }
        let begin = self.peek_position();
        let _accept_in_scope = rt::scoped(AcceptINScopeParser::new(self.p(), true));
        let variable_index = self.expression_scope().variable_list_length();
        let result = self.parse_assignment_expression_cover_grammar();
        // Parenthesized identifiers and property references are allowed as part of
        // a larger assignment pattern, even though parenthesized patterns
        // themselves are not allowed, e.g., "[(x)] = []". Only accumulate
        // assignment pattern errors if the parsed expression is more complex.
        if Parser::is_identifier(result) {
            if result.is_parenthesized() {
                self.expression_scope().record_declaration_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(Ptr::to(&mut ScannerLocation::with_beg_pos(begin, self.end_position())), MessageTemplate::InvalidDestructuringTarget);
            }
            if !self.is_assignable_identifier(result) {
                self.expression_scope().record_pattern_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(Ptr::to(&mut ScannerLocation::with_beg_pos(begin, self.end_position())), MessageTemplate::StrictEvalArguments);
            }
            let identifier = Parser::as_identifier(result);
            self.classify_parameter(identifier, begin, self.end_position());
        } else if result.is_property() {
            self.expression_scope().record_declaration_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(Ptr::to(&mut ScannerLocation::with_beg_pos(begin, self.end_position())), MessageTemplate::InvalidPropertyBindingPattern);
            if !scope.is_null() {
                scope.validate_expression();
            }
            self.expression_scope().discard_variables_since::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(variable_index);
        } else if result.is_parenthesized() || (!result.is_pattern() && !result.is_assignment()) {
            if !scope.is_null() {
                scope.validate_expression();
            }
            self.expression_scope().record_pattern_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(Ptr::to(&mut ScannerLocation::with_beg_pos(begin, self.end_position())), MessageTemplate::InvalidDestructuringTarget);
        }
        result
    }

    /// Magical syntax support.
    pub unsafe fn parse_v8_intrinsic(&self) -> Ptr<Expression> {
        // CallRuntime ::
        //   '%' Identifier Arguments

        let pos = self.peek_position();
        self.consume(TokenValue::Mod);
        // Allow "eval" or "arguments" for backward compatibility.
        let name = self.parse_identifier();
        if !matches!(self.peek(), TokenValue::LeftParen) {
            self.impl_().report_unexpected_token(self.peek());
            return self.impl_().failure_expression();
        }
        let mut has_spread = false;
        rt::scoped!(ScopedList<Ptr<Expression>>, args = <ScopedList<Ptr<Expression>>>::new(self.pointer_buffer()));
        self.parse_arguments(args.p(), has_spread.p(), ParsingArrowHeadFlag::CertainlyNotArrowHead);
        if has_spread {
            self.report_message_at_parser(
                ScannerLocation::with_beg_pos(pos, self.position()),
                MessageTemplate::IntrinsicWithSpread,
            );
            return self.impl_().failure_expression();
        }
        self.impl_().new_v8_intrinsic(name, args.p(), pos)
    }

    /// TODO(nikolaos, marja): The first argument should not really be passed
    /// by value. The method is expected to add the parsed statements to the
    /// list. This works because in the case of the parser, StatementListT is
    /// a pointer whereas the preparser does not really modify the body.
    #[inline(always)]
    pub unsafe fn parse_statement_list(&self, body: Ptr<ScopedList<Ptr<Statement>>>, end_token: TokenValue) {
        // StatementList ::
        //   (StatementListItem)* <end_token>
        // DCHECK_NOT_NULL(body);
        while matches!(self.peek(), TokenValue::String) {
            let mut use_strict = false;
            let token_loc = *self.scanner().peek_location();
            if self.scanner().next_literal_exactly_equals(Ptr::new(rt::literal(b"use strict\0"))) {
                use_strict = true;
            }
            let stat = self.parse_statement_list_item::<Ptr<Statement>>();
            if Parser::is_null(stat) {
                return;
            }
            (*body).add(stat);
            if !self.impl_().is_string_literal(stat, Ptr::null()) {
                break;
            }
            if use_strict {
                // Directive "use strict" (ES5 14.1).
                self.raise_language_mode(LanguageMode::Strict);
                if !self.scope().has_simple_parameters() {
                    // TC39 deemed "use strict" directives to be an error when occurring
                    // in the body of a function with non-simple parameter list, on
                    // 29/7/2015. See:
                    // https://github.com/tc39/notes/blob/main/meetings/2015-07/july-29.md#conclusionresolution
                    self.impl_().report_message_at_i8::<11>(
                        token_loc,
                        MessageTemplate::IllegalLanguageModeDirective,
                        Ptr::new(rt::literal(b"use strict\0")),
                    );
                    return;
                }
            } else {
                // Possibly an unknown directive.
                // Should not change mode, but will increment usage counters
                // as appropriate. Ditto usages below.
                self.raise_language_mode(LanguageMode::Sloppy);
            }
        }
        while self.peek() != end_token {
            let stat = self.parse_statement_list_item::<Ptr<Statement>>();
            if Parser::is_null(stat) {
                return;
            }
            if stat.is_empty_statement() {
                continue;
            }
            (*body).add(stat);
        }
    }

    pub unsafe fn parse_statement_with_allow_function(
        &self,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        allow_function: AllowLabelledFunctionStatement,
    ) -> Ptr<Statement> {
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
        // DCHECK_IMPLIES(labels == nullptr, own_labels == nullptr);
        // Note: Since labels can only be used by 'break' and 'continue'
        // statements, which themselves are only valid within blocks,
        // iterations or 'switch' statements (i.e., BreakableStatements),
        // labels can be simply ignored in all other cases; except for
        // trivial labeled break statements 'label: break label' which is
        // parsed into an empty statement.
        let on = self.peek();
        match on {
            TokenValue::LeftBrace => self.parse_block::<Ptr<Block>>(labels).base.base.p(),
            TokenValue::Semicolon => {
                self.next();
                self.factory().empty_statement().cast()
            }
            TokenValue::If => self.parse_if_statement(labels),
            TokenValue::Do => self.parse_do_while_statement(labels, own_labels),
            TokenValue::While => self.parse_while_statement(labels, own_labels),
            TokenValue::For => {
                if self.is_await_allowed() && matches!(self.peek_ahead(), TokenValue::Await) {
                    return self.parse_for_await_statement(labels, own_labels);
                }
                self.parse_for_statement(labels, own_labels)
            }
            TokenValue::Continue => self.parse_continue_statement(),
            TokenValue::Break => self.parse_break_statement(labels),
            TokenValue::Return => self.parse_return_statement(),
            TokenValue::Throw => self.parse_throw_statement(),
            TokenValue::Try => {
                // It is somewhat complicated to have labels on try-statements.
                // When breaking out of a try-finally statement, one must take
                // great care not to treat it as a fall-through. It is much easier
                // just to wrap the entire try-statement in a statement block and
                // put the labels there.
                if labels.is_null() {
                    return self.parse_try_statement();
                }
                rt::scoped!(
                    ScopedList<Ptr<Statement>>,
                    statements = <ScopedList<Ptr<Statement>>>::new(self.pointer_buffer())
                );
                let result = self.factory().new_block_bool(false, true);
                rt::object!(ParserBaseTarget<Parser, Ptr<BreakableStatement>>, target = ParserBaseTarget::<Parser, Ptr<BreakableStatement>>::construct::<FuncNameInferrer, AstNodeFactory, ParserTypesParser, ParserFormalParameters>(self.p(), result.cast(), labels, Ptr::null(), TargetType::TARGET_FOR_NAMED_ONLY));
                let statement = self.parse_try_statement();
                statements.add(statement);
                result.initialize_statements(statements.p(), self.zone());
                result.base.base.p()
            }
            TokenValue::With => self.parse_with_statement(labels),
            TokenValue::Switch => self.parse_switch_statement(labels),
            TokenValue::Function => {
                // FunctionDeclaration only allowed as a StatementListItem, not in
                // an arbitrary Statement position. Exceptions such as
                // https://tc39.es/ecma262/#sec-functiondeclarations-in-ifstatement-statement-clauses
                // are handled by calling parse_scoped_statement rather than
                // ParseStatement directly.
                self.impl_().report_message_at_parser(
                    *self.scanner().peek_location(),
                    if is_strict(self.language_mode()) {
                        MessageTemplate::StrictFunction
                    } else {
                        MessageTemplate::SloppyFunction
                    },
                );
                Ptr::null()
            }
            TokenValue::Debugger => self.parse_debugger_statement(),
            TokenValue::Var => self.parse_variable_statement(VariableDeclarationContext::Statement, Ptr::null()),
            _ => {
                if on == TokenValue::Async {
                    if !self.impl_().has_checked_syntax()
                        && !self.scanner().has_line_terminator_after_next()
                        && matches!(self.peek_ahead(), TokenValue::Function)
                    {
                        self.impl_().report_message_at_parser(
                            *self.scanner().peek_location(),
                            MessageTemplate::AsyncFunctionInSingleStatementContext,
                        );
                        return Ptr::null();
                    }
                }
                self.parse_expression_or_labelled_statement(labels, own_labels, allow_function)
            }
        }
    }

    pub unsafe fn parse_block_with_block_scope(
        &self,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        block_scope: Ptr<Scope>,
    ) -> Ptr<Block> {
        // Block ::
        //   '{' StatementList '}'

        // Parse the statements and collect escaping labels.
        let body = self.factory().new_block_bool(false, !labels.is_null());
        rt::scoped!(ScopedList<Ptr<Statement>>, statements = <ScopedList<Ptr<Statement>>>::new(self.pointer_buffer()));
        self.check_stack_overflow();
        {
            let _block_state = rt::scoped(ParserBaseBlockState::<Parser>::new(self.scope.p(), block_scope));
            self.scope().set_start_position(self.peek_position());
            rt::object!(ParserBaseTarget<Parser, Ptr<BreakableStatement>>, target = ParserBaseTarget::<Parser, Ptr<BreakableStatement>>::construct::<FuncNameInferrer, AstNodeFactory, ParserTypesParser, ParserFormalParameters>(self.p(), body.cast(), labels, Ptr::null(), TargetType::TARGET_FOR_NAMED_ONLY));
            self.expect(TokenValue::LeftBrace);
            while !matches!(self.peek(), TokenValue::RightBrace) {
                let stat = self.parse_statement_list_item::<Ptr<Statement>>();
                if Parser::is_null(stat) {
                    return body;
                }
                if stat.is_empty_statement() {
                    continue;
                }
                statements.add(stat);
            }
            self.expect(TokenValue::RightBrace);
            let end_pos = self.end_position();
            self.scope().set_end_position(end_pos);
            self.impl_().record_block_source_range(body, end_pos);
            body.set_scope(self.scope().finalize_block_scope());
        }
        body.initialize_statements(statements.p(), self.zone());
        body
    }

    /// Parse a SubStatement in strict mode, or with an extra block scope in
    /// sloppy mode to handle
    /// https://tc39.es/ecma262/#sec-functiondeclarations-in-ifstatement-statement-clauses
    pub unsafe fn parse_scoped_statement(&self, labels: Ptr<ZoneList<Ptr<AstRawString>>>) -> Ptr<Statement> {
        if is_strict(self.language_mode()) || !matches!(self.peek(), TokenValue::Function) {
            self.parse_statement(labels, Ptr::null())
        } else {
            // Make a block around the statement for a lexical binding
            // is introduced by a FunctionDeclaration.
            let _block_state = rt::scoped(ParserBaseBlockState::<Parser>::with_zone(self.zone(), self.scope.p()));
            self.scope().set_start_position(self.scanner().location().beg_pos);
            let block = self.factory().new_block(1, false);
            let body = self.parse_function_declaration();
            (*block.statements()).add_2(body, self.zone());
            self.scope().set_end_position(self.end_position());
            block.set_scope(self.scope().finalize_block_scope());
            block.base.base.p()
        }
    }

    pub unsafe fn parse_variable_statement(
        &self,
        var_context: VariableDeclarationContext,
        names: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) -> Ptr<Statement> {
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

        rt::scoped!(DeclarationParsingResult<Parser, Ptr<Expression>>, parsing_result = DeclarationParsingResult::<Parser, Ptr<Expression>>::new());
        self.parse_variable_declarations(var_context, parsing_result.p(), names);
        self.expect_semicolon();
        self.impl_().build_initialization_block(parsing_result.p())
    }

    pub unsafe fn parse_debugger_statement(&self) -> Ptr<Statement> {
        // In ECMA-262 'debugger' is defined as a reserved keyword. In some browser
        // contexts this is used as a statement which invokes the debugger as i a
        // break point is present.
        // DebuggerStatement ::
        //   'debugger' ';'

        let pos = self.peek_position();
        self.consume(TokenValue::Debugger);
        self.expect_semicolon();
        self.factory().new_debugger_statement(pos).cast()
    }

    pub unsafe fn parse_expression_or_labelled_statement(
        &self,
        mut labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        mut own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        allow_function: AllowLabelledFunctionStatement,
    ) -> Ptr<Statement> {
        // ExpressionStatement | LabelledStatement ::
        //   Expression ';'
        //   Identifier ':' Statement
        //
        // ExpressionStatement[Yield] :
        //   [lookahead notin {{, function, class, let [}] Expression[In, ?Yield] ;

        let pos = self.peek_position();
        match self.peek() {
            TokenValue::Function | TokenValue::LeftBrace => {
                // Always handled by the callers.
                unreachable!();
            }
            TokenValue::Class => {
                self.report_unexpected_token(self.next());
                return Ptr::null();
            }
            TokenValue::Let => 'switch: {
                let next_next = self.peek_ahead();
                // "let" followed by either "[", "{" or an identifier means a lexical
                // declaration, which should not appear here.
                // However, ASI may insert a line break before an identifier or a brace.
                if !matches!(next_next, TokenValue::LeftBracket)
                    && (!matches!(next_next, TokenValue::LeftBrace | TokenValue::Identifier)
                        || self.scanner.has_line_terminator_after_next())
                {
                    break 'switch;
                }
                self.impl_().report_message_at_parser(
                    *self.scanner().peek_location(),
                    MessageTemplate::UnexpectedLexicalDeclaration,
                );
                return Ptr::null();
            }
            _ => {}
        }
        let starts_with_identifier = self.peek_any_identifier();
        let expr: Ptr<Expression>;
        {
            // Effectively inlines parse_expression, so potential labels can be extracted
            // from expression_scope.
            rt::object!(ExpressionParsingScope<ParserTypesParser, Parser>, expression_scope = ExpressionParsingScope::<ParserTypesParser, Parser>::construct::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(self.impl_(), ExpressionScopeScopeType::Expression));
            let _scope = rt::scoped(AcceptINScopeParser::new(self.p(), true));
            expr = self.parse_expression_cover_grammar();
            expression_scope.validate_expression();
            if matches!(self.peek(), TokenValue::Colon) && starts_with_identifier && Parser::is_identifier(expr) {
                // The whole expression was a single identifier, and not, e.g.,
                // something starting with an identifier or a parenthesized identifier.
                // DCHECK_EQ(expression_scope.variable_list()->length(), 1);
                let label = expression_scope.variable_list().at_mut(0).first;
                self.impl_().declare_label(labels.p(), own_labels.p(), label.raw_name());
                // Remove the "ghost" variable that turned out to be a label from the top
                // scope. This way, we don't try to resolve it during the scope
                // processing.
                self.scope().delete_unresolved(label);
                self.consume(TokenValue::Colon);
                // https://tc39.es/ecma262/#sec-labelled-function-declarations Labelled
                // Function Declarations
                if matches!(self.peek(), TokenValue::Function)
                    && is_sloppy(self.language_mode())
                    && matches!(allow_function, AllowLabelledFunctionStatement::AllowLabelledFunctionStatement)
                {
                    return self.parse_function_declaration();
                }
                return self.parse_statement_with_allow_function(labels, own_labels, allow_function);
            }
        }
        // We allow a native function declaration if we're parsing the source for an
        // extension. A native function declaration starts with "native function"
        // with no line-terminator between the two words.
        if self.impl_().parsing_extension()
            && matches!(self.peek(), TokenValue::Function)
            && !self.scanner().has_line_terminator_before_next()
            && self.impl_().is_native(expr)
            && !self.scanner().literal_contains_escapes()
        {
            return self.parse_native_declaration();
        }
        // Parsed expression statement, followed by semicolon.
        self.expect_semicolon();
        if expr.is_failure_expression() {
            return Ptr::null();
        }
        self.factory().new_expression_statement(expr, pos).cast()
    }

    pub unsafe fn parse_if_statement(&self, labels: Ptr<ZoneList<Ptr<AstRawString>>>) -> Ptr<Statement> {
        // IfStatement ::
        //   'if' '(' Expression ')' Statement ('else' Statement)?

        let pos = self.peek_position();
        self.consume(TokenValue::If);
        self.expect(TokenValue::LeftParen);
        let condition = self.parse_expression::<Ptr<Expression>>();
        self.expect(TokenValue::RightParen);
        let mut then_range = SourceRange::new();
        let mut else_range = SourceRange::new();
        let then_statement: Ptr<Statement> = {
            let _range_scope = rt::scoped(SourceRangeScope::new(self.scanner(), then_range.p()));
            // Make a copy of {labels} to avoid conflicts with any
            // labels that may be applied to the else clause below.
            let labels_copy: Ptr<ZoneList<Ptr<AstRawString>>> = if labels.is_null() {
                labels
            } else {
                self.zone().make(ZoneList::<Ptr<AstRawString>>::with_other(labels, self.zone()))
            };
            self.parse_scoped_statement(labels_copy)
        };
        let else_statement: Ptr<Statement>;
        if self.check(TokenValue::Else) {
            else_statement = self.parse_scoped_statement(labels);
            else_range = SourceRange::continuation_of(then_range, self.end_position());
        } else {
            else_statement = self.factory().empty_statement().cast();
        }
        let stmt = self.factory().new_if_statement(condition, then_statement, else_statement, pos).cast::<Statement>();
        self.impl_().record_if_statement_source_range(stmt, then_range.p(), else_range.p());
        stmt
    }

    pub unsafe fn parse_continue_statement(&self) -> Ptr<Statement> {
        // ContinueStatement ::
        //   'continue' Identifier? ';'

        let pos = self.peek_position();
        self.consume(TokenValue::Continue);
        let mut label: Ptr<AstRawString> = Ptr::null();
        let tok = self.peek();
        if !self.scanner().has_line_terminator_before_next() && !Token::is_auto_semicolon(tok) {
            // ECMA allows "eval" or "arguments" as labels even in strict mode.
            label = self.parse_identifier();
        }
        let target = self.lookup_continue_target(label);
        if Parser::is_null(target) {
            // Illegal continue statement.
            let mut message = MessageTemplate::IllegalContinue;
            let breakable_target = self.lookup_break_target(label);
            if Parser::is_null(label) {
                message = MessageTemplate::NoIterationStatement;
            } else if Parser::is_null(breakable_target) {
                message = MessageTemplate::UnknownLabel;
            }
            self.report_message_message_template(message, label);
            return Ptr::null();
        }
        self.expect_semicolon();
        let stmt = self.factory().new_continue_statement(target, pos).base.base.p();
        self.impl_().record_jump_statement_source_range(stmt, self.end_position());
        stmt
    }

    pub unsafe fn parse_break_statement(&self, labels: Ptr<ZoneList<Ptr<AstRawString>>>) -> Ptr<Statement> {
        // BreakStatement ::
        //   'break' Identifier? ';'

        let pos = self.peek_position();
        self.consume(TokenValue::Break);
        let mut label: Ptr<AstRawString> = Ptr::null();
        let tok = self.peek();
        if !self.scanner().has_line_terminator_before_next() && !Token::is_auto_semicolon(tok) {
            // ECMA allows "eval" or "arguments" as labels even in strict mode.
            label = self.parse_identifier();
        }
        // Parse labeled break statements that target themselves into
        // empty statements, e.g. 'l1: l2: l3: break l2;'
        if !Parser::is_null(label)
            && self.impl_().contains_label(labels, self.impl_().get_raw_name_from_identifier(label))
        {
            self.expect_semicolon();
            return self.factory().empty_statement().cast();
        }
        let target = self.lookup_break_target(label);
        if Parser::is_null(target) {
            // Illegal break statement.
            let mut message = MessageTemplate::IllegalBreak;
            if !Parser::is_null(label) {
                message = MessageTemplate::UnknownLabel;
            }
            self.report_message_message_template(message, label);
            return Ptr::null();
        }
        self.expect_semicolon();
        let stmt = self.factory().new_break_statement(target, pos).base.base.p();
        self.impl_().record_jump_statement_source_range(stmt, self.end_position());
        stmt
    }

    pub unsafe fn parse_return_statement(&self) -> Ptr<Statement> {
        // ReturnStatement ::
        //   'return' [no line terminator] Expression? ';'

        // Consume the return token. It is necessary to do that before
        // reporting any errors on it, because of the way errors are
        // reported (underlining).
        self.consume(TokenValue::Return);
        let loc = *self.scanner().location();
        match self.get_declaration_scope().scope_type() {
            ScopeType::SCRIPT_SCOPE | ScopeType::REPL_MODE_SCOPE | ScopeType::EVAL_SCOPE | ScopeType::MODULE_SCOPE => {
                self.impl_().report_message_at_parser(loc, MessageTemplate::IllegalReturn);
                return Ptr::null();
            }
            ScopeType::BLOCK_SCOPE => {
                // Class static blocks disallow return. They are their own var scopes and
                // have a varblock scope.
                if is_class_static_initializer_function(self.function_state.kind()) {
                    self.impl_().report_message_at_parser(loc, MessageTemplate::IllegalReturn);
                    return Ptr::null();
                }
            }
            _ => {}
        }
        let tok = self.peek();
        let mut return_value: Ptr<Expression> = Ptr::null();
        if !self.scanner().has_line_terminator_before_next() && !Token::is_auto_semicolon(tok) {
            return_value = self.parse_expression::<Ptr<Expression>>();
        }
        self.expect_semicolon();
        let continuation_pos = self.end_position();
        let stmt = self.build_return_statement(return_value, loc.beg_pos, continuation_pos);
        self.impl_().record_jump_statement_source_range(stmt, self.end_position());
        stmt
    }

    pub unsafe fn parse_with_statement(&self, labels: Ptr<ZoneList<Ptr<AstRawString>>>) -> Ptr<Statement> {
        // WithStatement ::
        //   'with' '(' Expression ')' Statement

        self.consume(TokenValue::With);
        let pos = self.position();
        if is_strict(self.language_mode()) {
            self.report_message(MessageTemplate::StrictWith);
            return Ptr::null();
        }
        self.impl_().count_usage(UseCounterFeature::WithStatement);
        self.expect(TokenValue::LeftParen);
        let expr = self.parse_expression::<Ptr<Expression>>();
        self.expect(TokenValue::RightParen);
        let with_scope = self.new_scope(ScopeType::WITH_SCOPE);
        let body: Ptr<Statement>;
        {
            let _block_state = rt::scoped(ParserBaseBlockState::<Parser>::new(self.scope.p(), with_scope));
            with_scope.set_start_position(self.position());
            body = self.parse_statement(labels, Ptr::null());
            with_scope.set_end_position(self.end_position());
        }
        self.factory().new_with_statement(with_scope, expr, body, pos).cast()
    }

    pub unsafe fn parse_do_while_statement(
        &self,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) -> Ptr<Statement> {
        // DoStatement ::
        //   'do' Statement 'while' '(' Expression ')' ';'
        let _loop_scope = rt::scoped(FunctionStateLoopScope::new(self.function_state));
        let loop_ = self.factory().new_do_while_statement(self.peek_position());
        rt::object!(ParserBaseTarget<Parser, Ptr<BreakableStatement>>, target = ParserBaseTarget::<Parser, Ptr<BreakableStatement>>::construct::<FuncNameInferrer, AstNodeFactory, ParserTypesParser, ParserFormalParameters>(self.p(), loop_.base.base.p(), labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS));
        let mut body_range = SourceRange::new();
        self.consume(TokenValue::Do);
        self.check_stack_overflow();
        let body: Ptr<Statement> = {
            let _range_scope = rt::scoped(SourceRangeScope::new(self.scanner(), body_range.p()));
            self.parse_statement(Ptr::null(), Ptr::null())
        };
        self.expect(TokenValue::While);
        self.expect(TokenValue::LeftParen);
        let cond = self.parse_expression::<Ptr<Expression>>();
        self.expect(TokenValue::RightParen);
        // Allow do-statements to be terminated with and without
        // semi-colons. This allows code such as 'do;while(0)return' to
        // parse, which would not be the case if we had used the
        // expect_semicolon() functionality here.
        self.check(TokenValue::Semicolon);
        loop_.initialize(cond, body);
        self.impl_().record_iteration_statement_source_range(loop_.cast(), body_range.p());
        loop_.base.base.base.p()
    }

    pub unsafe fn parse_while_statement(
        &self,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) -> Ptr<Statement> {
        // WhileStatement ::
        //   'while' '(' Expression ')' Statement
        let _loop_scope = rt::scoped(FunctionStateLoopScope::new(self.function_state));
        let loop_ = self.factory().new_while_statement(self.peek_position());
        rt::object!(ParserBaseTarget<Parser, Ptr<BreakableStatement>>, target = ParserBaseTarget::<Parser, Ptr<BreakableStatement>>::construct::<FuncNameInferrer, AstNodeFactory, ParserTypesParser, ParserFormalParameters>(self.p(), loop_.base.base.p(), labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS));
        let mut body_range = SourceRange::new();
        self.consume(TokenValue::While);
        self.expect(TokenValue::LeftParen);
        let cond = self.parse_expression::<Ptr<Expression>>();
        self.expect(TokenValue::RightParen);
        let body: Ptr<Statement> = {
            let _range_scope = rt::scoped(SourceRangeScope::new(self.scanner(), body_range.p()));
            self.parse_statement(Ptr::null(), Ptr::null())
        };
        loop_.initialize(cond, body);
        self.impl_().record_iteration_statement_source_range(loop_.cast(), body_range.p());
        loop_.base.base.base.p()
    }

    pub unsafe fn parse_throw_statement(&self) -> Ptr<Statement> {
        // ThrowStatement ::
        //   'throw' Expression ';'

        self.consume(TokenValue::Throw);
        let pos = self.position();
        if self.scanner().has_line_terminator_before_next() {
            self.report_message(MessageTemplate::NewlineAfterThrow);
            return Ptr::null();
        }
        let exception = self.parse_expression::<Ptr<Expression>>();
        self.expect_semicolon();
        let stmt = self.impl_().new_throw_statement(exception, pos);
        self.impl_().record_throw_source_range(stmt, self.end_position());
        stmt
    }

    pub unsafe fn parse_switch_statement(&self, labels: Ptr<ZoneList<Ptr<AstRawString>>>) -> Ptr<Statement> {
        // SwitchStatement ::
        //   'switch' '(' Expression ')' '{' CaseClause* '}'
        // CaseClause ::
        //   'case' Expression ':' StatementList
        //   'default' ':' StatementList
        let switch_pos = self.peek_position();
        self.consume(TokenValue::Switch);
        self.expect(TokenValue::LeftParen);
        let tag = self.parse_expression::<Ptr<Expression>>();
        self.expect(TokenValue::RightParen);
        let switch_statement = self.factory().new_switch_statement(tag, switch_pos);
        let _cases_block_state = rt::scoped(ParserBaseBlockState::<Parser>::with_zone(self.zone(), self.scope.p()));
        self.scope().set_start_position(self.peek_position());
        self.scope().set_nonlinear();
        rt::object!(ParserBaseTarget<Parser, Ptr<BreakableStatement>>, target = ParserBaseTarget::<Parser, Ptr<BreakableStatement>>::construct::<FuncNameInferrer, AstNodeFactory, ParserTypesParser, ParserFormalParameters>(self.p(), switch_statement.cast(), labels, Ptr::null(), TargetType::TARGET_FOR_ANONYMOUS));
        let mut default_seen = false;
        self.expect(TokenValue::LeftBrace);
        while !matches!(self.peek(), TokenValue::RightBrace) {
            // An empty label indicates the default case.
            let mut label: Ptr<Expression> = Ptr::null();
            rt::scoped!(
                ScopedList<Ptr<Statement>>,
                statements = <ScopedList<Ptr<Statement>>>::new(self.pointer_buffer())
            );
            let mut clause_range = SourceRange::new();
            {
                let _range_scope = rt::scoped(SourceRangeScope::new(self.scanner(), clause_range.p()));
                if self.check(TokenValue::Case) {
                    label = self.parse_expression::<Ptr<Expression>>();
                } else {
                    self.expect(TokenValue::Default);
                    if default_seen {
                        self.report_message(MessageTemplate::MultipleDefaultsInSwitch);
                        return Ptr::null();
                    }
                    default_seen = true;
                }
                self.expect(TokenValue::Colon);
                while !matches!(self.peek(), TokenValue::Case)
                    && !matches!(self.peek(), TokenValue::Default)
                    && !matches!(self.peek(), TokenValue::RightBrace)
                {
                    let stat = self.parse_statement_list_item::<Ptr<Statement>>();
                    if Parser::is_null(stat) {
                        return stat;
                    }
                    if stat.is_empty_statement() {
                        continue;
                    }
                    statements.add(stat);
                }
            }
            let clause = self.factory().new_case_clause(label, statements.p());
            self.impl_().record_case_clause_source_range(clause, clause_range.p());
            (*switch_statement.cases()).add_2(clause, self.zone());
        }
        self.expect(TokenValue::RightBrace);
        let end_pos = self.end_position();
        self.scope().set_end_position(end_pos);
        self.impl_().record_switch_statement_source_range(switch_statement.base.base.p(), end_pos);
        let switch_scope = self.scope().finalize_block_scope();
        if !switch_scope.is_null() {
            // Switch scopes are nonlinear, so we need to set the initializer position
            // to MAX_INT and force hole initialization for lexical variables to
            // prevent hole checks and TDZ hole initialization from being elided.
            let range = switch_scope.locals();
            let begin = range.begin_mut();
            let end = range.end_mut();
            while !begin.eq(end) {
                let var = *begin.deref();
                var.set_initializer_position(MAX_INT);
                if matches!(var.initialization_flag(), InitializationFlag::NeedsInitialization) {
                    var.force_hole_initialization(ForceHoleInitializationFlag::HasHoleCheckUseInSameClosureScope);
                }
                begin.inc();
            }
            return self.impl_().rewrite_switch_statement(switch_statement, switch_scope);
        }
        switch_statement.base.base.p()
    }

    #[inline(always)]
    pub unsafe fn parse_try_statement(&self) -> Ptr<Statement> {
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

        self.consume(TokenValue::Try);
        let pos = self.position();
        let try_block = self.parse_block::<Ptr<Block>>(Ptr::null());
        let mut catch_info = CatchInfo::<Parser, Ptr<Expression>>::new(self.p());
        if !matches!(self.peek(), TokenValue::Catch) && !matches!(self.peek(), TokenValue::Finally) {
            self.report_message(MessageTemplate::NoCatchOrFinally);
            return Ptr::null();
        }
        let mut catch_range = SourceRange::new();
        let mut finally_range = SourceRange::new();
        let mut catch_block: Ptr<Block> = Ptr::null();
        {
            let _catch_range_scope = rt::scoped(SourceRangeScope::new(self.scanner(), catch_range.p()));
            if self.check(TokenValue::Catch) {
                let has_binding = self.check(TokenValue::LeftParen);
                if has_binding {
                    catch_info.scope = self.new_scope(ScopeType::CATCH_SCOPE);
                    catch_info.scope.set_start_position(self.position());
                    {
                        let _catch_block_state =
                            rt::scoped(ParserBaseBlockState::<Parser>::new(self.scope.p(), catch_info.scope));
                        rt::scoped!(
                            ScopedList<Ptr<Statement>>,
                            catch_statements = <ScopedList<Ptr<Statement>>>::new(self.pointer_buffer())
                        );
                        // Create a block scope to hold any lexical declarations created
                        // as part of destructuring the catch parameter.
                        let _catch_variable_block_state =
                            rt::scoped(ParserBaseBlockState::<Parser>::with_zone(self.zone(), self.scope.p()));
                        self.scope().set_start_position(self.peek_position());
                        if self.peek_any_identifier() {
                            let identifier = self.parse_non_restricted_identifier();
                            if self.has_error() {
                                return Ptr::null();
                            }
                            catch_info.variable =
                                self.impl_().declare_catch_variable_name(catch_info.scope, identifier);
                        } else {
                            catch_info.variable = catch_info
                                .scope
                                .declare_catch_variable_name(self.ast_value_factory().dot_catch_string());
                            let declaration_it = self.scope().declarations().end_mut();
                            rt::object!(VariableDeclarationParsingScope<ParserTypesParser, Parser>, destructuring = VariableDeclarationParsingScope::<ParserTypesParser, Parser>::construct::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(self.impl_(), VariableMode::Let, Ptr::null()));
                            catch_info.pattern = self.parse_binding_pattern();
                            let initializer_position = self.end_position();
                            let declaration_end = self.scope().declarations().end_mut();
                            while !declaration_it.eq(declaration_end) {
                                declaration_it.arrow().var().set_initializer_position(initializer_position);
                                declaration_it.inc();
                            }
                            if self.has_error() {
                                return Ptr::null();
                            }
                            catch_statements.add(self.impl_().rewrite_catch_pattern(catch_info.p()).base.base.p());
                        }
                        self.expect(TokenValue::RightParen);
                        let inner_block = self.parse_block::<Ptr<Block>>(Ptr::null());
                        catch_statements.add(inner_block.base.base.p());
                        // Check for `catch(e) { let e; }` and similar errors.
                        if !self.impl_().has_checked_syntax() {
                            let inner_scope = inner_block.scope();
                            if !inner_scope.is_null() {
                                let mut conflict: Ptr<AstRawString> = Ptr::null();
                                if Parser::is_null(catch_info.pattern) {
                                    let name = catch_info.variable.raw_name();
                                    if !inner_scope.lookup_local(name).is_null() {
                                        conflict = name;
                                    }
                                } else {
                                    conflict = inner_scope.find_variable_declared_in(self.scope(), VariableMode::Var);
                                }
                                if !conflict.is_null() {
                                    self.impl_().report_var_redeclaration_in(conflict, inner_scope);
                                }
                            }
                        }
                        self.scope().set_end_position(self.end_position());
                        catch_block = self.factory().new_block_bool_statement(false, catch_statements.p());
                        catch_block.set_scope(self.scope().finalize_block_scope());
                    }
                    catch_info.scope.set_end_position(self.end_position());
                } else {
                    catch_block = self.parse_block::<Ptr<Block>>(Ptr::null());
                }
            }
        }
        let mut finally_block: Ptr<Block> = Ptr::null();
        // DCHECK(has_error() || peek() == Token::Finally || !impl()->is_null(catch_block));
        {
            let _range_scope = rt::scoped(SourceRangeScope::new(self.scanner(), finally_range.p()));
            if self.check(TokenValue::Finally) {
                finally_block = self.parse_block::<Ptr<Block>>(Ptr::null());
            }
        }
        if self.has_error() {
            return Ptr::null();
        }
        self.impl_().rewrite_try_statement(
            try_block,
            catch_block,
            catch_range.p(),
            finally_block,
            finally_range.p(),
            catch_info.p(),
            pos,
        )
    }

    pub unsafe fn parse_for_statement(
        &self,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) -> Ptr<Statement> {
        // Either a standard for loop
        //   for (<init>; <cond>; <next>) { ... }
        // or a for-each loop
        //   for (<each> of|in <iterable>) { ... }
        //
        // We parse a declaration/expression after the 'for (' and then read the first
        // expression/declaration before we know if this is a for or a for-each.
        let _loop_scope = rt::scoped(FunctionStateLoopScope::new(self.function_state));
        let stmt_pos = self.peek_position();
        rt::scoped!(ForInfo<Parser, Ptr<Expression>>, for_info = ForInfo::<Parser, Ptr<Expression>>::new(self.p()));
        self.consume(TokenValue::For);
        self.expect(TokenValue::LeftParen);
        let starts_with_let = matches!(self.peek(), TokenValue::Let);
        let starts_with_using_or_await_using_keyword = self.if_starts_with_using_or_await_using_keyword();
        if matches!(self.peek(), TokenValue::Const)
            || (starts_with_let && self.is_next_let_keyword())
            || starts_with_using_or_await_using_keyword
        {
            // The initializer contains lexical declarations,
            // so create an in-between scope.
            let _for_state = rt::scoped(ParserBaseBlockState::<Parser>::with_zone(self.zone(), self.scope.p()));
            self.scope().set_start_position(self.position());
            // Also record whether inner functions or evals are found inside
            // this loop, as this information is used to simplify the desugaring
            // if none are found.
            let _recording_scope = rt::scoped(FunctionOrEvalRecordingScope::new(self.function_state));
            // Create an inner block scope which will be the parent scope of scopes
            // possibly created by parse_variable_declarations.
            let inner_block_scope = self.new_scope(ScopeType::BLOCK_SCOPE);
            inner_block_scope.set_start_position(self.end_position());
            {
                let _inner_state = rt::scoped(ParserBaseBlockState::<Parser>::new(self.scope.p(), inner_block_scope));
                self.parse_variable_declarations(
                    VariableDeclarationContext::ForStatement,
                    for_info.parsing_result.p(),
                    for_info.bound_names.p(),
                );
            }
            // DCHECK(is_lexical_variable_mode(for_info.parsing_result.descriptor.mode));
            for_info.position = self.position();
            if self.check_in_or_of(for_info.mode.p()) {
                self.scope().set_is_hidden();
                if starts_with_using_or_await_using_keyword && matches!(for_info.mode, VisitMode::ENUMERATE) {
                    self.impl_()
                        .report_message_at_parser(*self.scanner().location(), MessageTemplate::InvalidUsingInForInLoop);
                }
                return self.parse_for_each_statement_with_declarations(
                    stmt_pos,
                    for_info.p(),
                    labels,
                    own_labels,
                    inner_block_scope,
                );
            }
            self.expect(TokenValue::Semicolon);
            // Parse the remaining code in the inner block scope since the declaration
            // above was parsed there. We'll finalize the unnecessary outer block scope
            // after parsing the rest of the loop.
            let result: Ptr<Statement> = {
                let _inner_state = rt::scoped(ParserBaseBlockState::<Parser>::new(self.scope.p(), inner_block_scope));
                let mut init = self.impl_().build_initialization_block(for_info.parsing_result.p());
                self.parse_standard_for_loop_with_lexical_declarations(stmt_pos, init, for_info.p(), labels, own_labels)
            };
            self.scope().finalize_block_scope();
            // DCHECK_NULL(finalized);
            return result;
        }
        let mut init: Ptr<Statement> = Ptr::null();
        if matches!(self.peek(), TokenValue::Var) {
            self.parse_variable_declarations(
                VariableDeclarationContext::ForStatement,
                for_info.parsing_result.p(),
                for_info.bound_names.p(),
            );
            // DCHECK_EQ(for_info.parsing_result.descriptor.mode, VariableMode::Var);
            for_info.position = self.position();
            if self.check_in_or_of(for_info.mode.p()) {
                return self.parse_for_each_statement_with_declarations(
                    stmt_pos,
                    for_info.p(),
                    labels,
                    own_labels,
                    self.scope(),
                );
            }
            init = self.impl_().build_initialization_block(for_info.parsing_result.p());
        } else if !matches!(self.peek(), TokenValue::Semicolon) {
            // The initializer does not contain declarations.
            let next_loc = *self.scanner().peek_location();
            let lhs_beg_pos = next_loc.beg_pos;
            let lhs_end_pos: i32;
            let is_for_each: bool;
            let mut expression: Ptr<Expression>;
            {
                rt::object!(ExpressionParsingScope<ParserTypesParser, Parser>, parsing_scope = ExpressionParsingScope::<ParserTypesParser, Parser>::construct::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(self.impl_(), ExpressionScopeScopeType::Expression));
                let _scope = rt::scoped(AcceptINScopeParser::new(self.p(), false));
                expression = self.parse_expression_cover_grammar();
                // `for (async of` is disallowed but `for (async.x of` is allowed, so
                // check if the token is Async after parsing the expression.
                let expression_is_async =
                    Parser::is_identifier(expression) && matches!(self.scanner().current_token(), TokenValue::Async);
                // Initializer is reference followed by in/of.
                lhs_end_pos = self.end_position();
                is_for_each = self.check_in_or_of(for_info.mode.p());
                if is_for_each {
                    if (starts_with_let || expression_is_async) && matches!(for_info.mode, VisitMode::ITERATE) {
                        self.impl_().report_message_at_parser(
                            next_loc,
                            if starts_with_let { MessageTemplate::ForOfLet } else { MessageTemplate::ForOfAsync },
                        );
                        return Ptr::null();
                    }
                    if expression.is_pattern() {
                        parsing_scope.validate_pattern_with_expression(expression, lhs_beg_pos, lhs_end_pos, 0);
                    } else {
                        expression = parsing_scope.validate_and_rewrite_reference(expression, lhs_beg_pos, lhs_end_pos);
                    }
                } else {
                    parsing_scope.validate_expression();
                }
            }
            if is_for_each {
                return self.parse_for_each_statement_without_declarations(
                    stmt_pos,
                    expression,
                    lhs_beg_pos,
                    lhs_end_pos,
                    for_info.p(),
                    labels,
                    own_labels,
                );
            }
            // Initializer is just an expression.
            init = self.factory().new_expression_statement(expression, lhs_beg_pos).cast();
        }
        self.expect(TokenValue::Semicolon);
        // Standard 'for' loop, we have parsed the initializer at this point.
        let mut cond: Ptr<Expression> = Ptr::null();
        let mut next: Ptr<Statement> = Ptr::null();
        let mut body: Ptr<Statement> = Ptr::null();
        let loop_ = self.parse_standard_for_loop(stmt_pos, labels, own_labels, cond.p(), next.p(), body.p());
        if self.has_error() {
            return Ptr::null();
        }
        loop_.initialize(init, cond, next, body);
        loop_.base.base.base.p()
    }

    pub unsafe fn parse_for_each_statement_with_declarations(
        &self,
        stmt_pos: i32,
        for_info: Ptr<ForInfo<Parser, Ptr<Expression>>>,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        inner_block_scope: Ptr<Scope>,
    ) -> Ptr<Statement> {
        // Just one declaration followed by in/of.
        if for_info.parsing_result.declarations.size() != 1 {
            self.impl_().report_message_at::<i8>(
                for_info.parsing_result.bindings_loc,
                MessageTemplate::ForInOfLoopMultiBindings,
                ForEachStatement::visit_mode_string(for_info.mode),
            );
            return Ptr::null();
        }
        if for_info.parsing_result.first_initializer_loc.is_valid()
            && (is_strict(self.language_mode())
                || matches!(for_info.mode, VisitMode::ITERATE)
                || is_lexical_variable_mode(for_info.parsing_result.descriptor.mode)
                || !Parser::is_identifier(for_info.parsing_result.declarations.index_mut(0).pattern))
        {
            self.impl_().report_message_at::<i8>(
                for_info.parsing_result.first_initializer_loc,
                MessageTemplate::ForInOfLoopInitializer,
                ForEachStatement::visit_mode_string(for_info.mode),
            );
            return Ptr::null();
        }
        let mut init_block = self.impl_().rewrite_for_var_in_legacy(for_info);
        let loop_ = self.factory().new_for_each_statement(for_info.mode, stmt_pos);
        rt::object!(ParserBaseTarget<Parser, Ptr<BreakableStatement>>, target = ParserBaseTarget::<Parser, Ptr<BreakableStatement>>::construct::<FuncNameInferrer, AstNodeFactory, ParserTypesParser, ParserFormalParameters>(self.p(), loop_.base.base.p(), labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS));
        let enumerable_block_scope = self.new_scope(ScopeType::BLOCK_SCOPE);
        enumerable_block_scope.set_start_position(self.position());
        enumerable_block_scope.set_is_hidden();
        let enumerable: Ptr<Expression> = {
            let _block_state = rt::scoped(ParserBaseBlockState::<Parser>::new(self.scope.p(), enumerable_block_scope));
            if matches!(for_info.mode, VisitMode::ITERATE) {
                self.parse_assignment_expression::<Ptr<Expression>>()
            } else {
                self.parse_expression::<Ptr<Expression>>()
            }
        };
        enumerable_block_scope.set_end_position(self.end_position());
        self.expect(TokenValue::RightParen);
        let mut each_variable: Ptr<Expression> = Ptr::null();
        let mut body_block: Ptr<Block> = Ptr::null();
        {
            let _block_state = rt::scoped(ParserBaseBlockState::<Parser>::new(self.scope.p(), inner_block_scope));
            let mut body_range = SourceRange::new();
            let body: Ptr<Statement> = {
                let _range_scope = rt::scoped(SourceRangeScope::new(self.scanner(), body_range.p()));
                self.parse_statement(Ptr::null(), Ptr::null())
            };
            self.impl_().record_iteration_statement_source_range(loop_.cast(), body_range.p());
            self.impl_().desugar_binding_in_for_each_statement(for_info, body_block.p(), each_variable.p());
            (*body_block.statements()).add_2(body, self.zone());
            if is_lexical_variable_mode(for_info.parsing_result.descriptor.mode) {
                self.scope().set_end_position(self.end_position());
                body_block.set_scope(self.scope().finalize_block_scope());
            }
        }
        loop_.initialize(each_variable, enumerable, body_block.base.base.p(), enumerable_block_scope);
        init_block = self.impl_().create_for_each_statement_tdz(init_block, for_info);
        // Parsed for-in loop w/ variable declarations.
        if !Parser::is_null(init_block) {
            (*init_block.statements()).add_2(loop_.base.base.base.p(), self.zone());
            if is_lexical_variable_mode(for_info.parsing_result.descriptor.mode) {
                self.scope().set_end_position(self.end_position());
                init_block.set_scope(self.scope().finalize_block_scope());
            }
            return init_block.base.base.p();
        }
        loop_.base.base.base.p()
    }

    pub unsafe fn parse_for_each_statement_without_declarations(
        &self,
        stmt_pos: i32,
        expression: Ptr<Expression>,
        lhs_beg_pos: i32,
        lhs_end_pos: i32,
        for_info: Ptr<ForInfo<Parser, Ptr<Expression>>>,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) -> Ptr<Statement> {
        let loop_ = self.factory().new_for_each_statement(for_info.mode, stmt_pos);
        rt::object!(ParserBaseTarget<Parser, Ptr<BreakableStatement>>, target = ParserBaseTarget::<Parser, Ptr<BreakableStatement>>::construct::<FuncNameInferrer, AstNodeFactory, ParserTypesParser, ParserFormalParameters>(self.p(), loop_.base.base.p(), labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS));
        let enumerable: Ptr<Expression> = if matches!(for_info.mode, VisitMode::ITERATE) {
            self.parse_assignment_expression::<Ptr<Expression>>()
        } else {
            self.parse_expression::<Ptr<Expression>>()
        };
        self.expect(TokenValue::RightParen);
        let mut body_range = SourceRange::new();
        let body: Ptr<Statement> = {
            let _range_scope = rt::scoped(SourceRangeScope::new(self.scanner(), body_range.p()));
            self.parse_statement(Ptr::null(), Ptr::null())
        };
        self.impl_().record_iteration_statement_source_range(loop_.cast(), body_range.p());
        if self.has_error() {
            return Ptr::null();
        }
        loop_.initialize(expression, enumerable, body, Ptr::null());
        loop_.base.base.base.p()
    }

    /// Same as the above, but handles those cases where <init> is a
    /// lexical variable declaration.
    pub unsafe fn parse_standard_for_loop_with_lexical_declarations(
        &self,
        stmt_pos: i32,
        init: Ptr<Statement>,
        for_info: Ptr<ForInfo<Parser, Ptr<Expression>>>,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) -> Ptr<Statement> {
        // The condition and the next statement of the for loop must be parsed
        // in a new scope when desugaring per-iteration let bindings.
        let is_let_with_bound_names =
            matches!(for_info.parsing_result.descriptor.mode, VariableMode::Let) && for_info.bound_names.length() > 0;
        let mut inner_scope: Ptr<Scope> = Ptr::null();
        let mut cond: Ptr<Expression> = Ptr::null();
        let mut next: Ptr<Statement> = Ptr::null();
        let mut body: Ptr<Statement> = Ptr::null();
        let loop_: Ptr<ForStatement>;
        {
            rt::scoped!(
                optional<ParserBaseBlockState<Parser>, OptionalMoveBaseBlockState>,
                block_state = optional::<ParserBaseBlockState<Parser>, OptionalMoveBaseBlockState>::new()
            );
            if is_let_with_bound_names {
                inner_scope = self.new_scope(ScopeType::BLOCK_SCOPE);
                block_state
                    .emplace_with_2_args_2::<Ptr<Scope>, Ptr<Scope>>(Ptr::to(&mut self.scope.p()), inner_scope.p());
                self.scope().set_start_position(self.scanner().location().beg_pos);
            }
            loop_ = self.parse_standard_for_loop(stmt_pos, labels, own_labels, cond.p(), next.p(), body.p());
            if self.has_error() {
                return Ptr::null();
            }
            if is_let_with_bound_names {
                self.scope().set_end_position(self.end_position());
            }
        }
        self.scope().set_end_position(self.end_position());
        if is_let_with_bound_names {
            if self.function_state.contains_function_or_eval() {
                self.scope().set_is_hidden();
                return self.impl_().desugar_let_bindings_in_for_statement(
                    loop_,
                    init,
                    cond,
                    next,
                    body,
                    inner_scope,
                    for_info,
                );
            } else {
                inner_scope = inner_scope.finalize_block_scope();
                // DCHECK_NULL(inner_scope);
            }
        }
        let for_scope = self.scope().finalize_block_scope();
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
            // DCHECK(!impl()->is_null(init));
            let block = self.factory().new_block(2, false);
            (*block.statements()).add_2(init, self.zone());
            (*block.statements()).add_2(loop_.base.base.base.p(), self.zone());
            block.set_scope(for_scope);
            loop_.initialize(Ptr::null(), cond, next, body);
            return block.base.base.p();
        }
        loop_.initialize(init, cond, next, body);
        loop_.base.base.base.p()
    }

    /// Parse a C-style for loop: 'for (<init>; <cond>; <next>) { ... }'
    /// "for (<init>;" is assumed to have been parser already.
    pub unsafe fn parse_standard_for_loop(
        &self,
        stmt_pos: i32,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        cond: Ptr<Ptr<Expression>>,
        next: Ptr<Ptr<Statement>>,
        body: Ptr<Ptr<Statement>>,
    ) -> Ptr<ForStatement> {
        self.check_stack_overflow();
        let loop_ = self.factory().new_for_statement(stmt_pos);
        rt::object!(ParserBaseTarget<Parser, Ptr<BreakableStatement>>, target = ParserBaseTarget::<Parser, Ptr<BreakableStatement>>::construct::<FuncNameInferrer, AstNodeFactory, ParserTypesParser, ParserFormalParameters>(self.p(), loop_.base.base.p(), labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS));
        if !matches!(self.peek(), TokenValue::Semicolon) {
            *cond.m() = self.parse_expression::<Ptr<Expression>>();
        }
        self.expect(TokenValue::Semicolon);
        if !matches!(self.peek(), TokenValue::RightParen) {
            let exp = self.parse_expression::<Ptr<Expression>>();
            *next.m() = self.factory().new_expression_statement(exp, exp.position()).cast();
        }
        self.expect(TokenValue::RightParen);
        let mut body_range = SourceRange::new();
        {
            let _range_scope = rt::scoped(SourceRangeScope::new(self.scanner(), body_range.p()));
            *body.m() = self.parse_statement(Ptr::null(), Ptr::null());
        }
        self.impl_().record_iteration_statement_source_range(loop_.cast(), body_range.p());
        loop_
    }

    pub unsafe fn parse_for_await_statement(
        &self,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) -> Ptr<Statement> {
        // for await '(' ForDeclaration of AssignmentExpression ')'
        // DCHECK(is_await_allowed());
        let _loop_scope = rt::scoped(FunctionStateLoopScope::new(self.function_state));
        let stmt_pos = self.peek_position();
        rt::scoped!(ForInfo<Parser, Ptr<Expression>>, for_info = ForInfo::<Parser, Ptr<Expression>>::new(self.p()));
        for_info.mode = VisitMode::ITERATE;
        // Create an in-between scope for let-bound iteration variables.
        let _for_state = rt::scoped(ParserBaseBlockState::<Parser>::with_zone(self.zone(), self.scope.p()));
        self.expect(TokenValue::For);
        self.expect(TokenValue::Await);
        if self.scanner().literal_contains_escapes() {
            self.impl_().report_unexpected_token(TokenValue::EscapedKeyword);
            return Ptr::null();
        }
        self.expect(TokenValue::LeftParen);
        self.scope().set_start_position(self.position());
        self.scope().set_is_hidden();
        let loop_ = self.factory().new_for_of_statement(stmt_pos, IteratorType::Async);
        // Two suspends: one for next() and one for return()
        self.function_state.add_suspend();
        self.function_state.add_suspend();
        rt::object!(ParserBaseTarget<Parser, Ptr<BreakableStatement>>, target = ParserBaseTarget::<Parser, Ptr<BreakableStatement>>::construct::<FuncNameInferrer, AstNodeFactory, ParserTypesParser, ParserFormalParameters>(self.p(), loop_.base.base.base.p(), labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS));
        let mut each_variable: Ptr<Expression> = Ptr::null();
        let mut has_declarations = false;
        let inner_block_scope = self.new_scope(ScopeType::BLOCK_SCOPE);
        inner_block_scope.set_start_position(self.peek_position());
        let starts_with_let = matches!(self.peek(), TokenValue::Let);
        if matches!(self.peek(), TokenValue::Var)
            || matches!(self.peek(), TokenValue::Const)
            || (starts_with_let && self.is_next_let_keyword())
            || self.if_starts_with_using_or_await_using_keyword()
        {
            // The initializer contains declarations
            // 'for' 'await' '(' ForDeclaration 'of' AssignmentExpression ')'
            //     Statement
            // 'for' 'await' '(' 'var' ForBinding 'of' AssignmentExpression ')'
            //     Statement
            has_declarations = true;
            {
                let _inner_state = rt::scoped(ParserBaseBlockState::<Parser>::new(self.scope.p(), inner_block_scope));
                self.parse_variable_declarations(
                    VariableDeclarationContext::ForStatement,
                    for_info.parsing_result.p(),
                    for_info.bound_names.p(),
                );
            }
            for_info.position = self.position();
            // Only a single declaration is allowed in for-await-of loops
            if for_info.parsing_result.declarations.size() != 1 {
                self.impl_().report_message_at_i8::<13>(
                    for_info.parsing_result.bindings_loc,
                    MessageTemplate::ForInOfLoopMultiBindings,
                    Ptr::new(rt::literal(b"for-await-of\0")),
                );
                return Ptr::null();
            }
            // for-await-of's declarations do not permit initializers.
            if for_info.parsing_result.first_initializer_loc.is_valid() {
                self.impl_().report_message_at_i8::<13>(
                    for_info.parsing_result.first_initializer_loc,
                    MessageTemplate::ForInOfLoopInitializer,
                    Ptr::new(rt::literal(b"for-await-of\0")),
                );
                return Ptr::null();
            }
        } else {
            // The initializer does not contain declarations.
            // 'for' 'await' '(' LeftHandSideExpression 'of' AssignmentExpression ')'
            //     Statement
            if starts_with_let {
                self.impl_().report_message_at_parser(*self.scanner().peek_location(), MessageTemplate::ForOfLet);
                return Ptr::null();
            }
            let lhs_beg_pos = self.peek_position();
            let _inner_state = rt::scoped(ParserBaseBlockState::<Parser>::new(self.scope.p(), inner_block_scope));
            rt::object!(ExpressionParsingScope<ParserTypesParser, Parser>, parsing_scope = ExpressionParsingScope::<ParserTypesParser, Parser>::construct::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(self.impl_(), ExpressionScopeScopeType::Expression));
            each_variable = self.parse_left_hand_side_expression::<Ptr<Expression>>();
            let lhs = each_variable;
            let lhs_end_pos = self.end_position();
            if lhs.is_pattern() {
                parsing_scope.validate_pattern_with_expression(lhs, lhs_beg_pos, lhs_end_pos, 0);
            } else {
                each_variable = parsing_scope.validate_and_rewrite_reference(lhs, lhs_beg_pos, lhs_end_pos);
            }
        }
        self.expect(TokenValue::Of);
        let iterable_block_scope = self.new_scope(ScopeType::BLOCK_SCOPE);
        iterable_block_scope.set_start_position(self.position());
        iterable_block_scope.set_is_hidden();
        let iterable: Ptr<Expression> = {
            let _block_state = rt::scoped(ParserBaseBlockState::<Parser>::new(self.scope.p(), iterable_block_scope));
            self.parse_assignment_expression::<Ptr<Expression>>()
        };
        iterable_block_scope.set_end_position(self.end_position());
        self.expect(TokenValue::RightParen);
        let mut body: Ptr<Statement>;
        {
            let _block_state = rt::scoped(ParserBaseBlockState::<Parser>::new(self.scope.p(), inner_block_scope));
            let mut body_range = SourceRange::new();
            {
                let _range_scope = rt::scoped(SourceRangeScope::new(self.scanner(), body_range.p()));
                body = self.parse_statement(Ptr::null(), Ptr::null());
                self.scope().set_end_position(self.end_position());
            }
            self.impl_().record_iteration_statement_source_range(loop_.base.base.p(), body_range.p());
            if has_declarations {
                let mut body_block: Ptr<Block> = Ptr::null();
                self.impl_().desugar_binding_in_for_each_statement(for_info.p(), body_block.p(), each_variable.p());
                (*body_block.statements()).add_2(body, self.zone());
                body_block.set_scope(self.scope().finalize_block_scope());
                body = body_block.base.base.p();
            } else {
                self.scope().finalize_block_scope();
                // DCHECK_NULL(block_scope);
            }
        }
        loop_.initialize(each_variable, iterable, body, iterable_block_scope);
        if !has_declarations {
            self.scope().finalize_block_scope();
            // DCHECK_NULL(for_scope);
            return loop_.base.base.base.base.p();
        }
        let init_block = self.impl_().create_for_each_statement_tdz(Ptr::null(), for_info.p());
        self.scope().set_end_position(self.end_position());
        let for_scope = self.scope().finalize_block_scope();
        // Parsed for-in loop w/ variable declarations.
        if !Parser::is_null(init_block) {
            (*init_block.statements()).add_2(loop_.base.base.base.base.p(), self.zone());
            init_block.set_scope(for_scope);
            return init_block.base.base.p();
        }
        // DCHECK_NULL(for_scope);
        loop_.base.base.base.base.p()
    }

    pub unsafe fn check_class_method_name(
        &self,
        name: Ptr<AstRawString>,
        type_: ParsePropertyKind,
        flags: ParseFunctionFlags,
        is_static: bool,
        has_seen_constructor: Ptr<bool>,
    ) {
        // DCHECK(type == ParsePropertyKind::kMethod || is_accessor(type));
        let avf = self.ast_value_factory();
        if self.impl_().identifier_equals(name, avf.private_constructor_string()) {
            self.report_message(MessageTemplate::ConstructorIsPrivate);
        } else if is_static {
            if self.impl_().identifier_equals(name, avf.prototype_string()) {
                self.report_message(MessageTemplate::StaticPrototype);
                return;
            }
        } else if self.impl_().identifier_equals(name, avf.constructor_string()) {
            if !flags.eq_2(ParseFunctionFlag::IsNormal) || Self::is_accessor(type_) {
                let msg: MessageTemplate = if bitand_4(flags, ParseFunctionFlag::IsGenerator).to_mask_type() != 0 {
                    MessageTemplate::ConstructorIsGenerator
                } else if bitand_4(flags, ParseFunctionFlag::IsAsync).to_mask_type() != 0 {
                    MessageTemplate::ConstructorIsAsync
                } else {
                    MessageTemplate::ConstructorIsAccessor
                };
                self.report_message(msg);
                return;
            }
            if *has_seen_constructor {
                self.report_message(MessageTemplate::DuplicateConstructor);
                return;
            }
            *has_seen_constructor.m() = true;
            return;
        }
    }

    pub unsafe fn check_class_field_name(&self, name: Ptr<AstRawString>, is_static: bool) {
        let avf = self.ast_value_factory();
        if is_static && self.impl_().identifier_equals(name, avf.prototype_string()) {
            self.report_message(MessageTemplate::StaticPrototype);
            return;
        }
        if self.impl_().identifier_equals(name, avf.constructor_string())
            || self.impl_().identifier_equals(name, avf.private_constructor_string())
        {
            self.report_message(MessageTemplate::ConstructorClassField);
        }
    }
}

impl ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.variable_buffer.destroy();
        self.pointer_buffer.destroy();
    }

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
        compile_hints_magic_enabled: bool,
        compile_hints_per_function_magic_enabled: bool,
    ) {
        self.m().scope = Ptr::null();
        self.m().object_literal_scope = Ptr::null();
        self.m().original_scope = Ptr::null();
        self.m().function_state = Ptr::null();
        _ = PreParserFuncNameInferrer::new(ast_value_factory);
        self.m().ast_value_factory = ast_value_factory;
        self.m().ast_node_factory = PreParserFactory::new(ast_value_factory, zone);
        self.m().max_drift = 0;
        self.m().runtime_call_stats = runtime_call_stats;
        self.m().v8_file_logger = v8_file_logger;
        self.m().parsing_on_main_thread = parsing_on_main_thread;
        self.m().stack_limit = stack_limit;
        self.m().pending_error_handler = pending_error_handler;
        self.m().zone = zone;
        self.m().expression_scope = Ptr::null();
        self.m().pointer_buffer = vector::<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>::new();
        self.m().variable_buffer = VectorVariableProxy::new();
        self.m().scanner = scanner;
        self.m().flags = flags;
        self.m().info_id = 0;
        self.m().bits = 0;
        self.set_has_module_in_scope_chain_bits(self.flags.is_module());
        self.m().default_eager_compile_hint = EagerCompileHint::ShouldLazyCompile;
        self.m().compile_hints_magic_enabled = compile_hints_magic_enabled;
        self.m().compile_hints_per_function_magic_enabled = compile_hints_per_function_magic_enabled;
        self.m().next_arrow_function_info = NextArrowFunctionInfo::<PreParser>::new();
        self.m().position_after_last_primary_expression_open_parenthesis = -1;
        self.m().accept_in = true;
        self.m().allow_eval_cache = true;
        self.pointer_buffer.reserve(32);
        self.variable_buffer.reserve(32);
    }

    #[inline]
    pub unsafe fn set_stack_limit(&self, stack_limit: usize) { self.m().stack_limit = stack_limit; }

    #[inline]
    pub unsafe fn lookup_break_target(&self, label: PreParserIdentifier) -> PreParserStatement {
        let anonymous = PreParser::is_null_pre_parser_identifier(label);
        let mut t = self.target_stack();
        while !t.is_null() {
            if (anonymous && t.is_target_for_anonymous())
                || (!anonymous && self.contains_label(t.labels(), self.impl_().get_raw_name_from_identifier(label)))
            {
                return t.statement();
            }
            t = t.previous();
        }
        PreParser::null_statement()
    }

    #[inline]
    pub unsafe fn lookup_continue_target(&self, label: PreParserIdentifier) -> PreParserStatement {
        let anonymous = PreParser::is_null_pre_parser_identifier(label);
        let mut t = self.target_stack();
        while !t.is_null() {
            'next: {
                if !t.is_iteration() {
                    break 'next;
                }
                // DCHECK(t->is_target_for_anonymous());
                if anonymous || self.contains_label(t.own_labels(), self.impl_().get_raw_name_from_identifier(label)) {
                    return self.impl_().as_iteration_statement(t.statement());
                }
            }
            t = t.previous();
        }
        PreParser::null_statement()
    }

    #[inline]
    pub unsafe fn new_raw_variable(&self, name: Ptr<AstRawString>, pos: i32) -> Ptr<VariableProxy> {
        self.factory().ast_node_factory().new_variable_proxy_ast_raw_string(name, VariableKind::NORMAL_VARIABLE, pos)
    }

    #[inline]
    pub unsafe fn check_strict_octal_literal(&self, beg_pos: i32, end_pos: i32) {
        let octal = self.scanner().octal_position();
        if octal.is_valid() && beg_pos <= octal.beg_pos && octal.end_pos <= end_pos {
            let message = self.scanner().octal_message();
            // DCHECK_NE(message, MessageTemplate::kNone);
            self.impl_().report_message_at_pre_parser(octal, message);
            self.scanner().clear_octal_position();
            if matches!(message, MessageTemplate::StrictDecimalWithLeadingZero) {
                self.impl_().count_usage(UseCounterFeature::DecimalWithLeadingZeroInStrictMode);
            }
        }
    }

    #[inline]
    pub unsafe fn check_function_name(
        &self,
        language_mode: LanguageMode,
        function_name: PreParserIdentifier,
        function_name_validity: FunctionNameValidity,
        function_name_loc: Ptr<ScannerLocation>,
    ) {
        if PreParser::is_null_pre_parser_identifier(function_name) {
            return;
        }
        if matches!(function_name_validity, FunctionNameValidity::SkipFunctionNameCheck) {
            return;
        }
        // The function name needs to be checked in strict mode.
        if is_sloppy(language_mode) {
            return;
        }
        if self.impl_().is_eval_or_arguments(function_name) {
            self.impl_().report_message_at_pre_parser(*function_name_loc, MessageTemplate::StrictEvalArguments);
            return;
        }
        if matches!(function_name_validity, FunctionNameValidity::FunctionNameIsStrictReserved) {
            self.impl_().report_message_at_pre_parser(*function_name_loc, MessageTemplate::UnexpectedStrictReserved);
        }
    }

    #[inline]
    pub unsafe fn raise_language_mode(&self, mode: LanguageMode) {
        let old = self.scope().language_mode();
        self.impl_().set_language_mode(self.scope(), if old as u8 > mode as u8 { old } else { mode });
    }

    /// Report syntax errors.
    #[inline(never)]
    pub unsafe fn report_message_pre_parser(&self, message: MessageTemplate, args: PreParserIdentifier) {
        self.report_message_at_with_arg0(*self.scanner().location(), message, args);
    }

    #[inline(never)]
    pub unsafe fn report_message_at_pre_parser(&self, source_location: ScannerLocation, message: MessageTemplate) {
        self.impl_().pending_error_handler().report_message_at(
            source_location.beg_pos,
            source_location.end_pos,
            message,
            Ptr::null(),
        );
        self.scanner().set_parser_error();
    }

    #[inline(never)]
    pub unsafe fn report_message_at_ast_raw_string(
        &self,
        source_location: ScannerLocation,
        message: MessageTemplate,
        args: Ptr<AstRawString>,
        args_2: Ptr<AstRawString>,
        args_3: Ptr<i8>,
    ) {
        self.impl_().pending_error_handler().report_message_at_ast_raw_string_with_arg1_ast_raw_string(
            source_location.beg_pos,
            source_location.end_pos,
            message,
            args,
            args_2,
            args_3,
        );
        self.scanner().set_parser_error();
    }

    #[inline(never)]
    pub unsafe fn report_message_at_with_arg0(
        &self,
        source_location: ScannerLocation,
        message: MessageTemplate,
        arg0: PreParserIdentifier,
    ) {
        self.report_message_at(source_location, message, self.impl_().pre_parser_identifier_to_ast_raw_string(arg0));
    }

    #[inline]
    pub unsafe fn validate_formal_parameters(
        &self,
        language_mode: LanguageMode,
        parameters: Ptr<PreParserFormalParameters>,
        allow_duplicates: bool,
    ) {
        if !allow_duplicates {
            parameters.validate_duplicate(self.impl_());
        }
        if is_strict(language_mode) {
            parameters.validate_strict_mode(self.impl_());
        }
    }

    #[inline(always)]
    pub unsafe fn parse_identifier(&self) -> PreParserIdentifier {
        self.parse_identifier_with_function_kind(self.function_state.kind())
    }

    /// The scope of the arrow function whose head was parsed just now, or nullptr
    /// if there was none.
    #[inline]
    pub unsafe fn take_next_arrow_function_scope(&self) -> Ptr<DeclarationScope> {
        let scope = self.next_arrow_function_info.scope;
        self.next_arrow_function_info.reset();
        scope
    }

    #[inline]
    pub unsafe fn check_conflicting_var_declarations(&self, scope: Ptr<DeclarationScope>) {
        let mut allowed_catch_binding_var_redeclaration = false;
        let decl = scope.check_conflicting_var_declarations(allowed_catch_binding_var_redeclaration.p());
        if allowed_catch_binding_var_redeclaration {
            self.impl_().count_usage(UseCounterFeature::VarRedeclaredCatchBinding);
        }
        if !decl.is_null() {
            // In ES6, conflicting variable bindings are early errors.
            let name = decl.var().raw_name();
            let position = decl.position();
            let location: ScannerLocation = if position == NO_SOURCE_POSITION {
                ScannerLocation::invalid()
            } else {
                ScannerLocation::with_beg_pos(position, position.wrapping_add(1))
            };
            self.impl_().report_message_at::<AstRawString>(location, MessageTemplate::VarRedeclaration, name);
        }
    }

    #[inline]
    pub unsafe fn parse_statement(
        &self,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) -> PreParserStatement {
        self.parse_statement_with_allow_function(
            labels,
            own_labels,
            AllowLabelledFunctionStatement::DisallowLabelledFunctionStatement,
        )
    }

    #[inline]
    pub unsafe fn is_assignable_identifier(&self, expression: PreParserExpression) -> bool {
        if !PreParser::is_identifier(expression) {
            return false;
        }
        if is_strict(self.language_mode()) && self.impl_().is_eval_or_arguments(PreParser::as_identifier(expression)) {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn check_possible_eval_call(
        &self,
        expression: PreParserExpression,
        is_optional_call: bool,
        scope: Ptr<Scope>,
    ) -> bool {
        if PreParser::is_identifier(expression)
            && self.impl_().is_eval(PreParser::as_identifier(expression))
            && !is_optional_call
        {
            self.function_state.record_function_or_eval_call();
            scope.record_eval_call();
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn build_return_statement(&self, mut expr: PreParserExpression, pos: i32) -> PreParserStatement {
        if PreParser::is_null_pre_parser_expression(expr) {
            expr = self.factory().new_undefined_literal(NO_SOURCE_POSITION);
        } else if self.is_async_generator() {
            // In async generators, if there is an explicit operand to the return
            // statement, await the operand.
            expr = self.factory().new_await(expr.p(), NO_SOURCE_POSITION);
            self.function_state.add_suspend();
        }
        if self.is_async_function() {
            return self.factory().new_async_return_statement(expr.p(), pos);
        }
        self.factory().new_return_statement(expr.p(), pos)
    }

    #[inline(always)]
    pub unsafe fn set_max_drift(&self, drift: i32) { self.m().max_drift = drift; }

    #[inline(never)]
    pub unsafe fn report_unexpected_token(&self, token: TokenValue) {
        self.impl_().report_unexpected_token_at(*self.scanner.location(), token);
    }

    #[inline(always)]
    pub unsafe fn classify_property_identifier(
        &self,
        next: TokenValue,
        prop_info: Ptr<ParsePropertyInfo<PreParser, ParserTypesPreParser>>,
    ) -> bool {
        // Updates made here must be reflected on parse_and_classify_identifier.
        if is_in_range_token_value(next, TokenValue::Identifier, TokenValue::Async) {
            if self.impl_().is_arguments(prop_info.name) && self.scope().should_ban_arguments() {
                self.report_message(MessageTemplate::ArgumentsDisallowedInInitializerAndStaticBlock);
                return false;
            }
            return true;
        }
        if !Token::is_valid_identifier(
            next,
            self.language_mode(),
            self.is_generator(),
            self.is_await_as_identifier_disallowed(),
        ) {
            self.report_unexpected_token(next);
            return false;
        }
        // DCHECK(!prop_info->is_computed_name);
        if matches!(next, TokenValue::Await) {
            // DCHECK(!is_async_function());
            self.expression_scope().record_async_arrow_parameters_error(
                self.scanner().location(),
                MessageTemplate::AwaitBindingIdentifier,
            );
        }
        true
    }

    #[inline(always)]
    pub unsafe fn parse_and_classify_identifier(&self, next: TokenValue) -> PreParserIdentifier {
        // Updates made here must be reflected on classify_property_identifier.
        // DCHECK_EQ(scanner()->current_token(), next);
        if is_in_range_token_value(next, TokenValue::Identifier, TokenValue::Async) {
            let name = self.impl_().get_identifier();
            if self.impl_().is_arguments(name) && self.scope().should_ban_arguments() {
                self.report_message(MessageTemplate::ArgumentsDisallowedInInitializerAndStaticBlock);
                return self.impl_().empty_identifier_string();
            }
            return name;
        }
        if !Token::is_valid_identifier(
            next,
            self.language_mode(),
            self.is_generator(),
            self.is_await_as_identifier_disallowed(),
        ) {
            self.report_unexpected_token(next);
            return self.impl_().empty_identifier_string();
        }
        if matches!(next, TokenValue::Await) {
            self.expression_scope().record_async_arrow_parameters_error(
                self.scanner().location(),
                MessageTemplate::AwaitBindingIdentifier,
            );
            return self.impl_().get_identifier();
        }
        // DCHECK(Token::is_strict_reserved_word(next));
        self.expression_scope()
            .record_strict_mode_parameter_error(self.scanner().location(), MessageTemplate::UnexpectedStrictReserved);
        self.impl_().get_identifier()
    }

    #[inline(always)]
    pub unsafe fn parse_identifier_with_function_kind(&self, function_kind: FunctionKind) -> PreParserIdentifier {
        let next = self.next();
        if !Token::is_valid_identifier(
            next,
            self.language_mode(),
            is_generator_function(function_kind),
            self.flags().is_module() || self.is_await_as_identifier_disallowed_with_kind(function_kind),
        ) {
            self.report_unexpected_token(next);
            return self.impl_().empty_identifier_string();
        }
        self.impl_().get_identifier()
    }

    pub unsafe fn parse_non_restricted_identifier(&self) -> PreParserIdentifier {
        let result = self.parse_identifier();
        if is_strict(self.language_mode()) && self.impl_().is_eval_or_arguments(result) {
            self.impl_().report_message_at_pre_parser(*self.scanner().location(), MessageTemplate::StrictEvalArguments);
        }
        result
    }

    #[inline(always)]
    pub unsafe fn parse_property_name(&self) -> PreParserIdentifier {
        let next = self.next();
        if Token::is_property_name(next) {
            if matches!(self.peek(), TokenValue::Colon) {
                return self.impl_().get_symbol();
            }
            return self.impl_().get_identifier();
        }
        self.report_unexpected_token(next);
        self.impl_().empty_identifier_string()
    }

    pub unsafe fn parse_property_or_private_property_name(&self, is_property_access: bool) -> PreParserExpression {
        let mut pos = self.position();
        let next = self.next();
        if !is_property_access {
            pos = self.position();
        }
        let name: PreParserIdentifier;
        let key: PreParserExpression;
        if Token::is_property_name(next) {
            name = self.impl_().get_symbol();
            key = self.factory().new_string_literal(name.p(), pos);
        } else if matches!(next, TokenValue::PrivateName) {
            // In the case of a top level function, we completely skip
            // analysing it's scope, meaning, we don't have a chance to
            // resolve private names and find that they are not enclosed in a
            // class body.
            //
            // Here, we check if this is a new private name reference in a top
            // level function and throw an error if so.
            rt::local!(private_name_scope_iter = PrivateNameScopeIterator::construct(self.scope()));
            // Parse the identifier so that we can display it in the error message
            name = self.impl_().get_identifier();
            // In debug-evaluate, we relax the private name resolution to enable
            // evaluation of obj.#member outside the class bodies in top-level scopes.
            if private_name_scope_iter.done() && !self.is_extraordinary_private_name_access_allowed() {
                self.impl_().report_message_at::<AstRawString>(
                    ScannerLocation::with_beg_pos(pos, pos.wrapping_add(1)),
                    MessageTemplate::InvalidPrivateFieldResolution,
                    self.impl_().get_raw_name_from_identifier(name),
                );
                return PreParser::failure_expression();
            }
            key = self.impl_().expression_from_private_name(private_name_scope_iter, name.p(), pos);
        } else {
            self.report_unexpected_token(next);
            return PreParser::failure_expression();
        }
        key
    }

    pub unsafe fn parse_regexp_literal(&self) -> PreParserExpression {
        let pos = self.peek_position();
        if !self.scanner().scan_regexp_pattern() {
            self.next();
            self.report_message(MessageTemplate::UnterminatedRegExp);
            return PreParser::failure_expression();
        }
        let pattern = self.get_next_symbol_for_regexp_literal();
        let flags = self.scanner().scan_regexp_flags();
        let flags_as_ast_raw_string = self.get_next_symbol_for_regexp_literal();
        if !flags.base.has_value() || !self.validate_regexp_flags(*flags.value_mut()) {
            self.next();
            self.report_message(MessageTemplate::MalformedRegExpFlags);
            return PreParser::failure_expression();
        }
        self.next();
        let mut regexp_error = Error::None;
        if !self.validate_regexp_literal(pattern, *flags.value_mut(), regexp_error.p()) {
            if error_is_stack_overflow(regexp_error) {
                self.set_stack_overflow();
            }
            self.report_message_ast_raw_string(
                MessageTemplate::MalformedRegExp,
                pattern,
                flags_as_ast_raw_string,
                error_string(regexp_error),
            );
            return PreParser::failure_expression();
        }
        self.factory().new_regexp_literal(pattern, flags.value_mut().to_mask_type(), pos)
    }

    pub unsafe fn parse_binding_pattern(&self) -> PreParserExpression {
        // Pattern ::
        //   Identifier
        //   ArrayLiteral
        //   ObjectLiteral

        let beg_pos = self.peek_position();
        let token = self.peek();
        if Token::is_any_identifier(token) {
            let name = self.parse_and_classify_identifier(self.next());
            return self.impl_().expression_from_identifier(name.p(), beg_pos);
        }
        self.check_stack_overflow();
        let result: PreParserExpression = if matches!(token, TokenValue::LeftBracket) {
            self.parse_array_literal()
        } else if matches!(token, TokenValue::LeftBrace) {
            self.parse_object_literal()
        } else {
            self.report_unexpected_token(self.next());
            return PreParser::failure_expression();
        };
        result
    }

    pub unsafe fn parse_primary_expression(&self) -> PreParserExpression {
        self.check_stack_overflow();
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

        let mut beg_pos = self.peek_position();
        let mut token = self.peek();
        if Token::is_any_identifier(token) {
            self.consume(token);
            let mut kind = FunctionKind::ArrowFunction;
            let function_pos = beg_pos;
            if matches!(token, TokenValue::Async) && !self.scanner().has_line_terminator_before_next() {
                // async function ...
                if matches!(self.peek(), TokenValue::Function) {
                    return self.parse_async_function_literal();
                }
                // async Identifier => ...
                if self.peek_any_identifier() && matches!(self.peek_ahead(), TokenValue::Arrow) {
                    token = self.next();
                    beg_pos = self.position();
                    kind = FunctionKind::AsyncArrowFunction;
                }
            }
            if matches!(self.peek(), TokenValue::Arrow) {
                rt::object!(
                    ArrowHeadParsingScope<ParserTypesPreParser>,
                    parsing_scope = <ArrowHeadParsingScope<ParserTypesPreParser>>::construct(
                        self.impl_(),
                        kind,
                        self.peek_next_info_id()
                    )
                );
                let name = self.parse_and_classify_identifier(token);
                self.classify_parameter(name, beg_pos, self.end_position());
                let result = self.impl_().expression_from_identifier(name.p(), beg_pos);
                parsing_scope
                    .cast::<ExpressionParsingScope<ParserTypesPreParser>>()
                    .set_initializers(0, self.peek_position());
                self.m().next_arrow_function_info.scope = parsing_scope.validate_and_create_scope();
                self.m().next_arrow_function_info.function_literal_id = parsing_scope.function_literal_id();
                self.m().next_arrow_function_info.could_be_immediately_invoked =
                    self.position_after_last_primary_expression_open_parenthesis == function_pos;
                return result;
            }
            let name = self.parse_and_classify_identifier(token);
            return self.impl_().expression_from_identifier(name.p(), beg_pos);
        }
        if Token::is_literal(token) {
            return self.impl_().expression_from_literal(self.next(), beg_pos);
        }
        match token {
            TokenValue::New => return self.parse_member_with_present_new_prefixes_expression(),
            TokenValue::This => {
                self.consume(TokenValue::This);
                // Not necessary for this.x, this.x(), this?.x and this?.x() to
                // store the source position for ThisExpression.
                if matches!(self.peek(), TokenValue::Period) || matches!(self.peek(), TokenValue::QuestionPeriod) {
                    return self.impl_().this_expression();
                }
                return self.impl_().new_this_expression(beg_pos);
            }
            TokenValue::AssignDiv | TokenValue::Div => return self.parse_regexp_literal(),
            TokenValue::Function => return self.parse_function_expression(),
            TokenValue::Super => return self.parse_super_expression(),
            TokenValue::Import => return self.parse_import_expressions(),
            TokenValue::LeftBracket => return self.parse_array_literal(),
            TokenValue::LeftBrace => return self.parse_object_literal(),
            TokenValue::LeftParen => {
                self.consume(TokenValue::LeftParen);
                if self.check(TokenValue::RightParen) {
                    // clear last next_arrow_function_info tracked strict parameters error.
                    self.next_arrow_function_info.clear_strict_parameter_error();
                    // ()=>x.  The continuation that consumes the => is in
                    // ParseAssignmentExpressionCoverGrammar.
                    if !matches!(self.peek(), TokenValue::Arrow) {
                        self.report_unexpected_token(TokenValue::RightParen);
                    }
                    self.m().next_arrow_function_info.scope =
                        self.new_function_scope(FunctionKind::ArrowFunction, Ptr::null());
                    self.m().next_arrow_function_info.function_literal_id = self.peek_next_info_id();
                    self.m().next_arrow_function_info.could_be_immediately_invoked =
                        self.position_after_last_primary_expression_open_parenthesis == beg_pos;
                    return self.factory().new_empty_parentheses(beg_pos);
                }
                rt::scoped!(ScopeSnapshot, scope_snapshot = ScopeSnapshot::new(self.scope()));
                let could_be_immediately_invoked_arrow_function =
                    self.position_after_last_primary_expression_open_parenthesis == beg_pos;
                rt::object!(
                    ArrowHeadParsingScope<ParserTypesPreParser>,
                    maybe_arrow = <ArrowHeadParsingScope<ParserTypesPreParser>>::construct(
                        self.impl_(),
                        FunctionKind::ArrowFunction,
                        self.peek_next_info_id()
                    )
                );
                self.m().position_after_last_primary_expression_open_parenthesis = self.peek_position();
                // Heuristically try to detect immediately called functions before
                // seeing the call parentheses.
                if matches!(self.peek(), TokenValue::Function)
                    || (matches!(self.peek(), TokenValue::Async) && matches!(self.peek_ahead(), TokenValue::Function))
                {
                    self.function_state.set_next_function_is_likely_called();
                }
                let _scope = rt::scoped(AcceptINScope::new(self.p(), true));
                let expr = self.parse_expression_cover_grammar();
                expr.arrow().mark_parenthesized();
                self.expect(TokenValue::RightParen);
                if matches!(self.peek(), TokenValue::Arrow) {
                    self.m().next_arrow_function_info.scope = maybe_arrow.validate_and_create_scope();
                    self.m().next_arrow_function_info.function_literal_id = maybe_arrow.function_literal_id();
                    self.m().next_arrow_function_info.could_be_immediately_invoked =
                        could_be_immediately_invoked_arrow_function;
                    scope_snapshot.reparent(self.next_arrow_function_info.scope);
                } else {
                    maybe_arrow.validate_expression();
                }
                return expr;
            }
            TokenValue::Class => return self.parse_class_expression(self.scope()),
            TokenValue::TemplateSpan | TokenValue::TemplateTail => {
                return self.parse_template_literal(PreParser::null_expression(), beg_pos, false);
            }
            TokenValue::Mod => {
                if self.flags().allow_natives_syntax() {
                    return self.parse_v8_intrinsic();
                }
            }
            _ => {}
        }
        self.report_unexpected_token(self.next());
        PreParser::failure_expression()
    }

    pub unsafe fn parse_expression_cover_grammar(&self) -> PreParserExpression {
        // Expression ::
        //   AssignmentExpression
        //   Expression ',' AssignmentExpression

        let mut list = PreParserExpressionList::new(self.pointer_buffer());
        let mut expression = PreParserExpression::new();
        rt::scoped!(
            AccumulationScope<ParserTypesPreParser>,
            accumulation_scope = AccumulationScope::new(self.expression_scope())
        );
        let mut variable_index: i32 = 0;
        loop {
            if matches!(self.peek(), TokenValue::Ellipsis)
                && self.expression_scope().can_be_arrow_parameter_declaration()
            {
                return self.parse_arrow_parameters_with_rest(list.p(), accumulation_scope.p(), variable_index);
            }
            let expr_pos = self.peek_position();
            expression = self.parse_assignment_expression_cover_grammar();
            self.classify_arrow_parameter(accumulation_scope.p(), expr_pos, expression);
            if self.expression_scope().can_be_arrow_parameter_declaration() {
                variable_index = self.expression_scope().set_initializers(variable_index, self.peek_position());
            }
            list.add(expression.p());
            if !self.check(TokenValue::Comma) {
                break;
            }
            if self.expression_scope().can_be_arrow_parameter_declaration()
                && matches!(self.peek(), TokenValue::RightParen)
                && matches!(self.peek_ahead(), TokenValue::Arrow)
            {
                // a trailing comma is allowed at the end of an arrow parameter list
                break;
            }
            // Pass on the 'set_next_function_is_likely_called' flag if we have
            // several function literals separated by comma.
            if matches!(self.peek(), TokenValue::Function) && self.function_state.previous_function_was_likely_called()
            {
                self.function_state.set_next_function_is_likely_called();
            }
        }
        // Return the single element if the list is empty. We need to do this because
        // callers of this function care about the type of the result if there was
        // only a single assignment expression. The preparser would lose this
        // information otherwise.
        if list.length() == 1 {
            return expression;
        }
        self.impl_().expression_list_to_expression(list.p())
    }

    pub unsafe fn parse_arrow_parameters_with_rest(
        &self,
        list: Ptr<PreParserExpressionList>,
        accumulation_scope: Ptr<AccumulationScope<ParserTypesPreParser>>,
        seen_variables: i32,
    ) -> PreParserExpression {
        self.consume(TokenValue::Ellipsis);
        let ellipsis = *self.scanner().location();
        let pattern_pos = self.peek_position();
        let pattern = self.parse_binding_pattern();
        if !pattern.arrow().is_failure_expression() {
            self.classify_arrow_parameter(accumulation_scope, pattern_pos, pattern);
        }
        self.expression_scope().record_non_simple_parameter();
        if matches!(self.peek(), TokenValue::Assign) {
            self.report_message(MessageTemplate::RestDefaultInitializer);
        } else if matches!(self.peek(), TokenValue::Comma) {
            self.report_message(MessageTemplate::ParamAfterRest);
        }
        if self.has_error() {
            accumulation_scope.validate_declaration::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>();
            return PreParser::failure_expression();
        }
        let spread = self.factory().new_spread(pattern.p(), ellipsis.beg_pos, pattern_pos);
        self.expression_scope().set_initializers(seen_variables, self.peek_position());
        // 'x, y, ...z' in CoverParenthesizedExpressionAndArrowParameterList only
        // as the formal parameters of'(x, y, ...z) => foo', and is not itself a
        // valid expression.
        if !matches!(self.peek(), TokenValue::RightParen) || !matches!(self.peek_ahead(), TokenValue::Arrow) {
            self.impl_().report_unexpected_token_at(ellipsis, TokenValue::Ellipsis);
            return PreParser::failure_expression();
        }
        (*list).add(spread.p());
        self.impl_().expression_list_to_expression(list)
    }

    pub unsafe fn parse_array_literal(&self) -> PreParserExpression {
        // ArrayLiteral ::
        //   '[' Expression? (',' Expression?)* ']'

        let pos = self.peek_position();
        let values = PreParserExpressionList::new(self.pointer_buffer());
        let mut first_spread_index: i32 = -1;
        self.consume(TokenValue::LeftBracket);
        rt::scoped!(
            AccumulationScope<ParserTypesPreParser>,
            accumulation_scope = AccumulationScope::new(self.expression_scope())
        );
        while !self.check(TokenValue::RightBracket) {
            let elem: PreParserExpression;
            if matches!(self.peek(), TokenValue::Comma) {
                elem = self.factory().new_the_hole_literal();
            } else if self.check(TokenValue::Ellipsis) {
                let start_pos = self.position();
                let expr_pos = self.peek_position();
                let argument = self.parse_possible_destructuring_sub_pattern(accumulation_scope.p());
                elem = self.factory().new_spread(argument.p(), start_pos, expr_pos);
                if first_spread_index < 0 {
                    first_spread_index = values.length();
                }
                if argument.arrow().is_assignment() {
                    self.expression_scope().record_pattern_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(Ptr::to(&mut ScannerLocation::with_beg_pos(start_pos, self.end_position())), MessageTemplate::InvalidDestructuringTarget);
                }
                if matches!(self.peek(), TokenValue::Comma) {
                    self.expression_scope().record_pattern_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(Ptr::to(&mut ScannerLocation::with_beg_pos(start_pos, self.end_position())), MessageTemplate::ElementAfterRest);
                }
            } else if Token::is_literal(self.peek()) && self.scanner().has_immediate_comma_or_right_bracket() {
                let begin = self.peek_position();
                elem = self.impl_().expression_from_literal(self.next(), begin);
                self.expression_scope().record_pattern_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(Ptr::to(&mut ScannerLocation::with_beg_pos(begin, self.end_position())), MessageTemplate::InvalidDestructuringTarget);
            } else {
                elem = self.parse_possible_destructuring_sub_pattern(accumulation_scope.p());
            }
            values.add(elem.p());
            if !matches!(self.peek(), TokenValue::RightBracket) {
                self.expect(TokenValue::Comma);
                if elem.arrow().is_failure_expression() {
                    return elem;
                }
            }
        }
        self.factory().new_array_literal(values.p(), first_spread_index, pos)
    }

    pub unsafe fn parse_property(
        &self,
        prop_info: Ptr<ParsePropertyInfo<PreParser, ParserTypesPreParser>>,
    ) -> PreParserExpression {
        // DCHECK_EQ(prop_info->kind, ParsePropertyKind::NotSet);
        // DCHECK_EQ(prop_info->function_flags, ParseFunctionFlag::IsNormal);
        // DCHECK(!prop_info->is_computed_name);
        if self.check(TokenValue::Async) {
            let token = self.peek();
            if (!matches!(token, TokenValue::Mul) && prop_info.parse_property_kind_from_token(token))
                || self.scanner().has_line_terminator_before_next()
            {
                prop_info.m().name = self.impl_().get_identifier();
                return self.factory().new_string_literal(prop_info.name.p(), self.position());
            }
            prop_info.m().function_flags =
                ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsAsync);
            prop_info.m().kind = ParsePropertyKind::Method;
        }
        if self.check(TokenValue::Mul) {
            prop_info.function_flags.bitor_assign(ParseFunctionFlag::IsGenerator);
            prop_info.m().kind = ParsePropertyKind::Method;
        }
        if matches!(prop_info.kind, ParsePropertyKind::NotSet)
            && is_in_range_token_value(self.peek(), TokenValue::Get, TokenValue::Set)
        {
            let token = self.next();
            if prop_info.parse_property_kind_from_token(self.peek()) {
                prop_info.m().name = self.impl_().get_identifier();
                return self.factory().new_string_literal(prop_info.name.p(), self.position());
            }
            if matches!(token, TokenValue::Get) {
                prop_info.m().kind = ParsePropertyKind::AccessorGetter;
            } else if matches!(token, TokenValue::Set) {
                prop_info.m().kind = ParsePropertyKind::AccessorSetter;
            }
        }
        let pos = self.peek_position();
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
        let on = self.peek();
        let is_array_index: bool;
        match on {
            TokenValue::PrivateName => {
                prop_info.m().is_private = true;
                is_array_index = false;
                self.consume(TokenValue::PrivateName);
                if matches!(prop_info.kind, ParsePropertyKind::NotSet) {
                    prop_info.parse_property_kind_from_token(self.peek());
                }
                prop_info.m().name = self.impl_().get_identifier();
                if matches!(prop_info.position, PropertyPosition::ObjectLiteral) {
                    self.report_unexpected_token(TokenValue::PrivateName);
                    prop_info.m().kind = ParsePropertyKind::NotSet;
                    return PreParser::failure_expression();
                }
            }
            TokenValue::String => {
                self.consume(TokenValue::String);
                prop_info.m().name = if matches!(self.peek(), TokenValue::Colon) {
                    self.impl_().get_symbol()
                } else {
                    self.impl_().get_identifier()
                };
                is_array_index = PreParser::is_array_index(prop_info.name.p(), index.p());
            }
            TokenValue::Smi => {
                self.consume(TokenValue::Smi);
                index = self.scanner().smi_value();
                is_array_index = true;
                // Token::Smi were scanned from their canonical representation.
                prop_info.m().name = self.impl_().get_symbol();
            }
            TokenValue::Number => {
                self.consume(TokenValue::Number);
                prop_info.m().name = self.impl_().get_number_as_symbol();
                is_array_index = PreParser::is_array_index(prop_info.name.p(), index.p());
            }
            TokenValue::BigInt => {
                self.consume(TokenValue::BigInt);
                prop_info.m().name = self.impl_().get_bigint_as_symbol();
                is_array_index = PreParser::is_array_index(prop_info.name.p(), index.p());
            }
            TokenValue::LeftBracket => {
                prop_info.m().name = PreParser::null_identifier();
                prop_info.m().is_computed_name = true;
                self.consume(TokenValue::LeftBracket);
                let _scope = rt::scoped(AcceptINScope::new(self.p(), true));
                prop_info
                    .allow_reindex_scope
                    .emplace_with_arg_2::<Ptr<i32>, Ptr<i32>>(Ptr::to(&mut self.max_drift.p()));
                let expression = self.parse_assignment_expression::<PreParserExpression>();
                self.expect(TokenValue::RightBracket);
                if matches!(prop_info.kind, ParsePropertyKind::NotSet) {
                    prop_info.parse_property_kind_from_token(self.peek());
                }
                return expression;
            }
            _ => {
                if on == TokenValue::Ellipsis {
                    if matches!(prop_info.kind, ParsePropertyKind::NotSet) {
                        prop_info.m().name = PreParser::null_identifier();
                        self.consume(TokenValue::Ellipsis);
                        let start_pos = self.peek_position();
                        let expression = self.parse_possible_destructuring_sub_pattern(prop_info.accumulation_scope);
                        prop_info.m().kind = ParsePropertyKind::Spread;
                        if !PreParser::is_identifier(expression) && !expression.arrow().is_property() {
                            if !prop_info.accumulation_scope.is_null() {
                                prop_info.accumulation_scope.validate_expression();
                            }
                            self.expression_scope().record_declaration_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(Ptr::to(&mut ScannerLocation::with_beg_pos(start_pos, self.end_position())), MessageTemplate::InvalidRestBindingPattern);
                            self.expression_scope().record_pattern_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(Ptr::to(&mut ScannerLocation::with_beg_pos(start_pos, self.end_position())), MessageTemplate::InvalidRestAssignmentPattern);
                        }
                        if matches!(self.peek(), TokenValue::Comma) {
                            self.expression_scope().record_pattern_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(self.scanner().location(), MessageTemplate::ElementAfterRest);
                        }
                        return expression;
                    }
                }
                prop_info.m().name = self.parse_property_name();
                is_array_index = false;
            }
        }
        if matches!(prop_info.kind, ParsePropertyKind::NotSet) {
            prop_info.parse_property_kind_from_token(self.peek());
        }
        if is_array_index {
            self.factory().new_number_literal(index as f64, pos)
        } else {
            self.factory().new_string_literal(prop_info.name.p(), pos)
        }
    }

    #[inline(always)]
    pub unsafe fn verify_can_have_auto_accessor_or_throw(
        &self,
        prop_info: Ptr<ParsePropertyInfo<PreParser, ParserTypesPreParser>>,
        name_expression: PreParserExpression,
        name_token_position: i32,
    ) -> bool {
        match prop_info.kind {
            ParsePropertyKind::Assign
            | ParsePropertyKind::ClassField
            | ParsePropertyKind::ShorthandOrClassField
            | ParsePropertyKind::NotSet => {
                prop_info.m().kind = ParsePropertyKind::AutoAccessorClassField;
                true
            }
            _ => {
                self.impl_().report_unexpected_token_at(
                    ScannerLocation::with_beg_pos(
                        name_token_position,
                        if name_expression.arrow().position() < name_token_position {
                            name_token_position
                        } else {
                            name_expression.arrow().position()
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
        &self,
        prop_info: Ptr<ParsePropertyInfo<PreParser, ParserTypesPreParser>>,
        name_expression: Ptr<PreParserExpression>,
    ) -> bool {
        if matches!(self.peek(), TokenValue::LeftParen) {
            prop_info.m().kind = ParsePropertyKind::Method;
            prop_info.m().name = self.impl_().get_identifier();
            *name_expression.m() = self.factory().new_string_literal(prop_info.name.p(), self.position());
            return true;
        }
        if matches!(self.peek(), TokenValue::Assign) || Token::is_auto_semicolon(self.peek()) {
            prop_info.m().name = self.impl_().get_identifier();
            *name_expression.m() = self.factory().new_string_literal(prop_info.name.p(), self.position());
            return true;
        }
        false
    }

    #[inline(always)]
    pub unsafe fn parse_accessor_property_or_auto_accessors(
        &self,
        prop_info: Ptr<ParsePropertyInfo<PreParser, ParserTypesPreParser>>,
        name_expression: Ptr<PreParserExpression>,
        name_token_position: Ptr<i32>,
    ) -> bool {
        // accessor [no LineTerminator here] ClassElementName[?Yield, ?Await]
        // Initializer[~In, ?Yield, ?Await]opt ;
        self.consume(TokenValue::Accessor);
        *name_token_position.m() = self.scanner().peek_location().beg_pos;
        // Ordinary fields and methods named "accessor" allow a line terminator.
        if self.parse_current_symbol_as_class_field_or_method(prop_info, name_expression) {
            return true;
        }
        // If there is a line terminator here, it cannot be an auto-accessor.
        if self.scanner().has_line_terminator_before_next() || self.scanner().literal_contains_escapes() {
            prop_info.m().kind = ParsePropertyKind::ClassField;
            prop_info.m().name = self.impl_().get_identifier();
            *name_expression.m() = self.factory().new_string_literal(prop_info.name.p(), self.position());
            return true;
        }
        *name_expression.m() = self.parse_property(prop_info);
        self.verify_can_have_auto_accessor_or_throw(prop_info, *name_expression, *name_token_position)
    }

    pub unsafe fn parse_class_property_definition(
        &self,
        class_info: Ptr<ClassInfo<PreParser>>,
        prop_info: Ptr<ParsePropertyInfo<PreParser, ParserTypesPreParser>>,
        has_extends: bool,
    ) -> PreParserExpression {
        // DCHECK_NOT_NULL(class_info);
        // DCHECK_EQ(prop_info->position, PropertyPosition::ClassLiteral);
        let next_info_id = self.peek_next_info_id();
        let name_token = self.peek();
        let property_beg_pos = self.peek_position();
        let mut name_token_position = property_beg_pos;
        let mut name_expression = PreParserExpression::new();
        if matches!(name_token, TokenValue::Static) {
            self.consume(TokenValue::Static);
            name_token_position = self.scanner().peek_location().beg_pos;
            if !self.parse_current_symbol_as_class_field_or_method(prop_info, name_expression.p()) {
                prop_info.m().is_static = true;
                if V8_FLAGS.js_decorators.to_value() && matches!(self.peek(), TokenValue::Accessor) {
                    if !self.parse_accessor_property_or_auto_accessors(
                        prop_info,
                        name_expression.p(),
                        name_token_position.p(),
                    ) {
                        return PreParser::null_literal_property();
                    }
                } else {
                    name_expression = self.parse_property(prop_info);
                }
            }
        } else if V8_FLAGS.js_decorators.to_value() && matches!(name_token, TokenValue::Accessor) {
            if !self.parse_accessor_property_or_auto_accessors(prop_info, name_expression.p(), name_token_position.p())
            {
                return PreParser::null_literal_property();
            }
        } else {
            name_expression = self.parse_property(prop_info);
        }
        match prop_info.kind {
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
                // DCHECK_IMPLIES(prop_info->is_computed_name, !prop_info->is_private);
                if prop_info.is_computed_name {
                    if !self.has_error()
                        && next_info_id != self.peek_next_info_id()
                        && !if prop_info.is_static {
                            class_info.has_static_elements()
                        } else {
                            class_info.has_instance_members()
                        }
                    {
                        // DCHECK(prop_info->allow_reindex_scope.has_value());
                        self.impl_().reindex_computed_member_name(
                            name_expression.p(),
                            prop_info.allow_reindex_scope.deref_mut(),
                        );
                    }
                } else {
                    self.check_class_field_name(prop_info.name, prop_info.is_static);
                }
                let value =
                    self.parse_member_initializer(class_info, property_beg_pos, next_info_id, prop_info.is_static);
                self.expect_semicolon();
                let result: PreParserExpression = if matches!(prop_info.kind, ParsePropertyKind::AutoAccessorClassField)
                {
                    // Declare the auto-accessor synthetic getter and setter here where we
                    // have access to the property position in parsing and preparsing.
                    self.impl_().new_class_literal_property_with_accessor_info(
                        self.scope().as_class_scope_mut(),
                        class_info,
                        prop_info.name.p(),
                        name_expression.p(),
                        value.p(),
                        prop_info.is_static,
                        prop_info.is_computed_name,
                        prop_info.is_private,
                        property_beg_pos,
                    )
                } else {
                    prop_info.m().kind = ParsePropertyKind::ClassField;
                    self.factory().new_class_literal_property(
                        name_expression.p(),
                        value.p(),
                        ClassLiteralPropertyKind::FIELD,
                        prop_info.is_static,
                        prop_info.is_computed_name,
                        prop_info.is_private,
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

                if !prop_info.is_computed_name {
                    self.check_class_method_name(
                        prop_info.name,
                        ParsePropertyKind::Method,
                        prop_info.function_flags,
                        prop_info.is_static,
                        class_info.has_seen_constructor.p(),
                    );
                }
                let mut kind = self.method_kind_for(prop_info.is_static, prop_info.function_flags);
                if !prop_info.is_static && self.impl_().is_constructor(prop_info.name) {
                    class_info.m().has_seen_constructor = true;
                    kind = if has_extends { FunctionKind::DerivedConstructor } else { FunctionKind::BaseConstructor };
                }
                let value = self.impl_().parse_function_literal(
                    prop_info.name,
                    *self.scanner().location(),
                    FunctionNameValidity::SkipFunctionNameCheck,
                    kind,
                    name_token_position,
                    FunctionSyntaxKind::AccessorOrMethod,
                    self.language_mode(),
                    Ptr::null(),
                );
                let result = self.factory().new_class_literal_property(
                    name_expression.p(),
                    value.p(),
                    ClassLiteralPropertyKind::METHOD,
                    prop_info.is_static,
                    prop_info.is_computed_name,
                    prop_info.is_private,
                );
                result
            }
            ParsePropertyKind::AccessorGetter | ParsePropertyKind::AccessorSetter => {
                // DCHECK_EQ(prop_info->function_flags, ParseFunctionFlag::IsNormal);
                let is_get = matches!(prop_info.kind, ParsePropertyKind::AccessorGetter);
                if !prop_info.is_computed_name {
                    self.check_class_method_name(
                        prop_info.name,
                        prop_info.kind,
                        ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsNormal),
                        prop_info.is_static,
                        class_info.has_seen_constructor.p(),
                    );
                    // Make sure the name expression is a string since we need a Name for
                    // runtime_define_accessor_property_unchecked and since we can determine
                    // this statically we can skip the extra runtime check.
                    name_expression =
                        self.factory().new_string_literal(prop_info.name.p(), name_expression.arrow().position());
                }
                let mut kind = FunctionKind::NormalFunction;
                if prop_info.is_static {
                    kind = if is_get { FunctionKind::StaticGetterFunction } else { FunctionKind::StaticSetterFunction };
                } else {
                    kind = if is_get { FunctionKind::GetterFunction } else { FunctionKind::SetterFunction };
                }
                let value = self.impl_().parse_function_literal(
                    prop_info.name,
                    *self.scanner().location(),
                    FunctionNameValidity::SkipFunctionNameCheck,
                    kind,
                    name_token_position,
                    FunctionSyntaxKind::AccessorOrMethod,
                    self.language_mode(),
                    Ptr::null(),
                );
                let property_kind: ClassLiteralPropertyKind =
                    if is_get { ClassLiteralPropertyKind::GETTER } else { ClassLiteralPropertyKind::SETTER };
                let result = self.factory().new_class_literal_property(
                    name_expression.p(),
                    value.p(),
                    property_kind,
                    prop_info.is_static,
                    prop_info.is_computed_name,
                    prop_info.is_private,
                );
                if is_get {
                    self.ast_value_factory().get_space_string();
                } else {
                    self.ast_value_factory().set_space_string();
                }
                result
            }
            ParsePropertyKind::Value | ParsePropertyKind::Shorthand | ParsePropertyKind::Spread => {
                self.impl_().report_unexpected_token_at(
                    ScannerLocation::with_beg_pos(
                        name_token_position,
                        if name_expression.arrow().position() < name_token_position {
                            name_token_position
                        } else {
                            name_expression.arrow().position()
                        },
                    ),
                    name_token,
                );
                PreParser::null_literal_property()
            }
        }
    }

    pub unsafe fn parse_member_initializer(
        &self,
        class_info: Ptr<ClassInfo<PreParser>>,
        beg_pos: i32,
        info_id: i32,
        is_static: bool,
    ) -> PreParserExpression {
        let _body_parsing_scope =
            rt::scoped(FunctionParsingScope::<PreParser, ParserTypesPreParser>::new(self.impl_()));
        let initializer_scope: Ptr<DeclarationScope> = if is_static {
            class_info.ensure_static_elements_scope(self.p(), beg_pos, info_id)
        } else {
            class_info.ensure_instance_members_scope(self.p(), beg_pos, info_id)
        };
        if self.check(TokenValue::Assign) {
            rt::object!(
                ParserBaseFunctionState<PreParser>,
                initializer_state = <ParserBaseFunctionState<PreParser>>::construct(
                    self.function_state.p(),
                    self.scope.p(),
                    initializer_scope
                )
            );
            let _scope = rt::scoped(AcceptINScope::new(self.p(), true));
            let result = self.parse_assignment_expression::<PreParserExpression>();
            initializer_scope.set_end_position(self.end_position());
            return result;
        }
        initializer_scope.set_end_position(self.end_position());
        self.factory().new_undefined_literal(NO_SOURCE_POSITION)
    }

    pub unsafe fn parse_object_property_definition(
        &self,
        prop_info: Ptr<ParsePropertyInfo<PreParser, ParserTypesPreParser>>,
        has_seen_proto: Ptr<bool>,
    ) -> PreParserExpression {
        // DCHECK_EQ(prop_info->position, PropertyPosition::ObjectLiteral);
        let name_token = self.peek();
        let next_loc = *self.scanner().peek_location();
        let mut name_expression = self.parse_property(prop_info);
        // DCHECK_IMPLIES(name_token == Token::PrivateName, has_error());
        let name = prop_info.name;
        let function_flags = prop_info.function_flags;
        match prop_info.kind {
            ParsePropertyKind::Spread => {
                // DCHECK_EQ(function_flags, ParseFunctionFlag::IsNormal);
                // DCHECK(!prop_info->is_computed_name);
                // DCHECK_EQ(Token::Ellipsis, name_token);
                prop_info.m().is_computed_name = true;
                prop_info.m().is_rest = true;
                self.factory().new_object_literal_property_object_literal_property_kind(
                    Ptr::to(&mut self.factory().new_the_hole_literal()),
                    name_expression.p(),
                    ObjectLiteralPropertyKind::SPREAD,
                    true,
                )
            }
            ParsePropertyKind::Value => {
                // DCHECK_EQ(function_flags, ParseFunctionFlag::IsNormal);
                if !prop_info.is_computed_name
                    && self.scanner().current_literal_equals(Ptr::new(rt::literal(b"__proto__\0")))
                {
                    if *has_seen_proto {
                        self.expression_scope()
                            .record_expression_error(self.scanner().location(), MessageTemplate::DuplicateProto);
                    }
                    *has_seen_proto.m() = true;
                }
                self.consume(TokenValue::Colon);
                let mut value = self.parse_possible_destructuring_sub_pattern(prop_info.accumulation_scope);
                let result = self.factory().new_object_literal_property(
                    name_expression.p(),
                    value.p(),
                    prop_info.is_computed_name,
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
                // DCHECK_EQ(function_flags, ParseFunctionFlag::IsNormal);
                if !self.classify_property_identifier(name_token, prop_info) {
                    return PreParser::null_literal_property();
                }
                let lhs = self.impl_().expression_from_identifier(name.p(), next_loc.beg_pos);
                if !self.is_assignable_identifier(lhs) {
                    self.expression_scope().record_pattern_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(next_loc.p(), MessageTemplate::StrictEvalArguments);
                }
                let value: PreParserExpression;
                if matches!(self.peek(), TokenValue::Assign) {
                    self.consume(TokenValue::Assign);
                    {
                        let _scope = rt::scoped(AcceptINScope::new(self.p(), true));
                        let rhs = self.parse_assignment_expression::<PreParserExpression>();
                        value = self.factory().new_assignment(TokenValue::Assign, lhs.p(), rhs.p(), NO_SOURCE_POSITION);
                    }
                    self.expression_scope().record_expression_error(
                        Ptr::to(&mut ScannerLocation::with_beg_pos(next_loc.beg_pos, self.end_position())),
                        MessageTemplate::InvalidCoverInitializedName,
                    );
                } else {
                    value = lhs;
                }
                let result = self.factory().new_object_literal_property_object_literal_property_kind(
                    name_expression.p(),
                    value.p(),
                    ObjectLiteralPropertyKind::COMPUTED,
                    false,
                );
                result
            }
            ParsePropertyKind::Method => {
                // MethodDefinition
                //    property_name '(' StrictFormalParameters ')' '{' FunctionBody '}'
                //    '*' property_name '(' StrictFormalParameters ')' '{' FunctionBody '}'

                self.expression_scope().record_pattern_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(Ptr::to(&mut ScannerLocation::with_beg_pos(next_loc.beg_pos, self.end_position())), MessageTemplate::InvalidDestructuringTarget);
                rt::scoped!(UniquePtrBlockState_2, block_state = UniquePtrBlockState_2::new());
                if !self.object_literal_scope.is_null() {
                    // DCHECK_EQ(object_literal_scope->outer_scope(), scope);
                    block_state.reset::<(), (), (), ()>(rt::new_at(
                        rt::operator_new(size_of::<ParserBaseBlockState<PreParser>>())
                            .cast::<ParserBaseBlockState<PreParser>>(),
                        ParserBaseBlockState::<PreParser>::new(self.scope.p(), self.object_literal_scope),
                    ));
                }
                let is_static = false;
                let kind = self.method_kind_for(is_static, function_flags);
                let mut value = self.impl_().parse_function_literal(
                    name,
                    *self.scanner().location(),
                    FunctionNameValidity::SkipFunctionNameCheck,
                    kind,
                    next_loc.beg_pos,
                    FunctionSyntaxKind::AccessorOrMethod,
                    self.language_mode(),
                    Ptr::null(),
                );
                let result = self.factory().new_object_literal_property_object_literal_property_kind(
                    name_expression.p(),
                    value.p(),
                    ObjectLiteralPropertyKind::COMPUTED,
                    prop_info.is_computed_name,
                );
                result
            }
            ParsePropertyKind::AccessorGetter | ParsePropertyKind::AccessorSetter => {
                // DCHECK_EQ(function_flags, ParseFunctionFlag::IsNormal);
                let is_get = matches!(prop_info.kind, ParsePropertyKind::AccessorGetter);
                self.expression_scope().record_pattern_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(Ptr::to(&mut ScannerLocation::with_beg_pos(next_loc.beg_pos, self.end_position())), MessageTemplate::InvalidDestructuringTarget);
                if !prop_info.is_computed_name {
                    // Make sure the name expression is a string since we need a Name for
                    // runtime_define_accessor_property_unchecked and since we can determine
                    // this statically we can skip the extra runtime check.
                    name_expression = self.factory().new_string_literal(name.p(), name_expression.arrow().position());
                }
                rt::scoped!(UniquePtrBlockState_2, block_state = UniquePtrBlockState_2::new());
                if !self.object_literal_scope.is_null() {
                    // DCHECK_EQ(object_literal_scope->outer_scope(), scope);
                    block_state.reset::<(), (), (), ()>(rt::new_at(
                        rt::operator_new(size_of::<ParserBaseBlockState<PreParser>>())
                            .cast::<ParserBaseBlockState<PreParser>>(),
                        ParserBaseBlockState::<PreParser>::new(self.scope.p(), self.object_literal_scope),
                    ));
                }
                let kind: FunctionKind =
                    if is_get { FunctionKind::GetterFunction } else { FunctionKind::SetterFunction };
                let mut value = self.impl_().parse_function_literal(
                    name,
                    *self.scanner().location(),
                    FunctionNameValidity::SkipFunctionNameCheck,
                    kind,
                    next_loc.beg_pos,
                    FunctionSyntaxKind::AccessorOrMethod,
                    self.language_mode(),
                    Ptr::null(),
                );
                let result = self.factory().new_object_literal_property_object_literal_property_kind(
                    name_expression.p(),
                    value.p(),
                    if is_get { ObjectLiteralPropertyKind::GETTER } else { ObjectLiteralPropertyKind::SETTER },
                    prop_info.is_computed_name,
                );
                if is_get {
                    self.ast_value_factory().get_space_string();
                } else {
                    self.ast_value_factory().set_space_string();
                }
                result
            }
            ParsePropertyKind::AutoAccessorClassField | ParsePropertyKind::ClassField | ParsePropertyKind::NotSet => {
                self.report_unexpected_token(self.next());
                PreParser::null_literal_property()
            }
        }
    }

    pub unsafe fn parse_object_literal(&self) -> PreParserExpression {
        // ObjectLiteral ::
        // '{' (PropertyDefinition (',' PropertyDefinition)* ','? )? '}'

        let pos = self.peek_position();
        let properties = PreParserExpressionList::new(self.pointer_buffer());
        let mut number_of_boilerplate_properties: i32 = 0;
        let mut has_computed_names = false;
        let mut has_rest_property = false;
        let mut has_seen_proto = false;
        self.consume(TokenValue::LeftBrace);
        rt::scoped!(
            AccumulationScope<ParserTypesPreParser>,
            accumulation_scope = AccumulationScope::new(self.expression_scope())
        );
        // If methods appear inside the object literal, we'll enter this scope.
        let mut block_scope = self.new_block_scope_for_object_literal();
        block_scope.set_start_position(pos);
        let _object_literal_scope_state =
            rt::scoped(ParserBaseBlockState::<PreParser>::new(self.object_literal_scope.p(), block_scope));
        while !self.check(TokenValue::RightBrace) {
            rt::scoped!(ParsePropertyInfo<PreParser, ParserTypesPreParser>, prop_info = <ParsePropertyInfo<PreParser, ParserTypesPreParser>>::new(self.p(), accumulation_scope.p()));
            prop_info.position = PropertyPosition::ObjectLiteral;
            let property = self.parse_object_property_definition(prop_info.p(), has_seen_proto.p());
            if PreParser::is_null_pre_parser_expression(property) {
                return PreParser::failure_expression();
            }
            if prop_info.is_computed_name {
                has_computed_names = true;
            }
            if prop_info.is_rest {
                has_rest_property = true;
            }
            if PreParser::is_boilerplate_property(property.p()) && !has_computed_names {
                // Count CONSTANT or COMPUTED properties to maintain the enumeration
                // order.
                number_of_boilerplate_properties = number_of_boilerplate_properties.wrapping_add(1);
            }
            properties.add(property.p());
            if !matches!(self.peek(), TokenValue::RightBrace) {
                self.expect(TokenValue::Comma);
            }
        }
        let mut home_object: Ptr<Variable> = Ptr::null();
        if block_scope.needs_home_object() {
            home_object = block_scope.declare_home_object_variable(self.ast_value_factory());
            block_scope.set_end_position(self.end_position());
        } else {
            block_scope = block_scope.finalize_block_scope();
            // DCHECK_NULL(block_scope);
        }
        // In pattern rewriter, we rewrite rest property to call out to a
        // runtime function passing all the other properties as arguments to
        // this runtime function. Here, we make sure that the number of
        // properties is less than number of arguments allowed for a runtime
        // call.
        if has_rest_property && properties.length() > Code::MAX_ARGUMENTS {
            self.expression_scope().record_pattern_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(Ptr::to(&mut ScannerLocation::with_beg_pos(pos, self.position())), MessageTemplate::TooManyArguments);
        }
        self.impl_().initialize_object_literal(self.factory().new_object_literal(
            properties.p(),
            number_of_boilerplate_properties,
            pos,
            has_rest_property,
        ))
    }

    pub unsafe fn parse_arguments(
        &self,
        args: Ptr<PreParserExpressionList>,
        has_spread: Ptr<bool>,
        maybe_arrow: ParsingArrowHeadFlag,
    ) {
        // Arguments ::
        //   '(' (AssignmentExpression)*[','] ')'

        *has_spread.m() = false;
        self.consume(TokenValue::LeftParen);
        rt::scoped!(
            AccumulationScope<ParserTypesPreParser>,
            accumulation_scope = AccumulationScope::new(self.expression_scope())
        );
        let mut variable_index: i32 = 0;
        while !matches!(self.peek(), TokenValue::RightParen) {
            let start_pos = self.peek_position();
            let is_spread = self.check(TokenValue::Ellipsis);
            let expr_pos = self.peek_position();
            let _scope = rt::scoped(AcceptINScope::new(self.p(), true));
            let mut argument = self.parse_assignment_expression_cover_grammar();
            if matches!(maybe_arrow, ParsingArrowHeadFlag::MaybeArrowHead) {
                self.classify_arrow_parameter(accumulation_scope.p(), expr_pos, argument);
                if is_spread {
                    self.expression_scope().record_non_simple_parameter();
                    if argument.arrow().is_assignment() {
                        self.expression_scope().record_declaration_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(self.scanner().location(), MessageTemplate::RestDefaultInitializer);
                    }
                    if matches!(self.peek(), TokenValue::Comma) {
                        self.expression_scope().record_declaration_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(self.scanner().peek_location(), MessageTemplate::ParamAfterRest);
                    }
                }
                variable_index = self.expression_scope().set_initializers(variable_index, self.peek_position());
            } else {
                accumulation_scope.validate_expression();
            }
            if is_spread {
                *has_spread.m() = true;
                argument = self.factory().new_spread(argument.p(), start_pos, expr_pos);
            }
            (*args).add(argument.p());
            if !self.check(TokenValue::Comma) {
                break;
            }
        }
        // receiver
        if args.length().wrapping_add(1) > Code::MAX_ARGUMENTS {
            self.report_message(MessageTemplate::TooManyArguments);
            return;
        }
        let location = *self.scanner.location();
        if !self.check(TokenValue::RightParen) {
            self.impl_().report_message_at_pre_parser(location, MessageTemplate::UnterminatedArgList);
        }
    }

    pub unsafe fn parse_conditional_chain_assignment_expression_cover_grammar(
        &self,
        else_found: Ptr<bool>,
    ) -> PreParserExpression {
        // AssignmentExpression ::
        //   ArrowFunction
        //   YieldExpression
        //   LeftHandSideExpression AssignmentOperator AssignmentExpression
        let lhs_beg_pos = self.peek_position();
        if matches!(self.peek(), TokenValue::Yield) && self.is_generator() {
            *else_found.m() = true;
            return self.parse_yield_expression();
        }
        // DCHECK_IMPLIES(!has_error(), next_arrow_function_info.HasInitialState());
        let lhs_variable_index = self.expression_scope().variable_list_length();
        let expression = self.parse_logical_expression::<PreParserExpression>();
        let op = self.peek();
        if !Token::is_arrow_or_assignment_op(op) {
            *else_found.m() = !matches!(op, TokenValue::Conditional);
            return expression;
        }
        *else_found.m() = true;
        self.parse_assignment_expression_cover_grammar_continuation(lhs_beg_pos, lhs_variable_index, expression)
    }

    pub unsafe fn parse_assignment_expression_cover_grammar(&self) -> PreParserExpression {
        // AssignmentExpression ::
        //   ConditionalExpression
        //   ArrowFunction
        //   YieldExpression
        //   LeftHandSideExpression AssignmentOperator AssignmentExpression
        let lhs_beg_pos = self.peek_position();
        if matches!(self.peek(), TokenValue::Yield) && self.is_generator() {
            return self.parse_yield_expression();
        }
        // DCHECK_IMPLIES(!has_error(), next_arrow_function_info.HasInitialState());
        let lhs_variable_index = self.expression_scope().variable_list_length();
        let expression = self.parse_conditional_expression::<PreParserExpression>();
        let op = self.peek();
        if !Token::is_arrow_or_assignment_op(op) {
            return expression;
        }
        self.parse_assignment_expression_cover_grammar_continuation(lhs_beg_pos, lhs_variable_index, expression)
    }

    pub unsafe fn parse_assignment_expression_cover_grammar_continuation(
        &self,
        lhs_beg_pos: i32,
        lhs_variable_index: i32,
        mut expression: PreParserExpression,
    ) -> PreParserExpression {
        // AssignmentExpression ::
        //   ConditionalExpression
        //   ArrowFunction
        //   YieldExpression
        //   LeftHandSideExpression AssignmentOperator AssignmentExpression
        let op = self.peek();
        // Arrow functions.
        if matches!(op, TokenValue::Arrow) {
            if !PreParser::is_identifier(expression) && !expression.arrow().is_parenthesized() {
                self.impl_().report_message_at_pre_parser(
                    ScannerLocation::with_beg_pos(
                        if expression.arrow().position() == NO_SOURCE_POSITION {
                            lhs_beg_pos
                        } else {
                            expression.arrow().position()
                        },
                        self.position(),
                    ),
                    MessageTemplate::MalformedArrowFunParamList,
                );
                return PreParser::failure_expression();
            }
            let scope = self.next_arrow_function_info.scope;
            let function_literal_id = self.next_arrow_function_info.function_literal_id;
            scope.set_start_position(lhs_beg_pos);
            let mut parameters = PreParserFormalParameters::new(scope);
            parameters.set_strict_parameter_error(
                self.next_arrow_function_info.strict_parameter_error_location,
                self.next_arrow_function_info.strict_parameter_error_message,
            );
            parameters.is_simple = scope.has_simple_parameters();
            let could_be_immediately_invoked = self.next_arrow_function_info.could_be_immediately_invoked;
            self.next_arrow_function_info.reset();
            // function_literal_id was reserved for the arrow function, but not actaully
            // allocated. This comparison allocates a function literal id for the arrow
            // function, and checks whether it's still the function id we wanted. If
            // not, we'll reindex the arrow function formal parameters to shift them all
            // 1 down to make space for the arrow function.
            if function_literal_id != self.get_next_info_id() {
                rt::scoped!(AllowReindexScope, dummy_scope = AllowReindexScope::new(Ptr::null()));
            }
            expression = self.impl_().parse_arrow_function_literal(
                parameters.p(),
                function_literal_id,
                could_be_immediately_invoked,
            );
            return expression;
        }
        if self.impl_().is_assignable_identifier(expression) {
            if expression.arrow().is_parenthesized() {
                self.expression_scope().record_declaration_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(Ptr::to(&mut ScannerLocation::with_beg_pos(lhs_beg_pos, self.end_position())), MessageTemplate::InvalidDestructuringTarget);
            }
            self.expression_scope().mark_identifier_as_assigned();
        } else if expression.arrow().is_property() {
            self.expression_scope().record_declaration_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(Ptr::to(&mut ScannerLocation::with_beg_pos(lhs_beg_pos, self.end_position())), MessageTemplate::InvalidPropertyBindingPattern);
            self.expression_scope().validate_as_expression();
            self.expression_scope().discard_variables_since::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(lhs_variable_index);
        } else if expression.arrow().is_pattern() && matches!(op, TokenValue::Assign) {
            // Destructuring assignmment.
            if expression.arrow().is_parenthesized() {
                let loc = ScannerLocation::with_beg_pos(lhs_beg_pos, self.end_position());
                if self.expression_scope().is_certainly_declaration() {
                    self.impl_().report_message_at_pre_parser(loc, MessageTemplate::InvalidDestructuringTarget);
                } else {
                    // Syntax Error if LHS is neither object literal nor an array literal
                    // (Parenthesized literals are
                    // CoverParenthesizedExpressionAndArrowParameterList).
                    // https://tc39.es/ecma262/#sec-assignment-operators-static-semantics-early-errors
                    self.impl_().report_message_at_pre_parser(loc, MessageTemplate::InvalidLhsInAssignment);
                }
            }
            self.expression_scope().validate_as_pattern(
                expression,
                lhs_beg_pos,
                self.end_position(),
                lhs_variable_index,
            );
        } else {
            // DCHECK(!is_valid_reference_expression(expression));
            self.expression_scope().validate_as_expression();
            // For web compatibility reasons, throw early errors only for logical
            // assignment, not for regular assignment.
            let early_error = Token::is_logical_assignment_op(op);
            expression = self.rewrite_invalid_reference_expression(
                expression,
                lhs_beg_pos,
                self.end_position(),
                MessageTemplate::InvalidLhsInAssignment,
                early_error,
            );
        }
        self.consume(op);
        let op_position = self.position();
        let right = self.parse_assignment_expression::<PreParserExpression>();
        // Anonymous function name inference applies to =, ||=, &&=, and ??=.
        if matches!(op, TokenValue::Assign) || Token::is_logical_assignment_op(op) {
            // Check if the right hand side is a call to avoid inferring a
            // name if we're dealing with "a = function(){...}();"-like
            // expression.
            if right.arrow().is_call() || right.arrow().is_call_new() {}
        }
        if matches!(op, TokenValue::Assign) {
            // We try to estimate the set of properties set by constructors. We define a
            // new property whenever there is an assignment to a property of 'this'. We
            // should probably only add properties if we haven't seen them before.
            // Otherwise we'll probably overestimate the number of properties.
            if PreParser::is_this_property(expression) {
                self.function_state.add_property();
            }
        } else {
            if Token::is_logical_assignment_op(op) {
                self.impl_().count_usage(UseCounterFeature::LogicalAssignment);
            }
            // Only initializers (i.e. no compound assignments) are allowed in patterns.
            self.expression_scope().record_pattern_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(Ptr::to(&mut ScannerLocation::with_beg_pos(lhs_beg_pos, self.end_position())), MessageTemplate::InvalidDestructuringTarget);
        }
        self.factory().new_assignment(op, expression.p(), right.p(), op_position)
    }

    #[inline(never)]
    pub unsafe fn parse_yield_expression(&self) -> PreParserExpression {
        // YieldExpression ::
        //   'yield' ([no line terminator] '*'? AssignmentExpression)?
        let pos = self.peek_position();
        self.expression_scope().record_parameter_initializer_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(self.scanner().peek_location(), MessageTemplate::YieldInParameter);
        self.consume(TokenValue::Yield);
        if self.scanner().literal_contains_escapes() {
            self.impl_().report_unexpected_token(TokenValue::EscapedKeyword);
        }
        self.check_stack_overflow();
        // The following initialization is necessary.
        let mut expression = PreParser::null_expression();
        let mut delegating = false; // yield*
        if !self.scanner().has_line_terminator_before_next() {
            if self.check(TokenValue::Mul) {
                delegating = true;
            }
            let on = self.peek();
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
                expression = self.parse_assignment_expression::<PreParserExpression>();
            }
        }
        if delegating {
            let yieldstar = self.factory().new_yield_star(expression.p(), pos);
            self.function_state.add_suspend();
            if is_async_generator_function(self.function_state.kind()) {
                // return, iterator_close and delegated_iterator_output suspend ids.
                self.function_state.add_suspend();
                self.function_state.add_suspend();
                self.function_state.add_suspend();
            }
            return yieldstar;
        }
        // Hackily disambiguate o from o.next and o [Symbol.iterator]().
        // TODO(verwaest): Come up with a better solution.
        let yield_ = self.factory().new_yield(expression.p(), pos, OnAbruptResume::OnExceptionThrow);
        self.function_state.add_suspend();
        yield_
    }

    #[inline(never)]
    pub unsafe fn parse_coalesce_expression(&self, mut expression: PreParserExpression) -> PreParserExpression {
        // CoalesceExpression ::
        //   CoalesceExpressionHead ?? BitwiseORExpression
        //
        //   CoalesceExpressionHead ::
        //     CoalesceExpression
        //     BitwiseORExpression

        // We create a binary operation for the first nullish, otherwise collapse
        // into an nary expresion.
        let mut first_nullish = true;
        while matches!(self.peek(), TokenValue::Nullish) {
            let right_range = rt::room!(PreParserSourceRange);
            self.consume(TokenValue::Nullish);
            let pos = self.peek_position();
            // Parse BitwiseOR or higher.
            let y = self.parse_binary_expression(6);
            if first_nullish {
                self.impl_().count_usage(UseCounterFeature::NullishCoalescing);
                expression = self.factory().new_binary_operation(TokenValue::Nullish, expression.p(), y.p(), pos);
                first_nullish = false;
            } else {
                self.impl_().collapse_nary_expression(expression.p(), y, TokenValue::Nullish, pos, right_range);
            }
        }
        expression
    }

    #[inline(never)]
    pub unsafe fn parse_conditional_chain_expression(
        &self,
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
        let else_ranges_beg_pos = IntVector::new(self.impl_().zone());
        loop {
            {
                let then_range = rt::room!(PreParserSourceRange);
                let then_expression: PreParserExpression = {
                    self.consume(TokenValue::Conditional);
                    // In parsing the first assignment expression in conditional
                    // expressions we always accept the 'in' keyword; see ECMA-262,
                    // section 11.12, page 58.
                    let _scope = rt::scoped(AcceptINScope::new(self.p(), true));
                    self.parse_assignment_expression::<PreParserExpression>()
                };
                else_ranges_beg_pos.emplace_back(self.scanner().peek_location().beg_pos.p());
                let condition_or_else_pos = self.peek_position();
                let condition_or_else_range: PreParserSourceRange = rt::zeroed!(PreParserSourceRange);
                self.expect(TokenValue::Colon);
                let condition_or_else_expression =
                    self.parse_conditional_chain_assignment_expression::<PreParserExpression>(else_found.p());
                if else_found {
                    else_expression = condition_or_else_expression;
                    if PreParser::is_null_pre_parser_expression(expr) {
                        // When we have a single conditional expression, we don't create a
                        // conditional chain expression. Instead, we just return a conditional
                        // expression.
                        expr = self.factory().new_conditional(
                            condition.p(),
                            then_expression.p(),
                            else_expression.p(),
                            condition_pos,
                        );
                        return expr;
                    }
                }
                if PreParser::is_null_pre_parser_expression(expr) {
                    // For the first conditional expression, we create a conditional chain.
                    expr = self.factory().new_conditional_chain(1, condition_pos);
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
        self.scanner().location();
        for else_range_beg_pos in rt::each(else_ranges_beg_pos.begin_mut(), else_ranges_beg_pos.end_mut()) {}
        expr
    }

    pub unsafe fn parse_binary_continuation(
        &self,
        mut x: PreParserExpression,
        prec: i32,
        mut prec1: i32,
    ) -> PreParserExpression {
        loop {
            // prec1 >= 4
            while Token::precedence(self.peek(), self.accept_in) == prec1 {
                let right_range = rt::room!(PreParserSourceRange);
                let pos = self.peek_position();
                let mut op = TokenValue::TemplateSpan;
                op = self.next();
                let is_right_associative = matches!(op, TokenValue::Exp);
                let next_prec: i32 = if is_right_associative { prec1 } else { prec1.wrapping_add(1) };
                let y = self.parse_binary_expression(next_prec);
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
                    x = self.factory().new_compare_operation(cmp, x.p(), y.p(), pos);
                    if cmp != op {
                        // The comparison was negated - add a Not.
                        x = self.factory().new_unary_operation(TokenValue::Not, x.p(), pos);
                    }
                } else if !self.impl_().shortcut_literal_binary_expression(x.p(), y.p(), op, pos)
                    && !self.impl_().collapse_nary_expression(x.p(), y, op, pos, right_range)
                {
                    // We have a "normal" binary operation.
                    x = self.factory().new_binary_operation(op, x.p(), y.p(), pos);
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
    pub unsafe fn parse_binary_expression(&self, prec: i32) -> PreParserExpression {
        // DCHECK_GE(prec, 4);
        // "#foo in ShiftExpression" needs to be parsed separately, since private
        // identifiers are not valid PrimaryExpressions.
        if matches!(self.peek(), TokenValue::PrivateName) {
            let x = self.parse_property_or_private_property_name(false);
            let prec1 = Token::precedence(self.peek(), self.accept_in);
            if !matches!(self.peek(), TokenValue::In) || prec1 < prec {
                self.report_unexpected_token(TokenValue::PrivateName);
                return PreParser::failure_expression();
            }
            return self.parse_binary_continuation(x, prec, prec1);
        }
        let x = self.parse_unary_expression::<PreParserExpression>();
        let prec1 = Token::precedence(self.peek(), self.accept_in);
        if prec1 >= prec {
            return self.parse_binary_continuation(x, prec, prec1);
        }
        x
    }

    #[inline(never)]
    pub unsafe fn parse_unary_or_prefix_expression(&self) -> PreParserExpression {
        let op = self.next();
        let pos = self.position();
        // Assume "! function ..." indicates the function is likely to be called.
        if matches!(op, TokenValue::Not) && matches!(self.peek(), TokenValue::Function) {
            self.function_state.set_next_function_is_likely_called();
        }
        self.check_stack_overflow();
        let expression_position = self.peek_position();
        let mut expression = self.parse_unary_expression::<PreParserExpression>();
        if Token::is_unary_op(op) {
            if matches!(op, TokenValue::Delete) {
                if PreParser::is_identifier(expression) && is_strict(self.language_mode()) {
                    // "delete identifier" is a syntax error in strict mode.
                    self.report_message(MessageTemplate::StrictDelete);
                    return PreParser::failure_expression();
                }
                if self.impl_().is_private_reference(expression) {
                    self.report_message(MessageTemplate::DeletePrivateField);
                    return PreParser::failure_expression();
                }
            }
            if matches!(self.peek(), TokenValue::Exp) {
                self.impl_().report_message_at_pre_parser(
                    ScannerLocation::with_beg_pos(pos, self.peek_end_position()),
                    MessageTemplate::UnexpectedTokenUnaryExponentiation,
                );
                return PreParser::failure_expression();
            }
            // Allow the parser's implementation to rewrite the expression.
            return self.impl_().build_unary_expression(expression.p(), op, pos);
        }
        // DCHECK(Token::is_count_op(op));
        if self.is_valid_reference_expression(expression) {
            if PreParser::is_identifier(expression) {
                self.expression_scope().mark_identifier_as_assigned();
            }
        } else {
            self.expression_scope().validate_as_expression();
            let early_error = false;
            expression = self.rewrite_invalid_reference_expression(
                expression,
                expression_position,
                self.end_position(),
                MessageTemplate::InvalidLhsInPrefixOp,
                early_error,
            );
        }
        // prefix
        self.factory().new_count_operation(op, true, expression.p(), self.position())
    }

    #[inline(never)]
    pub unsafe fn parse_await_expression(&self) -> PreParserExpression {
        if is_module(self.function_state.kind()) {
            self.impl_().count_usage(UseCounterFeature::TopLevelAwait);
        }
        self.expression_scope().record_parameter_initializer_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(self.scanner().peek_location(), MessageTemplate::AwaitExpressionFormalParameter);
        let await_pos = self.peek_position();
        self.consume(TokenValue::Await);
        if self.scanner().literal_contains_escapes() {
            self.impl_().report_unexpected_token(TokenValue::EscapedKeyword);
        }
        self.check_stack_overflow();
        let value = self.parse_unary_expression::<PreParserExpression>();
        // 'await' is a unary operator according to the spec, even though it's treated
        // specially in the parser.
        if matches!(self.peek(), TokenValue::Exp) {
            self.impl_().report_message_at_pre_parser(
                ScannerLocation::with_beg_pos(await_pos, self.peek_end_position()),
                MessageTemplate::UnexpectedTokenUnaryExponentiation,
            );
            return PreParser::failure_expression();
        }
        let expr = self.factory().new_await(value.p(), await_pos);
        self.function_state.add_suspend();
        expr
    }

    #[inline(never)]
    pub unsafe fn parse_postfix_continuation(
        &self,
        mut expression: PreParserExpression,
        lhs_beg_pos: i32,
    ) -> PreParserExpression {
        if !self.is_valid_reference_expression(expression) {
            self.expression_scope().validate_as_expression();
            let early_error = false;
            expression = self.rewrite_invalid_reference_expression(
                expression,
                lhs_beg_pos,
                self.end_position(),
                MessageTemplate::InvalidLhsInPostfixOp,
                early_error,
            );
        }
        if PreParser::is_identifier(expression) {
            self.expression_scope().mark_identifier_as_assigned();
        }
        let next = self.next();
        // postfix
        self.factory().new_count_operation(next, false, expression.p(), self.position())
    }

    pub unsafe fn parse_left_hand_side_continuation(&self, mut result: PreParserExpression) -> PreParserExpression {
        // DCHECK(Token::is_property_or_call(peek()));
        if matches!(self.peek(), TokenValue::LeftParen)
            && PreParser::is_identifier(result)
            && matches!(self.scanner().current_token(), TokenValue::Async)
            && !self.scanner().has_line_terminator_before_next()
        {
            // DCHECK(impl()->is_async(impl()->as_identifier(result)));
            let mut pos = self.position();
            let is_first_in_parentheses = self.position_after_last_primary_expression_open_parenthesis == pos;
            let mut args = PreParserExpressionList::new(self.pointer_buffer());
            let mut has_spread = false;
            {
                rt::object!(
                    ArrowHeadParsingScope<ParserTypesPreParser>,
                    maybe_arrow = <ArrowHeadParsingScope<ParserTypesPreParser>>::construct(
                        self.impl_(),
                        FunctionKind::AsyncArrowFunction,
                        self.peek_next_info_id()
                    )
                );
                rt::scoped!(ScopeSnapshot, scope_snapshot = ScopeSnapshot::new(self.scope()));
                self.parse_arguments(args.p(), has_spread.p(), ParsingArrowHeadFlag::MaybeArrowHead);
                if matches!(self.peek(), TokenValue::Arrow) {
                    self.m().next_arrow_function_info.scope = maybe_arrow.validate_and_create_scope();
                    self.m().next_arrow_function_info.function_literal_id = maybe_arrow.function_literal_id();
                    self.m().next_arrow_function_info.could_be_immediately_invoked = is_first_in_parentheses;
                    scope_snapshot.reparent(self.next_arrow_function_info.scope);
                } else {
                    result = self.factory().new_call(result, args.p(), pos, has_spread, 0);
                    maybe_arrow.validate_expression();
                }
            }
            if matches!(self.peek(), TokenValue::Arrow) {
                self.expression_scope().remove_async_keyword::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>();
                // async () => ...
                if args.length() == 0 {
                    return self.factory().new_empty_parentheses(pos);
                }
                // async ( Arguments ) => ...
                result = self.impl_().expression_list_to_expression(args.p());
                result.arrow().mark_parenthesized();
                return result;
            }
            if !Token::is_property_or_call(self.peek()) {
                return result;
            }
        }
        let mut optional_chaining = false;
        let mut is_optional = false;
        let mut optional_link_begin: i32 = 0;
        loop {
            'next: {
                match self.peek() {
                    TokenValue::QuestionPeriod => {
                        if is_optional {
                            self.report_unexpected_token(self.peek());
                            return PreParser::failure_expression();
                        }
                        // Include the ?. in the source range position.
                        optional_link_begin = self.scanner().peek_location().beg_pos;
                        self.consume(TokenValue::QuestionPeriod);
                        is_optional = true;
                        optional_chaining = true;
                        if Token::is_property_or_call(self.peek()) {
                            break 'next;
                        }
                        let mut pos = self.position();
                        let key = self.parse_property_or_private_property_name(true);
                        result = self.factory().new_property(result.p(), key, pos);
                    }
                    // Property
                    TokenValue::LeftBracket => {
                        self.consume(TokenValue::LeftBracket);
                        let mut pos = self.position();
                        let index = self.parse_expression::<PreParserExpression>();
                        result = self.factory().new_property(result.p(), index, pos);
                        self.expect(TokenValue::RightBracket);
                    }
                    // Property
                    TokenValue::Period => {
                        if is_optional {
                            self.report_unexpected_token(self.next());
                            return PreParser::failure_expression();
                        }
                        self.consume(TokenValue::Period);
                        let mut pos = self.position();
                        let key = self.parse_property_or_private_property_name(true);
                        result = self.factory().new_property(result.p(), key, pos);
                    }
                    // Call
                    TokenValue::LeftParen => {
                        let pos: i32;
                        if Token::is_callable(self.scanner().current_token()) {
                            // For call of an identifier we want to report position of
                            // the identifier as position of the call in the stack trace.
                            pos = self.position();
                        } else {
                            // For other kinds of calls we record position of the parenthesis as
                            // position of the call. Note that this is extremely important for
                            // expressions of the form function(){...}() for which call position
                            // should not point to the closing brace otherwise it will intersect
                            // with positions recorded for function literal and confuse debugger.
                            pos = self.peek_position();
                            // Also the trailing parenthesis are a hint that the function will
                            // be called immediately. If we happen to have parsed a preceding
                            // function literal eagerly, we can also compile it eagerly.
                            result.arrow().is_function_literal();
                        }
                        let mut has_spread = false;
                        let mut args = PreParserExpressionList::new(self.pointer_buffer());
                        self.parse_arguments(args.p(), has_spread.p(), ParsingArrowHeadFlag::CertainlyNotArrowHead);
                        // Keep track of eval() calls since they disable all local variable
                        // optimizations.
                        // The calls that need special treatment are the
                        // direct eval calls. These calls are all of the form eval(...), with
                        // no explicit receiver.
                        // These calls are marked as potentially direct eval calls. Whether
                        // they are actually direct calls to eval is determined at run time.
                        let mut eval_scope_info_index: i32 = 0;
                        if self.check_possible_eval_call(result, is_optional, self.scope()) {
                            eval_scope_info_index = self.get_next_info_id();
                            if !BitField::<u32, 11, 20, u32>::is_valid::<{ BitField::<u32, 11, 20, u32>::MAX }>(
                                eval_scope_info_index.wrapping_add(self.max_drift) as u32,
                            ) {
                                self.report_message(MessageTemplate::TooManyEvals);
                                return PreParser::failure_expression();
                            }
                        }
                        result = self.factory().new_call(result, args.p(), pos, has_spread, eval_scope_info_index);
                    }
                    _ => {
                        // Template literals in/after an Optional Chain not supported:
                        if optional_chaining {
                            self.impl_().report_message_at_pre_parser(
                                *self.scanner().peek_location(),
                                MessageTemplate::OptionalChainingNoTemplate,
                            );
                            return PreParser::failure_expression();
                        }
                        // Tagged Template
                        // DCHECK(Token::is_template(peek()));
                        result = self.parse_template_literal(result, self.position(), true);
                    }
                }
                if is_optional {
                    is_optional = false;
                }
            }
            if !Token::is_property_or_call(self.peek()) {
                break;
            }
        }
        if optional_chaining {
            return self.factory().new_optional_chain(result);
        }
        result
    }

    pub unsafe fn parse_member_with_present_new_prefixes_expression(&self) -> PreParserExpression {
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
        self.consume(TokenValue::New);
        let new_pos = self.position();
        self.check_stack_overflow();
        let mut result: PreParserExpression;
        if matches!(self.peek(), TokenValue::Import) {
            result = self.parse_import_expressions();
            if result.arrow().is_import_call_expression() {
                // new import() and new import.source() are never allowed.
                // new import().prop and new import.source().prop are not allowed as well.
                self.impl_().report_message_at_pre_parser(
                    *self.scanner().location(),
                    MessageTemplate::ImportCallNotNewExpression,
                );
                return PreParser::failure_expression();
            }
            // import.meta is a valid MemberExpression.
            result = self.parse_member_expression_continuation(result);
        } else if matches!(self.peek(), TokenValue::Period) {
            result = self.parse_new_target_expression();
            return self.parse_member_expression_continuation(result);
        } else {
            result = self.parse_member_expression::<PreParserExpression>();
            if result.arrow().is_super_call_reference() {
                // new super() is never allowed
                self.impl_().report_message_at_pre_parser(*self.scanner().location(), MessageTemplate::UnexpectedSuper);
                return PreParser::failure_expression();
            }
        }
        if matches!(self.peek(), TokenValue::LeftParen) {
            // NewExpression with arguments.
            let mut args = PreParserExpressionList::new(self.pointer_buffer());
            let mut has_spread = false;
            self.parse_arguments(args.p(), has_spread.p(), ParsingArrowHeadFlag::CertainlyNotArrowHead);
            result = self.factory().new_call_new(result.p(), args.p(), new_pos, has_spread);
            // The expression can still continue with . or [ after the arguments.
            return self.parse_member_expression_continuation(result);
        }
        if matches!(self.peek(), TokenValue::QuestionPeriod) {
            self.impl_()
                .report_message_at_pre_parser(*self.scanner().peek_location(), MessageTemplate::OptionalChainingNoNew);
            return PreParser::failure_expression();
        }
        // NewExpression without arguments.
        let mut args = PreParserExpressionList::new(self.pointer_buffer());
        self.factory().new_call_new(result.p(), args.p(), new_pos, false)
    }

    pub unsafe fn parse_function_expression(&self) -> PreParserExpression {
        self.consume(TokenValue::Function);
        let function_token_position = self.position();
        let function_kind: FunctionKind =
            if self.check(TokenValue::Mul) { FunctionKind::GeneratorFunction } else { FunctionKind::NormalFunction };
        let mut name = PreParser::null_identifier();
        let is_strict_reserved_name = Token::is_strict_reserved_word(self.peek());
        let mut function_name_location = ScannerLocation::invalid();
        let mut function_syntax_kind = FunctionSyntaxKind::AnonymousExpression;
        if self.impl_().parsing_dynamic_function_declaration() {
            // We don't want dynamic functions to actually declare their name
            // "anonymous". We just want that name in the toString().
            self.consume(TokenValue::Identifier);
        // DCHECK_IMPLIES(!has_error(), scanner()->current_symbol(ast_value_factory()) ==
        //     ast_value_factory()->anonymous_string());
        } else if self.peek_any_identifier() {
            name = self.parse_identifier_with_function_kind(function_kind);
            function_name_location = *self.scanner().location();
            function_syntax_kind = FunctionSyntaxKind::NamedExpression;
        }
        let result = self.impl_().parse_function_literal(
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
            self.language_mode(),
            Ptr::null(),
        );
        // TODO(verwaest): FailureFunctionLiteral?
        if PreParser::is_null_pre_parser_expression(result) {
            return PreParser::failure_expression();
        }
        result
    }

    pub unsafe fn parse_import_expressions(&self) -> PreParserExpression {
        // import_call[Yield, Await] :
        //   import ( AssignmentExpression[+In, ?Yield, ?Await] )
        //   import . source ( AssignmentExpression[+In, ?Yield, ?Await] )
        //   import . defer ( AssignmentExpression[+In, ?Yield, ?Await] )
        //
        // ImportMeta : import . meta

        self.consume(TokenValue::Import);
        let pos = self.position();
        let mut phase = ModuleImportPhase::Evaluation;
        // Distinguish import meta and import phase calls.
        if self.check(TokenValue::Period) {
            if V8_FLAGS.js_source_phase_imports.to_value()
                && self.check_contextual_keyword(self.ast_value_factory().source_string())
            {
                phase = ModuleImportPhase::Source;
            } else if V8_FLAGS.js_defer_import_eval.to_value()
                && self.check_contextual_keyword(self.ast_value_factory().defer_string())
            {
                phase = ModuleImportPhase::Defer;
            } else {
                self.expect_contextual_keyword(self.ast_value_factory().meta_string(), c"import.meta".p(), pos);
                if !self.has_module_in_scope_chain() && !self.is_parsing_while_debugging() {
                    self.impl_().report_message_at_pre_parser(
                        *self.scanner().location(),
                        MessageTemplate::ImportMetaOutsideModule,
                    );
                    return PreParser::failure_expression();
                }
                return self.impl_().import_meta_expression(pos);
            }
        }
        if !matches!(self.peek(), TokenValue::LeftParen) {
            if !self.flags().is_module() {
                self.impl_()
                    .report_message_at_pre_parser(*self.scanner().location(), MessageTemplate::ImportOutsideModule);
            } else {
                self.report_unexpected_token(self.next());
            }
            return PreParser::failure_expression();
        }
        self.consume(TokenValue::LeftParen);
        if matches!(self.peek(), TokenValue::RightParen) {
            self.impl_()
                .report_message_at_pre_parser(*self.scanner().location(), MessageTemplate::ImportMissingSpecifier);
            return PreParser::failure_expression();
        }
        let _scope = rt::scoped(AcceptINScope::new(self.p(), true));
        let specifier = self.parse_assignment_expression::<PreParserExpression>();
        // DCHECK_IMPLIES(phase == ModuleImportPhase::Source, v8_flags.js_source_phase_imports);
        // TODO(42204365): Enable import attributes with source phase import once
        // specified.
        if V8_FLAGS.harmony_import_attributes.to_value()
            && !matches!(phase, ModuleImportPhase::Source)
            && self.check(TokenValue::Comma)
        {
            if self.check(TokenValue::RightParen) {
                // A trailing comma allowed after the specifier.
                return self.factory().new_import_call_expression(specifier.p(), phase, pos);
            } else {
                let import_options = self.parse_assignment_expression::<PreParserExpression>();
                // A trailing comma is allowed after the import
                // attributes.
                self.check(TokenValue::Comma);
                self.expect(TokenValue::RightParen);
                return self.factory().new_import_call_expression_pre_parser_expression(
                    specifier.p(),
                    phase,
                    import_options.p(),
                    pos,
                );
            }
        }
        self.expect(TokenValue::RightParen);
        self.factory().new_import_call_expression(specifier.p(), phase, pos)
    }

    pub unsafe fn parse_super_expression(&self) -> PreParserExpression {
        self.consume(TokenValue::Super);
        let pos = self.position();
        let scope = self.get_receiver_scope();
        let kind = scope.function_kind();
        if is_concise_method(kind) || is_accessor_function(kind) || is_class_constructor(kind) {
            if Token::is_property(self.peek()) {
                if matches!(self.peek(), TokenValue::Period) && matches!(self.peek_ahead(), TokenValue::PrivateName) {
                    self.consume(TokenValue::Period);
                    self.consume(TokenValue::PrivateName);
                    self.impl_().report_message(MessageTemplate::UnexpectedPrivateField);
                    return PreParser::failure_expression();
                }
                self.get_closure_scope().record_outer_super_property_usage();
                self.use_this();
                return self.impl_().new_super_property_reference(pos);
            }
            if matches!(self.peek(), TokenValue::QuestionPeriod) {
                self.consume(TokenValue::QuestionPeriod);
                self.impl_().report_message(MessageTemplate::OptionalChainingNoSuper);
                return PreParser::failure_expression();
            }
            // super() is only allowed in derived constructor. new super() is never
            // allowed; it's reported as an error by
            // parse_member_with_present_new_prefixes_expression.
            if matches!(self.peek(), TokenValue::LeftParen)
                && (is_derived_constructor(kind) || self.scope().get_closure_scope_mut().from_scope_info())
            {
                // TODO(rossberg): This might not be the correct FunctionState for the
                // method here.
                self.expression_scope().record_this_use();
                self.use_this();
                return self.impl_().new_super_call_reference(pos);
            }
        } else if self.scope().get_closure_scope_mut().from_scope_info() {
            if Token::is_property(self.peek()) {
                return self.impl_().new_super_property_reference(pos);
            }
            if matches!(self.peek(), TokenValue::LeftParen) {
                return self.impl_().new_super_call_reference(pos);
            }
        }
        self.impl_().report_message_at_pre_parser(*self.scanner().location(), MessageTemplate::UnexpectedSuper);
        PreParser::failure_expression()
    }

    pub unsafe fn parse_new_target_expression(&self) -> PreParserExpression {
        let pos = self.position();
        self.consume(TokenValue::Period);
        self.expect_contextual_keyword(self.ast_value_factory().target_string(), c"new.target".p(), pos);
        if !self.get_receiver_scope().is_function_scope() && !self.scope().get_closure_scope_mut().from_scope_info() {
            self.impl_().report_message_at_pre_parser(*self.scanner().location(), MessageTemplate::UnexpectedNewTarget);
            return PreParser::failure_expression();
        }
        self.impl_().new_target_expression(pos)
    }

    pub unsafe fn do_parse_member_expression_continuation(
        &self,
        mut expression: PreParserExpression,
    ) -> PreParserExpression {
        // DCHECK(Token::is_member(peek()));
        // Parses this part of MemberExpression:
        // ('[' Expression ']' | '.' Identifier | TemplateLiteral)*
        loop {
            match self.peek() {
                TokenValue::LeftBracket => {
                    self.consume(TokenValue::LeftBracket);
                    let mut pos = self.position();
                    let index = self.parse_expression::<PreParserExpression>();
                    expression = self.factory().new_property(expression.p(), index, pos);
                    self.expect(TokenValue::RightBracket);
                }
                TokenValue::Period => {
                    self.consume(TokenValue::Period);
                    let mut pos = self.peek_position();
                    let key = self.parse_property_or_private_property_name(true);
                    expression = self.factory().new_property(expression.p(), key, pos);
                }
                _ => {
                    // DCHECK(Token::is_template(peek()));
                    let pos: i32;
                    if matches!(self.scanner().current_token(), TokenValue::Identifier) {
                        pos = self.position();
                    } else {
                        pos = self.peek_position();
                        if expression.arrow().is_function_literal() {
                            // If the tag function looks like an IIFE, set_parenthesized() to
                            // force eager compilation.
                        }
                    }
                    expression = self.parse_template_literal(expression, pos, true);
                }
            }
            if !Token::is_member(self.peek()) {
                break;
            }
        }
        expression
    }

    #[inline(always)]
    pub unsafe fn parse_formal_parameter(&self, parameters: Ptr<PreParserFormalParameters>) {
        // FormalParameter[Yield,GeneratorParameter] :
        //   BindingElement[?Yield, ?GeneratorParameter]
        let pos = self.peek_position();
        let declaration_it = self.scope().declarations().end_mut();
        let pattern = self.parse_binding_pattern();
        if PreParser::is_identifier(pattern) {
            self.classify_parameter(PreParser::as_identifier(pattern), pos, self.end_position());
        } else {
            parameters.m().is_simple = false;
        }
        let mut initializer = PreParser::null_expression();
        if self.check(TokenValue::Assign) {
            parameters.m().is_simple = false;
            if parameters.has_rest {
                self.report_message(MessageTemplate::RestDefaultInitializer);
                return;
            }
            let _accept_in_scope = rt::scoped(AcceptINScope::new(self.p(), true));
            initializer = self.parse_assignment_expression::<PreParserExpression>();
        }
        let declaration_end = self.scope().declarations().end_mut();
        let initializer_end = self.end_position();
        while !declaration_it.eq(declaration_end) {
            declaration_it.arrow().var().set_initializer_position(initializer_end);
            declaration_it.inc();
        }
        self.impl_().add_formal_parameter(
            parameters,
            pattern.p(),
            initializer.p(),
            self.end_position(),
            parameters.has_rest,
        );
    }

    pub unsafe fn parse_formal_parameter_list(&self, parameters: Ptr<PreParserFormalParameters>) {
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
        let _scope = rt::scoped(<ParameterParsingScope<PreParser>>::new(self.impl_(), parameters));
        // DCHECK_EQ(0, parameters->arity);
        if !matches!(self.peek(), TokenValue::RightParen) {
            loop {
                parameters.m().has_rest = self.check(TokenValue::Ellipsis);
                self.parse_formal_parameter(parameters);
                if parameters.has_rest {
                    parameters.m().is_simple = false;
                    if matches!(self.peek(), TokenValue::Comma) {
                        self.impl_().report_message_at_pre_parser(
                            *self.scanner().peek_location(),
                            MessageTemplate::ParamAfterRest,
                        );
                        return;
                    }
                    break;
                }
                if !self.check(TokenValue::Comma) {
                    break;
                }
                if matches!(self.peek(), TokenValue::RightParen) {
                    // allow the trailing comma
                    break;
                }
            }
        }
        // receiver
        if parameters.arity.wrapping_add(1) > Code::MAX_ARGUMENTS {
            self.report_message(MessageTemplate::TooManyParameters);
            return;
        }
        self.impl_().declare_formal_parameters(parameters);
    }

    pub unsafe fn parse_variable_declarations(
        &self,
        var_context: VariableDeclarationContext,
        parsing_result: Ptr<DeclarationParsingResult<PreParser>>,
        names: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) {
        // VariableDeclarations ::
        //   ('var' | 'const' | 'let' | 'using' | 'await using') (Identifier ('='
        //   AssignmentExpression)?)+[',']
        //
        // ES6:
        // FIXME(marja, nikolaos): Add an up-to-date comment about ES6 variable
        // declaration syntax.

        // DCHECK_NOT_NULL(parsing_result);
        parsing_result.m().descriptor.kind = VariableKind::NORMAL_VARIABLE;
        parsing_result.m().descriptor.declaration_pos = self.peek_position();
        parsing_result.m().descriptor.initialization_pos = self.peek_position();
        let mut target_scope = self.scope();
        match self.peek() {
            TokenValue::Var => {
                parsing_result.m().descriptor.mode = VariableMode::Var;
                target_scope = self.scope().get_declaration_scope().cast();
                self.consume(TokenValue::Var);
            }
            TokenValue::Const => {
                self.consume(TokenValue::Const);
                // DCHECK_NE(var_context, Statement);
                parsing_result.m().descriptor.mode = VariableMode::Const;
            }
            TokenValue::Let => {
                self.consume(TokenValue::Let);
                // DCHECK_NE(var_context, Statement);
                parsing_result.m().descriptor.mode = VariableMode::Let;
            }
            TokenValue::Using => {
                // using [no LineTerminator here] BindingList[?In, ?Yield, ?Await,
                // ~Pattern] ;
                self.consume(TokenValue::Using);
                // DCHECK_NE(var_context, Statement);
                // DCHECK(is_using_allowed());
                // DCHECK(!scanner()->has_line_terminator_before_next());
                // DCHECK(peek() != Token::LeftBracket && peek() != Token::LeftBrace);
                self.impl_().count_usage(UseCounterFeature::ExplicitResourceManagement);
                parsing_result.m().descriptor.mode = VariableMode::Using;
            }
            TokenValue::Await => {
                // CoverAwaitExpressionAndAwaitUsingDeclarationHead[?Yield] [no
                // LineTerminator here] BindingList[?In, ?Yield, +Await, ~Pattern];
                self.consume(TokenValue::Await);
                if self.scanner().literal_contains_escapes() {
                    self.impl_().report_unexpected_token(TokenValue::EscapedKeyword);
                }
                // DCHECK_NE(var_context, Statement);
                // DCHECK(is_using_allowed());
                // DCHECK(is_await_allowed());
                self.consume(TokenValue::Using);
                // DCHECK(!scanner()->has_line_terminator_before_next());
                // DCHECK(peek() != Token::LeftBracket && peek() != Token::LeftBrace);
                self.impl_().count_usage(UseCounterFeature::ExplicitResourceManagement);
                parsing_result.m().descriptor.mode = VariableMode::AwaitUsing;
                if !target_scope.has_await_using_declaration() {
                    self.function_state.add_suspend();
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
            >(self.impl_(), parsing_result.descriptor.mode, names)
        );
        let declaration_it = target_scope.declarations().end_mut();
        let bindings_start = self.peek_position();
        loop {
            // Parse binding pattern.
            let decl_pos = self.peek_position();
            // Check for an identifier first, so that we can elide the pattern in cases
            // where there is no initializer (and so no proxy needs to be created).
            let name: PreParserIdentifier;
            let pattern: PreParserExpression;
            if Token::is_any_identifier(self.peek()) {
                name = self.parse_and_classify_identifier(self.next());
                if is_strict(self.language_mode()) && self.impl_().is_eval_or_arguments(name) {
                    self.impl_()
                        .report_message_at_pre_parser(*self.scanner().location(), MessageTemplate::StrictEvalArguments);
                    return;
                }
                if matches!(self.peek(), TokenValue::Assign)
                    || (matches!(var_context, VariableDeclarationContext::ForStatement) && self.peek_in_or_of())
                    || matches!(parsing_result.descriptor.mode, VariableMode::Let)
                {
                    // Assignments need the variable expression for the assignment LHS, and
                    // for of/in will need it later, so create the expression now.
                    pattern = self.impl_().expression_from_identifier(name.p(), decl_pos);
                } else {
                    // Otherwise, elide the variable expression and just declare it.
                    self.impl_().declare_identifier(name, decl_pos);
                    pattern = PreParser::null_expression();
                }
            } else if !matches!(parsing_result.descriptor.mode, VariableMode::Using | VariableMode::AwaitUsing) {
                name = PreParser::null_identifier();
                pattern = self.parse_binding_pattern();
            // DCHECK(!impl()->is_identifier(pattern));
            } else {
                // `using` declarations should have an identifier.
                self.impl_().report_message_at_i8::<6>(
                    *self.scanner.peek_location(),
                    MessageTemplate::DeclarationMissingInitializer,
                    Ptr::new(rt::literal(b"using\0")),
                );
                return;
            }
            let mut variable_loc = *self.scanner().location();
            let mut value = PreParser::null_expression();
            let mut value_beg_pos = NO_SOURCE_POSITION;
            if self.check(TokenValue::Assign) {
                // DCHECK(!impl()->is_null(pattern));
                {
                    value_beg_pos = self.peek_position();
                    let _scope = rt::scoped(AcceptINScope::new(
                        self.p(),
                        !matches!(var_context, VariableDeclarationContext::ForStatement),
                    ));
                    value = self.parse_assignment_expression::<PreParserExpression>();
                }
                variable_loc.end_pos = self.end_position();
                if !parsing_result.first_initializer_loc.is_valid() {
                    parsing_result.m().first_initializer_loc = variable_loc;
                }
                // Don't infer if it is "a = function(){...}();"-like expression.
                if PreParser::is_identifier(pattern) {
                    if !value.arrow().is_call() && !value.arrow().is_call_new() {}
                }
            } else if !matches!(var_context, VariableDeclarationContext::ForStatement) || !self.peek_in_or_of() {
                // ES6 'const' and binding patterns require initializers.
                if is_immutable_lexical_variable_mode(parsing_result.descriptor.mode)
                    || PreParser::is_null_pre_parser_identifier(name)
                {
                    self.impl_().report_message_at::<i8>(
                        ScannerLocation::with_beg_pos(decl_pos, self.end_position()),
                        MessageTemplate::DeclarationMissingInitializer,
                        if PreParser::is_null_pre_parser_identifier(name) {
                            c"destructuring".p()
                        } else {
                            immutable_lexical_variable_mode_to_string(parsing_result.descriptor.mode)
                        },
                    );
                    return;
                }
                // 'let x' initializes 'x' to undefined.
                if matches!(parsing_result.descriptor.mode, VariableMode::Let) {
                    value = self.factory().new_undefined_literal(self.position());
                }
            }
            let initializer_position = self.end_position();
            let declaration_end = target_scope.declarations().end_mut();
            while !declaration_it.eq(declaration_end) {
                declaration_it.arrow().var().set_initializer_position(initializer_position);
                declaration_it.inc();
            }
            // Patterns should be elided iff. they don't have an initializer.
            // DCHECK_IMPLIES(impl()->is_null(pattern), impl()->is_null(value) || (var_context == ForStatement &&
            //     peek_in_or_of()));
            let mut decl = <DeclarationParsingResultDeclaration<PreParser>>::new(pattern, value);
            decl.value_beg_pos = value_beg_pos;
            parsing_result.declarations.push_back_copy(decl);
            if !self.check(TokenValue::Comma) {
                break;
            }
        }
        parsing_result.m().bindings_loc = ScannerLocation::with_beg_pos(bindings_start, self.end_position());
    }

    pub unsafe fn parse_function_declaration(&self) -> PreParserStatement {
        self.consume(TokenValue::Function);
        let pos = self.position();
        let flags = ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsNormal);
        if self.check(TokenValue::Mul) {
            self.impl_().report_message_at_pre_parser(
                *self.scanner().location(),
                MessageTemplate::GeneratorInSingleStatementContext,
            );
            return PreParser::null_statement();
        }
        self.parse_hoistable_declaration_i32(pos, flags, Ptr::null(), false)
    }

    pub unsafe fn parse_hoistable_declaration_i32(
        &self,
        pos: i32,
        flags: ParseFunctionFlags,
        names: Ptr<ZoneList<Ptr<AstRawString>>>,
        default_export: bool,
    ) -> PreParserStatement {
        self.check_stack_overflow();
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

        // DCHECK_IMPLIES((flags & ParseFunctionFlag::IsAsync) != 0, (flags & ParseFunctionFlag::IsGenerator) == 0);
        if bitand_4(flags, ParseFunctionFlag::IsAsync).to_mask_type() != 0 && self.check(TokenValue::Mul) {
            // Async generator
            flags.bitor_assign(ParseFunctionFlag::IsGenerator);
        }
        let mut name = PreParserIdentifier::new();
        let mut name_validity = FunctionNameValidity::FunctionNameIsStrictReserved;
        let mut variable_name = PreParserIdentifier::new();
        if matches!(self.peek(), TokenValue::LeftParen) {
            if default_export {
                name_validity = FunctionNameValidity::SkipFunctionNameCheck;
            } else {
                self.report_message(MessageTemplate::MissingFunctionName);
                return PreParser::null_statement();
            }
        } else {
            let is_strict_reserved = Token::is_strict_reserved_word(self.peek());
            name = self.parse_identifier();
            name_validity = if is_strict_reserved {
                FunctionNameValidity::FunctionNameIsStrictReserved
            } else {
                FunctionNameValidity::FunctionNameValidityUnknown
            };
            variable_name = name;
        }
        let function_kind = self.function_kind_for(flags);
        let function = self.impl_().parse_function_literal(
            name,
            *self.scanner().location(),
            name_validity,
            function_kind,
            pos,
            FunctionSyntaxKind::Declaration,
            self.language_mode(),
            Ptr::null(),
        );
        // In ES6, a function behaves as a lexical binding, except in
        // a script scope, or the initial scope of eval or another function.
        let mode: VariableMode = if !self.scope().is_declaration_scope() || self.scope().is_module_scope() {
            VariableMode::Let
        } else {
            VariableMode::Var
        };
        // Async functions don't undergo sloppy mode block scoped hoisting, and don't
        // allow duplicates in a block. Both are represented by the
        // sloppy_block_functions. Don't add them to the map for async functions.
        // Generators are also supposed to be prohibited; currently doing this behind
        // a flag and UseCounting violations to assess web compatibility.
        let kind: VariableKind = if is_sloppy(self.language_mode())
            && !self.scope().is_declaration_scope()
            && flags.eq_2(ParseFunctionFlag::IsNormal)
        {
            VariableKind::SLOPPY_BLOCK_FUNCTION_VARIABLE
        } else {
            VariableKind::NORMAL_VARIABLE
        };
        self.impl_().declare_function(variable_name, function.p(), mode, kind, pos, self.end_position(), names)
    }

    pub unsafe fn parse_class_declaration(
        &self,
        names: Ptr<ZoneList<Ptr<AstRawString>>>,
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

        let class_token_pos = self.position();
        let mut name = self.impl_().empty_identifier_string();
        let is_strict_reserved = Token::is_strict_reserved_word(self.peek());
        let mut variable_name = PreParser::null_identifier();
        if !(default_export
            && (matches!(self.peek(), TokenValue::Extends) || matches!(self.peek(), TokenValue::LeftBrace)))
        {
            name = self.parse_identifier();
            variable_name = name;
        }
        rt::object!(
            ExpressionParsingScope<ParserTypesPreParser>,
            no_expression_scope = <ExpressionParsingScope<ParserTypesPreParser>>::construct::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(self.impl_(), ExpressionScopeScopeType::Expression)
        );
        let value = self.parse_class_literal(
            self.scope(),
            name,
            *self.scanner().location(),
            is_strict_reserved,
            class_token_pos,
        );
        no_expression_scope.validate_expression();
        let end_pos = self.position();
        self.impl_().declare_class(variable_name, value.p(), names, class_token_pos, end_pos)
    }

    pub unsafe fn parse_native_declaration(&self) -> PreParserStatement {
        self.function_state.disable_optimization(BailoutReason::NativeFunctionLiteral);
        let pos = self.peek_position();
        self.consume(TokenValue::Function);
        // Allow "eval" or "arguments" for backward compatibility.
        let name = self.parse_identifier();
        self.expect(TokenValue::LeftParen);
        if !matches!(self.peek(), TokenValue::RightParen) {
            loop {
                self.parse_identifier();
                if !self.check(TokenValue::Comma) {
                    break;
                }
            }
        }
        self.expect(TokenValue::RightParen);
        self.expect(TokenValue::Semicolon);
        self.impl_().declare_native(name.p(), pos)
    }

    pub unsafe fn parse_function_body(
        &self,
        body: Ptr<PreParserScopedStatementList>,
        function_name: PreParserIdentifier,
        pos: i32,
        parameters: Ptr<PreParserFormalParameters>,
        kind: FunctionKind,
        function_syntax_kind: FunctionSyntaxKind,
        body_type: FunctionBodyType,
    ) {
        self.check_stack_overflow();
        is_resumable_function(kind);
        let function_scope = parameters.scope;
        let mut inner_scope = function_scope;
        // Building the parameter initialization block declares the parameters.
        // TODO(verwaest): Rely on ArrowHeadParsingScope instead.
        if !parameters.is_simple {
            if self.has_error() {
                return;
            }
            (*body).add(Ptr::to(&mut self.impl_().build_parameter_initialization_block(parameters).base));
            if self.has_error() {
                return;
            }
            inner_scope = self.new_varblock_scope();
            inner_scope.set_start_position(self.position());
        }
        let mut inner_body = PreParserScopedStatementList::new(self.pointer_buffer());
        {
            let _block_state = rt::scoped(ParserBaseBlockState::<PreParser>::new(self.scope.p(), inner_scope.cast()));
            if matches!(body_type, FunctionBodyType::Expression) {
                let expression = self.parse_assignment_expression::<PreParserExpression>();
                inner_body.add(Ptr::to(&mut self.build_return_statement(expression, expression.arrow().position())));
            } else {
                let _scope = rt::scoped(AcceptINScope::new(self.p(), true));
                // DCHECK_EQ(FunctionBodyType::Block, body_type);
                // If we are parsing the source as if it is wrapped in a function, the
                // source ends without a closing brace.
                let closing_token: TokenValue = if matches!(function_syntax_kind, FunctionSyntaxKind::Wrapped) {
                    TokenValue::Eos
                } else {
                    TokenValue::RightBrace
                };
                if is_async_generator_function(kind) {
                    self.impl_().parse_async_generator_function_body(pos, kind, inner_body.p());
                } else if is_generator_function(kind) {
                    self.impl_().parse_generator_function_body(pos, kind, inner_body.p());
                } else {
                    self.parse_statement_list(inner_body.p(), closing_token);
                    if is_async_function(kind) {
                        inner_scope.set_end_position(self.end_position());
                    }
                }
                if is_derived_constructor(kind) {
                    // Derived constructors are implemented by returning `this` when the
                    // original return value is undefined, so always use `this`.
                    rt::object!(
                        ExpressionParsingScope<ParserTypesPreParser>,
                        expression_scope = <ExpressionParsingScope<ParserTypesPreParser>>::construct::<
                            PreParserFuncNameInferrer,
                            PreParserFactory,
                            PreParserFormalParameters,
                            PreParserStatement,
                        >(self.impl_(), ExpressionScopeScopeType::Expression)
                    );
                    self.use_this();
                    expression_scope.validate_expression();
                }
                if is_strict(self.language_mode()) {
                    self.check_strict_octal_literal(function_scope.start_position(), self.peek_end_position());
                }
                self.expect(closing_token);
            }
        }
        self.scope().set_end_position(self.end_position());
        let mut allow_duplicate_parameters = false;
        self.check_conflicting_var_declarations(inner_scope);
        if parameters.is_simple {
            // DCHECK_EQ(inner_scope, function_scope);
            if is_sloppy(function_scope.language_mode()) {
                self.impl_().insert_sloppy_block_function_var_bindings(function_scope);
            }
            allow_duplicate_parameters = is_sloppy(function_scope.language_mode()) && !is_concise_method(kind);
        } else {
            // DCHECK_NOT_NULL(inner_scope);
            // DCHECK_EQ(function_scope, scope());
            // DCHECK_EQ(function_scope, inner_scope->outer_scope());
            self.impl_().set_language_mode(function_scope.cast(), inner_scope.language_mode());
            if is_sloppy(inner_scope.language_mode()) {
                self.impl_().insert_sloppy_block_function_var_bindings(inner_scope);
            }
            inner_scope.set_end_position(self.end_position());
            if !inner_scope.finalize_block_scope().is_null() {
                let inner_block = self.factory().new_block_bool_pre_parser_scoped_statement_list(true, inner_body);
                inner_block.arrow().set_scope(inner_scope.cast());
                if !self.impl_().has_checked_syntax() {
                    let conflict = inner_scope
                        .find_variable_declared_in(function_scope.cast(), VariableMode::LAST_LEXICAL_VARIABLE_MODE);
                    if !conflict.is_null() {
                        self.impl_().report_var_redeclaration_in(conflict, inner_scope.cast());
                    }
                }
                // According to
                // https://tc39.es/ecma262/#sec-functiondeclarationinstantiation step
                // 27,28 when hasParameterExpressions is true, we need bind var declared
                // arguments to "arguments exotic object", so we here first declare
                // "arguments exotic object", then var declared arguments will be
                // initialized with "arguments exotic object"
                if !is_arrow_function(kind) {
                    function_scope.declare_arguments(self.ast_value_factory());
                }
            }
        }
        self.validate_formal_parameters(self.language_mode(), parameters, allow_duplicate_parameters);
        if !is_arrow_function(kind) {
            function_scope.declare_arguments(self.ast_value_factory());
        }
        self.impl_().declare_function_name_var_pre_parser_identifier(
            function_name,
            function_syntax_kind,
            function_scope,
        );
    }

    pub unsafe fn check_arity_restrictions(
        &self,
        param_count: i32,
        function_kind: FunctionKind,
        has_rest: bool,
        formals_start_pos: i32,
        formals_end_pos: i32,
    ) {
        if self.impl_().has_checked_syntax() {
            return;
        }
        if is_getter_function(function_kind) {
            if param_count != 0 {
                self.impl_().report_message_at_pre_parser(
                    ScannerLocation::with_beg_pos(formals_start_pos, formals_end_pos),
                    MessageTemplate::BadGetterArity,
                );
            }
        } else if is_setter_function(function_kind) {
            if param_count != 1 {
                self.impl_().report_message_at_pre_parser(
                    ScannerLocation::with_beg_pos(formals_start_pos, formals_end_pos),
                    MessageTemplate::BadSetterArity,
                );
            }
            if has_rest {
                self.impl_().report_message_at_pre_parser(
                    ScannerLocation::with_beg_pos(formals_start_pos, formals_end_pos),
                    MessageTemplate::BadSetterRestParameter,
                );
            }
        }
    }

    pub unsafe fn parse_arrow_function_literal(
        &self,
        formal_parameters: Ptr<PreParserFormalParameters>,
        function_literal_id: i32,
        could_be_immediately_invoked: bool,
    ) -> PreParserExpression {
        let timer = ElapsedTimer::new();
        if V8_FLAGS.log_function_events.to_value() {
            timer.start();
        }
        // DCHECK_IMPLIES(!has_error(), peek() == Token::Arrow);
        if !self.impl_().has_checked_syntax() && self.scanner.has_line_terminator_before_next() {
            // No line terminator allowed between the parameters and the arrow:
            // ArrowFunction[In, Yield, Await] :
            //   ArrowParameters[?Yield, ?Await] [no LineTerminator here] =>
            //   ConciseBody[?In]
            // If the next token is not `=>`, it's a syntax error anyway.
            self.impl_().report_unexpected_token_at(*self.scanner.peek_location(), TokenValue::Arrow);
            return PreParser::failure_expression();
        }
        let mut expected_property_count: i32 = 0;
        let kind = formal_parameters.scope.function_kind();
        let compile_hint_position = formal_parameters.scope.start_position();
        let mut eager_compile_hint: EagerCompileHint = if could_be_immediately_invoked
            || (self.compile_hints_magic_enabled && self.scanner.saw_magic_comment_compile_hints_all())
            || (self.compile_hints_per_function_magic_enabled
                && self.scanner.has_per_function_compile_hint(compile_hint_position))
        {
            EagerCompileHint::ShouldEagerCompile
        } else {
            self.default_eager_compile_hint
        };
        eager_compile_hint = self.impl_().get_embedder_compile_hint(eager_compile_hint, compile_hint_position);
        let can_preparse =
            self.impl_().parse_lazily() && matches!(eager_compile_hint, EagerCompileHint::ShouldLazyCompile);
        let is_lazy_top_level_function =
            can_preparse && self.impl_().allows_lazy_parsing_without_unresolved_variables();
        let should_preparse =
            is_lazy_top_level_function || self.impl_().can_skip_inner_arrow_function(formal_parameters, can_preparse);
        let mut has_braces = true;
        let mut produced_preparse_data: Ptr<ProducedPreparseData> = Ptr::null();
        let mut body = PreParserScopedStatementList::new(self.pointer_buffer());
        let suspend_count: i32 = {
            rt::object!(
                ParserBaseFunctionState<PreParser>,
                function_state = <ParserBaseFunctionState<PreParser>>::construct(
                    self.function_state.p(),
                    self.scope.p(),
                    formal_parameters.scope
                )
            );
            self.consume(TokenValue::Arrow);
            if matches!(self.peek(), TokenValue::LeftBrace) {
                // Multiple statement body
                // DCHECK_EQ(scope(), formal_parameters.scope);
                if should_preparse {
                    // FIXME(marja): Arrow function parameters will be parsed even if the
                    // body is preparsed; move relevant parts of parameter handling to
                    // simulate consistent parameter handling.

                    // Building the parameter initialization block declares the parameters.
                    // TODO(verwaest): Rely on ArrowHeadParsingScope instead.
                    if !formal_parameters.is_simple {
                        self.impl_().build_parameter_initialization_block(formal_parameters);
                        if self.has_error() {
                            return PreParser::failure_expression();
                        }
                    }
                    // For arrow functions, we don't need to retrieve data about function
                    // parameters.
                    let mut dummy_num_parameters: i32 = -1;
                    let mut dummy_function_length: i32 = -1;
                    // DCHECK(is_arrow_function(kind));
                    let did_preparse_successfully = self.impl_().skip_function(
                        function_literal_id,
                        Ptr::null(),
                        kind,
                        FunctionSyntaxKind::AnonymousExpression,
                        formal_parameters.scope,
                        dummy_num_parameters.p(),
                        dummy_function_length.p(),
                        produced_preparse_data.p(),
                    );
                    if did_preparse_successfully {
                        // The preparser stops in front of the token at which it found an
                        // error, a function that is parsed in full takes that token when it
                        // expects its closing brace. Take it here, too: an error that the
                        // parser reports at the current token must not replace the first one.
                        if !is_lazy_top_level_function && self.has_error() {
                            self.next();
                        }
                        // Validate parameter names. We can do this only after preparsing the
                        // function, since the function can declare itself strict.
                        self.validate_formal_parameters(self.language_mode(), formal_parameters, false);
                    } else {
                        // In case we did not sucessfully preparse the function because of an
                        // unidentified error we do a full reparse to return the error.
                        // Parse again in the outer scope, since the language mode may change.
                        let _block_state = rt::scoped(ParserBaseBlockState::<PreParser>::new(
                            self.scope.p(),
                            self.scope().outer_scope(),
                        ));
                        self.parse_conditional_expression::<PreParserExpression>();
                        // Reparsing the head may have caused a stack overflow.
                        if self.has_error() {
                            return PreParser::failure_expression();
                        }
                        let function_scope = self.next_arrow_function_info.scope;
                        function_scope.set_start_position(formal_parameters.scope.start_position());
                        rt::object!(
                            ParserBaseFunctionState<PreParser>,
                            inner_function_state = <ParserBaseFunctionState<PreParser>>::construct(
                                self.function_state.p(),
                                self.scope.p(),
                                function_scope
                            )
                        );
                        let mut parameters = PreParserFormalParameters::new(function_scope);
                        parameters.set_strict_parameter_error(
                            self.next_arrow_function_info.strict_parameter_error_location,
                            self.next_arrow_function_info.strict_parameter_error_message,
                        );
                        parameters.is_simple = function_scope.has_simple_parameters();
                        self.next_arrow_function_info.reset();
                        self.consume(TokenValue::Arrow);
                        self.consume(TokenValue::LeftBrace);
                        let _body_parsing_scope =
                            rt::scoped(FunctionParsingScope::<PreParser, ParserTypesPreParser>::new(self.impl_()));
                        self.parse_function_body(
                            body.p(),
                            PreParser::null_identifier(),
                            NO_SOURCE_POSITION,
                            parameters.p(),
                            kind,
                            FunctionSyntaxKind::AnonymousExpression,
                            FunctionBodyType::Block,
                        );
                        check!(self.has_error(), c"has_error()");
                        return PreParser::failure_expression();
                    }
                } else {
                    self.consume(TokenValue::LeftBrace);
                    let _body_parsing_scope =
                        rt::scoped(FunctionParsingScope::<PreParser, ParserTypesPreParser>::new(self.impl_()));
                    self.parse_function_body(
                        body.p(),
                        PreParser::null_identifier(),
                        NO_SOURCE_POSITION,
                        formal_parameters,
                        kind,
                        FunctionSyntaxKind::AnonymousExpression,
                        FunctionBodyType::Block,
                    );
                    expected_property_count = function_state.expected_property_count();
                }
            } else {
                // Single-expression body
                has_braces = false;
                let _body_parsing_scope =
                    rt::scoped(FunctionParsingScope::<PreParser, ParserTypesPreParser>::new(self.impl_()));
                self.parse_function_body(
                    body.p(),
                    PreParser::null_identifier(),
                    NO_SOURCE_POSITION,
                    formal_parameters,
                    kind,
                    FunctionSyntaxKind::AnonymousExpression,
                    FunctionBodyType::Expression,
                );
                expected_property_count = function_state.expected_property_count();
            }
            formal_parameters.scope.set_end_position(self.end_position());
            // Validate strict mode.
            if is_strict(self.language_mode()) {
                self.check_strict_octal_literal(formal_parameters.scope.start_position(), self.end_position());
            }
            function_state.suspend_count()
        };
        let function_literal = self.factory().new_function_literal(
            Ptr::to(&mut self.impl_().empty_identifier_string()),
            formal_parameters.scope.cast(),
            body,
            expected_property_count,
            formal_parameters.num_parameters(),
            formal_parameters.function_length,
            ParameterFlag::NoDuplicateParameters,
            FunctionSyntaxKind::AnonymousExpression,
            eager_compile_hint,
            formal_parameters.scope.start_position(),
            has_braces,
            function_literal_id,
        );
        if V8_FLAGS.log_function_events.to_value() {
            let scope = formal_parameters.scope.cast::<Scope>();
            let ms = timer.elapsed().in_milliseconds_f();
            let event_name: Ptr<i8> = if is_lazy_top_level_function {
                c"preparse-no-resolution".p()
            } else if should_preparse && has_braces {
                c"preparse-resolution".p()
            } else {
                c"parse".p()
            };
            let name = c"arrow function".p();
            self.v8_file_logger.function_event_str(
                event_name,
                self.flags().script_id(),
                ms,
                scope.start_position(),
                scope.end_position(),
                name,
                rt::strlen(name),
                true,
            );
        }
        function_literal
    }

    pub unsafe fn parse_class_expression(&self, outer_scope: Ptr<Scope>) -> PreParserExpression {
        self.consume(TokenValue::Class);
        let class_token_pos = self.position();
        let mut name = self.impl_().empty_identifier_string();
        let mut is_strict_reserved_name = false;
        let mut class_name_location = ScannerLocation::invalid();
        if self.peek_any_identifier() {
            name = self.parse_and_classify_identifier(self.next());
            class_name_location = *self.scanner().location();
            is_strict_reserved_name = Token::is_strict_reserved_word(self.scanner().current_token());
        }
        self.parse_class_literal(outer_scope, name, class_name_location, is_strict_reserved_name, class_token_pos)
    }

    pub unsafe fn parse_class_literal(
        &self,
        outer_scope: Ptr<Scope>,
        name: PreParserIdentifier,
        class_name_location: ScannerLocation,
        name_is_strict_reserved: bool,
        class_token_pos: i32,
    ) -> PreParserExpression {
        let is_anonymous = self.impl_().is_empty_identifier(name);
        // All parts of a ClassDeclaration and ClassExpression are strict code.
        if !self.impl_().has_checked_syntax() && !is_anonymous {
            if name_is_strict_reserved {
                self.impl_()
                    .report_message_at_pre_parser(class_name_location, MessageTemplate::UnexpectedStrictReserved);
                return PreParser::failure_expression();
            }
            if self.impl_().is_eval_or_arguments(name) {
                self.impl_().report_message_at_pre_parser(class_name_location, MessageTemplate::StrictEvalArguments);
                return PreParser::failure_expression();
            }
        }
        let class_scope = self.new_class_scope(outer_scope, is_anonymous);
        let _block_state = rt::scoped(ParserBaseBlockState::<PreParser>::new(self.scope.p(), class_scope.cast()));
        self.raise_language_mode(LanguageMode::Strict);
        let _object_literal_scope_state =
            rt::scoped(ParserBaseBlockState::<PreParser>::new(self.object_literal_scope.p(), Ptr::null()));
        let mut class_info = <ClassInfo<PreParser>>::new(self.p());
        class_info.set_is_anonymous(is_anonymous);
        self.scope().set_start_position(class_token_pos);
        if self.check(TokenValue::Extends) {
            let _heritage = rt::scoped(HeritageParsingScope::new(class_scope));
            rt::object!(
                ExpressionParsingScope<ParserTypesPreParser>,
                scope = <ExpressionParsingScope<ParserTypesPreParser>>::construct::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    PreParserFormalParameters,
                    PreParserStatement,
                >(self.impl_(), ExpressionScopeScopeType::Expression)
            );
            class_info.extends = self.parse_left_hand_side_expression::<PreParserExpression>();
            scope.validate_expression();
        }
        self.expect(TokenValue::LeftBrace);
        self.parse_class_literal_body(class_info.p(), name, class_token_pos, TokenValue::RightBrace);
        self.check_strict_octal_literal(self.scope().start_position(), self.scope().end_position());
        let unresolvable = class_scope.resolve_private_names_partially();
        if !unresolvable.is_null() {
            self.impl_().report_message_at::<AstRawString>(
                ScannerLocation::with_beg_pos(unresolvable.position(), unresolvable.position().wrapping_add(1)),
                MessageTemplate::InvalidPrivateFieldResolution,
                unresolvable.raw_name(),
            );
            return PreParser::failure_expression();
        }
        if class_info.requires_brand() {
            class_scope.declare_brand_variable(self.ast_value_factory(), IsStaticFlag::NotStatic, NO_SOURCE_POSITION);
        }
        if class_scope.needs_home_object() {
            class_info.home_object_variable = class_scope.declare_home_object_variable(self.ast_value_factory());
            class_info.static_home_object_variable =
                class_scope.declare_static_home_object_variable(self.ast_value_factory());
        }
        let should_save_class_variable = class_scope.should_save_class_variable();
        if !class_info.is_anonymous() || should_save_class_variable {
            self.impl_().declare_class_variable(class_scope, name, class_info.p(), class_token_pos);
            if should_save_class_variable {
                class_scope.class_variable().set_is_used();
                class_scope.class_variable().force_context_allocation();
                // Static brand checks elide the hole check and can observe `the_hole`
                // before the class is initialized. Mark as assigned so `the_hole` is not
                // propagated across initialization.
                class_scope.class_variable().set_maybe_assigned();
            }
        }
        self.impl_().rewrite_class_literal(class_scope, name.p(), class_info.p(), class_token_pos)
    }

    pub unsafe fn parse_class_literal_body(
        &self,
        class_info: Ptr<ClassInfo<PreParser>>,
        name: PreParserIdentifier,
        class_token_pos: i32,
        end_token: TokenValue,
    ) {
        let has_extends = !PreParser::is_null_pre_parser_expression(class_info.extends);
        // 3 reserved arguments: class_boilerplate, constructor, super_class
        let mut expected_define_class_args: i32 = 3;
        while self.peek() != end_token {
            if self.check(TokenValue::Semicolon) {
                continue;
            }
            // Other threads may be ahead with the next methods.
            let skipped_methods = self.impl_().skip_methods_of_other_threads(
                Code::MAX_ARGUMENTS.wrapping_sub(expected_define_class_args),
                has_extends,
            );
            if skipped_methods != 0 {
                expected_define_class_args = expected_define_class_args.wrapping_add(skipped_methods);
                continue;
            }
            // Either we're parsing a `static { }` initialization block or a property.
            if matches!(self.peek(), TokenValue::Static) && matches!(self.peek_ahead(), TokenValue::LeftBrace) {
                self.parse_class_static_block::<_, _, _, _, PreParserBlock>(class_info);
                continue;
            }
            // If we haven't seen the constructor yet, it potentially is the next
            // property.
            let mut is_constructor = !class_info.has_seen_constructor;
            rt::scoped!(ParsePropertyInfo<PreParser, ParserTypesPreParser>, prop_info = <ParsePropertyInfo<PreParser, ParserTypesPreParser>>::new(self.p(), Ptr::null()));
            prop_info.position = PropertyPosition::ClassLiteral;
            let property = self.parse_class_property_definition(class_info, prop_info.p(), has_extends);
            if self.has_error() {
                return;
            }
            let property_kind = self.class_property_kind_for(prop_info.kind);
            if !class_info.has_static_computed_names() && prop_info.is_static && prop_info.is_computed_name {
                class_info.set_has_static_computed_names(true);
            }
            is_constructor &= class_info.has_seen_constructor;
            let is_field = matches!(property_kind, ClassLiteralPropertyKind::FIELD);
            if prop_info.is_private {
                // DCHECK(!is_constructor);
                class_info.set_requires_brand(class_info.requires_brand() | (!is_field && !prop_info.is_static));
                class_info.set_has_static_private_methods_or_accessors(
                    class_info.has_static_private_methods_or_accessors() | (prop_info.is_static && !is_field),
                );
                self.impl_().declare_private_class_member(
                    self.scope().as_class_scope_mut(),
                    prop_info.name.p(),
                    property.p(),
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
                self.impl_().report_message_at_pre_parser(
                    ScannerLocation::with_beg_pos(class_token_pos, self.position()),
                    MessageTemplate::TooManyArguments,
                );
                return;
            }
            if is_field {
                // DCHECK(!prop_info.is_private);
                // If we're reparsing, we might not have a class scope. We only need a
                // class scope if we have a computed name though, and in that case we're
                // certain that the current scope must be a class scope.
                let mut class_scope: Ptr<ClassScope> = Ptr::null();
                if prop_info.is_computed_name {
                    class_info.m().computed_field_count = class_info.computed_field_count.wrapping_add(1);
                    class_scope = self.scope().as_class_scope_mut();
                }
                self.impl_().declare_public_class_field(
                    class_scope,
                    property.p(),
                    prop_info.is_static,
                    prop_info.is_computed_name,
                    class_info,
                );
                continue;
            }
            if matches!(property_kind, ClassLiteralPropertyKind::AUTO_ACCESSOR) {
                // Private auto-accessors are handled above with the other private
                // properties.
                // DCHECK(!prop_info.is_private);
            }
        }
        if matches!(end_token, TokenValue::RightBrace) {
            self.check_strict_octal_literal(self.scope().start_position(), self.peek_end_position());
        }
        self.expect(end_token);
        self.scope().set_end_position(self.end_position());
    }

    pub unsafe fn parse_async_function_literal(&self) -> PreParserExpression {
        // AsyncFunctionLiteral ::
        //   async [no LineTerminator here] function ( FormalParameters[Await] )
        //       { AsyncFunctionBody }
        //
        //   async [no LineTerminator here] function BindingIdentifier[Await]
        //       ( FormalParameters[Await] ) { AsyncFunctionBody }
        // DCHECK_EQ(scanner()->current_token(), Token::Async);
        let pos = self.position();
        self.consume(TokenValue::Function);
        let mut name = PreParser::null_identifier();
        let mut syntax_kind = FunctionSyntaxKind::AnonymousExpression;
        let flags = ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsAsync);
        if self.check(TokenValue::Mul) {
            flags.bitor_assign(ParseFunctionFlag::IsGenerator);
        }
        let kind = self.function_kind_for(flags);
        let is_strict_reserved = Token::is_strict_reserved_word(self.peek());
        if self.impl_().parsing_dynamic_function_declaration() {
            // We don't want dynamic functions to actually declare their name
            // "anonymous". We just want that name in the toString().

            // Consuming token we did not peek yet, which could lead to a Illegal token
            // in the case of a stackoverflow.
            self.consume(TokenValue::Identifier);
        // DCHECK_IMPLIES(!has_error(), scanner()->current_symbol(ast_value_factory()) ==
        //     ast_value_factory()->anonymous_string());
        } else if self.peek_any_identifier() {
            syntax_kind = FunctionSyntaxKind::NamedExpression;
            name = self.parse_identifier_with_function_kind(kind);
        }
        let result = self.impl_().parse_function_literal(
            name,
            *self.scanner().location(),
            if is_strict_reserved {
                FunctionNameValidity::FunctionNameIsStrictReserved
            } else {
                FunctionNameValidity::FunctionNameValidityUnknown
            },
            kind,
            pos,
            syntax_kind,
            self.language_mode(),
            Ptr::null(),
        );
        if PreParser::is_null_pre_parser_expression(result) {
            return PreParser::failure_expression();
        }
        result
    }

    pub unsafe fn parse_template_literal(
        &self,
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
        // DCHECK(peek() == Token::TemplateSpan || peek() == Token::TemplateTail);
        if tagged {
            // TaggedTemplate expressions prevent the eval compilation cache from being
            // used. This flag is only used if an eval is being parsed.
            self.set_allow_eval_cache(false);
        }
        let forbid_illegal_escapes = !tagged;
        // If we reach a TemplateTail first, we are parsing a NoSubstitutionTemplate.
        // In this case we may simply consume the token and build a template with a
        // single TemplateSpan and no expressions.
        if matches!(self.peek(), TokenValue::TemplateTail) {
            self.consume(TokenValue::TemplateTail);
            let mut pos = self.position();
            let mut ts = self.impl_().open_template_literal(pos);
            self.check_template_escapes(forbid_illegal_escapes);
            return self.impl_().close_template_literal(ts.p(), start, tag.p());
        }
        self.consume(TokenValue::TemplateSpan);
        let mut pos = self.position();
        let mut ts = self.impl_().open_template_literal(pos);
        let mut is_valid = self.check_template_escapes(forbid_illegal_escapes);
        let mut next = TokenValue::TemplateSpan;
        // If we open with a TemplateSpan, we must scan the subsequent expression,
        // and repeat if the following token is a TemplateSpan as well (in this
        // case, representing a TemplateMiddle).
        let mut arguments_count: i32 = 1; // For `template_object`
        loop {
            next = self.peek();
            let expr_pos = self.peek_position();
            self.parse_expression::<PreParserExpression>();
            arguments_count = arguments_count.wrapping_add(1);
            // receiver
            if tagged && arguments_count.wrapping_add(1) > Code::MAX_ARGUMENTS {
                self.impl_().report_message_at_pre_parser(
                    ScannerLocation::with_beg_pos(expr_pos, self.peek_position()),
                    MessageTemplate::TooManyArguments,
                );
                return PreParser::failure_expression();
            }
            if !matches!(self.peek(), TokenValue::RightBrace) {
                self.impl_().report_message_at_pre_parser(
                    ScannerLocation::with_beg_pos(expr_pos, self.peek_position()),
                    MessageTemplate::UnterminatedTemplateExpr,
                );
                return PreParser::failure_expression();
            }
            // If we didn't die parsing that expression, our next token should be a
            // TemplateSpan or TemplateTail.
            next = self.scanner().scan_template_continuation();
            self.next();
            pos = self.position();
            is_valid = self.check_template_escapes(forbid_illegal_escapes);
            if !matches!(next, TokenValue::TemplateSpan) {
                break;
            }
        }
        // DCHECK_IMPLIES(!has_error(), next == Token::TemplateTail);
        // Once we've reached a TemplateTail, we can close the TemplateLiteral.
        self.impl_().close_template_literal(ts.p(), start, tag.p())
    }

    pub unsafe fn rewrite_invalid_reference_expression(
        &self,
        expression: PreParserExpression,
        beg_pos: i32,
        end_pos: i32,
        message: MessageTemplate,
        early_error: bool,
    ) -> PreParserExpression {
        // DCHECK(!is_valid_reference_expression(expression));
        if PreParser::is_identifier(expression) {
            // DCHECK(is_strict(language_mode()));
            // DCHECK(impl()->is_eval_or_arguments(impl()->as_identifier(expression)));
            self.report_message_at_pre_parser(
                ScannerLocation::with_beg_pos(beg_pos, end_pos),
                MessageTemplate::StrictEvalArguments,
            );
            return PreParser::failure_expression();
        }
        if expression.arrow().is_call()
            && !expression.arrow().as_call().is_tagged_template()
            && !early_error
            && is_sloppy(self.language_mode())
        {
            self.expression_scope().record_pattern_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(Ptr::to(&mut ScannerLocation::with_beg_pos(beg_pos, end_pos)), MessageTemplate::InvalidDestructuringTarget);
            // If it is a call, make it a runtime error for legacy web compatibility.
            // Bug: https://bugs.chromium.org/p/v8/issues/detail?id=4480
            // Rewrite `expr' to `expr[throw reference_error]'.
            self.impl_().count_usage(UseCounterFeature::AssigmentExpressionLHSIsCallInSloppy);
            let error = self.impl_().new_throw_reference_error(message, beg_pos);
            return self.factory().new_property(expression.p(), error, beg_pos);
        }
        // Tagged templates and other modern language features (which pass early_error
        // = true) are exempt from the web compatibility hack. Throw a regular early
        // error.
        self.report_message_at_pre_parser(ScannerLocation::with_beg_pos(beg_pos, end_pos), message);
        PreParser::failure_expression()
    }

    pub unsafe fn classify_parameter(&self, parameter: PreParserIdentifier, begin: i32, end: i32) {
        if self.impl_().is_eval_or_arguments(parameter) {
            self.expression_scope().record_strict_mode_parameter_error(
                Ptr::to(&mut ScannerLocation::with_beg_pos(begin, end)),
                MessageTemplate::StrictEvalArguments,
            );
        }
    }

    pub unsafe fn classify_arrow_parameter(
        &self,
        accumulation_scope: Ptr<AccumulationScope<ParserTypesPreParser>>,
        position: i32,
        parameter: PreParserExpression,
    ) {
        if parameter.arrow().is_parenthesized()
            || !(PreParser::is_identifier(parameter)
                || parameter.arrow().is_pattern()
                || parameter.arrow().is_assignment())
        {
            accumulation_scope.validate_expression();
            self.expression_scope().record_declaration_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(Ptr::to(&mut ScannerLocation::with_beg_pos(position, self.end_position())), MessageTemplate::InvalidDestructuringTarget);
            return;
        }
        accumulation_scope.accumulate();
        if PreParser::is_identifier(parameter) {
            self.classify_parameter(PreParser::as_identifier(parameter), position, self.end_position());
        } else {
            self.expression_scope().record_non_simple_parameter();
        }
    }

    pub unsafe fn is_valid_reference_expression(&self, expression: PreParserExpression) -> bool {
        self.is_assignable_identifier(expression) || expression.arrow().is_property()
    }

    pub unsafe fn parse_possible_destructuring_sub_pattern(
        &self,
        scope: Ptr<AccumulationScope<ParserTypesPreParser>>,
    ) -> PreParserExpression {
        if !scope.is_null() {
            scope.accumulate();
        }
        let begin = self.peek_position();
        let _accept_in_scope = rt::scoped(AcceptINScope::new(self.p(), true));
        let variable_index = self.expression_scope().variable_list_length();
        let result = self.parse_assignment_expression_cover_grammar();
        // Parenthesized identifiers and property references are allowed as part of
        // a larger assignment pattern, even though parenthesized patterns
        // themselves are not allowed, e.g., "[(x)] = []". Only accumulate
        // assignment pattern errors if the parsed expression is more complex.
        if PreParser::is_identifier(result) {
            if result.arrow().is_parenthesized() {
                self.expression_scope().record_declaration_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(Ptr::to(&mut ScannerLocation::with_beg_pos(begin, self.end_position())), MessageTemplate::InvalidDestructuringTarget);
            }
            if !self.is_assignable_identifier(result) {
                self.expression_scope().record_pattern_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(Ptr::to(&mut ScannerLocation::with_beg_pos(begin, self.end_position())), MessageTemplate::StrictEvalArguments);
            }
            let identifier = PreParser::as_identifier(result);
            self.classify_parameter(identifier, begin, self.end_position());
        } else if result.arrow().is_property() {
            self.expression_scope().record_declaration_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(Ptr::to(&mut ScannerLocation::with_beg_pos(begin, self.end_position())), MessageTemplate::InvalidPropertyBindingPattern);
            if !scope.is_null() {
                scope.validate_expression();
            }
            self.expression_scope().discard_variables_since::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(variable_index);
        } else if result.arrow().is_parenthesized() || (!result.arrow().is_pattern() && !result.arrow().is_assignment())
        {
            if !scope.is_null() {
                scope.validate_expression();
            }
            self.expression_scope().record_pattern_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(Ptr::to(&mut ScannerLocation::with_beg_pos(begin, self.end_position())), MessageTemplate::InvalidDestructuringTarget);
        }
        result
    }

    pub unsafe fn parse_v8_intrinsic(&self) -> PreParserExpression {
        // CallRuntime ::
        //   '%' Identifier Arguments

        let pos = self.peek_position();
        self.consume(TokenValue::Mod);
        // Allow "eval" or "arguments" for backward compatibility.
        let name = self.parse_identifier();
        if !matches!(self.peek(), TokenValue::LeftParen) {
            self.impl_().report_unexpected_token(self.peek());
            return PreParser::failure_expression();
        }
        let mut has_spread = false;
        let mut args = PreParserExpressionList::new(self.pointer_buffer());
        self.parse_arguments(args.p(), has_spread.p(), ParsingArrowHeadFlag::CertainlyNotArrowHead);
        if has_spread {
            self.report_message_at_pre_parser(
                ScannerLocation::with_beg_pos(pos, self.position()),
                MessageTemplate::IntrinsicWithSpread,
            );
            return PreParser::failure_expression();
        }
        self.impl_().new_v8_intrinsic(name.p(), args.p(), pos)
    }

    #[inline(always)]
    pub unsafe fn parse_statement_list(&self, body: Ptr<PreParserScopedStatementList>, end_token: TokenValue) {
        // StatementList ::
        //   (StatementListItem)* <end_token>
        // DCHECK_NOT_NULL(body);
        while matches!(self.peek(), TokenValue::String) {
            let mut use_strict = false;
            let token_loc = *self.scanner().peek_location();
            if self.scanner().next_literal_exactly_equals(Ptr::new(rt::literal(b"use strict\0"))) {
                use_strict = true;
            }
            let stat = self.parse_statement_list_item::<PreParserStatement>();
            if PreParser::is_null_pre_parser_statement(stat) {
                return;
            }
            if !self.impl_().is_string_literal(stat) {
                break;
            }
            if use_strict {
                // Directive "use strict" (ES5 14.1).
                self.raise_language_mode(LanguageMode::Strict);
                if !self.scope().has_simple_parameters() {
                    // TC39 deemed "use strict" directives to be an error when occurring
                    // in the body of a function with non-simple parameter list, on
                    // 29/7/2015. See:
                    // https://github.com/tc39/notes/blob/main/meetings/2015-07/july-29.md#conclusionresolution
                    self.impl_().report_message_at_i8::<11>(
                        token_loc,
                        MessageTemplate::IllegalLanguageModeDirective,
                        Ptr::new(rt::literal(b"use strict\0")),
                    );
                    return;
                }
            } else {
                // Possibly an unknown directive.
                // Should not change mode, but will increment usage counters
                // as appropriate. Ditto usages below.
                self.raise_language_mode(LanguageMode::Sloppy);
            }
        }
        while self.peek() != end_token {
            let stat = self.parse_statement_list_item::<PreParserStatement>();
            if PreParser::is_null_pre_parser_statement(stat) {
                return;
            }
            if stat.arrow().is_empty_statement() {}
        }
    }

    pub unsafe fn parse_statement_with_allow_function(
        &self,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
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
        // DCHECK_IMPLIES(labels == nullptr, own_labels == nullptr);
        // Note: Since labels can only be used by 'break' and 'continue'
        // statements, which themselves are only valid within blocks,
        // iterations or 'switch' statements (i.e., BreakableStatements),
        // labels can be simply ignored in all other cases; except for
        // trivial labeled break statements 'label: break label' which is
        // parsed into an empty statement.
        let on = self.peek();
        match on {
            TokenValue::LeftBrace => self.parse_block::<PreParserBlock>(labels).base,
            TokenValue::Semicolon => {
                self.next();
                self.factory().empty_statement()
            }
            TokenValue::If => self.parse_if_statement(labels),
            TokenValue::Do => self.parse_do_while_statement(labels, own_labels),
            TokenValue::While => self.parse_while_statement(labels, own_labels),
            TokenValue::For => {
                if self.is_await_allowed() && matches!(self.peek_ahead(), TokenValue::Await) {
                    return self.parse_for_await_statement(labels, own_labels);
                }
                self.parse_for_statement(labels, own_labels)
            }
            TokenValue::Continue => self.parse_continue_statement(),
            TokenValue::Break => self.parse_break_statement(labels),
            TokenValue::Return => self.parse_return_statement(),
            TokenValue::Throw => self.parse_throw_statement(),
            TokenValue::Try => {
                // It is somewhat complicated to have labels on try-statements.
                // When breaking out of a try-finally statement, one must take
                // great care not to treat it as a fall-through. It is much easier
                // just to wrap the entire try-statement in a statement block and
                // put the labels there.
                if labels.is_null() {
                    return self.parse_try_statement();
                }
                let result = self.factory().new_block_bool(false, true);
                rt::object!(
                    ParserBaseTarget<PreParser>,
                    target = <ParserBaseTarget<PreParser>>::construct::<
                        PreParserFuncNameInferrer,
                        PreParserFactory,
                        ParserTypesPreParser,
                        PreParserFormalParameters,
                    >(
                        self.p(), result.base, labels, Ptr::null(), TargetType::TARGET_FOR_NAMED_ONLY
                    )
                );
                self.parse_try_statement();
                result.base
            }
            TokenValue::With => self.parse_with_statement(labels),
            TokenValue::Switch => self.parse_switch_statement(labels),
            TokenValue::Function => {
                // FunctionDeclaration only allowed as a StatementListItem, not in
                // an arbitrary Statement position. Exceptions such as
                // https://tc39.es/ecma262/#sec-functiondeclarations-in-ifstatement-statement-clauses
                // are handled by calling parse_scoped_statement rather than
                // ParseStatement directly.
                self.impl_().report_message_at_pre_parser(
                    *self.scanner().peek_location(),
                    if is_strict(self.language_mode()) {
                        MessageTemplate::StrictFunction
                    } else {
                        MessageTemplate::SloppyFunction
                    },
                );
                PreParser::null_statement()
            }
            TokenValue::Debugger => self.parse_debugger_statement(),
            TokenValue::Var => self.parse_variable_statement(VariableDeclarationContext::Statement, Ptr::null()),
            _ => {
                if on == TokenValue::Async {
                    if !self.impl_().has_checked_syntax()
                        && !self.scanner().has_line_terminator_after_next()
                        && matches!(self.peek_ahead(), TokenValue::Function)
                    {
                        self.impl_().report_message_at_pre_parser(
                            *self.scanner().peek_location(),
                            MessageTemplate::AsyncFunctionInSingleStatementContext,
                        );
                        return PreParser::null_statement();
                    }
                }
                self.parse_expression_or_labelled_statement(labels, own_labels, allow_function)
            }
        }
    }

    pub unsafe fn parse_block_with_block_scope(
        &self,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        block_scope: Ptr<Scope>,
    ) -> PreParserBlock {
        // Block ::
        //   '{' StatementList '}'

        // Parse the statements and collect escaping labels.
        let body = self.factory().new_block_bool(false, !labels.is_null());
        self.check_stack_overflow();
        {
            let _block_state = rt::scoped(ParserBaseBlockState::<PreParser>::new(self.scope.p(), block_scope));
            self.scope().set_start_position(self.peek_position());
            rt::object!(
                ParserBaseTarget<PreParser>,
                target = <ParserBaseTarget<PreParser>>::construct::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    ParserTypesPreParser,
                    PreParserFormalParameters,
                >(self.p(), body.base, labels, Ptr::null(), TargetType::TARGET_FOR_NAMED_ONLY)
            );
            self.expect(TokenValue::LeftBrace);
            while !matches!(self.peek(), TokenValue::RightBrace) {
                let stat = self.parse_statement_list_item::<PreParserStatement>();
                if PreParser::is_null_pre_parser_statement(stat) {
                    return body;
                }
                if stat.arrow().is_empty_statement() {}
            }
            self.expect(TokenValue::RightBrace);
            let end_pos = self.end_position();
            self.scope().set_end_position(end_pos);
            body.arrow().set_scope(self.scope().finalize_block_scope());
        }
        body
    }

    pub unsafe fn parse_scoped_statement(&self, labels: Ptr<ZoneList<Ptr<AstRawString>>>) -> PreParserStatement {
        if is_strict(self.language_mode()) || !matches!(self.peek(), TokenValue::Function) {
            self.parse_statement(labels, Ptr::null())
        } else {
            // Make a block around the statement for a lexical binding
            // is introduced by a FunctionDeclaration.
            let _block_state = rt::scoped(ParserBaseBlockState::<PreParser>::with_zone(self.zone(), self.scope.p()));
            self.scope().set_start_position(self.scanner().location().beg_pos);
            let block = self.factory().new_block(1, false);
            self.parse_function_declaration();
            self.scope().set_end_position(self.end_position());
            block.arrow().set_scope(self.scope().finalize_block_scope());
            block.base
        }
    }

    pub unsafe fn parse_variable_statement(
        &self,
        var_context: VariableDeclarationContext,
        names: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) -> PreParserStatement {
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

        rt::scoped!(DeclarationParsingResult<PreParser>, parsing_result = <DeclarationParsingResult<PreParser>>::new());
        self.parse_variable_declarations(var_context, parsing_result.p(), names);
        self.expect_semicolon();
        self.impl_().build_initialization_block(parsing_result.p())
    }

    pub unsafe fn parse_debugger_statement(&self) -> PreParserStatement {
        // In ECMA-262 'debugger' is defined as a reserved keyword. In some browser
        // contexts this is used as a statement which invokes the debugger as i a
        // break point is present.
        // DebuggerStatement ::
        //   'debugger' ';'

        let pos = self.peek_position();
        self.consume(TokenValue::Debugger);
        self.expect_semicolon();
        self.factory().new_debugger_statement(pos)
    }

    pub unsafe fn parse_expression_or_labelled_statement(
        &self,
        mut labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        mut own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        allow_function: AllowLabelledFunctionStatement,
    ) -> PreParserStatement {
        // ExpressionStatement | LabelledStatement ::
        //   Expression ';'
        //   Identifier ':' Statement
        //
        // ExpressionStatement[Yield] :
        //   [lookahead notin {{, function, class, let [}] Expression[In, ?Yield] ;

        let pos = self.peek_position();
        match self.peek() {
            TokenValue::Function | TokenValue::LeftBrace => {
                // Always handled by the callers.
                unreachable!();
            }
            TokenValue::Class => {
                self.report_unexpected_token(self.next());
                return PreParser::null_statement();
            }
            TokenValue::Let => 'switch: {
                let next_next = self.peek_ahead();
                // "let" followed by either "[", "{" or an identifier means a lexical
                // declaration, which should not appear here.
                // However, ASI may insert a line break before an identifier or a brace.
                if !matches!(next_next, TokenValue::LeftBracket)
                    && (!matches!(next_next, TokenValue::LeftBrace | TokenValue::Identifier)
                        || self.scanner.has_line_terminator_after_next())
                {
                    break 'switch;
                }
                self.impl_().report_message_at_pre_parser(
                    *self.scanner().peek_location(),
                    MessageTemplate::UnexpectedLexicalDeclaration,
                );
                return PreParser::null_statement();
            }
            _ => {}
        }
        let starts_with_identifier = self.peek_any_identifier();
        let expr: PreParserExpression;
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
                >(self.impl_(), ExpressionScopeScopeType::Expression)
            );
            let _scope = rt::scoped(AcceptINScope::new(self.p(), true));
            expr = self.parse_expression_cover_grammar();
            expression_scope.validate_expression();
            if matches!(self.peek(), TokenValue::Colon) && starts_with_identifier && PreParser::is_identifier(expr) {
                // The whole expression was a single identifier, and not, e.g.,
                // something starting with an identifier or a parenthesized identifier.
                // DCHECK_EQ(expression_scope.variable_list()->length(), 1);
                let label = expression_scope.variable_list().at_mut(0).first;
                self.impl_().declare_label(labels.p(), own_labels.p(), label.raw_name());
                // Remove the "ghost" variable that turned out to be a label from the top
                // scope. This way, we don't try to resolve it during the scope
                // processing.
                self.scope().delete_unresolved(label);
                self.consume(TokenValue::Colon);
                // https://tc39.es/ecma262/#sec-labelled-function-declarations Labelled
                // Function Declarations
                if matches!(self.peek(), TokenValue::Function)
                    && is_sloppy(self.language_mode())
                    && matches!(allow_function, AllowLabelledFunctionStatement::AllowLabelledFunctionStatement)
                {
                    return self.parse_function_declaration();
                }
                return self.parse_statement_with_allow_function(labels, own_labels, allow_function);
            }
        }
        // We allow a native function declaration if we're parsing the source for an
        // extension. A native function declaration starts with "native function"
        // with no line-terminator between the two words.
        if self.impl_().parsing_extension()
            && matches!(self.peek(), TokenValue::Function)
            && !self.scanner().has_line_terminator_before_next()
            && self.impl_().is_native(expr.p())
            && !self.scanner().literal_contains_escapes()
        {
            return self.parse_native_declaration();
        }
        // Parsed expression statement, followed by semicolon.
        self.expect_semicolon();
        if expr.arrow().is_failure_expression() {
            return PreParser::null_statement();
        }
        self.factory().new_expression_statement(expr, pos)
    }

    pub unsafe fn parse_if_statement(&self, labels: Ptr<ZoneList<Ptr<AstRawString>>>) -> PreParserStatement {
        // IfStatement ::
        //   'if' '(' Expression ')' Statement ('else' Statement)?

        let pos = self.peek_position();
        self.consume(TokenValue::If);
        self.expect(TokenValue::LeftParen);
        let condition = self.parse_expression::<PreParserExpression>();
        self.expect(TokenValue::RightParen);
        let then_range = rt::room!(PreParserSourceRange);
        let else_range = rt::room!(PreParserSourceRange);
        // Make a copy of {labels} to avoid conflicts with any
        // labels that may be applied to the else clause below.
        let labels_copy: Ptr<ZoneList<Ptr<AstRawString>>> = if labels.is_null() {
            labels
        } else {
            self.zone().make(ZoneList::<Ptr<AstRawString>>::with_other(labels, self.zone()))
        };
        let then_statement = self.parse_scoped_statement(labels_copy);
        let else_statement: PreParserStatement = if self.check(TokenValue::Else) {
            self.parse_scoped_statement(labels)
        } else {
            self.factory().empty_statement()
        };
        let stmt = self.factory().new_if_statement(condition.p(), then_statement, else_statement, pos);
        stmt
    }

    pub unsafe fn parse_continue_statement(&self) -> PreParserStatement {
        // ContinueStatement ::
        //   'continue' Identifier? ';'

        let pos = self.peek_position();
        self.consume(TokenValue::Continue);
        let mut label = PreParser::null_identifier();
        let tok = self.peek();
        if !self.scanner().has_line_terminator_before_next() && !Token::is_auto_semicolon(tok) {
            // ECMA allows "eval" or "arguments" as labels even in strict mode.
            label = self.parse_identifier();
        }
        let target = self.lookup_continue_target(label);
        if PreParser::is_null_pre_parser_statement(target) {
            // Illegal continue statement.
            let mut message = MessageTemplate::IllegalContinue;
            let breakable_target = self.lookup_break_target(label);
            if PreParser::is_null_pre_parser_identifier(label) {
                message = MessageTemplate::NoIterationStatement;
            } else if PreParser::is_null_pre_parser_statement(breakable_target) {
                message = MessageTemplate::UnknownLabel;
            }
            self.report_message_pre_parser(message, label);
            return PreParser::null_statement();
        }
        self.expect_semicolon();
        let stmt = self.factory().new_continue_statement(target, pos);
        stmt
    }

    pub unsafe fn parse_break_statement(&self, labels: Ptr<ZoneList<Ptr<AstRawString>>>) -> PreParserStatement {
        // BreakStatement ::
        //   'break' Identifier? ';'

        let pos = self.peek_position();
        self.consume(TokenValue::Break);
        let mut label = PreParser::null_identifier();
        let tok = self.peek();
        if !self.scanner().has_line_terminator_before_next() && !Token::is_auto_semicolon(tok) {
            // ECMA allows "eval" or "arguments" as labels even in strict mode.
            label = self.parse_identifier();
        }
        // Parse labeled break statements that target themselves into
        // empty statements, e.g. 'l1: l2: l3: break l2;'
        if !PreParser::is_null_pre_parser_identifier(label)
            && self.impl_().contains_label(labels, self.impl_().get_raw_name_from_identifier(label))
        {
            self.expect_semicolon();
            return self.factory().empty_statement();
        }
        let target = self.lookup_break_target(label);
        if PreParser::is_null_pre_parser_statement(target) {
            // Illegal break statement.
            let mut message = MessageTemplate::IllegalBreak;
            if !PreParser::is_null_pre_parser_identifier(label) {
                message = MessageTemplate::UnknownLabel;
            }
            self.report_message_pre_parser(message, label);
            return PreParser::null_statement();
        }
        self.expect_semicolon();
        let stmt = self.factory().new_break_statement(target, pos);
        stmt
    }

    pub unsafe fn parse_return_statement(&self) -> PreParserStatement {
        // ReturnStatement ::
        //   'return' [no line terminator] Expression? ';'

        // Consume the return token. It is necessary to do that before
        // reporting any errors on it, because of the way errors are
        // reported (underlining).
        self.consume(TokenValue::Return);
        let loc = *self.scanner().location();
        match self.get_declaration_scope().scope_type() {
            ScopeType::SCRIPT_SCOPE | ScopeType::REPL_MODE_SCOPE | ScopeType::EVAL_SCOPE | ScopeType::MODULE_SCOPE => {
                self.impl_().report_message_at_pre_parser(loc, MessageTemplate::IllegalReturn);
                return PreParser::null_statement();
            }
            ScopeType::BLOCK_SCOPE => {
                // Class static blocks disallow return. They are their own var scopes and
                // have a varblock scope.
                if is_class_static_initializer_function(self.function_state.kind()) {
                    self.impl_().report_message_at_pre_parser(loc, MessageTemplate::IllegalReturn);
                    return PreParser::null_statement();
                }
            }
            _ => {}
        }
        let tok = self.peek();
        let mut return_value = PreParser::null_expression();
        if !self.scanner().has_line_terminator_before_next() && !Token::is_auto_semicolon(tok) {
            return_value = self.parse_expression::<PreParserExpression>();
        }
        self.expect_semicolon();
        let stmt = self.build_return_statement(return_value, loc.beg_pos);
        stmt
    }

    pub unsafe fn parse_with_statement(&self, labels: Ptr<ZoneList<Ptr<AstRawString>>>) -> PreParserStatement {
        // WithStatement ::
        //   'with' '(' Expression ')' Statement

        self.consume(TokenValue::With);
        let pos = self.position();
        if is_strict(self.language_mode()) {
            self.report_message(MessageTemplate::StrictWith);
            return PreParser::null_statement();
        }
        self.impl_().count_usage(UseCounterFeature::WithStatement);
        self.expect(TokenValue::LeftParen);
        let expr = self.parse_expression::<PreParserExpression>();
        self.expect(TokenValue::RightParen);
        let with_scope = self.new_scope(ScopeType::WITH_SCOPE);
        let body: PreParserStatement;
        {
            let _block_state = rt::scoped(ParserBaseBlockState::<PreParser>::new(self.scope.p(), with_scope));
            with_scope.set_start_position(self.position());
            body = self.parse_statement(labels, Ptr::null());
            with_scope.set_end_position(self.end_position());
        }
        self.factory().new_with_statement(with_scope, expr.p(), body, pos)
    }

    pub unsafe fn parse_do_while_statement(
        &self,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) -> PreParserStatement {
        // DoStatement ::
        //   'do' Statement 'while' '(' Expression ')' ';'
        let _loop_scope = rt::scoped(FunctionStateLoopScope::new(self.function_state));
        let loop_ = self.factory().new_do_while_statement(self.peek_position());
        rt::object!(
            ParserBaseTarget<PreParser>,
            target = <ParserBaseTarget<PreParser>>::construct::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
                PreParserFormalParameters,
            >(self.p(), loop_, labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS)
        );
        let body_range = rt::room!(PreParserSourceRange);
        self.consume(TokenValue::Do);
        self.check_stack_overflow();
        let body = self.parse_statement(Ptr::null(), Ptr::null());
        self.expect(TokenValue::While);
        self.expect(TokenValue::LeftParen);
        self.parse_expression::<PreParserExpression>();
        self.expect(TokenValue::RightParen);
        // Allow do-statements to be terminated with and without
        // semi-colons. This allows code such as 'do;while(0)return' to
        // parse, which would not be the case if we had used the
        // expect_semicolon() functionality here.
        self.check(TokenValue::Semicolon);
        loop_
    }

    pub unsafe fn parse_while_statement(
        &self,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) -> PreParserStatement {
        // WhileStatement ::
        //   'while' '(' Expression ')' Statement
        let _loop_scope = rt::scoped(FunctionStateLoopScope::new(self.function_state));
        let loop_ = self.factory().new_while_statement(self.peek_position());
        rt::object!(
            ParserBaseTarget<PreParser>,
            target = <ParserBaseTarget<PreParser>>::construct::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
                PreParserFormalParameters,
            >(self.p(), loop_, labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS)
        );
        let body_range = rt::room!(PreParserSourceRange);
        self.consume(TokenValue::While);
        self.expect(TokenValue::LeftParen);
        self.parse_expression::<PreParserExpression>();
        self.expect(TokenValue::RightParen);
        let body = self.parse_statement(Ptr::null(), Ptr::null());
        loop_
    }

    pub unsafe fn parse_throw_statement(&self) -> PreParserStatement {
        // ThrowStatement ::
        //   'throw' Expression ';'

        self.consume(TokenValue::Throw);
        let pos = self.position();
        if self.scanner().has_line_terminator_before_next() {
            self.report_message(MessageTemplate::NewlineAfterThrow);
            return PreParser::null_statement();
        }
        let exception = self.parse_expression::<PreParserExpression>();
        self.expect_semicolon();
        let stmt = self.impl_().new_throw_statement(exception.p(), pos);
        stmt
    }

    pub unsafe fn parse_switch_statement(&self, labels: Ptr<ZoneList<Ptr<AstRawString>>>) -> PreParserStatement {
        // SwitchStatement ::
        //   'switch' '(' Expression ')' '{' CaseClause* '}'
        // CaseClause ::
        //   'case' Expression ':' StatementList
        //   'default' ':' StatementList
        let switch_pos = self.peek_position();
        self.consume(TokenValue::Switch);
        self.expect(TokenValue::LeftParen);
        let tag = self.parse_expression::<PreParserExpression>();
        self.expect(TokenValue::RightParen);
        let switch_statement = self.factory().new_switch_statement(tag.p(), switch_pos);
        let _cases_block_state = rt::scoped(ParserBaseBlockState::<PreParser>::with_zone(self.zone(), self.scope.p()));
        self.scope().set_start_position(self.peek_position());
        self.scope().set_nonlinear();
        rt::object!(
            ParserBaseTarget<PreParser>,
            target = <ParserBaseTarget<PreParser>>::construct::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
                PreParserFormalParameters,
            >(self.p(), switch_statement, labels, Ptr::null(), TargetType::TARGET_FOR_ANONYMOUS)
        );
        let mut default_seen = false;
        self.expect(TokenValue::LeftBrace);
        while !matches!(self.peek(), TokenValue::RightBrace) {
            // An empty label indicates the default case.
            let mut label = PreParser::null_expression();
            let clause_range = rt::room!(PreParserSourceRange);
            if self.check(TokenValue::Case) {
                label = self.parse_expression::<PreParserExpression>();
            } else {
                self.expect(TokenValue::Default);
                if default_seen {
                    self.report_message(MessageTemplate::MultipleDefaultsInSwitch);
                    return PreParser::null_statement();
                }
                default_seen = true;
            }
            self.expect(TokenValue::Colon);
            while !matches!(self.peek(), TokenValue::Case)
                && !matches!(self.peek(), TokenValue::Default)
                && !matches!(self.peek(), TokenValue::RightBrace)
            {
                let stat = self.parse_statement_list_item::<PreParserStatement>();
                if PreParser::is_null_pre_parser_statement(stat) {
                    return stat;
                }
                if stat.arrow().is_empty_statement() {}
            }
        }
        self.expect(TokenValue::RightBrace);
        let end_pos = self.end_position();
        self.scope().set_end_position(end_pos);
        let switch_scope = self.scope().finalize_block_scope();
        if !switch_scope.is_null() {
            // Switch scopes are nonlinear, so we need to set the initializer position
            // to MAX_INT and force hole initialization for lexical variables to
            // prevent hole checks and TDZ hole initialization from being elided.
            let range = switch_scope.locals();
            let begin = range.begin_mut();
            let end = range.end_mut();
            while !begin.eq(end) {
                let var = *begin.deref();
                var.set_initializer_position(MAX_INT);
                if matches!(var.initialization_flag(), InitializationFlag::NeedsInitialization) {
                    var.force_hole_initialization(ForceHoleInitializationFlag::HasHoleCheckUseInSameClosureScope);
                }
                begin.inc();
            }
            return self.impl_().rewrite_switch_statement(switch_statement, switch_scope);
        }
        switch_statement
    }

    #[inline(always)]
    pub unsafe fn parse_try_statement(&self) -> PreParserStatement {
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

        self.consume(TokenValue::Try);
        let pos = self.position();
        let try_block = self.parse_block::<PreParserBlock>(Ptr::null());
        let mut catch_info = <CatchInfo<PreParser>>::new(self.p());
        if !matches!(self.peek(), TokenValue::Catch) && !matches!(self.peek(), TokenValue::Finally) {
            self.report_message(MessageTemplate::NoCatchOrFinally);
            return PreParser::null_statement();
        }
        let catch_range = rt::room!(PreParserSourceRange);
        let finally_range = rt::room!(PreParserSourceRange);
        let mut catch_block = PreParser::null_block();
        if self.check(TokenValue::Catch) {
            let has_binding = self.check(TokenValue::LeftParen);
            if has_binding {
                catch_info.scope = self.new_scope(ScopeType::CATCH_SCOPE);
                catch_info.scope.set_start_position(self.position());
                {
                    let _catch_block_state =
                        rt::scoped(ParserBaseBlockState::<PreParser>::new(self.scope.p(), catch_info.scope));
                    let catch_statements = PreParserScopedStatementList::new(self.pointer_buffer());
                    // Create a block scope to hold any lexical declarations created
                    // as part of destructuring the catch parameter.
                    let _catch_variable_block_state =
                        rt::scoped(ParserBaseBlockState::<PreParser>::with_zone(self.zone(), self.scope.p()));
                    self.scope().set_start_position(self.peek_position());
                    if self.peek_any_identifier() {
                        let identifier = self.parse_non_restricted_identifier();
                        if self.has_error() {
                            return PreParser::null_statement();
                        }
                        catch_info.variable = self.impl_().declare_catch_variable_name(catch_info.scope, identifier);
                    } else {
                        catch_info.variable =
                            catch_info.scope.declare_catch_variable_name(self.ast_value_factory().dot_catch_string());
                        let declaration_it = self.scope().declarations().end_mut();
                        rt::object!(
                            VariableDeclarationParsingScope<ParserTypesPreParser>,
                            destructuring = <VariableDeclarationParsingScope<ParserTypesPreParser>>::construct::<
                                PreParserFuncNameInferrer,
                                PreParserFactory,
                                PreParserFormalParameters,
                                PreParserStatement,
                            >(self.impl_(), VariableMode::Let, Ptr::null())
                        );
                        catch_info.pattern = self.parse_binding_pattern();
                        let initializer_position = self.end_position();
                        let declaration_end = self.scope().declarations().end_mut();
                        while !declaration_it.eq(declaration_end) {
                            declaration_it.arrow().var().set_initializer_position(initializer_position);
                            declaration_it.inc();
                        }
                        if self.has_error() {
                            return PreParser::null_statement();
                        }
                    }
                    self.expect(TokenValue::RightParen);
                    let inner_block = self.parse_block::<PreParserBlock>(Ptr::null());
                    // Check for `catch(e) { let e; }` and similar errors.
                    if !self.impl_().has_checked_syntax() {
                        let inner_scope = inner_block.arrow().scope();
                        if !inner_scope.is_null() {
                            let mut conflict: Ptr<AstRawString> = Ptr::null();
                            if PreParser::is_null_pre_parser_expression(catch_info.pattern) {
                                let name = catch_info.variable.raw_name();
                                if !inner_scope.lookup_local(name).is_null() {
                                    conflict = name;
                                }
                            } else {
                                conflict = inner_scope.find_variable_declared_in(self.scope(), VariableMode::Var);
                            }
                            if !conflict.is_null() {
                                self.impl_().report_var_redeclaration_in(conflict, inner_scope);
                            }
                        }
                    }
                    self.scope().set_end_position(self.end_position());
                    catch_block =
                        self.factory().new_block_bool_pre_parser_scoped_statement_list(false, catch_statements);
                    catch_block.arrow().set_scope(self.scope().finalize_block_scope());
                }
                catch_info.scope.set_end_position(self.end_position());
            } else {
                catch_block = self.parse_block::<PreParserBlock>(Ptr::null());
            }
        }
        let mut finally_block = PreParser::null_block();
        // DCHECK(has_error() || peek() == Token::Finally || !impl()->is_null(catch_block));
        if self.check(TokenValue::Finally) {
            finally_block = self.parse_block::<PreParserBlock>(Ptr::null());
        }
        if self.has_error() {
            return PreParser::null_statement();
        }
        self.impl_().rewrite_try_statement(
            try_block.base,
            catch_block.base,
            catch_range,
            finally_block.base,
            finally_range,
            catch_info.p(),
            pos,
        )
    }

    pub unsafe fn parse_for_statement(
        &self,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) -> PreParserStatement {
        // Either a standard for loop
        //   for (<init>; <cond>; <next>) { ... }
        // or a for-each loop
        //   for (<each> of|in <iterable>) { ... }
        //
        // We parse a declaration/expression after the 'for (' and then read the first
        // expression/declaration before we know if this is a for or a for-each.
        let _loop_scope = rt::scoped(FunctionStateLoopScope::new(self.function_state));
        let stmt_pos = self.peek_position();
        rt::scoped!(ForInfo<PreParser>, for_info = <ForInfo<PreParser>>::new(self.p()));
        self.consume(TokenValue::For);
        self.expect(TokenValue::LeftParen);
        let starts_with_let = matches!(self.peek(), TokenValue::Let);
        let starts_with_using_or_await_using_keyword = self.if_starts_with_using_or_await_using_keyword();
        if matches!(self.peek(), TokenValue::Const)
            || (starts_with_let && self.is_next_let_keyword())
            || starts_with_using_or_await_using_keyword
        {
            // The initializer contains lexical declarations,
            // so create an in-between scope.
            let _for_state = rt::scoped(ParserBaseBlockState::<PreParser>::with_zone(self.zone(), self.scope.p()));
            self.scope().set_start_position(self.position());
            // Also record whether inner functions or evals are found inside
            // this loop, as this information is used to simplify the desugaring
            // if none are found.
            let _recording_scope = rt::scoped(FunctionOrEvalRecordingScope::new(self.function_state));
            // Create an inner block scope which will be the parent scope of scopes
            // possibly created by parse_variable_declarations.
            let inner_block_scope = self.new_scope(ScopeType::BLOCK_SCOPE);
            inner_block_scope.set_start_position(self.end_position());
            {
                let _inner_state =
                    rt::scoped(ParserBaseBlockState::<PreParser>::new(self.scope.p(), inner_block_scope));
                self.parse_variable_declarations(
                    VariableDeclarationContext::ForStatement,
                    for_info.parsing_result.p(),
                    for_info.bound_names.p(),
                );
            }
            // DCHECK(is_lexical_variable_mode(for_info.parsing_result.descriptor.mode));
            for_info.position = self.position();
            if self.check_in_or_of(for_info.mode.p()) {
                self.scope().set_is_hidden();
                if starts_with_using_or_await_using_keyword && matches!(for_info.mode, VisitMode::ENUMERATE) {
                    self.impl_().report_message_at_pre_parser(
                        *self.scanner().location(),
                        MessageTemplate::InvalidUsingInForInLoop,
                    );
                }
                return self.parse_for_each_statement_with_declarations(
                    stmt_pos,
                    for_info.p(),
                    labels,
                    own_labels,
                    inner_block_scope,
                );
            }
            self.expect(TokenValue::Semicolon);
            // Parse the remaining code in the inner block scope since the declaration
            // above was parsed there. We'll finalize the unnecessary outer block scope
            // after parsing the rest of the loop.
            let result: PreParserStatement = {
                let _inner_state =
                    rt::scoped(ParserBaseBlockState::<PreParser>::new(self.scope.p(), inner_block_scope));
                let mut init = self.impl_().build_initialization_block(for_info.parsing_result.p());
                self.parse_standard_for_loop_with_lexical_declarations(stmt_pos, init, for_info.p(), labels, own_labels)
            };
            self.scope().finalize_block_scope();
            // DCHECK_NULL(finalized);
            return result;
        }
        let mut init = PreParser::null_statement();
        if matches!(self.peek(), TokenValue::Var) {
            self.parse_variable_declarations(
                VariableDeclarationContext::ForStatement,
                for_info.parsing_result.p(),
                for_info.bound_names.p(),
            );
            // DCHECK_EQ(for_info.parsing_result.descriptor.mode, VariableMode::Var);
            for_info.position = self.position();
            if self.check_in_or_of(for_info.mode.p()) {
                return self.parse_for_each_statement_with_declarations(
                    stmt_pos,
                    for_info.p(),
                    labels,
                    own_labels,
                    self.scope(),
                );
            }
            init = self.impl_().build_initialization_block(for_info.parsing_result.p());
        } else if !matches!(self.peek(), TokenValue::Semicolon) {
            // The initializer does not contain declarations.
            let next_loc = *self.scanner().peek_location();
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
                    >(self.impl_(), ExpressionScopeScopeType::Expression)
                );
                let _scope = rt::scoped(AcceptINScope::new(self.p(), false));
                expression = self.parse_expression_cover_grammar();
                // `for (async of` is disallowed but `for (async.x of` is allowed, so
                // check if the token is Async after parsing the expression.
                let expression_is_async =
                    PreParser::is_identifier(expression) && matches!(self.scanner().current_token(), TokenValue::Async);
                // Initializer is reference followed by in/of.
                lhs_end_pos = self.end_position();
                is_for_each = self.check_in_or_of(for_info.mode.p());
                if is_for_each {
                    if (starts_with_let || expression_is_async) && matches!(for_info.mode, VisitMode::ITERATE) {
                        self.impl_().report_message_at_pre_parser(
                            next_loc,
                            if starts_with_let { MessageTemplate::ForOfLet } else { MessageTemplate::ForOfAsync },
                        );
                        return PreParser::null_statement();
                    }
                    if expression.arrow().is_pattern() {
                        parsing_scope.validate_pattern_with_expression(expression, lhs_beg_pos, lhs_end_pos, 0);
                    } else {
                        expression = parsing_scope.validate_and_rewrite_reference(expression, lhs_beg_pos, lhs_end_pos);
                    }
                } else {
                    parsing_scope.validate_expression();
                }
            }
            if is_for_each {
                return self.parse_for_each_statement_without_declarations(
                    stmt_pos,
                    expression,
                    lhs_beg_pos,
                    lhs_end_pos,
                    for_info.p(),
                    labels,
                    own_labels,
                );
            }
            // Initializer is just an expression.
            init = self.factory().new_expression_statement(expression, lhs_beg_pos);
        }
        self.expect(TokenValue::Semicolon);
        // Standard 'for' loop, we have parsed the initializer at this point.
        let mut cond = PreParser::null_expression();
        let mut next = PreParser::null_statement();
        let mut body = PreParser::null_statement();
        let loop_ = self.parse_standard_for_loop(stmt_pos, labels, own_labels, cond.p(), next.p(), body.p());
        if self.has_error() {
            return PreParser::null_statement();
        }
        loop_
    }

    pub unsafe fn parse_for_each_statement_with_declarations(
        &self,
        stmt_pos: i32,
        for_info: Ptr<ForInfo<PreParser>>,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        inner_block_scope: Ptr<Scope>,
    ) -> PreParserStatement {
        // Just one declaration followed by in/of.
        if for_info.parsing_result.declarations.size() != 1 {
            self.impl_().report_message_at::<i8>(
                for_info.parsing_result.bindings_loc,
                MessageTemplate::ForInOfLoopMultiBindings,
                ForEachStatement::visit_mode_string(for_info.mode),
            );
            return PreParser::null_statement();
        }
        if for_info.parsing_result.first_initializer_loc.is_valid()
            && (is_strict(self.language_mode())
                || matches!(for_info.mode, VisitMode::ITERATE)
                || is_lexical_variable_mode(for_info.parsing_result.descriptor.mode)
                || !PreParser::is_identifier(for_info.parsing_result.declarations.index_mut(0).pattern))
        {
            self.impl_().report_message_at::<i8>(
                for_info.parsing_result.first_initializer_loc,
                MessageTemplate::ForInOfLoopInitializer,
                ForEachStatement::visit_mode_string(for_info.mode),
            );
            return PreParser::null_statement();
        }
        let mut init_block = self.impl_().rewrite_for_var_in_legacy(for_info);
        let loop_ = self.factory().new_for_each_statement(for_info.mode, stmt_pos);
        rt::object!(
            ParserBaseTarget<PreParser>,
            target = <ParserBaseTarget<PreParser>>::construct::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
                PreParserFormalParameters,
            >(self.p(), loop_, labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS)
        );
        let enumerable_block_scope = self.new_scope(ScopeType::BLOCK_SCOPE);
        enumerable_block_scope.set_start_position(self.position());
        enumerable_block_scope.set_is_hidden();
        let enumerable: PreParserExpression = {
            let _block_state =
                rt::scoped(ParserBaseBlockState::<PreParser>::new(self.scope.p(), enumerable_block_scope));
            if matches!(for_info.mode, VisitMode::ITERATE) {
                self.parse_assignment_expression::<PreParserExpression>()
            } else {
                self.parse_expression::<PreParserExpression>()
            }
        };
        enumerable_block_scope.set_end_position(self.end_position());
        self.expect(TokenValue::RightParen);
        let body_block = PreParser::null_block();
        {
            let _block_state = rt::scoped(ParserBaseBlockState::<PreParser>::new(self.scope.p(), inner_block_scope));
            let body_range = rt::room!(PreParserSourceRange);
            let body = self.parse_statement(Ptr::null(), Ptr::null());
            if is_lexical_variable_mode(for_info.parsing_result.descriptor.mode) {
                self.scope().set_end_position(self.end_position());
                body_block.arrow().set_scope(self.scope().finalize_block_scope());
            }
        }
        init_block = self.impl_().create_for_each_statement_tdz(init_block, for_info);
        // Parsed for-in loop w/ variable declarations.
        if !PreParser::is_null_pre_parser_block(init_block) {
            if is_lexical_variable_mode(for_info.parsing_result.descriptor.mode) {
                self.scope().set_end_position(self.end_position());
                init_block.arrow().set_scope(self.scope().finalize_block_scope());
            }
            return init_block.base;
        }
        loop_
    }

    pub unsafe fn parse_for_each_statement_without_declarations(
        &self,
        stmt_pos: i32,
        expression: PreParserExpression,
        lhs_beg_pos: i32,
        lhs_end_pos: i32,
        for_info: Ptr<ForInfo<PreParser>>,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) -> PreParserStatement {
        let loop_ = self.factory().new_for_each_statement(for_info.mode, stmt_pos);
        rt::object!(
            ParserBaseTarget<PreParser>,
            target = <ParserBaseTarget<PreParser>>::construct::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
                PreParserFormalParameters,
            >(self.p(), loop_, labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS)
        );
        let enumerable: PreParserExpression = if matches!(for_info.mode, VisitMode::ITERATE) {
            self.parse_assignment_expression::<PreParserExpression>()
        } else {
            self.parse_expression::<PreParserExpression>()
        };
        self.expect(TokenValue::RightParen);
        let body_range = rt::room!(PreParserSourceRange);
        let body = self.parse_statement(Ptr::null(), Ptr::null());
        if self.has_error() {
            return PreParser::null_statement();
        }
        loop_
    }

    pub unsafe fn parse_standard_for_loop_with_lexical_declarations(
        &self,
        stmt_pos: i32,
        init: PreParserStatement,
        for_info: Ptr<ForInfo<PreParser>>,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) -> PreParserStatement {
        // The condition and the next statement of the for loop must be parsed
        // in a new scope when desugaring per-iteration let bindings.
        let is_let_with_bound_names =
            matches!(for_info.parsing_result.descriptor.mode, VariableMode::Let) && for_info.bound_names.length() > 0;
        let mut inner_scope: Ptr<Scope> = Ptr::null();
        let mut cond = PreParser::null_expression();
        let mut next = PreParser::null_statement();
        let mut body = PreParser::null_statement();
        let loop_: PreParserStatement;
        {
            rt::scoped!(
                optional<ParserBaseBlockState<PreParser>, OptionalMoveBaseBlockState_2>,
                block_state = optional::<ParserBaseBlockState<PreParser>, OptionalMoveBaseBlockState_2>::new()
            );
            if is_let_with_bound_names {
                inner_scope = self.new_scope(ScopeType::BLOCK_SCOPE);
                block_state
                    .emplace_with_2_args_2::<Ptr<Scope>, Ptr<Scope>>(Ptr::to(&mut self.scope.p()), inner_scope.p());
                self.scope().set_start_position(self.scanner().location().beg_pos);
            }
            loop_ = self.parse_standard_for_loop(stmt_pos, labels, own_labels, cond.p(), next.p(), body.p());
            if self.has_error() {
                return PreParser::null_statement();
            }
            if is_let_with_bound_names {
                self.scope().set_end_position(self.end_position());
            }
        }
        self.scope().set_end_position(self.end_position());
        if is_let_with_bound_names {
            if self.function_state.contains_function_or_eval() {
                self.scope().set_is_hidden();
                return self.impl_().desugar_let_bindings_in_for_statement(
                    loop_,
                    init,
                    cond.p(),
                    next,
                    body,
                    inner_scope,
                    for_info,
                );
            } else {
                inner_scope = inner_scope.finalize_block_scope();
                // DCHECK_NULL(inner_scope);
            }
        }
        let for_scope = self.scope().finalize_block_scope();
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
            // DCHECK(!impl()->is_null(init));
            let block = self.factory().new_block(2, false);
            block.arrow().set_scope(for_scope);
            return block.base;
        }
        loop_
    }

    pub unsafe fn parse_standard_for_loop(
        &self,
        stmt_pos: i32,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        cond: Ptr<PreParserExpression>,
        next: Ptr<PreParserStatement>,
        body: Ptr<PreParserStatement>,
    ) -> PreParserStatement {
        self.check_stack_overflow();
        let loop_ = self.factory().new_for_statement(stmt_pos);
        rt::object!(
            ParserBaseTarget<PreParser>,
            target = <ParserBaseTarget<PreParser>>::construct::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
                PreParserFormalParameters,
            >(self.p(), loop_, labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS)
        );
        if !matches!(self.peek(), TokenValue::Semicolon) {
            *cond.m() = self.parse_expression::<PreParserExpression>();
        }
        self.expect(TokenValue::Semicolon);
        if !matches!(self.peek(), TokenValue::RightParen) {
            let exp = self.parse_expression::<PreParserExpression>();
            *next.m() = self.factory().new_expression_statement(exp, exp.arrow().position());
        }
        self.expect(TokenValue::RightParen);
        let body_range = rt::room!(PreParserSourceRange);
        *body.m() = self.parse_statement(Ptr::null(), Ptr::null());
        loop_
    }

    pub unsafe fn parse_for_await_statement(
        &self,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) -> PreParserStatement {
        // for await '(' ForDeclaration of AssignmentExpression ')'
        // DCHECK(is_await_allowed());
        let _loop_scope = rt::scoped(FunctionStateLoopScope::new(self.function_state));
        let stmt_pos = self.peek_position();
        rt::scoped!(ForInfo<PreParser>, for_info = <ForInfo<PreParser>>::new(self.p()));
        for_info.mode = VisitMode::ITERATE;
        // Create an in-between scope for let-bound iteration variables.
        let _for_state = rt::scoped(ParserBaseBlockState::<PreParser>::with_zone(self.zone(), self.scope.p()));
        self.expect(TokenValue::For);
        self.expect(TokenValue::Await);
        if self.scanner().literal_contains_escapes() {
            self.impl_().report_unexpected_token(TokenValue::EscapedKeyword);
            return PreParser::null_statement();
        }
        self.expect(TokenValue::LeftParen);
        self.scope().set_start_position(self.position());
        self.scope().set_is_hidden();
        let loop_ = self.factory().new_for_of_statement(stmt_pos, IteratorType::Async);
        // Two suspends: one for next() and one for return()
        self.function_state.add_suspend();
        self.function_state.add_suspend();
        rt::object!(
            ParserBaseTarget<PreParser>,
            target = <ParserBaseTarget<PreParser>>::construct::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypesPreParser,
                PreParserFormalParameters,
            >(self.p(), loop_, labels, own_labels, TargetType::TARGET_FOR_ANONYMOUS)
        );
        let mut each_variable = PreParser::null_expression();
        let mut has_declarations = false;
        let inner_block_scope = self.new_scope(ScopeType::BLOCK_SCOPE);
        inner_block_scope.set_start_position(self.peek_position());
        let starts_with_let = matches!(self.peek(), TokenValue::Let);
        if matches!(self.peek(), TokenValue::Var)
            || matches!(self.peek(), TokenValue::Const)
            || (starts_with_let && self.is_next_let_keyword())
            || self.if_starts_with_using_or_await_using_keyword()
        {
            // The initializer contains declarations
            // 'for' 'await' '(' ForDeclaration 'of' AssignmentExpression ')'
            //     Statement
            // 'for' 'await' '(' 'var' ForBinding 'of' AssignmentExpression ')'
            //     Statement
            has_declarations = true;
            {
                let _inner_state =
                    rt::scoped(ParserBaseBlockState::<PreParser>::new(self.scope.p(), inner_block_scope));
                self.parse_variable_declarations(
                    VariableDeclarationContext::ForStatement,
                    for_info.parsing_result.p(),
                    for_info.bound_names.p(),
                );
            }
            for_info.position = self.position();
            // Only a single declaration is allowed in for-await-of loops
            if for_info.parsing_result.declarations.size() != 1 {
                self.impl_().report_message_at_i8::<13>(
                    for_info.parsing_result.bindings_loc,
                    MessageTemplate::ForInOfLoopMultiBindings,
                    Ptr::new(rt::literal(b"for-await-of\0")),
                );
                return PreParser::null_statement();
            }
            // for-await-of's declarations do not permit initializers.
            if for_info.parsing_result.first_initializer_loc.is_valid() {
                self.impl_().report_message_at_i8::<13>(
                    for_info.parsing_result.first_initializer_loc,
                    MessageTemplate::ForInOfLoopInitializer,
                    Ptr::new(rt::literal(b"for-await-of\0")),
                );
                return PreParser::null_statement();
            }
        } else {
            // The initializer does not contain declarations.
            // 'for' 'await' '(' LeftHandSideExpression 'of' AssignmentExpression ')'
            //     Statement
            if starts_with_let {
                self.impl_().report_message_at_pre_parser(*self.scanner().peek_location(), MessageTemplate::ForOfLet);
                return PreParser::null_statement();
            }
            let lhs_beg_pos = self.peek_position();
            let _inner_state = rt::scoped(ParserBaseBlockState::<PreParser>::new(self.scope.p(), inner_block_scope));
            rt::object!(
                ExpressionParsingScope<ParserTypesPreParser>,
                parsing_scope = <ExpressionParsingScope<ParserTypesPreParser>>::construct::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    PreParserFormalParameters,
                    PreParserStatement,
                >(self.impl_(), ExpressionScopeScopeType::Expression)
            );
            each_variable = self.parse_left_hand_side_expression::<PreParserExpression>();
            let lhs = each_variable;
            let lhs_end_pos = self.end_position();
            if lhs.arrow().is_pattern() {
                parsing_scope.validate_pattern_with_expression(lhs, lhs_beg_pos, lhs_end_pos, 0);
            } else {
                each_variable = parsing_scope.validate_and_rewrite_reference(lhs, lhs_beg_pos, lhs_end_pos);
            }
        }
        self.expect(TokenValue::Of);
        let iterable_block_scope = self.new_scope(ScopeType::BLOCK_SCOPE);
        iterable_block_scope.set_start_position(self.position());
        iterable_block_scope.set_is_hidden();
        let iterable: PreParserExpression = {
            let _block_state = rt::scoped(ParserBaseBlockState::<PreParser>::new(self.scope.p(), iterable_block_scope));
            self.parse_assignment_expression::<PreParserExpression>()
        };
        iterable_block_scope.set_end_position(self.end_position());
        self.expect(TokenValue::RightParen);
        let mut body: PreParserStatement;
        {
            let _block_state = rt::scoped(ParserBaseBlockState::<PreParser>::new(self.scope.p(), inner_block_scope));
            let body_range = rt::room!(PreParserSourceRange);
            body = self.parse_statement(Ptr::null(), Ptr::null());
            self.scope().set_end_position(self.end_position());
            if has_declarations {
                let body_block = PreParser::null_block();
                body_block.arrow().set_scope(self.scope().finalize_block_scope());
                body = body_block.base;
            } else {
                self.scope().finalize_block_scope();
                // DCHECK_NULL(block_scope);
            }
        }
        if !has_declarations {
            self.scope().finalize_block_scope();
            // DCHECK_NULL(for_scope);
            return loop_;
        }
        let init_block = self.impl_().create_for_each_statement_tdz(PreParser::null_block(), for_info.p());
        self.scope().set_end_position(self.end_position());
        let for_scope = self.scope().finalize_block_scope();
        // Parsed for-in loop w/ variable declarations.
        if !PreParser::is_null_pre_parser_block(init_block) {
            init_block.arrow().set_scope(for_scope);
            return init_block.base;
        }
        // DCHECK_NULL(for_scope);
        loop_
    }

    pub unsafe fn check_class_method_name(
        &self,
        name: PreParserIdentifier,
        type_: ParsePropertyKind,
        flags: ParseFunctionFlags,
        is_static: bool,
        has_seen_constructor: Ptr<bool>,
    ) {
        // DCHECK(type == ParsePropertyKind::kMethod || is_accessor(type));
        let avf = self.ast_value_factory();
        if self.impl_().identifier_equals(name.p(), avf.private_constructor_string()) {
            self.report_message(MessageTemplate::ConstructorIsPrivate);
        } else if is_static {
            if self.impl_().identifier_equals(name.p(), avf.prototype_string()) {
                self.report_message(MessageTemplate::StaticPrototype);
                return;
            }
        } else if self.impl_().identifier_equals(name.p(), avf.constructor_string()) {
            if !flags.eq_2(ParseFunctionFlag::IsNormal) || Self::is_accessor(type_) {
                let msg: MessageTemplate = if bitand_4(flags, ParseFunctionFlag::IsGenerator).to_mask_type() != 0 {
                    MessageTemplate::ConstructorIsGenerator
                } else if bitand_4(flags, ParseFunctionFlag::IsAsync).to_mask_type() != 0 {
                    MessageTemplate::ConstructorIsAsync
                } else {
                    MessageTemplate::ConstructorIsAccessor
                };
                self.report_message(msg);
                return;
            }
            if *has_seen_constructor {
                self.report_message(MessageTemplate::DuplicateConstructor);
                return;
            }
            *has_seen_constructor.m() = true;
            return;
        }
    }

    pub unsafe fn check_class_field_name(&self, name: PreParserIdentifier, is_static: bool) {
        let avf = self.ast_value_factory();
        if is_static && self.impl_().identifier_equals(name.p(), avf.prototype_string()) {
            self.report_message(MessageTemplate::StaticPrototype);
            return;
        }
        if self.impl_().identifier_equals(name.p(), avf.constructor_string())
            || self.impl_().identifier_equals(name.p(), avf.private_constructor_string())
        {
            self.report_message(MessageTemplate::ConstructorClassField);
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
    pub scope_stack: Ptr<Ptr<Scope>>,
    pub outer_scope: Ptr<Scope>,
    pub _of: PhantomData<Impl>,
}

impl<Impl: Copy> ParserBaseBlockState<Impl> {
    #[inline]
    pub unsafe fn new(scope_stack: Ptr<Ptr<Scope>>, scope: Ptr<Scope>) -> Self {
        let this = Self { scope_stack, outer_scope: *scope_stack, _of: PhantomData };
        *this.scope_stack.m() = scope;
        this
    }

    #[inline]
    pub unsafe fn with_zone(zone: Ptr<Zone>, scope_stack: Ptr<Ptr<Scope>>) -> Self {
        Self::new(scope_stack, zone.make_scope_scope(zone, *scope_stack, ScopeType::BLOCK_SCOPE))
    }

    #[inline]
    pub unsafe fn destroy(&self) { *self.scope_stack.m() = self.outer_scope; }
}

impl<Impl: Copy> rt::Destroy for ParserBaseBlockState<Impl> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserBaseBlockState<Impl>) { ParserBaseBlockState::<Impl>::destroy(&*this) }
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
    pub stack: Ptr<Ptr<ParserBaseTarget<Impl, T>>>,
    pub statement: T,
    pub labels: Ptr<ZoneList<Ptr<AstRawString>>>,
    pub own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
    pub target_type: TargetType,
    pub previous: Ptr<ParserBaseTarget<Impl, T>>,
    pub _of: PhantomData<Impl>,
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
        &self,
        parser: Ptr<ParserBase<Impl, U, V, W, X, T>>,
        statement: T,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        target_type: TargetType,
    ) {
        self.m().stack = parser.function_state.target_stack_address();
        self.m().statement = statement;
        self.m().labels = labels;
        self.m().own_labels = own_labels;
        self.m().target_type = target_type;
        self.m().previous = *self.stack;
        // DCHECK_IMPLIES(Impl::is_iteration_statement(statement), target_type == Target::TARGET_FOR_ANONYMOUS);
        // DCHECK_IMPLIES(!Impl::is_iteration_statement(statement), own_labels == nullptr);
        *self.stack.m() = self.p();
    }

    #[inline]
    pub unsafe fn destroy(&self) { *self.stack.m() = self.previous; }

    #[inline]
    pub unsafe fn previous(&self) -> Ptr<Self> { self.previous }

    #[inline]
    pub unsafe fn statement(&self) -> T { self.statement }

    #[inline]
    pub unsafe fn labels(&self) -> Ptr<ZoneList<Ptr<AstRawString>>> { self.labels }

    #[inline]
    pub unsafe fn own_labels(&self) -> Ptr<ZoneList<Ptr<AstRawString>>> { self.own_labels }

    #[inline]
    pub unsafe fn is_target_for_anonymous(&self) -> bool {
        matches!(self.target_type, TargetType::TARGET_FOR_ANONYMOUS)
    }
}

impl ParserBaseTarget<Parser, Ptr<BreakableStatement>> {
    #[inline]
    pub unsafe fn is_iteration(&self) -> bool { Parser::is_iteration_statement(self.statement.cast()) }
}

impl ParserBaseTarget<PreParser> {
    #[inline]
    pub unsafe fn is_iteration(&self) -> bool { PreParser::is_iteration_statement(self.statement) }
}

impl<Impl: Copy, T: Copy> rt::Destroy for ParserBaseTarget<Impl, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserBaseTarget<Impl, T>) { ParserBaseTarget::<Impl, T>::destroy(&*this) }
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
    pub function_state_stack: Ptr<Ptr<ParserBaseFunctionState<Impl, T>>>,
    pub outer_function_state: Ptr<ParserBaseFunctionState<Impl, T>>,
    pub scope: Ptr<DeclarationScope>,
    pub kind: FunctionKind,
    pub target_stack: Ptr<ParserBaseTarget<Impl, T>>,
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
    pub _of: PhantomData<Impl>,
}

rt::derives!([Impl: Copy, T: Copy] ParserBaseFunctionState<Impl, T>, base: ParserBaseBlockState<Impl>);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionOrEvalRecordingScope<Impl, T = PreParserStatement> {
    pub state_and_prev_value: PointerWithPayload<ParserBaseFunctionState<Impl, T>, bool, 1>,
    pub _of: PhantomData<(Impl, T)>,
}

impl<Impl: Copy, T: Copy> FunctionOrEvalRecordingScope<Impl, T> {
    #[inline]
    pub unsafe fn new(state: Ptr<ParserBaseFunctionState<Impl, T>>) -> Self {
        let this = Self {
            state_and_prev_value: PointerWithPayload::with_pointer_and_payload(state, state.contains_function_or_eval),
            _of: PhantomData,
        };
        state.m().contains_function_or_eval = false;
        this
    }

    #[inline]
    pub unsafe fn destroy<const N: usize>(&self) {
        let found = self.state_and_prev_value.arrow::<N>().contains_function_or_eval;
        if !found {
            self.state_and_prev_value.arrow::<N>().m().contains_function_or_eval =
                self.state_and_prev_value.get_payload();
        }
    }
}

impl rt::Destroy for FunctionOrEvalRecordingScope<Parser, Ptr<BreakableStatement>> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionOrEvalRecordingScope<Parser, Ptr<BreakableStatement>>) {
        FunctionOrEvalRecordingScope::<Parser, Ptr<BreakableStatement>>::destroy::<
            { PointerWithPayloadFunctionState::POINTER_MASK },
        >(&*this)
    }
}

impl rt::Destroy for FunctionOrEvalRecordingScope<PreParser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionOrEvalRecordingScope<PreParser>) {
        <FunctionOrEvalRecordingScope<PreParser>>::destroy::<
            { PointerWithPayload::<ParserBaseFunctionState<PreParser>, bool, 1>::POINTER_MASK },
        >(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionStateLoopScope<Impl, T = PreParserStatement> {
    pub function_state: Ptr<ParserBaseFunctionState<Impl, T>>,
    pub _of: PhantomData<Impl>,
}

impl<Impl: Copy, T: Copy> FunctionStateLoopScope<Impl, T> {
    #[inline]
    pub unsafe fn new(function_state: Ptr<ParserBaseFunctionState<Impl, T>>) -> Self {
        let this = Self { function_state, _of: PhantomData };
        this.function_state.m().loop_nesting_depth = this.function_state.loop_nesting_depth.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.function_state.m().loop_nesting_depth = self.function_state.loop_nesting_depth.wrapping_sub(1);
    }
}

impl<Impl: Copy, T: Copy> rt::Destroy for FunctionStateLoopScope<Impl, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionStateLoopScope<Impl, T>) { FunctionStateLoopScope::<Impl, T>::destroy(&*this) }
}

impl<Impl: Copy, T: Copy> ParserBaseFunctionState<Impl, T> {
    #[inline]
    pub unsafe fn construct(
        &self,
        function_state_stack: Ptr<Ptr<Self>>,
        scope_stack: Ptr<Ptr<Scope>>,
        scope: Ptr<DeclarationScope>,
    ) {
        self.construct_with_kind(function_state_stack, scope_stack, scope, scope.function_kind());
    }

    #[inline]
    pub unsafe fn add_property(&self) {
        self.m().expected_property_count = self.expected_property_count.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn expected_property_count(&self) -> i32 { self.expected_property_count }

    #[inline]
    pub unsafe fn disable_optimization(&self, reason: BailoutReason) { self.m().dont_optimize_reason = reason; }

    #[inline]
    pub unsafe fn add_suspend(&self) { self.m().suspend_count = self.suspend_count.wrapping_add(1); }

    #[inline]
    pub unsafe fn suspend_count(&self) -> i32 { self.suspend_count }

    #[inline]
    pub unsafe fn kind(&self) -> FunctionKind { self.kind }

    #[inline]
    pub unsafe fn next_function_is_likely_called(&self) -> bool { self.next_function_is_likely_called }

    #[inline]
    pub unsafe fn previous_function_was_likely_called(&self) -> bool { self.previous_function_was_likely_called }

    #[inline]
    pub unsafe fn set_next_function_is_likely_called(&self) {
        self.m().next_function_is_likely_called = !V8_FLAGS.max_lazy.to_value();
    }

    #[inline]
    pub unsafe fn record_function_or_eval_call(&self) { self.m().contains_function_or_eval = true; }

    #[inline]
    pub unsafe fn contains_function_or_eval(&self) -> bool { self.contains_function_or_eval }

    #[inline]
    pub unsafe fn loop_nesting_depth(&self) -> i32 { self.loop_nesting_depth }

    #[inline]
    pub unsafe fn target_stack_address(&self) -> Ptr<Ptr<ParserBaseTarget<Impl, T>>> { self.target_stack.p() }

    pub unsafe fn construct_with_kind(
        &self,
        function_state_stack: Ptr<Ptr<Self>>,
        scope_stack: Ptr<Ptr<Scope>>,
        scope: Ptr<DeclarationScope>,
        kind: FunctionKind,
    ) {
        *self.p().cast::<ParserBaseBlockState<Impl>>().m() = ParserBaseBlockState::new(scope_stack, scope.cast());
        self.m().expected_property_count = 0;
        self.m().suspend_count = 0;
        self.m().loop_nesting_depth = 0;
        self.m().function_state_stack = function_state_stack;
        self.m().outer_function_state = *function_state_stack;
        self.m().scope = scope;
        self.m().kind = kind;
        self.m().target_stack = Ptr::null();
        self.m().dont_optimize_reason = BailoutReason::NoReason;
        self.m().next_function_is_likely_called = false;
        self.m().previous_function_was_likely_called = false;
        self.m().contains_function_or_eval = false;
        *function_state_stack.m() = self.p();
        if !self.outer_function_state.is_null() {
            self.outer_function_state.m().previous_function_was_likely_called =
                self.outer_function_state.next_function_is_likely_called;
            self.outer_function_state.m().next_function_is_likely_called = false;
        }
    }

    pub unsafe fn destroy(&self) {
        *self.function_state_stack.m() = self.outer_function_state;
        ParserBaseBlockState::<Impl>::destroy(self);
    }
}

impl ParserBaseFunctionState<Parser, Ptr<BreakableStatement>> {
    #[inline]
    pub unsafe fn scope(&self) -> Ptr<DeclarationScope> { self.scope.as_declaration_scope_mut() }
}

impl ParserBaseFunctionState<PreParser> {
    /// As if there had been a FunctionState for the next function.
    #[inline]
    pub unsafe fn skip_function(&self) {
        self.m().previous_function_was_likely_called = self.next_function_is_likely_called;
        self.m().next_function_is_likely_called = false;
    }
}

impl<Impl: Copy, T: Copy> rt::Destroy for ParserBaseFunctionState<Impl, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserBaseFunctionState<Impl, T>) {
        ParserBaseFunctionState::<Impl, T>::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarationDescriptor<Impl> {
    pub mode: VariableMode,
    pub kind: VariableKind,
    pub declaration_pos: i32,
    pub initialization_pos: i32,
    pub _of: PhantomData<Impl>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarationParsingResult<Impl, T = PreParserExpression> {
    pub descriptor: DeclarationDescriptor<Impl>,
    pub declarations:
        vector<DeclarationParsingResultDeclaration<Impl, T>, allocator<DeclarationParsingResultDeclaration<Impl, T>>>,
    pub first_initializer_loc: ScannerLocation,
    pub bindings_loc: ScannerLocation,
    pub _of: PhantomData<Impl>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DeclarationParsingResultDeclaration<Impl, T = PreParserExpression> {
    pub pattern: T,
    pub initializer: T,
    pub value_beg_pos: i32,
    pub _of: PhantomData<Impl>,
}

impl<Impl: Copy, T: Copy> DeclarationParsingResultDeclaration<Impl, T> {
    #[inline]
    // DCHECK_IMPLIES(Impl::is_null(pattern), Impl::is_null(initializer));
    pub unsafe fn new(pattern: T, initializer: T) -> Self {
        Self { pattern, initializer, value_beg_pos: NO_SOURCE_POSITION, _of: PhantomData }
    }
}

impl<Impl: Copy, T: Copy> DeclarationParsingResult<Impl, T> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            descriptor: rt::room::<DeclarationDescriptor<Impl>>(),
            declarations: vector::new(),
            first_initializer_loc: ScannerLocation::invalid(),
            bindings_loc: ScannerLocation::invalid(),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.declarations.destroy(); }
}

impl<Impl: Copy, T: Copy> rt::Destroy for DeclarationParsingResult<Impl, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut DeclarationParsingResult<Impl, T>) {
        DeclarationParsingResult::<Impl, T>::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CatchInfo<Impl, T = PreParserExpression> {
    pub pattern: T,
    pub variable: Ptr<Variable>,
    pub scope: Ptr<Scope>,
    pub _of: PhantomData<Impl>,
}

impl CatchInfo<Parser, Ptr<Expression>> {
    #[inline]
    pub unsafe fn new(parser: Ptr<ParserBaseParser>) -> Self {
        Self { pattern: Ptr::null(), variable: Ptr::null(), scope: Ptr::null(), _of: PhantomData }
    }
}

impl CatchInfo<PreParser> {
    #[inline]
    pub unsafe fn new(parser: Ptr<ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory>>) -> Self {
        Self { pattern: PreParser::null_expression(), variable: Ptr::null(), scope: Ptr::null(), _of: PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInfo<Impl, T = PreParserExpression> {
    pub bound_names: ZoneList<Ptr<AstRawString>>,
    pub mode: VisitMode,
    pub position: i32,
    pub parsing_result: DeclarationParsingResult<Impl, T>,
    pub _of: PhantomData<Impl>,
}

impl<Impl: Copy, T: Copy> ForInfo<Impl, T> {
    #[inline]
    pub unsafe fn new<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        parser: Ptr<ParserBase<Impl, U, V, W, X, Y>>,
    ) -> Self {
        Self {
            bound_names: ZoneList::new(1, parser.zone()),
            mode: VisitMode::ENUMERATE,
            position: NO_SOURCE_POSITION,
            parsing_result: DeclarationParsingResult::new(),
            _of: PhantomData,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.parsing_result.destroy(); }
}

impl<Impl: Copy, T: Copy> rt::Destroy for ForInfo<Impl, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ForInfo<Impl, T>) { ForInfo::<Impl, T>::destroy(&*this) }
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
    pub static_elements_scope: Ptr<DeclarationScope>,
    pub instance_members_scope: Ptr<DeclarationScope>,
    pub home_object_variable: Ptr<Variable>,
    pub static_home_object_variable: Ptr<Variable>,
    pub autoaccessor_count: i32,
    pub static_elements_function_id: i32,
    pub instance_members_function_id: i32,
    pub computed_field_count: i32,
    pub has_seen_constructor: bool,
    pub bits: u8,
    pub _of: PhantomData<Impl>,
}

impl<Impl: Copy, T: Copy, U: Copy, V: Copy, W: Copy> ClassInfo<Impl, T, U, V, W> {
    #[inline(always)]
    pub unsafe fn has_static_computed_names(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_static_computed_names(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 0, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn has_static_private_methods_or_accessors(&self) -> bool {
        rt::bits_get(&raw const self.bits, 1, 1) != 0
    }

    #[inline(always)]
    pub unsafe fn set_has_static_private_methods_or_accessors(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 1, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn has_static_blocks(&self) -> bool { rt::bits_get(&raw const self.bits, 2, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_static_blocks(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 2, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn requires_brand(&self) -> bool { rt::bits_get(&raw const self.bits, 3, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_requires_brand(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 3, 1, value as u8)
    }

    #[inline(always)]
    pub unsafe fn is_anonymous(&self) -> bool { rt::bits_get(&raw const self.bits, 4, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_is_anonymous(&self, value: bool) {
        rt::bits_set((&raw const self.bits).cast_mut(), 4, 1, value as u8)
    }
}

impl ClassInfoParser {
    #[inline]
    pub unsafe fn new(parser: Ptr<ParserBaseParser>) -> Self {
        Self {
            extends: Ptr::null(),
            public_members: parser.impl_().new_class_property_list(4),
            private_members: parser.impl_().new_class_property_list(4),
            static_elements: parser.impl_().new_class_static_element_list(4),
            instance_fields: parser.impl_().new_class_property_list(4),
            constructor: Ptr::null(),
            static_elements_scope: Ptr::null(),
            instance_members_scope: Ptr::null(),
            home_object_variable: Ptr::null(),
            static_home_object_variable: Ptr::null(),
            autoaccessor_count: 0,
            static_elements_function_id: -1,
            instance_members_function_id: -1,
            computed_field_count: 0,
            has_seen_constructor: false,
            bits: 0,
            _of: PhantomData,
        }
    }
}

impl ClassInfo<PreParser> {
    #[inline]
    pub unsafe fn new(parser: Ptr<ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory>>) -> Self {
        Self {
            extends: PreParser::null_expression(),
            public_members: parser.impl_().new_class_property_list(4),
            private_members: parser.impl_().new_class_property_list(4),
            static_elements: parser.impl_().new_class_static_element_list(4),
            instance_fields: parser.impl_().new_class_property_list(4),
            constructor: PreParser::null_expression(),
            static_elements_scope: Ptr::null(),
            instance_members_scope: Ptr::null(),
            home_object_variable: Ptr::null(),
            static_home_object_variable: Ptr::null(),
            autoaccessor_count: 0,
            static_elements_function_id: -1,
            instance_members_function_id: -1,
            computed_field_count: 0,
            has_seen_constructor: false,
            bits: 0,
            _of: PhantomData,
        }
    }
}

impl<Impl: Copy, T: Copy, U: Copy, V: Copy, W: Copy> ClassInfo<Impl, T, U, V, W> {
    #[inline]
    pub unsafe fn has_static_elements(&self) -> bool { !self.static_elements_scope.is_null() }

    #[inline]
    pub unsafe fn has_instance_members(&self) -> bool { !self.instance_members_scope.is_null() }

    #[inline]
    pub unsafe fn ensure_static_elements_scope<X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        &self,
        parser: Ptr<ParserBase<Impl, X, Y, Z, T2, T2_2>>,
        beg_pos: i32,
        info_id: i32,
    ) -> Ptr<DeclarationScope> {
        if !self.has_static_elements() {
            let kind: FunctionKind = if self.has_instance_members() {
                FunctionKind::ClassStaticInitializerFunctionPrecededByMember
            } else {
                FunctionKind::ClassStaticInitializerFunction
            };
            self.m().static_elements_scope = parser.new_function_scope(kind, Ptr::null());
            self.static_elements_scope.set_language_mode(LanguageMode::Strict);
            self.static_elements_scope.set_start_position(beg_pos);
            self.static_elements_scope.set_class_initializer_allows_await(parser.is_await_allowed());
            self.m().static_elements_function_id = info_id;
            // Actually consume the id. The id that was passed in might be an
            // earlier id in case of computed property names.
            parser.get_next_info_id();
        }
        self.static_elements_scope
    }

    #[inline]
    pub unsafe fn ensure_instance_members_scope<X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        &self,
        parser: Ptr<ParserBase<Impl, X, Y, Z, T2, T2_2>>,
        beg_pos: i32,
        info_id: i32,
    ) -> Ptr<DeclarationScope> {
        if !self.has_instance_members() {
            let kind: FunctionKind = if self.has_static_elements() {
                FunctionKind::ClassMembersInitializerFunctionPrecededByStatic
            } else {
                FunctionKind::ClassMembersInitializerFunction
            };
            self.m().instance_members_scope = parser.new_function_scope(kind, Ptr::null());
            self.instance_members_scope.set_language_mode(LanguageMode::Strict);
            self.instance_members_scope.set_start_position(beg_pos);
            self.instance_members_scope.set_class_initializer_allows_await(parser.is_await_allowed());
            self.m().instance_members_function_id = info_id;
            // Actually consume the id. The id that was passed in might be an
            // earlier id in case of computed property names.
            parser.get_next_info_id();
        }
        self.instance_members_scope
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
    pub accumulation_scope: Ptr<AccumulationScope<T, Impl>>,
    pub name: U,
    pub position: PropertyPosition,
    pub function_flags: ParseFunctionFlags,
    pub kind: ParsePropertyKind,
    pub is_computed_name: bool,
    pub is_private: bool,
    pub is_static: bool,
    pub is_rest: bool,
    pub allow_reindex_scope: OptionalAllowReindexScope,
    pub _of: PhantomData<T>,
}

impl ParsePropertyInfo<Parser, ParserTypesParser, Ptr<AstRawString>> {
    #[inline]
    pub unsafe fn new(
        parser: Ptr<ParserBaseParser>,
        accumulation_scope: Ptr<AccumulationScope<ParserTypesParser, Parser>>,
    ) -> Self {
        Self {
            accumulation_scope,
            name: Ptr::null(),
            position: PropertyPosition::ClassLiteral,
            function_flags: ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsNormal),
            kind: ParsePropertyKind::NotSet,
            is_computed_name: false,
            is_private: false,
            is_static: false,
            is_rest: false,
            allow_reindex_scope: OptionalAllowReindexScope::new(),
            _of: PhantomData,
        }
    }
}

impl ParsePropertyInfo<PreParser, ParserTypesPreParser> {
    #[inline]
    pub unsafe fn new(
        parser: Ptr<ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory>>,
        accumulation_scope: Ptr<AccumulationScope<ParserTypesPreParser>>,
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
            _of: PhantomData,
        }
    }
}

impl<Impl: Copy, T: Copy, U: Copy> ParsePropertyInfo<Impl, T, U> {
    #[inline]
    pub unsafe fn parse_property_kind_from_token(&self, token: TokenValue) -> bool {
        // This returns true, setting the property kind, iff the given token is
        // one which must occur after a property name, indicating that the
        // previous token was in fact a name and not a modifier (like the "get" in
        // "get x").
        match token {
            TokenValue::Colon => {
                self.m().kind = ParsePropertyKind::Value;
                return true;
            }
            TokenValue::Comma => {
                self.m().kind = ParsePropertyKind::Shorthand;
                return true;
            }
            TokenValue::RightBrace => {
                self.m().kind = ParsePropertyKind::ShorthandOrClassField;
                return true;
            }
            TokenValue::Assign => {
                self.m().kind = ParsePropertyKind::Assign;
                return true;
            }
            TokenValue::LeftParen => {
                self.m().kind = ParsePropertyKind::Method;
                return true;
            }
            TokenValue::Mul | TokenValue::Semicolon | TokenValue::Eos => {
                self.m().kind = ParsePropertyKind::ClassField;
                return true;
            }
            _ => {}
        }
        false
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.allow_reindex_scope.destroy(); }
}

impl<Impl: Copy, T: Copy, U: Copy> rt::Destroy for ParsePropertyInfo<Impl, T, U> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParsePropertyInfo<Impl, T, U>) { ParsePropertyInfo::<Impl, T, U>::destroy(&*this) }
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
    U = AstNodeFactory,
    V = ParserTypesParser,
    W = PreParserFormalParameters,
    X = PreParserStatement,
> {
    pub parser: Ptr<ParserBase<Impl, T, U, V, W, X>>,
    pub previous_accept_in: bool,
    pub _of: PhantomData<V>,
}

impl<Impl: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> AcceptINScope<Impl, T, U, V, W, X> {
    #[inline]
    pub unsafe fn new(parser: Ptr<ParserBase<Impl, T, U, V, W, X>>, accept_in: bool) -> Self {
        let this = Self { parser, previous_accept_in: parser.accept_in, _of: PhantomData };
        this.parser.m().accept_in = accept_in;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.parser.m().accept_in = self.previous_accept_in; }
}

impl<Impl: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> rt::Destroy for AcceptINScope<Impl, T, U, V, W, X> {
    #[inline(always)]
    unsafe fn destroy(this: *mut AcceptINScope<Impl, T, U, V, W, X>) {
        AcceptINScope::<Impl, T, U, V, W, X>::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterParsingScope<Impl, T = PreParserFormalParameters> {
    pub parser: Ptr<Impl>,
    pub parent_parameters: Ptr<T>,
}

impl ParameterParsingScope<Parser, ParserFormalParameters> {
    #[inline]
    pub unsafe fn new(parser: Ptr<Parser>, parameters: Ptr<ParserFormalParameters>) -> Self {
        let mut this = Self { parser, parent_parameters: Ptr::null() };
        this.parent_parameters = this.parser.parameters;
        this.parser.m().parameters = parameters;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.parser.m().parameters = self.parent_parameters; }
}

impl ParameterParsingScope<PreParser> {
    #[inline]
    pub unsafe fn new(parser: Ptr<PreParser>, parameters: Ptr<PreParserFormalParameters>) -> Self {
        let mut this = Self { parser, parent_parameters: Ptr::null() };
        this.parent_parameters = this.parser.parameters;
        this.parser.m().parameters = parameters;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.parser.m().parameters = self.parent_parameters; }
}

impl rt::Destroy for ParameterParsingScope<Parser, ParserFormalParameters> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParameterParsingScope<Parser, ParserFormalParameters>) {
        ParameterParsingScope::<Parser, ParserFormalParameters>::destroy(&*this)
    }
}

impl rt::Destroy for ParameterParsingScope<PreParser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParameterParsingScope<PreParser>) {
        <ParameterParsingScope<PreParser>>::destroy(&*this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionParsingScope<Impl, T = ParserTypesParser> {
    pub parser: Ptr<Impl>,
    pub expression_scope: Ptr<ExpressionScope<T, Impl>>,
    pub _of: PhantomData<T>,
}

impl FunctionParsingScope<Parser> {
    #[inline]
    pub unsafe fn new(parser: Ptr<Parser>) -> Self {
        let mut this = Self { parser, expression_scope: Ptr::null(), _of: PhantomData };
        this.expression_scope = this.parser.expression_scope;
        this.parser.m().expression_scope = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.parser.m().expression_scope = self.expression_scope; }
}

impl FunctionParsingScope<PreParser, ParserTypesPreParser> {
    #[inline]
    pub unsafe fn new(parser: Ptr<PreParser>) -> Self {
        let mut this = Self { parser, expression_scope: Ptr::null(), _of: PhantomData };
        this.expression_scope = this.parser.expression_scope;
        this.parser.m().expression_scope = Ptr::null();
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.parser.m().expression_scope = self.expression_scope; }
}

impl rt::Destroy for FunctionParsingScope<Parser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionParsingScope<Parser>) { <FunctionParsingScope<Parser>>::destroy(&*this) }
}

impl rt::Destroy for FunctionParsingScope<PreParser, ParserTypesPreParser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut FunctionParsingScope<PreParser, ParserTypesPreParser>) {
        FunctionParsingScope::<PreParser, ParserTypesPreParser>::destroy(&*this)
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
    pub scope: Ptr<DeclarationScope>,
    pub function_literal_id: i32,
    pub could_be_immediately_invoked: bool,
    pub allow_reindex_scope: Ptr<AllowReindexScope>,
    pub _of: PhantomData<Impl>,
}

impl<Impl: Copy> NextArrowFunctionInfo<Impl> {
    #[inline]
    pub unsafe fn reset(&self) {
        self.m().scope = Ptr::null();
        self.m().function_literal_id = -1;
        self.clear_strict_parameter_error();
        self.m().could_be_immediately_invoked = false;
        self.m().allow_reindex_scope = Ptr::null();
        // DCHECK(HasInitialState());
    }

    /// Tracks strict-mode parameter violations of sloppy-mode arrow heads in
    /// case the function ends up becoming strict mode. Only one global place to
    /// track this is necessary since arrow functions with none-simple parameters
    /// cannot become strict-mode later on.
    #[inline]
    pub unsafe fn clear_strict_parameter_error(&self) {
        self.m().strict_parameter_error_location = ScannerLocation::invalid();
        self.m().strict_parameter_error_message = MessageTemplate::None;
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            strict_parameter_error_location: ScannerLocation::invalid(),
            strict_parameter_error_message: MessageTemplate::None,
            scope: Ptr::null(),
            function_literal_id: -1,
            could_be_immediately_invoked: false,
            allow_reindex_scope: Ptr::null(),
            _of: PhantomData,
        }
    }
}

impl<Impl: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ParserBase<Impl, T, U, V, W, X> {
    /// All implementation-specific methods must be called through this.
    #[inline]
    pub unsafe fn impl_(&self) -> Ptr<Impl> { self.p().cast() }

    #[inline]
    pub unsafe fn flags(&self) -> Ptr<UnoptimizedCompileFlags> { self.flags.p() }

    #[inline]
    pub unsafe fn has_module_in_scope_chain(&self) -> bool { self.has_module_in_scope_chain_bit() }

    /// DebugEvaluate code
    #[inline]
    pub unsafe fn is_parsing_while_debugging(&self) -> bool {
        matches!(self.flags().parsing_while_debugging(), ParsingWhileDebugging::Yes)
    }

    #[inline]
    pub unsafe fn allow_eval_cache(&self) -> bool { self.allow_eval_cache }

    #[inline]
    pub unsafe fn set_allow_eval_cache(&self, allow: bool) { self.m().allow_eval_cache = allow; }

    #[inline(always)]
    pub unsafe fn has_error(&self) -> bool { self.scanner().has_parser_error() }

    #[inline]
    pub unsafe fn stack_limit(&self) -> usize { self.stack_limit }

    #[inline]
    pub unsafe fn loop_nesting_depth(&self) -> i32 { self.function_state.loop_nesting_depth() }

    #[inline]
    pub unsafe fn peek_next_info_id(&self) -> i32 { self.info_id.wrapping_add(1) }

    #[inline]
    pub unsafe fn get_next_info_id(&self) -> i32 {
        self.m().info_id = self.info_id.wrapping_add(1);
        self.info_id
    }

    #[inline]
    pub unsafe fn get_last_info_id(&self) -> i32 { self.info_id }

    #[inline]
    pub unsafe fn skip_infos(&self, delta: i32) { self.m().info_id = self.info_id.wrapping_add(delta); }

    #[inline]
    pub unsafe fn reset_info_id(&self, id: i32) {
        // DCHECK_LE(0, id);
        self.m().info_id = id;
    }

    /// The Zone where the parsing outputs are stored.
    #[inline]
    pub unsafe fn main_zone(&self) -> Ptr<Zone> { self.ast_value_factory().single_parse_zone() }

    /// The current Zone, which might be the main zone or a temporary Zone.
    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn target_stack(&self) -> Ptr<ParserBaseTarget<Impl, X>> { *self.function_state.target_stack_address() }

    #[inline]
    pub unsafe fn declare_label(
        &self,
        labels: Ptr<Ptr<ZoneList<Ptr<AstRawString>>>>,
        own_labels: Ptr<Ptr<ZoneList<Ptr<AstRawString>>>>,
        label: Ptr<AstRawString>,
    ) where
        Self: ReportMessageAt<AstRawString, Ptr<AstRawString>>,
    {
        if self.contains_label(*labels, label) || self.target_stack_contains_label(label) {
            self.report_message_message_template(MessageTemplate::LabelRedeclaration, label);
            return;
        }
        // Add {label} to both {labels} and {own_labels}.
        if (*labels).is_null() {
            // DCHECK_NULL(*own_labels);
            *labels.m() = self.zone().make(ZoneList::<Ptr<AstRawString>>::new(1, self.zone()));
            *own_labels.m() = self.zone().make(ZoneList::<Ptr<AstRawString>>::new(1, self.zone()));
        } else if (*own_labels).is_null() {
            *own_labels.m() = self.zone().make(ZoneList::<Ptr<AstRawString>>::new(1, self.zone()));
        }
        (**labels).add_2(label, self.zone());
        (**own_labels).add_2(label, self.zone());
    }

    #[inline]
    pub unsafe fn contains_label(&self, labels: Ptr<ZoneList<Ptr<AstRawString>>>, label: Ptr<AstRawString>) -> bool {
        // DCHECK_NOT_NULL(label);
        if !labels.is_null() {
            let mut i = labels.length();
            while {
                let v = i;
                i = v.wrapping_sub(1);
                v
            } > 0
            {
                if *labels.at(i) == label {
                    return true;
                }
            }
        }
        false
    }

    #[inline]
    pub unsafe fn target_stack_contains_label(&self, label: Ptr<AstRawString>) -> bool {
        let mut t = self.target_stack();
        while !t.is_null() {
            if self.contains_label(t.labels(), label) {
                return true;
            }
            t = t.previous();
        }
        false
    }

    #[inline]
    pub unsafe fn class_property_kind_for(&self, kind: ParsePropertyKind) -> ClassLiteralPropertyKind {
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
    pub unsafe fn get_variable_mode(&self, kind: ClassLiteralPropertyKind) -> VariableMode {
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
        &self,
        ast_value_factory: Ptr<AstValueFactory>,
        index: i32,
    ) -> Ptr<AstRawString> {
        let mut name = rt::room!(string);
        {
            rt::temp!(t, string);
            to_string(t.p().raw(), index);
            add_str(name.p(), c".class-field-".p(), t.live());
        }
        let _name = rt::guard(name.p());
        ast_value_factory.get_one_byte_string_str(name.c_str())
    }

    #[inline]
    pub unsafe fn auto_accessor_variable_name(
        &self,
        ast_value_factory: Ptr<AstValueFactory>,
        index: i32,
    ) -> Ptr<AstRawString> {
        let mut name = rt::room!(string);
        {
            rt::temp!(t, string);
            to_string(t.p().raw(), index);
            add_str(name.p(), c".accessor-storage-".p(), t.live());
        }
        let _name = rt::guard(name.p());
        ast_value_factory.get_one_byte_string_str(name.c_str())
    }

    #[inline]
    pub unsafe fn new_script_scope(&self, repl_mode: REPLMode) -> Ptr<DeclarationScope> {
        self.zone().make_declaration_scope_ast_value_factory(self.zone(), self.ast_value_factory(), repl_mode)
    }

    #[inline]
    pub unsafe fn new_varblock_scope(&self) -> Ptr<DeclarationScope> {
        self.zone().make_declaration_scope_scope(
            self.zone(),
            self.scope(),
            ScopeType::BLOCK_SCOPE,
            FunctionKind::NormalFunction,
        )
    }

    #[inline]
    pub unsafe fn new_module_scope(&self, parent: Ptr<DeclarationScope>) -> Ptr<ModuleScope> {
        self.zone().make_module_scope_declaration_scope(parent, self.ast_value_factory())
    }

    #[inline]
    pub unsafe fn new_class_scope(&self, parent: Ptr<Scope>, is_anonymous: bool) -> Ptr<ClassScope> {
        self.zone().make_class_scope_zone(self.zone(), parent, is_anonymous)
    }

    #[inline]
    pub unsafe fn new_block_scope_for_object_literal(&self) -> Ptr<Scope> {
        let scope = self.new_scope(ScopeType::BLOCK_SCOPE);
        scope.set_is_block_scope_for_object_literal();
        scope
    }

    #[inline]
    pub unsafe fn new_scope(&self, scope_type: ScopeType) -> Ptr<Scope> {
        self.new_scope_with_parent(self.scope(), scope_type)
    }

    /// This constructor should only be used when absolutely necessary. Most scopes
    /// should automatically use scope() as parent, and be fine with
    /// new_scope(ScopeType) above.
    #[inline]
    pub unsafe fn new_scope_with_parent(&self, parent: Ptr<Scope>, scope_type: ScopeType) -> Ptr<Scope> {
        // Must always use the specific constructors for the blocklisted scope
        // types.
        // DCHECK_NE(FUNCTION_SCOPE, scope_type);
        // DCHECK_NE(SCRIPT_SCOPE, scope_type);
        // DCHECK_NE(REPL_MODE_SCOPE, scope_type);
        // DCHECK_NE(MODULE_SCOPE, scope_type);
        // DCHECK_NOT_NULL(parent);
        self.zone().make_scope_scope(self.zone(), parent, scope_type)
    }

    /// Creates a function scope that always allocates in zone(). The function
    /// scope itself is either allocated in zone() or in target_zone if one is
    /// passed in.
    #[inline]
    pub unsafe fn new_function_scope(&self, kind: FunctionKind, mut parse_zone: Ptr<Zone>) -> Ptr<DeclarationScope> {
        // DCHECK(ast_value_factory());
        if parse_zone.is_null() {
            parse_zone = self.zone();
        }
        let result =
            self.zone().make_declaration_scope_scope(parse_zone, self.scope(), ScopeType::FUNCTION_SCOPE, kind);
        // Record presence of an inner function scope
        self.function_state.record_function_or_eval_call();
        // TODO(verwaest): Move into the DeclarationScope constructor.
        if !is_arrow_function(kind) {
            result.declare_default_function_variables(self.ast_value_factory());
        }
        result
    }

    #[inline(always)]
    pub unsafe fn get_declaration_scope(&self) -> Ptr<DeclarationScope> { self.scope().get_declaration_scope() }

    #[inline(always)]
    pub unsafe fn get_closure_scope(&self) -> Ptr<DeclarationScope> { self.scope().get_closure_scope_mut() }

    #[inline]
    pub unsafe fn scanner(&self) -> Ptr<Scanner> { self.scanner }

    #[inline]
    pub unsafe fn ast_value_factory(&self) -> Ptr<AstValueFactory> { self.ast_value_factory }

    #[inline]
    pub unsafe fn position(&self) -> i32 { self.scanner.location().beg_pos }

    #[inline]
    pub unsafe fn peek_position(&self) -> i32 { self.scanner.peek_location().beg_pos }

    #[inline]
    pub unsafe fn end_position(&self) -> i32 { self.scanner.location().end_pos }

    #[inline]
    pub unsafe fn peek_end_position(&self) -> i32 { self.scanner.peek_location().end_pos }

    #[inline]
    pub unsafe fn stack_overflow(&self) -> bool { self.pending_error_handler().stack_overflow() }

    #[inline]
    pub unsafe fn set_stack_overflow(&self) {
        self.scanner.set_parser_error();
        self.pending_error_handler_mut().set_stack_overflow();
    }

    #[inline]
    pub unsafe fn check_stack_overflow(&self) {
        // Any further calls to Next or peek will return the illegal token.
        if get_current_stack_position() < self.stack_limit {
            self.set_stack_overflow();
        }
    }

    #[inline(always)]
    pub unsafe fn peek(&self) -> TokenValue { self.scanner().peek() }

    #[inline(always)]
    pub unsafe fn peek_ahead_ahead(&self) -> TokenValue { self.scanner().peek_ahead_ahead() }

    #[inline(always)]
    pub unsafe fn peek_ahead(&self) -> TokenValue { self.scanner().peek_ahead() }

    #[inline(always)]
    pub unsafe fn next(&self) -> TokenValue { self.scanner().next_mut_2() }

    #[inline(always)]
    pub unsafe fn consume(&self, token: TokenValue) {
        self.scanner().next_mut_2();
        // DCHECK_IMPLIES(!has_error(), next == token);
    }

    #[inline(always)]
    pub unsafe fn check(&self, token: TokenValue) -> bool {
        let next = self.scanner().peek();
        if next == token {
            self.consume(next);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn expect(&self, token: TokenValue)
    where
        Self: ReportUnexpectedToken,
    {
        let next = self.next();
        if next != token {
            <Self as ReportUnexpectedToken>::report_unexpected_token(self, next);
        }
    }

    #[inline]
    pub unsafe fn expect_semicolon(&self)
    where
        Self: expression_scope::ReportMessageAt + ReportUnexpectedToken,
    {
        // Check for automatic semicolon insertion according to
        // the rules given in ECMA-262, section 7.9, page 21.
        let tok = self.peek();
        if matches!(tok, TokenValue::Semicolon) {
            self.next();
            return;
        }
        if self.scanner().has_line_terminator_before_next() || Token::is_auto_semicolon(tok) {
            return;
        }
        if matches!(self.scanner().current_token(), TokenValue::Await) && !self.is_async_function() {
            if matches!(self.flags().parsing_while_debugging(), ParsingWhileDebugging::Yes) {
                <Self as expression_scope::ReportMessageAt>::report_message_at(
                    self,
                    *self.scanner().location(),
                    MessageTemplate::AwaitNotInDebugEvaluate,
                );
            } else {
                <Self as expression_scope::ReportMessageAt>::report_message_at(
                    self,
                    *self.scanner().location(),
                    MessageTemplate::AwaitNotInAsyncContext,
                );
            }
            return;
        }
        <Self as ReportUnexpectedToken>::report_unexpected_token(self, self.next());
    }

    #[inline]
    pub unsafe fn peek_any_identifier(&self) -> bool { Token::is_any_identifier(self.peek()) }

    #[inline]
    pub unsafe fn peek_contextual_keyword(&self, name: Ptr<AstRawString>) -> bool {
        matches!(self.peek(), TokenValue::Identifier)
            && !self.scanner().next_literal_contains_escapes()
            && self.scanner().next_symbol(self.ast_value_factory()) == name
    }

    #[inline]
    pub unsafe fn check_contextual_keyword(&self, name: Ptr<AstRawString>) -> bool {
        if self.peek_contextual_keyword(name) {
            self.consume(TokenValue::Identifier);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn expect_contextual_keyword(&self, name: Ptr<AstRawString>, fullname: Ptr<i8>, pos: i32)
    where
        Self: ReportUnexpectedToken + ReportMessageAt<i8, Ptr<i8>>,
    {
        self.expect(TokenValue::Identifier);
        if self.scanner().current_symbol(self.ast_value_factory()) != name {
            <Self as ReportUnexpectedToken>::report_unexpected_token(self, self.scanner().current_token());
        }
        if self.scanner().literal_contains_escapes() {
            let full: Ptr<i8> = if fullname.is_null() { name.raw_data().cast() } else { fullname };
            let start: i32 = if pos == -1 { self.position() } else { pos };
            <Self as ReportMessageAt<i8, Ptr<i8>>>::report_message_at(
                &self.impl_().cast::<Self>(),
                ScannerLocation::with_beg_pos(start, self.end_position()),
                MessageTemplate::InvalidEscapedMetaProperty,
                full,
            );
        }
    }

    #[inline]
    pub unsafe fn check_in_or_of(&self, visit_mode: Ptr<VisitMode>) -> bool {
        if self.check(TokenValue::In) {
            *visit_mode.m() = VisitMode::ENUMERATE;
            return true;
        } else if self.check(TokenValue::Of) {
            *visit_mode.m() = VisitMode::ITERATE;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn peek_in_or_of(&self) -> bool {
        matches!(self.peek(), TokenValue::In) || matches!(self.peek(), TokenValue::Of)
    }

    /// Checks if an octal literal or an invalid hex or unicode escape sequence
    /// appears in the current template literal token. In the presence of such,
    /// either returns false or reports an error, depending on should_throw.
    /// Otherwise returns true.
    #[inline]
    pub unsafe fn check_template_escapes(&self, should_throw: bool) -> bool
    where
        Self: expression_scope::ReportMessageAt,
    {
        // DCHECK(Token::is_template(scanner()->current_token()));
        if !self.scanner().has_invalid_template_escape() {
            return true;
        }
        // Handle error case(s)
        if should_throw {
            <Self as expression_scope::ReportMessageAt>::report_message_at(
                &self.impl_().cast::<Self>(),
                self.scanner().invalid_template_escape_location(),
                self.scanner().invalid_template_escape_message(),
            );
        }
        self.scanner().clear_invalid_template_escape_message();
        should_throw
    }

    #[inline]
    pub unsafe fn factory(&self) -> Ptr<U> { self.ast_node_factory.p() }

    #[inline]
    pub unsafe fn get_receiver_scope(&self) -> Ptr<DeclarationScope> { self.scope().get_receiver_scope() }

    #[inline]
    pub unsafe fn language_mode(&self) -> LanguageMode { self.scope().language_mode() }

    #[inline]
    pub unsafe fn is_generator(&self) -> bool { is_generator_function(self.function_state.kind()) }

    #[inline]
    pub unsafe fn is_async_function(&self) -> bool { is_async_function(self.function_state.kind()) }

    #[inline]
    pub unsafe fn is_async_generator(&self) -> bool { is_async_generator_function(self.function_state.kind()) }

    #[inline]
    pub unsafe fn is_await_allowed(&self) -> bool { self.is_async_function() || is_module(self.function_state.kind()) }

    #[inline]
    pub unsafe fn is_await_as_identifier_disallowed(&self) -> bool {
        self.flags().is_module() || self.is_await_as_identifier_disallowed_with_kind(self.function_state.kind())
    }

    #[inline]
    pub unsafe fn is_await_as_identifier_disallowed_with_kind(&self, kind: FunctionKind) -> bool {
        // 'await' is always disallowed as an identifier in module contexts. Callers
        // should short-circuit the module case instead of calling this.
        //
        // There is one special case: direct eval inside a module. In that case,
        // even though the eval script itself is parsed as a Script (not a Module,
        // i.e. flags().is_module() is false), thus allowing await as an identifier
        // by default, the immediate outer scope is a module scope.
        // DCHECK(!is_module(kind) || (flags().is_eval() &&
        //     function_state->scope()->is_outer_scope_up_to_closure_scope_of(original_scope) &&
        //     is_module(function_state->kind())));
        is_async_function(kind)
            || (is_class_static_initializer_function(kind)
                && matches!(self.get_declaration_scope().scope_type(), ScopeType::BLOCK_SCOPE))
    }

    #[inline]
    pub unsafe fn is_using_allowed(&self) -> bool {
        // UsingDeclaration and AwaitUsingDeclaration are Syntax Errors if the goal
        // symbol is Script. UsingDeclaration and AwaitUsingDeclaration are Syntax
        // Errors if they are not contained, either directly or indirectly, within a
        // Block, ForStatement, ForInOfStatement, FunctionBody, GeneratorBody,
        // AsyncGeneratorBody, AsyncFunctionBody, ClassStaticBlockBody, or
        // ClassBody. They are disallowed in 'bare' switch cases.
        // Unless the current scope's ScopeType is ScriptScope, the
        // current position is directly or indirectly within one of the productions
        // listed above since they open a new scope.
        ((!matches!(self.scope().scope_type(), ScopeType::SCRIPT_SCOPE)
            && !matches!(self.scope().scope_type(), ScopeType::EVAL_SCOPE))
            || matches!(self.scope().scope_type(), ScopeType::REPL_MODE_SCOPE))
            && !self.scope().is_nonlinear()
    }

    #[inline]
    pub unsafe fn is_next_using_keyword(&self, is_await_using: bool) -> bool {
        // using and await using declarations in for-of statements must be followed
        // by a non-pattern ForBinding.
        //
        // `of`: for ( [lookahead ≠ using of] ForDeclaration[?Yield, ?Await, +Using]
        //       of AssignmentExpression[+In, ?Yield, ?Await] )
        let token_after_using: TokenValue = if is_await_using { self.peek_ahead_ahead() } else { self.peek_ahead() };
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
                    let token_after_of = self.peek_ahead_ahead();
                    matches!(token_after_of, TokenValue::Assign)
                }
            }
            TokenValue::FutureStrictReservedWord | TokenValue::EscapedStrictReservedWord => {
                is_sloppy(self.language_mode())
            }
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn if_starts_with_using_or_await_using_keyword(&self) -> bool {
        // ForDeclaration[Yield, Await, Using] : ...
        //    [+Using] using [no LineTerminator here] ForBinding[?Yield, ?Await,
        //    ~Pattern]
        //    [+Using, +Await] await [no LineTerminator here] using [no
        //    LineTerminator here] ForBinding[?Yield, +Await, ~Pattern]
        (matches!(self.peek(), TokenValue::Using)
            && !self.scanner().has_line_terminator_after_next()
            && self.is_next_using_keyword(/* is_await_using */ false))
            || (self.is_await_allowed()
                && matches!(self.peek(), TokenValue::Await)
                && !self.scanner().has_line_terminator_after_next()
                && matches!(self.peek_ahead(), TokenValue::Using)
                && !self.scanner().has_line_terminator_after_next_next()
                && self.is_next_using_keyword(/* is_await_using */ true))
    }

    #[inline]
    pub unsafe fn pending_error_handler(&self) -> Ptr<PendingCompilationErrorHandler> { self.pending_error_handler }

    #[inline]
    pub unsafe fn pending_error_handler_mut(&self) -> Ptr<PendingCompilationErrorHandler> { self.pending_error_handler }

    #[inline(never)]
    pub unsafe fn report_message(&self, message: MessageTemplate)
    where
        Self: expression_scope::ReportMessageAt,
    {
        <Self as expression_scope::ReportMessageAt>::report_message_at(self, *self.scanner().location(), message);
    }

    #[inline(never)]
    pub unsafe fn report_message_ast_raw_string(
        &self,
        message: MessageTemplate,
        args: Ptr<AstRawString>,
        args_2: Ptr<AstRawString>,
        args_3: Ptr<i8>,
    ) where
        Self: ReportMessageAtAstRawString,
    {
        <Self as ReportMessageAtAstRawString>::report_message_at(
            self,
            *self.scanner().location(),
            message,
            args,
            args_2,
            args_3,
        );
    }

    #[inline(never)]
    pub unsafe fn report_message_message_template(&self, message: MessageTemplate, args: Ptr<AstRawString>)
    where
        Self: ReportMessageAt<AstRawString, Ptr<AstRawString>>,
    {
        <Self as ReportMessageAt<AstRawString, Ptr<AstRawString>>>::report_message_at(
            self,
            *self.scanner().location(),
            message,
            args,
        );
    }

    /// Needs to be called if the reference needs to be available from the current
    /// point. It causes the receiver to be context allocated if necessary.
    /// Returns the receiver variable that we're referencing.
    #[inline(always)]
    pub unsafe fn use_this(&self) {
        let scope = self.scope();
        let closure_scope = scope.get_closure_scope_mut();
        if closure_scope.from_scope_info() {
            return;
        }
        let receiver_scope = closure_scope.get_receiver_scope();
        let var = receiver_scope.receiver();
        var.set_is_used();
        // It's possible that we're parsing the head of an arrow function, in
        // which case the arrow function's DeclarationScope hasn't been created yet.
        // Mark through the ExpressionScope for now.
        self.expression_scope().record_this_use();
        if closure_scope != receiver_scope {
            closure_scope.set_has_this_reference(true);
            closure_scope.record_outer_this_usage();
        }
    }

    #[inline]
    pub unsafe fn get_next_symbol_for_regexp_literal(&self) -> Ptr<AstRawString> {
        self.scanner().next_symbol(self.ast_value_factory())
    }

    #[inline]
    pub unsafe fn is_accessor(kind: ParsePropertyKind) -> bool {
        is_in_range_parse_property_kind(kind, ParsePropertyKind::AccessorGetter, ParsePropertyKind::AccessorSetter)
    }

    #[inline(always)]
    pub unsafe fn parse_member_expression_continuation<Y: Copy>(&self, expression: Y) -> Y
    where
        Self: DoParseMemberExpressionContinuation<Y>,
    {
        if !Token::is_member(self.peek()) {
            return expression;
        }
        <Self as DoParseMemberExpressionContinuation<Y>>::do_parse_member_expression_continuation(self, expression)
    }

    #[inline(always)]
    pub unsafe fn is_let(&self, identifier: Ptr<AstRawString>) -> bool {
        identifier == self.ast_value_factory().let_string()
    }

    #[inline]
    pub unsafe fn function_kind_for_impl(
        &self,
        sub_function_kind: SubFunctionKind,
        flags: ParseFunctionFlags,
    ) -> FunctionKind
    where
        Impl: FunctionKinds,
    {
        *<Impl as FunctionKinds>::value().p()[0].p().offset(sub_function_kind as isize)[0]
            .p()
            .offset((bitand_4(flags, ParseFunctionFlag::IsGenerator).to_mask_type() != 0) as isize)
            .cast::<FunctionKind>()
            .offset((bitand_4(flags, ParseFunctionFlag::IsAsync).to_mask_type() != 0) as isize)
    }

    #[inline]
    pub unsafe fn function_kind_for(&self, flags: ParseFunctionFlags) -> FunctionKind
    where
        Impl: FunctionKinds,
    {
        self.function_kind_for_impl(SubFunctionKind::Function, flags)
    }

    #[inline]
    pub unsafe fn method_kind_for(&self, is_static: bool, flags: ParseFunctionFlags) -> FunctionKind
    where
        Impl: FunctionKinds,
    {
        self.function_kind_for_impl(
            if is_static { SubFunctionKind::StaticMethod } else { SubFunctionKind::NonStaticMethod },
            flags,
        )
    }

    #[inline]
    pub unsafe fn scope(&self) -> Ptr<Scope> { self.scope }

    /// Stack of expression expression_scopes.
    /// The top of the stack is always pointed to by expression_scope().
    #[inline(always)]
    // DCHECK_NOT_NULL(expression_scope);
    pub unsafe fn expression_scope(&self) -> Ptr<ExpressionScope<V, Impl>> { self.expression_scope }

    #[inline]
    pub unsafe fn maybe_parsing_arrowhead(&self) -> bool {
        !self.expression_scope.is_null() && self.expression_scope.has_possible_arrow_parameter_in_scope_chain()
    }

    #[inline]
    pub unsafe fn pointer_buffer(&self) -> Ptr<vector<Ptr<rt::c_void>, allocator<Ptr<rt::c_void>>>> {
        self.pointer_buffer.p()
    }

    #[inline]
    pub unsafe fn variable_buffer(&self) -> Ptr<VectorVariableProxy> { self.variable_buffer.p() }

    /// Parser base's private field members.
    #[inline]
    pub unsafe fn set_has_module_in_scope_chain(&self) { self.set_has_module_in_scope_chain_bits(true); }

    #[inline(always)]
    pub unsafe fn is_extraordinary_private_name_access_allowed(&self) -> bool {
        if !matches!(self.flags().parsing_while_debugging(), ParsingWhileDebugging::Yes) && !self.flags().is_repl_mode()
        {
            return false;
        }
        let mut current_scope = self.scope();
        while !current_scope.is_null() {
            match current_scope.scope_type() {
                ScopeType::CLASS_SCOPE
                | ScopeType::CATCH_SCOPE
                | ScopeType::BLOCK_SCOPE
                | ScopeType::WITH_SCOPE
                | ScopeType::SHADOW_REALM_SCOPE => return false,
                // Top-level scopes.
                ScopeType::REPL_MODE_SCOPE | ScopeType::SCRIPT_SCOPE | ScopeType::MODULE_SCOPE => return true,
                // Top-level wrapper function scopes.
                ScopeType::FUNCTION_SCOPE => return self.info_id == FUNCTION_LITERAL_ID_TOP_LEVEL,
                // Used by debug-evaluate. If the outer scope is top-level,
                // extraordinary private name access is allowed.
                ScopeType::EVAL_SCOPE => {
                    current_scope = current_scope.outer_scope();
                    // DCHECK_NOT_NULL(current_scope);
                }
            }
        }
        unreachable!()
    }

    pub unsafe fn validate_regexp_flags(&self, flags: Flags<i32, i32, i32>) -> bool { RegExp::verify_flags(flags) }

    pub unsafe fn validate_regexp_literal(
        &self,
        pattern: Ptr<AstRawString>,
        flags: Flags<i32, i32, i32>,
        regexp_error: Ptr<Error>,
    ) -> bool {
        if self.flags().is_lazy_compile() {
            // Lazy compilation implies this has already been validated.
            return true;
        }
        let no_gc = DisallowGarbageCollection::new();
        let _zone_scope = rt::scoped(ZoneScope::new(self.zone())); // Free regexp parser memory after use.
        let d = pattern.raw_data();
        if pattern.is_one_byte() {
            RegExp::verify_syntax(self.zone(), self.stack_limit(), d, pattern.length(), flags, regexp_error, no_gc.p())
        } else {
            RegExp::verify_syntax::<u16>(
                self.zone(),
                self.stack_limit(),
                d.cast(),
                pattern.length(),
                flags,
                regexp_error,
                no_gc.p(),
            )
        }
    }

    /// Use when parsing an expression that is known to not be a pattern or part of
    /// a pattern.
    #[inline(always)]
    pub unsafe fn parse_expression<Y: Copy>(&self) -> Y
    where
        ExpressionParsingScope<V, Impl>: rt::Destroy + ValidateExpression,
        ExpressionScope<V, Impl>: Construct<Impl>,
        Self: ParseExpressionCoverGrammar<Y>,
    {
        rt::object!(ExpressionParsingScope<V, Impl>, expression_scope = ExpressionParsingScope::<V, Impl>::construct::<T, U, W, X>(self.impl_(), ExpressionScopeScopeType::Expression));
        let _scope = rt::scoped(AcceptINScope::new(self.p(), true));
        let result = <Self as ParseExpressionCoverGrammar<Y>>::parse_expression_cover_grammar(self);
        <ExpressionParsingScope<V, Impl> as ValidateExpression>::validate_expression(&expression_scope);
        result
    }

    #[inline(always)]
    pub unsafe fn parse_conditional_chain_assignment_expression<Y: Copy>(&self, else_found: Ptr<bool>) -> Y
    where
        ExpressionParsingScope<V, Impl>: rt::Destroy + ValidateExpression,
        ExpressionScope<V, Impl>: Construct<Impl>,
        Self: ParseConditionalChainAssignmentExpressionCoverGrammar<Y>,
    {
        rt::object!(ExpressionParsingScope<V, Impl>, expression_scope = ExpressionParsingScope::<V, Impl>::construct::<T, U, W, X>(self.impl_(), ExpressionScopeScopeType::Expression));
        let result = <Self as ParseConditionalChainAssignmentExpressionCoverGrammar<Y>>::parse_conditional_chain_assignment_expression_cover_grammar(self, else_found);
        <ExpressionParsingScope<V, Impl> as ValidateExpression>::validate_expression(&expression_scope);
        result
    }

    #[inline(always)]
    pub unsafe fn parse_assignment_expression<Y: Copy>(&self) -> Y
    where
        ExpressionParsingScope<V, Impl>: rt::Destroy + ValidateExpression,
        ExpressionScope<V, Impl>: Construct<Impl>,
        Self: ParseAssignmentExpressionCoverGrammar<Y>,
    {
        rt::object!(ExpressionParsingScope<V, Impl>, expression_scope = ExpressionParsingScope::<V, Impl>::construct::<T, U, W, X>(self.impl_(), ExpressionScopeScopeType::Expression));
        let result =
            <Self as ParseAssignmentExpressionCoverGrammar<Y>>::parse_assignment_expression_cover_grammar(self);
        <ExpressionParsingScope<V, Impl> as ValidateExpression>::validate_expression(&expression_scope);
        result
    }

    pub unsafe fn parse_class_static_block<Y: Copy, Z: Copy, T2: Copy, T2_2: Copy, T2_3: Copy>(
        &self,
        class_info: Ptr<ClassInfo<Impl, Y, Z, T2, T2_2>>,
    ) -> T2_3
    where
        FunctionParsingScope<Impl, V>: rt::Destroy + New<Impl>,
        Self: ParseBlock<T2_3> + CheckConflictingVarDeclarations,
    {
        self.consume(TokenValue::Static);
        let initializer_scope =
            class_info.ensure_static_elements_scope(self.p(), self.position(), self.peek_next_info_id());
        rt::object!(
            initializer_state = ParserBaseFunctionState::<Impl, X>::construct(
                self.function_state.p(),
                self.scope.p(),
                initializer_scope
            )
        );
        let _body_parsing_scope = rt::scoped(<FunctionParsingScope<Impl, V> as New<Impl>>::new(self.impl_()));
        let _accept_in = rt::scoped(AcceptINScope::new(self.p(), true));
        // Each static block has its own var and lexical scope, so make a new var
        // block scope instead of using the synthetic members initializer function
        // scope.
        let static_block_var_scope = self.new_varblock_scope();
        let static_block = <Self as ParseBlock<T2_3>>::parse_block(self, Ptr::null(), static_block_var_scope.cast());
        <Self as CheckConflictingVarDeclarations>::check_conflicting_var_declarations(self, static_block_var_scope);
        initializer_scope.set_end_position(self.end_position());
        static_block
    }

    /// Precedence = 3
    #[inline(always)]
    pub unsafe fn parse_conditional_expression<Y: Copy>(&self) -> Y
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
        let pos = self.peek_position();
        let expression = self.parse_logical_expression::<Y>();
        if matches!(self.peek(), TokenValue::Conditional) {
            <Self as ParseConditionalChainExpression<Y>>::parse_conditional_chain_expression(self, expression, pos)
        } else {
            expression
        }
    }

    pub unsafe fn parse_logical_expression<Y: Copy>(&self) -> Y
    where
        Self: ParseBinaryExpression<Y> + ParseBinaryContinuation<Y> + ParseCoalesceExpression<Y>,
    {
        // LogicalExpression ::
        //   LogicalORExpression
        //   CoalesceExpression

        // Both LogicalORExpression and CoalesceExpression start with BitwiseOR.
        // Parse for binary expressions >= 6 (BitwiseOR);
        let mut expression = <Self as ParseBinaryExpression<Y>>::parse_binary_expression(self, 6);
        if matches!(self.peek(), TokenValue::And) || matches!(self.peek(), TokenValue::Or) {
            // LogicalORExpression, pickup parsing where we left off.
            let prec1 = Token::precedence(self.peek(), self.accept_in);
            expression = <Self as ParseBinaryContinuation<Y>>::parse_binary_continuation(self, expression, 4, prec1);
        } else if matches!(self.peek(), TokenValue::Nullish) {
            expression = <Self as ParseCoalesceExpression<Y>>::parse_coalesce_expression(self, expression);
        }
        expression
    }

    #[inline(always)]
    pub unsafe fn parse_unary_expression<Y: Copy>(&self) -> Y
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

        let op = self.peek();
        if Token::is_unary_or_count_op(op) {
            return <Self as ParseUnaryOrPrefixExpression<Y>>::parse_unary_or_prefix_expression(self);
        }
        if self.is_await_allowed() && matches!(op, TokenValue::Await) {
            return <Self as ParseAwaitExpression<Y>>::parse_await_expression(self);
        }
        self.parse_postfix_expression::<Y>()
    }

    #[inline(always)]
    pub unsafe fn parse_postfix_expression<Y: Copy>(&self) -> Y
    where
        Self: ParsePrimaryExpression<Y>
            + ParseLeftHandSideContinuation<Y>
            + ParsePostfixContinuation<Y>
            + DoParseMemberExpressionContinuation<Y>,
    {
        // PostfixExpression ::
        //   LeftHandSideExpression ('++' | '--')?

        let lhs_beg_pos = self.peek_position();
        let expression = self.parse_left_hand_side_expression::<Y>();
        if !Token::is_count_op(self.peek()) || self.scanner().has_line_terminator_before_next() {
            return expression;
        }
        <Self as ParsePostfixContinuation<Y>>::parse_postfix_continuation(self, expression, lhs_beg_pos)
    }

    #[inline(always)]
    pub unsafe fn parse_left_hand_side_expression<Y: Copy>(&self) -> Y
    where
        Self: ParsePrimaryExpression<Y> + ParseLeftHandSideContinuation<Y> + DoParseMemberExpressionContinuation<Y>,
    {
        // LeftHandSideExpression ::
        //   (NewExpression | MemberExpression) ...

        let result = self.parse_member_expression::<Y>();
        if !Token::is_property_or_call(self.peek()) {
            return result;
        }
        <Self as ParseLeftHandSideContinuation<Y>>::parse_left_hand_side_continuation(self, result)
    }

    #[inline(always)]
    pub unsafe fn parse_member_expression<Y: Copy>(&self) -> Y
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
        let result = <Self as ParsePrimaryExpression<Y>>::parse_primary_expression(self);
        self.parse_member_expression_continuation::<Y>(result)
    }

    pub unsafe fn parse_hoistable_declaration<Y: Copy>(
        &self,
        names: Ptr<ZoneList<Ptr<AstRawString>>>,
        default_export: bool,
    ) -> Y
    where
        Self: ParseHoistableDeclaration<Y>,
    {
        self.consume(TokenValue::Function);
        let pos = self.position();
        let flags = ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsNormal);
        if self.check(TokenValue::Mul) {
            flags.bitor_assign(ParseFunctionFlag::IsGenerator);
        }
        <Self as ParseHoistableDeclaration<Y>>::parse_hoistable_declaration(self, pos, flags, names, default_export)
    }

    pub unsafe fn parse_async_function_declaration<Y: Copy>(
        &self,
        names: Ptr<ZoneList<Ptr<AstRawString>>>,
        default_export: bool,
    ) -> Y
    where
        Self: ParseHoistableDeclaration<Y>,
    {
        // AsyncFunctionDeclaration ::
        //   async [no LineTerminator here] function BindingIdentifier[Await]
        //       ( FormalParameters[Await] ) { AsyncFunctionBody }
        // DCHECK_EQ(scanner()->current_token(), Token::Async);
        let pos = self.position();
        // DCHECK(!scanner()->has_line_terminator_before_next());
        self.consume(TokenValue::Function);
        let flags = ParseFunctionFlags::from_flag_parse_function_flag(ParseFunctionFlag::IsAsync);
        <Self as ParseHoistableDeclaration<Y>>::parse_hoistable_declaration(self, pos, flags, names, default_export)
    }

    pub unsafe fn is_next_let_keyword(&self) -> bool {
        // DCHECK_EQ(Token::Let, peek());
        let next_next = self.peek_ahead();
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
                is_sloppy(self.language_mode())
            }
            _ => false,
        }
    }

    pub unsafe fn parse_statement_list_item<Y: Copy>(&self) -> Y
    where
        Self: ParseHoistableDeclaration<Y> + ParseClassDeclaration<Y> + ParseVariableStatement<Y> + ParseStatement<Y>,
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

        match self.peek() {
            TokenValue::Function => return self.parse_hoistable_declaration::<Y>(Ptr::null(), false),
            TokenValue::Class => {
                self.consume(TokenValue::Class);
                return <Self as ParseClassDeclaration<Y>>::parse_class_declaration(self, Ptr::null(), false);
            }
            TokenValue::Var | TokenValue::Const => {
                return <Self as ParseVariableStatement<Y>>::parse_variable_statement(
                    self,
                    VariableDeclarationContext::StatementListItem,
                    Ptr::null(),
                );
            }
            TokenValue::Let => {
                if self.is_next_let_keyword() {
                    return <Self as ParseVariableStatement<Y>>::parse_variable_statement(
                        self,
                        VariableDeclarationContext::StatementListItem,
                        Ptr::null(),
                    );
                }
            }
            TokenValue::Using => 'switch: {
                if !self.is_using_allowed() {
                    break 'switch;
                }
                if !self.scanner().has_line_terminator_after_next() && Token::is_any_identifier(self.peek_ahead()) {
                    return <Self as ParseVariableStatement<Y>>::parse_variable_statement(
                        self,
                        VariableDeclarationContext::StatementListItem,
                        Ptr::null(),
                    );
                }
            }
            TokenValue::Await => 'switch: {
                if !self.is_await_allowed() {
                    break 'switch;
                }
                if !self.is_using_allowed() {
                    break 'switch;
                }
                if !self.scanner().has_line_terminator_after_next()
                    && matches!(self.peek_ahead(), TokenValue::Using)
                    && !self.scanner().has_line_terminator_after_next_next()
                    && Token::is_any_identifier(self.peek_ahead_ahead())
                {
                    return <Self as ParseVariableStatement<Y>>::parse_variable_statement(
                        self,
                        VariableDeclarationContext::StatementListItem,
                        Ptr::null(),
                    );
                }
            }
            TokenValue::Async => {
                if matches!(self.peek_ahead(), TokenValue::Function) && !self.scanner().has_line_terminator_after_next()
                {
                    self.consume(TokenValue::Async);
                    return self.parse_async_function_declaration::<Y>(Ptr::null(), false);
                }
            }
            _ => {}
        }
        <Self as ParseStatement<Y>>::parse_statement(
            self,
            Ptr::null(),
            Ptr::null(),
            AllowLabelledFunctionStatement::AllowLabelledFunctionStatement,
        )
    }

    pub unsafe fn parse_block<Y: Copy>(&self, labels: Ptr<ZoneList<Ptr<AstRawString>>>) -> Y
    where
        Self: ParseBlock<Y>,
    {
        <Self as ParseBlock<Y>>::parse_block(self, labels, self.new_scope(ScopeType::BLOCK_SCOPE))
    }
}

impl ParserBaseParser {
    #[inline(never)]
    pub unsafe fn report_message_at_i8<const N: usize>(
        &self,
        source_location: ScannerLocation,
        message: MessageTemplate,
        args: Ptr<[i8; N]>,
    ) {
        self.impl_().pending_error_handler_mut().report_message_at(
            source_location.beg_pos,
            source_location.end_pos,
            message,
            args.cast(),
        );
        self.scanner().set_parser_error();
    }

    #[inline(never)]
    pub unsafe fn report_message_at<T: Copy>(
        &self,
        source_location: ScannerLocation,
        message: MessageTemplate,
        args: Ptr<T>,
    ) where
        PendingCompilationErrorHandler: ReportMessageAtWithStartPosition<T>,
    {
        <PendingCompilationErrorHandler as ReportMessageAtWithStartPosition<T>>::report_message_at(
            &self.impl_().pending_error_handler_mut(),
            source_location.beg_pos,
            source_location.end_pos,
            message,
            args,
        );
        self.scanner().set_parser_error();
    }
}

impl ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> {
    #[inline(never)]
    pub unsafe fn report_message_at_i8<const N: usize>(
        &self,
        source_location: ScannerLocation,
        message: MessageTemplate,
        args: Ptr<[i8; N]>,
    ) {
        self.impl_().pending_error_handler().report_message_at(
            source_location.beg_pos,
            source_location.end_pos,
            message,
            args.cast(),
        );
        self.scanner().set_parser_error();
    }

    #[inline(never)]
    pub unsafe fn report_message_at<T: Copy>(
        &self,
        source_location: ScannerLocation,
        message: MessageTemplate,
        args: Ptr<T>,
    ) where
        PendingCompilationErrorHandler: ReportMessageAtWithStartPosition<T>,
    {
        <PendingCompilationErrorHandler as ReportMessageAtWithStartPosition<T>>::report_message_at(
            &self.impl_().pending_error_handler(),
            source_location.beg_pos,
            source_location.end_pos,
            message,
            args,
        );
        self.scanner().set_parser_error();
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

impl<Impl: Copy> NewWithObject<Ptr<Ptr<Scope>>, Ptr<Scope>> for ParserBaseBlockState<Impl> {
    #[inline(always)]
    unsafe fn new(scope_stack: Ptr<Ptr<Scope>>, scope: Ptr<Scope>) -> Self {
        ParserBaseBlockState::<Impl>::new(scope_stack, scope)
    }
}

pub type ClassInfoParser = ClassInfo<
    Parser,
    Ptr<Expression>,
    Ptr<ZoneList<Ptr<ClassLiteralProperty>>>,
    Ptr<ZoneList<Ptr<ClassLiteralStaticElement>>>,
    Ptr<FunctionLiteral>,
>;

rt::forward!(ParserBaseParser as NewRawVariable: new_raw_variable(&self, name: Ptr<AstRawString>, pos: i32) -> Ptr<VariableProxy> = Self::new_raw_variable);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as NewRawVariable: new_raw_variable(&self, name: Ptr<AstRawString>, pos: i32) -> Ptr<VariableProxy> = Self::new_raw_variable);

pub trait ReportUnexpectedToken: Sized {
    unsafe fn report_unexpected_token(&self, token: TokenValue);
}

pub trait ReportMessageAt<T, Ts0>: Sized {
    unsafe fn report_message_at(&self, source_location: ScannerLocation, message: MessageTemplate, args: Ts0);
}

pub trait ReportMessageAtAstRawString: Sized {
    unsafe fn report_message_at(
        &self,
        source_location: ScannerLocation,
        message: MessageTemplate,
        args: Ptr<AstRawString>,
        args_2: Ptr<AstRawString>,
        args_3: Ptr<i8>,
    );
}

pub trait ReportMessageAtWithStartPosition<T>: Sized {
    unsafe fn report_message_at(&self, start_position: i32, end_position: i32, message: MessageTemplate, arg: Ptr<T>);
}

rt::forward!(ParserBaseParser as expression_scope::ReportMessageAt: report_message_at(&self, source_location: ScannerLocation, message: MessageTemplate) = Self::report_message_at_parser);

impl<T: Copy> ReportMessageAt<T, Ptr<T>> for ParserBaseParser
where
    PendingCompilationErrorHandler: ReportMessageAtWithStartPosition<T>,
{
    #[inline(always)]
    unsafe fn report_message_at(&self, source_location: ScannerLocation, message: MessageTemplate, args: Ptr<T>) {
        ParserBaseParser::report_message_at::<T>(self, source_location, message, args)
    }
}

rt::forward!(ParserBaseParser as ReportMessageAtAstRawString: report_message_at(&self, source_location: ScannerLocation, message: MessageTemplate, args: Ptr<AstRawString>, args_2: Ptr<AstRawString>, args_3: Ptr<i8>) = Self::report_message_at_ast_raw_string);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as expression_scope::ReportMessageAt: report_message_at(&self, source_location: ScannerLocation, message: MessageTemplate) = Self::report_message_at_pre_parser);

impl<T: Copy> ReportMessageAt<T, Ptr<T>> for ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory>
where
    PendingCompilationErrorHandler: ReportMessageAtWithStartPosition<T>,
{
    #[inline(always)]
    unsafe fn report_message_at(&self, source_location: ScannerLocation, message: MessageTemplate, args: Ptr<T>) {
        <ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory>>::report_message_at::<T>(
            self,
            source_location,
            message,
            args,
        )
    }
}

rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as ReportMessageAtAstRawString: report_message_at(&self, source_location: ScannerLocation, message: MessageTemplate, args: Ptr<AstRawString>, args_2: Ptr<AstRawString>, args_3: Ptr<i8>) = Self::report_message_at_ast_raw_string);

pub trait DoParseMemberExpressionContinuation<T>: Sized {
    unsafe fn do_parse_member_expression_continuation(&self, expression: T) -> T;
}

rt::forward!(ParserBaseParser as CheckConflictingVarDeclarations: check_conflicting_var_declarations(&self, scope: Ptr<DeclarationScope>) = Self::check_conflicting_var_declarations);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as CheckConflictingVarDeclarations: check_conflicting_var_declarations(&self, scope: Ptr<DeclarationScope>) = Self::check_conflicting_var_declarations);

pub trait FunctionKinds: Sized {
    unsafe fn value() -> &'static rt::Const<[[[FunctionKind; 2]; 2]; 3]>;
}

rt::forward!(PreParser as FunctionKinds: value() -> &'static rt::Const<[[[FunctionKind; 2]; 2]; 3]> = &FUNCTION_KINDS);
rt::forward!(Parser as FunctionKinds: value() -> &'static rt::Const<[[[FunctionKind; 2]; 2]; 3]> = &FUNCTION_KINDS);

pub type AcceptINScopeParser = AcceptINScope<
    Parser,
    FuncNameInferrer,
    AstNodeFactory,
    ParserTypesParser,
    ParserFormalParameters,
    Ptr<BreakableStatement>,
>;

rt::forward!(FunctionParsingScope<Parser> as New<Parser>: new(parser: Ptr<Parser>) -> Self = Self::new);
rt::forward!(FunctionParsingScope<PreParser, ParserTypesPreParser> as New<PreParser>: new(parser: Ptr<PreParser>) -> Self = Self::new);
rt::forward!(ParserBaseParser as ReportUnexpectedToken: report_unexpected_token(&self, token: TokenValue) = Self::report_unexpected_token);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as ReportUnexpectedToken: report_unexpected_token(&self, token: TokenValue) = Self::report_unexpected_token);
rt::forward!(ParserBaseParser as ParsePrimaryExpression<Ptr<Expression>>: parse_primary_expression(&self) -> Ptr<Expression> = Self::parse_primary_expression);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as ParsePrimaryExpression<PreParserExpression>: parse_primary_expression(&self) -> PreParserExpression = Self::parse_primary_expression);

pub trait ParseExpressionCoverGrammar<T>: Sized {
    unsafe fn parse_expression_cover_grammar(&self) -> T;
}

pub trait ParseConditionalChainAssignmentExpressionCoverGrammar<T>: Sized {
    unsafe fn parse_conditional_chain_assignment_expression_cover_grammar(&self, else_found: Ptr<bool>) -> T;
}

pub trait ParseAssignmentExpressionCoverGrammar<T>: Sized {
    unsafe fn parse_assignment_expression_cover_grammar(&self) -> T;
}

rt::forward!(ParserBaseParser as ParseExpressionCoverGrammar<Ptr<Expression>>: parse_expression_cover_grammar(&self) -> Ptr<Expression> = Self::parse_expression_cover_grammar);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as ParseExpressionCoverGrammar<PreParserExpression>: parse_expression_cover_grammar(&self) -> PreParserExpression = Self::parse_expression_cover_grammar);

pub trait CheckConflictingVarDeclarations: Sized {
    unsafe fn check_conflicting_var_declarations(&self, scope: Ptr<DeclarationScope>);
}

pub trait New<Impl>: Sized {
    unsafe fn new(parser: Ptr<Impl>) -> Self;
}

pub trait ParseBlock<T>: Sized {
    unsafe fn parse_block(&self, labels: Ptr<ZoneList<Ptr<AstRawString>>>, block_scope: Ptr<Scope>) -> T;
}

rt::forward!(ParserBaseParser as ParseConditionalChainAssignmentExpressionCoverGrammar<Ptr<Expression>>: parse_conditional_chain_assignment_expression_cover_grammar(&self, else_found: Ptr<bool>) -> Ptr<Expression> = Self::parse_conditional_chain_assignment_expression_cover_grammar);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as ParseConditionalChainAssignmentExpressionCoverGrammar<PreParserExpression>: parse_conditional_chain_assignment_expression_cover_grammar(&self, else_found: Ptr<bool>) -> PreParserExpression = Self::parse_conditional_chain_assignment_expression_cover_grammar);
rt::forward!(ParserBaseParser as ParseAssignmentExpressionCoverGrammar<Ptr<Expression>>: parse_assignment_expression_cover_grammar(&self) -> Ptr<Expression> = Self::parse_assignment_expression_cover_grammar);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as ParseAssignmentExpressionCoverGrammar<PreParserExpression>: parse_assignment_expression_cover_grammar(&self) -> PreParserExpression = Self::parse_assignment_expression_cover_grammar);

pub trait ParseConditionalChainExpression<T>: Sized {
    unsafe fn parse_conditional_chain_expression(&self, condition: T, condition_pos: i32) -> T;
}

pub trait ParseCoalesceExpression<T>: Sized {
    unsafe fn parse_coalesce_expression(&self, expression: T) -> T;
}

pub trait ParseBinaryContinuation<T>: Sized {
    unsafe fn parse_binary_continuation(&self, x: T, prec: i32, prec1: i32) -> T;
}

pub trait ParseBinaryExpression<T>: Sized {
    unsafe fn parse_binary_expression(&self, prec: i32) -> T;
}

rt::forward!(ParserBaseParser as ParseCoalesceExpression<Ptr<Expression>>: parse_coalesce_expression(&self, expression: Ptr<Expression>) -> Ptr<Expression> = Self::parse_coalesce_expression);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as ParseCoalesceExpression<PreParserExpression>: parse_coalesce_expression(&self, expression: PreParserExpression) -> PreParserExpression = Self::parse_coalesce_expression);
rt::forward!(ParserBaseParser as ParseConditionalChainExpression<Ptr<Expression>>: parse_conditional_chain_expression(&self, condition: Ptr<Expression>, condition_pos: i32) -> Ptr<Expression> = Self::parse_conditional_chain_expression);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as ParseConditionalChainExpression<PreParserExpression>: parse_conditional_chain_expression(&self, condition: PreParserExpression, condition_pos: i32) -> PreParserExpression = Self::parse_conditional_chain_expression);
rt::forward!(ParserBaseParser as ParseBinaryContinuation<Ptr<Expression>>: parse_binary_continuation(&self, x: Ptr<Expression>, prec: i32, prec1: i32) -> Ptr<Expression> = Self::parse_binary_continuation);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as ParseBinaryContinuation<PreParserExpression>: parse_binary_continuation(&self, x: PreParserExpression, prec: i32, prec1: i32) -> PreParserExpression = Self::parse_binary_continuation);
rt::forward!(ParserBaseParser as ParseBinaryExpression<Ptr<Expression>>: parse_binary_expression(&self, prec: i32) -> Ptr<Expression> = Self::parse_binary_expression);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as ParseBinaryExpression<PreParserExpression>: parse_binary_expression(&self, prec: i32) -> PreParserExpression = Self::parse_binary_expression);
rt::forward!(ParserBaseParser as ParseUnaryOrPrefixExpression<Ptr<Expression>>: parse_unary_or_prefix_expression(&self) -> Ptr<Expression> = Self::parse_unary_or_prefix_expression);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as ParseUnaryOrPrefixExpression<PreParserExpression>: parse_unary_or_prefix_expression(&self) -> PreParserExpression = Self::parse_unary_or_prefix_expression);
rt::forward!(ParserBaseParser as ParseAwaitExpression<Ptr<Expression>>: parse_await_expression(&self) -> Ptr<Expression> = Self::parse_await_expression);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as ParseAwaitExpression<PreParserExpression>: parse_await_expression(&self) -> PreParserExpression = Self::parse_await_expression);

pub trait ParseUnaryOrPrefixExpression<T>: Sized {
    unsafe fn parse_unary_or_prefix_expression(&self) -> T;
}

pub trait ParseAwaitExpression<T>: Sized {
    unsafe fn parse_await_expression(&self) -> T;
}

pub trait ParsePostfixContinuation<T>: Sized {
    unsafe fn parse_postfix_continuation(&self, expression: T, lhs_beg_pos: i32) -> T;
}

rt::forward!(ParserBaseParser as ParsePostfixContinuation<Ptr<Expression>>: parse_postfix_continuation(&self, expression: Ptr<Expression>, lhs_beg_pos: i32) -> Ptr<Expression> = Self::parse_postfix_continuation);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as ParsePostfixContinuation<PreParserExpression>: parse_postfix_continuation(&self, expression: PreParserExpression, lhs_beg_pos: i32) -> PreParserExpression = Self::parse_postfix_continuation);

pub trait ParseLeftHandSideContinuation<T>: Sized {
    unsafe fn parse_left_hand_side_continuation(&self, result: T) -> T;
}

rt::forward!(ParserBaseParser as ParseLeftHandSideContinuation<Ptr<Expression>>: parse_left_hand_side_continuation(&self, result: Ptr<Expression>) -> Ptr<Expression> = Self::parse_left_hand_side_continuation);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as ParseLeftHandSideContinuation<PreParserExpression>: parse_left_hand_side_continuation(&self, result: PreParserExpression) -> PreParserExpression = Self::parse_left_hand_side_continuation);

pub trait ParsePrimaryExpression<T>: Sized {
    unsafe fn parse_primary_expression(&self) -> T;
}

rt::forward!(ParserBaseParser as DoParseMemberExpressionContinuation<Ptr<Expression>>: do_parse_member_expression_continuation(&self, expression: Ptr<Expression>) -> Ptr<Expression> = Self::do_parse_member_expression_continuation);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as DoParseMemberExpressionContinuation<PreParserExpression>: do_parse_member_expression_continuation(&self, expression: PreParserExpression) -> PreParserExpression = Self::do_parse_member_expression_continuation);

pub trait ParseHoistableDeclaration<T>: Sized {
    unsafe fn parse_hoistable_declaration(
        &self,
        pos: i32,
        flags: ParseFunctionFlags,
        names: Ptr<ZoneList<Ptr<AstRawString>>>,
        default_export: bool,
    ) -> T;
}

rt::forward!(ParserBaseParser as ParseHoistableDeclaration<Ptr<Statement>>: parse_hoistable_declaration(&self, pos: i32, flags: ParseFunctionFlags, names: Ptr<ZoneList<Ptr<AstRawString>>>, default_export: bool) -> Ptr<Statement> = Self::parse_hoistable_declaration_i32);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as ParseHoistableDeclaration<PreParserStatement>: parse_hoistable_declaration(&self, pos: i32, flags: ParseFunctionFlags, names: Ptr<ZoneList<Ptr<AstRawString>>>, default_export: bool) -> PreParserStatement = Self::parse_hoistable_declaration_i32);
rt::forward!(ParserBaseParser as ParseClassDeclaration<Ptr<Statement>>: parse_class_declaration(&self, names: Ptr<ZoneList<Ptr<AstRawString>>>, default_export: bool) -> Ptr<Statement> = Self::parse_class_declaration);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as ParseClassDeclaration<PreParserStatement>: parse_class_declaration(&self, names: Ptr<ZoneList<Ptr<AstRawString>>>, default_export: bool) -> PreParserStatement = Self::parse_class_declaration);

pub trait ParseClassDeclaration<T>: Sized {
    unsafe fn parse_class_declaration(&self, names: Ptr<ZoneList<Ptr<AstRawString>>>, default_export: bool) -> T;
}

pub trait ParseStatement<T>: Sized {
    unsafe fn parse_statement(
        &self,
        labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        own_labels: Ptr<ZoneList<Ptr<AstRawString>>>,
        allow_function: AllowLabelledFunctionStatement,
    ) -> T;
}

pub trait ParseVariableStatement<T>: Sized {
    unsafe fn parse_variable_statement(
        &self,
        var_context: VariableDeclarationContext,
        names: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) -> T;
}

rt::forward!(ParserBaseParser as ParseStatement<Ptr<Statement>>: parse_statement(&self, labels: Ptr<ZoneList<Ptr<AstRawString>>>, own_labels: Ptr<ZoneList<Ptr<AstRawString>>>, allow_function: AllowLabelledFunctionStatement) -> Ptr<Statement> = Self::parse_statement_with_allow_function);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as ParseStatement<PreParserStatement>: parse_statement(&self, labels: Ptr<ZoneList<Ptr<AstRawString>>>, own_labels: Ptr<ZoneList<Ptr<AstRawString>>>, allow_function: AllowLabelledFunctionStatement) -> PreParserStatement = Self::parse_statement_with_allow_function);
rt::forward!(ParserBaseParser as ParseBlock<Ptr<Block>>: parse_block(&self, labels: Ptr<ZoneList<Ptr<AstRawString>>>, block_scope: Ptr<Scope>) -> Ptr<Block> = Self::parse_block_with_block_scope);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as ParseBlock<PreParserBlock>: parse_block(&self, labels: Ptr<ZoneList<Ptr<AstRawString>>>, block_scope: Ptr<Scope>) -> PreParserBlock = Self::parse_block_with_block_scope);
rt::forward!(ParserBaseParser as ParseVariableStatement<Ptr<Statement>>: parse_variable_statement(&self, var_context: VariableDeclarationContext, names: Ptr<ZoneList<Ptr<AstRawString>>>) -> Ptr<Statement> = Self::parse_variable_statement);
rt::forward!(ParserBase<PreParser, PreParserFuncNameInferrer, PreParserFactory> as ParseVariableStatement<PreParserStatement>: parse_variable_statement(&self, var_context: VariableDeclarationContext, names: Ptr<ZoneList<Ptr<AstRawString>>>) -> PreParserStatement = Self::parse_variable_statement);

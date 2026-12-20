// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/parser-base.h

use crate::include::v8_callbacks::module_import_phase;
use crate::include::v8_isolate::Isolate;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{__Cr_unique_ptr_BlockState_15746, __Cr_unique_ptr_BlockState_bf09d};
use crate::lib::__optional::optional::{
    __Cr_optional_695cf, __Cr_optional_BlockState_32e4b, __Cr_optional_BlockState_871df,
    __optional_move_base_AllowReindexScope_0, optional_Flags,
};
use crate::lib::__vector::vector::{
    __Cr_vector_Declaration_18c0f, __Cr_vector_Declaration_57aa8, __Cr_vector_a38e9, vector_pair_VariableProxy_ptr_i32,
    vector_void_ptr,
};
use crate::lib::string::{op_add_i8_char_traits_i8_allocator_i8_3740, string};
use crate::opaque::InferNameTag;
use crate::src::ast::ast::{
    AstNode, AstNodeFactory, Block, BreakableStatement, Call, CaseClause, ClassLiteralProperty,
    ClassLiteralProperty_Kind, ClassLiteralStaticElement, Declaration, DoWhileStatement, Expression, ForEachStatement,
    ForEachStatement_VisitMode, ForStatement, FunctionLiteral, FunctionLiteral_EagerCompileHint, IterationStatement,
    LiteralProperty, ObjectLiteralProperty, ReturnStatement, Statement, Suspend, SwitchStatement, VariableProxy,
    WhileStatement, iterator_type,
};
use crate::src::ast::ast_function_literal_id_reindexer::AllowReindexScope;
use crate::src::ast::ast_source_ranges::SourceRange;
use crate::src::ast::ast_value_factory::{AstRawString, AstValueFactory};
use crate::src::ast::modules::SourceTextModuleDescriptor;
use crate::src::ast::scopes::{
    ClassScope, ClassScope_HeritageParsingScope, DeclarationScope, ModuleScope, PrivateNameScopeIterator, Scope,
    Scope_Snapshot,
};
use crate::src::ast::variables::Variable;
use crate::src::base::bit_field::BitField_u32_11_20;
use crate::src::base::bounds::base_IsInRange_T_T_T_20_971a3;
use crate::src::base::flags::{Flags, base_op_and_T_T_da37f};
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::pointer_with_payload::{
    PointerWithPayload, base_PointerWithPayload_FunctionState_bool_1_4ba62,
    base_PointerWithPayload_FunctionState_bool_1_bb246,
};
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::threaded_list::{
    ThreadedListBase_Declaration_EmptyBase, ThreadedListBase_Declaration_EmptyBase_Iterator_,
    ThreadedListBase_Variable_EmptyBase, ThreadedListBase_Variable_EmptyBase_Iterator_,
};
use crate::src::codegen::bailout_reason::{BailoutReason, bailout_reason};
use crate::src::common::assert_scope::internal_PerThreadAssertScopeEmpty_a2f5d;
use crate::src::common::globals::{
    BLOCK_SCOPE, CATCH_SCOPE, CLASS_SCOPE, EVAL_SCOPE, FUNCTION_SCOPE, ImmutableLexicalVariableModeToString,
    IsImmutableLexicalVariableMode, IsLexicalVariableMode, LanguageMode, MODULE_SCOPE, NORMAL_VARIABLE, REPLMode,
    REPL_MODE_SCOPE, SCRIPT_SCOPE, SHADOW_REALM_SCOPE, SLOPPY_BLOCK_FUNCTION_VARIABLE, ScopeType, VariableKind,
    VariableMode, WITH_SCOPE, is_sloppy, is_static_flag, is_strict, kFunctionLiteralIdTopLevel, kMaxInt,
    kNeedsInitialization, kNoSourcePosition, language_mode, parsing_while_debugging, variable_mode,
};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::flags::flags::v8_flags;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::code::Code;
use crate::src::objects::function_kind::{
    FunctionKind, IsAccessorFunction, IsArrowFunction, IsAsyncFunction, IsAsyncGeneratorFunction, IsClassConstructor,
    IsClassStaticInitializerFunction, IsConciseMethod, IsDerivedConstructor, IsGeneratorFunction, IsGetterFunction,
    IsModule, IsResumableFunction, IsSetterFunction, function_kind,
};
use crate::src::objects::function_syntax_kind::{FunctionSyntaxKind, function_syntax_kind};
use crate::src::parsing::expression_scope::{
    AccumulationScope, ArrowHeadParsingScope, ExpressionParsingScope, ExpressionScope, VariableDeclarationParsingScope,
    kExpression,
};
use crate::src::parsing::func_name_inferrer::{FuncNameInferrer, FuncNameInferrer_State};
use crate::src::parsing::parse_info::UnoptimizedCompileFlags;
use crate::src::parsing::parser::{Parser, ParserFormalParameters, ParserTypes_Parser};
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::src::parsing::preparse_data::ProducedPreparseData;
use crate::src::parsing::preparser::{
    ParserTypes_PreParser, PreParser, PreParserBlock, PreParserExpression, PreParserExpressionList, PreParserFactory,
    PreParserFormalParameters, PreParserFuncNameInferrer, PreParserIdentifier, PreParserPropertyList,
    PreParserScopedStatementList, PreParserSourceRange, PreParserStatement,
};
use crate::src::parsing::scanner::{Scanner, Scanner_Location};
use crate::src::parsing::token::{Token, Token_Value};
use crate::src::regexp::regexp::RegExp;
use crate::src::regexp::regexp_error::{Error, ErrorIsStackOverflow, ErrorString};
use crate::src::utils::scoped_list::{ScopedList, ScopedList_pair_VariableProxy_ptr_i32};
use crate::src::utils::utils::GetCurrentStackPosition;
use crate::src::zone::zone::{Zone, ZoneScope};
use crate::src::zone::zone_containers::ZoneVector;
use crate::src::zone::zone_list::ZoneList;
use crate::third_party::libc__::src::src::string::to_string_i32;

pub type FunctionNameValidity = u32;
pub const kFunctionNameIsStrictReserved: FunctionNameValidity = 0;
pub const kSkipFunctionNameCheck: FunctionNameValidity = 1;
pub const kFunctionNameValidityUnknown: FunctionNameValidity = 2;

pub type AllowLabelledFunctionStatement = u32;
pub const kAllowLabelledFunctionStatement: AllowLabelledFunctionStatement = 0;
pub const kDisallowLabelledFunctionStatement: AllowLabelledFunctionStatement = 1;

pub type ParsingArrowHeadFlag = u32;
pub const kCertainlyNotArrowHead: ParsingArrowHeadFlag = 0;
pub const kMaybeArrowHead: ParsingArrowHeadFlag = 1;

pub type ParseFunctionFlag = u8;
pub mod parse_function_flag {
    pub const kIsNormal: u8 = 0;
    pub const kIsGenerator: u8 = 1 << 0;
    pub const kIsAsync: u8 = 1 << 1;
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
    pub unsafe fn UpdateArityAndFunctionLength(this: *mut Self, is_optional: bool, is_rest: bool) {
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
    pub scanner_: *const Scanner,
    pub range_: *mut SourceRange,
}

impl rt::Destroy for SourceRangeScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SourceRangeScope) { SourceRangeScope::dtor(this) }
}

impl SourceRangeScope {
    #[inline]
    pub unsafe fn new(scanner: *const Scanner, range: *mut SourceRange) -> Self {
        let this = Self { scanner_: scanner, range_: range };
        (*this.range_).start = (*Scanner::peek_location(scanner)).beg_pos;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { (*(*this).range_).end = (*Scanner::location((*this).scanner_)).end_pos; }
}

pub type ParsePropertyKind = u8;
pub mod parse_property_kind {
    pub const kAutoAccessorClassField: u8 = 0;
    pub const kAccessorGetter: u8 = 1;
    pub const kAccessorSetter: u8 = 2;
    pub const kValue: u8 = 3;
    pub const kShorthand: u8 = 4;
    pub const kAssign: u8 = 5;
    pub const kMethod: u8 = 6;
    pub const kClassField: u8 = 7;
    pub const kShorthandOrClassField: u8 = 8;
    pub const kSpread: u8 = 9;
    pub const kNotSet: u8 = 10;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserBase<Impl, T, U, V, W, X> {
    // Parser base's protected field members.
    /// Scope stack.
    pub scope_: *mut Scope,
    /// Stack of scopes for object literals we're currently parsing.
    pub object_literal_scope_: *mut Scope,
    /// The top scope for the current parsing item.
    pub original_scope_: *mut Scope,
    /// Function state stack.
    pub function_state_: *mut ParserBase_FunctionState<Impl, X>,
    pub fni_: T,
    /// Not owned.
    pub ast_value_factory_: *mut AstValueFactory,
    pub ast_node_factory_: U,
    pub max_drift_: i32,
    pub runtime_call_stats_: *mut RuntimeCallStats,
    pub v8_file_logger_: *mut V8FileLogger,
    pub parsing_on_main_thread_: bool,
    pub stack_limit_: usize,
    pub pending_error_handler_: *mut PendingCompilationErrorHandler,
    pub zone_: *mut Zone,
    pub expression_scope_: *mut ExpressionScope<V, Impl>,
    pub pointer_buffer_: vector_void_ptr,
    pub variable_buffer_: vector_pair_VariableProxy_ptr_i32,
    pub scanner_: *mut Scanner,
    pub flags_: UnoptimizedCompileFlags,
    pub info_id_: i32,
    pub bits: u8,
    pub default_eager_compile_hint_: FunctionLiteral_EagerCompileHint,
    pub compile_hints_magic_enabled_: bool,
    pub compile_hints_per_function_magic_enabled_: bool,
    pub parameters_: *mut W,
    pub next_arrow_function_info_: ParserBase_NextArrowFunctionInfo<Impl>,
    /// The position of the token following the start parenthesis in the production
    /// PrimaryExpression :: '(' Expression ')'
    pub position_after_last_primary_expression_open_parenthesis_: i32,
    pub accept_IN_: bool,
    pub allow_eval_cache_: bool,
    pub _of: std::marker::PhantomData<V>,
}

impl<Impl: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ParserBase<Impl, T, U, V, W, X> {
    #[inline(always)]
    pub unsafe fn has_module_in_scope_chain_(&self) -> bool { rt::bits_get(&raw const self.bits, 0, 1) != 0 }

    #[inline(always)]
    pub unsafe fn set_has_module_in_scope_chain_(&mut self, value: bool) {
        rt::bits_set(&raw mut self.bits, 0, 1, value as u8)
    }
}

pub type ParserBase_Parser = ParserBase<
    Parser,
    FuncNameInferrer,
    AstNodeFactory,
    ParserTypes_Parser,
    ParserFormalParameters,
    *mut BreakableStatement,
>;

impl ParserBase_Parser {
    #[inline]
    pub unsafe fn internal_dtor_0c72a(this: *mut Self) {
        vector_pair_VariableProxy_ptr_i32::__Cr_dtor_6810b(&raw mut (*this).variable_buffer_);
        vector_void_ptr::__Cr_dtor_6810b(&raw mut (*this).pointer_buffer_);
        FuncNameInferrer::dtor(&raw mut (*this).fni_);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_Scanner_ptr_usize_AstValueFactory_ptr__edce4(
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
        (*this).scope_ = std::ptr::null_mut::<Scope>();
        (*this).object_literal_scope_ = std::ptr::null_mut::<Scope>();
        (*this).original_scope_ = std::ptr::null_mut::<Scope>();
        (*this).function_state_ = std::ptr::null_mut::<ParserBase_FunctionState<Parser, *mut BreakableStatement>>();
        FuncNameInferrer::ctor(&raw mut (*this).fni_, ast_value_factory);
        (*this).ast_value_factory_ = ast_value_factory;
        (*this).ast_node_factory_ = AstNodeFactory::new(ast_value_factory, zone);
        (*this).max_drift_ = 0;
        (*this).runtime_call_stats_ = runtime_call_stats;
        (*this).v8_file_logger_ = v8_file_logger;
        (*this).parsing_on_main_thread_ = parsing_on_main_thread;
        (*this).stack_limit_ = stack_limit;
        (*this).pending_error_handler_ = pending_error_handler;
        (*this).zone_ = zone;
        (*this).expression_scope_ = std::ptr::null_mut::<ExpressionScope<ParserTypes_Parser, Parser>>();
        (*this).pointer_buffer_ = vector_void_ptr::new();
        (*this).variable_buffer_ = vector_pair_VariableProxy_ptr_i32::new();
        (*this).scanner_ = scanner;
        (*this).flags_ = flags;
        (*this).info_id_ = 0;
        (*this).bits = 0;
        (*this).set_has_module_in_scope_chain_((*this).flags_.is_module());
        (*this).default_eager_compile_hint_ = FunctionLiteral::kShouldLazyCompile;
        (*this).compile_hints_magic_enabled_ = compile_hints_magic_enabled;
        (*this).compile_hints_per_function_magic_enabled_ = compile_hints_per_function_magic_enabled;
        (*this).next_arrow_function_info_ = ParserBase_NextArrowFunctionInfo::<Parser>::new();
        (*this).position_after_last_primary_expression_open_parenthesis_ = -1;
        (*this).accept_IN_ = true;
        (*this).allow_eval_cache_ = true;
        vector_void_ptr::__Cr_reserve_usize_4df19(&raw mut (*this).pointer_buffer_, 32);
        vector_pair_VariableProxy_ptr_i32::__Cr_reserve_usize_4df19(&raw mut (*this).variable_buffer_, 32);
    }

    #[inline]
    pub unsafe fn set_default_eager_compile_hint(
        this: *mut Self,
        eager_compile_hint: FunctionLiteral_EagerCompileHint,
    ) {
        (*this).default_eager_compile_hint_ = eager_compile_hint;
    }

    #[inline]
    pub unsafe fn default_eager_compile_hint(this: *const Self) -> FunctionLiteral_EagerCompileHint {
        (*this).default_eager_compile_hint_
    }

    #[inline]
    pub unsafe fn SkipInfos(this: *mut Self, delta: i32) { (*this).info_id_ = (*this).info_id_.wrapping_add(delta); }

    #[inline]
    pub unsafe fn LookupBreakTarget(this: *mut Self, label: *const AstRawString) -> *mut BreakableStatement {
        let anonymous = Parser::IsNull_const_AstRawString_ptr(label);
        let mut t = Self::target_stack(this) as *const ParserBase_Target<Parser, *mut BreakableStatement>;
        while !t.is_null() {
            if (anonymous && ParserBase_Target::<Parser, *mut BreakableStatement>::is_target_for_anonymous(t))
                || (!anonymous
                    && Self::ContainsLabel(
                        this,
                        ParserBase_Target::<Parser, *mut BreakableStatement>::labels(t),
                        Parser::GetRawNameFromIdentifier(Self::impl_(this), label),
                    ))
            {
                return ParserBase_Target::<Parser, *mut BreakableStatement>::statement(t);
            }
            t = ParserBase_Target::<Parser, *mut BreakableStatement>::previous(t);
        }
        std::ptr::null_mut::<BreakableStatement>()
    }

    #[inline]
    pub unsafe fn LookupContinueTarget(this: *mut Self, label: *const AstRawString) -> *mut IterationStatement {
        let anonymous = Parser::IsNull_const_AstRawString_ptr(label);
        let mut t = Self::target_stack(this) as *const ParserBase_Target<Parser, *mut BreakableStatement>;
        while !t.is_null() {
            'next: {
                if !ParserBase_Target::<Parser, *mut BreakableStatement>::internal_is_iteration_const_8dd11(t) {
                    break 'next;
                }
                if anonymous
                    || Self::ContainsLabel(
                        this,
                        ParserBase_Target::<Parser, *mut BreakableStatement>::own_labels(t),
                        Parser::GetRawNameFromIdentifier(Self::impl_(this), label),
                    )
                {
                    return Parser::AsIterationStatement(
                        Self::impl_(this),
                        ParserBase_Target::<Parser, *mut BreakableStatement>::statement(t),
                    );
                }
            }
            t = ParserBase_Target::<Parser, *mut BreakableStatement>::previous(t);
        }
        std::ptr::null_mut::<IterationStatement>()
    }

    #[inline]
    pub unsafe fn internal_DeclareLabel_ZoneList_const_AstRawString_ptr_ptr_ptr_ZoneLis_097e4(
        this: *mut Self,
        labels: *mut *mut ZoneList<*const AstRawString>,
        own_labels: *mut *mut ZoneList<*const AstRawString>,
        label: *const AstRawString,
    ) {
        if Self::ContainsLabel(this, *labels, label) || Self::TargetStackContainsLabel(this, label) {
            Self::internal_ReportMessage_const_AstRawString_ptr_MessageTemplate_AstRawString_ptr_ref_1241_550df(
                this,
                message_template::kLabelRedeclaration,
                label,
            );
            return;
        }
        // Add {label} to both {labels} and {own_labels}.
        if (*labels).is_null() {
            *labels = Zone::internal_New_T_102_41a51::<ZoneList<*const AstRawString>>(
                Self::zone(this),
                ZoneList::<*const AstRawString>::new_i32(1, Self::zone(this)),
            );
            *own_labels = Zone::internal_New_T_102_41a51::<ZoneList<*const AstRawString>>(
                Self::zone(this),
                ZoneList::<*const AstRawString>::new_i32(1, Self::zone(this)),
            );
        } else if (*own_labels).is_null() {
            *own_labels = Zone::internal_New_T_102_41a51::<ZoneList<*const AstRawString>>(
                Self::zone(this),
                ZoneList::<*const AstRawString>::new_i32(1, Self::zone(this)),
            );
        }
        ZoneList::<*const AstRawString>::internal_Add_T_Zone_ptr_6ae47(*labels, label, Self::zone(this));
        ZoneList::<*const AstRawString>::internal_Add_T_Zone_ptr_6ae47(*own_labels, label, Self::zone(this));
    }

    #[inline]
    pub unsafe fn NewEvalScope(this: *const Self, parent: *mut Scope) -> *mut DeclarationScope {
        Zone::New_DeclarationScope_Scope_ptr(
            Self::zone(this),
            Self::zone(this),
            parent,
            EVAL_SCOPE,
            function_kind::kNormalFunction,
        )
    }

    #[inline(always)]
    pub unsafe fn GetClosureScope(this: *const Self) -> *mut DeclarationScope {
        Scope::GetClosureScope(Self::scope(this))
    }

    #[inline]
    pub unsafe fn internal_NewRawVariable_AstRawString_ptr_i32_29717(
        this: *mut Self,
        name: *const AstRawString,
        pos: i32,
    ) -> *mut VariableProxy {
        AstNodeFactory::NewVariableProxy_AstRawString_ptr(
            AstNodeFactory::ast_node_factory(Self::factory(this)),
            name,
            NORMAL_VARIABLE,
            pos,
        )
    }

    #[inline]
    pub unsafe fn NewUnresolved(this: *mut Self, name: *const AstRawString) -> *mut VariableProxy {
        Scope::NewUnresolved(
            Self::scope(this),
            AstNodeFactory::ast_node_factory(Self::factory(this)),
            name,
            (*Scanner::location(Self::scanner(this))).beg_pos,
            NORMAL_VARIABLE,
        )
    }

    #[inline]
    pub unsafe fn NewUnresolved_i32(
        this: *mut Self,
        name: *const AstRawString,
        begin_pos: i32,
        kind: VariableKind,
    ) -> *mut VariableProxy {
        Scope::NewUnresolved(
            Self::scope(this),
            AstNodeFactory::ast_node_factory(Self::factory(this)),
            name,
            begin_pos,
            kind,
        )
    }

    /// Returns the position past the following semicolon (if it exists), and the
    /// position past the end of the current token otherwise.
    #[inline]
    pub unsafe fn PositionAfterSemicolon(this: *mut Self) -> i32 {
        if Self::peek(this) == Token::kSemicolon { Self::peek_end_position(this) } else { Self::end_position(this) }
    }

    #[inline]
    pub unsafe fn internal_Expect_Value_7bf6b(this: *mut Self, token: Token_Value) {
        let next = Self::Next(this);
        if next != token {
            Self::internal_ReportUnexpectedToken_Value_e5b43(this, next);
        }
    }

    #[inline]
    pub unsafe fn internal_ExpectSemicolon_5b45a(this: *mut Self) {
        // Check for automatic semicolon insertion according to
        // the rules given in ECMA-262, section 7.9, page 21.
        let tok = Self::peek(this);
        if tok == Token::kSemicolon {
            Self::Next(this);
            return;
        }
        if Scanner::HasLineTerminatorBeforeNext(Self::scanner(this)) || Token::IsAutoSemicolon(tok) {
            return;
        }
        if Scanner::current_token(Self::scanner(this)) == Token::kAwait && !Self::is_async_function(this) {
            if (*Self::flags(this)).parsing_while_debugging() == parsing_while_debugging::kYes {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                    this,
                    *Scanner::location(Self::scanner(this)),
                    message_template::kAwaitNotInDebugEvaluate,
                );
            } else {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                    this,
                    *Scanner::location(Self::scanner(this)),
                    message_template::kAwaitNotInAsyncContext,
                );
            }
            return;
        }
        Self::internal_ReportUnexpectedToken_Value_e5b43(this, Self::Next(this));
    }

    #[inline]
    pub unsafe fn internal_ExpectContextualKeyword_AstRawString_ptr_i8_ptr_i32_1edcb(
        this: *mut Self,
        name: *const AstRawString,
        fullname: *const i8,
        pos: i32,
    ) {
        Self::internal_Expect_Value_7bf6b(this, Token::kIdentifier);
        if Scanner::CurrentSymbol(Self::scanner(this), Self::ast_value_factory(this)) != name {
            Self::internal_ReportUnexpectedToken_Value_e5b43(this, Scanner::current_token(Self::scanner(this)));
        }
        if Scanner::literal_contains_escapes(Self::scanner(this)) {
            let full: *const i8 = if fullname.is_null() { AstRawString::raw_data(name) as *const i8 } else { fullname };
            let start: i32 = if pos == -1 { Self::position(this) } else { pos };
            Self::internal_ReportMessageAt_const_i8_ptr_Location_MessageTemplate_i8_ptr_ref_1246_6a403(
                Self::impl_(this) as *mut Self,
                Scanner_Location::new_i32(start, Self::end_position(this)),
                message_template::kInvalidEscapedMetaProperty,
                full,
            );
        }
    }

    /// Checks whether an octal literal was last seen between beg_pos and end_pos.
    /// Only called for strict mode strings.
    #[inline]
    pub unsafe fn internal_CheckStrictOctalLiteral_i32_i32_730b1(this: *mut Self, beg_pos: i32, end_pos: i32) {
        let octal = Scanner::octal_position(Self::scanner(this));
        if octal.IsValid() && beg_pos <= octal.beg_pos && octal.end_pos <= end_pos {
            let message = Scanner::octal_message(Self::scanner(this));
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                Self::impl_(this) as *mut Self,
                octal,
                message,
            );
            Scanner::clear_octal_position(Self::scanner(this));
            if message == message_template::kStrictDecimalWithLeadingZero {
                Parser::CountUsage(Self::impl_(this), Isolate::kDecimalWithLeadingZeroInStrictMode);
            }
        }
    }

    /// Checks if an octal literal or an invalid hex or unicode escape sequence
    /// appears in the current template literal token. In the presence of such,
    /// either returns false or reports an error, depending on should_throw.
    /// Otherwise returns true.
    #[inline]
    pub unsafe fn internal_CheckTemplateEscapes_bool_18fea(this: *mut Self, should_throw: bool) -> bool {
        if !Scanner::has_invalid_template_escape(Self::scanner(this)) {
            return true;
        }
        // Handle error case(s)
        if should_throw {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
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
    pub unsafe fn CheckFunctionName(
        this: *mut Self,
        language_mode: LanguageMode,
        function_name: *const AstRawString,
        function_name_validity: FunctionNameValidity,
        function_name_loc: *const Scanner_Location,
    ) {
        if Parser::IsNull_const_AstRawString_ptr(function_name) {
            return;
        }
        if function_name_validity == kSkipFunctionNameCheck {
            return;
        }
        // The function name needs to be checked in strict mode.
        if is_sloppy(language_mode) {
            return;
        }
        if Parser::IsEvalOrArguments(Self::impl_(this), function_name) {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                Self::impl_(this) as *mut Self,
                *function_name_loc,
                message_template::kStrictEvalArguments,
            );
            return;
        }
        if function_name_validity == kFunctionNameIsStrictReserved {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                Self::impl_(this) as *mut Self,
                *function_name_loc,
                message_template::kUnexpectedStrictReserved,
            );
        }
    }

    #[inline]
    pub unsafe fn internal_RaiseLanguageMode_LanguageMode_96333(this: *mut Self, mode: LanguageMode) {
        let old = Scope::language_mode(Self::scope(this));
        Parser::SetLanguageMode(Self::impl_(this), Self::scope(this), if old > mode { old } else { mode });
    }

    /// Report syntax errors.
    #[inline(never)]
    pub unsafe fn internal_ReportMessage_MessageTemplate_1241_bfab2(this: *mut Self, message: MessageTemplate) {
        Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
            this,
            *Scanner::location(Self::scanner(this)),
            message,
        );
    }

    #[inline(never)]
    pub unsafe fn ReportMessage_f4fc(
        this: *mut Self,
        message: MessageTemplate,
        args: *const AstRawString,
        args_3: *const AstRawString,
        args_4: *const i8,
    ) {
        Self::ReportMessageAt_8d9a(this, *Scanner::location(Self::scanner(this)), message, args, args_3, args_4);
    }

    #[inline(never)]
    pub unsafe fn internal_ReportMessage_const_AstRawString_ptr_MessageTemplate_AstRawString_ptr_ref_1241_550df(
        this: *mut Self,
        message: MessageTemplate,
        args: *const AstRawString,
    ) {
        Self::internal_ReportMessageAt_const_AstRawString_ptr_Location_MessageTemplate_AstRawString_ptr_ref_1_ec334(
            this,
            *Scanner::location(Self::scanner(this)),
            message,
            args,
        );
    }

    #[inline(never)]
    pub unsafe fn internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
        this: *mut Self,
        source_location: Scanner_Location,
        message: MessageTemplate,
    ) {
        PendingCompilationErrorHandler::ReportMessageAt(
            Self::pending_error_handler(Self::impl_(this) as *mut Self),
            source_location.beg_pos,
            source_location.end_pos,
            message,
            std::ptr::null::<i8>(),
        );
        Scanner::set_parser_error(Self::scanner(this));
    }

    #[inline(never)]
    pub unsafe fn internal_ReportMessageAt_const_i8_ptr_Location_MessageTemplate_i8_ptr_ref_1246_6a403(
        this: *mut Self,
        source_location: Scanner_Location,
        message: MessageTemplate,
        args: *const i8,
    ) {
        PendingCompilationErrorHandler::ReportMessageAt(
            Self::pending_error_handler(Self::impl_(this) as *mut Self),
            source_location.beg_pos,
            source_location.end_pos,
            message,
            args,
        );
        Scanner::set_parser_error(Self::scanner(this));
    }

    #[inline(never)]
    pub unsafe fn ReportMessageAt_8d9a(
        this: *mut Self,
        source_location: Scanner_Location,
        message: MessageTemplate,
        args: *const AstRawString,
        args_4: *const AstRawString,
        args_5: *const i8,
    ) {
        PendingCompilationErrorHandler::ReportMessageAt_i32_i32_MessageTemplate_AstRawString_ptr_AstRaw(
            Self::pending_error_handler(Self::impl_(this) as *mut Self),
            source_location.beg_pos,
            source_location.end_pos,
            message,
            args,
            args_4,
            args_5,
        );
        Scanner::set_parser_error(Self::scanner(this));
    }

    #[inline(never)]
    pub unsafe fn internal_ReportMessageAt_const_AstRawString_ptr_Location_MessageTemplate_AstRawString_ptr_ref_1_ec334(
        this: *mut Self,
        source_location: Scanner_Location,
        message: MessageTemplate,
        args: *const AstRawString,
    ) {
        PendingCompilationErrorHandler::ReportMessageAt_i32_i32_MessageTemplate_AstRawString_ptr(
            Self::pending_error_handler(Self::impl_(this) as *mut Self),
            source_location.beg_pos,
            source_location.end_pos,
            message,
            args,
        );
        Scanner::set_parser_error(Self::scanner(this));
    }

    #[inline]
    pub unsafe fn ValidateFormalParameters(
        this: *mut Self,
        language_mode: LanguageMode,
        parameters: *const ParserFormalParameters,
        allow_duplicates: bool,
    ) {
        if !allow_duplicates {
            ParserFormalParameters::ValidateDuplicate(parameters, Self::impl_(this));
        }
        if is_strict(language_mode) {
            ParserFormalParameters::ValidateStrictMode(parameters, Self::impl_(this));
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ParseIdentifier_d5fa8(this: *mut Self) -> *const AstRawString {
        Self::internal_ParseIdentifier_FunctionKind_1c847(
            this,
            ParserBase_FunctionState::<Parser, *mut BreakableStatement>::kind((*this).function_state_),
        )
    }

    #[inline(always)]
    pub unsafe fn ParseMemberExpressionContinuation(this: *mut Self, expression: *mut Expression) -> *mut Expression {
        if !Token::IsMember(Self::peek(this)) {
            return expression;
        }
        Self::DoParseMemberExpressionContinuation(this, expression)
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
    pub unsafe fn internal_CheckConflictingVarDeclarations_DeclarationScope_ptr_3517d(
        this: *mut Self,
        scope: *mut DeclarationScope,
    ) {
        let mut allowed_catch_binding_var_redeclaration = false;
        let decl =
            DeclarationScope::CheckConflictingVarDeclarations(scope, &raw mut allowed_catch_binding_var_redeclaration);
        if allowed_catch_binding_var_redeclaration {
            Parser::CountUsage(Self::impl_(this), Isolate::kVarRedeclaredCatchBinding);
        }
        if !decl.is_null() {
            // In ES6, conflicting variable bindings are early errors.
            let name = Variable::raw_name(Declaration::var(decl));
            let position = (*decl).base.position();
            let location: Scanner_Location = if position == kNoSourcePosition {
                Scanner_Location::invalid()
            } else {
                Scanner_Location::new_i32(position, position.wrapping_add(1))
            };
            Self::internal_ReportMessageAt_const_AstRawString_ptr_Location_MessageTemplate_AstRawString_ptr_ref_1_ec334(
                Self::impl_(this) as *mut Self,
                location,
                message_template::kVarRedeclaration,
                name,
            );
        }
    }

    #[inline]
    pub unsafe fn internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_fd520(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
        Self::internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_cad0f(
            this,
            labels,
            own_labels,
            kDisallowLabelledFunctionStatement,
        )
    }

    #[inline]
    pub unsafe fn IsAssignableIdentifier(this: *mut Self, expression: *mut Expression) -> bool {
        if !Parser::IsIdentifier(expression) {
            return false;
        }
        if is_strict(Self::language_mode(this))
            && Parser::IsEvalOrArguments(Self::impl_(this), Parser::AsIdentifier(expression))
        {
            return false;
        }
        true
    }

    /// Keep track of eval() calls since they disable all local variable
    /// optimizations. This checks if expression is an eval call, and if yes,
    /// forwards the information to scope.
    #[inline]
    pub unsafe fn CheckPossibleEvalCall(
        this: *mut Self,
        expression: *mut Expression,
        is_optional_call: bool,
        scope: *mut Scope,
    ) -> bool {
        if Parser::IsIdentifier(expression)
            && Parser::IsEval(Self::impl_(this), Parser::AsIdentifier(expression))
            && !is_optional_call
        {
            ParserBase_FunctionState::<Parser, *mut BreakableStatement>::RecordFunctionOrEvalCall(
                (*this).function_state_,
            );
            Scope::RecordEvalCall(scope);
            return true;
        }
        false
    }

    /// Convenience method which determines the type of return statement to emit
    /// depending on the current function type.
    #[inline]
    pub unsafe fn BuildReturnStatement(
        this: *mut Self,
        mut expr: *mut Expression,
        pos: i32,
        end_pos: i32,
    ) -> *mut Statement {
        if Parser::IsNull::<Expression>(expr) {
            expr = AstNodeFactory::NewUndefinedLiteral(Self::factory(this), kNoSourcePosition) as *mut Expression;
        } else if Self::is_async_generator(this) {
            // In async generators, if there is an explicit operand to the return
            // statement, await the operand.
            expr = &raw mut (*AstNodeFactory::NewAwait(Self::factory(this), expr, kNoSourcePosition)).base.base;
            ParserBase_FunctionState::<Parser, *mut BreakableStatement>::AddSuspend((*this).function_state_);
        }
        if Self::is_async_function(this) {
            return &raw mut (*AstNodeFactory::NewAsyncReturnStatement(Self::factory(this), expr, pos, end_pos))
                .base
                .base;
        }
        &raw mut (*AstNodeFactory::NewReturnStatement(Self::factory(this), expr, pos, end_pos)).base.base
    }

    #[inline]
    pub unsafe fn module(this: *const Self) -> *mut SourceTextModuleDescriptor {
        ModuleScope::module(Scope::AsModuleScope(Self::scope(this)))
    }

    #[inline(always)]
    pub unsafe fn max_drift(this: *const Self) -> i32 { (*this).max_drift_ }

    #[inline]
    pub unsafe fn MaybeParsingArrowhead(this: *const Self) -> bool {
        !(*this).expression_scope_.is_null()
            && ExpressionScope::<ParserTypes_Parser, Parser>::has_possible_arrow_parameter_in_scope_chain(
                (*this).expression_scope_,
            )
    }

    #[inline(never)]
    pub unsafe fn internal_ReportUnexpectedToken_Value_e5b43(this: *mut Self, token: Token_Value) {
        Parser::ReportUnexpectedTokenAt(
            Self::impl_(this),
            *Scanner::location((*this).scanner_),
            token,
            message_template::kUnexpectedToken,
        );
    }

    /// Similar logic to ParseAndClassifyIdentifier but the identifier is
    /// already parsed in prop_info. Returns false if this is an invalid
    /// identifier or an invalid use of the "arguments" keyword.
    #[inline(always)]
    pub unsafe fn internal_ClassifyPropertyIdentifier_Value_ParsePropertyInfo_ptr_9a198(
        this: *mut Self,
        next: Token_Value,
        prop_info: *mut ParserBase_Parser_ParsePropertyInfo,
    ) -> bool {
        // Updates made here must be reflected on ParseAndClassifyIdentifier.
        if base_IsInRange_T_T_T_20_971a3(next, Token::kIdentifier, Token::kAsync) {
            if Parser::IsArguments(Self::impl_(this), (*prop_info).name) && Scope::ShouldBanArguments(Self::scope(this))
            {
                Self::internal_ReportMessage_MessageTemplate_1241_bfab2(
                    this,
                    message_template::kArgumentsDisallowedInInitializerAndStaticBlock,
                );
                return false;
            }
            return true;
        }
        if !Token::IsValidIdentifier(
            next,
            Self::language_mode(this),
            Self::is_generator(this),
            Self::is_await_as_identifier_disallowed(this),
        ) {
            Self::internal_ReportUnexpectedToken_Value_e5b43(this, next);
            return false;
        }
        if next == Token::kAwait {
            ExpressionScope::<ParserTypes_Parser, Parser>::RecordAsyncArrowParametersError(
                Self::expression_scope(this),
                Scanner::location(Self::scanner(this)),
                message_template::kAwaitBindingIdentifier,
            );
        }
        true
    }

    #[inline(always)]
    pub unsafe fn internal_ParseAndClassifyIdentifier_Value_bed36(
        this: *mut Self,
        next: Token_Value,
    ) -> *const AstRawString {
        // Updates made here must be reflected on ClassifyPropertyIdentifier.
        if base_IsInRange_T_T_T_20_971a3(next, Token::kIdentifier, Token::kAsync) {
            let name = Parser::GetIdentifier(Self::impl_(this));
            if Parser::IsArguments(Self::impl_(this), name) && Scope::ShouldBanArguments(Self::scope(this)) {
                Self::internal_ReportMessage_MessageTemplate_1241_bfab2(
                    this,
                    message_template::kArgumentsDisallowedInInitializerAndStaticBlock,
                );
                return Parser::EmptyIdentifierString(Self::impl_(this));
            }
            return name;
        }
        if !Token::IsValidIdentifier(
            next,
            Self::language_mode(this),
            Self::is_generator(this),
            Self::is_await_as_identifier_disallowed(this),
        ) {
            Self::internal_ReportUnexpectedToken_Value_e5b43(this, next);
            return Parser::EmptyIdentifierString(Self::impl_(this));
        }
        if next == Token::kAwait {
            ExpressionScope::<ParserTypes_Parser, Parser>::RecordAsyncArrowParametersError(
                Self::expression_scope(this),
                Scanner::location(Self::scanner(this)),
                message_template::kAwaitBindingIdentifier,
            );
            return Parser::GetIdentifier(Self::impl_(this));
        }
        ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordStrictModeParameterError_Location_ref_MessageTemplate_370e7(Self::expression_scope(this), Scanner::location(Self::scanner(this)), message_template::kUnexpectedStrictReserved);
        Parser::GetIdentifier(Self::impl_(this))
    }

    /// Parses an identifier or a strict mode future reserved word. Allows passing
    /// in function_kind for the case of parsing the identifier in a function
    /// expression, where the relevant "function_kind" bit is of the function being
    /// parsed, not the containing function.
    #[inline(always)]
    pub unsafe fn internal_ParseIdentifier_FunctionKind_1c847(
        this: *mut Self,
        function_kind: FunctionKind,
    ) -> *const AstRawString {
        let next = Self::Next(this);
        if !Token::IsValidIdentifier(
            next,
            Self::language_mode(this),
            IsGeneratorFunction(function_kind),
            (*Self::flags(this)).is_module() || Self::IsAwaitAsIdentifierDisallowed(this, function_kind),
        ) {
            Self::internal_ReportUnexpectedToken_Value_e5b43(this, next);
            return Parser::EmptyIdentifierString(Self::impl_(this));
        }
        Parser::GetIdentifier(Self::impl_(this))
    }

    /// Same as above but additionally disallows 'eval' and 'arguments' in strict
    /// mode.
    pub unsafe fn internal_ParseNonRestrictedIdentifier_a049b(this: *mut Self) -> *const AstRawString {
        let result = Self::internal_ParseIdentifier_d5fa8(this);
        if is_strict(Self::language_mode(this)) && Parser::IsEvalOrArguments(Self::impl_(this), result) {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                Self::impl_(this) as *mut Self,
                *Scanner::location(Self::scanner(this)),
                message_template::kStrictEvalArguments,
            );
        }
        result
    }

    /// This method should be used to ambiguously parse property names that can
    /// become destructuring identifiers.
    #[inline(always)]
    pub unsafe fn internal_ParsePropertyName_d3c38(this: *mut Self) -> *const AstRawString {
        let next = Self::Next(this);
        if Token::IsPropertyName(next) {
            if Self::peek(this) == Token::kColon {
                return Parser::GetSymbol(Self::impl_(this));
            }
            return Parser::GetIdentifier(Self::impl_(this));
        }
        Self::internal_ReportUnexpectedToken_Value_e5b43(this, next);
        Parser::EmptyIdentifierString(Self::impl_(this))
    }

    pub unsafe fn internal_ParsePropertyOrPrivatePropertyName_bool_579a4(
        this: *mut Self,
        is_property_access: bool,
    ) -> *mut Expression {
        let mut pos = Self::position(this);
        let next = Self::Next(this);
        if !is_property_access {
            pos = Self::position(this);
        }
        let name: *const AstRawString;
        let key: *mut Expression;
        if Token::IsPropertyName(next) {
            name = Parser::GetSymbol(Self::impl_(this));
            key = AstNodeFactory::NewStringLiteral(Self::factory(this), name, pos) as *mut Expression;
        } else if next == Token::kPrivateName {
            // In the case of a top level function, we completely skip
            // analysing it's scope, meaning, we don't have a chance to
            // resolve private names and find that they are not enclosed in a
            // class body.
            //
            // Here, we check if this is a new private name reference in a top
            // level function and throw an error if so.
            rt::local!(private_name_scope_iter, PrivateNameScopeIterator);
            PrivateNameScopeIterator::ctor(private_name_scope_iter, Self::scope(this));
            // Parse the identifier so that we can display it in the error message
            name = Parser::GetIdentifier(Self::impl_(this));
            // In debug-evaluate, we relax the private name resolution to enable
            // evaluation of obj.#member outside the class bodies in top-level scopes.
            if PrivateNameScopeIterator::Done(private_name_scope_iter)
                && !Self::IsExtraordinaryPrivateNameAccessAllowed(this)
            {
                Self::internal_ReportMessageAt_const_AstRawString_ptr_Location_MessageTemplate_AstRawString_ptr_ref_1_ec334(Self::impl_(this) as *mut Self, Scanner_Location::new_i32(pos, pos.wrapping_add(1)), message_template::kInvalidPrivateFieldResolution, Parser::GetRawNameFromIdentifier(Self::impl_(this), name));
                return Parser::FailureExpression(Self::impl_(this));
            }
            key = Parser::ExpressionFromPrivateName(Self::impl_(this), private_name_scope_iter, name, pos)
                as *mut Expression;
        } else {
            Self::internal_ReportUnexpectedToken_Value_e5b43(this, next);
            return Parser::FailureExpression(Self::impl_(this));
        }
        if is_property_access {
            Parser::PushLiteralName(Self::impl_(this), name);
        }
        key
    }

    pub unsafe fn internal_ParseRegExpLiteral_d67d3(this: *mut Self) -> *mut Expression {
        let pos = Self::peek_position(this);
        if !Scanner::ScanRegExpPattern(Self::scanner(this)) {
            Self::Next(this);
            Self::internal_ReportMessage_MessageTemplate_1241_bfab2(this, message_template::kUnterminatedRegExp);
            return Parser::FailureExpression(Self::impl_(this));
        }
        let pattern = Self::GetNextSymbolForRegExpLiteral(this);
        let mut flags = Scanner::ScanRegExpFlags(Self::scanner(this));
        let flags_as_ast_raw_string = Self::GetNextSymbolForRegExpLiteral(this);
        if !flags.base.base.base.base.base.__Cr_has_value_const_bef97()
            || !Self::ValidateRegExpFlags(this, *optional_Flags::__Cr_value_f7c19(&raw mut flags))
        {
            Self::Next(this);
            Self::internal_ReportMessage_MessageTemplate_1241_bfab2(this, message_template::kMalformedRegExpFlags);
            return Parser::FailureExpression(Self::impl_(this));
        }
        Self::Next(this);
        let mut regexp_error: Error = 0;
        if !Self::ValidateRegExpLiteral(
            this,
            pattern,
            *optional_Flags::__Cr_value_f7c19(&raw mut flags),
            &raw mut regexp_error,
        ) {
            if ErrorIsStackOverflow(regexp_error) {
                Self::set_stack_overflow(this);
            }
            Self::ReportMessage_f4fc(
                this,
                message_template::kMalformedRegExp,
                pattern,
                flags_as_ast_raw_string,
                ErrorString(regexp_error),
            );
            return Parser::FailureExpression(Self::impl_(this));
        }
        &raw mut (*AstNodeFactory::NewRegExpLiteral(
            Self::factory(this),
            pattern,
            (*optional_Flags::__Cr_value_f7c19(&raw mut flags)).to_i32(),
            pos,
        ))
        .base
        .base
    }

    pub unsafe fn internal_ParseBindingPattern_5657b(this: *mut Self) -> *mut Expression {
        // Pattern ::
        //   Identifier
        //   ArrayLiteral
        //   ObjectLiteral

        let beg_pos = Self::peek_position(this);
        let token = Self::peek(this);
        if Token::IsAnyIdentifier(token) {
            let name = Self::internal_ParseAndClassifyIdentifier_Value_bed36(this, Self::Next(this));
            return Parser::ExpressionFromIdentifier(
                Self::impl_(this),
                name,
                beg_pos,
                StrongAlias::<InferNameTag, bool>::base_new_T_68e01(true),
            ) as *mut Expression;
        }
        Self::CheckStackOverflow(this);
        let result: *mut Expression = if token == Token::kLeftBracket {
            Self::internal_ParseArrayLiteral_4edbd(this)
        } else if token == Token::kLeftBrace {
            Self::internal_ParseObjectLiteral_e1942(this)
        } else {
            Self::internal_ReportUnexpectedToken_Value_e5b43(this, Self::Next(this));
            return Parser::FailureExpression(Self::impl_(this));
        };
        result
    }

    pub unsafe fn internal_ParsePrimaryExpression_38cb4(this: *mut Self) -> *mut Expression {
        Self::CheckStackOverflow(this);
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
        if Token::IsAnyIdentifier(token) {
            Self::Consume(this, token);
            let mut kind = function_kind::kArrowFunction;
            if token == Token::kAsync && !Scanner::HasLineTerminatorBeforeNext(Self::scanner(this)) {
                // async function ...
                if Self::peek(this) == Token::kFunction {
                    return Self::internal_ParseAsyncFunctionLiteral_2777d(this);
                }
                // async Identifier => ...
                if Self::peek_any_identifier(this) && Self::PeekAhead(this) == Token::kArrow {
                    token = Self::Next(this);
                    beg_pos = Self::position(this);
                    kind = function_kind::kAsyncArrowFunction;
                }
            }
            if Self::peek(this) == Token::kArrow {
                rt::local!(parsing_scope, ArrowHeadParsingScope<ParserTypes_Parser, Parser>);
                ArrowHeadParsingScope::<ParserTypes_Parser, Parser>::ctor(
                    parsing_scope,
                    Self::impl_(this),
                    kind,
                    Self::PeekNextInfoId(this),
                );
                let _parsing_scope = rt::guard(parsing_scope);
                let name = Self::internal_ParseAndClassifyIdentifier_Value_bed36(this, token);
                Self::ClassifyParameter(this, name, beg_pos, Self::end_position(this));
                let result = Parser::ExpressionFromIdentifier(
                    Self::impl_(this),
                    name,
                    beg_pos,
                    StrongAlias::<InferNameTag, bool>::base_new_T_68e01(false),
                ) as *mut Expression;
                ExpressionParsingScope::<ParserTypes_Parser, Parser>::SetInitializers(
                    parsing_scope as *mut ExpressionParsingScope<ParserTypes_Parser, Parser>,
                    0,
                    Self::peek_position(this),
                );
                (*this).next_arrow_function_info_.scope =
                    ArrowHeadParsingScope::<ParserTypes_Parser, Parser>::internal_ValidateAndCreateScope_dd8ee(
                        parsing_scope,
                    );
                (*this).next_arrow_function_info_.function_literal_id =
                    ArrowHeadParsingScope::<ParserTypes_Parser, Parser>::function_literal_id(parsing_scope);
                (*this).next_arrow_function_info_.could_be_immediately_invoked =
                    (*this).position_after_last_primary_expression_open_parenthesis_ == beg_pos;
                return result;
            }
            let name = Self::internal_ParseAndClassifyIdentifier_Value_bed36(this, token);
            return Parser::ExpressionFromIdentifier(
                Self::impl_(this),
                name,
                beg_pos,
                StrongAlias::<InferNameTag, bool>::base_new_T_68e01(true),
            ) as *mut Expression;
        }
        if Token::IsLiteral(token) {
            return Parser::ExpressionFromLiteral(Self::impl_(this), Self::Next(this), beg_pos);
        }
        match token {
            Token::kNew => return Self::internal_ParseMemberWithPresentNewPrefixesExpression_7c554(this),
            Token::kThis => {
                Self::Consume(this, Token::kThis);
                // Not necessary for this.x, this.x(), this?.x and this?.x() to
                // store the source position for ThisExpression.
                if Self::peek(this) == Token::kPeriod || Self::peek(this) == Token::kQuestionPeriod {
                    return Parser::ThisExpression(Self::impl_(this)) as *mut Expression;
                }
                return Parser::NewThisExpression(Self::impl_(this), beg_pos) as *mut Expression;
            }
            Token::kAssignDiv | Token::kDiv => return Self::internal_ParseRegExpLiteral_d67d3(this),
            Token::kFunction => return Self::internal_ParseFunctionExpression_51b81(this),
            Token::kSuper => return Self::internal_ParseSuperExpression_617c3(this),
            Token::kImport => return Self::internal_ParseImportExpressions_c139a(this),
            Token::kLeftBracket => return Self::internal_ParseArrayLiteral_4edbd(this),
            Token::kLeftBrace => return Self::internal_ParseObjectLiteral_e1942(this),
            Token::kLeftParen => {
                Self::Consume(this, Token::kLeftParen);
                if Self::Check(this, Token::kRightParen) {
                    // clear last next_arrow_function_info tracked strict parameters error.
                    ParserBase_NextArrowFunctionInfo::<Parser>::ClearStrictParameterError(
                        &raw mut (*this).next_arrow_function_info_,
                    );
                    // ()=>x.  The continuation that consumes the => is in
                    // ParseAssignmentExpressionCoverGrammar.
                    if Self::peek(this) != Token::kArrow {
                        Self::internal_ReportUnexpectedToken_Value_e5b43(this, Token::kRightParen);
                    }
                    (*this).next_arrow_function_info_.scope =
                        Self::NewFunctionScope(this, function_kind::kArrowFunction, std::ptr::null_mut::<Zone>());
                    (*this).next_arrow_function_info_.function_literal_id = Self::PeekNextInfoId(this);
                    (*this).next_arrow_function_info_.could_be_immediately_invoked =
                        (*this).position_after_last_primary_expression_open_parenthesis_ == beg_pos;
                    return AstNodeFactory::NewEmptyParentheses(Self::factory(this), beg_pos) as *mut Expression;
                }
                let mut scope_snapshot = Scope_Snapshot::new(Self::scope(this));
                let _scope_snapshot = rt::guard(&raw mut scope_snapshot);
                let could_be_immediately_invoked_arrow_function =
                    (*this).position_after_last_primary_expression_open_parenthesis_ == beg_pos;
                rt::local!(maybe_arrow, ArrowHeadParsingScope<ParserTypes_Parser, Parser>);
                ArrowHeadParsingScope::<ParserTypes_Parser, Parser>::ctor(
                    maybe_arrow,
                    Self::impl_(this),
                    function_kind::kArrowFunction,
                    Self::PeekNextInfoId(this),
                );
                let _maybe_arrow = rt::guard(maybe_arrow);
                (*this).position_after_last_primary_expression_open_parenthesis_ = Self::peek_position(this);
                // Heuristically try to detect immediately called functions before
                // seeing the call parentheses.
                if Self::peek(this) == Token::kFunction
                    || (Self::peek(this) == Token::kAsync && Self::PeekAhead(this) == Token::kFunction)
                {
                    ParserBase_FunctionState::<Parser, *mut BreakableStatement>::set_next_function_is_likely_called(
                        (*this).function_state_,
                    );
                }
                let _scope = rt::scoped(ParserBase_Parser_AcceptINScope::new(this, true));
                let expr = Self::internal_ParseExpressionCoverGrammar_78b35(this);
                Expression::mark_parenthesized(expr);
                Self::internal_Expect_Value_7bf6b(this, Token::kRightParen);
                if Self::peek(this) == Token::kArrow {
                    (*this).next_arrow_function_info_.scope =
                        ArrowHeadParsingScope::<ParserTypes_Parser, Parser>::internal_ValidateAndCreateScope_dd8ee(
                            maybe_arrow,
                        );
                    (*this).next_arrow_function_info_.function_literal_id =
                        ArrowHeadParsingScope::<ParserTypes_Parser, Parser>::function_literal_id(maybe_arrow);
                    (*this).next_arrow_function_info_.could_be_immediately_invoked =
                        could_be_immediately_invoked_arrow_function;
                    Scope_Snapshot::Reparent(&raw mut scope_snapshot, (*this).next_arrow_function_info_.scope);
                } else {
                    ArrowHeadParsingScope::<ParserTypes_Parser, Parser>::internal_ValidateExpression_22840(maybe_arrow);
                }
                return expr;
            }
            Token::kClass => return Self::internal_ParseClassExpression_Scope_ptr_bc4ab(this, Self::scope(this)),
            Token::kTemplateSpan | Token::kTemplateTail => {
                return Self::ParseTemplateLiteral(this, std::ptr::null_mut::<Expression>(), beg_pos, false);
            }
            Token::kMod => {
                if (*Self::flags(this)).allow_natives_syntax() {
                    return Self::internal_ParseV8Intrinsic_8d6e0(this);
                }
            }
            _ => {}
        }
        Self::internal_ReportUnexpectedToken_Value_e5b43(this, Self::Next(this));
        Parser::FailureExpression(Self::impl_(this))
    }

    /// Use when parsing an expression that is known to not be a pattern or part of
    /// a pattern.
    #[inline(always)]
    pub unsafe fn internal_ParseExpression_691cd(this: *mut Self) -> *mut Expression {
        rt::local!(expression_scope, ExpressionParsingScope<ParserTypes_Parser, Parser>);
        ExpressionParsingScope::<ParserTypes_Parser, Parser>::ctor(expression_scope, Self::impl_(this), kExpression);
        let _expression_scope = rt::guard(expression_scope);
        let _scope = rt::scoped(ParserBase_Parser_AcceptINScope::new(this, true));
        let result = Self::internal_ParseExpressionCoverGrammar_78b35(this);
        ExpressionParsingScope::<ParserTypes_Parser, Parser>::internal_ValidateExpression_35b13(expression_scope);
        result
    }

    #[inline(always)]
    pub unsafe fn internal_ParseConditionalChainAssignmentExpression_bool_ptr_3dbdf(
        this: *mut Self,
        else_found: *mut bool,
    ) -> *mut Expression {
        rt::local!(expression_scope, ExpressionParsingScope<ParserTypes_Parser, Parser>);
        ExpressionParsingScope::<ParserTypes_Parser, Parser>::ctor(expression_scope, Self::impl_(this), kExpression);
        let _expression_scope = rt::guard(expression_scope);
        let result =
            Self::internal_ParseConditionalChainAssignmentExpressionCoverGrammar_bool_ptr_fe8f0(this, else_found);
        ExpressionParsingScope::<ParserTypes_Parser, Parser>::internal_ValidateExpression_35b13(expression_scope);
        result
    }

    #[inline(always)]
    pub unsafe fn internal_ParseAssignmentExpression_5f8e8(this: *mut Self) -> *mut Expression {
        rt::local!(expression_scope, ExpressionParsingScope<ParserTypes_Parser, Parser>);
        ExpressionParsingScope::<ParserTypes_Parser, Parser>::ctor(expression_scope, Self::impl_(this), kExpression);
        let _expression_scope = rt::guard(expression_scope);
        let result = Self::internal_ParseAssignmentExpressionCoverGrammar_a2d0c(this);
        ExpressionParsingScope::<ParserTypes_Parser, Parser>::internal_ValidateExpression_35b13(expression_scope);
        result
    }

    /// These methods do not wrap the parsing of the expression inside a new
    /// expression_scope; they use the outer expression_scope instead. They should
    /// be used whenever we're parsing something with the "cover" grammar that
    /// recognizes both patterns and non-patterns (which roughly corresponds to
    /// what's inside the parentheses generated by the symbol
    /// "CoverParenthesizedExpressionAndArrowParameterList" in the ES 2017
    /// specification).
    pub unsafe fn internal_ParseExpressionCoverGrammar_78b35(this: *mut Self) -> *mut Expression {
        // Expression ::
        //   AssignmentExpression
        //   Expression ',' AssignmentExpression

        let mut list = ScopedList::<*mut Expression, *mut rt::c_void>::new(Self::pointer_buffer(this));
        let _list = rt::guard(&raw mut list);
        let mut expression = std::ptr::null_mut::<Expression>();
        let mut accumulation_scope = AccumulationScope::<ParserTypes_Parser, Parser>::new(Self::expression_scope(this));
        let _accumulation_scope = rt::guard(&raw mut accumulation_scope);
        let mut variable_index: i32 = 0;
        loop {
            if Self::peek(this) == Token::kEllipsis
                && ExpressionScope::<ParserTypes_Parser, Parser>::CanBeArrowParameterDeclaration(
                    Self::expression_scope(this),
                )
            {
                return Self::ParseArrowParametersWithRest_ScopedList_Expression_ptr_void_ptr_ptr(
                    this,
                    &raw mut list,
                    &raw mut accumulation_scope,
                    variable_index,
                );
            }
            let expr_pos = Self::peek_position(this);
            expression = Self::internal_ParseAssignmentExpressionCoverGrammar_a2d0c(this);
            Self::ClassifyArrowParameter(this, &raw mut accumulation_scope, expr_pos, expression);
            if ExpressionScope::<ParserTypes_Parser, Parser>::CanBeArrowParameterDeclaration(Self::expression_scope(
                this,
            )) {
                variable_index = ExpressionScope::<ParserTypes_Parser, Parser>::SetInitializers(
                    Self::expression_scope(this),
                    variable_index,
                    Self::peek_position(this),
                );
            }
            ScopedList::<*mut Expression, *mut rt::c_void>::Add(&raw mut list, expression);
            if !Self::Check(this, Token::kComma) {
                break;
            }
            if ExpressionScope::<ParserTypes_Parser, Parser>::CanBeArrowParameterDeclaration(Self::expression_scope(
                this,
            )) && Self::peek(this) == Token::kRightParen
                && Self::PeekAhead(this) == Token::kArrow
            {
                // a trailing comma is allowed at the end of an arrow parameter list
                break;
            }
            // Pass on the 'set_next_function_is_likely_called' flag if we have
            // several function literals separated by comma.
            if Self::peek(this) == Token::kFunction
                && ParserBase_FunctionState::<Parser, *mut BreakableStatement>::previous_function_was_likely_called(
                    (*this).function_state_,
                )
            {
                ParserBase_FunctionState::<Parser, *mut BreakableStatement>::set_next_function_is_likely_called(
                    (*this).function_state_,
                );
            }
        }
        // Return the single element if the list is empty. We need to do this because
        // callers of this function care about the type of the result if there was
        // only a single assignment expression. The preparser would lose this
        // information otherwise.
        if ScopedList::<*mut Expression, *mut rt::c_void>::length(&raw const list) == 1 {
            return expression;
        }
        Parser::ExpressionListToExpression(Self::impl_(this), &raw const list)
    }

    pub unsafe fn ParseArrowParametersWithRest_ScopedList_Expression_ptr_void_ptr_ptr(
        this: *mut Self,
        list: *mut ScopedList<*mut Expression, *mut rt::c_void>,
        accumulation_scope: *mut AccumulationScope<ParserTypes_Parser, Parser>,
        seen_variables: i32,
    ) -> *mut Expression {
        Self::Consume(this, Token::kEllipsis);
        let ellipsis = *Scanner::location(Self::scanner(this));
        let pattern_pos = Self::peek_position(this);
        let pattern = Self::internal_ParseBindingPattern_5657b(this);
        if !(*pattern).base.IsFailureExpression() {
            Self::ClassifyArrowParameter(this, accumulation_scope, pattern_pos, pattern);
        }
        ExpressionScope::<ParserTypes_Parser, Parser>::RecordNonSimpleParameter(Self::expression_scope(this));
        if Self::peek(this) == Token::kAssign {
            Self::internal_ReportMessage_MessageTemplate_1241_bfab2(this, message_template::kRestDefaultInitializer);
        } else if Self::peek(this) == Token::kComma {
            Self::internal_ReportMessage_MessageTemplate_1241_bfab2(this, message_template::kParamAfterRest);
        }
        if Self::has_error(this) {
            AccumulationScope::<ParserTypes_Parser, Parser>::internal_ValidateDeclaration_64abc(accumulation_scope);
            return Parser::FailureExpression(Self::impl_(this));
        }
        let spread =
            AstNodeFactory::NewSpread(Self::factory(this), pattern, ellipsis.beg_pos, pattern_pos) as *mut Expression;
        ExpressionScope::<ParserTypes_Parser, Parser>::SetInitializers(
            Self::expression_scope(this),
            seen_variables,
            Self::peek_position(this),
        );
        // 'x, y, ...z' in CoverParenthesizedExpressionAndArrowParameterList only
        // as the formal parameters of'(x, y, ...z) => foo', and is not itself a
        // valid expression.
        if Self::peek(this) != Token::kRightParen || Self::PeekAhead(this) != Token::kArrow {
            Parser::ReportUnexpectedTokenAt(
                Self::impl_(this),
                ellipsis,
                Token::kEllipsis,
                message_template::kUnexpectedToken,
            );
            return Parser::FailureExpression(Self::impl_(this));
        }
        ScopedList::<*mut Expression, *mut rt::c_void>::Add(list, spread);
        Parser::ExpressionListToExpression(Self::impl_(this), list)
    }

    pub unsafe fn internal_ParseArrayLiteral_4edbd(this: *mut Self) -> *mut Expression {
        // ArrayLiteral ::
        //   '[' Expression? (',' Expression?)* ']'

        let pos = Self::peek_position(this);
        let mut values = ScopedList::<*mut Expression, *mut rt::c_void>::new(Self::pointer_buffer(this));
        let _values = rt::guard(&raw mut values);
        let mut first_spread_index: i32 = -1;
        Self::Consume(this, Token::kLeftBracket);
        let mut accumulation_scope = AccumulationScope::<ParserTypes_Parser, Parser>::new(Self::expression_scope(this));
        let _accumulation_scope = rt::guard(&raw mut accumulation_scope);
        while !Self::Check(this, Token::kRightBracket) {
            let elem: *mut Expression;
            if Self::peek(this) == Token::kComma {
                elem = AstNodeFactory::NewTheHoleLiteral(Self::factory(this)) as *mut Expression;
            } else if Self::Check(this, Token::kEllipsis) {
                let start_pos = Self::position(this);
                let expr_pos = Self::peek_position(this);
                let argument = Self::ParsePossibleDestructuringSubPattern(this, &raw mut accumulation_scope);
                elem = AstNodeFactory::NewSpread(Self::factory(this), argument, start_pos, expr_pos) as *mut Expression;
                if first_spread_index < 0 {
                    first_spread_index = ScopedList::<*mut Expression, *mut rt::c_void>::length(&raw const values);
                }
                if (*argument).base.IsAssignment() {
                    ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordPatternError_Location_ref_MessageTemplate_574ae(Self::expression_scope(this), &Scanner_Location::new_i32(start_pos, Self::end_position(this)), message_template::kInvalidDestructuringTarget);
                }
                if Self::peek(this) == Token::kComma {
                    ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordPatternError_Location_ref_MessageTemplate_574ae(Self::expression_scope(this), &Scanner_Location::new_i32(start_pos, Self::end_position(this)), message_template::kElementAfterRest);
                }
            } else if Token::IsLiteral(Self::peek(this))
                && Scanner::HasImmediateCommaOrRightBracket(Self::scanner(this))
            {
                let begin = Self::peek_position(this);
                elem = Parser::ExpressionFromLiteral(Self::impl_(this), Self::Next(this), begin);
                ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordPatternError_Location_ref_MessageTemplate_574ae(Self::expression_scope(this), &Scanner_Location::new_i32(begin, Self::end_position(this)), message_template::kInvalidDestructuringTarget);
            } else {
                elem = Self::ParsePossibleDestructuringSubPattern(this, &raw mut accumulation_scope);
            }
            ScopedList::<*mut Expression, *mut rt::c_void>::Add(&raw mut values, elem);
            if Self::peek(this) != Token::kRightBracket {
                Self::internal_Expect_Value_7bf6b(this, Token::kComma);
                if (*elem).base.IsFailureExpression() {
                    return elem;
                }
            }
        }
        &raw mut (*AstNodeFactory::NewArrayLiteral(Self::factory(this), &raw const values, first_spread_index, pos))
            .base
            .base
            .base
    }

    pub unsafe fn internal_ParseProperty_ParsePropertyInfo_ptr_1e7de(
        this: *mut Self,
        prop_info: *mut ParserBase_Parser_ParsePropertyInfo,
    ) -> *mut Expression {
        if Self::Check(this, Token::kAsync) {
            let token = Self::peek(this);
            if (token != Token::kMul
                && ParserBase_Parser_ParsePropertyInfo::ParsePropertyKindFromToken(prop_info, token))
                || Scanner::HasLineTerminatorBeforeNext(Self::scanner(this))
            {
                (*prop_info).name = Parser::GetIdentifier(Self::impl_(this));
                Parser::PushLiteralName(Self::impl_(this), (*prop_info).name);
                return AstNodeFactory::NewStringLiteral(Self::factory(this), (*prop_info).name, Self::position(this))
                    as *mut Expression;
            }
            (*prop_info).function_flags = Flags::<u8, u8>::base_new_T_a7beb(parse_function_flag::kIsAsync);
            (*prop_info).kind = parse_property_kind::kMethod;
        }
        if Self::Check(this, Token::kMul) {
            Flags::<u8, u8>::base_op_or_assign_T_c7051(
                &raw mut (*prop_info).function_flags,
                parse_function_flag::kIsGenerator,
            );
            (*prop_info).kind = parse_property_kind::kMethod;
        }
        if (*prop_info).kind == parse_property_kind::kNotSet
            && base_IsInRange_T_T_T_20_971a3(Self::peek(this), Token::kGet, Token::kSet)
        {
            let token = Self::Next(this);
            if ParserBase_Parser_ParsePropertyInfo::ParsePropertyKindFromToken(prop_info, Self::peek(this)) {
                (*prop_info).name = Parser::GetIdentifier(Self::impl_(this));
                Parser::PushLiteralName(Self::impl_(this), (*prop_info).name);
                return AstNodeFactory::NewStringLiteral(Self::factory(this), (*prop_info).name, Self::position(this))
                    as *mut Expression;
            }
            if token == Token::kGet {
                (*prop_info).kind = parse_property_kind::kAccessorGetter;
            } else if token == Token::kSet {
                (*prop_info).kind = parse_property_kind::kAccessorSetter;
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
        let on_1 = Self::peek(this);
        let is_array_index: bool;
        match on_1 {
            Token::kPrivateName => {
                (*prop_info).is_private = true;
                is_array_index = false;
                Self::Consume(this, Token::kPrivateName);
                if (*prop_info).kind == parse_property_kind::kNotSet {
                    ParserBase_Parser_ParsePropertyInfo::ParsePropertyKindFromToken(prop_info, Self::peek(this));
                }
                (*prop_info).name = Parser::GetIdentifier(Self::impl_(this));
                if (*prop_info).position == parser_base_property_position::kObjectLiteral {
                    Self::internal_ReportUnexpectedToken_Value_e5b43(this, Token::kPrivateName);
                    (*prop_info).kind = parse_property_kind::kNotSet;
                    return Parser::FailureExpression(Self::impl_(this));
                }
            }
            Token::kString => {
                Self::Consume(this, Token::kString);
                (*prop_info).name = if Self::peek(this) == Token::kColon {
                    Parser::GetSymbol(Self::impl_(this))
                } else {
                    Parser::GetIdentifier(Self::impl_(this))
                };
                is_array_index = Parser::IsArrayIndex((*prop_info).name, &raw mut index);
            }
            Token::kSmi => {
                Self::Consume(this, Token::kSmi);
                index = Scanner::smi_value(Self::scanner(this));
                is_array_index = true;
                // Token::kSmi were scanned from their canonical representation.
                (*prop_info).name = Parser::GetSymbol(Self::impl_(this));
            }
            Token::kNumber => {
                Self::Consume(this, Token::kNumber);
                (*prop_info).name = Parser::GetNumberAsSymbol(Self::impl_(this));
                is_array_index = Parser::IsArrayIndex((*prop_info).name, &raw mut index);
            }
            Token::kBigInt => {
                Self::Consume(this, Token::kBigInt);
                (*prop_info).name = Parser::GetBigIntAsSymbol(Self::impl_(this));
                is_array_index = Parser::IsArrayIndex((*prop_info).name, &raw mut index);
            }
            Token::kLeftBracket => {
                (*prop_info).name = std::ptr::null::<AstRawString>();
                (*prop_info).is_computed_name = true;
                Self::Consume(this, Token::kLeftBracket);
                let _scope = rt::scoped(ParserBase_Parser_AcceptINScope::new(this, true));
                __Cr_optional_695cf::<AllowReindexScope, __optional_move_base_AllowReindexScope_0>::emplace_i32_ptr_0(
                    &raw mut (*prop_info).allow_reindex_scope,
                    &mut &raw mut (*this).max_drift_,
                );
                let expression = Self::internal_ParseAssignmentExpression_5f8e8(this);
                Self::internal_Expect_Value_7bf6b(this, Token::kRightBracket);
                if (*prop_info).kind == parse_property_kind::kNotSet {
                    ParserBase_Parser_ParsePropertyInfo::ParsePropertyKindFromToken(prop_info, Self::peek(this));
                }
                return expression;
            }
            _ => {
                if on_1 == Token::kEllipsis {
                    if (*prop_info).kind == parse_property_kind::kNotSet {
                        (*prop_info).name = std::ptr::null::<AstRawString>();
                        Self::Consume(this, Token::kEllipsis);
                        let start_pos = Self::peek_position(this);
                        let expression =
                            Self::ParsePossibleDestructuringSubPattern(this, (*prop_info).accumulation_scope);
                        (*prop_info).kind = parse_property_kind::kSpread;
                        if !Parser::IsIdentifier(expression) && !(*expression).base.IsProperty() {
                            if !(*prop_info).accumulation_scope.is_null() {
                                AccumulationScope::<ParserTypes_Parser, Parser>::internal_ValidateExpression_b8563(
                                    (*prop_info).accumulation_scope,
                                );
                            }
                            ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordDeclarationError_Location_ref_MessageTemplate_fad3f(Self::expression_scope(this), &Scanner_Location::new_i32(start_pos, Self::end_position(this)), message_template::kInvalidRestBindingPattern);
                            ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordPatternError_Location_ref_MessageTemplate_574ae(Self::expression_scope(this), &Scanner_Location::new_i32(start_pos, Self::end_position(this)), message_template::kInvalidRestAssignmentPattern);
                        }
                        if Self::peek(this) == Token::kComma {
                            ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordPatternError_Location_ref_MessageTemplate_574ae(Self::expression_scope(this), Scanner::location(Self::scanner(this)), message_template::kElementAfterRest);
                        }
                        return expression;
                    }
                }
                (*prop_info).name = Self::internal_ParsePropertyName_d3c38(this);
                is_array_index = false;
            }
        }
        if (*prop_info).kind == parse_property_kind::kNotSet {
            ParserBase_Parser_ParsePropertyInfo::ParsePropertyKindFromToken(prop_info, Self::peek(this));
        }
        Parser::PushLiteralName(Self::impl_(this), (*prop_info).name);
        (if is_array_index {
            AstNodeFactory::NewNumberLiteral(Self::factory(this), index as f64, pos)
        } else {
            AstNodeFactory::NewStringLiteral(Self::factory(this), (*prop_info).name, pos)
        }) as *mut Expression
    }

    #[inline(always)]
    pub unsafe fn VerifyCanHaveAutoAccessorOrThrow(
        this: *mut Self,
        prop_info: *mut ParserBase_Parser_ParsePropertyInfo,
        name_expression: *mut Expression,
        name_token_position: i32,
    ) -> bool {
        match (*prop_info).kind {
            parse_property_kind::kAssign
            | parse_property_kind::kClassField
            | parse_property_kind::kShorthandOrClassField
            | parse_property_kind::kNotSet => {
                (*prop_info).kind = parse_property_kind::kAutoAccessorClassField;
                true
            }
            _ => {
                Parser::ReportUnexpectedTokenAt(
                    Self::impl_(this),
                    Scanner_Location::new_i32(
                        name_token_position,
                        if (*name_expression).base.position() < name_token_position {
                            name_token_position
                        } else {
                            (*name_expression).base.position()
                        },
                    ),
                    Token::kAccessor,
                    message_template::kUnexpectedToken,
                );
                false
            }
        }
    }

    #[inline(always)]
    pub unsafe fn ParseCurrentSymbolAsClassFieldOrMethod(
        this: *mut Self,
        prop_info: *mut ParserBase_Parser_ParsePropertyInfo,
        name_expression: *mut *mut Expression,
    ) -> bool {
        if Self::peek(this) == Token::kLeftParen {
            (*prop_info).kind = parse_property_kind::kMethod;
            (*prop_info).name = Parser::GetIdentifier(Self::impl_(this));
            *name_expression =
                AstNodeFactory::NewStringLiteral(Self::factory(this), (*prop_info).name, Self::position(this))
                    as *mut Expression;
            return true;
        }
        if Self::peek(this) == Token::kAssign || Token::IsAutoSemicolon(Self::peek(this)) {
            (*prop_info).name = Parser::GetIdentifier(Self::impl_(this));
            *name_expression =
                AstNodeFactory::NewStringLiteral(Self::factory(this), (*prop_info).name, Self::position(this))
                    as *mut Expression;
            return true;
        }
        false
    }

    #[inline(always)]
    pub unsafe fn ParseAccessorPropertyOrAutoAccessors(
        this: *mut Self,
        prop_info: *mut ParserBase_Parser_ParsePropertyInfo,
        name_expression: *mut *mut Expression,
        name_token_position: *mut i32,
    ) -> bool {
        // accessor [no LineTerminator here] ClassElementName[?Yield, ?Await]
        // Initializer[~In, ?Yield, ?Await]opt ;
        Self::Consume(this, Token::kAccessor);
        *name_token_position = (*Scanner::peek_location(Self::scanner(this))).beg_pos;
        // Ordinary fields and methods named "accessor" allow a line terminator.
        if Self::ParseCurrentSymbolAsClassFieldOrMethod(this, prop_info, name_expression) {
            return true;
        }
        // If there is a line terminator here, it cannot be an auto-accessor.
        if Scanner::HasLineTerminatorBeforeNext(Self::scanner(this))
            || Scanner::literal_contains_escapes(Self::scanner(this))
        {
            (*prop_info).kind = parse_property_kind::kClassField;
            (*prop_info).name = Parser::GetIdentifier(Self::impl_(this));
            *name_expression =
                AstNodeFactory::NewStringLiteral(Self::factory(this), (*prop_info).name, Self::position(this))
                    as *mut Expression;
            return true;
        }
        *name_expression = Self::internal_ParseProperty_ParsePropertyInfo_ptr_1e7de(this, prop_info);
        Self::VerifyCanHaveAutoAccessorOrThrow(this, prop_info, *name_expression, *name_token_position)
    }

    pub unsafe fn internal_ParseClassPropertyDefinition_ClassInfo_ptr_ParsePropertyInfo_ptr_bool_0324d(
        this: *mut Self,
        class_info: *mut ParserBase_Parser_ClassInfo,
        prop_info: *mut ParserBase_Parser_ParsePropertyInfo,
        has_extends: bool,
    ) -> *mut ClassLiteralProperty {
        let next_info_id = Self::PeekNextInfoId(this);
        let name_token = Self::peek(this);
        let property_beg_pos = Self::peek_position(this);
        let mut name_token_position = property_beg_pos;
        let mut name_expression = std::ptr::null_mut::<Expression>();
        if name_token == Token::kStatic {
            Self::Consume(this, Token::kStatic);
            name_token_position = (*Scanner::peek_location(Self::scanner(this))).beg_pos;
            if !Self::ParseCurrentSymbolAsClassFieldOrMethod(this, prop_info, &raw mut name_expression) {
                (*prop_info).is_static = true;
                if (*v8_flags.p()).js_decorators.to_bool() && Self::peek(this) == Token::kAccessor {
                    if !Self::ParseAccessorPropertyOrAutoAccessors(
                        this,
                        prop_info,
                        &raw mut name_expression,
                        &raw mut name_token_position,
                    ) {
                        return std::ptr::null_mut::<ClassLiteralProperty>();
                    }
                } else {
                    name_expression = Self::internal_ParseProperty_ParsePropertyInfo_ptr_1e7de(this, prop_info);
                }
            }
        } else if (*v8_flags.p()).js_decorators.to_bool() && name_token == Token::kAccessor {
            if !Self::ParseAccessorPropertyOrAutoAccessors(
                this,
                prop_info,
                &raw mut name_expression,
                &raw mut name_token_position,
            ) {
                return std::ptr::null_mut::<ClassLiteralProperty>();
            }
        } else {
            name_expression = Self::internal_ParseProperty_ParsePropertyInfo_ptr_1e7de(this, prop_info);
        }
        match (*prop_info).kind {
            parse_property_kind::kAssign
            | parse_property_kind::kAutoAccessorClassField
            | parse_property_kind::kClassField
            | parse_property_kind::kShorthandOrClassField
            | parse_property_kind::kNotSet => {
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
                        && next_info_id != Self::PeekNextInfoId(this)
                        && !if (*prop_info).is_static {
                            ParserBase_Parser_ClassInfo::has_static_elements(class_info)
                        } else {
                            ParserBase_Parser_ClassInfo::has_instance_members(class_info)
                        }
                    {
                        Parser::ReindexComputedMemberName(Self::impl_(this), name_expression, __Cr_optional_695cf::<AllowReindexScope, __optional_move_base_AllowReindexScope_0>::__Cr_op_deref_6c06b(&raw mut (*prop_info).allow_reindex_scope));
                    }
                } else {
                    Self::CheckClassFieldName(this, (*prop_info).name, (*prop_info).is_static);
                }
                let value = Self::internal_ParseMemberInitializer_ClassInfo_ptr_i32_i32_bool_ea625(
                    this,
                    class_info,
                    property_beg_pos,
                    next_info_id,
                    (*prop_info).is_static,
                );
                Self::internal_ExpectSemicolon_5b45a(this);
                let result: *mut ClassLiteralProperty =
                    if (*prop_info).kind == parse_property_kind::kAutoAccessorClassField {
                        // Declare the auto-accessor synthetic getter and setter here where we
                        // have access to the property position in parsing and preparsing.
                        Parser::NewClassLiteralPropertyWithAccessorInfo(
                            Self::impl_(this),
                            Scope::AsClassScope(Self::scope(this)),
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
                        (*prop_info).kind = parse_property_kind::kClassField;
                        AstNodeFactory::NewClassLiteralProperty(
                            Self::factory(this),
                            name_expression,
                            value,
                            ClassLiteralProperty::FIELD,
                            (*prop_info).is_static,
                            (*prop_info).is_computed_name,
                            (*prop_info).is_private,
                        )
                    };
                Parser::SetFunctionNameFromPropertyName(
                    Self::impl_(this),
                    result as *mut LiteralProperty,
                    (*prop_info).name,
                    std::ptr::null::<AstRawString>(),
                );
                return result;
            }
            parse_property_kind::kMethod => {
                // MethodDefinition
                //    PropertyName '(' StrictFormalParameters ')' '{' FunctionBody '}'
                //    '*' PropertyName '(' StrictFormalParameters ')' '{' FunctionBody '}'
                //    async PropertyName '(' StrictFormalParameters ')'
                //        '{' FunctionBody '}'
                //    async '*' PropertyName '(' StrictFormalParameters ')'
                //        '{' FunctionBody '}'

                if !(*prop_info).is_computed_name {
                    Self::CheckClassMethodName(
                        this,
                        (*prop_info).name,
                        parse_property_kind::kMethod,
                        (*prop_info).function_flags,
                        (*prop_info).is_static,
                        &raw mut (*class_info).has_seen_constructor,
                    );
                }
                let mut kind = Self::MethodKindFor(this, (*prop_info).is_static, (*prop_info).function_flags);
                if !(*prop_info).is_static && Parser::IsConstructor(Self::impl_(this), (*prop_info).name) {
                    (*class_info).has_seen_constructor = true;
                    kind =
                        if has_extends { function_kind::kDerivedConstructor } else { function_kind::kBaseConstructor };
                }
                let value = Parser::ParseFunctionLiteral(
                    Self::impl_(this),
                    (*prop_info).name,
                    *Scanner::location(Self::scanner(this)),
                    kSkipFunctionNameCheck,
                    kind,
                    name_token_position,
                    function_syntax_kind::kAccessorOrMethod,
                    Self::language_mode(this),
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                ) as *mut Expression;
                let result = AstNodeFactory::NewClassLiteralProperty(
                    Self::factory(this),
                    name_expression,
                    value,
                    ClassLiteralProperty::METHOD,
                    (*prop_info).is_static,
                    (*prop_info).is_computed_name,
                    (*prop_info).is_private,
                );
                Parser::SetFunctionNameFromPropertyName(
                    Self::impl_(this),
                    result as *mut LiteralProperty,
                    (*prop_info).name,
                    std::ptr::null::<AstRawString>(),
                );
                return result;
            }
            parse_property_kind::kAccessorGetter | parse_property_kind::kAccessorSetter => {
                let is_get = (*prop_info).kind == parse_property_kind::kAccessorGetter;
                if !(*prop_info).is_computed_name {
                    Self::CheckClassMethodName(
                        this,
                        (*prop_info).name,
                        (*prop_info).kind,
                        Flags::<u8, u8>::base_new_T_a7beb(parse_function_flag::kIsNormal),
                        (*prop_info).is_static,
                        &raw mut (*class_info).has_seen_constructor,
                    );
                    // Make sure the name expression is a string since we need a Name for
                    // Runtime_DefineAccessorPropertyUnchecked and since we can determine
                    // this statically we can skip the extra runtime check.
                    name_expression = AstNodeFactory::NewStringLiteral(
                        Self::factory(this),
                        (*prop_info).name,
                        (*name_expression).base.position(),
                    ) as *mut Expression;
                }
                let mut kind: FunctionKind = if (*prop_info).is_static {
                    if is_get { function_kind::kStaticGetterFunction } else { function_kind::kStaticSetterFunction }
                } else if is_get {
                    function_kind::kGetterFunction
                } else {
                    function_kind::kSetterFunction
                };
                let value = Parser::ParseFunctionLiteral(
                    Self::impl_(this),
                    (*prop_info).name,
                    *Scanner::location(Self::scanner(this)),
                    kSkipFunctionNameCheck,
                    kind,
                    name_token_position,
                    function_syntax_kind::kAccessorOrMethod,
                    Self::language_mode(this),
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                );
                let property_kind: ClassLiteralProperty_Kind =
                    if is_get { ClassLiteralProperty::GETTER } else { ClassLiteralProperty::SETTER };
                let result = AstNodeFactory::NewClassLiteralProperty(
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
                Parser::SetFunctionNameFromPropertyName(
                    Self::impl_(this),
                    result as *mut LiteralProperty,
                    (*prop_info).name,
                    prefix,
                );
                return result;
            }
            parse_property_kind::kValue | parse_property_kind::kShorthand | parse_property_kind::kSpread => {
                Parser::ReportUnexpectedTokenAt(
                    Self::impl_(this),
                    Scanner_Location::new_i32(
                        name_token_position,
                        if (*name_expression).base.position() < name_token_position {
                            name_token_position
                        } else {
                            (*name_expression).base.position()
                        },
                    ),
                    name_token,
                    message_template::kUnexpectedToken,
                );
                return std::ptr::null_mut::<ClassLiteralProperty>();
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn internal_ParseMemberInitializer_ClassInfo_ptr_i32_i32_bool_ea625(
        this: *mut Self,
        class_info: *mut ParserBase_Parser_ClassInfo,
        beg_pos: i32,
        info_id: i32,
        is_static: bool,
    ) -> *mut Expression {
        let _body_parsing_scope =
            rt::scoped(ParserBase_FunctionParsingScope::<Parser, ParserTypes_Parser>::new(Self::impl_(this)));
        let initializer_scope: *mut DeclarationScope = if is_static {
            ParserBase_Parser_ClassInfo::EnsureStaticElementsScope::<
                FuncNameInferrer,
                AstNodeFactory,
                ParserTypes_Parser,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(class_info, this, beg_pos, info_id)
        } else {
            ParserBase_Parser_ClassInfo::EnsureInstanceMembersScope::<
                FuncNameInferrer,
                AstNodeFactory,
                ParserTypes_Parser,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(class_info, this, beg_pos, info_id)
        };
        if Self::Check(this, Token::kAssign) {
            rt::local!(initializer_state, ParserBase_FunctionState<Parser, *mut BreakableStatement>);
            ParserBase_FunctionState::<Parser, *mut BreakableStatement>::ctor(
                initializer_state,
                &raw mut (*this).function_state_,
                &raw mut (*this).scope_,
                initializer_scope,
            );
            let _initializer_state = rt::guard(initializer_state);
            let _scope = rt::scoped(ParserBase_Parser_AcceptINScope::new(this, true));
            let result = Self::internal_ParseAssignmentExpression_5f8e8(this);
            Scope::set_end_position(initializer_scope as *mut Scope, Self::end_position(this));
            return result;
        }
        Scope::set_end_position(initializer_scope as *mut Scope, Self::end_position(this));
        AstNodeFactory::NewUndefinedLiteral(Self::factory(this), kNoSourcePosition) as *mut Expression
    }

    pub unsafe fn internal_ParseClassStaticBlock_ClassInfo_ptr_a8e83(
        this: *mut Self,
        class_info: *mut ParserBase_Parser_ClassInfo,
    ) -> *mut Block {
        Self::Consume(this, Token::kStatic);
        let initializer_scope = ParserBase_Parser_ClassInfo::EnsureStaticElementsScope::<
            FuncNameInferrer,
            AstNodeFactory,
            ParserTypes_Parser,
            ParserFormalParameters,
            *mut BreakableStatement,
        >(class_info, this, Self::position(this), Self::PeekNextInfoId(this));
        rt::local!(initializer_state, ParserBase_FunctionState<Parser, *mut BreakableStatement>);
        ParserBase_FunctionState::<Parser, *mut BreakableStatement>::ctor(
            initializer_state,
            &raw mut (*this).function_state_,
            &raw mut (*this).scope_,
            initializer_scope,
        );
        let _initializer_state = rt::guard(initializer_state);
        let _body_parsing_scope =
            rt::scoped(ParserBase_FunctionParsingScope::<Parser, ParserTypes_Parser>::new(Self::impl_(this)));
        let _accept_in = rt::scoped(ParserBase_Parser_AcceptINScope::new(this, true));
        // Each static block has its own var and lexical scope, so make a new var
        // block scope instead of using the synthetic members initializer function
        // scope.
        let static_block_var_scope = Self::NewVarblockScope(this);
        let static_block = Self::internal_ParseBlock_ZoneList_const_AstRawString_ptr_ptr_Scope_ptr_5e542(
            this,
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            static_block_var_scope as *mut Scope,
        );
        Self::internal_CheckConflictingVarDeclarations_DeclarationScope_ptr_3517d(this, static_block_var_scope);
        Scope::set_end_position(initializer_scope as *mut Scope, Self::end_position(this));
        static_block
    }

    pub unsafe fn internal_ParseObjectPropertyDefinition_ParsePropertyInfo_ptr_bool_ptr_298fd(
        this: *mut Self,
        prop_info: *mut ParserBase_Parser_ParsePropertyInfo,
        has_seen_proto: *mut bool,
    ) -> *mut ObjectLiteralProperty {
        let name_token = Self::peek(this);
        let next_loc = *Scanner::peek_location(Self::scanner(this));
        let mut name_expression = Self::internal_ParseProperty_ParsePropertyInfo_ptr_1e7de(this, prop_info);
        let name = (*prop_info).name;
        let function_flags = (*prop_info).function_flags;
        match (*prop_info).kind {
            parse_property_kind::kSpread => {
                (*prop_info).is_computed_name = true;
                (*prop_info).is_rest = true;
                return AstNodeFactory::NewObjectLiteralProperty_Kind(
                    Self::factory(this),
                    AstNodeFactory::NewTheHoleLiteral(Self::factory(this)) as *mut Expression,
                    name_expression,
                    ObjectLiteralProperty::SPREAD,
                    true,
                );
            }
            parse_property_kind::kValue => {
                if !(*prop_info).is_computed_name
                    && Scanner::CurrentLiteralEquals_10(Self::scanner(this), c"__proto__".as_ptr() as *const [i8; 10])
                {
                    if *has_seen_proto {
                        ExpressionScope::<ParserTypes_Parser, Parser>::RecordExpressionError(
                            Self::expression_scope(this),
                            Scanner::location(Self::scanner(this)),
                            message_template::kDuplicateProto,
                        );
                    }
                    *has_seen_proto = true;
                }
                Self::Consume(this, Token::kColon);
                let mut value = Self::ParsePossibleDestructuringSubPattern(this, (*prop_info).accumulation_scope);
                let result = AstNodeFactory::NewObjectLiteralProperty(
                    Self::factory(this),
                    name_expression,
                    value,
                    (*prop_info).is_computed_name,
                );
                Parser::SetFunctionNameFromPropertyName_ObjectLiteralProperty_ptr(
                    Self::impl_(this),
                    result,
                    name,
                    std::ptr::null::<AstRawString>(),
                );
                return result;
            }
            parse_property_kind::kAssign
            | parse_property_kind::kShorthandOrClassField
            | parse_property_kind::kShorthand => {
                // PropertyDefinition
                //    IdentifierReference
                //    CoverInitializedName
                //
                // CoverInitializedName
                //    IdentifierReference Initializer?
                if !Self::internal_ClassifyPropertyIdentifier_Value_ParsePropertyInfo_ptr_9a198(
                    this, name_token, prop_info,
                ) {
                    return std::ptr::null_mut::<ObjectLiteralProperty>();
                }
                let lhs = Parser::ExpressionFromIdentifier(
                    Self::impl_(this),
                    name,
                    next_loc.beg_pos,
                    StrongAlias::<InferNameTag, bool>::base_new_T_68e01(true),
                ) as *mut Expression;
                if !Self::IsAssignableIdentifier(this, lhs) {
                    ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordPatternError_Location_ref_MessageTemplate_574ae(Self::expression_scope(this), &raw const next_loc, message_template::kStrictEvalArguments);
                }
                let value: *mut Expression;
                if Self::peek(this) == Token::kAssign {
                    Self::Consume(this, Token::kAssign);
                    {
                        let _scope = rt::scoped(ParserBase_Parser_AcceptINScope::new(this, true));
                        let rhs = Self::internal_ParseAssignmentExpression_5f8e8(this);
                        value = AstNodeFactory::NewAssignment(
                            Self::factory(this),
                            Token::kAssign,
                            lhs,
                            rhs,
                            kNoSourcePosition,
                        ) as *mut Expression;
                        Parser::SetFunctionNameFromIdentifierRef(Self::impl_(this), rhs, lhs);
                    }
                    ExpressionScope::<ParserTypes_Parser, Parser>::RecordExpressionError(
                        Self::expression_scope(this),
                        &Scanner_Location::new_i32(next_loc.beg_pos, Self::end_position(this)),
                        message_template::kInvalidCoverInitializedName,
                    );
                } else {
                    value = lhs;
                }
                let result = AstNodeFactory::NewObjectLiteralProperty_Kind(
                    Self::factory(this),
                    name_expression,
                    value,
                    ObjectLiteralProperty::COMPUTED,
                    false,
                );
                Parser::SetFunctionNameFromPropertyName_ObjectLiteralProperty_ptr(
                    Self::impl_(this),
                    result,
                    name,
                    std::ptr::null::<AstRawString>(),
                );
                return result;
            }
            parse_property_kind::kMethod => {
                // MethodDefinition
                //    PropertyName '(' StrictFormalParameters ')' '{' FunctionBody '}'
                //    '*' PropertyName '(' StrictFormalParameters ')' '{' FunctionBody '}'

                ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordPatternError_Location_ref_MessageTemplate_574ae(Self::expression_scope(this), &Scanner_Location::new_i32(next_loc.beg_pos, Self::end_position(this)), message_template::kInvalidDestructuringTarget);
                let mut block_state = __Cr_unique_ptr_BlockState_15746::new_157();
                let _block_state = rt::guard(&raw mut block_state);
                if !(*this).object_literal_scope_.is_null() {
                    __Cr_unique_ptr_BlockState_15746::reset_BlockState_ptr(
                        &raw mut block_state,
                        rt::new_at(
                            rt::operator_new(size_of::<ParserBase_BlockState<Parser>>())
                                as *mut ParserBase_BlockState<Parser>,
                            ParserBase_BlockState::<Parser>::new_Scope_ptr_ptr(
                                &raw mut (*this).scope_,
                                (*this).object_literal_scope_,
                            ),
                        ),
                    );
                }
                let kIsStatic = false;
                let kind = Self::MethodKindFor(this, kIsStatic, function_flags);
                let mut value = Parser::ParseFunctionLiteral(
                    Self::impl_(this),
                    name,
                    *Scanner::location(Self::scanner(this)),
                    kSkipFunctionNameCheck,
                    kind,
                    next_loc.beg_pos,
                    function_syntax_kind::kAccessorOrMethod,
                    Self::language_mode(this),
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                ) as *mut Expression;
                let result = AstNodeFactory::NewObjectLiteralProperty_Kind(
                    Self::factory(this),
                    name_expression,
                    value,
                    ObjectLiteralProperty::COMPUTED,
                    (*prop_info).is_computed_name,
                );
                Parser::SetFunctionNameFromPropertyName_ObjectLiteralProperty_ptr(
                    Self::impl_(this),
                    result,
                    name,
                    std::ptr::null::<AstRawString>(),
                );
                return result;
            }
            parse_property_kind::kAccessorGetter | parse_property_kind::kAccessorSetter => {
                let is_get = (*prop_info).kind == parse_property_kind::kAccessorGetter;
                ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordPatternError_Location_ref_MessageTemplate_574ae(Self::expression_scope(this), &Scanner_Location::new_i32(next_loc.beg_pos, Self::end_position(this)), message_template::kInvalidDestructuringTarget);
                if !(*prop_info).is_computed_name {
                    // Make sure the name expression is a string since we need a Name for
                    // Runtime_DefineAccessorPropertyUnchecked and since we can determine
                    // this statically we can skip the extra runtime check.
                    name_expression =
                        AstNodeFactory::NewStringLiteral(Self::factory(this), name, (*name_expression).base.position())
                            as *mut Expression;
                }
                let mut block_state = __Cr_unique_ptr_BlockState_15746::new_157();
                let _block_state_2 = rt::guard(&raw mut block_state);
                if !(*this).object_literal_scope_.is_null() {
                    __Cr_unique_ptr_BlockState_15746::reset_BlockState_ptr(
                        &raw mut block_state,
                        rt::new_at(
                            rt::operator_new(size_of::<ParserBase_BlockState<Parser>>())
                                as *mut ParserBase_BlockState<Parser>,
                            ParserBase_BlockState::<Parser>::new_Scope_ptr_ptr(
                                &raw mut (*this).scope_,
                                (*this).object_literal_scope_,
                            ),
                        ),
                    );
                }
                let kind: FunctionKind =
                    if is_get { function_kind::kGetterFunction } else { function_kind::kSetterFunction };
                let mut value = Parser::ParseFunctionLiteral(
                    Self::impl_(this),
                    name,
                    *Scanner::location(Self::scanner(this)),
                    kSkipFunctionNameCheck,
                    kind,
                    next_loc.beg_pos,
                    function_syntax_kind::kAccessorOrMethod,
                    Self::language_mode(this),
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                );
                let result = AstNodeFactory::NewObjectLiteralProperty_Kind(
                    Self::factory(this),
                    name_expression,
                    value as *mut Expression,
                    if is_get { ObjectLiteralProperty::GETTER } else { ObjectLiteralProperty::SETTER },
                    (*prop_info).is_computed_name,
                );
                let prefix: *const AstRawString = if is_get {
                    AstValueFactory::get_space_string(Self::ast_value_factory(this))
                } else {
                    AstValueFactory::set_space_string(Self::ast_value_factory(this))
                };
                Parser::SetFunctionNameFromPropertyName_ObjectLiteralProperty_ptr(
                    Self::impl_(this),
                    result,
                    name,
                    prefix,
                );
                return result;
            }
            parse_property_kind::kAutoAccessorClassField
            | parse_property_kind::kClassField
            | parse_property_kind::kNotSet => {
                Self::internal_ReportUnexpectedToken_Value_e5b43(this, Self::Next(this));
                return std::ptr::null_mut::<ObjectLiteralProperty>();
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn internal_ParseObjectLiteral_e1942(this: *mut Self) -> *mut Expression {
        // ObjectLiteral ::
        // '{' (PropertyDefinition (',' PropertyDefinition)* ','? )? '}'

        let pos = Self::peek_position(this);
        let mut properties = ScopedList::<*mut ObjectLiteralProperty, *mut rt::c_void>::new(Self::pointer_buffer(this));
        let _properties = rt::guard(&raw mut properties);
        let mut number_of_boilerplate_properties: i32 = 0;
        let mut has_computed_names = false;
        let mut has_rest_property = false;
        let mut has_seen_proto = false;
        Self::Consume(this, Token::kLeftBrace);
        let mut accumulation_scope = AccumulationScope::<ParserTypes_Parser, Parser>::new(Self::expression_scope(this));
        let _accumulation_scope = rt::guard(&raw mut accumulation_scope);
        // If methods appear inside the object literal, we'll enter this scope.
        let mut block_scope = Self::NewBlockScopeForObjectLiteral(this);
        Scope::set_start_position(block_scope, pos);
        let _object_literal_scope_state = rt::scoped(ParserBase_BlockState::<Parser>::new_Scope_ptr_ptr(
            &raw mut (*this).object_literal_scope_,
            block_scope,
        ));
        while !Self::Check(this, Token::kRightBrace) {
            let _fni_state = rt::scoped(FuncNameInferrer_State::new(&raw mut (*this).fni_));
            let mut prop_info = ParserBase_Parser_ParsePropertyInfo::new(this, &raw mut accumulation_scope);
            let _prop_info = rt::guard(&raw mut prop_info);
            prop_info.position = parser_base_property_position::kObjectLiteral;
            let property = Self::internal_ParseObjectPropertyDefinition_ParsePropertyInfo_ptr_bool_ptr_298fd(
                this,
                &raw mut prop_info,
                &raw mut has_seen_proto,
            );
            if Parser::IsNull::<ObjectLiteralProperty>(property) {
                return Parser::FailureExpression(Self::impl_(this));
            }
            if prop_info.is_computed_name {
                has_computed_names = true;
            }
            if prop_info.is_rest {
                has_rest_property = true;
            }
            if Parser::IsBoilerplateProperty(property) && !has_computed_names {
                // Count CONSTANT or COMPUTED properties to maintain the enumeration
                // order.
                number_of_boilerplate_properties = number_of_boilerplate_properties.wrapping_add(1);
            }
            ScopedList::<*mut ObjectLiteralProperty, *mut rt::c_void>::Add(&raw mut properties, property);
            if Self::peek(this) != Token::kRightBrace {
                Self::internal_Expect_Value_7bf6b(this, Token::kComma);
            }
            FuncNameInferrer::Infer(&raw mut (*this).fni_);
        }
        let mut home_object: *mut Variable = std::ptr::null_mut::<Variable>();
        if Scope::needs_home_object(block_scope) {
            home_object = Scope::DeclareHomeObjectVariable(block_scope, Self::ast_value_factory(this));
            Scope::set_end_position(block_scope, Self::end_position(this));
        } else {
            block_scope = Scope::FinalizeBlockScope(block_scope);
        }
        // In pattern rewriter, we rewrite rest property to call out to a
        // runtime function passing all the other properties as arguments to
        // this runtime function. Here, we make sure that the number of
        // properties is less than number of arguments allowed for a runtime
        // call.
        if has_rest_property
            && ScopedList::<*mut ObjectLiteralProperty, *mut rt::c_void>::length(&raw const properties)
                > Code::kMaxArguments
        {
            ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordPatternError_Location_ref_MessageTemplate_574ae(Self::expression_scope(this), &Scanner_Location::new_i32(pos, Self::position(this)), message_template::kTooManyArguments);
        }
        &raw mut (*Parser::InitializeObjectLiteral(
            Self::impl_(this),
            AstNodeFactory::NewObjectLiteral(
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

    pub unsafe fn ParseArguments_ScopedList_Expression_ptr_void_ptr_ptr(
        this: *mut Self,
        args: *mut ScopedList<*mut Expression, *mut rt::c_void>,
        has_spread: *mut bool,
        maybe_arrow: ParsingArrowHeadFlag,
    ) {
        // Arguments ::
        //   '(' (AssignmentExpression)*[','] ')'

        *has_spread = false;
        Self::Consume(this, Token::kLeftParen);
        let mut accumulation_scope = AccumulationScope::<ParserTypes_Parser, Parser>::new(Self::expression_scope(this));
        let _accumulation_scope = rt::guard(&raw mut accumulation_scope);
        let mut variable_index: i32 = 0;
        while Self::peek(this) != Token::kRightParen {
            let start_pos = Self::peek_position(this);
            let is_spread = Self::Check(this, Token::kEllipsis);
            let expr_pos = Self::peek_position(this);
            let _scope = rt::scoped(ParserBase_Parser_AcceptINScope::new(this, true));
            let mut argument = Self::internal_ParseAssignmentExpressionCoverGrammar_a2d0c(this);
            if maybe_arrow == kMaybeArrowHead {
                Self::ClassifyArrowParameter(this, &raw mut accumulation_scope, expr_pos, argument);
                if is_spread {
                    ExpressionScope::<ParserTypes_Parser, Parser>::RecordNonSimpleParameter(Self::expression_scope(
                        this,
                    ));
                    if (*argument).base.IsAssignment() {
                        ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordDeclarationError_Location_ref_MessageTemplate_fad3f(Self::expression_scope(this), Scanner::location(Self::scanner(this)), message_template::kRestDefaultInitializer);
                    }
                    if Self::peek(this) == Token::kComma {
                        ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordDeclarationError_Location_ref_MessageTemplate_fad3f(Self::expression_scope(this), Scanner::peek_location(Self::scanner(this)), message_template::kParamAfterRest);
                    }
                }
                variable_index = ExpressionScope::<ParserTypes_Parser, Parser>::SetInitializers(
                    Self::expression_scope(this),
                    variable_index,
                    Self::peek_position(this),
                );
            } else {
                AccumulationScope::<ParserTypes_Parser, Parser>::internal_ValidateExpression_b8563(
                    &raw mut accumulation_scope,
                );
            }
            if is_spread {
                *has_spread = true;
                argument =
                    AstNodeFactory::NewSpread(Self::factory(this), argument, start_pos, expr_pos) as *mut Expression;
            }
            ScopedList::<*mut Expression, *mut rt::c_void>::Add(args, argument);
            if !Self::Check(this, Token::kComma) {
                break;
            }
        }
        // receiver
        if ScopedList::<*mut Expression, *mut rt::c_void>::length(args).wrapping_add(1) > Code::kMaxArguments {
            Self::internal_ReportMessage_MessageTemplate_1241_bfab2(this, message_template::kTooManyArguments);
            return;
        }
        let location = *Scanner::location((*this).scanner_);
        if !Self::Check(this, Token::kRightParen) {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                Self::impl_(this) as *mut Self,
                location,
                message_template::kUnterminatedArgList,
            );
        }
    }

    pub unsafe fn internal_ParseConditionalChainAssignmentExpressionCoverGrammar_bool_ptr_fe8f0(
        this: *mut Self,
        else_found: *mut bool,
    ) -> *mut Expression {
        // AssignmentExpression ::
        //   ArrowFunction
        //   YieldExpression
        //   LeftHandSideExpression AssignmentOperator AssignmentExpression
        let lhs_beg_pos = Self::peek_position(this);
        if Self::peek(this) == Token::kYield && Self::is_generator(this) {
            *else_found = true;
            return Self::internal_ParseYieldExpression_f9207(this);
        }
        let _fni_state = rt::scoped(FuncNameInferrer_State::new(&raw mut (*this).fni_));
        let lhs_variable_index =
            ExpressionScope::<ParserTypes_Parser, Parser>::variable_list_length(Self::expression_scope(this));
        let expression = Self::internal_ParseLogicalExpression_05835(this);
        let op = Self::peek(this);
        if !Token::IsArrowOrAssignmentOp(op) {
            *else_found = op != Token::kConditional;
            return expression;
        }
        *else_found = true;
        Self::ParseAssignmentExpressionCoverGrammarContinuation(this, lhs_beg_pos, lhs_variable_index, expression)
    }

    /// Precedence = 2
    pub unsafe fn internal_ParseAssignmentExpressionCoverGrammar_a2d0c(this: *mut Self) -> *mut Expression {
        // AssignmentExpression ::
        //   ConditionalExpression
        //   ArrowFunction
        //   YieldExpression
        //   LeftHandSideExpression AssignmentOperator AssignmentExpression
        let lhs_beg_pos = Self::peek_position(this);
        if Self::peek(this) == Token::kYield && Self::is_generator(this) {
            return Self::internal_ParseYieldExpression_f9207(this);
        }
        let _fni_state = rt::scoped(FuncNameInferrer_State::new(&raw mut (*this).fni_));
        let lhs_variable_index =
            ExpressionScope::<ParserTypes_Parser, Parser>::variable_list_length(Self::expression_scope(this));
        let expression = Self::internal_ParseConditionalExpression_a8eeb(this);
        let op = Self::peek(this);
        if !Token::IsArrowOrAssignmentOp(op) {
            return expression;
        }
        Self::ParseAssignmentExpressionCoverGrammarContinuation(this, lhs_beg_pos, lhs_variable_index, expression)
    }

    /// Precedence = 2
    pub unsafe fn ParseAssignmentExpressionCoverGrammarContinuation(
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
        if op == Token::kArrow {
            let loc = Scanner_Location::new_i32(lhs_beg_pos, Self::end_position(this));
            if !Parser::IsIdentifier(expression) && !(*expression).is_parenthesized() {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                    Self::impl_(this) as *mut Self,
                    Scanner_Location::new_i32(
                        if (*expression).base.position() == kNoSourcePosition {
                            lhs_beg_pos
                        } else {
                            (*expression).base.position()
                        },
                        Self::position(this),
                    ),
                    message_template::kMalformedArrowFunParamList,
                );
                return Parser::FailureExpression(Self::impl_(this));
            }
            let scope = (*this).next_arrow_function_info_.scope;
            let function_literal_id = (*this).next_arrow_function_info_.function_literal_id;
            Scope::set_start_position(scope as *mut Scope, lhs_beg_pos);
            rt::local!(parameters, ParserFormalParameters);
            ParserFormalParameters::ctor(parameters, scope);
            ParserFormalParameters::set_strict_parameter_error(
                parameters,
                &raw const (*this).next_arrow_function_info_.strict_parameter_error_location,
                (*this).next_arrow_function_info_.strict_parameter_error_message,
            );
            (*parameters).base.is_simple = DeclarationScope::has_simple_parameters(scope);
            let could_be_immediately_invoked = (*this).next_arrow_function_info_.could_be_immediately_invoked;
            ParserBase_NextArrowFunctionInfo::<Parser>::Reset(&raw mut (*this).next_arrow_function_info_);
            Parser::DeclareArrowFunctionFormalParameters(Self::impl_(this), parameters, expression, &raw const loc);
            // function_literal_id was reserved for the arrow function, but not actaully
            // allocated. This comparison allocates a function literal id for the arrow
            // function, and checks whether it's still the function id we wanted. If
            // not, we'll reindex the arrow function formal parameters to shift them all
            // 1 down to make space for the arrow function.
            if function_literal_id != Self::GetNextInfoId(this) {
                let mut dummy_scope = AllowReindexScope::new(std::ptr::null_mut::<i32>());
                let _dummy_scope = rt::guard(&raw mut dummy_scope);
                Parser::ReindexArrowFunctionFormalParameters(Self::impl_(this), parameters, &raw const dummy_scope);
            }
            expression =
                Self::ParseArrowFunctionLiteral(this, parameters, function_literal_id, could_be_immediately_invoked);
            return expression;
        }
        if Self::IsAssignableIdentifier(Self::impl_(this) as *mut Self, expression) {
            if (*expression).is_parenthesized() {
                ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordDeclarationError_Location_ref_MessageTemplate_fad3f(Self::expression_scope(this), &Scanner_Location::new_i32(lhs_beg_pos, Self::end_position(this)), message_template::kInvalidDestructuringTarget);
            }
            ExpressionScope::<ParserTypes_Parser, Parser>::MarkIdentifierAsAssigned(Self::expression_scope(this));
        } else if (*expression).base.IsProperty() {
            ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordDeclarationError_Location_ref_MessageTemplate_fad3f(Self::expression_scope(this), &Scanner_Location::new_i32(lhs_beg_pos, Self::end_position(this)), message_template::kInvalidPropertyBindingPattern);
            ExpressionScope::<ParserTypes_Parser, Parser>::internal_ValidateAsExpression_75689(Self::expression_scope(
                this,
            ));
            ExpressionScope::<ParserTypes_Parser, Parser>::DiscardVariablesSince::<
                FuncNameInferrer,
                AstNodeFactory,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(Self::expression_scope(this), lhs_variable_index);
        } else if Expression::IsPattern(expression) && op == Token::kAssign {
            // Destructuring assignmment.
            if (*expression).is_parenthesized() {
                let loc = Scanner_Location::new_i32(lhs_beg_pos, Self::end_position(this));
                if ExpressionScope::<ParserTypes_Parser, Parser>::IsCertainlyDeclaration(Self::expression_scope(this)) {
                    Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                        Self::impl_(this) as *mut Self,
                        loc,
                        message_template::kInvalidDestructuringTarget,
                    );
                } else {
                    // Syntax Error if LHS is neither object literal nor an array literal
                    // (Parenthesized literals are
                    // CoverParenthesizedExpressionAndArrowParameterList).
                    // https://tc39.es/ecma262/#sec-assignment-operators-static-semantics-early-errors
                    Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                        Self::impl_(this) as *mut Self,
                        loc,
                        message_template::kInvalidLhsInAssignment,
                    );
                }
            }
            ExpressionScope::<ParserTypes_Parser, Parser>::ValidateAsPattern(
                Self::expression_scope(this),
                expression,
                lhs_beg_pos,
                Self::end_position(this),
                lhs_variable_index,
            );
        } else {
            ExpressionScope::<ParserTypes_Parser, Parser>::internal_ValidateAsExpression_75689(Self::expression_scope(
                this,
            ));
            // For web compatibility reasons, throw early errors only for logical
            // assignment, not for regular assignment.
            let early_error = Token::IsLogicalAssignmentOp(op);
            expression = Self::RewriteInvalidReferenceExpression(
                this,
                expression,
                lhs_beg_pos,
                Self::end_position(this),
                message_template::kInvalidLhsInAssignment,
                early_error,
            );
        }
        Self::Consume(this, op);
        let op_position = Self::position(this);
        let right = Self::internal_ParseAssignmentExpression_5f8e8(this);
        // Anonymous function name inference applies to =, ||=, &&=, and ??=.
        if op == Token::kAssign || Token::IsLogicalAssignmentOp(op) {
            // Check if the right hand side is a call to avoid inferring a
            // name if we're dealing with "a = function(){...}();"-like
            // expression.
            if (*right).base.IsCall() || (*right).base.IsCallNew() {
                FuncNameInferrer::RemoveLastFunction(&raw mut (*this).fni_);
            } else {
                FuncNameInferrer::Infer(&raw mut (*this).fni_);
            }
            Parser::SetFunctionNameFromIdentifierRef(Self::impl_(this), right, expression);
        } else {
            FuncNameInferrer::RemoveLastFunction(&raw mut (*this).fni_);
        }
        if op == Token::kAssign {
            // We try to estimate the set of properties set by constructors. We define a
            // new property whenever there is an assignment to a property of 'this'. We
            // should probably only add properties if we haven't seen them before.
            // Otherwise we'll probably overestimate the number of properties.
            if Parser::IsThisProperty(expression) {
                ParserBase_FunctionState::<Parser, *mut BreakableStatement>::AddProperty((*this).function_state_);
            }
        } else {
            if Token::IsLogicalAssignmentOp(op) {
                Parser::CountUsage(Self::impl_(this), Isolate::kLogicalAssignment);
            }
            // Only initializers (i.e. no compound assignments) are allowed in patterns.
            ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordPatternError_Location_ref_MessageTemplate_574ae(Self::expression_scope(this), &Scanner_Location::new_i32(lhs_beg_pos, Self::end_position(this)), message_template::kInvalidDestructuringTarget);
        }
        AstNodeFactory::NewAssignment(Self::factory(this), op, expression, right, op_position) as *mut Expression
    }

    pub unsafe fn internal_ParseYieldExpression_f9207(this: *mut Self) -> *mut Expression {
        // YieldExpression ::
        //   'yield' ([no line terminator] '*'? AssignmentExpression)?
        let pos = Self::peek_position(this);
        ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordParameterInitializerError_Location_ref_MessageTemplate_95fd9(Self::expression_scope(this), Scanner::peek_location(Self::scanner(this)), message_template::kYieldInParameter);
        Self::Consume(this, Token::kYield);
        if Scanner::literal_contains_escapes(Self::scanner(this)) {
            Self::internal_ReportUnexpectedToken_Value_e5b43(Self::impl_(this) as *mut Self, Token::kEscapedKeyword);
        }
        Self::CheckStackOverflow(this);
        // The following initialization is necessary.
        let mut expression: *mut Expression = std::ptr::null_mut::<Expression>();
        let mut delegating = false; // yield*
        if !Scanner::HasLineTerminatorBeforeNext(Self::scanner(this)) {
            if Self::Check(this, Token::kMul) {
                delegating = true;
            }
            let on_1 = Self::peek(this);
            'switch: {
                if matches!(
                    on_1,
                    Token::kEos
                        | Token::kSemicolon
                        | Token::kRightBrace
                        | Token::kRightBracket
                        | Token::kRightParen
                        | Token::kColon
                        | Token::kComma
                        | Token::kIn
                ) {
                    // The above set of tokens is the complete set of tokens that can appear
                    // after an AssignmentExpression, and none of them can start an
                    // AssignmentExpression.  This allows us to avoid looking for an RHS for
                    // a regular yield, given only one look-ahead token.
                    if !delegating {
                        break 'switch;
                    }
                }
                expression = Self::internal_ParseAssignmentExpression_5f8e8(this);
            }
        }
        if delegating {
            let yieldstar = &raw mut (*AstNodeFactory::NewYieldStar(Self::factory(this), expression, pos)).base.base;
            Parser::RecordSuspendSourceRange(Self::impl_(this), yieldstar, Self::PositionAfterSemicolon(this));
            ParserBase_FunctionState::<Parser, *mut BreakableStatement>::AddSuspend((*this).function_state_);
            if IsAsyncGeneratorFunction(ParserBase_FunctionState::<Parser, *mut BreakableStatement>::kind(
                (*this).function_state_,
            )) {
                // return, iterator_close and delegated_iterator_output suspend ids.
                ParserBase_FunctionState::<Parser, *mut BreakableStatement>::AddSuspend((*this).function_state_);
                ParserBase_FunctionState::<Parser, *mut BreakableStatement>::AddSuspend((*this).function_state_);
                ParserBase_FunctionState::<Parser, *mut BreakableStatement>::AddSuspend((*this).function_state_);
            }
            return yieldstar;
        }
        // Hackily disambiguate o from o.next and o [Symbol.iterator]().
        // TODO(verwaest): Come up with a better solution.
        let yield_ = AstNodeFactory::NewYield(Self::factory(this), expression, pos, Suspend::kOnExceptionThrow)
            as *mut Expression;
        Parser::RecordSuspendSourceRange(Self::impl_(this), yield_, Self::PositionAfterSemicolon(this));
        ParserBase_FunctionState::<Parser, *mut BreakableStatement>::AddSuspend((*this).function_state_);
        yield_
    }

    /// Precedence = 3
    #[inline(always)]
    pub unsafe fn internal_ParseConditionalExpression_a8eeb(this: *mut Self) -> *mut Expression {
        // ConditionalExpression ::
        //   LogicalExpression
        //   LogicalExpression '?' AssignmentExpression ':' AssignmentExpression
        //
        let pos = Self::peek_position(this);
        let expression = Self::internal_ParseLogicalExpression_05835(this);
        if Self::peek(this) == Token::kConditional {
            Self::ParseConditionalChainExpression(this, expression, pos)
        } else {
            expression
        }
    }

    pub unsafe fn internal_ParseLogicalExpression_05835(this: *mut Self) -> *mut Expression {
        // LogicalExpression ::
        //   LogicalORExpression
        //   CoalesceExpression

        // Both LogicalORExpression and CoalesceExpression start with BitwiseOR.
        // Parse for binary expressions >= 6 (BitwiseOR);
        let mut expression = Self::internal_ParseBinaryExpression_i32_f8794(this, 6);
        if Self::peek(this) == Token::kAnd || Self::peek(this) == Token::kOr {
            // LogicalORExpression, pickup parsing where we left off.
            let prec1 = Token::Precedence(Self::peek(this), (*this).accept_IN_);
            expression = Self::ParseBinaryContinuation(this, expression, 4, prec1);
        } else if Self::peek(this) == Token::kNullish {
            expression = Self::ParseCoalesceExpression(this, expression);
        }
        expression
    }

    pub unsafe fn ParseCoalesceExpression(this: *mut Self, mut expression: *mut Expression) -> *mut Expression {
        // CoalesceExpression ::
        //   CoalesceExpressionHead ?? BitwiseORExpression
        //
        //   CoalesceExpressionHead ::
        //     CoalesceExpression
        //     BitwiseORExpression

        // We create a binary operation for the first nullish, otherwise collapse
        // into an nary expresion.
        let mut first_nullish = true;
        while Self::peek(this) == Token::kNullish {
            let mut right_range = SourceRange::new();
            let pos: i32;
            let y: *mut Expression;
            {
                let _right_range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut right_range));
                Self::Consume(this, Token::kNullish);
                pos = Self::peek_position(this);
                // Parse BitwiseOR or higher.
                y = Self::internal_ParseBinaryExpression_i32_f8794(this, 6);
            }
            if first_nullish {
                Parser::CountUsage(Self::impl_(this), Isolate::kNullishCoalescing);
                expression =
                    AstNodeFactory::NewBinaryOperation(Self::factory(this), Token::kNullish, expression, y, pos)
                        as *mut Expression;
                Parser::RecordBinaryOperationSourceRange(Self::impl_(this), expression, &raw const right_range);
                first_nullish = false;
            } else {
                Parser::CollapseNaryExpression(
                    Self::impl_(this),
                    &raw mut expression,
                    y,
                    Token::kNullish,
                    pos,
                    &raw const right_range,
                );
            }
        }
        expression
    }

    pub unsafe fn ParseConditionalChainExpression(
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
        let mut else_ranges_beg_pos = ZoneVector::<i32>::new(Self::zone(Self::impl_(this) as *const Self));
        loop {
            let mut then_range = SourceRange::new();
            let then_expression: *mut Expression = {
                let _range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut then_range));
                Self::Consume(this, Token::kConditional);
                // In parsing the first assignment expression in conditional
                // expressions we always accept the 'in' keyword; see ECMA-262,
                // section 11.12, page 58.
                let _scope = rt::scoped(ParserBase_Parser_AcceptINScope::new(this, true));
                Self::internal_ParseAssignmentExpression_5f8e8(this)
            };
            ZoneVector::<i32>::emplace_back_i32_ref(
                &raw mut else_ranges_beg_pos,
                &raw const (*Scanner::peek_location(Self::scanner(this))).beg_pos,
            );
            let condition_or_else_pos = Self::peek_position(this);
            let mut condition_or_else_range = SourceRange::new();
            let condition_or_else_expression: *mut Expression = {
                let _condition_or_else_range_scope =
                    rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut condition_or_else_range));
                Self::internal_Expect_Value_7bf6b(this, Token::kColon);
                Self::internal_ParseConditionalChainAssignmentExpression_bool_ptr_3dbdf(this, &raw mut else_found)
            };
            if else_found {
                else_expression = condition_or_else_expression;
                if Parser::IsNull::<Expression>(expr) {
                    // When we have a single conditional expression, we don't create a
                    // conditional chain expression. Instead, we just return a conditional
                    // expression.
                    let else_range = condition_or_else_range;
                    expr = AstNodeFactory::NewConditional(
                        Self::factory(this),
                        condition,
                        then_expression,
                        else_expression,
                        condition_pos,
                    ) as *mut Expression;
                    Parser::RecordConditionalSourceRange(
                        Self::impl_(this),
                        expr,
                        &raw const then_range,
                        &raw const else_range,
                    );
                    return expr;
                }
            }
            if Parser::IsNull::<Expression>(expr) {
                // For the first conditional expression, we create a conditional chain.
                expr = AstNodeFactory::NewConditionalChain(Self::factory(this), 1, condition_pos) as *mut Expression;
            }
            Parser::CollapseConditionalChain(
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
            ZoneVector::<i32>::begin(&raw mut else_ranges_beg_pos),
            ZoneVector::<i32>::end(&raw mut else_ranges_beg_pos),
        ) {
            Parser::AppendConditionalChainElse(
                Self::impl_(this),
                &raw mut expr,
                &SourceRange::new_i32(*else_range_beg_pos, end_pos),
            );
        }
        expr
    }

    /// Precedence >= 4
    pub unsafe fn ParseBinaryContinuation(
        this: *mut Self,
        mut x: *mut Expression,
        prec: i32,
        mut prec1: i32,
    ) -> *mut Expression {
        loop {
            // prec1 >= 4
            while Token::Precedence(Self::peek(this), (*this).accept_IN_) == prec1 {
                let mut right_range = SourceRange::new();
                let pos = Self::peek_position(this);
                let y: *mut Expression;
                let op: Token_Value;
                {
                    let _right_range_scope =
                        rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut right_range));
                    op = Self::Next(this);
                    let is_right_associative = op == Token::kExp;
                    let next_prec: i32 = if is_right_associative { prec1 } else { prec1.wrapping_add(1) };
                    y = Self::internal_ParseBinaryExpression_i32_f8794(this, next_prec);
                }
                // For now we distinguish between comparisons and other binary
                // operations.  (We could combine the two and get rid of this
                // code and AST node eventually.)
                if Token::IsCompareOp(op) {
                    // We have a comparison.
                    let mut cmp = op;
                    match op {
                        Token::kNotEq => {
                            cmp = Token::kEq;
                        }
                        Token::kNotEqStrict => {
                            cmp = Token::kEqStrict;
                        }
                        _ => {}
                    }
                    x = AstNodeFactory::NewCompareOperation(Self::factory(this), cmp, x, y, pos) as *mut Expression;
                    if cmp != op {
                        // The comparison was negated - add a kNot.
                        x = AstNodeFactory::NewUnaryOperation(Self::factory(this), Token::kNot, x, pos)
                            as *mut Expression;
                    }
                } else if !Parser::ShortcutLiteralBinaryExpression(Self::impl_(this), &raw mut x, y, op, pos)
                    && !Parser::CollapseNaryExpression(
                        Self::impl_(this),
                        &raw mut x,
                        y,
                        op,
                        pos,
                        &raw const right_range,
                    )
                {
                    // We have a "normal" binary operation.
                    x = AstNodeFactory::NewBinaryOperation(Self::factory(this), op, x, y, pos) as *mut Expression;
                    if op == Token::kOr || op == Token::kAnd {
                        Parser::RecordBinaryOperationSourceRange(Self::impl_(this), x, &raw const right_range);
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
    pub unsafe fn internal_ParseBinaryExpression_i32_f8794(this: *mut Self, prec: i32) -> *mut Expression {
        // "#foo in ShiftExpression" needs to be parsed separately, since private
        // identifiers are not valid PrimaryExpressions.
        if Self::peek(this) == Token::kPrivateName {
            let x = Self::internal_ParsePropertyOrPrivatePropertyName_bool_579a4(this, false);
            let prec1 = Token::Precedence(Self::peek(this), (*this).accept_IN_);
            if Self::peek(this) != Token::kIn || prec1 < prec {
                Self::internal_ReportUnexpectedToken_Value_e5b43(this, Token::kPrivateName);
                return Parser::FailureExpression(Self::impl_(this));
            }
            return Self::ParseBinaryContinuation(this, x, prec, prec1);
        }
        let x = Self::internal_ParseUnaryExpression_495f6(this);
        let prec1 = Token::Precedence(Self::peek(this), (*this).accept_IN_);
        if prec1 >= prec {
            return Self::ParseBinaryContinuation(this, x, prec, prec1);
        }
        x
    }

    pub unsafe fn internal_ParseUnaryOrPrefixExpression_e441b(this: *mut Self) -> *mut Expression {
        let op = Self::Next(this);
        let pos = Self::position(this);
        // Assume "! function ..." indicates the function is likely to be called.
        if op == Token::kNot && Self::peek(this) == Token::kFunction {
            ParserBase_FunctionState::<Parser, *mut BreakableStatement>::set_next_function_is_likely_called(
                (*this).function_state_,
            );
        }
        Self::CheckStackOverflow(this);
        let expression_position = Self::peek_position(this);
        let mut expression = Self::internal_ParseUnaryExpression_495f6(this);
        if Token::IsUnaryOp(op) {
            if op == Token::kDelete {
                if Parser::IsIdentifier(expression) && is_strict(Self::language_mode(this)) {
                    // "delete identifier" is a syntax error in strict mode.
                    Self::internal_ReportMessage_MessageTemplate_1241_bfab2(this, message_template::kStrictDelete);
                    return Parser::FailureExpression(Self::impl_(this));
                }
                if Parser::IsPrivateReference(expression) {
                    Self::internal_ReportMessage_MessageTemplate_1241_bfab2(
                        this,
                        message_template::kDeletePrivateField,
                    );
                    return Parser::FailureExpression(Self::impl_(this));
                }
            }
            if Self::peek(this) == Token::kExp {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                    Self::impl_(this) as *mut Self,
                    Scanner_Location::new_i32(pos, Self::peek_end_position(this)),
                    message_template::kUnexpectedTokenUnaryExponentiation,
                );
                return Parser::FailureExpression(Self::impl_(this));
            }
            // Allow the parser's implementation to rewrite the expression.
            return Parser::BuildUnaryExpression(Self::impl_(this), expression, op, pos);
        }
        if Self::IsValidReferenceExpression(this, expression) {
            if Parser::IsIdentifier(expression) {
                ExpressionScope::<ParserTypes_Parser, Parser>::MarkIdentifierAsAssigned(Self::expression_scope(this));
            }
        } else {
            ExpressionScope::<ParserTypes_Parser, Parser>::internal_ValidateAsExpression_75689(Self::expression_scope(
                this,
            ));
            let early_error = false;
            expression = Self::RewriteInvalidReferenceExpression(
                this,
                expression,
                expression_position,
                Self::end_position(this),
                message_template::kInvalidLhsInPrefixOp,
                early_error,
            );
        }
        // prefix
        AstNodeFactory::NewCountOperation(Self::factory(this), op, true, expression, Self::position(this))
            as *mut Expression
    }

    pub unsafe fn internal_ParseAwaitExpression_2d8a3(this: *mut Self) -> *mut Expression {
        if IsModule(ParserBase_FunctionState::<Parser, *mut BreakableStatement>::kind((*this).function_state_)) {
            Parser::CountUsage(Self::impl_(this), Isolate::kTopLevelAwait);
        }
        ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordParameterInitializerError_Location_ref_MessageTemplate_95fd9(Self::expression_scope(this), Scanner::peek_location(Self::scanner(this)), message_template::kAwaitExpressionFormalParameter);
        let await_pos = Self::peek_position(this);
        Self::Consume(this, Token::kAwait);
        if Scanner::literal_contains_escapes(Self::scanner(this)) {
            Self::internal_ReportUnexpectedToken_Value_e5b43(Self::impl_(this) as *mut Self, Token::kEscapedKeyword);
        }
        Self::CheckStackOverflow(this);
        let value = Self::internal_ParseUnaryExpression_495f6(this);
        // 'await' is a unary operator according to the spec, even though it's treated
        // specially in the parser.
        if Self::peek(this) == Token::kExp {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                Self::impl_(this) as *mut Self,
                Scanner_Location::new_i32(await_pos, Self::peek_end_position(this)),
                message_template::kUnexpectedTokenUnaryExponentiation,
            );
            return Parser::FailureExpression(Self::impl_(this));
        }
        let expr = &raw mut (*AstNodeFactory::NewAwait(Self::factory(this), value, await_pos)).base.base;
        ParserBase_FunctionState::<Parser, *mut BreakableStatement>::AddSuspend((*this).function_state_);
        Parser::RecordSuspendSourceRange(Self::impl_(this), expr, Self::PositionAfterSemicolon(this));
        expr
    }

    #[inline(always)]
    pub unsafe fn internal_ParseUnaryExpression_495f6(this: *mut Self) -> *mut Expression {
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
        if Token::IsUnaryOrCountOp(op) {
            return Self::internal_ParseUnaryOrPrefixExpression_e441b(this);
        }
        if Self::is_await_allowed(this) && op == Token::kAwait {
            return Self::internal_ParseAwaitExpression_2d8a3(this);
        }
        Self::internal_ParsePostfixExpression_4536c(this)
    }

    #[inline(always)]
    pub unsafe fn internal_ParsePostfixExpression_4536c(this: *mut Self) -> *mut Expression {
        // PostfixExpression ::
        //   LeftHandSideExpression ('++' | '--')?

        let lhs_beg_pos = Self::peek_position(this);
        let expression = Self::internal_ParseLeftHandSideExpression_f02ec(this);
        if !Token::IsCountOp(Self::peek(this)) || Scanner::HasLineTerminatorBeforeNext(Self::scanner(this)) {
            return expression;
        }
        Self::ParsePostfixContinuation(this, expression, lhs_beg_pos)
    }

    #[inline(never)]
    pub unsafe fn ParsePostfixContinuation(
        this: *mut Self,
        mut expression: *mut Expression,
        lhs_beg_pos: i32,
    ) -> *mut Expression {
        if !Self::IsValidReferenceExpression(this, expression) {
            ExpressionScope::<ParserTypes_Parser, Parser>::internal_ValidateAsExpression_75689(Self::expression_scope(
                this,
            ));
            let early_error = false;
            expression = Self::RewriteInvalidReferenceExpression(
                this,
                expression,
                lhs_beg_pos,
                Self::end_position(this),
                message_template::kInvalidLhsInPostfixOp,
                early_error,
            );
        }
        if Parser::IsIdentifier(expression) {
            ExpressionScope::<ParserTypes_Parser, Parser>::MarkIdentifierAsAssigned(Self::expression_scope(this));
        }
        let next = Self::Next(this);
        // postfix
        AstNodeFactory::NewCountOperation(Self::factory(this), next, false, expression, Self::position(this))
            as *mut Expression
    }

    #[inline(always)]
    pub unsafe fn internal_ParseLeftHandSideExpression_f02ec(this: *mut Self) -> *mut Expression {
        // LeftHandSideExpression ::
        //   (NewExpression | MemberExpression) ...

        let result = Self::internal_ParseMemberExpression_dcfb4(this);
        if !Token::IsPropertyOrCall(Self::peek(this)) {
            return result;
        }
        Self::ParseLeftHandSideContinuation(this, result)
    }

    pub unsafe fn ParseLeftHandSideContinuation(this: *mut Self, mut result: *mut Expression) -> *mut Expression {
        if Self::peek(this) == Token::kLeftParen
            && Parser::IsIdentifier(result)
            && Scanner::current_token(Self::scanner(this)) == Token::kAsync
            && !Scanner::HasLineTerminatorBeforeNext(Self::scanner(this))
        {
            let mut pos = Self::position(this);
            let mut args = ScopedList::<*mut Expression, *mut rt::c_void>::new(Self::pointer_buffer(this));
            let _args = rt::guard(&raw mut args);
            let mut has_spread = false;
            {
                rt::local!(maybe_arrow, ArrowHeadParsingScope<ParserTypes_Parser, Parser>);
                ArrowHeadParsingScope::<ParserTypes_Parser, Parser>::ctor(
                    maybe_arrow,
                    Self::impl_(this),
                    function_kind::kAsyncArrowFunction,
                    Self::PeekNextInfoId(this),
                );
                let _maybe_arrow = rt::guard(maybe_arrow);
                let mut scope_snapshot = Scope_Snapshot::new(Self::scope(this));
                let _scope_snapshot = rt::guard(&raw mut scope_snapshot);
                Self::ParseArguments_ScopedList_Expression_ptr_void_ptr_ptr(
                    this,
                    &raw mut args,
                    &raw mut has_spread,
                    kMaybeArrowHead,
                );
                if Self::peek(this) == Token::kArrow {
                    FuncNameInferrer::RemoveAsyncKeywordFromEnd(&raw mut (*this).fni_);
                    (*this).next_arrow_function_info_.scope =
                        ArrowHeadParsingScope::<ParserTypes_Parser, Parser>::internal_ValidateAndCreateScope_dd8ee(
                            maybe_arrow,
                        );
                    (*this).next_arrow_function_info_.function_literal_id =
                        ArrowHeadParsingScope::<ParserTypes_Parser, Parser>::function_literal_id(maybe_arrow);
                    Scope_Snapshot::Reparent(&raw mut scope_snapshot, (*this).next_arrow_function_info_.scope);
                } else {
                    result = &raw mut (*AstNodeFactory::NewCall(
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
                    ArrowHeadParsingScope::<ParserTypes_Parser, Parser>::internal_ValidateExpression_22840(maybe_arrow);
                    FuncNameInferrer::RemoveLastFunction(&raw mut (*this).fni_);
                }
            }
            if Self::peek(this) == Token::kArrow {
                ExpressionScope::<ParserTypes_Parser, Parser>::RemoveAsyncKeyword::<
                    FuncNameInferrer,
                    AstNodeFactory,
                    ParserFormalParameters,
                    *mut BreakableStatement,
                >(Self::expression_scope(this));
                // async () => ...
                if ScopedList::<*mut Expression, *mut rt::c_void>::length(&raw const args) == 0 {
                    return AstNodeFactory::NewEmptyParentheses(Self::factory(this), pos) as *mut Expression;
                }
                // async ( Arguments ) => ...
                result = Parser::ExpressionListToExpression(Self::impl_(this), &raw const args);
                Expression::mark_parenthesized(result);
                return result;
            }
            if !Token::IsPropertyOrCall(Self::peek(this)) {
                return result;
            }
        }
        let mut optional_chaining = false;
        let mut is_optional = false;
        let mut optional_link_begin: i32 = 0;
        loop {
            'next: {
                match Self::peek(this) {
                    Token::kQuestionPeriod => {
                        if is_optional {
                            Self::internal_ReportUnexpectedToken_Value_e5b43(this, Self::peek(this));
                            return Parser::FailureExpression(Self::impl_(this));
                        }
                        // Include the ?. in the source range position.
                        optional_link_begin = (*Scanner::peek_location(Self::scanner(this))).beg_pos;
                        Self::Consume(this, Token::kQuestionPeriod);
                        is_optional = true;
                        optional_chaining = true;
                        if Token::IsPropertyOrCall(Self::peek(this)) {
                            break 'next;
                        }
                        let mut pos = Self::position(this);
                        let key = Self::internal_ParsePropertyOrPrivatePropertyName_bool_579a4(this, true);
                        result = AstNodeFactory::NewProperty(Self::factory(this), result, key, pos, is_optional)
                            as *mut Expression;
                    }
                    // Property
                    Token::kLeftBracket => {
                        Self::Consume(this, Token::kLeftBracket);
                        let mut pos = Self::position(this);
                        let index = Self::internal_ParseExpression_691cd(this);
                        result = AstNodeFactory::NewProperty(Self::factory(this), result, index, pos, is_optional)
                            as *mut Expression;
                        Self::internal_Expect_Value_7bf6b(this, Token::kRightBracket);
                    }
                    // Property
                    Token::kPeriod => {
                        if is_optional {
                            Self::internal_ReportUnexpectedToken_Value_e5b43(this, Self::Next(this));
                            return Parser::FailureExpression(Self::impl_(this));
                        }
                        Self::Consume(this, Token::kPeriod);
                        let mut pos = Self::position(this);
                        let key = Self::internal_ParsePropertyOrPrivatePropertyName_bool_579a4(this, true);
                        result = AstNodeFactory::NewProperty(Self::factory(this), result, key, pos, is_optional)
                            as *mut Expression;
                    }
                    // Call
                    Token::kLeftParen => {
                        let pos: i32;
                        if Token::IsCallable(Scanner::current_token(Self::scanner(this))) {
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
                            if (*result).base.IsFunctionLiteral() {
                                FunctionLiteral::SetShouldEagerCompile(AstNode::AsFunctionLiteral(
                                    result as *mut AstNode,
                                ));
                            }
                        }
                        let mut has_spread = false;
                        let mut args = ScopedList::<*mut Expression, *mut rt::c_void>::new(Self::pointer_buffer(this));
                        let _args_2 = rt::guard(&raw mut args);
                        Self::ParseArguments_ScopedList_Expression_ptr_void_ptr_ptr(
                            this,
                            &raw mut args,
                            &raw mut has_spread,
                            kCertainlyNotArrowHead,
                        );
                        // Keep track of eval() calls since they disable all local variable
                        // optimizations.
                        // The calls that need special treatment are the
                        // direct eval calls. These calls are all of the form eval(...), with
                        // no explicit receiver.
                        // These calls are marked as potentially direct eval calls. Whether
                        // they are actually direct calls to eval is determined at run time.
                        let mut eval_scope_info_index: i32 = 0;
                        if Self::CheckPossibleEvalCall(this, result, is_optional, Self::scope(this)) {
                            eval_scope_info_index = Self::GetNextInfoId(this);
                            if !BitField_u32_11_20::base_is_valid_u32_68029::<{ BitField_u32_11_20::base_kMax_42a39 }>(
                                eval_scope_info_index.wrapping_add((*this).max_drift_) as u32,
                            ) {
                                Self::internal_ReportMessage_MessageTemplate_1241_bfab2(
                                    this,
                                    message_template::kTooManyEvals,
                                );
                                return Parser::FailureExpression(Self::impl_(this));
                            }
                        }
                        result = &raw mut (*AstNodeFactory::NewCall(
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
                        FuncNameInferrer::RemoveLastFunction(&raw mut (*this).fni_);
                    }
                    _ => {
                        // Template literals in/after an Optional Chain not supported:
                        if optional_chaining {
                            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                                Self::impl_(this) as *mut Self,
                                *Scanner::peek_location(Self::scanner(this)),
                                message_template::kOptionalChainingNoTemplate,
                            );
                            return Parser::FailureExpression(Self::impl_(this));
                        }
                        // Tagged Template
                        result = Self::ParseTemplateLiteral(this, result, Self::position(this), true);
                    }
                }
                if is_optional {
                    let chain_link_range = SourceRange::new_i32(optional_link_begin, Self::end_position(this));
                    Parser::RecordExpressionSourceRange(Self::impl_(this), result, &raw const chain_link_range);
                    is_optional = false;
                }
            }
            if !Token::IsPropertyOrCall(Self::peek(this)) {
                break;
            }
        }
        if optional_chaining {
            return AstNodeFactory::NewOptionalChain(Self::factory(this), result) as *mut Expression;
        }
        result
    }

    pub unsafe fn internal_ParseMemberWithPresentNewPrefixesExpression_7c554(this: *mut Self) -> *mut Expression {
        // NewExpression ::
        //   ('new')+ MemberExpression
        //
        // NewTarget ::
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
        Self::Consume(this, Token::kNew);
        let new_pos = Self::position(this);
        Self::CheckStackOverflow(this);
        let mut result: *mut Expression;
        if Self::peek(this) == Token::kImport {
            result = Self::internal_ParseImportExpressions_c139a(this);
            if (*result).base.IsImportCallExpression() {
                // new import() and new import.source() are never allowed.
                // new import().prop and new import.source().prop are not allowed as well.
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                    Self::impl_(this) as *mut Self,
                    *Scanner::location(Self::scanner(this)),
                    message_template::kImportCallNotNewExpression,
                );
                return Parser::FailureExpression(Self::impl_(this));
            }
            // import.meta is a valid MemberExpression.
            result = Self::ParseMemberExpressionContinuation(this, result);
        } else if Self::peek(this) == Token::kPeriod {
            result = Self::internal_ParseNewTargetExpression_ea809(this);
            return Self::ParseMemberExpressionContinuation(this, result);
        } else {
            result = Self::internal_ParseMemberExpression_dcfb4(this);
            if (*result).base.IsSuperCallReference() {
                // new super() is never allowed
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                    Self::impl_(this) as *mut Self,
                    *Scanner::location(Self::scanner(this)),
                    message_template::kUnexpectedSuper,
                );
                return Parser::FailureExpression(Self::impl_(this));
            }
        }
        if Self::peek(this) == Token::kLeftParen {
            // NewExpression with arguments.
            {
                let mut args = ScopedList::<*mut Expression, *mut rt::c_void>::new(Self::pointer_buffer(this));
                let _args = rt::guard(&raw mut args);
                let mut has_spread = false;
                Self::ParseArguments_ScopedList_Expression_ptr_void_ptr_ptr(
                    this,
                    &raw mut args,
                    &raw mut has_spread,
                    kCertainlyNotArrowHead,
                );
                result = &raw mut (*AstNodeFactory::NewCallNew(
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
            return Self::ParseMemberExpressionContinuation(this, result);
        }
        if Self::peek(this) == Token::kQuestionPeriod {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                Self::impl_(this) as *mut Self,
                *Scanner::peek_location(Self::scanner(this)),
                message_template::kOptionalChainingNoNew,
            );
            return Parser::FailureExpression(Self::impl_(this));
        }
        // NewExpression without arguments.
        let mut args = ScopedList::<*mut Expression, *mut rt::c_void>::new(Self::pointer_buffer(this));
        let _args_2 = rt::guard(&raw mut args);
        &raw mut (*AstNodeFactory::NewCallNew(Self::factory(this), result, &raw const args, new_pos, false)).base.base
    }

    pub unsafe fn internal_ParseFunctionExpression_51b81(this: *mut Self) -> *mut Expression {
        Self::Consume(this, Token::kFunction);
        let function_token_position = Self::position(this);
        let function_kind: FunctionKind = if Self::Check(this, Token::kMul) {
            function_kind::kGeneratorFunction
        } else {
            function_kind::kNormalFunction
        };
        let mut name: *const AstRawString = std::ptr::null::<AstRawString>();
        let is_strict_reserved_name = Token::IsStrictReservedWord(Self::peek(this));
        let mut function_name_location = Scanner_Location::invalid();
        let mut function_syntax_kind = function_syntax_kind::kAnonymousExpression;
        if Parser::ParsingDynamicFunctionDeclaration(Self::impl_(this)) {
            // We don't want dynamic functions to actually declare their name
            // "anonymous". We just want that name in the toString().
            Self::Consume(this, Token::kIdentifier);
        } else if Self::peek_any_identifier(this) {
            name = Self::internal_ParseIdentifier_FunctionKind_1c847(this, function_kind);
            function_name_location = *Scanner::location(Self::scanner(this));
            function_syntax_kind = function_syntax_kind::kNamedExpression;
        }
        let result = Parser::ParseFunctionLiteral(
            Self::impl_(this),
            name,
            function_name_location,
            if is_strict_reserved_name { kFunctionNameIsStrictReserved } else { kFunctionNameValidityUnknown },
            function_kind,
            function_token_position,
            function_syntax_kind,
            Self::language_mode(this),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
        );
        // TODO(verwaest): FailureFunctionLiteral?
        if Parser::IsNull::<FunctionLiteral>(result) {
            return Parser::FailureExpression(Self::impl_(this));
        }
        result as *mut Expression
    }

    #[inline(always)]
    pub unsafe fn internal_ParseMemberExpression_dcfb4(this: *mut Self) -> *mut Expression {
        // MemberExpression ::
        //   (PrimaryExpression | FunctionLiteral | ClassLiteral)
        //     ('[' Expression ']' | '.' Identifier | Arguments | TemplateLiteral)*
        //
        // CallExpression ::
        //   (SuperCall | ImportCall)
        //     ('[' Expression ']' | '.' Identifier | Arguments | TemplateLiteral)*
        //
        // The '[' Expression ']' and '.' Identifier parts are parsed by
        // ParseMemberExpressionContinuation, and everything preceeding it is merged
        // into ParsePrimaryExpression.

        // Parse the initial primary or function expression.
        let result = Self::internal_ParsePrimaryExpression_38cb4(this);
        Self::ParseMemberExpressionContinuation(this, result)
    }

    pub unsafe fn internal_ParseImportExpressions_c139a(this: *mut Self) -> *mut Expression {
        // ImportCall[Yield, Await] :
        //   import ( AssignmentExpression[+In, ?Yield, ?Await] )
        //   import . source ( AssignmentExpression[+In, ?Yield, ?Await] )
        //   import . defer ( AssignmentExpression[+In, ?Yield, ?Await] )
        //
        // ImportMeta : import . meta

        Self::Consume(this, Token::kImport);
        let pos = Self::position(this);
        let mut phase = module_import_phase::kEvaluation;
        // Distinguish import meta and import phase calls.
        if Self::Check(this, Token::kPeriod) {
            if (*v8_flags.p()).js_source_phase_imports.to_bool()
                && Self::CheckContextualKeyword(this, AstValueFactory::source_string(Self::ast_value_factory(this)))
            {
                phase = module_import_phase::kSource;
            } else if (*v8_flags.p()).js_defer_import_eval.to_bool()
                && Self::CheckContextualKeyword(this, AstValueFactory::defer_string(Self::ast_value_factory(this)))
            {
                phase = module_import_phase::kDefer;
            } else {
                Self::internal_ExpectContextualKeyword_AstRawString_ptr_i8_ptr_i32_1edcb(
                    this,
                    AstValueFactory::meta_string(Self::ast_value_factory(this)),
                    c"import.meta".as_ptr(),
                    pos,
                );
                if !Self::has_module_in_scope_chain(this) && !Self::IsParsingWhileDebugging(this) {
                    Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                        Self::impl_(this) as *mut Self,
                        *Scanner::location(Self::scanner(this)),
                        message_template::kImportMetaOutsideModule,
                    );
                    return Parser::FailureExpression(Self::impl_(this));
                }
                return Parser::ImportMetaExpression(Self::impl_(this), pos);
            }
        }
        if Self::peek(this) != Token::kLeftParen {
            if !(*Self::flags(this)).is_module() {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                    Self::impl_(this) as *mut Self,
                    *Scanner::location(Self::scanner(this)),
                    message_template::kImportOutsideModule,
                );
            } else {
                Self::internal_ReportUnexpectedToken_Value_e5b43(this, Self::Next(this));
            }
            return Parser::FailureExpression(Self::impl_(this));
        }
        Self::Consume(this, Token::kLeftParen);
        if Self::peek(this) == Token::kRightParen {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                Self::impl_(this) as *mut Self,
                *Scanner::location(Self::scanner(this)),
                message_template::kImportMissingSpecifier,
            );
            return Parser::FailureExpression(Self::impl_(this));
        }
        let _scope = rt::scoped(ParserBase_Parser_AcceptINScope::new(this, true));
        let specifier = Self::internal_ParseAssignmentExpression_5f8e8(this);
        // TODO(42204365): Enable import attributes with source phase import once
        // specified.
        if (*v8_flags.p()).harmony_import_attributes.to_bool()
            && phase != module_import_phase::kSource
            && Self::Check(this, Token::kComma)
        {
            if Self::Check(this, Token::kRightParen) {
                // A trailing comma allowed after the specifier.
                return AstNodeFactory::NewImportCallExpression(Self::factory(this), specifier, phase, pos)
                    as *mut Expression;
            } else {
                let import_options = Self::internal_ParseAssignmentExpression_5f8e8(this);
                // A trailing comma is allowed after the import
                // attributes.
                Self::Check(this, Token::kComma);
                Self::internal_Expect_Value_7bf6b(this, Token::kRightParen);
                return AstNodeFactory::NewImportCallExpression_Expression_ptr(
                    Self::factory(this),
                    specifier,
                    phase,
                    import_options,
                    pos,
                ) as *mut Expression;
            }
        }
        Self::internal_Expect_Value_7bf6b(this, Token::kRightParen);
        AstNodeFactory::NewImportCallExpression(Self::factory(this), specifier, phase, pos) as *mut Expression
    }

    pub unsafe fn internal_ParseSuperExpression_617c3(this: *mut Self) -> *mut Expression {
        Self::Consume(this, Token::kSuper);
        let pos = Self::position(this);
        let scope = Self::GetReceiverScope(this);
        let kind = DeclarationScope::function_kind(scope);
        if IsConciseMethod(kind) || IsAccessorFunction(kind) || IsClassConstructor(kind) {
            if Token::IsProperty(Self::peek(this)) {
                if Self::peek(this) == Token::kPeriod && Self::PeekAhead(this) == Token::kPrivateName {
                    Self::Consume(this, Token::kPeriod);
                    Self::Consume(this, Token::kPrivateName);
                    Self::internal_ReportMessage_MessageTemplate_1241_bfab2(
                        Self::impl_(this) as *mut Self,
                        message_template::kUnexpectedPrivateField,
                    );
                    return Parser::FailureExpression(Self::impl_(this));
                }
                DeclarationScope::RecordSuperPropertyUsage(scope);
                Self::UseThis(this);
                return Parser::NewSuperPropertyReference(Self::impl_(this), pos);
            }
            if Self::peek(this) == Token::kQuestionPeriod {
                Self::Consume(this, Token::kQuestionPeriod);
                Self::internal_ReportMessage_MessageTemplate_1241_bfab2(
                    Self::impl_(this) as *mut Self,
                    message_template::kOptionalChainingNoSuper,
                );
                return Parser::FailureExpression(Self::impl_(this));
            }
            // super() is only allowed in derived constructor. new super() is never
            // allowed; it's reported as an error by
            // ParseMemberWithPresentNewPrefixesExpression.
            if Self::peek(this) == Token::kLeftParen
                && (IsDerivedConstructor(kind)
                    || Scope::from_scope_info(Scope::GetClosureScope(Self::scope(this)) as *const Scope))
            {
                // TODO(rossberg): This might not be the correct FunctionState for the
                // method here.
                ExpressionScope::<ParserTypes_Parser, Parser>::RecordThisUse(Self::expression_scope(this));
                Self::UseThis(this);
                return Parser::NewSuperCallReference(Self::impl_(this), pos) as *mut Expression;
            }
        } else if Scope::from_scope_info(Scope::GetClosureScope(Self::scope(this)) as *const Scope) {
            if Token::IsProperty(Self::peek(this)) {
                return Parser::NewSuperPropertyReference(Self::impl_(this), pos);
            }
            if Self::peek(this) == Token::kLeftParen {
                return Parser::NewSuperCallReference(Self::impl_(this), pos) as *mut Expression;
            }
        }
        Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
            Self::impl_(this) as *mut Self,
            *Scanner::location(Self::scanner(this)),
            message_template::kUnexpectedSuper,
        );
        Parser::FailureExpression(Self::impl_(this))
    }

    pub unsafe fn internal_ParseNewTargetExpression_ea809(this: *mut Self) -> *mut Expression {
        let pos = Self::position(this);
        Self::Consume(this, Token::kPeriod);
        Self::internal_ExpectContextualKeyword_AstRawString_ptr_i8_ptr_i32_1edcb(
            this,
            AstValueFactory::target_string(Self::ast_value_factory(this)),
            c"new.target".as_ptr(),
            pos,
        );
        if !Scope::is_function_scope(Self::GetReceiverScope(this) as *const Scope)
            && !Scope::from_scope_info(Scope::GetClosureScope(Self::scope(this)) as *const Scope)
        {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                Self::impl_(this) as *mut Self,
                *Scanner::location(Self::scanner(this)),
                message_template::kUnexpectedNewTarget,
            );
            return Parser::FailureExpression(Self::impl_(this));
        }
        Parser::NewTargetExpression(Self::impl_(this), pos)
    }

    pub unsafe fn DoParseMemberExpressionContinuation(
        this: *mut Self,
        mut expression: *mut Expression,
    ) -> *mut Expression {
        // Parses this part of MemberExpression:
        // ('[' Expression ']' | '.' Identifier | TemplateLiteral)*
        loop {
            match Self::peek(this) {
                Token::kLeftBracket => {
                    Self::Consume(this, Token::kLeftBracket);
                    let mut pos = Self::position(this);
                    let index = Self::internal_ParseExpression_691cd(this);
                    expression = AstNodeFactory::NewProperty(Self::factory(this), expression, index, pos, false)
                        as *mut Expression;
                    Parser::PushPropertyName(Self::impl_(this), index);
                    Self::internal_Expect_Value_7bf6b(this, Token::kRightBracket);
                }
                Token::kPeriod => {
                    Self::Consume(this, Token::kPeriod);
                    let mut pos = Self::peek_position(this);
                    let key = Self::internal_ParsePropertyOrPrivatePropertyName_bool_579a4(this, true);
                    expression = AstNodeFactory::NewProperty(Self::factory(this), expression, key, pos, false)
                        as *mut Expression;
                }
                _ => {
                    let pos: i32;
                    if Scanner::current_token(Self::scanner(this)) == Token::kIdentifier {
                        pos = Self::position(this);
                    } else {
                        pos = Self::peek_position(this);
                        if (*expression).base.IsFunctionLiteral() {
                            // If the tag function looks like an IIFE, set_parenthesized() to
                            // force eager compilation.
                            FunctionLiteral::SetShouldEagerCompile(AstNode::AsFunctionLiteral(
                                expression as *mut AstNode,
                            ));
                        }
                    }
                    expression = Self::ParseTemplateLiteral(this, expression, pos, true);
                }
            }
            if !Token::IsMember(Self::peek(this)) {
                break;
            }
        }
        expression
    }

    #[inline(always)]
    pub unsafe fn ParseFormalParameter(this: *mut Self, parameters: *mut ParserFormalParameters) {
        // FormalParameter[Yield,GeneratorParameter] :
        //   BindingElement[?Yield, ?GeneratorParameter]
        let _fni_state = rt::scoped(FuncNameInferrer_State::new(&raw mut (*this).fni_));
        let pos = Self::peek_position(this);
        let mut declaration_it = ThreadedListBase_Declaration_EmptyBase::end(Scope::declarations(Self::scope(this)));
        let pattern = Self::internal_ParseBindingPattern_5657b(this);
        if Parser::IsIdentifier(pattern) {
            Self::ClassifyParameter(this, Parser::AsIdentifier(pattern), pos, Self::end_position(this));
        } else {
            (*parameters).base.is_simple = false;
        }
        let mut initializer: *mut Expression = std::ptr::null_mut::<Expression>();
        if Self::Check(this, Token::kAssign) {
            (*parameters).base.is_simple = false;
            if (*parameters).base.has_rest {
                Self::internal_ReportMessage_MessageTemplate_1241_bfab2(
                    this,
                    message_template::kRestDefaultInitializer,
                );
                return;
            }
            let _accept_in_scope = rt::scoped(ParserBase_Parser_AcceptINScope::new(this, true));
            initializer = Self::internal_ParseAssignmentExpression_5f8e8(this);
            Parser::SetFunctionNameFromIdentifierRef(Self::impl_(this), initializer, pattern);
        }
        let declaration_end = ThreadedListBase_Declaration_EmptyBase::end(Scope::declarations(Self::scope(this)));
        let initializer_end = Self::end_position(this);
        while !declaration_it.op_eq(declaration_end) {
            Variable::set_initializer_position(
                Declaration::var(ThreadedListBase_Declaration_EmptyBase_Iterator_::op_arrow(&raw mut declaration_it)),
                initializer_end,
            );
            ThreadedListBase_Declaration_EmptyBase_Iterator_::base_op_inc_7d594(&raw mut declaration_it);
        }
        Parser::AddFormalParameter(
            Self::impl_(this),
            parameters,
            pattern,
            initializer,
            Self::end_position(this),
            (*parameters).base.has_rest,
        );
    }

    pub unsafe fn ParseFormalParameterList(this: *mut Self, parameters: *mut ParserFormalParameters) {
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
        let _scope = rt::scoped(ParserBase_ParameterParsingScope::<Parser, ParserFormalParameters>::new(
            Self::impl_(this),
            parameters,
        ));
        if Self::peek(this) != Token::kRightParen {
            loop {
                (*parameters).base.has_rest = Self::Check(this, Token::kEllipsis);
                Self::ParseFormalParameter(this, parameters);
                if (*parameters).base.has_rest {
                    (*parameters).base.is_simple = false;
                    if Self::peek(this) == Token::kComma {
                        Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                            Self::impl_(this) as *mut Self,
                            *Scanner::peek_location(Self::scanner(this)),
                            message_template::kParamAfterRest,
                        );
                        return;
                    }
                    break;
                }
                if !Self::Check(this, Token::kComma) {
                    break;
                }
                if Self::peek(this) == Token::kRightParen {
                    // allow the trailing comma
                    break;
                }
            }
        }
        // receiver
        if (*parameters).base.arity.wrapping_add(1) > Code::kMaxArguments {
            Self::internal_ReportMessage_MessageTemplate_1241_bfab2(this, message_template::kTooManyParameters);
            return;
        }
        Parser::DeclareFormalParameters(Self::impl_(this), parameters);
    }

    pub unsafe fn internal_ParseVariableDeclarations_VariableDeclarationContext_DeclarationParsingRe_4f23f(
        this: *mut Self,
        var_context: ParserBase_VariableDeclarationContext,
        parsing_result: *mut ParserBase_DeclarationParsingResult<Parser, *mut Expression>,
        names: *mut ZoneList<*const AstRawString>,
    ) {
        // VariableDeclarations ::
        //   ('var' | 'const' | 'let' | 'using' | 'await using') (Identifier ('='
        //   AssignmentExpression)?)+[',']
        //
        // ES6:
        // FIXME(marja, nikolaos): Add an up-to-date comment about ES6 variable
        // declaration syntax.

        (*parsing_result).descriptor.kind = NORMAL_VARIABLE;
        (*parsing_result).descriptor.declaration_pos = Self::peek_position(this);
        (*parsing_result).descriptor.initialization_pos = Self::peek_position(this);
        let mut target_scope = Self::scope(this);
        match Self::peek(this) {
            Token::kVar => {
                (*parsing_result).descriptor.mode = variable_mode::kVar;
                target_scope = Scope::GetDeclarationScope(Self::scope(this)) as *mut Scope;
                Self::Consume(this, Token::kVar);
            }
            Token::kConst => {
                Self::Consume(this, Token::kConst);
                (*parsing_result).descriptor.mode = variable_mode::kConst;
            }
            Token::kLet => {
                Self::Consume(this, Token::kLet);
                (*parsing_result).descriptor.mode = variable_mode::kLet;
            }
            Token::kUsing => {
                // using [no LineTerminator here] BindingList[?In, ?Yield, ?Await,
                // ~Pattern] ;
                Self::Consume(this, Token::kUsing);
                Parser::CountUsage(Self::impl_(this), Isolate::kExplicitResourceManagement);
                (*parsing_result).descriptor.mode = variable_mode::kUsing;
            }
            Token::kAwait => {
                // CoverAwaitExpressionAndAwaitUsingDeclarationHead[?Yield] [no
                // LineTerminator here] BindingList[?In, ?Yield, +Await, ~Pattern];
                Self::Consume(this, Token::kAwait);
                if Scanner::literal_contains_escapes(Self::scanner(this)) {
                    Self::internal_ReportUnexpectedToken_Value_e5b43(
                        Self::impl_(this) as *mut Self,
                        Token::kEscapedKeyword,
                    );
                }
                Self::Consume(this, Token::kUsing);
                Parser::CountUsage(Self::impl_(this), Isolate::kExplicitResourceManagement);
                (*parsing_result).descriptor.mode = variable_mode::kAwaitUsing;
                if !Scope::has_await_using_declaration(target_scope) {
                    ParserBase_FunctionState::<Parser, *mut BreakableStatement>::AddSuspend((*this).function_state_);
                }
            }
            _ => {
                // by current callers
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        rt::local!(declaration, VariableDeclarationParsingScope<ParserTypes_Parser, Parser>);
        VariableDeclarationParsingScope::<ParserTypes_Parser, Parser>::ctor(
            declaration,
            Self::impl_(this),
            (*parsing_result).descriptor.mode,
            names,
        );
        let _declaration = rt::guard(declaration);
        let mut declaration_it = ThreadedListBase_Declaration_EmptyBase::end(Scope::declarations(target_scope));
        let bindings_start = Self::peek_position(this);
        loop {
            {
                // Parse binding pattern.
                let _fni_state = rt::scoped(FuncNameInferrer_State::new(&raw mut (*this).fni_));
                let decl_pos = Self::peek_position(this);
                // Check for an identifier first, so that we can elide the pattern in cases
                // where there is no initializer (and so no proxy needs to be created).
                let name: *const AstRawString;
                let pattern: *mut Expression;
                if Token::IsAnyIdentifier(Self::peek(this)) {
                    name = Self::internal_ParseAndClassifyIdentifier_Value_bed36(this, Self::Next(this));
                    if is_strict(Self::language_mode(this)) && Parser::IsEvalOrArguments(Self::impl_(this), name) {
                        Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                            Self::impl_(this) as *mut Self,
                            *Scanner::location(Self::scanner(this)),
                            message_template::kStrictEvalArguments,
                        );
                        return;
                    }
                    if Self::peek(this) == Token::kAssign
                        || (var_context == kForStatement && Self::PeekInOrOf(this))
                        || (*parsing_result).descriptor.mode == variable_mode::kLet
                    {
                        // Assignments need the variable expression for the assignment LHS, and
                        // for of/in will need it later, so create the expression now.
                        pattern = Parser::ExpressionFromIdentifier(
                            Self::impl_(this),
                            name,
                            decl_pos,
                            StrongAlias::<InferNameTag, bool>::base_new_T_68e01(true),
                        ) as *mut Expression;
                    } else {
                        // Otherwise, elide the variable expression and just declare it.
                        Parser::DeclareIdentifier(Self::impl_(this), name, decl_pos);
                        pattern = std::ptr::null_mut::<Expression>();
                    }
                } else if (*parsing_result).descriptor.mode != variable_mode::kUsing
                    && (*parsing_result).descriptor.mode != variable_mode::kAwaitUsing
                {
                    name = std::ptr::null::<AstRawString>();
                    pattern = Self::internal_ParseBindingPattern_5657b(this);
                } else {
                    // `using` declarations should have an identifier.
                    Self::internal_ReportMessageAt_Location_MessageTemplate_i8_array_ref_1246_9b183::<6>(
                        Self::impl_(this) as *mut Self,
                        *Scanner::peek_location((*this).scanner_),
                        message_template::kDeclarationMissingInitializer,
                        c"using".as_ptr() as *const [i8; 6],
                    );
                    return;
                }
                let mut variable_loc = *Scanner::location(Self::scanner(this));
                let mut value: *mut Expression = std::ptr::null_mut::<Expression>();
                let mut value_beg_pos = kNoSourcePosition;
                if Self::Check(this, Token::kAssign) {
                    {
                        value_beg_pos = Self::peek_position(this);
                        let _scope =
                            rt::scoped(ParserBase_Parser_AcceptINScope::new(this, var_context != kForStatement));
                        value = Self::internal_ParseAssignmentExpression_5f8e8(this);
                    }
                    variable_loc.end_pos = Self::end_position(this);
                    if !(*parsing_result).first_initializer_loc.IsValid() {
                        (*parsing_result).first_initializer_loc = variable_loc;
                    }
                    // Don't infer if it is "a = function(){...}();"-like expression.
                    if Parser::IsIdentifier(pattern) {
                        if !(*value).base.IsCall() && !(*value).base.IsCallNew() {
                            FuncNameInferrer::Infer(&raw mut (*this).fni_);
                        } else {
                            FuncNameInferrer::RemoveLastFunction(&raw mut (*this).fni_);
                        }
                    }
                    Parser::SetFunctionNameFromIdentifierRef(Self::impl_(this), value, pattern);
                } else if var_context != kForStatement || !Self::PeekInOrOf(this) {
                    // ES6 'const' and binding patterns require initializers.
                    if IsImmutableLexicalVariableMode((*parsing_result).descriptor.mode)
                        || Parser::IsNull_const_AstRawString_ptr(name)
                    {
                        Self::internal_ReportMessageAt_const_i8_ptr_Location_MessageTemplate_i8_ptr_ref_1246_6a403(
                            Self::impl_(this) as *mut Self,
                            Scanner_Location::new_i32(decl_pos, Self::end_position(this)),
                            message_template::kDeclarationMissingInitializer,
                            if Parser::IsNull_const_AstRawString_ptr(name) {
                                c"destructuring".as_ptr()
                            } else {
                                ImmutableLexicalVariableModeToString((*parsing_result).descriptor.mode)
                            },
                        );
                        return;
                    }
                    // 'let x' initializes 'x' to undefined.
                    if (*parsing_result).descriptor.mode == variable_mode::kLet {
                        value = AstNodeFactory::NewUndefinedLiteral(Self::factory(this), Self::position(this))
                            as *mut Expression;
                    }
                }
                let initializer_position = Self::end_position(this);
                let declaration_end = ThreadedListBase_Declaration_EmptyBase::end(Scope::declarations(target_scope));
                while !declaration_it.op_eq(declaration_end) {
                    Variable::set_initializer_position(
                        Declaration::var(ThreadedListBase_Declaration_EmptyBase_Iterator_::op_arrow(
                            &raw mut declaration_it,
                        )),
                        initializer_position,
                    );
                    ThreadedListBase_Declaration_EmptyBase_Iterator_::base_op_inc_7d594(&raw mut declaration_it);
                }
                // Patterns should be elided iff. they don't have an initializer.
                let mut decl =
                    ParserBase_DeclarationParsingResult_Declaration::<Parser, *mut Expression>::new(pattern, value);
                decl.value_beg_pos = value_beg_pos;
                __Cr_vector_Declaration_57aa8::__Cr_push_back_T_e0fab(
                    &raw mut (*parsing_result).declarations,
                    &raw const decl,
                );
            }
            if !Self::Check(this, Token::kComma) {
                break;
            }
        }
        (*parsing_result).bindings_loc = Scanner_Location::new_i32(bindings_start, Self::end_position(this));
    }

    pub unsafe fn internal_ParseFunctionDeclaration_8f0d4(this: *mut Self) -> *mut Statement {
        Self::Consume(this, Token::kFunction);
        let pos = Self::position(this);
        let flags = Flags::<u8, u8>::base_new_T_a7beb(parse_function_flag::kIsNormal);
        if Self::Check(this, Token::kMul) {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                Self::impl_(this) as *mut Self,
                *Scanner::location(Self::scanner(this)),
                message_template::kGeneratorInSingleStatementContext,
            );
            return std::ptr::null_mut::<Statement>();
        }
        Self::internal_ParseHoistableDeclaration_i32_ParseFunctionFlags_ZoneList_const_AstRawStr_c7b1b(
            this,
            pos,
            flags,
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            false,
        )
    }

    pub unsafe fn internal_ParseHoistableDeclaration_ZoneList_const_AstRawString_ptr_ptr_bool_eb3ef(
        this: *mut Self,
        names: *mut ZoneList<*const AstRawString>,
        default_export: bool,
    ) -> *mut Statement {
        Self::Consume(this, Token::kFunction);
        let pos = Self::position(this);
        let mut flags = Flags::<u8, u8>::base_new_T_a7beb(parse_function_flag::kIsNormal);
        if Self::Check(this, Token::kMul) {
            Flags::<u8, u8>::base_op_or_assign_T_c7051(&raw mut flags, parse_function_flag::kIsGenerator);
        }
        Self::internal_ParseHoistableDeclaration_i32_ParseFunctionFlags_ZoneList_const_AstRawStr_c7b1b(
            this,
            pos,
            flags,
            names,
            default_export,
        )
    }

    pub unsafe fn internal_ParseHoistableDeclaration_i32_ParseFunctionFlags_ZoneList_const_AstRawStr_c7b1b(
        this: *mut Self,
        pos: i32,
        mut flags: Flags<u8, u8>,
        names: *mut ZoneList<*const AstRawString>,
        default_export: bool,
    ) -> *mut Statement {
        Self::CheckStackOverflow(this);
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

        if base_op_and_T_T_da37f(flags, parse_function_flag::kIsAsync).base_to_u8_const_a53a3() != 0
            && Self::Check(this, Token::kMul)
        {
            // Async generator
            Flags::<u8, u8>::base_op_or_assign_T_c7051(&raw mut flags, parse_function_flag::kIsGenerator);
        }
        let mut name = std::ptr::null::<AstRawString>();
        let mut variable_name = std::ptr::null::<AstRawString>();
        let name_validity: FunctionNameValidity;
        if Self::peek(this) == Token::kLeftParen {
            if default_export {
                Parser::GetDefaultStrings(Self::impl_(this), &raw mut name, &raw mut variable_name);
                name_validity = kSkipFunctionNameCheck;
            } else {
                Self::internal_ReportMessage_MessageTemplate_1241_bfab2(this, message_template::kMissingFunctionName);
                return std::ptr::null_mut::<Statement>();
            }
        } else {
            let is_strict_reserved = Token::IsStrictReservedWord(Self::peek(this));
            name = Self::internal_ParseIdentifier_d5fa8(this);
            name_validity =
                if is_strict_reserved { kFunctionNameIsStrictReserved } else { kFunctionNameValidityUnknown };
            variable_name = name;
        }
        let _fni_state = rt::scoped(FuncNameInferrer_State::new(&raw mut (*this).fni_));
        Parser::PushEnclosingName(Self::impl_(this), name);
        let function_kind = Self::FunctionKindFor(this, flags);
        let function = Parser::ParseFunctionLiteral(
            Self::impl_(this),
            name,
            *Scanner::location(Self::scanner(this)),
            name_validity,
            function_kind,
            pos,
            function_syntax_kind::kDeclaration,
            Self::language_mode(this),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
        );
        // In ES6, a function behaves as a lexical binding, except in
        // a script scope, or the initial scope of eval or another function.
        let mode: VariableMode =
            if !Scope::is_declaration_scope(Self::scope(this)) || Scope::is_module_scope(Self::scope(this)) {
                variable_mode::kLet
            } else {
                variable_mode::kVar
            };
        // Async functions don't undergo sloppy mode block scoped hoisting, and don't
        // allow duplicates in a block. Both are represented by the
        // sloppy_block_functions_. Don't add them to the map for async functions.
        // Generators are also supposed to be prohibited; currently doing this behind
        // a flag and UseCounting violations to assess web compatibility.
        let kind: VariableKind = if is_sloppy(Self::language_mode(this))
            && !Scope::is_declaration_scope(Self::scope(this))
            && flags.base_op_eq_T_const_847c7(parse_function_flag::kIsNormal)
        {
            SLOPPY_BLOCK_FUNCTION_VARIABLE
        } else {
            NORMAL_VARIABLE
        };
        Parser::DeclareFunction(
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

    pub unsafe fn internal_ParseClassDeclaration_ZoneList_const_AstRawString_ptr_ptr_bool_a4eca(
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
        let mut name = Parser::EmptyIdentifierString(Self::impl_(this));
        let is_strict_reserved = Token::IsStrictReservedWord(Self::peek(this));
        let mut variable_name: *const AstRawString = std::ptr::null::<AstRawString>();
        if default_export && (Self::peek(this) == Token::kExtends || Self::peek(this) == Token::kLeftBrace) {
            Parser::GetDefaultStrings(Self::impl_(this), &raw mut name, &raw mut variable_name);
        } else {
            name = Self::internal_ParseIdentifier_d5fa8(this);
            variable_name = name;
        }
        rt::local!(no_expression_scope, ExpressionParsingScope<ParserTypes_Parser, Parser>);
        ExpressionParsingScope::<ParserTypes_Parser, Parser>::ctor(no_expression_scope, Self::impl_(this), kExpression);
        let _no_expression_scope = rt::guard(no_expression_scope);
        let value = Self::ParseClassLiteral(
            this,
            Self::scope(this),
            name,
            *Scanner::location(Self::scanner(this)),
            is_strict_reserved,
            class_token_pos,
        );
        ExpressionParsingScope::<ParserTypes_Parser, Parser>::internal_ValidateExpression_35b13(no_expression_scope);
        let end_pos = Self::position(this);
        Parser::DeclareClass(Self::impl_(this), variable_name, value, names, class_token_pos, end_pos)
    }

    /// Language extension which is only enabled for source files loaded
    /// through the API's extension mechanism.  A native function
    /// declaration is resolved by looking up the function through a
    /// callback provided by the extension.
    pub unsafe fn internal_ParseNativeDeclaration_7e416(this: *mut Self) -> *mut Statement {
        ParserBase_FunctionState::<Parser, *mut BreakableStatement>::DisableOptimization(
            (*this).function_state_,
            bailout_reason::kNativeFunctionLiteral,
        );
        let pos = Self::peek_position(this);
        Self::Consume(this, Token::kFunction);
        // Allow "eval" or "arguments" for backward compatibility.
        let name = Self::internal_ParseIdentifier_d5fa8(this);
        Self::internal_Expect_Value_7bf6b(this, Token::kLeftParen);
        if Self::peek(this) != Token::kRightParen {
            loop {
                Self::internal_ParseIdentifier_d5fa8(this);
                if !Self::Check(this, Token::kComma) {
                    break;
                }
            }
        }
        Self::internal_Expect_Value_7bf6b(this, Token::kRightParen);
        Self::internal_Expect_Value_7bf6b(this, Token::kSemicolon);
        Parser::DeclareNative(Self::impl_(this), name, pos)
    }

    pub unsafe fn internal_ParseAsyncFunctionDeclaration_ZoneList_const_AstRawString_ptr_ptr_bool_338f6(
        this: *mut Self,
        names: *mut ZoneList<*const AstRawString>,
        default_export: bool,
    ) -> *mut Statement {
        // AsyncFunctionDeclaration ::
        //   async [no LineTerminator here] function BindingIdentifier[Await]
        //       ( FormalParameters[Await] ) { AsyncFunctionBody }
        let pos = Self::position(this);
        Self::Consume(this, Token::kFunction);
        let flags = Flags::<u8, u8>::base_new_T_a7beb(parse_function_flag::kIsAsync);
        Self::internal_ParseHoistableDeclaration_i32_ParseFunctionFlags_ZoneList_const_AstRawStr_c7b1b(
            this,
            pos,
            flags,
            names,
            default_export,
        )
    }

    /// Consumes the ending }.
    pub unsafe fn ParseFunctionBody(
        this: *mut Self,
        body: *mut ScopedList<*mut Statement, *mut rt::c_void>,
        function_name: *const AstRawString,
        pos: i32,
        parameters: *const ParserFormalParameters,
        kind: FunctionKind,
        function_syntax_kind: FunctionSyntaxKind,
        body_type: ParserBase_FunctionBodyType,
    ) {
        Self::CheckStackOverflow(this);
        if IsResumableFunction(kind) {
            Parser::PrepareGeneratorVariables(Self::impl_(this));
        }
        let function_scope = (*parameters).base.scope;
        let mut inner_scope = function_scope;
        // Building the parameter initialization block declares the parameters.
        // TODO(verwaest): Rely on ArrowHeadParsingScope instead.
        if !(*parameters).base.is_simple {
            if Self::has_error(this) {
                return;
            }
            ScopedList::<*mut Statement, *mut rt::c_void>::Add(
                body,
                &raw mut (*Parser::BuildParameterInitializationBlock(Self::impl_(this), parameters)).base.base,
            );
            if Self::has_error(this) {
                return;
            }
            inner_scope = Self::NewVarblockScope(this);
            Scope::set_start_position(inner_scope as *mut Scope, Self::position(this));
        }
        let mut inner_body = ScopedList::<*mut Statement, *mut rt::c_void>::new(Self::pointer_buffer(this));
        let _inner_body = rt::guard(&raw mut inner_body);
        {
            let _block_state = rt::scoped(ParserBase_BlockState::<Parser>::new_Scope_ptr_ptr(
                &raw mut (*this).scope_,
                inner_scope as *mut Scope,
            ));
            if body_type == parser_base_function_body_type::kExpression {
                let expression = Self::internal_ParseAssignmentExpression_5f8e8(this);
                ScopedList::<*mut Statement, *mut rt::c_void>::Add(
                    &raw mut inner_body,
                    Self::BuildReturnStatement(
                        this,
                        expression,
                        (*expression).base.position(),
                        ReturnStatement::kFunctionLiteralReturnPosition,
                    ),
                );
            } else {
                let _scope = rt::scoped(ParserBase_Parser_AcceptINScope::new(this, true));
                // If we are parsing the source as if it is wrapped in a function, the
                // source ends without a closing brace.
                let closing_token: Token_Value = if function_syntax_kind == function_syntax_kind::kWrapped {
                    Token::kEos
                } else {
                    Token::kRightBrace
                };
                if IsAsyncGeneratorFunction(kind) {
                    Parser::ParseAsyncGeneratorFunctionBody(Self::impl_(this), pos, kind, &raw mut inner_body);
                } else if IsGeneratorFunction(kind) {
                    Parser::ParseGeneratorFunctionBody(Self::impl_(this), pos, kind, &raw mut inner_body);
                } else {
                    Self::ParseStatementList_ScopedList_Statement_ptr_void_ptr_ptr(
                        this,
                        &raw mut inner_body,
                        closing_token,
                    );
                    if IsAsyncFunction(kind) {
                        Scope::set_end_position(inner_scope as *mut Scope, Self::end_position(this));
                    }
                }
                if IsDerivedConstructor(kind) {
                    // Derived constructors are implemented by returning `this` when the
                    // original return value is undefined, so always use `this`.
                    rt::local!(expression_scope, ExpressionParsingScope<ParserTypes_Parser, Parser>);
                    ExpressionParsingScope::<ParserTypes_Parser, Parser>::ctor(
                        expression_scope,
                        Self::impl_(this),
                        kExpression,
                    );
                    let _expression_scope = rt::guard(expression_scope);
                    Self::UseThis(this);
                    ExpressionParsingScope::<ParserTypes_Parser, Parser>::internal_ValidateExpression_35b13(
                        expression_scope,
                    );
                }
                if is_strict(Self::language_mode(this)) {
                    Self::internal_CheckStrictOctalLiteral_i32_i32_730b1(
                        this,
                        Scope::start_position(function_scope as *const Scope),
                        Self::peek_end_position(this),
                    );
                }
                Self::internal_Expect_Value_7bf6b(this, closing_token);
            }
        }
        Scope::set_end_position(Self::scope(this), Self::end_position(this));
        let mut allow_duplicate_parameters = false;
        Self::internal_CheckConflictingVarDeclarations_DeclarationScope_ptr_3517d(this, inner_scope);
        if (*parameters).base.is_simple {
            if is_sloppy(Scope::language_mode(function_scope as *const Scope)) {
                Parser::InsertSloppyBlockFunctionVarBindings(Self::impl_(this), function_scope);
            }
            allow_duplicate_parameters =
                is_sloppy(Scope::language_mode(function_scope as *const Scope)) && !IsConciseMethod(kind);
        } else {
            Parser::SetLanguageMode(
                Self::impl_(this),
                function_scope as *mut Scope,
                Scope::language_mode(inner_scope as *const Scope),
            );
            if is_sloppy(Scope::language_mode(inner_scope as *const Scope)) {
                Parser::InsertSloppyBlockFunctionVarBindings(Self::impl_(this), inner_scope);
            }
            Scope::set_end_position(inner_scope as *mut Scope, Self::end_position(this));
            if !Scope::FinalizeBlockScope(inner_scope as *mut Scope).is_null() {
                let inner_block = AstNodeFactory::NewBlock_bool_ScopedList_Statement_ptr_void_ptr_ref(
                    Self::factory(this),
                    true,
                    &raw const inner_body,
                );
                ScopedList::<*mut Statement, *mut rt::c_void>::internal_Rewind_i32_ffcaf(&raw mut inner_body, 0);
                ScopedList::<*mut Statement, *mut rt::c_void>::Add(
                    &raw mut inner_body,
                    &raw mut (*inner_block).base.base,
                );
                Block::set_scope(inner_block, inner_scope as *mut Scope);
                Parser::RecordBlockSourceRange(Self::impl_(this), inner_block, Scope::end_position(Self::scope(this)));
                if !Parser::HasCheckedSyntax(Self::impl_(this)) {
                    let conflict = Scope::FindVariableDeclaredIn(
                        inner_scope as *mut Scope,
                        function_scope as *mut Scope,
                        variable_mode::kLastLexicalVariableMode,
                    );
                    if !conflict.is_null() {
                        Parser::ReportVarRedeclarationIn(Self::impl_(this), conflict, inner_scope as *mut Scope);
                    }
                }
                // According to
                // https://tc39.es/ecma262/#sec-functiondeclarationinstantiation step
                // 27,28 when hasParameterExpressions is true, we need bind var declared
                // arguments to "arguments exotic object", so we here first declare
                // "arguments exotic object", then var declared arguments will be
                // initialized with "arguments exotic object"
                if !IsArrowFunction(kind) {
                    DeclarationScope::DeclareArguments(function_scope, Self::ast_value_factory(this));
                }
                Parser::InsertShadowingVarBindingInitializers(Self::impl_(this), inner_block);
            }
        }
        Self::ValidateFormalParameters(this, Self::language_mode(this), parameters, allow_duplicate_parameters);
        if !IsArrowFunction(kind) {
            DeclarationScope::DeclareArguments(function_scope, Self::ast_value_factory(this));
        }
        Parser::DeclareFunctionNameVar(Self::impl_(this), function_name, function_syntax_kind, function_scope);
        ScopedList::<*mut Statement, *mut rt::c_void>::MergeInto(&raw mut inner_body, body);
    }

    pub unsafe fn internal_CheckArityRestrictions_i32_FunctionKind_bool_i32_i32_fc8dd(
        this: *mut Self,
        param_count: i32,
        function_kind: FunctionKind,
        has_rest: bool,
        formals_start_pos: i32,
        formals_end_pos: i32,
    ) {
        if Parser::HasCheckedSyntax(Self::impl_(this)) {
            return;
        }
        if IsGetterFunction(function_kind) {
            if param_count != 0 {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                    Self::impl_(this) as *mut Self,
                    Scanner_Location::new_i32(formals_start_pos, formals_end_pos),
                    message_template::kBadGetterArity,
                );
            }
        } else if IsSetterFunction(function_kind) {
            if param_count != 1 {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                    Self::impl_(this) as *mut Self,
                    Scanner_Location::new_i32(formals_start_pos, formals_end_pos),
                    message_template::kBadSetterArity,
                );
            }
            if has_rest {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                    Self::impl_(this) as *mut Self,
                    Scanner_Location::new_i32(formals_start_pos, formals_end_pos),
                    message_template::kBadSetterRestParameter,
                );
            }
        }
    }

    pub unsafe fn ParseArrowFunctionLiteral(
        this: *mut Self,
        formal_parameters: *const ParserFormalParameters,
        function_literal_id: i32,
        could_be_immediately_invoked: bool,
    ) -> *mut Expression {
        let mut timer = ElapsedTimer::new();
        if (*v8_flags.p()).log_function_events.to_bool() {
            ElapsedTimer::Start(&raw mut timer);
        }
        if !Parser::HasCheckedSyntax(Self::impl_(this)) && Scanner::HasLineTerminatorBeforeNext((*this).scanner_) {
            // No line terminator allowed between the parameters and the arrow:
            // ArrowFunction[In, Yield, Await] :
            //   ArrowParameters[?Yield, ?Await] [no LineTerminator here] =>
            //   ConciseBody[?In]
            // If the next token is not `=>`, it's a syntax error anyway.
            Parser::ReportUnexpectedTokenAt(
                Self::impl_(this),
                *Scanner::peek_location((*this).scanner_),
                Token::kArrow,
                message_template::kUnexpectedToken,
            );
            return Parser::FailureExpression(Self::impl_(this));
        }
        let mut expected_property_count: i32 = 0;
        let kind = DeclarationScope::function_kind((*formal_parameters).base.scope);
        let compile_hint_position = Scope::start_position((*formal_parameters).base.scope as *const Scope);
        let mut eager_compile_hint: FunctionLiteral_EagerCompileHint = if could_be_immediately_invoked
            || ((*this).compile_hints_magic_enabled_ && Scanner::SawMagicCommentCompileHintsAll((*this).scanner_))
            || ((*this).compile_hints_per_function_magic_enabled_
                && Scanner::HasPerFunctionCompileHint((*this).scanner_, compile_hint_position))
        {
            FunctionLiteral::kShouldEagerCompile
        } else {
            (*this).default_eager_compile_hint_
        };
        eager_compile_hint =
            Parser::GetEmbedderCompileHint(Self::impl_(this), eager_compile_hint, compile_hint_position);
        let can_preparse =
            Parser::parse_lazily(Self::impl_(this)) && eager_compile_hint == FunctionLiteral::kShouldLazyCompile;
        // TODO(marja): consider lazy-parsing inner arrow functions too. is_this
        // handling in Scope::ResolveVariable needs to change.
        let is_lazy_top_level_function =
            can_preparse && Parser::AllowsLazyParsingWithoutUnresolvedVariables(Self::impl_(this));
        let mut has_braces = true;
        let mut produced_preparse_data: *mut ProducedPreparseData = std::ptr::null_mut::<ProducedPreparseData>();
        let mut body = ScopedList::<*mut Statement, *mut rt::c_void>::new(Self::pointer_buffer(this));
        let _body = rt::guard(&raw mut body);
        let suspend_count: i32 = {
            rt::local!(function_state, ParserBase_FunctionState<Parser, *mut BreakableStatement>);
            ParserBase_FunctionState::<Parser, *mut BreakableStatement>::ctor(
                function_state,
                &raw mut (*this).function_state_,
                &raw mut (*this).scope_,
                (*formal_parameters).base.scope,
            );
            let _function_state = rt::guard(function_state);
            Self::Consume(this, Token::kArrow);
            if Self::peek(this) == Token::kLeftBrace {
                // Multiple statement body
                if is_lazy_top_level_function {
                    // FIXME(marja): Arrow function parameters will be parsed even if the
                    // body is preparsed; move relevant parts of parameter handling to
                    // simulate consistent parameter handling.

                    // Building the parameter initialization block declares the parameters.
                    // TODO(verwaest): Rely on ArrowHeadParsingScope instead.
                    if !(*formal_parameters).base.is_simple {
                        Parser::BuildParameterInitializationBlock(Self::impl_(this), formal_parameters);
                        if Self::has_error(this) {
                            return Parser::FailureExpression(Self::impl_(this));
                        }
                    }
                    // For arrow functions, we don't need to retrieve data about function
                    // parameters.
                    let mut dummy_num_parameters: i32 = -1;
                    let mut dummy_function_length: i32 = -1;
                    let did_preparse_successfully = Parser::SkipFunction(
                        Self::impl_(this),
                        function_literal_id,
                        std::ptr::null::<AstRawString>(),
                        kind,
                        function_syntax_kind::kAnonymousExpression,
                        (*formal_parameters).base.scope,
                        &raw mut dummy_num_parameters,
                        &raw mut dummy_function_length,
                        &raw mut produced_preparse_data,
                    );
                    if did_preparse_successfully {
                        // Validate parameter names. We can do this only after preparsing the
                        // function, since the function can declare itself strict.
                        Self::ValidateFormalParameters(this, Self::language_mode(this), formal_parameters, false);
                    } else {
                        // In case we did not sucessfully preparse the function because of an
                        // unidentified error we do a full reparse to return the error.
                        // Parse again in the outer scope, since the language mode may change.
                        let _block_state = rt::scoped(ParserBase_BlockState::<Parser>::new_Scope_ptr_ptr(
                            &raw mut (*this).scope_,
                            Scope::outer_scope(Self::scope(this)),
                        ));
                        let expression = Self::internal_ParseConditionalExpression_a8eeb(this);
                        // Reparsing the head may have caused a stack overflow.
                        if Self::has_error(this) {
                            return Parser::FailureExpression(Self::impl_(this));
                        }
                        let function_scope = (*this).next_arrow_function_info_.scope;
                        Scope::set_start_position(
                            function_scope as *mut Scope,
                            Scope::start_position((*formal_parameters).base.scope as *const Scope),
                        );
                        rt::local!(inner_function_state, ParserBase_FunctionState<Parser, *mut BreakableStatement>);
                        ParserBase_FunctionState::<Parser, *mut BreakableStatement>::ctor(
                            inner_function_state,
                            &raw mut (*this).function_state_,
                            &raw mut (*this).scope_,
                            function_scope,
                        );
                        let _inner_function_state = rt::guard(inner_function_state);
                        let loc = Scanner_Location::new_i32(
                            Scope::start_position(function_scope as *const Scope),
                            Self::end_position(this),
                        );
                        rt::local!(parameters, ParserFormalParameters);
                        ParserFormalParameters::ctor(parameters, function_scope);
                        ParserFormalParameters::set_strict_parameter_error(
                            parameters,
                            &raw const (*this).next_arrow_function_info_.strict_parameter_error_location,
                            (*this).next_arrow_function_info_.strict_parameter_error_message,
                        );
                        (*parameters).base.is_simple = DeclarationScope::has_simple_parameters(function_scope);
                        Parser::DeclareArrowFunctionFormalParameters(
                            Self::impl_(this),
                            parameters,
                            expression,
                            &raw const loc,
                        );
                        ParserBase_NextArrowFunctionInfo::<Parser>::Reset(&raw mut (*this).next_arrow_function_info_);
                        Self::Consume(this, Token::kArrow);
                        Self::Consume(this, Token::kLeftBrace);
                        let _body_parsing_scope = rt::scoped(ParserBase_FunctionParsingScope::<
                            Parser,
                            ParserTypes_Parser,
                        >::new(Self::impl_(this)));
                        Self::ParseFunctionBody(
                            this,
                            &raw mut body,
                            std::ptr::null::<AstRawString>(),
                            kNoSourcePosition,
                            parameters,
                            kind,
                            function_syntax_kind::kAnonymousExpression,
                            parser_base_function_body_type::kBlock,
                        );
                        rt::check!(Self::has_error(this), V8_Fatal, c"has_error()");
                        return Parser::FailureExpression(Self::impl_(this));
                    }
                } else {
                    Self::Consume(this, Token::kLeftBrace);
                    let _body_parsing_scope_2 = rt::scoped(
                        ParserBase_FunctionParsingScope::<Parser, ParserTypes_Parser>::new(Self::impl_(this)),
                    );
                    Self::ParseFunctionBody(
                        this,
                        &raw mut body,
                        std::ptr::null::<AstRawString>(),
                        kNoSourcePosition,
                        formal_parameters,
                        kind,
                        function_syntax_kind::kAnonymousExpression,
                        parser_base_function_body_type::kBlock,
                    );
                    expected_property_count =
                        ParserBase_FunctionState::<Parser, *mut BreakableStatement>::expected_property_count(
                            function_state,
                        );
                }
            } else {
                // Single-expression body
                has_braces = false;
                let _body_parsing_scope_3 =
                    rt::scoped(ParserBase_FunctionParsingScope::<Parser, ParserTypes_Parser>::new(Self::impl_(this)));
                Self::ParseFunctionBody(
                    this,
                    &raw mut body,
                    std::ptr::null::<AstRawString>(),
                    kNoSourcePosition,
                    formal_parameters,
                    kind,
                    function_syntax_kind::kAnonymousExpression,
                    parser_base_function_body_type::kExpression,
                );
                expected_property_count =
                    ParserBase_FunctionState::<Parser, *mut BreakableStatement>::expected_property_count(
                        function_state,
                    );
            }
            Scope::set_end_position((*formal_parameters).base.scope as *mut Scope, Self::end_position(this));
            // Validate strict mode.
            if is_strict(Self::language_mode(this)) {
                Self::internal_CheckStrictOctalLiteral_i32_i32_730b1(
                    this,
                    Scope::start_position((*formal_parameters).base.scope as *const Scope),
                    Self::end_position(this),
                );
            }
            ParserBase_FunctionState::<Parser, *mut BreakableStatement>::suspend_count(function_state)
        };
        let function_literal = AstNodeFactory::NewFunctionLiteral(
            Self::factory(this),
            Parser::EmptyIdentifierString(Self::impl_(this)),
            (*formal_parameters).base.scope,
            &raw const body,
            expected_property_count,
            FormalParametersBase::num_parameters(formal_parameters as *const FormalParametersBase),
            (*formal_parameters).base.function_length,
            FunctionLiteral::kNoDuplicateParameters,
            function_syntax_kind::kAnonymousExpression,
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
        Parser::RecordFunctionLiteralSourceRange(Self::impl_(this), function_literal);
        Parser::AddFunctionForNameInference(Self::impl_(this), function_literal);
        if (*v8_flags.p()).log_function_events.to_bool() {
            let scope = (*formal_parameters).base.scope as *mut Scope;
            let ms = TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            let event_name: *const i8 =
                if is_lazy_top_level_function { c"preparse-no-resolution".as_ptr() } else { c"parse".as_ptr() };
            let name: *const i8 = c"arrow function".as_ptr();
            V8FileLogger::FunctionEvent_i8_ptr(
                (*this).v8_file_logger_,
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

    pub unsafe fn internal_ParseClassExpression_Scope_ptr_bc4ab(
        this: *mut Self,
        outer_scope: *mut Scope,
    ) -> *mut Expression {
        Self::Consume(this, Token::kClass);
        let class_token_pos = Self::position(this);
        let mut name = Parser::EmptyIdentifierString(Self::impl_(this));
        let mut is_strict_reserved_name = false;
        let mut class_name_location = Scanner_Location::invalid();
        if Self::peek_any_identifier(this) {
            name = Self::internal_ParseAndClassifyIdentifier_Value_bed36(this, Self::Next(this));
            class_name_location = *Scanner::location(Self::scanner(this));
            is_strict_reserved_name = Token::IsStrictReservedWord(Scanner::current_token(Self::scanner(this)));
        }
        Self::ParseClassLiteral(this, outer_scope, name, class_name_location, is_strict_reserved_name, class_token_pos)
    }

    pub unsafe fn ParseClassLiteral(
        this: *mut Self,
        outer_scope: *mut Scope,
        name: *const AstRawString,
        class_name_location: Scanner_Location,
        name_is_strict_reserved: bool,
        class_token_pos: i32,
    ) -> *mut Expression {
        let is_anonymous = Parser::IsEmptyIdentifier(Self::impl_(this), name);
        // All parts of a ClassDeclaration and ClassExpression are strict code.
        if !Parser::HasCheckedSyntax(Self::impl_(this)) && !is_anonymous {
            if name_is_strict_reserved {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                    Self::impl_(this) as *mut Self,
                    class_name_location,
                    message_template::kUnexpectedStrictReserved,
                );
                return Parser::FailureExpression(Self::impl_(this));
            }
            if Parser::IsEvalOrArguments(Self::impl_(this), name) {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                    Self::impl_(this) as *mut Self,
                    class_name_location,
                    message_template::kStrictEvalArguments,
                );
                return Parser::FailureExpression(Self::impl_(this));
            }
        }
        let class_scope = Self::NewClassScope(this, outer_scope, is_anonymous);
        let _block_state = rt::scoped(ParserBase_BlockState::<Parser>::new_Scope_ptr_ptr(
            &raw mut (*this).scope_,
            class_scope as *mut Scope,
        ));
        Self::internal_RaiseLanguageMode_LanguageMode_96333(this, language_mode::kStrict);
        let _object_literal_scope_state = rt::scoped(ParserBase_BlockState::<Parser>::new_Scope_ptr_ptr(
            &raw mut (*this).object_literal_scope_,
            std::ptr::null_mut::<Scope>(),
        ));
        let mut class_info = ParserBase_Parser_ClassInfo::new(this);
        class_info.set_is_anonymous(is_anonymous);
        Scope::set_start_position(Self::scope(this), class_token_pos);
        if Self::Check(this, Token::kExtends) {
            let _heritage = rt::scoped(ClassScope_HeritageParsingScope::new(class_scope));
            let _fni_state = rt::scoped(FuncNameInferrer_State::new(&raw mut (*this).fni_));
            rt::local!(scope, ExpressionParsingScope<ParserTypes_Parser, Parser>);
            ExpressionParsingScope::<ParserTypes_Parser, Parser>::ctor(scope, Self::impl_(this), kExpression);
            let _scope = rt::guard(scope);
            class_info.extends = Self::internal_ParseLeftHandSideExpression_f02ec(this);
            ExpressionParsingScope::<ParserTypes_Parser, Parser>::internal_ValidateExpression_35b13(scope);
        }
        Self::internal_Expect_Value_7bf6b(this, Token::kLeftBrace);
        Self::ParseClassLiteralBody(this, &raw mut class_info, name, class_token_pos, Token::kRightBrace);
        Self::internal_CheckStrictOctalLiteral_i32_i32_730b1(
            this,
            Scope::start_position(Self::scope(this)),
            Scope::end_position(Self::scope(this)),
        );
        let unresolvable = ClassScope::ResolvePrivateNamesPartially(class_scope);
        if !unresolvable.is_null() {
            Self::internal_ReportMessageAt_const_AstRawString_ptr_Location_MessageTemplate_AstRawString_ptr_ref_1_ec334(
                Self::impl_(this) as *mut Self,
                Scanner_Location::new_i32(
                    (*unresolvable).base.base.position(),
                    (*unresolvable).base.base.position().wrapping_add(1),
                ),
                message_template::kInvalidPrivateFieldResolution,
                VariableProxy::raw_name(unresolvable),
            );
            return Parser::FailureExpression(Self::impl_(this));
        }
        if class_info.requires_brand() {
            ClassScope::DeclareBrandVariable(
                class_scope,
                Self::ast_value_factory(this),
                is_static_flag::kNotStatic,
                kNoSourcePosition,
            );
        }
        if Scope::needs_home_object(class_scope as *const Scope) {
            class_info.home_object_variable =
                Scope::DeclareHomeObjectVariable(class_scope as *mut Scope, Self::ast_value_factory(this));
            class_info.static_home_object_variable =
                Scope::DeclareStaticHomeObjectVariable(class_scope as *mut Scope, Self::ast_value_factory(this));
        }
        let should_save_class_variable = ClassScope::should_save_class_variable(class_scope);
        if !class_info.is_anonymous() || should_save_class_variable {
            Parser::DeclareClassVariable(Self::impl_(this), class_scope, name, &raw mut class_info, class_token_pos);
            if should_save_class_variable {
                Variable::set_is_used(ClassScope::class_variable(class_scope));
                Variable::ForceContextAllocation(ClassScope::class_variable(class_scope));
                // Static brand checks elide the hole check and can observe `the_hole`
                // before the class is initialized. Mark as assigned so `the_hole` is not
                // propagated across initialization.
                Variable::set_maybe_assigned(ClassScope::class_variable(class_scope));
            }
        }
        Parser::RewriteClassLiteral(Self::impl_(this), class_scope, name, &raw mut class_info, class_token_pos)
    }

    pub unsafe fn ParseClassLiteralBody(
        this: *mut Self,
        class_info: *mut ParserBase_Parser_ClassInfo,
        name: *const AstRawString,
        class_token_pos: i32,
        end_token: Token_Value,
    ) {
        let has_extends = !Parser::IsNull::<Expression>((*class_info).extends);
        // 3 reserved arguments: class_boilerplate, constructor, super_class
        let mut expected_define_class_args: i32 = 3;
        while Self::peek(this) != end_token {
            if Self::Check(this, Token::kSemicolon) {
                continue;
            }
            // Either we're parsing a `static { }` initialization block or a property.
            if Self::peek(this) == Token::kStatic && Self::PeekAhead(this) == Token::kLeftBrace {
                let static_block = Self::internal_ParseClassStaticBlock_ClassInfo_ptr_a8e83(this, class_info);
                Parser::AddClassStaticBlock(Self::impl_(this), static_block, class_info);
                continue;
            }
            let _fni_state = rt::scoped(FuncNameInferrer_State::new(&raw mut (*this).fni_));
            // If we haven't seen the constructor yet, it potentially is the next
            // property.
            let mut is_constructor = !(*class_info).has_seen_constructor;
            let mut prop_info = ParserBase_Parser_ParsePropertyInfo::new(
                this,
                std::ptr::null_mut::<AccumulationScope<ParserTypes_Parser, Parser>>(),
            );
            let _prop_info = rt::guard(&raw mut prop_info);
            prop_info.position = parser_base_property_position::kClassLiteral;
            let property = Self::internal_ParseClassPropertyDefinition_ClassInfo_ptr_ParsePropertyInfo_ptr_bool_0324d(
                this,
                class_info,
                &raw mut prop_info,
                has_extends,
            );
            if Self::has_error(this) {
                return;
            }
            let property_kind = Self::ClassPropertyKindFor(this, prop_info.kind);
            if !(*class_info).has_static_computed_names() && prop_info.is_static && prop_info.is_computed_name {
                (*class_info).set_has_static_computed_names(true);
            }
            is_constructor &= (*class_info).has_seen_constructor;
            let is_field = property_kind == ClassLiteralProperty::FIELD;
            if prop_info.is_private {
                (*class_info).set_requires_brand((*class_info).requires_brand() | (!is_field && !prop_info.is_static));
                (*class_info).set_has_static_private_methods_or_accessors(
                    (*class_info).has_static_private_methods_or_accessors() | (prop_info.is_static && !is_field),
                );
                Parser::DeclarePrivateClassMember(
                    Self::impl_(this),
                    Scope::AsClassScope(Self::scope(this)),
                    prop_info.name,
                    property,
                    property_kind,
                    prop_info.is_static,
                    class_info,
                );
                Parser::InferFunctionName(Self::impl_(this));
                continue;
            }
            if prop_info.is_computed_name {
                expected_define_class_args = expected_define_class_args.wrapping_add(1);
            }
            if !is_field {
                if property_kind == ClassLiteralProperty::AUTO_ACCESSOR {
                    expected_define_class_args = expected_define_class_args.wrapping_add(2);
                } else {
                    expected_define_class_args = expected_define_class_args.wrapping_add(1);
                }
            }
            if expected_define_class_args > Code::kMaxArguments {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                    Self::impl_(this) as *mut Self,
                    Scanner_Location::new_i32(class_token_pos, Self::position(this)),
                    message_template::kTooManyArguments,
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
                    class_scope = Scope::AsClassScope(Self::scope(this));
                }
                Parser::DeclarePublicClassField(
                    Self::impl_(this),
                    class_scope,
                    property,
                    prop_info.is_static,
                    prop_info.is_computed_name,
                    class_info,
                );
                Parser::InferFunctionName(Self::impl_(this));
                continue;
            }
            if property_kind == ClassLiteralProperty::AUTO_ACCESSOR {
                // Private auto-accessors are handled above with the other private
                // properties.
                Parser::AddInstanceFieldOrStaticElement(Self::impl_(this), property, class_info, prop_info.is_static);
            }
            Parser::DeclarePublicClassMethod(Self::impl_(this), name, property, is_constructor, class_info);
            Parser::InferFunctionName(Self::impl_(this));
        }
        if end_token == Token::kRightBrace {
            Self::internal_CheckStrictOctalLiteral_i32_i32_730b1(
                this,
                Scope::start_position(Self::scope(this)),
                Self::peek_end_position(this),
            );
        }
        Self::internal_Expect_Value_7bf6b(this, end_token);
        Scope::set_end_position(Self::scope(this), Self::end_position(this));
    }

    pub unsafe fn internal_ParseAsyncFunctionLiteral_2777d(this: *mut Self) -> *mut Expression {
        // AsyncFunctionLiteral ::
        //   async [no LineTerminator here] function ( FormalParameters[Await] )
        //       { AsyncFunctionBody }
        //
        //   async [no LineTerminator here] function BindingIdentifier[Await]
        //       ( FormalParameters[Await] ) { AsyncFunctionBody }
        let pos = Self::position(this);
        Self::Consume(this, Token::kFunction);
        let mut name: *const AstRawString = std::ptr::null::<AstRawString>();
        let mut syntax_kind = function_syntax_kind::kAnonymousExpression;
        let mut flags = Flags::<u8, u8>::base_new_T_a7beb(parse_function_flag::kIsAsync);
        if Self::Check(this, Token::kMul) {
            Flags::<u8, u8>::base_op_or_assign_T_c7051(&raw mut flags, parse_function_flag::kIsGenerator);
        }
        let kind = Self::FunctionKindFor(this, flags);
        let is_strict_reserved = Token::IsStrictReservedWord(Self::peek(this));
        if Parser::ParsingDynamicFunctionDeclaration(Self::impl_(this)) {
            // We don't want dynamic functions to actually declare their name
            // "anonymous". We just want that name in the toString().

            // Consuming token we did not peek yet, which could lead to a kIllegal token
            // in the case of a stackoverflow.
            Self::Consume(this, Token::kIdentifier);
        } else if Self::peek_any_identifier(this) {
            syntax_kind = function_syntax_kind::kNamedExpression;
            name = Self::internal_ParseIdentifier_FunctionKind_1c847(this, kind);
        }
        let result = Parser::ParseFunctionLiteral(
            Self::impl_(this),
            name,
            *Scanner::location(Self::scanner(this)),
            if is_strict_reserved { kFunctionNameIsStrictReserved } else { kFunctionNameValidityUnknown },
            kind,
            pos,
            syntax_kind,
            Self::language_mode(this),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
        );
        if Parser::IsNull::<FunctionLiteral>(result) {
            return Parser::FailureExpression(Self::impl_(this));
        }
        result as *mut Expression
    }

    pub unsafe fn ParseTemplateLiteral(
        this: *mut Self,
        tag: *mut Expression,
        start: i32,
        tagged: bool,
    ) -> *mut Expression {
        // A TemplateLiteral is made up of 0 or more kTemplateSpan tokens (literal
        // text followed by a substitution expression), finalized by a single
        // kTemplateTail.
        //
        // In terms of draft language, kTemplateSpan may be either the TemplateHead or
        // TemplateMiddle productions, while kTemplateTail is either TemplateTail, or
        // NoSubstitutionTemplate.
        //
        // When parsing a TemplateLiteral, we must have scanned either an initial
        // kTemplateSpan, or a kTemplateTail.
        if tagged {
            // TaggedTemplate expressions prevent the eval compilation cache from being
            // used. This flag is only used if an eval is being parsed.
            Self::set_allow_eval_cache(this, false);
        }
        let forbid_illegal_escapes = !tagged;
        // If we reach a kTemplateTail first, we are parsing a NoSubstitutionTemplate.
        // In this case we may simply consume the token and build a template with a
        // single kTemplateSpan and no expressions.
        if Self::peek(this) == Token::kTemplateTail {
            Self::Consume(this, Token::kTemplateTail);
            let mut pos = Self::position(this);
            let mut ts = Parser::OpenTemplateLiteral(Self::impl_(this), pos);
            let mut is_valid = Self::internal_CheckTemplateEscapes_bool_18fea(this, forbid_illegal_escapes);
            Parser::AddTemplateSpan(Self::impl_(this), &raw mut ts, is_valid, true);
            return Parser::CloseTemplateLiteral(Self::impl_(this), &raw mut ts, start, tag);
        }
        Self::Consume(this, Token::kTemplateSpan);
        let mut pos = Self::position(this);
        let mut ts = Parser::OpenTemplateLiteral(Self::impl_(this), pos);
        let mut is_valid = Self::internal_CheckTemplateEscapes_bool_18fea(this, forbid_illegal_escapes);
        Parser::AddTemplateSpan(Self::impl_(this), &raw mut ts, is_valid, false);
        let mut next: Token_Value = 0;
        // If we open with a kTemplateSpan, we must scan the subsequent expression,
        // and repeat if the following token is a kTemplateSpan as well (in this
        // case, representing a TemplateMiddle).
        let mut arguments_count: i32 = 1; // For `template_object`
        loop {
            next = Self::peek(this);
            let expr_pos = Self::peek_position(this);
            let expression = Self::internal_ParseExpression_691cd(this);
            arguments_count = arguments_count.wrapping_add(1);
            // receiver
            if tagged && arguments_count.wrapping_add(1) > Code::kMaxArguments {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                    Self::impl_(this) as *mut Self,
                    Scanner_Location::new_i32(expr_pos, Self::peek_position(this)),
                    message_template::kTooManyArguments,
                );
                return Parser::FailureExpression(Self::impl_(this));
            }
            Parser::AddTemplateExpression(Self::impl_(this), &raw mut ts, expression);
            if Self::peek(this) != Token::kRightBrace {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                    Self::impl_(this) as *mut Self,
                    Scanner_Location::new_i32(expr_pos, Self::peek_position(this)),
                    message_template::kUnterminatedTemplateExpr,
                );
                return Parser::FailureExpression(Self::impl_(this));
            }
            // If we didn't die parsing that expression, our next token should be a
            // kTemplateSpan or kTemplateTail.
            next = Scanner::ScanTemplateContinuation(Self::scanner(this));
            Self::Next(this);
            pos = Self::position(this);
            is_valid = Self::internal_CheckTemplateEscapes_bool_18fea(this, forbid_illegal_escapes);
            Parser::AddTemplateSpan(Self::impl_(this), &raw mut ts, is_valid, next == Token::kTemplateTail);
            if next != Token::kTemplateSpan {
                break;
            }
        }
        // Once we've reached a kTemplateTail, we can close the TemplateLiteral.
        Parser::CloseTemplateLiteral(Self::impl_(this), &raw mut ts, start, tag)
    }

    /// Checks if the expression is a valid reference expression (e.g., on the
    /// left-hand side of assignments). Although ruled out by ECMA as early errors,
    /// we allow calls for web compatibility and rewrite them to a runtime throw.
    /// Modern language features can be exempted from this hack by passing
    /// early_error = true.
    pub unsafe fn RewriteInvalidReferenceExpression(
        this: *mut Self,
        expression: *mut Expression,
        beg_pos: i32,
        end_pos: i32,
        message: MessageTemplate,
        early_error: bool,
    ) -> *mut Expression {
        if Parser::IsIdentifier(expression) {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                this,
                Scanner_Location::new_i32(beg_pos, end_pos),
                message_template::kStrictEvalArguments,
            );
            return Parser::FailureExpression(Self::impl_(this));
        }
        if (*expression).base.IsCall()
            && !Call::is_tagged_template(AstNode::AsCall(expression as *mut AstNode))
            && !early_error
            && is_sloppy(Self::language_mode(this))
        {
            ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordPatternError_Location_ref_MessageTemplate_574ae(Self::expression_scope(this), &Scanner_Location::new_i32(beg_pos, end_pos), message_template::kInvalidDestructuringTarget);
            // If it is a call, make it a runtime error for legacy web compatibility.
            // Bug: https://bugs.chromium.org/p/v8/issues/detail?id=4480
            // Rewrite `expr' to `expr[throw ReferenceError]'.
            Parser::CountUsage(Self::impl_(this), Isolate::kAssigmentExpressionLHSIsCallInSloppy);
            let error = Parser::NewThrowReferenceError(Self::impl_(this), message, beg_pos);
            return AstNodeFactory::NewProperty(Self::factory(this), expression, error, beg_pos, false)
                as *mut Expression;
        }
        // Tagged templates and other modern language features (which pass early_error
        // = true) are exempt from the web compatibility hack. Throw a regular early
        // error.
        Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
            this,
            Scanner_Location::new_i32(beg_pos, end_pos),
            message,
        );
        Parser::FailureExpression(Self::impl_(this))
    }

    pub unsafe fn ClassifyParameter(this: *mut Self, parameter: *const AstRawString, begin: i32, end: i32) {
        if Parser::IsEvalOrArguments(Self::impl_(this), parameter) {
            ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordStrictModeParameterError_Location_ref_MessageTemplate_370e7(Self::expression_scope(this), &Scanner_Location::new_i32(begin, end), message_template::kStrictEvalArguments);
        }
    }

    pub unsafe fn ClassifyArrowParameter(
        this: *mut Self,
        accumulation_scope: *mut AccumulationScope<ParserTypes_Parser, Parser>,
        position: i32,
        parameter: *mut Expression,
    ) {
        if (*parameter).is_parenthesized()
            || !(Parser::IsIdentifier(parameter)
                || Expression::IsPattern(parameter)
                || (*parameter).base.IsAssignment())
        {
            AccumulationScope::<ParserTypes_Parser, Parser>::internal_ValidateExpression_b8563(accumulation_scope);
            ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordDeclarationError_Location_ref_MessageTemplate_fad3f(Self::expression_scope(this), &Scanner_Location::new_i32(position, Self::end_position(this)), message_template::kInvalidDestructuringTarget);
            return;
        }
        AccumulationScope::<ParserTypes_Parser, Parser>::Accumulate(accumulation_scope);
        if Parser::IsIdentifier(parameter) {
            Self::ClassifyParameter(this, Parser::AsIdentifier(parameter), position, Self::end_position(this));
        } else {
            ExpressionScope::<ParserTypes_Parser, Parser>::RecordNonSimpleParameter(Self::expression_scope(this));
        }
    }

    pub unsafe fn IsValidReferenceExpression(this: *mut Self, expression: *mut Expression) -> bool {
        Self::IsAssignableIdentifier(this, expression) || (*expression).base.IsProperty()
    }

    pub unsafe fn ParsePossibleDestructuringSubPattern(
        this: *mut Self,
        scope: *mut AccumulationScope<ParserTypes_Parser, Parser>,
    ) -> *mut Expression {
        if !scope.is_null() {
            AccumulationScope::<ParserTypes_Parser, Parser>::Accumulate(scope);
        }
        let begin = Self::peek_position(this);
        let _accept_in_scope = rt::scoped(ParserBase_Parser_AcceptINScope::new(this, true));
        let variable_index =
            ExpressionScope::<ParserTypes_Parser, Parser>::variable_list_length(Self::expression_scope(this));
        let result = Self::internal_ParseAssignmentExpressionCoverGrammar_a2d0c(this);
        // Parenthesized identifiers and property references are allowed as part of
        // a larger assignment pattern, even though parenthesized patterns
        // themselves are not allowed, e.g., "[(x)] = []". Only accumulate
        // assignment pattern errors if the parsed expression is more complex.
        if Parser::IsIdentifier(result) {
            if (*result).is_parenthesized() {
                ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordDeclarationError_Location_ref_MessageTemplate_fad3f(Self::expression_scope(this), &Scanner_Location::new_i32(begin, Self::end_position(this)), message_template::kInvalidDestructuringTarget);
            }
            if !Self::IsAssignableIdentifier(this, result) {
                ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordPatternError_Location_ref_MessageTemplate_574ae(Self::expression_scope(this), &Scanner_Location::new_i32(begin, Self::end_position(this)), message_template::kStrictEvalArguments);
            }
            let identifier = Parser::AsIdentifier(result);
            Self::ClassifyParameter(this, identifier, begin, Self::end_position(this));
        } else if (*result).base.IsProperty() {
            ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordDeclarationError_Location_ref_MessageTemplate_fad3f(Self::expression_scope(this), &Scanner_Location::new_i32(begin, Self::end_position(this)), message_template::kInvalidPropertyBindingPattern);
            if !scope.is_null() {
                AccumulationScope::<ParserTypes_Parser, Parser>::internal_ValidateExpression_b8563(scope);
            }
            ExpressionScope::<ParserTypes_Parser, Parser>::DiscardVariablesSince::<
                FuncNameInferrer,
                AstNodeFactory,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(Self::expression_scope(this), variable_index);
        } else if (*result).is_parenthesized() || (!Expression::IsPattern(result) && !(*result).base.IsAssignment()) {
            if !scope.is_null() {
                AccumulationScope::<ParserTypes_Parser, Parser>::internal_ValidateExpression_b8563(scope);
            }
            ExpressionScope::<ParserTypes_Parser, Parser>::internal_RecordPatternError_Location_ref_MessageTemplate_574ae(Self::expression_scope(this), &Scanner_Location::new_i32(begin, Self::end_position(this)), message_template::kInvalidDestructuringTarget);
        }
        result
    }

    /// Magical syntax support.
    pub unsafe fn internal_ParseV8Intrinsic_8d6e0(this: *mut Self) -> *mut Expression {
        // CallRuntime ::
        //   '%' Identifier Arguments

        let pos = Self::peek_position(this);
        Self::Consume(this, Token::kMod);
        // Allow "eval" or "arguments" for backward compatibility.
        let name = Self::internal_ParseIdentifier_d5fa8(this);
        if Self::peek(this) != Token::kLeftParen {
            Self::internal_ReportUnexpectedToken_Value_e5b43(Self::impl_(this) as *mut Self, Self::peek(this));
            return Parser::FailureExpression(Self::impl_(this));
        }
        let mut has_spread = false;
        let mut args = ScopedList::<*mut Expression, *mut rt::c_void>::new(Self::pointer_buffer(this));
        let _args = rt::guard(&raw mut args);
        Self::ParseArguments_ScopedList_Expression_ptr_void_ptr_ptr(
            this,
            &raw mut args,
            &raw mut has_spread,
            kCertainlyNotArrowHead,
        );
        if has_spread {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                this,
                Scanner_Location::new_i32(pos, Self::position(this)),
                message_template::kIntrinsicWithSpread,
            );
            return Parser::FailureExpression(Self::impl_(this));
        }
        Parser::NewV8Intrinsic(Self::impl_(this), name, &raw const args, pos)
    }

    /// TODO(nikolaos, marja): The first argument should not really be passed
    /// by value. The method is expected to add the parsed statements to the
    /// list. This works because in the case of the parser, StatementListT is
    /// a pointer whereas the preparser does not really modify the body.
    #[inline(always)]
    pub unsafe fn ParseStatementList_ScopedList_Statement_ptr_void_ptr_ptr(
        this: *mut Self,
        body: *mut ScopedList<*mut Statement, *mut rt::c_void>,
        end_token: Token_Value,
    ) {
        // StatementList ::
        //   (StatementListItem)* <end_token>
        while Self::peek(this) == Token::kString {
            let mut use_strict = false;
            let token_loc = *Scanner::peek_location(Self::scanner(this));
            if Scanner::NextLiteralExactlyEquals_11(Self::scanner(this), c"use strict".as_ptr() as *const [i8; 11]) {
                use_strict = true;
            }
            let stat = Self::internal_ParseStatementListItem_46090(this);
            if Parser::IsNull::<Statement>(stat) {
                return;
            }
            ScopedList::<*mut Statement, *mut rt::c_void>::Add(body, stat);
            if !Parser::IsStringLiteral(Self::impl_(this), stat, std::ptr::null::<AstRawString>()) {
                break;
            }
            if use_strict {
                // Directive "use strict" (ES5 14.1).
                Self::internal_RaiseLanguageMode_LanguageMode_96333(this, language_mode::kStrict);
                if !Scope::HasSimpleParameters(Self::scope(this)) {
                    // TC39 deemed "use strict" directives to be an error when occurring
                    // in the body of a function with non-simple parameter list, on
                    // 29/7/2015. See:
                    // https://github.com/tc39/notes/blob/main/meetings/2015-07/july-29.md#conclusionresolution
                    Self::internal_ReportMessageAt_Location_MessageTemplate_i8_array_ref_1246_9b183::<11>(
                        Self::impl_(this) as *mut Self,
                        token_loc,
                        message_template::kIllegalLanguageModeDirective,
                        c"use strict".as_ptr() as *const [i8; 11],
                    );
                    return;
                }
            } else {
                // Possibly an unknown directive.
                // Should not change mode, but will increment usage counters
                // as appropriate. Ditto usages below.
                Self::internal_RaiseLanguageMode_LanguageMode_96333(this, language_mode::kSloppy);
            }
        }
        while Self::peek(this) != end_token {
            let stat = Self::internal_ParseStatementListItem_46090(this);
            if Parser::IsNull::<Statement>(stat) {
                return;
            }
            if (*stat).base.IsEmptyStatement() {
                continue;
            }
            ScopedList::<*mut Statement, *mut rt::c_void>::Add(body, stat);
        }
    }

    pub unsafe fn internal_ParseStatementListItem_46090(this: *mut Self) -> *mut Statement {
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
            Token::kFunction => {
                return Self::internal_ParseHoistableDeclaration_ZoneList_const_AstRawString_ptr_ptr_bool_eb3ef(
                    this,
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    false,
                );
            }
            Token::kClass => {
                Self::Consume(this, Token::kClass);
                return Self::internal_ParseClassDeclaration_ZoneList_const_AstRawString_ptr_ptr_bool_a4eca(
                    this,
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    false,
                );
            }
            Token::kVar | Token::kConst => {
                return Self::internal_ParseVariableStatement_VariableDeclarationContext_ZoneList_const_AstRa_bb4d1(
                    this,
                    kStatementListItem,
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                );
            }
            Token::kLet => {
                if Self::IsNextLetKeyword(this) {
                    return Self::internal_ParseVariableStatement_VariableDeclarationContext_ZoneList_const_AstRa_bb4d1(
                        this,
                        kStatementListItem,
                        std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    );
                }
            }
            Token::kUsing => 'switch: {
                if !Self::is_using_allowed(this) {
                    break 'switch;
                }
                if !Scanner::HasLineTerminatorAfterNext(Self::scanner(this))
                    && Token::IsAnyIdentifier(Self::PeekAhead(this))
                {
                    return Self::internal_ParseVariableStatement_VariableDeclarationContext_ZoneList_const_AstRa_bb4d1(
                        this,
                        kStatementListItem,
                        std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    );
                }
            }
            Token::kAwait => 'switch: {
                if !Self::is_await_allowed(this) {
                    break 'switch;
                }
                if !Self::is_using_allowed(this) {
                    break 'switch;
                }
                if !Scanner::HasLineTerminatorAfterNext(Self::scanner(this))
                    && Self::PeekAhead(this) == Token::kUsing
                    && !Scanner::HasLineTerminatorAfterNextNext(Self::scanner(this))
                    && Token::IsAnyIdentifier(Self::PeekAheadAhead(this))
                {
                    return Self::internal_ParseVariableStatement_VariableDeclarationContext_ZoneList_const_AstRa_bb4d1(
                        this,
                        kStatementListItem,
                        std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    );
                }
            }
            Token::kAsync => {
                if Self::PeekAhead(this) == Token::kFunction
                    && !Scanner::HasLineTerminatorAfterNext(Self::scanner(this))
                {
                    Self::Consume(this, Token::kAsync);
                    return Self::internal_ParseAsyncFunctionDeclaration_ZoneList_const_AstRawString_ptr_ptr_bool_338f6(
                        this,
                        std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                        false,
                    );
                }
            }
            _ => {}
        }
        Self::internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_cad0f(
            this,
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            kAllowLabelledFunctionStatement,
        )
    }

    pub unsafe fn internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_cad0f(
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
        let on_1 = Self::peek(this);
        match on_1 {
            Token::kLeftBrace => {
                &raw mut (*Self::internal_ParseBlock_ZoneList_const_AstRawString_ptr_ptr_56154(this, labels)).base.base
            }
            Token::kSemicolon => {
                Self::Next(this);
                AstNodeFactory::EmptyStatement(Self::factory(this)) as *mut Statement
            }
            Token::kIf => Self::internal_ParseIfStatement_ZoneList_const_AstRawString_ptr_ptr_47672(this, labels),
            Token::kDo => Self::internal_ParseDoWhileStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_797e9(
                this, labels, own_labels,
            ),
            Token::kWhile => Self::internal_ParseWhileStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_fbe87(
                this, labels, own_labels,
            ),
            Token::kFor => {
                if Self::is_await_allowed(this) && Self::PeekAhead(this) == Token::kAwait {
                    return Self::internal_ParseForAwaitStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_6dfd1(
                        this, labels, own_labels,
                    );
                }
                Self::internal_ParseForStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_d7cda(
                    this, labels, own_labels,
                )
            }
            Token::kContinue => Self::internal_ParseContinueStatement_bb0a6(this),
            Token::kBreak => Self::internal_ParseBreakStatement_ZoneList_const_AstRawString_ptr_ptr_f7a9d(this, labels),
            Token::kReturn => Self::internal_ParseReturnStatement_62c51(this),
            Token::kThrow => Self::internal_ParseThrowStatement_e2f2c(this),
            Token::kTry => {
                // It is somewhat complicated to have labels on try-statements.
                // When breaking out of a try-finally statement, one must take
                // great care not to treat it as a fall-through. It is much easier
                // just to wrap the entire try-statement in a statement block and
                // put the labels there.
                if labels.is_null() {
                    return Self::internal_ParseTryStatement_a865f(this);
                }
                let mut statements = ScopedList::<*mut Statement, *mut rt::c_void>::new(Self::pointer_buffer(this));
                let _statements = rt::guard(&raw mut statements);
                let result = AstNodeFactory::NewBlock_bool_bool(Self::factory(this), false, true);
                rt::local!(target, ParserBase_Target<Parser, *mut BreakableStatement>);
                ParserBase_Target::<Parser, *mut BreakableStatement>::ctor::<
                    FuncNameInferrer,
                    AstNodeFactory,
                    ParserTypes_Parser,
                    ParserFormalParameters,
                >(
                    target,
                    this,
                    result as *mut BreakableStatement,
                    labels,
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    TARGET_FOR_NAMED_ONLY,
                );
                let _target = rt::guard(target);
                let statement = Self::internal_ParseTryStatement_a865f(this);
                ScopedList::<*mut Statement, *mut rt::c_void>::Add(&raw mut statements, statement);
                Block::InitializeStatements(result, &raw const statements, Self::zone(this));
                &raw mut (*result).base.base
            }
            Token::kWith => Self::internal_ParseWithStatement_ZoneList_const_AstRawString_ptr_ptr_659bc(this, labels),
            Token::kSwitch => {
                Self::internal_ParseSwitchStatement_ZoneList_const_AstRawString_ptr_ptr_d846e(this, labels)
            }
            Token::kFunction => {
                // FunctionDeclaration only allowed as a StatementListItem, not in
                // an arbitrary Statement position. Exceptions such as
                // https://tc39.es/ecma262/#sec-functiondeclarations-in-ifstatement-statement-clauses
                // are handled by calling ParseScopedStatement rather than
                // ParseStatement directly.
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                    Self::impl_(this) as *mut Self,
                    *Scanner::peek_location(Self::scanner(this)),
                    if is_strict(Self::language_mode(this)) {
                        message_template::kStrictFunction
                    } else {
                        message_template::kSloppyFunction
                    },
                );
                std::ptr::null_mut::<Statement>()
            }
            Token::kDebugger => Self::internal_ParseDebuggerStatement_d4754(this),
            Token::kVar => Self::internal_ParseVariableStatement_VariableDeclarationContext_ZoneList_const_AstRa_bb4d1(
                this,
                kStatement,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            ),
            _ => {
                if on_1 == Token::kAsync {
                    if !Parser::HasCheckedSyntax(Self::impl_(this))
                        && !Scanner::HasLineTerminatorAfterNext(Self::scanner(this))
                        && Self::PeekAhead(this) == Token::kFunction
                    {
                        Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                            Self::impl_(this) as *mut Self,
                            *Scanner::peek_location(Self::scanner(this)),
                            message_template::kAsyncFunctionInSingleStatementContext,
                        );
                        return std::ptr::null_mut::<Statement>();
                    }
                }
                Self::internal_ParseExpressionOrLabelledStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_c8d4b(
                    this,
                    labels,
                    own_labels,
                    allow_function,
                )
            }
        }
    }

    pub unsafe fn internal_ParseBlock_ZoneList_const_AstRawString_ptr_ptr_Scope_ptr_5e542(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        block_scope: *mut Scope,
    ) -> *mut Block {
        // Block ::
        //   '{' StatementList '}'

        // Parse the statements and collect escaping labels.
        let body = AstNodeFactory::NewBlock_bool_bool(Self::factory(this), false, !labels.is_null());
        let mut statements = ScopedList::<*mut Statement, *mut rt::c_void>::new(Self::pointer_buffer(this));
        let _statements = rt::guard(&raw mut statements);
        Self::CheckStackOverflow(this);
        {
            let _block_state =
                rt::scoped(ParserBase_BlockState::<Parser>::new_Scope_ptr_ptr(&raw mut (*this).scope_, block_scope));
            Scope::set_start_position(Self::scope(this), Self::peek_position(this));
            rt::local!(target, ParserBase_Target<Parser, *mut BreakableStatement>);
            ParserBase_Target::<Parser, *mut BreakableStatement>::ctor::<
                FuncNameInferrer,
                AstNodeFactory,
                ParserTypes_Parser,
                ParserFormalParameters,
            >(
                target,
                this,
                body as *mut BreakableStatement,
                labels,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                TARGET_FOR_NAMED_ONLY,
            );
            let _target = rt::guard(target);
            Self::internal_Expect_Value_7bf6b(this, Token::kLeftBrace);
            while Self::peek(this) != Token::kRightBrace {
                let stat = Self::internal_ParseStatementListItem_46090(this);
                if Parser::IsNull::<Statement>(stat) {
                    return body;
                }
                if (*stat).base.IsEmptyStatement() {
                    continue;
                }
                ScopedList::<*mut Statement, *mut rt::c_void>::Add(&raw mut statements, stat);
            }
            Self::internal_Expect_Value_7bf6b(this, Token::kRightBrace);
            let end_pos = Self::end_position(this);
            Scope::set_end_position(Self::scope(this), end_pos);
            Parser::RecordBlockSourceRange(Self::impl_(this), body, end_pos);
            Block::set_scope(body, Scope::FinalizeBlockScope(Self::scope(this)));
        }
        Block::InitializeStatements(body, &raw const statements, Self::zone(this));
        body
    }

    pub unsafe fn internal_ParseBlock_ZoneList_const_AstRawString_ptr_ptr_56154(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
    ) -> *mut Block {
        Self::internal_ParseBlock_ZoneList_const_AstRawString_ptr_ptr_Scope_ptr_5e542(
            this,
            labels,
            Self::NewScope(this, BLOCK_SCOPE),
        )
    }

    /// Parse a SubStatement in strict mode, or with an extra block scope in
    /// sloppy mode to handle
    /// https://tc39.es/ecma262/#sec-functiondeclarations-in-ifstatement-statement-clauses
    pub unsafe fn internal_ParseScopedStatement_ZoneList_const_AstRawString_ptr_ptr_cf367(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
        if is_strict(Self::language_mode(this)) || Self::peek(this) != Token::kFunction {
            Self::internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_fd520(
                this,
                labels,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            )
        } else {
            // Make a block around the statement for a lexical binding
            // is introduced by a FunctionDeclaration.
            let _block_state =
                rt::scoped(ParserBase_BlockState::<Parser>::new(Self::zone(this), &raw mut (*this).scope_));
            Scope::set_start_position(Self::scope(this), (*Scanner::location(Self::scanner(this))).beg_pos);
            let block = AstNodeFactory::NewBlock(Self::factory(this), 1, false);
            let body = Self::internal_ParseFunctionDeclaration_8f0d4(this);
            ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(Block::statements(block), body, Self::zone(this));
            Scope::set_end_position(Self::scope(this), Self::end_position(this));
            Block::set_scope(block, Scope::FinalizeBlockScope(Self::scope(this)));
            &raw mut (*block).base.base
        }
    }

    pub unsafe fn internal_ParseVariableStatement_VariableDeclarationContext_ZoneList_const_AstRa_bb4d1(
        this: *mut Self,
        var_context: ParserBase_VariableDeclarationContext,
        names: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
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

        let mut parsing_result = ParserBase_DeclarationParsingResult::<Parser, *mut Expression>::new();
        let _parsing_result = rt::guard(&raw mut parsing_result);
        Self::internal_ParseVariableDeclarations_VariableDeclarationContext_DeclarationParsingRe_4f23f(
            this,
            var_context,
            &raw mut parsing_result,
            names,
        );
        Self::internal_ExpectSemicolon_5b45a(this);
        Parser::BuildInitializationBlock(Self::impl_(this), &raw mut parsing_result)
    }

    pub unsafe fn internal_ParseDebuggerStatement_d4754(this: *mut Self) -> *mut Statement {
        // In ECMA-262 'debugger' is defined as a reserved keyword. In some browser
        // contexts this is used as a statement which invokes the debugger as i a
        // break point is present.
        // DebuggerStatement ::
        //   'debugger' ';'

        let pos = Self::peek_position(this);
        Self::Consume(this, Token::kDebugger);
        Self::internal_ExpectSemicolon_5b45a(this);
        AstNodeFactory::NewDebuggerStatement(Self::factory(this), pos) as *mut Statement
    }

    pub unsafe fn internal_ParseExpressionOrLabelledStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_c8d4b(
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
            Token::kFunction | Token::kLeftBrace => {
                // Always handled by the callers.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            Token::kClass => {
                Self::internal_ReportUnexpectedToken_Value_e5b43(this, Self::Next(this));
                return std::ptr::null_mut::<Statement>();
            }
            Token::kLet => 'switch: {
                let next_next = Self::PeekAhead(this);
                // "let" followed by either "[", "{" or an identifier means a lexical
                // declaration, which should not appear here.
                // However, ASI may insert a line break before an identifier or a brace.
                if next_next != Token::kLeftBracket
                    && ((next_next != Token::kLeftBrace && next_next != Token::kIdentifier)
                        || Scanner::HasLineTerminatorAfterNext((*this).scanner_))
                {
                    break 'switch;
                }
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                    Self::impl_(this) as *mut Self,
                    *Scanner::peek_location(Self::scanner(this)),
                    message_template::kUnexpectedLexicalDeclaration,
                );
                return std::ptr::null_mut::<Statement>();
            }
            _ => {}
        }
        let starts_with_identifier = Self::peek_any_identifier(this);
        let expr: *mut Expression;
        {
            // Effectively inlines ParseExpression, so potential labels can be extracted
            // from expression_scope.
            rt::local!(expression_scope, ExpressionParsingScope<ParserTypes_Parser, Parser>);
            ExpressionParsingScope::<ParserTypes_Parser, Parser>::ctor(
                expression_scope,
                Self::impl_(this),
                kExpression,
            );
            let _expression_scope = rt::guard(expression_scope);
            let _scope = rt::scoped(ParserBase_Parser_AcceptINScope::new(this, true));
            expr = Self::internal_ParseExpressionCoverGrammar_78b35(this);
            ExpressionParsingScope::<ParserTypes_Parser, Parser>::internal_ValidateExpression_35b13(expression_scope);
            if Self::peek(this) == Token::kColon && starts_with_identifier && Parser::IsIdentifier(expr) {
                // The whole expression was a single identifier, and not, e.g.,
                // something starting with an identifier or a parenthesized identifier.
                let label = (*ScopedList_pair_VariableProxy_ptr_i32::internal_at_i32_c8f19(
                    ExpressionParsingScope::<ParserTypes_Parser, Parser>::variable_list(expression_scope),
                    0,
                ))
                .first;
                Self::internal_DeclareLabel_ZoneList_const_AstRawString_ptr_ptr_ptr_ZoneLis_097e4(
                    Self::impl_(this) as *mut Self,
                    &raw mut labels,
                    &raw mut own_labels,
                    VariableProxy::raw_name(label),
                );
                // Remove the "ghost" variable that turned out to be a label from the top
                // scope. This way, we don't try to resolve it during the scope
                // processing.
                Scope::DeleteUnresolved(Self::scope(this), label);
                Self::Consume(this, Token::kColon);
                // https://tc39.es/ecma262/#sec-labelled-function-declarations Labelled
                // Function Declarations
                if Self::peek(this) == Token::kFunction
                    && is_sloppy(Self::language_mode(this))
                    && allow_function == kAllowLabelledFunctionStatement
                {
                    return Self::internal_ParseFunctionDeclaration_8f0d4(this);
                }
                return Self::internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_cad0f(
                    this,
                    labels,
                    own_labels,
                    allow_function,
                );
            }
        }
        // We allow a native function declaration if we're parsing the source for an
        // extension. A native function declaration starts with "native function"
        // with no line-terminator between the two words.
        if Parser::ParsingExtension(Self::impl_(this))
            && Self::peek(this) == Token::kFunction
            && !Scanner::HasLineTerminatorBeforeNext(Self::scanner(this))
            && Parser::IsNative(Self::impl_(this), expr)
            && !Scanner::literal_contains_escapes(Self::scanner(this))
        {
            return Self::internal_ParseNativeDeclaration_7e416(this);
        }
        // Parsed expression statement, followed by semicolon.
        Self::internal_ExpectSemicolon_5b45a(this);
        if (*expr).base.IsFailureExpression() {
            return std::ptr::null_mut::<Statement>();
        }
        AstNodeFactory::NewExpressionStatement(Self::factory(this), expr, pos) as *mut Statement
    }

    pub unsafe fn internal_ParseIfStatement_ZoneList_const_AstRawString_ptr_ptr_47672(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
        // IfStatement ::
        //   'if' '(' Expression ')' Statement ('else' Statement)?

        let pos = Self::peek_position(this);
        Self::Consume(this, Token::kIf);
        Self::internal_Expect_Value_7bf6b(this, Token::kLeftParen);
        let condition = Self::internal_ParseExpression_691cd(this);
        Self::internal_Expect_Value_7bf6b(this, Token::kRightParen);
        let mut then_range = SourceRange::new();
        let mut else_range = SourceRange::new();
        let then_statement: *mut Statement = {
            let _range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut then_range));
            // Make a copy of {labels} to avoid conflicts with any
            // labels that may be applied to the else clause below.
            let labels_copy: *mut ZoneList<*const AstRawString> = if labels.is_null() {
                labels
            } else {
                Zone::internal_New_T_102_41a51::<ZoneList<*const AstRawString>>(
                    Self::zone(this),
                    ZoneList::<*const AstRawString>::new_ZoneList_const_AstRawString_ptr_ref(labels, Self::zone(this)),
                )
            };
            Self::internal_ParseScopedStatement_ZoneList_const_AstRawString_ptr_ptr_cf367(this, labels_copy)
        };
        let else_statement: *mut Statement;
        if Self::Check(this, Token::kElse) {
            else_statement =
                Self::internal_ParseScopedStatement_ZoneList_const_AstRawString_ptr_ptr_cf367(this, labels);
            else_range = SourceRange::ContinuationOf(then_range, Self::end_position(this));
        } else {
            else_statement = AstNodeFactory::EmptyStatement(Self::factory(this)) as *mut Statement;
        }
        let stmt = AstNodeFactory::NewIfStatement(Self::factory(this), condition, then_statement, else_statement, pos)
            as *mut Statement;
        Parser::RecordIfStatementSourceRange(Self::impl_(this), stmt, &raw const then_range, &raw const else_range);
        stmt
    }

    pub unsafe fn internal_ParseContinueStatement_bb0a6(this: *mut Self) -> *mut Statement {
        // ContinueStatement ::
        //   'continue' Identifier? ';'

        let pos = Self::peek_position(this);
        Self::Consume(this, Token::kContinue);
        let mut label: *const AstRawString = std::ptr::null::<AstRawString>();
        let tok = Self::peek(this);
        if !Scanner::HasLineTerminatorBeforeNext(Self::scanner(this)) && !Token::IsAutoSemicolon(tok) {
            // ECMA allows "eval" or "arguments" as labels even in strict mode.
            label = Self::internal_ParseIdentifier_d5fa8(this);
        }
        let target = Self::LookupContinueTarget(this, label);
        if Parser::IsNull::<IterationStatement>(target) {
            // Illegal continue statement.
            let mut message = message_template::kIllegalContinue;
            let breakable_target = Self::LookupBreakTarget(this, label);
            if Parser::IsNull_const_AstRawString_ptr(label) {
                message = message_template::kNoIterationStatement;
            } else if Parser::IsNull::<BreakableStatement>(breakable_target) {
                message = message_template::kUnknownLabel;
            }
            Self::internal_ReportMessage_const_AstRawString_ptr_MessageTemplate_AstRawString_ptr_ref_1241_550df(
                this, message, label,
            );
            return std::ptr::null_mut::<Statement>();
        }
        Self::internal_ExpectSemicolon_5b45a(this);
        let stmt = &raw mut (*AstNodeFactory::NewContinueStatement(Self::factory(this), target, pos)).base.base;
        Parser::RecordJumpStatementSourceRange(Self::impl_(this), stmt, Self::end_position(this));
        stmt
    }

    pub unsafe fn internal_ParseBreakStatement_ZoneList_const_AstRawString_ptr_ptr_f7a9d(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
        // BreakStatement ::
        //   'break' Identifier? ';'

        let pos = Self::peek_position(this);
        Self::Consume(this, Token::kBreak);
        let mut label: *const AstRawString = std::ptr::null::<AstRawString>();
        let tok = Self::peek(this);
        if !Scanner::HasLineTerminatorBeforeNext(Self::scanner(this)) && !Token::IsAutoSemicolon(tok) {
            // ECMA allows "eval" or "arguments" as labels even in strict mode.
            label = Self::internal_ParseIdentifier_d5fa8(this);
        }
        // Parse labeled break statements that target themselves into
        // empty statements, e.g. 'l1: l2: l3: break l2;'
        if !Parser::IsNull_const_AstRawString_ptr(label)
            && Self::ContainsLabel(
                Self::impl_(this) as *mut Self,
                labels,
                Parser::GetRawNameFromIdentifier(Self::impl_(this), label),
            )
        {
            Self::internal_ExpectSemicolon_5b45a(this);
            return AstNodeFactory::EmptyStatement(Self::factory(this)) as *mut Statement;
        }
        let target = Self::LookupBreakTarget(this, label);
        if Parser::IsNull::<BreakableStatement>(target) {
            // Illegal break statement.
            let mut message = message_template::kIllegalBreak;
            if !Parser::IsNull_const_AstRawString_ptr(label) {
                message = message_template::kUnknownLabel;
            }
            Self::internal_ReportMessage_const_AstRawString_ptr_MessageTemplate_AstRawString_ptr_ref_1241_550df(
                this, message, label,
            );
            return std::ptr::null_mut::<Statement>();
        }
        Self::internal_ExpectSemicolon_5b45a(this);
        let stmt = &raw mut (*AstNodeFactory::NewBreakStatement(Self::factory(this), target, pos)).base.base;
        Parser::RecordJumpStatementSourceRange(Self::impl_(this), stmt, Self::end_position(this));
        stmt
    }

    pub unsafe fn internal_ParseReturnStatement_62c51(this: *mut Self) -> *mut Statement {
        // ReturnStatement ::
        //   'return' [no line terminator] Expression? ';'

        // Consume the return token. It is necessary to do that before
        // reporting any errors on it, because of the way errors are
        // reported (underlining).
        Self::Consume(this, Token::kReturn);
        let loc = *Scanner::location(Self::scanner(this));
        match Scope::scope_type(Self::GetDeclarationScope(this) as *const Scope) {
            SCRIPT_SCOPE | REPL_MODE_SCOPE | EVAL_SCOPE | MODULE_SCOPE => {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                    Self::impl_(this) as *mut Self,
                    loc,
                    message_template::kIllegalReturn,
                );
                return std::ptr::null_mut::<Statement>();
            }
            BLOCK_SCOPE => {
                // Class static blocks disallow return. They are their own var scopes and
                // have a varblock scope.
                if IsClassStaticInitializerFunction(ParserBase_FunctionState::<Parser, *mut BreakableStatement>::kind(
                    (*this).function_state_,
                )) {
                    Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                        Self::impl_(this) as *mut Self,
                        loc,
                        message_template::kIllegalReturn,
                    );
                    return std::ptr::null_mut::<Statement>();
                }
            }
            _ => {}
        }
        let tok = Self::peek(this);
        let mut return_value: *mut Expression = std::ptr::null_mut::<Expression>();
        if !Scanner::HasLineTerminatorBeforeNext(Self::scanner(this)) && !Token::IsAutoSemicolon(tok) {
            return_value = Self::internal_ParseExpression_691cd(this);
        }
        Self::internal_ExpectSemicolon_5b45a(this);
        let continuation_pos = Self::end_position(this);
        let stmt = Self::BuildReturnStatement(this, return_value, loc.beg_pos, continuation_pos);
        Parser::RecordJumpStatementSourceRange(Self::impl_(this), stmt, Self::end_position(this));
        stmt
    }

    pub unsafe fn internal_ParseWithStatement_ZoneList_const_AstRawString_ptr_ptr_659bc(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
        // WithStatement ::
        //   'with' '(' Expression ')' Statement

        Self::Consume(this, Token::kWith);
        let pos = Self::position(this);
        if is_strict(Self::language_mode(this)) {
            Self::internal_ReportMessage_MessageTemplate_1241_bfab2(this, message_template::kStrictWith);
            return std::ptr::null_mut::<Statement>();
        }
        Parser::CountUsage(Self::impl_(this), Isolate::kWithStatement);
        Self::internal_Expect_Value_7bf6b(this, Token::kLeftParen);
        let expr = Self::internal_ParseExpression_691cd(this);
        Self::internal_Expect_Value_7bf6b(this, Token::kRightParen);
        let with_scope = Self::NewScope(this, WITH_SCOPE);
        let body: *mut Statement;
        {
            let _block_state =
                rt::scoped(ParserBase_BlockState::<Parser>::new_Scope_ptr_ptr(&raw mut (*this).scope_, with_scope));
            Scope::set_start_position(with_scope, Self::position(this));
            body = Self::internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_fd520(
                this,
                labels,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            );
            Scope::set_end_position(with_scope, Self::end_position(this));
        }
        AstNodeFactory::NewWithStatement(Self::factory(this), with_scope, expr, body, pos) as *mut Statement
    }

    pub unsafe fn internal_ParseDoWhileStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_797e9(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
        // DoStatement ::
        //   'do' Statement 'while' '(' Expression ')' ';'
        let _loop_scope = rt::scoped(ParserBase_FunctionState_LoopScope::<Parser, *mut BreakableStatement>::new(
            (*this).function_state_,
        ));
        let loop_ = AstNodeFactory::NewDoWhileStatement(Self::factory(this), Self::peek_position(this));
        rt::local!(target, ParserBase_Target<Parser, *mut BreakableStatement>);
        ParserBase_Target::<Parser, *mut BreakableStatement>::ctor::<
            FuncNameInferrer,
            AstNodeFactory,
            ParserTypes_Parser,
            ParserFormalParameters,
        >(target, this, &raw mut (*loop_).base.base, labels, own_labels, TARGET_FOR_ANONYMOUS);
        let _target = rt::guard(target);
        let mut body_range = SourceRange::new();
        Self::Consume(this, Token::kDo);
        Self::CheckStackOverflow(this);
        let body: *mut Statement = {
            let _range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut body_range));
            Self::internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_fd520(
                this,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            )
        };
        Self::internal_Expect_Value_7bf6b(this, Token::kWhile);
        Self::internal_Expect_Value_7bf6b(this, Token::kLeftParen);
        let cond = Self::internal_ParseExpression_691cd(this);
        Self::internal_Expect_Value_7bf6b(this, Token::kRightParen);
        // Allow do-statements to be terminated with and without
        // semi-colons. This allows code such as 'do;while(0)return' to
        // parse, which would not be the case if we had used the
        // ExpectSemicolon() functionality here.
        Self::Check(this, Token::kSemicolon);
        DoWhileStatement::Initialize(loop_, cond, body);
        Parser::RecordIterationStatementSourceRange(
            Self::impl_(this),
            loop_ as *mut IterationStatement,
            &raw const body_range,
        );
        &raw mut (*loop_).base.base.base
    }

    pub unsafe fn internal_ParseWhileStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_fbe87(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
        // WhileStatement ::
        //   'while' '(' Expression ')' Statement
        let _loop_scope = rt::scoped(ParserBase_FunctionState_LoopScope::<Parser, *mut BreakableStatement>::new(
            (*this).function_state_,
        ));
        let loop_ = AstNodeFactory::NewWhileStatement(Self::factory(this), Self::peek_position(this));
        rt::local!(target, ParserBase_Target<Parser, *mut BreakableStatement>);
        ParserBase_Target::<Parser, *mut BreakableStatement>::ctor::<
            FuncNameInferrer,
            AstNodeFactory,
            ParserTypes_Parser,
            ParserFormalParameters,
        >(target, this, &raw mut (*loop_).base.base, labels, own_labels, TARGET_FOR_ANONYMOUS);
        let _target = rt::guard(target);
        let mut body_range = SourceRange::new();
        Self::Consume(this, Token::kWhile);
        Self::internal_Expect_Value_7bf6b(this, Token::kLeftParen);
        let cond = Self::internal_ParseExpression_691cd(this);
        Self::internal_Expect_Value_7bf6b(this, Token::kRightParen);
        let body: *mut Statement = {
            let _range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut body_range));
            Self::internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_fd520(
                this,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            )
        };
        WhileStatement::Initialize(loop_, cond, body);
        Parser::RecordIterationStatementSourceRange(
            Self::impl_(this),
            loop_ as *mut IterationStatement,
            &raw const body_range,
        );
        &raw mut (*loop_).base.base.base
    }

    pub unsafe fn internal_ParseThrowStatement_e2f2c(this: *mut Self) -> *mut Statement {
        // ThrowStatement ::
        //   'throw' Expression ';'

        Self::Consume(this, Token::kThrow);
        let pos = Self::position(this);
        if Scanner::HasLineTerminatorBeforeNext(Self::scanner(this)) {
            Self::internal_ReportMessage_MessageTemplate_1241_bfab2(this, message_template::kNewlineAfterThrow);
            return std::ptr::null_mut::<Statement>();
        }
        let exception = Self::internal_ParseExpression_691cd(this);
        Self::internal_ExpectSemicolon_5b45a(this);
        let stmt = Parser::NewThrowStatement(Self::impl_(this), exception, pos);
        Parser::RecordThrowSourceRange(Self::impl_(this), stmt, Self::end_position(this));
        stmt
    }

    pub unsafe fn internal_ParseSwitchStatement_ZoneList_const_AstRawString_ptr_ptr_d846e(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
        // SwitchStatement ::
        //   'switch' '(' Expression ')' '{' CaseClause* '}'
        // CaseClause ::
        //   'case' Expression ':' StatementList
        //   'default' ':' StatementList
        let switch_pos = Self::peek_position(this);
        Self::Consume(this, Token::kSwitch);
        Self::internal_Expect_Value_7bf6b(this, Token::kLeftParen);
        let tag = Self::internal_ParseExpression_691cd(this);
        Self::internal_Expect_Value_7bf6b(this, Token::kRightParen);
        let switch_statement = AstNodeFactory::NewSwitchStatement(Self::factory(this), tag, switch_pos);
        {
            let _cases_block_state =
                rt::scoped(ParserBase_BlockState::<Parser>::new(Self::zone(this), &raw mut (*this).scope_));
            Scope::set_start_position(Self::scope(this), Self::peek_position(this));
            Scope::SetNonlinear(Self::scope(this));
            rt::local!(target, ParserBase_Target<Parser, *mut BreakableStatement>);
            ParserBase_Target::<Parser, *mut BreakableStatement>::ctor::<
                FuncNameInferrer,
                AstNodeFactory,
                ParserTypes_Parser,
                ParserFormalParameters,
            >(
                target,
                this,
                switch_statement as *mut BreakableStatement,
                labels,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                TARGET_FOR_ANONYMOUS,
            );
            let _target = rt::guard(target);
            let mut default_seen = false;
            Self::internal_Expect_Value_7bf6b(this, Token::kLeftBrace);
            while Self::peek(this) != Token::kRightBrace {
                // An empty label indicates the default case.
                let mut label: *mut Expression = std::ptr::null_mut::<Expression>();
                let mut statements = ScopedList::<*mut Statement, *mut rt::c_void>::new(Self::pointer_buffer(this));
                let _statements = rt::guard(&raw mut statements);
                let mut clause_range = SourceRange::new();
                {
                    let _range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut clause_range));
                    if Self::Check(this, Token::kCase) {
                        label = Self::internal_ParseExpression_691cd(this);
                    } else {
                        Self::internal_Expect_Value_7bf6b(this, Token::kDefault);
                        if default_seen {
                            Self::internal_ReportMessage_MessageTemplate_1241_bfab2(
                                this,
                                message_template::kMultipleDefaultsInSwitch,
                            );
                            return std::ptr::null_mut::<Statement>();
                        }
                        default_seen = true;
                    }
                    Self::internal_Expect_Value_7bf6b(this, Token::kColon);
                    while Self::peek(this) != Token::kCase
                        && Self::peek(this) != Token::kDefault
                        && Self::peek(this) != Token::kRightBrace
                    {
                        let stat = Self::internal_ParseStatementListItem_46090(this);
                        if Parser::IsNull::<Statement>(stat) {
                            return stat;
                        }
                        if (*stat).base.IsEmptyStatement() {
                            continue;
                        }
                        ScopedList::<*mut Statement, *mut rt::c_void>::Add(&raw mut statements, stat);
                    }
                }
                let clause = AstNodeFactory::NewCaseClause(Self::factory(this), label, &raw const statements);
                Parser::RecordCaseClauseSourceRange(Self::impl_(this), clause, &raw const clause_range);
                ZoneList::<*mut CaseClause>::internal_Add_T_Zone_ptr_6ae47(
                    SwitchStatement::cases(switch_statement),
                    clause,
                    Self::zone(this),
                );
            }
            Self::internal_Expect_Value_7bf6b(this, Token::kRightBrace);
            let end_pos = Self::end_position(this);
            Scope::set_end_position(Self::scope(this), end_pos);
            Parser::RecordSwitchStatementSourceRange(
                Self::impl_(this),
                &raw mut (*switch_statement).base.base,
                end_pos,
            );
            let switch_scope = Scope::FinalizeBlockScope(Self::scope(this));
            if !switch_scope.is_null() {
                // Switch scopes are nonlinear, so we need to set the initializer position
                // to kMaxInt and force hole initialization for lexical variables to
                // prevent hole checks and TDZ hole initialization from being elided.
                let range_1 = Scope::locals(switch_scope);
                let mut begin_1 = ThreadedListBase_Variable_EmptyBase::base_begin_1acd5(range_1);
                let end_1 = ThreadedListBase_Variable_EmptyBase::end(range_1);
                while !begin_1.op_eq(end_1) {
                    let var = *ThreadedListBase_Variable_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
                    Variable::set_initializer_position(var, kMaxInt);
                    if Variable::initialization_flag(var) == kNeedsInitialization {
                        Variable::ForceHoleInitialization(var, Variable::kHasHoleCheckUseInSameClosureScope);
                    }
                    ThreadedListBase_Variable_EmptyBase_Iterator_::base_op_inc_b3c1c(&raw mut begin_1);
                }
                return Parser::RewriteSwitchStatement(Self::impl_(this), switch_statement, switch_scope);
            }
            &raw mut (*switch_statement).base.base
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ParseTryStatement_a865f(this: *mut Self) -> *mut Statement {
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

        Self::Consume(this, Token::kTry);
        let pos = Self::position(this);
        let try_block = Self::internal_ParseBlock_ZoneList_const_AstRawString_ptr_ptr_56154(
            this,
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
        );
        let mut catch_info = ParserBase_CatchInfo::<Parser, *mut Expression>::new(this);
        if Self::peek(this) != Token::kCatch && Self::peek(this) != Token::kFinally {
            Self::internal_ReportMessage_MessageTemplate_1241_bfab2(this, message_template::kNoCatchOrFinally);
            return std::ptr::null_mut::<Statement>();
        }
        let mut catch_range = SourceRange::new();
        let mut finally_range = SourceRange::new();
        let mut catch_block: *mut Block = std::ptr::null_mut::<Block>();
        {
            let _catch_range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut catch_range));
            if Self::Check(this, Token::kCatch) {
                let has_binding = Self::Check(this, Token::kLeftParen);
                if has_binding {
                    catch_info.scope = Self::NewScope(this, CATCH_SCOPE);
                    Scope::set_start_position(catch_info.scope, Self::position(this));
                    {
                        let _catch_block_state = rt::scoped(ParserBase_BlockState::<Parser>::new_Scope_ptr_ptr(
                            &raw mut (*this).scope_,
                            catch_info.scope,
                        ));
                        let mut catch_statements =
                            ScopedList::<*mut Statement, *mut rt::c_void>::new(Self::pointer_buffer(this));
                        let _catch_statements = rt::guard(&raw mut catch_statements);
                        // Create a block scope to hold any lexical declarations created
                        // as part of destructuring the catch parameter.
                        {
                            let _catch_variable_block_state = rt::scoped(ParserBase_BlockState::<Parser>::new(
                                Self::zone(this),
                                &raw mut (*this).scope_,
                            ));
                            Scope::set_start_position(Self::scope(this), Self::peek_position(this));
                            if Self::peek_any_identifier(this) {
                                let identifier = Self::internal_ParseNonRestrictedIdentifier_a049b(this);
                                if Self::has_error(this) {
                                    return std::ptr::null_mut::<Statement>();
                                }
                                catch_info.variable =
                                    Parser::DeclareCatchVariableName(Self::impl_(this), catch_info.scope, identifier);
                            } else {
                                catch_info.variable = Scope::DeclareCatchVariableName(
                                    catch_info.scope,
                                    AstValueFactory::dot_catch_string(Self::ast_value_factory(this)),
                                );
                                let mut declaration_it =
                                    ThreadedListBase_Declaration_EmptyBase::end(Scope::declarations(Self::scope(this)));
                                rt::local!(destructuring, VariableDeclarationParsingScope<ParserTypes_Parser, Parser>);
                                VariableDeclarationParsingScope::<ParserTypes_Parser, Parser>::ctor(
                                    destructuring,
                                    Self::impl_(this),
                                    variable_mode::kLet,
                                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                                );
                                let _destructuring = rt::guard(destructuring);
                                catch_info.pattern = Self::internal_ParseBindingPattern_5657b(this);
                                let initializer_position = Self::end_position(this);
                                let declaration_end =
                                    ThreadedListBase_Declaration_EmptyBase::end(Scope::declarations(Self::scope(this)));
                                while !declaration_it.op_eq(declaration_end) {
                                    Variable::set_initializer_position(
                                        Declaration::var(ThreadedListBase_Declaration_EmptyBase_Iterator_::op_arrow(
                                            &raw mut declaration_it,
                                        )),
                                        initializer_position,
                                    );
                                    ThreadedListBase_Declaration_EmptyBase_Iterator_::base_op_inc_7d594(
                                        &raw mut declaration_it,
                                    );
                                }
                                if Self::has_error(this) {
                                    return std::ptr::null_mut::<Statement>();
                                }
                                ScopedList::<*mut Statement, *mut rt::c_void>::Add(
                                    &raw mut catch_statements,
                                    &raw mut (*Parser::RewriteCatchPattern(Self::impl_(this), &raw mut catch_info))
                                        .base
                                        .base,
                                );
                            }
                            Self::internal_Expect_Value_7bf6b(this, Token::kRightParen);
                            let inner_block = Self::internal_ParseBlock_ZoneList_const_AstRawString_ptr_ptr_56154(
                                this,
                                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                            );
                            ScopedList::<*mut Statement, *mut rt::c_void>::Add(
                                &raw mut catch_statements,
                                &raw mut (*inner_block).base.base,
                            );
                            // Check for `catch(e) { let e; }` and similar errors.
                            if !Parser::HasCheckedSyntax(Self::impl_(this)) {
                                let inner_scope = Block::scope(inner_block);
                                if !inner_scope.is_null() {
                                    let mut conflict: *const AstRawString = std::ptr::null::<AstRawString>();
                                    if Parser::IsNull::<Expression>(catch_info.pattern) {
                                        let name = Variable::raw_name(catch_info.variable);
                                        if !Scope::LookupLocal(inner_scope, name).is_null() {
                                            conflict = name;
                                        }
                                    } else {
                                        conflict = Scope::FindVariableDeclaredIn(
                                            inner_scope,
                                            Self::scope(this),
                                            variable_mode::kVar,
                                        );
                                    }
                                    if !conflict.is_null() {
                                        Parser::ReportVarRedeclarationIn(Self::impl_(this), conflict, inner_scope);
                                    }
                                }
                            }
                            Scope::set_end_position(Self::scope(this), Self::end_position(this));
                            catch_block = AstNodeFactory::NewBlock_bool_ScopedList_Statement_ptr_void_ptr_ref(
                                Self::factory(this),
                                false,
                                &raw const catch_statements,
                            );
                            Block::set_scope(catch_block, Scope::FinalizeBlockScope(Self::scope(this)));
                        }
                    }
                    Scope::set_end_position(catch_info.scope, Self::end_position(this));
                } else {
                    catch_block = Self::internal_ParseBlock_ZoneList_const_AstRawString_ptr_ptr_56154(
                        this,
                        std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    );
                }
            }
        }
        let mut finally_block: *mut Block = std::ptr::null_mut::<Block>();
        {
            let _range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut finally_range));
            if Self::Check(this, Token::kFinally) {
                finally_block = Self::internal_ParseBlock_ZoneList_const_AstRawString_ptr_ptr_56154(
                    this,
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                );
            }
        }
        if Self::has_error(this) {
            return std::ptr::null_mut::<Statement>();
        }
        Parser::RewriteTryStatement(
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

    pub unsafe fn internal_ParseForStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_d7cda(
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
        let _loop_scope = rt::scoped(ParserBase_FunctionState_LoopScope::<Parser, *mut BreakableStatement>::new(
            (*this).function_state_,
        ));
        let stmt_pos = Self::peek_position(this);
        let mut for_info = ParserBase_ForInfo::<Parser, *mut Expression>::new::<
            FuncNameInferrer,
            AstNodeFactory,
            ParserTypes_Parser,
            ParserFormalParameters,
            *mut BreakableStatement,
        >(this);
        let _for_info = rt::guard(&raw mut for_info);
        Self::Consume(this, Token::kFor);
        Self::internal_Expect_Value_7bf6b(this, Token::kLeftParen);
        let starts_with_let = Self::peek(this) == Token::kLet;
        let starts_with_using_or_await_using_keyword = Self::IfStartsWithUsingOrAwaitUsingKeyword(this);
        if Self::peek(this) == Token::kConst
            || (starts_with_let && Self::IsNextLetKeyword(this))
            || starts_with_using_or_await_using_keyword
        {
            // The initializer contains lexical declarations,
            // so create an in-between scope.
            let _for_state =
                rt::scoped(ParserBase_BlockState::<Parser>::new(Self::zone(this), &raw mut (*this).scope_));
            Scope::set_start_position(Self::scope(this), Self::position(this));
            // Also record whether inner functions or evals are found inside
            // this loop, as this information is used to simplify the desugaring
            // if none are found.
            let _recording_scope = rt::scoped(ParserBase_FunctionState_FunctionOrEvalRecordingScope::<
                Parser,
                *mut BreakableStatement,
            >::new((*this).function_state_));
            // Create an inner block scope which will be the parent scope of scopes
            // possibly created by ParseVariableDeclarations.
            let inner_block_scope = Self::NewScope(this, BLOCK_SCOPE);
            Scope::set_start_position(inner_block_scope, Self::end_position(this));
            {
                let _inner_state = rt::scoped(ParserBase_BlockState::<Parser>::new_Scope_ptr_ptr(
                    &raw mut (*this).scope_,
                    inner_block_scope,
                ));
                Self::internal_ParseVariableDeclarations_VariableDeclarationContext_DeclarationParsingRe_4f23f(
                    this,
                    kForStatement,
                    &raw mut for_info.parsing_result,
                    &raw mut for_info.bound_names,
                );
            }
            for_info.position = Self::position(this);
            if Self::CheckInOrOf(this, &raw mut for_info.mode) {
                Scope::set_is_hidden(Self::scope(this));
                if starts_with_using_or_await_using_keyword && for_info.mode == ForEachStatement::ENUMERATE {
                    Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                        Self::impl_(this) as *mut Self,
                        *Scanner::location(Self::scanner(this)),
                        message_template::kInvalidUsingInForInLoop,
                    );
                }
                return Self::internal_ParseForEachStatementWithDeclarations_i32_ForInfo_ptr_ZoneList_const_AstRawString_ptr_d494c(this, stmt_pos, &raw mut for_info, labels, own_labels, inner_block_scope);
            }
            Self::internal_Expect_Value_7bf6b(this, Token::kSemicolon);
            // Parse the remaining code in the inner block scope since the declaration
            // above was parsed there. We'll finalize the unnecessary outer block scope
            // after parsing the rest of the loop.
            let result: *mut Statement = {
                let _inner_state_2 = rt::scoped(ParserBase_BlockState::<Parser>::new_Scope_ptr_ptr(
                    &raw mut (*this).scope_,
                    inner_block_scope,
                ));
                let mut init = Parser::BuildInitializationBlock(Self::impl_(this), &raw mut for_info.parsing_result);
                Self::ParseStandardForLoopWithLexicalDeclarations(
                    this,
                    stmt_pos,
                    init,
                    &raw mut for_info,
                    labels,
                    own_labels,
                )
            };
            Scope::FinalizeBlockScope(Self::scope(this));
            return result;
        }
        let mut init: *mut Statement = std::ptr::null_mut::<Statement>();
        if Self::peek(this) == Token::kVar {
            Self::internal_ParseVariableDeclarations_VariableDeclarationContext_DeclarationParsingRe_4f23f(
                this,
                kForStatement,
                &raw mut for_info.parsing_result,
                &raw mut for_info.bound_names,
            );
            for_info.position = Self::position(this);
            if Self::CheckInOrOf(this, &raw mut for_info.mode) {
                return Self::internal_ParseForEachStatementWithDeclarations_i32_ForInfo_ptr_ZoneList_const_AstRawString_ptr_d494c(this, stmt_pos, &raw mut for_info, labels, own_labels, Self::scope(this));
            }
            init = Parser::BuildInitializationBlock(Self::impl_(this), &raw mut for_info.parsing_result);
        } else if Self::peek(this) != Token::kSemicolon {
            // The initializer does not contain declarations.
            let next_loc = *Scanner::peek_location(Self::scanner(this));
            let lhs_beg_pos = next_loc.beg_pos;
            let lhs_end_pos: i32;
            let is_for_each: bool;
            let mut expression: *mut Expression;
            {
                rt::local!(parsing_scope, ExpressionParsingScope<ParserTypes_Parser, Parser>);
                ExpressionParsingScope::<ParserTypes_Parser, Parser>::ctor(
                    parsing_scope,
                    Self::impl_(this),
                    kExpression,
                );
                let _parsing_scope = rt::guard(parsing_scope);
                let _scope = rt::scoped(ParserBase_Parser_AcceptINScope::new(this, false));
                expression = Self::internal_ParseExpressionCoverGrammar_78b35(this);
                // `for (async of` is disallowed but `for (async.x of` is allowed, so
                // check if the token is kAsync after parsing the expression.
                let expression_is_async =
                    Parser::IsIdentifier(expression) && Scanner::current_token(Self::scanner(this)) == Token::kAsync;
                // Initializer is reference followed by in/of.
                lhs_end_pos = Self::end_position(this);
                is_for_each = Self::CheckInOrOf(this, &raw mut for_info.mode);
                if is_for_each {
                    if (starts_with_let || expression_is_async) && for_info.mode == ForEachStatement::ITERATE {
                        Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                            Self::impl_(this) as *mut Self,
                            next_loc,
                            if starts_with_let { message_template::kForOfLet } else { message_template::kForOfAsync },
                        );
                        return std::ptr::null_mut::<Statement>();
                    }
                    if Expression::IsPattern(expression) {
                        ExpressionParsingScope::<ParserTypes_Parser, Parser>::ValidatePattern_Expression_ptr(
                            parsing_scope,
                            expression,
                            lhs_beg_pos,
                            lhs_end_pos,
                            0,
                        );
                    } else {
                        expression = ExpressionParsingScope::<ParserTypes_Parser, Parser>::ValidateAndRewriteReference(
                            parsing_scope,
                            expression,
                            lhs_beg_pos,
                            lhs_end_pos,
                        );
                    }
                } else {
                    ExpressionParsingScope::<ParserTypes_Parser, Parser>::internal_ValidateExpression_35b13(
                        parsing_scope,
                    );
                }
            }
            if is_for_each {
                return Self::ParseForEachStatementWithoutDeclarations(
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
            init =
                AstNodeFactory::NewExpressionStatement(Self::factory(this), expression, lhs_beg_pos) as *mut Statement;
        }
        Self::internal_Expect_Value_7bf6b(this, Token::kSemicolon);
        // Standard 'for' loop, we have parsed the initializer at this point.
        let mut cond: *mut Expression = std::ptr::null_mut::<Expression>();
        let mut next: *mut Statement = std::ptr::null_mut::<Statement>();
        let mut body: *mut Statement = std::ptr::null_mut::<Statement>();
        let loop_ =
            Self::ParseStandardForLoop(this, stmt_pos, labels, own_labels, &raw mut cond, &raw mut next, &raw mut body);
        if Self::has_error(this) {
            return std::ptr::null_mut::<Statement>();
        }
        ForStatement::Initialize(loop_, init, cond, next, body);
        &raw mut (*loop_).base.base.base
    }

    pub unsafe fn internal_ParseForEachStatementWithDeclarations_i32_ForInfo_ptr_ZoneList_const_AstRawString_ptr_d494c(
        this: *mut Self,
        stmt_pos: i32,
        for_info: *mut ParserBase_ForInfo<Parser, *mut Expression>,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
        inner_block_scope: *mut Scope,
    ) -> *mut Statement {
        // Just one declaration followed by in/of.
        if __Cr_vector_Declaration_57aa8::size(&raw const (*for_info).parsing_result.declarations) != 1 {
            Self::internal_ReportMessageAt_const_i8_ptr_Location_MessageTemplate_i8_ptr_ref_1246_6a403(
                Self::impl_(this) as *mut Self,
                (*for_info).parsing_result.bindings_loc,
                message_template::kForInOfLoopMultiBindings,
                ForEachStatement::VisitModeString((*for_info).mode),
            );
            return std::ptr::null_mut::<Statement>();
        }
        if (*for_info).parsing_result.first_initializer_loc.IsValid()
            && (is_strict(Self::language_mode(this))
                || (*for_info).mode == ForEachStatement::ITERATE
                || IsLexicalVariableMode((*for_info).parsing_result.descriptor.mode)
                || !Parser::IsIdentifier(
                    (*__Cr_vector_Declaration_57aa8::op_index(&raw mut (*for_info).parsing_result.declarations, 0))
                        .pattern,
                ))
        {
            Self::internal_ReportMessageAt_const_i8_ptr_Location_MessageTemplate_i8_ptr_ref_1246_6a403(
                Self::impl_(this) as *mut Self,
                (*for_info).parsing_result.first_initializer_loc,
                message_template::kForInOfLoopInitializer,
                ForEachStatement::VisitModeString((*for_info).mode),
            );
            return std::ptr::null_mut::<Statement>();
        }
        let mut init_block = Parser::RewriteForVarInLegacy(Self::impl_(this), for_info);
        let loop_ = AstNodeFactory::NewForEachStatement(Self::factory(this), (*for_info).mode, stmt_pos);
        rt::local!(target, ParserBase_Target<Parser, *mut BreakableStatement>);
        ParserBase_Target::<Parser, *mut BreakableStatement>::ctor::<
            FuncNameInferrer,
            AstNodeFactory,
            ParserTypes_Parser,
            ParserFormalParameters,
        >(target, this, &raw mut (*loop_).base.base, labels, own_labels, TARGET_FOR_ANONYMOUS);
        let _target = rt::guard(target);
        let enumerable_block_scope = Self::NewScope(this, BLOCK_SCOPE);
        Scope::set_start_position(enumerable_block_scope, Self::position(this));
        Scope::set_is_hidden(enumerable_block_scope);
        let enumerable: *mut Expression = {
            let _block_state = rt::scoped(ParserBase_BlockState::<Parser>::new_Scope_ptr_ptr(
                &raw mut (*this).scope_,
                enumerable_block_scope,
            ));
            if (*for_info).mode == ForEachStatement::ITERATE {
                Self::internal_ParseAssignmentExpression_5f8e8(this)
            } else {
                Self::internal_ParseExpression_691cd(this)
            }
        };
        Scope::set_end_position(enumerable_block_scope, Self::end_position(this));
        Self::internal_Expect_Value_7bf6b(this, Token::kRightParen);
        let mut each_variable: *mut Expression = std::ptr::null_mut::<Expression>();
        let mut body_block: *mut Block = std::ptr::null_mut::<Block>();
        {
            let _block_state_2 = rt::scoped(ParserBase_BlockState::<Parser>::new_Scope_ptr_ptr(
                &raw mut (*this).scope_,
                inner_block_scope,
            ));
            let mut body_range = SourceRange::new();
            let body: *mut Statement = {
                let _range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut body_range));
                Self::internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_fd520(
                    this,
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                )
            };
            Parser::RecordIterationStatementSourceRange(
                Self::impl_(this),
                loop_ as *mut IterationStatement,
                &raw const body_range,
            );
            Parser::DesugarBindingInForEachStatement(
                Self::impl_(this),
                for_info,
                &raw mut body_block,
                &raw mut each_variable,
            );
            ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
                Block::statements(body_block),
                body,
                Self::zone(this),
            );
            if IsLexicalVariableMode((*for_info).parsing_result.descriptor.mode) {
                Scope::set_end_position(Self::scope(this), Self::end_position(this));
                Block::set_scope(body_block, Scope::FinalizeBlockScope(Self::scope(this)));
            }
        }
        ForEachStatement::Initialize(
            loop_,
            each_variable,
            enumerable,
            &raw mut (*body_block).base.base,
            enumerable_block_scope,
        );
        init_block = Parser::CreateForEachStatementTDZ(Self::impl_(this), init_block, for_info);
        // Parsed for-in loop w/ variable declarations.
        if !Parser::IsNull::<Block>(init_block) {
            ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
                Block::statements(init_block),
                &raw mut (*loop_).base.base.base,
                Self::zone(this),
            );
            if IsLexicalVariableMode((*for_info).parsing_result.descriptor.mode) {
                Scope::set_end_position(Self::scope(this), Self::end_position(this));
                Block::set_scope(init_block, Scope::FinalizeBlockScope(Self::scope(this)));
            }
            return &raw mut (*init_block).base.base;
        }
        &raw mut (*loop_).base.base.base
    }

    pub unsafe fn ParseForEachStatementWithoutDeclarations(
        this: *mut Self,
        stmt_pos: i32,
        expression: *mut Expression,
        lhs_beg_pos: i32,
        lhs_end_pos: i32,
        for_info: *mut ParserBase_ForInfo<Parser, *mut Expression>,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
        let loop_ = AstNodeFactory::NewForEachStatement(Self::factory(this), (*for_info).mode, stmt_pos);
        rt::local!(target, ParserBase_Target<Parser, *mut BreakableStatement>);
        ParserBase_Target::<Parser, *mut BreakableStatement>::ctor::<
            FuncNameInferrer,
            AstNodeFactory,
            ParserTypes_Parser,
            ParserFormalParameters,
        >(target, this, &raw mut (*loop_).base.base, labels, own_labels, TARGET_FOR_ANONYMOUS);
        let _target = rt::guard(target);
        let enumerable: *mut Expression = if (*for_info).mode == ForEachStatement::ITERATE {
            Self::internal_ParseAssignmentExpression_5f8e8(this)
        } else {
            Self::internal_ParseExpression_691cd(this)
        };
        Self::internal_Expect_Value_7bf6b(this, Token::kRightParen);
        let mut body_range = SourceRange::new();
        let body: *mut Statement = {
            let _range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut body_range));
            Self::internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_fd520(
                this,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            )
        };
        Parser::RecordIterationStatementSourceRange(
            Self::impl_(this),
            loop_ as *mut IterationStatement,
            &raw const body_range,
        );
        if Self::has_error(this) {
            return std::ptr::null_mut::<Statement>();
        }
        ForEachStatement::Initialize(loop_, expression, enumerable, body, std::ptr::null_mut::<Scope>());
        &raw mut (*loop_).base.base.base
    }

    /// Same as the above, but handles those cases where <init> is a
    /// lexical variable declaration.
    pub unsafe fn ParseStandardForLoopWithLexicalDeclarations(
        this: *mut Self,
        stmt_pos: i32,
        init: *mut Statement,
        for_info: *mut ParserBase_ForInfo<Parser, *mut Expression>,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
        // The condition and the next statement of the for loop must be parsed
        // in a new scope when desugaring per-iteration let bindings.
        let is_let_with_bound_names = (*for_info).parsing_result.descriptor.mode == variable_mode::kLet
            && ZoneList::<*const AstRawString>::length(&raw const (*for_info).bound_names) > 0;
        let mut inner_scope: *mut Scope = std::ptr::null_mut::<Scope>();
        let mut cond: *mut Expression = std::ptr::null_mut::<Expression>();
        let mut next: *mut Statement = std::ptr::null_mut::<Statement>();
        let mut body: *mut Statement = std::ptr::null_mut::<Statement>();
        let loop_: *mut ForStatement;
        {
            let mut block_state = __Cr_optional_BlockState_871df::__Cr_new_5e35f();
            let _block_state = rt::guard(&raw mut block_state);
            if is_let_with_bound_names {
                inner_scope = Self::NewScope(this, BLOCK_SCOPE);
                __Cr_optional_BlockState_871df::emplace_Scope_ptr_ptr_ref(
                    &raw mut block_state,
                    &mut &raw mut (*this).scope_,
                    &raw mut inner_scope,
                );
                Scope::set_start_position(Self::scope(this), (*Scanner::location(Self::scanner(this))).beg_pos);
            }
            loop_ = Self::ParseStandardForLoop(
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
            if ParserBase_FunctionState::<Parser, *mut BreakableStatement>::contains_function_or_eval(
                (*this).function_state_,
            ) {
                Scope::set_is_hidden(Self::scope(this));
                return Parser::DesugarLetBindingsInForStatement(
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
                inner_scope = Scope::FinalizeBlockScope(inner_scope);
            }
        }
        let for_scope = Scope::FinalizeBlockScope(Self::scope(this));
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
            let block = AstNodeFactory::NewBlock(Self::factory(this), 2, false);
            ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(Block::statements(block), init, Self::zone(this));
            ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
                Block::statements(block),
                &raw mut (*loop_).base.base.base,
                Self::zone(this),
            );
            Block::set_scope(block, for_scope);
            ForStatement::Initialize(loop_, std::ptr::null_mut::<Statement>(), cond, next, body);
            return &raw mut (*block).base.base;
        }
        ForStatement::Initialize(loop_, init, cond, next, body);
        &raw mut (*loop_).base.base.base
    }

    /// Parse a C-style for loop: 'for (<init>; <cond>; <next>) { ... }'
    /// "for (<init>;" is assumed to have been parser already.
    pub unsafe fn ParseStandardForLoop(
        this: *mut Self,
        stmt_pos: i32,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
        cond: *mut *mut Expression,
        next: *mut *mut Statement,
        body: *mut *mut Statement,
    ) -> *mut ForStatement {
        Self::CheckStackOverflow(this);
        let loop_ = AstNodeFactory::NewForStatement(Self::factory(this), stmt_pos);
        rt::local!(target, ParserBase_Target<Parser, *mut BreakableStatement>);
        ParserBase_Target::<Parser, *mut BreakableStatement>::ctor::<
            FuncNameInferrer,
            AstNodeFactory,
            ParserTypes_Parser,
            ParserFormalParameters,
        >(target, this, &raw mut (*loop_).base.base, labels, own_labels, TARGET_FOR_ANONYMOUS);
        let _target = rt::guard(target);
        if Self::peek(this) != Token::kSemicolon {
            *cond = Self::internal_ParseExpression_691cd(this);
        }
        Self::internal_Expect_Value_7bf6b(this, Token::kSemicolon);
        if Self::peek(this) != Token::kRightParen {
            let exp = Self::internal_ParseExpression_691cd(this);
            *next = AstNodeFactory::NewExpressionStatement(Self::factory(this), exp, (*exp).base.position())
                as *mut Statement;
        }
        Self::internal_Expect_Value_7bf6b(this, Token::kRightParen);
        let mut body_range = SourceRange::new();
        {
            let _range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut body_range));
            *body = Self::internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_fd520(
                this,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            );
        }
        Parser::RecordIterationStatementSourceRange(
            Self::impl_(this),
            loop_ as *mut IterationStatement,
            &raw const body_range,
        );
        loop_
    }

    pub unsafe fn internal_ParseForAwaitStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_6dfd1(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> *mut Statement {
        // for await '(' ForDeclaration of AssignmentExpression ')'
        let _loop_scope = rt::scoped(ParserBase_FunctionState_LoopScope::<Parser, *mut BreakableStatement>::new(
            (*this).function_state_,
        ));
        let stmt_pos = Self::peek_position(this);
        let mut for_info = ParserBase_ForInfo::<Parser, *mut Expression>::new::<
            FuncNameInferrer,
            AstNodeFactory,
            ParserTypes_Parser,
            ParserFormalParameters,
            *mut BreakableStatement,
        >(this);
        let _for_info = rt::guard(&raw mut for_info);
        for_info.mode = ForEachStatement::ITERATE;
        // Create an in-between scope for let-bound iteration variables.
        let _for_state = rt::scoped(ParserBase_BlockState::<Parser>::new(Self::zone(this), &raw mut (*this).scope_));
        Self::internal_Expect_Value_7bf6b(this, Token::kFor);
        Self::internal_Expect_Value_7bf6b(this, Token::kAwait);
        if Scanner::literal_contains_escapes(Self::scanner(this)) {
            Self::internal_ReportUnexpectedToken_Value_e5b43(Self::impl_(this) as *mut Self, Token::kEscapedKeyword);
            return std::ptr::null_mut::<Statement>();
        }
        Self::internal_Expect_Value_7bf6b(this, Token::kLeftParen);
        Scope::set_start_position(Self::scope(this), Self::position(this));
        Scope::set_is_hidden(Self::scope(this));
        let loop_ = AstNodeFactory::NewForOfStatement(Self::factory(this), stmt_pos, iterator_type::kAsync);
        // Two suspends: one for next() and one for return()
        ParserBase_FunctionState::<Parser, *mut BreakableStatement>::AddSuspend((*this).function_state_);
        ParserBase_FunctionState::<Parser, *mut BreakableStatement>::AddSuspend((*this).function_state_);
        rt::local!(target, ParserBase_Target<Parser, *mut BreakableStatement>);
        ParserBase_Target::<Parser, *mut BreakableStatement>::ctor::<
            FuncNameInferrer,
            AstNodeFactory,
            ParserTypes_Parser,
            ParserFormalParameters,
        >(target, this, &raw mut (*loop_).base.base.base, labels, own_labels, TARGET_FOR_ANONYMOUS);
        let _target = rt::guard(target);
        let mut each_variable: *mut Expression = std::ptr::null_mut::<Expression>();
        let mut has_declarations = false;
        let inner_block_scope = Self::NewScope(this, BLOCK_SCOPE);
        Scope::set_start_position(inner_block_scope, Self::peek_position(this));
        let starts_with_let = Self::peek(this) == Token::kLet;
        if Self::peek(this) == Token::kVar
            || Self::peek(this) == Token::kConst
            || (starts_with_let && Self::IsNextLetKeyword(this))
            || Self::IfStartsWithUsingOrAwaitUsingKeyword(this)
        {
            // The initializer contains declarations
            // 'for' 'await' '(' ForDeclaration 'of' AssignmentExpression ')'
            //     Statement
            // 'for' 'await' '(' 'var' ForBinding 'of' AssignmentExpression ')'
            //     Statement
            has_declarations = true;
            {
                let _inner_state = rt::scoped(ParserBase_BlockState::<Parser>::new_Scope_ptr_ptr(
                    &raw mut (*this).scope_,
                    inner_block_scope,
                ));
                Self::internal_ParseVariableDeclarations_VariableDeclarationContext_DeclarationParsingRe_4f23f(
                    this,
                    kForStatement,
                    &raw mut for_info.parsing_result,
                    &raw mut for_info.bound_names,
                );
            }
            for_info.position = Self::position(this);
            // Only a single declaration is allowed in for-await-of loops
            if __Cr_vector_Declaration_57aa8::size(&raw const for_info.parsing_result.declarations) != 1 {
                Self::internal_ReportMessageAt_Location_MessageTemplate_i8_array_ref_1246_9b183::<13>(
                    Self::impl_(this) as *mut Self,
                    for_info.parsing_result.bindings_loc,
                    message_template::kForInOfLoopMultiBindings,
                    c"for-await-of".as_ptr() as *const [i8; 13],
                );
                return std::ptr::null_mut::<Statement>();
            }
            // for-await-of's declarations do not permit initializers.
            if for_info.parsing_result.first_initializer_loc.IsValid() {
                Self::internal_ReportMessageAt_Location_MessageTemplate_i8_array_ref_1246_9b183::<13>(
                    Self::impl_(this) as *mut Self,
                    for_info.parsing_result.first_initializer_loc,
                    message_template::kForInOfLoopInitializer,
                    c"for-await-of".as_ptr() as *const [i8; 13],
                );
                return std::ptr::null_mut::<Statement>();
            }
        } else {
            // The initializer does not contain declarations.
            // 'for' 'await' '(' LeftHandSideExpression 'of' AssignmentExpression ')'
            //     Statement
            if starts_with_let {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                    Self::impl_(this) as *mut Self,
                    *Scanner::peek_location(Self::scanner(this)),
                    message_template::kForOfLet,
                );
                return std::ptr::null_mut::<Statement>();
            }
            let lhs_beg_pos = Self::peek_position(this);
            let _inner_state_2 = rt::scoped(ParserBase_BlockState::<Parser>::new_Scope_ptr_ptr(
                &raw mut (*this).scope_,
                inner_block_scope,
            ));
            rt::local!(parsing_scope, ExpressionParsingScope<ParserTypes_Parser, Parser>);
            ExpressionParsingScope::<ParserTypes_Parser, Parser>::ctor(parsing_scope, Self::impl_(this), kExpression);
            let _parsing_scope = rt::guard(parsing_scope);
            each_variable = Self::internal_ParseLeftHandSideExpression_f02ec(this);
            let lhs = each_variable;
            let lhs_end_pos = Self::end_position(this);
            if Expression::IsPattern(lhs) {
                ExpressionParsingScope::<ParserTypes_Parser, Parser>::ValidatePattern_Expression_ptr(
                    parsing_scope,
                    lhs,
                    lhs_beg_pos,
                    lhs_end_pos,
                    0,
                );
            } else {
                each_variable = ExpressionParsingScope::<ParserTypes_Parser, Parser>::ValidateAndRewriteReference(
                    parsing_scope,
                    lhs,
                    lhs_beg_pos,
                    lhs_end_pos,
                );
            }
        }
        Self::internal_Expect_Value_7bf6b(this, Token::kOf);
        let iterable_block_scope = Self::NewScope(this, BLOCK_SCOPE);
        Scope::set_start_position(iterable_block_scope, Self::position(this));
        Scope::set_is_hidden(iterable_block_scope);
        let iterable: *mut Expression = {
            let _block_state = rt::scoped(ParserBase_BlockState::<Parser>::new_Scope_ptr_ptr(
                &raw mut (*this).scope_,
                iterable_block_scope,
            ));
            Self::internal_ParseAssignmentExpression_5f8e8(this)
        };
        Scope::set_end_position(iterable_block_scope, Self::end_position(this));
        Self::internal_Expect_Value_7bf6b(this, Token::kRightParen);
        let mut body: *mut Statement;
        {
            let _block_state_2 = rt::scoped(ParserBase_BlockState::<Parser>::new_Scope_ptr_ptr(
                &raw mut (*this).scope_,
                inner_block_scope,
            ));
            let mut body_range = SourceRange::new();
            {
                let _range_scope = rt::scoped(SourceRangeScope::new(Self::scanner(this), &raw mut body_range));
                body = Self::internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_fd520(
                    this,
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                );
                Scope::set_end_position(Self::scope(this), Self::end_position(this));
            }
            Parser::RecordIterationStatementSourceRange(
                Self::impl_(this),
                &raw mut (*loop_).base.base,
                &raw const body_range,
            );
            if has_declarations {
                let mut body_block: *mut Block = std::ptr::null_mut::<Block>();
                Parser::DesugarBindingInForEachStatement(
                    Self::impl_(this),
                    &raw mut for_info,
                    &raw mut body_block,
                    &raw mut each_variable,
                );
                ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
                    Block::statements(body_block),
                    body,
                    Self::zone(this),
                );
                Block::set_scope(body_block, Scope::FinalizeBlockScope(Self::scope(this)));
                body = &raw mut (*body_block).base.base;
            } else {
                Scope::FinalizeBlockScope(Self::scope(this));
            }
        }
        ForEachStatement::Initialize(
            loop_ as *mut ForEachStatement,
            each_variable,
            iterable,
            body,
            iterable_block_scope,
        );
        if !has_declarations {
            Scope::FinalizeBlockScope(Self::scope(this));
            return &raw mut (*loop_).base.base.base.base;
        }
        let init_block =
            Parser::CreateForEachStatementTDZ(Self::impl_(this), std::ptr::null_mut::<Block>(), &raw const for_info);
        Scope::set_end_position(Self::scope(this), Self::end_position(this));
        let for_scope = Scope::FinalizeBlockScope(Self::scope(this));
        // Parsed for-in loop w/ variable declarations.
        if !Parser::IsNull::<Block>(init_block) {
            ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
                Block::statements(init_block),
                &raw mut (*loop_).base.base.base.base,
                Self::zone(this),
            );
            Block::set_scope(init_block, for_scope);
            return &raw mut (*init_block).base.base;
        }
        &raw mut (*loop_).base.base.base.base
    }

    pub unsafe fn CheckClassMethodName(
        this: *mut Self,
        name: *const AstRawString,
        type_: ParsePropertyKind,
        flags: Flags<u8, u8>,
        is_static: bool,
        has_seen_constructor: *mut bool,
    ) {
        let avf = Self::ast_value_factory(this);
        if Parser::IdentifierEquals(Self::impl_(this), name, AstValueFactory::private_constructor_string(avf)) {
            Self::internal_ReportMessage_MessageTemplate_1241_bfab2(this, message_template::kConstructorIsPrivate);
        } else if is_static {
            if Parser::IdentifierEquals(Self::impl_(this), name, AstValueFactory::prototype_string(avf)) {
                Self::internal_ReportMessage_MessageTemplate_1241_bfab2(this, message_template::kStaticPrototype);
                return;
            }
        } else if Parser::IdentifierEquals(Self::impl_(this), name, AstValueFactory::constructor_string(avf)) {
            if !flags.base_op_eq_T_const_847c7(parse_function_flag::kIsNormal) || Self::IsAccessor(type_) {
                let msg: MessageTemplate =
                    if base_op_and_T_T_da37f(flags, parse_function_flag::kIsGenerator).base_to_u8_const_a53a3() != 0 {
                        message_template::kConstructorIsGenerator
                    } else if base_op_and_T_T_da37f(flags, parse_function_flag::kIsAsync).base_to_u8_const_a53a3() != 0
                    {
                        message_template::kConstructorIsAsync
                    } else {
                        message_template::kConstructorIsAccessor
                    };
                Self::internal_ReportMessage_MessageTemplate_1241_bfab2(this, msg);
                return;
            }
            if *has_seen_constructor {
                Self::internal_ReportMessage_MessageTemplate_1241_bfab2(this, message_template::kDuplicateConstructor);
                return;
            }
            *has_seen_constructor = true;
            return;
        }
    }

    pub unsafe fn CheckClassFieldName(this: *mut Self, name: *const AstRawString, is_static: bool) {
        let avf = Self::ast_value_factory(this);
        if is_static && Parser::IdentifierEquals(Self::impl_(this), name, AstValueFactory::prototype_string(avf)) {
            Self::internal_ReportMessage_MessageTemplate_1241_bfab2(this, message_template::kStaticPrototype);
            return;
        }
        if Parser::IdentifierEquals(Self::impl_(this), name, AstValueFactory::constructor_string(avf))
            || Parser::IdentifierEquals(Self::impl_(this), name, AstValueFactory::private_constructor_string(avf))
        {
            Self::internal_ReportMessage_MessageTemplate_1241_bfab2(this, message_template::kConstructorClassField);
        }
    }
}

pub type ParserBase_PreParser = ParserBase<
    PreParser,
    PreParserFuncNameInferrer,
    PreParserFactory,
    ParserTypes_PreParser,
    PreParserFormalParameters,
    PreParserStatement,
>;

impl ParserBase_PreParser {
    #[inline]
    pub unsafe fn internal_dtor_a3c96(this: *mut Self) {
        vector_pair_VariableProxy_ptr_i32::__Cr_dtor_6810b(&raw mut (*this).variable_buffer_);
        vector_void_ptr::__Cr_dtor_6810b(&raw mut (*this).pointer_buffer_);
    }

    #[inline]
    pub unsafe fn internal_ctor_Zone_ptr_Scanner_ptr_usize_AstValueFactory_ptr__13fef(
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
        (*this).scope_ = std::ptr::null_mut::<Scope>();
        (*this).object_literal_scope_ = std::ptr::null_mut::<Scope>();
        (*this).original_scope_ = std::ptr::null_mut::<Scope>();
        (*this).function_state_ = std::ptr::null_mut::<ParserBase_FunctionState<PreParser, PreParserStatement>>();
        _ = PreParserFuncNameInferrer::new(ast_value_factory);
        (*this).ast_value_factory_ = ast_value_factory;
        (*this).ast_node_factory_ = PreParserFactory::new(ast_value_factory, zone);
        (*this).max_drift_ = 0;
        (*this).runtime_call_stats_ = runtime_call_stats;
        (*this).v8_file_logger_ = v8_file_logger;
        (*this).parsing_on_main_thread_ = parsing_on_main_thread;
        (*this).stack_limit_ = stack_limit;
        (*this).pending_error_handler_ = pending_error_handler;
        (*this).zone_ = zone;
        (*this).expression_scope_ = std::ptr::null_mut::<ExpressionScope<ParserTypes_PreParser, PreParser>>();
        (*this).pointer_buffer_ = vector_void_ptr::new();
        (*this).variable_buffer_ = vector_pair_VariableProxy_ptr_i32::new();
        (*this).scanner_ = scanner;
        (*this).flags_ = flags;
        (*this).info_id_ = 0;
        (*this).bits = 0;
        (*this).set_has_module_in_scope_chain_((*this).flags_.is_module());
        (*this).default_eager_compile_hint_ = FunctionLiteral::kShouldLazyCompile;
        (*this).compile_hints_magic_enabled_ = compile_hints_magic_enabled;
        (*this).compile_hints_per_function_magic_enabled_ = compile_hints_per_function_magic_enabled;
        (*this).next_arrow_function_info_ = ParserBase_NextArrowFunctionInfo::<PreParser>::new();
        (*this).position_after_last_primary_expression_open_parenthesis_ = -1;
        (*this).accept_IN_ = true;
        (*this).allow_eval_cache_ = true;
        vector_void_ptr::__Cr_reserve_usize_4df19(&raw mut (*this).pointer_buffer_, 32);
        vector_pair_VariableProxy_ptr_i32::__Cr_reserve_usize_4df19(&raw mut (*this).variable_buffer_, 32);
    }

    #[inline]
    pub unsafe fn LookupBreakTarget_PreParserIdentifier(
        this: *mut Self,
        label: PreParserIdentifier,
    ) -> PreParserStatement {
        let anonymous = PreParser::IsNull_PreParserIdentifier(label);
        let mut t = Self::target_stack(this) as *const ParserBase_Target<PreParser, PreParserStatement>;
        while !t.is_null() {
            if (anonymous && ParserBase_Target::<PreParser, PreParserStatement>::is_target_for_anonymous(t))
                || (!anonymous
                    && Self::ContainsLabel(
                        this,
                        ParserBase_Target::<PreParser, PreParserStatement>::labels(t),
                        PreParser::GetRawNameFromIdentifier(Self::impl_(this), label),
                    ))
            {
                return ParserBase_Target::<PreParser, PreParserStatement>::statement(t);
            }
            t = ParserBase_Target::<PreParser, PreParserStatement>::previous(t);
        }
        PreParser::NullStatement()
    }

    #[inline]
    pub unsafe fn LookupContinueTarget_PreParserIdentifier(
        this: *mut Self,
        label: PreParserIdentifier,
    ) -> PreParserStatement {
        let anonymous = PreParser::IsNull_PreParserIdentifier(label);
        let mut t = Self::target_stack(this) as *const ParserBase_Target<PreParser, PreParserStatement>;
        while !t.is_null() {
            'next: {
                if !ParserBase_Target::<PreParser, PreParserStatement>::internal_is_iteration_const_f160a(t) {
                    break 'next;
                }
                if anonymous
                    || Self::ContainsLabel(
                        this,
                        ParserBase_Target::<PreParser, PreParserStatement>::own_labels(t),
                        PreParser::GetRawNameFromIdentifier(Self::impl_(this), label),
                    )
                {
                    return PreParser::AsIterationStatement(
                        Self::impl_(this),
                        ParserBase_Target::<PreParser, PreParserStatement>::statement(t),
                    );
                }
            }
            t = ParserBase_Target::<PreParser, PreParserStatement>::previous(t);
        }
        PreParser::NullStatement()
    }

    #[inline]
    pub unsafe fn internal_DeclareLabel_ZoneList_const_AstRawString_ptr_ptr_ptr_ZoneLis_86658(
        this: *mut Self,
        labels: *mut *mut ZoneList<*const AstRawString>,
        own_labels: *mut *mut ZoneList<*const AstRawString>,
        label: *const AstRawString,
    ) {
        if Self::ContainsLabel(this, *labels, label) || Self::TargetStackContainsLabel(this, label) {
            Self::internal_ReportMessage_const_AstRawString_ptr_MessageTemplate_AstRawString_ptr_ref_1241_ccd4d(
                this,
                message_template::kLabelRedeclaration,
                label,
            );
            return;
        }
        // Add {label} to both {labels} and {own_labels}.
        if (*labels).is_null() {
            *labels = Zone::internal_New_T_102_41a51::<ZoneList<*const AstRawString>>(
                Self::zone(this),
                ZoneList::<*const AstRawString>::new_i32(1, Self::zone(this)),
            );
            *own_labels = Zone::internal_New_T_102_41a51::<ZoneList<*const AstRawString>>(
                Self::zone(this),
                ZoneList::<*const AstRawString>::new_i32(1, Self::zone(this)),
            );
        } else if (*own_labels).is_null() {
            *own_labels = Zone::internal_New_T_102_41a51::<ZoneList<*const AstRawString>>(
                Self::zone(this),
                ZoneList::<*const AstRawString>::new_i32(1, Self::zone(this)),
            );
        }
        ZoneList::<*const AstRawString>::internal_Add_T_Zone_ptr_6ae47(*labels, label, Self::zone(this));
        ZoneList::<*const AstRawString>::internal_Add_T_Zone_ptr_6ae47(*own_labels, label, Self::zone(this));
    }

    #[inline]
    pub unsafe fn internal_NewRawVariable_AstRawString_ptr_i32_a2859(
        this: *mut Self,
        name: *const AstRawString,
        pos: i32,
    ) -> *mut VariableProxy {
        AstNodeFactory::NewVariableProxy_AstRawString_ptr(
            PreParserFactory::ast_node_factory(Self::factory(this)),
            name,
            NORMAL_VARIABLE,
            pos,
        )
    }

    #[inline]
    pub unsafe fn internal_Expect_Value_27928(this: *mut Self, token: Token_Value) {
        let next = Self::Next(this);
        if next != token {
            Self::internal_ReportUnexpectedToken_Value_f2977(this, next);
        }
    }

    #[inline]
    pub unsafe fn internal_ExpectSemicolon_fa540(this: *mut Self) {
        // Check for automatic semicolon insertion according to
        // the rules given in ECMA-262, section 7.9, page 21.
        let tok = Self::peek(this);
        if tok == Token::kSemicolon {
            Self::Next(this);
            return;
        }
        if Scanner::HasLineTerminatorBeforeNext(Self::scanner(this)) || Token::IsAutoSemicolon(tok) {
            return;
        }
        if Scanner::current_token(Self::scanner(this)) == Token::kAwait && !Self::is_async_function(this) {
            if (*Self::flags(this)).parsing_while_debugging() == parsing_while_debugging::kYes {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                    this,
                    *Scanner::location(Self::scanner(this)),
                    message_template::kAwaitNotInDebugEvaluate,
                );
            } else {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                    this,
                    *Scanner::location(Self::scanner(this)),
                    message_template::kAwaitNotInAsyncContext,
                );
            }
            return;
        }
        Self::internal_ReportUnexpectedToken_Value_f2977(this, Self::Next(this));
    }

    #[inline]
    pub unsafe fn internal_ExpectContextualKeyword_AstRawString_ptr_i8_ptr_i32_a57d4(
        this: *mut Self,
        name: *const AstRawString,
        fullname: *const i8,
        pos: i32,
    ) {
        Self::internal_Expect_Value_27928(this, Token::kIdentifier);
        if Scanner::CurrentSymbol(Self::scanner(this), Self::ast_value_factory(this)) != name {
            Self::internal_ReportUnexpectedToken_Value_f2977(this, Scanner::current_token(Self::scanner(this)));
        }
        if Scanner::literal_contains_escapes(Self::scanner(this)) {
            let full: *const i8 = if fullname.is_null() { AstRawString::raw_data(name) as *const i8 } else { fullname };
            let start: i32 = if pos == -1 { Self::position(this) } else { pos };
            Self::internal_ReportMessageAt_const_i8_ptr_Location_MessageTemplate_i8_ptr_ref_1246_77bda(
                Self::impl_(this) as *mut Self,
                Scanner_Location::new_i32(start, Self::end_position(this)),
                message_template::kInvalidEscapedMetaProperty,
                full,
            );
        }
    }

    #[inline]
    pub unsafe fn internal_CheckStrictOctalLiteral_i32_i32_7ddcd(this: *mut Self, beg_pos: i32, end_pos: i32) {
        let octal = Scanner::octal_position(Self::scanner(this));
        if octal.IsValid() && beg_pos <= octal.beg_pos && octal.end_pos <= end_pos {
            let message = Scanner::octal_message(Self::scanner(this));
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                Self::impl_(this) as *mut Self,
                octal,
                message,
            );
            Scanner::clear_octal_position(Self::scanner(this));
            if message == message_template::kStrictDecimalWithLeadingZero {
                PreParser::CountUsage(Self::impl_(this), Isolate::kDecimalWithLeadingZeroInStrictMode);
            }
        }
    }

    #[inline]
    pub unsafe fn internal_CheckTemplateEscapes_bool_f6cc1(this: *mut Self, should_throw: bool) -> bool {
        if !Scanner::has_invalid_template_escape(Self::scanner(this)) {
            return true;
        }
        // Handle error case(s)
        if should_throw {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                Self::impl_(this) as *mut Self,
                Scanner::invalid_template_escape_location(Self::scanner(this)),
                Scanner::invalid_template_escape_message(Self::scanner(this)),
            );
        }
        Scanner::clear_invalid_template_escape_message(Self::scanner(this));
        should_throw
    }

    #[inline]
    pub unsafe fn CheckFunctionName_PreParserIdentifier(
        this: *mut Self,
        language_mode: LanguageMode,
        function_name: PreParserIdentifier,
        function_name_validity: FunctionNameValidity,
        function_name_loc: *const Scanner_Location,
    ) {
        if PreParser::IsNull_PreParserIdentifier(function_name) {
            return;
        }
        if function_name_validity == kSkipFunctionNameCheck {
            return;
        }
        // The function name needs to be checked in strict mode.
        if is_sloppy(language_mode) {
            return;
        }
        if PreParser::IsEvalOrArguments(Self::impl_(this), function_name) {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                Self::impl_(this) as *mut Self,
                *function_name_loc,
                message_template::kStrictEvalArguments,
            );
            return;
        }
        if function_name_validity == kFunctionNameIsStrictReserved {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                Self::impl_(this) as *mut Self,
                *function_name_loc,
                message_template::kUnexpectedStrictReserved,
            );
        }
    }

    #[inline]
    pub unsafe fn internal_RaiseLanguageMode_LanguageMode_8cb20(this: *mut Self, mode: LanguageMode) {
        let old = Scope::language_mode(Self::scope(this));
        PreParser::SetLanguageMode(Self::impl_(this), Self::scope(this), if old > mode { old } else { mode });
    }

    #[inline(never)]
    pub unsafe fn internal_ReportMessage_MessageTemplate_1241_b27fa(this: *mut Self, message: MessageTemplate) {
        Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
            this,
            *Scanner::location(Self::scanner(this)),
            message,
        );
    }

    #[inline(never)]
    pub unsafe fn ReportMessage_c290(
        this: *mut Self,
        message: MessageTemplate,
        args: *const AstRawString,
        args_3: *const AstRawString,
        args_4: *const i8,
    ) {
        Self::ReportMessageAt_eb46(this, *Scanner::location(Self::scanner(this)), message, args, args_3, args_4);
    }

    #[inline(never)]
    pub unsafe fn internal_ReportMessage_const_AstRawString_ptr_MessageTemplate_AstRawString_ptr_ref_1241_ccd4d(
        this: *mut Self,
        message: MessageTemplate,
        args: *const AstRawString,
    ) {
        Self::internal_ReportMessageAt_const_AstRawString_ptr_Location_MessageTemplate_AstRawString_ptr_ref_1_22c1c(
            this,
            *Scanner::location(Self::scanner(this)),
            message,
            args,
        );
    }

    #[inline(never)]
    pub unsafe fn ReportMessage_PreParserIdentifier(
        this: *mut Self,
        message: MessageTemplate,
        args: PreParserIdentifier,
    ) {
        Self::ReportMessageAt_PreParserIdentifier_ref(this, *Scanner::location(Self::scanner(this)), message, args);
    }

    #[inline(never)]
    pub unsafe fn internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
        this: *mut Self,
        source_location: Scanner_Location,
        message: MessageTemplate,
    ) {
        PendingCompilationErrorHandler::ReportMessageAt(
            PreParser::pending_error_handler(Self::impl_(this)),
            source_location.beg_pos,
            source_location.end_pos,
            message,
            std::ptr::null::<i8>(),
        );
        Scanner::set_parser_error(Self::scanner(this));
    }

    #[inline(never)]
    pub unsafe fn internal_ReportMessageAt_const_i8_ptr_Location_MessageTemplate_i8_ptr_ref_1246_77bda(
        this: *mut Self,
        source_location: Scanner_Location,
        message: MessageTemplate,
        args: *const i8,
    ) {
        PendingCompilationErrorHandler::ReportMessageAt(
            PreParser::pending_error_handler(Self::impl_(this)),
            source_location.beg_pos,
            source_location.end_pos,
            message,
            args,
        );
        Scanner::set_parser_error(Self::scanner(this));
    }

    #[inline(never)]
    pub unsafe fn ReportMessageAt_eb46(
        this: *mut Self,
        source_location: Scanner_Location,
        message: MessageTemplate,
        args: *const AstRawString,
        args_4: *const AstRawString,
        args_5: *const i8,
    ) {
        PendingCompilationErrorHandler::ReportMessageAt_i32_i32_MessageTemplate_AstRawString_ptr_AstRaw(
            PreParser::pending_error_handler(Self::impl_(this)),
            source_location.beg_pos,
            source_location.end_pos,
            message,
            args,
            args_4,
            args_5,
        );
        Scanner::set_parser_error(Self::scanner(this));
    }

    #[inline(never)]
    pub unsafe fn internal_ReportMessageAt_const_AstRawString_ptr_Location_MessageTemplate_AstRawString_ptr_ref_1_22c1c(
        this: *mut Self,
        source_location: Scanner_Location,
        message: MessageTemplate,
        args: *const AstRawString,
    ) {
        PendingCompilationErrorHandler::ReportMessageAt_i32_i32_MessageTemplate_AstRawString_ptr(
            PreParser::pending_error_handler(Self::impl_(this)),
            source_location.beg_pos,
            source_location.end_pos,
            message,
            args,
        );
        Scanner::set_parser_error(Self::scanner(this));
    }

    #[inline(never)]
    pub unsafe fn ReportMessageAt_PreParserIdentifier_ref(
        this: *mut Self,
        source_location: Scanner_Location,
        message: MessageTemplate,
        arg0: PreParserIdentifier,
    ) {
        Self::internal_ReportMessageAt_const_AstRawString_ptr_Location_MessageTemplate_AstRawString_ptr_ref_1_22c1c(
            this,
            source_location,
            message,
            PreParser::PreParserIdentifierToAstRawString(Self::impl_(this), arg0),
        );
    }

    #[inline]
    pub unsafe fn ValidateFormalParameters_PreParserFormalParameters_ref(
        this: *mut Self,
        language_mode: LanguageMode,
        parameters: *const PreParserFormalParameters,
        allow_duplicates: bool,
    ) {
        if !allow_duplicates {
            PreParserFormalParameters::ValidateDuplicate(parameters, Self::impl_(this));
        }
        if is_strict(language_mode) {
            PreParserFormalParameters::ValidateStrictMode(parameters, Self::impl_(this));
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ParseIdentifier_1f513(this: *mut Self) -> PreParserIdentifier {
        Self::internal_ParseIdentifier_FunctionKind_1f09e(
            this,
            ParserBase_FunctionState::<PreParser, PreParserStatement>::kind((*this).function_state_),
        )
    }

    #[inline(always)]
    pub unsafe fn ParseMemberExpressionContinuation_PreParserExpression(
        this: *mut Self,
        expression: PreParserExpression,
    ) -> PreParserExpression {
        if !Token::IsMember(Self::peek(this)) {
            return expression;
        }
        Self::DoParseMemberExpressionContinuation_PreParserExpression(this, expression)
    }

    #[inline]
    pub unsafe fn internal_CheckConflictingVarDeclarations_DeclarationScope_ptr_c4a35(
        this: *mut Self,
        scope: *mut DeclarationScope,
    ) {
        let mut allowed_catch_binding_var_redeclaration = false;
        let decl =
            DeclarationScope::CheckConflictingVarDeclarations(scope, &raw mut allowed_catch_binding_var_redeclaration);
        if allowed_catch_binding_var_redeclaration {
            PreParser::CountUsage(Self::impl_(this), Isolate::kVarRedeclaredCatchBinding);
        }
        if !decl.is_null() {
            // In ES6, conflicting variable bindings are early errors.
            let name = Variable::raw_name(Declaration::var(decl));
            let position = (*decl).base.position();
            let location: Scanner_Location = if position == kNoSourcePosition {
                Scanner_Location::invalid()
            } else {
                Scanner_Location::new_i32(position, position.wrapping_add(1))
            };
            Self::internal_ReportMessageAt_const_AstRawString_ptr_Location_MessageTemplate_AstRawString_ptr_ref_1_22c1c(
                Self::impl_(this) as *mut Self,
                location,
                message_template::kVarRedeclaration,
                name,
            );
        }
    }

    #[inline]
    pub unsafe fn internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_10d7e(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        Self::internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_02c66(
            this,
            labels,
            own_labels,
            kDisallowLabelledFunctionStatement,
        )
    }

    #[inline]
    pub unsafe fn IsAssignableIdentifier_PreParserExpression(this: *mut Self, expression: PreParserExpression) -> bool {
        if !PreParser::IsIdentifier(expression) {
            return false;
        }
        if is_strict(Self::language_mode(this))
            && PreParser::IsEvalOrArguments(Self::impl_(this), PreParser::AsIdentifier(expression))
        {
            return false;
        }
        true
    }

    #[inline]
    pub unsafe fn CheckPossibleEvalCall_PreParserExpression(
        this: *mut Self,
        expression: PreParserExpression,
        is_optional_call: bool,
        scope: *mut Scope,
    ) -> bool {
        if PreParser::IsIdentifier(expression)
            && PreParser::IsEval(Self::impl_(this), PreParser::AsIdentifier(expression))
            && !is_optional_call
        {
            ParserBase_FunctionState::<PreParser, PreParserStatement>::RecordFunctionOrEvalCall(
                (*this).function_state_,
            );
            Scope::RecordEvalCall(scope);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn BuildReturnStatement_PreParserExpression(
        this: *mut Self,
        mut expr: PreParserExpression,
        pos: i32,
        end_pos: i32,
    ) -> PreParserStatement {
        if PreParser::IsNull_PreParserExpression(expr) {
            expr = PreParserFactory::NewUndefinedLiteral(Self::factory(this), kNoSourcePosition);
        } else if Self::is_async_generator(this) {
            // In async generators, if there is an explicit operand to the return
            // statement, await the operand.
            expr = PreParserFactory::NewAwait(Self::factory(this), &raw const expr, kNoSourcePosition);
            ParserBase_FunctionState::<PreParser, PreParserStatement>::AddSuspend((*this).function_state_);
        }
        if Self::is_async_function(this) {
            return PreParserFactory::NewAsyncReturnStatement(Self::factory(this), &raw const expr, pos, end_pos);
        }
        PreParserFactory::NewReturnStatement(Self::factory(this), &raw const expr, pos, end_pos)
    }

    #[inline(always)]
    pub unsafe fn set_max_drift(this: *mut Self, drift: i32) { (*this).max_drift_ = drift; }

    #[inline(never)]
    pub unsafe fn internal_ReportUnexpectedToken_Value_f2977(this: *mut Self, token: Token_Value) {
        PreParser::ReportUnexpectedTokenAt(
            Self::impl_(this),
            *Scanner::location((*this).scanner_),
            token,
            message_template::kUnexpectedToken,
        );
    }

    #[inline(always)]
    pub unsafe fn internal_ClassifyPropertyIdentifier_Value_ParsePropertyInfo_ptr_ccb9b(
        this: *mut Self,
        next: Token_Value,
        prop_info: *mut ParserBase_PreParser_ParsePropertyInfo,
    ) -> bool {
        // Updates made here must be reflected on ParseAndClassifyIdentifier.
        if base_IsInRange_T_T_T_20_971a3(next, Token::kIdentifier, Token::kAsync) {
            if PreParser::IsArguments(Self::impl_(this), (*prop_info).name)
                && Scope::ShouldBanArguments(Self::scope(this))
            {
                Self::internal_ReportMessage_MessageTemplate_1241_b27fa(
                    this,
                    message_template::kArgumentsDisallowedInInitializerAndStaticBlock,
                );
                return false;
            }
            return true;
        }
        if !Token::IsValidIdentifier(
            next,
            Self::language_mode(this),
            Self::is_generator(this),
            Self::is_await_as_identifier_disallowed(this),
        ) {
            Self::internal_ReportUnexpectedToken_Value_f2977(this, next);
            return false;
        }
        if next == Token::kAwait {
            ExpressionScope::<ParserTypes_PreParser, PreParser>::RecordAsyncArrowParametersError(
                Self::expression_scope(this),
                Scanner::location(Self::scanner(this)),
                message_template::kAwaitBindingIdentifier,
            );
        }
        true
    }

    #[inline(always)]
    pub unsafe fn internal_ParseAndClassifyIdentifier_Value_9886d(
        this: *mut Self,
        next: Token_Value,
    ) -> PreParserIdentifier {
        // Updates made here must be reflected on ClassifyPropertyIdentifier.
        if base_IsInRange_T_T_T_20_971a3(next, Token::kIdentifier, Token::kAsync) {
            let name = PreParser::GetIdentifier(Self::impl_(this));
            if PreParser::IsArguments(Self::impl_(this), name) && Scope::ShouldBanArguments(Self::scope(this)) {
                Self::internal_ReportMessage_MessageTemplate_1241_b27fa(
                    this,
                    message_template::kArgumentsDisallowedInInitializerAndStaticBlock,
                );
                return PreParser::EmptyIdentifierString(Self::impl_(this));
            }
            return name;
        }
        if !Token::IsValidIdentifier(
            next,
            Self::language_mode(this),
            Self::is_generator(this),
            Self::is_await_as_identifier_disallowed(this),
        ) {
            Self::internal_ReportUnexpectedToken_Value_f2977(this, next);
            return PreParser::EmptyIdentifierString(Self::impl_(this));
        }
        if next == Token::kAwait {
            ExpressionScope::<ParserTypes_PreParser, PreParser>::RecordAsyncArrowParametersError(
                Self::expression_scope(this),
                Scanner::location(Self::scanner(this)),
                message_template::kAwaitBindingIdentifier,
            );
            return PreParser::GetIdentifier(Self::impl_(this));
        }
        ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordStrictModeParameterError_Location_ref_MessageTemplate_a042c(Self::expression_scope(this), Scanner::location(Self::scanner(this)), message_template::kUnexpectedStrictReserved);
        PreParser::GetIdentifier(Self::impl_(this))
    }

    #[inline(always)]
    pub unsafe fn internal_ParseIdentifier_FunctionKind_1f09e(
        this: *mut Self,
        function_kind: FunctionKind,
    ) -> PreParserIdentifier {
        let next = Self::Next(this);
        if !Token::IsValidIdentifier(
            next,
            Self::language_mode(this),
            IsGeneratorFunction(function_kind),
            (*Self::flags(this)).is_module() || Self::IsAwaitAsIdentifierDisallowed(this, function_kind),
        ) {
            Self::internal_ReportUnexpectedToken_Value_f2977(this, next);
            return PreParser::EmptyIdentifierString(Self::impl_(this));
        }
        PreParser::GetIdentifier(Self::impl_(this))
    }

    pub unsafe fn internal_ParseNonRestrictedIdentifier_67a14(this: *mut Self) -> PreParserIdentifier {
        let result = Self::internal_ParseIdentifier_1f513(this);
        if is_strict(Self::language_mode(this)) && PreParser::IsEvalOrArguments(Self::impl_(this), result) {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                Self::impl_(this) as *mut Self,
                *Scanner::location(Self::scanner(this)),
                message_template::kStrictEvalArguments,
            );
        }
        result
    }

    #[inline(always)]
    pub unsafe fn internal_ParsePropertyName_0d9b5(this: *mut Self) -> PreParserIdentifier {
        let next = Self::Next(this);
        if Token::IsPropertyName(next) {
            if Self::peek(this) == Token::kColon {
                return PreParser::GetSymbol(Self::impl_(this));
            }
            return PreParser::GetIdentifier(Self::impl_(this));
        }
        Self::internal_ReportUnexpectedToken_Value_f2977(this, next);
        PreParser::EmptyIdentifierString(Self::impl_(this))
    }

    pub unsafe fn internal_ParsePropertyOrPrivatePropertyName_bool_6f984(
        this: *mut Self,
        is_property_access: bool,
    ) -> PreParserExpression {
        let mut pos = Self::position(this);
        let next = Self::Next(this);
        if !is_property_access {
            pos = Self::position(this);
        }
        let name: PreParserIdentifier;
        let key: PreParserExpression;
        if Token::IsPropertyName(next) {
            name = PreParser::GetSymbol(Self::impl_(this));
            key = PreParserFactory::NewStringLiteral(Self::factory(this), &raw const name, pos);
        } else if next == Token::kPrivateName {
            // In the case of a top level function, we completely skip
            // analysing it's scope, meaning, we don't have a chance to
            // resolve private names and find that they are not enclosed in a
            // class body.
            //
            // Here, we check if this is a new private name reference in a top
            // level function and throw an error if so.
            rt::local!(private_name_scope_iter, PrivateNameScopeIterator);
            PrivateNameScopeIterator::ctor(private_name_scope_iter, Self::scope(this));
            // Parse the identifier so that we can display it in the error message
            name = PreParser::GetIdentifier(Self::impl_(this));
            // In debug-evaluate, we relax the private name resolution to enable
            // evaluation of obj.#member outside the class bodies in top-level scopes.
            if PrivateNameScopeIterator::Done(private_name_scope_iter)
                && !Self::IsExtraordinaryPrivateNameAccessAllowed(this)
            {
                Self::internal_ReportMessageAt_const_AstRawString_ptr_Location_MessageTemplate_AstRawString_ptr_ref_1_22c1c(Self::impl_(this) as *mut Self, Scanner_Location::new_i32(pos, pos.wrapping_add(1)), message_template::kInvalidPrivateFieldResolution, PreParser::GetRawNameFromIdentifier(Self::impl_(this), name));
                return PreParser::FailureExpression();
            }
            key =
                PreParser::ExpressionFromPrivateName(Self::impl_(this), private_name_scope_iter, &raw const name, pos);
        } else {
            Self::internal_ReportUnexpectedToken_Value_f2977(this, next);
            return PreParser::FailureExpression();
        }
        key
    }

    pub unsafe fn internal_ParseRegExpLiteral_76bc0(this: *mut Self) -> PreParserExpression {
        let pos = Self::peek_position(this);
        if !Scanner::ScanRegExpPattern(Self::scanner(this)) {
            Self::Next(this);
            Self::internal_ReportMessage_MessageTemplate_1241_b27fa(this, message_template::kUnterminatedRegExp);
            return PreParser::FailureExpression();
        }
        let pattern = Self::GetNextSymbolForRegExpLiteral(this);
        let mut flags = Scanner::ScanRegExpFlags(Self::scanner(this));
        let flags_as_ast_raw_string = Self::GetNextSymbolForRegExpLiteral(this);
        if !flags.base.base.base.base.base.__Cr_has_value_const_bef97()
            || !Self::ValidateRegExpFlags(this, *optional_Flags::__Cr_value_f7c19(&raw mut flags))
        {
            Self::Next(this);
            Self::internal_ReportMessage_MessageTemplate_1241_b27fa(this, message_template::kMalformedRegExpFlags);
            return PreParser::FailureExpression();
        }
        Self::Next(this);
        let mut regexp_error: Error = 0;
        if !Self::ValidateRegExpLiteral(
            this,
            pattern,
            *optional_Flags::__Cr_value_f7c19(&raw mut flags),
            &raw mut regexp_error,
        ) {
            if ErrorIsStackOverflow(regexp_error) {
                Self::set_stack_overflow(this);
            }
            Self::ReportMessage_c290(
                this,
                message_template::kMalformedRegExp,
                pattern,
                flags_as_ast_raw_string,
                ErrorString(regexp_error),
            );
            return PreParser::FailureExpression();
        }
        PreParserFactory::NewRegExpLiteral(
            Self::factory(this),
            pattern,
            (*optional_Flags::__Cr_value_f7c19(&raw mut flags)).to_i32(),
            pos,
        )
    }

    pub unsafe fn internal_ParseBindingPattern_7388e(this: *mut Self) -> PreParserExpression {
        // Pattern ::
        //   Identifier
        //   ArrayLiteral
        //   ObjectLiteral

        let beg_pos = Self::peek_position(this);
        let token = Self::peek(this);
        if Token::IsAnyIdentifier(token) {
            let name = Self::internal_ParseAndClassifyIdentifier_Value_9886d(this, Self::Next(this));
            return PreParser::ExpressionFromIdentifier(
                Self::impl_(this),
                &raw const name,
                beg_pos,
                StrongAlias::<InferNameTag, bool>::base_new_T_68e01(true),
            );
        }
        Self::CheckStackOverflow(this);
        let result: PreParserExpression = if token == Token::kLeftBracket {
            Self::internal_ParseArrayLiteral_dd885(this)
        } else if token == Token::kLeftBrace {
            Self::internal_ParseObjectLiteral_06014(this)
        } else {
            Self::internal_ReportUnexpectedToken_Value_f2977(this, Self::Next(this));
            return PreParser::FailureExpression();
        };
        result
    }

    pub unsafe fn internal_ParsePrimaryExpression_bb656(this: *mut Self) -> PreParserExpression {
        Self::CheckStackOverflow(this);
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
        if Token::IsAnyIdentifier(token) {
            Self::Consume(this, token);
            let mut kind = function_kind::kArrowFunction;
            if token == Token::kAsync && !Scanner::HasLineTerminatorBeforeNext(Self::scanner(this)) {
                // async function ...
                if Self::peek(this) == Token::kFunction {
                    return Self::internal_ParseAsyncFunctionLiteral_3971d(this);
                }
                // async Identifier => ...
                if Self::peek_any_identifier(this) && Self::PeekAhead(this) == Token::kArrow {
                    token = Self::Next(this);
                    beg_pos = Self::position(this);
                    kind = function_kind::kAsyncArrowFunction;
                }
            }
            if Self::peek(this) == Token::kArrow {
                rt::local!(parsing_scope, ArrowHeadParsingScope<ParserTypes_PreParser, PreParser>);
                ArrowHeadParsingScope::<ParserTypes_PreParser, PreParser>::ctor_PreParser_ptr(
                    parsing_scope,
                    Self::impl_(this),
                    kind,
                    Self::PeekNextInfoId(this),
                );
                let _parsing_scope = rt::guard(parsing_scope);
                let name = Self::internal_ParseAndClassifyIdentifier_Value_9886d(this, token);
                Self::ClassifyParameter_PreParserIdentifier(this, name, beg_pos, Self::end_position(this));
                let result = PreParser::ExpressionFromIdentifier(
                    Self::impl_(this),
                    &raw const name,
                    beg_pos,
                    StrongAlias::<InferNameTag, bool>::base_new_T_68e01(false),
                );
                ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::SetInitializers(
                    parsing_scope as *mut ExpressionParsingScope<ParserTypes_PreParser, PreParser>,
                    0,
                    Self::peek_position(this),
                );
                (*this).next_arrow_function_info_.scope =
                    ArrowHeadParsingScope::<ParserTypes_PreParser, PreParser>::internal_ValidateAndCreateScope_7f2f7(
                        parsing_scope,
                    );
                (*this).next_arrow_function_info_.function_literal_id =
                    ArrowHeadParsingScope::<ParserTypes_PreParser, PreParser>::function_literal_id(parsing_scope);
                (*this).next_arrow_function_info_.could_be_immediately_invoked =
                    (*this).position_after_last_primary_expression_open_parenthesis_ == beg_pos;
                return result;
            }
            let name = Self::internal_ParseAndClassifyIdentifier_Value_9886d(this, token);
            return PreParser::ExpressionFromIdentifier(
                Self::impl_(this),
                &raw const name,
                beg_pos,
                StrongAlias::<InferNameTag, bool>::base_new_T_68e01(true),
            );
        }
        if Token::IsLiteral(token) {
            return PreParser::ExpressionFromLiteral(Self::impl_(this), Self::Next(this), beg_pos);
        }
        match token {
            Token::kNew => return Self::internal_ParseMemberWithPresentNewPrefixesExpression_8c023(this),
            Token::kThis => {
                Self::Consume(this, Token::kThis);
                // Not necessary for this.x, this.x(), this?.x and this?.x() to
                // store the source position for ThisExpression.
                if Self::peek(this) == Token::kPeriod || Self::peek(this) == Token::kQuestionPeriod {
                    return PreParser::ThisExpression(Self::impl_(this));
                }
                return PreParser::NewThisExpression(Self::impl_(this), beg_pos);
            }
            Token::kAssignDiv | Token::kDiv => return Self::internal_ParseRegExpLiteral_76bc0(this),
            Token::kFunction => return Self::internal_ParseFunctionExpression_284d1(this),
            Token::kSuper => return Self::internal_ParseSuperExpression_5d244(this),
            Token::kImport => return Self::internal_ParseImportExpressions_168d9(this),
            Token::kLeftBracket => return Self::internal_ParseArrayLiteral_dd885(this),
            Token::kLeftBrace => return Self::internal_ParseObjectLiteral_06014(this),
            Token::kLeftParen => {
                Self::Consume(this, Token::kLeftParen);
                if Self::Check(this, Token::kRightParen) {
                    // clear last next_arrow_function_info tracked strict parameters error.
                    ParserBase_NextArrowFunctionInfo::<PreParser>::ClearStrictParameterError(
                        &raw mut (*this).next_arrow_function_info_,
                    );
                    // ()=>x.  The continuation that consumes the => is in
                    // ParseAssignmentExpressionCoverGrammar.
                    if Self::peek(this) != Token::kArrow {
                        Self::internal_ReportUnexpectedToken_Value_f2977(this, Token::kRightParen);
                    }
                    (*this).next_arrow_function_info_.scope =
                        Self::NewFunctionScope(this, function_kind::kArrowFunction, std::ptr::null_mut::<Zone>());
                    (*this).next_arrow_function_info_.function_literal_id = Self::PeekNextInfoId(this);
                    (*this).next_arrow_function_info_.could_be_immediately_invoked =
                        (*this).position_after_last_primary_expression_open_parenthesis_ == beg_pos;
                    return PreParserFactory::NewEmptyParentheses(Self::factory(this), beg_pos);
                }
                let mut scope_snapshot = Scope_Snapshot::new(Self::scope(this));
                let _scope_snapshot = rt::guard(&raw mut scope_snapshot);
                let could_be_immediately_invoked_arrow_function =
                    (*this).position_after_last_primary_expression_open_parenthesis_ == beg_pos;
                rt::local!(maybe_arrow, ArrowHeadParsingScope<ParserTypes_PreParser, PreParser>);
                ArrowHeadParsingScope::<ParserTypes_PreParser, PreParser>::ctor_PreParser_ptr(
                    maybe_arrow,
                    Self::impl_(this),
                    function_kind::kArrowFunction,
                    Self::PeekNextInfoId(this),
                );
                let _maybe_arrow = rt::guard(maybe_arrow);
                (*this).position_after_last_primary_expression_open_parenthesis_ = Self::peek_position(this);
                // Heuristically try to detect immediately called functions before
                // seeing the call parentheses.
                if Self::peek(this) == Token::kFunction
                    || (Self::peek(this) == Token::kAsync && Self::PeekAhead(this) == Token::kFunction)
                {
                    ParserBase_FunctionState::<PreParser, PreParserStatement>::set_next_function_is_likely_called(
                        (*this).function_state_,
                    );
                }
                let _scope = rt::scoped(ParserBase_PreParser_AcceptINScope::new(this, true));
                let mut expr = Self::internal_ParseExpressionCoverGrammar_73210(this);
                PreParserExpression::mark_parenthesized(PreParserExpression::op_arrow(&raw mut expr));
                Self::internal_Expect_Value_27928(this, Token::kRightParen);
                if Self::peek(this) == Token::kArrow {
                    (*this).next_arrow_function_info_.scope = ArrowHeadParsingScope::<ParserTypes_PreParser, PreParser>::internal_ValidateAndCreateScope_7f2f7(maybe_arrow);
                    (*this).next_arrow_function_info_.function_literal_id =
                        ArrowHeadParsingScope::<ParserTypes_PreParser, PreParser>::function_literal_id(maybe_arrow);
                    (*this).next_arrow_function_info_.could_be_immediately_invoked =
                        could_be_immediately_invoked_arrow_function;
                    Scope_Snapshot::Reparent(&raw mut scope_snapshot, (*this).next_arrow_function_info_.scope);
                } else {
                    ArrowHeadParsingScope::<ParserTypes_PreParser, PreParser>::internal_ValidateExpression_3beac(
                        maybe_arrow,
                    );
                }
                return expr;
            }
            Token::kClass => return Self::internal_ParseClassExpression_Scope_ptr_2ccfb(this, Self::scope(this)),
            Token::kTemplateSpan | Token::kTemplateTail => {
                return Self::ParseTemplateLiteral_PreParserExpression(
                    this,
                    PreParser::NullExpression(),
                    beg_pos,
                    false,
                );
            }
            Token::kMod => {
                if (*Self::flags(this)).allow_natives_syntax() {
                    return Self::internal_ParseV8Intrinsic_27811(this);
                }
            }
            _ => {}
        }
        Self::internal_ReportUnexpectedToken_Value_f2977(this, Self::Next(this));
        PreParser::FailureExpression()
    }

    #[inline(always)]
    pub unsafe fn internal_ParseExpression_95c4e(this: *mut Self) -> PreParserExpression {
        rt::local!(expression_scope, ExpressionParsingScope<ParserTypes_PreParser, PreParser>);
        ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::ctor_PreParser_ptr(
            expression_scope,
            Self::impl_(this),
            kExpression,
        );
        let _expression_scope = rt::guard(expression_scope);
        let _scope = rt::scoped(ParserBase_PreParser_AcceptINScope::new(this, true));
        let result = Self::internal_ParseExpressionCoverGrammar_73210(this);
        ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::internal_ValidateExpression_0b30a(expression_scope);
        result
    }

    #[inline(always)]
    pub unsafe fn internal_ParseConditionalChainAssignmentExpression_bool_ptr_8ff34(
        this: *mut Self,
        else_found: *mut bool,
    ) -> PreParserExpression {
        rt::local!(expression_scope, ExpressionParsingScope<ParserTypes_PreParser, PreParser>);
        ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::ctor_PreParser_ptr(
            expression_scope,
            Self::impl_(this),
            kExpression,
        );
        let _expression_scope = rt::guard(expression_scope);
        let result =
            Self::internal_ParseConditionalChainAssignmentExpressionCoverGrammar_bool_ptr_5f591(this, else_found);
        ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::internal_ValidateExpression_0b30a(expression_scope);
        result
    }

    #[inline(always)]
    pub unsafe fn internal_ParseAssignmentExpression_cf0e1(this: *mut Self) -> PreParserExpression {
        rt::local!(expression_scope, ExpressionParsingScope<ParserTypes_PreParser, PreParser>);
        ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::ctor_PreParser_ptr(
            expression_scope,
            Self::impl_(this),
            kExpression,
        );
        let _expression_scope = rt::guard(expression_scope);
        let result = Self::internal_ParseAssignmentExpressionCoverGrammar_52a68(this);
        ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::internal_ValidateExpression_0b30a(expression_scope);
        result
    }

    pub unsafe fn internal_ParseExpressionCoverGrammar_73210(this: *mut Self) -> PreParserExpression {
        // Expression ::
        //   AssignmentExpression
        //   Expression ',' AssignmentExpression

        let mut list = PreParserExpressionList::new(Self::pointer_buffer(this));
        let mut expression = PreParserExpression::new();
        let mut accumulation_scope =
            AccumulationScope::<ParserTypes_PreParser, PreParser>::new(Self::expression_scope(this));
        let _accumulation_scope = rt::guard(&raw mut accumulation_scope);
        let mut variable_index: i32 = 0;
        loop {
            if Self::peek(this) == Token::kEllipsis
                && ExpressionScope::<ParserTypes_PreParser, PreParser>::CanBeArrowParameterDeclaration(
                    Self::expression_scope(this),
                )
            {
                return Self::ParseArrowParametersWithRest(
                    this,
                    &raw mut list,
                    &raw mut accumulation_scope,
                    variable_index,
                );
            }
            let expr_pos = Self::peek_position(this);
            expression = Self::internal_ParseAssignmentExpressionCoverGrammar_52a68(this);
            Self::ClassifyArrowParameter_AccumulationScope_ParserTypes_PreParser_ptr(
                this,
                &raw mut accumulation_scope,
                expr_pos,
                expression,
            );
            if ExpressionScope::<ParserTypes_PreParser, PreParser>::CanBeArrowParameterDeclaration(
                Self::expression_scope(this),
            ) {
                variable_index = ExpressionScope::<ParserTypes_PreParser, PreParser>::SetInitializers(
                    Self::expression_scope(this),
                    variable_index,
                    Self::peek_position(this),
                );
            }
            PreParserExpressionList::Add(&raw mut list, &raw const expression);
            if !Self::Check(this, Token::kComma) {
                break;
            }
            if ExpressionScope::<ParserTypes_PreParser, PreParser>::CanBeArrowParameterDeclaration(
                Self::expression_scope(this),
            ) && Self::peek(this) == Token::kRightParen
                && Self::PeekAhead(this) == Token::kArrow
            {
                // a trailing comma is allowed at the end of an arrow parameter list
                break;
            }
            // Pass on the 'set_next_function_is_likely_called' flag if we have
            // several function literals separated by comma.
            if Self::peek(this) == Token::kFunction
                && ParserBase_FunctionState::<PreParser, PreParserStatement>::previous_function_was_likely_called(
                    (*this).function_state_,
                )
            {
                ParserBase_FunctionState::<PreParser, PreParserStatement>::set_next_function_is_likely_called(
                    (*this).function_state_,
                );
            }
        }
        // Return the single element if the list is empty. We need to do this because
        // callers of this function care about the type of the result if there was
        // only a single assignment expression. The preparser would lose this
        // information otherwise.
        if list.length() == 1 {
            return expression;
        }
        PreParser::ExpressionListToExpression(Self::impl_(this), &raw const list)
    }

    pub unsafe fn ParseArrowParametersWithRest(
        this: *mut Self,
        list: *mut PreParserExpressionList,
        accumulation_scope: *mut AccumulationScope<ParserTypes_PreParser, PreParser>,
        seen_variables: i32,
    ) -> PreParserExpression {
        Self::Consume(this, Token::kEllipsis);
        let ellipsis = *Scanner::location(Self::scanner(this));
        let pattern_pos = Self::peek_position(this);
        let mut pattern = Self::internal_ParseBindingPattern_7388e(this);
        if !(*PreParserExpression::op_arrow(&raw mut pattern)).IsFailureExpression() {
            Self::ClassifyArrowParameter_AccumulationScope_ParserTypes_PreParser_ptr(
                this,
                accumulation_scope,
                pattern_pos,
                pattern,
            );
        }
        ExpressionScope::<ParserTypes_PreParser, PreParser>::RecordNonSimpleParameter(Self::expression_scope(this));
        if Self::peek(this) == Token::kAssign {
            Self::internal_ReportMessage_MessageTemplate_1241_b27fa(this, message_template::kRestDefaultInitializer);
        } else if Self::peek(this) == Token::kComma {
            Self::internal_ReportMessage_MessageTemplate_1241_b27fa(this, message_template::kParamAfterRest);
        }
        if Self::has_error(this) {
            AccumulationScope::<ParserTypes_PreParser, PreParser>::internal_ValidateDeclaration_a102a(
                accumulation_scope,
            );
            return PreParser::FailureExpression();
        }
        let spread =
            PreParserFactory::NewSpread(Self::factory(this), &raw const pattern, ellipsis.beg_pos, pattern_pos);
        ExpressionScope::<ParserTypes_PreParser, PreParser>::SetInitializers(
            Self::expression_scope(this),
            seen_variables,
            Self::peek_position(this),
        );
        // 'x, y, ...z' in CoverParenthesizedExpressionAndArrowParameterList only
        // as the formal parameters of'(x, y, ...z) => foo', and is not itself a
        // valid expression.
        if Self::peek(this) != Token::kRightParen || Self::PeekAhead(this) != Token::kArrow {
            PreParser::ReportUnexpectedTokenAt(
                Self::impl_(this),
                ellipsis,
                Token::kEllipsis,
                message_template::kUnexpectedToken,
            );
            return PreParser::FailureExpression();
        }
        PreParserExpressionList::Add(list, &raw const spread);
        PreParser::ExpressionListToExpression(Self::impl_(this), list)
    }

    pub unsafe fn internal_ParseArrayLiteral_dd885(this: *mut Self) -> PreParserExpression {
        // ArrayLiteral ::
        //   '[' Expression? (',' Expression?)* ']'

        let pos = Self::peek_position(this);
        let mut values = PreParserExpressionList::new(Self::pointer_buffer(this));
        let mut first_spread_index: i32 = -1;
        Self::Consume(this, Token::kLeftBracket);
        let mut accumulation_scope =
            AccumulationScope::<ParserTypes_PreParser, PreParser>::new(Self::expression_scope(this));
        let _accumulation_scope = rt::guard(&raw mut accumulation_scope);
        while !Self::Check(this, Token::kRightBracket) {
            let mut elem: PreParserExpression;
            if Self::peek(this) == Token::kComma {
                elem = PreParserFactory::NewTheHoleLiteral(Self::factory(this));
            } else if Self::Check(this, Token::kEllipsis) {
                let start_pos = Self::position(this);
                let expr_pos = Self::peek_position(this);
                let mut argument =
                    Self::ParsePossibleDestructuringSubPattern_AccumulationScope_ParserTypes_PreParser_ptr(
                        this,
                        &raw mut accumulation_scope,
                    );
                elem = PreParserFactory::NewSpread(Self::factory(this), &raw const argument, start_pos, expr_pos);
                if first_spread_index < 0 {
                    first_spread_index = values.length();
                }
                if (*PreParserExpression::op_arrow(&raw mut argument)).IsAssignment() {
                    ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordPatternError_Location_ref_MessageTemplate_8427c(Self::expression_scope(this), &Scanner_Location::new_i32(start_pos, Self::end_position(this)), message_template::kInvalidDestructuringTarget);
                }
                if Self::peek(this) == Token::kComma {
                    ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordPatternError_Location_ref_MessageTemplate_8427c(Self::expression_scope(this), &Scanner_Location::new_i32(start_pos, Self::end_position(this)), message_template::kElementAfterRest);
                }
            } else if Token::IsLiteral(Self::peek(this))
                && Scanner::HasImmediateCommaOrRightBracket(Self::scanner(this))
            {
                let begin = Self::peek_position(this);
                elem = PreParser::ExpressionFromLiteral(Self::impl_(this), Self::Next(this), begin);
                ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordPatternError_Location_ref_MessageTemplate_8427c(Self::expression_scope(this), &Scanner_Location::new_i32(begin, Self::end_position(this)), message_template::kInvalidDestructuringTarget);
            } else {
                elem = Self::ParsePossibleDestructuringSubPattern_AccumulationScope_ParserTypes_PreParser_ptr(
                    this,
                    &raw mut accumulation_scope,
                );
            }
            PreParserExpressionList::Add(&raw mut values, &raw const elem);
            if Self::peek(this) != Token::kRightBracket {
                Self::internal_Expect_Value_27928(this, Token::kComma);
                if (*PreParserExpression::op_arrow(&raw mut elem)).IsFailureExpression() {
                    return elem;
                }
            }
        }
        PreParserFactory::NewArrayLiteral(Self::factory(this), &raw const values, first_spread_index, pos)
    }

    pub unsafe fn internal_ParseProperty_ParsePropertyInfo_ptr_4257b(
        this: *mut Self,
        prop_info: *mut ParserBase_PreParser_ParsePropertyInfo,
    ) -> PreParserExpression {
        if Self::Check(this, Token::kAsync) {
            let token = Self::peek(this);
            if (token != Token::kMul
                && ParserBase_PreParser_ParsePropertyInfo::ParsePropertyKindFromToken(prop_info, token))
                || Scanner::HasLineTerminatorBeforeNext(Self::scanner(this))
            {
                (*prop_info).name = PreParser::GetIdentifier(Self::impl_(this));
                return PreParserFactory::NewStringLiteral(
                    Self::factory(this),
                    &raw const (*prop_info).name,
                    Self::position(this),
                );
            }
            (*prop_info).function_flags = Flags::<u8, u8>::base_new_T_a7beb(parse_function_flag::kIsAsync);
            (*prop_info).kind = parse_property_kind::kMethod;
        }
        if Self::Check(this, Token::kMul) {
            Flags::<u8, u8>::base_op_or_assign_T_c7051(
                &raw mut (*prop_info).function_flags,
                parse_function_flag::kIsGenerator,
            );
            (*prop_info).kind = parse_property_kind::kMethod;
        }
        if (*prop_info).kind == parse_property_kind::kNotSet
            && base_IsInRange_T_T_T_20_971a3(Self::peek(this), Token::kGet, Token::kSet)
        {
            let token = Self::Next(this);
            if ParserBase_PreParser_ParsePropertyInfo::ParsePropertyKindFromToken(prop_info, Self::peek(this)) {
                (*prop_info).name = PreParser::GetIdentifier(Self::impl_(this));
                return PreParserFactory::NewStringLiteral(
                    Self::factory(this),
                    &raw const (*prop_info).name,
                    Self::position(this),
                );
            }
            if token == Token::kGet {
                (*prop_info).kind = parse_property_kind::kAccessorGetter;
            } else if token == Token::kSet {
                (*prop_info).kind = parse_property_kind::kAccessorSetter;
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
        let on_1 = Self::peek(this);
        let is_array_index: bool;
        match on_1 {
            Token::kPrivateName => {
                (*prop_info).is_private = true;
                is_array_index = false;
                Self::Consume(this, Token::kPrivateName);
                if (*prop_info).kind == parse_property_kind::kNotSet {
                    ParserBase_PreParser_ParsePropertyInfo::ParsePropertyKindFromToken(prop_info, Self::peek(this));
                }
                (*prop_info).name = PreParser::GetIdentifier(Self::impl_(this));
                if (*prop_info).position == parser_base_property_position::kObjectLiteral {
                    Self::internal_ReportUnexpectedToken_Value_f2977(this, Token::kPrivateName);
                    (*prop_info).kind = parse_property_kind::kNotSet;
                    return PreParser::FailureExpression();
                }
            }
            Token::kString => {
                Self::Consume(this, Token::kString);
                (*prop_info).name = if Self::peek(this) == Token::kColon {
                    PreParser::GetSymbol(Self::impl_(this))
                } else {
                    PreParser::GetIdentifier(Self::impl_(this))
                };
                is_array_index = PreParser::IsArrayIndex(&raw const (*prop_info).name, &raw mut index);
            }
            Token::kSmi => {
                Self::Consume(this, Token::kSmi);
                index = Scanner::smi_value(Self::scanner(this));
                is_array_index = true;
                // Token::kSmi were scanned from their canonical representation.
                (*prop_info).name = PreParser::GetSymbol(Self::impl_(this));
            }
            Token::kNumber => {
                Self::Consume(this, Token::kNumber);
                (*prop_info).name = PreParser::GetNumberAsSymbol(Self::impl_(this));
                is_array_index = PreParser::IsArrayIndex(&raw const (*prop_info).name, &raw mut index);
            }
            Token::kBigInt => {
                Self::Consume(this, Token::kBigInt);
                (*prop_info).name = PreParser::GetBigIntAsSymbol(Self::impl_(this));
                is_array_index = PreParser::IsArrayIndex(&raw const (*prop_info).name, &raw mut index);
            }
            Token::kLeftBracket => {
                (*prop_info).name = PreParser::NullIdentifier();
                (*prop_info).is_computed_name = true;
                Self::Consume(this, Token::kLeftBracket);
                let _scope = rt::scoped(ParserBase_PreParser_AcceptINScope::new(this, true));
                __Cr_optional_695cf::<AllowReindexScope, __optional_move_base_AllowReindexScope_0>::emplace_i32_ptr_0(
                    &raw mut (*prop_info).allow_reindex_scope,
                    &mut &raw mut (*this).max_drift_,
                );
                let mut expression = Self::internal_ParseAssignmentExpression_cf0e1(this);
                Self::internal_Expect_Value_27928(this, Token::kRightBracket);
                if (*prop_info).kind == parse_property_kind::kNotSet {
                    ParserBase_PreParser_ParsePropertyInfo::ParsePropertyKindFromToken(prop_info, Self::peek(this));
                }
                return expression;
            }
            _ => {
                if on_1 == Token::kEllipsis {
                    if (*prop_info).kind == parse_property_kind::kNotSet {
                        (*prop_info).name = PreParser::NullIdentifier();
                        Self::Consume(this, Token::kEllipsis);
                        let start_pos = Self::peek_position(this);
                        let mut expression =
                            Self::ParsePossibleDestructuringSubPattern_AccumulationScope_ParserTypes_PreParser_ptr(
                                this,
                                (*prop_info).accumulation_scope,
                            );
                        (*prop_info).kind = parse_property_kind::kSpread;
                        if !PreParser::IsIdentifier(expression)
                            && !(*PreParserExpression::op_arrow(&raw mut expression)).IsProperty()
                        {
                            if !(*prop_info).accumulation_scope.is_null() {
                                AccumulationScope::<ParserTypes_PreParser, PreParser>::internal_ValidateExpression_b4c90((*prop_info).accumulation_scope);
                            }
                            ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordDeclarationError_Location_ref_MessageTemplate_b65f4(Self::expression_scope(this), &Scanner_Location::new_i32(start_pos, Self::end_position(this)), message_template::kInvalidRestBindingPattern);
                            ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordPatternError_Location_ref_MessageTemplate_8427c(Self::expression_scope(this), &Scanner_Location::new_i32(start_pos, Self::end_position(this)), message_template::kInvalidRestAssignmentPattern);
                        }
                        if Self::peek(this) == Token::kComma {
                            ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordPatternError_Location_ref_MessageTemplate_8427c(Self::expression_scope(this), Scanner::location(Self::scanner(this)), message_template::kElementAfterRest);
                        }
                        return expression;
                    }
                }
                (*prop_info).name = Self::internal_ParsePropertyName_0d9b5(this);
                is_array_index = false;
            }
        }
        if (*prop_info).kind == parse_property_kind::kNotSet {
            ParserBase_PreParser_ParsePropertyInfo::ParsePropertyKindFromToken(prop_info, Self::peek(this));
        }
        if is_array_index {
            PreParserFactory::NewNumberLiteral(Self::factory(this), index as f64, pos)
        } else {
            PreParserFactory::NewStringLiteral(Self::factory(this), &raw const (*prop_info).name, pos)
        }
    }

    #[inline(always)]
    pub unsafe fn VerifyCanHaveAutoAccessorOrThrow_PreParserExpression(
        this: *mut Self,
        prop_info: *mut ParserBase_PreParser_ParsePropertyInfo,
        mut name_expression: PreParserExpression,
        name_token_position: i32,
    ) -> bool {
        match (*prop_info).kind {
            parse_property_kind::kAssign
            | parse_property_kind::kClassField
            | parse_property_kind::kShorthandOrClassField
            | parse_property_kind::kNotSet => {
                (*prop_info).kind = parse_property_kind::kAutoAccessorClassField;
                true
            }
            _ => {
                PreParser::ReportUnexpectedTokenAt(
                    Self::impl_(this),
                    Scanner_Location::new_i32(
                        name_token_position,
                        if (*PreParserExpression::op_arrow(&raw mut name_expression)).position() < name_token_position {
                            name_token_position
                        } else {
                            (*PreParserExpression::op_arrow(&raw mut name_expression)).position()
                        },
                    ),
                    Token::kAccessor,
                    message_template::kUnexpectedToken,
                );
                false
            }
        }
    }

    #[inline(always)]
    pub unsafe fn ParseCurrentSymbolAsClassFieldOrMethod_PreParserExpression_ptr(
        this: *mut Self,
        prop_info: *mut ParserBase_PreParser_ParsePropertyInfo,
        name_expression: *mut PreParserExpression,
    ) -> bool {
        if Self::peek(this) == Token::kLeftParen {
            (*prop_info).kind = parse_property_kind::kMethod;
            (*prop_info).name = PreParser::GetIdentifier(Self::impl_(this));
            *name_expression = PreParserFactory::NewStringLiteral(
                Self::factory(this),
                &raw const (*prop_info).name,
                Self::position(this),
            );
            return true;
        }
        if Self::peek(this) == Token::kAssign || Token::IsAutoSemicolon(Self::peek(this)) {
            (*prop_info).name = PreParser::GetIdentifier(Self::impl_(this));
            *name_expression = PreParserFactory::NewStringLiteral(
                Self::factory(this),
                &raw const (*prop_info).name,
                Self::position(this),
            );
            return true;
        }
        false
    }

    #[inline(always)]
    pub unsafe fn ParseAccessorPropertyOrAutoAccessors_PreParserExpression_ptr(
        this: *mut Self,
        prop_info: *mut ParserBase_PreParser_ParsePropertyInfo,
        name_expression: *mut PreParserExpression,
        name_token_position: *mut i32,
    ) -> bool {
        // accessor [no LineTerminator here] ClassElementName[?Yield, ?Await]
        // Initializer[~In, ?Yield, ?Await]opt ;
        Self::Consume(this, Token::kAccessor);
        *name_token_position = (*Scanner::peek_location(Self::scanner(this))).beg_pos;
        // Ordinary fields and methods named "accessor" allow a line terminator.
        if Self::ParseCurrentSymbolAsClassFieldOrMethod_PreParserExpression_ptr(this, prop_info, name_expression) {
            return true;
        }
        // If there is a line terminator here, it cannot be an auto-accessor.
        if Scanner::HasLineTerminatorBeforeNext(Self::scanner(this))
            || Scanner::literal_contains_escapes(Self::scanner(this))
        {
            (*prop_info).kind = parse_property_kind::kClassField;
            (*prop_info).name = PreParser::GetIdentifier(Self::impl_(this));
            *name_expression = PreParserFactory::NewStringLiteral(
                Self::factory(this),
                &raw const (*prop_info).name,
                Self::position(this),
            );
            return true;
        }
        *name_expression = Self::internal_ParseProperty_ParsePropertyInfo_ptr_4257b(this, prop_info);
        Self::VerifyCanHaveAutoAccessorOrThrow_PreParserExpression(
            this,
            prop_info,
            *name_expression,
            *name_token_position,
        )
    }

    pub unsafe fn internal_ParseClassPropertyDefinition_ClassInfo_ptr_ParsePropertyInfo_ptr_bool_6c535(
        this: *mut Self,
        class_info: *mut ParserBase_PreParser_ClassInfo,
        prop_info: *mut ParserBase_PreParser_ParsePropertyInfo,
        has_extends: bool,
    ) -> PreParserExpression {
        let next_info_id = Self::PeekNextInfoId(this);
        let name_token = Self::peek(this);
        let property_beg_pos = Self::peek_position(this);
        let mut name_token_position = property_beg_pos;
        let mut name_expression = PreParserExpression::new();
        if name_token == Token::kStatic {
            Self::Consume(this, Token::kStatic);
            name_token_position = (*Scanner::peek_location(Self::scanner(this))).beg_pos;
            if !Self::ParseCurrentSymbolAsClassFieldOrMethod_PreParserExpression_ptr(
                this,
                prop_info,
                &raw mut name_expression,
            ) {
                (*prop_info).is_static = true;
                if (*v8_flags.p()).js_decorators.to_bool() && Self::peek(this) == Token::kAccessor {
                    if !Self::ParseAccessorPropertyOrAutoAccessors_PreParserExpression_ptr(
                        this,
                        prop_info,
                        &raw mut name_expression,
                        &raw mut name_token_position,
                    ) {
                        return PreParser::NullLiteralProperty();
                    }
                } else {
                    name_expression = Self::internal_ParseProperty_ParsePropertyInfo_ptr_4257b(this, prop_info);
                }
            }
        } else if (*v8_flags.p()).js_decorators.to_bool() && name_token == Token::kAccessor {
            if !Self::ParseAccessorPropertyOrAutoAccessors_PreParserExpression_ptr(
                this,
                prop_info,
                &raw mut name_expression,
                &raw mut name_token_position,
            ) {
                return PreParser::NullLiteralProperty();
            }
        } else {
            name_expression = Self::internal_ParseProperty_ParsePropertyInfo_ptr_4257b(this, prop_info);
        }
        match (*prop_info).kind {
            parse_property_kind::kAssign
            | parse_property_kind::kAutoAccessorClassField
            | parse_property_kind::kClassField
            | parse_property_kind::kShorthandOrClassField
            | parse_property_kind::kNotSet => {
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
                        && next_info_id != Self::PeekNextInfoId(this)
                        && !if (*prop_info).is_static {
                            ParserBase_PreParser_ClassInfo::has_static_elements(class_info)
                        } else {
                            ParserBase_PreParser_ClassInfo::has_instance_members(class_info)
                        }
                    {
                        PreParser::ReindexComputedMemberName(Self::impl_(this), &raw const name_expression, __Cr_optional_695cf::<AllowReindexScope, __optional_move_base_AllowReindexScope_0>::__Cr_op_deref_6c06b(&raw mut (*prop_info).allow_reindex_scope));
                    }
                } else {
                    Self::CheckClassFieldName_PreParserIdentifier(this, (*prop_info).name, (*prop_info).is_static);
                }
                let value = Self::internal_ParseMemberInitializer_ClassInfo_ptr_i32_i32_bool_d7df0(
                    this,
                    class_info,
                    property_beg_pos,
                    next_info_id,
                    (*prop_info).is_static,
                );
                Self::internal_ExpectSemicolon_fa540(this);
                let result: PreParserExpression = if (*prop_info).kind == parse_property_kind::kAutoAccessorClassField {
                    // Declare the auto-accessor synthetic getter and setter here where we
                    // have access to the property position in parsing and preparsing.
                    PreParser::NewClassLiteralPropertyWithAccessorInfo(
                        Self::impl_(this),
                        Scope::AsClassScope(Self::scope(this)),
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
                    (*prop_info).kind = parse_property_kind::kClassField;
                    PreParserFactory::NewClassLiteralProperty(
                        Self::factory(this),
                        &raw const name_expression,
                        &raw const value,
                        ClassLiteralProperty::FIELD,
                        (*prop_info).is_static,
                        (*prop_info).is_computed_name,
                        (*prop_info).is_private,
                    )
                };
                return result;
            }
            parse_property_kind::kMethod => {
                // MethodDefinition
                //    PropertyName '(' StrictFormalParameters ')' '{' FunctionBody '}'
                //    '*' PropertyName '(' StrictFormalParameters ')' '{' FunctionBody '}'
                //    async PropertyName '(' StrictFormalParameters ')'
                //        '{' FunctionBody '}'
                //    async '*' PropertyName '(' StrictFormalParameters ')'
                //        '{' FunctionBody '}'

                if !(*prop_info).is_computed_name {
                    Self::CheckClassMethodName_PreParserIdentifier(
                        this,
                        (*prop_info).name,
                        parse_property_kind::kMethod,
                        (*prop_info).function_flags,
                        (*prop_info).is_static,
                        &raw mut (*class_info).has_seen_constructor,
                    );
                }
                let mut kind = Self::MethodKindFor(this, (*prop_info).is_static, (*prop_info).function_flags);
                if !(*prop_info).is_static && PreParser::IsConstructor(Self::impl_(this), (*prop_info).name) {
                    (*class_info).has_seen_constructor = true;
                    kind =
                        if has_extends { function_kind::kDerivedConstructor } else { function_kind::kBaseConstructor };
                }
                let value = PreParser::ParseFunctionLiteral(
                    Self::impl_(this),
                    (*prop_info).name,
                    *Scanner::location(Self::scanner(this)),
                    kSkipFunctionNameCheck,
                    kind,
                    name_token_position,
                    function_syntax_kind::kAccessorOrMethod,
                    Self::language_mode(this),
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                );
                let result = PreParserFactory::NewClassLiteralProperty(
                    Self::factory(this),
                    &raw const name_expression,
                    &raw const value,
                    ClassLiteralProperty::METHOD,
                    (*prop_info).is_static,
                    (*prop_info).is_computed_name,
                    (*prop_info).is_private,
                );
                return result;
            }
            parse_property_kind::kAccessorGetter | parse_property_kind::kAccessorSetter => {
                let is_get = (*prop_info).kind == parse_property_kind::kAccessorGetter;
                if !(*prop_info).is_computed_name {
                    Self::CheckClassMethodName_PreParserIdentifier(
                        this,
                        (*prop_info).name,
                        (*prop_info).kind,
                        Flags::<u8, u8>::base_new_T_a7beb(parse_function_flag::kIsNormal),
                        (*prop_info).is_static,
                        &raw mut (*class_info).has_seen_constructor,
                    );
                    // Make sure the name expression is a string since we need a Name for
                    // Runtime_DefineAccessorPropertyUnchecked and since we can determine
                    // this statically we can skip the extra runtime check.
                    name_expression = PreParserFactory::NewStringLiteral(
                        Self::factory(this),
                        &raw const (*prop_info).name,
                        (*PreParserExpression::op_arrow(&raw mut name_expression)).position(),
                    );
                }
                let mut kind: FunctionKind = if (*prop_info).is_static {
                    if is_get { function_kind::kStaticGetterFunction } else { function_kind::kStaticSetterFunction }
                } else if is_get {
                    function_kind::kGetterFunction
                } else {
                    function_kind::kSetterFunction
                };
                let value = PreParser::ParseFunctionLiteral(
                    Self::impl_(this),
                    (*prop_info).name,
                    *Scanner::location(Self::scanner(this)),
                    kSkipFunctionNameCheck,
                    kind,
                    name_token_position,
                    function_syntax_kind::kAccessorOrMethod,
                    Self::language_mode(this),
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                );
                let property_kind: ClassLiteralProperty_Kind =
                    if is_get { ClassLiteralProperty::GETTER } else { ClassLiteralProperty::SETTER };
                let result = PreParserFactory::NewClassLiteralProperty(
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
                return result;
            }
            parse_property_kind::kValue | parse_property_kind::kShorthand | parse_property_kind::kSpread => {
                PreParser::ReportUnexpectedTokenAt(
                    Self::impl_(this),
                    Scanner_Location::new_i32(
                        name_token_position,
                        if (*PreParserExpression::op_arrow(&raw mut name_expression)).position() < name_token_position {
                            name_token_position
                        } else {
                            (*PreParserExpression::op_arrow(&raw mut name_expression)).position()
                        },
                    ),
                    name_token,
                    message_template::kUnexpectedToken,
                );
                return PreParser::NullLiteralProperty();
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn internal_ParseMemberInitializer_ClassInfo_ptr_i32_i32_bool_d7df0(
        this: *mut Self,
        class_info: *mut ParserBase_PreParser_ClassInfo,
        beg_pos: i32,
        info_id: i32,
        is_static: bool,
    ) -> PreParserExpression {
        let _body_parsing_scope = rt::scoped(
            ParserBase_FunctionParsingScope::<PreParser, ParserTypes_PreParser>::new_PreParser_ptr(Self::impl_(this)),
        );
        let initializer_scope: *mut DeclarationScope = if is_static {
            ParserBase_PreParser_ClassInfo::EnsureStaticElementsScope::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypes_PreParser,
                PreParserFormalParameters,
                PreParserStatement,
            >(class_info, this, beg_pos, info_id)
        } else {
            ParserBase_PreParser_ClassInfo::EnsureInstanceMembersScope::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypes_PreParser,
                PreParserFormalParameters,
                PreParserStatement,
            >(class_info, this, beg_pos, info_id)
        };
        if Self::Check(this, Token::kAssign) {
            rt::local!(initializer_state, ParserBase_FunctionState<PreParser, PreParserStatement>);
            ParserBase_FunctionState::<PreParser, PreParserStatement>::ctor(
                initializer_state,
                &raw mut (*this).function_state_,
                &raw mut (*this).scope_,
                initializer_scope,
            );
            let _initializer_state = rt::guard(initializer_state);
            let _scope = rt::scoped(ParserBase_PreParser_AcceptINScope::new(this, true));
            let result = Self::internal_ParseAssignmentExpression_cf0e1(this);
            Scope::set_end_position(initializer_scope as *mut Scope, Self::end_position(this));
            return result;
        }
        Scope::set_end_position(initializer_scope as *mut Scope, Self::end_position(this));
        PreParserFactory::NewUndefinedLiteral(Self::factory(this), kNoSourcePosition)
    }

    pub unsafe fn internal_ParseClassStaticBlock_ClassInfo_ptr_3c737(
        this: *mut Self,
        class_info: *mut ParserBase_PreParser_ClassInfo,
    ) -> PreParserBlock {
        Self::Consume(this, Token::kStatic);
        let initializer_scope = ParserBase_PreParser_ClassInfo::EnsureStaticElementsScope::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            ParserTypes_PreParser,
            PreParserFormalParameters,
            PreParserStatement,
        >(class_info, this, Self::position(this), Self::PeekNextInfoId(this));
        rt::local!(initializer_state, ParserBase_FunctionState<PreParser, PreParserStatement>);
        ParserBase_FunctionState::<PreParser, PreParserStatement>::ctor(
            initializer_state,
            &raw mut (*this).function_state_,
            &raw mut (*this).scope_,
            initializer_scope,
        );
        let _initializer_state = rt::guard(initializer_state);
        let _body_parsing_scope = rt::scoped(
            ParserBase_FunctionParsingScope::<PreParser, ParserTypes_PreParser>::new_PreParser_ptr(Self::impl_(this)),
        );
        let _accept_in = rt::scoped(ParserBase_PreParser_AcceptINScope::new(this, true));
        // Each static block has its own var and lexical scope, so make a new var
        // block scope instead of using the synthetic members initializer function
        // scope.
        let static_block_var_scope = Self::NewVarblockScope(this);
        let static_block = Self::internal_ParseBlock_ZoneList_const_AstRawString_ptr_ptr_Scope_ptr_df405(
            this,
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            static_block_var_scope as *mut Scope,
        );
        Self::internal_CheckConflictingVarDeclarations_DeclarationScope_ptr_c4a35(this, static_block_var_scope);
        Scope::set_end_position(initializer_scope as *mut Scope, Self::end_position(this));
        static_block
    }

    pub unsafe fn internal_ParseObjectPropertyDefinition_ParsePropertyInfo_ptr_bool_ptr_140d0(
        this: *mut Self,
        prop_info: *mut ParserBase_PreParser_ParsePropertyInfo,
        has_seen_proto: *mut bool,
    ) -> PreParserExpression {
        let name_token = Self::peek(this);
        let next_loc = *Scanner::peek_location(Self::scanner(this));
        let mut name_expression = Self::internal_ParseProperty_ParsePropertyInfo_ptr_4257b(this, prop_info);
        let name = (*prop_info).name;
        let function_flags = (*prop_info).function_flags;
        match (*prop_info).kind {
            parse_property_kind::kSpread => {
                (*prop_info).is_computed_name = true;
                (*prop_info).is_rest = true;
                return PreParserFactory::NewObjectLiteralProperty_Kind(
                    Self::factory(this),
                    &PreParserFactory::NewTheHoleLiteral(Self::factory(this)),
                    &raw const name_expression,
                    ObjectLiteralProperty::SPREAD,
                    true,
                );
            }
            parse_property_kind::kValue => {
                if !(*prop_info).is_computed_name
                    && Scanner::CurrentLiteralEquals_10(Self::scanner(this), c"__proto__".as_ptr() as *const [i8; 10])
                {
                    if *has_seen_proto {
                        ExpressionScope::<ParserTypes_PreParser, PreParser>::RecordExpressionError(
                            Self::expression_scope(this),
                            Scanner::location(Self::scanner(this)),
                            message_template::kDuplicateProto,
                        );
                    }
                    *has_seen_proto = true;
                }
                Self::Consume(this, Token::kColon);
                let mut value = Self::ParsePossibleDestructuringSubPattern_AccumulationScope_ParserTypes_PreParser_ptr(
                    this,
                    (*prop_info).accumulation_scope,
                );
                let result = PreParserFactory::NewObjectLiteralProperty(
                    Self::factory(this),
                    &raw const name_expression,
                    &raw const value,
                    (*prop_info).is_computed_name,
                );
                return result;
            }
            parse_property_kind::kAssign
            | parse_property_kind::kShorthandOrClassField
            | parse_property_kind::kShorthand => {
                // PropertyDefinition
                //    IdentifierReference
                //    CoverInitializedName
                //
                // CoverInitializedName
                //    IdentifierReference Initializer?
                if !Self::internal_ClassifyPropertyIdentifier_Value_ParsePropertyInfo_ptr_ccb9b(
                    this, name_token, prop_info,
                ) {
                    return PreParser::NullLiteralProperty();
                }
                let lhs = PreParser::ExpressionFromIdentifier(
                    Self::impl_(this),
                    &raw const name,
                    next_loc.beg_pos,
                    StrongAlias::<InferNameTag, bool>::base_new_T_68e01(true),
                );
                if !Self::IsAssignableIdentifier_PreParserExpression(this, lhs) {
                    ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordPatternError_Location_ref_MessageTemplate_8427c(Self::expression_scope(this), &raw const next_loc, message_template::kStrictEvalArguments);
                }
                let value: PreParserExpression;
                if Self::peek(this) == Token::kAssign {
                    Self::Consume(this, Token::kAssign);
                    {
                        let _scope = rt::scoped(ParserBase_PreParser_AcceptINScope::new(this, true));
                        let rhs = Self::internal_ParseAssignmentExpression_cf0e1(this);
                        value = PreParserFactory::NewAssignment(
                            Self::factory(this),
                            Token::kAssign,
                            &raw const lhs,
                            &raw const rhs,
                            kNoSourcePosition,
                        );
                    }
                    ExpressionScope::<ParserTypes_PreParser, PreParser>::RecordExpressionError(
                        Self::expression_scope(this),
                        &Scanner_Location::new_i32(next_loc.beg_pos, Self::end_position(this)),
                        message_template::kInvalidCoverInitializedName,
                    );
                } else {
                    value = lhs;
                }
                let result = PreParserFactory::NewObjectLiteralProperty_Kind(
                    Self::factory(this),
                    &raw const name_expression,
                    &raw const value,
                    ObjectLiteralProperty::COMPUTED,
                    false,
                );
                return result;
            }
            parse_property_kind::kMethod => {
                // MethodDefinition
                //    PropertyName '(' StrictFormalParameters ')' '{' FunctionBody '}'
                //    '*' PropertyName '(' StrictFormalParameters ')' '{' FunctionBody '}'

                ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordPatternError_Location_ref_MessageTemplate_8427c(Self::expression_scope(this), &Scanner_Location::new_i32(next_loc.beg_pos, Self::end_position(this)), message_template::kInvalidDestructuringTarget);
                let mut block_state = __Cr_unique_ptr_BlockState_bf09d::new_157();
                let _block_state = rt::guard(&raw mut block_state);
                if !(*this).object_literal_scope_.is_null() {
                    __Cr_unique_ptr_BlockState_bf09d::reset_BlockState_ptr(
                        &raw mut block_state,
                        rt::new_at(
                            rt::operator_new(size_of::<ParserBase_BlockState<PreParser>>())
                                as *mut ParserBase_BlockState<PreParser>,
                            ParserBase_BlockState::<PreParser>::new_Scope_ptr_ptr(
                                &raw mut (*this).scope_,
                                (*this).object_literal_scope_,
                            ),
                        ),
                    );
                }
                let kIsStatic = false;
                let kind = Self::MethodKindFor(this, kIsStatic, function_flags);
                let mut value = PreParser::ParseFunctionLiteral(
                    Self::impl_(this),
                    name,
                    *Scanner::location(Self::scanner(this)),
                    kSkipFunctionNameCheck,
                    kind,
                    next_loc.beg_pos,
                    function_syntax_kind::kAccessorOrMethod,
                    Self::language_mode(this),
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                );
                let result = PreParserFactory::NewObjectLiteralProperty_Kind(
                    Self::factory(this),
                    &raw const name_expression,
                    &raw const value,
                    ObjectLiteralProperty::COMPUTED,
                    (*prop_info).is_computed_name,
                );
                return result;
            }
            parse_property_kind::kAccessorGetter | parse_property_kind::kAccessorSetter => {
                let is_get = (*prop_info).kind == parse_property_kind::kAccessorGetter;
                ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordPatternError_Location_ref_MessageTemplate_8427c(Self::expression_scope(this), &Scanner_Location::new_i32(next_loc.beg_pos, Self::end_position(this)), message_template::kInvalidDestructuringTarget);
                if !(*prop_info).is_computed_name {
                    // Make sure the name expression is a string since we need a Name for
                    // Runtime_DefineAccessorPropertyUnchecked and since we can determine
                    // this statically we can skip the extra runtime check.
                    name_expression = PreParserFactory::NewStringLiteral(
                        Self::factory(this),
                        &raw const name,
                        (*PreParserExpression::op_arrow(&raw mut name_expression)).position(),
                    );
                }
                let mut block_state = __Cr_unique_ptr_BlockState_bf09d::new_157();
                let _block_state_2 = rt::guard(&raw mut block_state);
                if !(*this).object_literal_scope_.is_null() {
                    __Cr_unique_ptr_BlockState_bf09d::reset_BlockState_ptr(
                        &raw mut block_state,
                        rt::new_at(
                            rt::operator_new(size_of::<ParserBase_BlockState<PreParser>>())
                                as *mut ParserBase_BlockState<PreParser>,
                            ParserBase_BlockState::<PreParser>::new_Scope_ptr_ptr(
                                &raw mut (*this).scope_,
                                (*this).object_literal_scope_,
                            ),
                        ),
                    );
                }
                let kind: FunctionKind =
                    if is_get { function_kind::kGetterFunction } else { function_kind::kSetterFunction };
                let mut value = PreParser::ParseFunctionLiteral(
                    Self::impl_(this),
                    name,
                    *Scanner::location(Self::scanner(this)),
                    kSkipFunctionNameCheck,
                    kind,
                    next_loc.beg_pos,
                    function_syntax_kind::kAccessorOrMethod,
                    Self::language_mode(this),
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                );
                let result = PreParserFactory::NewObjectLiteralProperty_Kind(
                    Self::factory(this),
                    &raw const name_expression,
                    &raw const value,
                    if is_get { ObjectLiteralProperty::GETTER } else { ObjectLiteralProperty::SETTER },
                    (*prop_info).is_computed_name,
                );
                if is_get {
                    AstValueFactory::get_space_string(Self::ast_value_factory(this));
                } else {
                    AstValueFactory::set_space_string(Self::ast_value_factory(this));
                }
                return result;
            }
            parse_property_kind::kAutoAccessorClassField
            | parse_property_kind::kClassField
            | parse_property_kind::kNotSet => {
                Self::internal_ReportUnexpectedToken_Value_f2977(this, Self::Next(this));
                return PreParser::NullLiteralProperty();
            }
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn internal_ParseObjectLiteral_06014(this: *mut Self) -> PreParserExpression {
        // ObjectLiteral ::
        // '{' (PropertyDefinition (',' PropertyDefinition)* ','? )? '}'

        let pos = Self::peek_position(this);
        let mut properties = PreParserExpressionList::new(Self::pointer_buffer(this));
        let mut number_of_boilerplate_properties: i32 = 0;
        let mut has_computed_names = false;
        let mut has_rest_property = false;
        let mut has_seen_proto = false;
        Self::Consume(this, Token::kLeftBrace);
        let mut accumulation_scope =
            AccumulationScope::<ParserTypes_PreParser, PreParser>::new(Self::expression_scope(this));
        let _accumulation_scope = rt::guard(&raw mut accumulation_scope);
        // If methods appear inside the object literal, we'll enter this scope.
        let mut block_scope = Self::NewBlockScopeForObjectLiteral(this);
        Scope::set_start_position(block_scope, pos);
        let _object_literal_scope_state = rt::scoped(ParserBase_BlockState::<PreParser>::new_Scope_ptr_ptr(
            &raw mut (*this).object_literal_scope_,
            block_scope,
        ));
        while !Self::Check(this, Token::kRightBrace) {
            let mut prop_info =
                ParserBase_PreParser_ParsePropertyInfo::new_ParserBase_PreParser_ptr(this, &raw mut accumulation_scope);
            let _prop_info = rt::guard(&raw mut prop_info);
            prop_info.position = parser_base_property_position::kObjectLiteral;
            let property = Self::internal_ParseObjectPropertyDefinition_ParsePropertyInfo_ptr_bool_ptr_140d0(
                this,
                &raw mut prop_info,
                &raw mut has_seen_proto,
            );
            if PreParser::IsNull_PreParserExpression(property) {
                return PreParser::FailureExpression();
            }
            if prop_info.is_computed_name {
                has_computed_names = true;
            }
            if prop_info.is_rest {
                has_rest_property = true;
            }
            if PreParser::IsBoilerplateProperty(&raw const property) && !has_computed_names {
                // Count CONSTANT or COMPUTED properties to maintain the enumeration
                // order.
                number_of_boilerplate_properties = number_of_boilerplate_properties.wrapping_add(1);
            }
            PreParserExpressionList::Add(&raw mut properties, &raw const property);
            if Self::peek(this) != Token::kRightBrace {
                Self::internal_Expect_Value_27928(this, Token::kComma);
            }
        }
        let mut home_object: *mut Variable = std::ptr::null_mut::<Variable>();
        if Scope::needs_home_object(block_scope) {
            home_object = Scope::DeclareHomeObjectVariable(block_scope, Self::ast_value_factory(this));
            Scope::set_end_position(block_scope, Self::end_position(this));
        } else {
            block_scope = Scope::FinalizeBlockScope(block_scope);
        }
        // In pattern rewriter, we rewrite rest property to call out to a
        // runtime function passing all the other properties as arguments to
        // this runtime function. Here, we make sure that the number of
        // properties is less than number of arguments allowed for a runtime
        // call.
        if has_rest_property && properties.length() > Code::kMaxArguments {
            ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordPatternError_Location_ref_MessageTemplate_8427c(Self::expression_scope(this), &Scanner_Location::new_i32(pos, Self::position(this)), message_template::kTooManyArguments);
        }
        PreParser::InitializeObjectLiteral(
            Self::impl_(this),
            PreParserFactory::NewObjectLiteral(
                Self::factory(this),
                &raw const properties,
                number_of_boilerplate_properties,
                pos,
                has_rest_property,
                home_object,
            ),
        )
    }

    pub unsafe fn ParseArguments(
        this: *mut Self,
        args: *mut PreParserExpressionList,
        has_spread: *mut bool,
        maybe_arrow: ParsingArrowHeadFlag,
    ) {
        // Arguments ::
        //   '(' (AssignmentExpression)*[','] ')'

        *has_spread = false;
        Self::Consume(this, Token::kLeftParen);
        let mut accumulation_scope =
            AccumulationScope::<ParserTypes_PreParser, PreParser>::new(Self::expression_scope(this));
        let _accumulation_scope = rt::guard(&raw mut accumulation_scope);
        let mut variable_index: i32 = 0;
        while Self::peek(this) != Token::kRightParen {
            let start_pos = Self::peek_position(this);
            let is_spread = Self::Check(this, Token::kEllipsis);
            let expr_pos = Self::peek_position(this);
            let _scope = rt::scoped(ParserBase_PreParser_AcceptINScope::new(this, true));
            let mut argument = Self::internal_ParseAssignmentExpressionCoverGrammar_52a68(this);
            if maybe_arrow == kMaybeArrowHead {
                Self::ClassifyArrowParameter_AccumulationScope_ParserTypes_PreParser_ptr(
                    this,
                    &raw mut accumulation_scope,
                    expr_pos,
                    argument,
                );
                if is_spread {
                    ExpressionScope::<ParserTypes_PreParser, PreParser>::RecordNonSimpleParameter(
                        Self::expression_scope(this),
                    );
                    if (*PreParserExpression::op_arrow(&raw mut argument)).IsAssignment() {
                        ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordDeclarationError_Location_ref_MessageTemplate_b65f4(Self::expression_scope(this), Scanner::location(Self::scanner(this)), message_template::kRestDefaultInitializer);
                    }
                    if Self::peek(this) == Token::kComma {
                        ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordDeclarationError_Location_ref_MessageTemplate_b65f4(Self::expression_scope(this), Scanner::peek_location(Self::scanner(this)), message_template::kParamAfterRest);
                    }
                }
                variable_index = ExpressionScope::<ParserTypes_PreParser, PreParser>::SetInitializers(
                    Self::expression_scope(this),
                    variable_index,
                    Self::peek_position(this),
                );
            } else {
                AccumulationScope::<ParserTypes_PreParser, PreParser>::internal_ValidateExpression_b4c90(
                    &raw mut accumulation_scope,
                );
            }
            if is_spread {
                *has_spread = true;
                argument = PreParserFactory::NewSpread(Self::factory(this), &raw const argument, start_pos, expr_pos);
            }
            PreParserExpressionList::Add(args, &raw const argument);
            if !Self::Check(this, Token::kComma) {
                break;
            }
        }
        // receiver
        if (*args).length().wrapping_add(1) > Code::kMaxArguments {
            Self::internal_ReportMessage_MessageTemplate_1241_b27fa(this, message_template::kTooManyArguments);
            return;
        }
        let location = *Scanner::location((*this).scanner_);
        if !Self::Check(this, Token::kRightParen) {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                Self::impl_(this) as *mut Self,
                location,
                message_template::kUnterminatedArgList,
            );
        }
    }

    pub unsafe fn internal_ParseConditionalChainAssignmentExpressionCoverGrammar_bool_ptr_5f591(
        this: *mut Self,
        else_found: *mut bool,
    ) -> PreParserExpression {
        // AssignmentExpression ::
        //   ArrowFunction
        //   YieldExpression
        //   LeftHandSideExpression AssignmentOperator AssignmentExpression
        let lhs_beg_pos = Self::peek_position(this);
        if Self::peek(this) == Token::kYield && Self::is_generator(this) {
            *else_found = true;
            return Self::internal_ParseYieldExpression_5b24e(this);
        }
        let lhs_variable_index =
            ExpressionScope::<ParserTypes_PreParser, PreParser>::variable_list_length(Self::expression_scope(this));
        let expression = Self::internal_ParseLogicalExpression_1856d(this);
        let op = Self::peek(this);
        if !Token::IsArrowOrAssignmentOp(op) {
            *else_found = op != Token::kConditional;
            return expression;
        }
        *else_found = true;
        Self::ParseAssignmentExpressionCoverGrammarContinuation_PreParserExpression(
            this,
            lhs_beg_pos,
            lhs_variable_index,
            expression,
        )
    }

    pub unsafe fn internal_ParseAssignmentExpressionCoverGrammar_52a68(this: *mut Self) -> PreParserExpression {
        // AssignmentExpression ::
        //   ConditionalExpression
        //   ArrowFunction
        //   YieldExpression
        //   LeftHandSideExpression AssignmentOperator AssignmentExpression
        let lhs_beg_pos = Self::peek_position(this);
        if Self::peek(this) == Token::kYield && Self::is_generator(this) {
            return Self::internal_ParseYieldExpression_5b24e(this);
        }
        let lhs_variable_index =
            ExpressionScope::<ParserTypes_PreParser, PreParser>::variable_list_length(Self::expression_scope(this));
        let expression = Self::internal_ParseConditionalExpression_42f2b(this);
        let op = Self::peek(this);
        if !Token::IsArrowOrAssignmentOp(op) {
            return expression;
        }
        Self::ParseAssignmentExpressionCoverGrammarContinuation_PreParserExpression(
            this,
            lhs_beg_pos,
            lhs_variable_index,
            expression,
        )
    }

    pub unsafe fn ParseAssignmentExpressionCoverGrammarContinuation_PreParserExpression(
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
        if op == Token::kArrow {
            if !PreParser::IsIdentifier(expression)
                && !(*PreParserExpression::op_arrow(&raw mut expression)).is_parenthesized()
            {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                    Self::impl_(this) as *mut Self,
                    Scanner_Location::new_i32(
                        if (*PreParserExpression::op_arrow(&raw mut expression)).position() == kNoSourcePosition {
                            lhs_beg_pos
                        } else {
                            (*PreParserExpression::op_arrow(&raw mut expression)).position()
                        },
                        Self::position(this),
                    ),
                    message_template::kMalformedArrowFunParamList,
                );
                return PreParser::FailureExpression();
            }
            let scope = (*this).next_arrow_function_info_.scope;
            let function_literal_id = (*this).next_arrow_function_info_.function_literal_id;
            Scope::set_start_position(scope as *mut Scope, lhs_beg_pos);
            let mut parameters = PreParserFormalParameters::new(scope);
            PreParserFormalParameters::set_strict_parameter_error(
                &raw mut parameters,
                (*this).next_arrow_function_info_.strict_parameter_error_location,
                (*this).next_arrow_function_info_.strict_parameter_error_message,
            );
            parameters.is_simple = DeclarationScope::has_simple_parameters(scope);
            let could_be_immediately_invoked = (*this).next_arrow_function_info_.could_be_immediately_invoked;
            ParserBase_NextArrowFunctionInfo::<PreParser>::Reset(&raw mut (*this).next_arrow_function_info_);
            // function_literal_id was reserved for the arrow function, but not actaully
            // allocated. This comparison allocates a function literal id for the arrow
            // function, and checks whether it's still the function id we wanted. If
            // not, we'll reindex the arrow function formal parameters to shift them all
            // 1 down to make space for the arrow function.
            if function_literal_id != Self::GetNextInfoId(this) {
                let mut dummy_scope = AllowReindexScope::new(std::ptr::null_mut::<i32>());
                let _dummy_scope = rt::guard(&raw mut dummy_scope);
            }
            expression = Self::ParseArrowFunctionLiteral_PreParserFormalParameters_ref(
                this,
                &raw const parameters,
                function_literal_id,
                could_be_immediately_invoked,
            );
            return expression;
        }
        if Self::IsAssignableIdentifier_PreParserExpression(Self::impl_(this) as *mut Self, expression) {
            if (*PreParserExpression::op_arrow(&raw mut expression)).is_parenthesized() {
                ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordDeclarationError_Location_ref_MessageTemplate_b65f4(Self::expression_scope(this), &Scanner_Location::new_i32(lhs_beg_pos, Self::end_position(this)), message_template::kInvalidDestructuringTarget);
            }
            ExpressionScope::<ParserTypes_PreParser, PreParser>::MarkIdentifierAsAssigned(Self::expression_scope(this));
        } else if (*PreParserExpression::op_arrow(&raw mut expression)).IsProperty() {
            ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordDeclarationError_Location_ref_MessageTemplate_b65f4(Self::expression_scope(this), &Scanner_Location::new_i32(lhs_beg_pos, Self::end_position(this)), message_template::kInvalidPropertyBindingPattern);
            ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_ValidateAsExpression_f1cf0(
                Self::expression_scope(this),
            );
            ExpressionScope::<ParserTypes_PreParser, PreParser>::DiscardVariablesSince::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(Self::expression_scope(this), lhs_variable_index);
        } else if (*PreParserExpression::op_arrow(&raw mut expression)).IsPattern() && op == Token::kAssign {
            // Destructuring assignmment.
            if (*PreParserExpression::op_arrow(&raw mut expression)).is_parenthesized() {
                let loc = Scanner_Location::new_i32(lhs_beg_pos, Self::end_position(this));
                if ExpressionScope::<ParserTypes_PreParser, PreParser>::IsCertainlyDeclaration(Self::expression_scope(
                    this,
                )) {
                    Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                        Self::impl_(this) as *mut Self,
                        loc,
                        message_template::kInvalidDestructuringTarget,
                    );
                } else {
                    // Syntax Error if LHS is neither object literal nor an array literal
                    // (Parenthesized literals are
                    // CoverParenthesizedExpressionAndArrowParameterList).
                    // https://tc39.es/ecma262/#sec-assignment-operators-static-semantics-early-errors
                    Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                        Self::impl_(this) as *mut Self,
                        loc,
                        message_template::kInvalidLhsInAssignment,
                    );
                }
            }
            ExpressionScope::<ParserTypes_PreParser, PreParser>::ValidateAsPattern_PreParserExpression(
                Self::expression_scope(this),
                expression,
                lhs_beg_pos,
                Self::end_position(this),
                lhs_variable_index,
            );
        } else {
            ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_ValidateAsExpression_f1cf0(
                Self::expression_scope(this),
            );
            // For web compatibility reasons, throw early errors only for logical
            // assignment, not for regular assignment.
            let early_error = Token::IsLogicalAssignmentOp(op);
            expression = Self::RewriteInvalidReferenceExpression_PreParserExpression(
                this,
                expression,
                lhs_beg_pos,
                Self::end_position(this),
                message_template::kInvalidLhsInAssignment,
                early_error,
            );
        }
        Self::Consume(this, op);
        let op_position = Self::position(this);
        let mut right = Self::internal_ParseAssignmentExpression_cf0e1(this);
        // Anonymous function name inference applies to =, ||=, &&=, and ??=.
        if op == Token::kAssign || Token::IsLogicalAssignmentOp(op) {
            // Check if the right hand side is a call to avoid inferring a
            // name if we're dealing with "a = function(){...}();"-like
            // expression.
            if (*PreParserExpression::op_arrow(&raw mut right)).IsCall()
                || (*PreParserExpression::op_arrow(&raw mut right)).IsCallNew()
            {}
        }
        if op == Token::kAssign {
            // We try to estimate the set of properties set by constructors. We define a
            // new property whenever there is an assignment to a property of 'this'. We
            // should probably only add properties if we haven't seen them before.
            // Otherwise we'll probably overestimate the number of properties.
            if PreParser::IsThisProperty(expression) {
                ParserBase_FunctionState::<PreParser, PreParserStatement>::AddProperty((*this).function_state_);
            }
        } else {
            if Token::IsLogicalAssignmentOp(op) {
                PreParser::CountUsage(Self::impl_(this), Isolate::kLogicalAssignment);
            }
            // Only initializers (i.e. no compound assignments) are allowed in patterns.
            ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordPatternError_Location_ref_MessageTemplate_8427c(Self::expression_scope(this), &Scanner_Location::new_i32(lhs_beg_pos, Self::end_position(this)), message_template::kInvalidDestructuringTarget);
        }
        PreParserFactory::NewAssignment(Self::factory(this), op, &raw const expression, &raw const right, op_position)
    }

    pub unsafe fn internal_ParseYieldExpression_5b24e(this: *mut Self) -> PreParserExpression {
        // YieldExpression ::
        //   'yield' ([no line terminator] '*'? AssignmentExpression)?
        let pos = Self::peek_position(this);
        ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordParameterInitializerError_Location_ref_MessageTemplate_4f86b(Self::expression_scope(this), Scanner::peek_location(Self::scanner(this)), message_template::kYieldInParameter);
        Self::Consume(this, Token::kYield);
        if Scanner::literal_contains_escapes(Self::scanner(this)) {
            Self::internal_ReportUnexpectedToken_Value_f2977(Self::impl_(this) as *mut Self, Token::kEscapedKeyword);
        }
        Self::CheckStackOverflow(this);
        // The following initialization is necessary.
        let mut expression = PreParser::NullExpression();
        let mut delegating = false; // yield*
        if !Scanner::HasLineTerminatorBeforeNext(Self::scanner(this)) {
            if Self::Check(this, Token::kMul) {
                delegating = true;
            }
            let on_1 = Self::peek(this);
            'switch: {
                if matches!(
                    on_1,
                    Token::kEos
                        | Token::kSemicolon
                        | Token::kRightBrace
                        | Token::kRightBracket
                        | Token::kRightParen
                        | Token::kColon
                        | Token::kComma
                        | Token::kIn
                ) {
                    // The above set of tokens is the complete set of tokens that can appear
                    // after an AssignmentExpression, and none of them can start an
                    // AssignmentExpression.  This allows us to avoid looking for an RHS for
                    // a regular yield, given only one look-ahead token.
                    if !delegating {
                        break 'switch;
                    }
                }
                expression = Self::internal_ParseAssignmentExpression_cf0e1(this);
            }
        }
        if delegating {
            let yieldstar = PreParserFactory::NewYieldStar(Self::factory(this), &raw const expression, pos);
            ParserBase_FunctionState::<PreParser, PreParserStatement>::AddSuspend((*this).function_state_);
            if IsAsyncGeneratorFunction(ParserBase_FunctionState::<PreParser, PreParserStatement>::kind(
                (*this).function_state_,
            )) {
                // return, iterator_close and delegated_iterator_output suspend ids.
                ParserBase_FunctionState::<PreParser, PreParserStatement>::AddSuspend((*this).function_state_);
                ParserBase_FunctionState::<PreParser, PreParserStatement>::AddSuspend((*this).function_state_);
                ParserBase_FunctionState::<PreParser, PreParserStatement>::AddSuspend((*this).function_state_);
            }
            return yieldstar;
        }
        // Hackily disambiguate o from o.next and o [Symbol.iterator]().
        // TODO(verwaest): Come up with a better solution.
        let yield_ =
            PreParserFactory::NewYield(Self::factory(this), &raw const expression, pos, Suspend::kOnExceptionThrow);
        ParserBase_FunctionState::<PreParser, PreParserStatement>::AddSuspend((*this).function_state_);
        yield_
    }

    #[inline(always)]
    pub unsafe fn internal_ParseConditionalExpression_42f2b(this: *mut Self) -> PreParserExpression {
        // ConditionalExpression ::
        //   LogicalExpression
        //   LogicalExpression '?' AssignmentExpression ':' AssignmentExpression
        //
        let pos = Self::peek_position(this);
        let expression = Self::internal_ParseLogicalExpression_1856d(this);
        if Self::peek(this) == Token::kConditional {
            Self::ParseConditionalChainExpression_PreParserExpression(this, expression, pos)
        } else {
            expression
        }
    }

    pub unsafe fn internal_ParseLogicalExpression_1856d(this: *mut Self) -> PreParserExpression {
        // LogicalExpression ::
        //   LogicalORExpression
        //   CoalesceExpression

        // Both LogicalORExpression and CoalesceExpression start with BitwiseOR.
        // Parse for binary expressions >= 6 (BitwiseOR);
        let mut expression = Self::internal_ParseBinaryExpression_i32_1adcd(this, 6);
        if Self::peek(this) == Token::kAnd || Self::peek(this) == Token::kOr {
            // LogicalORExpression, pickup parsing where we left off.
            let prec1 = Token::Precedence(Self::peek(this), (*this).accept_IN_);
            expression = Self::ParseBinaryContinuation_PreParserExpression(this, expression, 4, prec1);
        } else if Self::peek(this) == Token::kNullish {
            expression = Self::ParseCoalesceExpression_PreParserExpression(this, expression);
        }
        expression
    }

    pub unsafe fn ParseCoalesceExpression_PreParserExpression(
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
        while Self::peek(this) == Token::kNullish {
            let right_range = rt::room!(PreParserSourceRange);
            Self::Consume(this, Token::kNullish);
            let pos = Self::peek_position(this);
            // Parse BitwiseOR or higher.
            let y = Self::internal_ParseBinaryExpression_i32_1adcd(this, 6);
            if first_nullish {
                PreParser::CountUsage(Self::impl_(this), Isolate::kNullishCoalescing);
                expression = PreParserFactory::NewBinaryOperation(
                    Self::factory(this),
                    Token::kNullish,
                    &raw const expression,
                    &raw const y,
                    pos,
                );
                first_nullish = false;
            } else {
                PreParser::CollapseNaryExpression(
                    Self::impl_(this),
                    &raw mut expression,
                    y,
                    Token::kNullish,
                    pos,
                    right_range,
                );
            }
        }
        expression
    }

    pub unsafe fn ParseConditionalChainExpression_PreParserExpression(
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

        let mut expr = PreParser::NullExpression();
        let mut else_expression = PreParser::NullExpression();
        let mut else_found = false;
        let mut else_ranges_beg_pos = ZoneVector::<i32>::new(Self::zone(Self::impl_(this) as *const Self));
        loop {
            {
                let then_range = rt::room!(PreParserSourceRange);
                let then_expression: PreParserExpression = {
                    Self::Consume(this, Token::kConditional);
                    // In parsing the first assignment expression in conditional
                    // expressions we always accept the 'in' keyword; see ECMA-262,
                    // section 11.12, page 58.
                    let _scope = rt::scoped(ParserBase_PreParser_AcceptINScope::new(this, true));
                    Self::internal_ParseAssignmentExpression_cf0e1(this)
                };
                ZoneVector::<i32>::emplace_back_i32_ref(
                    &raw mut else_ranges_beg_pos,
                    &raw const (*Scanner::peek_location(Self::scanner(this))).beg_pos,
                );
                let condition_or_else_pos = Self::peek_position(this);
                let condition_or_else_range: PreParserSourceRange = rt::zeroed!(PreParserSourceRange);
                Self::internal_Expect_Value_27928(this, Token::kColon);
                let condition_or_else_expression =
                    Self::internal_ParseConditionalChainAssignmentExpression_bool_ptr_8ff34(this, &raw mut else_found);
                if else_found {
                    else_expression = condition_or_else_expression;
                    if PreParser::IsNull_PreParserExpression(expr) {
                        // When we have a single conditional expression, we don't create a
                        // conditional chain expression. Instead, we just return a conditional
                        // expression.
                        expr = PreParserFactory::NewConditional(
                            Self::factory(this),
                            &raw const condition,
                            &raw const then_expression,
                            &raw const else_expression,
                            condition_pos,
                        );
                        return expr;
                    }
                }
                if PreParser::IsNull_PreParserExpression(expr) {
                    // For the first conditional expression, we create a conditional chain.
                    expr = PreParserFactory::NewConditionalChain(Self::factory(this), 1, condition_pos);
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
            ZoneVector::<i32>::begin(&raw mut else_ranges_beg_pos),
            ZoneVector::<i32>::end(&raw mut else_ranges_beg_pos),
        ) {}
        expr
    }

    pub unsafe fn ParseBinaryContinuation_PreParserExpression(
        this: *mut Self,
        mut x: PreParserExpression,
        prec: i32,
        mut prec1: i32,
    ) -> PreParserExpression {
        loop {
            // prec1 >= 4
            while Token::Precedence(Self::peek(this), (*this).accept_IN_) == prec1 {
                let right_range = rt::room!(PreParserSourceRange);
                let pos = Self::peek_position(this);
                let op = Self::Next(this);
                let is_right_associative = op == Token::kExp;
                let next_prec: i32 = if is_right_associative { prec1 } else { prec1.wrapping_add(1) };
                let y = Self::internal_ParseBinaryExpression_i32_1adcd(this, next_prec);
                // For now we distinguish between comparisons and other binary
                // operations.  (We could combine the two and get rid of this
                // code and AST node eventually.)
                if Token::IsCompareOp(op) {
                    // We have a comparison.
                    let mut cmp = op;
                    match op {
                        Token::kNotEq => {
                            cmp = Token::kEq;
                        }
                        Token::kNotEqStrict => {
                            cmp = Token::kEqStrict;
                        }
                        _ => {}
                    }
                    x = PreParserFactory::NewCompareOperation(
                        Self::factory(this),
                        cmp,
                        &raw const x,
                        &raw const y,
                        pos,
                    );
                    if cmp != op {
                        // The comparison was negated - add a kNot.
                        x = PreParserFactory::NewUnaryOperation(Self::factory(this), Token::kNot, &raw const x, pos);
                    }
                } else if !PreParser::ShortcutLiteralBinaryExpression(
                    Self::impl_(this),
                    &raw mut x,
                    &raw const y,
                    op,
                    pos,
                ) && !PreParser::CollapseNaryExpression(
                    Self::impl_(this),
                    &raw mut x,
                    y,
                    op,
                    pos,
                    right_range,
                ) {
                    // We have a "normal" binary operation.
                    x = PreParserFactory::NewBinaryOperation(Self::factory(this), op, &raw const x, &raw const y, pos);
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
    pub unsafe fn internal_ParseBinaryExpression_i32_1adcd(this: *mut Self, prec: i32) -> PreParserExpression {
        // "#foo in ShiftExpression" needs to be parsed separately, since private
        // identifiers are not valid PrimaryExpressions.
        if Self::peek(this) == Token::kPrivateName {
            let x = Self::internal_ParsePropertyOrPrivatePropertyName_bool_6f984(this, false);
            let prec1 = Token::Precedence(Self::peek(this), (*this).accept_IN_);
            if Self::peek(this) != Token::kIn || prec1 < prec {
                Self::internal_ReportUnexpectedToken_Value_f2977(this, Token::kPrivateName);
                return PreParser::FailureExpression();
            }
            return Self::ParseBinaryContinuation_PreParserExpression(this, x, prec, prec1);
        }
        let x = Self::internal_ParseUnaryExpression_dc293(this);
        let prec1 = Token::Precedence(Self::peek(this), (*this).accept_IN_);
        if prec1 >= prec {
            return Self::ParseBinaryContinuation_PreParserExpression(this, x, prec, prec1);
        }
        x
    }

    pub unsafe fn internal_ParseUnaryOrPrefixExpression_07b83(this: *mut Self) -> PreParserExpression {
        let op = Self::Next(this);
        let pos = Self::position(this);
        // Assume "! function ..." indicates the function is likely to be called.
        if op == Token::kNot && Self::peek(this) == Token::kFunction {
            ParserBase_FunctionState::<PreParser, PreParserStatement>::set_next_function_is_likely_called(
                (*this).function_state_,
            );
        }
        Self::CheckStackOverflow(this);
        let expression_position = Self::peek_position(this);
        let mut expression = Self::internal_ParseUnaryExpression_dc293(this);
        if Token::IsUnaryOp(op) {
            if op == Token::kDelete {
                if PreParser::IsIdentifier(expression) && is_strict(Self::language_mode(this)) {
                    // "delete identifier" is a syntax error in strict mode.
                    Self::internal_ReportMessage_MessageTemplate_1241_b27fa(this, message_template::kStrictDelete);
                    return PreParser::FailureExpression();
                }
                if PreParser::IsPrivateReference(Self::impl_(this), expression) {
                    Self::internal_ReportMessage_MessageTemplate_1241_b27fa(
                        this,
                        message_template::kDeletePrivateField,
                    );
                    return PreParser::FailureExpression();
                }
            }
            if Self::peek(this) == Token::kExp {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                    Self::impl_(this) as *mut Self,
                    Scanner_Location::new_i32(pos, Self::peek_end_position(this)),
                    message_template::kUnexpectedTokenUnaryExponentiation,
                );
                return PreParser::FailureExpression();
            }
            // Allow the parser's implementation to rewrite the expression.
            return PreParser::BuildUnaryExpression(Self::impl_(this), &raw const expression, op, pos);
        }
        if Self::IsValidReferenceExpression_PreParserExpression(this, expression) {
            if PreParser::IsIdentifier(expression) {
                ExpressionScope::<ParserTypes_PreParser, PreParser>::MarkIdentifierAsAssigned(Self::expression_scope(
                    this,
                ));
            }
        } else {
            ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_ValidateAsExpression_f1cf0(
                Self::expression_scope(this),
            );
            let early_error = false;
            expression = Self::RewriteInvalidReferenceExpression_PreParserExpression(
                this,
                expression,
                expression_position,
                Self::end_position(this),
                message_template::kInvalidLhsInPrefixOp,
                early_error,
            );
        }
        // prefix
        PreParserFactory::NewCountOperation(Self::factory(this), op, true, &raw const expression, Self::position(this))
    }

    pub unsafe fn internal_ParseAwaitExpression_713be(this: *mut Self) -> PreParserExpression {
        if IsModule(ParserBase_FunctionState::<PreParser, PreParserStatement>::kind((*this).function_state_)) {
            PreParser::CountUsage(Self::impl_(this), Isolate::kTopLevelAwait);
        }
        ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordParameterInitializerError_Location_ref_MessageTemplate_4f86b(Self::expression_scope(this), Scanner::peek_location(Self::scanner(this)), message_template::kAwaitExpressionFormalParameter);
        let await_pos = Self::peek_position(this);
        Self::Consume(this, Token::kAwait);
        if Scanner::literal_contains_escapes(Self::scanner(this)) {
            Self::internal_ReportUnexpectedToken_Value_f2977(Self::impl_(this) as *mut Self, Token::kEscapedKeyword);
        }
        Self::CheckStackOverflow(this);
        let value = Self::internal_ParseUnaryExpression_dc293(this);
        // 'await' is a unary operator according to the spec, even though it's treated
        // specially in the parser.
        if Self::peek(this) == Token::kExp {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                Self::impl_(this) as *mut Self,
                Scanner_Location::new_i32(await_pos, Self::peek_end_position(this)),
                message_template::kUnexpectedTokenUnaryExponentiation,
            );
            return PreParser::FailureExpression();
        }
        let expr = PreParserFactory::NewAwait(Self::factory(this), &raw const value, await_pos);
        ParserBase_FunctionState::<PreParser, PreParserStatement>::AddSuspend((*this).function_state_);
        expr
    }

    #[inline(always)]
    pub unsafe fn internal_ParseUnaryExpression_dc293(this: *mut Self) -> PreParserExpression {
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
        if Token::IsUnaryOrCountOp(op) {
            return Self::internal_ParseUnaryOrPrefixExpression_07b83(this);
        }
        if Self::is_await_allowed(this) && op == Token::kAwait {
            return Self::internal_ParseAwaitExpression_713be(this);
        }
        Self::internal_ParsePostfixExpression_ddd32(this)
    }

    #[inline(always)]
    pub unsafe fn internal_ParsePostfixExpression_ddd32(this: *mut Self) -> PreParserExpression {
        // PostfixExpression ::
        //   LeftHandSideExpression ('++' | '--')?

        let lhs_beg_pos = Self::peek_position(this);
        let expression = Self::internal_ParseLeftHandSideExpression_c9acc(this);
        if !Token::IsCountOp(Self::peek(this)) || Scanner::HasLineTerminatorBeforeNext(Self::scanner(this)) {
            return expression;
        }
        Self::ParsePostfixContinuation_PreParserExpression(this, expression, lhs_beg_pos)
    }

    #[inline(never)]
    pub unsafe fn ParsePostfixContinuation_PreParserExpression(
        this: *mut Self,
        mut expression: PreParserExpression,
        lhs_beg_pos: i32,
    ) -> PreParserExpression {
        if !Self::IsValidReferenceExpression_PreParserExpression(this, expression) {
            ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_ValidateAsExpression_f1cf0(
                Self::expression_scope(this),
            );
            let early_error = false;
            expression = Self::RewriteInvalidReferenceExpression_PreParserExpression(
                this,
                expression,
                lhs_beg_pos,
                Self::end_position(this),
                message_template::kInvalidLhsInPostfixOp,
                early_error,
            );
        }
        if PreParser::IsIdentifier(expression) {
            ExpressionScope::<ParserTypes_PreParser, PreParser>::MarkIdentifierAsAssigned(Self::expression_scope(this));
        }
        let next = Self::Next(this);
        // postfix
        PreParserFactory::NewCountOperation(
            Self::factory(this),
            next,
            false,
            &raw const expression,
            Self::position(this),
        )
    }

    #[inline(always)]
    pub unsafe fn internal_ParseLeftHandSideExpression_c9acc(this: *mut Self) -> PreParserExpression {
        // LeftHandSideExpression ::
        //   (NewExpression | MemberExpression) ...

        let result = Self::internal_ParseMemberExpression_771f3(this);
        if !Token::IsPropertyOrCall(Self::peek(this)) {
            return result;
        }
        Self::ParseLeftHandSideContinuation_PreParserExpression(this, result)
    }

    pub unsafe fn ParseLeftHandSideContinuation_PreParserExpression(
        this: *mut Self,
        mut result: PreParserExpression,
    ) -> PreParserExpression {
        if Self::peek(this) == Token::kLeftParen
            && PreParser::IsIdentifier(result)
            && Scanner::current_token(Self::scanner(this)) == Token::kAsync
            && !Scanner::HasLineTerminatorBeforeNext(Self::scanner(this))
        {
            let mut pos = Self::position(this);
            let mut args = PreParserExpressionList::new(Self::pointer_buffer(this));
            let mut has_spread = false;
            {
                rt::local!(maybe_arrow, ArrowHeadParsingScope<ParserTypes_PreParser, PreParser>);
                ArrowHeadParsingScope::<ParserTypes_PreParser, PreParser>::ctor_PreParser_ptr(
                    maybe_arrow,
                    Self::impl_(this),
                    function_kind::kAsyncArrowFunction,
                    Self::PeekNextInfoId(this),
                );
                let _maybe_arrow = rt::guard(maybe_arrow);
                let mut scope_snapshot = Scope_Snapshot::new(Self::scope(this));
                let _scope_snapshot = rt::guard(&raw mut scope_snapshot);
                Self::ParseArguments(this, &raw mut args, &raw mut has_spread, kMaybeArrowHead);
                if Self::peek(this) == Token::kArrow {
                    (*this).next_arrow_function_info_.scope = ArrowHeadParsingScope::<ParserTypes_PreParser, PreParser>::internal_ValidateAndCreateScope_7f2f7(maybe_arrow);
                    (*this).next_arrow_function_info_.function_literal_id =
                        ArrowHeadParsingScope::<ParserTypes_PreParser, PreParser>::function_literal_id(maybe_arrow);
                    Scope_Snapshot::Reparent(&raw mut scope_snapshot, (*this).next_arrow_function_info_.scope);
                } else {
                    result = PreParserFactory::NewCall(
                        Self::factory(this),
                        result,
                        &raw const args,
                        pos,
                        has_spread,
                        0,
                        false,
                    );
                    ArrowHeadParsingScope::<ParserTypes_PreParser, PreParser>::internal_ValidateExpression_3beac(
                        maybe_arrow,
                    );
                }
            }
            if Self::peek(this) == Token::kArrow {
                ExpressionScope::<ParserTypes_PreParser, PreParser>::RemoveAsyncKeyword::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    PreParserFormalParameters,
                    PreParserStatement,
                >(Self::expression_scope(this));
                // async () => ...
                if args.length() == 0 {
                    return PreParserFactory::NewEmptyParentheses(Self::factory(this), pos);
                }
                // async ( Arguments ) => ...
                result = PreParser::ExpressionListToExpression(Self::impl_(this), &raw const args);
                PreParserExpression::mark_parenthesized(PreParserExpression::op_arrow(&raw mut result));
                return result;
            }
            if !Token::IsPropertyOrCall(Self::peek(this)) {
                return result;
            }
        }
        let mut optional_chaining = false;
        let mut is_optional = false;
        let mut optional_link_begin: i32 = 0;
        loop {
            'next: {
                match Self::peek(this) {
                    Token::kQuestionPeriod => {
                        if is_optional {
                            Self::internal_ReportUnexpectedToken_Value_f2977(this, Self::peek(this));
                            return PreParser::FailureExpression();
                        }
                        // Include the ?. in the source range position.
                        optional_link_begin = (*Scanner::peek_location(Self::scanner(this))).beg_pos;
                        Self::Consume(this, Token::kQuestionPeriod);
                        is_optional = true;
                        optional_chaining = true;
                        if Token::IsPropertyOrCall(Self::peek(this)) {
                            break 'next;
                        }
                        let mut pos = Self::position(this);
                        let key = Self::internal_ParsePropertyOrPrivatePropertyName_bool_6f984(this, true);
                        result = PreParserFactory::NewProperty(
                            Self::factory(this),
                            &raw const result,
                            key,
                            pos,
                            is_optional,
                        );
                    }
                    // Property
                    Token::kLeftBracket => {
                        Self::Consume(this, Token::kLeftBracket);
                        let mut pos = Self::position(this);
                        let index = Self::internal_ParseExpression_95c4e(this);
                        result = PreParserFactory::NewProperty(
                            Self::factory(this),
                            &raw const result,
                            index,
                            pos,
                            is_optional,
                        );
                        Self::internal_Expect_Value_27928(this, Token::kRightBracket);
                    }
                    // Property
                    Token::kPeriod => {
                        if is_optional {
                            Self::internal_ReportUnexpectedToken_Value_f2977(this, Self::Next(this));
                            return PreParser::FailureExpression();
                        }
                        Self::Consume(this, Token::kPeriod);
                        let mut pos = Self::position(this);
                        let key = Self::internal_ParsePropertyOrPrivatePropertyName_bool_6f984(this, true);
                        result = PreParserFactory::NewProperty(
                            Self::factory(this),
                            &raw const result,
                            key,
                            pos,
                            is_optional,
                        );
                    }
                    // Call
                    Token::kLeftParen => {
                        let pos: i32;
                        if Token::IsCallable(Scanner::current_token(Self::scanner(this))) {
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
                            (*PreParserExpression::op_arrow(&raw mut result)).IsFunctionLiteral();
                        }
                        let mut has_spread = false;
                        let mut args = PreParserExpressionList::new(Self::pointer_buffer(this));
                        Self::ParseArguments(this, &raw mut args, &raw mut has_spread, kCertainlyNotArrowHead);
                        // Keep track of eval() calls since they disable all local variable
                        // optimizations.
                        // The calls that need special treatment are the
                        // direct eval calls. These calls are all of the form eval(...), with
                        // no explicit receiver.
                        // These calls are marked as potentially direct eval calls. Whether
                        // they are actually direct calls to eval is determined at run time.
                        let mut eval_scope_info_index: i32 = 0;
                        if Self::CheckPossibleEvalCall_PreParserExpression(this, result, is_optional, Self::scope(this))
                        {
                            eval_scope_info_index = Self::GetNextInfoId(this);
                            if !BitField_u32_11_20::base_is_valid_u32_68029::<{ BitField_u32_11_20::base_kMax_42a39 }>(
                                eval_scope_info_index.wrapping_add((*this).max_drift_) as u32,
                            ) {
                                Self::internal_ReportMessage_MessageTemplate_1241_b27fa(
                                    this,
                                    message_template::kTooManyEvals,
                                );
                                return PreParser::FailureExpression();
                            }
                        }
                        result = PreParserFactory::NewCall(
                            Self::factory(this),
                            result,
                            &raw const args,
                            pos,
                            has_spread,
                            eval_scope_info_index,
                            is_optional,
                        );
                    }
                    _ => {
                        // Template literals in/after an Optional Chain not supported:
                        if optional_chaining {
                            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                                Self::impl_(this) as *mut Self,
                                *Scanner::peek_location(Self::scanner(this)),
                                message_template::kOptionalChainingNoTemplate,
                            );
                            return PreParser::FailureExpression();
                        }
                        // Tagged Template
                        result =
                            Self::ParseTemplateLiteral_PreParserExpression(this, result, Self::position(this), true);
                    }
                }
                if is_optional {
                    is_optional = false;
                }
            }
            if !Token::IsPropertyOrCall(Self::peek(this)) {
                break;
            }
        }
        if optional_chaining {
            return PreParserFactory::NewOptionalChain(Self::factory(this), result);
        }
        result
    }

    pub unsafe fn internal_ParseMemberWithPresentNewPrefixesExpression_8c023(this: *mut Self) -> PreParserExpression {
        // NewExpression ::
        //   ('new')+ MemberExpression
        //
        // NewTarget ::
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
        Self::Consume(this, Token::kNew);
        let new_pos = Self::position(this);
        Self::CheckStackOverflow(this);
        let mut result: PreParserExpression;
        if Self::peek(this) == Token::kImport {
            result = Self::internal_ParseImportExpressions_168d9(this);
            if (*PreParserExpression::op_arrow(&raw mut result)).IsImportCallExpression() {
                // new import() and new import.source() are never allowed.
                // new import().prop and new import.source().prop are not allowed as well.
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                    Self::impl_(this) as *mut Self,
                    *Scanner::location(Self::scanner(this)),
                    message_template::kImportCallNotNewExpression,
                );
                return PreParser::FailureExpression();
            }
            // import.meta is a valid MemberExpression.
            result = Self::ParseMemberExpressionContinuation_PreParserExpression(this, result);
        } else if Self::peek(this) == Token::kPeriod {
            result = Self::internal_ParseNewTargetExpression_c5024(this);
            return Self::ParseMemberExpressionContinuation_PreParserExpression(this, result);
        } else {
            result = Self::internal_ParseMemberExpression_771f3(this);
            if (*PreParserExpression::op_arrow(&raw mut result)).IsSuperCallReference() {
                // new super() is never allowed
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                    Self::impl_(this) as *mut Self,
                    *Scanner::location(Self::scanner(this)),
                    message_template::kUnexpectedSuper,
                );
                return PreParser::FailureExpression();
            }
        }
        if Self::peek(this) == Token::kLeftParen {
            // NewExpression with arguments.
            let mut args = PreParserExpressionList::new(Self::pointer_buffer(this));
            let mut has_spread = false;
            Self::ParseArguments(this, &raw mut args, &raw mut has_spread, kCertainlyNotArrowHead);
            result = PreParserFactory::NewCallNew(
                Self::factory(this),
                &raw const result,
                &raw const args,
                new_pos,
                has_spread,
            );
            // The expression can still continue with . or [ after the arguments.
            return Self::ParseMemberExpressionContinuation_PreParserExpression(this, result);
        }
        if Self::peek(this) == Token::kQuestionPeriod {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                Self::impl_(this) as *mut Self,
                *Scanner::peek_location(Self::scanner(this)),
                message_template::kOptionalChainingNoNew,
            );
            return PreParser::FailureExpression();
        }
        // NewExpression without arguments.
        let mut args = PreParserExpressionList::new(Self::pointer_buffer(this));
        PreParserFactory::NewCallNew(Self::factory(this), &raw const result, &raw const args, new_pos, false)
    }

    pub unsafe fn internal_ParseFunctionExpression_284d1(this: *mut Self) -> PreParserExpression {
        Self::Consume(this, Token::kFunction);
        let function_token_position = Self::position(this);
        let function_kind: FunctionKind = if Self::Check(this, Token::kMul) {
            function_kind::kGeneratorFunction
        } else {
            function_kind::kNormalFunction
        };
        let mut name = PreParser::NullIdentifier();
        let is_strict_reserved_name = Token::IsStrictReservedWord(Self::peek(this));
        let mut function_name_location = Scanner_Location::invalid();
        let mut function_syntax_kind = function_syntax_kind::kAnonymousExpression;
        if PreParser::ParsingDynamicFunctionDeclaration(Self::impl_(this)) {
            // We don't want dynamic functions to actually declare their name
            // "anonymous". We just want that name in the toString().
            Self::Consume(this, Token::kIdentifier);
        } else if Self::peek_any_identifier(this) {
            name = Self::internal_ParseIdentifier_FunctionKind_1f09e(this, function_kind);
            function_name_location = *Scanner::location(Self::scanner(this));
            function_syntax_kind = function_syntax_kind::kNamedExpression;
        }
        let result = PreParser::ParseFunctionLiteral(
            Self::impl_(this),
            name,
            function_name_location,
            if is_strict_reserved_name { kFunctionNameIsStrictReserved } else { kFunctionNameValidityUnknown },
            function_kind,
            function_token_position,
            function_syntax_kind,
            Self::language_mode(this),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
        );
        // TODO(verwaest): FailureFunctionLiteral?
        if PreParser::IsNull_PreParserExpression(result) {
            return PreParser::FailureExpression();
        }
        result
    }

    #[inline(always)]
    pub unsafe fn internal_ParseMemberExpression_771f3(this: *mut Self) -> PreParserExpression {
        // MemberExpression ::
        //   (PrimaryExpression | FunctionLiteral | ClassLiteral)
        //     ('[' Expression ']' | '.' Identifier | Arguments | TemplateLiteral)*
        //
        // CallExpression ::
        //   (SuperCall | ImportCall)
        //     ('[' Expression ']' | '.' Identifier | Arguments | TemplateLiteral)*
        //
        // The '[' Expression ']' and '.' Identifier parts are parsed by
        // ParseMemberExpressionContinuation, and everything preceeding it is merged
        // into ParsePrimaryExpression.

        // Parse the initial primary or function expression.
        let result = Self::internal_ParsePrimaryExpression_bb656(this);
        Self::ParseMemberExpressionContinuation_PreParserExpression(this, result)
    }

    pub unsafe fn internal_ParseImportExpressions_168d9(this: *mut Self) -> PreParserExpression {
        // ImportCall[Yield, Await] :
        //   import ( AssignmentExpression[+In, ?Yield, ?Await] )
        //   import . source ( AssignmentExpression[+In, ?Yield, ?Await] )
        //   import . defer ( AssignmentExpression[+In, ?Yield, ?Await] )
        //
        // ImportMeta : import . meta

        Self::Consume(this, Token::kImport);
        let pos = Self::position(this);
        let mut phase = module_import_phase::kEvaluation;
        // Distinguish import meta and import phase calls.
        if Self::Check(this, Token::kPeriod) {
            if (*v8_flags.p()).js_source_phase_imports.to_bool()
                && Self::CheckContextualKeyword(this, AstValueFactory::source_string(Self::ast_value_factory(this)))
            {
                phase = module_import_phase::kSource;
            } else if (*v8_flags.p()).js_defer_import_eval.to_bool()
                && Self::CheckContextualKeyword(this, AstValueFactory::defer_string(Self::ast_value_factory(this)))
            {
                phase = module_import_phase::kDefer;
            } else {
                Self::internal_ExpectContextualKeyword_AstRawString_ptr_i8_ptr_i32_a57d4(
                    this,
                    AstValueFactory::meta_string(Self::ast_value_factory(this)),
                    c"import.meta".as_ptr(),
                    pos,
                );
                if !Self::has_module_in_scope_chain(this) && !Self::IsParsingWhileDebugging(this) {
                    Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                        Self::impl_(this) as *mut Self,
                        *Scanner::location(Self::scanner(this)),
                        message_template::kImportMetaOutsideModule,
                    );
                    return PreParser::FailureExpression();
                }
                return PreParser::ImportMetaExpression(Self::impl_(this), pos);
            }
        }
        if Self::peek(this) != Token::kLeftParen {
            if !(*Self::flags(this)).is_module() {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                    Self::impl_(this) as *mut Self,
                    *Scanner::location(Self::scanner(this)),
                    message_template::kImportOutsideModule,
                );
            } else {
                Self::internal_ReportUnexpectedToken_Value_f2977(this, Self::Next(this));
            }
            return PreParser::FailureExpression();
        }
        Self::Consume(this, Token::kLeftParen);
        if Self::peek(this) == Token::kRightParen {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                Self::impl_(this) as *mut Self,
                *Scanner::location(Self::scanner(this)),
                message_template::kImportMissingSpecifier,
            );
            return PreParser::FailureExpression();
        }
        let _scope = rt::scoped(ParserBase_PreParser_AcceptINScope::new(this, true));
        let specifier = Self::internal_ParseAssignmentExpression_cf0e1(this);
        // TODO(42204365): Enable import attributes with source phase import once
        // specified.
        if (*v8_flags.p()).harmony_import_attributes.to_bool()
            && phase != module_import_phase::kSource
            && Self::Check(this, Token::kComma)
        {
            if Self::Check(this, Token::kRightParen) {
                // A trailing comma allowed after the specifier.
                return PreParserFactory::NewImportCallExpression(
                    Self::factory(this),
                    &raw const specifier,
                    phase,
                    pos,
                );
            } else {
                let import_options = Self::internal_ParseAssignmentExpression_cf0e1(this);
                // A trailing comma is allowed after the import
                // attributes.
                Self::Check(this, Token::kComma);
                Self::internal_Expect_Value_27928(this, Token::kRightParen);
                return PreParserFactory::NewImportCallExpression_PreParserExpression_ref(
                    Self::factory(this),
                    &raw const specifier,
                    phase,
                    &raw const import_options,
                    pos,
                );
            }
        }
        Self::internal_Expect_Value_27928(this, Token::kRightParen);
        PreParserFactory::NewImportCallExpression(Self::factory(this), &raw const specifier, phase, pos)
    }

    pub unsafe fn internal_ParseSuperExpression_5d244(this: *mut Self) -> PreParserExpression {
        Self::Consume(this, Token::kSuper);
        let pos = Self::position(this);
        let scope = Self::GetReceiverScope(this);
        let kind = DeclarationScope::function_kind(scope);
        if IsConciseMethod(kind) || IsAccessorFunction(kind) || IsClassConstructor(kind) {
            if Token::IsProperty(Self::peek(this)) {
                if Self::peek(this) == Token::kPeriod && Self::PeekAhead(this) == Token::kPrivateName {
                    Self::Consume(this, Token::kPeriod);
                    Self::Consume(this, Token::kPrivateName);
                    Self::internal_ReportMessage_MessageTemplate_1241_b27fa(
                        Self::impl_(this) as *mut Self,
                        message_template::kUnexpectedPrivateField,
                    );
                    return PreParser::FailureExpression();
                }
                DeclarationScope::RecordSuperPropertyUsage(scope);
                Self::UseThis(this);
                return PreParser::NewSuperPropertyReference(Self::impl_(this), pos);
            }
            if Self::peek(this) == Token::kQuestionPeriod {
                Self::Consume(this, Token::kQuestionPeriod);
                Self::internal_ReportMessage_MessageTemplate_1241_b27fa(
                    Self::impl_(this) as *mut Self,
                    message_template::kOptionalChainingNoSuper,
                );
                return PreParser::FailureExpression();
            }
            // super() is only allowed in derived constructor. new super() is never
            // allowed; it's reported as an error by
            // ParseMemberWithPresentNewPrefixesExpression.
            if Self::peek(this) == Token::kLeftParen
                && (IsDerivedConstructor(kind)
                    || Scope::from_scope_info(Scope::GetClosureScope(Self::scope(this)) as *const Scope))
            {
                // TODO(rossberg): This might not be the correct FunctionState for the
                // method here.
                ExpressionScope::<ParserTypes_PreParser, PreParser>::RecordThisUse(Self::expression_scope(this));
                Self::UseThis(this);
                return PreParser::NewSuperCallReference(Self::impl_(this), pos);
            }
        } else if Scope::from_scope_info(Scope::GetClosureScope(Self::scope(this)) as *const Scope) {
            if Token::IsProperty(Self::peek(this)) {
                return PreParser::NewSuperPropertyReference(Self::impl_(this), pos);
            }
            if Self::peek(this) == Token::kLeftParen {
                return PreParser::NewSuperCallReference(Self::impl_(this), pos);
            }
        }
        Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
            Self::impl_(this) as *mut Self,
            *Scanner::location(Self::scanner(this)),
            message_template::kUnexpectedSuper,
        );
        PreParser::FailureExpression()
    }

    pub unsafe fn internal_ParseNewTargetExpression_c5024(this: *mut Self) -> PreParserExpression {
        let pos = Self::position(this);
        Self::Consume(this, Token::kPeriod);
        Self::internal_ExpectContextualKeyword_AstRawString_ptr_i8_ptr_i32_a57d4(
            this,
            AstValueFactory::target_string(Self::ast_value_factory(this)),
            c"new.target".as_ptr(),
            pos,
        );
        if !Scope::is_function_scope(Self::GetReceiverScope(this) as *const Scope)
            && !Scope::from_scope_info(Scope::GetClosureScope(Self::scope(this)) as *const Scope)
        {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                Self::impl_(this) as *mut Self,
                *Scanner::location(Self::scanner(this)),
                message_template::kUnexpectedNewTarget,
            );
            return PreParser::FailureExpression();
        }
        PreParser::NewTargetExpression(Self::impl_(this), pos)
    }

    pub unsafe fn DoParseMemberExpressionContinuation_PreParserExpression(
        this: *mut Self,
        mut expression: PreParserExpression,
    ) -> PreParserExpression {
        // Parses this part of MemberExpression:
        // ('[' Expression ']' | '.' Identifier | TemplateLiteral)*
        loop {
            match Self::peek(this) {
                Token::kLeftBracket => {
                    Self::Consume(this, Token::kLeftBracket);
                    let mut pos = Self::position(this);
                    let index = Self::internal_ParseExpression_95c4e(this);
                    expression =
                        PreParserFactory::NewProperty(Self::factory(this), &raw const expression, index, pos, false);
                    Self::internal_Expect_Value_27928(this, Token::kRightBracket);
                }
                Token::kPeriod => {
                    Self::Consume(this, Token::kPeriod);
                    let mut pos = Self::peek_position(this);
                    let key = Self::internal_ParsePropertyOrPrivatePropertyName_bool_6f984(this, true);
                    expression =
                        PreParserFactory::NewProperty(Self::factory(this), &raw const expression, key, pos, false);
                }
                _ => {
                    let pos: i32;
                    if Scanner::current_token(Self::scanner(this)) == Token::kIdentifier {
                        pos = Self::position(this);
                    } else {
                        pos = Self::peek_position(this);
                        if (*PreParserExpression::op_arrow(&raw mut expression)).IsFunctionLiteral() {
                            // If the tag function looks like an IIFE, set_parenthesized() to
                            // force eager compilation.
                        }
                    }
                    expression = Self::ParseTemplateLiteral_PreParserExpression(this, expression, pos, true);
                }
            }
            if !Token::IsMember(Self::peek(this)) {
                break;
            }
        }
        expression
    }

    #[inline(always)]
    pub unsafe fn ParseFormalParameter_PreParserFormalParameters_ptr(
        this: *mut Self,
        parameters: *mut PreParserFormalParameters,
    ) {
        // FormalParameter[Yield,GeneratorParameter] :
        //   BindingElement[?Yield, ?GeneratorParameter]
        let pos = Self::peek_position(this);
        let mut declaration_it = ThreadedListBase_Declaration_EmptyBase::end(Scope::declarations(Self::scope(this)));
        let pattern = Self::internal_ParseBindingPattern_7388e(this);
        if PreParser::IsIdentifier(pattern) {
            Self::ClassifyParameter_PreParserIdentifier(
                this,
                PreParser::AsIdentifier(pattern),
                pos,
                Self::end_position(this),
            );
        } else {
            (*parameters).is_simple = false;
        }
        let mut initializer = PreParser::NullExpression();
        if Self::Check(this, Token::kAssign) {
            (*parameters).is_simple = false;
            if (*parameters).has_rest {
                Self::internal_ReportMessage_MessageTemplate_1241_b27fa(
                    this,
                    message_template::kRestDefaultInitializer,
                );
                return;
            }
            let _accept_in_scope = rt::scoped(ParserBase_PreParser_AcceptINScope::new(this, true));
            initializer = Self::internal_ParseAssignmentExpression_cf0e1(this);
        }
        let declaration_end = ThreadedListBase_Declaration_EmptyBase::end(Scope::declarations(Self::scope(this)));
        let initializer_end = Self::end_position(this);
        while !declaration_it.op_eq(declaration_end) {
            Variable::set_initializer_position(
                Declaration::var(ThreadedListBase_Declaration_EmptyBase_Iterator_::op_arrow(&raw mut declaration_it)),
                initializer_end,
            );
            ThreadedListBase_Declaration_EmptyBase_Iterator_::base_op_inc_7d594(&raw mut declaration_it);
        }
        PreParser::AddFormalParameter(
            Self::impl_(this),
            parameters,
            &raw const pattern,
            &raw const initializer,
            Self::end_position(this),
            (*parameters).has_rest,
        );
    }

    pub unsafe fn ParseFormalParameterList_PreParserFormalParameters_ptr(
        this: *mut Self,
        parameters: *mut PreParserFormalParameters,
    ) {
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
        let _scope =
            rt::scoped(ParserBase_ParameterParsingScope::<PreParser, PreParserFormalParameters>::new_PreParser_ptr(
                Self::impl_(this),
                parameters,
            ));
        if Self::peek(this) != Token::kRightParen {
            loop {
                (*parameters).has_rest = Self::Check(this, Token::kEllipsis);
                Self::ParseFormalParameter_PreParserFormalParameters_ptr(this, parameters);
                if (*parameters).has_rest {
                    (*parameters).is_simple = false;
                    if Self::peek(this) == Token::kComma {
                        Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                            Self::impl_(this) as *mut Self,
                            *Scanner::peek_location(Self::scanner(this)),
                            message_template::kParamAfterRest,
                        );
                        return;
                    }
                    break;
                }
                if !Self::Check(this, Token::kComma) {
                    break;
                }
                if Self::peek(this) == Token::kRightParen {
                    // allow the trailing comma
                    break;
                }
            }
        }
        // receiver
        if (*parameters).arity.wrapping_add(1) > Code::kMaxArguments {
            Self::internal_ReportMessage_MessageTemplate_1241_b27fa(this, message_template::kTooManyParameters);
            return;
        }
        PreParser::DeclareFormalParameters(Self::impl_(this), parameters);
    }

    pub unsafe fn internal_ParseVariableDeclarations_VariableDeclarationContext_DeclarationParsingRe_2a7f1(
        this: *mut Self,
        var_context: ParserBase_VariableDeclarationContext,
        parsing_result: *mut ParserBase_DeclarationParsingResult<PreParser, PreParserExpression>,
        names: *mut ZoneList<*const AstRawString>,
    ) {
        // VariableDeclarations ::
        //   ('var' | 'const' | 'let' | 'using' | 'await using') (Identifier ('='
        //   AssignmentExpression)?)+[',']
        //
        // ES6:
        // FIXME(marja, nikolaos): Add an up-to-date comment about ES6 variable
        // declaration syntax.

        (*parsing_result).descriptor.kind = NORMAL_VARIABLE;
        (*parsing_result).descriptor.declaration_pos = Self::peek_position(this);
        (*parsing_result).descriptor.initialization_pos = Self::peek_position(this);
        let mut target_scope = Self::scope(this);
        match Self::peek(this) {
            Token::kVar => {
                (*parsing_result).descriptor.mode = variable_mode::kVar;
                target_scope = Scope::GetDeclarationScope(Self::scope(this)) as *mut Scope;
                Self::Consume(this, Token::kVar);
            }
            Token::kConst => {
                Self::Consume(this, Token::kConst);
                (*parsing_result).descriptor.mode = variable_mode::kConst;
            }
            Token::kLet => {
                Self::Consume(this, Token::kLet);
                (*parsing_result).descriptor.mode = variable_mode::kLet;
            }
            Token::kUsing => {
                // using [no LineTerminator here] BindingList[?In, ?Yield, ?Await,
                // ~Pattern] ;
                Self::Consume(this, Token::kUsing);
                PreParser::CountUsage(Self::impl_(this), Isolate::kExplicitResourceManagement);
                (*parsing_result).descriptor.mode = variable_mode::kUsing;
            }
            Token::kAwait => {
                // CoverAwaitExpressionAndAwaitUsingDeclarationHead[?Yield] [no
                // LineTerminator here] BindingList[?In, ?Yield, +Await, ~Pattern];
                Self::Consume(this, Token::kAwait);
                if Scanner::literal_contains_escapes(Self::scanner(this)) {
                    Self::internal_ReportUnexpectedToken_Value_f2977(
                        Self::impl_(this) as *mut Self,
                        Token::kEscapedKeyword,
                    );
                }
                Self::Consume(this, Token::kUsing);
                PreParser::CountUsage(Self::impl_(this), Isolate::kExplicitResourceManagement);
                (*parsing_result).descriptor.mode = variable_mode::kAwaitUsing;
                if !Scope::has_await_using_declaration(target_scope) {
                    ParserBase_FunctionState::<PreParser, PreParserStatement>::AddSuspend((*this).function_state_);
                }
            }
            _ => {
                // by current callers
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
        }
        rt::local!(declaration, VariableDeclarationParsingScope<ParserTypes_PreParser, PreParser>);
        VariableDeclarationParsingScope::<ParserTypes_PreParser, PreParser>::ctor_PreParser_ptr(
            declaration,
            Self::impl_(this),
            (*parsing_result).descriptor.mode,
            names,
        );
        let _declaration = rt::guard(declaration);
        let mut declaration_it = ThreadedListBase_Declaration_EmptyBase::end(Scope::declarations(target_scope));
        let bindings_start = Self::peek_position(this);
        loop {
            // Parse binding pattern.
            let decl_pos = Self::peek_position(this);
            // Check for an identifier first, so that we can elide the pattern in cases
            // where there is no initializer (and so no proxy needs to be created).
            let name: PreParserIdentifier;
            let pattern: PreParserExpression;
            if Token::IsAnyIdentifier(Self::peek(this)) {
                name = Self::internal_ParseAndClassifyIdentifier_Value_9886d(this, Self::Next(this));
                if is_strict(Self::language_mode(this)) && PreParser::IsEvalOrArguments(Self::impl_(this), name) {
                    Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                        Self::impl_(this) as *mut Self,
                        *Scanner::location(Self::scanner(this)),
                        message_template::kStrictEvalArguments,
                    );
                    return;
                }
                if Self::peek(this) == Token::kAssign
                    || (var_context == kForStatement && Self::PeekInOrOf(this))
                    || (*parsing_result).descriptor.mode == variable_mode::kLet
                {
                    // Assignments need the variable expression for the assignment LHS, and
                    // for of/in will need it later, so create the expression now.
                    pattern = PreParser::ExpressionFromIdentifier(
                        Self::impl_(this),
                        &raw const name,
                        decl_pos,
                        StrongAlias::<InferNameTag, bool>::base_new_T_68e01(true),
                    );
                } else {
                    // Otherwise, elide the variable expression and just declare it.
                    PreParser::DeclareIdentifier(Self::impl_(this), name, decl_pos);
                    pattern = PreParser::NullExpression();
                }
            } else if (*parsing_result).descriptor.mode != variable_mode::kUsing
                && (*parsing_result).descriptor.mode != variable_mode::kAwaitUsing
            {
                name = PreParser::NullIdentifier();
                pattern = Self::internal_ParseBindingPattern_7388e(this);
            } else {
                // `using` declarations should have an identifier.
                Self::internal_ReportMessageAt_Location_MessageTemplate_i8_array_ref_1246_6ef97::<6>(
                    Self::impl_(this) as *mut Self,
                    *Scanner::peek_location((*this).scanner_),
                    message_template::kDeclarationMissingInitializer,
                    c"using".as_ptr() as *const [i8; 6],
                );
                return;
            }
            let mut variable_loc = *Scanner::location(Self::scanner(this));
            let mut value = PreParser::NullExpression();
            let mut value_beg_pos = kNoSourcePosition;
            if Self::Check(this, Token::kAssign) {
                {
                    value_beg_pos = Self::peek_position(this);
                    let _scope =
                        rt::scoped(ParserBase_PreParser_AcceptINScope::new(this, var_context != kForStatement));
                    value = Self::internal_ParseAssignmentExpression_cf0e1(this);
                }
                variable_loc.end_pos = Self::end_position(this);
                if !(*parsing_result).first_initializer_loc.IsValid() {
                    (*parsing_result).first_initializer_loc = variable_loc;
                }
                // Don't infer if it is "a = function(){...}();"-like expression.
                if PreParser::IsIdentifier(pattern) {
                    if !(*PreParserExpression::op_arrow(&raw mut value)).IsCall()
                        && !(*PreParserExpression::op_arrow(&raw mut value)).IsCallNew()
                    {}
                }
            } else if var_context != kForStatement || !Self::PeekInOrOf(this) {
                // ES6 'const' and binding patterns require initializers.
                if IsImmutableLexicalVariableMode((*parsing_result).descriptor.mode)
                    || PreParser::IsNull_PreParserIdentifier(name)
                {
                    Self::internal_ReportMessageAt_const_i8_ptr_Location_MessageTemplate_i8_ptr_ref_1246_77bda(
                        Self::impl_(this) as *mut Self,
                        Scanner_Location::new_i32(decl_pos, Self::end_position(this)),
                        message_template::kDeclarationMissingInitializer,
                        if PreParser::IsNull_PreParserIdentifier(name) {
                            c"destructuring".as_ptr()
                        } else {
                            ImmutableLexicalVariableModeToString((*parsing_result).descriptor.mode)
                        },
                    );
                    return;
                }
                // 'let x' initializes 'x' to undefined.
                if (*parsing_result).descriptor.mode == variable_mode::kLet {
                    value = PreParserFactory::NewUndefinedLiteral(Self::factory(this), Self::position(this));
                }
            }
            let initializer_position = Self::end_position(this);
            let declaration_end = ThreadedListBase_Declaration_EmptyBase::end(Scope::declarations(target_scope));
            while !declaration_it.op_eq(declaration_end) {
                Variable::set_initializer_position(
                    Declaration::var(ThreadedListBase_Declaration_EmptyBase_Iterator_::op_arrow(
                        &raw mut declaration_it,
                    )),
                    initializer_position,
                );
                ThreadedListBase_Declaration_EmptyBase_Iterator_::base_op_inc_7d594(&raw mut declaration_it);
            }
            // Patterns should be elided iff. they don't have an initializer.
            let mut decl =
                ParserBase_DeclarationParsingResult_Declaration::<PreParser, PreParserExpression>::new(pattern, value);
            decl.value_beg_pos = value_beg_pos;
            __Cr_vector_Declaration_18c0f::__Cr_push_back_T_7444b(&raw mut (*parsing_result).declarations, decl);
            if !Self::Check(this, Token::kComma) {
                break;
            }
        }
        (*parsing_result).bindings_loc = Scanner_Location::new_i32(bindings_start, Self::end_position(this));
    }

    pub unsafe fn internal_ParseFunctionDeclaration_c3650(this: *mut Self) -> PreParserStatement {
        Self::Consume(this, Token::kFunction);
        let pos = Self::position(this);
        let flags = Flags::<u8, u8>::base_new_T_a7beb(parse_function_flag::kIsNormal);
        if Self::Check(this, Token::kMul) {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                Self::impl_(this) as *mut Self,
                *Scanner::location(Self::scanner(this)),
                message_template::kGeneratorInSingleStatementContext,
            );
            return PreParser::NullStatement();
        }
        Self::internal_ParseHoistableDeclaration_i32_ParseFunctionFlags_ZoneList_const_AstRawStr_4d102(
            this,
            pos,
            flags,
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            false,
        )
    }

    pub unsafe fn internal_ParseHoistableDeclaration_ZoneList_const_AstRawString_ptr_ptr_bool_6e883(
        this: *mut Self,
        names: *mut ZoneList<*const AstRawString>,
        default_export: bool,
    ) -> PreParserStatement {
        Self::Consume(this, Token::kFunction);
        let pos = Self::position(this);
        let mut flags = Flags::<u8, u8>::base_new_T_a7beb(parse_function_flag::kIsNormal);
        if Self::Check(this, Token::kMul) {
            Flags::<u8, u8>::base_op_or_assign_T_c7051(&raw mut flags, parse_function_flag::kIsGenerator);
        }
        Self::internal_ParseHoistableDeclaration_i32_ParseFunctionFlags_ZoneList_const_AstRawStr_4d102(
            this,
            pos,
            flags,
            names,
            default_export,
        )
    }

    pub unsafe fn internal_ParseHoistableDeclaration_i32_ParseFunctionFlags_ZoneList_const_AstRawStr_4d102(
        this: *mut Self,
        pos: i32,
        mut flags: Flags<u8, u8>,
        names: *mut ZoneList<*const AstRawString>,
        default_export: bool,
    ) -> PreParserStatement {
        Self::CheckStackOverflow(this);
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

        if base_op_and_T_T_da37f(flags, parse_function_flag::kIsAsync).base_to_u8_const_a53a3() != 0
            && Self::Check(this, Token::kMul)
        {
            // Async generator
            Flags::<u8, u8>::base_op_or_assign_T_c7051(&raw mut flags, parse_function_flag::kIsGenerator);
        }
        let mut name = PreParserIdentifier::new();
        let mut variable_name = PreParserIdentifier::new();
        let name_validity: FunctionNameValidity;
        if Self::peek(this) == Token::kLeftParen {
            if default_export {
                name_validity = kSkipFunctionNameCheck;
            } else {
                Self::internal_ReportMessage_MessageTemplate_1241_b27fa(this, message_template::kMissingFunctionName);
                return PreParser::NullStatement();
            }
        } else {
            let is_strict_reserved = Token::IsStrictReservedWord(Self::peek(this));
            name = Self::internal_ParseIdentifier_1f513(this);
            name_validity =
                if is_strict_reserved { kFunctionNameIsStrictReserved } else { kFunctionNameValidityUnknown };
            variable_name = name;
        }
        let function_kind = Self::FunctionKindFor(this, flags);
        let function = PreParser::ParseFunctionLiteral(
            Self::impl_(this),
            name,
            *Scanner::location(Self::scanner(this)),
            name_validity,
            function_kind,
            pos,
            function_syntax_kind::kDeclaration,
            Self::language_mode(this),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
        );
        // In ES6, a function behaves as a lexical binding, except in
        // a script scope, or the initial scope of eval or another function.
        let mode: VariableMode =
            if !Scope::is_declaration_scope(Self::scope(this)) || Scope::is_module_scope(Self::scope(this)) {
                variable_mode::kLet
            } else {
                variable_mode::kVar
            };
        // Async functions don't undergo sloppy mode block scoped hoisting, and don't
        // allow duplicates in a block. Both are represented by the
        // sloppy_block_functions_. Don't add them to the map for async functions.
        // Generators are also supposed to be prohibited; currently doing this behind
        // a flag and UseCounting violations to assess web compatibility.
        let kind: VariableKind = if is_sloppy(Self::language_mode(this))
            && !Scope::is_declaration_scope(Self::scope(this))
            && flags.base_op_eq_T_const_847c7(parse_function_flag::kIsNormal)
        {
            SLOPPY_BLOCK_FUNCTION_VARIABLE
        } else {
            NORMAL_VARIABLE
        };
        PreParser::DeclareFunction(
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

    pub unsafe fn internal_ParseClassDeclaration_ZoneList_const_AstRawString_ptr_ptr_bool_e9cc9(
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
        let mut name = PreParser::EmptyIdentifierString(Self::impl_(this));
        let is_strict_reserved = Token::IsStrictReservedWord(Self::peek(this));
        let mut variable_name = PreParser::NullIdentifier();
        if !(default_export && (Self::peek(this) == Token::kExtends || Self::peek(this) == Token::kLeftBrace)) {
            name = Self::internal_ParseIdentifier_1f513(this);
            variable_name = name;
        }
        rt::local!(no_expression_scope, ExpressionParsingScope<ParserTypes_PreParser, PreParser>);
        ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::ctor_PreParser_ptr(
            no_expression_scope,
            Self::impl_(this),
            kExpression,
        );
        let _no_expression_scope = rt::guard(no_expression_scope);
        let value = Self::ParseClassLiteral_PreParserIdentifier(
            this,
            Self::scope(this),
            name,
            *Scanner::location(Self::scanner(this)),
            is_strict_reserved,
            class_token_pos,
        );
        ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::internal_ValidateExpression_0b30a(
            no_expression_scope,
        );
        let end_pos = Self::position(this);
        PreParser::DeclareClass(Self::impl_(this), variable_name, &raw const value, names, class_token_pos, end_pos)
    }

    pub unsafe fn internal_ParseNativeDeclaration_84562(this: *mut Self) -> PreParserStatement {
        ParserBase_FunctionState::<PreParser, PreParserStatement>::DisableOptimization(
            (*this).function_state_,
            bailout_reason::kNativeFunctionLiteral,
        );
        let pos = Self::peek_position(this);
        Self::Consume(this, Token::kFunction);
        // Allow "eval" or "arguments" for backward compatibility.
        let name = Self::internal_ParseIdentifier_1f513(this);
        Self::internal_Expect_Value_27928(this, Token::kLeftParen);
        if Self::peek(this) != Token::kRightParen {
            loop {
                Self::internal_ParseIdentifier_1f513(this);
                if !Self::Check(this, Token::kComma) {
                    break;
                }
            }
        }
        Self::internal_Expect_Value_27928(this, Token::kRightParen);
        Self::internal_Expect_Value_27928(this, Token::kSemicolon);
        PreParser::DeclareNative(Self::impl_(this), &raw const name, pos)
    }

    pub unsafe fn internal_ParseAsyncFunctionDeclaration_ZoneList_const_AstRawString_ptr_ptr_bool_f4c48(
        this: *mut Self,
        names: *mut ZoneList<*const AstRawString>,
        default_export: bool,
    ) -> PreParserStatement {
        // AsyncFunctionDeclaration ::
        //   async [no LineTerminator here] function BindingIdentifier[Await]
        //       ( FormalParameters[Await] ) { AsyncFunctionBody }
        let pos = Self::position(this);
        Self::Consume(this, Token::kFunction);
        let flags = Flags::<u8, u8>::base_new_T_a7beb(parse_function_flag::kIsAsync);
        Self::internal_ParseHoistableDeclaration_i32_ParseFunctionFlags_ZoneList_const_AstRawStr_4d102(
            this,
            pos,
            flags,
            names,
            default_export,
        )
    }

    pub unsafe fn ParseFunctionBody_PreParserScopedStatementList_ptr(
        this: *mut Self,
        body: *mut PreParserScopedStatementList,
        function_name: PreParserIdentifier,
        pos: i32,
        parameters: *const PreParserFormalParameters,
        kind: FunctionKind,
        function_syntax_kind: FunctionSyntaxKind,
        body_type: ParserBase_FunctionBodyType,
    ) {
        Self::CheckStackOverflow(this);
        IsResumableFunction(kind);
        let function_scope = (*parameters).scope;
        let mut inner_scope = function_scope;
        // Building the parameter initialization block declares the parameters.
        // TODO(verwaest): Rely on ArrowHeadParsingScope instead.
        if !(*parameters).is_simple {
            if Self::has_error(this) {
                return;
            }
            PreParserScopedStatementList::Add(
                body,
                &PreParser::BuildParameterInitializationBlock(Self::impl_(this), parameters).base,
            );
            if Self::has_error(this) {
                return;
            }
            inner_scope = Self::NewVarblockScope(this);
            Scope::set_start_position(inner_scope as *mut Scope, Self::position(this));
        }
        let mut inner_body = PreParserScopedStatementList::new(Self::pointer_buffer(this));
        {
            let _block_state = rt::scoped(ParserBase_BlockState::<PreParser>::new_Scope_ptr_ptr(
                &raw mut (*this).scope_,
                inner_scope as *mut Scope,
            ));
            if body_type == parser_base_function_body_type::kExpression {
                let mut expression = Self::internal_ParseAssignmentExpression_cf0e1(this);
                PreParserScopedStatementList::Add(
                    &raw mut inner_body,
                    &Self::BuildReturnStatement_PreParserExpression(
                        this,
                        expression,
                        (*PreParserExpression::op_arrow(&raw mut expression)).position(),
                        ReturnStatement::kFunctionLiteralReturnPosition,
                    ),
                );
            } else {
                let _scope = rt::scoped(ParserBase_PreParser_AcceptINScope::new(this, true));
                // If we are parsing the source as if it is wrapped in a function, the
                // source ends without a closing brace.
                let closing_token: Token_Value = if function_syntax_kind == function_syntax_kind::kWrapped {
                    Token::kEos
                } else {
                    Token::kRightBrace
                };
                if IsAsyncGeneratorFunction(kind) {
                    PreParser::ParseAsyncGeneratorFunctionBody(Self::impl_(this), pos, kind, &raw mut inner_body);
                } else if IsGeneratorFunction(kind) {
                    PreParser::ParseGeneratorFunctionBody(Self::impl_(this), pos, kind, &raw mut inner_body);
                } else {
                    Self::ParseStatementList(this, &raw mut inner_body, closing_token);
                    if IsAsyncFunction(kind) {
                        Scope::set_end_position(inner_scope as *mut Scope, Self::end_position(this));
                    }
                }
                if IsDerivedConstructor(kind) {
                    // Derived constructors are implemented by returning `this` when the
                    // original return value is undefined, so always use `this`.
                    rt::local!(expression_scope, ExpressionParsingScope<ParserTypes_PreParser, PreParser>);
                    ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::ctor_PreParser_ptr(
                        expression_scope,
                        Self::impl_(this),
                        kExpression,
                    );
                    let _expression_scope = rt::guard(expression_scope);
                    Self::UseThis(this);
                    ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::internal_ValidateExpression_0b30a(
                        expression_scope,
                    );
                }
                if is_strict(Self::language_mode(this)) {
                    Self::internal_CheckStrictOctalLiteral_i32_i32_7ddcd(
                        this,
                        Scope::start_position(function_scope as *const Scope),
                        Self::peek_end_position(this),
                    );
                }
                Self::internal_Expect_Value_27928(this, closing_token);
            }
        }
        Scope::set_end_position(Self::scope(this), Self::end_position(this));
        let mut allow_duplicate_parameters = false;
        Self::internal_CheckConflictingVarDeclarations_DeclarationScope_ptr_c4a35(this, inner_scope);
        if (*parameters).is_simple {
            if is_sloppy(Scope::language_mode(function_scope as *const Scope)) {
                PreParser::InsertSloppyBlockFunctionVarBindings(Self::impl_(this), function_scope);
            }
            allow_duplicate_parameters =
                is_sloppy(Scope::language_mode(function_scope as *const Scope)) && !IsConciseMethod(kind);
        } else {
            PreParser::SetLanguageMode(
                Self::impl_(this),
                function_scope as *mut Scope,
                Scope::language_mode(inner_scope as *const Scope),
            );
            if is_sloppy(Scope::language_mode(inner_scope as *const Scope)) {
                PreParser::InsertSloppyBlockFunctionVarBindings(Self::impl_(this), inner_scope);
            }
            Scope::set_end_position(inner_scope as *mut Scope, Self::end_position(this));
            if !Scope::FinalizeBlockScope(inner_scope as *mut Scope).is_null() {
                let mut inner_block = PreParserFactory::NewBlock_bool_PreParserScopedStatementList_ref(
                    Self::factory(this),
                    true,
                    inner_body,
                );
                PreParserBlock::set_scope(PreParserBlock::op_arrow(&raw mut inner_block), inner_scope as *mut Scope);
                if !PreParser::HasCheckedSyntax(Self::impl_(this)) {
                    let conflict = Scope::FindVariableDeclaredIn(
                        inner_scope as *mut Scope,
                        function_scope as *mut Scope,
                        variable_mode::kLastLexicalVariableMode,
                    );
                    if !conflict.is_null() {
                        PreParser::ReportVarRedeclarationIn(Self::impl_(this), conflict, inner_scope as *mut Scope);
                    }
                }
                // According to
                // https://tc39.es/ecma262/#sec-functiondeclarationinstantiation step
                // 27,28 when hasParameterExpressions is true, we need bind var declared
                // arguments to "arguments exotic object", so we here first declare
                // "arguments exotic object", then var declared arguments will be
                // initialized with "arguments exotic object"
                if !IsArrowFunction(kind) {
                    DeclarationScope::DeclareArguments(function_scope, Self::ast_value_factory(this));
                }
            }
        }
        Self::ValidateFormalParameters_PreParserFormalParameters_ref(
            this,
            Self::language_mode(this),
            parameters,
            allow_duplicate_parameters,
        );
        if !IsArrowFunction(kind) {
            DeclarationScope::DeclareArguments(function_scope, Self::ast_value_factory(this));
        }
        PreParser::DeclareFunctionNameVar_PreParserIdentifier_ref(
            Self::impl_(this),
            function_name,
            function_syntax_kind,
            function_scope,
        );
    }

    pub unsafe fn internal_CheckArityRestrictions_i32_FunctionKind_bool_i32_i32_e8715(
        this: *mut Self,
        param_count: i32,
        function_kind: FunctionKind,
        has_rest: bool,
        formals_start_pos: i32,
        formals_end_pos: i32,
    ) {
        if PreParser::HasCheckedSyntax(Self::impl_(this)) {
            return;
        }
        if IsGetterFunction(function_kind) {
            if param_count != 0 {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                    Self::impl_(this) as *mut Self,
                    Scanner_Location::new_i32(formals_start_pos, formals_end_pos),
                    message_template::kBadGetterArity,
                );
            }
        } else if IsSetterFunction(function_kind) {
            if param_count != 1 {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                    Self::impl_(this) as *mut Self,
                    Scanner_Location::new_i32(formals_start_pos, formals_end_pos),
                    message_template::kBadSetterArity,
                );
            }
            if has_rest {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                    Self::impl_(this) as *mut Self,
                    Scanner_Location::new_i32(formals_start_pos, formals_end_pos),
                    message_template::kBadSetterRestParameter,
                );
            }
        }
    }

    pub unsafe fn ParseArrowFunctionLiteral_PreParserFormalParameters_ref(
        this: *mut Self,
        formal_parameters: *const PreParserFormalParameters,
        function_literal_id: i32,
        could_be_immediately_invoked: bool,
    ) -> PreParserExpression {
        let mut timer = ElapsedTimer::new();
        if (*v8_flags.p()).log_function_events.to_bool() {
            ElapsedTimer::Start(&raw mut timer);
        }
        if !PreParser::HasCheckedSyntax(Self::impl_(this)) && Scanner::HasLineTerminatorBeforeNext((*this).scanner_) {
            // No line terminator allowed between the parameters and the arrow:
            // ArrowFunction[In, Yield, Await] :
            //   ArrowParameters[?Yield, ?Await] [no LineTerminator here] =>
            //   ConciseBody[?In]
            // If the next token is not `=>`, it's a syntax error anyway.
            PreParser::ReportUnexpectedTokenAt(
                Self::impl_(this),
                *Scanner::peek_location((*this).scanner_),
                Token::kArrow,
                message_template::kUnexpectedToken,
            );
            return PreParser::FailureExpression();
        }
        let mut expected_property_count: i32 = 0;
        let kind = DeclarationScope::function_kind((*formal_parameters).scope);
        let compile_hint_position = Scope::start_position((*formal_parameters).scope as *const Scope);
        let mut eager_compile_hint: FunctionLiteral_EagerCompileHint = if could_be_immediately_invoked
            || ((*this).compile_hints_magic_enabled_ && Scanner::SawMagicCommentCompileHintsAll((*this).scanner_))
            || ((*this).compile_hints_per_function_magic_enabled_
                && Scanner::HasPerFunctionCompileHint((*this).scanner_, compile_hint_position))
        {
            FunctionLiteral::kShouldEagerCompile
        } else {
            (*this).default_eager_compile_hint_
        };
        eager_compile_hint =
            PreParser::GetEmbedderCompileHint(Self::impl_(this), eager_compile_hint, compile_hint_position);
        let can_preparse =
            PreParser::parse_lazily(Self::impl_(this)) && eager_compile_hint == FunctionLiteral::kShouldLazyCompile;
        // TODO(marja): consider lazy-parsing inner arrow functions too. is_this
        // handling in Scope::ResolveVariable needs to change.
        let is_lazy_top_level_function =
            can_preparse && PreParser::AllowsLazyParsingWithoutUnresolvedVariables(Self::impl_(this));
        let mut has_braces = true;
        let mut produced_preparse_data: *mut ProducedPreparseData = std::ptr::null_mut::<ProducedPreparseData>();
        let mut body = PreParserScopedStatementList::new(Self::pointer_buffer(this));
        let suspend_count: i32 = {
            rt::local!(function_state, ParserBase_FunctionState<PreParser, PreParserStatement>);
            ParserBase_FunctionState::<PreParser, PreParserStatement>::ctor(
                function_state,
                &raw mut (*this).function_state_,
                &raw mut (*this).scope_,
                (*formal_parameters).scope,
            );
            let _function_state = rt::guard(function_state);
            Self::Consume(this, Token::kArrow);
            if Self::peek(this) == Token::kLeftBrace {
                // Multiple statement body
                if is_lazy_top_level_function {
                    // FIXME(marja): Arrow function parameters will be parsed even if the
                    // body is preparsed; move relevant parts of parameter handling to
                    // simulate consistent parameter handling.

                    // Building the parameter initialization block declares the parameters.
                    // TODO(verwaest): Rely on ArrowHeadParsingScope instead.
                    if !(*formal_parameters).is_simple {
                        PreParser::BuildParameterInitializationBlock(Self::impl_(this), formal_parameters);
                        if Self::has_error(this) {
                            return PreParser::FailureExpression();
                        }
                    }
                    // For arrow functions, we don't need to retrieve data about function
                    // parameters.
                    let mut dummy_num_parameters: i32 = -1;
                    let mut dummy_function_length: i32 = -1;
                    let did_preparse_successfully = PreParser::SkipFunction(
                        Self::impl_(this),
                        function_literal_id,
                        std::ptr::null::<AstRawString>(),
                        kind,
                        function_syntax_kind::kAnonymousExpression,
                        (*formal_parameters).scope,
                        &raw mut dummy_num_parameters,
                        &raw mut dummy_function_length,
                        &raw mut produced_preparse_data,
                    );
                    if did_preparse_successfully {
                        // Validate parameter names. We can do this only after preparsing the
                        // function, since the function can declare itself strict.
                        Self::ValidateFormalParameters_PreParserFormalParameters_ref(
                            this,
                            Self::language_mode(this),
                            formal_parameters,
                            false,
                        );
                    } else {
                        // In case we did not sucessfully preparse the function because of an
                        // unidentified error we do a full reparse to return the error.
                        // Parse again in the outer scope, since the language mode may change.
                        let _block_state = rt::scoped(ParserBase_BlockState::<PreParser>::new_Scope_ptr_ptr(
                            &raw mut (*this).scope_,
                            Scope::outer_scope(Self::scope(this)),
                        ));
                        Self::internal_ParseConditionalExpression_42f2b(this);
                        // Reparsing the head may have caused a stack overflow.
                        if Self::has_error(this) {
                            return PreParser::FailureExpression();
                        }
                        let function_scope = (*this).next_arrow_function_info_.scope;
                        Scope::set_start_position(
                            function_scope as *mut Scope,
                            Scope::start_position((*formal_parameters).scope as *const Scope),
                        );
                        rt::local!(inner_function_state, ParserBase_FunctionState<PreParser, PreParserStatement>);
                        ParserBase_FunctionState::<PreParser, PreParserStatement>::ctor(
                            inner_function_state,
                            &raw mut (*this).function_state_,
                            &raw mut (*this).scope_,
                            function_scope,
                        );
                        let _inner_function_state = rt::guard(inner_function_state);
                        let mut parameters = PreParserFormalParameters::new(function_scope);
                        PreParserFormalParameters::set_strict_parameter_error(
                            &raw mut parameters,
                            (*this).next_arrow_function_info_.strict_parameter_error_location,
                            (*this).next_arrow_function_info_.strict_parameter_error_message,
                        );
                        parameters.is_simple = DeclarationScope::has_simple_parameters(function_scope);
                        ParserBase_NextArrowFunctionInfo::<PreParser>::Reset(
                            &raw mut (*this).next_arrow_function_info_,
                        );
                        Self::Consume(this, Token::kArrow);
                        Self::Consume(this, Token::kLeftBrace);
                        let _body_parsing_scope = rt::scoped(ParserBase_FunctionParsingScope::<
                            PreParser,
                            ParserTypes_PreParser,
                        >::new_PreParser_ptr(Self::impl_(
                            this,
                        )));
                        Self::ParseFunctionBody_PreParserScopedStatementList_ptr(
                            this,
                            &raw mut body,
                            PreParser::NullIdentifier(),
                            kNoSourcePosition,
                            &raw const parameters,
                            kind,
                            function_syntax_kind::kAnonymousExpression,
                            parser_base_function_body_type::kBlock,
                        );
                        rt::check!(Self::has_error(this), V8_Fatal, c"has_error()");
                        return PreParser::FailureExpression();
                    }
                } else {
                    Self::Consume(this, Token::kLeftBrace);
                    let _body_parsing_scope_2 = rt::scoped(ParserBase_FunctionParsingScope::<
                        PreParser,
                        ParserTypes_PreParser,
                    >::new_PreParser_ptr(Self::impl_(this)));
                    Self::ParseFunctionBody_PreParserScopedStatementList_ptr(
                        this,
                        &raw mut body,
                        PreParser::NullIdentifier(),
                        kNoSourcePosition,
                        formal_parameters,
                        kind,
                        function_syntax_kind::kAnonymousExpression,
                        parser_base_function_body_type::kBlock,
                    );
                    expected_property_count =
                        ParserBase_FunctionState::<PreParser, PreParserStatement>::expected_property_count(
                            function_state,
                        );
                }
            } else {
                // Single-expression body
                has_braces = false;
                let _body_parsing_scope_3 = rt::scoped(ParserBase_FunctionParsingScope::<
                    PreParser,
                    ParserTypes_PreParser,
                >::new_PreParser_ptr(Self::impl_(this)));
                Self::ParseFunctionBody_PreParserScopedStatementList_ptr(
                    this,
                    &raw mut body,
                    PreParser::NullIdentifier(),
                    kNoSourcePosition,
                    formal_parameters,
                    kind,
                    function_syntax_kind::kAnonymousExpression,
                    parser_base_function_body_type::kExpression,
                );
                expected_property_count =
                    ParserBase_FunctionState::<PreParser, PreParserStatement>::expected_property_count(function_state);
            }
            Scope::set_end_position((*formal_parameters).scope as *mut Scope, Self::end_position(this));
            // Validate strict mode.
            if is_strict(Self::language_mode(this)) {
                Self::internal_CheckStrictOctalLiteral_i32_i32_7ddcd(
                    this,
                    Scope::start_position((*formal_parameters).scope as *const Scope),
                    Self::end_position(this),
                );
            }
            ParserBase_FunctionState::<PreParser, PreParserStatement>::suspend_count(function_state)
        };
        let function_literal = PreParserFactory::NewFunctionLiteral(
            Self::factory(this),
            &PreParser::EmptyIdentifierString(Self::impl_(this)),
            (*formal_parameters).scope as *mut Scope,
            body,
            expected_property_count,
            FormalParametersBase::num_parameters(formal_parameters as *const FormalParametersBase),
            (*formal_parameters).function_length,
            FunctionLiteral::kNoDuplicateParameters,
            function_syntax_kind::kAnonymousExpression,
            eager_compile_hint,
            Scope::start_position((*formal_parameters).scope as *const Scope),
            has_braces,
            function_literal_id,
            produced_preparse_data,
        );
        if (*v8_flags.p()).log_function_events.to_bool() {
            let scope = (*formal_parameters).scope as *mut Scope;
            let ms = TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            let event_name: *const i8 =
                if is_lazy_top_level_function { c"preparse-no-resolution".as_ptr() } else { c"parse".as_ptr() };
            let name: *const i8 = c"arrow function".as_ptr();
            V8FileLogger::FunctionEvent_i8_ptr(
                (*this).v8_file_logger_,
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

    pub unsafe fn internal_ParseClassExpression_Scope_ptr_2ccfb(
        this: *mut Self,
        outer_scope: *mut Scope,
    ) -> PreParserExpression {
        Self::Consume(this, Token::kClass);
        let class_token_pos = Self::position(this);
        let mut name = PreParser::EmptyIdentifierString(Self::impl_(this));
        let mut is_strict_reserved_name = false;
        let mut class_name_location = Scanner_Location::invalid();
        if Self::peek_any_identifier(this) {
            name = Self::internal_ParseAndClassifyIdentifier_Value_9886d(this, Self::Next(this));
            class_name_location = *Scanner::location(Self::scanner(this));
            is_strict_reserved_name = Token::IsStrictReservedWord(Scanner::current_token(Self::scanner(this)));
        }
        Self::ParseClassLiteral_PreParserIdentifier(
            this,
            outer_scope,
            name,
            class_name_location,
            is_strict_reserved_name,
            class_token_pos,
        )
    }

    pub unsafe fn ParseClassLiteral_PreParserIdentifier(
        this: *mut Self,
        outer_scope: *mut Scope,
        name: PreParserIdentifier,
        class_name_location: Scanner_Location,
        name_is_strict_reserved: bool,
        class_token_pos: i32,
    ) -> PreParserExpression {
        let is_anonymous = PreParser::IsEmptyIdentifier(Self::impl_(this), name);
        // All parts of a ClassDeclaration and ClassExpression are strict code.
        if !PreParser::HasCheckedSyntax(Self::impl_(this)) && !is_anonymous {
            if name_is_strict_reserved {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                    Self::impl_(this) as *mut Self,
                    class_name_location,
                    message_template::kUnexpectedStrictReserved,
                );
                return PreParser::FailureExpression();
            }
            if PreParser::IsEvalOrArguments(Self::impl_(this), name) {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                    Self::impl_(this) as *mut Self,
                    class_name_location,
                    message_template::kStrictEvalArguments,
                );
                return PreParser::FailureExpression();
            }
        }
        let class_scope = Self::NewClassScope(this, outer_scope, is_anonymous);
        let _block_state = rt::scoped(ParserBase_BlockState::<PreParser>::new_Scope_ptr_ptr(
            &raw mut (*this).scope_,
            class_scope as *mut Scope,
        ));
        Self::internal_RaiseLanguageMode_LanguageMode_8cb20(this, language_mode::kStrict);
        let _object_literal_scope_state = rt::scoped(ParserBase_BlockState::<PreParser>::new_Scope_ptr_ptr(
            &raw mut (*this).object_literal_scope_,
            std::ptr::null_mut::<Scope>(),
        ));
        let mut class_info = ParserBase_PreParser_ClassInfo::new_ParserBase_PreParser_ptr(this);
        class_info.set_is_anonymous(is_anonymous);
        Scope::set_start_position(Self::scope(this), class_token_pos);
        if Self::Check(this, Token::kExtends) {
            let _heritage = rt::scoped(ClassScope_HeritageParsingScope::new(class_scope));
            rt::local!(scope, ExpressionParsingScope<ParserTypes_PreParser, PreParser>);
            ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::ctor_PreParser_ptr(
                scope,
                Self::impl_(this),
                kExpression,
            );
            let _scope = rt::guard(scope);
            class_info.extends = Self::internal_ParseLeftHandSideExpression_c9acc(this);
            ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::internal_ValidateExpression_0b30a(scope);
        }
        Self::internal_Expect_Value_27928(this, Token::kLeftBrace);
        Self::ParseClassLiteralBody_PreParserIdentifier(
            this,
            &raw mut class_info,
            name,
            class_token_pos,
            Token::kRightBrace,
        );
        Self::internal_CheckStrictOctalLiteral_i32_i32_7ddcd(
            this,
            Scope::start_position(Self::scope(this)),
            Scope::end_position(Self::scope(this)),
        );
        let unresolvable = ClassScope::ResolvePrivateNamesPartially(class_scope);
        if !unresolvable.is_null() {
            Self::internal_ReportMessageAt_const_AstRawString_ptr_Location_MessageTemplate_AstRawString_ptr_ref_1_22c1c(
                Self::impl_(this) as *mut Self,
                Scanner_Location::new_i32(
                    (*unresolvable).base.base.position(),
                    (*unresolvable).base.base.position().wrapping_add(1),
                ),
                message_template::kInvalidPrivateFieldResolution,
                VariableProxy::raw_name(unresolvable),
            );
            return PreParser::FailureExpression();
        }
        if class_info.requires_brand() {
            ClassScope::DeclareBrandVariable(
                class_scope,
                Self::ast_value_factory(this),
                is_static_flag::kNotStatic,
                kNoSourcePosition,
            );
        }
        if Scope::needs_home_object(class_scope as *const Scope) {
            class_info.home_object_variable =
                Scope::DeclareHomeObjectVariable(class_scope as *mut Scope, Self::ast_value_factory(this));
            class_info.static_home_object_variable =
                Scope::DeclareStaticHomeObjectVariable(class_scope as *mut Scope, Self::ast_value_factory(this));
        }
        let should_save_class_variable = ClassScope::should_save_class_variable(class_scope);
        if !class_info.is_anonymous() || should_save_class_variable {
            PreParser::DeclareClassVariable(Self::impl_(this), class_scope, name, &raw mut class_info, class_token_pos);
            if should_save_class_variable {
                Variable::set_is_used(ClassScope::class_variable(class_scope));
                Variable::ForceContextAllocation(ClassScope::class_variable(class_scope));
                // Static brand checks elide the hole check and can observe `the_hole`
                // before the class is initialized. Mark as assigned so `the_hole` is not
                // propagated across initialization.
                Variable::set_maybe_assigned(ClassScope::class_variable(class_scope));
            }
        }
        PreParser::RewriteClassLiteral(
            Self::impl_(this),
            class_scope,
            &raw const name,
            &raw mut class_info,
            class_token_pos,
        )
    }

    pub unsafe fn ParseClassLiteralBody_PreParserIdentifier(
        this: *mut Self,
        class_info: *mut ParserBase_PreParser_ClassInfo,
        name: PreParserIdentifier,
        class_token_pos: i32,
        end_token: Token_Value,
    ) {
        let has_extends = !PreParser::IsNull_PreParserExpression((*class_info).extends);
        // 3 reserved arguments: class_boilerplate, constructor, super_class
        let mut expected_define_class_args: i32 = 3;
        while Self::peek(this) != end_token {
            if Self::Check(this, Token::kSemicolon) {
                continue;
            }
            // Either we're parsing a `static { }` initialization block or a property.
            if Self::peek(this) == Token::kStatic && Self::PeekAhead(this) == Token::kLeftBrace {
                Self::internal_ParseClassStaticBlock_ClassInfo_ptr_3c737(this, class_info);
                continue;
            }
            // If we haven't seen the constructor yet, it potentially is the next
            // property.
            let mut is_constructor = !(*class_info).has_seen_constructor;
            let mut prop_info = ParserBase_PreParser_ParsePropertyInfo::new_ParserBase_PreParser_ptr(
                this,
                std::ptr::null_mut::<AccumulationScope<ParserTypes_PreParser, PreParser>>(),
            );
            let _prop_info = rt::guard(&raw mut prop_info);
            prop_info.position = parser_base_property_position::kClassLiteral;
            let property = Self::internal_ParseClassPropertyDefinition_ClassInfo_ptr_ParsePropertyInfo_ptr_bool_6c535(
                this,
                class_info,
                &raw mut prop_info,
                has_extends,
            );
            if Self::has_error(this) {
                return;
            }
            let property_kind = Self::ClassPropertyKindFor(this, prop_info.kind);
            if !(*class_info).has_static_computed_names() && prop_info.is_static && prop_info.is_computed_name {
                (*class_info).set_has_static_computed_names(true);
            }
            is_constructor &= (*class_info).has_seen_constructor;
            let is_field = property_kind == ClassLiteralProperty::FIELD;
            if prop_info.is_private {
                (*class_info).set_requires_brand((*class_info).requires_brand() | (!is_field && !prop_info.is_static));
                (*class_info).set_has_static_private_methods_or_accessors(
                    (*class_info).has_static_private_methods_or_accessors() | (prop_info.is_static && !is_field),
                );
                PreParser::DeclarePrivateClassMember(
                    Self::impl_(this),
                    Scope::AsClassScope(Self::scope(this)),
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
                if property_kind == ClassLiteralProperty::AUTO_ACCESSOR {
                    expected_define_class_args = expected_define_class_args.wrapping_add(2);
                } else {
                    expected_define_class_args = expected_define_class_args.wrapping_add(1);
                }
            }
            if expected_define_class_args > Code::kMaxArguments {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                    Self::impl_(this) as *mut Self,
                    Scanner_Location::new_i32(class_token_pos, Self::position(this)),
                    message_template::kTooManyArguments,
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
                    class_scope = Scope::AsClassScope(Self::scope(this));
                }
                PreParser::DeclarePublicClassField(
                    Self::impl_(this),
                    class_scope,
                    &raw const property,
                    prop_info.is_static,
                    prop_info.is_computed_name,
                    class_info,
                );
                continue;
            }
            if property_kind == ClassLiteralProperty::AUTO_ACCESSOR {
                // Private auto-accessors are handled above with the other private
                // properties.
            }
        }
        if end_token == Token::kRightBrace {
            Self::internal_CheckStrictOctalLiteral_i32_i32_7ddcd(
                this,
                Scope::start_position(Self::scope(this)),
                Self::peek_end_position(this),
            );
        }
        Self::internal_Expect_Value_27928(this, end_token);
        Scope::set_end_position(Self::scope(this), Self::end_position(this));
    }

    pub unsafe fn internal_ParseAsyncFunctionLiteral_3971d(this: *mut Self) -> PreParserExpression {
        // AsyncFunctionLiteral ::
        //   async [no LineTerminator here] function ( FormalParameters[Await] )
        //       { AsyncFunctionBody }
        //
        //   async [no LineTerminator here] function BindingIdentifier[Await]
        //       ( FormalParameters[Await] ) { AsyncFunctionBody }
        let pos = Self::position(this);
        Self::Consume(this, Token::kFunction);
        let mut name = PreParser::NullIdentifier();
        let mut syntax_kind = function_syntax_kind::kAnonymousExpression;
        let mut flags = Flags::<u8, u8>::base_new_T_a7beb(parse_function_flag::kIsAsync);
        if Self::Check(this, Token::kMul) {
            Flags::<u8, u8>::base_op_or_assign_T_c7051(&raw mut flags, parse_function_flag::kIsGenerator);
        }
        let kind = Self::FunctionKindFor(this, flags);
        let is_strict_reserved = Token::IsStrictReservedWord(Self::peek(this));
        if PreParser::ParsingDynamicFunctionDeclaration(Self::impl_(this)) {
            // We don't want dynamic functions to actually declare their name
            // "anonymous". We just want that name in the toString().

            // Consuming token we did not peek yet, which could lead to a kIllegal token
            // in the case of a stackoverflow.
            Self::Consume(this, Token::kIdentifier);
        } else if Self::peek_any_identifier(this) {
            syntax_kind = function_syntax_kind::kNamedExpression;
            name = Self::internal_ParseIdentifier_FunctionKind_1f09e(this, kind);
        }
        let result = PreParser::ParseFunctionLiteral(
            Self::impl_(this),
            name,
            *Scanner::location(Self::scanner(this)),
            if is_strict_reserved { kFunctionNameIsStrictReserved } else { kFunctionNameValidityUnknown },
            kind,
            pos,
            syntax_kind,
            Self::language_mode(this),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
        );
        if PreParser::IsNull_PreParserExpression(result) {
            return PreParser::FailureExpression();
        }
        result
    }

    pub unsafe fn ParseTemplateLiteral_PreParserExpression(
        this: *mut Self,
        tag: PreParserExpression,
        start: i32,
        tagged: bool,
    ) -> PreParserExpression {
        // A TemplateLiteral is made up of 0 or more kTemplateSpan tokens (literal
        // text followed by a substitution expression), finalized by a single
        // kTemplateTail.
        //
        // In terms of draft language, kTemplateSpan may be either the TemplateHead or
        // TemplateMiddle productions, while kTemplateTail is either TemplateTail, or
        // NoSubstitutionTemplate.
        //
        // When parsing a TemplateLiteral, we must have scanned either an initial
        // kTemplateSpan, or a kTemplateTail.
        if tagged {
            // TaggedTemplate expressions prevent the eval compilation cache from being
            // used. This flag is only used if an eval is being parsed.
            Self::set_allow_eval_cache(this, false);
        }
        let forbid_illegal_escapes = !tagged;
        // If we reach a kTemplateTail first, we are parsing a NoSubstitutionTemplate.
        // In this case we may simply consume the token and build a template with a
        // single kTemplateSpan and no expressions.
        if Self::peek(this) == Token::kTemplateTail {
            Self::Consume(this, Token::kTemplateTail);
            let mut pos = Self::position(this);
            let mut ts = PreParser::OpenTemplateLiteral(Self::impl_(this), pos);
            Self::internal_CheckTemplateEscapes_bool_f6cc1(this, forbid_illegal_escapes);
            return PreParser::CloseTemplateLiteral(Self::impl_(this), &raw mut ts, start, &raw const tag);
        }
        Self::Consume(this, Token::kTemplateSpan);
        let mut pos = Self::position(this);
        let mut ts = PreParser::OpenTemplateLiteral(Self::impl_(this), pos);
        let mut is_valid = Self::internal_CheckTemplateEscapes_bool_f6cc1(this, forbid_illegal_escapes);
        let mut next: Token_Value = 0;
        // If we open with a kTemplateSpan, we must scan the subsequent expression,
        // and repeat if the following token is a kTemplateSpan as well (in this
        // case, representing a TemplateMiddle).
        let mut arguments_count: i32 = 1; // For `template_object`
        loop {
            next = Self::peek(this);
            let expr_pos = Self::peek_position(this);
            Self::internal_ParseExpression_95c4e(this);
            arguments_count = arguments_count.wrapping_add(1);
            // receiver
            if tagged && arguments_count.wrapping_add(1) > Code::kMaxArguments {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                    Self::impl_(this) as *mut Self,
                    Scanner_Location::new_i32(expr_pos, Self::peek_position(this)),
                    message_template::kTooManyArguments,
                );
                return PreParser::FailureExpression();
            }
            if Self::peek(this) != Token::kRightBrace {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                    Self::impl_(this) as *mut Self,
                    Scanner_Location::new_i32(expr_pos, Self::peek_position(this)),
                    message_template::kUnterminatedTemplateExpr,
                );
                return PreParser::FailureExpression();
            }
            // If we didn't die parsing that expression, our next token should be a
            // kTemplateSpan or kTemplateTail.
            next = Scanner::ScanTemplateContinuation(Self::scanner(this));
            Self::Next(this);
            pos = Self::position(this);
            is_valid = Self::internal_CheckTemplateEscapes_bool_f6cc1(this, forbid_illegal_escapes);
            if next != Token::kTemplateSpan {
                break;
            }
        }
        // Once we've reached a kTemplateTail, we can close the TemplateLiteral.
        PreParser::CloseTemplateLiteral(Self::impl_(this), &raw mut ts, start, &raw const tag)
    }

    pub unsafe fn RewriteInvalidReferenceExpression_PreParserExpression(
        this: *mut Self,
        mut expression: PreParserExpression,
        beg_pos: i32,
        end_pos: i32,
        message: MessageTemplate,
        early_error: bool,
    ) -> PreParserExpression {
        if PreParser::IsIdentifier(expression) {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                this,
                Scanner_Location::new_i32(beg_pos, end_pos),
                message_template::kStrictEvalArguments,
            );
            return PreParser::FailureExpression();
        }
        if (*PreParserExpression::op_arrow(&raw mut expression)).IsCall()
            && !(*PreParserExpression::AsCall(PreParserExpression::op_arrow(&raw mut expression))).is_tagged_template()
            && !early_error
            && is_sloppy(Self::language_mode(this))
        {
            ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordPatternError_Location_ref_MessageTemplate_8427c(Self::expression_scope(this), &Scanner_Location::new_i32(beg_pos, end_pos), message_template::kInvalidDestructuringTarget);
            // If it is a call, make it a runtime error for legacy web compatibility.
            // Bug: https://bugs.chromium.org/p/v8/issues/detail?id=4480
            // Rewrite `expr' to `expr[throw ReferenceError]'.
            PreParser::CountUsage(Self::impl_(this), Isolate::kAssigmentExpressionLHSIsCallInSloppy);
            let error = PreParser::NewThrowReferenceError(Self::impl_(this), message, beg_pos);
            return PreParserFactory::NewProperty(Self::factory(this), &raw const expression, error, beg_pos, false);
        }
        // Tagged templates and other modern language features (which pass early_error
        // = true) are exempt from the web compatibility hack. Throw a regular early
        // error.
        Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
            this,
            Scanner_Location::new_i32(beg_pos, end_pos),
            message,
        );
        PreParser::FailureExpression()
    }

    pub unsafe fn ClassifyParameter_PreParserIdentifier(
        this: *mut Self,
        parameter: PreParserIdentifier,
        begin: i32,
        end: i32,
    ) {
        if PreParser::IsEvalOrArguments(Self::impl_(this), parameter) {
            ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordStrictModeParameterError_Location_ref_MessageTemplate_a042c(Self::expression_scope(this), &Scanner_Location::new_i32(begin, end), message_template::kStrictEvalArguments);
        }
    }

    pub unsafe fn ClassifyArrowParameter_AccumulationScope_ParserTypes_PreParser_ptr(
        this: *mut Self,
        accumulation_scope: *mut AccumulationScope<ParserTypes_PreParser, PreParser>,
        position: i32,
        mut parameter: PreParserExpression,
    ) {
        if (*PreParserExpression::op_arrow(&raw mut parameter)).is_parenthesized()
            || !(PreParser::IsIdentifier(parameter)
                || (*PreParserExpression::op_arrow(&raw mut parameter)).IsPattern()
                || (*PreParserExpression::op_arrow(&raw mut parameter)).IsAssignment())
        {
            AccumulationScope::<ParserTypes_PreParser, PreParser>::internal_ValidateExpression_b4c90(
                accumulation_scope,
            );
            ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordDeclarationError_Location_ref_MessageTemplate_b65f4(Self::expression_scope(this), &Scanner_Location::new_i32(position, Self::end_position(this)), message_template::kInvalidDestructuringTarget);
            return;
        }
        AccumulationScope::<ParserTypes_PreParser, PreParser>::Accumulate(accumulation_scope);
        if PreParser::IsIdentifier(parameter) {
            Self::ClassifyParameter_PreParserIdentifier(
                this,
                PreParser::AsIdentifier(parameter),
                position,
                Self::end_position(this),
            );
        } else {
            ExpressionScope::<ParserTypes_PreParser, PreParser>::RecordNonSimpleParameter(Self::expression_scope(this));
        }
    }

    pub unsafe fn IsValidReferenceExpression_PreParserExpression(
        this: *mut Self,
        mut expression: PreParserExpression,
    ) -> bool {
        Self::IsAssignableIdentifier_PreParserExpression(this, expression)
            || (*PreParserExpression::op_arrow(&raw mut expression)).IsProperty()
    }

    pub unsafe fn ParsePossibleDestructuringSubPattern_AccumulationScope_ParserTypes_PreParser_ptr(
        this: *mut Self,
        scope: *mut AccumulationScope<ParserTypes_PreParser, PreParser>,
    ) -> PreParserExpression {
        if !scope.is_null() {
            AccumulationScope::<ParserTypes_PreParser, PreParser>::Accumulate(scope);
        }
        let begin = Self::peek_position(this);
        let _accept_in_scope = rt::scoped(ParserBase_PreParser_AcceptINScope::new(this, true));
        let variable_index =
            ExpressionScope::<ParserTypes_PreParser, PreParser>::variable_list_length(Self::expression_scope(this));
        let mut result = Self::internal_ParseAssignmentExpressionCoverGrammar_52a68(this);
        // Parenthesized identifiers and property references are allowed as part of
        // a larger assignment pattern, even though parenthesized patterns
        // themselves are not allowed, e.g., "[(x)] = []". Only accumulate
        // assignment pattern errors if the parsed expression is more complex.
        if PreParser::IsIdentifier(result) {
            if (*PreParserExpression::op_arrow(&raw mut result)).is_parenthesized() {
                ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordDeclarationError_Location_ref_MessageTemplate_b65f4(Self::expression_scope(this), &Scanner_Location::new_i32(begin, Self::end_position(this)), message_template::kInvalidDestructuringTarget);
            }
            if !Self::IsAssignableIdentifier_PreParserExpression(this, result) {
                ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordPatternError_Location_ref_MessageTemplate_8427c(Self::expression_scope(this), &Scanner_Location::new_i32(begin, Self::end_position(this)), message_template::kStrictEvalArguments);
            }
            let identifier = PreParser::AsIdentifier(result);
            Self::ClassifyParameter_PreParserIdentifier(this, identifier, begin, Self::end_position(this));
        } else if (*PreParserExpression::op_arrow(&raw mut result)).IsProperty() {
            ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordDeclarationError_Location_ref_MessageTemplate_b65f4(Self::expression_scope(this), &Scanner_Location::new_i32(begin, Self::end_position(this)), message_template::kInvalidPropertyBindingPattern);
            if !scope.is_null() {
                AccumulationScope::<ParserTypes_PreParser, PreParser>::internal_ValidateExpression_b4c90(scope);
            }
            ExpressionScope::<ParserTypes_PreParser, PreParser>::DiscardVariablesSince::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(Self::expression_scope(this), variable_index);
        } else if (*PreParserExpression::op_arrow(&raw mut result)).is_parenthesized()
            || (!(*PreParserExpression::op_arrow(&raw mut result)).IsPattern()
                && !(*PreParserExpression::op_arrow(&raw mut result)).IsAssignment())
        {
            if !scope.is_null() {
                AccumulationScope::<ParserTypes_PreParser, PreParser>::internal_ValidateExpression_b4c90(scope);
            }
            ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_RecordPatternError_Location_ref_MessageTemplate_8427c(Self::expression_scope(this), &Scanner_Location::new_i32(begin, Self::end_position(this)), message_template::kInvalidDestructuringTarget);
        }
        result
    }

    pub unsafe fn internal_ParseV8Intrinsic_27811(this: *mut Self) -> PreParserExpression {
        // CallRuntime ::
        //   '%' Identifier Arguments

        let pos = Self::peek_position(this);
        Self::Consume(this, Token::kMod);
        // Allow "eval" or "arguments" for backward compatibility.
        let name = Self::internal_ParseIdentifier_1f513(this);
        if Self::peek(this) != Token::kLeftParen {
            Self::internal_ReportUnexpectedToken_Value_f2977(Self::impl_(this) as *mut Self, Self::peek(this));
            return PreParser::FailureExpression();
        }
        let mut has_spread = false;
        let mut args = PreParserExpressionList::new(Self::pointer_buffer(this));
        Self::ParseArguments(this, &raw mut args, &raw mut has_spread, kCertainlyNotArrowHead);
        if has_spread {
            Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                this,
                Scanner_Location::new_i32(pos, Self::position(this)),
                message_template::kIntrinsicWithSpread,
            );
            return PreParser::FailureExpression();
        }
        PreParser::NewV8Intrinsic(Self::impl_(this), &raw const name, &raw const args, pos)
    }

    #[inline(always)]
    pub unsafe fn ParseStatementList(this: *mut Self, body: *mut PreParserScopedStatementList, end_token: Token_Value) {
        // StatementList ::
        //   (StatementListItem)* <end_token>
        while Self::peek(this) == Token::kString {
            let mut use_strict = false;
            let token_loc = *Scanner::peek_location(Self::scanner(this));
            if Scanner::NextLiteralExactlyEquals_11(Self::scanner(this), c"use strict".as_ptr() as *const [i8; 11]) {
                use_strict = true;
            }
            let mut stat = Self::internal_ParseStatementListItem_c9402(this);
            if PreParser::IsNull_PreParserStatement(stat) {
                return;
            }
            if !PreParser::IsStringLiteral(Self::impl_(this), stat) {
                break;
            }
            if use_strict {
                // Directive "use strict" (ES5 14.1).
                Self::internal_RaiseLanguageMode_LanguageMode_8cb20(this, language_mode::kStrict);
                if !Scope::HasSimpleParameters(Self::scope(this)) {
                    // TC39 deemed "use strict" directives to be an error when occurring
                    // in the body of a function with non-simple parameter list, on
                    // 29/7/2015. See:
                    // https://github.com/tc39/notes/blob/main/meetings/2015-07/july-29.md#conclusionresolution
                    Self::internal_ReportMessageAt_Location_MessageTemplate_i8_array_ref_1246_6ef97::<11>(
                        Self::impl_(this) as *mut Self,
                        token_loc,
                        message_template::kIllegalLanguageModeDirective,
                        c"use strict".as_ptr() as *const [i8; 11],
                    );
                    return;
                }
            } else {
                // Possibly an unknown directive.
                // Should not change mode, but will increment usage counters
                // as appropriate. Ditto usages below.
                Self::internal_RaiseLanguageMode_LanguageMode_8cb20(this, language_mode::kSloppy);
            }
        }
        while Self::peek(this) != end_token {
            let mut stat = Self::internal_ParseStatementListItem_c9402(this);
            if PreParser::IsNull_PreParserStatement(stat) {
                return;
            }
            if PreParserStatement::IsEmptyStatement(PreParserStatement::op_arrow(&raw mut stat)) {}
        }
    }

    pub unsafe fn internal_ParseStatementListItem_c9402(this: *mut Self) -> PreParserStatement {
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
            Token::kFunction => {
                return Self::internal_ParseHoistableDeclaration_ZoneList_const_AstRawString_ptr_ptr_bool_6e883(
                    this,
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    false,
                );
            }
            Token::kClass => {
                Self::Consume(this, Token::kClass);
                return Self::internal_ParseClassDeclaration_ZoneList_const_AstRawString_ptr_ptr_bool_e9cc9(
                    this,
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    false,
                );
            }
            Token::kVar | Token::kConst => {
                return Self::internal_ParseVariableStatement_VariableDeclarationContext_ZoneList_const_AstRa_788a3(
                    this,
                    kStatementListItem,
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                );
            }
            Token::kLet => {
                if Self::IsNextLetKeyword(this) {
                    return Self::internal_ParseVariableStatement_VariableDeclarationContext_ZoneList_const_AstRa_788a3(
                        this,
                        kStatementListItem,
                        std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    );
                }
            }
            Token::kUsing => 'switch: {
                if !Self::is_using_allowed(this) {
                    break 'switch;
                }
                if !Scanner::HasLineTerminatorAfterNext(Self::scanner(this))
                    && Token::IsAnyIdentifier(Self::PeekAhead(this))
                {
                    return Self::internal_ParseVariableStatement_VariableDeclarationContext_ZoneList_const_AstRa_788a3(
                        this,
                        kStatementListItem,
                        std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    );
                }
            }
            Token::kAwait => 'switch: {
                if !Self::is_await_allowed(this) {
                    break 'switch;
                }
                if !Self::is_using_allowed(this) {
                    break 'switch;
                }
                if !Scanner::HasLineTerminatorAfterNext(Self::scanner(this))
                    && Self::PeekAhead(this) == Token::kUsing
                    && !Scanner::HasLineTerminatorAfterNextNext(Self::scanner(this))
                    && Token::IsAnyIdentifier(Self::PeekAheadAhead(this))
                {
                    return Self::internal_ParseVariableStatement_VariableDeclarationContext_ZoneList_const_AstRa_788a3(
                        this,
                        kStatementListItem,
                        std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    );
                }
            }
            Token::kAsync => {
                if Self::PeekAhead(this) == Token::kFunction
                    && !Scanner::HasLineTerminatorAfterNext(Self::scanner(this))
                {
                    Self::Consume(this, Token::kAsync);
                    return Self::internal_ParseAsyncFunctionDeclaration_ZoneList_const_AstRawString_ptr_ptr_bool_f4c48(
                        this,
                        std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                        false,
                    );
                }
            }
            _ => {}
        }
        Self::internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_02c66(
            this,
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            kAllowLabelledFunctionStatement,
        )
    }

    pub unsafe fn internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_02c66(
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
        let on_1 = Self::peek(this);
        match on_1 {
            Token::kLeftBrace => Self::internal_ParseBlock_ZoneList_const_AstRawString_ptr_ptr_59806(this, labels).base,
            Token::kSemicolon => {
                Self::Next(this);
                PreParserFactory::EmptyStatement(Self::factory(this))
            }
            Token::kIf => Self::internal_ParseIfStatement_ZoneList_const_AstRawString_ptr_ptr_f0c7a(this, labels),
            Token::kDo => Self::internal_ParseDoWhileStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_7312b(
                this, labels, own_labels,
            ),
            Token::kWhile => Self::internal_ParseWhileStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_6c709(
                this, labels, own_labels,
            ),
            Token::kFor => {
                if Self::is_await_allowed(this) && Self::PeekAhead(this) == Token::kAwait {
                    return Self::internal_ParseForAwaitStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_5d373(
                        this, labels, own_labels,
                    );
                }
                Self::internal_ParseForStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_bd079(
                    this, labels, own_labels,
                )
            }
            Token::kContinue => Self::internal_ParseContinueStatement_40b53(this),
            Token::kBreak => Self::internal_ParseBreakStatement_ZoneList_const_AstRawString_ptr_ptr_b5e2f(this, labels),
            Token::kReturn => Self::internal_ParseReturnStatement_76508(this),
            Token::kThrow => Self::internal_ParseThrowStatement_9a48e(this),
            Token::kTry => {
                // It is somewhat complicated to have labels on try-statements.
                // When breaking out of a try-finally statement, one must take
                // great care not to treat it as a fall-through. It is much easier
                // just to wrap the entire try-statement in a statement block and
                // put the labels there.
                if labels.is_null() {
                    return Self::internal_ParseTryStatement_ef63e(this);
                }
                let result = PreParserFactory::NewBlock_bool_bool(Self::factory(this), false, true);
                rt::local!(target, ParserBase_Target<PreParser, PreParserStatement>);
                ParserBase_Target::<PreParser, PreParserStatement>::ctor::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    ParserTypes_PreParser,
                    PreParserFormalParameters,
                >(
                    target,
                    this,
                    result.base,
                    labels,
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                    TARGET_FOR_NAMED_ONLY,
                );
                let _target = rt::guard(target);
                Self::internal_ParseTryStatement_ef63e(this);
                result.base
            }
            Token::kWith => Self::internal_ParseWithStatement_ZoneList_const_AstRawString_ptr_ptr_0a3de(this, labels),
            Token::kSwitch => {
                Self::internal_ParseSwitchStatement_ZoneList_const_AstRawString_ptr_ptr_c1f84(this, labels)
            }
            Token::kFunction => {
                // FunctionDeclaration only allowed as a StatementListItem, not in
                // an arbitrary Statement position. Exceptions such as
                // https://tc39.es/ecma262/#sec-functiondeclarations-in-ifstatement-statement-clauses
                // are handled by calling ParseScopedStatement rather than
                // ParseStatement directly.
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                    Self::impl_(this) as *mut Self,
                    *Scanner::peek_location(Self::scanner(this)),
                    if is_strict(Self::language_mode(this)) {
                        message_template::kStrictFunction
                    } else {
                        message_template::kSloppyFunction
                    },
                );
                PreParser::NullStatement()
            }
            Token::kDebugger => Self::internal_ParseDebuggerStatement_cd1e2(this),
            Token::kVar => Self::internal_ParseVariableStatement_VariableDeclarationContext_ZoneList_const_AstRa_788a3(
                this,
                kStatement,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            ),
            _ => {
                if on_1 == Token::kAsync {
                    if !PreParser::HasCheckedSyntax(Self::impl_(this))
                        && !Scanner::HasLineTerminatorAfterNext(Self::scanner(this))
                        && Self::PeekAhead(this) == Token::kFunction
                    {
                        Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                            Self::impl_(this) as *mut Self,
                            *Scanner::peek_location(Self::scanner(this)),
                            message_template::kAsyncFunctionInSingleStatementContext,
                        );
                        return PreParser::NullStatement();
                    }
                }
                Self::internal_ParseExpressionOrLabelledStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_c368d(
                    this,
                    labels,
                    own_labels,
                    allow_function,
                )
            }
        }
    }

    pub unsafe fn internal_ParseBlock_ZoneList_const_AstRawString_ptr_ptr_Scope_ptr_df405(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        block_scope: *mut Scope,
    ) -> PreParserBlock {
        // Block ::
        //   '{' StatementList '}'

        // Parse the statements and collect escaping labels.
        let mut body = PreParserFactory::NewBlock_bool_bool(Self::factory(this), false, !labels.is_null());
        Self::CheckStackOverflow(this);
        {
            let _block_state =
                rt::scoped(ParserBase_BlockState::<PreParser>::new_Scope_ptr_ptr(&raw mut (*this).scope_, block_scope));
            Scope::set_start_position(Self::scope(this), Self::peek_position(this));
            rt::local!(target, ParserBase_Target<PreParser, PreParserStatement>);
            ParserBase_Target::<PreParser, PreParserStatement>::ctor::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypes_PreParser,
                PreParserFormalParameters,
            >(
                target,
                this,
                body.base,
                labels,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                TARGET_FOR_NAMED_ONLY,
            );
            let _target = rt::guard(target);
            Self::internal_Expect_Value_27928(this, Token::kLeftBrace);
            while Self::peek(this) != Token::kRightBrace {
                let mut stat = Self::internal_ParseStatementListItem_c9402(this);
                if PreParser::IsNull_PreParserStatement(stat) {
                    return body;
                }
                if PreParserStatement::IsEmptyStatement(PreParserStatement::op_arrow(&raw mut stat)) {}
            }
            Self::internal_Expect_Value_27928(this, Token::kRightBrace);
            let end_pos = Self::end_position(this);
            Scope::set_end_position(Self::scope(this), end_pos);
            PreParserBlock::set_scope(
                PreParserBlock::op_arrow(&raw mut body),
                Scope::FinalizeBlockScope(Self::scope(this)),
            );
        }
        body
    }

    pub unsafe fn internal_ParseBlock_ZoneList_const_AstRawString_ptr_ptr_59806(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserBlock {
        Self::internal_ParseBlock_ZoneList_const_AstRawString_ptr_ptr_Scope_ptr_df405(
            this,
            labels,
            Self::NewScope(this, BLOCK_SCOPE),
        )
    }

    pub unsafe fn internal_ParseScopedStatement_ZoneList_const_AstRawString_ptr_ptr_27874(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        if is_strict(Self::language_mode(this)) || Self::peek(this) != Token::kFunction {
            Self::internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_10d7e(
                this,
                labels,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            )
        } else {
            // Make a block around the statement for a lexical binding
            // is introduced by a FunctionDeclaration.
            let _block_state =
                rt::scoped(ParserBase_BlockState::<PreParser>::new(Self::zone(this), &raw mut (*this).scope_));
            Scope::set_start_position(Self::scope(this), (*Scanner::location(Self::scanner(this))).beg_pos);
            let mut block = PreParserFactory::NewBlock(Self::factory(this), 1, false);
            Self::internal_ParseFunctionDeclaration_c3650(this);
            Scope::set_end_position(Self::scope(this), Self::end_position(this));
            PreParserBlock::set_scope(
                PreParserBlock::op_arrow(&raw mut block),
                Scope::FinalizeBlockScope(Self::scope(this)),
            );
            block.base
        }
    }

    pub unsafe fn internal_ParseVariableStatement_VariableDeclarationContext_ZoneList_const_AstRa_788a3(
        this: *mut Self,
        var_context: ParserBase_VariableDeclarationContext,
        names: *mut ZoneList<*const AstRawString>,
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

        let mut parsing_result = ParserBase_DeclarationParsingResult::<PreParser, PreParserExpression>::new();
        let _parsing_result = rt::guard(&raw mut parsing_result);
        Self::internal_ParseVariableDeclarations_VariableDeclarationContext_DeclarationParsingRe_2a7f1(
            this,
            var_context,
            &raw mut parsing_result,
            names,
        );
        Self::internal_ExpectSemicolon_fa540(this);
        PreParser::BuildInitializationBlock(Self::impl_(this), &raw mut parsing_result)
    }

    pub unsafe fn internal_ParseDebuggerStatement_cd1e2(this: *mut Self) -> PreParserStatement {
        // In ECMA-262 'debugger' is defined as a reserved keyword. In some browser
        // contexts this is used as a statement which invokes the debugger as i a
        // break point is present.
        // DebuggerStatement ::
        //   'debugger' ';'

        let pos = Self::peek_position(this);
        Self::Consume(this, Token::kDebugger);
        Self::internal_ExpectSemicolon_fa540(this);
        PreParserFactory::NewDebuggerStatement(Self::factory(this), pos)
    }

    pub unsafe fn internal_ParseExpressionOrLabelledStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_c368d(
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
            Token::kFunction | Token::kLeftBrace => {
                // Always handled by the callers.
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            Token::kClass => {
                Self::internal_ReportUnexpectedToken_Value_f2977(this, Self::Next(this));
                return PreParser::NullStatement();
            }
            Token::kLet => 'switch: {
                let next_next = Self::PeekAhead(this);
                // "let" followed by either "[", "{" or an identifier means a lexical
                // declaration, which should not appear here.
                // However, ASI may insert a line break before an identifier or a brace.
                if next_next != Token::kLeftBracket
                    && ((next_next != Token::kLeftBrace && next_next != Token::kIdentifier)
                        || Scanner::HasLineTerminatorAfterNext((*this).scanner_))
                {
                    break 'switch;
                }
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                    Self::impl_(this) as *mut Self,
                    *Scanner::peek_location(Self::scanner(this)),
                    message_template::kUnexpectedLexicalDeclaration,
                );
                return PreParser::NullStatement();
            }
            _ => {}
        }
        let starts_with_identifier = Self::peek_any_identifier(this);
        let mut expr: PreParserExpression;
        {
            // Effectively inlines ParseExpression, so potential labels can be extracted
            // from expression_scope.
            rt::local!(expression_scope, ExpressionParsingScope<ParserTypes_PreParser, PreParser>);
            ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::ctor_PreParser_ptr(
                expression_scope,
                Self::impl_(this),
                kExpression,
            );
            let _expression_scope = rt::guard(expression_scope);
            let _scope = rt::scoped(ParserBase_PreParser_AcceptINScope::new(this, true));
            expr = Self::internal_ParseExpressionCoverGrammar_73210(this);
            ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::internal_ValidateExpression_0b30a(
                expression_scope,
            );
            if Self::peek(this) == Token::kColon && starts_with_identifier && PreParser::IsIdentifier(expr) {
                // The whole expression was a single identifier, and not, e.g.,
                // something starting with an identifier or a parenthesized identifier.
                let label = (*ScopedList_pair_VariableProxy_ptr_i32::internal_at_i32_c8f19(
                    ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::variable_list(expression_scope),
                    0,
                ))
                .first;
                Self::internal_DeclareLabel_ZoneList_const_AstRawString_ptr_ptr_ptr_ZoneLis_86658(
                    Self::impl_(this) as *mut Self,
                    &raw mut labels,
                    &raw mut own_labels,
                    VariableProxy::raw_name(label),
                );
                // Remove the "ghost" variable that turned out to be a label from the top
                // scope. This way, we don't try to resolve it during the scope
                // processing.
                Scope::DeleteUnresolved(Self::scope(this), label);
                Self::Consume(this, Token::kColon);
                // https://tc39.es/ecma262/#sec-labelled-function-declarations Labelled
                // Function Declarations
                if Self::peek(this) == Token::kFunction
                    && is_sloppy(Self::language_mode(this))
                    && allow_function == kAllowLabelledFunctionStatement
                {
                    return Self::internal_ParseFunctionDeclaration_c3650(this);
                }
                return Self::internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_02c66(
                    this,
                    labels,
                    own_labels,
                    allow_function,
                );
            }
        }
        // We allow a native function declaration if we're parsing the source for an
        // extension. A native function declaration starts with "native function"
        // with no line-terminator between the two words.
        if PreParser::ParsingExtension(Self::impl_(this))
            && Self::peek(this) == Token::kFunction
            && !Scanner::HasLineTerminatorBeforeNext(Self::scanner(this))
            && PreParser::IsNative(Self::impl_(this), &raw const expr)
            && !Scanner::literal_contains_escapes(Self::scanner(this))
        {
            return Self::internal_ParseNativeDeclaration_84562(this);
        }
        // Parsed expression statement, followed by semicolon.
        Self::internal_ExpectSemicolon_fa540(this);
        if (*PreParserExpression::op_arrow(&raw mut expr)).IsFailureExpression() {
            return PreParser::NullStatement();
        }
        PreParserFactory::NewExpressionStatement(Self::factory(this), expr, pos)
    }

    pub unsafe fn internal_ParseIfStatement_ZoneList_const_AstRawString_ptr_ptr_f0c7a(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        // IfStatement ::
        //   'if' '(' Expression ')' Statement ('else' Statement)?

        let pos = Self::peek_position(this);
        Self::Consume(this, Token::kIf);
        Self::internal_Expect_Value_27928(this, Token::kLeftParen);
        let condition = Self::internal_ParseExpression_95c4e(this);
        Self::internal_Expect_Value_27928(this, Token::kRightParen);
        let then_range = rt::room!(PreParserSourceRange);
        let else_range = rt::room!(PreParserSourceRange);
        // Make a copy of {labels} to avoid conflicts with any
        // labels that may be applied to the else clause below.
        let labels_copy: *mut ZoneList<*const AstRawString> = if labels.is_null() {
            labels
        } else {
            Zone::internal_New_T_102_41a51::<ZoneList<*const AstRawString>>(
                Self::zone(this),
                ZoneList::<*const AstRawString>::new_ZoneList_const_AstRawString_ptr_ref(labels, Self::zone(this)),
            )
        };
        let then_statement =
            Self::internal_ParseScopedStatement_ZoneList_const_AstRawString_ptr_ptr_27874(this, labels_copy);
        let else_statement: PreParserStatement = if Self::Check(this, Token::kElse) {
            Self::internal_ParseScopedStatement_ZoneList_const_AstRawString_ptr_ptr_27874(this, labels)
        } else {
            PreParserFactory::EmptyStatement(Self::factory(this))
        };
        let stmt = PreParserFactory::NewIfStatement(
            Self::factory(this),
            &raw const condition,
            then_statement,
            else_statement,
            pos,
            SourceRange::new(),
            SourceRange::new(),
        );
        stmt
    }

    pub unsafe fn internal_ParseContinueStatement_40b53(this: *mut Self) -> PreParserStatement {
        // ContinueStatement ::
        //   'continue' Identifier? ';'

        let pos = Self::peek_position(this);
        Self::Consume(this, Token::kContinue);
        let mut label = PreParser::NullIdentifier();
        let tok = Self::peek(this);
        if !Scanner::HasLineTerminatorBeforeNext(Self::scanner(this)) && !Token::IsAutoSemicolon(tok) {
            // ECMA allows "eval" or "arguments" as labels even in strict mode.
            label = Self::internal_ParseIdentifier_1f513(this);
        }
        let target = Self::LookupContinueTarget_PreParserIdentifier(this, label);
        if PreParser::IsNull_PreParserStatement(target) {
            // Illegal continue statement.
            let mut message = message_template::kIllegalContinue;
            let breakable_target = Self::LookupBreakTarget_PreParserIdentifier(this, label);
            if PreParser::IsNull_PreParserIdentifier(label) {
                message = message_template::kNoIterationStatement;
            } else if PreParser::IsNull_PreParserStatement(breakable_target) {
                message = message_template::kUnknownLabel;
            }
            Self::ReportMessage_PreParserIdentifier(this, message, label);
            return PreParser::NullStatement();
        }
        Self::internal_ExpectSemicolon_fa540(this);
        let stmt = PreParserFactory::NewContinueStatement(Self::factory(this), target, pos, kNoSourcePosition);
        stmt
    }

    pub unsafe fn internal_ParseBreakStatement_ZoneList_const_AstRawString_ptr_ptr_b5e2f(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        // BreakStatement ::
        //   'break' Identifier? ';'

        let pos = Self::peek_position(this);
        Self::Consume(this, Token::kBreak);
        let mut label = PreParser::NullIdentifier();
        let tok = Self::peek(this);
        if !Scanner::HasLineTerminatorBeforeNext(Self::scanner(this)) && !Token::IsAutoSemicolon(tok) {
            // ECMA allows "eval" or "arguments" as labels even in strict mode.
            label = Self::internal_ParseIdentifier_1f513(this);
        }
        // Parse labeled break statements that target themselves into
        // empty statements, e.g. 'l1: l2: l3: break l2;'
        if !PreParser::IsNull_PreParserIdentifier(label)
            && Self::ContainsLabel(
                Self::impl_(this) as *mut Self,
                labels,
                PreParser::GetRawNameFromIdentifier(Self::impl_(this), label),
            )
        {
            Self::internal_ExpectSemicolon_fa540(this);
            return PreParserFactory::EmptyStatement(Self::factory(this));
        }
        let target = Self::LookupBreakTarget_PreParserIdentifier(this, label);
        if PreParser::IsNull_PreParserStatement(target) {
            // Illegal break statement.
            let mut message = message_template::kIllegalBreak;
            if !PreParser::IsNull_PreParserIdentifier(label) {
                message = message_template::kUnknownLabel;
            }
            Self::ReportMessage_PreParserIdentifier(this, message, label);
            return PreParser::NullStatement();
        }
        Self::internal_ExpectSemicolon_fa540(this);
        let stmt = PreParserFactory::NewBreakStatement(Self::factory(this), target, pos, kNoSourcePosition);
        stmt
    }

    pub unsafe fn internal_ParseReturnStatement_76508(this: *mut Self) -> PreParserStatement {
        // ReturnStatement ::
        //   'return' [no line terminator] Expression? ';'

        // Consume the return token. It is necessary to do that before
        // reporting any errors on it, because of the way errors are
        // reported (underlining).
        Self::Consume(this, Token::kReturn);
        let loc = *Scanner::location(Self::scanner(this));
        match Scope::scope_type(Self::GetDeclarationScope(this) as *const Scope) {
            SCRIPT_SCOPE | REPL_MODE_SCOPE | EVAL_SCOPE | MODULE_SCOPE => {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                    Self::impl_(this) as *mut Self,
                    loc,
                    message_template::kIllegalReturn,
                );
                return PreParser::NullStatement();
            }
            BLOCK_SCOPE => {
                // Class static blocks disallow return. They are their own var scopes and
                // have a varblock scope.
                if IsClassStaticInitializerFunction(ParserBase_FunctionState::<PreParser, PreParserStatement>::kind(
                    (*this).function_state_,
                )) {
                    Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                        Self::impl_(this) as *mut Self,
                        loc,
                        message_template::kIllegalReturn,
                    );
                    return PreParser::NullStatement();
                }
            }
            _ => {}
        }
        let tok = Self::peek(this);
        let mut return_value = PreParser::NullExpression();
        if !Scanner::HasLineTerminatorBeforeNext(Self::scanner(this)) && !Token::IsAutoSemicolon(tok) {
            return_value = Self::internal_ParseExpression_95c4e(this);
        }
        Self::internal_ExpectSemicolon_fa540(this);
        let continuation_pos = Self::end_position(this);
        let stmt = Self::BuildReturnStatement_PreParserExpression(this, return_value, loc.beg_pos, continuation_pos);
        stmt
    }

    pub unsafe fn internal_ParseWithStatement_ZoneList_const_AstRawString_ptr_ptr_0a3de(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        // WithStatement ::
        //   'with' '(' Expression ')' Statement

        Self::Consume(this, Token::kWith);
        let pos = Self::position(this);
        if is_strict(Self::language_mode(this)) {
            Self::internal_ReportMessage_MessageTemplate_1241_b27fa(this, message_template::kStrictWith);
            return PreParser::NullStatement();
        }
        PreParser::CountUsage(Self::impl_(this), Isolate::kWithStatement);
        Self::internal_Expect_Value_27928(this, Token::kLeftParen);
        let expr = Self::internal_ParseExpression_95c4e(this);
        Self::internal_Expect_Value_27928(this, Token::kRightParen);
        let with_scope = Self::NewScope(this, WITH_SCOPE);
        let body: PreParserStatement;
        {
            let _block_state =
                rt::scoped(ParserBase_BlockState::<PreParser>::new_Scope_ptr_ptr(&raw mut (*this).scope_, with_scope));
            Scope::set_start_position(with_scope, Self::position(this));
            body = Self::internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_10d7e(
                this,
                labels,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            );
            Scope::set_end_position(with_scope, Self::end_position(this));
        }
        PreParserFactory::NewWithStatement(Self::factory(this), with_scope, &raw const expr, body, pos)
    }

    pub unsafe fn internal_ParseDoWhileStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_7312b(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        // DoStatement ::
        //   'do' Statement 'while' '(' Expression ')' ';'
        let _loop_scope = rt::scoped(ParserBase_FunctionState_LoopScope::<PreParser, PreParserStatement>::new(
            (*this).function_state_,
        ));
        let loop_ = PreParserFactory::NewDoWhileStatement(Self::factory(this), Self::peek_position(this));
        rt::local!(target, ParserBase_Target<PreParser, PreParserStatement>);
        ParserBase_Target::<PreParser, PreParserStatement>::ctor::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            ParserTypes_PreParser,
            PreParserFormalParameters,
        >(target, this, loop_, labels, own_labels, TARGET_FOR_ANONYMOUS);
        let _target = rt::guard(target);
        let body_range = rt::room!(PreParserSourceRange);
        Self::Consume(this, Token::kDo);
        Self::CheckStackOverflow(this);
        let body = Self::internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_10d7e(
            this,
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
        );
        Self::internal_Expect_Value_27928(this, Token::kWhile);
        Self::internal_Expect_Value_27928(this, Token::kLeftParen);
        Self::internal_ParseExpression_95c4e(this);
        Self::internal_Expect_Value_27928(this, Token::kRightParen);
        // Allow do-statements to be terminated with and without
        // semi-colons. This allows code such as 'do;while(0)return' to
        // parse, which would not be the case if we had used the
        // ExpectSemicolon() functionality here.
        Self::Check(this, Token::kSemicolon);
        loop_
    }

    pub unsafe fn internal_ParseWhileStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_6c709(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        // WhileStatement ::
        //   'while' '(' Expression ')' Statement
        let _loop_scope = rt::scoped(ParserBase_FunctionState_LoopScope::<PreParser, PreParserStatement>::new(
            (*this).function_state_,
        ));
        let loop_ = PreParserFactory::NewWhileStatement(Self::factory(this), Self::peek_position(this));
        rt::local!(target, ParserBase_Target<PreParser, PreParserStatement>);
        ParserBase_Target::<PreParser, PreParserStatement>::ctor::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            ParserTypes_PreParser,
            PreParserFormalParameters,
        >(target, this, loop_, labels, own_labels, TARGET_FOR_ANONYMOUS);
        let _target = rt::guard(target);
        let body_range = rt::room!(PreParserSourceRange);
        Self::Consume(this, Token::kWhile);
        Self::internal_Expect_Value_27928(this, Token::kLeftParen);
        Self::internal_ParseExpression_95c4e(this);
        Self::internal_Expect_Value_27928(this, Token::kRightParen);
        let body = Self::internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_10d7e(
            this,
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
        );
        loop_
    }

    pub unsafe fn internal_ParseThrowStatement_9a48e(this: *mut Self) -> PreParserStatement {
        // ThrowStatement ::
        //   'throw' Expression ';'

        Self::Consume(this, Token::kThrow);
        let pos = Self::position(this);
        if Scanner::HasLineTerminatorBeforeNext(Self::scanner(this)) {
            Self::internal_ReportMessage_MessageTemplate_1241_b27fa(this, message_template::kNewlineAfterThrow);
            return PreParser::NullStatement();
        }
        let exception = Self::internal_ParseExpression_95c4e(this);
        Self::internal_ExpectSemicolon_fa540(this);
        let stmt = PreParser::NewThrowStatement(Self::impl_(this), &raw const exception, pos);
        stmt
    }

    pub unsafe fn internal_ParseSwitchStatement_ZoneList_const_AstRawString_ptr_ptr_c1f84(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        // SwitchStatement ::
        //   'switch' '(' Expression ')' '{' CaseClause* '}'
        // CaseClause ::
        //   'case' Expression ':' StatementList
        //   'default' ':' StatementList
        let switch_pos = Self::peek_position(this);
        Self::Consume(this, Token::kSwitch);
        Self::internal_Expect_Value_27928(this, Token::kLeftParen);
        let tag = Self::internal_ParseExpression_95c4e(this);
        Self::internal_Expect_Value_27928(this, Token::kRightParen);
        let switch_statement = PreParserFactory::NewSwitchStatement(Self::factory(this), &raw const tag, switch_pos);
        {
            let _cases_block_state =
                rt::scoped(ParserBase_BlockState::<PreParser>::new(Self::zone(this), &raw mut (*this).scope_));
            Scope::set_start_position(Self::scope(this), Self::peek_position(this));
            Scope::SetNonlinear(Self::scope(this));
            rt::local!(target, ParserBase_Target<PreParser, PreParserStatement>);
            ParserBase_Target::<PreParser, PreParserStatement>::ctor::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                ParserTypes_PreParser,
                PreParserFormalParameters,
            >(
                target,
                this,
                switch_statement,
                labels,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                TARGET_FOR_ANONYMOUS,
            );
            let _target = rt::guard(target);
            let mut default_seen = false;
            Self::internal_Expect_Value_27928(this, Token::kLeftBrace);
            while Self::peek(this) != Token::kRightBrace {
                // An empty label indicates the default case.
                let mut label = PreParser::NullExpression();
                let clause_range = rt::room!(PreParserSourceRange);
                if Self::Check(this, Token::kCase) {
                    label = Self::internal_ParseExpression_95c4e(this);
                } else {
                    Self::internal_Expect_Value_27928(this, Token::kDefault);
                    if default_seen {
                        Self::internal_ReportMessage_MessageTemplate_1241_b27fa(
                            this,
                            message_template::kMultipleDefaultsInSwitch,
                        );
                        return PreParser::NullStatement();
                    }
                    default_seen = true;
                }
                Self::internal_Expect_Value_27928(this, Token::kColon);
                while Self::peek(this) != Token::kCase
                    && Self::peek(this) != Token::kDefault
                    && Self::peek(this) != Token::kRightBrace
                {
                    let mut stat = Self::internal_ParseStatementListItem_c9402(this);
                    if PreParser::IsNull_PreParserStatement(stat) {
                        return stat;
                    }
                    if PreParserStatement::IsEmptyStatement(PreParserStatement::op_arrow(&raw mut stat)) {}
                }
            }
            Self::internal_Expect_Value_27928(this, Token::kRightBrace);
            let end_pos = Self::end_position(this);
            Scope::set_end_position(Self::scope(this), end_pos);
            let switch_scope = Scope::FinalizeBlockScope(Self::scope(this));
            if !switch_scope.is_null() {
                // Switch scopes are nonlinear, so we need to set the initializer position
                // to kMaxInt and force hole initialization for lexical variables to
                // prevent hole checks and TDZ hole initialization from being elided.
                let range_1 = Scope::locals(switch_scope);
                let mut begin_1 = ThreadedListBase_Variable_EmptyBase::base_begin_1acd5(range_1);
                let end_1 = ThreadedListBase_Variable_EmptyBase::end(range_1);
                while !begin_1.op_eq(end_1) {
                    let var = *ThreadedListBase_Variable_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
                    Variable::set_initializer_position(var, kMaxInt);
                    if Variable::initialization_flag(var) == kNeedsInitialization {
                        Variable::ForceHoleInitialization(var, Variable::kHasHoleCheckUseInSameClosureScope);
                    }
                    ThreadedListBase_Variable_EmptyBase_Iterator_::base_op_inc_b3c1c(&raw mut begin_1);
                }
                return PreParser::RewriteSwitchStatement(Self::impl_(this), switch_statement, switch_scope);
            }
            switch_statement
        }
    }

    #[inline(always)]
    pub unsafe fn internal_ParseTryStatement_ef63e(this: *mut Self) -> PreParserStatement {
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

        Self::Consume(this, Token::kTry);
        let pos = Self::position(this);
        let try_block = Self::internal_ParseBlock_ZoneList_const_AstRawString_ptr_ptr_59806(
            this,
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
        );
        let mut catch_info = ParserBase_CatchInfo::<PreParser, PreParserExpression>::new_ParserBase_PreParser_ptr(this);
        if Self::peek(this) != Token::kCatch && Self::peek(this) != Token::kFinally {
            Self::internal_ReportMessage_MessageTemplate_1241_b27fa(this, message_template::kNoCatchOrFinally);
            return PreParser::NullStatement();
        }
        let catch_range = rt::room!(PreParserSourceRange);
        let finally_range = rt::room!(PreParserSourceRange);
        let mut catch_block = PreParser::NullBlock();
        if Self::Check(this, Token::kCatch) {
            let has_binding = Self::Check(this, Token::kLeftParen);
            if has_binding {
                catch_info.scope = Self::NewScope(this, CATCH_SCOPE);
                Scope::set_start_position(catch_info.scope, Self::position(this));
                {
                    let _catch_block_state = rt::scoped(ParserBase_BlockState::<PreParser>::new_Scope_ptr_ptr(
                        &raw mut (*this).scope_,
                        catch_info.scope,
                    ));
                    let catch_statements = PreParserScopedStatementList::new(Self::pointer_buffer(this));
                    // Create a block scope to hold any lexical declarations created
                    // as part of destructuring the catch parameter.
                    {
                        let _catch_variable_block_state = rt::scoped(ParserBase_BlockState::<PreParser>::new(
                            Self::zone(this),
                            &raw mut (*this).scope_,
                        ));
                        Scope::set_start_position(Self::scope(this), Self::peek_position(this));
                        if Self::peek_any_identifier(this) {
                            let identifier = Self::internal_ParseNonRestrictedIdentifier_67a14(this);
                            if Self::has_error(this) {
                                return PreParser::NullStatement();
                            }
                            catch_info.variable =
                                PreParser::DeclareCatchVariableName(Self::impl_(this), catch_info.scope, identifier);
                        } else {
                            catch_info.variable = Scope::DeclareCatchVariableName(
                                catch_info.scope,
                                AstValueFactory::dot_catch_string(Self::ast_value_factory(this)),
                            );
                            let mut declaration_it =
                                ThreadedListBase_Declaration_EmptyBase::end(Scope::declarations(Self::scope(this)));
                            rt::local!(destructuring, VariableDeclarationParsingScope<ParserTypes_PreParser, PreParser>);
                            VariableDeclarationParsingScope::<ParserTypes_PreParser, PreParser>::ctor_PreParser_ptr(
                                destructuring,
                                Self::impl_(this),
                                variable_mode::kLet,
                                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                            );
                            let _destructuring = rt::guard(destructuring);
                            catch_info.pattern = Self::internal_ParseBindingPattern_7388e(this);
                            let initializer_position = Self::end_position(this);
                            let declaration_end =
                                ThreadedListBase_Declaration_EmptyBase::end(Scope::declarations(Self::scope(this)));
                            while !declaration_it.op_eq(declaration_end) {
                                Variable::set_initializer_position(
                                    Declaration::var(ThreadedListBase_Declaration_EmptyBase_Iterator_::op_arrow(
                                        &raw mut declaration_it,
                                    )),
                                    initializer_position,
                                );
                                ThreadedListBase_Declaration_EmptyBase_Iterator_::base_op_inc_7d594(
                                    &raw mut declaration_it,
                                );
                            }
                            if Self::has_error(this) {
                                return PreParser::NullStatement();
                            }
                        }
                        Self::internal_Expect_Value_27928(this, Token::kRightParen);
                        let mut inner_block = Self::internal_ParseBlock_ZoneList_const_AstRawString_ptr_ptr_59806(
                            this,
                            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                        );
                        // Check for `catch(e) { let e; }` and similar errors.
                        if !PreParser::HasCheckedSyntax(Self::impl_(this)) {
                            let inner_scope = (*PreParserBlock::op_arrow(&raw mut inner_block)).scope();
                            if !inner_scope.is_null() {
                                let mut conflict: *const AstRawString = std::ptr::null::<AstRawString>();
                                if PreParser::IsNull_PreParserExpression(catch_info.pattern) {
                                    let name = Variable::raw_name(catch_info.variable);
                                    if !Scope::LookupLocal(inner_scope, name).is_null() {
                                        conflict = name;
                                    }
                                } else {
                                    conflict = Scope::FindVariableDeclaredIn(
                                        inner_scope,
                                        Self::scope(this),
                                        variable_mode::kVar,
                                    );
                                }
                                if !conflict.is_null() {
                                    PreParser::ReportVarRedeclarationIn(Self::impl_(this), conflict, inner_scope);
                                }
                            }
                        }
                        Scope::set_end_position(Self::scope(this), Self::end_position(this));
                        catch_block = PreParserFactory::NewBlock_bool_PreParserScopedStatementList_ref(
                            Self::factory(this),
                            false,
                            catch_statements,
                        );
                        PreParserBlock::set_scope(
                            PreParserBlock::op_arrow(&raw mut catch_block),
                            Scope::FinalizeBlockScope(Self::scope(this)),
                        );
                    }
                }
                Scope::set_end_position(catch_info.scope, Self::end_position(this));
            } else {
                catch_block = Self::internal_ParseBlock_ZoneList_const_AstRawString_ptr_ptr_59806(
                    this,
                    std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                );
            }
        }
        let mut finally_block = PreParser::NullBlock();
        if Self::Check(this, Token::kFinally) {
            finally_block = Self::internal_ParseBlock_ZoneList_const_AstRawString_ptr_ptr_59806(
                this,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            );
        }
        if Self::has_error(this) {
            return PreParser::NullStatement();
        }
        PreParser::RewriteTryStatement(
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

    pub unsafe fn internal_ParseForStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_bd079(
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
        let _loop_scope = rt::scoped(ParserBase_FunctionState_LoopScope::<PreParser, PreParserStatement>::new(
            (*this).function_state_,
        ));
        let stmt_pos = Self::peek_position(this);
        let mut for_info = ParserBase_ForInfo::<PreParser, PreParserExpression>::new::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            ParserTypes_PreParser,
            PreParserFormalParameters,
            PreParserStatement,
        >(this);
        let _for_info = rt::guard(&raw mut for_info);
        Self::Consume(this, Token::kFor);
        Self::internal_Expect_Value_27928(this, Token::kLeftParen);
        let starts_with_let = Self::peek(this) == Token::kLet;
        let starts_with_using_or_await_using_keyword = Self::IfStartsWithUsingOrAwaitUsingKeyword(this);
        if Self::peek(this) == Token::kConst
            || (starts_with_let && Self::IsNextLetKeyword(this))
            || starts_with_using_or_await_using_keyword
        {
            // The initializer contains lexical declarations,
            // so create an in-between scope.
            let _for_state =
                rt::scoped(ParserBase_BlockState::<PreParser>::new(Self::zone(this), &raw mut (*this).scope_));
            Scope::set_start_position(Self::scope(this), Self::position(this));
            // Also record whether inner functions or evals are found inside
            // this loop, as this information is used to simplify the desugaring
            // if none are found.
            let _recording_scope = rt::scoped(ParserBase_FunctionState_FunctionOrEvalRecordingScope::<
                PreParser,
                PreParserStatement,
            >::new((*this).function_state_));
            // Create an inner block scope which will be the parent scope of scopes
            // possibly created by ParseVariableDeclarations.
            let inner_block_scope = Self::NewScope(this, BLOCK_SCOPE);
            Scope::set_start_position(inner_block_scope, Self::end_position(this));
            {
                let _inner_state = rt::scoped(ParserBase_BlockState::<PreParser>::new_Scope_ptr_ptr(
                    &raw mut (*this).scope_,
                    inner_block_scope,
                ));
                Self::internal_ParseVariableDeclarations_VariableDeclarationContext_DeclarationParsingRe_2a7f1(
                    this,
                    kForStatement,
                    &raw mut for_info.parsing_result,
                    &raw mut for_info.bound_names,
                );
            }
            for_info.position = Self::position(this);
            if Self::CheckInOrOf(this, &raw mut for_info.mode) {
                Scope::set_is_hidden(Self::scope(this));
                if starts_with_using_or_await_using_keyword && for_info.mode == ForEachStatement::ENUMERATE {
                    Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                        Self::impl_(this) as *mut Self,
                        *Scanner::location(Self::scanner(this)),
                        message_template::kInvalidUsingInForInLoop,
                    );
                }
                return Self::internal_ParseForEachStatementWithDeclarations_i32_ForInfo_ptr_ZoneList_const_AstRawString_ptr_1bb73(this, stmt_pos, &raw mut for_info, labels, own_labels, inner_block_scope);
            }
            Self::internal_Expect_Value_27928(this, Token::kSemicolon);
            // Parse the remaining code in the inner block scope since the declaration
            // above was parsed there. We'll finalize the unnecessary outer block scope
            // after parsing the rest of the loop.
            let result: PreParserStatement = {
                let _inner_state_2 = rt::scoped(ParserBase_BlockState::<PreParser>::new_Scope_ptr_ptr(
                    &raw mut (*this).scope_,
                    inner_block_scope,
                ));
                let mut init = PreParser::BuildInitializationBlock(Self::impl_(this), &raw mut for_info.parsing_result);
                Self::ParseStandardForLoopWithLexicalDeclarations_PreParserStatement(
                    this,
                    stmt_pos,
                    init,
                    &raw mut for_info,
                    labels,
                    own_labels,
                )
            };
            Scope::FinalizeBlockScope(Self::scope(this));
            return result;
        }
        let mut init = PreParser::NullStatement();
        if Self::peek(this) == Token::kVar {
            Self::internal_ParseVariableDeclarations_VariableDeclarationContext_DeclarationParsingRe_2a7f1(
                this,
                kForStatement,
                &raw mut for_info.parsing_result,
                &raw mut for_info.bound_names,
            );
            for_info.position = Self::position(this);
            if Self::CheckInOrOf(this, &raw mut for_info.mode) {
                return Self::internal_ParseForEachStatementWithDeclarations_i32_ForInfo_ptr_ZoneList_const_AstRawString_ptr_1bb73(this, stmt_pos, &raw mut for_info, labels, own_labels, Self::scope(this));
            }
            init = PreParser::BuildInitializationBlock(Self::impl_(this), &raw mut for_info.parsing_result);
        } else if Self::peek(this) != Token::kSemicolon {
            // The initializer does not contain declarations.
            let next_loc = *Scanner::peek_location(Self::scanner(this));
            let lhs_beg_pos = next_loc.beg_pos;
            let lhs_end_pos: i32;
            let is_for_each: bool;
            let mut expression: PreParserExpression;
            {
                rt::local!(parsing_scope, ExpressionParsingScope<ParserTypes_PreParser, PreParser>);
                ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::ctor_PreParser_ptr(
                    parsing_scope,
                    Self::impl_(this),
                    kExpression,
                );
                let _parsing_scope = rt::guard(parsing_scope);
                let _scope = rt::scoped(ParserBase_PreParser_AcceptINScope::new(this, false));
                expression = Self::internal_ParseExpressionCoverGrammar_73210(this);
                // `for (async of` is disallowed but `for (async.x of` is allowed, so
                // check if the token is kAsync after parsing the expression.
                let expression_is_async =
                    PreParser::IsIdentifier(expression) && Scanner::current_token(Self::scanner(this)) == Token::kAsync;
                // Initializer is reference followed by in/of.
                lhs_end_pos = Self::end_position(this);
                is_for_each = Self::CheckInOrOf(this, &raw mut for_info.mode);
                if is_for_each {
                    if (starts_with_let || expression_is_async) && for_info.mode == ForEachStatement::ITERATE {
                        Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                            Self::impl_(this) as *mut Self,
                            next_loc,
                            if starts_with_let { message_template::kForOfLet } else { message_template::kForOfAsync },
                        );
                        return PreParser::NullStatement();
                    }
                    if (*PreParserExpression::op_arrow(&raw mut expression)).IsPattern() {
                        ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::ValidatePattern_PreParserExpression(
                            parsing_scope,
                            expression,
                            lhs_beg_pos,
                            lhs_end_pos,
                            0,
                        );
                    } else {
                        expression = ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::ValidateAndRewriteReference_PreParserExpression(parsing_scope, expression, lhs_beg_pos, lhs_end_pos);
                    }
                } else {
                    ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::internal_ValidateExpression_0b30a(
                        parsing_scope,
                    );
                }
            }
            if is_for_each {
                return Self::ParseForEachStatementWithoutDeclarations_PreParserExpression(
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
            init = PreParserFactory::NewExpressionStatement(Self::factory(this), expression, lhs_beg_pos);
        }
        Self::internal_Expect_Value_27928(this, Token::kSemicolon);
        // Standard 'for' loop, we have parsed the initializer at this point.
        let mut cond = PreParser::NullExpression();
        let mut next = PreParser::NullStatement();
        let mut body = PreParser::NullStatement();
        let loop_ = Self::ParseStandardForLoop_PreParserExpression_ptr(
            this,
            stmt_pos,
            labels,
            own_labels,
            &raw mut cond,
            &raw mut next,
            &raw mut body,
        );
        if Self::has_error(this) {
            return PreParser::NullStatement();
        }
        loop_
    }

    pub unsafe fn internal_ParseForEachStatementWithDeclarations_i32_ForInfo_ptr_ZoneList_const_AstRawString_ptr_1bb73(
        this: *mut Self,
        stmt_pos: i32,
        for_info: *mut ParserBase_ForInfo<PreParser, PreParserExpression>,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
        inner_block_scope: *mut Scope,
    ) -> PreParserStatement {
        // Just one declaration followed by in/of.
        if __Cr_vector_Declaration_18c0f::size(&raw const (*for_info).parsing_result.declarations) != 1 {
            Self::internal_ReportMessageAt_const_i8_ptr_Location_MessageTemplate_i8_ptr_ref_1246_77bda(
                Self::impl_(this) as *mut Self,
                (*for_info).parsing_result.bindings_loc,
                message_template::kForInOfLoopMultiBindings,
                ForEachStatement::VisitModeString((*for_info).mode),
            );
            return PreParser::NullStatement();
        }
        if (*for_info).parsing_result.first_initializer_loc.IsValid()
            && (is_strict(Self::language_mode(this))
                || (*for_info).mode == ForEachStatement::ITERATE
                || IsLexicalVariableMode((*for_info).parsing_result.descriptor.mode)
                || !PreParser::IsIdentifier(
                    (*__Cr_vector_Declaration_18c0f::op_index(&raw mut (*for_info).parsing_result.declarations, 0))
                        .pattern,
                ))
        {
            Self::internal_ReportMessageAt_const_i8_ptr_Location_MessageTemplate_i8_ptr_ref_1246_77bda(
                Self::impl_(this) as *mut Self,
                (*for_info).parsing_result.first_initializer_loc,
                message_template::kForInOfLoopInitializer,
                ForEachStatement::VisitModeString((*for_info).mode),
            );
            return PreParser::NullStatement();
        }
        let mut init_block = PreParser::RewriteForVarInLegacy(Self::impl_(this), for_info);
        let loop_ = PreParserFactory::NewForEachStatement(Self::factory(this), (*for_info).mode, stmt_pos);
        rt::local!(target, ParserBase_Target<PreParser, PreParserStatement>);
        ParserBase_Target::<PreParser, PreParserStatement>::ctor::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            ParserTypes_PreParser,
            PreParserFormalParameters,
        >(target, this, loop_, labels, own_labels, TARGET_FOR_ANONYMOUS);
        let _target = rt::guard(target);
        let enumerable_block_scope = Self::NewScope(this, BLOCK_SCOPE);
        Scope::set_start_position(enumerable_block_scope, Self::position(this));
        Scope::set_is_hidden(enumerable_block_scope);
        let enumerable: PreParserExpression = {
            let _block_state = rt::scoped(ParserBase_BlockState::<PreParser>::new_Scope_ptr_ptr(
                &raw mut (*this).scope_,
                enumerable_block_scope,
            ));
            if (*for_info).mode == ForEachStatement::ITERATE {
                Self::internal_ParseAssignmentExpression_cf0e1(this)
            } else {
                Self::internal_ParseExpression_95c4e(this)
            }
        };
        Scope::set_end_position(enumerable_block_scope, Self::end_position(this));
        Self::internal_Expect_Value_27928(this, Token::kRightParen);
        let mut body_block = PreParser::NullBlock();
        {
            let _block_state_2 = rt::scoped(ParserBase_BlockState::<PreParser>::new_Scope_ptr_ptr(
                &raw mut (*this).scope_,
                inner_block_scope,
            ));
            let body_range = rt::room!(PreParserSourceRange);
            let body = Self::internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_10d7e(
                this,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            );
            if IsLexicalVariableMode((*for_info).parsing_result.descriptor.mode) {
                Scope::set_end_position(Self::scope(this), Self::end_position(this));
                PreParserBlock::set_scope(
                    PreParserBlock::op_arrow(&raw mut body_block),
                    Scope::FinalizeBlockScope(Self::scope(this)),
                );
            }
        }
        init_block = PreParser::CreateForEachStatementTDZ(Self::impl_(this), init_block, for_info);
        // Parsed for-in loop w/ variable declarations.
        if !PreParser::IsNull_PreParserBlock(init_block) {
            if IsLexicalVariableMode((*for_info).parsing_result.descriptor.mode) {
                Scope::set_end_position(Self::scope(this), Self::end_position(this));
                PreParserBlock::set_scope(
                    PreParserBlock::op_arrow(&raw mut init_block),
                    Scope::FinalizeBlockScope(Self::scope(this)),
                );
            }
            return init_block.base;
        }
        loop_
    }

    pub unsafe fn ParseForEachStatementWithoutDeclarations_PreParserExpression(
        this: *mut Self,
        stmt_pos: i32,
        expression: PreParserExpression,
        lhs_beg_pos: i32,
        lhs_end_pos: i32,
        for_info: *mut ParserBase_ForInfo<PreParser, PreParserExpression>,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        let loop_ = PreParserFactory::NewForEachStatement(Self::factory(this), (*for_info).mode, stmt_pos);
        rt::local!(target, ParserBase_Target<PreParser, PreParserStatement>);
        ParserBase_Target::<PreParser, PreParserStatement>::ctor::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            ParserTypes_PreParser,
            PreParserFormalParameters,
        >(target, this, loop_, labels, own_labels, TARGET_FOR_ANONYMOUS);
        let _target = rt::guard(target);
        let enumerable: PreParserExpression = if (*for_info).mode == ForEachStatement::ITERATE {
            Self::internal_ParseAssignmentExpression_cf0e1(this)
        } else {
            Self::internal_ParseExpression_95c4e(this)
        };
        Self::internal_Expect_Value_27928(this, Token::kRightParen);
        let body_range = rt::room!(PreParserSourceRange);
        let body = Self::internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_10d7e(
            this,
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
        );
        if Self::has_error(this) {
            return PreParser::NullStatement();
        }
        loop_
    }

    pub unsafe fn ParseStandardForLoopWithLexicalDeclarations_PreParserStatement(
        this: *mut Self,
        stmt_pos: i32,
        init: PreParserStatement,
        for_info: *mut ParserBase_ForInfo<PreParser, PreParserExpression>,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        // The condition and the next statement of the for loop must be parsed
        // in a new scope when desugaring per-iteration let bindings.
        let is_let_with_bound_names = (*for_info).parsing_result.descriptor.mode == variable_mode::kLet
            && ZoneList::<*const AstRawString>::length(&raw const (*for_info).bound_names) > 0;
        let mut inner_scope: *mut Scope = std::ptr::null_mut::<Scope>();
        let mut cond = PreParser::NullExpression();
        let mut next = PreParser::NullStatement();
        let mut body = PreParser::NullStatement();
        let loop_: PreParserStatement;
        {
            let mut block_state = __Cr_optional_BlockState_32e4b::__Cr_new_5e35f();
            let _block_state = rt::guard(&raw mut block_state);
            if is_let_with_bound_names {
                inner_scope = Self::NewScope(this, BLOCK_SCOPE);
                __Cr_optional_BlockState_32e4b::emplace_Scope_ptr_ptr_ref(
                    &raw mut block_state,
                    &mut &raw mut (*this).scope_,
                    &raw mut inner_scope,
                );
                Scope::set_start_position(Self::scope(this), (*Scanner::location(Self::scanner(this))).beg_pos);
            }
            loop_ = Self::ParseStandardForLoop_PreParserExpression_ptr(
                this,
                stmt_pos,
                labels,
                own_labels,
                &raw mut cond,
                &raw mut next,
                &raw mut body,
            );
            if Self::has_error(this) {
                return PreParser::NullStatement();
            }
            if is_let_with_bound_names {
                Scope::set_end_position(Self::scope(this), Self::end_position(this));
            }
        }
        Scope::set_end_position(Self::scope(this), Self::end_position(this));
        if is_let_with_bound_names {
            if ParserBase_FunctionState::<PreParser, PreParserStatement>::contains_function_or_eval(
                (*this).function_state_,
            ) {
                Scope::set_is_hidden(Self::scope(this));
                return PreParser::DesugarLetBindingsInForStatement(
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
                inner_scope = Scope::FinalizeBlockScope(inner_scope);
            }
        }
        let for_scope = Scope::FinalizeBlockScope(Self::scope(this));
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
            let mut block = PreParserFactory::NewBlock(Self::factory(this), 2, false);
            PreParserBlock::set_scope(PreParserBlock::op_arrow(&raw mut block), for_scope);
            return block.base;
        }
        loop_
    }

    pub unsafe fn ParseStandardForLoop_PreParserExpression_ptr(
        this: *mut Self,
        stmt_pos: i32,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
        cond: *mut PreParserExpression,
        next: *mut PreParserStatement,
        body: *mut PreParserStatement,
    ) -> PreParserStatement {
        Self::CheckStackOverflow(this);
        let loop_ = PreParserFactory::NewForStatement(Self::factory(this), stmt_pos);
        rt::local!(target, ParserBase_Target<PreParser, PreParserStatement>);
        ParserBase_Target::<PreParser, PreParserStatement>::ctor::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            ParserTypes_PreParser,
            PreParserFormalParameters,
        >(target, this, loop_, labels, own_labels, TARGET_FOR_ANONYMOUS);
        let _target = rt::guard(target);
        if Self::peek(this) != Token::kSemicolon {
            *cond = Self::internal_ParseExpression_95c4e(this);
        }
        Self::internal_Expect_Value_27928(this, Token::kSemicolon);
        if Self::peek(this) != Token::kRightParen {
            let mut exp = Self::internal_ParseExpression_95c4e(this);
            *next = PreParserFactory::NewExpressionStatement(
                Self::factory(this),
                exp,
                (*PreParserExpression::op_arrow(&raw mut exp)).position(),
            );
        }
        Self::internal_Expect_Value_27928(this, Token::kRightParen);
        let body_range = rt::room!(PreParserSourceRange);
        *body = Self::internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_10d7e(
            this,
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
        );
        loop_
    }

    pub unsafe fn internal_ParseForAwaitStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_5d373(
        this: *mut Self,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
    ) -> PreParserStatement {
        // for await '(' ForDeclaration of AssignmentExpression ')'
        let _loop_scope = rt::scoped(ParserBase_FunctionState_LoopScope::<PreParser, PreParserStatement>::new(
            (*this).function_state_,
        ));
        let stmt_pos = Self::peek_position(this);
        let mut for_info = ParserBase_ForInfo::<PreParser, PreParserExpression>::new::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            ParserTypes_PreParser,
            PreParserFormalParameters,
            PreParserStatement,
        >(this);
        let _for_info = rt::guard(&raw mut for_info);
        for_info.mode = ForEachStatement::ITERATE;
        // Create an in-between scope for let-bound iteration variables.
        let _for_state = rt::scoped(ParserBase_BlockState::<PreParser>::new(Self::zone(this), &raw mut (*this).scope_));
        Self::internal_Expect_Value_27928(this, Token::kFor);
        Self::internal_Expect_Value_27928(this, Token::kAwait);
        if Scanner::literal_contains_escapes(Self::scanner(this)) {
            Self::internal_ReportUnexpectedToken_Value_f2977(Self::impl_(this) as *mut Self, Token::kEscapedKeyword);
            return PreParser::NullStatement();
        }
        Self::internal_Expect_Value_27928(this, Token::kLeftParen);
        Scope::set_start_position(Self::scope(this), Self::position(this));
        Scope::set_is_hidden(Self::scope(this));
        let loop_ = PreParserFactory::NewForOfStatement(Self::factory(this), stmt_pos, iterator_type::kAsync);
        // Two suspends: one for next() and one for return()
        ParserBase_FunctionState::<PreParser, PreParserStatement>::AddSuspend((*this).function_state_);
        ParserBase_FunctionState::<PreParser, PreParserStatement>::AddSuspend((*this).function_state_);
        rt::local!(target, ParserBase_Target<PreParser, PreParserStatement>);
        ParserBase_Target::<PreParser, PreParserStatement>::ctor::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            ParserTypes_PreParser,
            PreParserFormalParameters,
        >(target, this, loop_, labels, own_labels, TARGET_FOR_ANONYMOUS);
        let _target = rt::guard(target);
        let mut each_variable = PreParser::NullExpression();
        let mut has_declarations = false;
        let inner_block_scope = Self::NewScope(this, BLOCK_SCOPE);
        Scope::set_start_position(inner_block_scope, Self::peek_position(this));
        let starts_with_let = Self::peek(this) == Token::kLet;
        if Self::peek(this) == Token::kVar
            || Self::peek(this) == Token::kConst
            || (starts_with_let && Self::IsNextLetKeyword(this))
            || Self::IfStartsWithUsingOrAwaitUsingKeyword(this)
        {
            // The initializer contains declarations
            // 'for' 'await' '(' ForDeclaration 'of' AssignmentExpression ')'
            //     Statement
            // 'for' 'await' '(' 'var' ForBinding 'of' AssignmentExpression ')'
            //     Statement
            has_declarations = true;
            {
                let _inner_state = rt::scoped(ParserBase_BlockState::<PreParser>::new_Scope_ptr_ptr(
                    &raw mut (*this).scope_,
                    inner_block_scope,
                ));
                Self::internal_ParseVariableDeclarations_VariableDeclarationContext_DeclarationParsingRe_2a7f1(
                    this,
                    kForStatement,
                    &raw mut for_info.parsing_result,
                    &raw mut for_info.bound_names,
                );
            }
            for_info.position = Self::position(this);
            // Only a single declaration is allowed in for-await-of loops
            if __Cr_vector_Declaration_18c0f::size(&raw const for_info.parsing_result.declarations) != 1 {
                Self::internal_ReportMessageAt_Location_MessageTemplate_i8_array_ref_1246_6ef97::<13>(
                    Self::impl_(this) as *mut Self,
                    for_info.parsing_result.bindings_loc,
                    message_template::kForInOfLoopMultiBindings,
                    c"for-await-of".as_ptr() as *const [i8; 13],
                );
                return PreParser::NullStatement();
            }
            // for-await-of's declarations do not permit initializers.
            if for_info.parsing_result.first_initializer_loc.IsValid() {
                Self::internal_ReportMessageAt_Location_MessageTemplate_i8_array_ref_1246_6ef97::<13>(
                    Self::impl_(this) as *mut Self,
                    for_info.parsing_result.first_initializer_loc,
                    message_template::kForInOfLoopInitializer,
                    c"for-await-of".as_ptr() as *const [i8; 13],
                );
                return PreParser::NullStatement();
            }
        } else {
            // The initializer does not contain declarations.
            // 'for' 'await' '(' LeftHandSideExpression 'of' AssignmentExpression ')'
            //     Statement
            if starts_with_let {
                Self::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                    Self::impl_(this) as *mut Self,
                    *Scanner::peek_location(Self::scanner(this)),
                    message_template::kForOfLet,
                );
                return PreParser::NullStatement();
            }
            let lhs_beg_pos = Self::peek_position(this);
            let _inner_state_2 = rt::scoped(ParserBase_BlockState::<PreParser>::new_Scope_ptr_ptr(
                &raw mut (*this).scope_,
                inner_block_scope,
            ));
            rt::local!(parsing_scope, ExpressionParsingScope<ParserTypes_PreParser, PreParser>);
            ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::ctor_PreParser_ptr(
                parsing_scope,
                Self::impl_(this),
                kExpression,
            );
            let _parsing_scope = rt::guard(parsing_scope);
            each_variable = Self::internal_ParseLeftHandSideExpression_c9acc(this);
            let mut lhs = each_variable;
            let lhs_end_pos = Self::end_position(this);
            if (*PreParserExpression::op_arrow(&raw mut lhs)).IsPattern() {
                ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::ValidatePattern_PreParserExpression(
                    parsing_scope,
                    lhs,
                    lhs_beg_pos,
                    lhs_end_pos,
                    0,
                );
            } else {
                each_variable = ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::ValidateAndRewriteReference_PreParserExpression(parsing_scope, lhs, lhs_beg_pos, lhs_end_pos);
            }
        }
        Self::internal_Expect_Value_27928(this, Token::kOf);
        let iterable_block_scope = Self::NewScope(this, BLOCK_SCOPE);
        Scope::set_start_position(iterable_block_scope, Self::position(this));
        Scope::set_is_hidden(iterable_block_scope);
        let iterable: PreParserExpression = {
            let _block_state = rt::scoped(ParserBase_BlockState::<PreParser>::new_Scope_ptr_ptr(
                &raw mut (*this).scope_,
                iterable_block_scope,
            ));
            Self::internal_ParseAssignmentExpression_cf0e1(this)
        };
        Scope::set_end_position(iterable_block_scope, Self::end_position(this));
        Self::internal_Expect_Value_27928(this, Token::kRightParen);
        let mut body: PreParserStatement;
        {
            let _block_state_2 = rt::scoped(ParserBase_BlockState::<PreParser>::new_Scope_ptr_ptr(
                &raw mut (*this).scope_,
                inner_block_scope,
            ));
            let body_range = rt::room!(PreParserSourceRange);
            body = Self::internal_ParseStatement_ZoneList_const_AstRawString_ptr_ptr_ZoneList_co_10d7e(
                this,
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
                std::ptr::null_mut::<ZoneList<*const AstRawString>>(),
            );
            Scope::set_end_position(Self::scope(this), Self::end_position(this));
            if has_declarations {
                let mut body_block = PreParser::NullBlock();
                PreParserBlock::set_scope(
                    PreParserBlock::op_arrow(&raw mut body_block),
                    Scope::FinalizeBlockScope(Self::scope(this)),
                );
                body = body_block.base;
            } else {
                Scope::FinalizeBlockScope(Self::scope(this));
            }
        }
        if !has_declarations {
            Scope::FinalizeBlockScope(Self::scope(this));
            return loop_;
        }
        let mut init_block =
            PreParser::CreateForEachStatementTDZ(Self::impl_(this), PreParser::NullBlock(), &raw const for_info);
        Scope::set_end_position(Self::scope(this), Self::end_position(this));
        let for_scope = Scope::FinalizeBlockScope(Self::scope(this));
        // Parsed for-in loop w/ variable declarations.
        if !PreParser::IsNull_PreParserBlock(init_block) {
            PreParserBlock::set_scope(PreParserBlock::op_arrow(&raw mut init_block), for_scope);
            return init_block.base;
        }
        loop_
    }

    pub unsafe fn CheckClassMethodName_PreParserIdentifier(
        this: *mut Self,
        name: PreParserIdentifier,
        type_: ParsePropertyKind,
        flags: Flags<u8, u8>,
        is_static: bool,
        has_seen_constructor: *mut bool,
    ) {
        let avf = Self::ast_value_factory(this);
        if PreParser::IdentifierEquals(
            Self::impl_(this),
            &raw const name,
            AstValueFactory::private_constructor_string(avf),
        ) {
            Self::internal_ReportMessage_MessageTemplate_1241_b27fa(this, message_template::kConstructorIsPrivate);
        } else if is_static {
            if PreParser::IdentifierEquals(Self::impl_(this), &raw const name, AstValueFactory::prototype_string(avf)) {
                Self::internal_ReportMessage_MessageTemplate_1241_b27fa(this, message_template::kStaticPrototype);
                return;
            }
        } else if PreParser::IdentifierEquals(
            Self::impl_(this),
            &raw const name,
            AstValueFactory::constructor_string(avf),
        ) {
            if !flags.base_op_eq_T_const_847c7(parse_function_flag::kIsNormal) || Self::IsAccessor(type_) {
                let msg: MessageTemplate =
                    if base_op_and_T_T_da37f(flags, parse_function_flag::kIsGenerator).base_to_u8_const_a53a3() != 0 {
                        message_template::kConstructorIsGenerator
                    } else if base_op_and_T_T_da37f(flags, parse_function_flag::kIsAsync).base_to_u8_const_a53a3() != 0
                    {
                        message_template::kConstructorIsAsync
                    } else {
                        message_template::kConstructorIsAccessor
                    };
                Self::internal_ReportMessage_MessageTemplate_1241_b27fa(this, msg);
                return;
            }
            if *has_seen_constructor {
                Self::internal_ReportMessage_MessageTemplate_1241_b27fa(this, message_template::kDuplicateConstructor);
                return;
            }
            *has_seen_constructor = true;
            return;
        }
    }

    pub unsafe fn CheckClassFieldName_PreParserIdentifier(this: *mut Self, name: PreParserIdentifier, is_static: bool) {
        let avf = Self::ast_value_factory(this);
        if is_static
            && PreParser::IdentifierEquals(Self::impl_(this), &raw const name, AstValueFactory::prototype_string(avf))
        {
            Self::internal_ReportMessage_MessageTemplate_1241_b27fa(this, message_template::kStaticPrototype);
            return;
        }
        if PreParser::IdentifierEquals(Self::impl_(this), &raw const name, AstValueFactory::constructor_string(avf))
            || PreParser::IdentifierEquals(
                Self::impl_(this),
                &raw const name,
                AstValueFactory::private_constructor_string(avf),
            )
        {
            Self::internal_ReportMessage_MessageTemplate_1241_b27fa(this, message_template::kConstructorClassField);
        }
    }
}

impl<Impl: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ParserBase<Impl, T, U, V, W, X> {
    /// All implementation-specific methods must be called through this.
    #[inline]
    pub unsafe fn impl_(this: *mut Self) -> *mut Impl { this as *mut Impl }

    #[inline]
    pub unsafe fn flags(this: *const Self) -> *const UnoptimizedCompileFlags { &raw const (*this).flags_ }

    #[inline]
    pub unsafe fn has_module_in_scope_chain(this: *const Self) -> bool { (*this).has_module_in_scope_chain_() }

    /// DebugEvaluate code
    #[inline]
    pub unsafe fn IsParsingWhileDebugging(this: *const Self) -> bool {
        (*Self::flags(this)).parsing_while_debugging() == parsing_while_debugging::kYes
    }

    #[inline]
    pub unsafe fn allow_eval_cache(this: *const Self) -> bool { (*this).allow_eval_cache_ }

    #[inline]
    pub unsafe fn set_allow_eval_cache(this: *mut Self, allow: bool) { (*this).allow_eval_cache_ = allow; }

    #[inline(always)]
    pub unsafe fn has_error(this: *const Self) -> bool { Scanner::has_parser_error(Self::scanner(this)) }

    #[inline]
    pub unsafe fn stack_limit(this: *const Self) -> usize { (*this).stack_limit_ }

    #[inline]
    pub unsafe fn loop_nesting_depth(this: *const Self) -> i32 {
        ParserBase_FunctionState::<Impl, X>::loop_nesting_depth((*this).function_state_)
    }

    #[inline]
    pub unsafe fn PeekNextInfoId(this: *mut Self) -> i32 { (*this).info_id_.wrapping_add(1) }

    #[inline]
    pub unsafe fn GetNextInfoId(this: *mut Self) -> i32 {
        (*this).info_id_ = (*this).info_id_.wrapping_add(1);
        (*this).info_id_
    }

    #[inline]
    pub unsafe fn GetLastInfoId(this: *const Self) -> i32 { (*this).info_id_ }

    #[inline]
    pub unsafe fn ResetInfoId(this: *mut Self, id: i32) { (*this).info_id_ = id; }

    /// The Zone where the parsing outputs are stored.
    #[inline]
    pub unsafe fn main_zone(this: *const Self) -> *mut Zone {
        AstValueFactory::single_parse_zone(Self::ast_value_factory(this))
    }

    /// The current Zone, which might be the main zone or a temporary Zone.
    #[inline]
    pub unsafe fn zone(this: *const Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn target_stack(this: *mut Self) -> *mut ParserBase_Target<Impl, X> {
        *ParserBase_FunctionState::<Impl, X>::target_stack_address((*this).function_state_)
    }

    #[inline]
    pub unsafe fn ContainsLabel(
        this: *mut Self,
        labels: *const ZoneList<*const AstRawString>,
        label: *const AstRawString,
    ) -> bool {
        if !labels.is_null() {
            let mut i = ZoneList::<*const AstRawString>::length(labels);
            while {
                let v_1 = i;
                i = v_1.wrapping_sub(1);
                v_1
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
    pub unsafe fn TargetStackContainsLabel(this: *mut Self, label: *const AstRawString) -> bool {
        let mut t = Self::target_stack(this) as *const ParserBase_Target<Impl, X>;
        while !t.is_null() {
            if Self::ContainsLabel(this, ParserBase_Target::<Impl, X>::labels(t), label) {
                return true;
            }
            t = ParserBase_Target::<Impl, X>::previous(t);
        }
        false
    }

    #[inline]
    pub unsafe fn ClassPropertyKindFor(this: *mut Self, kind: ParsePropertyKind) -> ClassLiteralProperty_Kind {
        match kind {
            parse_property_kind::kAutoAccessorClassField => ClassLiteralProperty::AUTO_ACCESSOR,
            parse_property_kind::kAccessorGetter => ClassLiteralProperty::GETTER,
            parse_property_kind::kAccessorSetter => ClassLiteralProperty::SETTER,
            parse_property_kind::kMethod => ClassLiteralProperty::METHOD,
            parse_property_kind::kClassField => ClassLiteralProperty::FIELD,
            _ => {
                // Only returns for deterministic kinds
                rt::fatal!(V8_Fatal, c"unreachable code")
            }
        }
    }

    #[inline]
    pub unsafe fn GetVariableMode(this: *mut Self, kind: ClassLiteralProperty_Kind) -> VariableMode {
        match kind {
            ClassLiteralProperty::FIELD => return variable_mode::kConst,
            ClassLiteralProperty::METHOD => return variable_mode::kPrivateMethod,
            ClassLiteralProperty::GETTER => return variable_mode::kPrivateGetterOnly,
            ClassLiteralProperty::SETTER => return variable_mode::kPrivateSetterOnly,
            ClassLiteralProperty::AUTO_ACCESSOR => return variable_mode::kPrivateGetterAndSetter,
            _ => {}
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn ClassFieldVariableName(
        this: *mut Self,
        ast_value_factory: *mut AstValueFactory,
        index: i32,
    ) -> *const AstRawString {
        let mut name = rt::room!(string);
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut name, c".class-field-".as_ptr(), {
                to_string_i32(t_1.p(), index);
                t_1.live()
            });
        }
        let _name = rt::guard(&raw mut name);
        AstValueFactory::GetOneByteString(ast_value_factory, string::__Cr_c_str_const_e0295(&raw const name))
    }

    #[inline]
    pub unsafe fn AutoAccessorVariableName(
        this: *mut Self,
        ast_value_factory: *mut AstValueFactory,
        index: i32,
    ) -> *const AstRawString {
        let mut name = rt::room!(string);
        {
            rt::temp!(t_1, string);
            op_add_i8_char_traits_i8_allocator_i8_3740(&raw mut name, c".accessor-storage-".as_ptr(), {
                to_string_i32(t_1.p(), index);
                t_1.live()
            });
        }
        let _name = rt::guard(&raw mut name);
        AstValueFactory::GetOneByteString(ast_value_factory, string::__Cr_c_str_const_e0295(&raw const name))
    }

    #[inline]
    pub unsafe fn NewScriptScope(this: *const Self, repl_mode: REPLMode) -> *mut DeclarationScope {
        Zone::New_DeclarationScope(Self::zone(this), Self::zone(this), Self::ast_value_factory(this), repl_mode)
    }

    #[inline]
    pub unsafe fn NewVarblockScope(this: *const Self) -> *mut DeclarationScope {
        Zone::New_DeclarationScope_Scope_ptr(
            Self::zone(this),
            Self::zone(this),
            Self::scope(this),
            BLOCK_SCOPE,
            function_kind::kNormalFunction,
        )
    }

    #[inline]
    pub unsafe fn NewModuleScope(this: *const Self, parent: *mut DeclarationScope) -> *mut ModuleScope {
        Zone::New_ModuleScope_DeclarationScope_ptr(Self::zone(this), parent, Self::ast_value_factory(this))
    }

    #[inline]
    pub unsafe fn NewClassScope(this: *const Self, parent: *mut Scope, is_anonymous: bool) -> *mut ClassScope {
        Zone::New_ClassScope(Self::zone(this), Self::zone(this), parent, is_anonymous)
    }

    #[inline]
    pub unsafe fn NewBlockScopeForObjectLiteral(this: *mut Self) -> *mut Scope {
        let scope = Self::NewScope(this, BLOCK_SCOPE);
        Scope::set_is_block_scope_for_object_literal(scope);
        scope
    }

    #[inline]
    pub unsafe fn NewScope(this: *const Self, scope_type: ScopeType) -> *mut Scope {
        Self::NewScopeWithParent(this, Self::scope(this), scope_type)
    }

    /// This constructor should only be used when absolutely necessary. Most scopes
    /// should automatically use scope() as parent, and be fine with
    /// NewScope(ScopeType) above.
    #[inline]
    pub unsafe fn NewScopeWithParent(this: *const Self, parent: *mut Scope, scope_type: ScopeType) -> *mut Scope {
        // Must always use the specific constructors for the blocklisted scope
        // types.
        Zone::New_Scope(Self::zone(this), Self::zone(this), parent, scope_type)
    }

    /// Creates a function scope that always allocates in zone(). The function
    /// scope itself is either allocated in zone() or in target_zone if one is
    /// passed in.
    #[inline]
    pub unsafe fn NewFunctionScope(
        this: *const Self,
        kind: FunctionKind,
        mut parse_zone: *mut Zone,
    ) -> *mut DeclarationScope {
        if parse_zone.is_null() {
            parse_zone = Self::zone(this);
        }
        let result =
            Zone::New_DeclarationScope_Scope_ptr(Self::zone(this), parse_zone, Self::scope(this), FUNCTION_SCOPE, kind);
        // Record presence of an inner function scope
        ParserBase_FunctionState::<Impl, X>::RecordFunctionOrEvalCall((*this).function_state_);
        // TODO(verwaest): Move into the DeclarationScope constructor.
        if !IsArrowFunction(kind) {
            DeclarationScope::DeclareDefaultFunctionVariables(result, Self::ast_value_factory(this));
        }
        result
    }

    #[inline(always)]
    pub unsafe fn GetDeclarationScope(this: *const Self) -> *mut DeclarationScope {
        Scope::GetDeclarationScope(Self::scope(this))
    }

    #[inline]
    pub unsafe fn scanner(this: *const Self) -> *mut Scanner { (*this).scanner_ }

    #[inline]
    pub unsafe fn ast_value_factory(this: *const Self) -> *mut AstValueFactory { (*this).ast_value_factory_ }

    #[inline]
    pub unsafe fn position(this: *const Self) -> i32 { (*Scanner::location((*this).scanner_)).beg_pos }

    #[inline]
    pub unsafe fn peek_position(this: *const Self) -> i32 { (*Scanner::peek_location((*this).scanner_)).beg_pos }

    #[inline]
    pub unsafe fn end_position(this: *const Self) -> i32 { (*Scanner::location((*this).scanner_)).end_pos }

    #[inline]
    pub unsafe fn peek_end_position(this: *const Self) -> i32 { (*Scanner::peek_location((*this).scanner_)).end_pos }

    #[inline]
    pub unsafe fn stack_overflow(this: *const Self) -> bool {
        PendingCompilationErrorHandler::stack_overflow(Self::pending_error_handler_const(this))
    }

    #[inline]
    pub unsafe fn set_stack_overflow(this: *mut Self) {
        Scanner::set_parser_error((*this).scanner_);
        PendingCompilationErrorHandler::set_stack_overflow(Self::pending_error_handler(this));
    }

    #[inline]
    pub unsafe fn CheckStackOverflow(this: *mut Self) {
        // Any further calls to Next or peek will return the illegal token.
        if GetCurrentStackPosition() < (*this).stack_limit_ {
            Self::set_stack_overflow(this);
        }
    }

    #[inline(always)]
    pub unsafe fn peek(this: *mut Self) -> Token_Value { Scanner::peek(Self::scanner(this)) }

    #[inline(always)]
    pub unsafe fn PeekAheadAhead(this: *mut Self) -> Token_Value { Scanner::PeekAheadAhead(Self::scanner(this)) }

    #[inline(always)]
    pub unsafe fn PeekAhead(this: *mut Self) -> Token_Value { Scanner::PeekAhead(Self::scanner(this)) }

    #[inline(always)]
    pub unsafe fn Next(this: *mut Self) -> Token_Value { Scanner::Next(Self::scanner(this)) }

    #[inline(always)]
    pub unsafe fn Consume(this: *mut Self, token: Token_Value) { Scanner::Next(Self::scanner(this)); }

    #[inline(always)]
    pub unsafe fn Check(this: *mut Self, token: Token_Value) -> bool {
        let next = Scanner::peek(Self::scanner(this));
        if next == token {
            Self::Consume(this, next);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn peek_any_identifier(this: *mut Self) -> bool { Token::IsAnyIdentifier(Self::peek(this)) }

    #[inline]
    pub unsafe fn PeekContextualKeyword(this: *mut Self, name: *const AstRawString) -> bool {
        Self::peek(this) == Token::kIdentifier
            && !Scanner::next_literal_contains_escapes(Self::scanner(this))
            && Scanner::NextSymbol(Self::scanner(this), Self::ast_value_factory(this)) == name
    }

    #[inline]
    pub unsafe fn CheckContextualKeyword(this: *mut Self, name: *const AstRawString) -> bool {
        if Self::PeekContextualKeyword(this, name) {
            Self::Consume(this, Token::kIdentifier);
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn CheckInOrOf(this: *mut Self, visit_mode: *mut ForEachStatement_VisitMode) -> bool {
        if Self::Check(this, Token::kIn) {
            *visit_mode = ForEachStatement::ENUMERATE;
            return true;
        } else if Self::Check(this, Token::kOf) {
            *visit_mode = ForEachStatement::ITERATE;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn PeekInOrOf(this: *mut Self) -> bool {
        Self::peek(this) == Token::kIn || Self::peek(this) == Token::kOf
    }

    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut U { &raw mut (*this).ast_node_factory_ }

    #[inline]
    pub unsafe fn GetReceiverScope(this: *const Self) -> *mut DeclarationScope {
        Scope::GetReceiverScope(Self::scope(this))
    }

    #[inline]
    pub unsafe fn language_mode(this: *mut Self) -> LanguageMode { Scope::language_mode(Self::scope(this)) }

    #[inline]
    pub unsafe fn is_generator(this: *const Self) -> bool {
        IsGeneratorFunction(ParserBase_FunctionState::<Impl, X>::kind((*this).function_state_))
    }

    #[inline]
    pub unsafe fn is_async_function(this: *const Self) -> bool {
        IsAsyncFunction(ParserBase_FunctionState::<Impl, X>::kind((*this).function_state_))
    }

    #[inline]
    pub unsafe fn is_async_generator(this: *const Self) -> bool {
        IsAsyncGeneratorFunction(ParserBase_FunctionState::<Impl, X>::kind((*this).function_state_))
    }

    #[inline]
    pub unsafe fn is_await_allowed(this: *const Self) -> bool {
        Self::is_async_function(this) || IsModule(ParserBase_FunctionState::<Impl, X>::kind((*this).function_state_))
    }

    #[inline]
    pub unsafe fn is_await_as_identifier_disallowed(this: *const Self) -> bool {
        (*Self::flags(this)).is_module()
            || Self::IsAwaitAsIdentifierDisallowed(
                this,
                ParserBase_FunctionState::<Impl, X>::kind((*this).function_state_),
            )
    }

    #[inline]
    pub unsafe fn IsAwaitAsIdentifierDisallowed(this: *const Self, kind: FunctionKind) -> bool {
        // 'await' is always disallowed as an identifier in module contexts. Callers
        // should short-circuit the module case instead of calling this.
        //
        // There is one special case: direct eval inside a module. In that case,
        // even though the eval script itself is parsed as a Script (not a Module,
        // i.e. flags().is_module() is false), thus allowing await as an identifier
        // by default, the immediate outer scope is a module scope.
        IsAsyncFunction(kind)
            || (IsClassStaticInitializerFunction(kind)
                && Scope::scope_type(Self::GetDeclarationScope(this) as *const Scope) == BLOCK_SCOPE)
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
        ((Scope::scope_type(Self::scope(this)) != SCRIPT_SCOPE && Scope::scope_type(Self::scope(this)) != EVAL_SCOPE)
            || Scope::scope_type(Self::scope(this)) == REPL_MODE_SCOPE)
            && !Scope::is_nonlinear(Self::scope(this))
    }

    #[inline]
    pub unsafe fn IsNextUsingKeyword(this: *mut Self, is_await_using: bool) -> bool {
        // using and await using declarations in for-of statements must be followed
        // by a non-pattern ForBinding.
        //
        // `of`: for ( [lookahead ≠ using of] ForDeclaration[?Yield, ?Await, +Using]
        //       of AssignmentExpression[+In, ?Yield, ?Await] )
        let token_after_using: Token_Value =
            if is_await_using { Self::PeekAheadAhead(this) } else { Self::PeekAhead(this) };
        match token_after_using {
            Token::kIdentifier
            | Token::kStatic
            | Token::kLet
            | Token::kYield
            | Token::kAwait
            | Token::kGet
            | Token::kSet
            | Token::kUsing
            | Token::kAccessor
            | Token::kAsync => true,
            Token::kOf => {
                if is_await_using {
                    true
                } else {
                    // In the case of synchronous `using`, `of` is disallowed as well
                    // with a negative lookahead for for-of loops. But, cursedly,
                    // `using of` is allowed as the initializer of C-style for loops,
                    // e.g. `for (using of = null;;)` parses.
                    let token_after_of = Self::PeekAheadAhead(this);
                    token_after_of == Token::kAssign
                }
            }
            Token::kFutureStrictReservedWord | Token::kEscapedStrictReservedWord => {
                is_sloppy(Self::language_mode(this))
            }
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn IfStartsWithUsingOrAwaitUsingKeyword(this: *mut Self) -> bool {
        // ForDeclaration[Yield, Await, Using] : ...
        //    [+Using] using [no LineTerminator here] ForBinding[?Yield, ?Await,
        //    ~Pattern]
        //    [+Using, +Await] await [no LineTerminator here] using [no
        //    LineTerminator here] ForBinding[?Yield, +Await, ~Pattern]
        (Self::peek(this) == Token::kUsing
            && !Scanner::HasLineTerminatorAfterNext(Self::scanner(this))
            && Self::IsNextUsingKeyword(this, /* is_await_using */ false))
            || (Self::is_await_allowed(this)
                && Self::peek(this) == Token::kAwait
                && !Scanner::HasLineTerminatorAfterNext(Self::scanner(this))
                && Self::PeekAhead(this) == Token::kUsing
                && !Scanner::HasLineTerminatorAfterNextNext(Self::scanner(this))
                && Self::IsNextUsingKeyword(this, /* is_await_using */ true))
    }

    #[inline]
    pub unsafe fn pending_error_handler_const(this: *const Self) -> *const PendingCompilationErrorHandler {
        (*this).pending_error_handler_
    }

    #[inline]
    pub unsafe fn pending_error_handler(this: *mut Self) -> *mut PendingCompilationErrorHandler {
        (*this).pending_error_handler_
    }

    /// Needs to be called if the reference needs to be available from the current
    /// point. It causes the receiver to be context allocated if necessary.
    /// Returns the receiver variable that we're referencing.
    #[inline(always)]
    pub unsafe fn UseThis(this: *mut Self) {
        let scope = Self::scope(this);
        let closure_scope = Scope::GetClosureScope(scope);
        if Scope::from_scope_info(closure_scope as *const Scope) {
            return;
        }
        let receiver_scope = Scope::GetReceiverScope(closure_scope as *mut Scope);
        let var = DeclarationScope::receiver(receiver_scope);
        Variable::set_is_used(var);
        // It's possible that we're parsing the head of an arrow function, in
        // which case the arrow function's DeclarationScope hasn't been created yet.
        // Mark through the ExpressionScope for now.
        ExpressionScope::<V, Impl>::RecordThisUse(Self::expression_scope(this));
        if closure_scope != receiver_scope {
            DeclarationScope::set_has_this_reference(closure_scope, true);
            Variable::ForceContextAllocation(var);
        }
    }

    #[inline]
    pub unsafe fn GetNextSymbolForRegExpLiteral(this: *const Self) -> *const AstRawString {
        Scanner::NextSymbol(Self::scanner(this), Self::ast_value_factory(this))
    }

    #[inline]
    pub unsafe fn IsAccessor(kind: ParsePropertyKind) -> bool {
        base_IsInRange_T_T_T_20_971a3(kind, parse_property_kind::kAccessorGetter, parse_property_kind::kAccessorSetter)
    }

    #[inline(always)]
    pub unsafe fn IsLet(this: *const Self, identifier: *const AstRawString) -> bool {
        identifier == AstValueFactory::let_string(Self::ast_value_factory(this))
    }

    #[inline]
    pub unsafe fn FunctionKindForImpl(
        this: *mut Self,
        sub_function_kind: ParserBase_SubFunctionKind,
        flags: Flags<u8, u8>,
    ) -> FunctionKind {
        *(((ParserBase_FunctionKindForImpl_kFunctionKinds.p() as *const [[FunctionKind; 2]; 2])
            .offset(sub_function_kind as isize) as *const [FunctionKind; 2])
            .offset(
                (base_op_and_T_T_da37f(flags, parse_function_flag::kIsGenerator).base_to_u8_const_a53a3() != 0)
                    as isize,
            ) as *const FunctionKind)
            .offset(
                (base_op_and_T_T_da37f(flags, parse_function_flag::kIsAsync).base_to_u8_const_a53a3() != 0) as isize,
            )
    }

    #[inline]
    pub unsafe fn FunctionKindFor(this: *mut Self, flags: Flags<u8, u8>) -> FunctionKind {
        Self::FunctionKindForImpl(this, kFunction, flags)
    }

    #[inline]
    pub unsafe fn MethodKindFor(this: *mut Self, is_static: bool, flags: Flags<u8, u8>) -> FunctionKind {
        Self::FunctionKindForImpl(this, if is_static { kStaticMethod } else { kNonStaticMethod }, flags)
    }

    #[inline]
    pub unsafe fn scope(this: *const Self) -> *mut Scope { (*this).scope_ }

    /// Stack of expression expression_scopes.
    /// The top of the stack is always pointed to by expression_scope().
    #[inline(always)]
    pub unsafe fn expression_scope(this: *const Self) -> *mut ExpressionScope<V, Impl> { (*this).expression_scope_ }

    #[inline]
    pub unsafe fn pointer_buffer(this: *mut Self) -> *mut vector_void_ptr { &raw mut (*this).pointer_buffer_ }

    #[inline]
    pub unsafe fn variable_buffer(this: *mut Self) -> *mut vector_pair_VariableProxy_ptr_i32 {
        &raw mut (*this).variable_buffer_
    }

    /// Parser base's private field members.
    #[inline]
    pub unsafe fn set_has_module_in_scope_chain(this: *mut Self) { (*this).set_has_module_in_scope_chain_(true); }

    #[inline(always)]
    pub unsafe fn IsExtraordinaryPrivateNameAccessAllowed(this: *const Self) -> bool {
        if (*Self::flags(this)).parsing_while_debugging() != parsing_while_debugging::kYes
            && !(*Self::flags(this)).is_repl_mode()
        {
            return false;
        }
        let mut current_scope = Self::scope(this);
        while !current_scope.is_null() {
            match Scope::scope_type(current_scope) {
                CLASS_SCOPE | CATCH_SCOPE | BLOCK_SCOPE | WITH_SCOPE | SHADOW_REALM_SCOPE => return false,
                // Top-level scopes.
                REPL_MODE_SCOPE | SCRIPT_SCOPE | MODULE_SCOPE => return true,
                // Top-level wrapper function scopes.
                FUNCTION_SCOPE => return (*this).info_id_ == kFunctionLiteralIdTopLevel,
                // Used by debug-evaluate. If the outer scope is top-level,
                // extraordinary private name access is allowed.
                EVAL_SCOPE => {
                    current_scope = Scope::outer_scope(current_scope);
                }
                _ => {}
            }
        }
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn ValidateRegExpFlags(this: *mut Self, flags: Flags<i32, i32>) -> bool { RegExp::VerifyFlags(flags) }

    pub unsafe fn ValidateRegExpLiteral(
        this: *mut Self,
        pattern: *const AstRawString,
        flags: Flags<i32, i32>,
        regexp_error: *mut Error,
    ) -> bool {
        if (*Self::flags(this)).is_lazy_compile() {
            // Lazy compilation implies this has already been validated.
            return true;
        }
        let no_gc = internal_PerThreadAssertScopeEmpty_a2f5d::<false>::new();
        let _zone_scope = rt::scoped(ZoneScope::new(Self::zone(this))); // Free regexp parser memory after use.
        let d = AstRawString::raw_data(pattern);
        if AstRawString::is_one_byte(pattern) {
            RegExp::VerifySyntax_u8(
                Self::zone(this),
                Self::stack_limit(this),
                d,
                AstRawString::length(pattern),
                flags,
                regexp_error,
                &raw const no_gc,
            )
        } else {
            RegExp::VerifySyntax_u16(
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

    pub unsafe fn IsNextLetKeyword(this: *mut Self) -> bool {
        let next_next = Self::PeekAhead(this);
        match next_next {
            // `let let;` is disallowed by static semantics, but the
            // token must be first interpreted as a keyword in order
            // for those semantics to apply. This ensures that ASI is
            // not honored when a LineTerminator separates the
            // tokens.
            Token::kLeftBrace
            | Token::kLeftBracket
            | Token::kIdentifier
            | Token::kStatic
            | Token::kLet
            | Token::kYield
            | Token::kAwait
            | Token::kGet
            | Token::kSet
            | Token::kOf
            | Token::kUsing
            | Token::kAccessor
            | Token::kAsync => true,
            Token::kFutureStrictReservedWord | Token::kEscapedStrictReservedWord => {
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
}

pub type ParserBase_VariableDeclarationContext = u32;
pub const kStatementListItem: ParserBase_VariableDeclarationContext = 0;
pub const kStatement: ParserBase_VariableDeclarationContext = 1;
pub const kForStatement: ParserBase_VariableDeclarationContext = 2;

/// ---------------------------------------------------------------------------
/// BlockState and FunctionState implement the parser's scope stack.
/// The parser's current scope is in scope_. BlockState and FunctionState
/// constructors push on the scope stack and the destructors pop. They are also
/// used to hold the parser's per-funcion state.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserBase_BlockState<Impl> {
    pub scope_stack_: *mut *mut Scope,
    pub outer_scope_: *mut Scope,
    pub _of: std::marker::PhantomData<Impl>,
}

impl<Impl: Copy> rt::Destroy for ParserBase_BlockState<Impl> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserBase_BlockState<Impl>) { ParserBase_BlockState::<Impl>::dtor(this) }
}

impl<Impl: Copy> ParserBase_BlockState<Impl> {
    #[inline]
    pub unsafe fn new_Scope_ptr_ptr(scope_stack: *mut *mut Scope, scope: *mut Scope) -> Self {
        let this = Self { scope_stack_: scope_stack, outer_scope_: *scope_stack, _of: std::marker::PhantomData };
        *this.scope_stack_ = scope;
        this
    }

    #[inline]
    pub unsafe fn new(zone: *mut Zone, scope_stack: *mut *mut Scope) -> Self {
        Self::new_Scope_ptr_ptr(scope_stack, Zone::New_Scope(zone, zone, *scope_stack, BLOCK_SCOPE))
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *(*this).scope_stack_ = (*this).outer_scope_; }
}

// ---------------------------------------------------------------------------
// Target is a support class to facilitate manipulation of the
// Parser's target_stack_ (the stack of potential 'break' and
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
pub struct ParserBase_Target<Impl, T> {
    pub stack_: *mut *mut ParserBase_Target<Impl, T>,
    pub statement_: T,
    pub labels_: *const ZoneList<*const AstRawString>,
    pub own_labels_: *const ZoneList<*const AstRawString>,
    pub target_type_: ParserBase_Target_TargetType,
    pub previous_: *mut ParserBase_Target<Impl, T>,
    pub _of: std::marker::PhantomData<Impl>,
}

impl<Impl: Copy, T: Copy> rt::Destroy for ParserBase_Target<Impl, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserBase_Target<Impl, T>) { ParserBase_Target::<Impl, T>::dtor(this) }
}

pub type ParserBase_Target_TargetType = u32;
pub const TARGET_FOR_ANONYMOUS: ParserBase_Target_TargetType = 0;
pub const TARGET_FOR_NAMED_ONLY: ParserBase_Target_TargetType = 1;

impl<Impl: Copy, T: Copy> ParserBase_Target<Impl, T> {
    #[inline]
    pub unsafe fn ctor<U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        parser: *mut ParserBase<Impl, U, V, W, X, T>,
        statement: T,
        labels: *mut ZoneList<*const AstRawString>,
        own_labels: *mut ZoneList<*const AstRawString>,
        target_type: ParserBase_Target_TargetType,
    ) {
        (*this).stack_ = ParserBase_FunctionState::<Impl, T>::target_stack_address((*parser).function_state_);
        (*this).statement_ = statement;
        (*this).labels_ = labels;
        (*this).own_labels_ = own_labels;
        (*this).target_type_ = target_type;
        (*this).previous_ = *(*this).stack_;
        *(*this).stack_ = this;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *(*this).stack_ = (*this).previous_; }

    #[inline]
    pub unsafe fn previous(this: *const Self) -> *const Self { (*this).previous_ }

    #[inline]
    pub unsafe fn statement(this: *const Self) -> T { (*this).statement_ }

    #[inline]
    pub unsafe fn labels(this: *const Self) -> *const ZoneList<*const AstRawString> { (*this).labels_ }

    #[inline]
    pub unsafe fn own_labels(this: *const Self) -> *const ZoneList<*const AstRawString> { (*this).own_labels_ }

    #[inline]
    pub unsafe fn is_target_for_anonymous(this: *const Self) -> bool { (*this).target_type_ == TARGET_FOR_ANONYMOUS }
}

impl ParserBase_Target<Parser, *mut BreakableStatement> {
    #[inline]
    pub unsafe fn internal_is_iteration_const_8dd11(this: *const Self) -> bool {
        Parser::IsIterationStatement((*this).statement_ as *mut Statement)
    }
}

impl ParserBase_Target<PreParser, PreParserStatement> {
    #[inline]
    pub unsafe fn internal_is_iteration_const_f160a(this: *const Self) -> bool {
        PreParser::IsIterationStatement((*this).statement_)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserBase_FunctionState<Impl, T> {
    pub base: ParserBase_BlockState<Impl>,
    /// Properties count estimation.
    pub expected_property_count_: i32,
    /// How many suspends are needed for this function.
    pub suspend_count_: i32,
    /// How deeply nested we currently are in this function.
    pub loop_nesting_depth_: i32,
    pub function_state_stack_: *mut *mut ParserBase_FunctionState<Impl, T>,
    pub outer_function_state_: *mut ParserBase_FunctionState<Impl, T>,
    pub scope_: *mut DeclarationScope,
    pub kind_: FunctionKind,
    pub target_stack_: *mut ParserBase_Target<Impl, T>,
    /// A reason, if any, why this function should not be optimized.
    pub dont_optimize_reason_: BailoutReason,
    /// Record whether the next (=== immediately following) function literal is
    /// preceded by a parenthesis / exclamation mark. Also record the previous
    /// state.
    /// These are managed by the FunctionState constructor; the caller may only
    /// call set_next_function_is_likely_called.
    pub next_function_is_likely_called_: bool,
    pub previous_function_was_likely_called_: bool,
    /// Track if a function or eval occurs within this FunctionState
    pub contains_function_or_eval_: bool,
    pub _of: std::marker::PhantomData<Impl>,
}

impl<Impl: Copy, T: Copy> rt::Destroy for ParserBase_FunctionState<Impl, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserBase_FunctionState<Impl, T>) { ParserBase_FunctionState::<Impl, T>::dtor(this) }
}

impl<Impl: Copy, T: Copy> ParserBase_FunctionState<Impl, T> {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        function_state_stack: *mut *mut Self,
        scope_stack: *mut *mut Scope,
        scope: *mut DeclarationScope,
    ) {
        Self::ctor_FunctionKind(this, function_state_stack, scope_stack, scope, DeclarationScope::function_kind(scope));
    }

    #[inline]
    pub unsafe fn AddProperty(this: *mut Self) {
        (*this).expected_property_count_ = (*this).expected_property_count_.wrapping_add(1);
    }

    #[inline]
    pub unsafe fn expected_property_count(this: *mut Self) -> i32 { (*this).expected_property_count_ }

    #[inline]
    pub unsafe fn DisableOptimization(this: *mut Self, reason: BailoutReason) {
        (*this).dont_optimize_reason_ = reason;
    }

    #[inline]
    pub unsafe fn AddSuspend(this: *mut Self) { (*this).suspend_count_ = (*this).suspend_count_.wrapping_add(1); }

    #[inline]
    pub unsafe fn suspend_count(this: *const Self) -> i32 { (*this).suspend_count_ }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> FunctionKind { (*this).kind_ }

    #[inline]
    pub unsafe fn next_function_is_likely_called(this: *const Self) -> bool { (*this).next_function_is_likely_called_ }

    #[inline]
    pub unsafe fn previous_function_was_likely_called(this: *const Self) -> bool {
        (*this).previous_function_was_likely_called_
    }

    #[inline]
    pub unsafe fn set_next_function_is_likely_called(this: *mut Self) {
        (*this).next_function_is_likely_called_ = !(*v8_flags.p()).max_lazy.to_bool();
    }

    #[inline]
    pub unsafe fn RecordFunctionOrEvalCall(this: *mut Self) { (*this).contains_function_or_eval_ = true; }

    #[inline]
    pub unsafe fn contains_function_or_eval(this: *const Self) -> bool { (*this).contains_function_or_eval_ }

    #[inline]
    pub unsafe fn loop_nesting_depth(this: *const Self) -> i32 { (*this).loop_nesting_depth_ }

    #[inline]
    pub unsafe fn target_stack_address(this: *mut Self) -> *mut *mut ParserBase_Target<Impl, T> {
        &raw mut (*this).target_stack_
    }

    pub unsafe fn ctor_FunctionKind(
        this: *mut Self,
        function_state_stack: *mut *mut Self,
        scope_stack: *mut *mut Scope,
        scope: *mut DeclarationScope,
        kind: FunctionKind,
    ) {
        *(this as *mut ParserBase_BlockState<Impl>) =
            ParserBase_BlockState::<Impl>::new_Scope_ptr_ptr(scope_stack, scope as *mut Scope);
        (*this).expected_property_count_ = 0;
        (*this).suspend_count_ = 0;
        (*this).loop_nesting_depth_ = 0;
        (*this).function_state_stack_ = function_state_stack;
        (*this).outer_function_state_ = *function_state_stack;
        (*this).scope_ = scope;
        (*this).kind_ = kind;
        (*this).target_stack_ = std::ptr::null_mut::<ParserBase_Target<Impl, T>>();
        (*this).dont_optimize_reason_ = bailout_reason::kNoReason;
        (*this).next_function_is_likely_called_ = false;
        (*this).previous_function_was_likely_called_ = false;
        (*this).contains_function_or_eval_ = false;
        *function_state_stack = this;
        if !(*this).outer_function_state_.is_null() {
            (*(*this).outer_function_state_).previous_function_was_likely_called_ =
                (*(*this).outer_function_state_).next_function_is_likely_called_;
            (*(*this).outer_function_state_).next_function_is_likely_called_ = false;
        }
    }

    pub unsafe fn dtor(this: *mut Self) {
        *(*this).function_state_stack_ = (*this).outer_function_state_;
        ParserBase_BlockState::<Impl>::dtor(this as *mut ParserBase_BlockState<Impl>);
    }
}

impl ParserBase_FunctionState<Parser, *mut BreakableStatement> {
    #[inline]
    pub unsafe fn scope(this: *const Self) -> *mut DeclarationScope {
        Scope::AsDeclarationScope((*this).scope_ as *mut Scope)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserBase_FunctionState_FunctionOrEvalRecordingScope<Impl, T> {
    pub state_and_prev_value_: PointerWithPayload<ParserBase_FunctionState<Impl, T>, bool, 1>,
    pub _of: std::marker::PhantomData<(Impl, T)>,
}

impl rt::Destroy for ParserBase_FunctionState_FunctionOrEvalRecordingScope<Parser, *mut BreakableStatement> {
    #[inline(always)]
    unsafe fn destroy(
        this: *mut ParserBase_FunctionState_FunctionOrEvalRecordingScope<Parser, *mut BreakableStatement>,
    ) {
        ParserBase_FunctionState_FunctionOrEvalRecordingScope::<Parser, *mut BreakableStatement>::dtor::<
            { base_PointerWithPayload_FunctionState_bool_1_bb246::base_kPointerMask_c081a },
        >(this)
    }
}

impl rt::Destroy for ParserBase_FunctionState_FunctionOrEvalRecordingScope<PreParser, PreParserStatement> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserBase_FunctionState_FunctionOrEvalRecordingScope<PreParser, PreParserStatement>) {
        ParserBase_FunctionState_FunctionOrEvalRecordingScope::<PreParser, PreParserStatement>::dtor::<
            { base_PointerWithPayload_FunctionState_bool_1_4ba62::base_kPointerMask_6916b },
        >(this)
    }
}

impl<Impl: Copy, T: Copy> ParserBase_FunctionState_FunctionOrEvalRecordingScope<Impl, T> {
    #[inline]
    pub unsafe fn new(state: *mut ParserBase_FunctionState<Impl, T>) -> Self {
        let this = Self {
            state_and_prev_value_: PointerWithPayload::<ParserBase_FunctionState<Impl, T>, bool, 1>::new_T_bool(
                state,
                (*state).contains_function_or_eval_,
            ),
            _of: std::marker::PhantomData,
        };
        (*state).contains_function_or_eval_ = false;
        this
    }

    #[inline]
    pub unsafe fn dtor<const N: usize>(this: *mut Self) {
        let found = (*(*this).state_and_prev_value_.op_arrow::<N>()).contains_function_or_eval_;
        if !found {
            (*(*this).state_and_prev_value_.op_arrow::<N>()).contains_function_or_eval_ =
                (*this).state_and_prev_value_.base_GetPayload_const_90605();
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserBase_FunctionState_LoopScope<Impl, T> {
    pub function_state_: *mut ParserBase_FunctionState<Impl, T>,
    pub _of: std::marker::PhantomData<Impl>,
}

impl<Impl: Copy, T: Copy> rt::Destroy for ParserBase_FunctionState_LoopScope<Impl, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserBase_FunctionState_LoopScope<Impl, T>) {
        ParserBase_FunctionState_LoopScope::<Impl, T>::dtor(this)
    }
}

impl<Impl: Copy, T: Copy> ParserBase_FunctionState_LoopScope<Impl, T> {
    #[inline]
    pub unsafe fn new(function_state: *mut ParserBase_FunctionState<Impl, T>) -> Self {
        let this = Self { function_state_: function_state, _of: std::marker::PhantomData };
        (*this.function_state_).loop_nesting_depth_ = (*this.function_state_).loop_nesting_depth_.wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        (*(*this).function_state_).loop_nesting_depth_ = (*(*this).function_state_).loop_nesting_depth_.wrapping_sub(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserBase_DeclarationDescriptor<Impl> {
    pub mode: VariableMode,
    pub kind: VariableKind,
    pub declaration_pos: i32,
    pub initialization_pos: i32,
    pub _of: std::marker::PhantomData<Impl>,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserBase_DeclarationParsingResult<Impl, T> {
    pub descriptor: ParserBase_DeclarationDescriptor<Impl>,
    pub declarations: __Cr_vector_a38e9<
        ParserBase_DeclarationParsingResult_Declaration<Impl, T>,
        allocator<ParserBase_DeclarationParsingResult_Declaration<Impl, T>>,
    >,
    pub first_initializer_loc: Scanner_Location,
    pub bindings_loc: Scanner_Location,
    pub _of: std::marker::PhantomData<Impl>,
}

impl<Impl: Copy, T: Copy> rt::Destroy for ParserBase_DeclarationParsingResult<Impl, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserBase_DeclarationParsingResult<Impl, T>) {
        ParserBase_DeclarationParsingResult::<Impl, T>::dtor(this)
    }
}

impl<Impl: Copy, T: Copy> ParserBase_DeclarationParsingResult<Impl, T> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_a38e9::<
            ParserBase_DeclarationParsingResult_Declaration<Impl, T>,
            allocator<ParserBase_DeclarationParsingResult_Declaration<Impl, T>>,
        >::__Cr_dtor_6810b(&raw mut (*this).declarations);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            descriptor: rt::room::<ParserBase_DeclarationDescriptor<Impl>>(),
            declarations: __Cr_vector_a38e9::<
                ParserBase_DeclarationParsingResult_Declaration<Impl, T>,
                allocator<ParserBase_DeclarationParsingResult_Declaration<Impl, T>>,
            >::new(),
            first_initializer_loc: Scanner_Location::invalid(),
            bindings_loc: Scanner_Location::invalid(),
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserBase_DeclarationParsingResult_Declaration<Impl, T> {
    pub pattern: T,
    pub initializer: T,
    pub value_beg_pos: i32,
    pub _of: std::marker::PhantomData<Impl>,
}

impl<Impl: Copy, T: Copy> ParserBase_DeclarationParsingResult_Declaration<Impl, T> {
    #[inline]
    pub unsafe fn new(pattern: T, initializer: T) -> Self {
        Self { pattern, initializer, value_beg_pos: kNoSourcePosition, _of: std::marker::PhantomData }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserBase_CatchInfo<Impl, T> {
    pub pattern: T,
    pub variable: *mut Variable,
    pub scope: *mut Scope,
    pub _of: std::marker::PhantomData<Impl>,
}

impl ParserBase_CatchInfo<Parser, *mut Expression> {
    #[inline]
    pub unsafe fn new(parser: *mut ParserBase_Parser) -> Self {
        Self {
            pattern: std::ptr::null_mut::<Expression>(),
            variable: std::ptr::null_mut::<Variable>(),
            scope: std::ptr::null_mut::<Scope>(),
            _of: std::marker::PhantomData,
        }
    }
}

impl ParserBase_CatchInfo<PreParser, PreParserExpression> {
    #[inline]
    pub unsafe fn new_ParserBase_PreParser_ptr(parser: *mut ParserBase_PreParser) -> Self {
        Self {
            pattern: PreParser::NullExpression(),
            variable: std::ptr::null_mut::<Variable>(),
            scope: std::ptr::null_mut::<Scope>(),
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserBase_ForInfo<Impl, T> {
    pub bound_names: ZoneList<*const AstRawString>,
    pub mode: ForEachStatement_VisitMode,
    pub position: i32,
    pub parsing_result: ParserBase_DeclarationParsingResult<Impl, T>,
    pub _of: std::marker::PhantomData<Impl>,
}

impl<Impl: Copy, T: Copy> rt::Destroy for ParserBase_ForInfo<Impl, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserBase_ForInfo<Impl, T>) { ParserBase_ForInfo::<Impl, T>::dtor(this) }
}

impl<Impl: Copy, T: Copy> ParserBase_ForInfo<Impl, T> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ParserBase_DeclarationParsingResult::<Impl, T>::dtor(&raw mut (*this).parsing_result);
    }

    #[inline]
    pub unsafe fn new<U: Copy, V: Copy, W: Copy, X: Copy, Y: Copy>(
        parser: *mut ParserBase<Impl, U, V, W, X, Y>,
    ) -> Self {
        Self {
            bound_names: ZoneList::<*const AstRawString>::new_i32(1, ParserBase::<Impl, U, V, W, X, Y>::zone(parser)),
            mode: ForEachStatement::ENUMERATE,
            position: kNoSourcePosition,
            parsing_result: ParserBase_DeclarationParsingResult::<Impl, T>::new(),
            _of: std::marker::PhantomData,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserBase_ClassInfo<Impl, T, U, V, W> {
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

impl<Impl: Copy, T: Copy, U: Copy, V: Copy, W: Copy> ParserBase_ClassInfo<Impl, T, U, V, W> {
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

pub type ParserBase_Parser_ClassInfo = ParserBase_ClassInfo<
    Parser,
    *mut Expression,
    *mut ZoneList<*mut ClassLiteralProperty>,
    *mut ZoneList<*mut ClassLiteralStaticElement>,
    *mut FunctionLiteral,
>;

pub type ParserBase_PreParser_ClassInfo = ParserBase_ClassInfo<
    PreParser,
    PreParserExpression,
    PreParserPropertyList,
    PreParserPropertyList,
    PreParserExpression,
>;

impl ParserBase_Parser_ClassInfo {
    #[inline]
    pub unsafe fn new(parser: *mut ParserBase_Parser) -> Self {
        Self {
            extends: std::ptr::null_mut::<Expression>(),
            public_members: Parser::NewClassPropertyList(ParserBase_Parser::impl_(parser), 4),
            private_members: Parser::NewClassPropertyList(ParserBase_Parser::impl_(parser), 4),
            static_elements: Parser::NewClassStaticElementList(ParserBase_Parser::impl_(parser), 4),
            instance_fields: Parser::NewClassPropertyList(ParserBase_Parser::impl_(parser), 4),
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

impl ParserBase_PreParser_ClassInfo {
    #[inline]
    pub unsafe fn new_ParserBase_PreParser_ptr(parser: *mut ParserBase_PreParser) -> Self {
        Self {
            extends: PreParser::NullExpression(),
            public_members: PreParser::NewClassPropertyList(ParserBase_PreParser::impl_(parser), 4),
            private_members: PreParser::NewClassPropertyList(ParserBase_PreParser::impl_(parser), 4),
            static_elements: PreParser::NewClassStaticElementList(ParserBase_PreParser::impl_(parser), 4),
            instance_fields: PreParser::NewClassPropertyList(ParserBase_PreParser::impl_(parser), 4),
            constructor: PreParser::NullExpression(),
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

impl<Impl: Copy, T: Copy, U: Copy, V: Copy, W: Copy> ParserBase_ClassInfo<Impl, T, U, V, W> {
    #[inline]
    pub unsafe fn has_static_elements(this: *const Self) -> bool { !(*this).static_elements_scope.is_null() }

    #[inline]
    pub unsafe fn has_instance_members(this: *const Self) -> bool { !(*this).instance_members_scope.is_null() }

    #[inline]
    pub unsafe fn EnsureStaticElementsScope<X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        this: *mut Self,
        parser: *mut ParserBase<Impl, X, Y, Z, T2, T2_2>,
        beg_pos: i32,
        info_id: i32,
    ) -> *mut DeclarationScope {
        if !Self::has_static_elements(this) {
            let kind: FunctionKind = if Self::has_instance_members(this) {
                function_kind::kClassStaticInitializerFunctionPrecededByMember
            } else {
                function_kind::kClassStaticInitializerFunction
            };
            (*this).static_elements_scope =
                ParserBase::<Impl, X, Y, Z, T2, T2_2>::NewFunctionScope(parser, kind, std::ptr::null_mut::<Zone>());
            Scope::SetLanguageMode((*this).static_elements_scope as *mut Scope, language_mode::kStrict);
            Scope::set_start_position((*this).static_elements_scope as *mut Scope, beg_pos);
            DeclarationScope::set_class_initializer_allows_await(
                (*this).static_elements_scope,
                ParserBase::<Impl, X, Y, Z, T2, T2_2>::is_await_allowed(parser),
            );
            (*this).static_elements_function_id = info_id;
            // Actually consume the id. The id that was passed in might be an
            // earlier id in case of computed property names.
            ParserBase::<Impl, X, Y, Z, T2, T2_2>::GetNextInfoId(parser);
        }
        (*this).static_elements_scope
    }

    #[inline]
    pub unsafe fn EnsureInstanceMembersScope<X: Copy, Y: Copy, Z: Copy, T2: Copy, T2_2: Copy>(
        this: *mut Self,
        parser: *mut ParserBase<Impl, X, Y, Z, T2, T2_2>,
        beg_pos: i32,
        info_id: i32,
    ) -> *mut DeclarationScope {
        if !Self::has_instance_members(this) {
            let kind: FunctionKind = if Self::has_static_elements(this) {
                function_kind::kClassMembersInitializerFunctionPrecededByStatic
            } else {
                function_kind::kClassMembersInitializerFunction
            };
            (*this).instance_members_scope =
                ParserBase::<Impl, X, Y, Z, T2, T2_2>::NewFunctionScope(parser, kind, std::ptr::null_mut::<Zone>());
            Scope::SetLanguageMode((*this).instance_members_scope as *mut Scope, language_mode::kStrict);
            Scope::set_start_position((*this).instance_members_scope as *mut Scope, beg_pos);
            DeclarationScope::set_class_initializer_allows_await(
                (*this).instance_members_scope,
                ParserBase::<Impl, X, Y, Z, T2, T2_2>::is_await_allowed(parser),
            );
            (*this).instance_members_function_id = info_id;
            // Actually consume the id. The id that was passed in might be an
            // earlier id in case of computed property names.
            ParserBase::<Impl, X, Y, Z, T2, T2_2>::GetNextInfoId(parser);
        }
        (*this).instance_members_scope
    }
}

pub type ParserBase_PropertyPosition = i32;
pub mod parser_base_property_position {
    pub const kObjectLiteral: i32 = 0;
    pub const kClassLiteral: i32 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserBase_ParsePropertyInfo<Impl, T, U> {
    pub accumulation_scope: *mut AccumulationScope<T, Impl>,
    pub name: U,
    pub position: ParserBase_PropertyPosition,
    pub function_flags: Flags<u8, u8>,
    pub kind: ParsePropertyKind,
    pub is_computed_name: bool,
    pub is_private: bool,
    pub is_static: bool,
    pub is_rest: bool,
    pub allow_reindex_scope: __Cr_optional_695cf<AllowReindexScope, __optional_move_base_AllowReindexScope_0>,
    pub _of: std::marker::PhantomData<T>,
}

pub type ParserBase_Parser_ParsePropertyInfo =
    ParserBase_ParsePropertyInfo<Parser, ParserTypes_Parser, *const AstRawString>;

impl<Impl: Copy, T: Copy, U: Copy> rt::Destroy for ParserBase_ParsePropertyInfo<Impl, T, U> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserBase_ParsePropertyInfo<Impl, T, U>) {
        ParserBase_ParsePropertyInfo::<Impl, T, U>::dtor(this)
    }
}

impl<Impl: Copy, T: Copy, U: Copy> ParserBase_ParsePropertyInfo<Impl, T, U> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_optional_695cf::<AllowReindexScope, __optional_move_base_AllowReindexScope_0>::__Cr_dtor_c839f(
            &raw mut (*this).allow_reindex_scope,
        );
    }

    #[inline]
    pub unsafe fn ParsePropertyKindFromToken(this: *mut Self, token: Token_Value) -> bool {
        // This returns true, setting the property kind, iff the given token is
        // one which must occur after a property name, indicating that the
        // previous token was in fact a name and not a modifier (like the "get" in
        // "get x").
        match token {
            Token::kColon => {
                (*this).kind = parse_property_kind::kValue;
                return true;
            }
            Token::kComma => {
                (*this).kind = parse_property_kind::kShorthand;
                return true;
            }
            Token::kRightBrace => {
                (*this).kind = parse_property_kind::kShorthandOrClassField;
                return true;
            }
            Token::kAssign => {
                (*this).kind = parse_property_kind::kAssign;
                return true;
            }
            Token::kLeftParen => {
                (*this).kind = parse_property_kind::kMethod;
                return true;
            }
            Token::kMul | Token::kSemicolon | Token::kEos => {
                (*this).kind = parse_property_kind::kClassField;
                return true;
            }
            _ => {}
        }
        false
    }
}

pub type ParserBase_PreParser_ParsePropertyInfo =
    ParserBase_ParsePropertyInfo<PreParser, ParserTypes_PreParser, PreParserIdentifier>;

impl ParserBase_Parser_ParsePropertyInfo {
    #[inline]
    pub unsafe fn new(
        parser: *mut ParserBase_Parser,
        accumulation_scope: *mut AccumulationScope<ParserTypes_Parser, Parser>,
    ) -> Self {
        Self {
            accumulation_scope,
            name: std::ptr::null::<AstRawString>(),
            position: parser_base_property_position::kClassLiteral,
            function_flags: Flags::<u8, u8>::base_new_T_a7beb(parse_function_flag::kIsNormal),
            kind: parse_property_kind::kNotSet,
            is_computed_name: false,
            is_private: false,
            is_static: false,
            is_rest: false,
            allow_reindex_scope:
                __Cr_optional_695cf::<AllowReindexScope, __optional_move_base_AllowReindexScope_0>::__Cr_new_5e35f(),
            _of: std::marker::PhantomData,
        }
    }
}

impl ParserBase_PreParser_ParsePropertyInfo {
    #[inline]
    pub unsafe fn new_ParserBase_PreParser_ptr(
        parser: *mut ParserBase_PreParser,
        accumulation_scope: *mut AccumulationScope<ParserTypes_PreParser, PreParser>,
    ) -> Self {
        Self {
            accumulation_scope,
            name: PreParser::NullIdentifier(),
            position: parser_base_property_position::kClassLiteral,
            function_flags: Flags::<u8, u8>::base_new_T_a7beb(parse_function_flag::kIsNormal),
            kind: parse_property_kind::kNotSet,
            is_computed_name: false,
            is_private: false,
            is_static: false,
            is_rest: false,
            allow_reindex_scope:
                __Cr_optional_695cf::<AllowReindexScope, __optional_move_base_AllowReindexScope_0>::__Cr_new_5e35f(),
            _of: std::marker::PhantomData,
        }
    }
}

impl ParserBase_Parser {
    #[inline(never)]
    pub unsafe fn internal_ReportMessageAt_Location_MessageTemplate_i8_array_ref_1246_9b183<const N: usize>(
        this: *mut Self,
        source_location: Scanner_Location,
        message: MessageTemplate,
        args: *const [i8; N],
    ) {
        PendingCompilationErrorHandler::ReportMessageAt(
            Self::pending_error_handler(Self::impl_(this) as *mut Self),
            source_location.beg_pos,
            source_location.end_pos,
            message,
            args as *const i8,
        );
        Scanner::set_parser_error(Self::scanner(this));
    }
}

impl ParserBase_PreParser {
    #[inline(never)]
    pub unsafe fn internal_ReportMessageAt_Location_MessageTemplate_i8_array_ref_1246_6ef97<const N: usize>(
        this: *mut Self,
        source_location: Scanner_Location,
        message: MessageTemplate,
        args: *const [i8; N],
    ) {
        PendingCompilationErrorHandler::ReportMessageAt(
            PreParser::pending_error_handler(Self::impl_(this)),
            source_location.beg_pos,
            source_location.end_pos,
            message,
            args as *const i8,
        );
        Scanner::set_parser_error(Self::scanner(this));
    }
}

/// Whether we're parsing a single-expression arrow function or something else.
pub type ParserBase_FunctionBodyType = i32;
pub mod parser_base_function_body_type {
    pub const kExpression: i32 = 0;
    pub const kBlock: i32 = 1;
}

pub type ParserBase_SubFunctionKind = u32;
pub const kFunction: ParserBase_SubFunctionKind = 0;
pub const kNonStaticMethod: ParserBase_SubFunctionKind = 1;
pub const kStaticMethod: ParserBase_SubFunctionKind = 2;

pub static ParserBase_FunctionKindForImpl_kFunctionKinds: rt::Const<[[[FunctionKind; 2]; 2]; 3]> = rt::Const::new([
    [
        [function_kind::kNormalFunction, function_kind::kAsyncFunction],
        [function_kind::kGeneratorFunction, function_kind::kAsyncGeneratorFunction],
    ],
    [
        [function_kind::kConciseMethod, function_kind::kAsyncConciseMethod],
        [function_kind::kConciseGeneratorMethod, function_kind::kAsyncConciseGeneratorMethod],
    ],
    [
        [function_kind::kStaticConciseMethod, function_kind::kStaticAsyncConciseMethod],
        [function_kind::kStaticConciseGeneratorMethod, function_kind::kStaticAsyncConciseGeneratorMethod],
    ],
]);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserBase_AcceptINScope<Impl, T, U, V, W, X> {
    pub parser_: *mut ParserBase<Impl, T, U, V, W, X>,
    pub previous_accept_IN_: bool,
    pub _of: std::marker::PhantomData<V>,
}

pub type ParserBase_Parser_AcceptINScope = ParserBase_AcceptINScope<
    Parser,
    FuncNameInferrer,
    AstNodeFactory,
    ParserTypes_Parser,
    ParserFormalParameters,
    *mut BreakableStatement,
>;

impl<Impl: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> rt::Destroy
    for ParserBase_AcceptINScope<Impl, T, U, V, W, X>
{
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserBase_AcceptINScope<Impl, T, U, V, W, X>) {
        ParserBase_AcceptINScope::<Impl, T, U, V, W, X>::dtor(this)
    }
}

pub type ParserBase_PreParser_AcceptINScope = ParserBase_AcceptINScope<
    PreParser,
    PreParserFuncNameInferrer,
    PreParserFactory,
    ParserTypes_PreParser,
    PreParserFormalParameters,
    PreParserStatement,
>;

impl<Impl: Copy, T: Copy, U: Copy, V: Copy, W: Copy, X: Copy> ParserBase_AcceptINScope<Impl, T, U, V, W, X> {
    #[inline]
    pub unsafe fn new(parser: *mut ParserBase<Impl, T, U, V, W, X>, accept_IN: bool) -> Self {
        let this = Self { parser_: parser, previous_accept_IN_: (*parser).accept_IN_, _of: std::marker::PhantomData };
        (*this.parser_).accept_IN_ = accept_IN;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { (*(*this).parser_).accept_IN_ = (*this).previous_accept_IN_; }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserBase_ParameterParsingScope<Impl, T> {
    pub parser_: *mut Impl,
    pub parent_parameters_: *mut T,
}

impl rt::Destroy for ParserBase_ParameterParsingScope<Parser, ParserFormalParameters> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserBase_ParameterParsingScope<Parser, ParserFormalParameters>) {
        ParserBase_ParameterParsingScope::<Parser, ParserFormalParameters>::internal_dtor_93cf3(this)
    }
}

impl rt::Destroy for ParserBase_ParameterParsingScope<PreParser, PreParserFormalParameters> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserBase_ParameterParsingScope<PreParser, PreParserFormalParameters>) {
        ParserBase_ParameterParsingScope::<PreParser, PreParserFormalParameters>::internal_dtor_b1552(this)
    }
}

impl ParserBase_ParameterParsingScope<Parser, ParserFormalParameters> {
    #[inline]
    pub unsafe fn new(parser: *mut Parser, parameters: *mut ParserFormalParameters) -> Self {
        let mut this = Self { parser_: parser, parent_parameters_: std::ptr::null_mut::<ParserFormalParameters>() };
        this.parent_parameters_ = (*this.parser_).base.parameters_;
        (*this.parser_).base.parameters_ = parameters;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_93cf3(this: *mut Self) {
        (*(*this).parser_).base.parameters_ = (*this).parent_parameters_;
    }
}

impl ParserBase_ParameterParsingScope<PreParser, PreParserFormalParameters> {
    #[inline]
    pub unsafe fn new_PreParser_ptr(parser: *mut PreParser, parameters: *mut PreParserFormalParameters) -> Self {
        let mut this = Self { parser_: parser, parent_parameters_: std::ptr::null_mut::<PreParserFormalParameters>() };
        this.parent_parameters_ = (*this.parser_).base.parameters_;
        (*this.parser_).base.parameters_ = parameters;
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_b1552(this: *mut Self) {
        (*(*this).parser_).base.parameters_ = (*this).parent_parameters_;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserBase_FunctionParsingScope<Impl, T> {
    pub parser_: *mut Impl,
    pub expression_scope_: *mut ExpressionScope<T, Impl>,
    pub _of: std::marker::PhantomData<T>,
}

impl rt::Destroy for ParserBase_FunctionParsingScope<Parser, ParserTypes_Parser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserBase_FunctionParsingScope<Parser, ParserTypes_Parser>) {
        ParserBase_FunctionParsingScope::<Parser, ParserTypes_Parser>::internal_dtor_d3e8d(this)
    }
}

impl rt::Destroy for ParserBase_FunctionParsingScope<PreParser, ParserTypes_PreParser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParserBase_FunctionParsingScope<PreParser, ParserTypes_PreParser>) {
        ParserBase_FunctionParsingScope::<PreParser, ParserTypes_PreParser>::internal_dtor_a1cbf(this)
    }
}

impl ParserBase_FunctionParsingScope<Parser, ParserTypes_Parser> {
    #[inline]
    pub unsafe fn new(parser: *mut Parser) -> Self {
        let mut this = Self {
            parser_: parser,
            expression_scope_: std::ptr::null_mut::<ExpressionScope<ParserTypes_Parser, Parser>>(),
            _of: std::marker::PhantomData,
        };
        this.expression_scope_ = (*this.parser_).base.expression_scope_;
        (*this.parser_).base.expression_scope_ = std::ptr::null_mut::<ExpressionScope<ParserTypes_Parser, Parser>>();
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_d3e8d(this: *mut Self) {
        (*(*this).parser_).base.expression_scope_ = (*this).expression_scope_;
    }
}

impl ParserBase_FunctionParsingScope<PreParser, ParserTypes_PreParser> {
    #[inline]
    pub unsafe fn new_PreParser_ptr(parser: *mut PreParser) -> Self {
        let mut this = Self {
            parser_: parser,
            expression_scope_: std::ptr::null_mut::<ExpressionScope<ParserTypes_PreParser, PreParser>>(),
            _of: std::marker::PhantomData,
        };
        this.expression_scope_ = (*this.parser_).base.expression_scope_;
        (*this.parser_).base.expression_scope_ =
            std::ptr::null_mut::<ExpressionScope<ParserTypes_PreParser, PreParser>>();
        this
    }

    #[inline]
    pub unsafe fn internal_dtor_a1cbf(this: *mut Self) {
        (*(*this).parser_).base.expression_scope_ = (*this).expression_scope_;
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
pub struct ParserBase_NextArrowFunctionInfo<Impl> {
    pub strict_parameter_error_location: Scanner_Location,
    pub strict_parameter_error_message: MessageTemplate,
    pub scope: *mut DeclarationScope,
    pub function_literal_id: i32,
    pub could_be_immediately_invoked: bool,
    pub allow_reindex_scope: *const AllowReindexScope,
    pub _of: std::marker::PhantomData<Impl>,
}

impl<Impl: Copy> ParserBase_NextArrowFunctionInfo<Impl> {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            strict_parameter_error_location: Scanner_Location::invalid(),
            strict_parameter_error_message: message_template::kNone,
            scope: std::ptr::null_mut::<DeclarationScope>(),
            function_literal_id: -1,
            could_be_immediately_invoked: false,
            allow_reindex_scope: std::ptr::null::<AllowReindexScope>(),
            _of: std::marker::PhantomData,
        }
    }

    #[inline]
    pub unsafe fn Reset(this: *mut Self) {
        (*this).scope = std::ptr::null_mut::<DeclarationScope>();
        (*this).function_literal_id = -1;
        Self::ClearStrictParameterError(this);
        (*this).could_be_immediately_invoked = false;
        (*this).allow_reindex_scope = std::ptr::null::<AllowReindexScope>();
    }

    /// Tracks strict-mode parameter violations of sloppy-mode arrow heads in
    /// case the function ends up becoming strict mode. Only one global place to
    /// track this is necessary since arrow functions with none-simple parameters
    /// cannot become strict-mode later on.
    #[inline]
    pub unsafe fn ClearStrictParameterError(this: *mut Self) {
        (*this).strict_parameter_error_location = Scanner_Location::invalid();
        (*this).strict_parameter_error_message = message_template::kNone;
    }
}

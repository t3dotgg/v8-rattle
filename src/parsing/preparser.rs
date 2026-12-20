// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/preparser.cc, src/parsing/preparser.h

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_isolate::Isolate_UseCounterFeature;
use crate::lib::__vector::vector::vector_void_ptr;
use crate::opaque::InferNameTag;
use crate::src::ast::ast::{
    AstNodeFactory, ClassLiteralProperty, ClassLiteralProperty_Kind, Declaration, ForEachStatement_VisitMode,
    FunctionLiteral_EagerCompileHint, FunctionLiteral_ParameterFlag, IteratorType, ObjectLiteralProperty_Kind,
    Suspend_OnAbruptResume, VariableProxy, VariableProxy_BindingMode,
};
use crate::src::ast::ast_function_literal_id_reindexer::AllowReindexScope;
use crate::src::ast::ast_source_ranges::SourceRange;
use crate::src::ast::ast_value_factory::{AstRawString, AstValueFactory};
use crate::src::ast::scopes::{ClassScope, DeclarationScope, PrivateNameScopeIterator, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::bit_field::{
    BitField_CatchPrediction_0_3, BitField_ExpressionType_4_4, BitField_Type_4_8, BitField_bool_3_1, base_kShift_148a0,
    base_kShift_185f4, base_kShift_26d4c,
};
use crate::src::base::bounds::base_IsInRange_T_T_T_20_971a3;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::platform::elapsed_timer::ElapsedTimer;
use crate::src::base::platform::time::TimeDelta;
use crate::src::base::strong_alias::StrongAlias;
use crate::src::base::threaded_list::ThreadedListBase_Declaration_EmptyBase;
use crate::src::common::globals::{
    InitializationFlag, IsLexicalVariableMode, IsStaticFlag, LanguageMode, NORMAL_VARIABLE,
    SLOPPY_BLOCK_FUNCTION_VARIABLE, VariableKind, VariableMode, is_sloppy, is_static_flag, is_strict,
    kNoSourcePosition, language_mode, repl_mode, variable_mode,
};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::flags::flags::v8_flags;
use crate::src::logging::log::V8FileLogger;
use crate::src::logging::runtime_call_stats::RuntimeCallStats;
use crate::src::objects::function_kind::{FunctionKind, IsArrowFunction, IsConciseMethod, function_kind};
use crate::src::objects::function_syntax_kind::{FunctionSyntaxKind, function_syntax_kind};
use crate::src::parsing::expression_scope::{ExpressionScope, ParameterDeclarationParsingScope};
use crate::src::parsing::parse_info::UnoptimizedCompileFlags;
use crate::src::parsing::parser_base::{
    FormalParametersBase, FunctionNameValidity, ParserBase_BlockState, ParserBase_CatchInfo,
    ParserBase_DeclarationParsingResult, ParserBase_ForInfo, ParserBase_FunctionParsingScope, ParserBase_FunctionState,
    ParserBase_PreParser, ParserBase_PreParser_ClassInfo, parser_base_function_body_type,
};
use crate::src::parsing::pending_compilation_error_handler::PendingCompilationErrorHandler;
use crate::src::parsing::preparse_data::{
    PreparseDataBuilder, PreparseDataBuilder_DataGatheringScope, ProducedPreparseData,
};
use crate::src::parsing::preparser_logger::PreParserLogger;
use crate::src::parsing::scanner::{Scanner, Scanner_Location};
use crate::src::parsing::token::{Token, Token_Value};
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_list::ZoneList;

pub unsafe fn GetIdentifierHelper(
    scanner: *mut Scanner,
    string: *const AstRawString,
    avf: *mut AstValueFactory,
) -> PreParserIdentifier {
    // These symbols require slightly different treatement:
    // - regular keywords (async, etc.; treated in 1st switch.)
    // - 'contextual' keywords (and may contain escaped; treated in 2nd switch.)
    // - 'contextual' keywords, but may not be escaped (3rd switch).
    match Scanner::current_token(scanner) {
        Token::kAsync => return PreParserIdentifier::Async(),
        Token::kPrivateName => return PreParserIdentifier::PrivateName(),
        _ => {}
    }
    if string == AstValueFactory::constructor_string(avf) {
        return PreParserIdentifier::Constructor();
    }
    if string == AstValueFactory::eval_string(avf) {
        return PreParserIdentifier::Eval();
    }
    if string == AstValueFactory::arguments_string(avf) {
        return PreParserIdentifier::Arguments();
    }
    PreParserIdentifier::Default_()
}

impl PreParser {
    pub unsafe fn GetIdentifier(this: *const Self) -> PreParserIdentifier {
        let result = Scanner::CurrentSymbol(
            ParserBase_PreParser::scanner(this as *const ParserBase_PreParser),
            ParserBase_PreParser::ast_value_factory(this as *const ParserBase_PreParser),
        );
        let mut symbol = GetIdentifierHelper(
            ParserBase_PreParser::scanner(this as *const ParserBase_PreParser),
            result,
            ParserBase_PreParser::ast_value_factory(this as *const ParserBase_PreParser),
        );
        symbol.string_ = result;
        symbol
    }

    pub unsafe fn PreParseProgram(this: *mut Self) -> PreParser_PreParseResult {
        let mut scope = ParserBase_PreParser::NewScriptScope(this as *const ParserBase_PreParser, repl_mode::kNo);
        // ModuleDeclarationInstantiation for Source Text Module Records creates a
        // new Module Environment Record whose outer lexical environment record is
        // the global scope.
        if (*ParserBase_PreParser::flags(this as *const ParserBase_PreParser)).is_module() {
            scope = ParserBase_PreParser::NewModuleScope(this as *const ParserBase_PreParser, scope)
                as *mut DeclarationScope;
        }
        rt::local!(top_scope, ParserBase_FunctionState<Self, PreParserStatement>);
        ParserBase_FunctionState::<Self, PreParserStatement>::ctor(
            top_scope,
            &raw mut (*this).base.function_state_,
            &raw mut (*this).base.scope_,
            scope,
        );
        let _top_scope = rt::guard(top_scope);
        (*this).base.original_scope_ = (*this).base.scope_;
        let start_position = ParserBase_PreParser::peek_position(this as *const ParserBase_PreParser);
        let mut body =
            PreParserScopedStatementList::new(ParserBase_PreParser::pointer_buffer(this as *mut ParserBase_PreParser));
        ParserBase_PreParser::ParseStatementList(this as *mut ParserBase_PreParser, &raw mut body, Token::kEos);
        ParserBase_PreParser::internal_CheckConflictingVarDeclarations_DeclarationScope_ptr_c4a35(
            this as *mut ParserBase_PreParser,
            scope,
        );
        (*this).base.original_scope_ = std::ptr::null_mut::<Scope>();
        if ParserBase_PreParser::stack_overflow(this as *const ParserBase_PreParser) {
            return Self::kPreParseStackOverflow;
        }
        if is_strict(ParserBase_PreParser::language_mode(this as *mut ParserBase_PreParser)) {
            ParserBase_PreParser::internal_CheckStrictOctalLiteral_i32_i32_7ddcd(
                this as *mut ParserBase_PreParser,
                start_position,
                (*Scanner::location(ParserBase_PreParser::scanner(this as *const ParserBase_PreParser))).end_pos,
            );
        }
        Self::kPreParseSuccess
    }
}

impl PreParserFormalParameters {
    pub unsafe fn ValidateDuplicate(this: *const Self, preparser: *mut PreParser) {
        if (*this).has_duplicate_ {
            PreParser::ReportUnidentifiableError(preparser);
        }
    }

    pub unsafe fn ValidateStrictMode(this: *const Self, preparser: *mut PreParser) {
        if (*this).strict_parameter_error_ {
            PreParser::ReportUnidentifiableError(preparser);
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
    pub unsafe fn PreParseFunction(
        this: *mut Self,
        function_literal_id: i32,
        function_name: *const AstRawString,
        kind: FunctionKind,
        function_syntax_kind: FunctionSyntaxKind,
        function_scope: *mut DeclarationScope,
        use_counts: *mut i32,
        produced_preparse_data: *mut *mut ProducedPreparseData,
    ) -> PreParser_PreParseResult {
        (*this).use_counts_ = use_counts;
        let mut formals = PreParserFormalParameters::new(function_scope);
        ParserBase_PreParser::ResetInfoId(this as *mut ParserBase_PreParser, function_literal_id);
        // The caller passes the function_scope which is not yet inserted into the
        // scope stack. All scopes above the function_scope are ignored by the
        // PreParser.
        rt::local!(function_state, ParserBase_FunctionState<Self, PreParserStatement>);
        ParserBase_FunctionState::<Self, PreParserStatement>::ctor(
            function_state,
            &raw mut (*this).base.function_state_,
            &raw mut (*this).base.scope_,
            function_scope,
        );
        let _function_state = rt::guard(function_state);
        // Start collecting data for a new function which might contain skippable
        // functions.
        let mut preparse_data_builder_scope = PreparseDataBuilder_DataGatheringScope::new(this);
        let _preparse_data_builder_scope = rt::guard(&raw mut preparse_data_builder_scope);
        if IsArrowFunction(kind) {
            formals.is_simple = DeclarationScope::has_simple_parameters(function_scope);
        } else {
            PreparseDataBuilder_DataGatheringScope::Start(&raw mut preparse_data_builder_scope, function_scope);
            // Parse non-arrow function parameters. For arrow functions, the parameters
            // have already been parsed.
            rt::local!(formals_scope, ParameterDeclarationParsingScope<ParserTypes_PreParser, Self>);
            ParameterDeclarationParsingScope::<ParserTypes_PreParser, Self>::ctor_PreParser_ptr(formals_scope, this);
            let _formals_scope = rt::guard(formals_scope);
            // We return kPreParseSuccess in failure cases too - errors are retrieved
            // separately by Parser::SkipLazyFunctionBody.
            ParserBase_PreParser::ParseFormalParameterList_PreParserFormalParameters_ptr(
                this as *mut ParserBase_PreParser,
                &raw mut formals,
            );
            if ParameterDeclarationParsingScope::<ParserTypes_PreParser, Self>::has_duplicate(formals_scope) {
                PreParserFormalParameters::set_has_duplicate(&raw mut formals);
            }
            if !formals.is_simple {
                Self::BuildParameterInitializationBlock(this, &raw const formals);
            }
            ParserBase_PreParser::internal_Expect_Value_27928(this as *mut ParserBase_PreParser, Token::kRightParen);
            let formals_end_position =
                (*Scanner::location(ParserBase_PreParser::scanner(this as *const ParserBase_PreParser))).end_pos;
            ParserBase_PreParser::internal_CheckArityRestrictions_i32_FunctionKind_bool_i32_i32_e8715(
                this as *mut ParserBase_PreParser,
                formals.arity,
                kind,
                formals.has_rest,
                Scope::start_position(function_scope as *const Scope),
                formals_end_position,
            );
        }
        ParserBase_PreParser::internal_Expect_Value_27928(this as *mut ParserBase_PreParser, Token::kLeftBrace);
        let mut inner_scope = function_scope;
        if !formals.is_simple {
            inner_scope = ParserBase_PreParser::NewVarblockScope(this as *const ParserBase_PreParser);
            Scope::set_start_position(
                inner_scope as *mut Scope,
                ParserBase_PreParser::position(this as *const ParserBase_PreParser),
            );
        }
        {
            let _block_state = rt::scoped(ParserBase_BlockState::<Self>::new_Scope_ptr_ptr(
                &raw mut (*this).base.scope_,
                inner_scope as *mut Scope,
            ));
            Self::ParseStatementListAndLogFunction(this, function_literal_id, &raw mut formals);
        }
        let mut allow_duplicate_parameters = false;
        ParserBase_PreParser::internal_CheckConflictingVarDeclarations_DeclarationScope_ptr_c4a35(
            this as *mut ParserBase_PreParser,
            inner_scope,
        );
        if formals.is_simple {
            if !ParserBase_PreParser::has_error(this as *const ParserBase_PreParser)
                && is_sloppy(Scope::language_mode(function_scope as *const Scope))
            {
                DeclarationScope::HoistSloppyBlockFunctions(function_scope, std::ptr::null_mut::<AstNodeFactory>());
            }
            allow_duplicate_parameters =
                is_sloppy(Scope::language_mode(function_scope as *const Scope)) && !IsConciseMethod(kind);
        } else {
            Self::SetLanguageMode(
                this,
                function_scope as *mut Scope,
                Scope::language_mode(inner_scope as *const Scope),
            );
            if !ParserBase_PreParser::has_error(this as *const ParserBase_PreParser) {
                if is_sloppy(Scope::language_mode(inner_scope as *const Scope)) {
                    DeclarationScope::HoistSloppyBlockFunctions(inner_scope, std::ptr::null_mut::<AstNodeFactory>());
                }
                Scope::set_end_position(
                    inner_scope as *mut Scope,
                    (*Scanner::peek_location(ParserBase_PreParser::scanner(this as *const ParserBase_PreParser)))
                        .end_pos,
                );
                if !Scope::FinalizeBlockScope(inner_scope as *mut Scope).is_null() {
                    let conflict = Scope::FindVariableDeclaredIn(
                        inner_scope as *mut Scope,
                        function_scope as *mut Scope,
                        variable_mode::kLastLexicalVariableMode,
                    );
                    if !conflict.is_null() {
                        Self::ReportVarRedeclarationIn(this, conflict, inner_scope as *mut Scope);
                    }
                }
            }
        }
        (*this).use_counts_ = std::ptr::null_mut::<i32>();
        if ParserBase_PreParser::stack_overflow(this as *const ParserBase_PreParser) {
            return Self::kPreParseStackOverflow;
        }
        if !IsArrowFunction(kind) {
            // Validate parameter names. We can do this only after parsing the
            // function, since the function can declare itself strict.
            ParserBase_PreParser::ValidateFormalParameters_PreParserFormalParameters_ref(
                this as *mut ParserBase_PreParser,
                ParserBase_PreParser::language_mode(this as *mut ParserBase_PreParser),
                &raw const formals,
                allow_duplicate_parameters,
            );
        }
        if PendingCompilationErrorHandler::has_error_unidentifiable_by_preparser(Self::pending_error_handler(this)) {
            return Self::kPreParseNotIdentifiableError;
        } else if !ParserBase_PreParser::has_error(this as *const ParserBase_PreParser) {
            if !IsArrowFunction(kind) {
                // Declare arguments after parsing the function since lexical
                // 'arguments' masks the arguments object. Declare arguments before
                // declaring the function var since the arguments object masks 'function
                // arguments'.
                DeclarationScope::DeclareArguments(
                    function_scope,
                    ParserBase_PreParser::ast_value_factory(this as *const ParserBase_PreParser),
                );
                Self::DeclareFunctionNameVar(this, function_name, function_syntax_kind, function_scope);
                if PreparseDataBuilder::HasData((*this).preparse_data_builder_) {
                    *produced_preparse_data = ProducedPreparseData::For_PreparseDataBuilder_ptr(
                        (*this).preparse_data_builder_,
                        ParserBase_PreParser::main_zone(this as *const ParserBase_PreParser),
                    );
                }
            }
            if PendingCompilationErrorHandler::has_error_unidentifiable_by_preparser(Self::pending_error_handler(this))
            {
                return Self::kPreParseNotIdentifiableError;
            }
        }
        if is_strict(Scope::language_mode(function_scope as *const Scope)) {
            let end_pos =
                (*Scanner::location(ParserBase_PreParser::scanner(this as *const ParserBase_PreParser))).end_pos;
            ParserBase_PreParser::internal_CheckStrictOctalLiteral_i32_i32_7ddcd(
                this as *mut ParserBase_PreParser,
                Scope::start_position(function_scope as *const Scope),
                end_pos,
            );
        }
        Self::kPreParseSuccess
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

    pub unsafe fn ParseFunctionLiteral(
        this: *mut Self,
        function_name: PreParserIdentifier,
        function_name_location: Scanner_Location,
        function_name_validity: FunctionNameValidity,
        kind: FunctionKind,
        function_token_pos: i32,
        function_syntax_kind: FunctionSyntaxKind,
        mut language_mode: LanguageMode,
        arguments_for_wrapped_function: *mut ZoneList<*const AstRawString>,
    ) -> PreParserExpression {
        let _function_parsing_scope =
            rt::scoped(ParserBase_FunctionParsingScope::<Self, ParserTypes_PreParser>::new_PreParser_ptr(this));
        // Wrapped functions are not parsed in the preparser.
        let mut timer = ElapsedTimer::new();
        if (*v8_flags.p()).log_function_events.to_bool() {
            ElapsedTimer::Start(&raw mut timer);
        }
        let function_scope = ParserBase_PreParser::NewFunctionScope(
            this as *const ParserBase_PreParser,
            kind,
            std::ptr::null_mut::<Zone>(),
        );
        Scope::SetLanguageMode(function_scope as *mut Scope, language_mode);
        if function_syntax_kind == function_syntax_kind::kDeclaration {
            Scope::set_is_hoisted_in_context(function_scope as *mut Scope, true);
        }
        let function_literal_id = ParserBase_PreParser::GetNextInfoId(this as *mut ParserBase_PreParser);
        // Start collecting data for a new function which might contain skippable
        // functions.
        let skippable_function: bool;
        {
            let mut preparse_data_builder_scope = PreparseDataBuilder_DataGatheringScope::new(this);
            let _preparse_data_builder_scope = rt::guard(&raw mut preparse_data_builder_scope);
            skippable_function = !ParserBase_FunctionState::<Self, PreParserStatement>::next_function_is_likely_called(
                (*this).base.function_state_,
            ) && !(*this).preparse_data_builder_.is_null();
            if skippable_function {
                PreparseDataBuilder_DataGatheringScope::Start(&raw mut preparse_data_builder_scope, function_scope);
            }
            rt::local!(function_state, ParserBase_FunctionState<Self, PreParserStatement>);
            ParserBase_FunctionState::<Self, PreParserStatement>::ctor(
                function_state,
                &raw mut (*this).base.function_state_,
                &raw mut (*this).base.scope_,
                function_scope,
            );
            let _function_state = rt::guard(function_state);
            ParserBase_PreParser::internal_Expect_Value_27928(this as *mut ParserBase_PreParser, Token::kLeftParen);
            let start_position = ParserBase_PreParser::position(this as *const ParserBase_PreParser);
            Scope::set_start_position(function_scope as *mut Scope, start_position);
            let mut formals = PreParserFormalParameters::new(function_scope);
            {
                rt::local!(formals_scope, ParameterDeclarationParsingScope<ParserTypes_PreParser, Self>);
                ParameterDeclarationParsingScope::<ParserTypes_PreParser, Self>::ctor_PreParser_ptr(
                    formals_scope,
                    this,
                );
                let _formals_scope = rt::guard(formals_scope);
                ParserBase_PreParser::ParseFormalParameterList_PreParserFormalParameters_ptr(
                    this as *mut ParserBase_PreParser,
                    &raw mut formals,
                );
                if ParameterDeclarationParsingScope::<ParserTypes_PreParser, Self>::has_duplicate(formals_scope) {
                    PreParserFormalParameters::set_has_duplicate(&raw mut formals);
                }
            }
            ParserBase_PreParser::internal_Expect_Value_27928(this as *mut ParserBase_PreParser, Token::kRightParen);
            let formals_end_position =
                (*Scanner::location(ParserBase_PreParser::scanner(this as *const ParserBase_PreParser))).end_pos;
            ParserBase_PreParser::internal_CheckArityRestrictions_i32_FunctionKind_bool_i32_i32_e8715(
                this as *mut ParserBase_PreParser,
                formals.arity,
                kind,
                formals.has_rest,
                start_position,
                formals_end_position,
            );
            ParserBase_PreParser::internal_Expect_Value_27928(this as *mut ParserBase_PreParser, Token::kLeftBrace);
            // Parse function body.
            let mut body = PreParserScopedStatementList::new(ParserBase_PreParser::pointer_buffer(
                this as *mut ParserBase_PreParser,
            ));
            let pos: i32 = if function_token_pos == kNoSourcePosition {
                ParserBase_PreParser::peek_position(this as *const ParserBase_PreParser)
            } else {
                function_token_pos
            };
            ParserBase_PreParser::ParseFunctionBody_PreParserScopedStatementList_ptr(
                this as *mut ParserBase_PreParser,
                &raw mut body,
                function_name,
                pos,
                &raw const formals,
                kind,
                function_syntax_kind,
                parser_base_function_body_type::kBlock,
            );
            // Parsing the body may change the language mode in our scope.
            language_mode = Scope::language_mode(function_scope as *const Scope);
            // Validate name and parameter names. We can do this only after parsing the
            // function, since the function can declare itself strict.
            ParserBase_PreParser::CheckFunctionName_PreParserIdentifier(
                this as *mut ParserBase_PreParser,
                language_mode,
                function_name,
                function_name_validity,
                &raw const function_name_location,
            );
            if is_strict(language_mode) {
                ParserBase_PreParser::internal_CheckStrictOctalLiteral_i32_i32_7ddcd(
                    this as *mut ParserBase_PreParser,
                    start_position,
                    ParserBase_PreParser::end_position(this as *const ParserBase_PreParser),
                );
            }
            if skippable_function {
                PreparseDataBuilder_DataGatheringScope::SetSkippableFunction(
                    &raw mut preparse_data_builder_scope,
                    function_scope,
                    formals.function_length,
                    ParserBase_PreParser::GetLastInfoId(this as *const ParserBase_PreParser)
                        .wrapping_sub(function_literal_id),
                );
            }
        }
        if (*v8_flags.p()).log_function_events.to_bool() {
            let ms = TimeDelta::InMillisecondsF(&ElapsedTimer::Elapsed(&raw const timer));
            let event_name: *const i8 = c"preparse-resolution".as_ptr();
            // We might not always get a function name here. However, it can be easily
            // reconstructed from the script id and the byte range in the log processor.
            let mut name: *const i8 = rt::EMPTY.as_ptr();
            let mut name_byte_length: usize = 0;
            let mut is_one_byte = true;
            let string = function_name.string_;
            if !string.is_null() {
                name = AstRawString::raw_data(string) as *const i8;
                name_byte_length = AstRawString::byte_length(string) as usize;
                is_one_byte = AstRawString::is_one_byte(string);
            }
            V8FileLogger::FunctionEvent_i8_ptr(
                (*this).base.v8_file_logger_,
                event_name,
                (*ParserBase_PreParser::flags(this as *const ParserBase_PreParser)).script_id(),
                ms,
                Scope::start_position(function_scope as *const Scope),
                Scope::end_position(function_scope as *const Scope),
                name,
                name_byte_length,
                is_one_byte,
            );
        }
        PreParserExpression::Default_()
    }

    pub unsafe fn ParseStatementListAndLogFunction(
        this: *mut Self,
        function_literal_id: i32,
        formals: *mut PreParserFormalParameters,
    ) {
        let mut body =
            PreParserScopedStatementList::new(ParserBase_PreParser::pointer_buffer(this as *mut ParserBase_PreParser));
        ParserBase_PreParser::ParseStatementList(this as *mut ParserBase_PreParser, &raw mut body, Token::kRightBrace);
        // Position right after terminal '}'.
        let body_end =
            (*Scanner::peek_location(ParserBase_PreParser::scanner(this as *const ParserBase_PreParser))).end_pos;
        PreParserLogger::LogFunction(
            &raw mut (*this).log_,
            body_end,
            FormalParametersBase::num_parameters(formals as *const FormalParametersBase),
            (*formals).function_length,
            ParserBase_PreParser::GetLastInfoId(this as *const ParserBase_PreParser).wrapping_sub(function_literal_id),
        );
    }

    pub unsafe fn BuildParameterInitializationBlock(
        this: *mut Self,
        parameters: *const PreParserFormalParameters,
    ) -> PreParserBlock {
        PreParserBlock::Default_()
    }

    pub unsafe fn IdentifierEquals(
        this: *mut Self,
        identifier: *const PreParserIdentifier,
        other: *const AstRawString,
    ) -> bool {
        (*identifier).string_ == other
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserIdentifier {
    pub string_: *const AstRawString,
    pub type_: PreParserIdentifier_Type,
}

impl PreParserIdentifier {
    #[inline]
    pub unsafe fn new() -> Self { Self { string_: std::ptr::null::<AstRawString>(), type_: Self::kUnknownIdentifier } }

    #[inline]
    pub unsafe fn Default_() -> Self { Self::new_Type(Self::kUnknownIdentifier) }

    #[inline]
    pub unsafe fn Null() -> Self { Self::new_Type(Self::kNullIdentifier) }

    #[inline]
    pub unsafe fn Eval() -> Self { Self::new_Type(Self::kEvalIdentifier) }

    #[inline]
    pub unsafe fn Arguments() -> Self { Self::new_Type(Self::kArgumentsIdentifier) }

    #[inline]
    pub unsafe fn Constructor() -> Self { Self::new_Type(Self::kConstructorIdentifier) }

    #[inline]
    pub unsafe fn Async() -> Self { Self::new_Type(Self::kAsyncIdentifier) }

    #[inline]
    pub unsafe fn PrivateName() -> Self { Self::new_Type(Self::kPrivateNameIdentifier) }

    #[inline]
    pub unsafe fn IsNull(self) -> bool { self.type_ == Self::kNullIdentifier }

    #[inline]
    pub unsafe fn IsEval(self) -> bool { self.type_ == Self::kEvalIdentifier }

    #[inline]
    pub unsafe fn IsArguments(self) -> bool { self.type_ == Self::kArgumentsIdentifier }

    #[inline]
    pub unsafe fn IsEvalOrArguments(self) -> bool {
        base_IsInRange_T_T_T_20_971a3(self.type_, Self::kEvalIdentifier, Self::kArgumentsIdentifier)
    }

    #[inline]
    pub unsafe fn IsConstructor(self) -> bool { self.type_ == Self::kConstructorIdentifier }

    #[inline]
    pub unsafe fn IsPrivateName(self) -> bool { self.type_ == Self::kPrivateNameIdentifier }
}

pub type PreParserIdentifier_Type = u8;
impl PreParserIdentifier {
    pub const kNullIdentifier: PreParserIdentifier_Type = 0;
    pub const kUnknownIdentifier: PreParserIdentifier_Type = 1;
    pub const kEvalIdentifier: PreParserIdentifier_Type = 2;
    pub const kArgumentsIdentifier: PreParserIdentifier_Type = 3;
    pub const kConstructorIdentifier: PreParserIdentifier_Type = 4;
    pub const kAsyncIdentifier: PreParserIdentifier_Type = 5;
    pub const kPrivateNameIdentifier: PreParserIdentifier_Type = 6;

    #[inline]
    pub unsafe fn new_Type(type_: PreParserIdentifier_Type) -> Self {
        Self { string_: std::ptr::null::<AstRawString>(), type_ }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserExpression {
    pub code_: u32,
}

impl PreParserExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { code_: BitField_CatchPrediction_0_3::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(Self::kNull) }
    }

    #[inline]
    pub unsafe fn Null() -> Self { Self::new() }

    #[inline]
    pub unsafe fn Failure() -> Self {
        Self::new_u32(BitField_CatchPrediction_0_3::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(Self::kFailure))
    }

    #[inline]
    pub unsafe fn Default_() -> Self {
        Self::new_u32(
            BitField_CatchPrediction_0_3::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(Self::kExpression)
                | BitField_ExpressionType_4_4::base_encode_T_ab1f7::<{ base_kShift_148a0 }>(Self::kDefaultExpression),
        )
    }

    #[inline]
    pub unsafe fn FromIdentifier(id: PreParserIdentifier) -> Self {
        Self::new_u32(
            BitField_CatchPrediction_0_3::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(Self::kIdentifierExpression)
                | BitField_Type_4_8::base_encode_T_32665::<{ base_kShift_148a0 }>(id.type_),
        )
    }

    #[inline]
    pub unsafe fn Assignment() -> Self {
        Self::new_u32(
            BitField_CatchPrediction_0_3::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(Self::kExpression)
                | BitField_ExpressionType_4_4::base_encode_T_ab1f7::<{ base_kShift_148a0 }>(Self::kAssignment),
        )
    }

    #[inline]
    pub unsafe fn ObjectLiteral() -> Self {
        Self::new_u32(BitField_CatchPrediction_0_3::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(
            Self::kArrayOrObjectLiteralExpression,
        ))
    }

    #[inline]
    pub unsafe fn ArrayLiteral() -> Self {
        Self::new_u32(BitField_CatchPrediction_0_3::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(
            Self::kArrayOrObjectLiteralExpression,
        ))
    }

    #[inline]
    pub unsafe fn StringLiteral() -> Self {
        Self::new_u32(BitField_CatchPrediction_0_3::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(
            Self::kStringLiteralExpression,
        ))
    }

    #[inline]
    pub unsafe fn This() -> Self {
        Self::new_u32(
            BitField_CatchPrediction_0_3::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(Self::kExpression)
                | BitField_ExpressionType_4_4::base_encode_T_ab1f7::<{ base_kShift_148a0 }>(Self::kThisExpression),
        )
    }

    #[inline]
    pub unsafe fn ThisPrivateReference() -> Self {
        Self::new_u32(
            BitField_CatchPrediction_0_3::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(Self::kExpression)
                | BitField_ExpressionType_4_4::base_encode_T_ab1f7::<{ base_kShift_148a0 }>(
                    Self::kThisPrivateReferenceExpression,
                ),
        )
    }

    #[inline]
    pub unsafe fn ThisProperty() -> Self {
        Self::new_u32(
            BitField_CatchPrediction_0_3::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(Self::kExpression)
                | BitField_ExpressionType_4_4::base_encode_T_ab1f7::<{ base_kShift_148a0 }>(
                    Self::kThisPropertyExpression,
                ),
        )
    }

    #[inline]
    pub unsafe fn Property() -> Self {
        Self::new_u32(
            BitField_CatchPrediction_0_3::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(Self::kExpression)
                | BitField_ExpressionType_4_4::base_encode_T_ab1f7::<{ base_kShift_148a0 }>(Self::kPropertyExpression),
        )
    }

    #[inline]
    pub unsafe fn PrivateReference() -> Self {
        Self::new_u32(
            BitField_CatchPrediction_0_3::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(Self::kExpression)
                | BitField_ExpressionType_4_4::base_encode_T_ab1f7::<{ base_kShift_148a0 }>(
                    Self::kPrivateReferenceExpression,
                ),
        )
    }

    #[inline]
    pub unsafe fn OptionalChainPrivateReference() -> Self {
        Self::new_u32(
            BitField_CatchPrediction_0_3::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(Self::kExpression)
                | BitField_ExpressionType_4_4::base_encode_T_ab1f7::<{ base_kShift_148a0 }>(
                    Self::kOptionalChainPrivateReferenceExpression,
                ),
        )
    }

    #[inline]
    pub unsafe fn Call() -> Self {
        Self::new_u32(
            BitField_CatchPrediction_0_3::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(Self::kExpression)
                | BitField_ExpressionType_4_4::base_encode_T_ab1f7::<{ base_kShift_148a0 }>(Self::kCallExpression),
        )
    }

    #[inline]
    pub unsafe fn CallEval() -> Self {
        Self::new_u32(
            BitField_CatchPrediction_0_3::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(Self::kExpression)
                | BitField_ExpressionType_4_4::base_encode_T_ab1f7::<{ base_kShift_148a0 }>(Self::kCallEvalExpression),
        )
    }

    #[inline]
    pub unsafe fn ImportCall() -> Self {
        Self::new_u32(
            BitField_CatchPrediction_0_3::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(Self::kExpression)
                | BitField_ExpressionType_4_4::base_encode_T_ab1f7::<{ base_kShift_148a0 }>(
                    Self::kImportCallExpression,
                ),
        )
    }

    #[inline]
    pub unsafe fn SuperCallReference() -> Self {
        Self::new_u32(
            BitField_CatchPrediction_0_3::base_encode_T_ab1f7::<{ base_kShift_185f4 }>(Self::kExpression)
                | BitField_ExpressionType_4_4::base_encode_T_ab1f7::<{ base_kShift_148a0 }>(Self::kSuperCallReference),
        )
    }

    #[inline]
    pub unsafe fn IsNull(self) -> bool {
        BitField_CatchPrediction_0_3::base_decode_u32_f0a0f::<
            { BitField_CatchPrediction_0_3::base_kMask_38f3c },
            { base_kShift_185f4 },
        >(self.code_)
            == Self::kNull
    }

    #[inline]
    pub unsafe fn IsFailureExpression(self) -> bool {
        BitField_CatchPrediction_0_3::base_decode_u32_f0a0f::<
            { BitField_CatchPrediction_0_3::base_kMask_38f3c },
            { base_kShift_185f4 },
        >(self.code_)
            == Self::kFailure
    }

    #[inline]
    pub unsafe fn IsIdentifier(self) -> bool {
        BitField_CatchPrediction_0_3::base_decode_u32_f0a0f::<
            { BitField_CatchPrediction_0_3::base_kMask_38f3c },
            { base_kShift_185f4 },
        >(self.code_)
            == Self::kIdentifierExpression
    }

    #[inline]
    pub unsafe fn AsIdentifier(self) -> PreParserIdentifier {
        PreParserIdentifier::new_Type(BitField_Type_4_8::base_decode_u32_b9b77::<
            { BitField_Type_4_8::base_kMask_86353 },
            { base_kShift_148a0 },
        >(self.code_))
    }

    #[inline]
    pub unsafe fn IsAssignment(self) -> bool {
        BitField_CatchPrediction_0_3::base_decode_u32_f0a0f::<
            { BitField_CatchPrediction_0_3::base_kMask_38f3c },
            { base_kShift_185f4 },
        >(self.code_)
            == Self::kExpression
            && BitField_ExpressionType_4_4::base_decode_u32_f0a0f::<
                { BitField_ExpressionType_4_4::base_kMask_a75c7 },
                { base_kShift_148a0 },
            >(self.code_)
                == Self::kAssignment
    }

    #[inline]
    pub unsafe fn IsPattern(self) -> bool {
        BitField_CatchPrediction_0_3::base_decode_u32_f0a0f::<
            { BitField_CatchPrediction_0_3::base_kMask_38f3c },
            { base_kShift_185f4 },
        >(self.code_)
            == Self::kArrayOrObjectLiteralExpression
    }

    #[inline]
    pub unsafe fn IsStringLiteral(self) -> bool {
        BitField_CatchPrediction_0_3::base_decode_u32_f0a0f::<
            { BitField_CatchPrediction_0_3::base_kMask_38f3c },
            { base_kShift_185f4 },
        >(self.code_)
            == Self::kStringLiteralExpression
    }

    #[inline]
    pub unsafe fn IsThis(self) -> bool {
        BitField_CatchPrediction_0_3::base_decode_u32_f0a0f::<
            { BitField_CatchPrediction_0_3::base_kMask_38f3c },
            { base_kShift_185f4 },
        >(self.code_)
            == Self::kExpression
            && BitField_ExpressionType_4_4::base_decode_u32_f0a0f::<
                { BitField_ExpressionType_4_4::base_kMask_a75c7 },
                { base_kShift_148a0 },
            >(self.code_)
                == Self::kThisExpression
    }

    #[inline]
    pub unsafe fn IsThisProperty(self) -> bool {
        BitField_CatchPrediction_0_3::base_decode_u32_f0a0f::<
            { BitField_CatchPrediction_0_3::base_kMask_38f3c },
            { base_kShift_185f4 },
        >(self.code_)
            == Self::kExpression
            && (BitField_ExpressionType_4_4::base_decode_u32_f0a0f::<
                { BitField_ExpressionType_4_4::base_kMask_a75c7 },
                { base_kShift_148a0 },
            >(self.code_)
                == Self::kThisPropertyExpression
                || BitField_ExpressionType_4_4::base_decode_u32_f0a0f::<
                    { BitField_ExpressionType_4_4::base_kMask_a75c7 },
                    { base_kShift_148a0 },
                >(self.code_)
                    == Self::kThisPrivateReferenceExpression)
    }

    #[inline]
    pub unsafe fn IsProperty(self) -> bool {
        BitField_CatchPrediction_0_3::base_decode_u32_f0a0f::<
            { BitField_CatchPrediction_0_3::base_kMask_38f3c },
            { base_kShift_185f4 },
        >(self.code_)
            == Self::kExpression
            && (BitField_ExpressionType_4_4::base_decode_u32_f0a0f::<
                { BitField_ExpressionType_4_4::base_kMask_a75c7 },
                { base_kShift_148a0 },
            >(self.code_)
                == Self::kPropertyExpression
                || BitField_ExpressionType_4_4::base_decode_u32_f0a0f::<
                    { BitField_ExpressionType_4_4::base_kMask_a75c7 },
                    { base_kShift_148a0 },
                >(self.code_)
                    == Self::kThisPropertyExpression
                || BitField_ExpressionType_4_4::base_decode_u32_f0a0f::<
                    { BitField_ExpressionType_4_4::base_kMask_a75c7 },
                    { base_kShift_148a0 },
                >(self.code_)
                    == Self::kPrivateReferenceExpression
                || BitField_ExpressionType_4_4::base_decode_u32_f0a0f::<
                    { BitField_ExpressionType_4_4::base_kMask_a75c7 },
                    { base_kShift_148a0 },
                >(self.code_)
                    == Self::kThisPrivateReferenceExpression)
    }

    #[inline]
    pub unsafe fn IsPrivateReference(self) -> bool {
        BitField_CatchPrediction_0_3::base_decode_u32_f0a0f::<
            { BitField_CatchPrediction_0_3::base_kMask_38f3c },
            { base_kShift_185f4 },
        >(self.code_)
            == Self::kExpression
            && (BitField_ExpressionType_4_4::base_decode_u32_f0a0f::<
                { BitField_ExpressionType_4_4::base_kMask_a75c7 },
                { base_kShift_148a0 },
            >(self.code_)
                == Self::kPrivateReferenceExpression
                || BitField_ExpressionType_4_4::base_decode_u32_f0a0f::<
                    { BitField_ExpressionType_4_4::base_kMask_a75c7 },
                    { base_kShift_148a0 },
                >(self.code_)
                    == Self::kThisPrivateReferenceExpression
                || BitField_ExpressionType_4_4::base_decode_u32_f0a0f::<
                    { BitField_ExpressionType_4_4::base_kMask_a75c7 },
                    { base_kShift_148a0 },
                >(self.code_)
                    == Self::kOptionalChainPrivateReferenceExpression)
    }

    #[inline]
    pub unsafe fn IsCall(self) -> bool {
        BitField_CatchPrediction_0_3::base_decode_u32_f0a0f::<
            { BitField_CatchPrediction_0_3::base_kMask_38f3c },
            { base_kShift_185f4 },
        >(self.code_)
            == Self::kExpression
            && (BitField_ExpressionType_4_4::base_decode_u32_f0a0f::<
                { BitField_ExpressionType_4_4::base_kMask_a75c7 },
                { base_kShift_148a0 },
            >(self.code_)
                == Self::kCallExpression
                || BitField_ExpressionType_4_4::base_decode_u32_f0a0f::<
                    { BitField_ExpressionType_4_4::base_kMask_a75c7 },
                    { base_kShift_148a0 },
                >(self.code_)
                    == Self::kCallEvalExpression)
    }

    #[inline]
    pub unsafe fn IsSuperCallReference(self) -> bool {
        BitField_CatchPrediction_0_3::base_decode_u32_f0a0f::<
            { BitField_CatchPrediction_0_3::base_kMask_38f3c },
            { base_kShift_185f4 },
        >(self.code_)
            == Self::kExpression
            && BitField_ExpressionType_4_4::base_decode_u32_f0a0f::<
                { BitField_ExpressionType_4_4::base_kMask_a75c7 },
                { base_kShift_148a0 },
            >(self.code_)
                == Self::kSuperCallReference
    }

    #[inline]
    pub unsafe fn IsImportCallExpression(self) -> bool {
        BitField_CatchPrediction_0_3::base_decode_u32_f0a0f::<
            { BitField_CatchPrediction_0_3::base_kMask_38f3c },
            { base_kShift_185f4 },
        >(self.code_)
            == Self::kExpression
            && BitField_ExpressionType_4_4::base_decode_u32_f0a0f::<
                { BitField_ExpressionType_4_4::base_kMask_a75c7 },
                { base_kShift_148a0 },
            >(self.code_)
                == Self::kImportCallExpression
    }

    /// At the moment PreParser doesn't track these expression types.
    #[inline]
    pub unsafe fn IsFunctionLiteral(self) -> bool { false }

    #[inline]
    pub unsafe fn IsCallNew(self) -> bool { false }

    #[inline]
    pub unsafe fn is_tagged_template(self) -> bool { false }

    #[inline]
    pub unsafe fn is_parenthesized(self) -> bool {
        BitField_bool_3_1::base_decode_u32_37bc9::<{ BitField_bool_3_1::base_kMask_5ca20 }>(self.code_)
    }

    #[inline]
    pub unsafe fn mark_parenthesized(this: *mut Self) {
        (*this).code_ = BitField_bool_3_1::update_u32_bool::<
            { BitField_bool_3_1::base_kMask_5ca20 },
            { base_kShift_26d4c },
        >((*this).code_, true);
    }

    #[inline]
    pub unsafe fn clear_parenthesized(this: *mut Self) {
        (*this).code_ = BitField_bool_3_1::update_u32_bool::<
            { BitField_bool_3_1::base_kMask_5ca20 },
            { base_kShift_26d4c },
        >((*this).code_, false);
    }

    #[inline]
    pub unsafe fn AsCall(this: *mut Self) -> *mut Self { this }

    /// Dummy implementation for making expression->somefunc() work in both Parser
    /// and PreParser.
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn position(self) -> i32 { kNoSourcePosition }
}

pub type PreParserExpression_Type = u32;
impl PreParserExpression {
    pub const kNull: PreParserExpression_Type = 0;
    pub const kFailure: PreParserExpression_Type = 1;
    pub const kExpression: PreParserExpression_Type = 2;
    pub const kIdentifierExpression: PreParserExpression_Type = 3;
    pub const kStringLiteralExpression: PreParserExpression_Type = 4;
    pub const kArrayOrObjectLiteralExpression: PreParserExpression_Type = 5;
}

pub type PreParserExpression_ExpressionType = u32;
impl PreParserExpression {
    pub const kDefaultExpression: PreParserExpression_ExpressionType = 0;
    pub const kThisExpression: PreParserExpression_ExpressionType = 1;
    pub const kThisPropertyExpression: PreParserExpression_ExpressionType = 2;
    pub const kThisPrivateReferenceExpression: PreParserExpression_ExpressionType = 3;
    pub const kPropertyExpression: PreParserExpression_ExpressionType = 4;
    pub const kPrivateReferenceExpression: PreParserExpression_ExpressionType = 5;
    pub const kOptionalChainPrivateReferenceExpression: PreParserExpression_ExpressionType = 6;
    pub const kCallExpression: PreParserExpression_ExpressionType = 7;
    pub const kCallEvalExpression: PreParserExpression_ExpressionType = 8;
    pub const kSuperCallReference: PreParserExpression_ExpressionType = 9;
    pub const kAssignment: PreParserExpression_ExpressionType = 10;
    pub const kImportCallExpression: PreParserExpression_ExpressionType = 11;

    #[inline]
    pub unsafe fn new_u32(expression_code: u32) -> Self { Self { code_: expression_code } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserScopedStatementList {
    pub _empty: u8,
}

impl PreParserScopedStatementList {
    #[inline]
    pub unsafe fn new(buffer: *mut vector_void_ptr) -> Self { Self { _empty: 0 } }

    #[inline]
    pub unsafe fn Add(this: *mut Self, element: *const PreParserStatement) {}
}

/// The pre-parser doesn't need to build lists of expressions, identifiers, or
/// the like. If the PreParser is used in variable tracking mode, it needs to
/// build lists of variables though.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserExpressionList {
    pub length_: i32,
}

impl PreParserExpressionList {
    #[inline]
    pub unsafe fn new(buffer: *mut vector_void_ptr) -> Self { Self { length_: 0 } }

    #[inline]
    pub unsafe fn length(self) -> i32 { self.length_ }

    #[inline]
    pub unsafe fn Add(this: *mut Self, expression: *const PreParserExpression) {
        (*this).length_ = (*this).length_.wrapping_add(1);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserStatement {
    pub code_: PreParserStatement_Type,
}

impl PreParserStatement {
    #[inline]
    pub unsafe fn Default_() -> Self { Self::new(Self::kUnknownStatement) }

    #[inline]
    pub unsafe fn Iteration() -> Self { Self::new(Self::kIterationStatement) }

    #[inline]
    pub unsafe fn Null() -> Self { Self::new(Self::kNullStatement) }

    #[inline]
    pub unsafe fn Jump() -> Self { Self::new(Self::kJumpStatement) }

    /// Creates expression statement from expression.
    /// Preserves being an unparenthesized string literal, possibly
    /// "use strict".
    #[inline]
    pub unsafe fn ExpressionStatement(expression: PreParserExpression) -> Self {
        if expression.IsStringLiteral() {
            return Self::new(Self::kStringLiteralExpressionStatement);
        }
        Self::Default_()
    }

    #[inline]
    pub unsafe fn IsStringLiteral(this: *mut Self) -> bool { (*this).code_ == Self::kStringLiteralExpressionStatement }

    #[inline]
    pub unsafe fn IsJumpStatement(this: *mut Self) -> bool { (*this).code_ == Self::kJumpStatement }

    #[inline]
    pub unsafe fn IsNull(this: *mut Self) -> bool { (*this).code_ == Self::kNullStatement }

    #[inline]
    pub unsafe fn IsIterationStatement(this: *mut Self) -> bool { (*this).code_ == Self::kIterationStatement }

    #[inline]
    pub unsafe fn IsEmptyStatement(this: *mut Self) -> bool { false }

    /// Dummy implementation for making statement->somefunc() work in both Parser
    /// and PreParser.
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut Self { this }
}

pub type PreParserStatement_Type = u32;
impl PreParserStatement {
    pub const kNullStatement: PreParserStatement_Type = 0;
    pub const kUnknownStatement: PreParserStatement_Type = 1;
    pub const kJumpStatement: PreParserStatement_Type = 2;
    pub const kIterationStatement: PreParserStatement_Type = 3;
    pub const kStringLiteralExpressionStatement: PreParserStatement_Type = 4;

    #[inline]
    pub unsafe fn new(code: PreParserStatement_Type) -> Self { Self { code_: code } }
}

/// A PreParserBlock extends statement with a place to store the scope.
/// The scope is dropped as the block is returned as a statement.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserBlock {
    pub base: PreParserStatement,
    pub scope_: *mut Scope,
}

impl PreParserBlock {
    #[inline]
    pub unsafe fn set_scope(this: *mut Self, scope: *mut Scope) { (*this).scope_ = scope; }

    #[inline]
    pub unsafe fn scope(self) -> *mut Scope { self.scope_ }

    #[inline]
    pub unsafe fn Default_() -> Self { Self::new(PreParserStatement::kUnknownStatement) }

    #[inline]
    pub unsafe fn Null() -> Self { Self::new(PreParserStatement::kNullStatement) }

    /// Dummy implementation for making block->somefunc() work in both Parser and
    /// PreParser.
    #[inline]
    pub unsafe fn op_arrow(this: *mut Self) -> *mut Self { this }

    #[inline]
    pub unsafe fn new(type_: PreParserStatement_Type) -> Self {
        Self { base: PreParserStatement::new(type_), scope_: std::ptr::null_mut::<Scope>() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserFactory {
    /// For creating VariableProxy objects to track unresolved variables.
    pub ast_node_factory_: AstNodeFactory,
}

impl PreParserFactory {
    #[inline]
    pub unsafe fn new(ast_value_factory: *mut AstValueFactory, zone: *mut Zone) -> Self {
        Self { ast_node_factory_: AstNodeFactory::new(ast_value_factory, zone) }
    }

    #[inline]
    pub unsafe fn ast_node_factory(this: *mut Self) -> *mut AstNodeFactory { &raw mut (*this).ast_node_factory_ }

    #[inline]
    pub unsafe fn NewStringLiteral(
        this: *mut Self,
        identifier: *const PreParserIdentifier,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline]
    pub unsafe fn NewNumberLiteral(this: *mut Self, number: f64, pos: i32) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline]
    pub unsafe fn NewUndefinedLiteral(this: *mut Self, pos: i32) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline]
    pub unsafe fn NewTheHoleLiteral(this: *mut Self) -> PreParserExpression { PreParserExpression::Default_() }

    #[inline]
    pub unsafe fn NewRegExpLiteral(
        this: *mut Self,
        js_pattern: *const AstRawString,
        js_flags: i32,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline]
    pub unsafe fn NewArrayLiteral(
        this: *mut Self,
        values: *const PreParserExpressionList,
        first_spread_index: i32,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::ArrayLiteral()
    }

    #[inline]
    pub unsafe fn NewClassLiteralProperty(
        this: *mut Self,
        key: *const PreParserExpression,
        value: *const PreParserExpression,
        kind: ClassLiteralProperty_Kind,
        is_static: bool,
        is_computed_name: bool,
        is_private: bool,
    ) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline]
    pub unsafe fn NewObjectLiteralProperty_Kind(
        this: *mut Self,
        key: *const PreParserExpression,
        value: *const PreParserExpression,
        kind: ObjectLiteralProperty_Kind,
        is_computed_name: bool,
    ) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline]
    pub unsafe fn NewObjectLiteralProperty(
        this: *mut Self,
        key: *const PreParserExpression,
        value: *const PreParserExpression,
        is_computed_name: bool,
    ) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline]
    pub unsafe fn NewObjectLiteral(
        this: *mut Self,
        properties: *const PreParserExpressionList,
        boilerplate_properties: i32,
        pos: i32,
        has_rest_property: bool,
        home_object: *mut Variable,
    ) -> PreParserExpression {
        PreParserExpression::ObjectLiteral()
    }

    #[inline]
    pub unsafe fn NewOptionalChain(this: *mut Self, expr: PreParserExpression) -> PreParserExpression {
        // Needed to track `delete a?.#b` early errors
        if expr.IsPrivateReference() {
            return PreParserExpression::OptionalChainPrivateReference();
        }
        PreParserExpression::Default_()
    }

    #[inline]
    pub unsafe fn NewProperty(
        this: *mut Self,
        obj: *const PreParserExpression,
        key: PreParserExpression,
        pos: i32,
        optional_chain: bool,
    ) -> PreParserExpression {
        if key.IsIdentifier() && key.AsIdentifier().IsPrivateName() {
            if (*obj).IsThis() {
                return PreParserExpression::ThisPrivateReference();
            }
            return PreParserExpression::PrivateReference();
        }
        if (*obj).IsThis() {
            return PreParserExpression::ThisProperty();
        }
        PreParserExpression::Property()
    }

    #[inline]
    pub unsafe fn NewUnaryOperation(
        this: *mut Self,
        op: Token_Value,
        expression: *const PreParserExpression,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline]
    pub unsafe fn NewBinaryOperation(
        this: *mut Self,
        op: Token_Value,
        left: *const PreParserExpression,
        right: *const PreParserExpression,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline]
    pub unsafe fn NewCompareOperation(
        this: *mut Self,
        op: Token_Value,
        left: *const PreParserExpression,
        right: *const PreParserExpression,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline]
    pub unsafe fn NewAssignment(
        this: *mut Self,
        op: Token_Value,
        left: *const PreParserExpression,
        right: *const PreParserExpression,
        pos: i32,
    ) -> PreParserExpression {
        // Identifiers need to be tracked since this might be a parameter with a
        // default value inside an arrow function parameter list.
        PreParserExpression::Assignment()
    }

    #[inline]
    pub unsafe fn NewYield(
        this: *mut Self,
        expression: *const PreParserExpression,
        pos: i32,
        on_abrupt_resume: Suspend_OnAbruptResume,
    ) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline]
    pub unsafe fn NewAwait(this: *mut Self, expression: *const PreParserExpression, pos: i32) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline]
    pub unsafe fn NewYieldStar(this: *mut Self, iterable: *const PreParserExpression, pos: i32) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline]
    pub unsafe fn NewConditionalChain(this: *mut Self, initial_size: usize, pos: i32) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline]
    pub unsafe fn NewConditional(
        this: *mut Self,
        condition: *const PreParserExpression,
        then_expression: *const PreParserExpression,
        else_expression: *const PreParserExpression,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline]
    pub unsafe fn NewCountOperation(
        this: *mut Self,
        op: Token_Value,
        is_prefix: bool,
        expression: *const PreParserExpression,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline]
    pub unsafe fn NewCall(
        this: *mut Self,
        expression: PreParserExpression,
        arguments: *const PreParserExpressionList,
        pos: i32,
        has_spread: bool,
        eval_scope_info_index: i32,
        optional_chain: bool,
    ) -> PreParserExpression {
        if eval_scope_info_index > 0 {
            return PreParserExpression::CallEval();
        }
        PreParserExpression::Call()
    }

    #[inline]
    pub unsafe fn NewCallNew(
        this: *mut Self,
        expression: *const PreParserExpression,
        arguments: *const PreParserExpressionList,
        pos: i32,
        has_spread: bool,
    ) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline]
    pub unsafe fn NewReturnStatement(
        this: *mut Self,
        expression: *const PreParserExpression,
        pos: i32,
        continuation_pos: i32,
    ) -> PreParserStatement {
        PreParserStatement::Jump()
    }

    #[inline]
    pub unsafe fn NewAsyncReturnStatement(
        this: *mut Self,
        expression: *const PreParserExpression,
        pos: i32,
        continuation_pos: i32,
    ) -> PreParserStatement {
        PreParserStatement::Jump()
    }

    #[inline]
    pub unsafe fn NewFunctionLiteral(
        this: *mut Self,
        name: *const PreParserIdentifier,
        scope: *mut Scope,
        body: PreParserScopedStatementList,
        expected_property_count: i32,
        parameter_count: i32,
        function_length: i32,
        has_duplicate_parameters: FunctionLiteral_ParameterFlag,
        function_syntax_kind: FunctionSyntaxKind,
        eager_compile_hint: FunctionLiteral_EagerCompileHint,
        position: i32,
        has_braces: bool,
        function_literal_id: i32,
        produced_preparse_data: *mut ProducedPreparseData,
    ) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline]
    pub unsafe fn NewSpread(
        this: *mut Self,
        expression: *const PreParserExpression,
        pos: i32,
        expr_pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline]
    pub unsafe fn NewEmptyParentheses(this: *mut Self, pos: i32) -> PreParserExpression {
        let mut result = PreParserExpression::Default_();
        PreParserExpression::mark_parenthesized(&raw mut result);
        result
    }

    #[inline]
    pub unsafe fn EmptyStatement(this: *mut Self) -> PreParserStatement { PreParserStatement::Default_() }

    #[inline]
    pub unsafe fn NewBlock(this: *mut Self, capacity: i32, ignore_completion_value: bool) -> PreParserBlock {
        PreParserBlock::Default_()
    }

    #[inline]
    pub unsafe fn NewBlock_bool_bool(
        this: *mut Self,
        ignore_completion_value: bool,
        is_breakable: bool,
    ) -> PreParserBlock {
        PreParserBlock::Default_()
    }

    #[inline]
    pub unsafe fn NewBlock_bool_PreParserScopedStatementList_ref(
        this: *mut Self,
        ignore_completion_value: bool,
        list: PreParserScopedStatementList,
    ) -> PreParserBlock {
        PreParserBlock::Default_()
    }

    #[inline]
    pub unsafe fn NewDebuggerStatement(this: *mut Self, pos: i32) -> PreParserStatement {
        PreParserStatement::Default_()
    }

    #[inline]
    pub unsafe fn NewExpressionStatement(this: *mut Self, expr: PreParserExpression, pos: i32) -> PreParserStatement {
        PreParserStatement::ExpressionStatement(expr)
    }

    #[inline]
    pub unsafe fn NewIfStatement(
        this: *mut Self,
        condition: *const PreParserExpression,
        mut then_statement: PreParserStatement,
        mut else_statement: PreParserStatement,
        pos: i32,
        then_range: SourceRange,
        else_range: SourceRange,
    ) -> PreParserStatement {
        // This must return a jump statement iff both clauses are jump statements.
        *if PreParserStatement::IsJumpStatement(&raw mut else_statement) {
            &raw mut then_statement
        } else {
            &raw mut else_statement
        }
    }

    #[inline]
    pub unsafe fn NewBreakStatement(
        this: *mut Self,
        target: PreParserStatement,
        pos: i32,
        continuation_pos: i32,
    ) -> PreParserStatement {
        PreParserStatement::Jump()
    }

    #[inline]
    pub unsafe fn NewContinueStatement(
        this: *mut Self,
        target: PreParserStatement,
        pos: i32,
        continuation_pos: i32,
    ) -> PreParserStatement {
        PreParserStatement::Jump()
    }

    #[inline]
    pub unsafe fn NewWithStatement(
        this: *mut Self,
        scope: *mut Scope,
        expression: *const PreParserExpression,
        statement: PreParserStatement,
        pos: i32,
    ) -> PreParserStatement {
        PreParserStatement::Default_()
    }

    #[inline]
    pub unsafe fn NewDoWhileStatement(this: *mut Self, pos: i32) -> PreParserStatement {
        PreParserStatement::Iteration()
    }

    #[inline]
    pub unsafe fn NewWhileStatement(this: *mut Self, pos: i32) -> PreParserStatement { PreParserStatement::Iteration() }

    #[inline]
    pub unsafe fn NewSwitchStatement(this: *mut Self, tag: *const PreParserExpression, pos: i32) -> PreParserStatement {
        PreParserStatement::Default_()
    }

    #[inline]
    pub unsafe fn NewForStatement(this: *mut Self, pos: i32) -> PreParserStatement { PreParserStatement::Iteration() }

    #[inline]
    pub unsafe fn NewForEachStatement(
        this: *mut Self,
        visit_mode: ForEachStatement_VisitMode,
        pos: i32,
    ) -> PreParserStatement {
        PreParserStatement::Iteration()
    }

    #[inline]
    pub unsafe fn NewForOfStatement(this: *mut Self, pos: i32, type_: IteratorType) -> PreParserStatement {
        PreParserStatement::Iteration()
    }

    #[inline]
    pub unsafe fn NewImportCallExpression(
        this: *mut Self,
        args: *const PreParserExpression,
        phase: ModuleImportPhase,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::ImportCall()
    }

    #[inline]
    pub unsafe fn NewImportCallExpression_PreParserExpression_ref(
        this: *mut Self,
        specifier: *const PreParserExpression,
        phase: ModuleImportPhase,
        import_options: *const PreParserExpression,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::ImportCall()
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParserFormalParameters {
    pub scope: *mut DeclarationScope,
    pub has_rest: bool,
    pub is_simple: bool,
    pub function_length: i32,
    pub arity: i32,
    pub has_duplicate_: bool,
    pub strict_parameter_error_: bool,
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
            has_duplicate_: false,
            strict_parameter_error_: false,
        };
        *(&raw mut this as *mut FormalParametersBase) = FormalParametersBase::new(scope);
        this.has_duplicate_ = false;
        this.strict_parameter_error_ = false;
        this
    }

    #[inline]
    pub unsafe fn set_has_duplicate(this: *mut Self) { (*this).has_duplicate_ = true; }

    #[inline]
    pub unsafe fn set_strict_parameter_error(this: *mut Self, loc: Scanner_Location, message: MessageTemplate) {
        (*this).strict_parameter_error_ = loc.IsValid();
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
pub struct ParserTypes_PreParser {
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
    pub base: ParserBase_PreParser,
    // Preparser's private field members.
    pub use_counts_: *mut i32,
    pub log_: PreParserLogger,
    pub preparse_data_builder_: *mut PreparseDataBuilder,
    pub preparse_data_builder_buffer_: vector_void_ptr,
}

impl rt::Destroy for PreParser {
    #[inline(always)]
    unsafe fn destroy(this: *mut PreParser) { PreParser::dtor(this) }
}

impl PreParser {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_void_ptr::__Cr_dtor_6810b(&raw mut (*this).preparse_data_builder_buffer_);
        ParserBase_PreParser::internal_dtor_a3c96(this as *mut ParserBase_PreParser);
    }
}

pub type PreParser_PreParseResult = u32;
impl PreParser {
    pub const kPreParseStackOverflow: PreParser_PreParseResult = 0;
    pub const kPreParseNotIdentifiableError: PreParser_PreParseResult = 1;
    pub const kPreParseSuccess: PreParser_PreParseResult = 2;

    #[inline]
    pub unsafe fn ctor(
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
        ParserBase_PreParser::internal_ctor_Zone_ptr_Scanner_ptr_usize_AstValueFactory_ptr__13fef(
            this as *mut ParserBase_PreParser,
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
        (*this).use_counts_ = std::ptr::null_mut::<i32>();
        (*this).log_ = PreParserLogger::new();
        (*this).preparse_data_builder_ = std::ptr::null_mut::<PreparseDataBuilder>();
        (*this).preparse_data_builder_buffer_ = vector_void_ptr::new();
        vector_void_ptr::__Cr_reserve_usize_4df19(&raw mut (*this).preparse_data_builder_buffer_, 16);
    }

    #[inline]
    pub unsafe fn logger(this: *mut Self) -> *mut PreParserLogger { &raw mut (*this).log_ }

    #[inline]
    pub unsafe fn preparse_data_builder(this: *const Self) -> *mut PreparseDataBuilder {
        (*this).preparse_data_builder_
    }

    #[inline]
    pub unsafe fn set_preparse_data_builder(this: *mut Self, preparse_data_builder: *mut PreparseDataBuilder) {
        (*this).preparse_data_builder_ = preparse_data_builder;
    }

    #[inline]
    pub unsafe fn preparse_data_builder_buffer(this: *mut Self) -> *mut vector_void_ptr {
        &raw mut (*this).preparse_data_builder_buffer_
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
    pub unsafe fn AllowsLazyParsingWithoutUnresolvedVariables(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn parse_lazily(this: *const Self) -> bool { false }

    #[inline]
    pub unsafe fn pending_error_handler(this: *mut Self) -> *mut PendingCompilationErrorHandler {
        (*this).base.pending_error_handler_
    }

    #[inline(always)]
    pub unsafe fn SkipFunction(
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
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    #[inline]
    pub unsafe fn InitializeObjectLiteral(this: *mut Self, literal: PreParserExpression) -> PreParserExpression {
        literal
    }

    #[inline]
    pub unsafe fn HasCheckedSyntax(this: *mut Self) -> bool { false }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PreParser_TemplateLiteralState {
    pub _empty: u8,
}

impl PreParser {
    #[inline(always)]
    pub unsafe fn OpenTemplateLiteral(this: *mut Self, pos: i32) -> PreParser_TemplateLiteralState {
        rt::zeroed!(PreParser_TemplateLiteralState)
    }

    #[inline(always)]
    pub unsafe fn CloseTemplateLiteral(
        this: *mut Self,
        state: *mut PreParser_TemplateLiteralState,
        start: i32,
        tag: *const PreParserExpression,
    ) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline(always)]
    pub unsafe fn IsPrivateReference(this: *mut Self, expression: PreParserExpression) -> bool {
        expression.IsPrivateReference()
    }

    #[inline(always)]
    pub unsafe fn SetLanguageMode(this: *mut Self, scope: *mut Scope, mode: LanguageMode) {
        Scope::SetLanguageMode(scope, mode);
    }

    #[inline(always)]
    pub unsafe fn RewriteSwitchStatement(
        this: *mut Self,
        switch_statement: PreParserStatement,
        scope: *mut Scope,
    ) -> PreParserStatement {
        PreParserStatement::Default_()
    }

    #[inline]
    pub unsafe fn DeclareVariable(
        this: *mut Self,
        name: *const AstRawString,
        kind: VariableKind,
        mode: VariableMode,
        init: InitializationFlag,
        scope: *mut Scope,
        was_added: *mut bool,
        position: i32,
    ) -> *mut Variable {
        Self::DeclareVariableName(this, name, mode, scope, was_added, position, kind)
    }

    #[inline]
    pub unsafe fn DeclareAndBindVariable(
        this: *mut Self,
        proxy: *const VariableProxy,
        kind: VariableKind,
        mode: VariableMode,
        scope: *mut Scope,
        was_added: *mut bool,
        initializer_position: i32,
        binding_mode: VariableProxy_BindingMode,
    ) {
        let var = Self::DeclareVariableName(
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
    pub unsafe fn DeclarePrivateVariableName(
        this: *mut Self,
        name: *const AstRawString,
        scope: *mut ClassScope,
        mode: VariableMode,
        is_static_flag: IsStaticFlag,
        was_added: *mut bool,
    ) -> *mut Variable {
        ClassScope::DeclarePrivateName(scope, name, mode, is_static_flag, was_added)
    }

    #[inline]
    pub unsafe fn DeclareVariableName(
        this: *mut Self,
        name: *const AstRawString,
        mode: VariableMode,
        mut scope: *mut Scope,
        was_added: *mut bool,
        position: i32,
        kind: VariableKind,
    ) -> *mut Variable {
        let mut var = Scope::DeclareVariableName(scope, name, mode, was_added, kind);
        if var.is_null() {
            Self::ReportUnidentifiableError(this);
            if !IsLexicalVariableMode(mode) {
                scope = Scope::GetDeclarationScope(scope) as *mut Scope;
            }
            var = Scope::LookupLocal(scope, name);
        } else if Variable::scope(var) != scope {
            let nested_declaration = &raw mut (*AstNodeFactory::NewNestedVariableDeclaration(
                PreParserFactory::ast_node_factory(ParserBase_PreParser::factory(this as *mut ParserBase_PreParser)),
                scope,
                position,
            ))
            .base
            .base;
            Declaration::set_var(nested_declaration, var);
            ThreadedListBase_Declaration_EmptyBase::Add_Declaration_ptr(
                Scope::declarations(Variable::scope(var)),
                nested_declaration,
            );
        }
        var
    }

    #[inline(always)]
    pub unsafe fn ReportVarRedeclarationIn(this: *mut Self, name: *const AstRawString, scope: *mut Scope) {
        Self::ReportUnidentifiableError(this);
    }

    #[inline(always)]
    pub unsafe fn RewriteTryStatement(
        this: *mut Self,
        try_block: PreParserStatement,
        catch_block: PreParserStatement,
        catch_range: PreParserSourceRange,
        finally_block: PreParserStatement,
        finally_range: PreParserSourceRange,
        catch_info: *const ParserBase_CatchInfo<Self, PreParserExpression>,
        pos: i32,
    ) -> PreParserStatement {
        PreParserStatement::Default_()
    }

    #[inline(always)]
    pub unsafe fn ReportUnexpectedTokenAt(
        this: *mut Self,
        location: Scanner_Location,
        token: Token_Value,
        message: MessageTemplate,
    ) {
        Self::ReportUnidentifiableError(this);
    }

    #[inline(always)]
    pub unsafe fn ParseGeneratorFunctionBody(
        this: *mut Self,
        pos: i32,
        kind: FunctionKind,
        body: *mut PreParserScopedStatementList,
    ) {
        ParserBase_PreParser::ParseStatementList(this as *mut ParserBase_PreParser, body, Token::kRightBrace);
    }

    #[inline(always)]
    pub unsafe fn ParseAsyncGeneratorFunctionBody(
        this: *mut Self,
        pos: i32,
        kind: FunctionKind,
        body: *mut PreParserScopedStatementList,
    ) {
        ParserBase_PreParser::ParseStatementList(this as *mut ParserBase_PreParser, body, Token::kRightBrace);
    }

    #[inline(always)]
    pub unsafe fn DeclareFunctionNameVar(
        this: *mut Self,
        function_name: *const AstRawString,
        function_syntax_kind: FunctionSyntaxKind,
        function_scope: *mut DeclarationScope,
    ) {
        if function_syntax_kind == function_syntax_kind::kNamedExpression
            && Scope::LookupLocal(function_scope as *mut Scope, function_name).is_null()
        {
            DeclarationScope::DeclareFunctionVar(function_scope, function_name, std::ptr::null_mut::<Scope>());
        }
    }

    #[inline(always)]
    pub unsafe fn DeclareFunctionNameVar_PreParserIdentifier_ref(
        this: *mut Self,
        function_name: PreParserIdentifier,
        function_syntax_kind: FunctionSyntaxKind,
        function_scope: *mut DeclarationScope,
    ) {
        Self::DeclareFunctionNameVar(this, function_name.string_, function_syntax_kind, function_scope);
    }

    #[inline(always)]
    pub unsafe fn DeclareFunction(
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
        let var = Self::DeclareVariableName(
            this,
            variable_name.string_,
            mode,
            ParserBase_PreParser::scope(this as *const ParserBase_PreParser),
            &raw mut was_added,
            beg_pos,
            kind,
        );
        if kind == SLOPPY_BLOCK_FUNCTION_VARIABLE {
            let init: Token_Value = if ParserBase_PreParser::loop_nesting_depth(this as *const ParserBase_PreParser) > 0
            {
                Token::kAssign
            } else {
                Token::kInit
            };
            let statement = AstNodeFactory::NewSloppyBlockFunctionStatement(
                PreParserFactory::ast_node_factory(ParserBase_PreParser::factory(this as *mut ParserBase_PreParser)),
                end_pos,
                var,
                init,
            );
            DeclarationScope::DeclareSloppyBlockFunction(
                ParserBase_PreParser::GetDeclarationScope(this as *const ParserBase_PreParser),
                statement,
            );
        }
        PreParserStatement::Default_()
    }

    #[inline(always)]
    pub unsafe fn DeclareClass(
        this: *mut Self,
        variable_name: PreParserIdentifier,
        value: *const PreParserExpression,
        names: *mut ZoneList<*const AstRawString>,
        class_token_pos: i32,
        end_pos: i32,
    ) -> PreParserStatement {
        // Preparser shouldn't be used in contexts where we need to track the names.
        let mut was_added = false;
        Self::DeclareVariableName(
            this,
            variable_name.string_,
            variable_mode::kLet,
            ParserBase_PreParser::scope(this as *const ParserBase_PreParser),
            &raw mut was_added,
            kNoSourcePosition,
            NORMAL_VARIABLE,
        );
        PreParserStatement::Default_()
    }

    #[inline(always)]
    pub unsafe fn DeclareClassVariable(
        this: *mut Self,
        scope: *mut ClassScope,
        name: PreParserIdentifier,
        class_info: *mut ParserBase_PreParser_ClassInfo,
        class_token_pos: i32,
    ) {
        // Declare a special class variable for anonymous classes with the dot
        // if we need to save it for static private method access.
        ClassScope::DeclareClassVariable(
            scope,
            ParserBase_PreParser::ast_value_factory(this as *const ParserBase_PreParser),
            name.string_,
            class_token_pos,
        );
    }

    #[inline(always)]
    pub unsafe fn DeclarePublicClassField(
        this: *mut Self,
        scope: *mut ClassScope,
        property: *const PreParserExpression,
        is_static: bool,
        is_computed_name: bool,
        class_info: *mut ParserBase_PreParser_ClassInfo,
    ) {
        if is_computed_name {
            let mut was_added = false;
            Self::DeclareVariableName(
                this,
                ParserBase_PreParser::ClassFieldVariableName(
                    this as *mut ParserBase_PreParser,
                    ParserBase_PreParser::ast_value_factory(this as *const ParserBase_PreParser),
                    (*class_info).computed_field_count,
                ),
                variable_mode::kConst,
                scope as *mut Scope,
                &raw mut was_added,
                kNoSourcePosition,
                NORMAL_VARIABLE,
            );
        }
    }

    #[inline(always)]
    pub unsafe fn DeclarePrivateClassMember(
        this: *mut Self,
        scope: *mut ClassScope,
        property_name: *const PreParserIdentifier,
        property: *const PreParserExpression,
        kind: ClassLiteralProperty_Kind,
        is_static: bool,
        class_info: *mut ParserBase_PreParser_ClassInfo,
    ) {
        let mut was_added = false;
        Self::DeclarePrivateVariableName(
            this,
            (*property_name).string_,
            scope,
            ParserBase_PreParser::GetVariableMode(this as *mut ParserBase_PreParser, kind),
            if is_static { is_static_flag::kStatic } else { is_static_flag::kNotStatic },
            &raw mut was_added,
        );
        if !was_added {
            let loc = Scanner_Location::new_i32(
                ParserBase_PreParser::position(this as *const ParserBase_PreParser),
                ParserBase_PreParser::end_position(this as *const ParserBase_PreParser),
            );
            ParserBase_PreParser::internal_ReportMessageAt_const_AstRawString_ptr_Location_MessageTemplate_AstRawString_ptr_ref_1_22c1c(this as *mut ParserBase_PreParser, loc, message_template::kVarRedeclaration, (*property_name).string_);
        }
    }

    #[inline(always)]
    pub unsafe fn AddSyntheticFunctionDeclaration(this: *mut Self, kind: FunctionKind, pos: i32) {
        // Creating and disposing of a FunctionState makes tracking of
        // next_function_is_likely_called match what Parser does. TODO(marja):
        // Make the lazy function + next_function_is_likely_called + default ctor
        // logic less surprising. Default ctors shouldn't affect the laziness of
        // functions.
        let function_scope = ParserBase_PreParser::NewFunctionScope(
            this as *const ParserBase_PreParser,
            kind,
            std::ptr::null_mut::<Zone>(),
        );
        Self::SetLanguageMode(this, function_scope as *mut Scope, language_mode::kStrict);
        Scope::set_start_position(function_scope as *mut Scope, pos);
        Scope::set_end_position(function_scope as *mut Scope, pos);
        rt::local!(function_state, ParserBase_FunctionState<Self, PreParserStatement>);
        ParserBase_FunctionState::<Self, PreParserStatement>::ctor(
            function_state,
            &raw mut (*this).base.function_state_,
            &raw mut (*this).base.scope_,
            function_scope,
        );
        let _function_state = rt::guard(function_state);
        ParserBase_PreParser::GetNextInfoId(this as *mut ParserBase_PreParser);
    }

    #[inline(always)]
    pub unsafe fn RewriteClassLiteral(
        this: *mut Self,
        scope: *mut ClassScope,
        name: *const PreParserIdentifier,
        class_info: *mut ParserBase_PreParser_ClassInfo,
        pos: i32,
    ) -> PreParserExpression {
        let has_default_constructor = !(*class_info).has_seen_constructor;
        // Account for the default constructor.
        if has_default_constructor {
            let has_extends = !(*class_info).extends.IsNull();
            let kind: FunctionKind = if has_extends {
                function_kind::kDefaultDerivedConstructor
            } else {
                function_kind::kDefaultBaseConstructor
            };
            Self::AddSyntheticFunctionDeclaration(this, kind, pos);
        }
        PreParserExpression::Default_()
    }

    #[inline(always)]
    pub unsafe fn DeclareNative(this: *mut Self, name: *const PreParserIdentifier, pos: i32) -> PreParserStatement {
        PreParserStatement::Default_()
    }

    /// Helper functions for recursive descent.
    #[inline(always)]
    pub unsafe fn IsEval(this: *const Self, identifier: PreParserIdentifier) -> bool { identifier.IsEval() }

    #[inline(always)]
    pub unsafe fn IsArguments(this: *const Self, identifier: PreParserIdentifier) -> bool { identifier.IsArguments() }

    #[inline(always)]
    pub unsafe fn IsEvalOrArguments(this: *const Self, identifier: PreParserIdentifier) -> bool {
        identifier.IsEvalOrArguments()
    }

    /// Returns true if the expression is of type "this.foo".
    #[inline(always)]
    pub unsafe fn IsThisProperty(expression: PreParserExpression) -> bool { expression.IsThisProperty() }

    #[inline(always)]
    pub unsafe fn IsIdentifier(expression: PreParserExpression) -> bool { expression.IsIdentifier() }

    #[inline(always)]
    pub unsafe fn AsIdentifier(expression: PreParserExpression) -> PreParserIdentifier { expression.AsIdentifier() }

    #[inline(always)]
    pub unsafe fn IsConstructor(this: *const Self, identifier: PreParserIdentifier) -> bool {
        identifier.IsConstructor()
    }

    #[inline(always)]
    pub unsafe fn IsBoilerplateProperty(property: *const PreParserExpression) -> bool {
        // PreParser doesn't count boilerplate properties.
        false
    }

    #[inline(always)]
    pub unsafe fn ParsingExtension(this: *const Self) -> bool {
        // Preparsing is disabled for extensions (because the extension
        // details aren't passed to lazily compiled functions), so we
        // don't accept "native function" in the preparser and there is
        // no need to keep track of "native".
        false
    }

    #[inline(always)]
    pub unsafe fn IsNative(this: *const Self, expr: *const PreParserExpression) -> bool {
        // Preparsing is disabled for extensions (because the extension
        // details aren't passed to lazily compiled functions), so we
        // don't accept "native function" in the preparser and there is
        // no need to keep track of "native".
        false
    }

    #[inline(always)]
    pub unsafe fn IsArrayIndex(string: *const PreParserIdentifier, index: *mut u32) -> bool { false }

    #[inline(always)]
    pub unsafe fn IsStringLiteral(this: *const Self, mut statement: PreParserStatement) -> bool {
        PreParserStatement::IsStringLiteral(&raw mut statement)
    }

    #[inline(always)]
    pub unsafe fn ShortcutLiteralBinaryExpression(
        this: *mut Self,
        x: *mut PreParserExpression,
        y: *const PreParserExpression,
        op: Token_Value,
        pos: i32,
    ) -> bool {
        false
    }

    #[inline(always)]
    pub unsafe fn CollapseNaryExpression(
        this: *mut Self,
        x: *mut PreParserExpression,
        y: PreParserExpression,
        op: Token_Value,
        pos: i32,
        range: PreParserSourceRange,
    ) -> bool {
        PreParserExpression::clear_parenthesized(x);
        false
    }

    #[inline(always)]
    pub unsafe fn BuildUnaryExpression(
        this: *mut Self,
        expression: *const PreParserExpression,
        op: Token_Value,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline(always)]
    pub unsafe fn BuildInitializationBlock(
        this: *mut Self,
        parsing_result: *mut ParserBase_DeclarationParsingResult<Self, PreParserExpression>,
    ) -> PreParserStatement {
        PreParserStatement::Default_()
    }

    #[inline(always)]
    pub unsafe fn RewriteForVarInLegacy(
        this: *mut Self,
        for_info: *const ParserBase_ForInfo<Self, PreParserExpression>,
    ) -> PreParserBlock {
        PreParserBlock::Null()
    }

    #[inline(always)]
    pub unsafe fn CreateForEachStatementTDZ(
        this: *mut Self,
        init_block: PreParserBlock,
        for_info: *const ParserBase_ForInfo<Self, PreParserExpression>,
    ) -> PreParserBlock {
        if IsLexicalVariableMode((*for_info).parsing_result.descriptor.mode) {
            for name in rt::values(
                ZoneList::<*const AstRawString>::begin_const(&raw const (*for_info).bound_names),
                ZoneList::<*const AstRawString>::end_const(&raw const (*for_info).bound_names),
            ) {
                let mut was_added = false;
                Self::DeclareVariableName(
                    this,
                    name,
                    variable_mode::kLet,
                    ParserBase_PreParser::scope(this as *const ParserBase_PreParser),
                    &raw mut was_added,
                    kNoSourcePosition,
                    NORMAL_VARIABLE,
                );
            }
            return PreParserBlock::Default_();
        }
        init_block
    }

    #[inline(always)]
    pub unsafe fn DesugarLetBindingsInForStatement(
        this: *mut Self,
        loop_: PreParserStatement,
        init: PreParserStatement,
        cond: *const PreParserExpression,
        next: PreParserStatement,
        body: PreParserStatement,
        inner_scope: *mut Scope,
        for_info: *const ParserBase_ForInfo<Self, PreParserExpression>,
    ) -> PreParserStatement {
        // See Parser::DesugarLetBindingsInForStatement.
        for name in rt::values(
            ZoneList::<*const AstRawString>::begin_const(&raw const (*for_info).bound_names),
            ZoneList::<*const AstRawString>::end_const(&raw const (*for_info).bound_names),
        ) {
            let mut was_added = false;
            Self::DeclareVariableName(
                this,
                name,
                variable_mode::kLet,
                inner_scope,
                &raw mut was_added,
                kNoSourcePosition,
                NORMAL_VARIABLE,
            );
        }
        loop_
    }

    #[inline(always)]
    pub unsafe fn InsertSloppyBlockFunctionVarBindings(this: *mut Self, scope: *mut DeclarationScope) {
        DeclarationScope::HoistSloppyBlockFunctions(scope, std::ptr::null_mut::<AstNodeFactory>());
    }

    #[inline(always)]
    pub unsafe fn NewThrowReferenceError(this: *mut Self, message: MessageTemplate, pos: i32) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline(always)]
    pub unsafe fn PreParserIdentifierToAstRawString(this: *mut Self, x: PreParserIdentifier) -> *const AstRawString {
        x.string_
    }

    #[inline(always)]
    pub unsafe fn ReportUnidentifiableError(this: *mut Self) {
        PendingCompilationErrorHandler::set_unidentifiable_error(Self::pending_error_handler(this));
        Scanner::set_parser_error(ParserBase_PreParser::scanner(this as *const ParserBase_PreParser));
    }

    #[inline]
    pub unsafe fn GetRawNameFromIdentifier(this: *mut Self, arg: PreParserIdentifier) -> *const AstRawString {
        arg.string_
    }

    #[inline]
    pub unsafe fn AsIterationStatement(this: *mut Self, s: PreParserStatement) -> PreParserStatement { s }

    /// "null" return type creators.
    #[inline(always)]
    pub unsafe fn NullIdentifier() -> PreParserIdentifier { PreParserIdentifier::Null() }

    #[inline(always)]
    pub unsafe fn NullExpression() -> PreParserExpression { PreParserExpression::Null() }

    #[inline(always)]
    pub unsafe fn FailureExpression() -> PreParserExpression { PreParserExpression::Failure() }

    #[inline(always)]
    pub unsafe fn NullLiteralProperty() -> PreParserExpression { PreParserExpression::Null() }

    #[inline(always)]
    pub unsafe fn NullStatement() -> PreParserStatement { PreParserStatement::Null() }

    #[inline(always)]
    pub unsafe fn NullBlock() -> PreParserBlock { PreParserBlock::Null() }

    #[inline(always)]
    pub unsafe fn IsNull_PreParserBlock(mut subject: PreParserBlock) -> bool {
        PreParserStatement::IsNull(&raw mut subject as *mut PreParserStatement)
    }

    #[inline(always)]
    pub unsafe fn IsNull_PreParserExpression(subject: PreParserExpression) -> bool { subject.IsNull() }

    #[inline(always)]
    pub unsafe fn IsNull_PreParserIdentifier(subject: PreParserIdentifier) -> bool { subject.IsNull() }

    #[inline(always)]
    pub unsafe fn IsNull_PreParserStatement(mut subject: PreParserStatement) -> bool {
        PreParserStatement::IsNull(&raw mut subject)
    }

    #[inline(always)]
    pub unsafe fn IsIterationStatement(mut subject: PreParserStatement) -> bool {
        PreParserStatement::IsIterationStatement(&raw mut subject)
    }

    #[inline(always)]
    pub unsafe fn EmptyIdentifierString(this: *const Self) -> PreParserIdentifier {
        let mut result = PreParserIdentifier::Default_();
        result.string_ =
            AstValueFactory::empty_string(ParserBase_PreParser::ast_value_factory(this as *const ParserBase_PreParser));
        result
    }

    #[inline(always)]
    pub unsafe fn IsEmptyIdentifier(this: *mut Self, subject: PreParserIdentifier) -> bool {
        AstRawString::IsEmpty(subject.string_)
    }

    /// Producing data during the recursive descent.
    #[inline]
    pub unsafe fn GetSymbol(this: *const Self) -> PreParserIdentifier { PreParserIdentifier::Default_() }

    #[inline(always)]
    pub unsafe fn GetNumberAsSymbol(this: *const Self) -> PreParserIdentifier { PreParserIdentifier::Default_() }

    #[inline(always)]
    pub unsafe fn GetBigIntAsSymbol(this: *const Self) -> PreParserIdentifier { PreParserIdentifier::Default_() }

    #[inline(always)]
    pub unsafe fn ThisExpression(this: *mut Self) -> PreParserExpression {
        ParserBase_PreParser::UseThis(this as *mut ParserBase_PreParser);
        PreParserExpression::This()
    }

    #[inline(always)]
    pub unsafe fn NewThisExpression(this: *mut Self, pos: i32) -> PreParserExpression {
        ParserBase_PreParser::UseThis(this as *mut ParserBase_PreParser);
        PreParserExpression::This()
    }

    #[inline(always)]
    pub unsafe fn NewSuperPropertyReference(this: *mut Self, pos: i32) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline(always)]
    pub unsafe fn NewSuperCallReference(this: *mut Self, pos: i32) -> PreParserExpression {
        Scope::NewUnresolved(
            ParserBase_PreParser::scope(this as *const ParserBase_PreParser),
            PreParserFactory::ast_node_factory(ParserBase_PreParser::factory(this as *mut ParserBase_PreParser)),
            AstValueFactory::dot_this_function_string(ParserBase_PreParser::ast_value_factory(
                this as *const ParserBase_PreParser,
            )),
            pos,
            NORMAL_VARIABLE,
        );
        Scope::NewUnresolved(
            ParserBase_PreParser::scope(this as *const ParserBase_PreParser),
            PreParserFactory::ast_node_factory(ParserBase_PreParser::factory(this as *mut ParserBase_PreParser)),
            AstValueFactory::dot_new_target_string(ParserBase_PreParser::ast_value_factory(
                this as *const ParserBase_PreParser,
            )),
            pos,
            NORMAL_VARIABLE,
        );
        PreParserExpression::SuperCallReference()
    }

    #[inline(always)]
    pub unsafe fn NewTargetExpression(this: *mut Self, pos: i32) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline(always)]
    pub unsafe fn ImportMetaExpression(this: *mut Self, pos: i32) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline(always)]
    pub unsafe fn ExpressionFromLiteral(this: *mut Self, token: Token_Value, pos: i32) -> PreParserExpression {
        if token != Token::kString {
            return PreParserExpression::Default_();
        }
        PreParserExpression::StringLiteral()
    }

    #[inline(always)]
    pub unsafe fn ExpressionFromPrivateName(
        this: *mut Self,
        private_name_scope: *mut PrivateNameScopeIterator,
        name: *const PreParserIdentifier,
        start_position: i32,
    ) -> PreParserExpression {
        let proxy = AstNodeFactory::NewVariableProxy_AstRawString_ptr(
            PreParserFactory::ast_node_factory(ParserBase_PreParser::factory(this as *mut ParserBase_PreParser)),
            (*name).string_,
            NORMAL_VARIABLE,
            start_position,
        );
        PrivateNameScopeIterator::AddUnresolvedPrivateName(private_name_scope, proxy);
        PreParserExpression::FromIdentifier(*name)
    }

    #[inline]
    pub unsafe fn ExpressionFromIdentifier(
        this: *mut Self,
        name: *const PreParserIdentifier,
        start_position: i32,
        infer: StrongAlias<InferNameTag, bool>,
    ) -> PreParserExpression {
        ExpressionScope::<ParserTypes_PreParser, Self>::internal_NewVariable_AstRawString_ptr_i32_7deff(
            ParserBase_PreParser::expression_scope(this as *const ParserBase_PreParser),
            (*name).string_,
            start_position,
        );
        PreParserExpression::FromIdentifier(*name)
    }

    #[inline(always)]
    pub unsafe fn DeclareIdentifier(this: *mut Self, name: PreParserIdentifier, start_position: i32) {
        ExpressionScope::<ParserTypes_PreParser, Self>::internal_Declare_AstRawString_ptr_i32_7f5bb(
            ParserBase_PreParser::expression_scope(this as *const ParserBase_PreParser),
            name.string_,
            start_position,
        );
    }

    #[inline(always)]
    pub unsafe fn DeclareCatchVariableName(
        this: *mut Self,
        scope: *mut Scope,
        identifier: PreParserIdentifier,
    ) -> *mut Variable {
        Scope::DeclareCatchVariableName(scope, identifier.string_)
    }

    #[inline(always)]
    pub unsafe fn NewClassPropertyList(this: *const Self, size: i32) -> PreParserPropertyList {
        rt::zeroed!(PreParserPropertyList)
    }

    #[inline(always)]
    pub unsafe fn NewClassStaticElementList(this: *const Self, size: i32) -> PreParserPropertyList {
        rt::zeroed!(PreParserPropertyList)
    }

    #[inline(always)]
    pub unsafe fn NewClassLiteralPropertyWithAccessorInfo(
        this: *mut Self,
        scope: *mut ClassScope,
        class_info: *mut ParserBase_PreParser_ClassInfo,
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
        Self::DeclareVariableName(
            this,
            ParserBase_PreParser::AutoAccessorVariableName(
                this as *mut ParserBase_PreParser,
                ParserBase_PreParser::ast_value_factory(this as *const ParserBase_PreParser),
                {
                    let v_1 = (*class_info).autoaccessor_count;
                    (*class_info).autoaccessor_count = v_1.wrapping_add(1);
                    v_1
                },
            ),
            variable_mode::kConst,
            scope as *mut Scope,
            &raw mut was_added,
            kNoSourcePosition,
            NORMAL_VARIABLE,
        );
        let mut kind: FunctionKind =
            if is_static { function_kind::kStaticGetterFunction } else { function_kind::kGetterFunction };
        Self::AddSyntheticFunctionDeclaration(this, kind, pos.wrapping_add(1));
        kind = if is_static { function_kind::kStaticSetterFunction } else { function_kind::kSetterFunction };
        Self::AddSyntheticFunctionDeclaration(this, kind, pos.wrapping_add(2));
        PreParserFactory::NewClassLiteralProperty(
            ParserBase_PreParser::factory(this as *mut ParserBase_PreParser),
            key,
            value,
            ClassLiteralProperty::AUTO_ACCESSOR,
            is_static,
            is_computed_name,
            is_private,
        )
    }

    #[inline(always)]
    pub unsafe fn NewV8Intrinsic(
        this: *mut Self,
        name: *const PreParserIdentifier,
        arguments: *const PreParserExpressionList,
        pos: i32,
    ) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline(always)]
    pub unsafe fn NewThrowStatement(
        this: *mut Self,
        exception: *const PreParserExpression,
        pos: i32,
    ) -> PreParserStatement {
        PreParserStatement::Jump()
    }

    #[inline(always)]
    pub unsafe fn AddFormalParameter(
        this: *mut Self,
        parameters: *mut PreParserFormalParameters,
        pattern: *const PreParserExpression,
        initializer: *const PreParserExpression,
        initializer_end_position: i32,
        is_rest: bool,
    ) {
        let scope = (*parameters).scope;
        DeclarationScope::RecordParameter(scope, is_rest);
        FormalParametersBase::UpdateArityAndFunctionLength(
            parameters as *mut FormalParametersBase,
            !(*initializer).IsNull(),
            is_rest,
        );
    }

    #[inline(always)]
    pub unsafe fn ReindexComputedMemberName(
        this: *mut Self,
        expression: *const PreParserExpression,
        scope: *const AllowReindexScope,
    ) {
    }

    #[inline(always)]
    pub unsafe fn DeclareFormalParameters(this: *mut Self, parameters: *const PreParserFormalParameters) {
        if !(*parameters).is_simple {
            DeclarationScope::SetHasNonSimpleParameters((*parameters).scope);
        }
    }

    #[inline(always)]
    pub unsafe fn ExpressionListToExpression(
        this: *mut Self,
        args: *const PreParserExpressionList,
    ) -> PreParserExpression {
        PreParserExpression::Default_()
    }

    #[inline(always)]
    pub unsafe fn CountUsage(this: *mut Self, feature: Isolate_UseCounterFeature) {
        if !(*this).use_counts_.is_null() {
            let p_1 = (*this).use_counts_.offset(feature as isize);
            *p_1 = (*p_1).wrapping_add(1);
        }
    }

    #[inline(always)]
    pub unsafe fn ParsingDynamicFunctionDeclaration(this: *const Self) -> bool { false }

    #[inline(always)]
    pub unsafe fn GetEmbedderCompileHint(
        this: *mut Self,
        current_compile_hint: FunctionLiteral_EagerCompileHint,
        position: i32,
    ) -> FunctionLiteral_EagerCompileHint {
        current_compile_hint
    }
}

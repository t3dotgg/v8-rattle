// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/expression-scope.h

use crate::lib::utility::pair;
use crate::src::ast::ast::{AstNodeFactory, AstNodeFactory_2, BindingMode, BreakableStatement, Expression, VariableProxy};
use crate::src::ast::ast_function_literal_id_reindexer::AllowReindexScope;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::bounds::is_in_range_scope_type;
use crate::src::common::globals::{NO_SOURCE_POSITION, VariableKind, VariableMode, is_lexical_variable_mode, is_strict};
use crate::src::common::message_template::MessageTemplate;
use crate::src::objects::function_kind::FunctionKind;
use crate::src::parsing::func_name_inferrer::FuncNameInferrer;
use crate::src::parsing::parser::{Parser, ParserFormalParameters, ParserTypesParser};
use crate::src::parsing::parser_base::{
    NextArrowFunctionInfo, ParserBase, ParserBaseParser, ParserBasePreParser, ReportMessageAt,
};
use crate::src::parsing::preparser::{
    ParserTypesPreParser, PreParser, PreParserExpression, PreParserFactory, PreParserFormalParameters,
    PreParserFuncNameInferrer, PreParserIdentifier, PreParserStatement,
};
use crate::src::parsing::scanner::ScannerLocation;
use crate::src::utils::scoped_list::ScopedListVariableProxy;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_list::ZoneList;

/// ExpressionScope is used in a stack fashion, and is used to specialize
/// expression parsing for the task at hand. It allows the parser to reuse the
/// same code to parse destructuring declarations, assignment patterns,
/// expressions, and (async) arrow function heads.
///
/// One of the specific subclasses needs to be instantiated to tell the parser
/// the meaning of the expression it will parse next. The parser then calls
/// Record* on the expression_scope() to indicate errors. The expression_scope
/// will either discard those errors, immediately report those errors, or
/// classify the errors for later validation.
/// TODO(verwaest): Record is a slightly odd name since it will directly throw
/// for unambiguous scopes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionScope<Types, T = PreParser> {
    pub parser: *mut T,
    pub parent: *mut ExpressionScope<Types, T>,
    pub type_: ExpressionScopeScopeType,
    pub has_possible_parameter_in_scope_chain: bool,
    pub has_possible_arrow_parameter_in_scope_chain: bool,
    pub _of: std::marker::PhantomData<Types>,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ExpressionScopeScopeType {
    /// Expression or assignment target.
    Expression,
    /// Declaration or expression or assignment target.
    MaybeArrowParameterDeclaration,
    MaybeAsyncArrowParameterDeclaration,
    /// Declarations.
    ParameterDeclaration,
    VarDeclaration,
    LexicalDeclaration,
}

impl<Types: Copy, T: Copy> ExpressionScope<Types, T> {
    #[inline]
    pub unsafe fn new_variable<U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        name: *const AstRawString,
        pos: i32,
    ) -> *mut VariableProxy
    where
        V: AstNodeFactory_2,
        ParameterDeclarationParsingScope<Types, T>: Declare_2,
        VariableDeclarationParsingScope<Types, T>: Declare,
    {
        let result = ParserBase::<T, U, V, Types, W, X>::new_raw_variable(
            (*this).parser as *mut ParserBase<T, U, V, Types, W, X>,
            name,
            pos,
        );
        if Self::can_be_expression(this) {
            ExpressionParsingScope::<Types, T>::track_variable::<U, V, W, X>(
                Self::as_expression_parsing_scope(this),
                result,
            );
        } else {
            let var = Self::declare(this, name, pos);
            if Self::is_var_declaration(this) {
                let mut passed_through_with = false;
                let mut scope = ParserBase::<T, U, V, Types, W, X>::scope(
                    Self::parser(this) as *const ParserBase<T, U, V, Types, W, X>
                );
                while !Scope::is_declaration_scope(scope) {
                    if Scope::is_with_scope(scope) {
                        passed_through_with = true;
                    } else if Scope::is_catch_scope(scope) {
                        let masking_var = Scope::lookup_local(scope, name);
                        // If a variable is declared in a catch scope with a masking
                        // catch-declared variable, the initializing assignment is an
                        // assignment to the catch-declared variable instead.
                        // https://tc39.es/ecma262/#sec-variablestatements-in-catch-blocks
                        if !masking_var.is_null() {
                            VariableProxy::set_is_assigned(result);
                            if passed_through_with {
                                break;
                            }
                            VariableProxy::bind_to(result, masking_var, BindingMode::MarkUse);
                            Variable::set_maybe_assigned_2(masking_var);
                            return result;
                        }
                    }
                    scope = Scope::outer_scope(scope);
                }
                if passed_through_with {
                    // If a variable is declared in a with scope, the initializing
                    // assignment might target a with-declared variable instead.
                    Scope::add_unresolved(
                        ParserBase::<T, U, V, Types, W, X>::scope(
                            Self::parser(this) as *const ParserBase<T, U, V, Types, W, X>
                        ),
                        result,
                    );
                    return result;
                }
            }
            // When declaring a parameter, there is no use yet. While there are other
            // cases that this is not true, we need the use marked to ensure variable
            // allocation, whereas parameters are always allocated.
            // TODO(dcarney): expand the scope of the marking.
            let binding_mode: BindingMode = if matches!((*this).type_, ExpressionScopeScopeType::ParameterDeclaration) {
                BindingMode::NoMarkUse
            } else {
                BindingMode::MarkUse
            };
            VariableProxy::bind_to(result, var, binding_mode);
        }
        result
    }

    #[inline]
    pub unsafe fn merge_variable_list<U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        variable_list: *mut ScopedListVariableProxy,
    ) {
        if !Self::can_be_expression(this) {
            return;
        }
        // Merged variables come from a can_be_declaration expression scope, and
        // weren't added as unresolved references to the variable scope yet. Add
        // them to the variable scope on the boundary where it becomes clear they
        // aren't declarations. We explicitly delay declaring the variables up to
        // that point to avoid trying to add them to the unresolved list multiple
        // times, e.g., for (((a))).
        if !Self::can_be_declaration(this) {
            for proxy_initializer_pair in
                rt::each(ScopedListVariableProxy::begin(variable_list), ScopedListVariableProxy::end(variable_list))
            {
                let proxy = (*proxy_initializer_pair).first;
                Scope::add_unresolved(
                    ParserBase::<T, U, V, Types, W, X>::scope(
                        Self::parser(this) as *const ParserBase<T, U, V, Types, W, X>
                    ),
                    proxy,
                );
            }
        }
        ScopedListVariableProxy::merge_into(
            variable_list,
            ExpressionParsingScope::<Types, T>::variable_list(Self::as_expression_parsing_scope(this)),
        );
    }

    #[inline]
    pub unsafe fn declare(this: *mut Self, name: *const AstRawString, pos: i32) -> *mut Variable
    where
        ParameterDeclarationParsingScope<Types, T>: Declare_2,
        VariableDeclarationParsingScope<Types, T>: Declare,
    {
        if matches!((*this).type_, ExpressionScopeScopeType::ParameterDeclaration) {
            return <ParameterDeclarationParsingScope<Types, T> as Declare_2>::declare(
                Self::as_parameter_declaration_parsing_scope(this),
                name,
                pos,
            );
        }
        <VariableDeclarationParsingScope<Types, T> as Declare>::declare(
            Self::as_variable_declaration_parsing_scope(this),
            name,
            pos,
        )
    }

    #[inline]
    pub unsafe fn mark_identifier_as_assigned(this: *mut Self) {
        if !Self::can_be_expression(this) {
            return;
        }
        ExpressionParsingScope::<Types, T>::mark_identifier_as_assigned(Self::as_expression_parsing_scope(this));
    }

    #[inline]
    pub unsafe fn remove_async_keyword<U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self) {
        if !Self::can_be_expression(this) {
            return;
        }
        ExpressionParsingScope::<Types, T>::remove_async_keyword::<U, V, W, X>(Self::as_expression_parsing_scope(this));
    }

    #[inline]
    pub unsafe fn validate_as_pattern<U: Copy>(
        this: *mut Self,
        expression: U,
        begin: i32,
        end: i32,
        variable_index: i32,
    ) where
        ExpressionParsingScope<Types, T>: ValidatePattern<U>,
    {
        if !Self::can_be_expression(this) {
            return;
        }
        <ExpressionParsingScope<Types, T> as ValidatePattern<U>>::validate_pattern(
            Self::as_expression_parsing_scope(this),
            expression,
            begin,
            end,
            variable_index,
        );
        ExpressionParsingScope::<Types, T>::clear_expression_error(Self::as_expression_parsing_scope(this));
    }

    #[inline]
    pub unsafe fn variable_list_length(this: *mut Self) -> i32 {
        if !Self::can_be_expression(this) {
            return 0;
        }
        ScopedListVariableProxy::length(ExpressionParsingScope::<Types, T>::variable_list(
            Self::as_expression_parsing_scope(this),
        ))
    }

    #[inline]
    pub unsafe fn discard_variables_since<U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self, variable_index: i32) {
        if !Self::can_be_expression(this) {
            return;
        }
        ExpressionParsingScope::<Types, T>::discard_variables_since::<U, V, W, X>(
            Self::as_expression_parsing_scope(this),
            variable_index,
        );
    }

    #[inline]
    pub unsafe fn validate_as_expression(this: *mut Self)
    where
        ExpressionParsingScope<Types, T>: ValidateExpression,
    {
        if !Self::can_be_expression(this) {
            return;
        }
        <ExpressionParsingScope<Types, T> as ValidateExpression>::validate_expression(
            Self::as_expression_parsing_scope(this),
        );
        ExpressionParsingScope::<Types, T>::clear_pattern_error(Self::as_expression_parsing_scope(this));
    }

    /// Record async arrow parameters errors in all ambiguous async arrow scopes in
    /// the chain up to the first unambiguous scope.
    #[inline]
    pub unsafe fn record_async_arrow_parameters_error(
        this: *mut Self,
        loc: *const ScannerLocation,
        message: MessageTemplate,
    ) {
        // Only ambiguous scopes (ExpressionParsingScope, *ArrowHeadParsingScope)
        // need to propagate errors to a possible kAsyncArrowHeadParsingScope, so
        // immediately return if the current scope is not ambiguous.
        if !Self::can_be_expression(this) {
            return;
        }
        ExpressionParsingScope::<Types, T>::record_async_arrow_parameters_error(
            Self::as_expression_parsing_scope(this),
            loc,
            message,
        );
    }

    /// Record initializer errors in all scopes that can turn into parameter scopes
    /// (ArrowHeadParsingScopes) up to the first known unambiguous parameter scope.
    #[inline]
    pub unsafe fn record_parameter_initializer_error<U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        loc: *const ScannerLocation,
        message: MessageTemplate,
    ) where
        ParserBase<T, U, V, Types, W, X>: ReportMessageAt,
    {
        let mut scope = this;
        while !Self::is_certainly_parameter_declaration(scope) {
            if !(*scope).has_possible_parameter_in_scope_chain {
                return;
            }
            if Self::can_be_parameter_declaration(scope) {
                ArrowHeadParsingScope::<Types, T>::record_declaration_error(
                    Self::as_arrow_head_parsing_scope(scope),
                    loc,
                    message,
                );
            }
            scope = Self::parent(scope);
            if scope.is_null() {
                return;
            }
        }
        Self::report::<U, V, W, X>(this, *loc, message);
    }

    #[inline]
    pub unsafe fn record_this_use(this: *mut Self) {
        let mut scope = this;
        loop {
            if Self::is_arrow_head_parsing_scope(scope) {
                ArrowHeadParsingScope::<Types, T>::record_this_use(Self::as_arrow_head_parsing_scope(scope));
            }
            scope = Self::parent(scope);
            if scope.is_null() {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn record_pattern_error<U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        loc: *const ScannerLocation,
        message: MessageTemplate,
    ) where
        ParserBase<T, U, V, Types, W, X>: ReportMessageAt,
    {
        // TODO(verwaest): Non-assigning expression?
        if Self::is_certainly_pattern(this) {
            Self::report::<U, V, W, X>(this, *loc, message);
        } else {
            ExpressionParsingScope::<Types, T>::record_pattern_error(
                Self::as_expression_parsing_scope(this),
                loc,
                message,
            );
        }
    }

    #[inline]
    pub unsafe fn record_declaration_error<U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        loc: *const ScannerLocation,
        message: MessageTemplate,
    ) where
        ParserBase<T, U, V, Types, W, X>: ReportMessageAt,
    {
        if !Self::can_be_declaration(this) {
            return;
        }
        if Self::is_certainly_declaration(this) {
            Self::report::<U, V, W, X>(this, *loc, message);
        } else {
            ArrowHeadParsingScope::<Types, T>::record_declaration_error(
                Self::as_arrow_head_parsing_scope(this),
                loc,
                message,
            );
        }
    }

    #[inline]
    pub unsafe fn record_expression_error(this: *mut Self, loc: *const ScannerLocation, message: MessageTemplate) {
        if !Self::can_be_expression(this) {
            return;
        }
        // TODO(verwaest): Non-assigning expression?
        // if (IsCertainlyExpression()) report(loc, message);
        ExpressionParsingScope::<Types, T>::record_expression_error(
            Self::as_expression_parsing_scope(this),
            loc,
            message,
        );
    }

    #[inline]
    pub unsafe fn record_non_simple_parameter(this: *mut Self) {
        if !Self::is_arrow_head_parsing_scope(this) {
            return;
        }
        ArrowHeadParsingScope::<Types, T>::record_non_simple_parameter(Self::as_arrow_head_parsing_scope(this));
    }

    #[inline]
    pub unsafe fn is_certainly_declaration(this: *const Self) -> bool {
        is_in_range_scope_type(
            (*this).type_,
            ExpressionScopeScopeType::ParameterDeclaration,
            ExpressionScopeScopeType::LexicalDeclaration,
        )
    }

    #[inline]
    pub unsafe fn set_initializers(this: *mut Self, variable_index: i32, peek_position: i32) -> i32 {
        if Self::can_be_arrow_parameter_declaration(this) {
            return ExpressionParsingScope::<Types, T>::set_initializers(
                Self::as_expression_parsing_scope(this),
                variable_index,
                peek_position,
            );
        }
        variable_index
    }

    #[inline]
    pub unsafe fn can_be_arrow_parameter_declaration(this: *const Self) -> bool {
        is_in_range_scope_type(
            (*this).type_,
            ExpressionScopeScopeType::MaybeArrowParameterDeclaration,
            ExpressionScopeScopeType::MaybeAsyncArrowParameterDeclaration,
        )
    }

    #[inline]
    pub unsafe fn parser(this: *const Self) -> *mut T { (*this).parser }

    #[inline]
    pub unsafe fn parent(this: *const Self) -> *mut Self { (*this).parent }

    #[inline]
    pub unsafe fn report<U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *const Self,
        loc: ScannerLocation,
        message: MessageTemplate,
    ) where
        ParserBase<T, U, V, Types, W, X>: ReportMessageAt,
    {
        <ParserBase<T, U, V, Types, W, X> as ReportMessageAt>::report_message_at(
            (*this).parser as *mut ParserBase<T, U, V, Types, W, X>,
            loc,
            message,
        );
    }

    #[inline]
    pub unsafe fn as_expression_parsing_scope(this: *mut Self) -> *mut ExpressionParsingScope<Types, T> {
        this as *mut ExpressionParsingScope<Types, T>
    }

    #[inline]
    pub unsafe fn has_error<U: Copy, V: Copy, W: Copy, X: Copy>(this: *const Self) -> bool {
        ParserBase::<T, U, V, Types, W, X>::has_error((*this).parser as *const ParserBase<T, U, V, Types, W, X>)
    }

    #[inline]
    pub unsafe fn can_be_expression(this: *const Self) -> bool {
        is_in_range_scope_type(
            (*this).type_,
            ExpressionScopeScopeType::Expression,
            ExpressionScopeScopeType::MaybeAsyncArrowParameterDeclaration,
        )
    }

    #[inline]
    pub unsafe fn can_be_declaration(this: *const Self) -> bool {
        is_in_range_scope_type(
            (*this).type_,
            ExpressionScopeScopeType::MaybeArrowParameterDeclaration,
            ExpressionScopeScopeType::LexicalDeclaration,
        )
    }

    #[inline]
    pub unsafe fn is_lexical_declaration(this: *const Self) -> bool {
        matches!((*this).type_, ExpressionScopeScopeType::LexicalDeclaration)
    }

    #[inline]
    pub unsafe fn is_async_arrow_head_parsing_scope(this: *const Self) -> bool {
        matches!((*this).type_, ExpressionScopeScopeType::MaybeAsyncArrowParameterDeclaration)
    }

    #[inline]
    pub unsafe fn is_var_declaration(this: *const Self) -> bool {
        matches!((*this).type_, ExpressionScopeScopeType::VarDeclaration)
    }

    #[inline]
    pub unsafe fn as_arrow_head_parsing_scope(this: *mut Self) -> *mut ArrowHeadParsingScope<Types, T> {
        this as *mut ArrowHeadParsingScope<Types, T>
    }

    #[inline]
    pub unsafe fn as_parameter_declaration_parsing_scope(
        this: *mut Self,
    ) -> *mut ParameterDeclarationParsingScope<Types, T> {
        this as *mut ParameterDeclarationParsingScope<Types, T>
    }

    #[inline]
    pub unsafe fn as_variable_declaration_parsing_scope(
        this: *mut Self,
    ) -> *mut VariableDeclarationParsingScope<Types, T> {
        this as *mut VariableDeclarationParsingScope<Types, T>
    }

    #[inline]
    pub unsafe fn is_arrow_head_parsing_scope(this: *const Self) -> bool {
        is_in_range_scope_type(
            (*this).type_,
            ExpressionScopeScopeType::MaybeArrowParameterDeclaration,
            ExpressionScopeScopeType::MaybeAsyncArrowParameterDeclaration,
        )
    }

    #[inline]
    pub unsafe fn is_certainly_pattern(this: *const Self) -> bool { Self::is_certainly_declaration(this) }

    #[inline]
    pub unsafe fn can_be_parameter_declaration(this: *const Self) -> bool {
        is_in_range_scope_type(
            (*this).type_,
            ExpressionScopeScopeType::MaybeArrowParameterDeclaration,
            ExpressionScopeScopeType::ParameterDeclaration,
        )
    }

    #[inline]
    pub unsafe fn is_certainly_parameter_declaration(this: *const Self) -> bool {
        matches!((*this).type_, ExpressionScopeScopeType::ParameterDeclaration)
    }
}

impl ExpressionScope<ParserTypesParser, Parser> {
    #[inline]
    pub unsafe fn record_strict_mode_parameter_error(
        this: *mut Self,
        loc: *const ScannerLocation,
        message: MessageTemplate,
    ) {
        if !Self::can_be_parameter_declaration(this) {
            return;
        }
        if Self::is_certainly_parameter_declaration(this) {
            if is_strict(ParserBaseParser::language_mode((*this).parser as *mut ParserBaseParser)) {
                Self::report::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, *mut BreakableStatement>(
                    this, *loc, message,
                );
            } else {
                ParserFormalParameters::set_strict_parameter_error((*(*this).parser).base.parameters, loc, message);
            }
        } else if is_strict(ParserBaseParser::language_mode((*this).parser as *mut ParserBaseParser)) {
            ArrowHeadParsingScope::<ParserTypesParser, Parser>::record_declaration_error(
                Self::as_arrow_head_parsing_scope(this),
                loc,
                message,
            );
        } else if !(*(*this).parser).base.next_arrow_function_info.strict_parameter_error_location.is_valid() {
            (*(*this).parser).base.next_arrow_function_info.strict_parameter_error_location = *loc;
            (*(*this).parser).base.next_arrow_function_info.strict_parameter_error_message = message;
        }
    }

    #[inline]
    pub unsafe fn has_possible_arrow_parameter_in_scope_chain(this: *const Self) -> bool {
        (*this).has_possible_arrow_parameter_in_scope_chain
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, parser: *mut Parser, type_: ExpressionScopeScopeType) {
        (*this).parser = parser;
        (*this).parent = (*parser).base.expression_scope;
        (*this).type_ = type_;
        (*this).has_possible_parameter_in_scope_chain = Self::can_be_parameter_declaration(this)
            || (!(*this).parent.is_null() && (*(*this).parent).has_possible_parameter_in_scope_chain);
        (*this).has_possible_arrow_parameter_in_scope_chain = Self::can_be_arrow_parameter_declaration(this)
            || (!(*this).parent.is_null() && (*(*this).parent).has_possible_arrow_parameter_in_scope_chain);
        (*parser).base.expression_scope = this;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).parser).base.expression_scope = (*this).parent; }
}

impl ExpressionScope<ParserTypesPreParser> {
    #[inline]
    pub unsafe fn record_strict_mode_parameter_error(
        this: *mut Self,
        loc: *const ScannerLocation,
        message: MessageTemplate,
    ) {
        if !Self::can_be_parameter_declaration(this) {
            return;
        }
        if Self::is_certainly_parameter_declaration(this) {
            if is_strict(ParserBasePreParser::language_mode((*this).parser as *mut ParserBasePreParser)) {
                Self::report::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    PreParserFormalParameters,
                    PreParserStatement,
                >(this, *loc, message);
            } else {
                PreParserFormalParameters::set_strict_parameter_error((*(*this).parser).base.parameters, *loc, message);
            }
        } else if is_strict(ParserBasePreParser::language_mode((*this).parser as *mut ParserBasePreParser)) {
            <ArrowHeadParsingScope<ParserTypesPreParser>>::record_declaration_error(
                Self::as_arrow_head_parsing_scope(this),
                loc,
                message,
            );
        } else if !(*(*this).parser).base.next_arrow_function_info.strict_parameter_error_location.is_valid() {
            (*(*this).parser).base.next_arrow_function_info.strict_parameter_error_location = *loc;
            (*(*this).parser).base.next_arrow_function_info.strict_parameter_error_message = message;
        }
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, parser: *mut PreParser, type_: ExpressionScopeScopeType) {
        (*this).parser = parser;
        (*this).parent = (*parser).base.expression_scope;
        (*this).type_ = type_;
        (*this).has_possible_parameter_in_scope_chain = Self::can_be_parameter_declaration(this)
            || (!(*this).parent.is_null() && (*(*this).parent).has_possible_parameter_in_scope_chain);
        (*this).has_possible_arrow_parameter_in_scope_chain = Self::can_be_arrow_parameter_declaration(this)
            || (!(*this).parent.is_null() && (*(*this).parent).has_possible_arrow_parameter_in_scope_chain);
        (*parser).base.expression_scope = this;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).parser).base.expression_scope = (*this).parent; }
}

pub trait RecordStrictModeParameterError: Sized {
    unsafe fn record_strict_mode_parameter_error(
        this: *mut Self,
        loc: *const ScannerLocation,
        message: MessageTemplate,
    );
}

impl RecordStrictModeParameterError for ExpressionScope<ParserTypesParser, Parser> {
    #[inline(always)]
    unsafe fn record_strict_mode_parameter_error(
        this: *mut Self,
        loc: *const ScannerLocation,
        message: MessageTemplate,
    ) {
        ExpressionScope::<ParserTypesParser, Parser>::record_strict_mode_parameter_error(this, loc, message)
    }
}

impl RecordStrictModeParameterError for ExpressionScope<ParserTypesPreParser> {
    #[inline(always)]
    unsafe fn record_strict_mode_parameter_error(
        this: *mut Self,
        loc: *const ScannerLocation,
        message: MessageTemplate,
    ) {
        <ExpressionScope<ParserTypesPreParser>>::record_strict_mode_parameter_error(this, loc, message)
    }
}

pub trait Construct<T>: Sized {
    unsafe fn construct(this: *mut Self, parser: *mut T, type_: ExpressionScopeScopeType);
}

impl Construct<Parser> for ExpressionScope<ParserTypesParser, Parser> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, parser: *mut Parser, type_: ExpressionScopeScopeType) {
        ExpressionScope::<ParserTypesParser, Parser>::construct(this, parser, type_)
    }
}

impl Construct<PreParser> for ExpressionScope<ParserTypesPreParser> {
    #[inline(always)]
    unsafe fn construct(this: *mut Self, parser: *mut PreParser, type_: ExpressionScopeScopeType) {
        <ExpressionScope<ParserTypesPreParser>>::construct(this, parser, type_)
    }
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

impl Destroy for ExpressionScope<ParserTypesParser, Parser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ExpressionScope::<ParserTypesParser, Parser>::destroy(this) }
}

impl Destroy for ExpressionScope<ParserTypesPreParser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { <ExpressionScope<ParserTypesPreParser>>::destroy(this) }
}

/// Used to unambiguously parse var, let, const declarations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableDeclarationParsingScope<Types, T = PreParser> {
    pub parser: *mut T,
    pub parent: *mut ExpressionScope<Types, T>,
    pub type_: ExpressionScopeScopeType,
    pub has_possible_parameter_in_scope_chain: bool,
    pub has_possible_arrow_parameter_in_scope_chain: bool,
    pub mode: VariableMode,
    pub names: *mut ZoneList<*const AstRawString>,
    pub scope: *mut Scope,
    pub _of: std::marker::PhantomData<Types>,
}

impl<Types: Copy, T: Copy> VariableDeclarationParsingScope<Types, T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        ExpressionScope<Types, T>: Destroy,
    {
        <ExpressionScope<Types, T> as Destroy>::destroy(this as *mut ExpressionScope<Types, T>);
    }

    #[inline]
    pub unsafe fn construct<U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        parser: *mut T,
        mode: VariableMode,
        names: *mut ZoneList<*const AstRawString>,
    ) where
        ExpressionScope<Types, T>: Construct<T>,
    {
        <ExpressionScope<Types, T> as Construct<T>>::construct(
            this as *mut ExpressionScope<Types, T>,
            parser,
            if is_lexical_variable_mode(mode) {
                ExpressionScopeScopeType::LexicalDeclaration
            } else {
                ExpressionScopeScopeType::VarDeclaration
            },
        );
        (*this).mode = mode;
        (*this).names = names;
        (*this).scope = ParserBase::<T, U, V, Types, W, X>::scope(parser as *const ParserBase<T, U, V, Types, W, X>);
    }
}

impl VariableDeclarationParsingScope<ParserTypesParser, Parser> {
    #[inline]
    pub unsafe fn declare(this: *mut Self, name: *const AstRawString, pos: i32) -> *mut Variable {
        let kind = VariableKind::NORMAL_VARIABLE;
        let mut was_added = false;
        let var = Parser::declare_variable(
            ExpressionScope::<ParserTypesParser, Parser>::parser(
                this as *const ExpressionScope<ParserTypesParser, Parser>,
            ),
            name,
            kind,
            (*this).mode,
            Variable::default_initialization_flag((*this).mode),
            (*this).scope,
            &raw mut was_added,
            pos,
            NO_SOURCE_POSITION,
        );
        if was_added && Scope::num_var((*this).scope) > MAX_NUM_FUNCTION_LOCALS {
            ParserBaseParser::report_message(
                ExpressionScope::<ParserTypesParser, Parser>::parser(
                    this as *const ExpressionScope<ParserTypesParser, Parser>,
                ) as *mut ParserBaseParser,
                MessageTemplate::TooManyVariables,
            );
        }
        if !(*this).names.is_null() {
            ZoneList::<*const AstRawString>::add_2(
                (*this).names,
                name,
                ParserBaseParser::zone(ExpressionScope::<ParserTypesParser, Parser>::parser(
                    this as *const ExpressionScope<ParserTypesParser, Parser>,
                ) as *const ParserBaseParser),
            );
        }
        if ExpressionScope::<ParserTypesParser, Parser>::is_lexical_declaration(
            this as *const ExpressionScope<ParserTypesParser, Parser>,
        ) {
            if ParserBaseParser::is_let(
                ExpressionScope::<ParserTypesParser, Parser>::parser(
                    this as *const ExpressionScope<ParserTypesParser, Parser>,
                ) as *const ParserBaseParser,
                name,
            ) {
                ParserBaseParser::report_message_at_parser(
                    ExpressionScope::<ParserTypesParser, Parser>::parser(
                        this as *const ExpressionScope<ParserTypesParser, Parser>,
                    ) as *mut ParserBaseParser,
                    ScannerLocation::with_b(pos, pos.wrapping_add(AstRawString::length(name))),
                    MessageTemplate::LetInLexicalBinding,
                );
            }
        } else if ParserBaseParser::loop_nesting_depth(ExpressionScope::<ParserTypesParser, Parser>::parser(
            this as *const ExpressionScope<ParserTypesParser, Parser>,
        ) as *const ParserBaseParser)
            > 0
        {
            // Due to hoisting, the value of a 'var'-declared variable may actually
            // change even if the code contains only the "initial" assignment,
            // namely when that assignment occurs inside a loop.  For example:
            //
            //   let i = 10;
            //   do { var x = i } while (i--):
            //
            // Note that non-lexical variables include temporaries, which may also
            // get assigned inside a loop due to the various rewritings that the
            // parser performs.
            //
            // Pessimistically mark all vars in loops as assigned. This
            // overapproximates the actual assigned vars due to unassigned var
            // without initializer, but that's unlikely anyway.
            //
            // This also handles marking of loop variables in for-in and for-of
            // loops, as determined by loop-nesting-depth.
            Variable::set_maybe_assigned_2(var);
        }
        var
    }
}

impl VariableDeclarationParsingScope<ParserTypesPreParser> {
    #[inline]
    pub unsafe fn declare(this: *mut Self, name: *const AstRawString, pos: i32) -> *mut Variable {
        let kind = VariableKind::NORMAL_VARIABLE;
        let mut was_added = false;
        let var = PreParser::declare_variable(
            <ExpressionScope<ParserTypesPreParser>>::parser(this as *const ExpressionScope<ParserTypesPreParser>),
            name,
            kind,
            (*this).mode,
            Variable::default_initialization_flag((*this).mode),
            (*this).scope,
            &raw mut was_added,
            pos,
        );
        if was_added && Scope::num_var((*this).scope) > MAX_NUM_FUNCTION_LOCALS {
            ParserBasePreParser::report_message(
                <ExpressionScope<ParserTypesPreParser>>::parser(this as *const ExpressionScope<ParserTypesPreParser>)
                    as *mut ParserBasePreParser,
                MessageTemplate::TooManyVariables,
            );
        }
        if !(*this).names.is_null() {
            ZoneList::<*const AstRawString>::add_2(
                (*this).names,
                name,
                ParserBasePreParser::zone(<ExpressionScope<ParserTypesPreParser>>::parser(
                    this as *const ExpressionScope<ParserTypesPreParser>,
                ) as *const ParserBasePreParser),
            );
        }
        if <ExpressionScope<ParserTypesPreParser>>::is_lexical_declaration(
            this as *const ExpressionScope<ParserTypesPreParser>,
        ) {
            if ParserBasePreParser::is_let(
                <ExpressionScope<ParserTypesPreParser>>::parser(this as *const ExpressionScope<ParserTypesPreParser>)
                    as *const ParserBasePreParser,
                name,
            ) {
                ParserBasePreParser::report_message_at_pre_parser(
                    <ExpressionScope<ParserTypesPreParser>>::parser(
                        this as *const ExpressionScope<ParserTypesPreParser>,
                    ) as *mut ParserBasePreParser,
                    ScannerLocation::with_b(pos, pos.wrapping_add(AstRawString::length(name))),
                    MessageTemplate::LetInLexicalBinding,
                );
            }
        } else if ParserBasePreParser::loop_nesting_depth(<ExpressionScope<ParserTypesPreParser>>::parser(
            this as *const ExpressionScope<ParserTypesPreParser>,
        ) as *const ParserBasePreParser)
            > 0
        {
            // Due to hoisting, the value of a 'var'-declared variable may actually
            // change even if the code contains only the "initial" assignment,
            // namely when that assignment occurs inside a loop.  For example:
            //
            //   let i = 10;
            //   do { var x = i } while (i--):
            //
            // Note that non-lexical variables include temporaries, which may also
            // get assigned inside a loop due to the various rewritings that the
            // parser performs.
            //
            // Pessimistically mark all vars in loops as assigned. This
            // overapproximates the actual assigned vars due to unassigned var
            // without initializer, but that's unlikely anyway.
            //
            // This also handles marking of loop variables in for-in and for-of
            // loops, as determined by loop-nesting-depth.
            Variable::set_maybe_assigned_2(var);
        }
        var
    }
}

/// Limit the allowed number of local variables in a function. The hard limit
/// in Ignition is 2^31-1 due to the size of register operands. We limit it to
/// a more reasonable lower up-limit.
pub const MAX_NUM_FUNCTION_LOCALS: i32 = (1 << 23) - 1;

impl<Types: Copy, T: Copy> rt::Destroy for VariableDeclarationParsingScope<Types, T>
where
    ExpressionScope<Types, T>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut VariableDeclarationParsingScope<Types, T>) {
        VariableDeclarationParsingScope::<Types, T>::destroy(this)
    }
}

pub trait Declare: Sized {
    unsafe fn declare(this: *mut Self, name: *const AstRawString, pos: i32) -> *mut Variable;
}

impl Declare for VariableDeclarationParsingScope<ParserTypesParser, Parser> {
    #[inline(always)]
    unsafe fn declare(this: *mut Self, name: *const AstRawString, pos: i32) -> *mut Variable {
        VariableDeclarationParsingScope::<ParserTypesParser, Parser>::declare(this, name, pos)
    }
}

impl Declare for VariableDeclarationParsingScope<ParserTypesPreParser> {
    #[inline(always)]
    unsafe fn declare(this: *mut Self, name: *const AstRawString, pos: i32) -> *mut Variable {
        <VariableDeclarationParsingScope<ParserTypesPreParser>>::declare(this, name, pos)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterDeclarationParsingScope<Types, T = PreParser> {
    pub parser: *mut T,
    pub parent: *mut ExpressionScope<Types, T>,
    pub type_: ExpressionScopeScopeType,
    pub has_possible_parameter_in_scope_chain: bool,
    pub has_possible_arrow_parameter_in_scope_chain: bool,
    pub duplicate_loc: ScannerLocation,
    pub _of: std::marker::PhantomData<Types>,
}

impl<Types: Copy, T: Copy> ParameterDeclarationParsingScope<Types, T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        ExpressionScope<Types, T>: Destroy,
    {
        <ExpressionScope<Types, T> as Destroy>::destroy(this as *mut ExpressionScope<Types, T>);
    }

    #[inline]
    pub unsafe fn construct(this: *mut Self, parser: *mut T)
    where
        ExpressionScope<Types, T>: Construct<T>,
    {
        <ExpressionScope<Types, T> as Construct<T>>::construct(
            this as *mut ExpressionScope<Types, T>,
            parser,
            ExpressionScopeScopeType::ParameterDeclaration,
        );
        (*this).duplicate_loc = ScannerLocation::invalid();
    }

    #[inline]
    pub unsafe fn has_duplicate(this: *const Self) -> bool { (*this).duplicate_loc.is_valid() }
}

impl ParameterDeclarationParsingScope<ParserTypesParser, Parser> {
    #[inline]
    pub unsafe fn declare(this: *mut Self, name: *const AstRawString, pos: i32) -> *mut Variable {
        let kind = VariableKind::PARAMETER_VARIABLE;
        let mode = VariableMode::Var;
        let mut was_added = false;
        let var = Parser::declare_variable(
            ExpressionScope::<ParserTypesParser, Parser>::parser(
                this as *const ExpressionScope<ParserTypesParser, Parser>,
            ),
            name,
            kind,
            mode,
            Variable::default_initialization_flag(mode),
            ParserBaseParser::scope(ExpressionScope::<ParserTypesParser, Parser>::parser(
                this as *const ExpressionScope<ParserTypesParser, Parser>,
            ) as *const ParserBaseParser),
            &raw mut was_added,
            pos,
            NO_SOURCE_POSITION,
        );
        if !Self::has_duplicate(this) && !was_added {
            (*this).duplicate_loc = ScannerLocation::with_b(pos, pos.wrapping_add(AstRawString::length(name)));
        }
        var
    }

    #[inline]
    pub unsafe fn duplicate_location(this: *const Self) -> *const ScannerLocation { &raw const (*this).duplicate_loc }
}

impl ParameterDeclarationParsingScope<ParserTypesPreParser> {
    #[inline]
    pub unsafe fn declare(this: *mut Self, name: *const AstRawString, pos: i32) -> *mut Variable {
        let kind = VariableKind::PARAMETER_VARIABLE;
        let mode = VariableMode::Var;
        let mut was_added = false;
        let var = PreParser::declare_variable(
            <ExpressionScope<ParserTypesPreParser>>::parser(this as *const ExpressionScope<ParserTypesPreParser>),
            name,
            kind,
            mode,
            Variable::default_initialization_flag(mode),
            ParserBasePreParser::scope(<ExpressionScope<ParserTypesPreParser>>::parser(
                this as *const ExpressionScope<ParserTypesPreParser>,
            ) as *const ParserBasePreParser),
            &raw mut was_added,
            pos,
        );
        if !Self::has_duplicate(this) && !was_added {
            (*this).duplicate_loc = ScannerLocation::with_b(pos, pos.wrapping_add(AstRawString::length(name)));
        }
        var
    }
}

impl<Types: Copy, T: Copy> rt::Destroy for ParameterDeclarationParsingScope<Types, T>
where
    ExpressionScope<Types, T>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut ParameterDeclarationParsingScope<Types, T>) {
        ParameterDeclarationParsingScope::<Types, T>::destroy(this)
    }
}

pub trait Declare_2: Sized {
    unsafe fn declare(this: *mut Self, name: *const AstRawString, pos: i32) -> *mut Variable;
}

impl Declare_2 for ParameterDeclarationParsingScope<ParserTypesParser, Parser> {
    #[inline(always)]
    unsafe fn declare(this: *mut Self, name: *const AstRawString, pos: i32) -> *mut Variable {
        ParameterDeclarationParsingScope::<ParserTypesParser, Parser>::declare(this, name, pos)
    }
}

impl Declare_2 for ParameterDeclarationParsingScope<ParserTypesPreParser> {
    #[inline(always)]
    unsafe fn declare(this: *mut Self, name: *const AstRawString, pos: i32) -> *mut Variable {
        <ParameterDeclarationParsingScope<ParserTypesPreParser>>::declare(this, name, pos)
    }
}

/// Parsing expressions is always ambiguous between at least left-hand-side and
/// right-hand-side of assignments. This class is used to keep track of errors
/// relevant for either side until it is clear what was being parsed.
/// The class also keeps track of all variable proxies that are created while the
/// scope was active. If the scope is an expression, the variable proxies will be
/// added to the unresolved list. Otherwise they are declarations and aren't
/// added. The list is also used to mark the variables as assigned in case we are
/// parsing an assignment expression.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionParsingScope<Types, T = PreParser> {
    pub base: ExpressionScope<Types, T>,
    pub variable_list: ScopedListVariableProxy,
    pub messages: [MessageTemplate; ErrorNumber::NumberOfErrors as usize],
    pub locations: [ScannerLocation; ErrorNumber::NumberOfErrors as usize],
    pub has_async_arrow_in_scope_chain: bool,
    pub _of: std::marker::PhantomData<Types>,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ErrorNumber {
    ExpressionIndex = 0,
    PatternIndex = 1,
    NumberOfErrors = 2,
}

impl<Types: Copy, T: Copy> ExpressionParsingScope<Types, T> {
    #[inline]
    pub unsafe fn construct<U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        parser: *mut T,
        type_: ExpressionScopeScopeType,
    ) where
        ExpressionScope<Types, T>: Construct<T>,
    {
        <ExpressionScope<Types, T> as Construct<T>>::construct(this as *mut ExpressionScope<Types, T>, parser, type_);
        (*this).variable_list = ScopedListVariableProxy::new(ParserBase::<T, U, V, Types, W, X>::variable_buffer(
            parser as *mut ParserBase<T, U, V, Types, W, X>,
        ));
        rt::construct_array(
            &raw mut (*this).locations as *mut ScannerLocation,
            rt::len(&raw const (*this).locations),
            |e_1| *e_1 = ScannerLocation::new(),
        );
        (*this).has_async_arrow_in_scope_chain =
            matches!(type_, ExpressionScopeScopeType::MaybeAsyncArrowParameterDeclaration)
                || (!ExpressionScope::<Types, T>::parent(this as *const ExpressionScope<Types, T>).is_null()
                    && ExpressionScope::<Types, T>::can_be_expression(ExpressionScope::<Types, T>::parent(
                        this as *const ExpressionScope<Types, T>,
                    ))
                    && (*ExpressionScope::<Types, T>::as_expression_parsing_scope(
                        ExpressionScope::<Types, T>::parent(this as *const ExpressionScope<Types, T>),
                    ))
                    .has_async_arrow_in_scope_chain);
        Self::clear(this, ErrorNumber::ExpressionIndex as i32);
        Self::clear(this, ErrorNumber::PatternIndex as i32);
    }

    #[inline]
    pub unsafe fn record_async_arrow_parameters_error(
        this: *mut Self,
        loc: *const ScannerLocation,
        message: MessageTemplate,
    ) {
        let mut scope = this as *mut ExpressionScope<Types, T>;
        while !scope.is_null() {
            if !ExpressionScope::<Types, T>::can_be_expression(scope)
                || !(*ExpressionScope::<Types, T>::as_expression_parsing_scope(scope)).has_async_arrow_in_scope_chain
            {
                break;
            }
            if matches!((*scope).type_, ExpressionScopeScopeType::MaybeAsyncArrowParameterDeclaration) {
                ArrowHeadParsingScope::<Types, T>::record_declaration_error(
                    ExpressionScope::<Types, T>::as_arrow_head_parsing_scope(scope),
                    loc,
                    message,
                );
            }
            scope = ExpressionScope::<Types, T>::parent(scope);
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        ExpressionScope<Types, T>: Destroy,
    {
        ScopedListVariableProxy::destroy(&raw mut (*this).variable_list);
        <ExpressionScope<Types, T> as Destroy>::destroy(this as *mut ExpressionScope<Types, T>);
    }

    #[inline]
    pub unsafe fn record_expression_error(this: *mut Self, loc: *const ScannerLocation, message: MessageTemplate) {
        Self::record(this, ErrorNumber::ExpressionIndex as i32, loc, message);
    }

    #[inline]
    pub unsafe fn record_pattern_error(this: *mut Self, loc: *const ScannerLocation, message: MessageTemplate) {
        Self::record(this, ErrorNumber::PatternIndex as i32, loc, message);
    }

    #[inline]
    pub unsafe fn discard_variables_since<U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self, variable_index: i32) {
        if ExpressionScope::<Types, T>::can_be_declaration(this as *const ExpressionScope<Types, T>) {
            let mut i = variable_index;
            while i < ScopedListVariableProxy::length(&raw const (*this).variable_list) {
                Scope::add_unresolved(
                    ParserBase::<T, U, V, Types, W, X>::scope(ExpressionScope::<Types, T>::parser(
                        this as *const ExpressionScope<Types, T>,
                    )
                        as *const ParserBase<T, U, V, Types, W, X>),
                    (*ScopedListVariableProxy::at_mut_variable_proxy(&raw mut (*this).variable_list, i)).first,
                );
                i += 1;
            }
        }
        ScopedListVariableProxy::rewind(&raw mut (*this).variable_list, variable_index);
    }

    #[inline]
    pub unsafe fn clear_expression_error(this: *mut Self) { Self::clear(this, ErrorNumber::ExpressionIndex as i32); }

    #[inline]
    pub unsafe fn clear_pattern_error(this: *mut Self) { Self::clear(this, ErrorNumber::PatternIndex as i32); }

    #[inline]
    pub unsafe fn track_variable<U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self, variable: *mut VariableProxy) {
        if !ExpressionScope::<Types, T>::can_be_declaration(this as *const ExpressionScope<Types, T>) {
            Scope::add_unresolved(
                ParserBase::<T, U, V, Types, W, X>::scope(ExpressionScope::<Types, T>::parser(
                    this as *const ExpressionScope<Types, T>,
                ) as *const ParserBase<T, U, V, Types, W, X>),
                variable,
            );
        }
        ScopedListVariableProxy::add_variable_proxy(
            &raw mut (*this).variable_list,
            pair::<*mut VariableProxy, i32>::with_u1(variable, NO_SOURCE_POSITION),
        );
    }

    #[inline]
    pub unsafe fn remove_async_keyword<U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self) {
        let proxy = (*ScopedListVariableProxy::at_mut_variable_proxy(
            &raw mut (*this).variable_list,
            ScopedListVariableProxy::length(&raw const (*this).variable_list).wrapping_sub(1),
        ))
        .first;
        if !ExpressionScope::<Types, T>::can_be_declaration(this as *const ExpressionScope<Types, T>) {
            Scope::delete_unresolved(
                ParserBase::<T, U, V, Types, W, X>::scope(ExpressionScope::<Types, T>::parser(
                    this as *const ExpressionScope<Types, T>,
                ) as *const ParserBase<T, U, V, Types, W, X>),
                proxy,
            );
        }
        ScopedListVariableProxy::drop_last(&raw mut (*this).variable_list);
    }

    #[inline]
    pub unsafe fn mark_identifier_as_assigned(this: *mut Self) {
        // It's possible we're parsing a syntax error. In that case it's not
        // guaranteed that there's a variable in the list.
        if ScopedListVariableProxy::length(&raw const (*this).variable_list) == 0 {
            return;
        }
        VariableProxy::set_is_assigned(
            (*ScopedListVariableProxy::at_mut_variable_proxy(
                &raw mut (*this).variable_list,
                ScopedListVariableProxy::length(&raw const (*this).variable_list).wrapping_sub(1),
            ))
            .first,
        );
    }

    #[inline]
    pub unsafe fn set_initializers(this: *mut Self, first_variable_index: i32, position: i32) -> i32 {
        let len = ScopedListVariableProxy::length(&raw const (*this).variable_list);
        if len == 0 {
            return 0;
        }
        let end = len.wrapping_sub(1);
        let mut i = end;
        while i >= first_variable_index
            && (*ScopedListVariableProxy::at_mut_variable_proxy(&raw mut (*this).variable_list, i)).second
                == NO_SOURCE_POSITION
        {
            (*ScopedListVariableProxy::at_mut_variable_proxy(&raw mut (*this).variable_list, i)).second = position;
            i = i.wrapping_sub(1);
        }
        len
    }

    #[inline]
    pub unsafe fn variable_list(this: *mut Self) -> *mut ScopedListVariableProxy { &raw mut (*this).variable_list }

    #[inline]
    pub unsafe fn validate_pattern<U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self)
    where
        ParserBase<T, U, V, Types, W, X>: ReportMessageAt,
    {
        Self::validate::<U, V, W, X>(this, ErrorNumber::PatternIndex as i32);
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self, index: i32) {
        *(&raw mut (*this).messages as *mut MessageTemplate).offset(index as isize) = MessageTemplate::None;
        *(&raw mut (*this).locations as *mut ScannerLocation).offset(index as isize) = ScannerLocation::invalid();
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self, index: i32) -> bool {
        !(*(&raw const (*this).locations as *const ScannerLocation).offset(index as isize)).is_valid()
    }

    #[inline]
    pub unsafe fn record(this: *mut Self, index: i32, loc: *const ScannerLocation, message: MessageTemplate) {
        if !Self::is_valid(this, index) {
            return;
        }
        *(&raw mut (*this).messages as *mut MessageTemplate).offset(index as isize) = message;
        *(&raw mut (*this).locations as *mut ScannerLocation).offset(index as isize) = *loc;
    }

    #[inline]
    pub unsafe fn validate<U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self, index: i32)
    where
        ParserBase<T, U, V, Types, W, X>: ReportMessageAt,
    {
        if !Self::is_valid(this, index) {
            Self::report::<U, V, W, X>(this, index);
        }
    }

    #[inline]
    pub unsafe fn report<U: Copy, V: Copy, W: Copy, X: Copy>(this: *const Self, index: i32)
    where
        ParserBase<T, U, V, Types, W, X>: ReportMessageAt,
    {
        ExpressionScope::<Types, T>::report::<U, V, W, X>(
            this as *const ExpressionScope<Types, T>,
            *(&raw const (*this).locations as *const ScannerLocation).offset(index as isize),
            *(&raw const (*this).messages as *const MessageTemplate).offset(index as isize),
        );
    }
}

impl ExpressionParsingScope<ParserTypesParser, Parser> {
    #[inline]
    pub unsafe fn validate_and_rewrite_reference(
        this: *mut Self,
        expression: *mut Expression,
        beg_pos: i32,
        end_pos: i32,
    ) -> *mut Expression {
        if ParserBaseParser::is_assignable_identifier::<*mut Expression, *const AstRawString>(
            ExpressionScope::<ParserTypesParser, Parser>::parser(
                this as *const ExpressionScope<ParserTypesParser, Parser>,
            ) as *mut ParserBaseParser,
            expression,
        ) {
            Self::mark_identifier_as_assigned(this);
            return expression;
        } else if (*expression).base.is_property() {
            Self::validate_expression(this);
            return expression;
        }
        Self::validate_expression(this);
        let early_error = false;
        ParserBaseParser::rewrite_invalid_reference_expression(
            ExpressionScope::<ParserTypesParser, Parser>::parser(
                this as *const ExpressionScope<ParserTypesParser, Parser>,
            ) as *mut ParserBaseParser,
            expression,
            beg_pos,
            end_pos,
            MessageTemplate::InvalidLhsInFor,
            early_error,
        )
    }

    #[inline]
    pub unsafe fn validate_expression(this: *mut Self) {
        Self::validate::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, *mut BreakableStatement>(
            this,
            ErrorNumber::ExpressionIndex as i32,
        );
    }

    #[inline]
    pub unsafe fn validate_pattern_with_expression(
        this: *mut Self,
        expression: *mut Expression,
        begin: i32,
        end: i32,
        variable_index: i32,
    ) {
        Self::validate::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, *mut BreakableStatement>(
            this,
            ErrorNumber::PatternIndex as i32,
        );
        if (*expression).is_parenthesized() {
            ExpressionScope::<ParserTypesParser, Parser>::report::<
                FuncNameInferrer,
                AstNodeFactory,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(
                this as *const ExpressionScope<ParserTypesParser, Parser>,
                ScannerLocation::with_b(begin, end),
                MessageTemplate::InvalidDestructuringTarget,
            );
        }
        let mut i = variable_index;
        while i < ScopedListVariableProxy::length(&raw const (*this).variable_list) {
            VariableProxy::set_is_assigned(
                (*ScopedListVariableProxy::at_mut_variable_proxy(&raw mut (*this).variable_list, i)).first,
            );
            i += 1;
        }
    }
}

impl ExpressionParsingScope<ParserTypesPreParser> {
    #[inline]
    pub unsafe fn validate_and_rewrite_reference(
        this: *mut Self,
        mut expression: PreParserExpression,
        beg_pos: i32,
        end_pos: i32,
    ) -> PreParserExpression {
        if ParserBasePreParser::is_assignable_identifier::<PreParserExpression, PreParserIdentifier>(
            <ExpressionScope<ParserTypesPreParser>>::parser(this as *const ExpressionScope<ParserTypesPreParser>)
                as *mut ParserBasePreParser,
            expression,
        ) {
            Self::mark_identifier_as_assigned(this);
            return expression;
        } else if (*PreParserExpression::arrow(&raw mut expression)).is_property() {
            Self::validate_expression(this);
            return expression;
        }
        Self::validate_expression(this);
        let early_error = false;
        ParserBasePreParser::rewrite_invalid_reference_expression(
            <ExpressionScope<ParserTypesPreParser>>::parser(this as *const ExpressionScope<ParserTypesPreParser>)
                as *mut ParserBasePreParser,
            expression,
            beg_pos,
            end_pos,
            MessageTemplate::InvalidLhsInFor,
            early_error,
        )
    }

    #[inline]
    pub unsafe fn validate_expression(this: *mut Self) {
        Self::validate::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(
            this,
            ErrorNumber::ExpressionIndex as i32,
        );
    }

    #[inline]
    pub unsafe fn validate_pattern_with_expression(
        this: *mut Self,
        mut expression: PreParserExpression,
        begin: i32,
        end: i32,
        variable_index: i32,
    ) {
        Self::validate::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(
            this,
            ErrorNumber::PatternIndex as i32,
        );
        if (*PreParserExpression::arrow(&raw mut expression)).is_parenthesized() {
            <ExpressionScope<ParserTypesPreParser>>::report::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(
                this as *const ExpressionScope<ParserTypesPreParser>,
                ScannerLocation::with_b(begin, end),
                MessageTemplate::InvalidDestructuringTarget,
            );
        }
        let mut i = variable_index;
        while i < ScopedListVariableProxy::length(&raw const (*this).variable_list) {
            VariableProxy::set_is_assigned(
                (*ScopedListVariableProxy::at_mut_variable_proxy(&raw mut (*this).variable_list, i)).first,
            );
            i += 1;
        }
    }
}

impl<Types: Copy, T: Copy> rt::Destroy for ExpressionParsingScope<Types, T>
where
    ExpressionScope<Types, T>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpressionParsingScope<Types, T>) { ExpressionParsingScope::<Types, T>::destroy(this) }
}

pub trait ValidateExpression: Sized {
    unsafe fn validate_expression(this: *mut Self);
}

impl ValidateExpression for ExpressionParsingScope<ParserTypesParser, Parser> {
    #[inline(always)]
    unsafe fn validate_expression(this: *mut Self) {
        ExpressionParsingScope::<ParserTypesParser, Parser>::validate_expression(this)
    }
}

impl ValidateExpression for ExpressionParsingScope<ParserTypesPreParser> {
    #[inline(always)]
    unsafe fn validate_expression(this: *mut Self) {
        <ExpressionParsingScope<ParserTypesPreParser>>::validate_expression(this)
    }
}

pub trait ValidatePattern<T>: Sized {
    unsafe fn validate_pattern(this: *mut Self, expression: T, begin: i32, end: i32, variable_index: i32);
}

impl ValidatePattern<*mut Expression> for ExpressionParsingScope<ParserTypesParser, Parser> {
    #[inline(always)]
    unsafe fn validate_pattern(
        this: *mut Self,
        expression: *mut Expression,
        begin: i32,
        end: i32,
        variable_index: i32,
    ) {
        ExpressionParsingScope::<ParserTypesParser, Parser>::validate_pattern_with_expression(
            this,
            expression,
            begin,
            end,
            variable_index,
        )
    }
}

impl ValidatePattern<PreParserExpression> for ExpressionParsingScope<ParserTypesPreParser> {
    #[inline(always)]
    unsafe fn validate_pattern(
        this: *mut Self,
        expression: PreParserExpression,
        begin: i32,
        end: i32,
        variable_index: i32,
    ) {
        <ExpressionParsingScope<ParserTypesPreParser>>::validate_pattern_with_expression(
            this,
            expression,
            begin,
            end,
            variable_index,
        )
    }
}

/// This class is used to parse multiple ambiguous expressions and declarations
/// in the same scope. E.g., in async(X,Y,Z) or [X,Y,Z], X and Y and Z will all
/// be parsed in the respective outer ArrowHeadParsingScope and
/// ExpressionParsingScope. It provides a clean error state in the underlying
/// scope to parse the individual expressions, while keeping track of the
/// expression and pattern errors since the start. The AccumulationScope is only
/// used to keep track of the errors so far, and the underlying ExpressionScope
/// keeps being used as the expression_scope(). If the expression_scope() isn't
/// ambiguous, this class does not do anything.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccumulationScope<Types, T = PreParser> {
    pub scope: *mut ExpressionParsingScope<Types, T>,
    pub messages: [MessageTemplate; 2],
    pub locations: [ScannerLocation; 2],
    pub _of: std::marker::PhantomData<Types>,
}

pub const NUMBER_OF_ERRORS: i32 = ErrorNumber::NumberOfErrors as i32;

impl<Types: Copy, T: Copy> AccumulationScope<Types, T> {
    #[inline]
    pub unsafe fn new(scope: *mut ExpressionScope<Types, T>) -> Self {
        let mut this = Self {
            scope: std::ptr::null_mut::<ExpressionParsingScope<Types, T>>(),
            messages: rt::room!([MessageTemplate; 2]),
            locations: {
                let mut v = rt::room!([ScannerLocation; 2]);
                rt::construct_array(&raw mut v as *mut ScannerLocation, rt::len(&raw const v), |e_2| {
                    *e_2 = ScannerLocation::new()
                });
                v
            },
            _of: std::marker::PhantomData,
        };
        if !ExpressionScope::<Types, T>::can_be_expression(scope) {
            return this;
        }
        this.scope = ExpressionScope::<Types, T>::as_expression_parsing_scope(scope);
        for i in 0..NUMBER_OF_ERRORS {
            Self::copy(&raw mut this, i);
            ExpressionParsingScope::<Types, T>::clear(this.scope, i);
        }
        this
    }

    /// Merge errors from the underlying ExpressionParsingScope into this scope.
    /// Only keeps the first error across all accumulate calls, and removes the
    /// error from the underlying scope.
    #[inline]
    pub unsafe fn accumulate(this: *mut Self) {
        if (*this).scope.is_null() {
            return;
        }
        for i in 0..NUMBER_OF_ERRORS {
            if !(*(&raw mut (*this).locations as *mut ScannerLocation).offset(i as isize)).is_valid() {
                Self::copy(this, i);
            }
            ExpressionParsingScope::<Types, T>::clear((*this).scope, i);
        }
    }

    /// This is called instead of Accumulate in case the parsed member is already
    /// known to be an expression. In that case we don't need to accumulate the
    /// expression but rather validate it immediately. We also ignore the pattern
    /// error since the parsed member is known to not be a pattern. This is
    /// necessary for "{x:1}.y" parsed as part of an assignment pattern. {x:1} will
    /// record a pattern error, but "{x:1}.y" is actually a valid as part of an
    /// assignment pattern since it's a property access.
    #[inline]
    pub unsafe fn validate_expression(this: *mut Self)
    where
        ExpressionParsingScope<Types, T>: ValidateExpression,
    {
        if (*this).scope.is_null() {
            return;
        }
        <ExpressionParsingScope<Types, T> as ValidateExpression>::validate_expression((*this).scope);
        ExpressionParsingScope::<Types, T>::clear((*this).scope, ErrorNumber::PatternIndex as i32);
    }

    #[inline]
    pub unsafe fn validate_declaration<U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self)
    where
        ExpressionParsingScope<Types, T>: ValidateExpression,
        ParserBase<T, U, V, Types, W, X>: ReportMessageAt,
    {
        if (*this).scope.is_null() {
            return;
        }
        if !ExpressionScope::<Types, T>::is_arrow_head_parsing_scope((*this).scope as *const ExpressionScope<Types, T>)
        {
            Self::validate_expression(this);
            return;
        }
        Self::accumulate(this);
        Self::copy_back(this, ErrorNumber::PatternIndex as i32);
        ArrowHeadParsingScope::<Types, T>::validate_declaration::<U, V, W, X>(
            ExpressionScope::<Types, T>::as_arrow_head_parsing_scope((*this).scope as *mut ExpressionScope<Types, T>),
        );
        ExpressionParsingScope::<Types, T>::clear((*this).scope, ErrorNumber::PatternIndex as i32);
        Self::clear(this, ErrorNumber::ExpressionIndex as i32);
        Self::clear(this, ErrorNumber::PatternIndex as i32);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if (*this).scope.is_null() {
            return;
        }
        Self::accumulate(this);
        for i in 0..NUMBER_OF_ERRORS {
            Self::copy_back(this, i);
        }
    }

    #[inline]
    pub unsafe fn copy(this: *mut Self, entry: i32) {
        *(&raw mut (*this).messages as *mut MessageTemplate).offset(entry as isize) =
            *(&raw mut (*(*this).scope).messages as *mut MessageTemplate).offset(entry as isize);
        *(&raw mut (*this).locations as *mut ScannerLocation).offset(entry as isize) =
            *(&raw mut (*(*this).scope).locations as *mut ScannerLocation).offset(entry as isize);
    }

    #[inline]
    pub unsafe fn copy_back(this: *mut Self, entry: i32) {
        if !(*(&raw mut (*this).locations as *mut ScannerLocation).offset(entry as isize)).is_valid() {
            return;
        }
        *(&raw mut (*(*this).scope).messages as *mut MessageTemplate).offset(entry as isize) =
            *(&raw mut (*this).messages as *mut MessageTemplate).offset(entry as isize);
        *(&raw mut (*(*this).scope).locations as *mut ScannerLocation).offset(entry as isize) =
            *(&raw mut (*this).locations as *mut ScannerLocation).offset(entry as isize);
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self, entry: i32) {
        *(&raw mut (*this).messages as *mut MessageTemplate).offset(entry as isize) = MessageTemplate::None;
        *(&raw mut (*this).locations as *mut ScannerLocation).offset(entry as isize) = ScannerLocation::invalid();
    }
}

impl<Types: Copy, T: Copy> rt::Destroy for AccumulationScope<Types, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut AccumulationScope<Types, T>) { AccumulationScope::<Types, T>::destroy(this) }
}

/// The head of an arrow function is ambiguous between expression, assignment
/// pattern and declaration. This keeps track of the additional declaration
/// error and allows the scope to be validated as a declaration rather than an
/// expression or a pattern.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrowHeadParsingScope<Types, T = PreParser> {
    pub base: ExpressionScope<Types, T>,
    pub variable_list: ScopedListVariableProxy,
    pub messages: [MessageTemplate; ErrorNumber::NumberOfErrors as usize],
    pub locations: [ScannerLocation; ErrorNumber::NumberOfErrors as usize],
    pub has_async_arrow_in_scope_chain: bool,
    pub declaration_error_location: ScannerLocation,
    pub declaration_error_message: MessageTemplate,
    pub function_literal_id: i32,
    pub has_simple_parameter_list: bool,
    pub uses_this: bool,
    pub allow_reindex_scope: AllowReindexScope,
    pub _of: std::marker::PhantomData<Types>,
}

impl<Types: Copy, T: Copy> ArrowHeadParsingScope<Types, T> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self)
    where
        ExpressionScope<Types, T>: Destroy,
    {
        AllowReindexScope::destroy(&raw mut (*this).allow_reindex_scope);
        ExpressionParsingScope::<Types, T>::destroy(this as *mut ExpressionParsingScope<Types, T>);
    }

    #[inline]
    pub unsafe fn validate_declaration<U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self)
    where
        ParserBase<T, U, V, Types, W, X>: ReportMessageAt,
    {
        if (*this).declaration_error_location.is_valid() {
            ExpressionScope::<Types, T>::report::<U, V, W, X>(
                this as *const ExpressionScope<Types, T>,
                (*this).declaration_error_location,
                (*this).declaration_error_message,
            );
        }
        ExpressionParsingScope::<Types, T>::validate_pattern::<U, V, W, X>(
            this as *mut ExpressionParsingScope<Types, T>,
        );
    }

    #[inline]
    pub unsafe fn record_declaration_error(this: *mut Self, loc: *const ScannerLocation, message: MessageTemplate) {
        if (*this).declaration_error_location.is_valid() {
            return;
        }
        (*this).declaration_error_location = *loc;
        (*this).declaration_error_message = message;
    }

    #[inline]
    pub unsafe fn record_non_simple_parameter(this: *mut Self) { (*this).has_simple_parameter_list = false; }

    #[inline]
    pub unsafe fn record_this_use(this: *mut Self) { (*this).uses_this = true; }

    #[inline]
    pub unsafe fn function_literal_id(this: *const Self) -> i32 { (*this).function_literal_id }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> FunctionKind {
        if ExpressionScope::<Types, T>::is_async_arrow_head_parsing_scope(this as *const ExpressionScope<Types, T>) {
            FunctionKind::AsyncArrowFunction
        } else {
            FunctionKind::ArrowFunction
        }
    }
}

impl ArrowHeadParsingScope<ParserTypesParser, Parser> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, parser: *mut Parser, kind: FunctionKind, function_literal_id: i32) {
        ExpressionParsingScope::<ParserTypesParser, Parser>::construct::<
            FuncNameInferrer,
            AstNodeFactory,
            ParserFormalParameters,
            *mut BreakableStatement,
        >(
            this as *mut ExpressionParsingScope<ParserTypesParser, Parser>,
            parser,
            if matches!(kind, FunctionKind::ArrowFunction) {
                ExpressionScopeScopeType::MaybeArrowParameterDeclaration
            } else {
                ExpressionScopeScopeType::MaybeAsyncArrowParameterDeclaration
            },
        );
        (*this).declaration_error_location = ScannerLocation::invalid();
        (*this).declaration_error_message = MessageTemplate::None;
        (*this).function_literal_id = function_literal_id;
        (*this).has_simple_parameter_list = true;
        (*this).uses_this = false;
        (*this).allow_reindex_scope = AllowReindexScope::new(&raw mut (*parser).base.max_drift);
        // clear last next_arrow_function_info tracked strict parameters error.
        NextArrowFunctionInfo::<Parser>::clear_strict_parameter_error(&raw mut (*parser).base.next_arrow_function_info);
    }

    #[inline]
    pub unsafe fn validate_expression(this: *mut Self) {
        // Turns out this is not an arrow head. Clear any possible tracked strict
        // parameter errors, and reinterpret tracked variables as unresolved
        // references.
        NextArrowFunctionInfo::<Parser>::clear_strict_parameter_error(
            &raw mut (*ExpressionScope::<ParserTypesParser, Parser>::parser(
                this as *const ExpressionScope<ParserTypesParser, Parser>,
            ))
            .base
            .next_arrow_function_info,
        );
        ExpressionParsingScope::<ParserTypesParser, Parser>::validate_expression(
            this as *mut ExpressionParsingScope<ParserTypesParser, Parser>,
        );
        ExpressionScope::<ParserTypesParser, Parser>::merge_variable_list::<
            FuncNameInferrer,
            AstNodeFactory,
            ParserFormalParameters,
            *mut BreakableStatement,
        >(
            ExpressionScope::<ParserTypesParser, Parser>::parent(
                this as *const ExpressionScope<ParserTypesParser, Parser>,
            ),
            ExpressionParsingScope::<ParserTypesParser, Parser>::variable_list(
                this as *mut ExpressionParsingScope<ParserTypesParser, Parser>,
            ),
        );
    }

    #[inline]
    pub unsafe fn validate_and_create_scope(this: *mut Self) -> *mut DeclarationScope {
        let result = ParserBaseParser::new_function_scope(
            ExpressionScope::<ParserTypesParser, Parser>::parser(
                this as *const ExpressionScope<ParserTypesParser, Parser>,
            ) as *const ParserBaseParser,
            Self::kind(this),
            std::ptr::null_mut::<Zone>(),
        );
        Self::validate_declaration::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, *mut BreakableStatement>(
            this,
        );
        if ExpressionScope::<ParserTypesParser, Parser>::has_error::<
            FuncNameInferrer,
            AstNodeFactory,
            ParserFormalParameters,
            *mut BreakableStatement,
        >(this as *const ExpressionScope<ParserTypesParser, Parser>)
        {
            return result;
        }
        if !(*this).has_simple_parameter_list {
            DeclarationScope::set_has_non_simple_parameters(result);
        }
        let kind = VariableKind::PARAMETER_VARIABLE;
        let mode: VariableMode = if (*this).has_simple_parameter_list { VariableMode::Var } else { VariableMode::Let };
        let range = ExpressionParsingScope::<ParserTypesParser, Parser>::variable_list(
            this as *mut ExpressionParsingScope<ParserTypesParser, Parser>,
        );
        for proxy_initializer_pair in
            rt::each(ScopedListVariableProxy::begin(range), ScopedListVariableProxy::end(range))
        {
            let proxy = (*proxy_initializer_pair).first;
            let initializer_position = (*proxy_initializer_pair).second;
            // Default values for parameters will have been parsed as assignments so
            // clear the is_assigned bit as they are not actually assignments.
            VariableProxy::clear_is_assigned(proxy);
            let mut was_added = false;
            // Simple parameters will not have a use on bind.
            let binding_mode: BindingMode =
                if (*this).has_simple_parameter_list { BindingMode::NoMarkUse } else { BindingMode::MarkUse };
            Parser::declare_and_bind_variable(
                ExpressionScope::<ParserTypesParser, Parser>::parser(
                    this as *const ExpressionScope<ParserTypesParser, Parser>,
                ),
                proxy,
                kind,
                mode,
                result as *mut Scope,
                &raw mut was_added,
                initializer_position,
                binding_mode,
            );
            if !was_added {
                ExpressionScope::<ParserTypesParser, Parser>::report::<
                    FuncNameInferrer,
                    AstNodeFactory,
                    ParserFormalParameters,
                    *mut BreakableStatement,
                >(
                    this as *const ExpressionScope<ParserTypesParser, Parser>,
                    VariableProxy::location(proxy),
                    MessageTemplate::ParamDupe,
                );
            }
        }
        if (*this).uses_this {
            DeclarationScope::uses_this(result);
        }
        result
    }
}

impl ArrowHeadParsingScope<ParserTypesPreParser> {
    #[inline]
    pub unsafe fn construct(this: *mut Self, parser: *mut PreParser, kind: FunctionKind, function_literal_id: i32) {
        <ExpressionParsingScope<ParserTypesPreParser>>::construct::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            PreParserFormalParameters,
            PreParserStatement,
        >(
            this as *mut ExpressionParsingScope<ParserTypesPreParser>,
            parser,
            if matches!(kind, FunctionKind::ArrowFunction) {
                ExpressionScopeScopeType::MaybeArrowParameterDeclaration
            } else {
                ExpressionScopeScopeType::MaybeAsyncArrowParameterDeclaration
            },
        );
        (*this).declaration_error_location = ScannerLocation::invalid();
        (*this).declaration_error_message = MessageTemplate::None;
        (*this).function_literal_id = function_literal_id;
        (*this).has_simple_parameter_list = true;
        (*this).uses_this = false;
        (*this).allow_reindex_scope = AllowReindexScope::new(&raw mut (*parser).base.max_drift);
        // clear last next_arrow_function_info tracked strict parameters error.
        NextArrowFunctionInfo::<PreParser>::clear_strict_parameter_error(
            &raw mut (*parser).base.next_arrow_function_info,
        );
    }

    #[inline]
    pub unsafe fn validate_expression(this: *mut Self) {
        // Turns out this is not an arrow head. Clear any possible tracked strict
        // parameter errors, and reinterpret tracked variables as unresolved
        // references.
        NextArrowFunctionInfo::<PreParser>::clear_strict_parameter_error(
            &raw mut (*<ExpressionScope<ParserTypesPreParser>>::parser(
                this as *const ExpressionScope<ParserTypesPreParser>,
            ))
            .base
            .next_arrow_function_info,
        );
        <ExpressionParsingScope<ParserTypesPreParser>>::validate_expression(
            this as *mut ExpressionParsingScope<ParserTypesPreParser>,
        );
        <ExpressionScope<ParserTypesPreParser>>::merge_variable_list::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            PreParserFormalParameters,
            PreParserStatement,
        >(
            <ExpressionScope<ParserTypesPreParser>>::parent(this as *const ExpressionScope<ParserTypesPreParser>),
            <ExpressionParsingScope<ParserTypesPreParser>>::variable_list(
                this as *mut ExpressionParsingScope<ParserTypesPreParser>,
            ),
        );
    }

    #[inline]
    pub unsafe fn validate_and_create_scope(this: *mut Self) -> *mut DeclarationScope {
        let result = ParserBasePreParser::new_function_scope(
            <ExpressionScope<ParserTypesPreParser>>::parser(this as *const ExpressionScope<ParserTypesPreParser>)
                as *const ParserBasePreParser,
            Self::kind(this),
            std::ptr::null_mut::<Zone>(),
        );
        Self::validate_declaration::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            PreParserFormalParameters,
            PreParserStatement,
        >(this);
        if <ExpressionScope<ParserTypesPreParser>>::has_error::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            PreParserFormalParameters,
            PreParserStatement,
        >(this as *const ExpressionScope<ParserTypesPreParser>)
        {
            return result;
        }
        if !(*this).has_simple_parameter_list {
            DeclarationScope::set_has_non_simple_parameters(result);
        }
        let kind = VariableKind::PARAMETER_VARIABLE;
        let mode: VariableMode = if (*this).has_simple_parameter_list { VariableMode::Var } else { VariableMode::Let };
        let range = <ExpressionParsingScope<ParserTypesPreParser>>::variable_list(
            this as *mut ExpressionParsingScope<ParserTypesPreParser>,
        );
        for proxy_initializer_pair in
            rt::each(ScopedListVariableProxy::begin(range), ScopedListVariableProxy::end(range))
        {
            let proxy = (*proxy_initializer_pair).first;
            let initializer_position = (*proxy_initializer_pair).second;
            // Default values for parameters will have been parsed as assignments so
            // clear the is_assigned bit as they are not actually assignments.
            VariableProxy::clear_is_assigned(proxy);
            let mut was_added = false;
            // Simple parameters will not have a use on bind.
            let binding_mode: BindingMode =
                if (*this).has_simple_parameter_list { BindingMode::NoMarkUse } else { BindingMode::MarkUse };
            PreParser::declare_and_bind_variable(
                <ExpressionScope<ParserTypesPreParser>>::parser(this as *const ExpressionScope<ParserTypesPreParser>),
                proxy,
                kind,
                mode,
                result as *mut Scope,
                &raw mut was_added,
                initializer_position,
                binding_mode,
            );
            if !was_added {
                <ExpressionScope<ParserTypesPreParser>>::report::<
                    PreParserFuncNameInferrer,
                    PreParserFactory,
                    PreParserFormalParameters,
                    PreParserStatement,
                >(
                    this as *const ExpressionScope<ParserTypesPreParser>,
                    VariableProxy::location(proxy),
                    MessageTemplate::ParamDupe,
                );
            }
        }
        if (*this).uses_this {
            DeclarationScope::uses_this(result);
        }
        result
    }
}

impl<Types: Copy, T: Copy> rt::Destroy for ArrowHeadParsingScope<Types, T>
where
    ExpressionScope<Types, T>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrowHeadParsingScope<Types, T>) { ArrowHeadParsingScope::<Types, T>::destroy(this) }
}

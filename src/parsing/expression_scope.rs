// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/expression-scope.h

use std::marker::PhantomData;
use crate::lib::utility::pair;
use crate::src::ast::ast::{AstNodeFactory, BindingMode, BreakableStatement, Expression, VariableProxy};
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
use crate::src::parsing::parser_base::ParserBase;
use crate::src::parsing::preparser::{
    ParserTypesPreParser, PreParser, PreParserExpression, PreParserFactory, PreParserFormalParameters,
    PreParserFuncNameInferrer, PreParserStatement,
};
use crate::src::parsing::scanner::ScannerLocation;
use crate::src::utils::scoped_list::ScopedListVariableProxy;
use crate::src::zone::zone_list::ZoneList;
use rt::{Place as _, Ptr, Text as _};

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
    pub parser: Ptr<T>,
    pub parent: Ptr<ExpressionScope<Types, T>>,
    pub type_: ExpressionScopeScopeType,
    pub has_possible_parameter_in_scope_chain: bool,
    pub has_possible_arrow_parameter_in_scope_chain: bool,
    pub _of: PhantomData<Types>,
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
        &self,
        name: Ptr<AstRawString>,
        pos: i32,
    ) -> Ptr<VariableProxy>
    where
        ParserBase<T, U, V, Types, W, X>: NewRawVariable,
        ParameterDeclarationParsingScope<Types, T>: Declare,
        VariableDeclarationParsingScope<Types, T>: Declare_2,
    {
        let result = <ParserBase<T, U, V, Types, W, X> as NewRawVariable>::new_raw_variable(
            &self.parser.cast::<ParserBase<T, U, V, Types, W, X>>(),
            name,
            pos,
        );
        if self.can_be_expression() {
            self.as_expression_parsing_scope().track_variable::<U, V, W, X>(result);
        } else {
            let var = self.declare(name, pos);
            if self.is_var_declaration() {
                let mut passed_through_with = false;
                let mut scope = self.parser().cast::<ParserBase<T, U, V, Types, W, X>>().scope();
                while !scope.is_declaration_scope() {
                    if scope.is_with_scope() {
                        passed_through_with = true;
                    } else if scope.is_catch_scope() {
                        let masking_var = scope.lookup_local(name);
                        // If a variable is declared in a catch scope with a masking
                        // catch-declared variable, the initializing assignment is an
                        // assignment to the catch-declared variable instead.
                        // https://tc39.es/ecma262/#sec-variablestatements-in-catch-blocks
                        if !masking_var.is_null() {
                            result.set_is_assigned();
                            if passed_through_with {
                                break;
                            }
                            result.bind_to(masking_var, BindingMode::MarkUse);
                            masking_var.set_maybe_assigned_2();
                            return result;
                        }
                    }
                    scope = scope.outer_scope();
                }
                if passed_through_with {
                    // If a variable is declared in a with scope, the initializing
                    // assignment might target a with-declared variable instead.
                    self.parser().cast::<ParserBase<T, U, V, Types, W, X>>().scope().add_unresolved(result);
                    return result;
                }
            }
            // DCHECK_NOT_NULL(var);
            // When declaring a parameter, there is no use yet. While there are other
            // cases that this is not true, we need the use marked to ensure variable
            // allocation, whereas parameters are always allocated.
            // TODO(dcarney): expand the scope of the marking.
            let binding_mode: BindingMode = if matches!(self.type_, ExpressionScopeScopeType::ParameterDeclaration) {
                BindingMode::NoMarkUse
            } else {
                BindingMode::MarkUse
            };
            result.bind_to(var, binding_mode);
        }
        result
    }

    #[inline]
    pub unsafe fn merge_variable_list<U: Copy, V: Copy, W: Copy, X: Copy>(
        &self,
        variable_list: Ptr<ScopedListVariableProxy>,
    ) {
        if !self.can_be_expression() {
            return;
        }
        // Merged variables come from a can_be_declaration expression scope, and
        // weren't added as unresolved references to the variable scope yet. Add
        // them to the variable scope on the boundary where it becomes clear they
        // aren't declarations. We explicitly delay declaring the variables up to
        // that point to avoid trying to add them to the unresolved list multiple
        // times, e.g., for (((a))).
        if !self.can_be_declaration() {
            for proxy_initializer_pair in rt::each(variable_list.begin(), variable_list.end()) {
                let proxy = proxy_initializer_pair.first;
                self.parser().cast::<ParserBase<T, U, V, Types, W, X>>().scope().add_unresolved(proxy);
            }
        }
        variable_list.merge_into(self.as_expression_parsing_scope().variable_list());
    }

    #[inline]
    pub unsafe fn declare(&self, name: Ptr<AstRawString>, pos: i32) -> Ptr<Variable>
    where
        ParameterDeclarationParsingScope<Types, T>: Declare,
        VariableDeclarationParsingScope<Types, T>: Declare_2,
    {
        if matches!(self.type_, ExpressionScopeScopeType::ParameterDeclaration) {
            return <ParameterDeclarationParsingScope<Types, T> as Declare>::declare(
                &self.as_parameter_declaration_parsing_scope(),
                name,
                pos,
            );
        }
        <VariableDeclarationParsingScope<Types, T> as Declare_2>::declare(
            &self.as_variable_declaration_parsing_scope(),
            name,
            pos,
        )
    }

    #[inline]
    pub unsafe fn mark_identifier_as_assigned(&self) {
        if !self.can_be_expression() {
            return;
        }
        self.as_expression_parsing_scope().mark_identifier_as_assigned();
    }

    #[inline]
    pub unsafe fn remove_async_keyword<U: Copy, V: Copy, W: Copy, X: Copy>(&self) {
        if !self.can_be_expression() {
            return;
        }
        self.as_expression_parsing_scope().remove_async_keyword::<U, V, W, X>();
    }

    #[inline]
    pub unsafe fn validate_as_pattern<U: Copy>(&self, expression: U, begin: i32, end: i32, variable_index: i32)
    where
        ExpressionParsingScope<Types, T>: ValidatePattern<U>,
    {
        if !self.can_be_expression() {
            return;
        }
        <ExpressionParsingScope<Types, T> as ValidatePattern<U>>::validate_pattern(
            &self.as_expression_parsing_scope(),
            expression,
            begin,
            end,
            variable_index,
        );
        self.as_expression_parsing_scope().clear_expression_error();
    }

    #[inline]
    pub unsafe fn variable_list_length(&self) -> i32 {
        if !self.can_be_expression() {
            return 0;
        }
        self.as_expression_parsing_scope().variable_list().length()
    }

    #[inline]
    pub unsafe fn discard_variables_since<U: Copy, V: Copy, W: Copy, X: Copy>(&self, variable_index: i32) {
        if !self.can_be_expression() {
            return;
        }
        self.as_expression_parsing_scope().discard_variables_since::<U, V, W, X>(variable_index);
    }

    #[inline]
    pub unsafe fn validate_as_expression(&self)
    where
        ExpressionParsingScope<Types, T>: ValidateExpression,
    {
        if !self.can_be_expression() {
            return;
        }
        <ExpressionParsingScope<Types, T> as ValidateExpression>::validate_expression(
            &self.as_expression_parsing_scope(),
        );
        self.as_expression_parsing_scope().clear_pattern_error();
    }

    /// Record async arrow parameters errors in all ambiguous async arrow scopes in
    /// the chain up to the first unambiguous scope.
    #[inline]
    pub unsafe fn record_async_arrow_parameters_error(&self, loc: Ptr<ScannerLocation>, message: MessageTemplate) {
        // Only ambiguous scopes (ExpressionParsingScope, *ArrowHeadParsingScope)
        // need to propagate errors to a possible kAsyncArrowHeadParsingScope, so
        // immediately return if the current scope is not ambiguous.
        if !self.can_be_expression() {
            return;
        }
        self.as_expression_parsing_scope().record_async_arrow_parameters_error(loc, message);
    }

    /// Record initializer errors in all scopes that can turn into parameter scopes
    /// (ArrowHeadParsingScopes) up to the first known unambiguous parameter scope.
    #[inline]
    pub unsafe fn record_parameter_initializer_error<U: Copy, V: Copy, W: Copy, X: Copy>(
        &self,
        loc: Ptr<ScannerLocation>,
        message: MessageTemplate,
    ) where
        ParserBase<T, U, V, Types, W, X>: ReportMessageAt,
    {
        let mut scope = self.p();
        while !scope.is_certainly_parameter_declaration() {
            if !scope.has_possible_parameter_in_scope_chain {
                return;
            }
            if scope.can_be_parameter_declaration() {
                scope.as_arrow_head_parsing_scope().record_declaration_error(loc, message);
            }
            scope = scope.parent();
            if scope.is_null() {
                return;
            }
        }
        self.report::<U, V, W, X>(*loc, message);
    }

    #[inline]
    pub unsafe fn record_this_use(&self) {
        let mut scope = self.p();
        loop {
            if scope.is_arrow_head_parsing_scope() {
                scope.as_arrow_head_parsing_scope().record_this_use();
            }
            scope = scope.parent();
            if scope.is_null() {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn record_pattern_error<U: Copy, V: Copy, W: Copy, X: Copy>(
        &self,
        loc: Ptr<ScannerLocation>,
        message: MessageTemplate,
    ) where
        ParserBase<T, U, V, Types, W, X>: ReportMessageAt,
    {
        // TODO(verwaest): Non-assigning expression?
        if self.is_certainly_pattern() {
            self.report::<U, V, W, X>(*loc, message);
        } else {
            self.as_expression_parsing_scope().record_pattern_error(loc, message);
        }
    }

    #[inline]
    pub unsafe fn record_declaration_error<U: Copy, V: Copy, W: Copy, X: Copy>(
        &self,
        loc: Ptr<ScannerLocation>,
        message: MessageTemplate,
    ) where
        ParserBase<T, U, V, Types, W, X>: ReportMessageAt,
    {
        if !self.can_be_declaration() {
            return;
        }
        if self.is_certainly_declaration() {
            self.report::<U, V, W, X>(*loc, message);
        } else {
            self.as_arrow_head_parsing_scope().record_declaration_error(loc, message);
        }
    }

    #[inline]
    pub unsafe fn record_expression_error(&self, loc: Ptr<ScannerLocation>, message: MessageTemplate) {
        if !self.can_be_expression() {
            return;
        }
        // TODO(verwaest): Non-assigning expression?
        // if (IsCertainlyExpression()) report(loc, message);
        self.as_expression_parsing_scope().record_expression_error(loc, message);
    }

    #[inline]
    pub unsafe fn record_non_simple_parameter(&self) {
        if !self.is_arrow_head_parsing_scope() {
            return;
        }
        self.as_arrow_head_parsing_scope().record_non_simple_parameter();
    }

    #[inline]
    pub unsafe fn is_certainly_declaration(&self) -> bool {
        is_in_range_scope_type(
            self.type_,
            ExpressionScopeScopeType::ParameterDeclaration,
            ExpressionScopeScopeType::LexicalDeclaration,
        )
    }

    #[inline]
    pub unsafe fn set_initializers(&self, variable_index: i32, peek_position: i32) -> i32 {
        if self.can_be_arrow_parameter_declaration() {
            return self.as_expression_parsing_scope().set_initializers(variable_index, peek_position);
        }
        variable_index
    }

    #[inline]
    pub unsafe fn has_possible_arrow_parameter_in_scope_chain(&self) -> bool {
        self.has_possible_arrow_parameter_in_scope_chain
    }

    #[inline]
    pub unsafe fn can_be_arrow_parameter_declaration(&self) -> bool {
        is_in_range_scope_type(
            self.type_,
            ExpressionScopeScopeType::MaybeArrowParameterDeclaration,
            ExpressionScopeScopeType::MaybeAsyncArrowParameterDeclaration,
        )
    }

    #[inline]
    pub unsafe fn parser(&self) -> Ptr<T> { self.parser }

    #[inline]
    pub unsafe fn parent(&self) -> Ptr<Self> { self.parent }

    #[inline]
    pub unsafe fn report<U: Copy, V: Copy, W: Copy, X: Copy>(&self, loc: ScannerLocation, message: MessageTemplate)
    where
        ParserBase<T, U, V, Types, W, X>: ReportMessageAt,
    {
        <ParserBase<T, U, V, Types, W, X> as ReportMessageAt>::report_message_at(
            &self.parser.cast::<ParserBase<T, U, V, Types, W, X>>(),
            loc,
            message,
        );
    }

    #[inline]
    // DCHECK(can_be_expression());
    pub unsafe fn as_expression_parsing_scope(&self) -> Ptr<ExpressionParsingScope<Types, T>> { self.p().cast() }

    #[inline]
    pub unsafe fn has_error<U: Copy, V: Copy, W: Copy, X: Copy>(&self) -> bool {
        self.parser.cast::<ParserBase<T, U, V, Types, W, X>>().has_error()
    }

    #[inline]
    pub unsafe fn can_be_expression(&self) -> bool {
        is_in_range_scope_type(
            self.type_,
            ExpressionScopeScopeType::Expression,
            ExpressionScopeScopeType::MaybeAsyncArrowParameterDeclaration,
        )
    }

    #[inline]
    pub unsafe fn can_be_declaration(&self) -> bool {
        is_in_range_scope_type(
            self.type_,
            ExpressionScopeScopeType::MaybeArrowParameterDeclaration,
            ExpressionScopeScopeType::LexicalDeclaration,
        )
    }

    #[inline]
    pub unsafe fn is_lexical_declaration(&self) -> bool {
        matches!(self.type_, ExpressionScopeScopeType::LexicalDeclaration)
    }

    #[inline]
    pub unsafe fn is_async_arrow_head_parsing_scope(&self) -> bool {
        matches!(self.type_, ExpressionScopeScopeType::MaybeAsyncArrowParameterDeclaration)
    }

    #[inline]
    pub unsafe fn is_var_declaration(&self) -> bool { matches!(self.type_, ExpressionScopeScopeType::VarDeclaration) }

    #[inline]
    // DCHECK(is_arrow_head_parsing_scope());
    pub unsafe fn as_arrow_head_parsing_scope(&self) -> Ptr<ArrowHeadParsingScope<Types, T>> { self.p().cast() }

    #[inline]
    // DCHECK(is_certainly_parameter_declaration());
    pub unsafe fn as_parameter_declaration_parsing_scope(&self) -> Ptr<ParameterDeclarationParsingScope<Types, T>> {
        self.p().cast()
    }

    #[inline]
    // DCHECK(is_variable_declaration());
    pub unsafe fn as_variable_declaration_parsing_scope(&self) -> Ptr<VariableDeclarationParsingScope<Types, T>> {
        self.p().cast()
    }

    #[inline]
    pub unsafe fn is_arrow_head_parsing_scope(&self) -> bool {
        is_in_range_scope_type(
            self.type_,
            ExpressionScopeScopeType::MaybeArrowParameterDeclaration,
            ExpressionScopeScopeType::MaybeAsyncArrowParameterDeclaration,
        )
    }

    #[inline]
    pub unsafe fn is_certainly_pattern(&self) -> bool { self.is_certainly_declaration() }

    #[inline]
    pub unsafe fn can_be_parameter_declaration(&self) -> bool {
        is_in_range_scope_type(
            self.type_,
            ExpressionScopeScopeType::MaybeArrowParameterDeclaration,
            ExpressionScopeScopeType::ParameterDeclaration,
        )
    }

    #[inline]
    pub unsafe fn is_certainly_parameter_declaration(&self) -> bool {
        matches!(self.type_, ExpressionScopeScopeType::ParameterDeclaration)
    }
}

impl ExpressionScope<ParserTypesParser, Parser> {
    #[inline]
    pub unsafe fn record_strict_mode_parameter_error(&self, loc: Ptr<ScannerLocation>, message: MessageTemplate) {
        // DCHECK_IMPLIES(!has_error(), loc.is_valid());
        if !self.can_be_parameter_declaration() {
            return;
        }
        if self.is_certainly_parameter_declaration() {
            if is_strict(self.parser.language_mode()) {
                self.report::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(
                    *loc, message,
                );
            } else {
                self.parser.parameters.set_strict_parameter_error(loc, message);
            }
        } else if is_strict(self.parser.language_mode()) {
            self.as_arrow_head_parsing_scope().record_declaration_error(loc, message);
        } else if !self.parser.next_arrow_function_info.strict_parameter_error_location.is_valid() {
            self.parser.m().next_arrow_function_info.strict_parameter_error_location = *loc;
            self.parser.m().next_arrow_function_info.strict_parameter_error_message = message;
        }
    }

    #[inline]
    pub unsafe fn construct(&self, parser: Ptr<Parser>, type_: ExpressionScopeScopeType) {
        self.m().parser = parser;
        self.m().parent = parser.expression_scope;
        self.m().type_ = type_;
        self.m().has_possible_parameter_in_scope_chain = self.can_be_parameter_declaration()
            || (!self.parent.is_null() && self.parent.has_possible_parameter_in_scope_chain);
        self.m().has_possible_arrow_parameter_in_scope_chain = self.can_be_arrow_parameter_declaration()
            || (!self.parent.is_null() && self.parent.has_possible_arrow_parameter_in_scope_chain);
        parser.m().expression_scope = self.p();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // DCHECK(parser->expression_scope == this || parser->expression_scope == parent);
        self.parser.m().expression_scope = self.parent;
    }
}

impl ExpressionScope<ParserTypesPreParser> {
    #[inline]
    pub unsafe fn record_strict_mode_parameter_error(&self, loc: Ptr<ScannerLocation>, message: MessageTemplate) {
        // DCHECK_IMPLIES(!has_error(), loc.is_valid());
        if !self.can_be_parameter_declaration() {
            return;
        }
        if self.is_certainly_parameter_declaration() {
            if is_strict(self.parser.language_mode()) {
                self.report::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(*loc, message);
            } else {
                self.parser.parameters.set_strict_parameter_error(*loc, message);
            }
        } else if is_strict(self.parser.language_mode()) {
            self.as_arrow_head_parsing_scope().record_declaration_error(loc, message);
        } else if !self.parser.next_arrow_function_info.strict_parameter_error_location.is_valid() {
            self.parser.m().next_arrow_function_info.strict_parameter_error_location = *loc;
            self.parser.m().next_arrow_function_info.strict_parameter_error_message = message;
        }
    }

    #[inline]
    pub unsafe fn construct(&self, parser: Ptr<PreParser>, type_: ExpressionScopeScopeType) {
        self.m().parser = parser;
        self.m().parent = parser.expression_scope;
        self.m().type_ = type_;
        self.m().has_possible_parameter_in_scope_chain = self.can_be_parameter_declaration()
            || (!self.parent.is_null() && self.parent.has_possible_parameter_in_scope_chain);
        self.m().has_possible_arrow_parameter_in_scope_chain = self.can_be_arrow_parameter_declaration()
            || (!self.parent.is_null() && self.parent.has_possible_arrow_parameter_in_scope_chain);
        parser.m().expression_scope = self.p();
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        // DCHECK(parser->expression_scope == this || parser->expression_scope == parent);
        self.parser.m().expression_scope = self.parent;
    }
}

pub trait NewRawVariable: Sized {
    unsafe fn new_raw_variable(&self, name: Ptr<AstRawString>, pos: i32) -> Ptr<VariableProxy>;
}

pub trait Declare_2: Sized {
    unsafe fn declare(&self, name: Ptr<AstRawString>, pos: i32) -> Ptr<Variable>;
}

pub trait Declare: Sized {
    unsafe fn declare(&self, name: Ptr<AstRawString>, pos: i32) -> Ptr<Variable>;
}

pub trait ValidatePattern<T>: Sized {
    unsafe fn validate_pattern(&self, expression: T, begin: i32, end: i32, variable_index: i32);
}

pub trait ValidateExpression: Sized {
    unsafe fn validate_expression(&self);
}

pub trait ReportMessageAt: Sized {
    unsafe fn report_message_at(&self, source_location: ScannerLocation, message: MessageTemplate);
}

rt::forward!(ExpressionScope<ParserTypesParser, Parser> as Construct<Parser>: construct(&self, parser: Ptr<Parser>, type_: ExpressionScopeScopeType) = Self::construct);
rt::forward!(ExpressionScope<ParserTypesPreParser> as Construct<PreParser>: construct(&self, parser: Ptr<PreParser>, type_: ExpressionScopeScopeType) = Self::construct);
rt::forward!(ExpressionScope<ParserTypesParser, Parser> as Destroy: destroy(&self) = Self::destroy);
rt::forward!(ExpressionScope<ParserTypesPreParser> as Destroy: destroy(&self) = Self::destroy);

pub trait Destroy: Sized {
    unsafe fn destroy(&self);
}

/// Used to unambiguously parse var, let, const declarations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableDeclarationParsingScope<Types, T = PreParser> {
    pub parser: Ptr<T>,
    pub parent: Ptr<ExpressionScope<Types, T>>,
    pub type_: ExpressionScopeScopeType,
    pub has_possible_parameter_in_scope_chain: bool,
    pub has_possible_arrow_parameter_in_scope_chain: bool,
    pub mode: VariableMode,
    pub names: Ptr<ZoneList<Ptr<AstRawString>>>,
    pub scope: Ptr<Scope>,
    pub _of: PhantomData<Types>,
}

impl<Types: Copy, T: Copy> VariableDeclarationParsingScope<Types, T> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        ExpressionScope<Types, T>: Destroy,
    {
        <ExpressionScope<Types, T> as Destroy>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct<U: Copy, V: Copy, W: Copy, X: Copy>(
        &self,
        parser: Ptr<T>,
        mode: VariableMode,
        names: Ptr<ZoneList<Ptr<AstRawString>>>,
    ) where
        ExpressionScope<Types, T>: Construct<T>,
    {
        <ExpressionScope<Types, T> as Construct<T>>::construct(
            self,
            parser,
            if is_lexical_variable_mode(mode) {
                ExpressionScopeScopeType::LexicalDeclaration
            } else {
                ExpressionScopeScopeType::VarDeclaration
            },
        );
        self.m().mode = mode;
        self.m().names = names;
        self.m().scope = parser.cast::<ParserBase<T, U, V, Types, W, X>>().scope();
    }
}

impl VariableDeclarationParsingScope<ParserTypesParser, Parser> {
    #[inline]
    pub unsafe fn declare(&self, name: Ptr<AstRawString>, pos: i32) -> Ptr<Variable> {
        let kind = VariableKind::NORMAL_VARIABLE;
        let mut was_added = false;
        let var = self.parser().declare_variable(
            name,
            kind,
            self.mode,
            Variable::default_initialization_flag(self.mode),
            self.scope,
            was_added.p(),
            pos,
            NO_SOURCE_POSITION,
        );
        if was_added && self.scope.num_var() > MAX_NUM_FUNCTION_LOCALS {
            self.parser().report_message(MessageTemplate::TooManyVariables);
        }
        if !self.names.is_null() {
            (*self.names).add_2(name, self.parser().zone());
        }
        if self.is_lexical_declaration() {
            if self.parser().is_let(name) {
                self.parser().report_message_at_parser(
                    ScannerLocation::with_beg_pos(pos, pos.wrapping_add(name.length())),
                    MessageTemplate::LetInLexicalBinding,
                );
            }
        } else if self.parser().loop_nesting_depth() > 0 {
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
            // DCHECK_NOT_NULL(var);
            var.set_maybe_assigned_2();
        }
        var
    }
}

impl VariableDeclarationParsingScope<ParserTypesPreParser> {
    #[inline]
    pub unsafe fn declare(&self, name: Ptr<AstRawString>, pos: i32) -> Ptr<Variable> {
        let kind = VariableKind::NORMAL_VARIABLE;
        let mut was_added = false;
        let var = self.parser().declare_variable(
            name,
            kind,
            self.mode,
            Variable::default_initialization_flag(self.mode),
            self.scope,
            was_added.p(),
            pos,
        );
        if was_added && self.scope.num_var() > MAX_NUM_FUNCTION_LOCALS {
            self.parser().report_message(MessageTemplate::TooManyVariables);
        }
        if !self.names.is_null() {
            (*self.names).add_2(name, self.parser().zone());
        }
        if self.is_lexical_declaration() {
            if self.parser().is_let(name) {
                self.parser().report_message_at_pre_parser(
                    ScannerLocation::with_beg_pos(pos, pos.wrapping_add(name.length())),
                    MessageTemplate::LetInLexicalBinding,
                );
            }
        } else if self.parser().loop_nesting_depth() > 0 {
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
            // DCHECK_NOT_NULL(var);
            var.set_maybe_assigned_2();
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
        VariableDeclarationParsingScope::<Types, T>::destroy(&*this)
    }
}

rt::derives!([Types: Copy, T: Copy] VariableDeclarationParsingScope<Types, T> as ExpressionScope<Types, T>);

pub trait Construct<T>: Sized {
    unsafe fn construct(&self, parser: Ptr<T>, type_: ExpressionScopeScopeType);
}

rt::forward!(VariableDeclarationParsingScope<ParserTypesParser, Parser> as Declare_2: declare(&self, name: Ptr<AstRawString>, pos: i32) -> Ptr<Variable> = Self::declare);
rt::forward!(VariableDeclarationParsingScope<ParserTypesPreParser> as Declare_2: declare(&self, name: Ptr<AstRawString>, pos: i32) -> Ptr<Variable> = Self::declare);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterDeclarationParsingScope<Types, T = PreParser> {
    pub parser: Ptr<T>,
    pub parent: Ptr<ExpressionScope<Types, T>>,
    pub type_: ExpressionScopeScopeType,
    pub has_possible_parameter_in_scope_chain: bool,
    pub has_possible_arrow_parameter_in_scope_chain: bool,
    pub duplicate_loc: ScannerLocation,
    pub _of: PhantomData<Types>,
}

impl<Types: Copy, T: Copy> ParameterDeclarationParsingScope<Types, T> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        ExpressionScope<Types, T>: Destroy,
    {
        <ExpressionScope<Types, T> as Destroy>::destroy(self);
    }

    #[inline]
    pub unsafe fn construct(&self, parser: Ptr<T>)
    where
        ExpressionScope<Types, T>: Construct<T>,
    {
        <ExpressionScope<Types, T> as Construct<T>>::construct(
            self,
            parser,
            ExpressionScopeScopeType::ParameterDeclaration,
        );
        self.m().duplicate_loc = ScannerLocation::invalid();
    }

    #[inline]
    pub unsafe fn has_duplicate(&self) -> bool { self.duplicate_loc.is_valid() }
}

impl ParameterDeclarationParsingScope<ParserTypesParser, Parser> {
    #[inline]
    pub unsafe fn declare(&self, name: Ptr<AstRawString>, pos: i32) -> Ptr<Variable> {
        let kind = VariableKind::PARAMETER_VARIABLE;
        let mode = VariableMode::Var;
        let mut was_added = false;
        let var = self.parser().declare_variable(
            name,
            kind,
            mode,
            Variable::default_initialization_flag(mode),
            self.parser().scope(),
            was_added.p(),
            pos,
            NO_SOURCE_POSITION,
        );
        if !self.has_duplicate() && !was_added {
            self.m().duplicate_loc = ScannerLocation::with_beg_pos(pos, pos.wrapping_add(name.length()));
        }
        var
    }

    #[inline]
    pub unsafe fn duplicate_location(&self) -> Ptr<ScannerLocation> { self.duplicate_loc.p() }
}

impl ParameterDeclarationParsingScope<ParserTypesPreParser> {
    #[inline]
    pub unsafe fn declare(&self, name: Ptr<AstRawString>, pos: i32) -> Ptr<Variable> {
        let kind = VariableKind::PARAMETER_VARIABLE;
        let mode = VariableMode::Var;
        let mut was_added = false;
        let var = self.parser().declare_variable(
            name,
            kind,
            mode,
            Variable::default_initialization_flag(mode),
            self.parser().scope(),
            was_added.p(),
            pos,
        );
        if !self.has_duplicate() && !was_added {
            self.m().duplicate_loc = ScannerLocation::with_beg_pos(pos, pos.wrapping_add(name.length()));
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
        ParameterDeclarationParsingScope::<Types, T>::destroy(&*this)
    }
}

rt::derives!([Types: Copy, T: Copy] ParameterDeclarationParsingScope<Types, T> as ExpressionScope<Types, T>);

rt::forward!(ParameterDeclarationParsingScope<ParserTypesParser, Parser> as Declare: declare(&self, name: Ptr<AstRawString>, pos: i32) -> Ptr<Variable> = Self::declare);
rt::forward!(ParameterDeclarationParsingScope<ParserTypesPreParser> as Declare: declare(&self, name: Ptr<AstRawString>, pos: i32) -> Ptr<Variable> = Self::declare);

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
    pub _of: PhantomData<Types>,
}

rt::derives!([Types: Copy, T: Copy] ExpressionParsingScope<Types, T>, base: ExpressionScope<Types, T>);

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ErrorNumber {
    ExpressionIndex = 0,
    PatternIndex = 1,
    NumberOfErrors = 2,
}

impl<Types: Copy, T: Copy> ExpressionParsingScope<Types, T> {
    #[inline]
    pub unsafe fn construct<U: Copy, V: Copy, W: Copy, X: Copy>(&self, parser: Ptr<T>, type_: ExpressionScopeScopeType)
    where
        ExpressionScope<Types, T>: Construct<T>,
    {
        <ExpressionScope<Types, T> as Construct<T>>::construct(self, parser, type_);
        self.m().variable_list =
            ScopedListVariableProxy::new(parser.cast::<ParserBase<T, U, V, Types, W, X>>().variable_buffer());
        rt::construct_array(self.locations.p().cast::<ScannerLocation>(), rt::len(self.locations.p()), |e_1| {
            *e_1.m() = ScannerLocation::new()
        });
        self.m().has_async_arrow_in_scope_chain =
            matches!(type_, ExpressionScopeScopeType::MaybeAsyncArrowParameterDeclaration)
                || (!self.parent().is_null()
                    && self.parent().can_be_expression()
                    && self.parent().as_expression_parsing_scope().has_async_arrow_in_scope_chain);
        // DCHECK(this->can_be_expression());
        self.clear(ErrorNumber::ExpressionIndex as i32);
        self.clear(ErrorNumber::PatternIndex as i32);
    }

    #[inline]
    pub unsafe fn record_async_arrow_parameters_error(&self, loc: Ptr<ScannerLocation>, message: MessageTemplate) {
        let mut scope = self.p().cast::<ExpressionScope<Types, T>>();
        while !scope.is_null() {
            if !scope.can_be_expression() || !scope.as_expression_parsing_scope().has_async_arrow_in_scope_chain {
                break;
            }
            if matches!(scope.type_, ExpressionScopeScopeType::MaybeAsyncArrowParameterDeclaration) {
                scope.as_arrow_head_parsing_scope().record_declaration_error(loc, message);
            }
            scope = scope.parent();
        }
    }

    #[inline]
    pub unsafe fn destroy(&self)
    where
        ExpressionScope<Types, T>: Destroy,
    {
        // DCHECK(this->has_error() || verified);
        self.variable_list.destroy();
        <ExpressionScope<Types, T> as Destroy>::destroy(self);
    }

    #[inline]
    pub unsafe fn record_expression_error(&self, loc: Ptr<ScannerLocation>, message: MessageTemplate) {
        self.record(ErrorNumber::ExpressionIndex as i32, loc, message);
    }

    #[inline]
    pub unsafe fn record_pattern_error(&self, loc: Ptr<ScannerLocation>, message: MessageTemplate) {
        self.record(ErrorNumber::PatternIndex as i32, loc, message);
    }

    #[inline]
    pub unsafe fn discard_variables_since<U: Copy, V: Copy, W: Copy, X: Copy>(&self, variable_index: i32) {
        if self.can_be_declaration() {
            let mut i = variable_index;
            while i < self.variable_list.length() {
                self.parser()
                    .cast::<ParserBase<T, U, V, Types, W, X>>()
                    .scope()
                    .add_unresolved(self.variable_list.at_mut(i).first);
                i += 1;
            }
        }
        self.variable_list.rewind(variable_index);
    }

    #[inline]
    pub unsafe fn clear_expression_error(&self) {
        // DCHECK(verified);
        self.clear(ErrorNumber::ExpressionIndex as i32);
    }

    #[inline]
    pub unsafe fn clear_pattern_error(&self) {
        // DCHECK(verified);
        self.clear(ErrorNumber::PatternIndex as i32);
    }

    #[inline]
    pub unsafe fn track_variable<U: Copy, V: Copy, W: Copy, X: Copy>(&self, variable: Ptr<VariableProxy>) {
        if !self.can_be_declaration() {
            self.parser().cast::<ParserBase<T, U, V, Types, W, X>>().scope().add_unresolved(variable);
        }
        self.variable_list.add(pair::with_u1(variable, NO_SOURCE_POSITION));
    }

    #[inline]
    pub unsafe fn remove_async_keyword<U: Copy, V: Copy, W: Copy, X: Copy>(&self) {
        // DCHECK_GT(variable_list.length(), 0);
        let proxy = self.variable_list.at_mut(self.variable_list.length().wrapping_sub(1)).first;
        // DCHECK_EQ(proxy->raw_name(), this->parser()->ast_value_factory()->async_string());
        if !self.can_be_declaration() {
            self.parser().cast::<ParserBase<T, U, V, Types, W, X>>().scope().delete_unresolved(proxy);
        }
        self.variable_list.drop_last();
    }

    #[inline]
    pub unsafe fn mark_identifier_as_assigned(&self) {
        // It's possible we're parsing a syntax error. In that case it's not
        // guaranteed that there's a variable in the list.
        if self.variable_list.length() == 0 {
            return;
        }
        self.variable_list.at_mut(self.variable_list.length().wrapping_sub(1)).first.set_is_assigned();
    }

    #[inline]
    pub unsafe fn set_initializers(&self, first_variable_index: i32, position: i32) -> i32 {
        let len = self.variable_list.length();
        if len == 0 {
            return 0;
        }
        let end = len.wrapping_sub(1);
        let mut i = end;
        while i >= first_variable_index && self.variable_list.at_mut(i).second == NO_SOURCE_POSITION {
            self.variable_list.at_mut(i).m().second = position;
            i = i.wrapping_sub(1);
        }
        len
    }

    #[inline]
    pub unsafe fn variable_list(&self) -> Ptr<ScopedListVariableProxy> { self.variable_list.p() }

    #[inline]
    pub unsafe fn validate_pattern<U: Copy, V: Copy, W: Copy, X: Copy>(&self)
    where
        ParserBase<T, U, V, Types, W, X>: ReportMessageAt,
    {
        self.validate::<U, V, W, X>(ErrorNumber::PatternIndex as i32);
    }

    #[inline]
    pub unsafe fn clear(&self, index: i32) {
        *self.messages.p().cast::<MessageTemplate>().offset(index as isize).m() = MessageTemplate::None;
        *self.locations.p().cast::<ScannerLocation>().offset(index as isize).m() = ScannerLocation::invalid();
    }

    #[inline]
    pub unsafe fn is_valid(&self, index: i32) -> bool {
        !self.locations.p().cast::<ScannerLocation>().offset(index as isize).is_valid()
    }

    #[inline]
    pub unsafe fn record(&self, index: i32, loc: Ptr<ScannerLocation>, message: MessageTemplate) {
        // DCHECK_IMPLIES(!this->has_error(), loc.is_valid());
        if !self.is_valid(index) {
            return;
        }
        *self.messages.p().cast::<MessageTemplate>().offset(index as isize).m() = message;
        *self.locations.p().cast::<ScannerLocation>().offset(index as isize).m() = *loc;
    }

    #[inline]
    pub unsafe fn validate<U: Copy, V: Copy, W: Copy, X: Copy>(&self, index: i32)
    where
        ParserBase<T, U, V, Types, W, X>: ReportMessageAt,
    {
        // DCHECK(!this->is_verified());
        if !self.is_valid(index) {
            self.report::<U, V, W, X>(index);
        }
    }

    #[inline]
    pub unsafe fn report<U: Copy, V: Copy, W: Copy, X: Copy>(&self, index: i32)
    where
        ParserBase<T, U, V, Types, W, X>: ReportMessageAt,
    {
        ExpressionScope::<Types, T>::report::<U, V, W, X>(
            self,
            *self.locations.p().cast::<ScannerLocation>().offset(index as isize),
            *self.messages.p().cast::<MessageTemplate>().offset(index as isize),
        );
    }
}

impl ExpressionParsingScope<ParserTypesParser, Parser> {
    #[inline]
    pub unsafe fn validate_and_rewrite_reference(
        &self,
        expression: Ptr<Expression>,
        beg_pos: i32,
        end_pos: i32,
    ) -> Ptr<Expression> {
        if self.parser().is_assignable_identifier(expression) {
            self.mark_identifier_as_assigned();
            return expression;
        } else if expression.is_property() {
            self.validate_expression();
            return expression;
        }
        self.validate_expression();
        let early_error = false;
        self.parser().rewrite_invalid_reference_expression(
            expression,
            beg_pos,
            end_pos,
            MessageTemplate::InvalidLhsInFor,
            early_error,
        )
    }

    #[inline]
    pub unsafe fn validate_expression(&self) {
        self.validate::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(
            ErrorNumber::ExpressionIndex as i32,
        );
    }

    #[inline]
    pub unsafe fn validate_pattern_with_expression(
        &self,
        expression: Ptr<Expression>,
        begin: i32,
        end: i32,
        variable_index: i32,
    ) {
        self.validate::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(
            ErrorNumber::PatternIndex as i32,
        );
        if expression.is_parenthesized() {
            ExpressionScope::<ParserTypesParser, Parser>::report::<
                FuncNameInferrer,
                AstNodeFactory,
                ParserFormalParameters,
                Ptr<BreakableStatement>,
            >(self, ScannerLocation::with_beg_pos(begin, end), MessageTemplate::InvalidDestructuringTarget);
        }
        let mut i = variable_index;
        while i < self.variable_list.length() {
            self.variable_list.at_mut(i).first.set_is_assigned();
            i += 1;
        }
    }
}

impl ExpressionParsingScope<ParserTypesPreParser> {
    #[inline]
    pub unsafe fn validate_and_rewrite_reference(
        &self,
        expression: PreParserExpression,
        beg_pos: i32,
        end_pos: i32,
    ) -> PreParserExpression {
        if self.parser().is_assignable_identifier(expression) {
            self.mark_identifier_as_assigned();
            return expression;
        } else if expression.arrow().is_property() {
            self.validate_expression();
            return expression;
        }
        self.validate_expression();
        let early_error = false;
        self.parser().rewrite_invalid_reference_expression(
            expression,
            beg_pos,
            end_pos,
            MessageTemplate::InvalidLhsInFor,
            early_error,
        )
    }

    #[inline]
    pub unsafe fn validate_expression(&self) {
        self.validate::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(
            ErrorNumber::ExpressionIndex as i32,
        );
    }

    #[inline]
    pub unsafe fn validate_pattern_with_expression(
        &self,
        expression: PreParserExpression,
        begin: i32,
        end: i32,
        variable_index: i32,
    ) {
        self.validate::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(
            ErrorNumber::PatternIndex as i32,
        );
        if expression.arrow().is_parenthesized() {
            <ExpressionScope<ParserTypesPreParser>>::report::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(self, ScannerLocation::with_beg_pos(begin, end), MessageTemplate::InvalidDestructuringTarget);
        }
        let mut i = variable_index;
        while i < self.variable_list.length() {
            self.variable_list.at_mut(i).first.set_is_assigned();
            i += 1;
        }
    }
}

impl<Types: Copy, T: Copy> rt::Destroy for ExpressionParsingScope<Types, T>
where
    ExpressionScope<Types, T>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpressionParsingScope<Types, T>) {
        ExpressionParsingScope::<Types, T>::destroy(&*this)
    }
}

rt::forward!(ExpressionParsingScope<ParserTypesParser, Parser> as ValidateExpression: validate_expression(&self) = Self::validate_expression);
rt::forward!(ExpressionParsingScope<ParserTypesPreParser> as ValidateExpression: validate_expression(&self) = Self::validate_expression);
rt::forward!(ExpressionParsingScope<ParserTypesParser, Parser> as ValidatePattern<Ptr<Expression>>: validate_pattern(&self, expression: Ptr<Expression>, begin: i32, end: i32, variable_index: i32) = Self::validate_pattern_with_expression);
rt::forward!(ExpressionParsingScope<ParserTypesPreParser> as ValidatePattern<PreParserExpression>: validate_pattern(&self, expression: PreParserExpression, begin: i32, end: i32, variable_index: i32) = Self::validate_pattern_with_expression);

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
    pub scope: Ptr<ExpressionParsingScope<Types, T>>,
    pub messages: [MessageTemplate; 2],
    pub locations: [ScannerLocation; 2],
    pub _of: PhantomData<Types>,
}

pub const NUMBER_OF_ERRORS: i32 = ErrorNumber::NumberOfErrors as i32;

impl<Types: Copy, T: Copy> AccumulationScope<Types, T> {
    #[inline]
    pub unsafe fn new(scope: Ptr<ExpressionScope<Types, T>>) -> Self {
        let mut this = Self {
            scope: Ptr::null(),
            messages: rt::room!([MessageTemplate; 2]),
            locations: {
                let mut v = rt::room!([ScannerLocation; 2]);
                rt::construct_array(v.p().cast::<ScannerLocation>(), rt::len(v.p()), |e_2| {
                    *e_2.m() = ScannerLocation::new()
                });
                v
            },
            _of: PhantomData,
        };
        if !scope.can_be_expression() {
            return this;
        }
        this.scope = scope.as_expression_parsing_scope();
        for i in 0..NUMBER_OF_ERRORS {
            this.copy(i);
            this.scope.clear(i);
        }
        this
    }

    /// Merge errors from the underlying ExpressionParsingScope into this scope.
    /// Only keeps the first error across all accumulate calls, and removes the
    /// error from the underlying scope.
    #[inline]
    pub unsafe fn accumulate(&self) {
        if self.scope.is_null() {
            return;
        }
        // DCHECK(!scope->is_verified());
        for i in 0..NUMBER_OF_ERRORS {
            if !self.locations.p().cast::<ScannerLocation>().offset(i as isize).is_valid() {
                self.copy(i);
            }
            self.scope.clear(i);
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
    pub unsafe fn validate_expression(&self)
    where
        ExpressionParsingScope<Types, T>: ValidateExpression,
    {
        if self.scope.is_null() {
            return;
        }
        // DCHECK(!scope->is_verified());
        <ExpressionParsingScope<Types, T> as ValidateExpression>::validate_expression(&self.scope);
        // DCHECK(scope->is_verified());
        self.scope.clear(ErrorNumber::PatternIndex as i32);
    }

    #[inline]
    pub unsafe fn validate_declaration<U: Copy, V: Copy, W: Copy, X: Copy>(&self)
    where
        ExpressionParsingScope<Types, T>: ValidateExpression,
        ParserBase<T, U, V, Types, W, X>: ReportMessageAt,
    {
        if self.scope.is_null() {
            return;
        }
        if !self.scope.is_arrow_head_parsing_scope() {
            self.validate_expression();
            return;
        }
        // DCHECK(!scope->is_verified());
        self.accumulate();
        self.copy_back(ErrorNumber::PatternIndex as i32);
        self.scope.as_arrow_head_parsing_scope().validate_declaration::<U, V, W, X>();
        self.scope.clear(ErrorNumber::PatternIndex as i32);
        self.clear(ErrorNumber::ExpressionIndex as i32);
        self.clear(ErrorNumber::PatternIndex as i32);
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if self.scope.is_null() {
            return;
        }
        self.accumulate();
        for i in 0..NUMBER_OF_ERRORS {
            self.copy_back(i);
        }
    }

    #[inline]
    pub unsafe fn copy(&self, entry: i32) {
        *self.messages.p().cast::<MessageTemplate>().offset(entry as isize).m() =
            *self.scope.messages.p().cast::<MessageTemplate>().offset(entry as isize);
        *self.locations.p().cast::<ScannerLocation>().offset(entry as isize).m() =
            *self.scope.locations.p().cast::<ScannerLocation>().offset(entry as isize);
    }

    #[inline]
    pub unsafe fn copy_back(&self, entry: i32) {
        if !self.locations.p().cast::<ScannerLocation>().offset(entry as isize).is_valid() {
            return;
        }
        *self.scope.messages.p().cast::<MessageTemplate>().offset(entry as isize).m() =
            *self.messages.p().cast::<MessageTemplate>().offset(entry as isize);
        *self.scope.locations.p().cast::<ScannerLocation>().offset(entry as isize).m() =
            *self.locations.p().cast::<ScannerLocation>().offset(entry as isize);
    }

    #[inline]
    pub unsafe fn clear(&self, entry: i32) {
        *self.messages.p().cast::<MessageTemplate>().offset(entry as isize).m() = MessageTemplate::None;
        *self.locations.p().cast::<ScannerLocation>().offset(entry as isize).m() = ScannerLocation::invalid();
    }
}

impl<Types: Copy, T: Copy> rt::Destroy for AccumulationScope<Types, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut AccumulationScope<Types, T>) { AccumulationScope::<Types, T>::destroy(&*this) }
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
    pub _of: PhantomData<Types>,
}

rt::derives!([Types: Copy, T: Copy] ArrowHeadParsingScope<Types, T>, base: ExpressionScope<Types, T>);

impl<Types: Copy, T: Copy> ArrowHeadParsingScope<Types, T> {
    #[inline]
    pub unsafe fn destroy(&self)
    where
        ExpressionScope<Types, T>: Destroy,
    {
        self.allow_reindex_scope.destroy();
        self.p().cast::<ExpressionParsingScope<Types, T>>().destroy();
    }

    #[inline]
    pub unsafe fn validate_declaration<U: Copy, V: Copy, W: Copy, X: Copy>(&self)
    where
        ParserBase<T, U, V, Types, W, X>: ReportMessageAt,
    {
        // DCHECK(!this->is_verified());
        if self.declaration_error_location.is_valid() {
            self.report::<U, V, W, X>(self.declaration_error_location, self.declaration_error_message);
        }
        self.p().cast::<ExpressionParsingScope<Types, T>>().validate_pattern::<U, V, W, X>();
    }

    #[inline]
    pub unsafe fn record_declaration_error(&self, loc: Ptr<ScannerLocation>, message: MessageTemplate) {
        // DCHECK_IMPLIES(!this->has_error(), loc.is_valid());
        if self.declaration_error_location.is_valid() {
            return;
        }
        self.m().declaration_error_location = *loc;
        self.m().declaration_error_message = message;
    }

    #[inline]
    pub unsafe fn record_non_simple_parameter(&self) { self.m().has_simple_parameter_list = false; }

    #[inline]
    pub unsafe fn record_this_use(&self) { self.m().uses_this = true; }

    #[inline]
    pub unsafe fn function_literal_id(&self) -> i32 { self.function_literal_id }

    #[inline]
    pub unsafe fn kind(&self) -> FunctionKind {
        if self.is_async_arrow_head_parsing_scope() {
            FunctionKind::AsyncArrowFunction
        } else {
            FunctionKind::ArrowFunction
        }
    }
}

impl ArrowHeadParsingScope<ParserTypesParser, Parser> {
    #[inline]
    pub unsafe fn construct(&self, parser: Ptr<Parser>, kind: FunctionKind, function_literal_id: i32) {
        self.p()
            .cast::<ExpressionParsingScope<ParserTypesParser, Parser>>()
            .construct::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(
                parser,
                if matches!(kind, FunctionKind::ArrowFunction) {
                    ExpressionScopeScopeType::MaybeArrowParameterDeclaration
                } else {
                    ExpressionScopeScopeType::MaybeAsyncArrowParameterDeclaration
                },
            );
        self.m().declaration_error_location = ScannerLocation::invalid();
        self.m().declaration_error_message = MessageTemplate::None;
        self.m().function_literal_id = function_literal_id;
        self.m().has_simple_parameter_list = true;
        self.m().uses_this = false;
        self.m().allow_reindex_scope = AllowReindexScope::new(parser.max_drift.p());
        // DCHECK(kind == FunctionKind::AsyncArrowFunction || kind == FunctionKind::ArrowFunction);
        // DCHECK(this->can_be_declaration());
        // DCHECK(!this->is_certainly_declaration());
        // clear last next_arrow_function_info tracked strict parameters error.
        parser.next_arrow_function_info.clear_strict_parameter_error();
    }

    #[inline]
    pub unsafe fn validate_expression(&self) {
        // Turns out this is not an arrow head. Clear any possible tracked strict
        // parameter errors, and reinterpret tracked variables as unresolved
        // references.
        self.parser().next_arrow_function_info.clear_strict_parameter_error();
        self.p().cast::<ExpressionParsingScope<ParserTypesParser, Parser>>().validate_expression();
        self.parent()
            .merge_variable_list::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(
                self.p().cast::<ExpressionParsingScope<ParserTypesParser, Parser>>().variable_list(),
            );
    }

    #[inline]
    pub unsafe fn validate_and_create_scope(&self) -> Ptr<DeclarationScope> {
        let result = self.parser().new_function_scope(self.kind(), Ptr::null());
        self.validate_declaration::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(
        );
        if self.has_error::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>() {
            return result;
        }
        if !self.has_simple_parameter_list {
            result.set_has_non_simple_parameters();
        }
        let kind = VariableKind::PARAMETER_VARIABLE;
        let mode: VariableMode = if self.has_simple_parameter_list { VariableMode::Var } else { VariableMode::Let };
        let range = self.p().cast::<ExpressionParsingScope<ParserTypesParser, Parser>>().variable_list();
        for proxy_initializer_pair in rt::each(range.begin(), range.end()) {
            let proxy = proxy_initializer_pair.first;
            let initializer_position = proxy_initializer_pair.second;
            // Default values for parameters will have been parsed as assignments so
            // clear the is_assigned bit as they are not actually assignments.
            proxy.clear_is_assigned();
            let mut was_added = false;
            // Simple parameters will not have a use on bind.
            let binding_mode: BindingMode =
                if self.has_simple_parameter_list { BindingMode::NoMarkUse } else { BindingMode::MarkUse };
            self.parser().declare_and_bind_variable(
                proxy,
                kind,
                mode,
                result.cast(),
                was_added.p(),
                initializer_position,
                binding_mode,
            );
            if !was_added {
                self.report::<FuncNameInferrer, AstNodeFactory, ParserFormalParameters, Ptr<BreakableStatement>>(
                    proxy.location(),
                    MessageTemplate::ParamDupe,
                );
            }
        }
        if self.uses_this {
            result.uses_this();
        }
        result
    }
}

impl ArrowHeadParsingScope<ParserTypesPreParser> {
    #[inline]
    pub unsafe fn construct(&self, parser: Ptr<PreParser>, kind: FunctionKind, function_literal_id: i32) {
        self.p()
            .cast::<ExpressionParsingScope<ParserTypesPreParser>>()
            .construct::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(
                parser,
                if matches!(kind, FunctionKind::ArrowFunction) {
                    ExpressionScopeScopeType::MaybeArrowParameterDeclaration
                } else {
                    ExpressionScopeScopeType::MaybeAsyncArrowParameterDeclaration
                },
            );
        self.m().declaration_error_location = ScannerLocation::invalid();
        self.m().declaration_error_message = MessageTemplate::None;
        self.m().function_literal_id = function_literal_id;
        self.m().has_simple_parameter_list = true;
        self.m().uses_this = false;
        self.m().allow_reindex_scope = AllowReindexScope::new(parser.max_drift.p());
        // DCHECK(kind == FunctionKind::AsyncArrowFunction || kind == FunctionKind::ArrowFunction);
        // DCHECK(this->can_be_declaration());
        // DCHECK(!this->is_certainly_declaration());
        // clear last next_arrow_function_info tracked strict parameters error.
        parser.next_arrow_function_info.clear_strict_parameter_error();
    }

    #[inline]
    pub unsafe fn validate_expression(&self) {
        // Turns out this is not an arrow head. Clear any possible tracked strict
        // parameter errors, and reinterpret tracked variables as unresolved
        // references.
        self.parser().next_arrow_function_info.clear_strict_parameter_error();
        self.p().cast::<ExpressionParsingScope<ParserTypesPreParser>>().validate_expression();
        self.parent().merge_variable_list::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(self.p().cast::<ExpressionParsingScope<ParserTypesPreParser>>().variable_list());
    }

    #[inline]
    pub unsafe fn validate_and_create_scope(&self) -> Ptr<DeclarationScope> {
        let result = self.parser().new_function_scope(self.kind(), Ptr::null());
        self.validate_declaration::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>();
        if self
            .has_error::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>()
        {
            return result;
        }
        if !self.has_simple_parameter_list {
            result.set_has_non_simple_parameters();
        }
        let kind = VariableKind::PARAMETER_VARIABLE;
        let mode: VariableMode = if self.has_simple_parameter_list { VariableMode::Var } else { VariableMode::Let };
        let range = self.p().cast::<ExpressionParsingScope<ParserTypesPreParser>>().variable_list();
        for proxy_initializer_pair in rt::each(range.begin(), range.end()) {
            let proxy = proxy_initializer_pair.first;
            let initializer_position = proxy_initializer_pair.second;
            // Default values for parameters will have been parsed as assignments so
            // clear the is_assigned bit as they are not actually assignments.
            proxy.clear_is_assigned();
            let mut was_added = false;
            // Simple parameters will not have a use on bind.
            let binding_mode: BindingMode =
                if self.has_simple_parameter_list { BindingMode::NoMarkUse } else { BindingMode::MarkUse };
            self.parser().declare_and_bind_variable(
                proxy,
                kind,
                mode,
                result.cast(),
                was_added.p(),
                initializer_position,
                binding_mode,
            );
            if !was_added {
                self.report::<PreParserFuncNameInferrer, PreParserFactory, PreParserFormalParameters, PreParserStatement>(proxy.location(), MessageTemplate::ParamDupe);
            }
        }
        if self.uses_this {
            result.uses_this();
        }
        result
    }
}

impl<Types: Copy, T: Copy> rt::Destroy for ArrowHeadParsingScope<Types, T>
where
    ExpressionScope<Types, T>: Destroy,
{
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrowHeadParsingScope<Types, T>) { ArrowHeadParsingScope::<Types, T>::destroy(&*this) }
}

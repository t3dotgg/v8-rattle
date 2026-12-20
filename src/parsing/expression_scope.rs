// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/expression-scope.h

use crate::src::ast::ast::{Expression, VariableProxy, VariableProxy_BindingMode, variable_proxy_binding_mode};
use crate::src::ast::ast_function_literal_id_reindexer::AllowReindexScope;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::bounds::{
    base_IsInRange_ScopeType_ScopeType_ScopeType_ScopeType_ScopeType_20_a2e4d,
    base_IsInRange_ScopeType_ScopeType_ScopeType_ScopeType_ScopeType_20_f1e35,
};
use crate::src::common::globals::{
    IsLexicalVariableMode, NORMAL_VARIABLE, PARAMETER_VARIABLE, VariableKind, VariableMode, is_strict,
    kNoSourcePosition, variable_mode,
};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::copies::lib::__utility::pair::pair_VariableProxy_ptr_i32;
use crate::src::objects::function_kind::{FunctionKind, function_kind};
use crate::src::parsing::parser::{Parser, ParserFormalParameters};
use crate::src::parsing::parser_base::{
    ParserBase_Parser, ParserBase_Parser_NextArrowFunctionInfo, ParserBase_PreParser,
    ParserBase_PreParser_NextArrowFunctionInfo,
};
use crate::src::parsing::preparser::{PreParser, PreParserExpression, PreParserFormalParameters};
use crate::src::parsing::scanner::Scanner_Location;
use crate::src::utils::scoped_list::ScopedList_pair_VariableProxy_ptr_i32;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_list::ZoneList_const_AstRawString_ptr;

// ExpressionScope is used in a stack fashion, and is used to specialize
// expression parsing for the task at hand. It allows the parser to reuse the
// same code to parse destructuring declarations, assignment patterns,
// expressions, and (async) arrow function heads.
//
// One of the specific subclasses needs to be instantiated to tell the parser
// the meaning of the expression it will parse next. The parser then calls
// Record* on the expression_scope() to indicate errors. The expression_scope
// will either discard those errors, immediately report those errors, or
// classify the errors for later validation.
// TODO(verwaest): Record is a slightly odd name since it will directly throw
// for unambiguous scopes.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionScope_ParserTypes_Parser {
    pub parser_: *mut Parser,
    pub parent_: *mut ExpressionScope_ParserTypes_Parser,
    pub type_: ExpressionScope_ParserTypes_Parser_ScopeType,
    pub has_possible_parameter_in_scope_chain_: bool,
    pub has_possible_arrow_parameter_in_scope_chain_: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionScope_ParserTypes_PreParser {
    pub parser_: *mut PreParser,
    pub parent_: *mut ExpressionScope_ParserTypes_PreParser,
    pub type_: ExpressionScope_ParserTypes_PreParser_ScopeType,
    pub has_possible_parameter_in_scope_chain_: bool,
    pub has_possible_arrow_parameter_in_scope_chain_: bool,
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn NewVariable(this: *mut Self, name: *const AstRawString, pos: i32) -> *mut VariableProxy {
        let result = ParserBase_Parser::NewRawVariable((*this).parser_ as *mut ParserBase_Parser, name, pos);
        if Self::CanBeExpression(this) {
            ExpressionParsingScope_ParserTypes_Parser::TrackVariable(Self::AsExpressionParsingScope(this), result);
        } else {
            let var = Self::Declare(this, name, pos);
            if Self::IsVarDeclaration(this) {
                let mut passed_through_with: bool = false;
                let mut scope = ParserBase_Parser::scope(Self::parser(this) as *const ParserBase_Parser);
                while !Scope::is_declaration_scope(scope) {
                    if Scope::is_with_scope(scope) {
                        passed_through_with = true;
                    } else if Scope::is_catch_scope(scope) {
                        let masking_var = Scope::LookupLocal(scope, name);
                        // If a variable is declared in a catch scope with a masking
                        // catch-declared variable, the initializing assignment is an
                        // assignment to the catch-declared variable instead.
                        // https://tc39.es/ecma262/#sec-variablestatements-in-catch-blocks
                        if !masking_var.is_null() {
                            VariableProxy::set_is_assigned(result);
                            if passed_through_with {
                                break;
                            }
                            VariableProxy::BindTo(result, masking_var, variable_proxy_binding_mode::kMarkUse);
                            Variable::SetMaybeAssigned(masking_var);
                            return result;
                        }
                    }
                    scope = Scope::outer_scope(scope);
                }
                if passed_through_with {
                    // If a variable is declared in a with scope, the initializing
                    // assignment might target a with-declared variable instead.
                    Scope::AddUnresolved(
                        ParserBase_Parser::scope(Self::parser(this) as *const ParserBase_Parser),
                        result,
                    );
                    return result;
                }
            }
            // When declaring a parameter, there is no use yet. While there are other
            // cases that this is not true, we need the use marked to ensure variable
            // allocation, whereas parameters are always allocated.
            // TODO(dcarney): expand the scope of the marking.
            let binding_mode: VariableProxy_BindingMode = if (*this).type_ == Self::kParameterDeclaration {
                variable_proxy_binding_mode::kNoMarkUse
            } else {
                variable_proxy_binding_mode::kMarkUse
            };
            VariableProxy::BindTo(result, var, binding_mode);
        }
        result
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn NewVariable(this: *mut Self, name: *const AstRawString, pos: i32) -> *mut VariableProxy {
        let result = ParserBase_PreParser::NewRawVariable((*this).parser_ as *mut ParserBase_PreParser, name, pos);
        if Self::CanBeExpression(this) {
            ExpressionParsingScope_ParserTypes_PreParser::TrackVariable(Self::AsExpressionParsingScope(this), result);
        } else {
            let var = Self::Declare(this, name, pos);
            if Self::IsVarDeclaration(this) {
                let mut passed_through_with: bool = false;
                let mut scope = ParserBase_PreParser::scope(Self::parser(this) as *const ParserBase_PreParser);
                while !Scope::is_declaration_scope(scope) {
                    if Scope::is_with_scope(scope) {
                        passed_through_with = true;
                    } else if Scope::is_catch_scope(scope) {
                        let masking_var = Scope::LookupLocal(scope, name);
                        // If a variable is declared in a catch scope with a masking
                        // catch-declared variable, the initializing assignment is an
                        // assignment to the catch-declared variable instead.
                        // https://tc39.es/ecma262/#sec-variablestatements-in-catch-blocks
                        if !masking_var.is_null() {
                            VariableProxy::set_is_assigned(result);
                            if passed_through_with {
                                break;
                            }
                            VariableProxy::BindTo(result, masking_var, variable_proxy_binding_mode::kMarkUse);
                            Variable::SetMaybeAssigned(masking_var);
                            return result;
                        }
                    }
                    scope = Scope::outer_scope(scope);
                }
                if passed_through_with {
                    // If a variable is declared in a with scope, the initializing
                    // assignment might target a with-declared variable instead.
                    Scope::AddUnresolved(
                        ParserBase_PreParser::scope(Self::parser(this) as *const ParserBase_PreParser),
                        result,
                    );
                    return result;
                }
            }
            // When declaring a parameter, there is no use yet. While there are other
            // cases that this is not true, we need the use marked to ensure variable
            // allocation, whereas parameters are always allocated.
            // TODO(dcarney): expand the scope of the marking.
            let binding_mode: VariableProxy_BindingMode = if (*this).type_ == Self::kParameterDeclaration {
                variable_proxy_binding_mode::kNoMarkUse
            } else {
                variable_proxy_binding_mode::kMarkUse
            };
            VariableProxy::BindTo(result, var, binding_mode);
        }
        result
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn MergeVariableList(this: *mut Self, variable_list: *mut ScopedList_pair_VariableProxy_ptr_i32) {
        if !Self::CanBeExpression(this) {
            return;
        }
        // Merged variables come from a CanBeDeclaration expression scope, and
        // weren't added as unresolved references to the variable scope yet. Add
        // them to the variable scope on the boundary where it becomes clear they
        // aren't declarations. We explicitly delay declaring the variables up to
        // that point to avoid trying to add them to the unresolved list multiple
        // times, e.g., for (((a))).
        if !Self::CanBeDeclaration(this) {
            let range_1: *mut ScopedList_pair_VariableProxy_ptr_i32 = variable_list;
            for proxy_initializer_pair in rt::each(
                ScopedList_pair_VariableProxy_ptr_i32::begin(range_1),
                ScopedList_pair_VariableProxy_ptr_i32::end(range_1),
            ) {
                let proxy = (*proxy_initializer_pair).first;
                Scope::AddUnresolved(ParserBase_Parser::scope(Self::parser(this) as *const ParserBase_Parser), proxy);
            }
        }
        ScopedList_pair_VariableProxy_ptr_i32::MergeInto(
            variable_list,
            ExpressionParsingScope_ParserTypes_Parser::variable_list(Self::AsExpressionParsingScope(this)),
        );
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn MergeVariableList(this: *mut Self, variable_list: *mut ScopedList_pair_VariableProxy_ptr_i32) {
        if !Self::CanBeExpression(this) {
            return;
        }
        // Merged variables come from a CanBeDeclaration expression scope, and
        // weren't added as unresolved references to the variable scope yet. Add
        // them to the variable scope on the boundary where it becomes clear they
        // aren't declarations. We explicitly delay declaring the variables up to
        // that point to avoid trying to add them to the unresolved list multiple
        // times, e.g., for (((a))).
        if !Self::CanBeDeclaration(this) {
            let range_1: *mut ScopedList_pair_VariableProxy_ptr_i32 = variable_list;
            for proxy_initializer_pair in rt::each(
                ScopedList_pair_VariableProxy_ptr_i32::begin(range_1),
                ScopedList_pair_VariableProxy_ptr_i32::end(range_1),
            ) {
                let proxy = (*proxy_initializer_pair).first;
                Scope::AddUnresolved(
                    ParserBase_PreParser::scope(Self::parser(this) as *const ParserBase_PreParser),
                    proxy,
                );
            }
        }
        ScopedList_pair_VariableProxy_ptr_i32::MergeInto(
            variable_list,
            ExpressionParsingScope_ParserTypes_PreParser::variable_list(Self::AsExpressionParsingScope(this)),
        );
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn Declare(this: *mut Self, name: *const AstRawString, pos: i32) -> *mut Variable {
        if (*this).type_ == Self::kParameterDeclaration {
            return ParameterDeclarationParsingScope_ParserTypes_Parser::Declare(
                Self::AsParameterDeclarationParsingScope(this),
                name,
                pos,
            );
        }
        VariableDeclarationParsingScope_ParserTypes_Parser::Declare(
            Self::AsVariableDeclarationParsingScope(this),
            name,
            pos,
        )
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn Declare(this: *mut Self, name: *const AstRawString, pos: i32) -> *mut Variable {
        if (*this).type_ == Self::kParameterDeclaration {
            return ParameterDeclarationParsingScope_ParserTypes_PreParser::Declare(
                Self::AsParameterDeclarationParsingScope(this),
                name,
                pos,
            );
        }
        VariableDeclarationParsingScope_ParserTypes_PreParser::Declare(
            Self::AsVariableDeclarationParsingScope(this),
            name,
            pos,
        )
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn MarkIdentifierAsAssigned(this: *mut Self) {
        if !Self::CanBeExpression(this) {
            return;
        }
        ExpressionParsingScope_ParserTypes_Parser::MarkIdentifierAsAssigned(Self::AsExpressionParsingScope(this));
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn MarkIdentifierAsAssigned(this: *mut Self) {
        if !Self::CanBeExpression(this) {
            return;
        }
        ExpressionParsingScope_ParserTypes_PreParser::MarkIdentifierAsAssigned(Self::AsExpressionParsingScope(this));
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn RemoveAsyncKeyword(this: *mut Self) {
        if !Self::CanBeExpression(this) {
            return;
        }
        ExpressionParsingScope_ParserTypes_Parser::RemoveAsyncKeyword(Self::AsExpressionParsingScope(this));
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn RemoveAsyncKeyword(this: *mut Self) {
        if !Self::CanBeExpression(this) {
            return;
        }
        ExpressionParsingScope_ParserTypes_PreParser::RemoveAsyncKeyword(Self::AsExpressionParsingScope(this));
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn ValidateAsPattern(
        this: *mut Self,
        expression: *mut Expression,
        begin: i32,
        end: i32,
        variable_index: i32,
    ) {
        if !Self::CanBeExpression(this) {
            return;
        }
        ExpressionParsingScope_ParserTypes_Parser::ValidatePattern_Expression_ptr(
            Self::AsExpressionParsingScope(this),
            expression,
            begin,
            end,
            variable_index,
        );
        ExpressionParsingScope_ParserTypes_Parser::ClearExpressionError(Self::AsExpressionParsingScope(this));
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn ValidateAsPattern(
        this: *mut Self,
        expression: PreParserExpression,
        begin: i32,
        end: i32,
        variable_index: i32,
    ) {
        if !Self::CanBeExpression(this) {
            return;
        }
        ExpressionParsingScope_ParserTypes_PreParser::ValidatePattern_PreParserExpression(
            Self::AsExpressionParsingScope(this),
            expression,
            begin,
            end,
            variable_index,
        );
        ExpressionParsingScope_ParserTypes_PreParser::ClearExpressionError(Self::AsExpressionParsingScope(this));
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn variable_list_length(this: *mut Self) -> i32 {
        if !Self::CanBeExpression(this) {
            return 0;
        }
        ScopedList_pair_VariableProxy_ptr_i32::length(ExpressionParsingScope_ParserTypes_Parser::variable_list(
            Self::AsExpressionParsingScope(this),
        ))
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn variable_list_length(this: *mut Self) -> i32 {
        if !Self::CanBeExpression(this) {
            return 0;
        }
        ScopedList_pair_VariableProxy_ptr_i32::length(ExpressionParsingScope_ParserTypes_PreParser::variable_list(
            Self::AsExpressionParsingScope(this),
        ))
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn DiscardVariablesSince(this: *mut Self, variable_index: i32) {
        if !Self::CanBeExpression(this) {
            return;
        }
        ExpressionParsingScope_ParserTypes_Parser::DiscardVariablesSince(
            Self::AsExpressionParsingScope(this),
            variable_index,
        );
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn DiscardVariablesSince(this: *mut Self, variable_index: i32) {
        if !Self::CanBeExpression(this) {
            return;
        }
        ExpressionParsingScope_ParserTypes_PreParser::DiscardVariablesSince(
            Self::AsExpressionParsingScope(this),
            variable_index,
        );
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn ValidateAsExpression(this: *mut Self) {
        if !Self::CanBeExpression(this) {
            return;
        }
        ExpressionParsingScope_ParserTypes_Parser::ValidateExpression(Self::AsExpressionParsingScope(this));
        ExpressionParsingScope_ParserTypes_Parser::ClearPatternError(Self::AsExpressionParsingScope(this));
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn ValidateAsExpression(this: *mut Self) {
        if !Self::CanBeExpression(this) {
            return;
        }
        ExpressionParsingScope_ParserTypes_PreParser::ValidateExpression(Self::AsExpressionParsingScope(this));
        ExpressionParsingScope_ParserTypes_PreParser::ClearPatternError(Self::AsExpressionParsingScope(this));
    }
}

impl ExpressionScope_ParserTypes_Parser {
    // Record async arrow parameters errors in all ambiguous async arrow scopes in
    // the chain up to the first unambiguous scope.
    #[inline]
    pub unsafe fn RecordAsyncArrowParametersError(
        this: *mut Self,
        loc: *const Scanner_Location,
        message: MessageTemplate,
    ) {
        // Only ambiguous scopes (ExpressionParsingScope, *ArrowHeadParsingScope)
        // need to propagate errors to a possible kAsyncArrowHeadParsingScope, so
        // immediately return if the current scope is not ambiguous.
        if !Self::CanBeExpression(this) {
            return;
        }
        ExpressionParsingScope_ParserTypes_Parser::RecordAsyncArrowParametersError(
            Self::AsExpressionParsingScope(this),
            loc,
            message,
        );
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn RecordAsyncArrowParametersError(
        this: *mut Self,
        loc: *const Scanner_Location,
        message: MessageTemplate,
    ) {
        // Only ambiguous scopes (ExpressionParsingScope, *ArrowHeadParsingScope)
        // need to propagate errors to a possible kAsyncArrowHeadParsingScope, so
        // immediately return if the current scope is not ambiguous.
        if !Self::CanBeExpression(this) {
            return;
        }
        ExpressionParsingScope_ParserTypes_PreParser::RecordAsyncArrowParametersError(
            Self::AsExpressionParsingScope(this),
            loc,
            message,
        );
    }
}

impl ExpressionScope_ParserTypes_Parser {
    // Record initializer errors in all scopes that can turn into parameter scopes
    // (ArrowHeadParsingScopes) up to the first known unambiguous parameter scope.
    #[inline]
    pub unsafe fn RecordParameterInitializerError(
        this: *mut Self,
        loc: *const Scanner_Location,
        message: MessageTemplate,
    ) {
        let mut scope = this;
        while !Self::IsCertainlyParameterDeclaration(scope) {
            if !(*scope).has_possible_parameter_in_scope_chain_ {
                return;
            }
            if Self::CanBeParameterDeclaration(scope) {
                ArrowHeadParsingScope_ParserTypes_Parser::RecordDeclarationError(
                    Self::AsArrowHeadParsingScope(scope),
                    loc,
                    message,
                );
            }
            scope = Self::parent(scope);
            if scope.is_null() {
                return;
            }
        }
        Self::Report(this, *loc, message);
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn RecordParameterInitializerError(
        this: *mut Self,
        loc: *const Scanner_Location,
        message: MessageTemplate,
    ) {
        let mut scope = this;
        while !Self::IsCertainlyParameterDeclaration(scope) {
            if !(*scope).has_possible_parameter_in_scope_chain_ {
                return;
            }
            if Self::CanBeParameterDeclaration(scope) {
                ArrowHeadParsingScope_ParserTypes_PreParser::RecordDeclarationError(
                    Self::AsArrowHeadParsingScope(scope),
                    loc,
                    message,
                );
            }
            scope = Self::parent(scope);
            if scope.is_null() {
                return;
            }
        }
        Self::Report(this, *loc, message);
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn RecordThisUse(this: *mut Self) {
        let mut scope = this;
        loop {
            if Self::IsArrowHeadParsingScope(scope) {
                ArrowHeadParsingScope_ParserTypes_Parser::RecordThisUse(Self::AsArrowHeadParsingScope(scope));
            }
            scope = Self::parent(scope);
            if scope.is_null() {
                break;
            }
        }
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn RecordThisUse(this: *mut Self) {
        let mut scope = this;
        loop {
            if Self::IsArrowHeadParsingScope(scope) {
                ArrowHeadParsingScope_ParserTypes_PreParser::RecordThisUse(Self::AsArrowHeadParsingScope(scope));
            }
            scope = Self::parent(scope);
            if scope.is_null() {
                break;
            }
        }
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn RecordPatternError(this: *mut Self, loc: *const Scanner_Location, message: MessageTemplate) {
        // TODO(verwaest): Non-assigning expression?
        if Self::IsCertainlyPattern(this) {
            Self::Report(this, *loc, message);
        } else {
            ExpressionParsingScope_ParserTypes_Parser::RecordPatternError(
                Self::AsExpressionParsingScope(this),
                loc,
                message,
            );
        }
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn RecordPatternError(this: *mut Self, loc: *const Scanner_Location, message: MessageTemplate) {
        // TODO(verwaest): Non-assigning expression?
        if Self::IsCertainlyPattern(this) {
            Self::Report(this, *loc, message);
        } else {
            ExpressionParsingScope_ParserTypes_PreParser::RecordPatternError(
                Self::AsExpressionParsingScope(this),
                loc,
                message,
            );
        }
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn RecordStrictModeParameterError(
        this: *mut Self,
        loc: *const Scanner_Location,
        message: MessageTemplate,
    ) {
        if !Self::CanBeParameterDeclaration(this) {
            return;
        }
        if Self::IsCertainlyParameterDeclaration(this) {
            if is_strict(ParserBase_Parser::language_mode((*this).parser_ as *mut ParserBase_Parser)) {
                Self::Report(this, *loc, message);
            } else {
                ParserFormalParameters::set_strict_parameter_error((*(*this).parser_).base.parameters_, loc, message);
            }
        } else if is_strict(ParserBase_Parser::language_mode((*this).parser_ as *mut ParserBase_Parser)) {
            ArrowHeadParsingScope_ParserTypes_Parser::RecordDeclarationError(
                Self::AsArrowHeadParsingScope(this),
                loc,
                message,
            );
        } else if !(*(*this).parser_).base.next_arrow_function_info_.strict_parameter_error_location.IsValid() {
            (*(*this).parser_).base.next_arrow_function_info_.strict_parameter_error_location = *loc;
            (*(*this).parser_).base.next_arrow_function_info_.strict_parameter_error_message = message;
        }
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn RecordStrictModeParameterError(
        this: *mut Self,
        loc: *const Scanner_Location,
        message: MessageTemplate,
    ) {
        if !Self::CanBeParameterDeclaration(this) {
            return;
        }
        if Self::IsCertainlyParameterDeclaration(this) {
            if is_strict(ParserBase_PreParser::language_mode((*this).parser_ as *mut ParserBase_PreParser)) {
                Self::Report(this, *loc, message);
            } else {
                PreParserFormalParameters::set_strict_parameter_error(
                    (*(*this).parser_).base.parameters_,
                    *loc,
                    message,
                );
            }
        } else if is_strict(ParserBase_PreParser::language_mode((*this).parser_ as *mut ParserBase_PreParser)) {
            ArrowHeadParsingScope_ParserTypes_PreParser::RecordDeclarationError(
                Self::AsArrowHeadParsingScope(this),
                loc,
                message,
            );
        } else if !(*(*this).parser_).base.next_arrow_function_info_.strict_parameter_error_location.IsValid() {
            (*(*this).parser_).base.next_arrow_function_info_.strict_parameter_error_location = *loc;
            (*(*this).parser_).base.next_arrow_function_info_.strict_parameter_error_message = message;
        }
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn RecordDeclarationError(this: *mut Self, loc: *const Scanner_Location, message: MessageTemplate) {
        if !Self::CanBeDeclaration(this) {
            return;
        }
        if Self::IsCertainlyDeclaration(this) {
            Self::Report(this, *loc, message);
        } else {
            ArrowHeadParsingScope_ParserTypes_Parser::RecordDeclarationError(
                Self::AsArrowHeadParsingScope(this),
                loc,
                message,
            );
        }
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn RecordDeclarationError(this: *mut Self, loc: *const Scanner_Location, message: MessageTemplate) {
        if !Self::CanBeDeclaration(this) {
            return;
        }
        if Self::IsCertainlyDeclaration(this) {
            Self::Report(this, *loc, message);
        } else {
            ArrowHeadParsingScope_ParserTypes_PreParser::RecordDeclarationError(
                Self::AsArrowHeadParsingScope(this),
                loc,
                message,
            );
        }
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn RecordExpressionError(this: *mut Self, loc: *const Scanner_Location, message: MessageTemplate) {
        if !Self::CanBeExpression(this) {
            return;
        }
        // TODO(verwaest): Non-assigning expression?
        // if (IsCertainlyExpression()) Report(loc, message);
        ExpressionParsingScope_ParserTypes_Parser::RecordExpressionError(
            Self::AsExpressionParsingScope(this),
            loc,
            message,
        );
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn RecordExpressionError(this: *mut Self, loc: *const Scanner_Location, message: MessageTemplate) {
        if !Self::CanBeExpression(this) {
            return;
        }
        // TODO(verwaest): Non-assigning expression?
        // if (IsCertainlyExpression()) Report(loc, message);
        ExpressionParsingScope_ParserTypes_PreParser::RecordExpressionError(
            Self::AsExpressionParsingScope(this),
            loc,
            message,
        );
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn RecordNonSimpleParameter(this: *mut Self) {
        if !Self::IsArrowHeadParsingScope(this) {
            return;
        }
        ArrowHeadParsingScope_ParserTypes_Parser::RecordNonSimpleParameter(Self::AsArrowHeadParsingScope(this));
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn RecordNonSimpleParameter(this: *mut Self) {
        if !Self::IsArrowHeadParsingScope(this) {
            return;
        }
        ArrowHeadParsingScope_ParserTypes_PreParser::RecordNonSimpleParameter(Self::AsArrowHeadParsingScope(this));
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn IsCertainlyDeclaration(this: *const Self) -> bool {
        base_IsInRange_ScopeType_ScopeType_ScopeType_ScopeType_ScopeType_20_f1e35(
            (*this).type_,
            Self::kParameterDeclaration,
            Self::kLexicalDeclaration,
        )
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn IsCertainlyDeclaration(this: *const Self) -> bool {
        base_IsInRange_ScopeType_ScopeType_ScopeType_ScopeType_ScopeType_20_a2e4d(
            (*this).type_,
            Self::kParameterDeclaration,
            Self::kLexicalDeclaration,
        )
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn SetInitializers(this: *mut Self, variable_index: i32, peek_position: i32) -> i32 {
        if Self::CanBeArrowParameterDeclaration(this) {
            return ExpressionParsingScope_ParserTypes_Parser::SetInitializers(
                Self::AsExpressionParsingScope(this),
                variable_index,
                peek_position,
            );
        }
        variable_index
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn SetInitializers(this: *mut Self, variable_index: i32, peek_position: i32) -> i32 {
        if Self::CanBeArrowParameterDeclaration(this) {
            return ExpressionParsingScope_ParserTypes_PreParser::SetInitializers(
                Self::AsExpressionParsingScope(this),
                variable_index,
                peek_position,
            );
        }
        variable_index
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn has_possible_arrow_parameter_in_scope_chain(this: *const Self) -> bool {
        (*this).has_possible_arrow_parameter_in_scope_chain_
    }

    #[inline]
    pub unsafe fn CanBeArrowParameterDeclaration(this: *const Self) -> bool {
        base_IsInRange_ScopeType_ScopeType_ScopeType_ScopeType_ScopeType_20_f1e35(
            (*this).type_,
            Self::kMaybeArrowParameterDeclaration,
            Self::kMaybeAsyncArrowParameterDeclaration,
        )
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn CanBeArrowParameterDeclaration(this: *const Self) -> bool {
        base_IsInRange_ScopeType_ScopeType_ScopeType_ScopeType_ScopeType_20_a2e4d(
            (*this).type_,
            Self::kMaybeArrowParameterDeclaration,
            Self::kMaybeAsyncArrowParameterDeclaration,
        )
    }
}

pub type ExpressionScope_ParserTypes_Parser_ScopeType = u8;
impl ExpressionScope_ParserTypes_Parser {
    pub const kExpression: ExpressionScope_ParserTypes_Parser_ScopeType = 0;
    pub const kMaybeArrowParameterDeclaration: ExpressionScope_ParserTypes_Parser_ScopeType = 1;
    pub const kMaybeAsyncArrowParameterDeclaration: ExpressionScope_ParserTypes_Parser_ScopeType = 2;
    pub const kParameterDeclaration: ExpressionScope_ParserTypes_Parser_ScopeType = 3;
    pub const kVarDeclaration: ExpressionScope_ParserTypes_Parser_ScopeType = 4;
    pub const kLexicalDeclaration: ExpressionScope_ParserTypes_Parser_ScopeType = 5;
}

pub type ExpressionScope_ParserTypes_PreParser_ScopeType = u8;
impl ExpressionScope_ParserTypes_PreParser {
    pub const kExpression: ExpressionScope_ParserTypes_PreParser_ScopeType = 0;
    pub const kMaybeArrowParameterDeclaration: ExpressionScope_ParserTypes_PreParser_ScopeType = 1;
    pub const kMaybeAsyncArrowParameterDeclaration: ExpressionScope_ParserTypes_PreParser_ScopeType = 2;
    pub const kParameterDeclaration: ExpressionScope_ParserTypes_PreParser_ScopeType = 3;
    pub const kVarDeclaration: ExpressionScope_ParserTypes_PreParser_ScopeType = 4;
    pub const kLexicalDeclaration: ExpressionScope_ParserTypes_PreParser_ScopeType = 5;
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn parser(this: *const Self) -> *mut Parser { (*this).parser_ }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn parser(this: *const Self) -> *mut PreParser { (*this).parser_ }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn parent(this: *const Self) -> *mut Self { (*this).parent_ }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn parent(this: *const Self) -> *mut Self { (*this).parent_ }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn Report(this: *const Self, loc: Scanner_Location, message: MessageTemplate) {
        ParserBase_Parser::ReportMessageAt((*this).parser_ as *mut ParserBase_Parser, loc, message);
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn Report(this: *const Self, loc: Scanner_Location, message: MessageTemplate) {
        ParserBase_PreParser::ReportMessageAt((*this).parser_ as *mut ParserBase_PreParser, loc, message);
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, parser: *mut Parser, type_: ExpressionScope_ParserTypes_Parser_ScopeType) {
        (*this).parser_ = parser;
        (*this).parent_ = (*parser).base.expression_scope_;
        (*this).type_ = type_;
        (*this).has_possible_parameter_in_scope_chain_ = Self::CanBeParameterDeclaration(this)
            || (!(*this).parent_.is_null() && (*(*this).parent_).has_possible_parameter_in_scope_chain_);
        (*this).has_possible_arrow_parameter_in_scope_chain_ = Self::CanBeArrowParameterDeclaration(this)
            || (!(*this).parent_.is_null() && (*(*this).parent_).has_possible_arrow_parameter_in_scope_chain_);
        (*parser).base.expression_scope_ = this;
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        parser: *mut PreParser,
        type_: ExpressionScope_ParserTypes_PreParser_ScopeType,
    ) {
        (*this).parser_ = parser;
        (*this).parent_ = (*parser).base.expression_scope_;
        (*this).type_ = type_;
        (*this).has_possible_parameter_in_scope_chain_ = Self::CanBeParameterDeclaration(this)
            || (!(*this).parent_.is_null() && (*(*this).parent_).has_possible_parameter_in_scope_chain_);
        (*this).has_possible_arrow_parameter_in_scope_chain_ = Self::CanBeArrowParameterDeclaration(this)
            || (!(*this).parent_.is_null() && (*(*this).parent_).has_possible_arrow_parameter_in_scope_chain_);
        (*parser).base.expression_scope_ = this;
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { (*(*this).parser_).base.expression_scope_ = (*this).parent_; }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { (*(*this).parser_).base.expression_scope_ = (*this).parent_; }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn AsExpressionParsingScope(this: *mut Self) -> *mut ExpressionParsingScope_ParserTypes_Parser {
        this as *mut ExpressionParsingScope_ParserTypes_Parser
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn AsExpressionParsingScope(this: *mut Self) -> *mut ExpressionParsingScope_ParserTypes_PreParser {
        this as *mut ExpressionParsingScope_ParserTypes_PreParser
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn has_error(this: *const Self) -> bool {
        ParserBase_Parser::has_error((*this).parser_ as *const ParserBase_Parser)
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn has_error(this: *const Self) -> bool {
        ParserBase_PreParser::has_error((*this).parser_ as *const ParserBase_PreParser)
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn CanBeExpression(this: *const Self) -> bool {
        base_IsInRange_ScopeType_ScopeType_ScopeType_ScopeType_ScopeType_20_f1e35(
            (*this).type_,
            Self::kExpression,
            Self::kMaybeAsyncArrowParameterDeclaration,
        )
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn CanBeExpression(this: *const Self) -> bool {
        base_IsInRange_ScopeType_ScopeType_ScopeType_ScopeType_ScopeType_20_a2e4d(
            (*this).type_,
            Self::kExpression,
            Self::kMaybeAsyncArrowParameterDeclaration,
        )
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn CanBeDeclaration(this: *const Self) -> bool {
        base_IsInRange_ScopeType_ScopeType_ScopeType_ScopeType_ScopeType_20_f1e35(
            (*this).type_,
            Self::kMaybeArrowParameterDeclaration,
            Self::kLexicalDeclaration,
        )
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn CanBeDeclaration(this: *const Self) -> bool {
        base_IsInRange_ScopeType_ScopeType_ScopeType_ScopeType_ScopeType_20_a2e4d(
            (*this).type_,
            Self::kMaybeArrowParameterDeclaration,
            Self::kLexicalDeclaration,
        )
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn IsLexicalDeclaration(this: *const Self) -> bool { (*this).type_ == Self::kLexicalDeclaration }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn IsLexicalDeclaration(this: *const Self) -> bool { (*this).type_ == Self::kLexicalDeclaration }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn IsAsyncArrowHeadParsingScope(this: *const Self) -> bool {
        (*this).type_ == Self::kMaybeAsyncArrowParameterDeclaration
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn IsAsyncArrowHeadParsingScope(this: *const Self) -> bool {
        (*this).type_ == Self::kMaybeAsyncArrowParameterDeclaration
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn IsVarDeclaration(this: *const Self) -> bool { (*this).type_ == Self::kVarDeclaration }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn IsVarDeclaration(this: *const Self) -> bool { (*this).type_ == Self::kVarDeclaration }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn AsArrowHeadParsingScope(this: *mut Self) -> *mut ArrowHeadParsingScope_ParserTypes_Parser {
        this as *mut ArrowHeadParsingScope_ParserTypes_Parser
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn AsArrowHeadParsingScope(this: *mut Self) -> *mut ArrowHeadParsingScope_ParserTypes_PreParser {
        this as *mut ArrowHeadParsingScope_ParserTypes_PreParser
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn AsParameterDeclarationParsingScope(
        this: *mut Self,
    ) -> *mut ParameterDeclarationParsingScope_ParserTypes_Parser {
        this as *mut ParameterDeclarationParsingScope_ParserTypes_Parser
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn AsParameterDeclarationParsingScope(
        this: *mut Self,
    ) -> *mut ParameterDeclarationParsingScope_ParserTypes_PreParser {
        this as *mut ParameterDeclarationParsingScope_ParserTypes_PreParser
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn AsVariableDeclarationParsingScope(
        this: *mut Self,
    ) -> *mut VariableDeclarationParsingScope_ParserTypes_Parser {
        this as *mut VariableDeclarationParsingScope_ParserTypes_Parser
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn AsVariableDeclarationParsingScope(
        this: *mut Self,
    ) -> *mut VariableDeclarationParsingScope_ParserTypes_PreParser {
        this as *mut VariableDeclarationParsingScope_ParserTypes_PreParser
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn IsArrowHeadParsingScope(this: *const Self) -> bool {
        base_IsInRange_ScopeType_ScopeType_ScopeType_ScopeType_ScopeType_20_f1e35(
            (*this).type_,
            Self::kMaybeArrowParameterDeclaration,
            Self::kMaybeAsyncArrowParameterDeclaration,
        )
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn IsArrowHeadParsingScope(this: *const Self) -> bool {
        base_IsInRange_ScopeType_ScopeType_ScopeType_ScopeType_ScopeType_20_a2e4d(
            (*this).type_,
            Self::kMaybeArrowParameterDeclaration,
            Self::kMaybeAsyncArrowParameterDeclaration,
        )
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn IsCertainlyPattern(this: *const Self) -> bool { Self::IsCertainlyDeclaration(this) }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn IsCertainlyPattern(this: *const Self) -> bool { Self::IsCertainlyDeclaration(this) }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn CanBeParameterDeclaration(this: *const Self) -> bool {
        base_IsInRange_ScopeType_ScopeType_ScopeType_ScopeType_ScopeType_20_f1e35(
            (*this).type_,
            Self::kMaybeArrowParameterDeclaration,
            Self::kParameterDeclaration,
        )
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn CanBeParameterDeclaration(this: *const Self) -> bool {
        base_IsInRange_ScopeType_ScopeType_ScopeType_ScopeType_ScopeType_20_a2e4d(
            (*this).type_,
            Self::kMaybeArrowParameterDeclaration,
            Self::kParameterDeclaration,
        )
    }
}

impl ExpressionScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn IsCertainlyParameterDeclaration(this: *const Self) -> bool {
        (*this).type_ == Self::kParameterDeclaration
    }
}

impl ExpressionScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn IsCertainlyParameterDeclaration(this: *const Self) -> bool {
        (*this).type_ == Self::kParameterDeclaration
    }
}

// Used to unambiguously parse var, let, const declarations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableDeclarationParsingScope_ParserTypes_Parser {
    pub parser_: *mut Parser,
    pub parent_: *mut ExpressionScope_ParserTypes_Parser,
    pub type_: ExpressionScope_ParserTypes_Parser_ScopeType,
    pub has_possible_parameter_in_scope_chain_: bool,
    pub has_possible_arrow_parameter_in_scope_chain_: bool,
    pub mode_: VariableMode,
    pub names_: *mut ZoneList_const_AstRawString_ptr,
    pub scope_: *mut Scope,
}

impl rt::Destroy for VariableDeclarationParsingScope_ParserTypes_Parser {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariableDeclarationParsingScope_ParserTypes_Parser) {
        VariableDeclarationParsingScope_ParserTypes_Parser::dtor(this)
    }
}

impl VariableDeclarationParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ExpressionScope_ParserTypes_Parser::dtor(this as *mut ExpressionScope_ParserTypes_Parser);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableDeclarationParsingScope_ParserTypes_PreParser {
    pub parser_: *mut PreParser,
    pub parent_: *mut ExpressionScope_ParserTypes_PreParser,
    pub type_: ExpressionScope_ParserTypes_PreParser_ScopeType,
    pub has_possible_parameter_in_scope_chain_: bool,
    pub has_possible_arrow_parameter_in_scope_chain_: bool,
    pub mode_: VariableMode,
    pub names_: *mut ZoneList_const_AstRawString_ptr,
    pub scope_: *mut Scope,
}

impl rt::Destroy for VariableDeclarationParsingScope_ParserTypes_PreParser {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariableDeclarationParsingScope_ParserTypes_PreParser) {
        VariableDeclarationParsingScope_ParserTypes_PreParser::dtor(this)
    }
}

impl VariableDeclarationParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ExpressionScope_ParserTypes_PreParser::dtor(this as *mut ExpressionScope_ParserTypes_PreParser);
    }
}

impl VariableDeclarationParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        parser: *mut Parser,
        mode: VariableMode,
        names: *mut ZoneList_const_AstRawString_ptr,
    ) {
        ExpressionScope_ParserTypes_Parser::ctor(
            this as *mut ExpressionScope_ParserTypes_Parser,
            parser,
            if IsLexicalVariableMode(mode) {
                ExpressionScope_ParserTypes_Parser::kLexicalDeclaration
            } else {
                ExpressionScope_ParserTypes_Parser::kVarDeclaration
            },
        );
        (*this).mode_ = mode;
        (*this).names_ = names;
        (*this).scope_ = ParserBase_Parser::scope(parser as *const ParserBase_Parser);
    }
}

impl VariableDeclarationParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        parser: *mut PreParser,
        mode: VariableMode,
        names: *mut ZoneList_const_AstRawString_ptr,
    ) {
        ExpressionScope_ParserTypes_PreParser::ctor(
            this as *mut ExpressionScope_ParserTypes_PreParser,
            parser,
            if IsLexicalVariableMode(mode) {
                ExpressionScope_ParserTypes_PreParser::kLexicalDeclaration
            } else {
                ExpressionScope_ParserTypes_PreParser::kVarDeclaration
            },
        );
        (*this).mode_ = mode;
        (*this).names_ = names;
        (*this).scope_ = ParserBase_PreParser::scope(parser as *const ParserBase_PreParser);
    }
}

impl VariableDeclarationParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn Declare(this: *mut Self, name: *const AstRawString, pos: i32) -> *mut Variable {
        let kind: VariableKind = NORMAL_VARIABLE;
        let mut was_added = false;
        let var = Parser::DeclareVariable(
            ExpressionScope_ParserTypes_Parser::parser(this as *const ExpressionScope_ParserTypes_Parser),
            name,
            kind,
            (*this).mode_,
            Variable::DefaultInitializationFlag((*this).mode_),
            (*this).scope_,
            &raw mut was_added,
            pos,
            kNoSourcePosition,
        );
        if was_added && Scope::num_var((*this).scope_) > Self::kMaxNumFunctionLocals {
            ParserBase_Parser::ReportMessage(
                ExpressionScope_ParserTypes_Parser::parser(this as *const ExpressionScope_ParserTypes_Parser)
                    as *mut ParserBase_Parser,
                message_template::kTooManyVariables,
            );
        }
        if !(*this).names_.is_null() {
            ZoneList_const_AstRawString_ptr::Add(
                (*this).names_,
                name,
                ParserBase_Parser::zone(ExpressionScope_ParserTypes_Parser::parser(
                    this as *const ExpressionScope_ParserTypes_Parser,
                ) as *const ParserBase_Parser),
            );
        }
        if ExpressionScope_ParserTypes_Parser::IsLexicalDeclaration(this as *const ExpressionScope_ParserTypes_Parser) {
            if ParserBase_Parser::IsLet(
                ExpressionScope_ParserTypes_Parser::parser(this as *const ExpressionScope_ParserTypes_Parser)
                    as *const ParserBase_Parser,
                name,
            ) {
                ParserBase_Parser::ReportMessageAt(
                    ExpressionScope_ParserTypes_Parser::parser(this as *const ExpressionScope_ParserTypes_Parser)
                        as *mut ParserBase_Parser,
                    Scanner_Location::new_i32(pos, pos.wrapping_add(AstRawString::length(name))),
                    message_template::kLetInLexicalBinding,
                );
            }
        } else if ParserBase_Parser::loop_nesting_depth(ExpressionScope_ParserTypes_Parser::parser(
            this as *const ExpressionScope_ParserTypes_Parser,
        ) as *const ParserBase_Parser)
            > 0
        {
            Variable::SetMaybeAssigned(var);
        }
        var
    }
}

impl VariableDeclarationParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn Declare(this: *mut Self, name: *const AstRawString, pos: i32) -> *mut Variable {
        let kind: VariableKind = NORMAL_VARIABLE;
        let mut was_added = false;
        let var = PreParser::DeclareVariable(
            ExpressionScope_ParserTypes_PreParser::parser(this as *const ExpressionScope_ParserTypes_PreParser),
            name,
            kind,
            (*this).mode_,
            Variable::DefaultInitializationFlag((*this).mode_),
            (*this).scope_,
            &raw mut was_added,
            pos,
        );
        if was_added && Scope::num_var((*this).scope_) > Self::kMaxNumFunctionLocals {
            ParserBase_PreParser::ReportMessage(
                ExpressionScope_ParserTypes_PreParser::parser(this as *const ExpressionScope_ParserTypes_PreParser)
                    as *mut ParserBase_PreParser,
                message_template::kTooManyVariables,
            );
        }
        if !(*this).names_.is_null() {
            ZoneList_const_AstRawString_ptr::Add(
                (*this).names_,
                name,
                ParserBase_PreParser::zone(ExpressionScope_ParserTypes_PreParser::parser(
                    this as *const ExpressionScope_ParserTypes_PreParser,
                ) as *const ParserBase_PreParser),
            );
        }
        if ExpressionScope_ParserTypes_PreParser::IsLexicalDeclaration(
            this as *const ExpressionScope_ParserTypes_PreParser,
        ) {
            if ParserBase_PreParser::IsLet(
                ExpressionScope_ParserTypes_PreParser::parser(this as *const ExpressionScope_ParserTypes_PreParser)
                    as *const ParserBase_PreParser,
                name,
            ) {
                ParserBase_PreParser::ReportMessageAt(
                    ExpressionScope_ParserTypes_PreParser::parser(this as *const ExpressionScope_ParserTypes_PreParser)
                        as *mut ParserBase_PreParser,
                    Scanner_Location::new_i32(pos, pos.wrapping_add(AstRawString::length(name))),
                    message_template::kLetInLexicalBinding,
                );
            }
        } else if ParserBase_PreParser::loop_nesting_depth(ExpressionScope_ParserTypes_PreParser::parser(
            this as *const ExpressionScope_ParserTypes_PreParser,
        ) as *const ParserBase_PreParser)
            > 0
        {
            Variable::SetMaybeAssigned(var);
        }
        var
    }
}

impl VariableDeclarationParsingScope_ParserTypes_Parser {
    // Limit the allowed number of local variables in a function. The hard limit
    // in Ignition is 2^31-1 due to the size of register operands. We limit it to
    // a more reasonable lower up-limit.
    pub const kMaxNumFunctionLocals: i32 = (1 << 23) - 1;
}

impl VariableDeclarationParsingScope_ParserTypes_PreParser {
    pub const kMaxNumFunctionLocals: i32 = (1 << 23) - 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterDeclarationParsingScope_ParserTypes_Parser {
    pub parser_: *mut Parser,
    pub parent_: *mut ExpressionScope_ParserTypes_Parser,
    pub type_: ExpressionScope_ParserTypes_Parser_ScopeType,
    pub has_possible_parameter_in_scope_chain_: bool,
    pub has_possible_arrow_parameter_in_scope_chain_: bool,
    pub duplicate_loc_: Scanner_Location,
}

impl rt::Destroy for ParameterDeclarationParsingScope_ParserTypes_Parser {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParameterDeclarationParsingScope_ParserTypes_Parser) {
        ParameterDeclarationParsingScope_ParserTypes_Parser::dtor(this)
    }
}

impl ParameterDeclarationParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ExpressionScope_ParserTypes_Parser::dtor(this as *mut ExpressionScope_ParserTypes_Parser);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterDeclarationParsingScope_ParserTypes_PreParser {
    pub parser_: *mut PreParser,
    pub parent_: *mut ExpressionScope_ParserTypes_PreParser,
    pub type_: ExpressionScope_ParserTypes_PreParser_ScopeType,
    pub has_possible_parameter_in_scope_chain_: bool,
    pub has_possible_arrow_parameter_in_scope_chain_: bool,
    pub duplicate_loc_: Scanner_Location,
}

impl rt::Destroy for ParameterDeclarationParsingScope_ParserTypes_PreParser {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParameterDeclarationParsingScope_ParserTypes_PreParser) {
        ParameterDeclarationParsingScope_ParserTypes_PreParser::dtor(this)
    }
}

impl ParameterDeclarationParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ExpressionScope_ParserTypes_PreParser::dtor(this as *mut ExpressionScope_ParserTypes_PreParser);
    }
}

impl ParameterDeclarationParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, parser: *mut Parser) {
        ExpressionScope_ParserTypes_Parser::ctor(
            this as *mut ExpressionScope_ParserTypes_Parser,
            parser,
            ExpressionScope_ParserTypes_Parser::kParameterDeclaration,
        );
        (*this).duplicate_loc_ = Scanner_Location::invalid();
    }
}

impl ParameterDeclarationParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, parser: *mut PreParser) {
        ExpressionScope_ParserTypes_PreParser::ctor(
            this as *mut ExpressionScope_ParserTypes_PreParser,
            parser,
            ExpressionScope_ParserTypes_PreParser::kParameterDeclaration,
        );
        (*this).duplicate_loc_ = Scanner_Location::invalid();
    }
}

impl ParameterDeclarationParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn Declare(this: *mut Self, name: *const AstRawString, pos: i32) -> *mut Variable {
        let kind: VariableKind = PARAMETER_VARIABLE;
        let mode: VariableMode = variable_mode::kVar;
        let mut was_added = false;
        let var = Parser::DeclareVariable(
            ExpressionScope_ParserTypes_Parser::parser(this as *const ExpressionScope_ParserTypes_Parser),
            name,
            kind,
            mode,
            Variable::DefaultInitializationFlag(mode),
            ParserBase_Parser::scope(ExpressionScope_ParserTypes_Parser::parser(
                this as *const ExpressionScope_ParserTypes_Parser,
            ) as *const ParserBase_Parser),
            &raw mut was_added,
            pos,
            kNoSourcePosition,
        );
        if !Self::has_duplicate(this) && !was_added {
            (*this).duplicate_loc_ = Scanner_Location::new_i32(pos, pos.wrapping_add(AstRawString::length(name)));
        }
        var
    }
}

impl ParameterDeclarationParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn Declare(this: *mut Self, name: *const AstRawString, pos: i32) -> *mut Variable {
        let kind: VariableKind = PARAMETER_VARIABLE;
        let mode: VariableMode = variable_mode::kVar;
        let mut was_added = false;
        let var = PreParser::DeclareVariable(
            ExpressionScope_ParserTypes_PreParser::parser(this as *const ExpressionScope_ParserTypes_PreParser),
            name,
            kind,
            mode,
            Variable::DefaultInitializationFlag(mode),
            ParserBase_PreParser::scope(ExpressionScope_ParserTypes_PreParser::parser(
                this as *const ExpressionScope_ParserTypes_PreParser,
            ) as *const ParserBase_PreParser),
            &raw mut was_added,
            pos,
        );
        if !Self::has_duplicate(this) && !was_added {
            (*this).duplicate_loc_ = Scanner_Location::new_i32(pos, pos.wrapping_add(AstRawString::length(name)));
        }
        var
    }
}

impl ParameterDeclarationParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn has_duplicate(this: *const Self) -> bool { (*this).duplicate_loc_.IsValid() }
}

impl ParameterDeclarationParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn has_duplicate(this: *const Self) -> bool { (*this).duplicate_loc_.IsValid() }
}

impl ParameterDeclarationParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn duplicate_location(this: *const Self) -> *const Scanner_Location { &raw const (*this).duplicate_loc_ }
}

// Parsing expressions is always ambiguous between at least left-hand-side and
// right-hand-side of assignments. This class is used to keep track of errors
// relevant for either side until it is clear what was being parsed.
// The class also keeps track of all variable proxies that are created while the
// scope was active. If the scope is an expression, the variable proxies will be
// added to the unresolved list. Otherwise they are declarations and aren't
// added. The list is also used to mark the variables as assigned in case we are
// parsing an assignment expression.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionParsingScope_ParserTypes_Parser {
    pub base: ExpressionScope_ParserTypes_Parser,
    pub variable_list_: ScopedList_pair_VariableProxy_ptr_i32,
    pub messages_: [MessageTemplate; 2],
    pub locations_: [Scanner_Location; 2],
    pub has_async_arrow_in_scope_chain_: bool,
}

impl rt::Destroy for ExpressionParsingScope_ParserTypes_Parser {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpressionParsingScope_ParserTypes_Parser) {
        ExpressionParsingScope_ParserTypes_Parser::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionParsingScope_ParserTypes_PreParser {
    pub base: ExpressionScope_ParserTypes_PreParser,
    pub variable_list_: ScopedList_pair_VariableProxy_ptr_i32,
    pub messages_: [MessageTemplate; 2],
    pub locations_: [Scanner_Location; 2],
    pub has_async_arrow_in_scope_chain_: bool,
}

impl rt::Destroy for ExpressionParsingScope_ParserTypes_PreParser {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpressionParsingScope_ParserTypes_PreParser) {
        ExpressionParsingScope_ParserTypes_PreParser::dtor(this)
    }
}

impl ExpressionParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, parser: *mut Parser, type_: ExpressionScope_ParserTypes_Parser_ScopeType) {
        ExpressionScope_ParserTypes_Parser::ctor(this as *mut ExpressionScope_ParserTypes_Parser, parser, type_);
        (*this).variable_list_ = ScopedList_pair_VariableProxy_ptr_i32::new(ParserBase_Parser::variable_buffer(
            parser as *mut ParserBase_Parser,
        ));
        rt::construct_array(&raw mut (*this).locations_ as *mut Scanner_Location, 2usize, |e_1| {
            *e_1 = Scanner_Location::new()
        });
        (*this).has_async_arrow_in_scope_chain_ = type_
            == ExpressionScope_ParserTypes_Parser::kMaybeAsyncArrowParameterDeclaration
            || (!ExpressionScope_ParserTypes_Parser::parent(this as *const ExpressionScope_ParserTypes_Parser)
                .is_null()
                && ExpressionScope_ParserTypes_Parser::CanBeExpression(ExpressionScope_ParserTypes_Parser::parent(
                    this as *const ExpressionScope_ParserTypes_Parser,
                ))
                && (*ExpressionScope_ParserTypes_Parser::AsExpressionParsingScope(
                    ExpressionScope_ParserTypes_Parser::parent(this as *const ExpressionScope_ParserTypes_Parser),
                ))
                .has_async_arrow_in_scope_chain_);
        Self::clear(this, Self::kExpressionIndex as i32);
        Self::clear(this, Self::kPatternIndex as i32);
    }
}

impl ExpressionParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        parser: *mut PreParser,
        type_: ExpressionScope_ParserTypes_PreParser_ScopeType,
    ) {
        ExpressionScope_ParserTypes_PreParser::ctor(this as *mut ExpressionScope_ParserTypes_PreParser, parser, type_);
        (*this).variable_list_ = ScopedList_pair_VariableProxy_ptr_i32::new(ParserBase_PreParser::variable_buffer(
            parser as *mut ParserBase_PreParser,
        ));
        rt::construct_array(&raw mut (*this).locations_ as *mut Scanner_Location, 2usize, |e_1| {
            *e_1 = Scanner_Location::new()
        });
        (*this).has_async_arrow_in_scope_chain_ = type_
            == ExpressionScope_ParserTypes_PreParser::kMaybeAsyncArrowParameterDeclaration
            || (!ExpressionScope_ParserTypes_PreParser::parent(this as *const ExpressionScope_ParserTypes_PreParser)
                .is_null()
                && ExpressionScope_ParserTypes_PreParser::CanBeExpression(
                    ExpressionScope_ParserTypes_PreParser::parent(this as *const ExpressionScope_ParserTypes_PreParser),
                )
                && (*ExpressionScope_ParserTypes_PreParser::AsExpressionParsingScope(
                    ExpressionScope_ParserTypes_PreParser::parent(this as *const ExpressionScope_ParserTypes_PreParser),
                ))
                .has_async_arrow_in_scope_chain_);
        Self::clear(this, Self::kExpressionIndex as i32);
        Self::clear(this, Self::kPatternIndex as i32);
    }
}

impl ExpressionParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn RecordAsyncArrowParametersError(
        this: *mut Self,
        loc: *const Scanner_Location,
        message: MessageTemplate,
    ) {
        let mut scope = this as *mut ExpressionScope_ParserTypes_Parser;
        while !scope.is_null() {
            if !ExpressionScope_ParserTypes_Parser::CanBeExpression(scope)
                || !(*ExpressionScope_ParserTypes_Parser::AsExpressionParsingScope(scope))
                    .has_async_arrow_in_scope_chain_
            {
                break;
            }
            if (*scope).type_ == ExpressionScope_ParserTypes_Parser::kMaybeAsyncArrowParameterDeclaration {
                ArrowHeadParsingScope_ParserTypes_Parser::RecordDeclarationError(
                    ExpressionScope_ParserTypes_Parser::AsArrowHeadParsingScope(scope),
                    loc,
                    message,
                );
            }
            scope = ExpressionScope_ParserTypes_Parser::parent(scope);
        }
    }
}

impl ExpressionParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn RecordAsyncArrowParametersError(
        this: *mut Self,
        loc: *const Scanner_Location,
        message: MessageTemplate,
    ) {
        let mut scope = this as *mut ExpressionScope_ParserTypes_PreParser;
        while !scope.is_null() {
            if !ExpressionScope_ParserTypes_PreParser::CanBeExpression(scope)
                || !(*ExpressionScope_ParserTypes_PreParser::AsExpressionParsingScope(scope))
                    .has_async_arrow_in_scope_chain_
            {
                break;
            }
            if (*scope).type_ == ExpressionScope_ParserTypes_PreParser::kMaybeAsyncArrowParameterDeclaration {
                ArrowHeadParsingScope_ParserTypes_PreParser::RecordDeclarationError(
                    ExpressionScope_ParserTypes_PreParser::AsArrowHeadParsingScope(scope),
                    loc,
                    message,
                );
            }
            scope = ExpressionScope_ParserTypes_PreParser::parent(scope);
        }
    }
}

impl ExpressionParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ScopedList_pair_VariableProxy_ptr_i32::dtor(&raw mut (*this).variable_list_);
        ExpressionScope_ParserTypes_Parser::dtor(this as *mut ExpressionScope_ParserTypes_Parser);
    }
}

impl ExpressionParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        ScopedList_pair_VariableProxy_ptr_i32::dtor(&raw mut (*this).variable_list_);
        ExpressionScope_ParserTypes_PreParser::dtor(this as *mut ExpressionScope_ParserTypes_PreParser);
    }
}

impl ExpressionParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn ValidateAndRewriteReference(
        this: *mut Self,
        expression: *mut Expression,
        beg_pos: i32,
        end_pos: i32,
    ) -> *mut Expression {
        if ParserBase_Parser::IsAssignableIdentifier(
            ExpressionScope_ParserTypes_Parser::parser(this as *const ExpressionScope_ParserTypes_Parser)
                as *mut ParserBase_Parser,
            expression,
        ) {
            Self::MarkIdentifierAsAssigned(this);
            return expression;
        } else if (*expression).base.IsProperty() {
            Self::ValidateExpression(this);
            return expression;
        }
        Self::ValidateExpression(this);
        let early_error: bool = false;
        ParserBase_Parser::RewriteInvalidReferenceExpression(
            ExpressionScope_ParserTypes_Parser::parser(this as *const ExpressionScope_ParserTypes_Parser)
                as *mut ParserBase_Parser,
            expression,
            beg_pos,
            end_pos,
            message_template::kInvalidLhsInFor,
            early_error,
        )
    }
}

impl ExpressionParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn ValidateAndRewriteReference(
        this: *mut Self,
        mut expression: PreParserExpression,
        beg_pos: i32,
        end_pos: i32,
    ) -> PreParserExpression {
        if ParserBase_PreParser::IsAssignableIdentifier(
            ExpressionScope_ParserTypes_PreParser::parser(this as *const ExpressionScope_ParserTypes_PreParser)
                as *mut ParserBase_PreParser,
            expression,
        ) {
            Self::MarkIdentifierAsAssigned(this);
            return expression;
        } else if (*PreParserExpression::op_arrow(&raw mut expression)).IsProperty() {
            Self::ValidateExpression(this);
            return expression;
        }
        Self::ValidateExpression(this);
        let early_error: bool = false;
        ParserBase_PreParser::RewriteInvalidReferenceExpression(
            ExpressionScope_ParserTypes_PreParser::parser(this as *const ExpressionScope_ParserTypes_PreParser)
                as *mut ParserBase_PreParser,
            expression,
            beg_pos,
            end_pos,
            message_template::kInvalidLhsInFor,
            early_error,
        )
    }
}

impl ExpressionParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn RecordExpressionError(this: *mut Self, loc: *const Scanner_Location, message: MessageTemplate) {
        Self::Record(this, Self::kExpressionIndex as i32, loc, message);
    }
}

impl ExpressionParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn RecordExpressionError(this: *mut Self, loc: *const Scanner_Location, message: MessageTemplate) {
        Self::Record(this, Self::kExpressionIndex as i32, loc, message);
    }
}

impl ExpressionParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn RecordPatternError(this: *mut Self, loc: *const Scanner_Location, message: MessageTemplate) {
        Self::Record(this, Self::kPatternIndex as i32, loc, message);
    }
}

impl ExpressionParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn RecordPatternError(this: *mut Self, loc: *const Scanner_Location, message: MessageTemplate) {
        Self::Record(this, Self::kPatternIndex as i32, loc, message);
    }
}

impl ExpressionParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn ValidateExpression(this: *mut Self) { Self::Validate(this, Self::kExpressionIndex as i32); }
}

impl ExpressionParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn ValidateExpression(this: *mut Self) { Self::Validate(this, Self::kExpressionIndex as i32); }
}

impl ExpressionParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn ValidatePattern_Expression_ptr(
        this: *mut Self,
        expression: *mut Expression,
        begin: i32,
        end: i32,
        variable_index: i32,
    ) {
        Self::Validate(this, Self::kPatternIndex as i32);
        if (*expression).is_parenthesized() {
            ExpressionScope_ParserTypes_Parser::Report(
                this as *const ExpressionScope_ParserTypes_Parser,
                Scanner_Location::new_i32(begin, end),
                message_template::kInvalidDestructuringTarget,
            );
        }
        let mut i = variable_index;
        while i < ScopedList_pair_VariableProxy_ptr_i32::length(&raw const (*this).variable_list_) {
            VariableProxy::set_is_assigned(
                (*ScopedList_pair_VariableProxy_ptr_i32::at(&raw mut (*this).variable_list_, i)).first,
            );
            i = i.wrapping_add(1);
        }
    }
}

impl ExpressionParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn ValidatePattern_PreParserExpression(
        this: *mut Self,
        mut expression: PreParserExpression,
        begin: i32,
        end: i32,
        variable_index: i32,
    ) {
        Self::Validate(this, Self::kPatternIndex as i32);
        if (*PreParserExpression::op_arrow(&raw mut expression)).is_parenthesized() {
            ExpressionScope_ParserTypes_PreParser::Report(
                this as *const ExpressionScope_ParserTypes_PreParser,
                Scanner_Location::new_i32(begin, end),
                message_template::kInvalidDestructuringTarget,
            );
        }
        let mut i = variable_index;
        while i < ScopedList_pair_VariableProxy_ptr_i32::length(&raw const (*this).variable_list_) {
            VariableProxy::set_is_assigned(
                (*ScopedList_pair_VariableProxy_ptr_i32::at(&raw mut (*this).variable_list_, i)).first,
            );
            i = i.wrapping_add(1);
        }
    }
}

impl ExpressionParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn DiscardVariablesSince(this: *mut Self, variable_index: i32) {
        if ExpressionScope_ParserTypes_Parser::CanBeDeclaration(this as *const ExpressionScope_ParserTypes_Parser) {
            let mut i = variable_index;
            while i < ScopedList_pair_VariableProxy_ptr_i32::length(&raw const (*this).variable_list_) {
                Scope::AddUnresolved(
                    ParserBase_Parser::scope(ExpressionScope_ParserTypes_Parser::parser(
                        this as *const ExpressionScope_ParserTypes_Parser,
                    ) as *const ParserBase_Parser),
                    (*ScopedList_pair_VariableProxy_ptr_i32::at(&raw mut (*this).variable_list_, i)).first,
                );
                i = i.wrapping_add(1);
            }
        }
        ScopedList_pair_VariableProxy_ptr_i32::Rewind(&raw mut (*this).variable_list_, variable_index);
    }
}

impl ExpressionParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn DiscardVariablesSince(this: *mut Self, variable_index: i32) {
        if ExpressionScope_ParserTypes_PreParser::CanBeDeclaration(this as *const ExpressionScope_ParserTypes_PreParser)
        {
            let mut i = variable_index;
            while i < ScopedList_pair_VariableProxy_ptr_i32::length(&raw const (*this).variable_list_) {
                Scope::AddUnresolved(
                    ParserBase_PreParser::scope(ExpressionScope_ParserTypes_PreParser::parser(
                        this as *const ExpressionScope_ParserTypes_PreParser,
                    ) as *const ParserBase_PreParser),
                    (*ScopedList_pair_VariableProxy_ptr_i32::at(&raw mut (*this).variable_list_, i)).first,
                );
                i = i.wrapping_add(1);
            }
        }
        ScopedList_pair_VariableProxy_ptr_i32::Rewind(&raw mut (*this).variable_list_, variable_index);
    }
}

impl ExpressionParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn ClearExpressionError(this: *mut Self) { Self::clear(this, Self::kExpressionIndex as i32); }
}

impl ExpressionParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn ClearExpressionError(this: *mut Self) { Self::clear(this, Self::kExpressionIndex as i32); }
}

impl ExpressionParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn ClearPatternError(this: *mut Self) { Self::clear(this, Self::kPatternIndex as i32); }
}

impl ExpressionParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn ClearPatternError(this: *mut Self) { Self::clear(this, Self::kPatternIndex as i32); }
}

impl ExpressionParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn TrackVariable(this: *mut Self, variable: *mut VariableProxy) {
        if !ExpressionScope_ParserTypes_Parser::CanBeDeclaration(this as *const ExpressionScope_ParserTypes_Parser) {
            Scope::AddUnresolved(
                ParserBase_Parser::scope(ExpressionScope_ParserTypes_Parser::parser(
                    this as *const ExpressionScope_ParserTypes_Parser,
                ) as *const ParserBase_Parser),
                variable,
            );
        }
        ScopedList_pair_VariableProxy_ptr_i32::Add(
            &raw mut (*this).variable_list_,
            &pair_VariableProxy_ptr_i32::new_VariableProxy_ptr_ref_i32_ref_0(variable, kNoSourcePosition),
        );
    }
}

impl ExpressionParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn TrackVariable(this: *mut Self, variable: *mut VariableProxy) {
        if !ExpressionScope_ParserTypes_PreParser::CanBeDeclaration(
            this as *const ExpressionScope_ParserTypes_PreParser,
        ) {
            Scope::AddUnresolved(
                ParserBase_PreParser::scope(ExpressionScope_ParserTypes_PreParser::parser(
                    this as *const ExpressionScope_ParserTypes_PreParser,
                ) as *const ParserBase_PreParser),
                variable,
            );
        }
        ScopedList_pair_VariableProxy_ptr_i32::Add(
            &raw mut (*this).variable_list_,
            &pair_VariableProxy_ptr_i32::new_VariableProxy_ptr_ref_i32_ref_0(variable, kNoSourcePosition),
        );
    }
}

impl ExpressionParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn RemoveAsyncKeyword(this: *mut Self) {
        let proxy = (*ScopedList_pair_VariableProxy_ptr_i32::at(
            &raw mut (*this).variable_list_,
            ScopedList_pair_VariableProxy_ptr_i32::length(&raw const (*this).variable_list_).wrapping_sub(1),
        ))
        .first;
        if !ExpressionScope_ParserTypes_Parser::CanBeDeclaration(this as *const ExpressionScope_ParserTypes_Parser) {
            Scope::DeleteUnresolved(
                ParserBase_Parser::scope(ExpressionScope_ParserTypes_Parser::parser(
                    this as *const ExpressionScope_ParserTypes_Parser,
                ) as *const ParserBase_Parser),
                proxy,
            );
        }
        ScopedList_pair_VariableProxy_ptr_i32::DropLast(&raw mut (*this).variable_list_);
    }
}

impl ExpressionParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn RemoveAsyncKeyword(this: *mut Self) {
        let proxy = (*ScopedList_pair_VariableProxy_ptr_i32::at(
            &raw mut (*this).variable_list_,
            ScopedList_pair_VariableProxy_ptr_i32::length(&raw const (*this).variable_list_).wrapping_sub(1),
        ))
        .first;
        if !ExpressionScope_ParserTypes_PreParser::CanBeDeclaration(
            this as *const ExpressionScope_ParserTypes_PreParser,
        ) {
            Scope::DeleteUnresolved(
                ParserBase_PreParser::scope(ExpressionScope_ParserTypes_PreParser::parser(
                    this as *const ExpressionScope_ParserTypes_PreParser,
                ) as *const ParserBase_PreParser),
                proxy,
            );
        }
        ScopedList_pair_VariableProxy_ptr_i32::DropLast(&raw mut (*this).variable_list_);
    }
}

impl ExpressionParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn MarkIdentifierAsAssigned(this: *mut Self) {
        // It's possible we're parsing a syntax error. In that case it's not
        // guaranteed that there's a variable in the list.
        if ScopedList_pair_VariableProxy_ptr_i32::length(&raw const (*this).variable_list_) == 0 {
            return;
        }
        VariableProxy::set_is_assigned(
            (*ScopedList_pair_VariableProxy_ptr_i32::at(
                &raw mut (*this).variable_list_,
                ScopedList_pair_VariableProxy_ptr_i32::length(&raw const (*this).variable_list_).wrapping_sub(1),
            ))
            .first,
        );
    }
}

impl ExpressionParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn MarkIdentifierAsAssigned(this: *mut Self) {
        // It's possible we're parsing a syntax error. In that case it's not
        // guaranteed that there's a variable in the list.
        if ScopedList_pair_VariableProxy_ptr_i32::length(&raw const (*this).variable_list_) == 0 {
            return;
        }
        VariableProxy::set_is_assigned(
            (*ScopedList_pair_VariableProxy_ptr_i32::at(
                &raw mut (*this).variable_list_,
                ScopedList_pair_VariableProxy_ptr_i32::length(&raw const (*this).variable_list_).wrapping_sub(1),
            ))
            .first,
        );
    }
}

impl ExpressionParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn SetInitializers(this: *mut Self, first_variable_index: i32, position: i32) -> i32 {
        let len = ScopedList_pair_VariableProxy_ptr_i32::length(&raw const (*this).variable_list_);
        if len == 0 {
            return 0;
        }
        let end: i32 = len.wrapping_sub(1);
        let mut i = end;
        while i >= first_variable_index
            && (*ScopedList_pair_VariableProxy_ptr_i32::at(&raw mut (*this).variable_list_, i)).second
                == kNoSourcePosition
        {
            (*ScopedList_pair_VariableProxy_ptr_i32::at(&raw mut (*this).variable_list_, i)).second = position;
            i = i.wrapping_sub(1);
        }
        len
    }
}

impl ExpressionParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn SetInitializers(this: *mut Self, first_variable_index: i32, position: i32) -> i32 {
        let len = ScopedList_pair_VariableProxy_ptr_i32::length(&raw const (*this).variable_list_);
        if len == 0 {
            return 0;
        }
        let end: i32 = len.wrapping_sub(1);
        let mut i = end;
        while i >= first_variable_index
            && (*ScopedList_pair_VariableProxy_ptr_i32::at(&raw mut (*this).variable_list_, i)).second
                == kNoSourcePosition
        {
            (*ScopedList_pair_VariableProxy_ptr_i32::at(&raw mut (*this).variable_list_, i)).second = position;
            i = i.wrapping_sub(1);
        }
        len
    }
}

impl ExpressionParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn variable_list(this: *mut Self) -> *mut ScopedList_pair_VariableProxy_ptr_i32 {
        &raw mut (*this).variable_list_
    }
}

impl ExpressionParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn variable_list(this: *mut Self) -> *mut ScopedList_pair_VariableProxy_ptr_i32 {
        &raw mut (*this).variable_list_
    }
}

impl ExpressionParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn ValidatePattern(this: *mut Self) { Self::Validate(this, Self::kPatternIndex as i32); }
}

impl ExpressionParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn ValidatePattern(this: *mut Self) { Self::Validate(this, Self::kPatternIndex as i32); }
}

pub type ExpressionParsingScope_ParserTypes_Parser_ErrorNumber = u8;
impl ExpressionParsingScope_ParserTypes_Parser {
    pub const kExpressionIndex: ExpressionParsingScope_ParserTypes_Parser_ErrorNumber = 0;
    pub const kPatternIndex: ExpressionParsingScope_ParserTypes_Parser_ErrorNumber = 1;
    pub const kNumberOfErrors: ExpressionParsingScope_ParserTypes_Parser_ErrorNumber = 2;
}

pub type ExpressionParsingScope_ParserTypes_PreParser_ErrorNumber = u8;
impl ExpressionParsingScope_ParserTypes_PreParser {
    pub const kExpressionIndex: ExpressionParsingScope_ParserTypes_PreParser_ErrorNumber = 0;
    pub const kPatternIndex: ExpressionParsingScope_ParserTypes_PreParser_ErrorNumber = 1;
    pub const kNumberOfErrors: ExpressionParsingScope_ParserTypes_PreParser_ErrorNumber = 2;
}

impl ExpressionParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn clear(this: *mut Self, index: i32) {
        *(&raw mut (*this).messages_ as *mut MessageTemplate).offset(index as isize) = message_template::kNone;
        *(&raw mut (*this).locations_ as *mut Scanner_Location).offset(index as isize) = Scanner_Location::invalid();
    }
}

impl ExpressionParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn clear(this: *mut Self, index: i32) {
        *(&raw mut (*this).messages_ as *mut MessageTemplate).offset(index as isize) = message_template::kNone;
        *(&raw mut (*this).locations_ as *mut Scanner_Location).offset(index as isize) = Scanner_Location::invalid();
    }
}

impl ExpressionParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn is_valid(this: *const Self, index: i32) -> bool {
        !(*(&raw const (*this).locations_ as *const Scanner_Location).offset(index as isize)).IsValid()
    }
}

impl ExpressionParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn is_valid(this: *const Self, index: i32) -> bool {
        !(*(&raw const (*this).locations_ as *const Scanner_Location).offset(index as isize)).IsValid()
    }
}

impl ExpressionParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn Record(this: *mut Self, index: i32, loc: *const Scanner_Location, message: MessageTemplate) {
        if !Self::is_valid(this, index) {
            return;
        }
        *(&raw mut (*this).messages_ as *mut MessageTemplate).offset(index as isize) = message;
        *(&raw mut (*this).locations_ as *mut Scanner_Location).offset(index as isize) = *loc;
    }
}

impl ExpressionParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn Record(this: *mut Self, index: i32, loc: *const Scanner_Location, message: MessageTemplate) {
        if !Self::is_valid(this, index) {
            return;
        }
        *(&raw mut (*this).messages_ as *mut MessageTemplate).offset(index as isize) = message;
        *(&raw mut (*this).locations_ as *mut Scanner_Location).offset(index as isize) = *loc;
    }
}

impl ExpressionParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn Validate(this: *mut Self, index: i32) {
        if !Self::is_valid(this, index) {
            Self::Report(this, index);
        }
    }
}

impl ExpressionParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn Validate(this: *mut Self, index: i32) {
        if !Self::is_valid(this, index) {
            Self::Report(this, index);
        }
    }
}

impl ExpressionParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn Report(this: *const Self, index: i32) {
        ExpressionScope_ParserTypes_Parser::Report(
            this as *const ExpressionScope_ParserTypes_Parser,
            *(&raw const (*this).locations_ as *const Scanner_Location).offset(index as isize),
            *(&raw const (*this).messages_ as *const MessageTemplate).offset(index as isize),
        );
    }
}

impl ExpressionParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn Report(this: *const Self, index: i32) {
        ExpressionScope_ParserTypes_PreParser::Report(
            this as *const ExpressionScope_ParserTypes_PreParser,
            *(&raw const (*this).locations_ as *const Scanner_Location).offset(index as isize),
            *(&raw const (*this).messages_ as *const MessageTemplate).offset(index as isize),
        );
    }
}

// This class is used to parse multiple ambiguous expressions and declarations
// in the same scope. E.g., in async(X,Y,Z) or [X,Y,Z], X and Y and Z will all
// be parsed in the respective outer ArrowHeadParsingScope and
// ExpressionParsingScope. It provides a clean error state in the underlying
// scope to parse the individual expressions, while keeping track of the
// expression and pattern errors since the start. The AccumulationScope is only
// used to keep track of the errors so far, and the underlying ExpressionScope
// keeps being used as the expression_scope(). If the expression_scope() isn't
// ambiguous, this class does not do anything.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccumulationScope_ParserTypes_Parser {
    pub scope_: *mut ExpressionParsingScope_ParserTypes_Parser,
    pub messages_: [MessageTemplate; 2],
    pub locations_: [Scanner_Location; 2],
}

impl rt::Destroy for AccumulationScope_ParserTypes_Parser {
    #[inline(always)]
    unsafe fn destroy(this: *mut AccumulationScope_ParserTypes_Parser) {
        AccumulationScope_ParserTypes_Parser::dtor(this)
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AccumulationScope_ParserTypes_PreParser {
    pub scope_: *mut ExpressionParsingScope_ParserTypes_PreParser,
    pub messages_: [MessageTemplate; 2],
    pub locations_: [Scanner_Location; 2],
}

impl rt::Destroy for AccumulationScope_ParserTypes_PreParser {
    #[inline(always)]
    unsafe fn destroy(this: *mut AccumulationScope_ParserTypes_PreParser) {
        AccumulationScope_ParserTypes_PreParser::dtor(this)
    }
}

impl AccumulationScope_ParserTypes_Parser {
    pub const kNumberOfErrors: i32 = ExpressionParsingScope_ParserTypes_Parser::kNumberOfErrors as i32;
}

impl AccumulationScope_ParserTypes_PreParser {
    pub const kNumberOfErrors: i32 = ExpressionParsingScope_ParserTypes_PreParser::kNumberOfErrors as i32;
}

impl AccumulationScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn new(scope: *mut ExpressionScope_ParserTypes_Parser) -> Self {
        let mut this = Self {
            scope_: std::ptr::null_mut::<ExpressionParsingScope_ParserTypes_Parser>(),
            messages_: rt::room!([MessageTemplate; 2]),
            locations_: {
                let mut v_1 = rt::room!([Scanner_Location; 2]);
                rt::construct_array(&raw mut v_1 as *mut Scanner_Location, 2usize, |e_2| {
                    *e_2 = Scanner_Location::new()
                });
                v_1
            },
        };
        if !ExpressionScope_ParserTypes_Parser::CanBeExpression(scope) {
            return this;
        }
        this.scope_ = ExpressionScope_ParserTypes_Parser::AsExpressionParsingScope(scope);
        for i in 0..Self::kNumberOfErrors {
            Self::copy(&raw mut this, i);
            ExpressionParsingScope_ParserTypes_Parser::clear(this.scope_, i);
        }
        this
    }
}

impl AccumulationScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn new(scope: *mut ExpressionScope_ParserTypes_PreParser) -> Self {
        let mut this = Self {
            scope_: std::ptr::null_mut::<ExpressionParsingScope_ParserTypes_PreParser>(),
            messages_: rt::room!([MessageTemplate; 2]),
            locations_: {
                let mut v_1 = rt::room!([Scanner_Location; 2]);
                rt::construct_array(&raw mut v_1 as *mut Scanner_Location, 2usize, |e_2| {
                    *e_2 = Scanner_Location::new()
                });
                v_1
            },
        };
        if !ExpressionScope_ParserTypes_PreParser::CanBeExpression(scope) {
            return this;
        }
        this.scope_ = ExpressionScope_ParserTypes_PreParser::AsExpressionParsingScope(scope);
        for i in 0..Self::kNumberOfErrors {
            Self::copy(&raw mut this, i);
            ExpressionParsingScope_ParserTypes_PreParser::clear(this.scope_, i);
        }
        this
    }
}

impl AccumulationScope_ParserTypes_Parser {
    // Merge errors from the underlying ExpressionParsingScope into this scope.
    // Only keeps the first error across all accumulate calls, and removes the
    // error from the underlying scope.
    #[inline]
    pub unsafe fn Accumulate(this: *mut Self) {
        if (*this).scope_.is_null() {
            return;
        }
        for i in 0..Self::kNumberOfErrors {
            if !(*(&raw mut (*this).locations_ as *mut Scanner_Location).offset(i as isize)).IsValid() {
                Self::copy(this, i);
            }
            ExpressionParsingScope_ParserTypes_Parser::clear((*this).scope_, i);
        }
    }
}

impl AccumulationScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn Accumulate(this: *mut Self) {
        if (*this).scope_.is_null() {
            return;
        }
        for i in 0..Self::kNumberOfErrors {
            if !(*(&raw mut (*this).locations_ as *mut Scanner_Location).offset(i as isize)).IsValid() {
                Self::copy(this, i);
            }
            ExpressionParsingScope_ParserTypes_PreParser::clear((*this).scope_, i);
        }
    }
}

impl AccumulationScope_ParserTypes_Parser {
    // This is called instead of Accumulate in case the parsed member is already
    // known to be an expression. In that case we don't need to accumulate the
    // expression but rather validate it immediately. We also ignore the pattern
    // error since the parsed member is known to not be a pattern. This is
    // necessary for "{x:1}.y" parsed as part of an assignment pattern. {x:1} will
    // record a pattern error, but "{x:1}.y" is actually a valid as part of an
    // assignment pattern since it's a property access.
    #[inline]
    pub unsafe fn ValidateExpression(this: *mut Self) {
        if (*this).scope_.is_null() {
            return;
        }
        ExpressionParsingScope_ParserTypes_Parser::ValidateExpression((*this).scope_);
        ExpressionParsingScope_ParserTypes_Parser::clear(
            (*this).scope_,
            ExpressionParsingScope_ParserTypes_Parser::kPatternIndex as i32,
        );
    }
}

impl AccumulationScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn ValidateExpression(this: *mut Self) {
        if (*this).scope_.is_null() {
            return;
        }
        ExpressionParsingScope_ParserTypes_PreParser::ValidateExpression((*this).scope_);
        ExpressionParsingScope_ParserTypes_PreParser::clear(
            (*this).scope_,
            ExpressionParsingScope_ParserTypes_PreParser::kPatternIndex as i32,
        );
    }
}

impl AccumulationScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn ValidateDeclaration(this: *mut Self) {
        if (*this).scope_.is_null() {
            return;
        }
        if !ExpressionScope_ParserTypes_Parser::IsArrowHeadParsingScope(
            (*this).scope_ as *const ExpressionScope_ParserTypes_Parser,
        ) {
            Self::ValidateExpression(this);
            return;
        }
        Self::Accumulate(this);
        Self::copy_back(this, ExpressionParsingScope_ParserTypes_Parser::kPatternIndex as i32);
        ArrowHeadParsingScope_ParserTypes_Parser::ValidateDeclaration(
            ExpressionScope_ParserTypes_Parser::AsArrowHeadParsingScope(
                (*this).scope_ as *mut ExpressionScope_ParserTypes_Parser,
            ),
        );
        ExpressionParsingScope_ParserTypes_Parser::clear(
            (*this).scope_,
            ExpressionParsingScope_ParserTypes_Parser::kPatternIndex as i32,
        );
        Self::clear(this, ExpressionParsingScope_ParserTypes_Parser::kExpressionIndex as i32);
        Self::clear(this, ExpressionParsingScope_ParserTypes_Parser::kPatternIndex as i32);
    }
}

impl AccumulationScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn ValidateDeclaration(this: *mut Self) {
        if (*this).scope_.is_null() {
            return;
        }
        if !ExpressionScope_ParserTypes_PreParser::IsArrowHeadParsingScope(
            (*this).scope_ as *const ExpressionScope_ParserTypes_PreParser,
        ) {
            Self::ValidateExpression(this);
            return;
        }
        Self::Accumulate(this);
        Self::copy_back(this, ExpressionParsingScope_ParserTypes_PreParser::kPatternIndex as i32);
        ArrowHeadParsingScope_ParserTypes_PreParser::ValidateDeclaration(
            ExpressionScope_ParserTypes_PreParser::AsArrowHeadParsingScope(
                (*this).scope_ as *mut ExpressionScope_ParserTypes_PreParser,
            ),
        );
        ExpressionParsingScope_ParserTypes_PreParser::clear(
            (*this).scope_,
            ExpressionParsingScope_ParserTypes_PreParser::kPatternIndex as i32,
        );
        Self::clear(this, ExpressionParsingScope_ParserTypes_PreParser::kExpressionIndex as i32);
        Self::clear(this, ExpressionParsingScope_ParserTypes_PreParser::kPatternIndex as i32);
    }
}

impl AccumulationScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).scope_.is_null() {
            return;
        }
        Self::Accumulate(this);
        for i in 0..Self::kNumberOfErrors {
            Self::copy_back(this, i);
        }
    }
}

impl AccumulationScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).scope_.is_null() {
            return;
        }
        Self::Accumulate(this);
        for i in 0..Self::kNumberOfErrors {
            Self::copy_back(this, i);
        }
    }
}

impl AccumulationScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn copy(this: *mut Self, entry: i32) {
        *(&raw mut (*this).messages_ as *mut MessageTemplate).offset(entry as isize) =
            *(&raw mut (*(*this).scope_).messages_ as *mut MessageTemplate).offset(entry as isize);
        *(&raw mut (*this).locations_ as *mut Scanner_Location).offset(entry as isize) =
            *(&raw mut (*(*this).scope_).locations_ as *mut Scanner_Location).offset(entry as isize);
    }
}

impl AccumulationScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn copy(this: *mut Self, entry: i32) {
        *(&raw mut (*this).messages_ as *mut MessageTemplate).offset(entry as isize) =
            *(&raw mut (*(*this).scope_).messages_ as *mut MessageTemplate).offset(entry as isize);
        *(&raw mut (*this).locations_ as *mut Scanner_Location).offset(entry as isize) =
            *(&raw mut (*(*this).scope_).locations_ as *mut Scanner_Location).offset(entry as isize);
    }
}

impl AccumulationScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn copy_back(this: *mut Self, entry: i32) {
        if !(*(&raw mut (*this).locations_ as *mut Scanner_Location).offset(entry as isize)).IsValid() {
            return;
        }
        *(&raw mut (*(*this).scope_).messages_ as *mut MessageTemplate).offset(entry as isize) =
            *(&raw mut (*this).messages_ as *mut MessageTemplate).offset(entry as isize);
        *(&raw mut (*(*this).scope_).locations_ as *mut Scanner_Location).offset(entry as isize) =
            *(&raw mut (*this).locations_ as *mut Scanner_Location).offset(entry as isize);
    }
}

impl AccumulationScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn copy_back(this: *mut Self, entry: i32) {
        if !(*(&raw mut (*this).locations_ as *mut Scanner_Location).offset(entry as isize)).IsValid() {
            return;
        }
        *(&raw mut (*(*this).scope_).messages_ as *mut MessageTemplate).offset(entry as isize) =
            *(&raw mut (*this).messages_ as *mut MessageTemplate).offset(entry as isize);
        *(&raw mut (*(*this).scope_).locations_ as *mut Scanner_Location).offset(entry as isize) =
            *(&raw mut (*this).locations_ as *mut Scanner_Location).offset(entry as isize);
    }
}

impl AccumulationScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn clear(this: *mut Self, entry: i32) {
        *(&raw mut (*this).messages_ as *mut MessageTemplate).offset(entry as isize) = message_template::kNone;
        *(&raw mut (*this).locations_ as *mut Scanner_Location).offset(entry as isize) = Scanner_Location::invalid();
    }
}

impl AccumulationScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn clear(this: *mut Self, entry: i32) {
        *(&raw mut (*this).messages_ as *mut MessageTemplate).offset(entry as isize) = message_template::kNone;
        *(&raw mut (*this).locations_ as *mut Scanner_Location).offset(entry as isize) = Scanner_Location::invalid();
    }
}

// The head of an arrow function is ambiguous between expression, assignment
// pattern and declaration. This keeps track of the additional declaration
// error and allows the scope to be validated as a declaration rather than an
// expression or a pattern.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrowHeadParsingScope_ParserTypes_Parser {
    pub base: ExpressionScope_ParserTypes_Parser,
    pub variable_list_: ScopedList_pair_VariableProxy_ptr_i32,
    pub messages_: [MessageTemplate; 2],
    pub locations_: [Scanner_Location; 2],
    pub has_async_arrow_in_scope_chain_: bool,
    pub declaration_error_location: Scanner_Location,
    pub declaration_error_message: MessageTemplate,
    pub function_literal_id_: i32,
    pub has_simple_parameter_list_: bool,
    pub uses_this_: bool,
    pub allow_reindex_scope_: AllowReindexScope,
}

impl rt::Destroy for ArrowHeadParsingScope_ParserTypes_Parser {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrowHeadParsingScope_ParserTypes_Parser) {
        ArrowHeadParsingScope_ParserTypes_Parser::dtor(this)
    }
}

impl ArrowHeadParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AllowReindexScope::dtor(&raw mut (*this).allow_reindex_scope_);
        ExpressionParsingScope_ParserTypes_Parser::dtor(this as *mut ExpressionParsingScope_ParserTypes_Parser);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrowHeadParsingScope_ParserTypes_PreParser {
    pub base: ExpressionScope_ParserTypes_PreParser,
    pub variable_list_: ScopedList_pair_VariableProxy_ptr_i32,
    pub messages_: [MessageTemplate; 2],
    pub locations_: [Scanner_Location; 2],
    pub has_async_arrow_in_scope_chain_: bool,
    pub declaration_error_location: Scanner_Location,
    pub declaration_error_message: MessageTemplate,
    pub function_literal_id_: i32,
    pub has_simple_parameter_list_: bool,
    pub uses_this_: bool,
    pub allow_reindex_scope_: AllowReindexScope,
}

impl rt::Destroy for ArrowHeadParsingScope_ParserTypes_PreParser {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrowHeadParsingScope_ParserTypes_PreParser) {
        ArrowHeadParsingScope_ParserTypes_PreParser::dtor(this)
    }
}

impl ArrowHeadParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        AllowReindexScope::dtor(&raw mut (*this).allow_reindex_scope_);
        ExpressionParsingScope_ParserTypes_PreParser::dtor(this as *mut ExpressionParsingScope_ParserTypes_PreParser);
    }
}

impl ArrowHeadParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, parser: *mut Parser, kind: FunctionKind, function_literal_id: i32) {
        ExpressionParsingScope_ParserTypes_Parser::ctor(
            this as *mut ExpressionParsingScope_ParserTypes_Parser,
            parser,
            if kind == function_kind::kArrowFunction {
                ExpressionScope_ParserTypes_Parser::kMaybeArrowParameterDeclaration
            } else {
                ExpressionScope_ParserTypes_Parser::kMaybeAsyncArrowParameterDeclaration
            },
        );
        (*this).declaration_error_location = Scanner_Location::invalid();
        (*this).declaration_error_message = message_template::kNone;
        (*this).function_literal_id_ = function_literal_id;
        (*this).has_simple_parameter_list_ = true;
        (*this).uses_this_ = false;
        (*this).allow_reindex_scope_ = AllowReindexScope::new(&raw mut (*parser).base.max_drift_);
        // clear last next_arrow_function_info tracked strict parameters error.
        ParserBase_Parser_NextArrowFunctionInfo::ClearStrictParameterError(
            &raw mut (*parser).base.next_arrow_function_info_,
        );
    }
}

impl ArrowHeadParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, parser: *mut PreParser, kind: FunctionKind, function_literal_id: i32) {
        ExpressionParsingScope_ParserTypes_PreParser::ctor(
            this as *mut ExpressionParsingScope_ParserTypes_PreParser,
            parser,
            if kind == function_kind::kArrowFunction {
                ExpressionScope_ParserTypes_PreParser::kMaybeArrowParameterDeclaration
            } else {
                ExpressionScope_ParserTypes_PreParser::kMaybeAsyncArrowParameterDeclaration
            },
        );
        (*this).declaration_error_location = Scanner_Location::invalid();
        (*this).declaration_error_message = message_template::kNone;
        (*this).function_literal_id_ = function_literal_id;
        (*this).has_simple_parameter_list_ = true;
        (*this).uses_this_ = false;
        (*this).allow_reindex_scope_ = AllowReindexScope::new(&raw mut (*parser).base.max_drift_);
        // clear last next_arrow_function_info tracked strict parameters error.
        ParserBase_PreParser_NextArrowFunctionInfo::ClearStrictParameterError(
            &raw mut (*parser).base.next_arrow_function_info_,
        );
    }
}

impl ArrowHeadParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn ValidateExpression(this: *mut Self) {
        // Turns out this is not an arrow head. Clear any possible tracked strict
        // parameter errors, and reinterpret tracked variables as unresolved
        // references.
        ParserBase_Parser_NextArrowFunctionInfo::ClearStrictParameterError(
            &raw mut (*ExpressionScope_ParserTypes_Parser::parser(this as *const ExpressionScope_ParserTypes_Parser))
                .base
                .next_arrow_function_info_,
        );
        ExpressionParsingScope_ParserTypes_Parser::ValidateExpression(
            this as *mut ExpressionParsingScope_ParserTypes_Parser,
        );
        ExpressionScope_ParserTypes_Parser::MergeVariableList(
            ExpressionScope_ParserTypes_Parser::parent(this as *const ExpressionScope_ParserTypes_Parser),
            ExpressionParsingScope_ParserTypes_Parser::variable_list(
                this as *mut ExpressionParsingScope_ParserTypes_Parser,
            ),
        );
    }
}

impl ArrowHeadParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn ValidateExpression(this: *mut Self) {
        // Turns out this is not an arrow head. Clear any possible tracked strict
        // parameter errors, and reinterpret tracked variables as unresolved
        // references.
        ParserBase_PreParser_NextArrowFunctionInfo::ClearStrictParameterError(
            &raw mut (*ExpressionScope_ParserTypes_PreParser::parser(
                this as *const ExpressionScope_ParserTypes_PreParser,
            ))
            .base
            .next_arrow_function_info_,
        );
        ExpressionParsingScope_ParserTypes_PreParser::ValidateExpression(
            this as *mut ExpressionParsingScope_ParserTypes_PreParser,
        );
        ExpressionScope_ParserTypes_PreParser::MergeVariableList(
            ExpressionScope_ParserTypes_PreParser::parent(this as *const ExpressionScope_ParserTypes_PreParser),
            ExpressionParsingScope_ParserTypes_PreParser::variable_list(
                this as *mut ExpressionParsingScope_ParserTypes_PreParser,
            ),
        );
    }
}

impl ArrowHeadParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn ValidateDeclaration(this: *mut Self) {
        if (*this).declaration_error_location.IsValid() {
            ExpressionScope_ParserTypes_Parser::Report(
                this as *const ExpressionScope_ParserTypes_Parser,
                (*this).declaration_error_location,
                (*this).declaration_error_message,
            );
        }
        ExpressionParsingScope_ParserTypes_Parser::ValidatePattern(
            this as *mut ExpressionParsingScope_ParserTypes_Parser,
        );
    }
}

impl ArrowHeadParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn ValidateDeclaration(this: *mut Self) {
        if (*this).declaration_error_location.IsValid() {
            ExpressionScope_ParserTypes_PreParser::Report(
                this as *const ExpressionScope_ParserTypes_PreParser,
                (*this).declaration_error_location,
                (*this).declaration_error_message,
            );
        }
        ExpressionParsingScope_ParserTypes_PreParser::ValidatePattern(
            this as *mut ExpressionParsingScope_ParserTypes_PreParser,
        );
    }
}

impl ArrowHeadParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn ValidateAndCreateScope(this: *mut Self) -> *mut DeclarationScope {
        let result = ParserBase_Parser::NewFunctionScope(
            ExpressionScope_ParserTypes_Parser::parser(this as *const ExpressionScope_ParserTypes_Parser)
                as *const ParserBase_Parser,
            Self::kind(this),
            std::ptr::null_mut::<Zone>(),
        );
        Self::ValidateDeclaration(this);
        if ExpressionScope_ParserTypes_Parser::has_error(this as *const ExpressionScope_ParserTypes_Parser) {
            return result;
        }
        if !(*this).has_simple_parameter_list_ {
            DeclarationScope::SetHasNonSimpleParameters(result);
        }
        let kind: VariableKind = PARAMETER_VARIABLE;
        let mode: VariableMode =
            if (*this).has_simple_parameter_list_ { variable_mode::kVar } else { variable_mode::kLet };
        let range_1: *mut ScopedList_pair_VariableProxy_ptr_i32 =
            ExpressionParsingScope_ParserTypes_Parser::variable_list(
                this as *mut ExpressionParsingScope_ParserTypes_Parser,
            );
        for proxy_initializer_pair in rt::each(
            ScopedList_pair_VariableProxy_ptr_i32::begin(range_1),
            ScopedList_pair_VariableProxy_ptr_i32::end(range_1),
        ) {
            let proxy = (*proxy_initializer_pair).first;
            let initializer_position = (*proxy_initializer_pair).second;
            // Default values for parameters will have been parsed as assignments so
            // clear the is_assigned bit as they are not actually assignments.
            VariableProxy::clear_is_assigned(proxy);
            let mut was_added = false;
            // Simple parameters will not have a use on bind.
            let binding_mode: VariableProxy_BindingMode = if (*this).has_simple_parameter_list_ {
                variable_proxy_binding_mode::kNoMarkUse
            } else {
                variable_proxy_binding_mode::kMarkUse
            };
            Parser::DeclareAndBindVariable(
                ExpressionScope_ParserTypes_Parser::parser(this as *const ExpressionScope_ParserTypes_Parser),
                proxy,
                kind,
                mode,
                result as *mut Scope,
                &raw mut was_added,
                initializer_position,
                binding_mode,
            );
            if !was_added {
                ExpressionScope_ParserTypes_Parser::Report(
                    this as *const ExpressionScope_ParserTypes_Parser,
                    VariableProxy::location(proxy),
                    message_template::kParamDupe,
                );
            }
        }
        if (*this).uses_this_ {
            DeclarationScope::UsesThis(result);
        }
        result
    }
}

impl ArrowHeadParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn ValidateAndCreateScope(this: *mut Self) -> *mut DeclarationScope {
        let result = ParserBase_PreParser::NewFunctionScope(
            ExpressionScope_ParserTypes_PreParser::parser(this as *const ExpressionScope_ParserTypes_PreParser)
                as *const ParserBase_PreParser,
            Self::kind(this),
            std::ptr::null_mut::<Zone>(),
        );
        Self::ValidateDeclaration(this);
        if ExpressionScope_ParserTypes_PreParser::has_error(this as *const ExpressionScope_ParserTypes_PreParser) {
            return result;
        }
        if !(*this).has_simple_parameter_list_ {
            DeclarationScope::SetHasNonSimpleParameters(result);
        }
        let kind: VariableKind = PARAMETER_VARIABLE;
        let mode: VariableMode =
            if (*this).has_simple_parameter_list_ { variable_mode::kVar } else { variable_mode::kLet };
        let range_1: *mut ScopedList_pair_VariableProxy_ptr_i32 =
            ExpressionParsingScope_ParserTypes_PreParser::variable_list(
                this as *mut ExpressionParsingScope_ParserTypes_PreParser,
            );
        for proxy_initializer_pair in rt::each(
            ScopedList_pair_VariableProxy_ptr_i32::begin(range_1),
            ScopedList_pair_VariableProxy_ptr_i32::end(range_1),
        ) {
            let proxy = (*proxy_initializer_pair).first;
            let initializer_position = (*proxy_initializer_pair).second;
            // Default values for parameters will have been parsed as assignments so
            // clear the is_assigned bit as they are not actually assignments.
            VariableProxy::clear_is_assigned(proxy);
            let mut was_added = false;
            // Simple parameters will not have a use on bind.
            let binding_mode: VariableProxy_BindingMode = if (*this).has_simple_parameter_list_ {
                variable_proxy_binding_mode::kNoMarkUse
            } else {
                variable_proxy_binding_mode::kMarkUse
            };
            PreParser::DeclareAndBindVariable(
                ExpressionScope_ParserTypes_PreParser::parser(this as *const ExpressionScope_ParserTypes_PreParser),
                proxy,
                kind,
                mode,
                result as *mut Scope,
                &raw mut was_added,
                initializer_position,
                binding_mode,
            );
            if !was_added {
                ExpressionScope_ParserTypes_PreParser::Report(
                    this as *const ExpressionScope_ParserTypes_PreParser,
                    VariableProxy::location(proxy),
                    message_template::kParamDupe,
                );
            }
        }
        if (*this).uses_this_ {
            DeclarationScope::UsesThis(result);
        }
        result
    }
}

impl ArrowHeadParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn RecordDeclarationError(this: *mut Self, loc: *const Scanner_Location, message: MessageTemplate) {
        if (*this).declaration_error_location.IsValid() {
            return;
        }
        (*this).declaration_error_location = *loc;
        (*this).declaration_error_message = message;
    }
}

impl ArrowHeadParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn RecordDeclarationError(this: *mut Self, loc: *const Scanner_Location, message: MessageTemplate) {
        if (*this).declaration_error_location.IsValid() {
            return;
        }
        (*this).declaration_error_location = *loc;
        (*this).declaration_error_message = message;
    }
}

impl ArrowHeadParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn RecordNonSimpleParameter(this: *mut Self) { (*this).has_simple_parameter_list_ = false; }
}

impl ArrowHeadParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn RecordNonSimpleParameter(this: *mut Self) { (*this).has_simple_parameter_list_ = false; }
}

impl ArrowHeadParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn RecordThisUse(this: *mut Self) { (*this).uses_this_ = true; }
}

impl ArrowHeadParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn RecordThisUse(this: *mut Self) { (*this).uses_this_ = true; }
}

impl ArrowHeadParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn function_literal_id(this: *const Self) -> i32 { (*this).function_literal_id_ }
}

impl ArrowHeadParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn function_literal_id(this: *const Self) -> i32 { (*this).function_literal_id_ }
}

impl ArrowHeadParsingScope_ParserTypes_Parser {
    #[inline]
    pub unsafe fn kind(this: *const Self) -> FunctionKind {
        if ExpressionScope_ParserTypes_Parser::IsAsyncArrowHeadParsingScope(
            this as *const ExpressionScope_ParserTypes_Parser,
        ) {
            function_kind::kAsyncArrowFunction
        } else {
            function_kind::kArrowFunction
        }
    }
}

impl ArrowHeadParsingScope_ParserTypes_PreParser {
    #[inline]
    pub unsafe fn kind(this: *const Self) -> FunctionKind {
        if ExpressionScope_ParserTypes_PreParser::IsAsyncArrowHeadParsingScope(
            this as *const ExpressionScope_ParserTypes_PreParser,
        ) {
            function_kind::kAsyncArrowFunction
        } else {
            function_kind::kArrowFunction
        }
    }
}

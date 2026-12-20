// Copyright 2018 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/expression-scope.h

use crate::lib::__utility::pair::pair;
use crate::src::ast::ast::{
    AstNodeFactory, BreakableStatement, Expression, VariableProxy, VariableProxy_BindingMode,
    variable_proxy_binding_mode,
};
use crate::src::ast::ast_function_literal_id_reindexer::AllowReindexScope;
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::bounds::base_IsInRange_T_T_T_20_971a3;
use crate::src::common::globals::{
    IsLexicalVariableMode, NORMAL_VARIABLE, PARAMETER_VARIABLE, VariableMode, is_strict, kNoSourcePosition,
    variable_mode,
};
use crate::src::common::message_template::{MessageTemplate, message_template};
use crate::src::objects::function_kind::{FunctionKind, function_kind};
use crate::src::parsing::func_name_inferrer::FuncNameInferrer;
use crate::src::parsing::parser::{Parser, ParserFormalParameters, ParserTypes_Parser};
use crate::src::parsing::parser_base::{
    ParserBase, ParserBase_NextArrowFunctionInfo, ParserBase_Parser, ParserBase_PreParser,
};
use crate::src::parsing::preparser::{
    ParserTypes_PreParser, PreParser, PreParserExpression, PreParserFactory, PreParserFormalParameters,
    PreParserFuncNameInferrer, PreParserStatement,
};
use crate::src::parsing::scanner::Scanner_Location;
use crate::src::utils::scoped_list::ScopedList_pair_VariableProxy_ptr_i32;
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
pub struct ExpressionScope<Types, T> {
    pub parser_: *mut T,
    pub parent_: *mut ExpressionScope<Types, T>,
    pub type_: ExpressionScope_ScopeType,
    pub has_possible_parameter_in_scope_chain_: bool,
    pub has_possible_arrow_parameter_in_scope_chain_: bool,
    pub _of: std::marker::PhantomData<Types>,
}

impl ExpressionScope<ParserTypes_Parser, Parser> {
    #[inline]
    pub unsafe fn internal_NewVariable_AstRawString_ptr_i32_8d6cb(
        this: *mut Self,
        name: *const AstRawString,
        pos: i32,
    ) -> *mut VariableProxy {
        let result = ParserBase_Parser::internal_NewRawVariable_AstRawString_ptr_i32_29717(
            (*this).parser_ as *mut ParserBase_Parser,
            name,
            pos,
        );
        if Self::CanBeExpression(this) {
            ExpressionParsingScope::<ParserTypes_Parser, Parser>::TrackVariable::<
                FuncNameInferrer,
                AstNodeFactory,
                ParserFormalParameters,
                *mut BreakableStatement,
            >(Self::AsExpressionParsingScope(this), result);
        } else {
            let var = Self::internal_Declare_AstRawString_ptr_i32_5d4fb(this, name, pos);
            if Self::IsVarDeclaration(this) {
                let mut passed_through_with = false;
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
            let binding_mode: VariableProxy_BindingMode = if (*this).type_ == kParameterDeclaration {
                variable_proxy_binding_mode::kNoMarkUse
            } else {
                variable_proxy_binding_mode::kMarkUse
            };
            VariableProxy::BindTo(result, var, binding_mode);
        }
        result
    }

    #[inline]
    pub unsafe fn internal_Declare_AstRawString_ptr_i32_5d4fb(
        this: *mut Self,
        name: *const AstRawString,
        pos: i32,
    ) -> *mut Variable {
        if (*this).type_ == kParameterDeclaration {
            return ParameterDeclarationParsingScope::<ParserTypes_Parser, Parser>::internal_Declare_AstRawString_ptr_i32_7bfeb(Self::AsParameterDeclarationParsingScope(this), name, pos);
        }
        VariableDeclarationParsingScope::<ParserTypes_Parser, Parser>::internal_Declare_AstRawString_ptr_i32_b3ed5(
            Self::AsVariableDeclarationParsingScope(this),
            name,
            pos,
        )
    }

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
        ExpressionParsingScope::<ParserTypes_Parser, Parser>::ValidatePattern_Expression_ptr(
            Self::AsExpressionParsingScope(this),
            expression,
            begin,
            end,
            variable_index,
        );
        ExpressionParsingScope::<ParserTypes_Parser, Parser>::ClearExpressionError(Self::AsExpressionParsingScope(
            this,
        ));
    }

    #[inline]
    pub unsafe fn internal_ValidateAsExpression_75689(this: *mut Self) {
        if !Self::CanBeExpression(this) {
            return;
        }
        ExpressionParsingScope::<ParserTypes_Parser, Parser>::internal_ValidateExpression_35b13(
            Self::AsExpressionParsingScope(this),
        );
        ExpressionParsingScope::<ParserTypes_Parser, Parser>::ClearPatternError(Self::AsExpressionParsingScope(this));
    }

    /// Record initializer errors in all scopes that can turn into parameter scopes
    /// (ArrowHeadParsingScopes) up to the first known unambiguous parameter scope.
    #[inline]
    pub unsafe fn internal_RecordParameterInitializerError_Location_ref_MessageTemplate_95fd9(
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
                ArrowHeadParsingScope::<ParserTypes_Parser, Parser>::RecordDeclarationError(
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
        Self::internal_Report_Location_ref_MessageTemplate_const_694e2(this, *loc, message);
    }

    #[inline]
    pub unsafe fn internal_RecordPatternError_Location_ref_MessageTemplate_574ae(
        this: *mut Self,
        loc: *const Scanner_Location,
        message: MessageTemplate,
    ) {
        // TODO(verwaest): Non-assigning expression?
        if Self::IsCertainlyPattern(this) {
            Self::internal_Report_Location_ref_MessageTemplate_const_694e2(this, *loc, message);
        } else {
            ExpressionParsingScope::<ParserTypes_Parser, Parser>::RecordPatternError(
                Self::AsExpressionParsingScope(this),
                loc,
                message,
            );
        }
    }

    #[inline]
    pub unsafe fn internal_RecordStrictModeParameterError_Location_ref_MessageTemplate_370e7(
        this: *mut Self,
        loc: *const Scanner_Location,
        message: MessageTemplate,
    ) {
        if !Self::CanBeParameterDeclaration(this) {
            return;
        }
        if Self::IsCertainlyParameterDeclaration(this) {
            if is_strict(ParserBase_Parser::language_mode((*this).parser_ as *mut ParserBase_Parser)) {
                Self::internal_Report_Location_ref_MessageTemplate_const_694e2(this, *loc, message);
            } else {
                ParserFormalParameters::set_strict_parameter_error((*(*this).parser_).base.parameters_, loc, message);
            }
        } else if is_strict(ParserBase_Parser::language_mode((*this).parser_ as *mut ParserBase_Parser)) {
            ArrowHeadParsingScope::<ParserTypes_Parser, Parser>::RecordDeclarationError(
                Self::AsArrowHeadParsingScope(this),
                loc,
                message,
            );
        } else if !(*(*this).parser_).base.next_arrow_function_info_.strict_parameter_error_location.IsValid() {
            (*(*this).parser_).base.next_arrow_function_info_.strict_parameter_error_location = *loc;
            (*(*this).parser_).base.next_arrow_function_info_.strict_parameter_error_message = message;
        }
    }

    #[inline]
    pub unsafe fn internal_RecordDeclarationError_Location_ref_MessageTemplate_fad3f(
        this: *mut Self,
        loc: *const Scanner_Location,
        message: MessageTemplate,
    ) {
        if !Self::CanBeDeclaration(this) {
            return;
        }
        if Self::IsCertainlyDeclaration(this) {
            Self::internal_Report_Location_ref_MessageTemplate_const_694e2(this, *loc, message);
        } else {
            ArrowHeadParsingScope::<ParserTypes_Parser, Parser>::RecordDeclarationError(
                Self::AsArrowHeadParsingScope(this),
                loc,
                message,
            );
        }
    }

    #[inline]
    pub unsafe fn has_possible_arrow_parameter_in_scope_chain(this: *const Self) -> bool {
        (*this).has_possible_arrow_parameter_in_scope_chain_
    }

    #[inline]
    pub unsafe fn internal_Report_Location_ref_MessageTemplate_const_694e2(
        this: *const Self,
        loc: Scanner_Location,
        message: MessageTemplate,
    ) {
        ParserBase_Parser::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
            (*this).parser_ as *mut ParserBase_Parser,
            loc,
            message,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, parser: *mut Parser, type_: ExpressionScope_ScopeType) {
        (*this).parser_ = parser;
        (*this).parent_ = (*parser).base.expression_scope_;
        (*this).type_ = type_;
        (*this).has_possible_parameter_in_scope_chain_ = Self::CanBeParameterDeclaration(this)
            || (!(*this).parent_.is_null() && (*(*this).parent_).has_possible_parameter_in_scope_chain_);
        (*this).has_possible_arrow_parameter_in_scope_chain_ = Self::CanBeArrowParameterDeclaration(this)
            || (!(*this).parent_.is_null() && (*(*this).parent_).has_possible_arrow_parameter_in_scope_chain_);
        (*parser).base.expression_scope_ = this;
    }

    #[inline]
    pub unsafe fn internal_dtor_102c1(this: *mut Self) { (*(*this).parser_).base.expression_scope_ = (*this).parent_; }
}

impl ExpressionScope<ParserTypes_PreParser, PreParser> {
    #[inline]
    pub unsafe fn internal_NewVariable_AstRawString_ptr_i32_7deff(
        this: *mut Self,
        name: *const AstRawString,
        pos: i32,
    ) -> *mut VariableProxy {
        let result = ParserBase_PreParser::internal_NewRawVariable_AstRawString_ptr_i32_a2859(
            (*this).parser_ as *mut ParserBase_PreParser,
            name,
            pos,
        );
        if Self::CanBeExpression(this) {
            ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::TrackVariable::<
                PreParserFuncNameInferrer,
                PreParserFactory,
                PreParserFormalParameters,
                PreParserStatement,
            >(Self::AsExpressionParsingScope(this), result);
        } else {
            let var = Self::internal_Declare_AstRawString_ptr_i32_7f5bb(this, name, pos);
            if Self::IsVarDeclaration(this) {
                let mut passed_through_with = false;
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
            let binding_mode: VariableProxy_BindingMode = if (*this).type_ == kParameterDeclaration {
                variable_proxy_binding_mode::kNoMarkUse
            } else {
                variable_proxy_binding_mode::kMarkUse
            };
            VariableProxy::BindTo(result, var, binding_mode);
        }
        result
    }

    #[inline]
    pub unsafe fn internal_Declare_AstRawString_ptr_i32_7f5bb(
        this: *mut Self,
        name: *const AstRawString,
        pos: i32,
    ) -> *mut Variable {
        if (*this).type_ == kParameterDeclaration {
            return ParameterDeclarationParsingScope::<ParserTypes_PreParser, PreParser>::internal_Declare_AstRawString_ptr_i32_58559(Self::AsParameterDeclarationParsingScope(this), name, pos);
        }
        VariableDeclarationParsingScope::<ParserTypes_PreParser, PreParser>::internal_Declare_AstRawString_ptr_i32_771f1(
            Self::AsVariableDeclarationParsingScope(this),
            name,
            pos,
        )
    }

    #[inline]
    pub unsafe fn ValidateAsPattern_PreParserExpression(
        this: *mut Self,
        expression: PreParserExpression,
        begin: i32,
        end: i32,
        variable_index: i32,
    ) {
        if !Self::CanBeExpression(this) {
            return;
        }
        ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::ValidatePattern_PreParserExpression(
            Self::AsExpressionParsingScope(this),
            expression,
            begin,
            end,
            variable_index,
        );
        ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::ClearExpressionError(
            Self::AsExpressionParsingScope(this),
        );
    }

    #[inline]
    pub unsafe fn internal_ValidateAsExpression_f1cf0(this: *mut Self) {
        if !Self::CanBeExpression(this) {
            return;
        }
        ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::internal_ValidateExpression_0b30a(
            Self::AsExpressionParsingScope(this),
        );
        ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::ClearPatternError(Self::AsExpressionParsingScope(
            this,
        ));
    }

    #[inline]
    pub unsafe fn internal_RecordParameterInitializerError_Location_ref_MessageTemplate_4f86b(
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
                ArrowHeadParsingScope::<ParserTypes_PreParser, PreParser>::RecordDeclarationError(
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
        Self::internal_Report_Location_ref_MessageTemplate_const_1beae(this, *loc, message);
    }

    #[inline]
    pub unsafe fn internal_RecordPatternError_Location_ref_MessageTemplate_8427c(
        this: *mut Self,
        loc: *const Scanner_Location,
        message: MessageTemplate,
    ) {
        // TODO(verwaest): Non-assigning expression?
        if Self::IsCertainlyPattern(this) {
            Self::internal_Report_Location_ref_MessageTemplate_const_1beae(this, *loc, message);
        } else {
            ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::RecordPatternError(
                Self::AsExpressionParsingScope(this),
                loc,
                message,
            );
        }
    }

    #[inline]
    pub unsafe fn internal_RecordStrictModeParameterError_Location_ref_MessageTemplate_a042c(
        this: *mut Self,
        loc: *const Scanner_Location,
        message: MessageTemplate,
    ) {
        if !Self::CanBeParameterDeclaration(this) {
            return;
        }
        if Self::IsCertainlyParameterDeclaration(this) {
            if is_strict(ParserBase_PreParser::language_mode((*this).parser_ as *mut ParserBase_PreParser)) {
                Self::internal_Report_Location_ref_MessageTemplate_const_1beae(this, *loc, message);
            } else {
                PreParserFormalParameters::set_strict_parameter_error(
                    (*(*this).parser_).base.parameters_,
                    *loc,
                    message,
                );
            }
        } else if is_strict(ParserBase_PreParser::language_mode((*this).parser_ as *mut ParserBase_PreParser)) {
            ArrowHeadParsingScope::<ParserTypes_PreParser, PreParser>::RecordDeclarationError(
                Self::AsArrowHeadParsingScope(this),
                loc,
                message,
            );
        } else if !(*(*this).parser_).base.next_arrow_function_info_.strict_parameter_error_location.IsValid() {
            (*(*this).parser_).base.next_arrow_function_info_.strict_parameter_error_location = *loc;
            (*(*this).parser_).base.next_arrow_function_info_.strict_parameter_error_message = message;
        }
    }

    #[inline]
    pub unsafe fn internal_RecordDeclarationError_Location_ref_MessageTemplate_b65f4(
        this: *mut Self,
        loc: *const Scanner_Location,
        message: MessageTemplate,
    ) {
        if !Self::CanBeDeclaration(this) {
            return;
        }
        if Self::IsCertainlyDeclaration(this) {
            Self::internal_Report_Location_ref_MessageTemplate_const_1beae(this, *loc, message);
        } else {
            ArrowHeadParsingScope::<ParserTypes_PreParser, PreParser>::RecordDeclarationError(
                Self::AsArrowHeadParsingScope(this),
                loc,
                message,
            );
        }
    }

    #[inline]
    pub unsafe fn internal_Report_Location_ref_MessageTemplate_const_1beae(
        this: *const Self,
        loc: Scanner_Location,
        message: MessageTemplate,
    ) {
        ParserBase_PreParser::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
            (*this).parser_ as *mut ParserBase_PreParser,
            loc,
            message,
        );
    }

    #[inline]
    pub unsafe fn ctor_PreParser_ptr(this: *mut Self, parser: *mut PreParser, type_: ExpressionScope_ScopeType) {
        (*this).parser_ = parser;
        (*this).parent_ = (*parser).base.expression_scope_;
        (*this).type_ = type_;
        (*this).has_possible_parameter_in_scope_chain_ = Self::CanBeParameterDeclaration(this)
            || (!(*this).parent_.is_null() && (*(*this).parent_).has_possible_parameter_in_scope_chain_);
        (*this).has_possible_arrow_parameter_in_scope_chain_ = Self::CanBeArrowParameterDeclaration(this)
            || (!(*this).parent_.is_null() && (*(*this).parent_).has_possible_arrow_parameter_in_scope_chain_);
        (*parser).base.expression_scope_ = this;
    }

    #[inline]
    pub unsafe fn internal_dtor_beba1(this: *mut Self) { (*(*this).parser_).base.expression_scope_ = (*this).parent_; }
}

impl<Types: Copy, T: Copy> ExpressionScope<Types, T> {
    #[inline]
    pub unsafe fn MergeVariableList<U: Copy, V: Copy, W: Copy, X: Copy>(
        this: *mut Self,
        variable_list: *mut ScopedList_pair_VariableProxy_ptr_i32,
    ) {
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
            for proxy_initializer_pair in rt::each(
                ScopedList_pair_VariableProxy_ptr_i32::begin(variable_list),
                ScopedList_pair_VariableProxy_ptr_i32::end(variable_list),
            ) {
                let proxy = (*proxy_initializer_pair).first;
                Scope::AddUnresolved(
                    ParserBase::<T, U, V, Types, W, X>::scope(
                        Self::parser(this) as *const ParserBase<T, U, V, Types, W, X>
                    ),
                    proxy,
                );
            }
        }
        ScopedList_pair_VariableProxy_ptr_i32::MergeInto(
            variable_list,
            ExpressionParsingScope::<Types, T>::variable_list(Self::AsExpressionParsingScope(this)),
        );
    }

    #[inline]
    pub unsafe fn MarkIdentifierAsAssigned(this: *mut Self) {
        if !Self::CanBeExpression(this) {
            return;
        }
        ExpressionParsingScope::<Types, T>::MarkIdentifierAsAssigned(Self::AsExpressionParsingScope(this));
    }

    #[inline]
    pub unsafe fn RemoveAsyncKeyword<U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self) {
        if !Self::CanBeExpression(this) {
            return;
        }
        ExpressionParsingScope::<Types, T>::RemoveAsyncKeyword::<U, V, W, X>(Self::AsExpressionParsingScope(this));
    }

    #[inline]
    pub unsafe fn variable_list_length(this: *mut Self) -> i32 {
        if !Self::CanBeExpression(this) {
            return 0;
        }
        ScopedList_pair_VariableProxy_ptr_i32::length(ExpressionParsingScope::<Types, T>::variable_list(
            Self::AsExpressionParsingScope(this),
        ))
    }

    #[inline]
    pub unsafe fn DiscardVariablesSince<U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self, variable_index: i32) {
        if !Self::CanBeExpression(this) {
            return;
        }
        ExpressionParsingScope::<Types, T>::DiscardVariablesSince::<U, V, W, X>(
            Self::AsExpressionParsingScope(this),
            variable_index,
        );
    }

    /// Record async arrow parameters errors in all ambiguous async arrow scopes in
    /// the chain up to the first unambiguous scope.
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
        ExpressionParsingScope::<Types, T>::RecordAsyncArrowParametersError(
            Self::AsExpressionParsingScope(this),
            loc,
            message,
        );
    }

    #[inline]
    pub unsafe fn RecordThisUse(this: *mut Self) {
        let mut scope = this;
        loop {
            if Self::IsArrowHeadParsingScope(scope) {
                ArrowHeadParsingScope::<Types, T>::RecordThisUse(Self::AsArrowHeadParsingScope(scope));
            }
            scope = Self::parent(scope);
            if scope.is_null() {
                break;
            }
        }
    }

    #[inline]
    pub unsafe fn RecordExpressionError(this: *mut Self, loc: *const Scanner_Location, message: MessageTemplate) {
        if !Self::CanBeExpression(this) {
            return;
        }
        // TODO(verwaest): Non-assigning expression?
        // if (IsCertainlyExpression()) Report(loc, message);
        ExpressionParsingScope::<Types, T>::RecordExpressionError(Self::AsExpressionParsingScope(this), loc, message);
    }

    #[inline]
    pub unsafe fn RecordNonSimpleParameter(this: *mut Self) {
        if !Self::IsArrowHeadParsingScope(this) {
            return;
        }
        ArrowHeadParsingScope::<Types, T>::RecordNonSimpleParameter(Self::AsArrowHeadParsingScope(this));
    }

    #[inline]
    pub unsafe fn IsCertainlyDeclaration(this: *const Self) -> bool {
        base_IsInRange_T_T_T_20_971a3((*this).type_, kParameterDeclaration, kLexicalDeclaration)
    }

    #[inline]
    pub unsafe fn SetInitializers(this: *mut Self, variable_index: i32, peek_position: i32) -> i32 {
        if Self::CanBeArrowParameterDeclaration(this) {
            return ExpressionParsingScope::<Types, T>::SetInitializers(
                Self::AsExpressionParsingScope(this),
                variable_index,
                peek_position,
            );
        }
        variable_index
    }

    #[inline]
    pub unsafe fn CanBeArrowParameterDeclaration(this: *const Self) -> bool {
        base_IsInRange_T_T_T_20_971a3(
            (*this).type_,
            kMaybeArrowParameterDeclaration,
            kMaybeAsyncArrowParameterDeclaration,
        )
    }

    #[inline]
    pub unsafe fn parser(this: *const Self) -> *mut T { (*this).parser_ }

    #[inline]
    pub unsafe fn parent(this: *const Self) -> *mut Self { (*this).parent_ }

    #[inline]
    pub unsafe fn AsExpressionParsingScope(this: *mut Self) -> *mut ExpressionParsingScope<Types, T> {
        this as *mut ExpressionParsingScope<Types, T>
    }

    #[inline]
    pub unsafe fn has_error<U: Copy, V: Copy, W: Copy, X: Copy>(this: *const Self) -> bool {
        ParserBase::<T, U, V, Types, W, X>::has_error((*this).parser_ as *const ParserBase<T, U, V, Types, W, X>)
    }

    #[inline]
    pub unsafe fn CanBeExpression(this: *const Self) -> bool {
        base_IsInRange_T_T_T_20_971a3((*this).type_, kExpression, kMaybeAsyncArrowParameterDeclaration)
    }

    #[inline]
    pub unsafe fn CanBeDeclaration(this: *const Self) -> bool {
        base_IsInRange_T_T_T_20_971a3((*this).type_, kMaybeArrowParameterDeclaration, kLexicalDeclaration)
    }

    #[inline]
    pub unsafe fn IsLexicalDeclaration(this: *const Self) -> bool { (*this).type_ == kLexicalDeclaration }

    #[inline]
    pub unsafe fn IsAsyncArrowHeadParsingScope(this: *const Self) -> bool {
        (*this).type_ == kMaybeAsyncArrowParameterDeclaration
    }

    #[inline]
    pub unsafe fn IsVarDeclaration(this: *const Self) -> bool { (*this).type_ == kVarDeclaration }

    #[inline]
    pub unsafe fn AsArrowHeadParsingScope(this: *mut Self) -> *mut ArrowHeadParsingScope<Types, T> {
        this as *mut ArrowHeadParsingScope<Types, T>
    }

    #[inline]
    pub unsafe fn AsParameterDeclarationParsingScope(
        this: *mut Self,
    ) -> *mut ParameterDeclarationParsingScope<Types, T> {
        this as *mut ParameterDeclarationParsingScope<Types, T>
    }

    #[inline]
    pub unsafe fn AsVariableDeclarationParsingScope(this: *mut Self) -> *mut VariableDeclarationParsingScope<Types, T> {
        this as *mut VariableDeclarationParsingScope<Types, T>
    }

    #[inline]
    pub unsafe fn IsArrowHeadParsingScope(this: *const Self) -> bool {
        base_IsInRange_T_T_T_20_971a3(
            (*this).type_,
            kMaybeArrowParameterDeclaration,
            kMaybeAsyncArrowParameterDeclaration,
        )
    }

    #[inline]
    pub unsafe fn IsCertainlyPattern(this: *const Self) -> bool { Self::IsCertainlyDeclaration(this) }

    #[inline]
    pub unsafe fn CanBeParameterDeclaration(this: *const Self) -> bool {
        base_IsInRange_T_T_T_20_971a3((*this).type_, kMaybeArrowParameterDeclaration, kParameterDeclaration)
    }

    #[inline]
    pub unsafe fn IsCertainlyParameterDeclaration(this: *const Self) -> bool { (*this).type_ == kParameterDeclaration }
}

pub type ExpressionScope_ScopeType = u8;
/// Expression or assignment target.
pub const kExpression: ExpressionScope_ScopeType = 0;
/// Declaration or expression or assignment target.
pub const kMaybeArrowParameterDeclaration: ExpressionScope_ScopeType = 1;
pub const kMaybeAsyncArrowParameterDeclaration: ExpressionScope_ScopeType = 2;
/// Declarations.
pub const kParameterDeclaration: ExpressionScope_ScopeType = 3;
pub const kVarDeclaration: ExpressionScope_ScopeType = 4;
pub const kLexicalDeclaration: ExpressionScope_ScopeType = 5;

/// Used to unambiguously parse var, let, const declarations.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableDeclarationParsingScope<Types, T> {
    pub parser_: *mut T,
    pub parent_: *mut ExpressionScope<Types, T>,
    pub type_: ExpressionScope_ScopeType,
    pub has_possible_parameter_in_scope_chain_: bool,
    pub has_possible_arrow_parameter_in_scope_chain_: bool,
    pub mode_: VariableMode,
    pub names_: *mut ZoneList<*const AstRawString>,
    pub scope_: *mut Scope,
    pub _of: std::marker::PhantomData<Types>,
}

impl rt::Destroy for VariableDeclarationParsingScope<ParserTypes_Parser, Parser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariableDeclarationParsingScope<ParserTypes_Parser, Parser>) {
        VariableDeclarationParsingScope::<ParserTypes_Parser, Parser>::internal_dtor_e3924(this)
    }
}

impl VariableDeclarationParsingScope<ParserTypes_Parser, Parser> {
    #[inline]
    pub unsafe fn internal_dtor_e3924(this: *mut Self) {
        ExpressionScope::<ParserTypes_Parser, Parser>::internal_dtor_102c1(
            this as *mut ExpressionScope<ParserTypes_Parser, Parser>,
        );
    }

    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        parser: *mut Parser,
        mode: VariableMode,
        names: *mut ZoneList<*const AstRawString>,
    ) {
        ExpressionScope::<ParserTypes_Parser, Parser>::ctor(
            this as *mut ExpressionScope<ParserTypes_Parser, Parser>,
            parser,
            if IsLexicalVariableMode(mode) { kLexicalDeclaration } else { kVarDeclaration },
        );
        (*this).mode_ = mode;
        (*this).names_ = names;
        (*this).scope_ = ParserBase_Parser::scope(parser as *const ParserBase_Parser);
    }

    #[inline]
    pub unsafe fn internal_Declare_AstRawString_ptr_i32_b3ed5(
        this: *mut Self,
        name: *const AstRawString,
        pos: i32,
    ) -> *mut Variable {
        let kind = NORMAL_VARIABLE;
        let mut was_added = false;
        let var = Parser::DeclareVariable(
            ExpressionScope::<ParserTypes_Parser, Parser>::parser(
                this as *const ExpressionScope<ParserTypes_Parser, Parser>,
            ),
            name,
            kind,
            (*this).mode_,
            Variable::DefaultInitializationFlag((*this).mode_),
            (*this).scope_,
            &raw mut was_added,
            pos,
            kNoSourcePosition,
        );
        if was_added && Scope::num_var((*this).scope_) > kMaxNumFunctionLocals {
            ParserBase_Parser::internal_ReportMessage_MessageTemplate_1241_bfab2(
                ExpressionScope::<ParserTypes_Parser, Parser>::parser(
                    this as *const ExpressionScope<ParserTypes_Parser, Parser>,
                ) as *mut ParserBase_Parser,
                message_template::kTooManyVariables,
            );
        }
        if !(*this).names_.is_null() {
            ZoneList::<*const AstRawString>::internal_Add_T_Zone_ptr_6ae47(
                (*this).names_,
                name,
                ParserBase_Parser::zone(ExpressionScope::<ParserTypes_Parser, Parser>::parser(
                    this as *const ExpressionScope<ParserTypes_Parser, Parser>,
                ) as *const ParserBase_Parser),
            );
        }
        if ExpressionScope::<ParserTypes_Parser, Parser>::IsLexicalDeclaration(
            this as *const ExpressionScope<ParserTypes_Parser, Parser>,
        ) {
            if ParserBase_Parser::IsLet(
                ExpressionScope::<ParserTypes_Parser, Parser>::parser(
                    this as *const ExpressionScope<ParserTypes_Parser, Parser>,
                ) as *const ParserBase_Parser,
                name,
            ) {
                ParserBase_Parser::internal_ReportMessageAt_Location_MessageTemplate_1246_e3ae4(
                    ExpressionScope::<ParserTypes_Parser, Parser>::parser(
                        this as *const ExpressionScope<ParserTypes_Parser, Parser>,
                    ) as *mut ParserBase_Parser,
                    Scanner_Location::new_i32(pos, pos.wrapping_add(AstRawString::length(name))),
                    message_template::kLetInLexicalBinding,
                );
            }
        } else if ParserBase_Parser::loop_nesting_depth(ExpressionScope::<ParserTypes_Parser, Parser>::parser(
            this as *const ExpressionScope<ParserTypes_Parser, Parser>,
        ) as *const ParserBase_Parser)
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
            Variable::SetMaybeAssigned(var);
        }
        var
    }
}

impl rt::Destroy for VariableDeclarationParsingScope<ParserTypes_PreParser, PreParser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut VariableDeclarationParsingScope<ParserTypes_PreParser, PreParser>) {
        VariableDeclarationParsingScope::<ParserTypes_PreParser, PreParser>::internal_dtor_b46a7(this)
    }
}

impl VariableDeclarationParsingScope<ParserTypes_PreParser, PreParser> {
    #[inline]
    pub unsafe fn internal_dtor_b46a7(this: *mut Self) {
        ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_dtor_beba1(
            this as *mut ExpressionScope<ParserTypes_PreParser, PreParser>,
        );
    }

    #[inline]
    pub unsafe fn ctor_PreParser_ptr(
        this: *mut Self,
        parser: *mut PreParser,
        mode: VariableMode,
        names: *mut ZoneList<*const AstRawString>,
    ) {
        ExpressionScope::<ParserTypes_PreParser, PreParser>::ctor_PreParser_ptr(
            this as *mut ExpressionScope<ParserTypes_PreParser, PreParser>,
            parser,
            if IsLexicalVariableMode(mode) { kLexicalDeclaration } else { kVarDeclaration },
        );
        (*this).mode_ = mode;
        (*this).names_ = names;
        (*this).scope_ = ParserBase_PreParser::scope(parser as *const ParserBase_PreParser);
    }

    #[inline]
    pub unsafe fn internal_Declare_AstRawString_ptr_i32_771f1(
        this: *mut Self,
        name: *const AstRawString,
        pos: i32,
    ) -> *mut Variable {
        let kind = NORMAL_VARIABLE;
        let mut was_added = false;
        let var = PreParser::DeclareVariable(
            ExpressionScope::<ParserTypes_PreParser, PreParser>::parser(
                this as *const ExpressionScope<ParserTypes_PreParser, PreParser>,
            ),
            name,
            kind,
            (*this).mode_,
            Variable::DefaultInitializationFlag((*this).mode_),
            (*this).scope_,
            &raw mut was_added,
            pos,
        );
        if was_added && Scope::num_var((*this).scope_) > kMaxNumFunctionLocals {
            ParserBase_PreParser::internal_ReportMessage_MessageTemplate_1241_b27fa(
                ExpressionScope::<ParserTypes_PreParser, PreParser>::parser(
                    this as *const ExpressionScope<ParserTypes_PreParser, PreParser>,
                ) as *mut ParserBase_PreParser,
                message_template::kTooManyVariables,
            );
        }
        if !(*this).names_.is_null() {
            ZoneList::<*const AstRawString>::internal_Add_T_Zone_ptr_6ae47(
                (*this).names_,
                name,
                ParserBase_PreParser::zone(ExpressionScope::<ParserTypes_PreParser, PreParser>::parser(
                    this as *const ExpressionScope<ParserTypes_PreParser, PreParser>,
                ) as *const ParserBase_PreParser),
            );
        }
        if ExpressionScope::<ParserTypes_PreParser, PreParser>::IsLexicalDeclaration(
            this as *const ExpressionScope<ParserTypes_PreParser, PreParser>,
        ) {
            if ParserBase_PreParser::IsLet(
                ExpressionScope::<ParserTypes_PreParser, PreParser>::parser(
                    this as *const ExpressionScope<ParserTypes_PreParser, PreParser>,
                ) as *const ParserBase_PreParser,
                name,
            ) {
                ParserBase_PreParser::internal_ReportMessageAt_Location_MessageTemplate_1246_27f4e(
                    ExpressionScope::<ParserTypes_PreParser, PreParser>::parser(
                        this as *const ExpressionScope<ParserTypes_PreParser, PreParser>,
                    ) as *mut ParserBase_PreParser,
                    Scanner_Location::new_i32(pos, pos.wrapping_add(AstRawString::length(name))),
                    message_template::kLetInLexicalBinding,
                );
            }
        } else if ParserBase_PreParser::loop_nesting_depth(ExpressionScope::<ParserTypes_PreParser, PreParser>::parser(
            this as *const ExpressionScope<ParserTypes_PreParser, PreParser>,
        ) as *const ParserBase_PreParser)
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
            Variable::SetMaybeAssigned(var);
        }
        var
    }
}

/// Limit the allowed number of local variables in a function. The hard limit
/// in Ignition is 2^31-1 due to the size of register operands. We limit it to
/// a more reasonable lower up-limit.
pub const kMaxNumFunctionLocals: i32 = (1 << 23) - 1;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParameterDeclarationParsingScope<Types, T> {
    pub parser_: *mut T,
    pub parent_: *mut ExpressionScope<Types, T>,
    pub type_: ExpressionScope_ScopeType,
    pub has_possible_parameter_in_scope_chain_: bool,
    pub has_possible_arrow_parameter_in_scope_chain_: bool,
    pub duplicate_loc_: Scanner_Location,
    pub _of: std::marker::PhantomData<Types>,
}

impl rt::Destroy for ParameterDeclarationParsingScope<ParserTypes_Parser, Parser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParameterDeclarationParsingScope<ParserTypes_Parser, Parser>) {
        ParameterDeclarationParsingScope::<ParserTypes_Parser, Parser>::internal_dtor_8cbca(this)
    }
}

impl ParameterDeclarationParsingScope<ParserTypes_Parser, Parser> {
    #[inline]
    pub unsafe fn internal_dtor_8cbca(this: *mut Self) {
        ExpressionScope::<ParserTypes_Parser, Parser>::internal_dtor_102c1(
            this as *mut ExpressionScope<ParserTypes_Parser, Parser>,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, parser: *mut Parser) {
        ExpressionScope::<ParserTypes_Parser, Parser>::ctor(
            this as *mut ExpressionScope<ParserTypes_Parser, Parser>,
            parser,
            kParameterDeclaration,
        );
        (*this).duplicate_loc_ = Scanner_Location::invalid();
    }

    #[inline]
    pub unsafe fn internal_Declare_AstRawString_ptr_i32_7bfeb(
        this: *mut Self,
        name: *const AstRawString,
        pos: i32,
    ) -> *mut Variable {
        let kind = PARAMETER_VARIABLE;
        let mode = variable_mode::kVar;
        let mut was_added = false;
        let var = Parser::DeclareVariable(
            ExpressionScope::<ParserTypes_Parser, Parser>::parser(
                this as *const ExpressionScope<ParserTypes_Parser, Parser>,
            ),
            name,
            kind,
            mode,
            Variable::DefaultInitializationFlag(mode),
            ParserBase_Parser::scope(ExpressionScope::<ParserTypes_Parser, Parser>::parser(
                this as *const ExpressionScope<ParserTypes_Parser, Parser>,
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

    #[inline]
    pub unsafe fn duplicate_location(this: *const Self) -> *const Scanner_Location { &raw const (*this).duplicate_loc_ }
}

impl rt::Destroy for ParameterDeclarationParsingScope<ParserTypes_PreParser, PreParser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParameterDeclarationParsingScope<ParserTypes_PreParser, PreParser>) {
        ParameterDeclarationParsingScope::<ParserTypes_PreParser, PreParser>::internal_dtor_e1806(this)
    }
}

impl ParameterDeclarationParsingScope<ParserTypes_PreParser, PreParser> {
    #[inline]
    pub unsafe fn internal_dtor_e1806(this: *mut Self) {
        ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_dtor_beba1(
            this as *mut ExpressionScope<ParserTypes_PreParser, PreParser>,
        );
    }

    #[inline]
    pub unsafe fn ctor_PreParser_ptr(this: *mut Self, parser: *mut PreParser) {
        ExpressionScope::<ParserTypes_PreParser, PreParser>::ctor_PreParser_ptr(
            this as *mut ExpressionScope<ParserTypes_PreParser, PreParser>,
            parser,
            kParameterDeclaration,
        );
        (*this).duplicate_loc_ = Scanner_Location::invalid();
    }

    #[inline]
    pub unsafe fn internal_Declare_AstRawString_ptr_i32_58559(
        this: *mut Self,
        name: *const AstRawString,
        pos: i32,
    ) -> *mut Variable {
        let kind = PARAMETER_VARIABLE;
        let mode = variable_mode::kVar;
        let mut was_added = false;
        let var = PreParser::DeclareVariable(
            ExpressionScope::<ParserTypes_PreParser, PreParser>::parser(
                this as *const ExpressionScope<ParserTypes_PreParser, PreParser>,
            ),
            name,
            kind,
            mode,
            Variable::DefaultInitializationFlag(mode),
            ParserBase_PreParser::scope(ExpressionScope::<ParserTypes_PreParser, PreParser>::parser(
                this as *const ExpressionScope<ParserTypes_PreParser, PreParser>,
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

impl<Types: Copy, T: Copy> ParameterDeclarationParsingScope<Types, T> {
    #[inline]
    pub unsafe fn has_duplicate(this: *const Self) -> bool { (*this).duplicate_loc_.IsValid() }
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
pub struct ExpressionParsingScope<Types, T> {
    pub base: ExpressionScope<Types, T>,
    pub variable_list_: ScopedList_pair_VariableProxy_ptr_i32,
    pub messages_: [MessageTemplate; ExpressionParsingScope_ErrorNumber_kNumberOfErrors as usize],
    pub locations_: [Scanner_Location; ExpressionParsingScope_ErrorNumber_kNumberOfErrors as usize],
    pub has_async_arrow_in_scope_chain_: bool,
    pub _of: std::marker::PhantomData<Types>,
}

impl rt::Destroy for ExpressionParsingScope<ParserTypes_Parser, Parser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpressionParsingScope<ParserTypes_Parser, Parser>) {
        ExpressionParsingScope::<ParserTypes_Parser, Parser>::internal_dtor_1280a(this)
    }
}

impl rt::Destroy for ExpressionParsingScope<ParserTypes_PreParser, PreParser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ExpressionParsingScope<ParserTypes_PreParser, PreParser>) {
        ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::internal_dtor_d31f0(this)
    }
}

impl ExpressionParsingScope<ParserTypes_Parser, Parser> {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, parser: *mut Parser, type_: ExpressionScope_ScopeType) {
        ExpressionScope::<ParserTypes_Parser, Parser>::ctor(
            this as *mut ExpressionScope<ParserTypes_Parser, Parser>,
            parser,
            type_,
        );
        (*this).variable_list_ = ScopedList_pair_VariableProxy_ptr_i32::new(ParserBase_Parser::variable_buffer(
            parser as *mut ParserBase_Parser,
        ));
        rt::construct_array(
            &raw mut (*this).locations_ as *mut Scanner_Location,
            rt::len(&raw const (*this).locations_),
            |e_1| *e_1 = Scanner_Location::new(),
        );
        (*this).has_async_arrow_in_scope_chain_ = type_ == kMaybeAsyncArrowParameterDeclaration
            || (!ExpressionScope::<ParserTypes_Parser, Parser>::parent(
                this as *const ExpressionScope<ParserTypes_Parser, Parser>,
            )
            .is_null()
                && ExpressionScope::<ParserTypes_Parser, Parser>::CanBeExpression(ExpressionScope::<
                    ParserTypes_Parser,
                    Parser,
                >::parent(
                    this as *const ExpressionScope<ParserTypes_Parser, Parser>,
                ))
                && (*ExpressionScope::<ParserTypes_Parser, Parser>::AsExpressionParsingScope(ExpressionScope::<
                    ParserTypes_Parser,
                    Parser,
                >::parent(
                    this as *const ExpressionScope<ParserTypes_Parser, Parser>,
                )))
                .has_async_arrow_in_scope_chain_);
        Self::clear(this, kExpressionIndex as i32);
        Self::clear(this, kPatternIndex as i32);
    }

    #[inline]
    pub unsafe fn internal_dtor_1280a(this: *mut Self) {
        ScopedList_pair_VariableProxy_ptr_i32::internal_dtor_32a5b(&raw mut (*this).variable_list_);
        ExpressionScope::<ParserTypes_Parser, Parser>::internal_dtor_102c1(
            this as *mut ExpressionScope<ParserTypes_Parser, Parser>,
        );
    }

    #[inline]
    pub unsafe fn ValidateAndRewriteReference(
        this: *mut Self,
        expression: *mut Expression,
        beg_pos: i32,
        end_pos: i32,
    ) -> *mut Expression {
        if ParserBase_Parser::IsAssignableIdentifier(
            ExpressionScope::<ParserTypes_Parser, Parser>::parser(
                this as *const ExpressionScope<ParserTypes_Parser, Parser>,
            ) as *mut ParserBase_Parser,
            expression,
        ) {
            Self::MarkIdentifierAsAssigned(this);
            return expression;
        } else if (*expression).base.IsProperty() {
            Self::internal_ValidateExpression_35b13(this);
            return expression;
        }
        Self::internal_ValidateExpression_35b13(this);
        let early_error = false;
        ParserBase_Parser::RewriteInvalidReferenceExpression(
            ExpressionScope::<ParserTypes_Parser, Parser>::parser(
                this as *const ExpressionScope<ParserTypes_Parser, Parser>,
            ) as *mut ParserBase_Parser,
            expression,
            beg_pos,
            end_pos,
            message_template::kInvalidLhsInFor,
            early_error,
        )
    }

    #[inline]
    pub unsafe fn internal_ValidateExpression_35b13(this: *mut Self) {
        Self::internal_Validate_i32_76660(this, kExpressionIndex as i32);
    }

    #[inline]
    pub unsafe fn ValidatePattern_Expression_ptr(
        this: *mut Self,
        expression: *mut Expression,
        begin: i32,
        end: i32,
        variable_index: i32,
    ) {
        Self::internal_Validate_i32_76660(this, kPatternIndex as i32);
        if (*expression).is_parenthesized() {
            ExpressionScope::<ParserTypes_Parser, Parser>::internal_Report_Location_ref_MessageTemplate_const_694e2(
                this as *const ExpressionScope<ParserTypes_Parser, Parser>,
                Scanner_Location::new_i32(begin, end),
                message_template::kInvalidDestructuringTarget,
            );
        }
        let mut i = variable_index;
        while i < ScopedList_pair_VariableProxy_ptr_i32::length(&raw const (*this).variable_list_) {
            VariableProxy::set_is_assigned(
                (*ScopedList_pair_VariableProxy_ptr_i32::internal_at_i32_c8f19(&raw mut (*this).variable_list_, i))
                    .first,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn internal_ValidatePattern_abb38(this: *mut Self) {
        Self::internal_Validate_i32_76660(this, kPatternIndex as i32);
    }

    #[inline]
    pub unsafe fn internal_Validate_i32_76660(this: *mut Self, index: i32) {
        if !Self::is_valid(this, index) {
            Self::internal_Report_i32_const_76f8c(this, index);
        }
    }

    #[inline]
    pub unsafe fn internal_Report_i32_const_76f8c(this: *const Self, index: i32) {
        ExpressionScope::<ParserTypes_Parser, Parser>::internal_Report_Location_ref_MessageTemplate_const_694e2(
            this as *const ExpressionScope<ParserTypes_Parser, Parser>,
            *(&raw const (*this).locations_ as *const Scanner_Location).offset(index as isize),
            *(&raw const (*this).messages_ as *const MessageTemplate).offset(index as isize),
        );
    }
}

impl ExpressionParsingScope<ParserTypes_PreParser, PreParser> {
    #[inline]
    pub unsafe fn ctor_PreParser_ptr(this: *mut Self, parser: *mut PreParser, type_: ExpressionScope_ScopeType) {
        ExpressionScope::<ParserTypes_PreParser, PreParser>::ctor_PreParser_ptr(
            this as *mut ExpressionScope<ParserTypes_PreParser, PreParser>,
            parser,
            type_,
        );
        (*this).variable_list_ = ScopedList_pair_VariableProxy_ptr_i32::new(ParserBase_PreParser::variable_buffer(
            parser as *mut ParserBase_PreParser,
        ));
        rt::construct_array(
            &raw mut (*this).locations_ as *mut Scanner_Location,
            rt::len(&raw const (*this).locations_),
            |e_1| *e_1 = Scanner_Location::new(),
        );
        (*this).has_async_arrow_in_scope_chain_ = type_ == kMaybeAsyncArrowParameterDeclaration
            || (!ExpressionScope::<ParserTypes_PreParser, PreParser>::parent(
                this as *const ExpressionScope<ParserTypes_PreParser, PreParser>,
            )
            .is_null()
                && ExpressionScope::<ParserTypes_PreParser, PreParser>::CanBeExpression(ExpressionScope::<
                    ParserTypes_PreParser,
                    PreParser,
                >::parent(
                    this as *const ExpressionScope<ParserTypes_PreParser, PreParser>,
                ))
                && (*ExpressionScope::<ParserTypes_PreParser, PreParser>::AsExpressionParsingScope(
                    ExpressionScope::<ParserTypes_PreParser, PreParser>::parent(
                        this as *const ExpressionScope<ParserTypes_PreParser, PreParser>,
                    ),
                ))
                .has_async_arrow_in_scope_chain_);
        Self::clear(this, kExpressionIndex as i32);
        Self::clear(this, kPatternIndex as i32);
    }

    #[inline]
    pub unsafe fn internal_dtor_d31f0(this: *mut Self) {
        ScopedList_pair_VariableProxy_ptr_i32::internal_dtor_32a5b(&raw mut (*this).variable_list_);
        ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_dtor_beba1(
            this as *mut ExpressionScope<ParserTypes_PreParser, PreParser>,
        );
    }

    #[inline]
    pub unsafe fn ValidateAndRewriteReference_PreParserExpression(
        this: *mut Self,
        mut expression: PreParserExpression,
        beg_pos: i32,
        end_pos: i32,
    ) -> PreParserExpression {
        if ParserBase_PreParser::IsAssignableIdentifier_PreParserExpression(
            ExpressionScope::<ParserTypes_PreParser, PreParser>::parser(
                this as *const ExpressionScope<ParserTypes_PreParser, PreParser>,
            ) as *mut ParserBase_PreParser,
            expression,
        ) {
            Self::MarkIdentifierAsAssigned(this);
            return expression;
        } else if (*PreParserExpression::op_arrow(&raw mut expression)).IsProperty() {
            Self::internal_ValidateExpression_0b30a(this);
            return expression;
        }
        Self::internal_ValidateExpression_0b30a(this);
        let early_error = false;
        ParserBase_PreParser::RewriteInvalidReferenceExpression_PreParserExpression(
            ExpressionScope::<ParserTypes_PreParser, PreParser>::parser(
                this as *const ExpressionScope<ParserTypes_PreParser, PreParser>,
            ) as *mut ParserBase_PreParser,
            expression,
            beg_pos,
            end_pos,
            message_template::kInvalidLhsInFor,
            early_error,
        )
    }

    #[inline]
    pub unsafe fn internal_ValidateExpression_0b30a(this: *mut Self) {
        Self::internal_Validate_i32_af8c7(this, kExpressionIndex as i32);
    }

    #[inline]
    pub unsafe fn ValidatePattern_PreParserExpression(
        this: *mut Self,
        mut expression: PreParserExpression,
        begin: i32,
        end: i32,
        variable_index: i32,
    ) {
        Self::internal_Validate_i32_af8c7(this, kPatternIndex as i32);
        if (*PreParserExpression::op_arrow(&raw mut expression)).is_parenthesized() {
            ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_Report_Location_ref_MessageTemplate_const_1beae(this as *const ExpressionScope<ParserTypes_PreParser, PreParser>, Scanner_Location::new_i32(begin, end), message_template::kInvalidDestructuringTarget);
        }
        let mut i = variable_index;
        while i < ScopedList_pair_VariableProxy_ptr_i32::length(&raw const (*this).variable_list_) {
            VariableProxy::set_is_assigned(
                (*ScopedList_pair_VariableProxy_ptr_i32::internal_at_i32_c8f19(&raw mut (*this).variable_list_, i))
                    .first,
            );
            i = i.wrapping_add(1);
        }
    }

    #[inline]
    pub unsafe fn internal_ValidatePattern_9c3f8(this: *mut Self) {
        Self::internal_Validate_i32_af8c7(this, kPatternIndex as i32);
    }

    #[inline]
    pub unsafe fn internal_Validate_i32_af8c7(this: *mut Self, index: i32) {
        if !Self::is_valid(this, index) {
            Self::internal_Report_i32_const_a42c9(this, index);
        }
    }

    #[inline]
    pub unsafe fn internal_Report_i32_const_a42c9(this: *const Self, index: i32) {
        ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_Report_Location_ref_MessageTemplate_const_1beae(
            this as *const ExpressionScope<ParserTypes_PreParser, PreParser>,
            *(&raw const (*this).locations_ as *const Scanner_Location).offset(index as isize),
            *(&raw const (*this).messages_ as *const MessageTemplate).offset(index as isize),
        );
    }
}

impl<Types: Copy, T: Copy> ExpressionParsingScope<Types, T> {
    #[inline]
    pub unsafe fn RecordAsyncArrowParametersError(
        this: *mut Self,
        loc: *const Scanner_Location,
        message: MessageTemplate,
    ) {
        let mut scope = this as *mut ExpressionScope<Types, T>;
        while !scope.is_null() {
            if !ExpressionScope::<Types, T>::CanBeExpression(scope)
                || !(*ExpressionScope::<Types, T>::AsExpressionParsingScope(scope)).has_async_arrow_in_scope_chain_
            {
                break;
            }
            if (*scope).type_ == kMaybeAsyncArrowParameterDeclaration {
                ArrowHeadParsingScope::<Types, T>::RecordDeclarationError(
                    ExpressionScope::<Types, T>::AsArrowHeadParsingScope(scope),
                    loc,
                    message,
                );
            }
            scope = ExpressionScope::<Types, T>::parent(scope);
        }
    }

    #[inline]
    pub unsafe fn RecordExpressionError(this: *mut Self, loc: *const Scanner_Location, message: MessageTemplate) {
        Self::Record(this, kExpressionIndex as i32, loc, message);
    }

    #[inline]
    pub unsafe fn RecordPatternError(this: *mut Self, loc: *const Scanner_Location, message: MessageTemplate) {
        Self::Record(this, kPatternIndex as i32, loc, message);
    }

    #[inline]
    pub unsafe fn DiscardVariablesSince<U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self, variable_index: i32) {
        if ExpressionScope::<Types, T>::CanBeDeclaration(this as *const ExpressionScope<Types, T>) {
            let mut i = variable_index;
            while i < ScopedList_pair_VariableProxy_ptr_i32::length(&raw const (*this).variable_list_) {
                Scope::AddUnresolved(
                    ParserBase::<T, U, V, Types, W, X>::scope(ExpressionScope::<Types, T>::parser(
                        this as *const ExpressionScope<Types, T>,
                    )
                        as *const ParserBase<T, U, V, Types, W, X>),
                    (*ScopedList_pair_VariableProxy_ptr_i32::internal_at_i32_c8f19(&raw mut (*this).variable_list_, i))
                        .first,
                );
                i = i.wrapping_add(1);
            }
        }
        ScopedList_pair_VariableProxy_ptr_i32::internal_Rewind_i32_612ed(
            &raw mut (*this).variable_list_,
            variable_index,
        );
    }

    #[inline]
    pub unsafe fn ClearExpressionError(this: *mut Self) { Self::clear(this, kExpressionIndex as i32); }

    #[inline]
    pub unsafe fn ClearPatternError(this: *mut Self) { Self::clear(this, kPatternIndex as i32); }

    #[inline]
    pub unsafe fn TrackVariable<U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self, variable: *mut VariableProxy) {
        if !ExpressionScope::<Types, T>::CanBeDeclaration(this as *const ExpressionScope<Types, T>) {
            Scope::AddUnresolved(
                ParserBase::<T, U, V, Types, W, X>::scope(ExpressionScope::<Types, T>::parser(
                    this as *const ExpressionScope<Types, T>,
                ) as *const ParserBase<T, U, V, Types, W, X>),
                variable,
            );
        }
        ScopedList_pair_VariableProxy_ptr_i32::Add_pair_VariableProxy_ptr_i32_ref(
            &raw mut (*this).variable_list_,
            pair::<*mut VariableProxy, i32>::__Cr_new_T_T_155_a811d(variable, kNoSourcePosition),
        );
    }

    #[inline]
    pub unsafe fn RemoveAsyncKeyword<U: Copy, V: Copy, W: Copy, X: Copy>(this: *mut Self) {
        let proxy = (*ScopedList_pair_VariableProxy_ptr_i32::internal_at_i32_c8f19(
            &raw mut (*this).variable_list_,
            ScopedList_pair_VariableProxy_ptr_i32::length(&raw const (*this).variable_list_).wrapping_sub(1),
        ))
        .first;
        if !ExpressionScope::<Types, T>::CanBeDeclaration(this as *const ExpressionScope<Types, T>) {
            Scope::DeleteUnresolved(
                ParserBase::<T, U, V, Types, W, X>::scope(ExpressionScope::<Types, T>::parser(
                    this as *const ExpressionScope<Types, T>,
                ) as *const ParserBase<T, U, V, Types, W, X>),
                proxy,
            );
        }
        ScopedList_pair_VariableProxy_ptr_i32::DropLast(&raw mut (*this).variable_list_);
    }

    #[inline]
    pub unsafe fn MarkIdentifierAsAssigned(this: *mut Self) {
        // It's possible we're parsing a syntax error. In that case it's not
        // guaranteed that there's a variable in the list.
        if ScopedList_pair_VariableProxy_ptr_i32::length(&raw const (*this).variable_list_) == 0 {
            return;
        }
        VariableProxy::set_is_assigned(
            (*ScopedList_pair_VariableProxy_ptr_i32::internal_at_i32_c8f19(
                &raw mut (*this).variable_list_,
                ScopedList_pair_VariableProxy_ptr_i32::length(&raw const (*this).variable_list_).wrapping_sub(1),
            ))
            .first,
        );
    }

    #[inline]
    pub unsafe fn SetInitializers(this: *mut Self, first_variable_index: i32, position: i32) -> i32 {
        let len = ScopedList_pair_VariableProxy_ptr_i32::length(&raw const (*this).variable_list_);
        if len == 0 {
            return 0;
        }
        let end = len.wrapping_sub(1);
        let mut i = end;
        while i >= first_variable_index
            && (*ScopedList_pair_VariableProxy_ptr_i32::internal_at_i32_c8f19(&raw mut (*this).variable_list_, i))
                .second
                == kNoSourcePosition
        {
            (*ScopedList_pair_VariableProxy_ptr_i32::internal_at_i32_c8f19(&raw mut (*this).variable_list_, i))
                .second = position;
            i = i.wrapping_sub(1);
        }
        len
    }

    #[inline]
    pub unsafe fn variable_list(this: *mut Self) -> *mut ScopedList_pair_VariableProxy_ptr_i32 {
        &raw mut (*this).variable_list_
    }

    #[inline]
    pub unsafe fn clear(this: *mut Self, index: i32) {
        *(&raw mut (*this).messages_ as *mut MessageTemplate).offset(index as isize) = message_template::kNone;
        *(&raw mut (*this).locations_ as *mut Scanner_Location).offset(index as isize) = Scanner_Location::invalid();
    }

    #[inline]
    pub unsafe fn is_valid(this: *const Self, index: i32) -> bool {
        !(*(&raw const (*this).locations_ as *const Scanner_Location).offset(index as isize)).IsValid()
    }

    #[inline]
    pub unsafe fn Record(this: *mut Self, index: i32, loc: *const Scanner_Location, message: MessageTemplate) {
        if !Self::is_valid(this, index) {
            return;
        }
        *(&raw mut (*this).messages_ as *mut MessageTemplate).offset(index as isize) = message;
        *(&raw mut (*this).locations_ as *mut Scanner_Location).offset(index as isize) = *loc;
    }
}

pub type ExpressionParsingScope_ErrorNumber = u8;
pub const kExpressionIndex: ExpressionParsingScope_ErrorNumber = 0;
pub const kPatternIndex: ExpressionParsingScope_ErrorNumber = 1;
pub const ExpressionParsingScope_ErrorNumber_kNumberOfErrors: ExpressionParsingScope_ErrorNumber = 2;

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
pub struct AccumulationScope<Types, T> {
    pub scope_: *mut ExpressionParsingScope<Types, T>,
    pub messages_: [MessageTemplate; 2],
    pub locations_: [Scanner_Location; 2],
    pub _of: std::marker::PhantomData<Types>,
}

impl<Types: Copy, T: Copy> rt::Destroy for AccumulationScope<Types, T> {
    #[inline(always)]
    unsafe fn destroy(this: *mut AccumulationScope<Types, T>) { AccumulationScope::<Types, T>::dtor(this) }
}

pub const internal_kNumberOfErrors: i32 = ExpressionParsingScope_ErrorNumber_kNumberOfErrors as i32;

impl<Types: Copy, T: Copy> AccumulationScope<Types, T> {
    #[inline]
    pub unsafe fn new(scope: *mut ExpressionScope<Types, T>) -> Self {
        let mut this = Self {
            scope_: std::ptr::null_mut::<ExpressionParsingScope<Types, T>>(),
            messages_: rt::room!([MessageTemplate; 2]),
            locations_: {
                let mut v_1 = rt::room!([Scanner_Location; 2]);
                rt::construct_array(&raw mut v_1 as *mut Scanner_Location, rt::len(&raw const v_1), |e_2| {
                    *e_2 = Scanner_Location::new()
                });
                v_1
            },
            _of: std::marker::PhantomData,
        };
        if !ExpressionScope::<Types, T>::CanBeExpression(scope) {
            return this;
        }
        this.scope_ = ExpressionScope::<Types, T>::AsExpressionParsingScope(scope);
        for i in 0..internal_kNumberOfErrors {
            Self::copy(&raw mut this, i);
            ExpressionParsingScope::<Types, T>::clear(this.scope_, i);
        }
        this
    }

    /// Merge errors from the underlying ExpressionParsingScope into this scope.
    /// Only keeps the first error across all accumulate calls, and removes the
    /// error from the underlying scope.
    #[inline]
    pub unsafe fn Accumulate(this: *mut Self) {
        if (*this).scope_.is_null() {
            return;
        }
        for i in 0..internal_kNumberOfErrors {
            if !(*(&raw mut (*this).locations_ as *mut Scanner_Location).offset(i as isize)).IsValid() {
                Self::copy(this, i);
            }
            ExpressionParsingScope::<Types, T>::clear((*this).scope_, i);
        }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if (*this).scope_.is_null() {
            return;
        }
        Self::Accumulate(this);
        for i in 0..internal_kNumberOfErrors {
            Self::copy_back(this, i);
        }
    }

    #[inline]
    pub unsafe fn copy(this: *mut Self, entry: i32) {
        *(&raw mut (*this).messages_ as *mut MessageTemplate).offset(entry as isize) =
            *(&raw mut (*(*this).scope_).messages_ as *mut MessageTemplate).offset(entry as isize);
        *(&raw mut (*this).locations_ as *mut Scanner_Location).offset(entry as isize) =
            *(&raw mut (*(*this).scope_).locations_ as *mut Scanner_Location).offset(entry as isize);
    }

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

    #[inline]
    pub unsafe fn clear(this: *mut Self, entry: i32) {
        *(&raw mut (*this).messages_ as *mut MessageTemplate).offset(entry as isize) = message_template::kNone;
        *(&raw mut (*this).locations_ as *mut Scanner_Location).offset(entry as isize) = Scanner_Location::invalid();
    }
}

impl AccumulationScope<ParserTypes_Parser, Parser> {
    /// This is called instead of Accumulate in case the parsed member is already
    /// known to be an expression. In that case we don't need to accumulate the
    /// expression but rather validate it immediately. We also ignore the pattern
    /// error since the parsed member is known to not be a pattern. This is
    /// necessary for "{x:1}.y" parsed as part of an assignment pattern. {x:1} will
    /// record a pattern error, but "{x:1}.y" is actually a valid as part of an
    /// assignment pattern since it's a property access.
    #[inline]
    pub unsafe fn internal_ValidateExpression_b8563(this: *mut Self) {
        if (*this).scope_.is_null() {
            return;
        }
        ExpressionParsingScope::<ParserTypes_Parser, Parser>::internal_ValidateExpression_35b13((*this).scope_);
        ExpressionParsingScope::<ParserTypes_Parser, Parser>::clear((*this).scope_, kPatternIndex as i32);
    }

    #[inline]
    pub unsafe fn internal_ValidateDeclaration_64abc(this: *mut Self) {
        if (*this).scope_.is_null() {
            return;
        }
        if !ExpressionScope::<ParserTypes_Parser, Parser>::IsArrowHeadParsingScope(
            (*this).scope_ as *const ExpressionScope<ParserTypes_Parser, Parser>,
        ) {
            Self::internal_ValidateExpression_b8563(this);
            return;
        }
        Self::Accumulate(this);
        Self::copy_back(this, kPatternIndex as i32);
        ArrowHeadParsingScope::<ParserTypes_Parser, Parser>::internal_ValidateDeclaration_8d494(
            ExpressionScope::<ParserTypes_Parser, Parser>::AsArrowHeadParsingScope(
                (*this).scope_ as *mut ExpressionScope<ParserTypes_Parser, Parser>,
            ),
        );
        ExpressionParsingScope::<ParserTypes_Parser, Parser>::clear((*this).scope_, kPatternIndex as i32);
        Self::clear(this, kExpressionIndex as i32);
        Self::clear(this, kPatternIndex as i32);
    }
}

impl AccumulationScope<ParserTypes_PreParser, PreParser> {
    #[inline]
    pub unsafe fn internal_ValidateExpression_b4c90(this: *mut Self) {
        if (*this).scope_.is_null() {
            return;
        }
        ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::internal_ValidateExpression_0b30a((*this).scope_);
        ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::clear((*this).scope_, kPatternIndex as i32);
    }

    #[inline]
    pub unsafe fn internal_ValidateDeclaration_a102a(this: *mut Self) {
        if (*this).scope_.is_null() {
            return;
        }
        if !ExpressionScope::<ParserTypes_PreParser, PreParser>::IsArrowHeadParsingScope(
            (*this).scope_ as *const ExpressionScope<ParserTypes_PreParser, PreParser>,
        ) {
            Self::internal_ValidateExpression_b4c90(this);
            return;
        }
        Self::Accumulate(this);
        Self::copy_back(this, kPatternIndex as i32);
        ArrowHeadParsingScope::<ParserTypes_PreParser, PreParser>::internal_ValidateDeclaration_8afcd(
            ExpressionScope::<ParserTypes_PreParser, PreParser>::AsArrowHeadParsingScope(
                (*this).scope_ as *mut ExpressionScope<ParserTypes_PreParser, PreParser>,
            ),
        );
        ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::clear((*this).scope_, kPatternIndex as i32);
        Self::clear(this, kExpressionIndex as i32);
        Self::clear(this, kPatternIndex as i32);
    }
}

/// The head of an arrow function is ambiguous between expression, assignment
/// pattern and declaration. This keeps track of the additional declaration
/// error and allows the scope to be validated as a declaration rather than an
/// expression or a pattern.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrowHeadParsingScope<Types, T> {
    pub base: ExpressionScope<Types, T>,
    pub variable_list_: ScopedList_pair_VariableProxy_ptr_i32,
    pub messages_: [MessageTemplate; ExpressionParsingScope_ErrorNumber_kNumberOfErrors as usize],
    pub locations_: [Scanner_Location; ExpressionParsingScope_ErrorNumber_kNumberOfErrors as usize],
    pub has_async_arrow_in_scope_chain_: bool,
    pub declaration_error_location: Scanner_Location,
    pub declaration_error_message: MessageTemplate,
    pub function_literal_id_: i32,
    pub has_simple_parameter_list_: bool,
    pub uses_this_: bool,
    pub allow_reindex_scope_: AllowReindexScope,
    pub _of: std::marker::PhantomData<Types>,
}

impl rt::Destroy for ArrowHeadParsingScope<ParserTypes_Parser, Parser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrowHeadParsingScope<ParserTypes_Parser, Parser>) {
        ArrowHeadParsingScope::<ParserTypes_Parser, Parser>::internal_dtor_8504b(this)
    }
}

impl ArrowHeadParsingScope<ParserTypes_Parser, Parser> {
    #[inline]
    pub unsafe fn internal_dtor_8504b(this: *mut Self) {
        AllowReindexScope::dtor(&raw mut (*this).allow_reindex_scope_);
        ExpressionParsingScope::<ParserTypes_Parser, Parser>::internal_dtor_1280a(
            this as *mut ExpressionParsingScope<ParserTypes_Parser, Parser>,
        );
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, parser: *mut Parser, kind: FunctionKind, function_literal_id: i32) {
        ExpressionParsingScope::<ParserTypes_Parser, Parser>::ctor(
            this as *mut ExpressionParsingScope<ParserTypes_Parser, Parser>,
            parser,
            if kind == function_kind::kArrowFunction {
                kMaybeArrowParameterDeclaration
            } else {
                kMaybeAsyncArrowParameterDeclaration
            },
        );
        (*this).declaration_error_location = Scanner_Location::invalid();
        (*this).declaration_error_message = message_template::kNone;
        (*this).function_literal_id_ = function_literal_id;
        (*this).has_simple_parameter_list_ = true;
        (*this).uses_this_ = false;
        (*this).allow_reindex_scope_ = AllowReindexScope::new(&raw mut (*parser).base.max_drift_);
        // clear last next_arrow_function_info tracked strict parameters error.
        ParserBase_NextArrowFunctionInfo::<Parser>::ClearStrictParameterError(
            &raw mut (*parser).base.next_arrow_function_info_,
        );
    }

    #[inline]
    pub unsafe fn internal_ValidateExpression_22840(this: *mut Self) {
        // Turns out this is not an arrow head. Clear any possible tracked strict
        // parameter errors, and reinterpret tracked variables as unresolved
        // references.
        ParserBase_NextArrowFunctionInfo::<Parser>::ClearStrictParameterError(
            &raw mut (*ExpressionScope::<ParserTypes_Parser, Parser>::parser(
                this as *const ExpressionScope<ParserTypes_Parser, Parser>,
            ))
            .base
            .next_arrow_function_info_,
        );
        ExpressionParsingScope::<ParserTypes_Parser, Parser>::internal_ValidateExpression_35b13(
            this as *mut ExpressionParsingScope<ParserTypes_Parser, Parser>,
        );
        ExpressionScope::<ParserTypes_Parser, Parser>::MergeVariableList::<
            FuncNameInferrer,
            AstNodeFactory,
            ParserFormalParameters,
            *mut BreakableStatement,
        >(
            ExpressionScope::<ParserTypes_Parser, Parser>::parent(
                this as *const ExpressionScope<ParserTypes_Parser, Parser>,
            ),
            ExpressionParsingScope::<ParserTypes_Parser, Parser>::variable_list(
                this as *mut ExpressionParsingScope<ParserTypes_Parser, Parser>,
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_ValidateDeclaration_8d494(this: *mut Self) {
        if (*this).declaration_error_location.IsValid() {
            ExpressionScope::<ParserTypes_Parser, Parser>::internal_Report_Location_ref_MessageTemplate_const_694e2(
                this as *const ExpressionScope<ParserTypes_Parser, Parser>,
                (*this).declaration_error_location,
                (*this).declaration_error_message,
            );
        }
        ExpressionParsingScope::<ParserTypes_Parser, Parser>::internal_ValidatePattern_abb38(
            this as *mut ExpressionParsingScope<ParserTypes_Parser, Parser>,
        );
    }

    #[inline]
    pub unsafe fn internal_ValidateAndCreateScope_dd8ee(this: *mut Self) -> *mut DeclarationScope {
        let result = ParserBase_Parser::NewFunctionScope(
            ExpressionScope::<ParserTypes_Parser, Parser>::parser(
                this as *const ExpressionScope<ParserTypes_Parser, Parser>,
            ) as *const ParserBase_Parser,
            Self::kind(this),
            std::ptr::null_mut::<Zone>(),
        );
        Self::internal_ValidateDeclaration_8d494(this);
        if ExpressionScope::<ParserTypes_Parser, Parser>::has_error::<
            FuncNameInferrer,
            AstNodeFactory,
            ParserFormalParameters,
            *mut BreakableStatement,
        >(this as *const ExpressionScope<ParserTypes_Parser, Parser>)
        {
            return result;
        }
        if !(*this).has_simple_parameter_list_ {
            DeclarationScope::SetHasNonSimpleParameters(result);
        }
        let kind = PARAMETER_VARIABLE;
        let mode: VariableMode =
            if (*this).has_simple_parameter_list_ { variable_mode::kVar } else { variable_mode::kLet };
        let range_1 = ExpressionParsingScope::<ParserTypes_Parser, Parser>::variable_list(
            this as *mut ExpressionParsingScope<ParserTypes_Parser, Parser>,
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
                ExpressionScope::<ParserTypes_Parser, Parser>::parser(
                    this as *const ExpressionScope<ParserTypes_Parser, Parser>,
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
                ExpressionScope::<ParserTypes_Parser, Parser>::internal_Report_Location_ref_MessageTemplate_const_694e2(
                    this as *const ExpressionScope<ParserTypes_Parser, Parser>,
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

impl rt::Destroy for ArrowHeadParsingScope<ParserTypes_PreParser, PreParser> {
    #[inline(always)]
    unsafe fn destroy(this: *mut ArrowHeadParsingScope<ParserTypes_PreParser, PreParser>) {
        ArrowHeadParsingScope::<ParserTypes_PreParser, PreParser>::internal_dtor_bd46b(this)
    }
}

impl ArrowHeadParsingScope<ParserTypes_PreParser, PreParser> {
    #[inline]
    pub unsafe fn internal_dtor_bd46b(this: *mut Self) {
        AllowReindexScope::dtor(&raw mut (*this).allow_reindex_scope_);
        ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::internal_dtor_d31f0(
            this as *mut ExpressionParsingScope<ParserTypes_PreParser, PreParser>,
        );
    }

    #[inline]
    pub unsafe fn ctor_PreParser_ptr(
        this: *mut Self,
        parser: *mut PreParser,
        kind: FunctionKind,
        function_literal_id: i32,
    ) {
        ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::ctor_PreParser_ptr(
            this as *mut ExpressionParsingScope<ParserTypes_PreParser, PreParser>,
            parser,
            if kind == function_kind::kArrowFunction {
                kMaybeArrowParameterDeclaration
            } else {
                kMaybeAsyncArrowParameterDeclaration
            },
        );
        (*this).declaration_error_location = Scanner_Location::invalid();
        (*this).declaration_error_message = message_template::kNone;
        (*this).function_literal_id_ = function_literal_id;
        (*this).has_simple_parameter_list_ = true;
        (*this).uses_this_ = false;
        (*this).allow_reindex_scope_ = AllowReindexScope::new(&raw mut (*parser).base.max_drift_);
        // clear last next_arrow_function_info tracked strict parameters error.
        ParserBase_NextArrowFunctionInfo::<PreParser>::ClearStrictParameterError(
            &raw mut (*parser).base.next_arrow_function_info_,
        );
    }

    #[inline]
    pub unsafe fn internal_ValidateExpression_3beac(this: *mut Self) {
        // Turns out this is not an arrow head. Clear any possible tracked strict
        // parameter errors, and reinterpret tracked variables as unresolved
        // references.
        ParserBase_NextArrowFunctionInfo::<PreParser>::ClearStrictParameterError(
            &raw mut (*ExpressionScope::<ParserTypes_PreParser, PreParser>::parser(
                this as *const ExpressionScope<ParserTypes_PreParser, PreParser>,
            ))
            .base
            .next_arrow_function_info_,
        );
        ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::internal_ValidateExpression_0b30a(
            this as *mut ExpressionParsingScope<ParserTypes_PreParser, PreParser>,
        );
        ExpressionScope::<ParserTypes_PreParser, PreParser>::MergeVariableList::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            PreParserFormalParameters,
            PreParserStatement,
        >(
            ExpressionScope::<ParserTypes_PreParser, PreParser>::parent(
                this as *const ExpressionScope<ParserTypes_PreParser, PreParser>,
            ),
            ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::variable_list(
                this as *mut ExpressionParsingScope<ParserTypes_PreParser, PreParser>,
            ),
        );
    }

    #[inline]
    pub unsafe fn internal_ValidateDeclaration_8afcd(this: *mut Self) {
        if (*this).declaration_error_location.IsValid() {
            ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_Report_Location_ref_MessageTemplate_const_1beae(this as *const ExpressionScope<ParserTypes_PreParser, PreParser>, (*this).declaration_error_location, (*this).declaration_error_message);
        }
        ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::internal_ValidatePattern_9c3f8(
            this as *mut ExpressionParsingScope<ParserTypes_PreParser, PreParser>,
        );
    }

    #[inline]
    pub unsafe fn internal_ValidateAndCreateScope_7f2f7(this: *mut Self) -> *mut DeclarationScope {
        let result = ParserBase_PreParser::NewFunctionScope(
            ExpressionScope::<ParserTypes_PreParser, PreParser>::parser(
                this as *const ExpressionScope<ParserTypes_PreParser, PreParser>,
            ) as *const ParserBase_PreParser,
            Self::kind(this),
            std::ptr::null_mut::<Zone>(),
        );
        Self::internal_ValidateDeclaration_8afcd(this);
        if ExpressionScope::<ParserTypes_PreParser, PreParser>::has_error::<
            PreParserFuncNameInferrer,
            PreParserFactory,
            PreParserFormalParameters,
            PreParserStatement,
        >(this as *const ExpressionScope<ParserTypes_PreParser, PreParser>)
        {
            return result;
        }
        if !(*this).has_simple_parameter_list_ {
            DeclarationScope::SetHasNonSimpleParameters(result);
        }
        let kind = PARAMETER_VARIABLE;
        let mode: VariableMode =
            if (*this).has_simple_parameter_list_ { variable_mode::kVar } else { variable_mode::kLet };
        let range_1 = ExpressionParsingScope::<ParserTypes_PreParser, PreParser>::variable_list(
            this as *mut ExpressionParsingScope<ParserTypes_PreParser, PreParser>,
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
                ExpressionScope::<ParserTypes_PreParser, PreParser>::parser(
                    this as *const ExpressionScope<ParserTypes_PreParser, PreParser>,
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
                ExpressionScope::<ParserTypes_PreParser, PreParser>::internal_Report_Location_ref_MessageTemplate_const_1beae(this as *const ExpressionScope<ParserTypes_PreParser, PreParser>, VariableProxy::location(proxy), message_template::kParamDupe);
            }
        }
        if (*this).uses_this_ {
            DeclarationScope::UsesThis(result);
        }
        result
    }
}

impl<Types: Copy, T: Copy> ArrowHeadParsingScope<Types, T> {
    #[inline]
    pub unsafe fn RecordDeclarationError(this: *mut Self, loc: *const Scanner_Location, message: MessageTemplate) {
        if (*this).declaration_error_location.IsValid() {
            return;
        }
        (*this).declaration_error_location = *loc;
        (*this).declaration_error_message = message;
    }

    #[inline]
    pub unsafe fn RecordNonSimpleParameter(this: *mut Self) { (*this).has_simple_parameter_list_ = false; }

    #[inline]
    pub unsafe fn RecordThisUse(this: *mut Self) { (*this).uses_this_ = true; }

    #[inline]
    pub unsafe fn function_literal_id(this: *const Self) -> i32 { (*this).function_literal_id_ }

    #[inline]
    pub unsafe fn kind(this: *const Self) -> FunctionKind {
        if ExpressionScope::<Types, T>::IsAsyncArrowHeadParsingScope(this as *const ExpressionScope<Types, T>) {
            function_kind::kAsyncArrowFunction
        } else {
            function_kind::kArrowFunction
        }
    }
}

// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/prettyprinter.cc, src/ast/prettyprinter.h

use crate::include::v8_callbacks::module_import_phase;
use crate::include::v8_regexp::RegExp;
use crate::include::v8_source_location::SourceLocation;
use crate::src::ast::ast::{
    ArrayLiteral, Assignment, AstNode, AstVisitor_CallPrinter, AutoAccessorGetterBody, AutoAccessorSetterBody, Await,
    BinaryOperation, Block, BreakStatement, Call, CallBase, CallNew, CallRuntime, CaseClause, ClassLiteral,
    ClassLiteralStaticElement, CompareOperation, CompoundAssignment, Conditional, ConditionalChain, ContinueStatement,
    CountOperation, DebuggerStatement, DoWhileStatement, EmptyParentheses, EmptyStatement, Expression,
    ExpressionStatement, ForEachStatement, ForInStatement, ForOfStatement, ForStatement, FunctionDeclaration,
    FunctionLiteral, GetTemplateObject, IfStatement, ImportCallExpression, InitializeClassMembersStatement,
    InitializeClassStaticElementsStatement, Literal, NaryOperation, NativeFunctionLiteral, ObjectLiteral,
    ObjectLiteralProperty, OptionalChain, Property, RegExpLiteral, ReturnStatement, SloppyBlockFunctionStatement,
    Spread, SuperCallForwardArgs, SuperCallReference, SuperPropertyReference, SwitchStatement, TemplateLiteral,
    ThisExpression, Throw, TryCatchStatement, TryFinallyStatement, UnaryOperation, VariableDeclaration, VariableProxy,
    WhileStatement, WithStatement, Yield, YieldStar, iterator_type,
};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::kThrowOnError;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::handles::handles::{DirectHandle_Object, DirectHandle_String_, direct_handle_Union_String__Undefined};
use crate::src::heap::factory_base::{FactoryBase_Factory, number_cache_mode};
use crate::src::objects::casting::{Cast_String__Object_DirectHandle, Cast_Symbol_Object_DirectHandle};
use crate::src::objects::function_kind::{FunctionKind, IsAsyncFunction, function_kind};
use crate::src::objects::heap_object::{IsInternalizedString, IsString, IsSymbol};
use crate::src::objects::name::Symbol;
use crate::src::objects::object_predicates::IsNumber;
use crate::src::objects::oddball_predicates::{IsAnyHole, IsFalse, IsNull, IsTrue, IsUndefined};
use crate::src::parsing::token::{Token, Token_Value};
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::utils::utils::GetCurrentStackPosition;
use crate::src::zone::zone_list::{
    ZoneList_CaseClause_ptr, ZoneList_ClassLiteralProperty_ptr, ZoneList_ClassLiteralStaticElement_ptr,
    ZoneList_Expression_ptr, ZoneList_ObjectLiteralProperty_ptr, ZoneList_Statement_ptr,
};

impl CallPrinter {
    pub unsafe fn ctor(
        this: *mut Self,
        isolate: *mut Isolate,
        is_user_js: bool,
        error_in_spread_args: CallPrinter_SpreadErrorInArgsHint,
    ) {
        IncrementalStringBuilder::ctor(&raw mut (*this).builder_, isolate);
        (*this).isolate_ = isolate;
        (*this).position_ = 0;
        (*this).num_prints_ = 0;
        (*this).found_ = false;
        (*this).done_ = false;
        (*this).is_call_error_ = false;
        (*this).is_iterator_error_ = false;
        (*this).is_async_iterator_error_ = false;
        (*this).destructuring_prop_ = std::ptr::null_mut::<ObjectLiteralProperty>();
        (*this).destructuring_assignment_ = std::ptr::null_mut::<Assignment>();
        (*this).is_user_js_ = is_user_js;
        (*this).error_in_spread_args_ = error_in_spread_args;
        (*this).spread_arg_ = std::ptr::null_mut::<Expression>();
        (*this).function_kind_ = function_kind::kNormalFunction;
        Self::InitializeAstVisitor(this, isolate);
    }

    pub unsafe fn dtor(this: *mut Self) {}

    pub unsafe fn GetErrorHint(this: *const Self) -> CallPrinter_ErrorHint {
        if (*this).is_call_error_ {
            if (*this).is_iterator_error_ {
                return call_printer_error_hint::kCallAndNormalIterator;
            }
            if (*this).is_async_iterator_error_ {
                return call_printer_error_hint::kCallAndAsyncIterator;
            }
        } else {
            if (*this).is_iterator_error_ {
                return call_printer_error_hint::kNormalIterator;
            }
            if (*this).is_async_iterator_error_ {
                return call_printer_error_hint::kAsyncIterator;
            }
        }
        call_printer_error_hint::kNone
    }

    pub unsafe fn Print_FunctionLiteral_ptr(
        this: *mut Self,
        program: *mut FunctionLiteral,
        position: i32,
    ) -> DirectHandle_String_ {
        (*this).num_prints_ = 0;
        (*this).position_ = position;
        Self::Find(this, program as *mut AstNode, false);
        IncrementalStringBuilder::Finish(&raw mut (*this).builder_, kThrowOnError).ToHandleChecked()
    }

    pub unsafe fn Find(this: *mut Self, node: *mut AstNode, print: bool) {
        if (*this).found_ {
            if print {
                let prev_num_prints = (*this).num_prints_;
                Self::Visit(this, node);
                if prev_num_prints != (*this).num_prints_ {
                    return;
                }
            }
            Self::Print_i8_ptr(this, c"(intermediate value)".as_ptr());
        } else {
            Self::Visit(this, node);
        }
    }

    pub unsafe fn ShouldPrint(this: *mut Self) -> bool { (*this).found_ && !(*this).done_ }

    pub unsafe fn Print(this: *mut Self, c: i8) {
        if !Self::ShouldPrint(this) {
            return;
        }
        (*this).num_prints_ = (*this).num_prints_.wrapping_add(1);
        IncrementalStringBuilder::AppendCharacter(&raw mut (*this).builder_, c as u8);
    }

    pub unsafe fn Print_i8_ptr(this: *mut Self, str_: *const i8) {
        if !Self::ShouldPrint(this) {
            return;
        }
        (*this).num_prints_ = (*this).num_prints_.wrapping_add(1);
        IncrementalStringBuilder::AppendCString_i8(&raw mut (*this).builder_, str_);
    }

    pub unsafe fn Print_DirectHandle_String_(this: *mut Self, str_: DirectHandle_String_) {
        if !Self::ShouldPrint(this) {
            return;
        }
        (*this).num_prints_ = (*this).num_prints_.wrapping_add(1);
        IncrementalStringBuilder::AppendString_DirectHandle_String_(&raw mut (*this).builder_, str_);
    }

    pub unsafe fn VisitBlock(this: *mut Self, node: *mut Block) { Self::FindStatements(this, Block::statements(node)); }

    pub unsafe fn VisitVariableDeclaration(this: *mut Self, node: *mut VariableDeclaration) {}

    pub unsafe fn VisitFunctionDeclaration(this: *mut Self, node: *mut FunctionDeclaration) {}

    pub unsafe fn VisitExpressionStatement(this: *mut Self, node: *mut ExpressionStatement) {
        Self::Find(this, (*node).expression() as *mut AstNode, false);
    }

    pub unsafe fn VisitEmptyStatement(this: *mut Self, node: *mut EmptyStatement) {}

    pub unsafe fn VisitSloppyBlockFunctionStatement(this: *mut Self, node: *mut SloppyBlockFunctionStatement) {
        Self::Find(this, SloppyBlockFunctionStatement::statement(node) as *mut AstNode, false);
    }

    pub unsafe fn VisitIfStatement(this: *mut Self, node: *mut IfStatement) {
        Self::Find(this, IfStatement::condition(node) as *mut AstNode, false);
        Self::Find(this, IfStatement::then_statement(node) as *mut AstNode, false);
        if IfStatement::HasElseStatement(node) {
            Self::Find(this, IfStatement::else_statement(node) as *mut AstNode, false);
        }
    }

    pub unsafe fn VisitContinueStatement(this: *mut Self, node: *mut ContinueStatement) {}

    pub unsafe fn VisitBreakStatement(this: *mut Self, node: *mut BreakStatement) {}

    pub unsafe fn VisitReturnStatement(this: *mut Self, node: *mut ReturnStatement) {
        Self::Find(this, ReturnStatement::expression(node) as *mut AstNode, false);
    }

    pub unsafe fn VisitWithStatement(this: *mut Self, node: *mut WithStatement) {
        Self::Find(this, WithStatement::expression(node) as *mut AstNode, false);
        Self::Find(this, WithStatement::statement(node) as *mut AstNode, false);
    }

    pub unsafe fn VisitSwitchStatement(this: *mut Self, node: *mut SwitchStatement) {
        Self::Find(this, SwitchStatement::tag(node) as *mut AstNode, false);
        let range_1: *mut ZoneList_CaseClause_ptr = SwitchStatement::cases(node);
        for clause in rt::values(ZoneList_CaseClause_ptr::begin(range_1), ZoneList_CaseClause_ptr::end(range_1)) {
            if !CaseClause::is_default(clause) {
                Self::Find(this, CaseClause::label(clause) as *mut AstNode, false);
            }
            Self::FindStatements(this, CaseClause::statements(clause));
        }
    }

    pub unsafe fn VisitDoWhileStatement(this: *mut Self, node: *mut DoWhileStatement) {
        Self::Find(this, (*node).base.body() as *mut AstNode, false);
        Self::Find(this, DoWhileStatement::cond(node) as *mut AstNode, false);
    }

    pub unsafe fn VisitWhileStatement(this: *mut Self, node: *mut WhileStatement) {
        Self::Find(this, WhileStatement::cond(node) as *mut AstNode, false);
        Self::Find(this, (*node).base.body() as *mut AstNode, false);
    }

    pub unsafe fn VisitForStatement(this: *mut Self, node: *mut ForStatement) {
        if !ForStatement::init(node).is_null() {
            Self::Find(this, ForStatement::init(node) as *mut AstNode, false);
        }
        if !ForStatement::cond(node).is_null() {
            Self::Find(this, ForStatement::cond(node) as *mut AstNode, false);
        }
        if !ForStatement::next(node).is_null() {
            Self::Find(this, ForStatement::next(node) as *mut AstNode, false);
        }
        Self::Find(this, (*node).base.body() as *mut AstNode, false);
    }

    pub unsafe fn VisitForInStatement(this: *mut Self, node: *mut ForInStatement) {
        Self::Find(this, ForEachStatement::each(node as *const ForEachStatement) as *mut AstNode, false);
        Self::Find(this, ForEachStatement::subject(node as *const ForEachStatement) as *mut AstNode, false);
        Self::Find(this, (*node).base.base.body() as *mut AstNode, false);
    }

    pub unsafe fn VisitForOfStatement(this: *mut Self, node: *mut ForOfStatement) {
        Self::Find(this, ForEachStatement::each(node as *const ForEachStatement) as *mut AstNode, false);
        // Check the subject's position in case there was a GetIterator error.
        let mut was_found: bool = false;
        if (*ForEachStatement::subject(node as *const ForEachStatement)).base.position() == (*this).position_ {
            (*this).is_async_iterator_error_ = ForOfStatement::type_(node) == iterator_type::kAsync;
            (*this).is_iterator_error_ = !(*this).is_async_iterator_error_;
            was_found = !(*this).found_;
            if was_found {
                (*this).found_ = true;
            }
        }
        Self::Find(this, ForEachStatement::subject(node as *const ForEachStatement) as *mut AstNode, true);
        if was_found {
            (*this).done_ = true;
            (*this).found_ = false;
        }
        Self::Find(this, (*node).base.base.body() as *mut AstNode, false);
    }

    pub unsafe fn VisitTryCatchStatement(this: *mut Self, node: *mut TryCatchStatement) {
        Self::Find(this, &raw mut (*(*node).base.try_block()).base.base.base, false);
        Self::Find(this, &raw mut (*TryCatchStatement::catch_block(node)).base.base.base, false);
    }

    pub unsafe fn VisitTryFinallyStatement(this: *mut Self, node: *mut TryFinallyStatement) {
        Self::Find(this, &raw mut (*(*node).base.try_block()).base.base.base, false);
        Self::Find(this, &raw mut (*TryFinallyStatement::finally_block(node)).base.base.base, false);
    }

    pub unsafe fn VisitDebuggerStatement(this: *mut Self, node: *mut DebuggerStatement) {}

    pub unsafe fn VisitFunctionLiteral(this: *mut Self, node: *mut FunctionLiteral) {
        let last_function_kind = (*this).function_kind_;
        (*this).function_kind_ = FunctionLiteral::kind(node);
        Self::FindStatements(this, FunctionLiteral::body(node));
        (*this).function_kind_ = last_function_kind;
    }

    pub unsafe fn VisitClassLiteral(this: *mut Self, node: *mut ClassLiteral) {
        if !ClassLiteral::extends(node).is_null() {
            Self::Find(this, ClassLiteral::extends(node) as *mut AstNode, false);
        }
        let mut i: i32 = 0;
        while i < ZoneList_ClassLiteralProperty_ptr::length(ClassLiteral::public_members(node)) {
            Self::Find(
                this,
                (**ZoneList_ClassLiteralProperty_ptr::at(ClassLiteral::public_members(node), i)).base.value()
                    as *mut AstNode,
                false,
            );
            i = i.wrapping_add(1);
        }
        let mut i: i32 = 0;
        while i < ZoneList_ClassLiteralProperty_ptr::length(ClassLiteral::private_members(node)) {
            Self::Find(
                this,
                (**ZoneList_ClassLiteralProperty_ptr::at(ClassLiteral::private_members(node), i)).base.value()
                    as *mut AstNode,
                false,
            );
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn VisitInitializeClassMembersStatement(this: *mut Self, node: *mut InitializeClassMembersStatement) {
        let mut i: i32 = 0;
        while i < ZoneList_ClassLiteralProperty_ptr::length((*node).fields()) {
            Self::Find(
                this,
                (**ZoneList_ClassLiteralProperty_ptr::at((*node).fields(), i)).base.value() as *mut AstNode,
                false,
            );
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn VisitInitializeClassStaticElementsStatement(
        this: *mut Self,
        node: *mut InitializeClassStaticElementsStatement,
    ) {
        let mut i: i32 = 0;
        while i < ZoneList_ClassLiteralStaticElement_ptr::length((*node).elements()) {
            let element = *ZoneList_ClassLiteralStaticElement_ptr::at((*node).elements(), i);
            if (*element).kind() == ClassLiteralStaticElement::PROPERTY {
                Self::Find(this, (*(*element).property()).base.value() as *mut AstNode, false);
            } else {
                Self::Find(this, &raw mut (*(*element).static_block()).base.base.base, false);
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn VisitAutoAccessorGetterBody(this: *mut Self, node: *mut AutoAccessorGetterBody) {}

    pub unsafe fn VisitAutoAccessorSetterBody(this: *mut Self, node: *mut AutoAccessorSetterBody) {}

    pub unsafe fn VisitNativeFunctionLiteral(this: *mut Self, node: *mut NativeFunctionLiteral) {}

    pub unsafe fn VisitConditionalChain(this: *mut Self, node: *mut ConditionalChain) {
        let mut i: usize = 0;
        while i < ConditionalChain::conditional_chain_length(node) {
            Self::Find(this, ConditionalChain::condition_at(node, i) as *mut AstNode, false);
            Self::Find(this, ConditionalChain::then_expression_at(node, i) as *mut AstNode, false);
            i = i.wrapping_add(1);
        }
        Self::Find(this, ConditionalChain::else_expression(node) as *mut AstNode, false);
    }

    pub unsafe fn VisitConditional(this: *mut Self, node: *mut Conditional) {
        Self::Find(this, Conditional::condition(node) as *mut AstNode, false);
        Self::Find(this, Conditional::then_expression(node) as *mut AstNode, false);
        Self::Find(this, Conditional::else_expression(node) as *mut AstNode, false);
    }

    pub unsafe fn VisitLiteral(this: *mut Self, node: *mut Literal) {
        if !Self::ShouldPrint(this) {
            return;
        }
        // TODO(adamk): Teach Literal how to print its values without
        // allocating on the heap.
        Self::PrintLiteral_DirectHandle_Object(this, Literal::BuildValue_Isolate(node, (*this).isolate_), true);
    }

    pub unsafe fn VisitRegExpLiteral(this: *mut Self, node: *mut RegExpLiteral) {
        Self::Print_i8_ptr(this, c"/".as_ptr());
        Self::PrintLiteral_DirectHandle_Object(
            this,
            DirectHandle_Object::new_InternalizedString_DirectHandle_InternalizedString(RegExpLiteral::pattern(node)),
            false,
        );
        Self::Print_i8_ptr(this, c"/".as_ptr());
        if (RegExpLiteral::flags(node) & RegExp::kHasIndices as i32) != 0 {
            Self::Print(this, b'd' as i8);
        }
        if (RegExpLiteral::flags(node) & RegExp::kGlobal as i32) != 0 {
            Self::Print(this, b'g' as i8);
        }
        if (RegExpLiteral::flags(node) & RegExp::kIgnoreCase as i32) != 0 {
            Self::Print(this, b'i' as i8);
        }
        if (RegExpLiteral::flags(node) & RegExp::kLinear as i32) != 0 {
            Self::Print(this, b'l' as i8);
        }
        if (RegExpLiteral::flags(node) & RegExp::kMultiline as i32) != 0 {
            Self::Print(this, b'm' as i8);
        }
        if (RegExpLiteral::flags(node) & RegExp::kDotAll as i32) != 0 {
            Self::Print(this, b's' as i8);
        }
        if (RegExpLiteral::flags(node) & RegExp::kUnicode as i32) != 0 {
            Self::Print(this, b'u' as i8);
        }
        if (RegExpLiteral::flags(node) & RegExp::kUnicodeSets as i32) != 0 {
            Self::Print(this, b'v' as i8);
        }
        if (RegExpLiteral::flags(node) & RegExp::kSticky as i32) != 0 {
            Self::Print(this, b'y' as i8);
        }
    }

    pub unsafe fn VisitObjectLiteral(this: *mut Self, node: *mut ObjectLiteral) {
        Self::Print_i8_ptr(this, c"{".as_ptr());
        let mut i: i32 = 0;
        while i < ZoneList_ObjectLiteralProperty_ptr::length(ObjectLiteral::properties(node)) {
            Self::Find(
                this,
                (**ZoneList_ObjectLiteralProperty_ptr::at(ObjectLiteral::properties(node), i)).base.value()
                    as *mut AstNode,
                false,
            );
            i = i.wrapping_add(1);
        }
        Self::Print_i8_ptr(this, c"}".as_ptr());
    }

    pub unsafe fn VisitArrayLiteral(this: *mut Self, node: *mut ArrayLiteral) {
        Self::Print_i8_ptr(this, c"[".as_ptr());
        let mut i: i32 = 0;
        while i < ZoneList_Expression_ptr::length(ArrayLiteral::values(node)) {
            if i != 0 {
                Self::Print_i8_ptr(this, c",".as_ptr());
            }
            let subexpr = *ZoneList_Expression_ptr::at(ArrayLiteral::values(node), i);
            let spread = AstNode::AsSpread(subexpr as *mut AstNode);
            if !spread.is_null()
                && !(*this).found_
                && (*this).position_ == (*Spread::expression(spread)).base.position()
            {
                (*this).found_ = true;
                (*this).is_iterator_error_ = true;
                Self::Find(this, Spread::expression(spread) as *mut AstNode, true);
                (*this).done_ = true;
                return;
            }
            Self::Find(this, subexpr as *mut AstNode, true);
            i = i.wrapping_add(1);
        }
        Self::Print_i8_ptr(this, c"]".as_ptr());
    }

    pub unsafe fn VisitVariableProxy(this: *mut Self, node: *mut VariableProxy) {
        if (*this).is_user_js_ {
            Self::PrintLiteral_DirectHandle_Object(
                this,
                DirectHandle_Object::new_InternalizedString_DirectHandle_InternalizedString(VariableProxy::name(node)),
                false,
            );
        } else {
            // Variable names of non-user code are meaningless due to minification.
            Self::Print_i8_ptr(this, c"(var)".as_ptr());
        }
    }

    pub unsafe fn VisitAssignment(this: *mut Self, node: *mut Assignment) {
        let mut was_found: bool = false;
        if (*Assignment::target(node)).base.IsObjectLiteral() {
            let target = AstNode::AsObjectLiteral(Assignment::target(node) as *mut AstNode);
            if (*target).base.base.base.base.position() == (*this).position_ {
                was_found = !(*this).found_;
                (*this).found_ = true;
                (*this).destructuring_assignment_ = node;
            } else {
                let range_1: *mut ZoneList_ObjectLiteralProperty_ptr = ObjectLiteral::properties(target);
                for prop in rt::values(
                    ZoneList_ObjectLiteralProperty_ptr::begin(range_1),
                    ZoneList_ObjectLiteralProperty_ptr::end(range_1),
                ) {
                    if (*(*prop).base.value()).base.position() == (*this).position_ {
                        was_found = !(*this).found_;
                        (*this).found_ = true;
                        (*this).destructuring_prop_ = prop;
                        (*this).destructuring_assignment_ = node;
                        break;
                    }
                }
            }
        }
        if !was_found {
            if (*this).found_ {
                Self::Find(this, Assignment::target(node) as *mut AstNode, true);
                return;
            }
            Self::Find(this, Assignment::target(node) as *mut AstNode, false);
            if (*Assignment::target(node)).base.IsArrayLiteral() {
                // Special case the visit for destructuring array assignment.
                if (*Assignment::value(node)).base.position() == (*this).position_ {
                    (*this).is_iterator_error_ = true;
                    was_found = !(*this).found_;
                    (*this).found_ = true;
                }
                Self::Find(this, Assignment::value(node) as *mut AstNode, true);
            } else {
                Self::Find(this, Assignment::value(node) as *mut AstNode, false);
            }
        } else {
            Self::Find(this, Assignment::value(node) as *mut AstNode, true);
        }
        if was_found {
            (*this).done_ = true;
            (*this).found_ = false;
        }
    }

    pub unsafe fn VisitCompoundAssignment(this: *mut Self, node: *mut CompoundAssignment) {
        Self::VisitAssignment(this, node as *mut Assignment);
    }

    pub unsafe fn VisitYield(this: *mut Self, node: *mut Yield) {
        Self::Find(this, (*node).base.expression() as *mut AstNode, false);
    }

    pub unsafe fn VisitYieldStar(this: *mut Self, node: *mut YieldStar) {
        if !(*this).found_ && (*this).position_ == (*(*node).base.expression()).base.position() {
            (*this).found_ = true;
            if IsAsyncFunction((*this).function_kind_) {
                (*this).is_async_iterator_error_ = true;
            } else {
                (*this).is_iterator_error_ = true;
            }
            Self::Print_i8_ptr(this, c"yield* ".as_ptr());
        }
        Self::Find(this, (*node).base.expression() as *mut AstNode, false);
    }

    pub unsafe fn VisitAwait(this: *mut Self, node: *mut Await) {
        Self::Find(this, (*node).base.expression() as *mut AstNode, false);
    }

    pub unsafe fn VisitThrow(this: *mut Self, node: *mut Throw) {
        Self::Find(this, (*node).exception() as *mut AstNode, false);
    }

    pub unsafe fn VisitOptionalChain(this: *mut Self, node: *mut OptionalChain) {
        Self::Find(this, (*node).expression() as *mut AstNode, false);
    }

    pub unsafe fn VisitProperty(this: *mut Self, node: *mut Property) {
        let key = Property::key(node);
        let literal = AstNode::AsLiteral(key as *mut AstNode);
        if !literal.is_null() && IsInternalizedString(Literal::BuildValue_Isolate(literal, (*this).isolate_).op_deref())
        {
            Self::Find(this, Property::obj(node) as *mut AstNode, true);
            if Property::is_optional_chain_link(node) {
                Self::Print_i8_ptr(this, c"?".as_ptr());
            }
            Self::Print_i8_ptr(this, c".".as_ptr());
            // TODO(adamk): Teach Literal how to print its values without
            // allocating on the heap.
            if !Self::ShouldPrint(this) {
                return;
            }
            Self::PrintLiteral_DirectHandle_Object(this, Literal::BuildValue_Isolate(literal, (*this).isolate_), false);
        } else {
            Self::Find(this, Property::obj(node) as *mut AstNode, true);
            if Property::is_optional_chain_link(node) {
                Self::Print_i8_ptr(this, c"?.".as_ptr());
            }
            Self::Print_i8_ptr(this, c"[".as_ptr());
            Self::Find(this, key as *mut AstNode, true);
            Self::Print_i8_ptr(this, c"]".as_ptr());
        }
    }

    pub unsafe fn VisitCall(this: *mut Self, node: *mut Call) {
        let mut was_found: bool = false;
        if (*node).base.base.base.position() == (*this).position_ {
            if (*this).error_in_spread_args_ == call_printer_spread_error_in_args_hint::kErrorInArgs
                && !ZoneList_Expression_ptr::is_empty(CallBase::arguments(node as *const CallBase))
            {
                let spread = AstNode::AsSpread(*ZoneList_Expression_ptr::last(CallBase::arguments(
                    node as *const CallBase,
                )) as *mut AstNode) as *const Spread;
                if !spread.is_null() {
                    (*this).found_ = true;
                    (*this).spread_arg_ = Spread::expression(spread);
                    Self::Find(this, (*this).spread_arg_ as *mut AstNode, true);
                    (*this).done_ = true;
                    (*this).found_ = false;
                    return;
                }
            }
            (*this).is_call_error_ = true;
            was_found = !(*this).found_;
        }
        if was_found {
            // Bail out if the error is caused by a direct call to a variable in
            // non-user JS code. The variable name is meaningless due to minification.
            if !(*this).is_user_js_ && (*CallBase::expression(node as *const CallBase)).base.IsVariableProxy() {
                (*this).done_ = true;
                return;
            }
            (*this).found_ = true;
        }
        Self::Find(this, CallBase::expression(node as *const CallBase) as *mut AstNode, true);
        if !was_found && !(*this).is_iterator_error_ {
            Self::Print_i8_ptr(this, c"(...)".as_ptr());
        }
        Self::FindArguments(this, CallBase::arguments(node as *const CallBase));
        if was_found {
            (*this).done_ = true;
            (*this).found_ = false;
        }
    }

    pub unsafe fn VisitCallNew(this: *mut Self, node: *mut CallNew) {
        let mut was_found: bool = false;
        if (*node).base.base.base.position() == (*this).position_ {
            if (*this).error_in_spread_args_ == call_printer_spread_error_in_args_hint::kErrorInArgs
                && !ZoneList_Expression_ptr::is_empty(CallBase::arguments(node as *const CallBase))
            {
                let spread = AstNode::AsSpread(*ZoneList_Expression_ptr::last(CallBase::arguments(
                    node as *const CallBase,
                )) as *mut AstNode) as *const Spread;
                if !spread.is_null() {
                    (*this).found_ = true;
                    (*this).spread_arg_ = Spread::expression(spread);
                    Self::Find(this, (*this).spread_arg_ as *mut AstNode, true);
                    (*this).done_ = true;
                    (*this).found_ = false;
                    return;
                }
            }
            (*this).is_call_error_ = true;
            was_found = !(*this).found_;
        }
        if was_found {
            // Bail out if the error is caused by a direct call to a variable in
            // non-user JS code. The variable name is meaningless due to minification.
            if !(*this).is_user_js_ && (*CallBase::expression(node as *const CallBase)).base.IsVariableProxy() {
                (*this).done_ = true;
                return;
            }
            (*this).found_ = true;
        }
        Self::Find(
            this,
            CallBase::expression(node as *const CallBase) as *mut AstNode,
            was_found || (*this).is_iterator_error_,
        );
        Self::FindArguments(this, CallBase::arguments(node as *const CallBase));
        if was_found {
            (*this).done_ = true;
            (*this).found_ = false;
        }
    }

    pub unsafe fn VisitCallRuntime(this: *mut Self, node: *mut CallRuntime) {
        Self::FindArguments(this, CallRuntime::arguments(node));
    }

    pub unsafe fn VisitSuperCallForwardArgs(this: *mut Self, node: *mut SuperCallForwardArgs) {
        Self::Find(this, &raw mut (*(*node).expression()).base.base, true);
        Self::Print_i8_ptr(this, c"(...forwarded args...)".as_ptr());
    }

    pub unsafe fn VisitUnaryOperation(this: *mut Self, node: *mut UnaryOperation) {
        let op: Token_Value = (*node).op();
        let needsSpace: bool = op == Token::kDelete || op == Token::kTypeOf || op == Token::kVoid;
        Self::Print_i8_ptr(this, c"(".as_ptr());
        Self::Print_i8_ptr(this, Token::String_(op));
        if needsSpace {
            Self::Print_i8_ptr(this, c" ".as_ptr());
        }
        Self::Find(this, (*node).expression() as *mut AstNode, true);
        Self::Print_i8_ptr(this, c")".as_ptr());
    }

    pub unsafe fn VisitCountOperation(this: *mut Self, node: *mut CountOperation) {
        Self::Print_i8_ptr(this, c"(".as_ptr());
        if (*node).is_prefix() {
            Self::Print_i8_ptr(this, Token::String_((*node).op()));
        }
        Self::Find(this, (*node).expression() as *mut AstNode, true);
        if (*node).is_postfix() {
            Self::Print_i8_ptr(this, Token::String_((*node).op()));
        }
        Self::Print_i8_ptr(this, c")".as_ptr());
    }

    pub unsafe fn VisitBinaryOperation(this: *mut Self, node: *mut BinaryOperation) {
        Self::Print_i8_ptr(this, c"(".as_ptr());
        Self::Find(this, BinaryOperation::left(node) as *mut AstNode, true);
        Self::Print_i8_ptr(this, c" ".as_ptr());
        Self::Print_i8_ptr(this, Token::String_(BinaryOperation::op(node)));
        Self::Print_i8_ptr(this, c" ".as_ptr());
        Self::Find(this, BinaryOperation::right(node) as *mut AstNode, true);
        Self::Print_i8_ptr(this, c")".as_ptr());
    }

    pub unsafe fn VisitNaryOperation(this: *mut Self, node: *mut NaryOperation) {
        Self::Print_i8_ptr(this, c"(".as_ptr());
        Self::Find(this, NaryOperation::first(node) as *mut AstNode, true);
        let mut i: usize = 0;
        while i < NaryOperation::subsequent_length(node) {
            Self::Print_i8_ptr(this, c" ".as_ptr());
            Self::Print_i8_ptr(this, Token::String_(NaryOperation::op(node)));
            Self::Print_i8_ptr(this, c" ".as_ptr());
            Self::Find(this, NaryOperation::subsequent(node, i) as *mut AstNode, true);
            i = i.wrapping_add(1);
        }
        Self::Print_i8_ptr(this, c")".as_ptr());
    }

    pub unsafe fn VisitCompareOperation(this: *mut Self, node: *mut CompareOperation) {
        Self::Print_i8_ptr(this, c"(".as_ptr());
        Self::Find(this, CompareOperation::left(node) as *mut AstNode, true);
        Self::Print_i8_ptr(this, c" ".as_ptr());
        Self::Print_i8_ptr(this, Token::String_(CompareOperation::op(node)));
        Self::Print_i8_ptr(this, c" ".as_ptr());
        Self::Find(this, CompareOperation::right(node) as *mut AstNode, true);
        Self::Print_i8_ptr(this, c")".as_ptr());
    }

    pub unsafe fn VisitSpread(this: *mut Self, node: *mut Spread) {
        Self::Print_i8_ptr(this, c"(...".as_ptr());
        Self::Find(this, Spread::expression(node) as *mut AstNode, true);
        Self::Print_i8_ptr(this, c")".as_ptr());
    }

    pub unsafe fn VisitEmptyParentheses(this: *mut Self, node: *mut EmptyParentheses) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitGetTemplateObject(this: *mut Self, node: *mut GetTemplateObject) {}

    pub unsafe fn VisitTemplateLiteral(this: *mut Self, node: *mut TemplateLiteral) {
        let range_1: *const ZoneList_Expression_ptr = TemplateLiteral::substitutions(node);
        for substitution in rt::values(ZoneList_Expression_ptr::begin(range_1), ZoneList_Expression_ptr::end(range_1)) {
            Self::Find(this, substitution as *mut AstNode, true);
        }
    }

    pub unsafe fn VisitImportCallExpression(this: *mut Self, node: *mut ImportCallExpression) {
        Self::Print_i8_ptr(this, c"import".as_ptr());
        match ImportCallExpression::phase(node) {
            module_import_phase::kSource => {
                Self::Print_i8_ptr(this, c".source".as_ptr());
            }
            module_import_phase::kDefer => {
                Self::Print_i8_ptr(this, c".defer".as_ptr());
            }
            module_import_phase::kEvaluation => {}
            _ => {}
        }
        Self::Print_i8_ptr(this, c"(".as_ptr());
        Self::Find(this, ImportCallExpression::specifier(node) as *mut AstNode, true);
        if !ImportCallExpression::import_options(node).is_null() {
            Self::Print_i8_ptr(this, c", ".as_ptr());
            Self::Find(this, ImportCallExpression::import_options(node) as *mut AstNode, true);
        }
        Self::Print_i8_ptr(this, c")".as_ptr());
    }

    pub unsafe fn VisitThisExpression(this: *mut Self, node: *mut ThisExpression) {
        Self::Print_i8_ptr(this, c"this".as_ptr());
    }

    pub unsafe fn VisitSuperPropertyReference(this: *mut Self, node: *mut SuperPropertyReference) {}

    pub unsafe fn VisitSuperCallReference(this: *mut Self, node: *mut SuperCallReference) {
        Self::Print_i8_ptr(this, c"super".as_ptr());
    }

    pub unsafe fn FindStatements(this: *mut Self, statements: *const ZoneList_Statement_ptr) {
        if statements.is_null() {
            return;
        }
        let mut i: i32 = 0;
        while i < ZoneList_Statement_ptr::length(statements) {
            Self::Find(this, *ZoneList_Statement_ptr::at(statements, i) as *mut AstNode, false);
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn FindArguments(this: *mut Self, arguments: *const ZoneList_Expression_ptr) {
        if (*this).found_ {
            return;
        }
        let mut i: i32 = 0;
        while i < ZoneList_Expression_ptr::length(arguments) {
            Self::Find(this, *ZoneList_Expression_ptr::at(arguments, i) as *mut AstNode, false);
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn PrintLiteral_DirectHandle_Object(this: *mut Self, value: DirectHandle_Object, quote: bool) {
        if !Self::ShouldPrint(this) {
            return;
        }
        if IsAnyHole(value.op_deref()) {
            // Holes can occur in array literals, and should show up as empty entries.
            Self::Print_i8_ptr(this, rt::EMPTY.as_ptr());
        } else if IsString(value.op_deref()) {
            if quote {
                Self::Print_i8_ptr(this, c"\"".as_ptr());
            }
            Self::Print_DirectHandle_String_(
                this,
                Cast_String__Object_DirectHandle(value, SourceLocation::CurrentIfDebug()),
            );
            if quote {
                Self::Print_i8_ptr(this, c"\"".as_ptr());
            }
        } else if IsNull(value.op_deref()) {
            Self::Print_i8_ptr(this, c"null".as_ptr());
        } else if IsTrue(value.op_deref()) {
            Self::Print_i8_ptr(this, c"true".as_ptr());
        } else if IsFalse(value.op_deref()) {
            Self::Print_i8_ptr(this, c"false".as_ptr());
        } else if IsUndefined(value.op_deref()) {
            Self::Print_i8_ptr(this, c"undefined".as_ptr());
        } else if IsNumber(value.op_deref()) {
            Self::Print_DirectHandle_String_(
                this,
                DirectHandle_String_::new_String_(FactoryBase_Factory::NumberToString(
                    Isolate::factory((*this).isolate_) as *mut FactoryBase_Factory,
                    value,
                    number_cache_mode::kBoth,
                )),
            );
        } else if IsSymbol(value.op_deref()) {
            // Symbols can only occur as literals if they were inserted by the parser.
            Self::PrintLiteral_DirectHandle_Object(
                this,
                DirectHandle_Object::new_Union_String__Undefined(direct_handle_Union_String__Undefined(
                    Symbol::description(
                        Cast_Symbol_Object_DirectHandle(value, SourceLocation::CurrentIfDebug())
                            .op_arrow()
                            .op_arrow()
                            .op_arrow(),
                    ),
                    (*this).isolate_,
                )),
                false,
            );
        }
    }

    pub unsafe fn PrintLiteral(this: *mut Self, value: *const AstRawString, quote: bool) {
        Self::PrintLiteral_DirectHandle_Object(
            this,
            DirectHandle_Object::new_InternalizedString(AstRawString::string(value)),
            quote,
        );
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallPrinter {
    pub isolate_: *mut Isolate,
    pub num_prints_: i32,
    pub builder_: IncrementalStringBuilder,
    pub position_: i32,
    pub found_: bool,
    pub done_: bool,
    pub is_user_js_: bool,
    pub is_iterator_error_: bool,
    pub is_async_iterator_error_: bool,
    pub is_call_error_: bool,
    pub error_in_spread_args_: CallPrinter_SpreadErrorInArgsHint,
    pub destructuring_prop_: *mut ObjectLiteralProperty,
    pub destructuring_assignment_: *mut Assignment,
    pub spread_arg_: *mut Expression,
    pub function_kind_: FunctionKind,
    pub stack_limit_: usize,
    pub stack_overflow_: bool,
}

impl rt::Destroy for CallPrinter {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallPrinter) { CallPrinter::dtor(this) }
}

pub type CallPrinter_SpreadErrorInArgsHint = i32;
pub mod call_printer_spread_error_in_args_hint {
    pub const kErrorInArgs: i32 = 0;
    pub const kNoErrorInArgs: i32 = 1;
}

pub type CallPrinter_ErrorHint = i32;
pub mod call_printer_error_hint {
    pub const kNone: i32 = 0;
    pub const kNormalIterator: i32 = 1;
    pub const kAsyncIterator: i32 = 2;
    pub const kCallAndNormalIterator: i32 = 3;
    pub const kCallAndAsyncIterator: i32 = 4;
}

impl CallPrinter {
    #[inline]
    pub unsafe fn spread_arg(this: *const Self) -> *mut Expression { (*this).spread_arg_ }

    #[inline]
    pub unsafe fn destructuring_prop(this: *const Self) -> *mut ObjectLiteralProperty { (*this).destructuring_prop_ }

    #[inline]
    pub unsafe fn destructuring_assignment(this: *const Self) -> *mut Assignment { (*this).destructuring_assignment_ }

    #[inline]
    pub unsafe fn CheckStackOverflow(this: *mut Self) -> bool {
        if (*this).stack_overflow_ {
            return true;
        }
        if GetCurrentStackPosition() < (*this).stack_limit_ {
            (*this).stack_overflow_ = true;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn InitializeAstVisitor(this: *mut Self, isolate: *mut Isolate) {
        (*this).stack_limit_ = StackGuard::real_climit(Isolate::stack_guard(isolate));
        (*this).stack_overflow_ = false;
    }

    #[inline]
    pub unsafe fn Visit(this: *mut Self, node: *mut AstNode) {
        if Self::CheckStackOverflow(this) {
            return;
        }
        Self::VisitNoStackOverflowCheck(this, node);
    }

    #[inline]
    pub unsafe fn VisitNoStackOverflowCheck(this: *mut Self, node: *mut AstNode) {
        match (*node).node_type() {
            AstNode::kVariableDeclaration => {
                Self::VisitVariableDeclaration(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut VariableDeclaration,
                );
            }
            AstNode::kFunctionDeclaration => {
                Self::VisitFunctionDeclaration(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut FunctionDeclaration,
                );
            }
            AstNode::kDoWhileStatement => {
                Self::VisitDoWhileStatement(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut DoWhileStatement,
                );
            }
            AstNode::kWhileStatement => {
                Self::VisitWhileStatement(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut WhileStatement,
                );
            }
            AstNode::kForStatement => {
                Self::VisitForStatement(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut ForStatement,
                );
            }
            AstNode::kForInStatement => {
                Self::VisitForInStatement(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut ForInStatement,
                );
            }
            AstNode::kForOfStatement => {
                Self::VisitForOfStatement(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut ForOfStatement,
                );
            }
            AstNode::kBlock => {
                Self::VisitBlock(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut Block,
                );
            }
            AstNode::kSwitchStatement => {
                Self::VisitSwitchStatement(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut SwitchStatement,
                );
            }
            AstNode::kExpressionStatement => {
                Self::VisitExpressionStatement(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut ExpressionStatement,
                );
            }
            AstNode::kEmptyStatement => {
                Self::VisitEmptyStatement(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut EmptyStatement,
                );
            }
            AstNode::kSloppyBlockFunctionStatement => {
                Self::VisitSloppyBlockFunctionStatement(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut SloppyBlockFunctionStatement,
                );
            }
            AstNode::kIfStatement => {
                Self::VisitIfStatement(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut IfStatement,
                );
            }
            AstNode::kContinueStatement => {
                Self::VisitContinueStatement(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut ContinueStatement,
                );
            }
            AstNode::kBreakStatement => {
                Self::VisitBreakStatement(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut BreakStatement,
                );
            }
            AstNode::kReturnStatement => {
                Self::VisitReturnStatement(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut ReturnStatement,
                );
            }
            AstNode::kWithStatement => {
                Self::VisitWithStatement(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut WithStatement,
                );
            }
            AstNode::kTryCatchStatement => {
                Self::VisitTryCatchStatement(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut TryCatchStatement,
                );
            }
            AstNode::kTryFinallyStatement => {
                Self::VisitTryFinallyStatement(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut TryFinallyStatement,
                );
            }
            AstNode::kDebuggerStatement => {
                Self::VisitDebuggerStatement(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut DebuggerStatement,
                );
            }
            AstNode::kInitializeClassMembersStatement => {
                Self::VisitInitializeClassMembersStatement(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut InitializeClassMembersStatement,
                );
            }
            AstNode::kInitializeClassStaticElementsStatement => {
                Self::VisitInitializeClassStaticElementsStatement(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut InitializeClassStaticElementsStatement,
                );
            }
            AstNode::kAutoAccessorGetterBody => {
                Self::VisitAutoAccessorGetterBody(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut AutoAccessorGetterBody,
                );
            }
            AstNode::kAutoAccessorSetterBody => {
                Self::VisitAutoAccessorSetterBody(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut AutoAccessorSetterBody,
                );
            }
            AstNode::kRegExpLiteral => {
                Self::VisitRegExpLiteral(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut RegExpLiteral,
                );
            }
            AstNode::kObjectLiteral => {
                Self::VisitObjectLiteral(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut ObjectLiteral,
                );
            }
            AstNode::kArrayLiteral => {
                Self::VisitArrayLiteral(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut ArrayLiteral,
                );
            }
            AstNode::kAssignment => {
                Self::VisitAssignment(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut Assignment,
                );
            }
            AstNode::kAwait => {
                Self::VisitAwait(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut Await,
                );
            }
            AstNode::kBinaryOperation => {
                Self::VisitBinaryOperation(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut BinaryOperation,
                );
            }
            AstNode::kNaryOperation => {
                Self::VisitNaryOperation(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut NaryOperation,
                );
            }
            AstNode::kCall => {
                Self::VisitCall(AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter), node as *mut Call);
            }
            AstNode::kSuperCallForwardArgs => {
                Self::VisitSuperCallForwardArgs(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut SuperCallForwardArgs,
                );
            }
            AstNode::kCallNew => {
                Self::VisitCallNew(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut CallNew,
                );
            }
            AstNode::kCallRuntime => {
                Self::VisitCallRuntime(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut CallRuntime,
                );
            }
            AstNode::kClassLiteral => {
                Self::VisitClassLiteral(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut ClassLiteral,
                );
            }
            AstNode::kCompareOperation => {
                Self::VisitCompareOperation(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut CompareOperation,
                );
            }
            AstNode::kCompoundAssignment => {
                Self::VisitCompoundAssignment(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut CompoundAssignment,
                );
            }
            AstNode::kConditionalChain => {
                Self::VisitConditionalChain(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut ConditionalChain,
                );
            }
            AstNode::kConditional => {
                Self::VisitConditional(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut Conditional,
                );
            }
            AstNode::kCountOperation => {
                Self::VisitCountOperation(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut CountOperation,
                );
            }
            AstNode::kEmptyParentheses => {
                Self::VisitEmptyParentheses(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut EmptyParentheses,
                );
            }
            AstNode::kFunctionLiteral => {
                Self::VisitFunctionLiteral(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut FunctionLiteral,
                );
            }
            AstNode::kGetTemplateObject => {
                Self::VisitGetTemplateObject(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut GetTemplateObject,
                );
            }
            AstNode::kImportCallExpression => {
                Self::VisitImportCallExpression(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut ImportCallExpression,
                );
            }
            AstNode::kLiteral => {
                Self::VisitLiteral(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut Literal,
                );
            }
            AstNode::kNativeFunctionLiteral => {
                Self::VisitNativeFunctionLiteral(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut NativeFunctionLiteral,
                );
            }
            AstNode::kOptionalChain => {
                Self::VisitOptionalChain(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut OptionalChain,
                );
            }
            AstNode::kProperty => {
                Self::VisitProperty(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut Property,
                );
            }
            AstNode::kSpread => {
                Self::VisitSpread(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut Spread,
                );
            }
            AstNode::kSuperCallReference => {
                Self::VisitSuperCallReference(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut SuperCallReference,
                );
            }
            AstNode::kSuperPropertyReference => {
                Self::VisitSuperPropertyReference(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut SuperPropertyReference,
                );
            }
            AstNode::kTemplateLiteral => {
                Self::VisitTemplateLiteral(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut TemplateLiteral,
                );
            }
            AstNode::kThisExpression => {
                Self::VisitThisExpression(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut ThisExpression,
                );
            }
            AstNode::kThrow => {
                Self::VisitThrow(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut Throw,
                );
            }
            AstNode::kUnaryOperation => {
                Self::VisitUnaryOperation(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut UnaryOperation,
                );
            }
            AstNode::kVariableProxy => {
                Self::VisitVariableProxy(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut VariableProxy,
                );
            }
            AstNode::kYield => {
                Self::VisitYield(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut Yield,
                );
            }
            AstNode::kYieldStar => {
                Self::VisitYieldStar(
                    AstVisitor_CallPrinter::impl_(this as *mut AstVisitor_CallPrinter),
                    node as *mut YieldStar,
                );
            }
            AstNode::kFailureExpression => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }
}

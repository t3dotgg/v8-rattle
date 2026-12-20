// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/prettyprinter.cc, src/ast/prettyprinter.h

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_regexp::RegExp;
use crate::src::ast::ast::{
    ArrayLiteral, Assignment, AstNode, AstNodeNodeType, AstVisitor, AutoAccessorGetterBody, AutoAccessorSetterBody,
    Await, BinaryOperation, Block, BreakStatement, Call, CallBase, CallNew, CallRuntime, CaseClause, ClassLiteral,
    ClassLiteralProperty, ClassLiteralStaticElement, ClassLiteralStaticElementKind, CompareOperation,
    CompoundAssignment, Conditional, ConditionalChain, ContinueStatement, CountOperation, DebuggerStatement,
    DoWhileStatement, EmptyParentheses, EmptyStatement, Expression, ExpressionStatement, ForEachStatement,
    ForInStatement, ForOfStatement, ForStatement, FunctionDeclaration, FunctionLiteral, GetTemplateObject, IfStatement,
    ImportCallExpression, InitializeClassMembersStatement, InitializeClassStaticElementsStatement, IteratorType,
    Literal, NaryOperation, NativeFunctionLiteral, ObjectLiteral, ObjectLiteralProperty, OptionalChain, Property,
    RegExpLiteral, ReturnStatement, SloppyBlockFunctionStatement, Spread, Statement, SuperCallForwardArgs,
    SuperCallReference, SuperPropertyReference, SwitchStatement, TemplateLiteral, ThisExpression, Throw,
    TryCatchStatement, TryFinallyStatement, UnaryOperation, VariableDeclaration, VariableProxy, WhileStatement,
    WithStatement, Yield, YieldStar,
};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::common::globals::ShouldThrow;
use crate::src::execution::isolate::Isolate;
use crate::src::execution::stack_guard::StackGuard;
use crate::src::handles::handles::{DirectHandle, direct_handle_tagged};
use crate::src::heap::factory::Factory;
use crate::src::heap::factory_base::{FactoryBase, NumberCacheMode};
use crate::src::objects::casting::cast;
use crate::src::objects::function_kind::{FunctionKind, is_async_function};
use crate::src::objects::heap_object::{is_internalized_string, is_string, is_symbol};
use crate::src::objects::name::Symbol;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball::Undefined;
use crate::src::objects::oddball_predicates::{
    is_any_hole, is_false_object, is_null_object, is_true_object, is_undefined_object,
};
use crate::src::objects::string::String;
use crate::src::objects::tagged::TaggedUnion;
use crate::src::objects::union::Union;
use crate::src::parsing::token::{Token, TokenValue};
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::utils::utils::get_current_stack_position;
use crate::src::zone::zone_list::ZoneList;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallPrinter {
    pub isolate: *mut Isolate,
    pub num_prints: i32,
    pub builder: IncrementalStringBuilder,
    /// position of ast node to print
    pub position: i32,
    pub found: bool,
    pub done: bool,
    pub is_user_js: bool,
    pub is_iterator_error: bool,
    pub is_async_iterator_error: bool,
    pub is_call_error: bool,
    pub error_in_spread_args: SpreadErrorInArgsHint,
    pub destructuring_prop: *mut ObjectLiteralProperty,
    pub destructuring_assignment: *mut Assignment,
    pub spread_arg: *mut Expression,
    pub function_kind: FunctionKind,
    pub stack_limit: usize,
    pub stack_overflow: bool,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum SpreadErrorInArgsHint {
    ErrorInArgs,
    NoErrorInArgs,
}

#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum ErrorHint {
    None,
    NormalIterator,
    AsyncIterator,
    CallAndNormalIterator,
    CallAndAsyncIterator,
}

impl CallPrinter {
    #[inline]
    pub unsafe fn spread_arg(this: *const Self) -> *mut Expression { (*this).spread_arg }

    #[inline]
    pub unsafe fn destructuring_prop(this: *const Self) -> *mut ObjectLiteralProperty { (*this).destructuring_prop }

    #[inline]
    pub unsafe fn destructuring_assignment(this: *const Self) -> *mut Assignment { (*this).destructuring_assignment }

    #[inline]
    pub unsafe fn check_stack_overflow(this: *mut Self) -> bool {
        if (*this).stack_overflow {
            return true;
        }
        if get_current_stack_position() < (*this).stack_limit {
            (*this).stack_overflow = true;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn initialize_ast_visitor(this: *mut Self, isolate: *mut Isolate) {
        (*this).stack_limit = StackGuard::real_climit(Isolate::stack_guard(isolate));
        (*this).stack_overflow = false;
    }

    #[inline]
    pub unsafe fn visit(this: *mut Self, node: *mut AstNode) {
        if Self::check_stack_overflow(this) {
            return;
        }
        Self::visit_no_stack_overflow_check(this, node);
    }

    #[inline]
    pub unsafe fn visit_no_stack_overflow_check(this: *mut Self, node: *mut AstNode) {
        match (*node).node_type() {
            AstNodeNodeType::VariableDeclaration => {
                Self::visit_variable_declaration(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut VariableDeclaration,
                );
            }
            AstNodeNodeType::FunctionDeclaration => {
                Self::visit_function_declaration(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut FunctionDeclaration,
                );
            }
            AstNodeNodeType::DoWhileStatement => {
                Self::visit_do_while_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut DoWhileStatement,
                );
            }
            AstNodeNodeType::WhileStatement => {
                Self::visit_while_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut WhileStatement,
                );
            }
            AstNodeNodeType::ForStatement => {
                Self::visit_for_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ForStatement,
                );
            }
            AstNodeNodeType::ForInStatement => {
                Self::visit_for_in_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ForInStatement,
                );
            }
            AstNodeNodeType::ForOfStatement => {
                Self::visit_for_of_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ForOfStatement,
                );
            }
            AstNodeNodeType::Block => {
                Self::visit_block(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Block);
            }
            AstNodeNodeType::SwitchStatement => {
                Self::visit_switch_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut SwitchStatement,
                );
            }
            AstNodeNodeType::ExpressionStatement => {
                Self::visit_expression_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ExpressionStatement,
                );
            }
            AstNodeNodeType::EmptyStatement => {
                Self::visit_empty_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut EmptyStatement,
                );
            }
            AstNodeNodeType::SloppyBlockFunctionStatement => {
                Self::visit_sloppy_block_function_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut SloppyBlockFunctionStatement,
                );
            }
            AstNodeNodeType::IfStatement => {
                Self::visit_if_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut IfStatement,
                );
            }
            AstNodeNodeType::ContinueStatement => {
                Self::visit_continue_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ContinueStatement,
                );
            }
            AstNodeNodeType::BreakStatement => {
                Self::visit_break_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut BreakStatement,
                );
            }
            AstNodeNodeType::ReturnStatement => {
                Self::visit_return_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ReturnStatement,
                );
            }
            AstNodeNodeType::WithStatement => {
                Self::visit_with_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut WithStatement,
                );
            }
            AstNodeNodeType::TryCatchStatement => {
                Self::visit_try_catch_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut TryCatchStatement,
                );
            }
            AstNodeNodeType::TryFinallyStatement => {
                Self::visit_try_finally_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut TryFinallyStatement,
                );
            }
            AstNodeNodeType::DebuggerStatement => {
                Self::visit_debugger_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut DebuggerStatement,
                );
            }
            AstNodeNodeType::InitializeClassMembersStatement => {
                Self::visit_initialize_class_members_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut InitializeClassMembersStatement,
                );
            }
            AstNodeNodeType::InitializeClassStaticElementsStatement => {
                Self::visit_initialize_class_static_elements_statement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut InitializeClassStaticElementsStatement,
                );
            }
            AstNodeNodeType::AutoAccessorGetterBody => {
                Self::visit_auto_accessor_getter_body(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut AutoAccessorGetterBody,
                );
            }
            AstNodeNodeType::AutoAccessorSetterBody => {
                Self::visit_auto_accessor_setter_body(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut AutoAccessorSetterBody,
                );
            }
            AstNodeNodeType::RegExpLiteral => {
                Self::visit_regexp_literal(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut RegExpLiteral,
                );
            }
            AstNodeNodeType::ObjectLiteral => {
                Self::visit_object_literal(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ObjectLiteral,
                );
            }
            AstNodeNodeType::ArrayLiteral => {
                Self::visit_array_literal(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ArrayLiteral,
                );
            }
            AstNodeNodeType::Assignment => {
                Self::visit_assignment(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut Assignment,
                );
            }
            AstNodeNodeType::Await => {
                Self::visit_await(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Await);
            }
            AstNodeNodeType::BinaryOperation => {
                Self::visit_binary_operation(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut BinaryOperation,
                );
            }
            AstNodeNodeType::NaryOperation => {
                Self::visit_nary_operation(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut NaryOperation,
                );
            }
            AstNodeNodeType::Call => {
                Self::visit_call(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Call);
            }
            AstNodeNodeType::SuperCallForwardArgs => {
                Self::visit_super_call_forward_args(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut SuperCallForwardArgs,
                );
            }
            AstNodeNodeType::CallNew => {
                Self::visit_call_new(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut CallNew);
            }
            AstNodeNodeType::CallRuntime => {
                Self::visit_call_runtime(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut CallRuntime,
                );
            }
            AstNodeNodeType::ClassLiteral => {
                Self::visit_class_literal(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ClassLiteral,
                );
            }
            AstNodeNodeType::CompareOperation => {
                Self::visit_compare_operation(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut CompareOperation,
                );
            }
            AstNodeNodeType::CompoundAssignment => {
                Self::visit_compound_assignment(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut CompoundAssignment,
                );
            }
            AstNodeNodeType::ConditionalChain => {
                Self::visit_conditional_chain(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ConditionalChain,
                );
            }
            AstNodeNodeType::Conditional => {
                Self::visit_conditional(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut Conditional,
                );
            }
            AstNodeNodeType::CountOperation => {
                Self::visit_count_operation(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut CountOperation,
                );
            }
            AstNodeNodeType::EmptyParentheses => {
                Self::visit_empty_parentheses(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut EmptyParentheses,
                );
            }
            AstNodeNodeType::FunctionLiteral => {
                Self::visit_function_literal(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut FunctionLiteral,
                );
            }
            AstNodeNodeType::GetTemplateObject => {
                Self::visit_get_template_object(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut GetTemplateObject,
                );
            }
            AstNodeNodeType::ImportCallExpression => {
                Self::visit_import_call_expression(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ImportCallExpression,
                );
            }
            AstNodeNodeType::Literal => {
                Self::visit_literal(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Literal);
            }
            AstNodeNodeType::NativeFunctionLiteral => {
                Self::visit_native_function_literal(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut NativeFunctionLiteral,
                );
            }
            AstNodeNodeType::OptionalChain => {
                Self::visit_optional_chain(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut OptionalChain,
                );
            }
            AstNodeNodeType::Property => {
                Self::visit_property(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Property);
            }
            AstNodeNodeType::Spread => {
                Self::visit_spread(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Spread);
            }
            AstNodeNodeType::SuperCallReference => {
                Self::visit_super_call_reference(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut SuperCallReference,
                );
            }
            AstNodeNodeType::SuperPropertyReference => {
                Self::visit_super_property_reference(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut SuperPropertyReference,
                );
            }
            AstNodeNodeType::TemplateLiteral => {
                Self::visit_template_literal(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut TemplateLiteral,
                );
            }
            AstNodeNodeType::ThisExpression => {
                Self::visit_this_expression(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ThisExpression,
                );
            }
            AstNodeNodeType::Throw => {
                Self::visit_throw(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Throw);
            }
            AstNodeNodeType::UnaryOperation => {
                Self::visit_unary_operation(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut UnaryOperation,
                );
            }
            AstNodeNodeType::VariableProxy => {
                Self::visit_variable_proxy(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut VariableProxy,
                );
            }
            AstNodeNodeType::Yield => {
                Self::visit_yield(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Yield);
            }
            AstNodeNodeType::YieldStar => {
                Self::visit_yield_star(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut YieldStar,
                );
            }
            AstNodeNodeType::FailureExpression => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
        }
    }
}

impl rt::Destroy for CallPrinter {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallPrinter) { CallPrinter::destroy(this) }
}

impl CallPrinter {
    pub unsafe fn construct(
        this: *mut Self,
        isolate: *mut Isolate,
        is_user_js: bool,
        error_in_spread_args: SpreadErrorInArgsHint,
    ) {
        IncrementalStringBuilder::construct(&raw mut (*this).builder, isolate);
        (*this).isolate = isolate;
        (*this).position = 0;
        (*this).num_prints = 0;
        (*this).found = false;
        (*this).done = false;
        (*this).is_call_error = false;
        (*this).is_iterator_error = false;
        (*this).is_async_iterator_error = false;
        (*this).destructuring_prop = std::ptr::null_mut::<ObjectLiteralProperty>();
        (*this).destructuring_assignment = std::ptr::null_mut::<Assignment>();
        (*this).is_user_js = is_user_js;
        (*this).error_in_spread_args = error_in_spread_args;
        (*this).spread_arg = std::ptr::null_mut::<Expression>();
        (*this).function_kind = FunctionKind::NormalFunction;
        Self::initialize_ast_visitor(this, isolate);
    }

    pub unsafe fn destroy(this: *mut Self) {}

    pub unsafe fn get_error_hint(this: *const Self) -> ErrorHint {
        if (*this).is_call_error {
            if (*this).is_iterator_error {
                return ErrorHint::CallAndNormalIterator;
            }
            if (*this).is_async_iterator_error {
                return ErrorHint::CallAndAsyncIterator;
            }
        } else {
            if (*this).is_iterator_error {
                return ErrorHint::NormalIterator;
            }
            if (*this).is_async_iterator_error {
                return ErrorHint::AsyncIterator;
            }
        }
        ErrorHint::None
    }

    /// The following routine prints the node with position |position| into a
    /// string.
    pub unsafe fn print_function_literal(
        this: *mut Self,
        program: *mut FunctionLiteral,
        position: i32,
    ) -> DirectHandle<String> {
        (*this).num_prints = 0;
        (*this).position = position;
        Self::find(this, program as *mut AstNode, false);
        IncrementalStringBuilder::finish(&raw mut (*this).builder, ShouldThrow::ThrowOnError).to_handle_checked()
    }

    pub unsafe fn find(this: *mut Self, node: *mut AstNode, print: bool) {
        if (*this).found {
            if print {
                let prev_num_prints = (*this).num_prints;
                Self::visit(this, node);
                if prev_num_prints != (*this).num_prints {
                    return;
                }
            }
            Self::print_str(this, c"(intermediate value)".as_ptr());
        } else {
            Self::visit(this, node);
        }
    }

    pub unsafe fn should_print(this: *mut Self) -> bool { (*this).found && !(*this).done }

    pub unsafe fn print(this: *mut Self, c: i8) {
        if !Self::should_print(this) {
            return;
        }
        (*this).num_prints = (*this).num_prints.wrapping_add(1);
        IncrementalStringBuilder::append_character(&raw mut (*this).builder, c as u8);
    }

    pub unsafe fn print_str(this: *mut Self, str_: *const i8) {
        if !Self::should_print(this) {
            return;
        }
        (*this).num_prints = (*this).num_prints.wrapping_add(1);
        IncrementalStringBuilder::append_c_string(&raw mut (*this).builder, str_);
    }

    pub unsafe fn print_string(this: *mut Self, str_: DirectHandle<String>) {
        if !Self::should_print(this) {
            return;
        }
        (*this).num_prints = (*this).num_prints.wrapping_add(1);
        IncrementalStringBuilder::append_string_string(&raw mut (*this).builder, str_);
    }

    pub unsafe fn visit_block(this: *mut Self, node: *mut Block) {
        Self::find_statements(this, Block::statements(node));
    }

    pub unsafe fn visit_variable_declaration(this: *mut Self, node: *mut VariableDeclaration) {}

    pub unsafe fn visit_function_declaration(this: *mut Self, node: *mut FunctionDeclaration) {}

    pub unsafe fn visit_expression_statement(this: *mut Self, node: *mut ExpressionStatement) {
        Self::find(this, (*node).expression() as *mut AstNode, false);
    }

    pub unsafe fn visit_empty_statement(this: *mut Self, node: *mut EmptyStatement) {}

    pub unsafe fn visit_sloppy_block_function_statement(this: *mut Self, node: *mut SloppyBlockFunctionStatement) {
        Self::find(this, SloppyBlockFunctionStatement::statement(node) as *mut AstNode, false);
    }

    pub unsafe fn visit_if_statement(this: *mut Self, node: *mut IfStatement) {
        Self::find(this, IfStatement::condition(node) as *mut AstNode, false);
        Self::find(this, IfStatement::then_statement(node) as *mut AstNode, false);
        if IfStatement::has_else_statement(node) {
            Self::find(this, IfStatement::else_statement(node) as *mut AstNode, false);
        }
    }

    pub unsafe fn visit_continue_statement(this: *mut Self, node: *mut ContinueStatement) {}

    pub unsafe fn visit_break_statement(this: *mut Self, node: *mut BreakStatement) {}

    pub unsafe fn visit_return_statement(this: *mut Self, node: *mut ReturnStatement) {
        Self::find(this, ReturnStatement::expression(node) as *mut AstNode, false);
    }

    pub unsafe fn visit_with_statement(this: *mut Self, node: *mut WithStatement) {
        Self::find(this, WithStatement::expression(node) as *mut AstNode, false);
        Self::find(this, WithStatement::statement(node) as *mut AstNode, false);
    }

    pub unsafe fn visit_switch_statement(this: *mut Self, node: *mut SwitchStatement) {
        Self::find(this, SwitchStatement::tag(node) as *mut AstNode, false);
        let range = SwitchStatement::cases(node);
        for clause in
            rt::values(ZoneList::<*mut CaseClause>::begin_mut(range), ZoneList::<*mut CaseClause>::end_mut(range))
        {
            if !CaseClause::is_default(clause) {
                Self::find(this, CaseClause::label(clause) as *mut AstNode, false);
            }
            Self::find_statements(this, CaseClause::statements(clause));
        }
    }

    pub unsafe fn visit_do_while_statement(this: *mut Self, node: *mut DoWhileStatement) {
        Self::find(this, (*node).base.body() as *mut AstNode, false);
        Self::find(this, DoWhileStatement::cond(node) as *mut AstNode, false);
    }

    pub unsafe fn visit_while_statement(this: *mut Self, node: *mut WhileStatement) {
        Self::find(this, WhileStatement::cond(node) as *mut AstNode, false);
        Self::find(this, (*node).base.body() as *mut AstNode, false);
    }

    pub unsafe fn visit_for_statement(this: *mut Self, node: *mut ForStatement) {
        if !ForStatement::init(node).is_null() {
            Self::find(this, ForStatement::init(node) as *mut AstNode, false);
        }
        if !ForStatement::cond(node).is_null() {
            Self::find(this, ForStatement::cond(node) as *mut AstNode, false);
        }
        if !ForStatement::next(node).is_null() {
            Self::find(this, ForStatement::next(node) as *mut AstNode, false);
        }
        Self::find(this, (*node).base.body() as *mut AstNode, false);
    }

    pub unsafe fn visit_for_in_statement(this: *mut Self, node: *mut ForInStatement) {
        Self::find(this, ForEachStatement::each(node as *const ForEachStatement) as *mut AstNode, false);
        Self::find(this, ForEachStatement::subject(node as *const ForEachStatement) as *mut AstNode, false);
        Self::find(this, (*node).base.base.body() as *mut AstNode, false);
    }

    pub unsafe fn visit_for_of_statement(this: *mut Self, node: *mut ForOfStatement) {
        Self::find(this, ForEachStatement::each(node as *const ForEachStatement) as *mut AstNode, false);
        // Check the subject's position in case there was a GetIterator error.
        let mut was_found = false;
        if (*ForEachStatement::subject(node as *const ForEachStatement)).base.position() == (*this).position {
            (*this).is_async_iterator_error = matches!(ForOfStatement::type_(node), IteratorType::Async);
            (*this).is_iterator_error = !(*this).is_async_iterator_error;
            was_found = !(*this).found;
            if was_found {
                (*this).found = true;
            }
        }
        Self::find(this, ForEachStatement::subject(node as *const ForEachStatement) as *mut AstNode, true);
        if was_found {
            (*this).done = true;
            (*this).found = false;
        }
        Self::find(this, (*node).base.base.body() as *mut AstNode, false);
    }

    pub unsafe fn visit_try_catch_statement(this: *mut Self, node: *mut TryCatchStatement) {
        Self::find(this, &raw mut (*(*node).base.try_block()).base.base.base, false);
        Self::find(this, &raw mut (*TryCatchStatement::catch_block(node)).base.base.base, false);
    }

    pub unsafe fn visit_try_finally_statement(this: *mut Self, node: *mut TryFinallyStatement) {
        Self::find(this, &raw mut (*(*node).base.try_block()).base.base.base, false);
        Self::find(this, &raw mut (*TryFinallyStatement::finally_block(node)).base.base.base, false);
    }

    pub unsafe fn visit_debugger_statement(this: *mut Self, node: *mut DebuggerStatement) {}

    pub unsafe fn visit_function_literal(this: *mut Self, node: *mut FunctionLiteral) {
        let last_function_kind = (*this).function_kind;
        (*this).function_kind = FunctionLiteral::kind(node);
        Self::find_statements(this, FunctionLiteral::body(node));
        (*this).function_kind = last_function_kind;
    }

    pub unsafe fn visit_class_literal(this: *mut Self, node: *mut ClassLiteral) {
        if !ClassLiteral::extends(node).is_null() {
            Self::find(this, ClassLiteral::extends(node) as *mut AstNode, false);
        }
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralProperty>::length(ClassLiteral::public_members(node)) {
            Self::find(
                this,
                (**ZoneList::<*mut ClassLiteralProperty>::at(ClassLiteral::public_members(node), i)).base.value()
                    as *mut AstNode,
                false,
            );
            i += 1;
        }
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralProperty>::length(ClassLiteral::private_members(node)) {
            Self::find(
                this,
                (**ZoneList::<*mut ClassLiteralProperty>::at(ClassLiteral::private_members(node), i)).base.value()
                    as *mut AstNode,
                false,
            );
            i += 1;
        }
    }

    pub unsafe fn visit_initialize_class_members_statement(
        this: *mut Self,
        node: *mut InitializeClassMembersStatement,
    ) {
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralProperty>::length((*node).fields()) {
            Self::find(
                this,
                (**ZoneList::<*mut ClassLiteralProperty>::at((*node).fields(), i)).base.value() as *mut AstNode,
                false,
            );
            i += 1;
        }
    }

    pub unsafe fn visit_initialize_class_static_elements_statement(
        this: *mut Self,
        node: *mut InitializeClassStaticElementsStatement,
    ) {
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralStaticElement>::length((*node).elements()) {
            let element = *ZoneList::<*mut ClassLiteralStaticElement>::at((*node).elements(), i);
            if matches!((*element).kind(), ClassLiteralStaticElementKind::PROPERTY) {
                Self::find(this, (*(*element).property()).base.value() as *mut AstNode, false);
            } else {
                Self::find(this, &raw mut (*(*element).static_block()).base.base.base, false);
            }
            i += 1;
        }
    }

    pub unsafe fn visit_auto_accessor_getter_body(this: *mut Self, node: *mut AutoAccessorGetterBody) {}

    pub unsafe fn visit_auto_accessor_setter_body(this: *mut Self, node: *mut AutoAccessorSetterBody) {}

    pub unsafe fn visit_native_function_literal(this: *mut Self, node: *mut NativeFunctionLiteral) {}

    pub unsafe fn visit_conditional_chain(this: *mut Self, node: *mut ConditionalChain) {
        let mut i: usize = 0;
        while i < ConditionalChain::conditional_chain_length(node) {
            Self::find(this, ConditionalChain::condition_at(node, i) as *mut AstNode, false);
            Self::find(this, ConditionalChain::then_expression_at(node, i) as *mut AstNode, false);
            i += 1;
        }
        Self::find(this, ConditionalChain::else_expression(node) as *mut AstNode, false);
    }

    pub unsafe fn visit_conditional(this: *mut Self, node: *mut Conditional) {
        Self::find(this, Conditional::condition(node) as *mut AstNode, false);
        Self::find(this, Conditional::then_expression(node) as *mut AstNode, false);
        Self::find(this, Conditional::else_expression(node) as *mut AstNode, false);
    }

    pub unsafe fn visit_literal(this: *mut Self, node: *mut Literal) {
        if !Self::should_print(this) {
            return;
        }
        // TODO(adamk): Teach Literal how to print its values without
        // allocating on the heap.
        Self::print_literal(this, Literal::build_value::<Isolate, Factory>(node, (*this).isolate), true);
    }

    pub unsafe fn visit_regexp_literal(this: *mut Self, node: *mut RegExpLiteral) {
        Self::print_str(this, c"/".as_ptr());
        Self::print_literal(
            this,
            DirectHandle::<Object>::from_direct_handle_internalized_string(RegExpLiteral::pattern(node)),
            false,
        );
        Self::print_str(this, c"/".as_ptr());
        if (RegExpLiteral::flags(node) & RegExp::HAS_INDICES as i32) != 0 {
            Self::print(this, b'd' as i8);
        }
        if (RegExpLiteral::flags(node) & RegExp::GLOBAL as i32) != 0 {
            Self::print(this, b'g' as i8);
        }
        if (RegExpLiteral::flags(node) & RegExp::IGNORE_CASE as i32) != 0 {
            Self::print(this, b'i' as i8);
        }
        if (RegExpLiteral::flags(node) & RegExp::LINEAR as i32) != 0 {
            Self::print(this, b'l' as i8);
        }
        if (RegExpLiteral::flags(node) & RegExp::MULTILINE as i32) != 0 {
            Self::print(this, b'm' as i8);
        }
        if (RegExpLiteral::flags(node) & RegExp::DOT_ALL as i32) != 0 {
            Self::print(this, b's' as i8);
        }
        if (RegExpLiteral::flags(node) & RegExp::UNICODE as i32) != 0 {
            Self::print(this, b'u' as i8);
        }
        if (RegExpLiteral::flags(node) & RegExp::UNICODE_SETS as i32) != 0 {
            Self::print(this, b'v' as i8);
        }
        if (RegExpLiteral::flags(node) & RegExp::STICKY as i32) != 0 {
            Self::print(this, b'y' as i8);
        }
    }

    pub unsafe fn visit_object_literal(this: *mut Self, node: *mut ObjectLiteral) {
        Self::print_str(this, c"{".as_ptr());
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ObjectLiteralProperty>::length(ObjectLiteral::properties(node)) {
            Self::find(
                this,
                (**ZoneList::<*mut ObjectLiteralProperty>::at(ObjectLiteral::properties(node), i)).base.value()
                    as *mut AstNode,
                false,
            );
            i += 1;
        }
        Self::print_str(this, c"}".as_ptr());
    }

    pub unsafe fn visit_array_literal(this: *mut Self, node: *mut ArrayLiteral) {
        Self::print_str(this, c"[".as_ptr());
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Expression>::length(ArrayLiteral::values(node)) {
            if i != 0 {
                Self::print_str(this, c",".as_ptr());
            }
            let subexpr = *ZoneList::<*mut Expression>::at(ArrayLiteral::values(node), i);
            let spread = AstNode::as_spread(subexpr as *mut AstNode);
            if !spread.is_null() && !(*this).found && (*this).position == (*Spread::expression(spread)).base.position()
            {
                (*this).found = true;
                (*this).is_iterator_error = true;
                Self::find(this, Spread::expression(spread) as *mut AstNode, true);
                (*this).done = true;
                return;
            }
            Self::find(this, subexpr as *mut AstNode, true);
            i += 1;
        }
        Self::print_str(this, c"]".as_ptr());
    }

    pub unsafe fn visit_variable_proxy(this: *mut Self, node: *mut VariableProxy) {
        if (*this).is_user_js {
            Self::print_literal(
                this,
                DirectHandle::<Object>::from_direct_handle_internalized_string(VariableProxy::name(node)),
                false,
            );
        } else {
            // Variable names of non-user code are meaningless due to minification.
            Self::print_str(this, c"(var)".as_ptr());
        }
    }

    pub unsafe fn visit_assignment(this: *mut Self, node: *mut Assignment) {
        let mut was_found = false;
        if (*Assignment::target(node)).base.is_object_literal() {
            let target = AstNode::as_object_literal_mut(Assignment::target(node) as *mut AstNode);
            if (*target).base.base.base.base.position() == (*this).position {
                was_found = !(*this).found;
                (*this).found = true;
                (*this).destructuring_assignment = node;
            } else {
                let range = ObjectLiteral::properties(target);
                for prop in rt::values(
                    ZoneList::<*mut ObjectLiteralProperty>::begin_mut(range),
                    ZoneList::<*mut ObjectLiteralProperty>::end_mut(range),
                ) {
                    if (*(*prop).base.value()).base.position() == (*this).position {
                        was_found = !(*this).found;
                        (*this).found = true;
                        (*this).destructuring_prop = prop;
                        (*this).destructuring_assignment = node;
                        break;
                    }
                }
            }
        }
        if !was_found {
            if (*this).found {
                Self::find(this, Assignment::target(node) as *mut AstNode, true);
                return;
            }
            Self::find(this, Assignment::target(node) as *mut AstNode, false);
            if (*Assignment::target(node)).base.is_array_literal() {
                // Special case the visit for destructuring array assignment.
                if (*Assignment::value(node)).base.position() == (*this).position {
                    (*this).is_iterator_error = true;
                    was_found = !(*this).found;
                    (*this).found = true;
                }
                Self::find(this, Assignment::value(node) as *mut AstNode, true);
            } else {
                Self::find(this, Assignment::value(node) as *mut AstNode, false);
            }
        } else {
            Self::find(this, Assignment::value(node) as *mut AstNode, true);
        }
        if was_found {
            (*this).done = true;
            (*this).found = false;
        }
    }

    pub unsafe fn visit_compound_assignment(this: *mut Self, node: *mut CompoundAssignment) {
        Self::visit_assignment(this, node as *mut Assignment);
    }

    pub unsafe fn visit_yield(this: *mut Self, node: *mut Yield) {
        Self::find(this, (*node).base.expression() as *mut AstNode, false);
    }

    pub unsafe fn visit_yield_star(this: *mut Self, node: *mut YieldStar) {
        if !(*this).found && (*this).position == (*(*node).base.expression()).base.position() {
            (*this).found = true;
            if is_async_function((*this).function_kind) {
                (*this).is_async_iterator_error = true;
            } else {
                (*this).is_iterator_error = true;
            }
            Self::print_str(this, c"yield* ".as_ptr());
        }
        Self::find(this, (*node).base.expression() as *mut AstNode, false);
    }

    pub unsafe fn visit_await(this: *mut Self, node: *mut Await) {
        Self::find(this, (*node).base.expression() as *mut AstNode, false);
    }

    pub unsafe fn visit_throw(this: *mut Self, node: *mut Throw) {
        Self::find(this, (*node).exception() as *mut AstNode, false);
    }

    pub unsafe fn visit_optional_chain(this: *mut Self, node: *mut OptionalChain) {
        Self::find(this, (*node).expression() as *mut AstNode, false);
    }

    pub unsafe fn visit_property(this: *mut Self, node: *mut Property) {
        let key = Property::key(node);
        let literal = AstNode::as_literal_mut(key as *mut AstNode);
        if !literal.is_null()
            && is_internalized_string(Literal::build_value::<Isolate, Factory>(literal, (*this).isolate).deref_object())
        {
            Self::find(this, Property::obj(node) as *mut AstNode, true);
            if Property::is_optional_chain_link(node) {
                Self::print_str(this, c"?".as_ptr());
            }
            Self::print_str(this, c".".as_ptr());
            // TODO(adamk): Teach Literal how to print its values without
            // allocating on the heap.
            if !Self::should_print(this) {
                return;
            }
            Self::print_literal(this, Literal::build_value::<Isolate, Factory>(literal, (*this).isolate), false);
        } else {
            Self::find(this, Property::obj(node) as *mut AstNode, true);
            if Property::is_optional_chain_link(node) {
                Self::print_str(this, c"?.".as_ptr());
            }
            Self::print_str(this, c"[".as_ptr());
            Self::find(this, key as *mut AstNode, true);
            Self::print_str(this, c"]".as_ptr());
        }
    }

    pub unsafe fn visit_call(this: *mut Self, node: *mut Call) {
        let mut was_found = false;
        if (*node).base.base.base.position() == (*this).position {
            if matches!((*this).error_in_spread_args, SpreadErrorInArgsHint::ErrorInArgs)
                && !ZoneList::<*mut Expression>::is_empty(CallBase::arguments(node as *const CallBase))
            {
                let spread =
                    AstNode::as_spread(*ZoneList::<*mut Expression>::last(CallBase::arguments(node as *const CallBase))
                        as *mut AstNode) as *const Spread;
                if !spread.is_null() {
                    (*this).found = true;
                    (*this).spread_arg = Spread::expression(spread);
                    Self::find(this, (*this).spread_arg as *mut AstNode, true);
                    (*this).done = true;
                    (*this).found = false;
                    return;
                }
            }
            (*this).is_call_error = true;
            was_found = !(*this).found;
        }
        if was_found {
            // Bail out if the error is caused by a direct call to a variable in
            // non-user JS code. The variable name is meaningless due to minification.
            if !(*this).is_user_js && (*CallBase::expression(node as *const CallBase)).base.is_variable_proxy() {
                (*this).done = true;
                return;
            }
            (*this).found = true;
        }
        Self::find(this, CallBase::expression(node as *const CallBase) as *mut AstNode, true);
        if !was_found && !(*this).is_iterator_error {
            Self::print_str(this, c"(...)".as_ptr());
        }
        Self::find_arguments(this, CallBase::arguments(node as *const CallBase));
        if was_found {
            (*this).done = true;
            (*this).found = false;
        }
    }

    pub unsafe fn visit_call_new(this: *mut Self, node: *mut CallNew) {
        let mut was_found = false;
        if (*node).base.base.base.position() == (*this).position {
            if matches!((*this).error_in_spread_args, SpreadErrorInArgsHint::ErrorInArgs)
                && !ZoneList::<*mut Expression>::is_empty(CallBase::arguments(node as *const CallBase))
            {
                let spread =
                    AstNode::as_spread(*ZoneList::<*mut Expression>::last(CallBase::arguments(node as *const CallBase))
                        as *mut AstNode) as *const Spread;
                if !spread.is_null() {
                    (*this).found = true;
                    (*this).spread_arg = Spread::expression(spread);
                    Self::find(this, (*this).spread_arg as *mut AstNode, true);
                    (*this).done = true;
                    (*this).found = false;
                    return;
                }
            }
            (*this).is_call_error = true;
            was_found = !(*this).found;
        }
        if was_found {
            // Bail out if the error is caused by a direct call to a variable in
            // non-user JS code. The variable name is meaningless due to minification.
            if !(*this).is_user_js && (*CallBase::expression(node as *const CallBase)).base.is_variable_proxy() {
                (*this).done = true;
                return;
            }
            (*this).found = true;
        }
        Self::find(
            this,
            CallBase::expression(node as *const CallBase) as *mut AstNode,
            was_found || (*this).is_iterator_error,
        );
        Self::find_arguments(this, CallBase::arguments(node as *const CallBase));
        if was_found {
            (*this).done = true;
            (*this).found = false;
        }
    }

    pub unsafe fn visit_call_runtime(this: *mut Self, node: *mut CallRuntime) {
        Self::find_arguments(this, CallRuntime::arguments(node));
    }

    pub unsafe fn visit_super_call_forward_args(this: *mut Self, node: *mut SuperCallForwardArgs) {
        Self::find(this, &raw mut (*(*node).expression()).base.base, true);
        Self::print_str(this, c"(...forwarded args...)".as_ptr());
    }

    pub unsafe fn visit_unary_operation(this: *mut Self, node: *mut UnaryOperation) {
        let op = (*node).op();
        let needs_space = matches!(op, TokenValue::Delete | TokenValue::TypeOf | TokenValue::Void);
        Self::print_str(this, c"(".as_ptr());
        Self::print_str(this, Token::string(op));
        if needs_space {
            Self::print_str(this, c" ".as_ptr());
        }
        Self::find(this, (*node).expression() as *mut AstNode, true);
        Self::print_str(this, c")".as_ptr());
    }

    pub unsafe fn visit_count_operation(this: *mut Self, node: *mut CountOperation) {
        Self::print_str(this, c"(".as_ptr());
        if (*node).is_prefix() {
            Self::print_str(this, Token::string((*node).op()));
        }
        Self::find(this, (*node).expression() as *mut AstNode, true);
        if (*node).is_postfix() {
            Self::print_str(this, Token::string((*node).op()));
        }
        Self::print_str(this, c")".as_ptr());
    }

    pub unsafe fn visit_binary_operation(this: *mut Self, node: *mut BinaryOperation) {
        Self::print_str(this, c"(".as_ptr());
        Self::find(this, BinaryOperation::left(node) as *mut AstNode, true);
        Self::print_str(this, c" ".as_ptr());
        Self::print_str(this, Token::string(BinaryOperation::op(node)));
        Self::print_str(this, c" ".as_ptr());
        Self::find(this, BinaryOperation::right(node) as *mut AstNode, true);
        Self::print_str(this, c")".as_ptr());
    }

    pub unsafe fn visit_nary_operation(this: *mut Self, node: *mut NaryOperation) {
        Self::print_str(this, c"(".as_ptr());
        Self::find(this, NaryOperation::first(node) as *mut AstNode, true);
        let mut i: usize = 0;
        while i < NaryOperation::subsequent_length(node) {
            Self::print_str(this, c" ".as_ptr());
            Self::print_str(this, Token::string(NaryOperation::op(node)));
            Self::print_str(this, c" ".as_ptr());
            Self::find(this, NaryOperation::subsequent(node, i) as *mut AstNode, true);
            i += 1;
        }
        Self::print_str(this, c")".as_ptr());
    }

    pub unsafe fn visit_compare_operation(this: *mut Self, node: *mut CompareOperation) {
        Self::print_str(this, c"(".as_ptr());
        Self::find(this, CompareOperation::left(node) as *mut AstNode, true);
        Self::print_str(this, c" ".as_ptr());
        Self::print_str(this, Token::string(CompareOperation::op(node)));
        Self::print_str(this, c" ".as_ptr());
        Self::find(this, CompareOperation::right(node) as *mut AstNode, true);
        Self::print_str(this, c")".as_ptr());
    }

    pub unsafe fn visit_spread(this: *mut Self, node: *mut Spread) {
        Self::print_str(this, c"(...".as_ptr());
        Self::find(this, Spread::expression(node) as *mut AstNode, true);
        Self::print_str(this, c")".as_ptr());
    }

    pub unsafe fn visit_empty_parentheses(this: *mut Self, node: *mut EmptyParentheses) { unreachable!() }

    pub unsafe fn visit_get_template_object(this: *mut Self, node: *mut GetTemplateObject) {}

    pub unsafe fn visit_template_literal(this: *mut Self, node: *mut TemplateLiteral) {
        let range = TemplateLiteral::substitutions(node);
        for substitution in
            rt::values(ZoneList::<*mut Expression>::begin(range), ZoneList::<*mut Expression>::end(range))
        {
            Self::find(this, substitution as *mut AstNode, true);
        }
    }

    pub unsafe fn visit_import_call_expression(this: *mut Self, node: *mut ImportCallExpression) {
        Self::print_str(this, c"import".as_ptr());
        match ImportCallExpression::phase(node) {
            ModuleImportPhase::Source => {
                Self::print_str(this, c".source".as_ptr());
            }
            ModuleImportPhase::Defer => {
                Self::print_str(this, c".defer".as_ptr());
            }
            ModuleImportPhase::Evaluation => {}
        }
        Self::print_str(this, c"(".as_ptr());
        Self::find(this, ImportCallExpression::specifier(node) as *mut AstNode, true);
        if !ImportCallExpression::import_options(node).is_null() {
            Self::print_str(this, c", ".as_ptr());
            Self::find(this, ImportCallExpression::import_options(node) as *mut AstNode, true);
        }
        Self::print_str(this, c")".as_ptr());
    }

    pub unsafe fn visit_this_expression(this: *mut Self, node: *mut ThisExpression) {
        Self::print_str(this, c"this".as_ptr());
    }

    pub unsafe fn visit_super_property_reference(this: *mut Self, node: *mut SuperPropertyReference) {}

    pub unsafe fn visit_super_call_reference(this: *mut Self, node: *mut SuperCallReference) {
        Self::print_str(this, c"super".as_ptr());
    }

    pub unsafe fn find_statements(this: *mut Self, statements: *const ZoneList<*mut Statement>) {
        if statements.is_null() {
            return;
        }
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Statement>::length(statements) {
            Self::find(this, *ZoneList::<*mut Statement>::at(statements, i) as *mut AstNode, false);
            i += 1;
        }
    }

    pub unsafe fn find_arguments(this: *mut Self, arguments: *const ZoneList<*mut Expression>) {
        if (*this).found {
            return;
        }
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Expression>::length(arguments) {
            Self::find(this, *ZoneList::<*mut Expression>::at(arguments, i) as *mut AstNode, false);
            i += 1;
        }
    }

    pub unsafe fn print_literal(this: *mut Self, value: DirectHandle<Object>, quote: bool) {
        if !Self::should_print(this) {
            return;
        }
        if is_any_hole(value.deref_object()) {
            // Holes can occur in array literals, and should show up as empty entries.
            Self::print_str(this, rt::EMPTY.as_ptr());
        } else if is_string(value.deref_object()) {
            if quote {
                Self::print_str(this, c"\"".as_ptr());
            }
            Self::print_string(this, cast::<DirectHandle<Object>, DirectHandle<String>, String, Object>(value));
            if quote {
                Self::print_str(this, c"\"".as_ptr());
            }
        } else if is_null_object(value.deref_object()) {
            Self::print_str(this, c"null".as_ptr());
        } else if is_true_object(value.deref_object()) {
            Self::print_str(this, c"true".as_ptr());
        } else if is_false_object(value.deref_object()) {
            Self::print_str(this, c"false".as_ptr());
        } else if is_undefined_object(value.deref_object()) {
            Self::print_str(this, c"undefined".as_ptr());
        } else if is_number(value.deref_object()) {
            Self::print_string(
                this,
                DirectHandle::<String>::from_handle(FactoryBase::<Factory>::number_to_string_with_number(
                    Isolate::factory((*this).isolate) as *mut FactoryBase<Factory>,
                    value,
                    NumberCacheMode::Both,
                )),
            );
        } else if is_symbol(value.deref_object()) {
            // Symbols can only occur as literals if they were inserted by the parser.
            Self::print_literal(
                this,
                DirectHandle::<Object>::from_direct_handle_string(direct_handle_tagged::<
                    TaggedUnion<Union<String, Undefined>>,
                    Union<String, Undefined>,
                >(
                    Symbol::description(
                        cast::<DirectHandle<Object>, DirectHandle<Symbol>, Symbol, Object>(value)
                            .arrow()
                            .arrow()
                            .arrow(),
                    ),
                    (*this).isolate,
                )),
                false,
            );
        }
    }

    pub unsafe fn print_literal_ast_raw_string(this: *mut Self, value: *const AstRawString, quote: bool) {
        Self::print_literal(
            this,
            DirectHandle::<Object>::from_handle_internalized_string(AstRawString::string(value)),
            quote,
        );
    }
}

// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/prettyprinter.cc, src/ast/prettyprinter.h

use crate::include::v8_callbacks::ModuleImportPhase;
use crate::include::v8_regexp::RegExp;
use crate::src::ast::ast::{
    ArrayLiteral, Assignment, AstNode, AstNodeNodeType, AstVisitor, AutoAccessorGetterBody, AutoAccessorSetterBody,
    Await, BinaryOperation, Block, BreakStatement, Call, CallNew, CallRuntime, ClassLiteral,
    ClassLiteralStaticElementKind, CompareOperation, CompoundAssignment, Conditional, ConditionalChain,
    ContinueStatement, CountOperation, DebuggerStatement, DoWhileStatement, EmptyParentheses, EmptyStatement,
    Expression, ExpressionStatement, ForInStatement, ForOfStatement, ForStatement, FunctionDeclaration,
    FunctionLiteral, GetTemplateObject, IfStatement, ImportCallExpression, InitializeClassMembersStatement,
    InitializeClassStaticElementsStatement, IteratorType, Literal, NaryOperation, NativeFunctionLiteral, ObjectLiteral,
    ObjectLiteralProperty, OptionalChain, Property, RegExpLiteral, ReturnStatement, SloppyBlockFunctionStatement,
    Spread, Statement, SuperCallForwardArgs, SuperCallReference, SuperPropertyReference, SwitchStatement,
    TemplateLiteral, ThisExpression, Throw, TryCatchStatement, TryFinallyStatement, UnaryOperation,
    VariableDeclaration, VariableProxy, WhileStatement, WithStatement, Yield, YieldStar,
};
use crate::src::ast::ast_value_factory::AstRawString;
use crate::src::base::logging::{unreachable, v8_fatal};
use crate::src::common::globals::ShouldThrow;
use crate::src::execution::isolate::Isolate;
use crate::src::handles::handles::{DirectHandle, Handle, direct_handle_tagged};
use crate::src::heap::factory_base::NumberCacheMode;
use crate::src::objects::casting::cast;
use crate::src::objects::function_kind::{FunctionKind, is_async_function};
use crate::src::objects::heap_object::{is_internalized_string, is_string, is_symbol};
use crate::src::objects::name::Symbol;
use crate::src::objects::object_predicates::is_number;
use crate::src::objects::objects::Object;
use crate::src::objects::oddball_predicates::{
    is_any_hole, is_false_object, is_null_object, is_true_object, is_undefined_object,
};
use crate::src::objects::string::String;
use crate::src::parsing::token::{Token, TokenValue};
use crate::src::strings::string_builder::IncrementalStringBuilder;
use crate::src::utils::utils::get_current_stack_position;
use crate::src::zone::zone_list::ZoneList;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallPrinter {
    pub isolate: Ptr<Isolate>,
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
    pub destructuring_prop: Ptr<ObjectLiteralProperty>,
    pub destructuring_assignment: Ptr<Assignment>,
    pub spread_arg: Ptr<Expression>,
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
    pub unsafe fn spread_arg(&self) -> Ptr<Expression> { self.spread_arg }

    #[inline]
    pub unsafe fn destructuring_prop(&self) -> Ptr<ObjectLiteralProperty> { self.destructuring_prop }

    #[inline]
    pub unsafe fn destructuring_assignment(&self) -> Ptr<Assignment> { self.destructuring_assignment }

    #[inline]
    pub unsafe fn check_stack_overflow(&self) -> bool {
        if self.stack_overflow {
            return true;
        }
        if get_current_stack_position() < self.stack_limit {
            self.m().stack_overflow = true;
            return true;
        }
        false
    }

    #[inline]
    pub unsafe fn initialize_ast_visitor(&self, isolate: Ptr<Isolate>) {
        self.m().stack_limit = isolate.stack_guard().real_climit();
        self.m().stack_overflow = false;
    }

    #[inline]
    pub unsafe fn visit(&self, node: Ptr<AstNode>) {
        if self.check_stack_overflow() {
            return;
        }
        self.visit_no_stack_overflow_check(node);
    }

    #[inline]
    pub unsafe fn visit_no_stack_overflow_check(&self, node: Ptr<AstNode>) {
        match node.node_type() {
            AstNodeNodeType::VariableDeclaration => {
                self.impl_().visit_variable_declaration(node.cast());
            }
            AstNodeNodeType::FunctionDeclaration => {
                self.impl_().visit_function_declaration(node.cast());
            }
            AstNodeNodeType::DoWhileStatement => {
                self.impl_().visit_do_while_statement(node.cast());
            }
            AstNodeNodeType::WhileStatement => {
                self.impl_().visit_while_statement(node.cast());
            }
            AstNodeNodeType::ForStatement => {
                self.impl_().visit_for_statement(node.cast());
            }
            AstNodeNodeType::ForInStatement => {
                self.impl_().visit_for_in_statement(node.cast());
            }
            AstNodeNodeType::ForOfStatement => {
                self.impl_().visit_for_of_statement(node.cast());
            }
            AstNodeNodeType::Block => {
                self.impl_().visit_block(node.cast());
            }
            AstNodeNodeType::SwitchStatement => {
                self.impl_().visit_switch_statement(node.cast());
            }
            AstNodeNodeType::ExpressionStatement => {
                self.impl_().visit_expression_statement(node.cast());
            }
            AstNodeNodeType::EmptyStatement => {
                self.impl_().visit_empty_statement(node.cast());
            }
            AstNodeNodeType::SloppyBlockFunctionStatement => {
                self.impl_().visit_sloppy_block_function_statement(node.cast());
            }
            AstNodeNodeType::IfStatement => {
                self.impl_().visit_if_statement(node.cast());
            }
            AstNodeNodeType::ContinueStatement => {
                self.impl_().visit_continue_statement(node.cast());
            }
            AstNodeNodeType::BreakStatement => {
                self.impl_().visit_break_statement(node.cast());
            }
            AstNodeNodeType::ReturnStatement => {
                self.impl_().visit_return_statement(node.cast());
            }
            AstNodeNodeType::WithStatement => {
                self.impl_().visit_with_statement(node.cast());
            }
            AstNodeNodeType::TryCatchStatement => {
                self.impl_().visit_try_catch_statement(node.cast());
            }
            AstNodeNodeType::TryFinallyStatement => {
                self.impl_().visit_try_finally_statement(node.cast());
            }
            AstNodeNodeType::DebuggerStatement => {
                self.impl_().visit_debugger_statement(node.cast());
            }
            AstNodeNodeType::InitializeClassMembersStatement => {
                self.impl_().visit_initialize_class_members_statement(node.cast());
            }
            AstNodeNodeType::InitializeClassStaticElementsStatement => {
                self.impl_().visit_initialize_class_static_elements_statement(node.cast());
            }
            AstNodeNodeType::AutoAccessorGetterBody => {
                self.impl_().visit_auto_accessor_getter_body(node.cast());
            }
            AstNodeNodeType::AutoAccessorSetterBody => {
                self.impl_().visit_auto_accessor_setter_body(node.cast());
            }
            AstNodeNodeType::RegExpLiteral => {
                self.impl_().visit_regexp_literal(node.cast());
            }
            AstNodeNodeType::ObjectLiteral => {
                self.impl_().visit_object_literal(node.cast());
            }
            AstNodeNodeType::ArrayLiteral => {
                self.impl_().visit_array_literal(node.cast());
            }
            AstNodeNodeType::Assignment => {
                self.impl_().visit_assignment(node.cast());
            }
            AstNodeNodeType::Await => {
                self.impl_().visit_await(node.cast());
            }
            AstNodeNodeType::BinaryOperation => {
                self.impl_().visit_binary_operation(node.cast());
            }
            AstNodeNodeType::NaryOperation => {
                self.impl_().visit_nary_operation(node.cast());
            }
            AstNodeNodeType::Call => {
                self.impl_().visit_call(node.cast());
            }
            AstNodeNodeType::SuperCallForwardArgs => {
                self.impl_().visit_super_call_forward_args(node.cast());
            }
            AstNodeNodeType::CallNew => {
                self.impl_().visit_call_new(node.cast());
            }
            AstNodeNodeType::CallRuntime => {
                self.impl_().visit_call_runtime(node.cast());
            }
            AstNodeNodeType::ClassLiteral => {
                self.impl_().visit_class_literal(node.cast());
            }
            AstNodeNodeType::CompareOperation => {
                self.impl_().visit_compare_operation(node.cast());
            }
            AstNodeNodeType::CompoundAssignment => {
                self.impl_().visit_compound_assignment(node.cast());
            }
            AstNodeNodeType::ConditionalChain => {
                self.impl_().visit_conditional_chain(node.cast());
            }
            AstNodeNodeType::Conditional => {
                self.impl_().visit_conditional(node.cast());
            }
            AstNodeNodeType::CountOperation => {
                self.impl_().visit_count_operation(node.cast());
            }
            AstNodeNodeType::EmptyParentheses => {
                self.impl_().visit_empty_parentheses(node.cast());
            }
            AstNodeNodeType::FunctionLiteral => {
                self.impl_().visit_function_literal(node.cast());
            }
            AstNodeNodeType::GetTemplateObject => {
                self.impl_().visit_get_template_object(node.cast());
            }
            AstNodeNodeType::ImportCallExpression => {
                self.impl_().visit_import_call_expression(node.cast());
            }
            AstNodeNodeType::Literal => {
                self.impl_().visit_literal(node.cast());
            }
            AstNodeNodeType::NativeFunctionLiteral => {
                self.impl_().visit_native_function_literal(node.cast());
            }
            AstNodeNodeType::OptionalChain => {
                self.impl_().visit_optional_chain(node.cast());
            }
            AstNodeNodeType::Property => {
                self.impl_().visit_property(node.cast());
            }
            AstNodeNodeType::Spread => {
                self.impl_().visit_spread(node.cast());
            }
            AstNodeNodeType::SuperCallReference => {
                self.impl_().visit_super_call_reference(node.cast());
            }
            AstNodeNodeType::SuperPropertyReference => {
                self.impl_().visit_super_property_reference(node.cast());
            }
            AstNodeNodeType::TemplateLiteral => {
                self.impl_().visit_template_literal(node.cast());
            }
            AstNodeNodeType::ThisExpression => {
                self.impl_().visit_this_expression(node.cast());
            }
            AstNodeNodeType::Throw => {
                self.impl_().visit_throw(node.cast());
            }
            AstNodeNodeType::UnaryOperation => {
                self.impl_().visit_unary_operation(node.cast());
            }
            AstNodeNodeType::VariableProxy => {
                self.impl_().visit_variable_proxy(node.cast());
            }
            AstNodeNodeType::Yield => {
                self.impl_().visit_yield(node.cast());
            }
            AstNodeNodeType::YieldStar => {
                self.impl_().visit_yield_star(node.cast());
            }
            AstNodeNodeType::FailureExpression => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
        }
    }
}

impl rt::Destroy for CallPrinter {
    #[inline(always)]
    unsafe fn destroy(this: *mut CallPrinter) { CallPrinter::destroy(&*this) }
}

rt::derives!(CallPrinter as AstVisitor<CallPrinter>);

impl CallPrinter {
    pub unsafe fn construct(
        &self,
        isolate: Ptr<Isolate>,
        is_user_js: bool,
        error_in_spread_args: SpreadErrorInArgsHint,
    ) {
        self.builder.construct(isolate);
        self.m().isolate = isolate;
        self.m().position = 0;
        self.m().num_prints = 0;
        self.m().found = false;
        self.m().done = false;
        self.m().is_call_error = false;
        self.m().is_iterator_error = false;
        self.m().is_async_iterator_error = false;
        self.m().destructuring_prop = Ptr::null();
        self.m().destructuring_assignment = Ptr::null();
        self.m().is_user_js = is_user_js;
        self.m().error_in_spread_args = error_in_spread_args;
        self.m().spread_arg = Ptr::null();
        self.m().function_kind = FunctionKind::NormalFunction;
        self.initialize_ast_visitor(isolate);
    }

    pub unsafe fn destroy(&self) {}

    pub unsafe fn get_error_hint(&self) -> ErrorHint {
        if self.is_call_error {
            if self.is_iterator_error {
                return ErrorHint::CallAndNormalIterator;
            }
            if self.is_async_iterator_error {
                return ErrorHint::CallAndAsyncIterator;
            }
        } else {
            if self.is_iterator_error {
                return ErrorHint::NormalIterator;
            }
            if self.is_async_iterator_error {
                return ErrorHint::AsyncIterator;
            }
        }
        ErrorHint::None
    }

    /// The following routine prints the node with position |position| into a
    /// string.
    pub unsafe fn print_function_literal(&self, program: Ptr<FunctionLiteral>, position: i32) -> DirectHandle<String> {
        self.m().num_prints = 0;
        self.m().position = position;
        self.find(program.cast(), false);
        self.builder.finish(ShouldThrow::ThrowOnError).to_handle_checked()
    }

    pub unsafe fn find(&self, node: Ptr<AstNode>, print: bool) {
        if self.found {
            if print {
                let prev_num_prints = self.num_prints;
                self.visit(node);
                if prev_num_prints != self.num_prints {
                    return;
                }
            }
            self.print_str(c"(intermediate value)".p());
        } else {
            self.visit(node);
        }
    }

    pub unsafe fn should_print(&self) -> bool { self.found && !self.done }

    pub unsafe fn print(&self, c: i8) {
        if !self.should_print() {
            return;
        }
        self.m().num_prints = self.num_prints.wrapping_add(1);
        self.builder.append_character(c as u8);
    }

    pub unsafe fn print_str(&self, str_: Ptr<i8>) {
        if !self.should_print() {
            return;
        }
        self.m().num_prints = self.num_prints.wrapping_add(1);
        self.builder.append_c_string(str_);
    }

    pub unsafe fn print_string(&self, str_: DirectHandle<String>) {
        if !self.should_print() {
            return;
        }
        self.m().num_prints = self.num_prints.wrapping_add(1);
        self.builder.append_string_string(str_);
    }

    pub unsafe fn visit_block(&self, node: Ptr<Block>) { self.find_statements(node.statements()); }

    pub unsafe fn visit_variable_declaration(&self, node: Ptr<VariableDeclaration>) {}

    pub unsafe fn visit_function_declaration(&self, node: Ptr<FunctionDeclaration>) {}

    pub unsafe fn visit_expression_statement(&self, node: Ptr<ExpressionStatement>) {
        self.find(node.expression().cast(), false);
    }

    pub unsafe fn visit_empty_statement(&self, node: Ptr<EmptyStatement>) {}

    pub unsafe fn visit_sloppy_block_function_statement(&self, node: Ptr<SloppyBlockFunctionStatement>) {
        self.find(node.statement().cast(), false);
    }

    pub unsafe fn visit_if_statement(&self, node: Ptr<IfStatement>) {
        self.find(node.condition().cast(), false);
        self.find(node.then_statement().cast(), false);
        if node.has_else_statement() {
            self.find(node.else_statement().cast(), false);
        }
    }

    pub unsafe fn visit_continue_statement(&self, node: Ptr<ContinueStatement>) {}

    pub unsafe fn visit_break_statement(&self, node: Ptr<BreakStatement>) {}

    pub unsafe fn visit_return_statement(&self, node: Ptr<ReturnStatement>) {
        self.find(node.expression().cast(), false);
    }

    pub unsafe fn visit_with_statement(&self, node: Ptr<WithStatement>) {
        self.find(node.expression().cast(), false);
        self.find(node.statement().cast(), false);
    }

    pub unsafe fn visit_switch_statement(&self, node: Ptr<SwitchStatement>) {
        self.find(node.tag().cast(), false);
        let range = node.cases();
        for clause in rt::values(range.begin_mut(), range.end_mut()) {
            if !clause.is_default() {
                self.find(clause.label().cast(), false);
            }
            self.find_statements(clause.statements());
        }
    }

    pub unsafe fn visit_do_while_statement(&self, node: Ptr<DoWhileStatement>) {
        self.find(node.body().cast(), false);
        self.find(node.cond().cast(), false);
    }

    pub unsafe fn visit_while_statement(&self, node: Ptr<WhileStatement>) {
        self.find(node.cond().cast(), false);
        self.find(node.body().cast(), false);
    }

    pub unsafe fn visit_for_statement(&self, node: Ptr<ForStatement>) {
        if !node.init().is_null() {
            self.find(node.init().cast(), false);
        }
        if !node.cond().is_null() {
            self.find(node.cond().cast(), false);
        }
        if !node.next().is_null() {
            self.find(node.next().cast(), false);
        }
        self.find(node.body().cast(), false);
    }

    pub unsafe fn visit_for_in_statement(&self, node: Ptr<ForInStatement>) {
        self.find(node.each().cast(), false);
        self.find(node.subject().cast(), false);
        self.find(node.body().cast(), false);
    }

    pub unsafe fn visit_for_of_statement(&self, node: Ptr<ForOfStatement>) {
        self.find(node.each().cast(), false);
        // Check the subject's position in case there was a GetIterator error.
        let mut was_found = false;
        if node.subject().position() == self.position {
            self.m().is_async_iterator_error = matches!(node.type_(), IteratorType::Async);
            self.m().is_iterator_error = !self.is_async_iterator_error;
            was_found = !self.found;
            if was_found {
                self.m().found = true;
            }
        }
        self.find(node.subject().cast(), true);
        if was_found {
            self.m().done = true;
            self.m().found = false;
        }
        self.find(node.body().cast(), false);
    }

    pub unsafe fn visit_try_catch_statement(&self, node: Ptr<TryCatchStatement>) {
        self.find(node.try_block().base.base.base.p(), false);
        self.find(node.catch_block().base.base.base.p(), false);
    }

    pub unsafe fn visit_try_finally_statement(&self, node: Ptr<TryFinallyStatement>) {
        self.find(node.try_block().base.base.base.p(), false);
        self.find(node.finally_block().base.base.base.p(), false);
    }

    pub unsafe fn visit_debugger_statement(&self, node: Ptr<DebuggerStatement>) {}

    pub unsafe fn visit_function_literal(&self, node: Ptr<FunctionLiteral>) {
        let last_function_kind = self.function_kind;
        self.m().function_kind = node.kind();
        self.find_statements(node.body());
        self.m().function_kind = last_function_kind;
    }

    pub unsafe fn visit_class_literal(&self, node: Ptr<ClassLiteral>) {
        if !node.extends().is_null() {
            self.find(node.extends().cast(), false);
        }
        let mut i: i32 = 0;
        while i < node.public_members().length() {
            self.find((*node.public_members().at(i)).value().cast(), false);
            i += 1;
        }
        let mut i: i32 = 0;
        while i < node.private_members().length() {
            self.find((*node.private_members().at(i)).value().cast(), false);
            i += 1;
        }
    }

    pub unsafe fn visit_initialize_class_members_statement(&self, node: Ptr<InitializeClassMembersStatement>) {
        let mut i: i32 = 0;
        while i < node.fields().length() {
            self.find((*node.fields().at(i)).value().cast(), false);
            i += 1;
        }
    }

    pub unsafe fn visit_initialize_class_static_elements_statement(
        &self,
        node: Ptr<InitializeClassStaticElementsStatement>,
    ) {
        let mut i: i32 = 0;
        while i < node.elements().length() {
            let element = *node.elements().at(i);
            if matches!(element.kind(), ClassLiteralStaticElementKind::PROPERTY) {
                self.find(element.property().value().cast(), false);
            } else {
                self.find(element.static_block().base.base.base.p(), false);
            }
            i += 1;
        }
    }

    pub unsafe fn visit_auto_accessor_getter_body(&self, node: Ptr<AutoAccessorGetterBody>) {}

    pub unsafe fn visit_auto_accessor_setter_body(&self, node: Ptr<AutoAccessorSetterBody>) {}

    pub unsafe fn visit_native_function_literal(&self, node: Ptr<NativeFunctionLiteral>) {}

    pub unsafe fn visit_conditional_chain(&self, node: Ptr<ConditionalChain>) {
        let mut i: usize = 0;
        while i < node.conditional_chain_length() {
            self.find(node.condition_at(i).cast(), false);
            self.find(node.then_expression_at(i).cast(), false);
            i += 1;
        }
        self.find(node.else_expression().cast(), false);
    }

    pub unsafe fn visit_conditional(&self, node: Ptr<Conditional>) {
        self.find(node.condition().cast(), false);
        self.find(node.then_expression().cast(), false);
        self.find(node.else_expression().cast(), false);
    }

    pub unsafe fn visit_literal(&self, node: Ptr<Literal>) {
        if !self.should_print() {
            return;
        }
        // TODO(adamk): Teach Literal how to print its values without
        // allocating on the heap.
        self.print_literal(node.build_value_isolate(self.isolate), true);
    }

    pub unsafe fn visit_regexp_literal(&self, node: Ptr<RegExpLiteral>) {
        self.print_str(c"/".p());
        self.print_literal(DirectHandle::from_direct_handle_internalized_string(node.pattern()), false);
        self.print_str(c"/".p());
        if (node.flags() & RegExp::HAS_INDICES as i32) != 0 {
            self.print(b'd' as i8);
        }
        if (node.flags() & RegExp::GLOBAL as i32) != 0 {
            self.print(b'g' as i8);
        }
        if (node.flags() & RegExp::IGNORE_CASE as i32) != 0 {
            self.print(b'i' as i8);
        }
        if (node.flags() & RegExp::LINEAR as i32) != 0 {
            self.print(b'l' as i8);
        }
        if (node.flags() & RegExp::MULTILINE as i32) != 0 {
            self.print(b'm' as i8);
        }
        if (node.flags() & RegExp::DOT_ALL as i32) != 0 {
            self.print(b's' as i8);
        }
        if (node.flags() & RegExp::UNICODE as i32) != 0 {
            self.print(b'u' as i8);
        }
        if (node.flags() & RegExp::UNICODE_SETS as i32) != 0 {
            self.print(b'v' as i8);
        }
        if (node.flags() & RegExp::STICKY as i32) != 0 {
            self.print(b'y' as i8);
        }
    }

    pub unsafe fn visit_object_literal(&self, node: Ptr<ObjectLiteral>) {
        self.print_str(c"{".p());
        let mut i: i32 = 0;
        while i < node.properties().length() {
            self.find((*node.properties().at(i)).value().cast(), false);
            i += 1;
        }
        self.print_str(c"}".p());
    }

    pub unsafe fn visit_array_literal(&self, node: Ptr<ArrayLiteral>) {
        self.print_str(c"[".p());
        let mut i: i32 = 0;
        while i < node.values().length() {
            if i != 0 {
                self.print_str(c",".p());
            }
            let subexpr = *node.values().at(i);
            let spread = subexpr.as_spread();
            if !spread.is_null() && !self.found && self.position == spread.expression().position() {
                self.m().found = true;
                self.m().is_iterator_error = true;
                self.find(spread.expression().cast(), true);
                self.m().done = true;
                return;
            }
            self.find(subexpr.cast(), true);
            i += 1;
        }
        self.print_str(c"]".p());
    }

    pub unsafe fn visit_variable_proxy(&self, node: Ptr<VariableProxy>) {
        if self.is_user_js {
            self.print_literal(DirectHandle::from_direct_handle_internalized_string(node.name()), false);
        } else {
            // Variable names of non-user code are meaningless due to minification.
            self.print_str(c"(var)".p());
        }
    }

    pub unsafe fn visit_assignment(&self, node: Ptr<Assignment>) {
        let mut was_found = false;
        if node.target().is_object_literal() {
            let target = node.target().as_object_literal_mut();
            if target.position() == self.position {
                was_found = !self.found;
                self.m().found = true;
                self.m().destructuring_assignment = node;
            } else {
                let range = target.properties();
                for prop in rt::values(range.begin_mut(), range.end_mut()) {
                    if prop.value().position() == self.position {
                        was_found = !self.found;
                        self.m().found = true;
                        self.m().destructuring_prop = prop;
                        self.m().destructuring_assignment = node;
                        break;
                    }
                }
            }
        }
        if !was_found {
            if self.found {
                self.find(node.target().cast(), true);
                return;
            }
            self.find(node.target().cast(), false);
            if node.target().is_array_literal() {
                // Special case the visit for destructuring array assignment.
                if node.value().position() == self.position {
                    self.m().is_iterator_error = true;
                    was_found = !self.found;
                    self.m().found = true;
                }
                self.find(node.value().cast(), true);
            } else {
                self.find(node.value().cast(), false);
            }
        } else {
            self.find(node.value().cast(), true);
        }
        if was_found {
            self.m().done = true;
            self.m().found = false;
        }
    }

    pub unsafe fn visit_compound_assignment(&self, node: Ptr<CompoundAssignment>) {
        self.visit_assignment(node.cast());
    }

    pub unsafe fn visit_yield(&self, node: Ptr<Yield>) { self.find(node.expression().cast(), false); }

    pub unsafe fn visit_yield_star(&self, node: Ptr<YieldStar>) {
        if !self.found && self.position == node.expression().position() {
            self.m().found = true;
            if is_async_function(self.function_kind) {
                self.m().is_async_iterator_error = true;
            } else {
                self.m().is_iterator_error = true;
            }
            self.print_str(c"yield* ".p());
        }
        self.find(node.expression().cast(), false);
    }

    pub unsafe fn visit_await(&self, node: Ptr<Await>) { self.find(node.expression().cast(), false); }

    pub unsafe fn visit_throw(&self, node: Ptr<Throw>) { self.find(node.exception().cast(), false); }

    pub unsafe fn visit_optional_chain(&self, node: Ptr<OptionalChain>) { self.find(node.expression().cast(), false); }

    pub unsafe fn visit_property(&self, node: Ptr<Property>) {
        let key = node.key();
        let literal = key.as_literal_mut();
        if !literal.is_null() && is_internalized_string(literal.build_value_isolate(self.isolate).deref_object()) {
            self.find(node.obj().cast(), true);
            if node.is_optional_chain_link() {
                self.print_str(c"?".p());
            }
            self.print_str(c".".p());
            // TODO(adamk): Teach Literal how to print its values without
            // allocating on the heap.
            if !self.should_print() {
                return;
            }
            self.print_literal(literal.build_value_isolate(self.isolate), false);
        } else {
            self.find(node.obj().cast(), true);
            if node.is_optional_chain_link() {
                self.print_str(c"?.".p());
            }
            self.print_str(c"[".p());
            self.find(key.cast(), true);
            self.print_str(c"]".p());
        }
    }

    pub unsafe fn visit_call(&self, node: Ptr<Call>) {
        let mut was_found = false;
        if node.position() == self.position {
            if matches!(self.error_in_spread_args, SpreadErrorInArgsHint::ErrorInArgs) && !node.arguments().is_empty() {
                let spread = (*node.arguments().last()).as_spread();
                if !spread.is_null() {
                    self.m().found = true;
                    self.m().spread_arg = spread.expression();
                    self.find(self.spread_arg.cast(), true);
                    self.m().done = true;
                    self.m().found = false;
                    return;
                }
            }
            self.m().is_call_error = true;
            was_found = !self.found;
        }
        if was_found {
            // Bail out if the error is caused by a direct call to a variable in
            // non-user JS code. The variable name is meaningless due to minification.
            if !self.is_user_js && node.expression().is_variable_proxy() {
                self.m().done = true;
                return;
            }
            self.m().found = true;
        }
        self.find(node.expression().cast(), true);
        if !was_found && !self.is_iterator_error {
            self.print_str(c"(...)".p());
        }
        self.find_arguments(node.arguments());
        if was_found {
            self.m().done = true;
            self.m().found = false;
        }
    }

    pub unsafe fn visit_call_new(&self, node: Ptr<CallNew>) {
        let mut was_found = false;
        if node.position() == self.position {
            if matches!(self.error_in_spread_args, SpreadErrorInArgsHint::ErrorInArgs) && !node.arguments().is_empty() {
                let spread = (*node.arguments().last()).as_spread();
                if !spread.is_null() {
                    self.m().found = true;
                    self.m().spread_arg = spread.expression();
                    self.find(self.spread_arg.cast(), true);
                    self.m().done = true;
                    self.m().found = false;
                    return;
                }
            }
            self.m().is_call_error = true;
            was_found = !self.found;
        }
        if was_found {
            // Bail out if the error is caused by a direct call to a variable in
            // non-user JS code. The variable name is meaningless due to minification.
            if !self.is_user_js && node.expression().is_variable_proxy() {
                self.m().done = true;
                return;
            }
            self.m().found = true;
        }
        self.find(node.expression().cast(), was_found || self.is_iterator_error);
        self.find_arguments(node.arguments());
        if was_found {
            self.m().done = true;
            self.m().found = false;
        }
    }

    pub unsafe fn visit_call_runtime(&self, node: Ptr<CallRuntime>) { self.find_arguments(node.arguments()); }

    pub unsafe fn visit_super_call_forward_args(&self, node: Ptr<SuperCallForwardArgs>) {
        self.find(node.expression().base.base.p(), true);
        self.print_str(c"(...forwarded args...)".p());
    }

    pub unsafe fn visit_unary_operation(&self, node: Ptr<UnaryOperation>) {
        let op = node.op();
        let needs_space = matches!(op, TokenValue::Delete | TokenValue::TypeOf | TokenValue::Void);
        self.print_str(c"(".p());
        self.print_str(Token::string(op));
        if needs_space {
            self.print_str(c" ".p());
        }
        self.find(node.expression().cast(), true);
        self.print_str(c")".p());
    }

    pub unsafe fn visit_count_operation(&self, node: Ptr<CountOperation>) {
        self.print_str(c"(".p());
        if node.is_prefix() {
            self.print_str(Token::string(node.op()));
        }
        self.find(node.expression().cast(), true);
        if node.is_postfix() {
            self.print_str(Token::string(node.op()));
        }
        self.print_str(c")".p());
    }

    pub unsafe fn visit_binary_operation(&self, node: Ptr<BinaryOperation>) {
        self.print_str(c"(".p());
        self.find(node.left().cast(), true);
        self.print_str(c" ".p());
        self.print_str(Token::string(node.op()));
        self.print_str(c" ".p());
        self.find(node.right().cast(), true);
        self.print_str(c")".p());
    }

    pub unsafe fn visit_nary_operation(&self, node: Ptr<NaryOperation>) {
        self.print_str(c"(".p());
        self.find(node.first().cast(), true);
        let mut i: usize = 0;
        while i < node.subsequent_length() {
            self.print_str(c" ".p());
            self.print_str(Token::string(node.op()));
            self.print_str(c" ".p());
            self.find(node.subsequent(i).cast(), true);
            i += 1;
        }
        self.print_str(c")".p());
    }

    pub unsafe fn visit_compare_operation(&self, node: Ptr<CompareOperation>) {
        self.print_str(c"(".p());
        self.find(node.left().cast(), true);
        self.print_str(c" ".p());
        self.print_str(Token::string(node.op()));
        self.print_str(c" ".p());
        self.find(node.right().cast(), true);
        self.print_str(c")".p());
    }

    pub unsafe fn visit_spread(&self, node: Ptr<Spread>) {
        self.print_str(c"(...".p());
        self.find(node.expression().cast(), true);
        self.print_str(c")".p());
    }

    pub unsafe fn visit_empty_parentheses(&self, node: Ptr<EmptyParentheses>) { unreachable!() }

    pub unsafe fn visit_get_template_object(&self, node: Ptr<GetTemplateObject>) {}

    pub unsafe fn visit_template_literal(&self, node: Ptr<TemplateLiteral>) {
        let range = node.substitutions();
        for substitution in rt::values(range.begin(), range.end()) {
            self.find(substitution.cast(), true);
        }
    }

    pub unsafe fn visit_import_call_expression(&self, node: Ptr<ImportCallExpression>) {
        self.print_str(c"import".p());
        match node.phase() {
            ModuleImportPhase::Source => {
                self.print_str(c".source".p());
            }
            ModuleImportPhase::Defer => {
                self.print_str(c".defer".p());
            }
            ModuleImportPhase::Evaluation => {}
        }
        self.print_str(c"(".p());
        self.find(node.specifier().cast(), true);
        if !node.import_options().is_null() {
            self.print_str(c", ".p());
            self.find(node.import_options().cast(), true);
        }
        self.print_str(c")".p());
    }

    pub unsafe fn visit_this_expression(&self, node: Ptr<ThisExpression>) { self.print_str(c"this".p()); }

    pub unsafe fn visit_super_property_reference(&self, node: Ptr<SuperPropertyReference>) {}

    pub unsafe fn visit_super_call_reference(&self, node: Ptr<SuperCallReference>) { self.print_str(c"super".p()); }

    pub unsafe fn find_statements(&self, statements: Ptr<ZoneList<Ptr<Statement>>>) {
        if statements.is_null() {
            return;
        }
        let mut i: i32 = 0;
        while i < statements.length() {
            self.find((*statements.at(i)).cast(), false);
            i += 1;
        }
    }

    pub unsafe fn find_arguments(&self, arguments: Ptr<ZoneList<Ptr<Expression>>>) {
        if self.found {
            return;
        }
        let mut i: i32 = 0;
        while i < arguments.length() {
            self.find((*arguments.at(i)).cast(), false);
            i += 1;
        }
    }

    pub unsafe fn print_literal(&self, value: DirectHandle<Object, Handle<Object>>, quote: bool) {
        if !self.should_print() {
            return;
        }
        if is_any_hole(value.deref_object()) {
            // Holes can occur in array literals, and should show up as empty entries.
            self.print_str(Ptr::new(rt::EMPTY.as_ptr()));
        } else if is_string(value.deref_object()) {
            if quote {
                self.print_str(c"\"".p());
            }
            self.print_string(cast::<String, Object, _, _>(value));
            if quote {
                self.print_str(c"\"".p());
            }
        } else if is_null_object(value.deref_object()) {
            self.print_str(c"null".p());
        } else if is_true_object(value.deref_object()) {
            self.print_str(c"true".p());
        } else if is_false_object(value.deref_object()) {
            self.print_str(c"false".p());
        } else if is_undefined_object(value.deref_object()) {
            self.print_str(c"undefined".p());
        } else if is_number(value.deref_object()) {
            self.print_string(DirectHandle::from_handle(
                self.isolate.factory().number_to_string_with_number(value, NumberCacheMode::Both),
            ));
        } else if is_symbol(value.deref_object()) {
            // Symbols can only occur as literals if they were inserted by the parser.
            self.print_literal(
                DirectHandle::<Object, Handle<Object>>::from_direct_handle_string(direct_handle_tagged(
                    cast::<Symbol, Object, _, DirectHandle<Symbol>>(value).description(),
                    self.isolate,
                )),
                false,
            );
        }
    }

    pub unsafe fn print_literal_ast_raw_string(&self, value: Ptr<AstRawString>, quote: bool) {
        self.print_literal(DirectHandle::from_handle_internalized_string(value.string()), quote);
    }
}

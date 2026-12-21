// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/rewriter.cc, src/parsing/rewriter.h

use crate::lib::optional::{NULLOPT, optional_2};
use crate::src::ast::ast::{
    ArrayLiteral, Assignment, AstNode, AstNodeFactory, AstNodeNodeType, AstVisitor, AutoAccessorGetterBody,
    AutoAccessorSetterBody, Await, BinaryOperation, Block, BreakStatement, Call, CallNew, CallRuntime, ClassLiteral,
    CompareOperation, CompoundAssignment, Conditional, ConditionalChain, ContinueStatement, CountOperation,
    DebuggerStatement, DoWhileStatement, EmptyParentheses, EmptyStatement, Expression, ExpressionStatement,
    ForInStatement, ForOfStatement, ForStatement, FunctionDeclaration, FunctionLiteral, GetTemplateObject, IfStatement,
    ImportCallExpression, InitializeClassMembersStatement, InitializeClassStaticElementsStatement, IterationStatement,
    Literal, NaryOperation, NativeFunctionLiteral, ObjectLiteral, OptionalChain, Property, RegExpLiteral,
    ReturnStatement, SloppyBlockFunctionStatement, Spread, Statement, SuperCallForwardArgs, SuperCallReference,
    SuperPropertyReference, SwitchStatement, TemplateLiteral, ThisExpression, Throw, TryCatchStatement,
    TryFinallyStatement, UnaryOperation, VariableDeclaration, VariableProxy, WhileStatement, WithStatement, Yield,
    YieldStar,
};
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::logging::{check_not_null, v8_fatal};
use crate::src::common::globals::NO_SOURCE_POSITION;
use crate::src::parsing::parse_info::ParseInfo;
use crate::src::parsing::token::TokenValue;
use crate::src::utils::utils::get_current_stack_position;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_list::ZoneList;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rewriter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Processor {
    pub result: Ptr<Variable>,
    /// When visiting a node, we "return" a replacement for that node in
    /// [replacement].  In many cases this will just be the original node.
    pub replacement: Ptr<Statement>,
    pub zone: Ptr<Zone>,
    pub closure_scope: Ptr<DeclarationScope>,
    pub factory: AstNodeFactory,
    pub stack_limit: usize,
    pub stack_overflow: bool,
    /// We are not tracking result usage via the result's use
    /// counts (we leave the accurate computation to the
    /// usage analyzer). Instead we simple remember if
    /// there was ever an assignment to result.
    pub result_assigned: bool,
    /// To avoid storing to .result all the time, we eliminate some of
    /// the stores by keeping track of whether or not we're sure .result
    /// will be overwritten anyway. This is a bit more tricky than what I
    /// was hoping for.
    pub is_set: bool,
    pub breakable: bool,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakableScope {
    pub processor: Ptr<Processor>,
    pub previous: bool,
}

impl BreakableScope {
    #[inline]
    pub unsafe fn new(processor: Ptr<Processor>, breakable: bool) -> Self {
        let this = Self { processor, previous: processor.breakable };
        processor.m().breakable = processor.breakable || breakable;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.processor.m().breakable = self.previous; }
}

impl rt::Destroy for BreakableScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakableScope) { BreakableScope::destroy(&*this) }
}

impl Processor {
    #[inline]
    pub unsafe fn construct(
        &self,
        stack_limit: usize,
        closure_scope: Ptr<DeclarationScope>,
        result: Ptr<Variable>,
        ast_value_factory: Ptr<AstValueFactory>,
        zone: Ptr<Zone>,
    ) {
        self.m().result = result;
        self.m().replacement = Ptr::null();
        self.m().zone = zone;
        self.m().closure_scope = closure_scope;
        self.m().factory = AstNodeFactory::new(ast_value_factory, zone);
        self.m().result_assigned = false;
        self.m().is_set = false;
        self.m().breakable = false;
        rt::dcheck!(closure_scope == Scope::get_closure_scope_mut(&*closure_scope));
        self.initialize_ast_visitor(stack_limit);
    }

    #[inline]
    pub unsafe fn result_assigned(&self) -> bool { self.result_assigned }

    #[inline]
    pub unsafe fn zone(&self) -> Ptr<Zone> { self.zone }

    #[inline]
    pub unsafe fn closure_scope(&self) -> Ptr<DeclarationScope> { self.closure_scope }

    #[inline]
    pub unsafe fn factory(&self) -> Ptr<AstNodeFactory> { self.factory.p() }

    /// Returns ".result = value"
    #[inline]
    pub unsafe fn set_result(&self, value: Ptr<Expression>) -> Ptr<Expression> {
        self.m().result_assigned = true;
        let result_proxy = self.factory().new_variable_proxy(self.result, NO_SOURCE_POSITION);
        self.factory().new_assignment(TokenValue::Assign, result_proxy.cast(), value, NO_SOURCE_POSITION).cast()
    }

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
    pub unsafe fn has_stack_overflow(&self) -> bool { self.stack_overflow }

    #[inline]
    pub unsafe fn initialize_ast_visitor(&self, stack_limit: usize) {
        self.m().stack_limit = stack_limit;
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

rt::derives!(Processor as AstVisitor<Processor>);

impl Processor {
    /// Inserts '.result = undefined' in front of the given statement.
    pub unsafe fn assign_undefined_before(&self, s: Ptr<Statement>) -> Ptr<Statement> {
        let undef = self.factory().new_undefined_literal(NO_SOURCE_POSITION).cast::<Expression>();
        let assignment = self.set_result(undef);
        let b = self.factory().new_block(2, false);
        (*b.statements())
            .add_2(self.factory().new_expression_statement(assignment, NO_SOURCE_POSITION).cast(), self.zone());
        (*b.statements()).add_2(s, self.zone());
        b.base.base.p()
    }

    pub unsafe fn process(&self, statements: Ptr<ZoneList<Ptr<Statement>>>) {
        // If we're in a breakable scope (named block, iteration, or switch), we walk
        // all statements. The last value producing statement before the break needs
        // to assign to .result. If we're not in a breakable scope, only the last
        // value producing statement in the block assigns to .result, so we can stop
        // early.
        let mut i = statements.length().wrapping_sub(1);
        while i >= 0 && (self.breakable || !self.is_set) {
            self.visit((*statements.at(i)).cast());
            if self.check_stack_overflow() {
                return;
            }
            statements.set(i, self.replacement);
            i -= 1;
        }
    }

    pub unsafe fn visit_block(&self, node: Ptr<Block>) {
        // An initializer block is the rewritten form of a variable declaration
        // with initialization expressions. The initializer block contains the
        // list of assignments corresponding to the initialization expressions.
        // While unclear from the spec (ECMA-262, 3rd., 12.2), the value of
        // a variable declaration with initialization expression is 'undefined'
        // with some JS VMs: For instance, using smjs, print(eval('var x = 7'))
        // returns 'undefined'. To obtain the same behavior with v8, we need
        // to prevent rewriting in that case.
        if !node.ignore_completion_value() {
            let _scope = rt::scoped(BreakableScope::new(self.p(), node.is_breakable()));
            self.process(node.statements());
            if self.check_stack_overflow() {
                return;
            }
        }
        self.m().replacement = node.base.base.p();
    }

    pub unsafe fn visit_expression_statement(&self, node: Ptr<ExpressionStatement>) {
        // Rewrite : <x>; -> .result = <x>;
        if !self.is_set {
            node.set_expression(self.set_result(node.expression()));
            self.m().is_set = true;
        }
        self.m().replacement = node.cast();
    }

    pub unsafe fn visit_if_statement(&self, node: Ptr<IfStatement>) {
        // Rewrite both branches.
        let set_after = self.is_set;
        self.visit(node.then_statement().cast());
        if self.check_stack_overflow() {
            return;
        }
        node.set_then_statement(self.replacement);
        let set_in_then = self.is_set;
        self.m().is_set = set_after;
        self.visit(node.else_statement().cast());
        if self.check_stack_overflow() {
            return;
        }
        node.set_else_statement(self.replacement);
        self.m().replacement =
            if set_in_then && self.is_set { node.cast() } else { self.assign_undefined_before(node.cast()) };
        self.m().is_set = true;
    }

    pub unsafe fn visit_iteration_statement(&self, node: Ptr<IterationStatement>) {
        // The statement may have to produce a value, so always assign undefined
        // before.
        // TODO(verwaest): Omit it if we know that there's no break/continue leaving
        // it early.
        rt::dcheck!(self.breakable || !self.is_set);
        let _scope = rt::scoped(BreakableScope::new(self.p(), true));
        self.visit(node.body().cast());
        if self.check_stack_overflow() {
            return;
        }
        node.set_body(self.replacement);
        self.m().replacement = self.assign_undefined_before(node.base.base.p());
        self.m().is_set = true;
    }

    pub unsafe fn visit_do_while_statement(&self, node: Ptr<DoWhileStatement>) {
        self.visit_iteration_statement(node.cast());
    }

    pub unsafe fn visit_while_statement(&self, node: Ptr<WhileStatement>) {
        self.visit_iteration_statement(node.cast());
    }

    pub unsafe fn visit_for_statement(&self, node: Ptr<ForStatement>) { self.visit_iteration_statement(node.cast()); }

    pub unsafe fn visit_for_in_statement(&self, node: Ptr<ForInStatement>) {
        self.visit_iteration_statement(node.base.base.p());
    }

    pub unsafe fn visit_for_of_statement(&self, node: Ptr<ForOfStatement>) {
        self.visit_iteration_statement(node.base.base.p());
    }

    pub unsafe fn visit_try_catch_statement(&self, node: Ptr<TryCatchStatement>) {
        // Rewrite both try and catch block.
        let set_after = self.is_set;
        self.visit(node.try_block().base.base.base.p());
        if self.check_stack_overflow() {
            return;
        }
        node.set_try_block(self.replacement.cast());
        let set_in_try = self.is_set;
        self.m().is_set = set_after;
        self.visit(node.catch_block().base.base.base.p());
        if self.check_stack_overflow() {
            return;
        }
        node.set_catch_block(self.replacement.cast());
        if !self.is_set {
            let undef = self.factory().new_undefined_literal(NO_SOURCE_POSITION).cast::<Expression>();
            let assignment = self.set_result(undef);
            node.catch_block().statements().insert_at(
                0,
                Ptr::to(&mut self.factory().new_expression_statement(assignment, NO_SOURCE_POSITION).cast()),
                self.zone(),
            );
        }
        self.m().replacement =
            if set_in_try { node.base.base.p() } else { self.assign_undefined_before(node.base.base.p()) };
        self.m().is_set = true;
    }

    pub unsafe fn visit_try_finally_statement(&self, node: Ptr<TryFinallyStatement>) {
        // Only rewrite finally if it could contain 'break' or 'continue'. Always
        // rewrite try.
        if self.breakable {
            // Only set result before a 'break' or 'continue'.
            self.m().is_set = true;
            self.visit(node.finally_block().base.base.base.p());
            if self.check_stack_overflow() {
                return;
            }
            node.set_finally_block(self.replacement.as_block());
            check_not_null!(self.closure_scope(), c"(closure_scope()) != nullptr");
            if !self.is_set {
                // If is_set is false, it means the finally block has a 'break' or a
                // 'continue' and was not preceded by a statement that assigned to
                // .result. Try-finally statements return the abrupt completions from the
                // finally block, meaning this case should get an undefined.
                let undef = self.factory().new_undefined_literal(NO_SOURCE_POSITION).cast::<Expression>();
                let assignment = self.set_result(undef);
                node.finally_block().statements().insert_at(
                    0,
                    Ptr::to(&mut self.factory().new_expression_statement(assignment, NO_SOURCE_POSITION).cast()),
                    self.zone(),
                );
            }
            // Save .result value at the beginning of the finally block and restore it
            // at the end again: ".backup = .result; ...; .result = .backup". This is
            // necessary because the finally block does not contribute to the completion
            // value on normal completion (even if it contained a labeled break whose
            // target is inside the finally block).
            let backup = self.closure_scope().new_temporary(self.factory().ast_value_factory().dot_result_string());
            let backup_proxy = self.factory().new_variable_proxy(backup, NO_SOURCE_POSITION).cast::<Expression>();
            let result_proxy = self.factory().new_variable_proxy(self.result, NO_SOURCE_POSITION).cast::<Expression>();
            let save = self
                .factory()
                .new_assignment(TokenValue::Assign, backup_proxy, result_proxy, NO_SOURCE_POSITION)
                .cast::<Expression>();
            let restore = self
                .factory()
                .new_assignment(TokenValue::Assign, result_proxy, backup_proxy, NO_SOURCE_POSITION)
                .cast::<Expression>();
            node.finally_block().statements().insert_at(
                0,
                Ptr::to(&mut self.factory().new_expression_statement(save, NO_SOURCE_POSITION).cast()),
                self.zone(),
            );
            (*node.finally_block().statements())
                .add_2(self.factory().new_expression_statement(restore, NO_SOURCE_POSITION).cast(), self.zone());
            // We can't tell whether the finally-block is guaranteed to set .result, so
            // reset is_set before visiting the try-block.
            self.m().is_set = false;
        }
        self.visit(node.try_block().base.base.base.p());
        if self.check_stack_overflow() {
            return;
        }
        node.set_try_block(self.replacement.as_block());
        self.m().replacement =
            if self.is_set { node.base.base.p() } else { self.assign_undefined_before(node.base.base.p()) };
        self.m().is_set = true;
    }

    pub unsafe fn visit_switch_statement(&self, node: Ptr<SwitchStatement>) {
        // The statement may have to produce a value, so always assign undefined
        // before.
        // TODO(verwaest): Omit it if we know that there's no break/continue leaving
        // it early.
        rt::dcheck!(self.breakable || !self.is_set);
        let _scope = rt::scoped(BreakableScope::new(self.p(), true));
        // Rewrite statements in all case clauses.
        let clauses = node.cases();
        let mut i = clauses.length().wrapping_sub(1);
        while i >= 0 {
            let clause = *clauses.at(i);
            self.process(clause.statements());
            if self.check_stack_overflow() {
                return;
            }
            i -= 1;
        }
        self.m().replacement = self.assign_undefined_before(node.base.base.p());
        self.m().is_set = true;
    }

    pub unsafe fn visit_continue_statement(&self, node: Ptr<ContinueStatement>) {
        self.m().is_set = false;
        self.m().replacement = node.base.base.p();
    }

    pub unsafe fn visit_break_statement(&self, node: Ptr<BreakStatement>) {
        self.m().is_set = false;
        self.m().replacement = node.base.base.p();
    }

    pub unsafe fn visit_with_statement(&self, node: Ptr<WithStatement>) {
        self.visit(node.statement().cast());
        if self.check_stack_overflow() {
            return;
        }
        node.set_statement(self.replacement);
        self.m().replacement = if self.is_set { node.cast() } else { self.assign_undefined_before(node.cast()) };
        self.m().is_set = true;
    }

    pub unsafe fn visit_sloppy_block_function_statement(&self, node: Ptr<SloppyBlockFunctionStatement>) {
        self.m().replacement = node.cast();
    }

    pub unsafe fn visit_empty_statement(&self, node: Ptr<EmptyStatement>) { self.m().replacement = node.cast(); }

    pub unsafe fn visit_return_statement(&self, node: Ptr<ReturnStatement>) {
        self.m().is_set = true;
        self.m().replacement = node.base.base.p();
    }

    pub unsafe fn visit_debugger_statement(&self, node: Ptr<DebuggerStatement>) { self.m().replacement = node.cast(); }

    pub unsafe fn visit_initialize_class_members_statement(&self, node: Ptr<InitializeClassMembersStatement>) {
        self.m().replacement = node.cast();
    }

    pub unsafe fn visit_initialize_class_static_elements_statement(
        &self,
        node: Ptr<InitializeClassStaticElementsStatement>,
    ) {
        self.m().replacement = node.cast();
    }

    pub unsafe fn visit_auto_accessor_getter_body(&self, node: Ptr<AutoAccessorGetterBody>) {
        self.m().replacement = node.cast();
    }

    pub unsafe fn visit_auto_accessor_setter_body(&self, node: Ptr<AutoAccessorSetterBody>) {
        self.m().replacement = node.cast();
    }

    pub unsafe fn visit_array_literal(&self, expr: Ptr<ArrayLiteral>) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_assignment(&self, expr: Ptr<Assignment>) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_await(&self, expr: Ptr<Await>) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_binary_operation(&self, expr: Ptr<BinaryOperation>) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_call(&self, expr: Ptr<Call>) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_call_new(&self, expr: Ptr<CallNew>) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_call_runtime(&self, expr: Ptr<CallRuntime>) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_class_literal(&self, expr: Ptr<ClassLiteral>) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_compare_operation(&self, expr: Ptr<CompareOperation>) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_compound_assignment(&self, expr: Ptr<CompoundAssignment>) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_conditional(&self, expr: Ptr<Conditional>) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_conditional_chain(&self, expr: Ptr<ConditionalChain>) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_count_operation(&self, expr: Ptr<CountOperation>) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_empty_parentheses(&self, expr: Ptr<EmptyParentheses>) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_function_literal(&self, expr: Ptr<FunctionLiteral>) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_get_template_object(&self, expr: Ptr<GetTemplateObject>) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_import_call_expression(&self, expr: Ptr<ImportCallExpression>) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_literal(&self, expr: Ptr<Literal>) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_nary_operation(&self, expr: Ptr<NaryOperation>) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_native_function_literal(&self, expr: Ptr<NativeFunctionLiteral>) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_object_literal(&self, expr: Ptr<ObjectLiteral>) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_optional_chain(&self, expr: Ptr<OptionalChain>) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_property(&self, expr: Ptr<Property>) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_regexp_literal(&self, expr: Ptr<RegExpLiteral>) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_spread(&self, expr: Ptr<Spread>) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_super_call_forward_args(&self, expr: Ptr<SuperCallForwardArgs>) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_super_call_reference(&self, expr: Ptr<SuperCallReference>) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_super_property_reference(&self, expr: Ptr<SuperPropertyReference>) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_template_literal(&self, expr: Ptr<TemplateLiteral>) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_this_expression(&self, expr: Ptr<ThisExpression>) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_throw(&self, expr: Ptr<Throw>) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_unary_operation(&self, expr: Ptr<UnaryOperation>) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_variable_proxy(&self, expr: Ptr<VariableProxy>) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_yield(&self, expr: Ptr<Yield>) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_yield_star(&self, expr: Ptr<YieldStar>) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_function_declaration(&self, expr: Ptr<FunctionDeclaration>) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_variable_declaration(&self, expr: Ptr<VariableDeclaration>) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }
}

impl Rewriter {
    /// Assumes code has been parsed.  Mutates the AST, so the AST should not
    /// continue to be used in the case of failure.
    pub unsafe fn rewrite(info: Ptr<ParseInfo>, out_has_stack_overflow: Ptr<bool>) -> bool {
        let function = info.literal();
        rt::dcheck!(!function.is_null());
        let scope = function.scope().cast::<Scope>();
        rt::dcheck!(!scope.is_null());
        rt::dcheck!(scope == scope.get_closure_scope_mut().cast());
        if scope.is_repl_mode_scope() || !(scope.is_script_scope() || scope.is_eval_scope()) {
            return true;
        }
        let body = function.body();
        Self::rewrite_body(info, scope, body, out_has_stack_overflow).has_value()
    }

    /// Helper that does the actual re-writing. Extracted so REPL scripts can
    /// rewrite the body but then use the ".result" VariableProxy to resolve
    /// the async promise that is the result of running a REPL script.
    /// Returns std::nullopt in case something went wrong.
    pub unsafe fn rewrite_body(
        info: Ptr<ParseInfo>,
        scope: Ptr<Scope>,
        body: Ptr<ZoneList<Ptr<Statement>>>,
        out_has_stack_overflow: Ptr<bool>,
    ) -> optional_2<Ptr<VariableProxy>> {
        if !body.is_empty() {
            let result = scope.as_declaration_scope_mut().new_temporary(info.ast_value_factory().dot_result_string());
            rt::local!(
                processor = Processor::construct(
                    info.stack_limit(),
                    scope.as_declaration_scope_mut(),
                    result,
                    info.ast_value_factory(),
                    info.zone()
                )
            );
            processor.process(body);
            if processor.has_stack_overflow() {
                *out_has_stack_overflow.m() = true;
                return optional_2::from_nullopt_t(NULLOPT);
            }
            if processor.result_assigned() {
                let pos = NO_SOURCE_POSITION;
                let result_value = processor.factory().new_variable_proxy(result, pos);
                if !info.flags().is_repl_mode() {
                    let result_statement = processor
                        .factory()
                        .new_return_statement(
                            result_value.cast(),
                            pos,
                            ReturnStatement::FUNCTION_LITERAL_RETURN_POSITION,
                        )
                        .base
                        .base
                        .p();
                    (*body).add_2(result_statement, info.zone());
                }
                return optional_2::from_value(result_value);
            }
        }
        optional_2::<Ptr<VariableProxy>>::from_value_ptrrtcvoid(Ptr::to(&mut Ptr::null()))
    }
}

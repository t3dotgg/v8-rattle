// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/ast-traversal-visitor.h

use std::marker::PhantomData;
use crate::src::ast::ast::{
    ArrayLiteral, Assignment, AstNode, AstNodeNodeType, AstVisitor, AutoAccessorGetterBody, AutoAccessorSetterBody,
    Await, BinaryOperation, Block, BreakStatement, Call, CallNew, CallRuntime, ClassLiteral,
    ClassLiteralStaticElementKind, CompareOperation, CompoundAssignment, Conditional, ConditionalChain,
    ContinueStatement, CountOperation, DebuggerStatement, Declaration, DoWhileStatement, EmptyParentheses, Expression,
    ExpressionStatement, ForInStatement, ForOfStatement, ForStatement, FunctionDeclaration, FunctionLiteral,
    GetTemplateObject, IfStatement, ImportCallExpression, InitializeClassMembersStatement,
    InitializeClassStaticElementsStatement, Literal, NaryOperation, NativeFunctionLiteral, ObjectLiteral,
    OptionalChain, Property, RegExpLiteral, ReturnStatement, SloppyBlockFunctionStatement, Spread, Statement,
    SuperCallForwardArgs, SuperCallReference, SuperPropertyReference, SwitchStatement, TemplateLiteral, ThisExpression,
    Throw, TryCatchStatement, TryFinallyStatement, UnaryOperation, VariableDeclaration, VariableProxy, WhileStatement,
    WithStatement, Yield, YieldStar,
};
use crate::src::ast::ast_function_literal_id_reindexer::AstFunctionLiteralIdReindexer;
use crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor;
use crate::src::base::logging::{check_with_msg, v8_fatal};
use crate::src::base::threaded_list::ThreadedListBase;
use crate::src::utils::utils::get_current_stack_position;
use crate::src::zone::zone_list::ZoneList;
use rt::{Place as _, Ptr, Text as _};

// ----------------------------------------------------------------------------
// Traversal visitor
// - fully traverses the entire AST.
//
// Sub-class should parametrize AstTraversalVisitor with itself, e.g.:
//   class SpecificVisitor : public AstTraversalVisitor<SpecificVisitor> { ... }
//
// It invokes visit_node on each AST node, before proceeding with its subtrees.
// It invokes visit_expression (after visit_node) on each AST node that is an
// expression, before proceeding with its subtrees.
// It proceeds with the subtrees only if these two methods return true.
// Sub-classes may override visit_node and visit_expressions, whose implementation
// is dummy here.  Or they may override the specific Visit* methods.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstTraversalVisitor<Subclass> {
    pub stack_limit: usize,
    pub stack_overflow: bool,
    pub root: Ptr<AstNode>,
    pub depth: i32,
    pub _of: PhantomData<Subclass>,
}

impl<Subclass: Copy> AstTraversalVisitor<Subclass> {
    #[inline]
    pub unsafe fn destroy(&self) {
        // This is a guard against forgotten handling of stack overflows,
        // the visitor must call clear_stack_overflow() if it was handled.
        check_with_msg!(!self.has_stack_overflow(), c"Unhandled stack overflow");
    }

    #[inline]
    pub unsafe fn visit_expression(&self, node: Ptr<Expression>) -> bool { true }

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
    pub unsafe fn visit(&self, node: Ptr<AstNode>)
    where
        Self: VisitNoStackOverflowCheck,
    {
        if self.check_stack_overflow() {
            return;
        }
        <Self as VisitNoStackOverflowCheck>::visit_no_stack_overflow_check(self, node);
    }

    pub unsafe fn new(stack_limit: usize, root: Ptr<AstNode>) -> Self {
        let this = Self { stack_limit: 0, stack_overflow: false, root, depth: 0, _of: PhantomData };
        this.initialize_ast_visitor(stack_limit);
        this
    }

    /// Iteration left-to-right.
    pub unsafe fn visit_declarations(&self, decls: Ptr<ThreadedListBase<Declaration>>)
    where
        Self: VisitNoStackOverflowCheck,
    {
        let begin = decls.begin_mut();
        let end = decls.end_mut();
        while !begin.eq(end) {
            let decl = *begin.deref();
            // DCHECK(!has_stack_overflow());
            self.impl_().cast::<Self>().visit(decl.cast());
            if self.has_stack_overflow() {
                return;
            }
            begin.inc();
        }
    }

    pub unsafe fn visit_statements(&self, stmts: Ptr<ZoneList<Ptr<Statement>>>)
    where
        Self: VisitNoStackOverflowCheck,
    {
        let mut i: i32 = 0;
        while i < stmts.length() {
            let stmt = *stmts.at(i);
            // DCHECK(!has_stack_overflow());
            self.impl_().cast::<Self>().visit(stmt.cast());
            if self.has_stack_overflow() {
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn visit_compound_assignment(&self, expr: Ptr<CompoundAssignment>)
    where
        Self: VisitAssignment,
    {
        <Self as VisitAssignment>::visit_assignment(self, expr.cast());
    }
}

impl AstTraversalVisitor<SourceRangeAstVisitor> {
    #[inline]
    pub unsafe fn run(&self) {
        // DCHECK_NOT_NULL(root);
        self.visit(self.root);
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
            AstNodeNodeType::EmptyStatement => {}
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

    pub unsafe fn visit_variable_declaration(&self, decl: Ptr<VariableDeclaration>) {
        process_node!(self, decl.base.base.p());
    }

    pub unsafe fn visit_function_declaration(&self, decl: Ptr<FunctionDeclaration>) {
        process_node!(self, decl.base.base.p());
        recurse!(self, decl.fun().cast());
    }

    pub unsafe fn visit_block(&self, stmt: Ptr<Block>) {
        process_node!(self, stmt.base.base.base.p());
        if !stmt.scope().is_null() {
            recurse_expression_2!(self, stmt.scope().declarations());
        }
        // DCHECK(!has_stack_overflow());
        self.impl_().visit_statements(stmt.statements());
        if self.has_stack_overflow() {
            return;
        }
    }

    pub unsafe fn visit_expression_statement(&self, stmt: Ptr<ExpressionStatement>) {
        process_node!(self, stmt.base.base.p());
        recurse!(self, stmt.expression().cast());
    }

    pub unsafe fn visit_sloppy_block_function_statement(&self, stmt: Ptr<SloppyBlockFunctionStatement>) {
        process_node!(self, stmt.base.base.p());
        recurse!(self, stmt.statement().cast());
    }

    pub unsafe fn visit_if_statement(&self, stmt: Ptr<IfStatement>) {
        process_node!(self, stmt.base.base.p());
        recurse!(self, stmt.condition().cast());
        recurse!(self, stmt.then_statement().cast());
        recurse!(self, stmt.else_statement().cast());
    }

    pub unsafe fn visit_continue_statement(&self, stmt: Ptr<ContinueStatement>) {
        process_node!(self, stmt.base.base.base.p());
    }

    pub unsafe fn visit_break_statement(&self, stmt: Ptr<BreakStatement>) {
        process_node!(self, stmt.base.base.base.p());
    }

    pub unsafe fn visit_return_statement(&self, stmt: Ptr<ReturnStatement>) {
        process_node!(self, stmt.base.base.base.p());
        recurse!(self, stmt.expression().cast());
    }

    pub unsafe fn visit_with_statement(&self, stmt: Ptr<WithStatement>) {
        process_node!(self, stmt.base.base.p());
        recurse!(self, stmt.expression().cast());
        recurse!(self, stmt.statement().cast());
    }

    pub unsafe fn visit_switch_statement(&self, stmt: Ptr<SwitchStatement>) {
        process_node!(self, stmt.base.base.base.p());
        recurse!(self, stmt.tag().cast());
        let clauses = stmt.cases();
        let mut i: i32 = 0;
        while i < clauses.length() {
            let clause = *clauses.at(i);
            if !clause.is_default() {
                let label = clause.label();
                recurse!(self, label.cast());
            }
            let stmts = clause.statements();
            // DCHECK(!has_stack_overflow());
            self.impl_().visit_statements(stmts);
            if self.has_stack_overflow() {
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn visit_do_while_statement(&self, stmt: Ptr<DoWhileStatement>) {
        process_node!(self, stmt.base.base.base.base.p());
        recurse!(self, stmt.body().cast());
        recurse!(self, stmt.cond().cast());
    }

    pub unsafe fn visit_while_statement(&self, stmt: Ptr<WhileStatement>) {
        process_node!(self, stmt.base.base.base.base.p());
        recurse!(self, stmt.cond().cast());
        recurse!(self, stmt.body().cast());
    }

    pub unsafe fn visit_for_statement(&self, stmt: Ptr<ForStatement>) {
        process_node!(self, stmt.base.base.base.base.p());
        if !stmt.init().is_null() {
            recurse!(self, stmt.init().cast());
        }
        if !stmt.cond().is_null() {
            recurse!(self, stmt.cond().cast());
        }
        if !stmt.next().is_null() {
            recurse!(self, stmt.next().cast());
        }
        recurse!(self, stmt.body().cast());
    }

    pub unsafe fn visit_for_in_statement(&self, stmt: Ptr<ForInStatement>) {
        process_node!(self, stmt.base.base.base.base.base.p());
        recurse!(self, stmt.each().cast());
        recurse!(self, stmt.subject().cast());
        recurse!(self, stmt.body().cast());
    }

    pub unsafe fn visit_for_of_statement(&self, stmt: Ptr<ForOfStatement>) {
        process_node!(self, stmt.base.base.base.base.base.p());
        recurse!(self, stmt.each().cast());
        recurse!(self, stmt.subject().cast());
        recurse!(self, stmt.body().cast());
    }

    pub unsafe fn visit_try_catch_statement(&self, stmt: Ptr<TryCatchStatement>) {
        process_node!(self, stmt.base.base.base.p());
        recurse!(self, stmt.try_block().base.base.base.p());
        recurse!(self, stmt.catch_block().base.base.base.p());
    }

    pub unsafe fn visit_try_finally_statement(&self, stmt: Ptr<TryFinallyStatement>) {
        process_node!(self, stmt.base.base.base.p());
        recurse!(self, stmt.try_block().base.base.base.p());
        recurse!(self, stmt.finally_block().base.base.base.p());
    }

    pub unsafe fn visit_debugger_statement(&self, stmt: Ptr<DebuggerStatement>) {
        process_node!(self, stmt.base.base.p());
    }

    pub unsafe fn visit_function_literal(&self, expr: Ptr<FunctionLiteral>) {
        process_expression!(self, expr.cast());
        let scope = expr.scope();
        recurse_expression_2!(self, scope.declarations());
        // A lazily parsed function literal won't have a body.
        if expr.scope().was_lazily_parsed() {
            return;
        }
        // DCHECK(!has_stack_overflow());
        self.m().depth = self.depth.wrapping_add(1);
        self.impl_().visit_statements(expr.body());
        self.m().depth = self.depth.wrapping_sub(1);
        if self.has_stack_overflow() {
            return;
        }
    }

    pub unsafe fn visit_native_function_literal(&self, expr: Ptr<NativeFunctionLiteral>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
    }

    pub unsafe fn visit_conditional_chain(&self, expr: Ptr<ConditionalChain>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        let mut i: usize = 0;
        while i < expr.conditional_chain_length() {
            recurse_expression!(self, expr.condition_at(i).cast());
            recurse_expression!(self, expr.then_expression_at(i).cast());
            i += 1;
        }
        recurse!(self, expr.else_expression().cast());
    }

    pub unsafe fn visit_conditional(&self, expr: Ptr<Conditional>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.condition().cast());
        recurse_expression!(self, expr.then_expression().cast());
        recurse_expression!(self, expr.else_expression().cast());
    }

    pub unsafe fn visit_variable_proxy(&self, expr: Ptr<VariableProxy>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
    }

    pub unsafe fn visit_literal(&self, expr: Ptr<Literal>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
    }

    pub unsafe fn visit_regexp_literal(&self, expr: Ptr<RegExpLiteral>) {
        process_expression!(self, expr.base.base.base.p(), expr.base.base.p());
    }

    pub unsafe fn visit_object_literal(&self, expr: Ptr<ObjectLiteral>) {
        process_expression!(self, expr.base.base.base.base.p(), expr.base.base.base.p());
        let props = expr.properties();
        let mut i: i32 = 0;
        while i < props.length() {
            let prop = *props.at(i);
            recurse_expression!(self, prop.key().cast());
            recurse_expression!(self, prop.value().cast());
            i += 1;
        }
    }

    pub unsafe fn visit_array_literal(&self, expr: Ptr<ArrayLiteral>) {
        process_expression!(self, expr.base.base.base.base.p(), expr.base.base.base.p());
        let values = expr.values();
        let mut i: i32 = 0;
        while i < values.length() {
            let value = *values.at(i);
            recurse_expression!(self, value.cast());
            i += 1;
        }
    }

    pub unsafe fn visit_assignment(&self, expr: Ptr<Assignment>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.target().cast());
        recurse_expression!(self, expr.value().cast());
    }

    pub unsafe fn visit_yield(&self, expr: Ptr<Yield>) {
        process_expression!(self, expr.base.base.base.p(), expr.base.base.p());
        recurse_expression!(self, expr.expression().cast());
    }

    pub unsafe fn visit_yield_star(&self, expr: Ptr<YieldStar>) {
        process_expression!(self, expr.base.base.base.p(), expr.base.base.p());
        recurse_expression!(self, expr.expression().cast());
    }

    pub unsafe fn visit_await(&self, expr: Ptr<Await>) {
        process_expression!(self, expr.base.base.base.p(), expr.base.base.p());
        recurse_expression!(self, expr.expression().cast());
    }

    pub unsafe fn visit_throw(&self, expr: Ptr<Throw>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.exception().cast());
    }

    pub unsafe fn visit_optional_chain(&self, expr: Ptr<OptionalChain>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.expression().cast());
    }

    pub unsafe fn visit_property(&self, expr: Ptr<Property>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.obj().cast());
        recurse_expression!(self, expr.key().cast());
    }

    pub unsafe fn visit_call(&self, expr: Ptr<Call>) {
        process_expression!(self, expr.base.base.base.p(), expr.base.base.p());
        recurse_expression!(self, expr.expression().cast());
        let args = expr.arguments();
        let mut i: i32 = 0;
        while i < args.length() {
            let arg = *args.at(i);
            recurse_expression!(self, arg.cast());
            i += 1;
        }
    }

    pub unsafe fn visit_call_new(&self, expr: Ptr<CallNew>) {
        process_expression!(self, expr.base.base.base.p(), expr.base.base.p());
        recurse_expression!(self, expr.expression().cast());
        let args = expr.arguments();
        let mut i: i32 = 0;
        while i < args.length() {
            let arg = *args.at(i);
            recurse_expression!(self, arg.cast());
            i += 1;
        }
    }

    pub unsafe fn visit_call_runtime(&self, expr: Ptr<CallRuntime>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        let args = expr.arguments();
        let mut i: i32 = 0;
        while i < args.length() {
            let arg = *args.at(i);
            recurse_expression!(self, arg.cast());
            i += 1;
        }
    }

    pub unsafe fn visit_unary_operation(&self, expr: Ptr<UnaryOperation>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.expression().cast());
    }

    pub unsafe fn visit_count_operation(&self, expr: Ptr<CountOperation>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.expression().cast());
    }

    pub unsafe fn visit_binary_operation(&self, expr: Ptr<BinaryOperation>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.left().cast());
        recurse_expression!(self, expr.right().cast());
    }

    pub unsafe fn visit_nary_operation(&self, expr: Ptr<NaryOperation>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.first().cast());
        let mut i: usize = 0;
        while i < expr.subsequent_length() {
            recurse_expression!(self, expr.subsequent(i).cast());
            i += 1;
        }
    }

    pub unsafe fn visit_compare_operation(&self, expr: Ptr<CompareOperation>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.left().cast());
        recurse_expression!(self, expr.right().cast());
    }

    pub unsafe fn visit_this_expression(&self, expr: Ptr<ThisExpression>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
    }

    pub unsafe fn visit_class_literal(&self, expr: Ptr<ClassLiteral>) {
        process_expression!(self, expr.cast());
        if !expr.extends().is_null() {
            recurse_expression!(self, expr.extends().cast());
        }
        recurse_expression!(self, expr.constructor().cast());
        if !expr.static_initializer().is_null() {
            recurse_expression!(self, expr.static_initializer().cast());
        }
        if !expr.instance_members_initializer_function().is_null() {
            recurse_expression!(self, expr.instance_members_initializer_function().cast());
        }
        let private_members = expr.private_members();
        let mut i: i32 = 0;
        while i < private_members.length() {
            let prop = *private_members.at(i);
            recurse_expression!(self, prop.value().cast());
            i += 1;
        }
        let props = expr.public_members();
        let mut i: i32 = 0;
        while i < props.length() {
            let prop = *props.at(i);
            if !prop.key().is_literal() {
                recurse_expression!(self, prop.key().cast());
            }
            recurse_expression!(self, prop.value().cast());
            i += 1;
        }
    }

    pub unsafe fn visit_initialize_class_members_statement(&self, stmt: Ptr<InitializeClassMembersStatement>) {
        process_node!(self, stmt.base.base.p());
        let props = stmt.fields();
        let mut i: i32 = 0;
        while i < props.length() {
            let prop = *props.at(i);
            if !prop.key().is_literal() {
                recurse!(self, prop.key().cast());
            }
            recurse!(self, prop.value().cast());
            if prop.is_auto_accessor() {
                // The generated getter and setter are created after the
                // ClassLiteralProperty value is created, so we visit them in
                // the same order.
                recurse!(self, prop.auto_accessor_info().generated_getter().cast());
                recurse!(self, prop.auto_accessor_info().generated_setter().cast());
            }
            i += 1;
        }
    }

    pub unsafe fn visit_initialize_class_static_elements_statement(
        &self,
        stmt: Ptr<InitializeClassStaticElementsStatement>,
    ) {
        process_node!(self, stmt.base.base.p());
        let elements = stmt.elements();
        let mut i: i32 = 0;
        while i < elements.length() {
            let element = *elements.at(i);
            match element.kind() {
                ClassLiteralStaticElementKind::PROPERTY => {
                    let prop = element.property();
                    if !prop.key().is_literal() {
                        recurse!(self, prop.key().cast());
                    }
                    recurse!(self, prop.value().cast());
                    if prop.is_auto_accessor() {
                        // The generated getter and setter are created after the
                        // ClassLiteralProperty value is created, so we visit them in
                        // the same order.
                        recurse!(self, prop.auto_accessor_info().generated_getter().cast());
                        recurse!(self, prop.auto_accessor_info().generated_setter().cast());
                    }
                }
                ClassLiteralStaticElementKind::STATIC_BLOCK => {
                    recurse!(self, element.static_block().base.base.base.p());
                }
            }
            i += 1;
        }
    }

    pub unsafe fn visit_auto_accessor_getter_body(&self, stmt: Ptr<AutoAccessorGetterBody>) {
        process_node!(self, stmt.base.base.p());
    }

    pub unsafe fn visit_auto_accessor_setter_body(&self, stmt: Ptr<AutoAccessorSetterBody>) {
        process_node!(self, stmt.base.base.p());
    }

    pub unsafe fn visit_spread(&self, expr: Ptr<Spread>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.expression().cast());
    }

    pub unsafe fn visit_empty_parentheses(&self, expr: Ptr<EmptyParentheses>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
    }

    pub unsafe fn visit_get_template_object(&self, expr: Ptr<GetTemplateObject>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
    }

    pub unsafe fn visit_template_literal(&self, expr: Ptr<TemplateLiteral>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        let range = expr.substitutions();
        for sub in rt::values(range.begin(), range.end()) {
            recurse_expression!(self, sub.cast());
        }
    }

    pub unsafe fn visit_import_call_expression(&self, expr: Ptr<ImportCallExpression>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.specifier().cast());
        if !expr.import_options().is_null() {
            recurse_expression!(self, expr.import_options().cast());
        }
    }

    pub unsafe fn visit_super_property_reference(&self, expr: Ptr<SuperPropertyReference>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
    }

    pub unsafe fn visit_super_call_reference(&self, expr: Ptr<SuperCallReference>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        // DCHECK(!has_stack_overflow());
        self.m().depth = self.depth.wrapping_add(1);
        self.impl_().visit_variable_proxy(expr.new_target_var());
        self.m().depth = self.depth.wrapping_sub(1);
        if self.has_stack_overflow() {
            return;
        }
        // DCHECK(!has_stack_overflow());
        self.m().depth = self.depth.wrapping_add(1);
        self.impl_().visit_variable_proxy(expr.this_function_var());
        self.m().depth = self.depth.wrapping_sub(1);
        if self.has_stack_overflow() {
            return;
        }
    }

    pub unsafe fn visit_super_call_forward_args(&self, expr: Ptr<SuperCallForwardArgs>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.expression().base.base.p());
    }
}

impl AstTraversalVisitor<AstFunctionLiteralIdReindexer> {
    #[inline]
    pub unsafe fn visit_node(&self, node: Ptr<AstNode>) -> bool { true }

    #[inline]
    pub unsafe fn clear_stack_overflow(&self) { self.m().stack_overflow = false; }

    #[inline]
    pub unsafe fn visit_no_stack_overflow_check(&self, node: Ptr<AstNode>) {
        match node.node_type() {
            AstNodeNodeType::VariableDeclaration => {}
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
            AstNodeNodeType::EmptyStatement => {}
            AstNodeNodeType::SloppyBlockFunctionStatement => {
                self.impl_().visit_sloppy_block_function_statement(node.cast());
            }
            AstNodeNodeType::IfStatement => {
                self.impl_().visit_if_statement(node.cast());
            }
            AstNodeNodeType::ContinueStatement => {}
            AstNodeNodeType::BreakStatement => {}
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
            AstNodeNodeType::DebuggerStatement => {}
            AstNodeNodeType::InitializeClassMembersStatement => {
                self.impl_().visit_initialize_class_members_statement(node.cast());
            }
            AstNodeNodeType::InitializeClassStaticElementsStatement => {
                self.impl_().visit_initialize_class_static_elements_statement(node.cast());
            }
            AstNodeNodeType::AutoAccessorGetterBody => {}
            AstNodeNodeType::AutoAccessorSetterBody => {}
            AstNodeNodeType::RegExpLiteral => {}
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
            AstNodeNodeType::EmptyParentheses => {}
            AstNodeNodeType::FunctionLiteral => {
                self.impl_().visit_function_literal(node.cast());
            }
            AstNodeNodeType::GetTemplateObject => {}
            AstNodeNodeType::ImportCallExpression => {
                self.impl_().visit_import_call_expression(node.cast());
            }
            AstNodeNodeType::Literal => {}
            AstNodeNodeType::NativeFunctionLiteral => {}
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
            AstNodeNodeType::SuperPropertyReference => {}
            AstNodeNodeType::TemplateLiteral => {
                self.impl_().visit_template_literal(node.cast());
            }
            AstNodeNodeType::ThisExpression => {}
            AstNodeNodeType::Throw => {
                self.impl_().visit_throw(node.cast());
            }
            AstNodeNodeType::UnaryOperation => {
                self.impl_().visit_unary_operation(node.cast());
            }
            AstNodeNodeType::VariableProxy => {}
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

    pub unsafe fn visit_function_declaration(&self, decl: Ptr<FunctionDeclaration>) {
        process_node!(self, decl.base.base.p());
        recurse!(self, decl.fun().cast());
    }

    pub unsafe fn visit_block(&self, stmt: Ptr<Block>) {
        process_node!(self, stmt.base.base.base.p());
        if !stmt.scope().is_null() {
            recurse_expression_2!(self, stmt.scope().declarations());
        }
        // DCHECK(!has_stack_overflow());
        self.impl_().visit_statements(stmt.statements());
        if self.has_stack_overflow() {
            return;
        }
    }

    pub unsafe fn visit_expression_statement(&self, stmt: Ptr<ExpressionStatement>) {
        process_node!(self, stmt.base.base.p());
        recurse!(self, stmt.expression().cast());
    }

    pub unsafe fn visit_sloppy_block_function_statement(&self, stmt: Ptr<SloppyBlockFunctionStatement>) {
        process_node!(self, stmt.base.base.p());
        recurse!(self, stmt.statement().cast());
    }

    pub unsafe fn visit_if_statement(&self, stmt: Ptr<IfStatement>) {
        process_node!(self, stmt.base.base.p());
        recurse!(self, stmt.condition().cast());
        recurse!(self, stmt.then_statement().cast());
        recurse!(self, stmt.else_statement().cast());
    }

    pub unsafe fn visit_return_statement(&self, stmt: Ptr<ReturnStatement>) {
        process_node!(self, stmt.base.base.base.p());
        recurse!(self, stmt.expression().cast());
    }

    pub unsafe fn visit_with_statement(&self, stmt: Ptr<WithStatement>) {
        process_node!(self, stmt.base.base.p());
        recurse!(self, stmt.expression().cast());
        recurse!(self, stmt.statement().cast());
    }

    pub unsafe fn visit_switch_statement(&self, stmt: Ptr<SwitchStatement>) {
        process_node!(self, stmt.base.base.base.p());
        recurse!(self, stmt.tag().cast());
        let clauses = stmt.cases();
        let mut i: i32 = 0;
        while i < clauses.length() {
            let clause = *clauses.at(i);
            if !clause.is_default() {
                let label = clause.label();
                recurse!(self, label.cast());
            }
            let stmts = clause.statements();
            // DCHECK(!has_stack_overflow());
            self.impl_().visit_statements(stmts);
            if self.has_stack_overflow() {
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn visit_do_while_statement(&self, stmt: Ptr<DoWhileStatement>) {
        process_node!(self, stmt.base.base.base.base.p());
        recurse!(self, stmt.body().cast());
        recurse!(self, stmt.cond().cast());
    }

    pub unsafe fn visit_while_statement(&self, stmt: Ptr<WhileStatement>) {
        process_node!(self, stmt.base.base.base.base.p());
        recurse!(self, stmt.cond().cast());
        recurse!(self, stmt.body().cast());
    }

    pub unsafe fn visit_for_statement(&self, stmt: Ptr<ForStatement>) {
        process_node!(self, stmt.base.base.base.base.p());
        if !stmt.init().is_null() {
            recurse!(self, stmt.init().cast());
        }
        if !stmt.cond().is_null() {
            recurse!(self, stmt.cond().cast());
        }
        if !stmt.next().is_null() {
            recurse!(self, stmt.next().cast());
        }
        recurse!(self, stmt.body().cast());
    }

    pub unsafe fn visit_for_in_statement(&self, stmt: Ptr<ForInStatement>) {
        process_node!(self, stmt.base.base.base.base.base.p());
        recurse!(self, stmt.each().cast());
        recurse!(self, stmt.subject().cast());
        recurse!(self, stmt.body().cast());
    }

    pub unsafe fn visit_for_of_statement(&self, stmt: Ptr<ForOfStatement>) {
        process_node!(self, stmt.base.base.base.base.base.p());
        recurse!(self, stmt.each().cast());
        recurse!(self, stmt.subject().cast());
        recurse!(self, stmt.body().cast());
    }

    pub unsafe fn visit_try_catch_statement(&self, stmt: Ptr<TryCatchStatement>) {
        process_node!(self, stmt.base.base.base.p());
        recurse!(self, stmt.try_block().base.base.base.p());
        recurse!(self, stmt.catch_block().base.base.base.p());
    }

    pub unsafe fn visit_try_finally_statement(&self, stmt: Ptr<TryFinallyStatement>) {
        process_node!(self, stmt.base.base.base.p());
        recurse!(self, stmt.try_block().base.base.base.p());
        recurse!(self, stmt.finally_block().base.base.base.p());
    }

    pub unsafe fn visit_function_literal(&self, expr: Ptr<FunctionLiteral>) {
        process_expression!(self, expr.cast());
        let scope = expr.scope();
        recurse_expression_2!(self, scope.declarations());
        // A lazily parsed function literal won't have a body.
        if expr.scope().was_lazily_parsed() {
            return;
        }
        // DCHECK(!has_stack_overflow());
        self.m().depth = self.depth.wrapping_add(1);
        self.impl_().visit_statements(expr.body());
        self.m().depth = self.depth.wrapping_sub(1);
        if self.has_stack_overflow() {
            return;
        }
    }

    pub unsafe fn visit_conditional_chain(&self, expr: Ptr<ConditionalChain>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        let mut i: usize = 0;
        while i < expr.conditional_chain_length() {
            recurse_expression!(self, expr.condition_at(i).cast());
            recurse_expression!(self, expr.then_expression_at(i).cast());
            i += 1;
        }
        recurse!(self, expr.else_expression().cast());
    }

    pub unsafe fn visit_conditional(&self, expr: Ptr<Conditional>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.condition().cast());
        recurse_expression!(self, expr.then_expression().cast());
        recurse_expression!(self, expr.else_expression().cast());
    }

    pub unsafe fn visit_object_literal(&self, expr: Ptr<ObjectLiteral>) {
        process_expression!(self, expr.base.base.base.base.p(), expr.base.base.base.p());
        let props = expr.properties();
        let mut i: i32 = 0;
        while i < props.length() {
            let prop = *props.at(i);
            recurse_expression!(self, prop.key().cast());
            recurse_expression!(self, prop.value().cast());
            i += 1;
        }
    }

    pub unsafe fn visit_array_literal(&self, expr: Ptr<ArrayLiteral>) {
        process_expression!(self, expr.base.base.base.base.p(), expr.base.base.base.p());
        let values = expr.values();
        let mut i: i32 = 0;
        while i < values.length() {
            let value = *values.at(i);
            recurse_expression!(self, value.cast());
            i += 1;
        }
    }

    pub unsafe fn visit_assignment(&self, expr: Ptr<Assignment>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.target().cast());
        recurse_expression!(self, expr.value().cast());
    }

    pub unsafe fn visit_yield(&self, expr: Ptr<Yield>) {
        process_expression!(self, expr.base.base.base.p(), expr.base.base.p());
        recurse_expression!(self, expr.expression().cast());
    }

    pub unsafe fn visit_yield_star(&self, expr: Ptr<YieldStar>) {
        process_expression!(self, expr.base.base.base.p(), expr.base.base.p());
        recurse_expression!(self, expr.expression().cast());
    }

    pub unsafe fn visit_await(&self, expr: Ptr<Await>) {
        process_expression!(self, expr.base.base.base.p(), expr.base.base.p());
        recurse_expression!(self, expr.expression().cast());
    }

    pub unsafe fn visit_throw(&self, expr: Ptr<Throw>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.exception().cast());
    }

    pub unsafe fn visit_optional_chain(&self, expr: Ptr<OptionalChain>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.expression().cast());
    }

    pub unsafe fn visit_property(&self, expr: Ptr<Property>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.obj().cast());
        recurse_expression!(self, expr.key().cast());
    }

    pub unsafe fn visit_call(&self, expr: Ptr<Call>) {
        process_expression!(self, expr.base.base.base.p(), expr.base.base.p());
        recurse_expression!(self, expr.expression().cast());
        let args = expr.arguments();
        let mut i: i32 = 0;
        while i < args.length() {
            let arg = *args.at(i);
            recurse_expression!(self, arg.cast());
            i += 1;
        }
    }

    pub unsafe fn visit_call_new(&self, expr: Ptr<CallNew>) {
        process_expression!(self, expr.base.base.base.p(), expr.base.base.p());
        recurse_expression!(self, expr.expression().cast());
        let args = expr.arguments();
        let mut i: i32 = 0;
        while i < args.length() {
            let arg = *args.at(i);
            recurse_expression!(self, arg.cast());
            i += 1;
        }
    }

    pub unsafe fn visit_call_runtime(&self, expr: Ptr<CallRuntime>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        let args = expr.arguments();
        let mut i: i32 = 0;
        while i < args.length() {
            let arg = *args.at(i);
            recurse_expression!(self, arg.cast());
            i += 1;
        }
    }

    pub unsafe fn visit_unary_operation(&self, expr: Ptr<UnaryOperation>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.expression().cast());
    }

    pub unsafe fn visit_count_operation(&self, expr: Ptr<CountOperation>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.expression().cast());
    }

    pub unsafe fn visit_binary_operation(&self, expr: Ptr<BinaryOperation>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.left().cast());
        recurse_expression!(self, expr.right().cast());
    }

    pub unsafe fn visit_nary_operation(&self, expr: Ptr<NaryOperation>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.first().cast());
        let mut i: usize = 0;
        while i < expr.subsequent_length() {
            recurse_expression!(self, expr.subsequent(i).cast());
            i += 1;
        }
    }

    pub unsafe fn visit_compare_operation(&self, expr: Ptr<CompareOperation>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.left().cast());
        recurse_expression!(self, expr.right().cast());
    }

    pub unsafe fn visit_initialize_class_members_statement(&self, stmt: Ptr<InitializeClassMembersStatement>) {
        process_node!(self, stmt.base.base.p());
        let props = stmt.fields();
        let mut i: i32 = 0;
        while i < props.length() {
            let prop = *props.at(i);
            if !prop.key().is_literal() {
                recurse!(self, prop.key().cast());
            }
            recurse!(self, prop.value().cast());
            if prop.is_auto_accessor() {
                // The generated getter and setter are created after the
                // ClassLiteralProperty value is created, so we visit them in
                // the same order.
                recurse!(self, prop.auto_accessor_info().generated_getter().cast());
                recurse!(self, prop.auto_accessor_info().generated_setter().cast());
            }
            i += 1;
        }
    }

    pub unsafe fn visit_initialize_class_static_elements_statement(
        &self,
        stmt: Ptr<InitializeClassStaticElementsStatement>,
    ) {
        process_node!(self, stmt.base.base.p());
        let elements = stmt.elements();
        let mut i: i32 = 0;
        while i < elements.length() {
            let element = *elements.at(i);
            match element.kind() {
                ClassLiteralStaticElementKind::PROPERTY => {
                    let prop = element.property();
                    if !prop.key().is_literal() {
                        recurse!(self, prop.key().cast());
                    }
                    recurse!(self, prop.value().cast());
                    if prop.is_auto_accessor() {
                        // The generated getter and setter are created after the
                        // ClassLiteralProperty value is created, so we visit them in
                        // the same order.
                        recurse!(self, prop.auto_accessor_info().generated_getter().cast());
                        recurse!(self, prop.auto_accessor_info().generated_setter().cast());
                    }
                }
                ClassLiteralStaticElementKind::STATIC_BLOCK => {
                    recurse!(self, element.static_block().base.base.base.p());
                }
            }
            i += 1;
        }
    }

    pub unsafe fn visit_spread(&self, expr: Ptr<Spread>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.expression().cast());
    }

    pub unsafe fn visit_template_literal(&self, expr: Ptr<TemplateLiteral>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        let range = expr.substitutions();
        for sub in rt::values(range.begin(), range.end()) {
            recurse_expression!(self, sub.cast());
        }
    }

    pub unsafe fn visit_import_call_expression(&self, expr: Ptr<ImportCallExpression>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.specifier().cast());
        if !expr.import_options().is_null() {
            recurse_expression!(self, expr.import_options().cast());
        }
    }

    pub unsafe fn visit_super_call_reference(&self, expr: Ptr<SuperCallReference>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        // DCHECK(!has_stack_overflow());
        self.m().depth = self.depth.wrapping_add(1);
        self.m().depth = self.depth.wrapping_sub(1);
        if self.has_stack_overflow() {
            return;
        }
        // DCHECK(!has_stack_overflow());
        self.m().depth = self.depth.wrapping_add(1);
        self.m().depth = self.depth.wrapping_sub(1);
        if self.has_stack_overflow() {
            return;
        }
    }

    pub unsafe fn visit_super_call_forward_args(&self, expr: Ptr<SuperCallForwardArgs>) {
        process_expression!(self, expr.base.base.p(), expr.cast());
        recurse_expression!(self, expr.expression().base.base.p());
    }
}

rt::derives!([Subclass: Copy] AstTraversalVisitor<Subclass> as AstVisitor<Subclass>);

pub trait VisitNoStackOverflowCheck: Sized {
    unsafe fn visit_no_stack_overflow_check(&self, node: Ptr<AstNode>);
}

rt::forward!(AstTraversalVisitor<AstFunctionLiteralIdReindexer> as VisitNoStackOverflowCheck: visit_no_stack_overflow_check(&self, node: Ptr<AstNode>) = Self::visit_no_stack_overflow_check);
rt::forward!(AstTraversalVisitor<SourceRangeAstVisitor> as VisitNoStackOverflowCheck: visit_no_stack_overflow_check(&self, node: Ptr<AstNode>) = Self::visit_no_stack_overflow_check);

macro_rules! process_node {
    ($this:expr, $node:expr) => {
        if !$this.impl_().visit_node($node) {
            return;
        }
    };
}
pub(crate) use process_node;

macro_rules! process_expression {
    ($this:expr, $node:expr, $node_2:expr) => {
        if !$this.impl_().visit_node($node) {
            return;
        }
        if !$this.impl_().visit_expression($node_2) {
            return;
        }
    };
    ($this:expr, $node:expr) => {
        if !$this.impl_().visit_node($node) {
            return;
        }
        if !$this.impl_().visit_expression($node) {
            return;
        }
    };
}
pub(crate) use process_expression;

macro_rules! recurse {
    ($this:expr, $a:expr) => {
        // DCHECK(!has_stack_overflow());
        $this.impl_().visit($a);
        if $this.has_stack_overflow() {
            return;
        }
    };
}
pub(crate) use recurse;

macro_rules! recurse_expression {
    ($this:expr, $a:expr) => {
        // DCHECK(!has_stack_overflow());
        $this.m().depth = $this.depth.wrapping_add(1);
        $this.impl_().visit($a);
        $this.m().depth = $this.depth.wrapping_sub(1);
        if $this.has_stack_overflow() {
            return;
        }
    };
}
pub(crate) use recurse_expression;

macro_rules! recurse_expression_2 {
    ($this:expr, $a:expr) => {
        // DCHECK(!has_stack_overflow());
        $this.m().depth = $this.depth.wrapping_add(1);
        $this.impl_().visit_declarations($a);
        $this.m().depth = $this.depth.wrapping_sub(1);
        if $this.has_stack_overflow() {
            return;
        }
    };
}
pub(crate) use recurse_expression_2;

rt::forward!(AstTraversalVisitor<AstFunctionLiteralIdReindexer> as VisitAssignment: visit_assignment(&self, expr: Ptr<Assignment>) = Self::visit_assignment);
rt::forward!(AstTraversalVisitor<SourceRangeAstVisitor> as VisitAssignment: visit_assignment(&self, expr: Ptr<Assignment>) = Self::visit_assignment);

pub trait VisitAssignment: Sized {
    unsafe fn visit_assignment(&self, expr: Ptr<Assignment>);
}

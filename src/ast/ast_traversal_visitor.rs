// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/ast-traversal-visitor.h

use crate::src::ast::ast::{
    ArrayLiteral, Assignment, AstNode, AstNodeNodeType, AstVisitor, AutoAccessorGetterBody, AutoAccessorInfo,
    AutoAccessorSetterBody, Await, BinaryOperation, Block, BreakStatement, Call, CallBase, CallNew, CallRuntime,
    CaseClause, ClassLiteral, ClassLiteralProperty, ClassLiteralStaticElement, ClassLiteralStaticElementKind,
    CompareOperation, CompoundAssignment, Conditional, ConditionalChain, ContinueStatement, CountOperation,
    DebuggerStatement, Declaration, DoWhileStatement, EmptyParentheses, Expression, ExpressionStatement,
    ForEachStatement, ForInStatement, ForOfStatement, ForStatement, FunctionDeclaration, FunctionLiteral,
    GetTemplateObject, IfStatement, ImportCallExpression, InitializeClassMembersStatement,
    InitializeClassStaticElementsStatement, Literal, NaryOperation, NativeFunctionLiteral, ObjectLiteral,
    ObjectLiteralProperty, OptionalChain, Property, RegExpLiteral, ReturnStatement, SloppyBlockFunctionStatement,
    Spread, Statement, SuperCallForwardArgs, SuperCallReference, SuperPropertyReference, SwitchStatement,
    TemplateLiteral, ThisExpression, Throw, TryCatchStatement, TryFinallyStatement, UnaryOperation,
    VariableDeclaration, VariableProxy, WhileStatement, WithStatement, Yield, YieldStar,
};
use crate::src::ast::ast_function_literal_id_reindexer::AstFunctionLiteralIdReindexer;
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor;
use crate::src::base::logging::{check_with_msg, v8_fatal};
use crate::src::base::threaded_list::{ThreadedListBase, ThreadedListBaseIterator};
use crate::src::utils::utils::get_current_stack_position;
use crate::src::zone::zone_list::ZoneList;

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
    pub root: *mut AstNode,
    pub depth: i32,
    pub _of: std::marker::PhantomData<Subclass>,
}

impl<Subclass: Copy> AstTraversalVisitor<Subclass> {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        // This is a guard against forgotten handling of stack overflows,
        // the visitor must call clear_stack_overflow() if it was handled.
        check_with_msg!(!Self::has_stack_overflow(this), c"Unhandled stack overflow");
    }

    #[inline]
    pub unsafe fn visit_expression(this: *mut Self, node: *mut Expression) -> bool { true }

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
    pub unsafe fn has_stack_overflow(this: *const Self) -> bool { (*this).stack_overflow }

    #[inline]
    pub unsafe fn initialize_ast_visitor(this: *mut Self, stack_limit: usize) {
        (*this).stack_limit = stack_limit;
        (*this).stack_overflow = false;
    }

    #[inline]
    pub unsafe fn visit(this: *mut Self, node: *mut AstNode)
    where
        Self: VisitNoStackOverflowCheck,
    {
        if Self::check_stack_overflow(this) {
            return;
        }
        <Self as VisitNoStackOverflowCheck>::visit_no_stack_overflow_check(this, node);
    }

    pub unsafe fn new(stack_limit: usize, root: *mut AstNode) -> Self {
        let mut this = Self { stack_limit: 0, stack_overflow: false, root, depth: 0, _of: std::marker::PhantomData };
        Self::initialize_ast_visitor(&raw mut this, stack_limit);
        this
    }

    /// Iteration left-to-right.
    pub unsafe fn visit_declarations(this: *mut Self, decls: *mut ThreadedListBase<Declaration>)
    where
        Self: VisitNoStackOverflowCheck,
    {
        let mut begin = <ThreadedListBase<Declaration>>::begin(decls);
        let end = <ThreadedListBase<Declaration>>::end(decls);
        while !begin.eq(end) {
            let decl = *<ThreadedListBaseIterator<Declaration>>::deref(&raw mut begin);
            Self::visit(
                AstVisitor::<Subclass>::impl_(this as *mut AstVisitor<Subclass>) as *mut Self,
                decl as *mut AstNode,
            );
            if Self::has_stack_overflow(this) {
                return;
            }
            <ThreadedListBaseIterator<Declaration>>::inc(&raw mut begin);
        }
    }

    pub unsafe fn visit_statements(this: *mut Self, stmts: *const ZoneList<*mut Statement>)
    where
        Self: VisitNoStackOverflowCheck,
    {
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Statement>::length(stmts) {
            let stmt = *ZoneList::<*mut Statement>::at(stmts, i);
            Self::visit(
                AstVisitor::<Subclass>::impl_(this as *mut AstVisitor<Subclass>) as *mut Self,
                stmt as *mut AstNode,
            );
            if Self::has_stack_overflow(this) {
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn visit_compound_assignment(this: *mut Self, expr: *mut CompoundAssignment)
    where
        Self: VisitAssignment,
    {
        <Self as VisitAssignment>::visit_assignment(this, expr as *mut Assignment);
    }
}

impl AstTraversalVisitor<SourceRangeAstVisitor> {
    #[inline]
    pub unsafe fn run(this: *mut Self) { Self::visit(this, (*this).root); }

    #[inline]
    pub unsafe fn visit_no_stack_overflow_check(this: *mut Self, node: *mut AstNode) {
        match (*node).node_type() {
            AstNodeNodeType::VariableDeclaration => {
                Self::visit_variable_declaration(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut VariableDeclaration,
                );
            }
            AstNodeNodeType::FunctionDeclaration => {
                Self::visit_function_declaration(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut FunctionDeclaration,
                );
            }
            AstNodeNodeType::DoWhileStatement => {
                Self::visit_do_while_statement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut DoWhileStatement,
                );
            }
            AstNodeNodeType::WhileStatement => {
                Self::visit_while_statement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut WhileStatement,
                );
            }
            AstNodeNodeType::ForStatement => {
                Self::visit_for_statement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ForStatement,
                );
            }
            AstNodeNodeType::ForInStatement => {
                Self::visit_for_in_statement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ForInStatement,
                );
            }
            AstNodeNodeType::ForOfStatement => {
                Self::visit_for_of_statement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ForOfStatement,
                );
            }
            AstNodeNodeType::Block => {
                SourceRangeAstVisitor::visit_block(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
                    node as *mut Block,
                );
            }
            AstNodeNodeType::SwitchStatement => {
                SourceRangeAstVisitor::visit_switch_statement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
                    node as *mut SwitchStatement,
                );
            }
            AstNodeNodeType::ExpressionStatement => {
                Self::visit_expression_statement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ExpressionStatement,
                );
            }
            AstNodeNodeType::EmptyStatement => {}
            AstNodeNodeType::SloppyBlockFunctionStatement => {
                Self::visit_sloppy_block_function_statement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut SloppyBlockFunctionStatement,
                );
            }
            AstNodeNodeType::IfStatement => {
                Self::visit_if_statement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut IfStatement,
                );
            }
            AstNodeNodeType::ContinueStatement => {
                Self::visit_continue_statement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ContinueStatement,
                );
            }
            AstNodeNodeType::BreakStatement => {
                Self::visit_break_statement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut BreakStatement,
                );
            }
            AstNodeNodeType::ReturnStatement => {
                Self::visit_return_statement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ReturnStatement,
                );
            }
            AstNodeNodeType::WithStatement => {
                Self::visit_with_statement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut WithStatement,
                );
            }
            AstNodeNodeType::TryCatchStatement => {
                SourceRangeAstVisitor::visit_try_catch_statement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
                    node as *mut TryCatchStatement,
                );
            }
            AstNodeNodeType::TryFinallyStatement => {
                SourceRangeAstVisitor::visit_try_finally_statement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
                    node as *mut TryFinallyStatement,
                );
            }
            AstNodeNodeType::DebuggerStatement => {
                Self::visit_debugger_statement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut DebuggerStatement,
                );
            }
            AstNodeNodeType::InitializeClassMembersStatement => {
                Self::visit_initialize_class_members_statement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut InitializeClassMembersStatement,
                );
            }
            AstNodeNodeType::InitializeClassStaticElementsStatement => {
                Self::visit_initialize_class_static_elements_statement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut InitializeClassStaticElementsStatement,
                );
            }
            AstNodeNodeType::AutoAccessorGetterBody => {
                Self::visit_auto_accessor_getter_body(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut AutoAccessorGetterBody,
                );
            }
            AstNodeNodeType::AutoAccessorSetterBody => {
                Self::visit_auto_accessor_setter_body(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut AutoAccessorSetterBody,
                );
            }
            AstNodeNodeType::RegExpLiteral => {
                Self::visit_regexp_literal(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut RegExpLiteral,
                );
            }
            AstNodeNodeType::ObjectLiteral => {
                Self::visit_object_literal(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ObjectLiteral,
                );
            }
            AstNodeNodeType::ArrayLiteral => {
                Self::visit_array_literal(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ArrayLiteral,
                );
            }
            AstNodeNodeType::Assignment => {
                Self::visit_assignment(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut Assignment,
                );
            }
            AstNodeNodeType::Await => {
                Self::visit_await(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut Await,
                );
            }
            AstNodeNodeType::BinaryOperation => {
                Self::visit_binary_operation(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut BinaryOperation,
                );
            }
            AstNodeNodeType::NaryOperation => {
                Self::visit_nary_operation(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut NaryOperation,
                );
            }
            AstNodeNodeType::Call => {
                Self::visit_call(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut Call,
                );
            }
            AstNodeNodeType::SuperCallForwardArgs => {
                Self::visit_super_call_forward_args(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut SuperCallForwardArgs,
                );
            }
            AstNodeNodeType::CallNew => {
                Self::visit_call_new(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut CallNew,
                );
            }
            AstNodeNodeType::CallRuntime => {
                Self::visit_call_runtime(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut CallRuntime,
                );
            }
            AstNodeNodeType::ClassLiteral => {
                Self::visit_class_literal(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ClassLiteral,
                );
            }
            AstNodeNodeType::CompareOperation => {
                Self::visit_compare_operation(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut CompareOperation,
                );
            }
            AstNodeNodeType::CompoundAssignment => {
                Self::visit_compound_assignment(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut CompoundAssignment,
                );
            }
            AstNodeNodeType::ConditionalChain => {
                Self::visit_conditional_chain(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ConditionalChain,
                );
            }
            AstNodeNodeType::Conditional => {
                Self::visit_conditional(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut Conditional,
                );
            }
            AstNodeNodeType::CountOperation => {
                Self::visit_count_operation(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut CountOperation,
                );
            }
            AstNodeNodeType::EmptyParentheses => {
                Self::visit_empty_parentheses(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut EmptyParentheses,
                );
            }
            AstNodeNodeType::FunctionLiteral => {
                SourceRangeAstVisitor::visit_function_literal(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
                    node as *mut FunctionLiteral,
                );
            }
            AstNodeNodeType::GetTemplateObject => {
                Self::visit_get_template_object(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut GetTemplateObject,
                );
            }
            AstNodeNodeType::ImportCallExpression => {
                Self::visit_import_call_expression(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ImportCallExpression,
                );
            }
            AstNodeNodeType::Literal => {
                Self::visit_literal(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut Literal,
                );
            }
            AstNodeNodeType::NativeFunctionLiteral => {
                Self::visit_native_function_literal(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut NativeFunctionLiteral,
                );
            }
            AstNodeNodeType::OptionalChain => {
                Self::visit_optional_chain(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut OptionalChain,
                );
            }
            AstNodeNodeType::Property => {
                Self::visit_property(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut Property,
                );
            }
            AstNodeNodeType::Spread => {
                Self::visit_spread(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut Spread,
                );
            }
            AstNodeNodeType::SuperCallReference => {
                Self::visit_super_call_reference(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut SuperCallReference,
                );
            }
            AstNodeNodeType::SuperPropertyReference => {
                Self::visit_super_property_reference(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut SuperPropertyReference,
                );
            }
            AstNodeNodeType::TemplateLiteral => {
                Self::visit_template_literal(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut TemplateLiteral,
                );
            }
            AstNodeNodeType::ThisExpression => {
                Self::visit_this_expression(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ThisExpression,
                );
            }
            AstNodeNodeType::Throw => {
                Self::visit_throw(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut Throw,
                );
            }
            AstNodeNodeType::UnaryOperation => {
                Self::visit_unary_operation(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut UnaryOperation,
                );
            }
            AstNodeNodeType::VariableProxy => {
                Self::visit_variable_proxy(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut VariableProxy,
                );
            }
            AstNodeNodeType::Yield => {
                Self::visit_yield(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut Yield,
                );
            }
            AstNodeNodeType::YieldStar => {
                Self::visit_yield_star(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut YieldStar,
                );
            }
            AstNodeNodeType::FailureExpression => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
        }
    }

    pub unsafe fn visit_variable_declaration(this: *mut Self, decl: *mut VariableDeclaration) {
        process_node!(this, &raw mut (*decl).base.base);
    }

    pub unsafe fn visit_function_declaration(this: *mut Self, decl: *mut FunctionDeclaration) {
        process_node!(this, &raw mut (*decl).base.base);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            FunctionDeclaration::fun(decl) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_block(this: *mut Self, stmt: *mut Block) {
        process_node!(this, &raw mut (*stmt).base.base.base);
        if !Block::scope(stmt).is_null() {
            (*this).depth = (*this).depth.wrapping_add(1);
            Self::visit_declarations(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                Scope::declarations(Block::scope(stmt)),
            );
            (*this).depth = (*this).depth.wrapping_sub(1);
            if Self::has_stack_overflow(this) {
                return;
            }
        }
        Self::visit_statements(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            Block::statements(stmt),
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_expression_statement(this: *mut Self, stmt: *mut ExpressionStatement) {
        process_node!(this, &raw mut (*stmt).base.base);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            (*stmt).expression() as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_sloppy_block_function_statement(this: *mut Self, stmt: *mut SloppyBlockFunctionStatement) {
        process_node!(this, &raw mut (*stmt).base.base);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            SloppyBlockFunctionStatement::statement(stmt) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_if_statement(this: *mut Self, stmt: *mut IfStatement) {
        process_node!(this, &raw mut (*stmt).base.base);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            IfStatement::condition(stmt) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            IfStatement::then_statement(stmt) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            IfStatement::else_statement(stmt) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_continue_statement(this: *mut Self, stmt: *mut ContinueStatement) {
        process_node!(this, &raw mut (*stmt).base.base.base);
    }

    pub unsafe fn visit_break_statement(this: *mut Self, stmt: *mut BreakStatement) {
        process_node!(this, &raw mut (*stmt).base.base.base);
    }

    pub unsafe fn visit_return_statement(this: *mut Self, stmt: *mut ReturnStatement) {
        process_node!(this, &raw mut (*stmt).base.base.base);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            ReturnStatement::expression(stmt) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_with_statement(this: *mut Self, stmt: *mut WithStatement) {
        process_node!(this, &raw mut (*stmt).base.base);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            WithStatement::expression(stmt) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            WithStatement::statement(stmt) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_switch_statement(this: *mut Self, stmt: *mut SwitchStatement) {
        process_node!(this, &raw mut (*stmt).base.base.base);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            SwitchStatement::tag(stmt) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        let clauses = SwitchStatement::cases(stmt);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut CaseClause>::length(clauses) {
            let clause = *ZoneList::<*mut CaseClause>::at(clauses, i);
            if !CaseClause::is_default(clause) {
                let label = CaseClause::label(clause);
                Self::visit(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    label as *mut AstNode,
                );
                if Self::has_stack_overflow(this) {
                    return;
                }
            }
            let stmts = CaseClause::statements(clause) as *const ZoneList<*mut Statement>;
            Self::visit_statements(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                stmts,
            );
            if Self::has_stack_overflow(this) {
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn visit_do_while_statement(this: *mut Self, stmt: *mut DoWhileStatement) {
        process_node!(this, &raw mut (*stmt).base.base.base.base);
        recurse!(this, stmt);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            DoWhileStatement::cond(stmt) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_while_statement(this: *mut Self, stmt: *mut WhileStatement) {
        process_node!(this, &raw mut (*stmt).base.base.base.base);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            WhileStatement::cond(stmt) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        recurse!(this, stmt);
    }

    pub unsafe fn visit_for_statement(this: *mut Self, stmt: *mut ForStatement) {
        process_node!(this, &raw mut (*stmt).base.base.base.base);
        if !ForStatement::init(stmt).is_null() {
            Self::visit(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                ForStatement::init(stmt) as *mut AstNode,
            );
            if Self::has_stack_overflow(this) {
                return;
            }
        }
        if !ForStatement::cond(stmt).is_null() {
            Self::visit(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                ForStatement::cond(stmt) as *mut AstNode,
            );
            if Self::has_stack_overflow(this) {
                return;
            }
        }
        if !ForStatement::next(stmt).is_null() {
            Self::visit(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                ForStatement::next(stmt) as *mut AstNode,
            );
            if Self::has_stack_overflow(this) {
                return;
            }
        }
        recurse!(this, stmt);
    }

    pub unsafe fn visit_for_in_statement(this: *mut Self, stmt: *mut ForInStatement) {
        process_node!(this, &raw mut (*stmt).base.base.base.base.base);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            ForEachStatement::each(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            ForEachStatement::subject(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            (*stmt).base.base.body() as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_for_of_statement(this: *mut Self, stmt: *mut ForOfStatement) {
        process_node!(this, &raw mut (*stmt).base.base.base.base.base);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            ForEachStatement::each(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            ForEachStatement::subject(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            (*stmt).base.base.body() as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_try_catch_statement(this: *mut Self, stmt: *mut TryCatchStatement) {
        process_node!(this, &raw mut (*stmt).base.base.base);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            &raw mut (*(*stmt).base.try_block()).base.base.base,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            &raw mut (*TryCatchStatement::catch_block(stmt)).base.base.base,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_try_finally_statement(this: *mut Self, stmt: *mut TryFinallyStatement) {
        process_node!(this, &raw mut (*stmt).base.base.base);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            &raw mut (*(*stmt).base.try_block()).base.base.base,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            &raw mut (*TryFinallyStatement::finally_block(stmt)).base.base.base,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_debugger_statement(this: *mut Self, stmt: *mut DebuggerStatement) {
        process_node!(this, &raw mut (*stmt).base.base);
    }

    pub unsafe fn visit_function_literal(this: *mut Self, expr: *mut FunctionLiteral) {
        process_expression!(this, expr as *mut AstNode, expr as *mut Expression);
        let scope = FunctionLiteral::scope(expr);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit_declarations(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            Scope::declarations(scope as *mut Scope),
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        // A lazily parsed function literal won't have a body.
        if DeclarationScope::was_lazily_parsed(FunctionLiteral::scope(expr)) {
            return;
        }
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit_statements(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            FunctionLiteral::body(expr),
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_native_function_literal(this: *mut Self, expr: *mut NativeFunctionLiteral) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
    }

    pub unsafe fn visit_conditional_chain(this: *mut Self, expr: *mut ConditionalChain) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        let mut i: usize = 0;
        while i < ConditionalChain::conditional_chain_length(expr) {
            (*this).depth = (*this).depth.wrapping_add(1);
            Self::visit(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                ConditionalChain::condition_at(expr, i) as *mut AstNode,
            );
            (*this).depth = (*this).depth.wrapping_sub(1);
            if Self::has_stack_overflow(this) {
                return;
            }
            (*this).depth = (*this).depth.wrapping_add(1);
            Self::visit(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                ConditionalChain::then_expression_at(expr, i) as *mut AstNode,
            );
            (*this).depth = (*this).depth.wrapping_sub(1);
            if Self::has_stack_overflow(this) {
                return;
            }
            i += 1;
        }
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            ConditionalChain::else_expression(expr) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_conditional(this: *mut Self, expr: *mut Conditional) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            Conditional::condition(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            Conditional::then_expression(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            Conditional::else_expression(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_variable_proxy(this: *mut Self, expr: *mut VariableProxy) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
    }

    pub unsafe fn visit_literal(this: *mut Self, expr: *mut Literal) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
    }

    pub unsafe fn visit_regexp_literal(this: *mut Self, expr: *mut RegExpLiteral) {
        process_expression!(this, &raw mut (*expr).base.base.base, &raw mut (*expr).base.base);
    }

    pub unsafe fn visit_object_literal(this: *mut Self, expr: *mut ObjectLiteral) {
        process_expression!(this, &raw mut (*expr).base.base.base.base, &raw mut (*expr).base.base.base);
        let props = ObjectLiteral::properties(expr) as *const ZoneList<*mut ObjectLiteralProperty>;
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ObjectLiteralProperty>::length(props) {
            let prop = *ZoneList::<*mut ObjectLiteralProperty>::at(props, i);
            (*this).depth = (*this).depth.wrapping_add(1);
            Self::visit(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                (*prop).base.key() as *mut AstNode,
            );
            (*this).depth = (*this).depth.wrapping_sub(1);
            if Self::has_stack_overflow(this) {
                return;
            }
            recurse_expression_3!(this, prop);
            i += 1;
        }
    }

    pub unsafe fn visit_array_literal(this: *mut Self, expr: *mut ArrayLiteral) {
        process_expression!(this, &raw mut (*expr).base.base.base.base, &raw mut (*expr).base.base.base);
        let values = ArrayLiteral::values(expr);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Expression>::length(values) {
            let value = *ZoneList::<*mut Expression>::at(values, i);
            (*this).depth = (*this).depth.wrapping_add(1);
            Self::visit(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                value as *mut AstNode,
            );
            (*this).depth = (*this).depth.wrapping_sub(1);
            if Self::has_stack_overflow(this) {
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn visit_assignment(this: *mut Self, expr: *mut Assignment) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            Assignment::target(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            Assignment::value(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_yield(this: *mut Self, expr: *mut Yield) {
        process_expression!(this, &raw mut (*expr).base.base.base, &raw mut (*expr).base.base);
        recurse_expression_2!(this, expr);
    }

    pub unsafe fn visit_yield_star(this: *mut Self, expr: *mut YieldStar) {
        process_expression!(this, &raw mut (*expr).base.base.base, &raw mut (*expr).base.base);
        recurse_expression_2!(this, expr);
    }

    pub unsafe fn visit_await(this: *mut Self, expr: *mut Await) {
        process_expression!(this, &raw mut (*expr).base.base.base, &raw mut (*expr).base.base);
        recurse_expression_2!(this, expr);
    }

    pub unsafe fn visit_throw(this: *mut Self, expr: *mut Throw) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            (*expr).exception() as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_optional_chain(this: *mut Self, expr: *mut OptionalChain) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            (*expr).expression() as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_property(this: *mut Self, expr: *mut Property) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            Property::obj(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            Property::key(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_call(this: *mut Self, expr: *mut Call) {
        process_expression!(this, &raw mut (*expr).base.base.base, &raw mut (*expr).base.base);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            CallBase::expression(expr as *const CallBase) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        let args = CallBase::arguments(expr as *const CallBase);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Expression>::length(args) {
            let arg = *ZoneList::<*mut Expression>::at(args, i);
            recurse_expression!(this, arg);
            i += 1;
        }
    }

    pub unsafe fn visit_call_new(this: *mut Self, expr: *mut CallNew) {
        process_expression!(this, &raw mut (*expr).base.base.base, &raw mut (*expr).base.base);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            CallBase::expression(expr as *const CallBase) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        let args = CallBase::arguments(expr as *const CallBase);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Expression>::length(args) {
            let arg = *ZoneList::<*mut Expression>::at(args, i);
            recurse_expression!(this, arg);
            i += 1;
        }
    }

    pub unsafe fn visit_call_runtime(this: *mut Self, expr: *mut CallRuntime) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        let args = CallRuntime::arguments(expr);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Expression>::length(args) {
            let arg = *ZoneList::<*mut Expression>::at(args, i);
            recurse_expression!(this, arg);
            i += 1;
        }
    }

    pub unsafe fn visit_unary_operation(this: *mut Self, expr: *mut UnaryOperation) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            (*expr).expression() as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_count_operation(this: *mut Self, expr: *mut CountOperation) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            (*expr).expression() as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_binary_operation(this: *mut Self, expr: *mut BinaryOperation) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            BinaryOperation::left(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            BinaryOperation::right(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_nary_operation(this: *mut Self, expr: *mut NaryOperation) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            NaryOperation::first(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        let mut i: usize = 0;
        while i < NaryOperation::subsequent_length(expr) {
            (*this).depth = (*this).depth.wrapping_add(1);
            Self::visit(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                NaryOperation::subsequent(expr, i) as *mut AstNode,
            );
            (*this).depth = (*this).depth.wrapping_sub(1);
            if Self::has_stack_overflow(this) {
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn visit_compare_operation(this: *mut Self, expr: *mut CompareOperation) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            CompareOperation::left(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            CompareOperation::right(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_this_expression(this: *mut Self, expr: *mut ThisExpression) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
    }

    pub unsafe fn visit_class_literal(this: *mut Self, expr: *mut ClassLiteral) {
        process_expression!(this, expr as *mut AstNode, expr as *mut Expression);
        if !ClassLiteral::extends(expr).is_null() {
            (*this).depth = (*this).depth.wrapping_add(1);
            Self::visit(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                ClassLiteral::extends(expr) as *mut AstNode,
            );
            (*this).depth = (*this).depth.wrapping_sub(1);
            if Self::has_stack_overflow(this) {
                return;
            }
        }
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            ClassLiteral::constructor(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        if !ClassLiteral::static_initializer(expr).is_null() {
            (*this).depth = (*this).depth.wrapping_add(1);
            Self::visit(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                ClassLiteral::static_initializer(expr) as *mut AstNode,
            );
            (*this).depth = (*this).depth.wrapping_sub(1);
            if Self::has_stack_overflow(this) {
                return;
            }
        }
        if !ClassLiteral::instance_members_initializer_function(expr).is_null() {
            (*this).depth = (*this).depth.wrapping_add(1);
            Self::visit(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                ClassLiteral::instance_members_initializer_function(expr) as *mut AstNode,
            );
            (*this).depth = (*this).depth.wrapping_sub(1);
            if Self::has_stack_overflow(this) {
                return;
            }
        }
        let private_members = ClassLiteral::private_members(expr);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralProperty>::length(private_members) {
            let prop = *ZoneList::<*mut ClassLiteralProperty>::at(private_members, i);
            recurse_expression_3!(this, prop);
            i += 1;
        }
        let props = ClassLiteral::public_members(expr);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralProperty>::length(props) {
            let prop = *ZoneList::<*mut ClassLiteralProperty>::at(props, i);
            if !(*(*prop).base.key()).base.is_literal() {
                (*this).depth = (*this).depth.wrapping_add(1);
                Self::visit(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    (*prop).base.key() as *mut AstNode,
                );
                (*this).depth = (*this).depth.wrapping_sub(1);
                if Self::has_stack_overflow(this) {
                    return;
                }
            }
            recurse_expression_3!(this, prop);
            i += 1;
        }
    }

    pub unsafe fn visit_initialize_class_members_statement(
        this: *mut Self,
        stmt: *mut InitializeClassMembersStatement,
    ) {
        process_node!(this, &raw mut (*stmt).base.base);
        let props = (*stmt).fields();
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralProperty>::length(props) {
            let prop = *ZoneList::<*mut ClassLiteralProperty>::at(props, i);
            if !(*(*prop).base.key()).base.is_literal() {
                Self::visit(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    (*prop).base.key() as *mut AstNode,
                );
                if Self::has_stack_overflow(this) {
                    return;
                }
            }
            Self::visit(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                (*prop).base.value() as *mut AstNode,
            );
            if Self::has_stack_overflow(this) {
                return;
            }
            if ClassLiteralProperty::is_auto_accessor(prop) {
                // The generated getter and setter are created after the
                // ClassLiteralProperty value is created, so we visit them in
                // the same order.
                Self::visit(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    AutoAccessorInfo::generated_getter(ClassLiteralProperty::auto_accessor_info(prop)) as *mut AstNode,
                );
                if Self::has_stack_overflow(this) {
                    return;
                }
                Self::visit(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    AutoAccessorInfo::generated_setter(ClassLiteralProperty::auto_accessor_info(prop)) as *mut AstNode,
                );
                if Self::has_stack_overflow(this) {
                    return;
                }
            }
            i += 1;
        }
    }

    pub unsafe fn visit_initialize_class_static_elements_statement(
        this: *mut Self,
        stmt: *mut InitializeClassStaticElementsStatement,
    ) {
        process_node!(this, &raw mut (*stmt).base.base);
        let elements = (*stmt).elements();
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralStaticElement>::length(elements) {
            let element = *ZoneList::<*mut ClassLiteralStaticElement>::at(elements, i);
            match (*element).kind() {
                ClassLiteralStaticElementKind::PROPERTY => {
                    let prop = (*element).property();
                    if !(*(*prop).base.key()).base.is_literal() {
                        Self::visit(
                            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                                as *mut Self,
                            (*prop).base.key() as *mut AstNode,
                        );
                        if Self::has_stack_overflow(this) {
                            return;
                        }
                    }
                    Self::visit(
                        AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                            as *mut Self,
                        (*prop).base.value() as *mut AstNode,
                    );
                    if Self::has_stack_overflow(this) {
                        return;
                    }
                    if ClassLiteralProperty::is_auto_accessor(prop) {
                        // The generated getter and setter are created after the
                        // ClassLiteralProperty value is created, so we visit them in
                        // the same order.
                        Self::visit(
                            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                                as *mut Self,
                            AutoAccessorInfo::generated_getter(ClassLiteralProperty::auto_accessor_info(prop))
                                as *mut AstNode,
                        );
                        if Self::has_stack_overflow(this) {
                            return;
                        }
                        Self::visit(
                            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                                as *mut Self,
                            AutoAccessorInfo::generated_setter(ClassLiteralProperty::auto_accessor_info(prop))
                                as *mut AstNode,
                        );
                        if Self::has_stack_overflow(this) {
                            return;
                        }
                    }
                }
                ClassLiteralStaticElementKind::STATIC_BLOCK => {
                    Self::visit(
                        AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                            as *mut Self,
                        &raw mut (*(*element).static_block()).base.base.base,
                    );
                    if Self::has_stack_overflow(this) {
                        return;
                    }
                }
            }
            i += 1;
        }
    }

    pub unsafe fn visit_auto_accessor_getter_body(this: *mut Self, stmt: *mut AutoAccessorGetterBody) {
        process_node!(this, &raw mut (*stmt).base.base);
    }

    pub unsafe fn visit_auto_accessor_setter_body(this: *mut Self, stmt: *mut AutoAccessorSetterBody) {
        process_node!(this, &raw mut (*stmt).base.base);
    }

    pub unsafe fn visit_spread(this: *mut Self, expr: *mut Spread) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            Spread::expression(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_empty_parentheses(this: *mut Self, expr: *mut EmptyParentheses) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
    }

    pub unsafe fn visit_get_template_object(this: *mut Self, expr: *mut GetTemplateObject) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
    }

    pub unsafe fn visit_template_literal(this: *mut Self, expr: *mut TemplateLiteral) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        let range = TemplateLiteral::substitutions(expr);
        for sub in
            rt::values(ZoneList::<*mut Expression>::begin_const(range), ZoneList::<*mut Expression>::end_const(range))
        {
            (*this).depth = (*this).depth.wrapping_add(1);
            Self::visit(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                sub as *mut AstNode,
            );
            (*this).depth = (*this).depth.wrapping_sub(1);
            if Self::has_stack_overflow(this) {
                return;
            }
        }
    }

    pub unsafe fn visit_import_call_expression(this: *mut Self, expr: *mut ImportCallExpression) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            ImportCallExpression::specifier(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        if !ImportCallExpression::import_options(expr).is_null() {
            (*this).depth = (*this).depth.wrapping_add(1);
            Self::visit(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                ImportCallExpression::import_options(expr) as *mut AstNode,
            );
            (*this).depth = (*this).depth.wrapping_sub(1);
            if Self::has_stack_overflow(this) {
                return;
            }
        }
    }

    pub unsafe fn visit_super_property_reference(this: *mut Self, expr: *mut SuperPropertyReference) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
    }

    pub unsafe fn visit_super_call_reference(this: *mut Self, expr: *mut SuperCallReference) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit_variable_proxy(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            SuperCallReference::new_target_var(expr),
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit_variable_proxy(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            SuperCallReference::this_function_var(expr),
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_super_call_forward_args(this: *mut Self, expr: *mut SuperCallForwardArgs) {
        process_expression!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            &raw mut (*(*expr).expression()).base.base,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }
}

impl AstTraversalVisitor<AstFunctionLiteralIdReindexer> {
    #[inline]
    pub unsafe fn visit_node(this: *mut Self, node: *mut AstNode) -> bool { true }

    #[inline]
    pub unsafe fn clear_stack_overflow(this: *mut Self) { (*this).stack_overflow = false; }

    #[inline]
    pub unsafe fn visit_no_stack_overflow_check(this: *mut Self, node: *mut AstNode) {
        match (*node).node_type() {
            AstNodeNodeType::VariableDeclaration => {}
            AstNodeNodeType::FunctionDeclaration => {
                Self::visit_function_declaration(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut FunctionDeclaration,
                );
            }
            AstNodeNodeType::DoWhileStatement => {
                Self::visit_do_while_statement(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut DoWhileStatement,
                );
            }
            AstNodeNodeType::WhileStatement => {
                Self::visit_while_statement(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut WhileStatement,
                );
            }
            AstNodeNodeType::ForStatement => {
                Self::visit_for_statement(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut ForStatement,
                );
            }
            AstNodeNodeType::ForInStatement => {
                Self::visit_for_in_statement(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut ForInStatement,
                );
            }
            AstNodeNodeType::ForOfStatement => {
                Self::visit_for_of_statement(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut ForOfStatement,
                );
            }
            AstNodeNodeType::Block => {
                Self::visit_block(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut Block,
                );
            }
            AstNodeNodeType::SwitchStatement => {
                Self::visit_switch_statement(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut SwitchStatement,
                );
            }
            AstNodeNodeType::ExpressionStatement => {
                Self::visit_expression_statement(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut ExpressionStatement,
                );
            }
            AstNodeNodeType::EmptyStatement => {}
            AstNodeNodeType::SloppyBlockFunctionStatement => {
                Self::visit_sloppy_block_function_statement(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut SloppyBlockFunctionStatement,
                );
            }
            AstNodeNodeType::IfStatement => {
                Self::visit_if_statement(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut IfStatement,
                );
            }
            AstNodeNodeType::ContinueStatement => {}
            AstNodeNodeType::BreakStatement => {}
            AstNodeNodeType::ReturnStatement => {
                Self::visit_return_statement(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut ReturnStatement,
                );
            }
            AstNodeNodeType::WithStatement => {
                Self::visit_with_statement(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut WithStatement,
                );
            }
            AstNodeNodeType::TryCatchStatement => {
                Self::visit_try_catch_statement(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut TryCatchStatement,
                );
            }
            AstNodeNodeType::TryFinallyStatement => {
                Self::visit_try_finally_statement(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut TryFinallyStatement,
                );
            }
            AstNodeNodeType::DebuggerStatement => {}
            AstNodeNodeType::InitializeClassMembersStatement => {
                Self::visit_initialize_class_members_statement(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut InitializeClassMembersStatement,
                );
            }
            AstNodeNodeType::InitializeClassStaticElementsStatement => {
                Self::visit_initialize_class_static_elements_statement(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut InitializeClassStaticElementsStatement,
                );
            }
            AstNodeNodeType::AutoAccessorGetterBody => {}
            AstNodeNodeType::AutoAccessorSetterBody => {}
            AstNodeNodeType::RegExpLiteral => {}
            AstNodeNodeType::ObjectLiteral => {
                Self::visit_object_literal(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut ObjectLiteral,
                );
            }
            AstNodeNodeType::ArrayLiteral => {
                Self::visit_array_literal(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut ArrayLiteral,
                );
            }
            AstNodeNodeType::Assignment => {
                Self::visit_assignment(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut Assignment,
                );
            }
            AstNodeNodeType::Await => {
                Self::visit_await(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut Await,
                );
            }
            AstNodeNodeType::BinaryOperation => {
                Self::visit_binary_operation(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut BinaryOperation,
                );
            }
            AstNodeNodeType::NaryOperation => {
                Self::visit_nary_operation(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut NaryOperation,
                );
            }
            AstNodeNodeType::Call => {
                AstFunctionLiteralIdReindexer::visit_call(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ),
                    node as *mut Call,
                );
            }
            AstNodeNodeType::SuperCallForwardArgs => {
                Self::visit_super_call_forward_args(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut SuperCallForwardArgs,
                );
            }
            AstNodeNodeType::CallNew => {
                Self::visit_call_new(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut CallNew,
                );
            }
            AstNodeNodeType::CallRuntime => {
                Self::visit_call_runtime(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut CallRuntime,
                );
            }
            AstNodeNodeType::ClassLiteral => {
                AstFunctionLiteralIdReindexer::visit_class_literal(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ),
                    node as *mut ClassLiteral,
                );
            }
            AstNodeNodeType::CompareOperation => {
                Self::visit_compare_operation(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut CompareOperation,
                );
            }
            AstNodeNodeType::CompoundAssignment => {
                Self::visit_compound_assignment(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut CompoundAssignment,
                );
            }
            AstNodeNodeType::ConditionalChain => {
                Self::visit_conditional_chain(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut ConditionalChain,
                );
            }
            AstNodeNodeType::Conditional => {
                Self::visit_conditional(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut Conditional,
                );
            }
            AstNodeNodeType::CountOperation => {
                Self::visit_count_operation(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut CountOperation,
                );
            }
            AstNodeNodeType::EmptyParentheses => {}
            AstNodeNodeType::FunctionLiteral => {
                AstFunctionLiteralIdReindexer::visit_function_literal(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ),
                    node as *mut FunctionLiteral,
                );
            }
            AstNodeNodeType::GetTemplateObject => {}
            AstNodeNodeType::ImportCallExpression => {
                Self::visit_import_call_expression(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut ImportCallExpression,
                );
            }
            AstNodeNodeType::Literal => {}
            AstNodeNodeType::NativeFunctionLiteral => {}
            AstNodeNodeType::OptionalChain => {
                Self::visit_optional_chain(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut OptionalChain,
                );
            }
            AstNodeNodeType::Property => {
                Self::visit_property(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut Property,
                );
            }
            AstNodeNodeType::Spread => {
                Self::visit_spread(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut Spread,
                );
            }
            AstNodeNodeType::SuperCallReference => {
                Self::visit_super_call_reference(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut SuperCallReference,
                );
            }
            AstNodeNodeType::SuperPropertyReference => {}
            AstNodeNodeType::TemplateLiteral => {
                Self::visit_template_literal(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut TemplateLiteral,
                );
            }
            AstNodeNodeType::ThisExpression => {}
            AstNodeNodeType::Throw => {
                Self::visit_throw(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut Throw,
                );
            }
            AstNodeNodeType::UnaryOperation => {
                Self::visit_unary_operation(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut UnaryOperation,
                );
            }
            AstNodeNodeType::VariableProxy => {}
            AstNodeNodeType::Yield => {
                Self::visit_yield(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut Yield,
                );
            }
            AstNodeNodeType::YieldStar => {
                Self::visit_yield_star(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut YieldStar,
                );
            }
            AstNodeNodeType::FailureExpression => {
                rt::fatal!(v8_fatal, c"unreachable code");
            }
        }
    }

    pub unsafe fn visit_function_declaration(this: *mut Self, decl: *mut FunctionDeclaration) {
        process_node_2!(this, &raw mut (*decl).base.base);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            FunctionDeclaration::fun(decl) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_block(this: *mut Self, stmt: *mut Block) {
        process_node_2!(this, &raw mut (*stmt).base.base.base);
        if !Block::scope(stmt).is_null() {
            (*this).depth = (*this).depth.wrapping_add(1);
            Self::visit_declarations(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                Scope::declarations(Block::scope(stmt)),
            );
            (*this).depth = (*this).depth.wrapping_sub(1);
            if Self::has_stack_overflow(this) {
                return;
            }
        }
        Self::visit_statements(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            Block::statements(stmt),
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_expression_statement(this: *mut Self, stmt: *mut ExpressionStatement) {
        process_node_2!(this, &raw mut (*stmt).base.base);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*stmt).expression() as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_sloppy_block_function_statement(this: *mut Self, stmt: *mut SloppyBlockFunctionStatement) {
        process_node_2!(this, &raw mut (*stmt).base.base);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            SloppyBlockFunctionStatement::statement(stmt) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_if_statement(this: *mut Self, stmt: *mut IfStatement) {
        process_node_2!(this, &raw mut (*stmt).base.base);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            IfStatement::condition(stmt) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            IfStatement::then_statement(stmt) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            IfStatement::else_statement(stmt) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_return_statement(this: *mut Self, stmt: *mut ReturnStatement) {
        process_node_2!(this, &raw mut (*stmt).base.base.base);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            ReturnStatement::expression(stmt) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_with_statement(this: *mut Self, stmt: *mut WithStatement) {
        process_node_2!(this, &raw mut (*stmt).base.base);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            WithStatement::expression(stmt) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            WithStatement::statement(stmt) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_switch_statement(this: *mut Self, stmt: *mut SwitchStatement) {
        process_node_2!(this, &raw mut (*stmt).base.base.base);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            SwitchStatement::tag(stmt) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        let clauses = SwitchStatement::cases(stmt);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut CaseClause>::length(clauses) {
            let clause = *ZoneList::<*mut CaseClause>::at(clauses, i);
            if !CaseClause::is_default(clause) {
                let label = CaseClause::label(clause);
                Self::visit(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    label as *mut AstNode,
                );
                if Self::has_stack_overflow(this) {
                    return;
                }
            }
            let stmts = CaseClause::statements(clause) as *const ZoneList<*mut Statement>;
            Self::visit_statements(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                stmts,
            );
            if Self::has_stack_overflow(this) {
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn visit_do_while_statement(this: *mut Self, stmt: *mut DoWhileStatement) {
        process_node_2!(this, &raw mut (*stmt).base.base.base.base);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*stmt).base.body() as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            DoWhileStatement::cond(stmt) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_while_statement(this: *mut Self, stmt: *mut WhileStatement) {
        process_node_2!(this, &raw mut (*stmt).base.base.base.base);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            WhileStatement::cond(stmt) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*stmt).base.body() as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_for_statement(this: *mut Self, stmt: *mut ForStatement) {
        process_node_2!(this, &raw mut (*stmt).base.base.base.base);
        if !ForStatement::init(stmt).is_null() {
            Self::visit(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                ForStatement::init(stmt) as *mut AstNode,
            );
            if Self::has_stack_overflow(this) {
                return;
            }
        }
        if !ForStatement::cond(stmt).is_null() {
            Self::visit(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                ForStatement::cond(stmt) as *mut AstNode,
            );
            if Self::has_stack_overflow(this) {
                return;
            }
        }
        if !ForStatement::next(stmt).is_null() {
            Self::visit(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                ForStatement::next(stmt) as *mut AstNode,
            );
            if Self::has_stack_overflow(this) {
                return;
            }
        }
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*stmt).base.body() as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_for_in_statement(this: *mut Self, stmt: *mut ForInStatement) {
        process_node_2!(this, &raw mut (*stmt).base.base.base.base.base);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            ForEachStatement::each(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            ForEachStatement::subject(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*stmt).base.base.body() as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_for_of_statement(this: *mut Self, stmt: *mut ForOfStatement) {
        process_node_2!(this, &raw mut (*stmt).base.base.base.base.base);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            ForEachStatement::each(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            ForEachStatement::subject(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*stmt).base.base.body() as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_try_catch_statement(this: *mut Self, stmt: *mut TryCatchStatement) {
        process_node_2!(this, &raw mut (*stmt).base.base.base);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*(*stmt).base.try_block()).base.base.base,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*TryCatchStatement::catch_block(stmt)).base.base.base,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_try_finally_statement(this: *mut Self, stmt: *mut TryFinallyStatement) {
        process_node_2!(this, &raw mut (*stmt).base.base.base);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*(*stmt).base.try_block()).base.base.base,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*TryFinallyStatement::finally_block(stmt)).base.base.base,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_function_literal(this: *mut Self, expr: *mut FunctionLiteral) {
        process_expression_2!(this, expr as *mut AstNode, expr as *mut Expression);
        let scope = FunctionLiteral::scope(expr);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit_declarations(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            Scope::declarations(scope as *mut Scope),
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        // A lazily parsed function literal won't have a body.
        if DeclarationScope::was_lazily_parsed(FunctionLiteral::scope(expr)) {
            return;
        }
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit_statements(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            FunctionLiteral::body(expr),
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_conditional_chain(this: *mut Self, expr: *mut ConditionalChain) {
        process_expression_2!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        let mut i: usize = 0;
        while i < ConditionalChain::conditional_chain_length(expr) {
            (*this).depth = (*this).depth.wrapping_add(1);
            Self::visit(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                ConditionalChain::condition_at(expr, i) as *mut AstNode,
            );
            (*this).depth = (*this).depth.wrapping_sub(1);
            if Self::has_stack_overflow(this) {
                return;
            }
            (*this).depth = (*this).depth.wrapping_add(1);
            Self::visit(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                ConditionalChain::then_expression_at(expr, i) as *mut AstNode,
            );
            (*this).depth = (*this).depth.wrapping_sub(1);
            if Self::has_stack_overflow(this) {
                return;
            }
            i += 1;
        }
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            ConditionalChain::else_expression(expr) as *mut AstNode,
        );
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_conditional(this: *mut Self, expr: *mut Conditional) {
        process_expression_2!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            Conditional::condition(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            Conditional::then_expression(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            Conditional::else_expression(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_object_literal(this: *mut Self, expr: *mut ObjectLiteral) {
        process_expression_2!(this, &raw mut (*expr).base.base.base.base, &raw mut (*expr).base.base.base);
        let props = ObjectLiteral::properties(expr) as *const ZoneList<*mut ObjectLiteralProperty>;
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ObjectLiteralProperty>::length(props) {
            let prop = *ZoneList::<*mut ObjectLiteralProperty>::at(props, i);
            (*this).depth = (*this).depth.wrapping_add(1);
            Self::visit(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                (*prop).base.key() as *mut AstNode,
            );
            (*this).depth = (*this).depth.wrapping_sub(1);
            if Self::has_stack_overflow(this) {
                return;
            }
            (*this).depth = (*this).depth.wrapping_add(1);
            Self::visit(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                (*prop).base.value() as *mut AstNode,
            );
            (*this).depth = (*this).depth.wrapping_sub(1);
            if Self::has_stack_overflow(this) {
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn visit_array_literal(this: *mut Self, expr: *mut ArrayLiteral) {
        process_expression_2!(this, &raw mut (*expr).base.base.base.base, &raw mut (*expr).base.base.base);
        let values = ArrayLiteral::values(expr);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Expression>::length(values) {
            let value = *ZoneList::<*mut Expression>::at(values, i);
            (*this).depth = (*this).depth.wrapping_add(1);
            Self::visit(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                value as *mut AstNode,
            );
            (*this).depth = (*this).depth.wrapping_sub(1);
            if Self::has_stack_overflow(this) {
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn visit_assignment(this: *mut Self, expr: *mut Assignment) {
        process_expression_2!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            Assignment::target(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            Assignment::value(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_yield(this: *mut Self, expr: *mut Yield) {
        process_expression_2!(this, &raw mut (*expr).base.base.base, &raw mut (*expr).base.base);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*expr).base.expression() as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_yield_star(this: *mut Self, expr: *mut YieldStar) {
        process_expression_2!(this, &raw mut (*expr).base.base.base, &raw mut (*expr).base.base);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*expr).base.expression() as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_await(this: *mut Self, expr: *mut Await) {
        process_expression_2!(this, &raw mut (*expr).base.base.base, &raw mut (*expr).base.base);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*expr).base.expression() as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_throw(this: *mut Self, expr: *mut Throw) {
        process_expression_2!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*expr).exception() as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_optional_chain(this: *mut Self, expr: *mut OptionalChain) {
        process_expression_2!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*expr).expression() as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_property(this: *mut Self, expr: *mut Property) {
        process_expression_2!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            Property::obj(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            Property::key(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_call(this: *mut Self, expr: *mut Call) {
        process_expression_2!(this, &raw mut (*expr).base.base.base, &raw mut (*expr).base.base);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            CallBase::expression(expr as *const CallBase) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        let args = CallBase::arguments(expr as *const CallBase);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Expression>::length(args) {
            let arg = *ZoneList::<*mut Expression>::at(args, i);
            recurse_expression_4!(this, arg);
            i += 1;
        }
    }

    pub unsafe fn visit_call_new(this: *mut Self, expr: *mut CallNew) {
        process_expression_2!(this, &raw mut (*expr).base.base.base, &raw mut (*expr).base.base);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            CallBase::expression(expr as *const CallBase) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        let args = CallBase::arguments(expr as *const CallBase);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Expression>::length(args) {
            let arg = *ZoneList::<*mut Expression>::at(args, i);
            recurse_expression_4!(this, arg);
            i += 1;
        }
    }

    pub unsafe fn visit_call_runtime(this: *mut Self, expr: *mut CallRuntime) {
        process_expression_2!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        let args = CallRuntime::arguments(expr);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Expression>::length(args) {
            let arg = *ZoneList::<*mut Expression>::at(args, i);
            recurse_expression_4!(this, arg);
            i += 1;
        }
    }

    pub unsafe fn visit_unary_operation(this: *mut Self, expr: *mut UnaryOperation) {
        process_expression_2!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*expr).expression() as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_count_operation(this: *mut Self, expr: *mut CountOperation) {
        process_expression_2!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*expr).expression() as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_binary_operation(this: *mut Self, expr: *mut BinaryOperation) {
        process_expression_2!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            BinaryOperation::left(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            BinaryOperation::right(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_nary_operation(this: *mut Self, expr: *mut NaryOperation) {
        process_expression_2!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            NaryOperation::first(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        let mut i: usize = 0;
        while i < NaryOperation::subsequent_length(expr) {
            (*this).depth = (*this).depth.wrapping_add(1);
            Self::visit(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                NaryOperation::subsequent(expr, i) as *mut AstNode,
            );
            (*this).depth = (*this).depth.wrapping_sub(1);
            if Self::has_stack_overflow(this) {
                return;
            }
            i += 1;
        }
    }

    pub unsafe fn visit_compare_operation(this: *mut Self, expr: *mut CompareOperation) {
        process_expression_2!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            CompareOperation::left(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            CompareOperation::right(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_initialize_class_members_statement(
        this: *mut Self,
        stmt: *mut InitializeClassMembersStatement,
    ) {
        process_node_2!(this, &raw mut (*stmt).base.base);
        let props = (*stmt).fields();
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralProperty>::length(props) {
            let prop = *ZoneList::<*mut ClassLiteralProperty>::at(props, i);
            if !(*(*prop).base.key()).base.is_literal() {
                Self::visit(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    (*prop).base.key() as *mut AstNode,
                );
                if Self::has_stack_overflow(this) {
                    return;
                }
            }
            Self::visit(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                (*prop).base.value() as *mut AstNode,
            );
            if Self::has_stack_overflow(this) {
                return;
            }
            if ClassLiteralProperty::is_auto_accessor(prop) {
                // The generated getter and setter are created after the
                // ClassLiteralProperty value is created, so we visit them in
                // the same order.
                Self::visit(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    AutoAccessorInfo::generated_getter(ClassLiteralProperty::auto_accessor_info(prop)) as *mut AstNode,
                );
                if Self::has_stack_overflow(this) {
                    return;
                }
                Self::visit(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    AutoAccessorInfo::generated_setter(ClassLiteralProperty::auto_accessor_info(prop)) as *mut AstNode,
                );
                if Self::has_stack_overflow(this) {
                    return;
                }
            }
            i += 1;
        }
    }

    pub unsafe fn visit_initialize_class_static_elements_statement(
        this: *mut Self,
        stmt: *mut InitializeClassStaticElementsStatement,
    ) {
        process_node_2!(this, &raw mut (*stmt).base.base);
        let elements = (*stmt).elements();
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralStaticElement>::length(elements) {
            let element = *ZoneList::<*mut ClassLiteralStaticElement>::at(elements, i);
            match (*element).kind() {
                ClassLiteralStaticElementKind::PROPERTY => {
                    let prop = (*element).property();
                    if !(*(*prop).base.key()).base.is_literal() {
                        Self::visit(
                            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                                this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                            ) as *mut Self,
                            (*prop).base.key() as *mut AstNode,
                        );
                        if Self::has_stack_overflow(this) {
                            return;
                        }
                    }
                    Self::visit(
                        AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                            this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                        ) as *mut Self,
                        (*prop).base.value() as *mut AstNode,
                    );
                    if Self::has_stack_overflow(this) {
                        return;
                    }
                    if ClassLiteralProperty::is_auto_accessor(prop) {
                        // The generated getter and setter are created after the
                        // ClassLiteralProperty value is created, so we visit them in
                        // the same order.
                        Self::visit(
                            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                                this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                            ) as *mut Self,
                            AutoAccessorInfo::generated_getter(ClassLiteralProperty::auto_accessor_info(prop))
                                as *mut AstNode,
                        );
                        if Self::has_stack_overflow(this) {
                            return;
                        }
                        Self::visit(
                            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                                this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                            ) as *mut Self,
                            AutoAccessorInfo::generated_setter(ClassLiteralProperty::auto_accessor_info(prop))
                                as *mut AstNode,
                        );
                        if Self::has_stack_overflow(this) {
                            return;
                        }
                    }
                }
                ClassLiteralStaticElementKind::STATIC_BLOCK => {
                    Self::visit(
                        AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                            this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                        ) as *mut Self,
                        &raw mut (*(*element).static_block()).base.base.base,
                    );
                    if Self::has_stack_overflow(this) {
                        return;
                    }
                }
            }
            i += 1;
        }
    }

    pub unsafe fn visit_spread(this: *mut Self, expr: *mut Spread) {
        process_expression_2!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            Spread::expression(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_template_literal(this: *mut Self, expr: *mut TemplateLiteral) {
        process_expression_2!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        let range = TemplateLiteral::substitutions(expr);
        for sub in
            rt::values(ZoneList::<*mut Expression>::begin_const(range), ZoneList::<*mut Expression>::end_const(range))
        {
            (*this).depth = (*this).depth.wrapping_add(1);
            Self::visit(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                sub as *mut AstNode,
            );
            (*this).depth = (*this).depth.wrapping_sub(1);
            if Self::has_stack_overflow(this) {
                return;
            }
        }
    }

    pub unsafe fn visit_import_call_expression(this: *mut Self, expr: *mut ImportCallExpression) {
        process_expression_2!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            ImportCallExpression::specifier(expr) as *mut AstNode,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        if !ImportCallExpression::import_options(expr).is_null() {
            (*this).depth = (*this).depth.wrapping_add(1);
            Self::visit(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                ImportCallExpression::import_options(expr) as *mut AstNode,
            );
            (*this).depth = (*this).depth.wrapping_sub(1);
            if Self::has_stack_overflow(this) {
                return;
            }
        }
    }

    pub unsafe fn visit_super_call_reference(this: *mut Self, expr: *mut SuperCallReference) {
        process_expression_2!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
        (*this).depth = (*this).depth.wrapping_add(1);
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }

    pub unsafe fn visit_super_call_forward_args(this: *mut Self, expr: *mut SuperCallForwardArgs) {
        process_expression_2!(this, &raw mut (*expr).base.base, expr as *mut Expression);
        (*this).depth = (*this).depth.wrapping_add(1);
        Self::visit(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*(*expr).expression()).base.base,
        );
        (*this).depth = (*this).depth.wrapping_sub(1);
        if Self::has_stack_overflow(this) {
            return;
        }
    }
}

pub trait VisitNoStackOverflowCheck: Sized {
    unsafe fn visit_no_stack_overflow_check(this: *mut Self, node: *mut AstNode);
}

impl VisitNoStackOverflowCheck for AstTraversalVisitor<AstFunctionLiteralIdReindexer> {
    #[inline(always)]
    unsafe fn visit_no_stack_overflow_check(this: *mut Self, node: *mut AstNode) {
        AstTraversalVisitor::<AstFunctionLiteralIdReindexer>::visit_no_stack_overflow_check(this, node)
    }
}

impl VisitNoStackOverflowCheck for AstTraversalVisitor<SourceRangeAstVisitor> {
    #[inline(always)]
    unsafe fn visit_no_stack_overflow_check(this: *mut Self, node: *mut AstNode) {
        AstTraversalVisitor::<SourceRangeAstVisitor>::visit_no_stack_overflow_check(this, node)
    }
}

macro_rules! process_node {
    ($this:expr, $node:expr) => {
        if !crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor::visit_node(
            crate::src::ast::ast::AstVisitor::<crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor>::impl_(
                $this
                    as *mut crate::src::ast::ast::AstVisitor<
                        crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor,
                    >,
            ),
            $node,
        ) {
            return;
        }
    };
}
pub(crate) use process_node;

macro_rules! process_node_2 {
    ($this:expr, $node:expr) => {
        if !crate::src::ast::ast_traversal_visitor::AstTraversalVisitor::<
            crate::src::ast::ast_function_literal_id_reindexer::AstFunctionLiteralIdReindexer,
        >::visit_node(
            crate::src::ast::ast::AstVisitor::<
                crate::src::ast::ast_function_literal_id_reindexer::AstFunctionLiteralIdReindexer,
            >::impl_(
                $this
                    as *mut crate::src::ast::ast::AstVisitor<
                        crate::src::ast::ast_function_literal_id_reindexer::AstFunctionLiteralIdReindexer,
                    >,
            ) as *mut Self,
            $node,
        ) {
            return;
        }
    };
}
pub(crate) use process_node_2;

macro_rules! process_expression {
    ($this:expr, $node:expr, $node_2:expr) => {
        if !crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor::visit_node(
            crate::src::ast::ast::AstVisitor::<crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor>::impl_(
                $this
                    as *mut crate::src::ast::ast::AstVisitor<
                        crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor,
                    >,
            ),
            $node,
        ) {
            return;
        }
        if !Self::visit_expression(
            crate::src::ast::ast::AstVisitor::<crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor>::impl_(
                $this
                    as *mut crate::src::ast::ast::AstVisitor<
                        crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor,
                    >,
            ) as *mut Self,
            $node_2,
        ) {
            return;
        }
    };
}
pub(crate) use process_expression;

macro_rules! process_expression_2 {
    ($this:expr, $node:expr, $node_2:expr) => {
        if !crate::src::ast::ast_traversal_visitor::AstTraversalVisitor::<
            crate::src::ast::ast_function_literal_id_reindexer::AstFunctionLiteralIdReindexer,
        >::visit_node(
            crate::src::ast::ast::AstVisitor::<
                crate::src::ast::ast_function_literal_id_reindexer::AstFunctionLiteralIdReindexer,
            >::impl_(
                $this
                    as *mut crate::src::ast::ast::AstVisitor<
                        crate::src::ast::ast_function_literal_id_reindexer::AstFunctionLiteralIdReindexer,
                    >,
            ) as *mut Self,
            $node,
        ) {
            return;
        }
        if !Self::visit_expression(
            crate::src::ast::ast::AstVisitor::<
                crate::src::ast::ast_function_literal_id_reindexer::AstFunctionLiteralIdReindexer,
            >::impl_(
                $this
                    as *mut crate::src::ast::ast::AstVisitor<
                        crate::src::ast::ast_function_literal_id_reindexer::AstFunctionLiteralIdReindexer,
                    >,
            ) as *mut Self,
            $node_2,
        ) {
            return;
        }
    };
}
pub(crate) use process_expression_2;

macro_rules! recurse {
    ($this:expr, $stmt:expr) => {
        Self::visit(
            crate::src::ast::ast::AstVisitor::<crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor>::impl_(
                $this
                    as *mut crate::src::ast::ast::AstVisitor<
                        crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor,
                    >,
            ) as *mut Self,
            (*$stmt).base.body() as *mut crate::src::ast::ast::AstNode,
        );
        if Self::has_stack_overflow($this) {
            return;
        }
    };
}
pub(crate) use recurse;

macro_rules! recurse_expression {
    ($this:expr, $arg:expr) => {
        (*$this).depth = (*$this).depth.wrapping_add(1);
        Self::visit(
            crate::src::ast::ast::AstVisitor::<crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor>::impl_(
                $this
                    as *mut crate::src::ast::ast::AstVisitor<
                        crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor,
                    >,
            ) as *mut Self,
            $arg as *mut crate::src::ast::ast::AstNode,
        );
        (*$this).depth = (*$this).depth.wrapping_sub(1);
        if Self::has_stack_overflow($this) {
            return;
        }
    };
}
pub(crate) use recurse_expression;

macro_rules! recurse_expression_2 {
    ($this:expr, $expr:expr) => {
        (*$this).depth = (*$this).depth.wrapping_add(1);
        Self::visit(
            crate::src::ast::ast::AstVisitor::<crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor>::impl_(
                $this
                    as *mut crate::src::ast::ast::AstVisitor<
                        crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor,
                    >,
            ) as *mut Self,
            (*$expr).base.expression() as *mut crate::src::ast::ast::AstNode,
        );
        (*$this).depth = (*$this).depth.wrapping_sub(1);
        if Self::has_stack_overflow($this) {
            return;
        }
    };
}
pub(crate) use recurse_expression_2;

macro_rules! recurse_expression_3 {
    ($this:expr, $prop:expr) => {
        (*$this).depth = (*$this).depth.wrapping_add(1);
        Self::visit(
            crate::src::ast::ast::AstVisitor::<crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor>::impl_(
                $this
                    as *mut crate::src::ast::ast::AstVisitor<
                        crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor,
                    >,
            ) as *mut Self,
            (*$prop).base.value() as *mut crate::src::ast::ast::AstNode,
        );
        (*$this).depth = (*$this).depth.wrapping_sub(1);
        if Self::has_stack_overflow($this) {
            return;
        }
    };
}
pub(crate) use recurse_expression_3;

macro_rules! recurse_expression_4 {
    ($this:expr, $arg:expr) => {
        (*$this).depth = (*$this).depth.wrapping_add(1);
        Self::visit(
            crate::src::ast::ast::AstVisitor::<
                crate::src::ast::ast_function_literal_id_reindexer::AstFunctionLiteralIdReindexer,
            >::impl_(
                $this
                    as *mut crate::src::ast::ast::AstVisitor<
                        crate::src::ast::ast_function_literal_id_reindexer::AstFunctionLiteralIdReindexer,
                    >,
            ) as *mut Self,
            $arg as *mut crate::src::ast::ast::AstNode,
        );
        (*$this).depth = (*$this).depth.wrapping_sub(1);
        if Self::has_stack_overflow($this) {
            return;
        }
    };
}
pub(crate) use recurse_expression_4;

pub trait VisitAssignment: Sized {
    unsafe fn visit_assignment(this: *mut Self, expr: *mut Assignment);
}

impl VisitAssignment for AstTraversalVisitor<AstFunctionLiteralIdReindexer> {
    #[inline(always)]
    unsafe fn visit_assignment(this: *mut Self, expr: *mut Assignment) {
        AstTraversalVisitor::<AstFunctionLiteralIdReindexer>::visit_assignment(this, expr)
    }
}

impl VisitAssignment for AstTraversalVisitor<SourceRangeAstVisitor> {
    #[inline(always)]
    unsafe fn visit_assignment(this: *mut Self, expr: *mut Assignment) {
        AstTraversalVisitor::<SourceRangeAstVisitor>::visit_assignment(this, expr)
    }
}

// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/rewriter.cc, src/parsing/rewriter.h

use crate::lib::optional::{NULLOPT, optional};
use crate::src::ast::ast::{
    ArrayLiteral, Assignment, AstNode, AstNodeFactory, AstNodeNodeType, AstVisitor, AutoAccessorGetterBody,
    AutoAccessorSetterBody, Await, BinaryOperation, Block, BreakStatement, Call, CallNew, CallRuntime, CaseClause,
    ClassLiteral, CompareOperation, CompoundAssignment, Conditional, ConditionalChain, ContinueStatement,
    CountOperation, DebuggerStatement, DoWhileStatement, EmptyParentheses, EmptyStatement, Expression,
    ExpressionStatement, ForInStatement, ForOfStatement, ForStatement, FunctionDeclaration, FunctionLiteral,
    GetTemplateObject, IfStatement, ImportCallExpression, InitializeClassMembersStatement,
    InitializeClassStaticElementsStatement, IterationStatement, Literal, NaryOperation, NativeFunctionLiteral,
    ObjectLiteral, OptionalChain, Property, RegExpLiteral, ReturnStatement, SloppyBlockFunctionStatement, Spread,
    Statement, SuperCallForwardArgs, SuperCallReference, SuperPropertyReference, SwitchStatement, TemplateLiteral,
    ThisExpression, Throw, TryCatchStatement, TryFinallyStatement, TryStatement, UnaryOperation, VariableDeclaration,
    VariableProxy, WhileStatement, WithStatement, Yield, YieldStar,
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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rewriter {
    pub _empty: u8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Processor {
    pub result: *mut Variable,
    /// When visiting a node, we "return" a replacement for that node in
    /// [replacement].  In many cases this will just be the original node.
    pub replacement: *mut Statement,
    pub zone: *mut Zone,
    pub closure_scope: *mut DeclarationScope,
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
    pub processor: *mut Processor,
    pub previous: bool,
}

impl BreakableScope {
    #[inline]
    pub unsafe fn new(processor: *mut Processor, breakable: bool) -> Self {
        let this = Self { processor, previous: (*processor).breakable };
        (*processor).breakable = (*processor).breakable || breakable;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).processor).breakable = (*this).previous; }
}

impl rt::Destroy for BreakableScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut BreakableScope) { BreakableScope::destroy(this) }
}

impl Processor {
    #[inline]
    pub unsafe fn construct(
        this: *mut Self,
        stack_limit: usize,
        closure_scope: *mut DeclarationScope,
        result: *mut Variable,
        ast_value_factory: *mut AstValueFactory,
        zone: *mut Zone,
    ) {
        (*this).result = result;
        (*this).replacement = std::ptr::null_mut::<Statement>();
        (*this).zone = zone;
        (*this).closure_scope = closure_scope;
        (*this).factory = AstNodeFactory::new(ast_value_factory, zone);
        (*this).result_assigned = false;
        (*this).is_set = false;
        (*this).breakable = false;
        Self::initialize_ast_visitor(this, stack_limit);
    }

    #[inline]
    pub unsafe fn result_assigned(this: *const Self) -> bool { (*this).result_assigned }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone }

    #[inline]
    pub unsafe fn closure_scope(this: *mut Self) -> *mut DeclarationScope { (*this).closure_scope }

    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut AstNodeFactory { &raw mut (*this).factory }

    /// Returns ".result = value"
    #[inline]
    pub unsafe fn set_result(this: *mut Self, value: *mut Expression) -> *mut Expression {
        (*this).result_assigned = true;
        let result_proxy = AstNodeFactory::new_variable_proxy(Self::factory(this), (*this).result, NO_SOURCE_POSITION);
        AstNodeFactory::new_assignment(
            Self::factory(this),
            TokenValue::Assign,
            result_proxy as *mut Expression,
            value,
            NO_SOURCE_POSITION,
        ) as *mut Expression
    }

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

    /// Inserts '.result = undefined' in front of the given statement.
    pub unsafe fn assign_undefined_before(this: *mut Self, s: *mut Statement) -> *mut Statement {
        let undef = AstNodeFactory::new_undefined_literal(Self::factory(this), NO_SOURCE_POSITION) as *mut Expression;
        let assignment = Self::set_result(this, undef);
        let b = AstNodeFactory::new_block(Self::factory(this), 2, false);
        ZoneList::<*mut Statement>::add_2(
            Block::statements(b),
            AstNodeFactory::new_expression_statement(Self::factory(this), assignment, NO_SOURCE_POSITION)
                as *mut Statement,
            Self::zone(this),
        );
        ZoneList::<*mut Statement>::add_2(Block::statements(b), s, Self::zone(this));
        &raw mut (*b).base.base
    }

    pub unsafe fn process(this: *mut Self, statements: *mut ZoneList<*mut Statement>) {
        // If we're in a breakable scope (named block, iteration, or switch), we walk
        // all statements. The last value producing statement before the break needs
        // to assign to .result. If we're not in a breakable scope, only the last
        // value producing statement in the block assigns to .result, so we can stop
        // early.
        let mut i = ZoneList::<*mut Statement>::length(statements).wrapping_sub(1);
        while i >= 0 && ((*this).breakable || !(*this).is_set) {
            Self::visit(this, *ZoneList::<*mut Statement>::at(statements, i) as *mut AstNode);
            if Self::check_stack_overflow(this) {
                return;
            }
            ZoneList::<*mut Statement>::set(statements, i, (*this).replacement);
            i -= 1;
        }
    }

    pub unsafe fn visit_block(this: *mut Self, node: *mut Block) {
        // An initializer block is the rewritten form of a variable declaration
        // with initialization expressions. The initializer block contains the
        // list of assignments corresponding to the initialization expressions.
        // While unclear from the spec (ECMA-262, 3rd., 12.2), the value of
        // a variable declaration with initialization expression is 'undefined'
        // with some JS VMs: For instance, using smjs, print(eval('var x = 7'))
        // returns 'undefined'. To obtain the same behavior with v8, we need
        // to prevent rewriting in that case.
        if !Block::ignore_completion_value(node) {
            let _scope = rt::scoped(BreakableScope::new(this, Block::is_breakable(node)));
            Self::process(this, Block::statements(node));
            if Self::check_stack_overflow(this) {
                return;
            }
        }
        (*this).replacement = &raw mut (*node).base.base;
    }

    pub unsafe fn visit_expression_statement(this: *mut Self, node: *mut ExpressionStatement) {
        // Rewrite : <x>; -> .result = <x>;
        if !(*this).is_set {
            ExpressionStatement::set_expression(node, Self::set_result(this, (*node).expression()));
            (*this).is_set = true;
        }
        (*this).replacement = node as *mut Statement;
    }

    pub unsafe fn visit_if_statement(this: *mut Self, node: *mut IfStatement) {
        // Rewrite both branches.
        let set_after = (*this).is_set;
        Self::visit(this, IfStatement::then_statement(node) as *mut AstNode);
        if Self::check_stack_overflow(this) {
            return;
        }
        IfStatement::set_then_statement(node, (*this).replacement);
        let set_in_then = (*this).is_set;
        (*this).is_set = set_after;
        Self::visit(this, IfStatement::else_statement(node) as *mut AstNode);
        if Self::check_stack_overflow(this) {
            return;
        }
        IfStatement::set_else_statement(node, (*this).replacement);
        (*this).replacement = if set_in_then && (*this).is_set {
            node as *mut Statement
        } else {
            Self::assign_undefined_before(this, node as *mut Statement)
        };
        (*this).is_set = true;
    }

    pub unsafe fn visit_iteration_statement(this: *mut Self, node: *mut IterationStatement) {
        // The statement may have to produce a value, so always assign undefined
        // before.
        // TODO(verwaest): Omit it if we know that there's no break/continue leaving
        // it early.
        let _scope = rt::scoped(BreakableScope::new(this, true));
        Self::visit(this, (*node).body() as *mut AstNode);
        if Self::check_stack_overflow(this) {
            return;
        }
        IterationStatement::set_body(node, (*this).replacement);
        (*this).replacement = Self::assign_undefined_before(this, &raw mut (*node).base.base);
        (*this).is_set = true;
    }

    pub unsafe fn visit_do_while_statement(this: *mut Self, node: *mut DoWhileStatement) {
        Self::visit_iteration_statement(this, node as *mut IterationStatement);
    }

    pub unsafe fn visit_while_statement(this: *mut Self, node: *mut WhileStatement) {
        Self::visit_iteration_statement(this, node as *mut IterationStatement);
    }

    pub unsafe fn visit_for_statement(this: *mut Self, node: *mut ForStatement) {
        Self::visit_iteration_statement(this, node as *mut IterationStatement);
    }

    pub unsafe fn visit_for_in_statement(this: *mut Self, node: *mut ForInStatement) {
        Self::visit_iteration_statement(this, &raw mut (*node).base.base);
    }

    pub unsafe fn visit_for_of_statement(this: *mut Self, node: *mut ForOfStatement) {
        Self::visit_iteration_statement(this, &raw mut (*node).base.base);
    }

    pub unsafe fn visit_try_catch_statement(this: *mut Self, node: *mut TryCatchStatement) {
        // Rewrite both try and catch block.
        let set_after = (*this).is_set;
        Self::visit(this, &raw mut (*(*node).base.try_block()).base.base.base);
        if Self::check_stack_overflow(this) {
            return;
        }
        TryStatement::set_try_block(node as *mut TryStatement, (*this).replacement as *mut Block);
        let set_in_try = (*this).is_set;
        (*this).is_set = set_after;
        Self::visit(this, &raw mut (*TryCatchStatement::catch_block(node)).base.base.base);
        if Self::check_stack_overflow(this) {
            return;
        }
        TryCatchStatement::set_catch_block(node, (*this).replacement as *mut Block);
        if !(*this).is_set {
            let undef =
                AstNodeFactory::new_undefined_literal(Self::factory(this), NO_SOURCE_POSITION) as *mut Expression;
            let assignment = Self::set_result(this, undef);
            ZoneList::<*mut Statement>::insert_at(
                Block::statements(TryCatchStatement::catch_block(node)),
                0,
                &(AstNodeFactory::new_expression_statement(Self::factory(this), assignment, NO_SOURCE_POSITION)
                    as *mut Statement),
                Self::zone(this),
            );
        }
        (*this).replacement = if set_in_try {
            &raw mut (*node).base.base
        } else {
            Self::assign_undefined_before(this, &raw mut (*node).base.base)
        };
        (*this).is_set = true;
    }

    pub unsafe fn visit_try_finally_statement(this: *mut Self, node: *mut TryFinallyStatement) {
        // Only rewrite finally if it could contain 'break' or 'continue'. Always
        // rewrite try.
        if (*this).breakable {
            // Only set result before a 'break' or 'continue'.
            (*this).is_set = true;
            Self::visit(this, &raw mut (*TryFinallyStatement::finally_block(node)).base.base.base);
            if Self::check_stack_overflow(this) {
                return;
            }
            TryFinallyStatement::set_finally_block(node, AstNode::as_block((*this).replacement as *mut AstNode));
            check_not_null!(Self::closure_scope(this), c"(closure_scope()) != nullptr");
            if !(*this).is_set {
                // If is_set is false, it means the finally block has a 'break' or a
                // 'continue' and was not preceded by a statement that assigned to
                // .result. Try-finally statements return the abrupt completions from the
                // finally block, meaning this case should get an undefined.
                let undef =
                    AstNodeFactory::new_undefined_literal(Self::factory(this), NO_SOURCE_POSITION) as *mut Expression;
                let assignment = Self::set_result(this, undef);
                ZoneList::<*mut Statement>::insert_at(
                    Block::statements(TryFinallyStatement::finally_block(node)),
                    0,
                    &(AstNodeFactory::new_expression_statement(Self::factory(this), assignment, NO_SOURCE_POSITION)
                        as *mut Statement),
                    Self::zone(this),
                );
            }
            // Save .result value at the beginning of the finally block and restore it
            // at the end again: ".backup = .result; ...; .result = .backup". This is
            // necessary because the finally block does not contribute to the completion
            // value on normal completion (even if it contained a labeled break whose
            // target is inside the finally block).
            let backup = Scope::new_temporary(
                Self::closure_scope(this) as *mut Scope,
                AstValueFactory::dot_result_string(AstNodeFactory::ast_value_factory(Self::factory(this))),
            );
            let backup_proxy =
                AstNodeFactory::new_variable_proxy(Self::factory(this), backup, NO_SOURCE_POSITION) as *mut Expression;
            let result_proxy =
                AstNodeFactory::new_variable_proxy(Self::factory(this), (*this).result, NO_SOURCE_POSITION)
                    as *mut Expression;
            let save = AstNodeFactory::new_assignment(
                Self::factory(this),
                TokenValue::Assign,
                backup_proxy,
                result_proxy,
                NO_SOURCE_POSITION,
            ) as *mut Expression;
            let restore = AstNodeFactory::new_assignment(
                Self::factory(this),
                TokenValue::Assign,
                result_proxy,
                backup_proxy,
                NO_SOURCE_POSITION,
            ) as *mut Expression;
            ZoneList::<*mut Statement>::insert_at(
                Block::statements(TryFinallyStatement::finally_block(node)),
                0,
                &(AstNodeFactory::new_expression_statement(Self::factory(this), save, NO_SOURCE_POSITION)
                    as *mut Statement),
                Self::zone(this),
            );
            ZoneList::<*mut Statement>::add_2(
                Block::statements(TryFinallyStatement::finally_block(node)),
                AstNodeFactory::new_expression_statement(Self::factory(this), restore, NO_SOURCE_POSITION)
                    as *mut Statement,
                Self::zone(this),
            );
            // We can't tell whether the finally-block is guaranteed to set .result, so
            // reset is_set before visiting the try-block.
            (*this).is_set = false;
        }
        Self::visit(this, &raw mut (*(*node).base.try_block()).base.base.base);
        if Self::check_stack_overflow(this) {
            return;
        }
        TryStatement::set_try_block(node as *mut TryStatement, AstNode::as_block((*this).replacement as *mut AstNode));
        (*this).replacement = if (*this).is_set {
            &raw mut (*node).base.base
        } else {
            Self::assign_undefined_before(this, &raw mut (*node).base.base)
        };
        (*this).is_set = true;
    }

    pub unsafe fn visit_switch_statement(this: *mut Self, node: *mut SwitchStatement) {
        // The statement may have to produce a value, so always assign undefined
        // before.
        // TODO(verwaest): Omit it if we know that there's no break/continue leaving
        // it early.
        let _scope = rt::scoped(BreakableScope::new(this, true));
        // Rewrite statements in all case clauses.
        let clauses = SwitchStatement::cases(node);
        let mut i = ZoneList::<*mut CaseClause>::length(clauses).wrapping_sub(1);
        while i >= 0 {
            let clause = *ZoneList::<*mut CaseClause>::at(clauses, i);
            Self::process(this, CaseClause::statements(clause));
            if Self::check_stack_overflow(this) {
                return;
            }
            i -= 1;
        }
        (*this).replacement = Self::assign_undefined_before(this, &raw mut (*node).base.base);
        (*this).is_set = true;
    }

    pub unsafe fn visit_continue_statement(this: *mut Self, node: *mut ContinueStatement) {
        (*this).is_set = false;
        (*this).replacement = &raw mut (*node).base.base;
    }

    pub unsafe fn visit_break_statement(this: *mut Self, node: *mut BreakStatement) {
        (*this).is_set = false;
        (*this).replacement = &raw mut (*node).base.base;
    }

    pub unsafe fn visit_with_statement(this: *mut Self, node: *mut WithStatement) {
        Self::visit(this, WithStatement::statement(node) as *mut AstNode);
        if Self::check_stack_overflow(this) {
            return;
        }
        WithStatement::set_statement(node, (*this).replacement);
        (*this).replacement = if (*this).is_set {
            node as *mut Statement
        } else {
            Self::assign_undefined_before(this, node as *mut Statement)
        };
        (*this).is_set = true;
    }

    pub unsafe fn visit_sloppy_block_function_statement(this: *mut Self, node: *mut SloppyBlockFunctionStatement) {
        (*this).replacement = node as *mut Statement;
    }

    pub unsafe fn visit_empty_statement(this: *mut Self, node: *mut EmptyStatement) {
        (*this).replacement = node as *mut Statement;
    }

    pub unsafe fn visit_return_statement(this: *mut Self, node: *mut ReturnStatement) {
        (*this).is_set = true;
        (*this).replacement = &raw mut (*node).base.base;
    }

    pub unsafe fn visit_debugger_statement(this: *mut Self, node: *mut DebuggerStatement) {
        (*this).replacement = node as *mut Statement;
    }

    pub unsafe fn visit_initialize_class_members_statement(
        this: *mut Self,
        node: *mut InitializeClassMembersStatement,
    ) {
        (*this).replacement = node as *mut Statement;
    }

    pub unsafe fn visit_initialize_class_static_elements_statement(
        this: *mut Self,
        node: *mut InitializeClassStaticElementsStatement,
    ) {
        (*this).replacement = node as *mut Statement;
    }

    pub unsafe fn visit_auto_accessor_getter_body(this: *mut Self, node: *mut AutoAccessorGetterBody) {
        (*this).replacement = node as *mut Statement;
    }

    pub unsafe fn visit_auto_accessor_setter_body(this: *mut Self, node: *mut AutoAccessorSetterBody) {
        (*this).replacement = node as *mut Statement;
    }

    pub unsafe fn visit_array_literal(this: *mut Self, expr: *mut ArrayLiteral) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_assignment(this: *mut Self, expr: *mut Assignment) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_await(this: *mut Self, expr: *mut Await) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_binary_operation(this: *mut Self, expr: *mut BinaryOperation) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_call(this: *mut Self, expr: *mut Call) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_call_new(this: *mut Self, expr: *mut CallNew) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_call_runtime(this: *mut Self, expr: *mut CallRuntime) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_class_literal(this: *mut Self, expr: *mut ClassLiteral) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_compare_operation(this: *mut Self, expr: *mut CompareOperation) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_compound_assignment(this: *mut Self, expr: *mut CompoundAssignment) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_conditional(this: *mut Self, expr: *mut Conditional) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_conditional_chain(this: *mut Self, expr: *mut ConditionalChain) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_count_operation(this: *mut Self, expr: *mut CountOperation) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_empty_parentheses(this: *mut Self, expr: *mut EmptyParentheses) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_function_literal(this: *mut Self, expr: *mut FunctionLiteral) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_get_template_object(this: *mut Self, expr: *mut GetTemplateObject) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_import_call_expression(this: *mut Self, expr: *mut ImportCallExpression) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_literal(this: *mut Self, expr: *mut Literal) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_nary_operation(this: *mut Self, expr: *mut NaryOperation) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_native_function_literal(this: *mut Self, expr: *mut NativeFunctionLiteral) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_object_literal(this: *mut Self, expr: *mut ObjectLiteral) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_optional_chain(this: *mut Self, expr: *mut OptionalChain) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_property(this: *mut Self, expr: *mut Property) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_regexp_literal(this: *mut Self, expr: *mut RegExpLiteral) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_spread(this: *mut Self, expr: *mut Spread) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_super_call_forward_args(this: *mut Self, expr: *mut SuperCallForwardArgs) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_super_call_reference(this: *mut Self, expr: *mut SuperCallReference) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_super_property_reference(this: *mut Self, expr: *mut SuperPropertyReference) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_template_literal(this: *mut Self, expr: *mut TemplateLiteral) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_this_expression(this: *mut Self, expr: *mut ThisExpression) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_throw(this: *mut Self, expr: *mut Throw) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_unary_operation(this: *mut Self, expr: *mut UnaryOperation) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_variable_proxy(this: *mut Self, expr: *mut VariableProxy) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_yield(this: *mut Self, expr: *mut Yield) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_yield_star(this: *mut Self, expr: *mut YieldStar) { rt::fatal!(v8_fatal, c"unreachable code") }

    pub unsafe fn visit_function_declaration(this: *mut Self, expr: *mut FunctionDeclaration) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }

    pub unsafe fn visit_variable_declaration(this: *mut Self, expr: *mut VariableDeclaration) {
        rt::fatal!(v8_fatal, c"unreachable code")
    }
}

impl Rewriter {
    /// Assumes code has been parsed.  Mutates the AST, so the AST should not
    /// continue to be used in the case of failure.
    pub unsafe fn rewrite(info: *mut ParseInfo, out_has_stack_overflow: *mut bool) -> bool {
        let function = ParseInfo::literal(info);
        let scope = FunctionLiteral::scope(function) as *mut Scope;
        if Scope::is_repl_mode_scope(scope) || !(Scope::is_script_scope(scope) || Scope::is_eval_scope(scope)) {
            return true;
        }
        let body = FunctionLiteral::body(function);
        Self::rewrite_body(info, scope, body, out_has_stack_overflow).base.base.base.base.base.has_value()
    }

    /// Helper that does the actual re-writing. Extracted so REPL scripts can
    /// rewrite the body but then use the ".result" VariableProxy to resolve
    /// the async promise that is the result of running a REPL script.
    /// Returns std::nullopt in case something went wrong.
    pub unsafe fn rewrite_body(
        info: *mut ParseInfo,
        scope: *mut Scope,
        body: *mut ZoneList<*mut Statement>,
        out_has_stack_overflow: *mut bool,
    ) -> optional<*mut VariableProxy> {
        if !ZoneList::<*mut Statement>::is_empty(body) {
            let result = Scope::new_temporary(
                Scope::as_declaration_scope_mut(scope) as *mut Scope,
                AstValueFactory::dot_result_string(ParseInfo::ast_value_factory(info)),
            );
            rt::local!(
                processor = Processor::construct(
                    ParseInfo::stack_limit(info),
                    Scope::as_declaration_scope_mut(scope),
                    result,
                    ParseInfo::ast_value_factory(info),
                    ParseInfo::zone(info)
                )
            );
            Processor::process(processor, body);
            if Processor::has_stack_overflow(processor) {
                *out_has_stack_overflow = true;
                return optional::<*mut VariableProxy>::from_nullopt_t_nullopt_t(NULLOPT);
            }
            if Processor::result_assigned(processor) {
                let pos = NO_SOURCE_POSITION;
                let result_value = AstNodeFactory::new_variable_proxy(Processor::factory(processor), result, pos);
                if !(*ParseInfo::flags(info)).is_repl_mode() {
                    let result_statement = &raw mut (*AstNodeFactory::new_return_statement(
                        Processor::factory(processor),
                        result_value as *mut Expression,
                        pos,
                        ReturnStatement::FUNCTION_LITERAL_RETURN_POSITION,
                    ))
                    .base
                    .base;
                    ZoneList::<*mut Statement>::add_2(body, result_statement, ParseInfo::zone(info));
                }
                return optional::from_v(result_value);
            }
        }
        optional::<*mut VariableProxy>::from_v_mutrtcvoid(&mut std::ptr::null_mut::<rt::c_void>())
    }
}

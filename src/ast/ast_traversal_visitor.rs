// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/ast-traversal-visitor.h

use crate::src::ast::ast::{
    ArrayLiteral, Assignment, AstNode, AstVisitor, AutoAccessorGetterBody, AutoAccessorInfo, AutoAccessorSetterBody,
    Await, BinaryOperation, Block, BreakStatement, Call, CallBase, CallNew, CallRuntime, CaseClause, ClassLiteral,
    ClassLiteralProperty, ClassLiteralStaticElement, CompareOperation, CompoundAssignment, Conditional,
    ConditionalChain, ContinueStatement, CountOperation, DebuggerStatement, DoWhileStatement, EmptyParentheses,
    Expression, ExpressionStatement, ForEachStatement, ForInStatement, ForOfStatement, ForStatement,
    FunctionDeclaration, FunctionLiteral, GetTemplateObject, IfStatement, ImportCallExpression,
    InitializeClassMembersStatement, InitializeClassStaticElementsStatement, Literal, NaryOperation,
    NativeFunctionLiteral, ObjectLiteral, ObjectLiteralProperty, OptionalChain, Property, RegExpLiteral,
    ReturnStatement, SloppyBlockFunctionStatement, Spread, Statement, SuperCallForwardArgs, SuperCallReference,
    SuperPropertyReference, SwitchStatement, TemplateLiteral, ThisExpression, Throw, TryCatchStatement,
    TryFinallyStatement, UnaryOperation, VariableDeclaration, VariableProxy, WhileStatement, WithStatement, Yield,
    YieldStar,
};
use crate::src::ast::ast_function_literal_id_reindexer::AstFunctionLiteralIdReindexer;
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::threaded_list::{
    ThreadedListBase_Declaration_EmptyBase, ThreadedListBase_Declaration_EmptyBase_Iterator_,
};
use crate::src::utils::utils::GetCurrentStackPosition;
use crate::src::zone::zone_list::ZoneList;

// ----------------------------------------------------------------------------
// Traversal visitor
// - fully traverses the entire AST.
//
// Sub-class should parametrize AstTraversalVisitor with itself, e.g.:
//   class SpecificVisitor : public AstTraversalVisitor<SpecificVisitor> { ... }
//
// It invokes VisitNode on each AST node, before proceeding with its subtrees.
// It invokes VisitExpression (after VisitNode) on each AST node that is an
// expression, before proceeding with its subtrees.
// It proceeds with the subtrees only if these two methods return true.
// Sub-classes may override VisitNode and VisitExpressions, whose implementation
// is dummy here.  Or they may override the specific Visit* methods.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstTraversalVisitor<Subclass> {
    pub stack_limit_: usize,
    pub stack_overflow_: bool,
    pub root_: *mut AstNode,
    pub depth_: i32,
    pub _of: std::marker::PhantomData<Subclass>,
}

impl<Subclass: Copy> AstTraversalVisitor<Subclass> {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        // This is a guard against forgotten handling of stack overflows,
        // the visitor must call ClearStackOverflow() if it was handled.
        rt::check!(!Self::HasStackOverflow(this), V8_Fatal, c"Unhandled stack overflow");
    }

    #[inline]
    pub unsafe fn VisitExpression(this: *mut Self, node: *mut Expression) -> bool { true }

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
    pub unsafe fn HasStackOverflow(this: *const Self) -> bool { (*this).stack_overflow_ }

    #[inline]
    pub unsafe fn InitializeAstVisitor(this: *mut Self, stack_limit: usize) {
        (*this).stack_limit_ = stack_limit;
        (*this).stack_overflow_ = false;
    }

    pub unsafe fn new(stack_limit: usize, root: *mut AstNode) -> Self {
        let mut this =
            Self { stack_limit_: 0, stack_overflow_: false, root_: root, depth_: 0, _of: std::marker::PhantomData };
        Self::InitializeAstVisitor(&raw mut this, stack_limit);
        this
    }
}

impl AstTraversalVisitor<SourceRangeAstVisitor> {
    #[inline]
    pub unsafe fn Run(this: *mut Self) { Self::internal_Visit_AstNode_ptr_18ed1(this, (*this).root_); }

    #[inline]
    pub unsafe fn internal_Visit_AstNode_ptr_18ed1(this: *mut Self, node: *mut AstNode) {
        if Self::CheckStackOverflow(this) {
            return;
        }
        Self::internal_VisitNoStackOverflowCheck_AstNode_ptr_8ed1a(this, node);
    }

    #[inline]
    pub unsafe fn internal_VisitNoStackOverflowCheck_AstNode_ptr_8ed1a(this: *mut Self, node: *mut AstNode) {
        match (*node).node_type() {
            AstNode::kVariableDeclaration => {
                Self::VisitVariableDeclaration(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut VariableDeclaration,
                );
            }
            AstNode::kFunctionDeclaration => {
                Self::internal_VisitFunctionDeclaration_FunctionDeclaration_ptr_c1c47(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut FunctionDeclaration,
                );
            }
            AstNode::kDoWhileStatement => {
                Self::internal_VisitDoWhileStatement_DoWhileStatement_ptr_a13fc(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut DoWhileStatement,
                );
            }
            AstNode::kWhileStatement => {
                Self::internal_VisitWhileStatement_WhileStatement_ptr_da861(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut WhileStatement,
                );
            }
            AstNode::kForStatement => {
                Self::internal_VisitForStatement_ForStatement_ptr_6eccd(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ForStatement,
                );
            }
            AstNode::kForInStatement => {
                Self::internal_VisitForInStatement_ForInStatement_ptr_d767d(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ForInStatement,
                );
            }
            AstNode::kForOfStatement => {
                Self::internal_VisitForOfStatement_ForOfStatement_ptr_808fc(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ForOfStatement,
                );
            }
            AstNode::kBlock => {
                SourceRangeAstVisitor::VisitBlock(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
                    node as *mut Block,
                );
            }
            AstNode::kSwitchStatement => {
                SourceRangeAstVisitor::VisitSwitchStatement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
                    node as *mut SwitchStatement,
                );
            }
            AstNode::kExpressionStatement => {
                Self::internal_VisitExpressionStatement_ExpressionStatement_ptr_8823f(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ExpressionStatement,
                );
            }
            AstNode::kEmptyStatement => {}
            AstNode::kSloppyBlockFunctionStatement => {
                Self::internal_VisitSloppyBlockFunctionStatement_SloppyBlockFunctionStatement_ptr_560f2(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut SloppyBlockFunctionStatement,
                );
            }
            AstNode::kIfStatement => {
                Self::internal_VisitIfStatement_IfStatement_ptr_1f437(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut IfStatement,
                );
            }
            AstNode::kContinueStatement => {
                Self::VisitContinueStatement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ContinueStatement,
                );
            }
            AstNode::kBreakStatement => {
                Self::VisitBreakStatement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut BreakStatement,
                );
            }
            AstNode::kReturnStatement => {
                Self::internal_VisitReturnStatement_ReturnStatement_ptr_cd4bf(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ReturnStatement,
                );
            }
            AstNode::kWithStatement => {
                Self::internal_VisitWithStatement_WithStatement_ptr_2c705(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut WithStatement,
                );
            }
            AstNode::kTryCatchStatement => {
                SourceRangeAstVisitor::VisitTryCatchStatement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
                    node as *mut TryCatchStatement,
                );
            }
            AstNode::kTryFinallyStatement => {
                SourceRangeAstVisitor::VisitTryFinallyStatement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
                    node as *mut TryFinallyStatement,
                );
            }
            AstNode::kDebuggerStatement => {
                Self::VisitDebuggerStatement(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut DebuggerStatement,
                );
            }
            AstNode::kInitializeClassMembersStatement => {
                Self::internal_VisitInitializeClassMembersStatement_InitializeClassMembersStatement_ptr_c4d09(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut InitializeClassMembersStatement,
                );
            }
            AstNode::kInitializeClassStaticElementsStatement => {
                Self::internal_VisitInitializeClassStaticElementsStatement_InitializeClassStaticElementsStatement_ptr_980c1(AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self, node as *mut InitializeClassStaticElementsStatement);
            }
            AstNode::kAutoAccessorGetterBody => {
                Self::VisitAutoAccessorGetterBody(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut AutoAccessorGetterBody,
                );
            }
            AstNode::kAutoAccessorSetterBody => {
                Self::VisitAutoAccessorSetterBody(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut AutoAccessorSetterBody,
                );
            }
            AstNode::kRegExpLiteral => {
                Self::VisitRegExpLiteral(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut RegExpLiteral,
                );
            }
            AstNode::kObjectLiteral => {
                Self::internal_VisitObjectLiteral_ObjectLiteral_ptr_5d7ed(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ObjectLiteral,
                );
            }
            AstNode::kArrayLiteral => {
                Self::internal_VisitArrayLiteral_ArrayLiteral_ptr_8ecc7(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ArrayLiteral,
                );
            }
            AstNode::kAssignment => {
                Self::internal_VisitAssignment_Assignment_ptr_3c906(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut Assignment,
                );
            }
            AstNode::kAwait => {
                Self::internal_VisitAwait_Await_ptr_df423(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut Await,
                );
            }
            AstNode::kBinaryOperation => {
                Self::internal_VisitBinaryOperation_BinaryOperation_ptr_c2082(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut BinaryOperation,
                );
            }
            AstNode::kNaryOperation => {
                Self::internal_VisitNaryOperation_NaryOperation_ptr_41bba(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut NaryOperation,
                );
            }
            AstNode::kCall => {
                Self::internal_VisitCall_Call_ptr_dee1b(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut Call,
                );
            }
            AstNode::kSuperCallForwardArgs => {
                Self::internal_VisitSuperCallForwardArgs_SuperCallForwardArgs_ptr_74545(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut SuperCallForwardArgs,
                );
            }
            AstNode::kCallNew => {
                Self::internal_VisitCallNew_CallNew_ptr_7603b(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut CallNew,
                );
            }
            AstNode::kCallRuntime => {
                Self::internal_VisitCallRuntime_CallRuntime_ptr_f68a7(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut CallRuntime,
                );
            }
            AstNode::kClassLiteral => {
                Self::VisitClassLiteral(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ClassLiteral,
                );
            }
            AstNode::kCompareOperation => {
                Self::internal_VisitCompareOperation_CompareOperation_ptr_bbda3(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut CompareOperation,
                );
            }
            AstNode::kCompoundAssignment => {
                Self::internal_VisitCompoundAssignment_CompoundAssignment_ptr_b5e4c(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut CompoundAssignment,
                );
            }
            AstNode::kConditionalChain => {
                Self::internal_VisitConditionalChain_ConditionalChain_ptr_90621(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ConditionalChain,
                );
            }
            AstNode::kConditional => {
                Self::internal_VisitConditional_Conditional_ptr_1bd56(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut Conditional,
                );
            }
            AstNode::kCountOperation => {
                Self::internal_VisitCountOperation_CountOperation_ptr_04d6e(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut CountOperation,
                );
            }
            AstNode::kEmptyParentheses => {
                Self::VisitEmptyParentheses(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut EmptyParentheses,
                );
            }
            AstNode::kFunctionLiteral => {
                SourceRangeAstVisitor::VisitFunctionLiteral(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
                    node as *mut FunctionLiteral,
                );
            }
            AstNode::kGetTemplateObject => {
                Self::VisitGetTemplateObject(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut GetTemplateObject,
                );
            }
            AstNode::kImportCallExpression => {
                Self::internal_VisitImportCallExpression_ImportCallExpression_ptr_04a6d(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ImportCallExpression,
                );
            }
            AstNode::kLiteral => {
                Self::VisitLiteral(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut Literal,
                );
            }
            AstNode::kNativeFunctionLiteral => {
                Self::VisitNativeFunctionLiteral(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut NativeFunctionLiteral,
                );
            }
            AstNode::kOptionalChain => {
                Self::internal_VisitOptionalChain_OptionalChain_ptr_57b9b(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut OptionalChain,
                );
            }
            AstNode::kProperty => {
                Self::internal_VisitProperty_Property_ptr_47546(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut Property,
                );
            }
            AstNode::kSpread => {
                Self::internal_VisitSpread_Spread_ptr_c6697(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut Spread,
                );
            }
            AstNode::kSuperCallReference => {
                Self::internal_VisitSuperCallReference_SuperCallReference_ptr_8ab28(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut SuperCallReference,
                );
            }
            AstNode::kSuperPropertyReference => {
                Self::VisitSuperPropertyReference(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut SuperPropertyReference,
                );
            }
            AstNode::kTemplateLiteral => {
                Self::internal_VisitTemplateLiteral_TemplateLiteral_ptr_86b21(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut TemplateLiteral,
                );
            }
            AstNode::kThisExpression => {
                Self::VisitThisExpression(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut ThisExpression,
                );
            }
            AstNode::kThrow => {
                Self::internal_VisitThrow_Throw_ptr_8b694(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut Throw,
                );
            }
            AstNode::kUnaryOperation => {
                Self::internal_VisitUnaryOperation_UnaryOperation_ptr_9e64f(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut UnaryOperation,
                );
            }
            AstNode::kVariableProxy => {
                Self::VisitVariableProxy(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut VariableProxy,
                );
            }
            AstNode::kYield => {
                Self::internal_VisitYield_Yield_ptr_943d8(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut Yield,
                );
            }
            AstNode::kYieldStar => {
                Self::internal_VisitYieldStar_YieldStar_ptr_e48be(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    node as *mut YieldStar,
                );
            }
            AstNode::kFailureExpression => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }

    /// Iteration left-to-right.
    pub unsafe fn internal_VisitDeclarations_ThreadedListBase_Declaration_EmptyBase_ptr_8257e(
        this: *mut Self,
        decls: *mut ThreadedListBase_Declaration_EmptyBase,
    ) {
        let mut begin_1 = ThreadedListBase_Declaration_EmptyBase::base_begin_1acd5(decls);
        let end_1 = ThreadedListBase_Declaration_EmptyBase::end(decls);
        while !begin_1.op_eq(end_1) {
            let decl = *ThreadedListBase_Declaration_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            Self::internal_Visit_AstNode_ptr_18ed1(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                decl as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
            ThreadedListBase_Declaration_EmptyBase_Iterator_::base_op_inc_7d594(&raw mut begin_1);
        }
    }

    pub unsafe fn internal_VisitStatements_ZoneList_Statement_ptr_ptr_3da20(
        this: *mut Self,
        stmts: *const ZoneList<*mut Statement>,
    ) {
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Statement>::length(stmts) {
            let stmt = *ZoneList::<*mut Statement>::at(stmts, i);
            Self::internal_Visit_AstNode_ptr_18ed1(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                stmt as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn VisitVariableDeclaration(this: *mut Self, decl: *mut VariableDeclaration) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*decl).base.base,
        ) {}
    }

    pub unsafe fn internal_VisitFunctionDeclaration_FunctionDeclaration_ptr_c1c47(
        this: *mut Self,
        decl: *mut FunctionDeclaration,
    ) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*decl).base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            FunctionDeclaration::fun(decl) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitBlock_Block_ptr_955a8(this: *mut Self, stmt: *mut Block) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*stmt).base.base.base,
        ) {
            return;
        }
        if !Block::scope(stmt).is_null() {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_VisitDeclarations_ThreadedListBase_Declaration_EmptyBase_ptr_8257e(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                Scope::declarations(Block::scope(stmt)),
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
        }
        Self::internal_VisitStatements_ZoneList_Statement_ptr_ptr_3da20(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            Block::statements(stmt),
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitExpressionStatement_ExpressionStatement_ptr_8823f(
        this: *mut Self,
        stmt: *mut ExpressionStatement,
    ) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            (*stmt).expression() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitSloppyBlockFunctionStatement_SloppyBlockFunctionStatement_ptr_560f2(
        this: *mut Self,
        stmt: *mut SloppyBlockFunctionStatement,
    ) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            SloppyBlockFunctionStatement::statement(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitIfStatement_IfStatement_ptr_1f437(this: *mut Self, stmt: *mut IfStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            IfStatement::condition(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            IfStatement::then_statement(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            IfStatement::else_statement(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn VisitContinueStatement(this: *mut Self, stmt: *mut ContinueStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*stmt).base.base.base,
        ) {}
    }

    pub unsafe fn VisitBreakStatement(this: *mut Self, stmt: *mut BreakStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*stmt).base.base.base,
        ) {}
    }

    pub unsafe fn internal_VisitReturnStatement_ReturnStatement_ptr_cd4bf(this: *mut Self, stmt: *mut ReturnStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*stmt).base.base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            ReturnStatement::expression(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitWithStatement_WithStatement_ptr_2c705(this: *mut Self, stmt: *mut WithStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            WithStatement::expression(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            WithStatement::statement(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitSwitchStatement_SwitchStatement_ptr_5653b(this: *mut Self, stmt: *mut SwitchStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*stmt).base.base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            SwitchStatement::tag(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        let clauses = SwitchStatement::cases(stmt);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut CaseClause>::length(clauses) {
            let clause = *ZoneList::<*mut CaseClause>::at(clauses, i);
            if !CaseClause::is_default(clause) {
                let label = CaseClause::label(clause);
                Self::internal_Visit_AstNode_ptr_18ed1(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    label as *mut AstNode,
                );
                if Self::HasStackOverflow(this) {
                    return;
                }
            }
            let stmts = CaseClause::statements(clause) as *const ZoneList<*mut Statement>;
            Self::internal_VisitStatements_ZoneList_Statement_ptr_ptr_3da20(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                stmts,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn internal_VisitDoWhileStatement_DoWhileStatement_ptr_a13fc(
        this: *mut Self,
        stmt: *mut DoWhileStatement,
    ) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*stmt).base.base.base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            (*stmt).base.body() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            DoWhileStatement::cond(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitWhileStatement_WhileStatement_ptr_da861(this: *mut Self, stmt: *mut WhileStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*stmt).base.base.base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            WhileStatement::cond(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            (*stmt).base.body() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitForStatement_ForStatement_ptr_6eccd(this: *mut Self, stmt: *mut ForStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*stmt).base.base.base.base,
        ) {
            return;
        }
        if !ForStatement::init(stmt).is_null() {
            Self::internal_Visit_AstNode_ptr_18ed1(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                ForStatement::init(stmt) as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
        }
        if !ForStatement::cond(stmt).is_null() {
            Self::internal_Visit_AstNode_ptr_18ed1(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                ForStatement::cond(stmt) as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
        }
        if !ForStatement::next(stmt).is_null() {
            Self::internal_Visit_AstNode_ptr_18ed1(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                ForStatement::next(stmt) as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            (*stmt).base.body() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitForInStatement_ForInStatement_ptr_d767d(this: *mut Self, stmt: *mut ForInStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*stmt).base.base.base.base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            ForEachStatement::each(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            ForEachStatement::subject(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            (*stmt).base.base.body() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitForOfStatement_ForOfStatement_ptr_808fc(this: *mut Self, stmt: *mut ForOfStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*stmt).base.base.base.base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            ForEachStatement::each(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            ForEachStatement::subject(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            (*stmt).base.base.body() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitTryCatchStatement_TryCatchStatement_ptr_ca129(
        this: *mut Self,
        stmt: *mut TryCatchStatement,
    ) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*stmt).base.base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            &raw mut (*(*stmt).base.try_block()).base.base.base,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            &raw mut (*TryCatchStatement::catch_block(stmt)).base.base.base,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitTryFinallyStatement_TryFinallyStatement_ptr_79edb(
        this: *mut Self,
        stmt: *mut TryFinallyStatement,
    ) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*stmt).base.base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            &raw mut (*(*stmt).base.try_block()).base.base.base,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            &raw mut (*TryFinallyStatement::finally_block(stmt)).base.base.base,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn VisitDebuggerStatement(this: *mut Self, stmt: *mut DebuggerStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*stmt).base.base,
        ) {}
    }

    pub unsafe fn internal_VisitFunctionLiteral_FunctionLiteral_ptr_91fa7(this: *mut Self, expr: *mut FunctionLiteral) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            expr as *mut AstNode,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        let scope = FunctionLiteral::scope(expr);
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_VisitDeclarations_ThreadedListBase_Declaration_EmptyBase_ptr_8257e(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            Scope::declarations(scope as *mut Scope),
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        // A lazily parsed function literal won't have a body.
        if DeclarationScope::was_lazily_parsed(FunctionLiteral::scope(expr)) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_VisitStatements_ZoneList_Statement_ptr_ptr_3da20(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            FunctionLiteral::body(expr),
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn VisitNativeFunctionLiteral(this: *mut Self, expr: *mut NativeFunctionLiteral) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {}
    }

    pub unsafe fn internal_VisitConditionalChain_ConditionalChain_ptr_90621(
        this: *mut Self,
        expr: *mut ConditionalChain,
    ) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        let mut i: usize = 0;
        while i < ConditionalChain::conditional_chain_length(expr) {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_18ed1(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                ConditionalChain::condition_at(expr, i) as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_18ed1(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                ConditionalChain::then_expression_at(expr, i) as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            ConditionalChain::else_expression(expr) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitConditional_Conditional_ptr_1bd56(this: *mut Self, expr: *mut Conditional) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            Conditional::condition(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            Conditional::then_expression(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            Conditional::else_expression(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn VisitVariableProxy(this: *mut Self, expr: *mut VariableProxy) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {}
    }

    pub unsafe fn VisitLiteral(this: *mut Self, expr: *mut Literal) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {}
    }

    pub unsafe fn VisitRegExpLiteral(this: *mut Self, expr: *mut RegExpLiteral) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            &raw mut (*expr).base.base,
        ) {}
    }

    pub unsafe fn internal_VisitObjectLiteral_ObjectLiteral_ptr_5d7ed(this: *mut Self, expr: *mut ObjectLiteral) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        let props = ObjectLiteral::properties(expr) as *const ZoneList<*mut ObjectLiteralProperty>;
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ObjectLiteralProperty>::length(props) {
            let prop = *ZoneList::<*mut ObjectLiteralProperty>::at(props, i);
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_18ed1(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                (*prop).base.key() as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_18ed1(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                (*prop).base.value() as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn internal_VisitArrayLiteral_ArrayLiteral_ptr_8ecc7(this: *mut Self, expr: *mut ArrayLiteral) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        let values = ArrayLiteral::values(expr);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Expression>::length(values) {
            let value = *ZoneList::<*mut Expression>::at(values, i);
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_18ed1(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                value as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn internal_VisitAssignment_Assignment_ptr_3c906(this: *mut Self, expr: *mut Assignment) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            Assignment::target(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            Assignment::value(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitCompoundAssignment_CompoundAssignment_ptr_b5e4c(
        this: *mut Self,
        expr: *mut CompoundAssignment,
    ) {
        Self::internal_VisitAssignment_Assignment_ptr_3c906(this, expr as *mut Assignment);
    }

    pub unsafe fn internal_VisitYield_Yield_ptr_943d8(this: *mut Self, expr: *mut Yield) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            (*expr).base.expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitYieldStar_YieldStar_ptr_e48be(this: *mut Self, expr: *mut YieldStar) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            (*expr).base.expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitAwait_Await_ptr_df423(this: *mut Self, expr: *mut Await) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            (*expr).base.expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitThrow_Throw_ptr_8b694(this: *mut Self, expr: *mut Throw) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            (*expr).exception() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitOptionalChain_OptionalChain_ptr_57b9b(this: *mut Self, expr: *mut OptionalChain) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            (*expr).expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitProperty_Property_ptr_47546(this: *mut Self, expr: *mut Property) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            Property::obj(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            Property::key(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitCall_Call_ptr_dee1b(this: *mut Self, expr: *mut Call) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            CallBase::expression(expr as *const CallBase) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        let args = CallBase::arguments(expr as *const CallBase);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Expression>::length(args) {
            let arg = *ZoneList::<*mut Expression>::at(args, i);
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_18ed1(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                arg as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn internal_VisitCallNew_CallNew_ptr_7603b(this: *mut Self, expr: *mut CallNew) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            CallBase::expression(expr as *const CallBase) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        let args = CallBase::arguments(expr as *const CallBase);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Expression>::length(args) {
            let arg = *ZoneList::<*mut Expression>::at(args, i);
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_18ed1(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                arg as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn internal_VisitCallRuntime_CallRuntime_ptr_f68a7(this: *mut Self, expr: *mut CallRuntime) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        let args = CallRuntime::arguments(expr);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Expression>::length(args) {
            let arg = *ZoneList::<*mut Expression>::at(args, i);
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_18ed1(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                arg as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn internal_VisitUnaryOperation_UnaryOperation_ptr_9e64f(this: *mut Self, expr: *mut UnaryOperation) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            (*expr).expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitCountOperation_CountOperation_ptr_04d6e(this: *mut Self, expr: *mut CountOperation) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            (*expr).expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitBinaryOperation_BinaryOperation_ptr_c2082(this: *mut Self, expr: *mut BinaryOperation) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            BinaryOperation::left(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            BinaryOperation::right(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitNaryOperation_NaryOperation_ptr_41bba(this: *mut Self, expr: *mut NaryOperation) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            NaryOperation::first(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        let mut i: usize = 0;
        while i < NaryOperation::subsequent_length(expr) {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_18ed1(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                NaryOperation::subsequent(expr, i) as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn internal_VisitCompareOperation_CompareOperation_ptr_bbda3(
        this: *mut Self,
        expr: *mut CompareOperation,
    ) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            CompareOperation::left(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            CompareOperation::right(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn VisitThisExpression(this: *mut Self, expr: *mut ThisExpression) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {}
    }

    pub unsafe fn VisitClassLiteral(this: *mut Self, expr: *mut ClassLiteral) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            expr as *mut AstNode,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        if !ClassLiteral::extends(expr).is_null() {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_18ed1(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                ClassLiteral::extends(expr) as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            ClassLiteral::constructor(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        if !ClassLiteral::static_initializer(expr).is_null() {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_18ed1(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                ClassLiteral::static_initializer(expr) as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
        }
        if !ClassLiteral::instance_members_initializer_function(expr).is_null() {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_18ed1(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                ClassLiteral::instance_members_initializer_function(expr) as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
        }
        let private_members = ClassLiteral::private_members(expr);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralProperty>::length(private_members) {
            let prop = *ZoneList::<*mut ClassLiteralProperty>::at(private_members, i);
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_18ed1(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                (*prop).base.value() as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
        let props = ClassLiteral::public_members(expr);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralProperty>::length(props) {
            let prop = *ZoneList::<*mut ClassLiteralProperty>::at(props, i);
            if !(*(*prop).base.key()).base.IsLiteral() {
                (*this).depth_ = (*this).depth_.wrapping_add(1);
                Self::internal_Visit_AstNode_ptr_18ed1(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    (*prop).base.key() as *mut AstNode,
                );
                (*this).depth_ = (*this).depth_.wrapping_sub(1);
                if Self::HasStackOverflow(this) {
                    return;
                }
            }
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_18ed1(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                (*prop).base.value() as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn internal_VisitInitializeClassMembersStatement_InitializeClassMembersStatement_ptr_c4d09(
        this: *mut Self,
        stmt: *mut InitializeClassMembersStatement,
    ) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        let props = (*stmt).fields();
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralProperty>::length(props) {
            let prop = *ZoneList::<*mut ClassLiteralProperty>::at(props, i);
            if !(*(*prop).base.key()).base.IsLiteral() {
                Self::internal_Visit_AstNode_ptr_18ed1(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    (*prop).base.key() as *mut AstNode,
                );
                if Self::HasStackOverflow(this) {
                    return;
                }
            }
            Self::internal_Visit_AstNode_ptr_18ed1(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                (*prop).base.value() as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
            if ClassLiteralProperty::is_auto_accessor(prop) {
                // The generated getter and setter are created after the
                // ClassLiteralProperty value is created, so we visit them in
                // the same order.
                Self::internal_Visit_AstNode_ptr_18ed1(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    AutoAccessorInfo::generated_getter(ClassLiteralProperty::auto_accessor_info(prop)) as *mut AstNode,
                );
                if Self::HasStackOverflow(this) {
                    return;
                }
                Self::internal_Visit_AstNode_ptr_18ed1(
                    AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                        as *mut Self,
                    AutoAccessorInfo::generated_setter(ClassLiteralProperty::auto_accessor_info(prop)) as *mut AstNode,
                );
                if Self::HasStackOverflow(this) {
                    return;
                }
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn internal_VisitInitializeClassStaticElementsStatement_InitializeClassStaticElementsStatement_ptr_980c1(
        this: *mut Self,
        stmt: *mut InitializeClassStaticElementsStatement,
    ) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        let elements = (*stmt).elements();
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralStaticElement>::length(elements) {
            let element = *ZoneList::<*mut ClassLiteralStaticElement>::at(elements, i);
            match (*element).kind() {
                ClassLiteralStaticElement::PROPERTY => {
                    let prop = (*element).property();
                    if !(*(*prop).base.key()).base.IsLiteral() {
                        Self::internal_Visit_AstNode_ptr_18ed1(
                            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                                as *mut Self,
                            (*prop).base.key() as *mut AstNode,
                        );
                        if Self::HasStackOverflow(this) {
                            return;
                        }
                    }
                    Self::internal_Visit_AstNode_ptr_18ed1(
                        AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                            as *mut Self,
                        (*prop).base.value() as *mut AstNode,
                    );
                    if Self::HasStackOverflow(this) {
                        return;
                    }
                    if ClassLiteralProperty::is_auto_accessor(prop) {
                        // The generated getter and setter are created after the
                        // ClassLiteralProperty value is created, so we visit them in
                        // the same order.
                        Self::internal_Visit_AstNode_ptr_18ed1(
                            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                                as *mut Self,
                            AutoAccessorInfo::generated_getter(ClassLiteralProperty::auto_accessor_info(prop))
                                as *mut AstNode,
                        );
                        if Self::HasStackOverflow(this) {
                            return;
                        }
                        Self::internal_Visit_AstNode_ptr_18ed1(
                            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                                as *mut Self,
                            AutoAccessorInfo::generated_setter(ClassLiteralProperty::auto_accessor_info(prop))
                                as *mut AstNode,
                        );
                        if Self::HasStackOverflow(this) {
                            return;
                        }
                    }
                }
                ClassLiteralStaticElement::STATIC_BLOCK => {
                    Self::internal_Visit_AstNode_ptr_18ed1(
                        AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>)
                            as *mut Self,
                        &raw mut (*(*element).static_block()).base.base.base,
                    );
                    if Self::HasStackOverflow(this) {
                        return;
                    }
                }
                _ => {}
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn VisitAutoAccessorGetterBody(this: *mut Self, stmt: *mut AutoAccessorGetterBody) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*stmt).base.base,
        ) {}
    }

    pub unsafe fn VisitAutoAccessorSetterBody(this: *mut Self, stmt: *mut AutoAccessorSetterBody) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*stmt).base.base,
        ) {}
    }

    pub unsafe fn internal_VisitSpread_Spread_ptr_c6697(this: *mut Self, expr: *mut Spread) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            Spread::expression(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn VisitEmptyParentheses(this: *mut Self, expr: *mut EmptyParentheses) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {}
    }

    pub unsafe fn VisitGetTemplateObject(this: *mut Self, expr: *mut GetTemplateObject) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {}
    }

    pub unsafe fn internal_VisitTemplateLiteral_TemplateLiteral_ptr_86b21(this: *mut Self, expr: *mut TemplateLiteral) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        let range_1 = TemplateLiteral::substitutions(expr);
        for sub in rt::values(
            ZoneList::<*mut Expression>::begin_const(range_1),
            ZoneList::<*mut Expression>::end_const(range_1),
        ) {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_18ed1(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                sub as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
        }
    }

    pub unsafe fn internal_VisitImportCallExpression_ImportCallExpression_ptr_04a6d(
        this: *mut Self,
        expr: *mut ImportCallExpression,
    ) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            ImportCallExpression::specifier(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        if !ImportCallExpression::import_options(expr).is_null() {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_18ed1(
                AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
                ImportCallExpression::import_options(expr) as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {}
        }
    }

    pub unsafe fn VisitSuperPropertyReference(this: *mut Self, expr: *mut SuperPropertyReference) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {}
    }

    pub unsafe fn internal_VisitSuperCallReference_SuperCallReference_ptr_8ab28(
        this: *mut Self,
        expr: *mut SuperCallReference,
    ) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::VisitVariableProxy(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            SuperCallReference::new_target_var(expr),
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::VisitVariableProxy(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            SuperCallReference::this_function_var(expr),
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitSuperCallForwardArgs_SuperCallForwardArgs_ptr_74545(
        this: *mut Self,
        expr: *mut SuperCallForwardArgs,
    ) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_18ed1(
            AstVisitor::<SourceRangeAstVisitor>::impl_(this as *mut AstVisitor<SourceRangeAstVisitor>) as *mut Self,
            &raw mut (*(*expr).expression()).base.base,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor<AstFunctionLiteralIdReindexer> {
    #[inline]
    pub unsafe fn VisitNode(this: *mut Self, node: *mut AstNode) -> bool { true }

    #[inline]
    pub unsafe fn ClearStackOverflow(this: *mut Self) { (*this).stack_overflow_ = false; }

    #[inline]
    pub unsafe fn internal_Visit_AstNode_ptr_3db46(this: *mut Self, node: *mut AstNode) {
        if Self::CheckStackOverflow(this) {
            return;
        }
        Self::internal_VisitNoStackOverflowCheck_AstNode_ptr_c4cda(this, node);
    }

    #[inline]
    pub unsafe fn internal_VisitNoStackOverflowCheck_AstNode_ptr_c4cda(this: *mut Self, node: *mut AstNode) {
        match (*node).node_type() {
            AstNode::kVariableDeclaration => {}
            AstNode::kFunctionDeclaration => {
                Self::internal_VisitFunctionDeclaration_FunctionDeclaration_ptr_6bde2(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut FunctionDeclaration,
                );
            }
            AstNode::kDoWhileStatement => {
                Self::internal_VisitDoWhileStatement_DoWhileStatement_ptr_3d9b2(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut DoWhileStatement,
                );
            }
            AstNode::kWhileStatement => {
                Self::internal_VisitWhileStatement_WhileStatement_ptr_033e8(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut WhileStatement,
                );
            }
            AstNode::kForStatement => {
                Self::internal_VisitForStatement_ForStatement_ptr_585ca(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut ForStatement,
                );
            }
            AstNode::kForInStatement => {
                Self::internal_VisitForInStatement_ForInStatement_ptr_3b1c7(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut ForInStatement,
                );
            }
            AstNode::kForOfStatement => {
                Self::internal_VisitForOfStatement_ForOfStatement_ptr_a3bcb(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut ForOfStatement,
                );
            }
            AstNode::kBlock => {
                Self::internal_VisitBlock_Block_ptr_936a3(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut Block,
                );
            }
            AstNode::kSwitchStatement => {
                Self::internal_VisitSwitchStatement_SwitchStatement_ptr_e27ca(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut SwitchStatement,
                );
            }
            AstNode::kExpressionStatement => {
                Self::internal_VisitExpressionStatement_ExpressionStatement_ptr_29292(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut ExpressionStatement,
                );
            }
            AstNode::kEmptyStatement => {}
            AstNode::kSloppyBlockFunctionStatement => {
                Self::internal_VisitSloppyBlockFunctionStatement_SloppyBlockFunctionStatement_ptr_2d64d(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut SloppyBlockFunctionStatement,
                );
            }
            AstNode::kIfStatement => {
                Self::internal_VisitIfStatement_IfStatement_ptr_0e58f(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut IfStatement,
                );
            }
            AstNode::kContinueStatement => {}
            AstNode::kBreakStatement => {}
            AstNode::kReturnStatement => {
                Self::internal_VisitReturnStatement_ReturnStatement_ptr_00b54(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut ReturnStatement,
                );
            }
            AstNode::kWithStatement => {
                Self::internal_VisitWithStatement_WithStatement_ptr_3ed67(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut WithStatement,
                );
            }
            AstNode::kTryCatchStatement => {
                Self::internal_VisitTryCatchStatement_TryCatchStatement_ptr_d6e04(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut TryCatchStatement,
                );
            }
            AstNode::kTryFinallyStatement => {
                Self::internal_VisitTryFinallyStatement_TryFinallyStatement_ptr_19a06(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut TryFinallyStatement,
                );
            }
            AstNode::kDebuggerStatement => {}
            AstNode::kInitializeClassMembersStatement => {
                Self::internal_VisitInitializeClassMembersStatement_InitializeClassMembersStatement_ptr_a6f19(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut InitializeClassMembersStatement,
                );
            }
            AstNode::kInitializeClassStaticElementsStatement => {
                Self::internal_VisitInitializeClassStaticElementsStatement_InitializeClassStaticElementsStatement_ptr_8ff8b(AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>) as *mut Self, node as *mut InitializeClassStaticElementsStatement);
            }
            AstNode::kAutoAccessorGetterBody => {}
            AstNode::kAutoAccessorSetterBody => {}
            AstNode::kRegExpLiteral => {}
            AstNode::kObjectLiteral => {
                Self::internal_VisitObjectLiteral_ObjectLiteral_ptr_fcb1e(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut ObjectLiteral,
                );
            }
            AstNode::kArrayLiteral => {
                Self::internal_VisitArrayLiteral_ArrayLiteral_ptr_05d13(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut ArrayLiteral,
                );
            }
            AstNode::kAssignment => {
                Self::internal_VisitAssignment_Assignment_ptr_3db20(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut Assignment,
                );
            }
            AstNode::kAwait => {
                Self::internal_VisitAwait_Await_ptr_6fca2(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut Await,
                );
            }
            AstNode::kBinaryOperation => {
                Self::internal_VisitBinaryOperation_BinaryOperation_ptr_b2208(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut BinaryOperation,
                );
            }
            AstNode::kNaryOperation => {
                Self::internal_VisitNaryOperation_NaryOperation_ptr_7e7ed(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut NaryOperation,
                );
            }
            AstNode::kCall => {
                AstFunctionLiteralIdReindexer::VisitCall(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ),
                    node as *mut Call,
                );
            }
            AstNode::kSuperCallForwardArgs => {
                Self::internal_VisitSuperCallForwardArgs_SuperCallForwardArgs_ptr_c1e46(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut SuperCallForwardArgs,
                );
            }
            AstNode::kCallNew => {
                Self::internal_VisitCallNew_CallNew_ptr_63b2e(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut CallNew,
                );
            }
            AstNode::kCallRuntime => {
                Self::internal_VisitCallRuntime_CallRuntime_ptr_6b413(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut CallRuntime,
                );
            }
            AstNode::kClassLiteral => {
                AstFunctionLiteralIdReindexer::VisitClassLiteral(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ),
                    node as *mut ClassLiteral,
                );
            }
            AstNode::kCompareOperation => {
                Self::internal_VisitCompareOperation_CompareOperation_ptr_ab8f4(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut CompareOperation,
                );
            }
            AstNode::kCompoundAssignment => {
                Self::internal_VisitCompoundAssignment_CompoundAssignment_ptr_e6efb(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut CompoundAssignment,
                );
            }
            AstNode::kConditionalChain => {
                Self::internal_VisitConditionalChain_ConditionalChain_ptr_d79aa(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut ConditionalChain,
                );
            }
            AstNode::kConditional => {
                Self::internal_VisitConditional_Conditional_ptr_b08bb(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut Conditional,
                );
            }
            AstNode::kCountOperation => {
                Self::internal_VisitCountOperation_CountOperation_ptr_97a96(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut CountOperation,
                );
            }
            AstNode::kEmptyParentheses => {}
            AstNode::kFunctionLiteral => {
                AstFunctionLiteralIdReindexer::VisitFunctionLiteral(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ),
                    node as *mut FunctionLiteral,
                );
            }
            AstNode::kGetTemplateObject => {}
            AstNode::kImportCallExpression => {
                Self::internal_VisitImportCallExpression_ImportCallExpression_ptr_5134f(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut ImportCallExpression,
                );
            }
            AstNode::kLiteral => {}
            AstNode::kNativeFunctionLiteral => {}
            AstNode::kOptionalChain => {
                Self::internal_VisitOptionalChain_OptionalChain_ptr_da86d(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut OptionalChain,
                );
            }
            AstNode::kProperty => {
                Self::internal_VisitProperty_Property_ptr_d98b7(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut Property,
                );
            }
            AstNode::kSpread => {
                Self::internal_VisitSpread_Spread_ptr_87ddf(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut Spread,
                );
            }
            AstNode::kSuperCallReference => {
                Self::internal_VisitSuperCallReference_SuperCallReference_ptr_f2906(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut SuperCallReference,
                );
            }
            AstNode::kSuperPropertyReference => {}
            AstNode::kTemplateLiteral => {
                Self::internal_VisitTemplateLiteral_TemplateLiteral_ptr_e68d7(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut TemplateLiteral,
                );
            }
            AstNode::kThisExpression => {}
            AstNode::kThrow => {
                Self::internal_VisitThrow_Throw_ptr_6084b(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut Throw,
                );
            }
            AstNode::kUnaryOperation => {
                Self::internal_VisitUnaryOperation_UnaryOperation_ptr_7385e(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut UnaryOperation,
                );
            }
            AstNode::kVariableProxy => {}
            AstNode::kYield => {
                Self::internal_VisitYield_Yield_ptr_c2454(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut Yield,
                );
            }
            AstNode::kYieldStar => {
                Self::internal_VisitYieldStar_YieldStar_ptr_ccdfd(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    node as *mut YieldStar,
                );
            }
            AstNode::kFailureExpression => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }

    pub unsafe fn internal_VisitDeclarations_ThreadedListBase_Declaration_EmptyBase_ptr_fe1b7(
        this: *mut Self,
        decls: *mut ThreadedListBase_Declaration_EmptyBase,
    ) {
        let mut begin_1 = ThreadedListBase_Declaration_EmptyBase::base_begin_1acd5(decls);
        let end_1 = ThreadedListBase_Declaration_EmptyBase::end(decls);
        while !begin_1.op_eq(end_1) {
            let decl = *ThreadedListBase_Declaration_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            Self::internal_Visit_AstNode_ptr_3db46(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                decl as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
            ThreadedListBase_Declaration_EmptyBase_Iterator_::base_op_inc_7d594(&raw mut begin_1);
        }
    }

    pub unsafe fn internal_VisitStatements_ZoneList_Statement_ptr_ptr_49eb2(
        this: *mut Self,
        stmts: *const ZoneList<*mut Statement>,
    ) {
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Statement>::length(stmts) {
            let stmt = *ZoneList::<*mut Statement>::at(stmts, i);
            Self::internal_Visit_AstNode_ptr_3db46(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                stmt as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn internal_VisitFunctionDeclaration_FunctionDeclaration_ptr_6bde2(
        this: *mut Self,
        decl: *mut FunctionDeclaration,
    ) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*decl).base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            FunctionDeclaration::fun(decl) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitBlock_Block_ptr_936a3(this: *mut Self, stmt: *mut Block) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*stmt).base.base.base,
        ) {
            return;
        }
        if !Block::scope(stmt).is_null() {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_VisitDeclarations_ThreadedListBase_Declaration_EmptyBase_ptr_fe1b7(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                Scope::declarations(Block::scope(stmt)),
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
        }
        Self::internal_VisitStatements_ZoneList_Statement_ptr_ptr_49eb2(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            Block::statements(stmt),
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitExpressionStatement_ExpressionStatement_ptr_29292(
        this: *mut Self,
        stmt: *mut ExpressionStatement,
    ) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*stmt).expression() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitSloppyBlockFunctionStatement_SloppyBlockFunctionStatement_ptr_2d64d(
        this: *mut Self,
        stmt: *mut SloppyBlockFunctionStatement,
    ) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            SloppyBlockFunctionStatement::statement(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitIfStatement_IfStatement_ptr_0e58f(this: *mut Self, stmt: *mut IfStatement) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            IfStatement::condition(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            IfStatement::then_statement(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            IfStatement::else_statement(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitReturnStatement_ReturnStatement_ptr_00b54(this: *mut Self, stmt: *mut ReturnStatement) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*stmt).base.base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            ReturnStatement::expression(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitWithStatement_WithStatement_ptr_3ed67(this: *mut Self, stmt: *mut WithStatement) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            WithStatement::expression(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            WithStatement::statement(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitSwitchStatement_SwitchStatement_ptr_e27ca(this: *mut Self, stmt: *mut SwitchStatement) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*stmt).base.base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            SwitchStatement::tag(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        let clauses = SwitchStatement::cases(stmt);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut CaseClause>::length(clauses) {
            let clause = *ZoneList::<*mut CaseClause>::at(clauses, i);
            if !CaseClause::is_default(clause) {
                let label = CaseClause::label(clause);
                Self::internal_Visit_AstNode_ptr_3db46(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    label as *mut AstNode,
                );
                if Self::HasStackOverflow(this) {
                    return;
                }
            }
            let stmts = CaseClause::statements(clause) as *const ZoneList<*mut Statement>;
            Self::internal_VisitStatements_ZoneList_Statement_ptr_ptr_49eb2(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                stmts,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn internal_VisitDoWhileStatement_DoWhileStatement_ptr_3d9b2(
        this: *mut Self,
        stmt: *mut DoWhileStatement,
    ) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*stmt).base.base.base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*stmt).base.body() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            DoWhileStatement::cond(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitWhileStatement_WhileStatement_ptr_033e8(this: *mut Self, stmt: *mut WhileStatement) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*stmt).base.base.base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            WhileStatement::cond(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*stmt).base.body() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitForStatement_ForStatement_ptr_585ca(this: *mut Self, stmt: *mut ForStatement) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*stmt).base.base.base.base,
        ) {
            return;
        }
        if !ForStatement::init(stmt).is_null() {
            Self::internal_Visit_AstNode_ptr_3db46(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                ForStatement::init(stmt) as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
        }
        if !ForStatement::cond(stmt).is_null() {
            Self::internal_Visit_AstNode_ptr_3db46(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                ForStatement::cond(stmt) as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
        }
        if !ForStatement::next(stmt).is_null() {
            Self::internal_Visit_AstNode_ptr_3db46(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                ForStatement::next(stmt) as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*stmt).base.body() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitForInStatement_ForInStatement_ptr_3b1c7(this: *mut Self, stmt: *mut ForInStatement) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*stmt).base.base.base.base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            ForEachStatement::each(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            ForEachStatement::subject(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*stmt).base.base.body() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitForOfStatement_ForOfStatement_ptr_a3bcb(this: *mut Self, stmt: *mut ForOfStatement) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*stmt).base.base.base.base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            ForEachStatement::each(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            ForEachStatement::subject(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*stmt).base.base.body() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitTryCatchStatement_TryCatchStatement_ptr_d6e04(
        this: *mut Self,
        stmt: *mut TryCatchStatement,
    ) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*stmt).base.base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*(*stmt).base.try_block()).base.base.base,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*TryCatchStatement::catch_block(stmt)).base.base.base,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitTryFinallyStatement_TryFinallyStatement_ptr_19a06(
        this: *mut Self,
        stmt: *mut TryFinallyStatement,
    ) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*stmt).base.base.base,
        ) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*(*stmt).base.try_block()).base.base.base,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*TryFinallyStatement::finally_block(stmt)).base.base.base,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitFunctionLiteral_FunctionLiteral_ptr_fa202(this: *mut Self, expr: *mut FunctionLiteral) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            expr as *mut AstNode,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        let scope = FunctionLiteral::scope(expr);
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_VisitDeclarations_ThreadedListBase_Declaration_EmptyBase_ptr_fe1b7(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            Scope::declarations(scope as *mut Scope),
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        // A lazily parsed function literal won't have a body.
        if DeclarationScope::was_lazily_parsed(FunctionLiteral::scope(expr)) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_VisitStatements_ZoneList_Statement_ptr_ptr_49eb2(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            FunctionLiteral::body(expr),
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitConditionalChain_ConditionalChain_ptr_d79aa(
        this: *mut Self,
        expr: *mut ConditionalChain,
    ) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        let mut i: usize = 0;
        while i < ConditionalChain::conditional_chain_length(expr) {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_3db46(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                ConditionalChain::condition_at(expr, i) as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_3db46(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                ConditionalChain::then_expression_at(expr, i) as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            ConditionalChain::else_expression(expr) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitConditional_Conditional_ptr_b08bb(this: *mut Self, expr: *mut Conditional) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            Conditional::condition(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            Conditional::then_expression(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            Conditional::else_expression(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitObjectLiteral_ObjectLiteral_ptr_fcb1e(this: *mut Self, expr: *mut ObjectLiteral) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        let props = ObjectLiteral::properties(expr) as *const ZoneList<*mut ObjectLiteralProperty>;
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ObjectLiteralProperty>::length(props) {
            let prop = *ZoneList::<*mut ObjectLiteralProperty>::at(props, i);
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_3db46(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                (*prop).base.key() as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_3db46(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                (*prop).base.value() as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn internal_VisitArrayLiteral_ArrayLiteral_ptr_05d13(this: *mut Self, expr: *mut ArrayLiteral) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        let values = ArrayLiteral::values(expr);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Expression>::length(values) {
            let value = *ZoneList::<*mut Expression>::at(values, i);
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_3db46(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                value as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn internal_VisitAssignment_Assignment_ptr_3db20(this: *mut Self, expr: *mut Assignment) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            Assignment::target(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            Assignment::value(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitCompoundAssignment_CompoundAssignment_ptr_e6efb(
        this: *mut Self,
        expr: *mut CompoundAssignment,
    ) {
        Self::internal_VisitAssignment_Assignment_ptr_3db20(this, expr as *mut Assignment);
    }

    pub unsafe fn internal_VisitYield_Yield_ptr_c2454(this: *mut Self, expr: *mut Yield) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*expr).base.expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitYieldStar_YieldStar_ptr_ccdfd(this: *mut Self, expr: *mut YieldStar) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*expr).base.expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitAwait_Await_ptr_6fca2(this: *mut Self, expr: *mut Await) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*expr).base.expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitThrow_Throw_ptr_6084b(this: *mut Self, expr: *mut Throw) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*expr).exception() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitOptionalChain_OptionalChain_ptr_da86d(this: *mut Self, expr: *mut OptionalChain) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*expr).expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitProperty_Property_ptr_d98b7(this: *mut Self, expr: *mut Property) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            Property::obj(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            Property::key(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitCall_Call_ptr_58089(this: *mut Self, expr: *mut Call) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            CallBase::expression(expr as *const CallBase) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        let args = CallBase::arguments(expr as *const CallBase);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Expression>::length(args) {
            let arg = *ZoneList::<*mut Expression>::at(args, i);
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_3db46(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                arg as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn internal_VisitCallNew_CallNew_ptr_63b2e(this: *mut Self, expr: *mut CallNew) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            CallBase::expression(expr as *const CallBase) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        let args = CallBase::arguments(expr as *const CallBase);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Expression>::length(args) {
            let arg = *ZoneList::<*mut Expression>::at(args, i);
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_3db46(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                arg as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn internal_VisitCallRuntime_CallRuntime_ptr_6b413(this: *mut Self, expr: *mut CallRuntime) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        let args = CallRuntime::arguments(expr);
        let mut i: i32 = 0;
        while i < ZoneList::<*mut Expression>::length(args) {
            let arg = *ZoneList::<*mut Expression>::at(args, i);
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_3db46(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                arg as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn internal_VisitUnaryOperation_UnaryOperation_ptr_7385e(this: *mut Self, expr: *mut UnaryOperation) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*expr).expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitCountOperation_CountOperation_ptr_97a96(this: *mut Self, expr: *mut CountOperation) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            (*expr).expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitBinaryOperation_BinaryOperation_ptr_b2208(this: *mut Self, expr: *mut BinaryOperation) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            BinaryOperation::left(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            BinaryOperation::right(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitNaryOperation_NaryOperation_ptr_7e7ed(this: *mut Self, expr: *mut NaryOperation) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            NaryOperation::first(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        let mut i: usize = 0;
        while i < NaryOperation::subsequent_length(expr) {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_3db46(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                NaryOperation::subsequent(expr, i) as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn internal_VisitCompareOperation_CompareOperation_ptr_ab8f4(
        this: *mut Self,
        expr: *mut CompareOperation,
    ) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            CompareOperation::left(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            CompareOperation::right(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitInitializeClassMembersStatement_InitializeClassMembersStatement_ptr_a6f19(
        this: *mut Self,
        stmt: *mut InitializeClassMembersStatement,
    ) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        let props = (*stmt).fields();
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralProperty>::length(props) {
            let prop = *ZoneList::<*mut ClassLiteralProperty>::at(props, i);
            if !(*(*prop).base.key()).base.IsLiteral() {
                Self::internal_Visit_AstNode_ptr_3db46(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    (*prop).base.key() as *mut AstNode,
                );
                if Self::HasStackOverflow(this) {
                    return;
                }
            }
            Self::internal_Visit_AstNode_ptr_3db46(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                (*prop).base.value() as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
            if ClassLiteralProperty::is_auto_accessor(prop) {
                // The generated getter and setter are created after the
                // ClassLiteralProperty value is created, so we visit them in
                // the same order.
                Self::internal_Visit_AstNode_ptr_3db46(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    AutoAccessorInfo::generated_getter(ClassLiteralProperty::auto_accessor_info(prop)) as *mut AstNode,
                );
                if Self::HasStackOverflow(this) {
                    return;
                }
                Self::internal_Visit_AstNode_ptr_3db46(
                    AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                        this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                    ) as *mut Self,
                    AutoAccessorInfo::generated_setter(ClassLiteralProperty::auto_accessor_info(prop)) as *mut AstNode,
                );
                if Self::HasStackOverflow(this) {
                    return;
                }
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn internal_VisitInitializeClassStaticElementsStatement_InitializeClassStaticElementsStatement_ptr_8ff8b(
        this: *mut Self,
        stmt: *mut InitializeClassStaticElementsStatement,
    ) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        let elements = (*stmt).elements();
        let mut i: i32 = 0;
        while i < ZoneList::<*mut ClassLiteralStaticElement>::length(elements) {
            let element = *ZoneList::<*mut ClassLiteralStaticElement>::at(elements, i);
            match (*element).kind() {
                ClassLiteralStaticElement::PROPERTY => {
                    let prop = (*element).property();
                    if !(*(*prop).base.key()).base.IsLiteral() {
                        Self::internal_Visit_AstNode_ptr_3db46(
                            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                                this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                            ) as *mut Self,
                            (*prop).base.key() as *mut AstNode,
                        );
                        if Self::HasStackOverflow(this) {
                            return;
                        }
                    }
                    Self::internal_Visit_AstNode_ptr_3db46(
                        AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                            this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                        ) as *mut Self,
                        (*prop).base.value() as *mut AstNode,
                    );
                    if Self::HasStackOverflow(this) {
                        return;
                    }
                    if ClassLiteralProperty::is_auto_accessor(prop) {
                        // The generated getter and setter are created after the
                        // ClassLiteralProperty value is created, so we visit them in
                        // the same order.
                        Self::internal_Visit_AstNode_ptr_3db46(
                            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                                this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                            ) as *mut Self,
                            AutoAccessorInfo::generated_getter(ClassLiteralProperty::auto_accessor_info(prop))
                                as *mut AstNode,
                        );
                        if Self::HasStackOverflow(this) {
                            return;
                        }
                        Self::internal_Visit_AstNode_ptr_3db46(
                            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                                this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                            ) as *mut Self,
                            AutoAccessorInfo::generated_setter(ClassLiteralProperty::auto_accessor_info(prop))
                                as *mut AstNode,
                        );
                        if Self::HasStackOverflow(this) {
                            return;
                        }
                    }
                }
                ClassLiteralStaticElement::STATIC_BLOCK => {
                    Self::internal_Visit_AstNode_ptr_3db46(
                        AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                            this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                        ) as *mut Self,
                        &raw mut (*(*element).static_block()).base.base.base,
                    );
                    if Self::HasStackOverflow(this) {
                        return;
                    }
                }
                _ => {}
            }
            i = i.wrapping_add(1);
        }
    }

    pub unsafe fn internal_VisitSpread_Spread_ptr_87ddf(this: *mut Self, expr: *mut Spread) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            Spread::expression(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitTemplateLiteral_TemplateLiteral_ptr_e68d7(this: *mut Self, expr: *mut TemplateLiteral) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        let range_1 = TemplateLiteral::substitutions(expr);
        for sub in rt::values(
            ZoneList::<*mut Expression>::begin_const(range_1),
            ZoneList::<*mut Expression>::end_const(range_1),
        ) {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_3db46(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                sub as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
        }
    }

    pub unsafe fn internal_VisitImportCallExpression_ImportCallExpression_ptr_5134f(
        this: *mut Self,
        expr: *mut ImportCallExpression,
    ) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            ImportCallExpression::specifier(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        if !ImportCallExpression::import_options(expr).is_null() {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::internal_Visit_AstNode_ptr_3db46(
                AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(
                    this as *mut AstVisitor<AstFunctionLiteralIdReindexer>,
                ) as *mut Self,
                ImportCallExpression::import_options(expr) as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {}
        }
    }

    pub unsafe fn internal_VisitSuperCallReference_SuperCallReference_ptr_f2906(
        this: *mut Self,
        expr: *mut SuperCallReference,
    ) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn internal_VisitSuperCallForwardArgs_SuperCallForwardArgs_ptr_c1e46(
        this: *mut Self,
        expr: *mut SuperCallForwardArgs,
    ) {
        if !Self::VisitNode(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::internal_Visit_AstNode_ptr_3db46(
            AstVisitor::<AstFunctionLiteralIdReindexer>::impl_(this as *mut AstVisitor<AstFunctionLiteralIdReindexer>)
                as *mut Self,
            &raw mut (*(*expr).expression()).base.base,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

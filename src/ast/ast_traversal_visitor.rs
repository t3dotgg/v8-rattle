// Copyright 2016 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/ast/ast-traversal-visitor.h

use crate::src::ast::ast::{
    ArrayLiteral, Assignment, AstNode, AstVisitor_AstFunctionLiteralIdReindexer, AstVisitor_SourceRangeAstVisitor,
    AutoAccessorGetterBody, AutoAccessorInfo, AutoAccessorSetterBody, Await, BinaryOperation, Block, BreakStatement,
    Call, CallBase, CallNew, CallRuntime, CaseClause, ClassLiteral, ClassLiteralProperty, ClassLiteralStaticElement,
    CompareOperation, CompoundAssignment, Conditional, ConditionalChain, ContinueStatement, CountOperation,
    DebuggerStatement, DoWhileStatement, EmptyParentheses, Expression, ExpressionStatement, ForEachStatement,
    ForInStatement, ForOfStatement, ForStatement, FunctionDeclaration, FunctionLiteral, GetTemplateObject, IfStatement,
    ImportCallExpression, InitializeClassMembersStatement, InitializeClassStaticElementsStatement, Literal,
    NaryOperation, NativeFunctionLiteral, ObjectLiteral, OptionalChain, Property, RegExpLiteral, ReturnStatement,
    SloppyBlockFunctionStatement, Spread, SuperCallForwardArgs, SuperCallReference, SuperPropertyReference,
    SwitchStatement, TemplateLiteral, ThisExpression, Throw, TryCatchStatement, TryFinallyStatement, UnaryOperation,
    VariableDeclaration, VariableProxy, WhileStatement, WithStatement, Yield, YieldStar,
};
use crate::src::ast::ast_function_literal_id_reindexer::AstFunctionLiteralIdReindexer;
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::ast::source_range_ast_visitor::SourceRangeAstVisitor;
use crate::src::base::logging::V8_Fatal;
use crate::src::base::threaded_list::{
    ThreadedListBase_Declaration_EmptyBase, ThreadedListBase_Declaration_EmptyBase_Iterator_,
};
use crate::src::utils::utils::GetCurrentStackPosition;
use crate::src::zone::zone_list::{
    ZoneList_CaseClause_ptr, ZoneList_ClassLiteralProperty_ptr, ZoneList_ClassLiteralStaticElement_ptr,
    ZoneList_Expression_ptr, ZoneList_ObjectLiteralProperty_ptr, ZoneList_Statement_ptr,
};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub stack_limit_: usize,
    pub stack_overflow_: bool,
    pub root_: *mut AstNode,
    pub depth_: i32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AstTraversalVisitor_SourceRangeAstVisitor {
    pub stack_limit_: usize,
    pub stack_overflow_: bool,
    pub root_: *mut AstNode,
    pub depth_: i32,
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(!Self::HasStackOverflow(this), V8_Fatal, c"Unhandled stack overflow");
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        rt::check!(!Self::HasStackOverflow(this), V8_Fatal, c"Unhandled stack overflow");
    }

    #[inline]
    pub unsafe fn Run(this: *mut Self) { Self::Visit(this, (*this).root_); }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    #[inline]
    pub unsafe fn VisitNode(this: *mut Self, node: *mut AstNode) -> bool { true }

    #[inline]
    pub unsafe fn VisitExpression(this: *mut Self, node: *mut Expression) -> bool { true }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    #[inline]
    pub unsafe fn VisitExpression(this: *mut Self, node: *mut Expression) -> bool { true }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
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
    pub unsafe fn ClearStackOverflow(this: *mut Self) { (*this).stack_overflow_ = false; }

    #[inline]
    pub unsafe fn HasStackOverflow(this: *const Self) -> bool { (*this).stack_overflow_ }

    #[inline]
    pub unsafe fn InitializeAstVisitor(this: *mut Self, stack_limit: usize) {
        (*this).stack_limit_ = stack_limit;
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
            AstNode::kVariableDeclaration => {}
            AstNode::kFunctionDeclaration => {
                Self::VisitFunctionDeclaration(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut FunctionDeclaration,
                );
            }
            AstNode::kDoWhileStatement => {
                Self::VisitDoWhileStatement(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut DoWhileStatement,
                );
            }
            AstNode::kWhileStatement => {
                Self::VisitWhileStatement(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut WhileStatement,
                );
            }
            AstNode::kForStatement => {
                Self::VisitForStatement(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut ForStatement,
                );
            }
            AstNode::kForInStatement => {
                Self::VisitForInStatement(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut ForInStatement,
                );
            }
            AstNode::kForOfStatement => {
                Self::VisitForOfStatement(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut ForOfStatement,
                );
            }
            AstNode::kBlock => {
                Self::VisitBlock(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut Block,
                );
            }
            AstNode::kSwitchStatement => {
                Self::VisitSwitchStatement(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut SwitchStatement,
                );
            }
            AstNode::kExpressionStatement => {
                Self::VisitExpressionStatement(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut ExpressionStatement,
                );
            }
            AstNode::kEmptyStatement => {}
            AstNode::kSloppyBlockFunctionStatement => {
                Self::VisitSloppyBlockFunctionStatement(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut SloppyBlockFunctionStatement,
                );
            }
            AstNode::kIfStatement => {
                Self::VisitIfStatement(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut IfStatement,
                );
            }
            AstNode::kContinueStatement => {}
            AstNode::kBreakStatement => {}
            AstNode::kReturnStatement => {
                Self::VisitReturnStatement(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut ReturnStatement,
                );
            }
            AstNode::kWithStatement => {
                Self::VisitWithStatement(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut WithStatement,
                );
            }
            AstNode::kTryCatchStatement => {
                Self::VisitTryCatchStatement(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut TryCatchStatement,
                );
            }
            AstNode::kTryFinallyStatement => {
                Self::VisitTryFinallyStatement(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut TryFinallyStatement,
                );
            }
            AstNode::kDebuggerStatement => {}
            AstNode::kInitializeClassMembersStatement => {
                Self::VisitInitializeClassMembersStatement(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut InitializeClassMembersStatement,
                );
            }
            AstNode::kInitializeClassStaticElementsStatement => {
                Self::VisitInitializeClassStaticElementsStatement(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut InitializeClassStaticElementsStatement,
                );
            }
            AstNode::kAutoAccessorGetterBody => {}
            AstNode::kAutoAccessorSetterBody => {}
            AstNode::kRegExpLiteral => {}
            AstNode::kObjectLiteral => {
                Self::VisitObjectLiteral(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut ObjectLiteral,
                );
            }
            AstNode::kArrayLiteral => {
                Self::VisitArrayLiteral(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut ArrayLiteral,
                );
            }
            AstNode::kAssignment => {
                Self::VisitAssignment(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut Assignment,
                );
            }
            AstNode::kAwait => {
                Self::VisitAwait(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut Await,
                );
            }
            AstNode::kBinaryOperation => {
                Self::VisitBinaryOperation(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut BinaryOperation,
                );
            }
            AstNode::kNaryOperation => {
                Self::VisitNaryOperation(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut NaryOperation,
                );
            }
            AstNode::kCall => {
                AstFunctionLiteralIdReindexer::VisitCall(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ),
                    node as *mut Call,
                );
            }
            AstNode::kSuperCallForwardArgs => {
                Self::VisitSuperCallForwardArgs(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut SuperCallForwardArgs,
                );
            }
            AstNode::kCallNew => {
                Self::VisitCallNew(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut CallNew,
                );
            }
            AstNode::kCallRuntime => {
                Self::VisitCallRuntime(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut CallRuntime,
                );
            }
            AstNode::kClassLiteral => {
                AstFunctionLiteralIdReindexer::VisitClassLiteral(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ),
                    node as *mut ClassLiteral,
                );
            }
            AstNode::kCompareOperation => {
                Self::VisitCompareOperation(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut CompareOperation,
                );
            }
            AstNode::kCompoundAssignment => {
                Self::VisitCompoundAssignment(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut CompoundAssignment,
                );
            }
            AstNode::kConditionalChain => {
                Self::VisitConditionalChain(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut ConditionalChain,
                );
            }
            AstNode::kConditional => {
                Self::VisitConditional(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut Conditional,
                );
            }
            AstNode::kCountOperation => {
                Self::VisitCountOperation(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut CountOperation,
                );
            }
            AstNode::kEmptyParentheses => {}
            AstNode::kFunctionLiteral => {
                AstFunctionLiteralIdReindexer::VisitFunctionLiteral(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ),
                    node as *mut FunctionLiteral,
                );
            }
            AstNode::kGetTemplateObject => {}
            AstNode::kImportCallExpression => {
                Self::VisitImportCallExpression(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut ImportCallExpression,
                );
            }
            AstNode::kLiteral => {}
            AstNode::kNativeFunctionLiteral => {}
            AstNode::kOptionalChain => {
                Self::VisitOptionalChain(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut OptionalChain,
                );
            }
            AstNode::kProperty => {
                Self::VisitProperty(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut Property,
                );
            }
            AstNode::kSpread => {
                Self::VisitSpread(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut Spread,
                );
            }
            AstNode::kSuperCallReference => {
                Self::VisitSuperCallReference(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut SuperCallReference,
                );
            }
            AstNode::kSuperPropertyReference => {}
            AstNode::kTemplateLiteral => {
                Self::VisitTemplateLiteral(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut TemplateLiteral,
                );
            }
            AstNode::kThisExpression => {}
            AstNode::kThrow => {
                Self::VisitThrow(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut Throw,
                );
            }
            AstNode::kUnaryOperation => {
                Self::VisitUnaryOperation(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut UnaryOperation,
                );
            }
            AstNode::kVariableProxy => {}
            AstNode::kYield => {
                Self::VisitYield(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    node as *mut Yield,
                );
            }
            AstNode::kYieldStar => {
                Self::VisitYieldStar(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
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
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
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
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut VariableDeclaration,
                );
            }
            AstNode::kFunctionDeclaration => {
                Self::VisitFunctionDeclaration(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut FunctionDeclaration,
                );
            }
            AstNode::kDoWhileStatement => {
                Self::VisitDoWhileStatement(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut DoWhileStatement,
                );
            }
            AstNode::kWhileStatement => {
                Self::VisitWhileStatement(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut WhileStatement,
                );
            }
            AstNode::kForStatement => {
                Self::VisitForStatement(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut ForStatement,
                );
            }
            AstNode::kForInStatement => {
                Self::VisitForInStatement(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut ForInStatement,
                );
            }
            AstNode::kForOfStatement => {
                Self::VisitForOfStatement(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut ForOfStatement,
                );
            }
            AstNode::kBlock => {
                SourceRangeAstVisitor::VisitBlock(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
                    node as *mut Block,
                );
            }
            AstNode::kSwitchStatement => {
                SourceRangeAstVisitor::VisitSwitchStatement(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
                    node as *mut SwitchStatement,
                );
            }
            AstNode::kExpressionStatement => {
                Self::VisitExpressionStatement(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut ExpressionStatement,
                );
            }
            AstNode::kEmptyStatement => {}
            AstNode::kSloppyBlockFunctionStatement => {
                Self::VisitSloppyBlockFunctionStatement(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut SloppyBlockFunctionStatement,
                );
            }
            AstNode::kIfStatement => {
                Self::VisitIfStatement(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut IfStatement,
                );
            }
            AstNode::kContinueStatement => {
                Self::VisitContinueStatement(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut ContinueStatement,
                );
            }
            AstNode::kBreakStatement => {
                Self::VisitBreakStatement(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut BreakStatement,
                );
            }
            AstNode::kReturnStatement => {
                Self::VisitReturnStatement(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut ReturnStatement,
                );
            }
            AstNode::kWithStatement => {
                Self::VisitWithStatement(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut WithStatement,
                );
            }
            AstNode::kTryCatchStatement => {
                SourceRangeAstVisitor::VisitTryCatchStatement(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
                    node as *mut TryCatchStatement,
                );
            }
            AstNode::kTryFinallyStatement => {
                SourceRangeAstVisitor::VisitTryFinallyStatement(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
                    node as *mut TryFinallyStatement,
                );
            }
            AstNode::kDebuggerStatement => {
                Self::VisitDebuggerStatement(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut DebuggerStatement,
                );
            }
            AstNode::kInitializeClassMembersStatement => {
                Self::VisitInitializeClassMembersStatement(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut InitializeClassMembersStatement,
                );
            }
            AstNode::kInitializeClassStaticElementsStatement => {
                Self::VisitInitializeClassStaticElementsStatement(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut InitializeClassStaticElementsStatement,
                );
            }
            AstNode::kAutoAccessorGetterBody => {
                Self::VisitAutoAccessorGetterBody(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut AutoAccessorGetterBody,
                );
            }
            AstNode::kAutoAccessorSetterBody => {
                Self::VisitAutoAccessorSetterBody(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut AutoAccessorSetterBody,
                );
            }
            AstNode::kRegExpLiteral => {
                Self::VisitRegExpLiteral(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut RegExpLiteral,
                );
            }
            AstNode::kObjectLiteral => {
                Self::VisitObjectLiteral(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut ObjectLiteral,
                );
            }
            AstNode::kArrayLiteral => {
                Self::VisitArrayLiteral(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut ArrayLiteral,
                );
            }
            AstNode::kAssignment => {
                Self::VisitAssignment(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut Assignment,
                );
            }
            AstNode::kAwait => {
                Self::VisitAwait(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut Await,
                );
            }
            AstNode::kBinaryOperation => {
                Self::VisitBinaryOperation(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut BinaryOperation,
                );
            }
            AstNode::kNaryOperation => {
                Self::VisitNaryOperation(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut NaryOperation,
                );
            }
            AstNode::kCall => {
                Self::VisitCall(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut Call,
                );
            }
            AstNode::kSuperCallForwardArgs => {
                Self::VisitSuperCallForwardArgs(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut SuperCallForwardArgs,
                );
            }
            AstNode::kCallNew => {
                Self::VisitCallNew(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut CallNew,
                );
            }
            AstNode::kCallRuntime => {
                Self::VisitCallRuntime(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut CallRuntime,
                );
            }
            AstNode::kClassLiteral => {
                Self::VisitClassLiteral(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut ClassLiteral,
                );
            }
            AstNode::kCompareOperation => {
                Self::VisitCompareOperation(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut CompareOperation,
                );
            }
            AstNode::kCompoundAssignment => {
                Self::VisitCompoundAssignment(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut CompoundAssignment,
                );
            }
            AstNode::kConditionalChain => {
                Self::VisitConditionalChain(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut ConditionalChain,
                );
            }
            AstNode::kConditional => {
                Self::VisitConditional(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut Conditional,
                );
            }
            AstNode::kCountOperation => {
                Self::VisitCountOperation(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut CountOperation,
                );
            }
            AstNode::kEmptyParentheses => {
                Self::VisitEmptyParentheses(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut EmptyParentheses,
                );
            }
            AstNode::kFunctionLiteral => {
                SourceRangeAstVisitor::VisitFunctionLiteral(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
                    node as *mut FunctionLiteral,
                );
            }
            AstNode::kGetTemplateObject => {
                Self::VisitGetTemplateObject(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut GetTemplateObject,
                );
            }
            AstNode::kImportCallExpression => {
                Self::VisitImportCallExpression(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut ImportCallExpression,
                );
            }
            AstNode::kLiteral => {
                Self::VisitLiteral(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut Literal,
                );
            }
            AstNode::kNativeFunctionLiteral => {
                Self::VisitNativeFunctionLiteral(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut NativeFunctionLiteral,
                );
            }
            AstNode::kOptionalChain => {
                Self::VisitOptionalChain(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut OptionalChain,
                );
            }
            AstNode::kProperty => {
                Self::VisitProperty(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut Property,
                );
            }
            AstNode::kSpread => {
                Self::VisitSpread(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut Spread,
                );
            }
            AstNode::kSuperCallReference => {
                Self::VisitSuperCallReference(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut SuperCallReference,
                );
            }
            AstNode::kSuperPropertyReference => {
                Self::VisitSuperPropertyReference(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut SuperPropertyReference,
                );
            }
            AstNode::kTemplateLiteral => {
                Self::VisitTemplateLiteral(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut TemplateLiteral,
                );
            }
            AstNode::kThisExpression => {
                Self::VisitThisExpression(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut ThisExpression,
                );
            }
            AstNode::kThrow => {
                Self::VisitThrow(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut Throw,
                );
            }
            AstNode::kUnaryOperation => {
                Self::VisitUnaryOperation(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut UnaryOperation,
                );
            }
            AstNode::kVariableProxy => {
                Self::VisitVariableProxy(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut VariableProxy,
                );
            }
            AstNode::kYield => {
                Self::VisitYield(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    node as *mut Yield,
                );
            }
            AstNode::kYieldStar => {
                Self::VisitYieldStar(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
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

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn new(stack_limit: usize, root: *mut AstNode) -> Self {
        let mut this = Self { stack_limit_: 0, stack_overflow_: false, root_: root, depth_: 0 };
        Self::InitializeAstVisitor(&raw mut this, stack_limit);
        this
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn new(stack_limit: usize, root: *mut AstNode) -> Self {
        let mut this = Self { stack_limit_: 0, stack_overflow_: false, root_: root, depth_: 0 };
        Self::InitializeAstVisitor(&raw mut this, stack_limit);
        this
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitDeclarations(this: *mut Self, decls: *mut ThreadedListBase_Declaration_EmptyBase) {
        let range_1: *mut ThreadedListBase_Declaration_EmptyBase = decls;
        let mut begin_1 = ThreadedListBase_Declaration_EmptyBase::begin(range_1);
        let end_1 = ThreadedListBase_Declaration_EmptyBase::end(range_1);
        while !begin_1.op_eq(end_1) {
            let decl = *ThreadedListBase_Declaration_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            Self::Visit(
                AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                    as *mut Self,
                decl as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
            ThreadedListBase_Declaration_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
        }
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitDeclarations(this: *mut Self, decls: *mut ThreadedListBase_Declaration_EmptyBase) {
        let range_1: *mut ThreadedListBase_Declaration_EmptyBase = decls;
        let mut begin_1 = ThreadedListBase_Declaration_EmptyBase::begin(range_1);
        let end_1 = ThreadedListBase_Declaration_EmptyBase::end(range_1);
        while !begin_1.op_eq(end_1) {
            let decl = *ThreadedListBase_Declaration_EmptyBase_Iterator_::op_deref(&raw mut begin_1);
            Self::Visit(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                decl as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
            ThreadedListBase_Declaration_EmptyBase_Iterator_::op_inc(&raw mut begin_1);
        }
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitStatements(this: *mut Self, stmts: *const ZoneList_Statement_ptr) {
        let mut i: i32 = 0;
        while i < ZoneList_Statement_ptr::length(stmts) {
            let stmt = *ZoneList_Statement_ptr::at(stmts, i);
            Self::Visit(
                AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                    as *mut Self,
                stmt as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitStatements(this: *mut Self, stmts: *const ZoneList_Statement_ptr) {
        let mut i: i32 = 0;
        while i < ZoneList_Statement_ptr::length(stmts) {
            let stmt = *ZoneList_Statement_ptr::at(stmts, i);
            Self::Visit(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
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
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*decl).base.base,
        ) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitFunctionDeclaration(this: *mut Self, decl: *mut FunctionDeclaration) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*decl).base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            FunctionDeclaration::fun(decl) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitFunctionDeclaration(this: *mut Self, decl: *mut FunctionDeclaration) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*decl).base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            FunctionDeclaration::fun(decl) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitBlock(this: *mut Self, stmt: *mut Block) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*stmt).base.base.base,
        ) {
            return;
        }
        if !Block::scope(stmt).is_null() {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::VisitDeclarations(
                AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                    as *mut Self,
                Scope::declarations(Block::scope(stmt)),
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
        }
        Self::VisitStatements(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            Block::statements(stmt),
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitBlock(this: *mut Self, stmt: *mut Block) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*stmt).base.base.base,
        ) {
            return;
        }
        if !Block::scope(stmt).is_null() {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::VisitDeclarations(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                Scope::declarations(Block::scope(stmt)),
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
        }
        Self::VisitStatements(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            Block::statements(stmt),
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitExpressionStatement(this: *mut Self, stmt: *mut ExpressionStatement) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            (*stmt).expression() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitExpressionStatement(this: *mut Self, stmt: *mut ExpressionStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            (*stmt).expression() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitSloppyBlockFunctionStatement(this: *mut Self, stmt: *mut SloppyBlockFunctionStatement) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            SloppyBlockFunctionStatement::statement(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitSloppyBlockFunctionStatement(this: *mut Self, stmt: *mut SloppyBlockFunctionStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            SloppyBlockFunctionStatement::statement(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitIfStatement(this: *mut Self, stmt: *mut IfStatement) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            IfStatement::condition(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            IfStatement::then_statement(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            IfStatement::else_statement(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitIfStatement(this: *mut Self, stmt: *mut IfStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            IfStatement::condition(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            IfStatement::then_statement(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            IfStatement::else_statement(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn VisitContinueStatement(this: *mut Self, stmt: *mut ContinueStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*stmt).base.base.base,
        ) {}
    }

    pub unsafe fn VisitBreakStatement(this: *mut Self, stmt: *mut BreakStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*stmt).base.base.base,
        ) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitReturnStatement(this: *mut Self, stmt: *mut ReturnStatement) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*stmt).base.base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            ReturnStatement::expression(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitReturnStatement(this: *mut Self, stmt: *mut ReturnStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*stmt).base.base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            ReturnStatement::expression(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitWithStatement(this: *mut Self, stmt: *mut WithStatement) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            WithStatement::expression(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            WithStatement::statement(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitWithStatement(this: *mut Self, stmt: *mut WithStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            WithStatement::expression(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            WithStatement::statement(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitSwitchStatement(this: *mut Self, stmt: *mut SwitchStatement) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*stmt).base.base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            SwitchStatement::tag(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        let clauses = SwitchStatement::cases(stmt);
        let mut i: i32 = 0;
        while i < ZoneList_CaseClause_ptr::length(clauses) {
            let clause = *ZoneList_CaseClause_ptr::at(clauses, i);
            if !CaseClause::is_default(clause) {
                let label = CaseClause::label(clause);
                Self::Visit(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    label as *mut AstNode,
                );
                if Self::HasStackOverflow(this) {
                    return;
                }
            }
            let stmts = CaseClause::statements(clause) as *const ZoneList_Statement_ptr;
            Self::VisitStatements(
                AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                    as *mut Self,
                stmts,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitSwitchStatement(this: *mut Self, stmt: *mut SwitchStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*stmt).base.base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            SwitchStatement::tag(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        let clauses = SwitchStatement::cases(stmt);
        let mut i: i32 = 0;
        while i < ZoneList_CaseClause_ptr::length(clauses) {
            let clause = *ZoneList_CaseClause_ptr::at(clauses, i);
            if !CaseClause::is_default(clause) {
                let label = CaseClause::label(clause);
                Self::Visit(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    label as *mut AstNode,
                );
                if Self::HasStackOverflow(this) {
                    return;
                }
            }
            let stmts = CaseClause::statements(clause) as *const ZoneList_Statement_ptr;
            Self::VisitStatements(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                stmts,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitDoWhileStatement(this: *mut Self, stmt: *mut DoWhileStatement) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*stmt).base.base.base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            (*stmt).base.body() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            DoWhileStatement::cond(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitDoWhileStatement(this: *mut Self, stmt: *mut DoWhileStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*stmt).base.base.base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            (*stmt).base.body() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            DoWhileStatement::cond(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitWhileStatement(this: *mut Self, stmt: *mut WhileStatement) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*stmt).base.base.base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            WhileStatement::cond(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            (*stmt).base.body() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitWhileStatement(this: *mut Self, stmt: *mut WhileStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*stmt).base.base.base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            WhileStatement::cond(stmt) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            (*stmt).base.body() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitForStatement(this: *mut Self, stmt: *mut ForStatement) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*stmt).base.base.base.base,
        ) {
            return;
        }
        if !ForStatement::init(stmt).is_null() {
            Self::Visit(
                AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                    as *mut Self,
                ForStatement::init(stmt) as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
        }
        if !ForStatement::cond(stmt).is_null() {
            Self::Visit(
                AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                    as *mut Self,
                ForStatement::cond(stmt) as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
        }
        if !ForStatement::next(stmt).is_null() {
            Self::Visit(
                AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                    as *mut Self,
                ForStatement::next(stmt) as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            (*stmt).base.body() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitForStatement(this: *mut Self, stmt: *mut ForStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*stmt).base.base.base.base,
        ) {
            return;
        }
        if !ForStatement::init(stmt).is_null() {
            Self::Visit(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                ForStatement::init(stmt) as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
        }
        if !ForStatement::cond(stmt).is_null() {
            Self::Visit(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                ForStatement::cond(stmt) as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
        }
        if !ForStatement::next(stmt).is_null() {
            Self::Visit(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                ForStatement::next(stmt) as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            (*stmt).base.body() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitForInStatement(this: *mut Self, stmt: *mut ForInStatement) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*stmt).base.base.base.base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            ForEachStatement::each(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            ForEachStatement::subject(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            (*stmt).base.base.body() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitForInStatement(this: *mut Self, stmt: *mut ForInStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*stmt).base.base.base.base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            ForEachStatement::each(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            ForEachStatement::subject(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            (*stmt).base.base.body() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitForOfStatement(this: *mut Self, stmt: *mut ForOfStatement) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*stmt).base.base.base.base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            ForEachStatement::each(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            ForEachStatement::subject(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            (*stmt).base.base.body() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitForOfStatement(this: *mut Self, stmt: *mut ForOfStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*stmt).base.base.base.base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            ForEachStatement::each(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            ForEachStatement::subject(stmt as *const ForEachStatement) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            (*stmt).base.base.body() as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitTryCatchStatement(this: *mut Self, stmt: *mut TryCatchStatement) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*stmt).base.base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*(*stmt).base.try_block()).base.base.base,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*TryCatchStatement::catch_block(stmt)).base.base.base,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitTryCatchStatement(this: *mut Self, stmt: *mut TryCatchStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*stmt).base.base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            &raw mut (*(*stmt).base.try_block()).base.base.base,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            &raw mut (*TryCatchStatement::catch_block(stmt)).base.base.base,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitTryFinallyStatement(this: *mut Self, stmt: *mut TryFinallyStatement) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*stmt).base.base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*(*stmt).base.try_block()).base.base.base,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*TryFinallyStatement::finally_block(stmt)).base.base.base,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitTryFinallyStatement(this: *mut Self, stmt: *mut TryFinallyStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*stmt).base.base.base,
        ) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            &raw mut (*(*stmt).base.try_block()).base.base.base,
        );
        if Self::HasStackOverflow(this) {
            return;
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            &raw mut (*TryFinallyStatement::finally_block(stmt)).base.base.base,
        );
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn VisitDebuggerStatement(this: *mut Self, stmt: *mut DebuggerStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*stmt).base.base,
        ) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitFunctionLiteral(this: *mut Self, expr: *mut FunctionLiteral) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            expr as *mut AstNode,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        let scope = FunctionLiteral::scope(expr);
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::VisitDeclarations(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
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
        Self::VisitStatements(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            FunctionLiteral::body(expr),
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitFunctionLiteral(this: *mut Self, expr: *mut FunctionLiteral) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            expr as *mut AstNode,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        let scope = FunctionLiteral::scope(expr);
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::VisitDeclarations(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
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
        Self::VisitStatements(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            FunctionLiteral::body(expr),
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn VisitNativeFunctionLiteral(this: *mut Self, expr: *mut NativeFunctionLiteral) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitConditionalChain(this: *mut Self, expr: *mut ConditionalChain) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        let mut i: usize = 0;
        while i < ConditionalChain::conditional_chain_length(expr) {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                    as *mut Self,
                ConditionalChain::condition_at(expr, i) as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                    as *mut Self,
                ConditionalChain::then_expression_at(expr, i) as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            ConditionalChain::else_expression(expr) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitConditionalChain(this: *mut Self, expr: *mut ConditionalChain) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        let mut i: usize = 0;
        while i < ConditionalChain::conditional_chain_length(expr) {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                ConditionalChain::condition_at(expr, i) as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                ConditionalChain::then_expression_at(expr, i) as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            ConditionalChain::else_expression(expr) as *mut AstNode,
        );
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitConditional(this: *mut Self, expr: *mut Conditional) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            Conditional::condition(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            Conditional::then_expression(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            Conditional::else_expression(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitConditional(this: *mut Self, expr: *mut Conditional) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            Conditional::condition(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            Conditional::then_expression(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            Conditional::else_expression(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn VisitVariableProxy(this: *mut Self, expr: *mut VariableProxy) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {}
    }

    pub unsafe fn VisitLiteral(this: *mut Self, expr: *mut Literal) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {}
    }

    pub unsafe fn VisitRegExpLiteral(this: *mut Self, expr: *mut RegExpLiteral) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            &raw mut (*expr).base.base,
        ) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitObjectLiteral(this: *mut Self, expr: *mut ObjectLiteral) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        let props = ObjectLiteral::properties(expr) as *const ZoneList_ObjectLiteralProperty_ptr;
        let mut i: i32 = 0;
        while i < ZoneList_ObjectLiteralProperty_ptr::length(props) {
            let prop = *ZoneList_ObjectLiteralProperty_ptr::at(props, i);
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                    as *mut Self,
                (*prop).base.key() as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                    as *mut Self,
                (*prop).base.value() as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitObjectLiteral(this: *mut Self, expr: *mut ObjectLiteral) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        let props = ObjectLiteral::properties(expr) as *const ZoneList_ObjectLiteralProperty_ptr;
        let mut i: i32 = 0;
        while i < ZoneList_ObjectLiteralProperty_ptr::length(props) {
            let prop = *ZoneList_ObjectLiteralProperty_ptr::at(props, i);
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                (*prop).base.key() as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                (*prop).base.value() as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitArrayLiteral(this: *mut Self, expr: *mut ArrayLiteral) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        let values = ArrayLiteral::values(expr);
        let mut i: i32 = 0;
        while i < ZoneList_Expression_ptr::length(values) {
            let value = *ZoneList_Expression_ptr::at(values, i);
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                    as *mut Self,
                value as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitArrayLiteral(this: *mut Self, expr: *mut ArrayLiteral) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        let values = ArrayLiteral::values(expr);
        let mut i: i32 = 0;
        while i < ZoneList_Expression_ptr::length(values) {
            let value = *ZoneList_Expression_ptr::at(values, i);
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                value as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitAssignment(this: *mut Self, expr: *mut Assignment) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            Assignment::target(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            Assignment::value(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitAssignment(this: *mut Self, expr: *mut Assignment) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            Assignment::target(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            Assignment::value(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitCompoundAssignment(this: *mut Self, expr: *mut CompoundAssignment) {
        Self::VisitAssignment(this, expr as *mut Assignment);
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitCompoundAssignment(this: *mut Self, expr: *mut CompoundAssignment) {
        Self::VisitAssignment(this, expr as *mut Assignment);
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitYield(this: *mut Self, expr: *mut Yield) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            (*expr).base.expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitYield(this: *mut Self, expr: *mut Yield) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            (*expr).base.expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitYieldStar(this: *mut Self, expr: *mut YieldStar) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            (*expr).base.expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitYieldStar(this: *mut Self, expr: *mut YieldStar) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            (*expr).base.expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitAwait(this: *mut Self, expr: *mut Await) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            (*expr).base.expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitAwait(this: *mut Self, expr: *mut Await) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            (*expr).base.expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitThrow(this: *mut Self, expr: *mut Throw) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            (*expr).exception() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitThrow(this: *mut Self, expr: *mut Throw) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            (*expr).exception() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitOptionalChain(this: *mut Self, expr: *mut OptionalChain) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            (*expr).expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitOptionalChain(this: *mut Self, expr: *mut OptionalChain) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            (*expr).expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitProperty(this: *mut Self, expr: *mut Property) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            Property::obj(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            Property::key(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitProperty(this: *mut Self, expr: *mut Property) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            Property::obj(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            Property::key(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitCall(this: *mut Self, expr: *mut Call) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            CallBase::expression(expr as *const CallBase) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        let args = CallBase::arguments(expr as *const CallBase);
        let mut i: i32 = 0;
        while i < ZoneList_Expression_ptr::length(args) {
            let arg = *ZoneList_Expression_ptr::at(args, i);
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                    as *mut Self,
                arg as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitCall(this: *mut Self, expr: *mut Call) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            CallBase::expression(expr as *const CallBase) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        let args = CallBase::arguments(expr as *const CallBase);
        let mut i: i32 = 0;
        while i < ZoneList_Expression_ptr::length(args) {
            let arg = *ZoneList_Expression_ptr::at(args, i);
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                arg as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitCallNew(this: *mut Self, expr: *mut CallNew) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            CallBase::expression(expr as *const CallBase) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        let args = CallBase::arguments(expr as *const CallBase);
        let mut i: i32 = 0;
        while i < ZoneList_Expression_ptr::length(args) {
            let arg = *ZoneList_Expression_ptr::at(args, i);
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                    as *mut Self,
                arg as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitCallNew(this: *mut Self, expr: *mut CallNew) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            CallBase::expression(expr as *const CallBase) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        let args = CallBase::arguments(expr as *const CallBase);
        let mut i: i32 = 0;
        while i < ZoneList_Expression_ptr::length(args) {
            let arg = *ZoneList_Expression_ptr::at(args, i);
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                arg as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitCallRuntime(this: *mut Self, expr: *mut CallRuntime) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        let args = CallRuntime::arguments(expr);
        let mut i: i32 = 0;
        while i < ZoneList_Expression_ptr::length(args) {
            let arg = *ZoneList_Expression_ptr::at(args, i);
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                    as *mut Self,
                arg as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitCallRuntime(this: *mut Self, expr: *mut CallRuntime) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        let args = CallRuntime::arguments(expr);
        let mut i: i32 = 0;
        while i < ZoneList_Expression_ptr::length(args) {
            let arg = *ZoneList_Expression_ptr::at(args, i);
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                arg as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitUnaryOperation(this: *mut Self, expr: *mut UnaryOperation) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            (*expr).expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitUnaryOperation(this: *mut Self, expr: *mut UnaryOperation) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            (*expr).expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitCountOperation(this: *mut Self, expr: *mut CountOperation) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            (*expr).expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitCountOperation(this: *mut Self, expr: *mut CountOperation) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            (*expr).expression() as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitBinaryOperation(this: *mut Self, expr: *mut BinaryOperation) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            BinaryOperation::left(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            BinaryOperation::right(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitBinaryOperation(this: *mut Self, expr: *mut BinaryOperation) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            BinaryOperation::left(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            BinaryOperation::right(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitNaryOperation(this: *mut Self, expr: *mut NaryOperation) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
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
            Self::Visit(
                AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                    as *mut Self,
                NaryOperation::subsequent(expr, i) as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitNaryOperation(this: *mut Self, expr: *mut NaryOperation) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            NaryOperation::first(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        let mut i: usize = 0;
        while i < NaryOperation::subsequent_length(expr) {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                NaryOperation::subsequent(expr, i) as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitCompareOperation(this: *mut Self, expr: *mut CompareOperation) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            CompareOperation::left(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            CompareOperation::right(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitCompareOperation(this: *mut Self, expr: *mut CompareOperation) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            CompareOperation::left(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            CompareOperation::right(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn VisitThisExpression(this: *mut Self, expr: *mut ThisExpression) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {}
    }

    pub unsafe fn VisitClassLiteral(this: *mut Self, expr: *mut ClassLiteral) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            expr as *mut AstNode,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        if !ClassLiteral::extends(expr).is_null() {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                ClassLiteral::extends(expr) as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            ClassLiteral::constructor(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        if !ClassLiteral::static_initializer(expr).is_null() {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                ClassLiteral::static_initializer(expr) as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
        }
        if !ClassLiteral::instance_members_initializer_function(expr).is_null() {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                ClassLiteral::instance_members_initializer_function(expr) as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
        }
        let private_members = ClassLiteral::private_members(expr);
        let mut i: i32 = 0;
        while i < ZoneList_ClassLiteralProperty_ptr::length(private_members) {
            let prop = *ZoneList_ClassLiteralProperty_ptr::at(private_members, i);
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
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
        while i < ZoneList_ClassLiteralProperty_ptr::length(props) {
            let prop = *ZoneList_ClassLiteralProperty_ptr::at(props, i);
            if !(*(*prop).base.key()).base.IsLiteral() {
                (*this).depth_ = (*this).depth_.wrapping_add(1);
                Self::Visit(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    (*prop).base.key() as *mut AstNode,
                );
                (*this).depth_ = (*this).depth_.wrapping_sub(1);
                if Self::HasStackOverflow(this) {
                    return;
                }
            }
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                (*prop).base.value() as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
            i = i.wrapping_add(1);
        }
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitInitializeClassMembersStatement(this: *mut Self, stmt: *mut InitializeClassMembersStatement) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        let props: *mut ZoneList_ClassLiteralProperty_ptr = (*stmt).fields();
        let mut i: i32 = 0;
        while i < ZoneList_ClassLiteralProperty_ptr::length(props) {
            let prop = *ZoneList_ClassLiteralProperty_ptr::at(props, i);
            if !(*(*prop).base.key()).base.IsLiteral() {
                Self::Visit(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    (*prop).base.key() as *mut AstNode,
                );
                if Self::HasStackOverflow(this) {
                    return;
                }
            }
            Self::Visit(
                AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                    as *mut Self,
                (*prop).base.value() as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
            if ClassLiteralProperty::is_auto_accessor(prop) {
                Self::Visit(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                    ) as *mut Self,
                    AutoAccessorInfo::generated_getter(ClassLiteralProperty::auto_accessor_info(prop)) as *mut AstNode,
                );
                if Self::HasStackOverflow(this) {
                    return;
                }
                Self::Visit(
                    AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                        this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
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
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitInitializeClassMembersStatement(this: *mut Self, stmt: *mut InitializeClassMembersStatement) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        let props: *mut ZoneList_ClassLiteralProperty_ptr = (*stmt).fields();
        let mut i: i32 = 0;
        while i < ZoneList_ClassLiteralProperty_ptr::length(props) {
            let prop = *ZoneList_ClassLiteralProperty_ptr::at(props, i);
            if !(*(*prop).base.key()).base.IsLiteral() {
                Self::Visit(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    (*prop).base.key() as *mut AstNode,
                );
                if Self::HasStackOverflow(this) {
                    return;
                }
            }
            Self::Visit(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                (*prop).base.value() as *mut AstNode,
            );
            if Self::HasStackOverflow(this) {
                return;
            }
            if ClassLiteralProperty::is_auto_accessor(prop) {
                Self::Visit(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    AutoAccessorInfo::generated_getter(ClassLiteralProperty::auto_accessor_info(prop)) as *mut AstNode,
                );
                if Self::HasStackOverflow(this) {
                    return;
                }
                Self::Visit(
                    AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                    AutoAccessorInfo::generated_setter(ClassLiteralProperty::auto_accessor_info(prop)) as *mut AstNode,
                );
                if Self::HasStackOverflow(this) {
                    return;
                }
            }
            i = i.wrapping_add(1);
        }
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitInitializeClassStaticElementsStatement(
        this: *mut Self,
        stmt: *mut InitializeClassStaticElementsStatement,
    ) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        let elements: *mut ZoneList_ClassLiteralStaticElement_ptr = (*stmt).elements();
        let mut i: i32 = 0;
        while i < ZoneList_ClassLiteralStaticElement_ptr::length(elements) {
            let element = *ZoneList_ClassLiteralStaticElement_ptr::at(elements, i);
            match (*element).kind() {
                ClassLiteralStaticElement::PROPERTY => {
                    let prop: *mut ClassLiteralProperty = (*element).property();
                    if !(*(*prop).base.key()).base.IsLiteral() {
                        Self::Visit(
                            AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                                this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                            ) as *mut Self,
                            (*prop).base.key() as *mut AstNode,
                        );
                        if Self::HasStackOverflow(this) {
                            return;
                        }
                    }
                    Self::Visit(
                        AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                            this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                        ) as *mut Self,
                        (*prop).base.value() as *mut AstNode,
                    );
                    if Self::HasStackOverflow(this) {
                        return;
                    }
                    if ClassLiteralProperty::is_auto_accessor(prop) {
                        Self::Visit(
                            AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                                this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
                            ) as *mut Self,
                            AutoAccessorInfo::generated_getter(ClassLiteralProperty::auto_accessor_info(prop))
                                as *mut AstNode,
                        );
                        if Self::HasStackOverflow(this) {
                            return;
                        }
                        Self::Visit(
                            AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                                this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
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
                    Self::Visit(
                        AstVisitor_AstFunctionLiteralIdReindexer::impl_(
                            this as *mut AstVisitor_AstFunctionLiteralIdReindexer,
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
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitInitializeClassStaticElementsStatement(
        this: *mut Self,
        stmt: *mut InitializeClassStaticElementsStatement,
    ) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*stmt).base.base,
        ) {
            return;
        }
        let elements: *mut ZoneList_ClassLiteralStaticElement_ptr = (*stmt).elements();
        let mut i: i32 = 0;
        while i < ZoneList_ClassLiteralStaticElement_ptr::length(elements) {
            let element = *ZoneList_ClassLiteralStaticElement_ptr::at(elements, i);
            match (*element).kind() {
                ClassLiteralStaticElement::PROPERTY => {
                    let prop: *mut ClassLiteralProperty = (*element).property();
                    if !(*(*prop).base.key()).base.IsLiteral() {
                        Self::Visit(
                            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor)
                                as *mut Self,
                            (*prop).base.key() as *mut AstNode,
                        );
                        if Self::HasStackOverflow(this) {
                            return;
                        }
                    }
                    Self::Visit(
                        AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor)
                            as *mut Self,
                        (*prop).base.value() as *mut AstNode,
                    );
                    if Self::HasStackOverflow(this) {
                        return;
                    }
                    if ClassLiteralProperty::is_auto_accessor(prop) {
                        Self::Visit(
                            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor)
                                as *mut Self,
                            AutoAccessorInfo::generated_getter(ClassLiteralProperty::auto_accessor_info(prop))
                                as *mut AstNode,
                        );
                        if Self::HasStackOverflow(this) {
                            return;
                        }
                        Self::Visit(
                            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor)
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
                    Self::Visit(
                        AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor)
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
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*stmt).base.base,
        ) {}
    }

    pub unsafe fn VisitAutoAccessorSetterBody(this: *mut Self, stmt: *mut AutoAccessorSetterBody) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*stmt).base.base,
        ) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitSpread(this: *mut Self, expr: *mut Spread) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            Spread::expression(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitSpread(this: *mut Self, expr: *mut Spread) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            Spread::expression(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }

    pub unsafe fn VisitEmptyParentheses(this: *mut Self, expr: *mut EmptyParentheses) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {}
    }

    pub unsafe fn VisitGetTemplateObject(this: *mut Self, expr: *mut GetTemplateObject) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitTemplateLiteral(this: *mut Self, expr: *mut TemplateLiteral) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        let range_1: *const ZoneList_Expression_ptr = TemplateLiteral::substitutions(expr);
        for sub in rt::values(ZoneList_Expression_ptr::begin(range_1), ZoneList_Expression_ptr::end(range_1)) {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                    as *mut Self,
                sub as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
        }
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitTemplateLiteral(this: *mut Self, expr: *mut TemplateLiteral) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        let range_1: *const ZoneList_Expression_ptr = TemplateLiteral::substitutions(expr);
        for sub in rt::values(ZoneList_Expression_ptr::begin(range_1), ZoneList_Expression_ptr::end(range_1)) {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                sub as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {
                return;
            }
        }
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitImportCallExpression(this: *mut Self, expr: *mut ImportCallExpression) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            ImportCallExpression::specifier(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        if !ImportCallExpression::import_options(expr).is_null() {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                    as *mut Self,
                ImportCallExpression::import_options(expr) as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {}
        }
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitImportCallExpression(this: *mut Self, expr: *mut ImportCallExpression) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            ImportCallExpression::specifier(expr) as *mut AstNode,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        if !ImportCallExpression::import_options(expr).is_null() {
            (*this).depth_ = (*this).depth_.wrapping_add(1);
            Self::Visit(
                AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
                ImportCallExpression::import_options(expr) as *mut AstNode,
            );
            (*this).depth_ = (*this).depth_.wrapping_sub(1);
            if Self::HasStackOverflow(this) {}
        }
    }

    pub unsafe fn VisitSuperPropertyReference(this: *mut Self, expr: *mut SuperPropertyReference) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitSuperCallReference(this: *mut Self, expr: *mut SuperCallReference) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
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
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitSuperCallReference(this: *mut Self, expr: *mut SuperCallReference) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::VisitVariableProxy(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            SuperCallReference::new_target_var(expr),
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::VisitVariableProxy(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            SuperCallReference::this_function_var(expr),
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_AstFunctionLiteralIdReindexer {
    pub unsafe fn VisitSuperCallForwardArgs(this: *mut Self, expr: *mut SuperCallForwardArgs) {
        if !Self::VisitNode(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_AstFunctionLiteralIdReindexer::impl_(this as *mut AstVisitor_AstFunctionLiteralIdReindexer)
                as *mut Self,
            &raw mut (*(*expr).expression()).base.base,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

impl AstTraversalVisitor_SourceRangeAstVisitor {
    pub unsafe fn VisitSuperCallForwardArgs(this: *mut Self, expr: *mut SuperCallForwardArgs) {
        if !SourceRangeAstVisitor::VisitNode(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor),
            &raw mut (*expr).base.base,
        ) {
            return;
        }
        if !Self::VisitExpression(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            expr as *mut Expression,
        ) {
            return;
        }
        (*this).depth_ = (*this).depth_.wrapping_add(1);
        Self::Visit(
            AstVisitor_SourceRangeAstVisitor::impl_(this as *mut AstVisitor_SourceRangeAstVisitor) as *mut Self,
            &raw mut (*(*expr).expression()).base.base,
        );
        (*this).depth_ = (*this).depth_.wrapping_sub(1);
        if Self::HasStackOverflow(this) {}
    }
}

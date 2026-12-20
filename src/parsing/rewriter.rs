// Copyright 2011 the V8 project authors. All rights reserved.
// Copyright 2012 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From src/parsing/rewriter.cc, src/parsing/rewriter.h

use crate::lib::__optional::nullopt_t::nullopt;
use crate::lib::__optional::optional::__Cr_optional_15d95;
use crate::src::ast::ast::{
    ArrayLiteral, Assignment, AstNode, AstNodeFactory, AstVisitor, AutoAccessorGetterBody, AutoAccessorSetterBody,
    Await, BinaryOperation, Block, BreakStatement, Call, CallNew, CallRuntime, CaseClause, ClassLiteral,
    CompareOperation, CompoundAssignment, Conditional, ConditionalChain, ContinueStatement, CountOperation,
    DebuggerStatement, DoWhileStatement, EmptyParentheses, EmptyStatement, Expression, ExpressionStatement,
    ForInStatement, ForOfStatement, ForStatement, FunctionDeclaration, FunctionLiteral, GetTemplateObject, IfStatement,
    ImportCallExpression, InitializeClassMembersStatement, InitializeClassStaticElementsStatement, IterationStatement,
    Literal, NaryOperation, NativeFunctionLiteral, ObjectLiteral, OptionalChain, Property, RegExpLiteral,
    ReturnStatement, SloppyBlockFunctionStatement, Spread, Statement, SuperCallForwardArgs, SuperCallReference,
    SuperPropertyReference, SwitchStatement, TemplateLiteral, ThisExpression, Throw, TryCatchStatement,
    TryFinallyStatement, TryStatement, UnaryOperation, VariableDeclaration, VariableProxy, WhileStatement,
    WithStatement, Yield, YieldStar,
};
use crate::src::ast::ast_value_factory::AstValueFactory;
use crate::src::ast::scopes::{DeclarationScope, Scope};
use crate::src::ast::variables::Variable;
use crate::src::base::logging::V8_Fatal;
use crate::src::common::globals::kNoSourcePosition;
use crate::src::parsing::parse_info::ParseInfo;
use crate::src::parsing::token::Token;
use crate::src::utils::utils::GetCurrentStackPosition;
use crate::src::zone::zone::Zone;
use crate::src::zone::zone_list::ZoneList;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Processor {
    pub result_: *mut Variable,
    /// When visiting a node, we "return" a replacement for that node in
    /// [replacement_].  In many cases this will just be the original node.
    pub replacement_: *mut Statement,
    pub zone_: *mut Zone,
    pub closure_scope_: *mut DeclarationScope,
    pub factory_: AstNodeFactory,
    pub stack_limit_: usize,
    pub stack_overflow_: bool,
    /// We are not tracking result usage via the result_'s use
    /// counts (we leave the accurate computation to the
    /// usage analyzer). Instead we simple remember if
    /// there was ever an assignment to result_.
    pub result_assigned_: bool,
    /// To avoid storing to .result all the time, we eliminate some of
    /// the stores by keeping track of whether or not we're sure .result
    /// will be overwritten anyway. This is a bit more tricky than what I
    /// was hoping for.
    pub is_set_: bool,
    pub breakable_: bool,
}

impl Processor {
    #[inline]
    pub unsafe fn ctor(
        this: *mut Self,
        stack_limit: usize,
        closure_scope: *mut DeclarationScope,
        result: *mut Variable,
        ast_value_factory: *mut AstValueFactory,
        zone: *mut Zone,
    ) {
        (*this).result_ = result;
        (*this).replacement_ = std::ptr::null_mut::<Statement>();
        (*this).zone_ = zone;
        (*this).closure_scope_ = closure_scope;
        (*this).factory_ = AstNodeFactory::new(ast_value_factory, zone);
        (*this).result_assigned_ = false;
        (*this).is_set_ = false;
        (*this).breakable_ = false;
        Self::InitializeAstVisitor(this, stack_limit);
    }

    #[inline]
    pub unsafe fn result_assigned(this: *const Self) -> bool { (*this).result_assigned_ }

    #[inline]
    pub unsafe fn zone(this: *mut Self) -> *mut Zone { (*this).zone_ }

    #[inline]
    pub unsafe fn closure_scope(this: *mut Self) -> *mut DeclarationScope { (*this).closure_scope_ }

    #[inline]
    pub unsafe fn factory(this: *mut Self) -> *mut AstNodeFactory { &raw mut (*this).factory_ }

    /// Returns ".result = value"
    #[inline]
    pub unsafe fn SetResult(this: *mut Self, value: *mut Expression) -> *mut Expression {
        (*this).result_assigned_ = true;
        let result_proxy = AstNodeFactory::NewVariableProxy(Self::factory(this), (*this).result_, kNoSourcePosition);
        AstNodeFactory::NewAssignment(
            Self::factory(this),
            Token::kAssign,
            result_proxy as *mut Expression,
            value,
            kNoSourcePosition,
        ) as *mut Expression
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Processor_BreakableScope {
    pub processor_: *mut Processor,
    pub previous_: bool,
}

impl rt::Destroy for Processor_BreakableScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Processor_BreakableScope) { Processor_BreakableScope::dtor(this) }
}

impl Processor_BreakableScope {
    #[inline]
    pub unsafe fn new(processor: *mut Processor, breakable: bool) -> Self {
        let this = Self { processor_: processor, previous_: (*processor).breakable_ };
        (*processor).breakable_ = (*processor).breakable_ || breakable;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { (*(*this).processor_).breakable_ = (*this).previous_; }
}

impl Processor {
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
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut VariableDeclaration,
                );
            }
            AstNode::kFunctionDeclaration => {
                Self::VisitFunctionDeclaration(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut FunctionDeclaration,
                );
            }
            AstNode::kDoWhileStatement => {
                Self::VisitDoWhileStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut DoWhileStatement,
                );
            }
            AstNode::kWhileStatement => {
                Self::VisitWhileStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut WhileStatement,
                );
            }
            AstNode::kForStatement => {
                Self::VisitForStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ForStatement,
                );
            }
            AstNode::kForInStatement => {
                Self::VisitForInStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ForInStatement,
                );
            }
            AstNode::kForOfStatement => {
                Self::VisitForOfStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ForOfStatement,
                );
            }
            AstNode::kBlock => {
                Self::VisitBlock(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Block);
            }
            AstNode::kSwitchStatement => {
                Self::VisitSwitchStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut SwitchStatement,
                );
            }
            AstNode::kExpressionStatement => {
                Self::VisitExpressionStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ExpressionStatement,
                );
            }
            AstNode::kEmptyStatement => {
                Self::VisitEmptyStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut EmptyStatement,
                );
            }
            AstNode::kSloppyBlockFunctionStatement => {
                Self::VisitSloppyBlockFunctionStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut SloppyBlockFunctionStatement,
                );
            }
            AstNode::kIfStatement => {
                Self::VisitIfStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut IfStatement,
                );
            }
            AstNode::kContinueStatement => {
                Self::VisitContinueStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ContinueStatement,
                );
            }
            AstNode::kBreakStatement => {
                Self::VisitBreakStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut BreakStatement,
                );
            }
            AstNode::kReturnStatement => {
                Self::VisitReturnStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ReturnStatement,
                );
            }
            AstNode::kWithStatement => {
                Self::VisitWithStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut WithStatement,
                );
            }
            AstNode::kTryCatchStatement => {
                Self::VisitTryCatchStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut TryCatchStatement,
                );
            }
            AstNode::kTryFinallyStatement => {
                Self::VisitTryFinallyStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut TryFinallyStatement,
                );
            }
            AstNode::kDebuggerStatement => {
                Self::VisitDebuggerStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut DebuggerStatement,
                );
            }
            AstNode::kInitializeClassMembersStatement => {
                Self::VisitInitializeClassMembersStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut InitializeClassMembersStatement,
                );
            }
            AstNode::kInitializeClassStaticElementsStatement => {
                Self::VisitInitializeClassStaticElementsStatement(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut InitializeClassStaticElementsStatement,
                );
            }
            AstNode::kAutoAccessorGetterBody => {
                Self::VisitAutoAccessorGetterBody(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut AutoAccessorGetterBody,
                );
            }
            AstNode::kAutoAccessorSetterBody => {
                Self::VisitAutoAccessorSetterBody(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut AutoAccessorSetterBody,
                );
            }
            AstNode::kRegExpLiteral => {
                Self::VisitRegExpLiteral(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut RegExpLiteral,
                );
            }
            AstNode::kObjectLiteral => {
                Self::VisitObjectLiteral(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ObjectLiteral,
                );
            }
            AstNode::kArrayLiteral => {
                Self::VisitArrayLiteral(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ArrayLiteral,
                );
            }
            AstNode::kAssignment => {
                Self::VisitAssignment(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut Assignment,
                );
            }
            AstNode::kAwait => {
                Self::VisitAwait(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Await);
            }
            AstNode::kBinaryOperation => {
                Self::VisitBinaryOperation(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut BinaryOperation,
                );
            }
            AstNode::kNaryOperation => {
                Self::VisitNaryOperation(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut NaryOperation,
                );
            }
            AstNode::kCall => {
                Self::VisitCall(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Call);
            }
            AstNode::kSuperCallForwardArgs => {
                Self::VisitSuperCallForwardArgs(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut SuperCallForwardArgs,
                );
            }
            AstNode::kCallNew => {
                Self::VisitCallNew(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut CallNew);
            }
            AstNode::kCallRuntime => {
                Self::VisitCallRuntime(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut CallRuntime,
                );
            }
            AstNode::kClassLiteral => {
                Self::VisitClassLiteral(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ClassLiteral,
                );
            }
            AstNode::kCompareOperation => {
                Self::VisitCompareOperation(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut CompareOperation,
                );
            }
            AstNode::kCompoundAssignment => {
                Self::VisitCompoundAssignment(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut CompoundAssignment,
                );
            }
            AstNode::kConditionalChain => {
                Self::VisitConditionalChain(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ConditionalChain,
                );
            }
            AstNode::kConditional => {
                Self::VisitConditional(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut Conditional,
                );
            }
            AstNode::kCountOperation => {
                Self::VisitCountOperation(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut CountOperation,
                );
            }
            AstNode::kEmptyParentheses => {
                Self::VisitEmptyParentheses(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut EmptyParentheses,
                );
            }
            AstNode::kFunctionLiteral => {
                Self::VisitFunctionLiteral(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut FunctionLiteral,
                );
            }
            AstNode::kGetTemplateObject => {
                Self::VisitGetTemplateObject(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut GetTemplateObject,
                );
            }
            AstNode::kImportCallExpression => {
                Self::VisitImportCallExpression(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ImportCallExpression,
                );
            }
            AstNode::kLiteral => {
                Self::VisitLiteral(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Literal);
            }
            AstNode::kNativeFunctionLiteral => {
                Self::VisitNativeFunctionLiteral(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut NativeFunctionLiteral,
                );
            }
            AstNode::kOptionalChain => {
                Self::VisitOptionalChain(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut OptionalChain,
                );
            }
            AstNode::kProperty => {
                Self::VisitProperty(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Property);
            }
            AstNode::kSpread => {
                Self::VisitSpread(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Spread);
            }
            AstNode::kSuperCallReference => {
                Self::VisitSuperCallReference(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut SuperCallReference,
                );
            }
            AstNode::kSuperPropertyReference => {
                Self::VisitSuperPropertyReference(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut SuperPropertyReference,
                );
            }
            AstNode::kTemplateLiteral => {
                Self::VisitTemplateLiteral(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut TemplateLiteral,
                );
            }
            AstNode::kThisExpression => {
                Self::VisitThisExpression(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut ThisExpression,
                );
            }
            AstNode::kThrow => {
                Self::VisitThrow(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Throw);
            }
            AstNode::kUnaryOperation => {
                Self::VisitUnaryOperation(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut UnaryOperation,
                );
            }
            AstNode::kVariableProxy => {
                Self::VisitVariableProxy(
                    AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>),
                    node as *mut VariableProxy,
                );
            }
            AstNode::kYield => {
                Self::VisitYield(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut Yield);
            }
            AstNode::kYieldStar => {
                Self::VisitYieldStar(AstVisitor::<Self>::impl_(this as *mut AstVisitor<Self>), node as *mut YieldStar);
            }
            AstNode::kFailureExpression => {
                rt::fatal!(V8_Fatal, c"unreachable code");
            }
            _ => {}
        }
    }

    /// Inserts '.result = undefined' in front of the given statement.
    pub unsafe fn AssignUndefinedBefore(this: *mut Self, s: *mut Statement) -> *mut Statement {
        let undef = AstNodeFactory::NewUndefinedLiteral(Self::factory(this), kNoSourcePosition) as *mut Expression;
        let assignment = Self::SetResult(this, undef);
        let b = AstNodeFactory::NewBlock(Self::factory(this), 2, false);
        ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
            Block::statements(b),
            AstNodeFactory::NewExpressionStatement(Self::factory(this), assignment, kNoSourcePosition)
                as *mut Statement,
            Self::zone(this),
        );
        ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(Block::statements(b), s, Self::zone(this));
        &raw mut (*b).base.base
    }

    pub unsafe fn Process(this: *mut Self, statements: *mut ZoneList<*mut Statement>) {
        // If we're in a breakable scope (named block, iteration, or switch), we walk
        // all statements. The last value producing statement before the break needs
        // to assign to .result. If we're not in a breakable scope, only the last
        // value producing statement in the block assigns to .result, so we can stop
        // early.
        let mut i = ZoneList::<*mut Statement>::length(statements).wrapping_sub(1);
        while i >= 0 && ((*this).breakable_ || !(*this).is_set_) {
            Self::Visit(this, *ZoneList::<*mut Statement>::at(statements, i) as *mut AstNode);
            if Self::CheckStackOverflow(this) {
                return;
            }
            ZoneList::<*mut Statement>::Set(statements, i, (*this).replacement_);
            i = i.wrapping_sub(1);
        }
    }

    pub unsafe fn VisitBlock(this: *mut Self, node: *mut Block) {
        // An initializer block is the rewritten form of a variable declaration
        // with initialization expressions. The initializer block contains the
        // list of assignments corresponding to the initialization expressions.
        // While unclear from the spec (ECMA-262, 3rd., 12.2), the value of
        // a variable declaration with initialization expression is 'undefined'
        // with some JS VMs: For instance, using smjs, print(eval('var x = 7'))
        // returns 'undefined'. To obtain the same behavior with v8, we need
        // to prevent rewriting in that case.
        if !Block::ignore_completion_value(node) {
            let _scope = rt::scoped(Processor_BreakableScope::new(this, Block::is_breakable(node)));
            Self::Process(this, Block::statements(node));
            if Self::CheckStackOverflow(this) {
                return;
            }
        }
        (*this).replacement_ = &raw mut (*node).base.base;
    }

    pub unsafe fn VisitExpressionStatement(this: *mut Self, node: *mut ExpressionStatement) {
        // Rewrite : <x>; -> .result = <x>;
        if !(*this).is_set_ {
            ExpressionStatement::set_expression(node, Self::SetResult(this, (*node).expression()));
            (*this).is_set_ = true;
        }
        (*this).replacement_ = node as *mut Statement;
    }

    pub unsafe fn VisitIfStatement(this: *mut Self, node: *mut IfStatement) {
        // Rewrite both branches.
        let set_after = (*this).is_set_;
        Self::Visit(this, IfStatement::then_statement(node) as *mut AstNode);
        if Self::CheckStackOverflow(this) {
            return;
        }
        IfStatement::set_then_statement(node, (*this).replacement_);
        let set_in_then = (*this).is_set_;
        (*this).is_set_ = set_after;
        Self::Visit(this, IfStatement::else_statement(node) as *mut AstNode);
        if Self::CheckStackOverflow(this) {
            return;
        }
        IfStatement::set_else_statement(node, (*this).replacement_);
        (*this).replacement_ = if set_in_then && (*this).is_set_ {
            node as *mut Statement
        } else {
            Self::AssignUndefinedBefore(this, node as *mut Statement)
        };
        (*this).is_set_ = true;
    }

    pub unsafe fn VisitIterationStatement(this: *mut Self, node: *mut IterationStatement) {
        // The statement may have to produce a value, so always assign undefined
        // before.
        // TODO(verwaest): Omit it if we know that there's no break/continue leaving
        // it early.
        let _scope = rt::scoped(Processor_BreakableScope::new(this, true));
        Self::Visit(this, (*node).body() as *mut AstNode);
        if Self::CheckStackOverflow(this) {
            return;
        }
        IterationStatement::set_body(node, (*this).replacement_);
        (*this).replacement_ = Self::AssignUndefinedBefore(this, &raw mut (*node).base.base);
        (*this).is_set_ = true;
    }

    pub unsafe fn VisitDoWhileStatement(this: *mut Self, node: *mut DoWhileStatement) {
        Self::VisitIterationStatement(this, node as *mut IterationStatement);
    }

    pub unsafe fn VisitWhileStatement(this: *mut Self, node: *mut WhileStatement) {
        Self::VisitIterationStatement(this, node as *mut IterationStatement);
    }

    pub unsafe fn VisitForStatement(this: *mut Self, node: *mut ForStatement) {
        Self::VisitIterationStatement(this, node as *mut IterationStatement);
    }

    pub unsafe fn VisitForInStatement(this: *mut Self, node: *mut ForInStatement) {
        Self::VisitIterationStatement(this, &raw mut (*node).base.base);
    }

    pub unsafe fn VisitForOfStatement(this: *mut Self, node: *mut ForOfStatement) {
        Self::VisitIterationStatement(this, &raw mut (*node).base.base);
    }

    pub unsafe fn VisitTryCatchStatement(this: *mut Self, node: *mut TryCatchStatement) {
        // Rewrite both try and catch block.
        let set_after = (*this).is_set_;
        Self::Visit(this, &raw mut (*(*node).base.try_block()).base.base.base);
        if Self::CheckStackOverflow(this) {
            return;
        }
        TryStatement::set_try_block(node as *mut TryStatement, (*this).replacement_ as *mut Block);
        let set_in_try = (*this).is_set_;
        (*this).is_set_ = set_after;
        Self::Visit(this, &raw mut (*TryCatchStatement::catch_block(node)).base.base.base);
        if Self::CheckStackOverflow(this) {
            return;
        }
        TryCatchStatement::set_catch_block(node, (*this).replacement_ as *mut Block);
        if !(*this).is_set_ {
            let undef = AstNodeFactory::NewUndefinedLiteral(Self::factory(this), kNoSourcePosition) as *mut Expression;
            let assignment = Self::SetResult(this, undef);
            ZoneList::<*mut Statement>::InsertAt(
                Block::statements(TryCatchStatement::catch_block(node)),
                0,
                &(AstNodeFactory::NewExpressionStatement(Self::factory(this), assignment, kNoSourcePosition)
                    as *mut Statement),
                Self::zone(this),
            );
        }
        (*this).replacement_ = if set_in_try {
            &raw mut (*node).base.base
        } else {
            Self::AssignUndefinedBefore(this, &raw mut (*node).base.base)
        };
        (*this).is_set_ = true;
    }

    pub unsafe fn VisitTryFinallyStatement(this: *mut Self, node: *mut TryFinallyStatement) {
        // Only rewrite finally if it could contain 'break' or 'continue'. Always
        // rewrite try.
        if (*this).breakable_ {
            // Only set result before a 'break' or 'continue'.
            (*this).is_set_ = true;
            Self::Visit(this, &raw mut (*TryFinallyStatement::finally_block(node)).base.base.base);
            if Self::CheckStackOverflow(this) {
                return;
            }
            TryFinallyStatement::set_finally_block(node, AstNode::AsBlock((*this).replacement_ as *mut AstNode));
            rt::check!(!Self::closure_scope(this).is_null(), V8_Fatal, c"(closure_scope()) != nullptr");
            if !(*this).is_set_ {
                // If is_set_ is false, it means the finally block has a 'break' or a
                // 'continue' and was not preceded by a statement that assigned to
                // .result. Try-finally statements return the abrupt completions from the
                // finally block, meaning this case should get an undefined.
                let undef =
                    AstNodeFactory::NewUndefinedLiteral(Self::factory(this), kNoSourcePosition) as *mut Expression;
                let assignment = Self::SetResult(this, undef);
                ZoneList::<*mut Statement>::InsertAt(
                    Block::statements(TryFinallyStatement::finally_block(node)),
                    0,
                    &(AstNodeFactory::NewExpressionStatement(Self::factory(this), assignment, kNoSourcePosition)
                        as *mut Statement),
                    Self::zone(this),
                );
            }
            // Save .result value at the beginning of the finally block and restore it
            // at the end again: ".backup = .result; ...; .result = .backup". This is
            // necessary because the finally block does not contribute to the completion
            // value on normal completion (even if it contained a labeled break whose
            // target is inside the finally block).
            let backup = Scope::NewTemporary(
                Self::closure_scope(this) as *mut Scope,
                AstValueFactory::dot_result_string(AstNodeFactory::ast_value_factory(Self::factory(this))),
            );
            let backup_proxy =
                AstNodeFactory::NewVariableProxy(Self::factory(this), backup, kNoSourcePosition) as *mut Expression;
            let result_proxy = AstNodeFactory::NewVariableProxy(Self::factory(this), (*this).result_, kNoSourcePosition)
                as *mut Expression;
            let save = AstNodeFactory::NewAssignment(
                Self::factory(this),
                Token::kAssign,
                backup_proxy,
                result_proxy,
                kNoSourcePosition,
            ) as *mut Expression;
            let restore = AstNodeFactory::NewAssignment(
                Self::factory(this),
                Token::kAssign,
                result_proxy,
                backup_proxy,
                kNoSourcePosition,
            ) as *mut Expression;
            ZoneList::<*mut Statement>::InsertAt(
                Block::statements(TryFinallyStatement::finally_block(node)),
                0,
                &(AstNodeFactory::NewExpressionStatement(Self::factory(this), save, kNoSourcePosition)
                    as *mut Statement),
                Self::zone(this),
            );
            ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
                Block::statements(TryFinallyStatement::finally_block(node)),
                AstNodeFactory::NewExpressionStatement(Self::factory(this), restore, kNoSourcePosition)
                    as *mut Statement,
                Self::zone(this),
            );
            // We can't tell whether the finally-block is guaranteed to set .result, so
            // reset is_set_ before visiting the try-block.
            (*this).is_set_ = false;
        }
        Self::Visit(this, &raw mut (*(*node).base.try_block()).base.base.base);
        if Self::CheckStackOverflow(this) {
            return;
        }
        TryStatement::set_try_block(node as *mut TryStatement, AstNode::AsBlock((*this).replacement_ as *mut AstNode));
        (*this).replacement_ = if (*this).is_set_ {
            &raw mut (*node).base.base
        } else {
            Self::AssignUndefinedBefore(this, &raw mut (*node).base.base)
        };
        (*this).is_set_ = true;
    }

    pub unsafe fn VisitSwitchStatement(this: *mut Self, node: *mut SwitchStatement) {
        // The statement may have to produce a value, so always assign undefined
        // before.
        // TODO(verwaest): Omit it if we know that there's no break/continue leaving
        // it early.
        let _scope = rt::scoped(Processor_BreakableScope::new(this, true));
        // Rewrite statements in all case clauses.
        let clauses = SwitchStatement::cases(node);
        let mut i = ZoneList::<*mut CaseClause>::length(clauses).wrapping_sub(1);
        while i >= 0 {
            let clause = *ZoneList::<*mut CaseClause>::at(clauses, i);
            Self::Process(this, CaseClause::statements(clause));
            if Self::CheckStackOverflow(this) {
                return;
            }
            i = i.wrapping_sub(1);
        }
        (*this).replacement_ = Self::AssignUndefinedBefore(this, &raw mut (*node).base.base);
        (*this).is_set_ = true;
    }

    pub unsafe fn VisitContinueStatement(this: *mut Self, node: *mut ContinueStatement) {
        (*this).is_set_ = false;
        (*this).replacement_ = &raw mut (*node).base.base;
    }

    pub unsafe fn VisitBreakStatement(this: *mut Self, node: *mut BreakStatement) {
        (*this).is_set_ = false;
        (*this).replacement_ = &raw mut (*node).base.base;
    }

    pub unsafe fn VisitWithStatement(this: *mut Self, node: *mut WithStatement) {
        Self::Visit(this, WithStatement::statement(node) as *mut AstNode);
        if Self::CheckStackOverflow(this) {
            return;
        }
        WithStatement::set_statement(node, (*this).replacement_);
        (*this).replacement_ = if (*this).is_set_ {
            node as *mut Statement
        } else {
            Self::AssignUndefinedBefore(this, node as *mut Statement)
        };
        (*this).is_set_ = true;
    }

    pub unsafe fn VisitSloppyBlockFunctionStatement(this: *mut Self, node: *mut SloppyBlockFunctionStatement) {
        (*this).replacement_ = node as *mut Statement;
    }

    pub unsafe fn VisitEmptyStatement(this: *mut Self, node: *mut EmptyStatement) {
        (*this).replacement_ = node as *mut Statement;
    }

    pub unsafe fn VisitReturnStatement(this: *mut Self, node: *mut ReturnStatement) {
        (*this).is_set_ = true;
        (*this).replacement_ = &raw mut (*node).base.base;
    }

    pub unsafe fn VisitDebuggerStatement(this: *mut Self, node: *mut DebuggerStatement) {
        (*this).replacement_ = node as *mut Statement;
    }

    pub unsafe fn VisitInitializeClassMembersStatement(this: *mut Self, node: *mut InitializeClassMembersStatement) {
        (*this).replacement_ = node as *mut Statement;
    }

    pub unsafe fn VisitInitializeClassStaticElementsStatement(
        this: *mut Self,
        node: *mut InitializeClassStaticElementsStatement,
    ) {
        (*this).replacement_ = node as *mut Statement;
    }

    pub unsafe fn VisitAutoAccessorGetterBody(this: *mut Self, node: *mut AutoAccessorGetterBody) {
        (*this).replacement_ = node as *mut Statement;
    }

    pub unsafe fn VisitAutoAccessorSetterBody(this: *mut Self, node: *mut AutoAccessorSetterBody) {
        (*this).replacement_ = node as *mut Statement;
    }

    pub unsafe fn VisitArrayLiteral(this: *mut Self, expr: *mut ArrayLiteral) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitAssignment(this: *mut Self, expr: *mut Assignment) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitAwait(this: *mut Self, expr: *mut Await) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitBinaryOperation(this: *mut Self, expr: *mut BinaryOperation) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitCall(this: *mut Self, expr: *mut Call) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitCallNew(this: *mut Self, expr: *mut CallNew) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitCallRuntime(this: *mut Self, expr: *mut CallRuntime) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitClassLiteral(this: *mut Self, expr: *mut ClassLiteral) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitCompareOperation(this: *mut Self, expr: *mut CompareOperation) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitCompoundAssignment(this: *mut Self, expr: *mut CompoundAssignment) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitConditional(this: *mut Self, expr: *mut Conditional) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitConditionalChain(this: *mut Self, expr: *mut ConditionalChain) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitCountOperation(this: *mut Self, expr: *mut CountOperation) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitEmptyParentheses(this: *mut Self, expr: *mut EmptyParentheses) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitFunctionLiteral(this: *mut Self, expr: *mut FunctionLiteral) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitGetTemplateObject(this: *mut Self, expr: *mut GetTemplateObject) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitImportCallExpression(this: *mut Self, expr: *mut ImportCallExpression) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitLiteral(this: *mut Self, expr: *mut Literal) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitNaryOperation(this: *mut Self, expr: *mut NaryOperation) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitNativeFunctionLiteral(this: *mut Self, expr: *mut NativeFunctionLiteral) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitObjectLiteral(this: *mut Self, expr: *mut ObjectLiteral) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitOptionalChain(this: *mut Self, expr: *mut OptionalChain) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitProperty(this: *mut Self, expr: *mut Property) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitRegExpLiteral(this: *mut Self, expr: *mut RegExpLiteral) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitSpread(this: *mut Self, expr: *mut Spread) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitSuperCallForwardArgs(this: *mut Self, expr: *mut SuperCallForwardArgs) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitSuperCallReference(this: *mut Self, expr: *mut SuperCallReference) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitSuperPropertyReference(this: *mut Self, expr: *mut SuperPropertyReference) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitTemplateLiteral(this: *mut Self, expr: *mut TemplateLiteral) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitThisExpression(this: *mut Self, expr: *mut ThisExpression) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitThrow(this: *mut Self, expr: *mut Throw) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitUnaryOperation(this: *mut Self, expr: *mut UnaryOperation) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitVariableProxy(this: *mut Self, expr: *mut VariableProxy) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitYield(this: *mut Self, expr: *mut Yield) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitYieldStar(this: *mut Self, expr: *mut YieldStar) { rt::fatal!(V8_Fatal, c"unreachable code") }

    pub unsafe fn VisitFunctionDeclaration(this: *mut Self, expr: *mut FunctionDeclaration) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }

    pub unsafe fn VisitVariableDeclaration(this: *mut Self, expr: *mut VariableDeclaration) {
        rt::fatal!(V8_Fatal, c"unreachable code")
    }
}

impl Rewriter {
    /// Assumes code has been parsed.  Mutates the AST, so the AST should not
    /// continue to be used in the case of failure.
    pub unsafe fn Rewrite(info: *mut ParseInfo, out_has_stack_overflow: *mut bool) -> bool {
        let function = ParseInfo::literal(info);
        let scope = FunctionLiteral::scope(function) as *mut Scope;
        if Scope::is_repl_mode_scope(scope) || !(Scope::is_script_scope(scope) || Scope::is_eval_scope(scope)) {
            return true;
        }
        let body = FunctionLiteral::body(function);
        Self::RewriteBody(info, scope, body, out_has_stack_overflow)
            .base
            .base
            .base
            .base
            .base
            .__Cr_has_value_const_bef97()
    }

    /// Helper that does the actual re-writing. Extracted so REPL scripts can
    /// rewrite the body but then use the ".result" VariableProxy to resolve
    /// the async promise that is the result of running a REPL script.
    /// Returns std::nullopt in case something went wrong.
    pub unsafe fn RewriteBody(
        info: *mut ParseInfo,
        scope: *mut Scope,
        body: *mut ZoneList<*mut Statement>,
        out_has_stack_overflow: *mut bool,
    ) -> __Cr_optional_15d95<*mut VariableProxy> {
        if !ZoneList::<*mut Statement>::is_empty(body) {
            let result = Scope::NewTemporary(
                Scope::AsDeclarationScope(scope) as *mut Scope,
                AstValueFactory::dot_result_string(ParseInfo::ast_value_factory(info)),
            );
            rt::local!(processor, Processor);
            Processor::ctor(
                processor,
                ParseInfo::stack_limit(info),
                Scope::AsDeclarationScope(scope),
                result,
                ParseInfo::ast_value_factory(info),
                ParseInfo::zone(info),
            );
            Processor::Process(processor, body);
            if Processor::HasStackOverflow(processor) {
                *out_has_stack_overflow = true;
                return __Cr_optional_15d95::<*mut VariableProxy>::__Cr_new_nullopt_t_f4201(nullopt);
            }
            if Processor::result_assigned(processor) {
                let pos = kNoSourcePosition;
                let result_value = AstNodeFactory::NewVariableProxy(Processor::factory(processor), result, pos);
                if !(*ParseInfo::flags(info)).is_repl_mode() {
                    let result_statement = &raw mut (*AstNodeFactory::NewReturnStatement(
                        Processor::factory(processor),
                        result_value as *mut Expression,
                        pos,
                        ReturnStatement::kFunctionLiteralReturnPosition,
                    ))
                    .base
                    .base;
                    ZoneList::<*mut Statement>::internal_Add_T_Zone_ptr_6ae47(
                        body,
                        result_statement,
                        ParseInfo::zone(info),
                    );
                }
                return __Cr_optional_15d95::<*mut VariableProxy>::__Cr_new_T_389_124fd(result_value);
            }
        }
        __Cr_optional_15d95::<*mut VariableProxy>::new_mutrtcvoid_0(&mut std::ptr::null_mut::<rt::c_void>())
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Rewriter {
    pub _empty: u8,
}

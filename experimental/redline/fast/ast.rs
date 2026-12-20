// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/ast.cc, experimental/redline/fast/ast.h

use crate::experimental::redline::commands::selftest_selection;
use crate::experimental::redline::commands::selftest_selection::GeneratedKindsClosure;
use crate::experimental::redline::commands::shell_command::Call;
use crate::experimental::redline::core_::ast_builder::AnchorClosure;
use crate::experimental::redline::core_::builder::{
    BuilderBuildParentMapClosure, BuilderEscapingBindingsClosure, Call_2, CollectClosure, ForEachStatementListClosure,
    InsertionSlotsClosure, MemberSlotsClosure, SlotOfClosure, StatementSlotsClosure, ValueExpressionsClosure,
};
use crate::experimental::redline::fast::ast_visit::for_each_child_slot;
use crate::experimental::redline::fast::scope::ScopeBuilderFillMissingScopesClosure;
use crate::experimental::redline::fast::tree::FindNodeClosure;
use crate::experimental::redline::generators::codegen::MentionsClosure;
use crate::experimental::redline::mutators::mutators::{
    SpliceMutatorSpliceClosure, SpliceMutatorSpliceClosure_2, SpliceMutatorSpliceClosure_3,
    SpliceMutatorSpliceClosure_4, SpliceMutatorSpliceClosure_5, UsesClosure, UsesPrivateNameOfEnclosingClassClosure,
};
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::basic_string_view;
use crate::lib::vector::{
    VectorExpressionPtrAllocator, VectorNodePtrAllocator, VectorStatementPtrAllocator, VectorSwitchCase,
    VectorTemplateElement, VectorVariableDeclarator,
};

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum NodeKind {
    ExpressionStatement,
    BlockStatement,
    EmptyStatement,
    DebuggerStatement,
    WithStatement,
    ReturnStatement,
    LabeledStatement,
    BreakStatement,
    ContinueStatement,
    IfStatement,
    SwitchStatement,
    ThrowStatement,
    TryStatement,
    WhileStatement,
    DoWhileStatement,
    ForStatement,
    ForInStatement,
    ForOfStatement,
    FunctionDeclaration,
    VariableDeclaration,
    ClassDeclaration,
    Identifier,
    PrivateIdentifier,
    NullLiteral,
    BooleanLiteral,
    NumericLiteral,
    BigIntLiteral,
    StringLiteral,
    RegExpLiteral,
    ThisExpression,
    Super,
    ArrayExpression,
    ObjectExpression,
    FunctionExpression,
    ArrowFunctionExpression,
    ClassExpression,
    UnaryExpression,
    UpdateExpression,
    BinaryExpression,
    LogicalExpression,
    AssignmentExpression,
    MemberExpression,
    ConditionalExpression,
    CallExpression,
    NewExpression,
    SequenceExpression,
    YieldExpression,
    AwaitExpression,
    TemplateLiteral,
    TaggedTemplateExpression,
    MetaProperty,
    ImportExpression,
    ChainExpression,
    SpreadElement,
    ObjectPattern,
    ArrayPattern,
    RestElement,
    AssignmentPattern,
    NativeCallExpression,
    Program,
    VariableDeclarator,
    SwitchCase,
    CatchClause,
    Property,
    ClassBody,
    MethodDefinition,
    PropertyDefinition,
    StaticBlock,
    TemplateElement,
}

impl NodeKind {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn node_kind(number: u8) -> Self {
        if !matches!(number, 0..=68) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub const NUM_NODE_KINDS: i32 = 69;

impl UnaryOp {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn unary_op(number: u8) -> Self {
        if !matches!(number, 0..=6) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UnaryOp {
    Minus,
    Plus,
    Not,
    BitNot,
    Typeof,
    Void,
    Delete,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum UpdateOp {
    Increment,
    Decrement,
}

impl BinaryOp {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn binary_op(number: u8) -> Self {
        if !matches!(number, 0..=21) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum BinaryOp {
    Eq,
    NotEq,
    StrictEq,
    StrictNotEq,
    LessThan,
    LessThanEq,
    GreaterThan,
    GreaterThanEq,
    ShiftLeft,
    ShiftRight,
    ShiftRightLogical,
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Exp,
    BitOr,
    BitXor,
    BitAnd,
    In,
    Instanceof,
}

impl LogicalOp {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn logical_op(number: u8) -> Self {
        if !matches!(number, 0..=2) {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum LogicalOp {
    Or,
    And,
    Nullish,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum AssignOp {
    Assign,
    AddAssign,
    SubAssign,
    MulAssign,
    DivAssign,
    ModAssign,
    ExpAssign,
    ShiftLeftAssign,
    ShiftRightAssign,
    ShiftRightLogicalAssign,
    BitOrAssign,
    BitXorAssign,
    BitAndAssign,
    OrAssign,
    AndAssign,
    NullishAssign,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum VariableKind {
    Var,
    Let,
    Const,
    Using,
    AwaitUsing,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PropertyKind {
    Init,
    Get,
    Set,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MethodKind {
    Constructor,
    Method,
    Get,
    Set,
}

#[repr(u8)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum MetaPropertyKind {
    NewTarget,
    ImportMeta,
}

// ---------------------------------------------------------------------------
// Nodes.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Node {
    pub kind: NodeKind,
    /// Set by the parser for directive prologues / strictness tracking etc.
    pub flags: u8,
    pub id: u32,
    /// Byte offsets into the source this node was parsed from, or -1.
    pub start: i32,
    pub end: i32,
}

impl Node {
    #[inline]
    pub unsafe fn new(k: NodeKind) -> Self { Self { kind: k, flags: 0, id: 0, start: -1, end: -1 } }

    #[inline]
    pub unsafe fn is<const N: u8>(self) -> bool { self.kind == NodeKind::node_kind(N) }

    #[inline]
    pub unsafe fn as_<T: Copy, const N: u8>(this: *mut Self) -> *mut T {
        if (*this).kind == NodeKind::node_kind(N) { this as *mut T } else { std::ptr::null_mut::<T>() }
    }

    #[inline]
    pub unsafe fn as_const<T: Copy, const N: u8>(this: *const Self) -> *const T {
        if (*this).kind == NodeKind::node_kind(N) { this as *const T } else { std::ptr::null::<T>() }
    }

    #[inline]
    pub unsafe fn cast<T: Copy>(this: *mut Self) -> *mut T { this as *mut T }

    #[inline]
    pub unsafe fn cast_const<T: Copy>(this: *const Self) -> *const T { this as *const T }

    #[inline]
    pub unsafe fn is_statement(self) -> bool { is_statement_kind(self.kind) }

    #[inline]
    pub unsafe fn is_expression(self) -> bool { is_expression_kind(self.kind) }

    #[inline]
    pub unsafe fn kind_name(self) -> *const i8 { node_kind_name(self.kind) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Statement {
    pub base: Node,
}

impl Statement {
    #[inline]
    pub unsafe fn new(p1: NodeKind) -> Self { Self { base: Node::new(p1) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Expression {
    pub base: Node,
}

impl Expression {
    #[inline]
    pub unsafe fn new(p1: NodeKind) -> Self { Self { base: Node::new(p1) } }
}

// --- Program ---------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Program {
    pub base: Node,
    pub body: VectorStatementPtrAllocator,
    /// has a "use strict" directive
    pub strict: bool,
}

pub trait ConstructCopy: Sized {
    unsafe fn construct_copy(this: *mut Self, p1: *const Self);
}

impl Program {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut Node) = (*p1).base;
        VectorStatementPtrAllocator::construct_copy(&raw mut (*this).body, &raw const (*p1).body);
        (*this).strict = (*p1).strict;
    }
}

pub trait Destroy: Sized {
    unsafe fn destroy(this: *mut Self);
}

impl Program {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorStatementPtrAllocator::destroy(&raw mut (*this).body); }
}

impl ConstructCopy for Program {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { Program::construct_copy(this, p1) }
}

impl Destroy for Program {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Program::destroy(this) }
}

impl Program {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Node::new(NodeKind::Program), body: VectorStatementPtrAllocator::new(), strict: false }
    }

    pub const KIND: NodeKind = NodeKind::Program;
}

pub trait New_2: Sized {
    unsafe fn new() -> Self;
}

impl New_2 for Program {
    #[inline(always)]
    unsafe fn new() -> Self { Program::new() }
}

// --- Statements ------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionStatement {
    pub base: Statement,
    pub expression: *mut Expression,
    /// For directive prologue entries (e.g. "use strict"): the raw string
    /// literal text without quotes. Empty for ordinary statements.
    pub directive: basic_string_view<i8, CharTraitsI8>,
    pub is_directive: bool,
}

impl ExpressionStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::ExpressionStatement),
            expression: std::ptr::null_mut::<Expression>(),
            directive: basic_string_view::<i8, CharTraitsI8>::new(),
            is_directive: false,
        }
    }

    pub const KIND: NodeKind = NodeKind::ExpressionStatement;
}

pub trait New: Sized {
    unsafe fn new() -> Self;
}

impl New for ExpressionStatement {
    #[inline(always)]
    unsafe fn new() -> Self { ExpressionStatement::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockStatement {
    pub base: Statement,
    pub body: VectorStatementPtrAllocator,
}

impl BlockStatement {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut Statement) = (*p1).base;
        VectorStatementPtrAllocator::construct_copy(&raw mut (*this).body, &raw const (*p1).body);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorStatementPtrAllocator::destroy(&raw mut (*this).body); }
}

impl ConstructCopy for BlockStatement {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { BlockStatement::construct_copy(this, p1) }
}

impl Destroy for BlockStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { BlockStatement::destroy(this) }
}

impl BlockStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Statement::new(NodeKind::BlockStatement), body: VectorStatementPtrAllocator::new() }
    }

    pub const KIND: NodeKind = NodeKind::BlockStatement;
}

impl New_2 for BlockStatement {
    #[inline(always)]
    unsafe fn new() -> Self { BlockStatement::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyStatement {
    pub base: Statement,
}

impl EmptyStatement {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Statement::new(NodeKind::EmptyStatement) } }

    pub const KIND: NodeKind = NodeKind::EmptyStatement;
}

impl New for EmptyStatement {
    #[inline(always)]
    unsafe fn new() -> Self { EmptyStatement::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebuggerStatement {
    pub base: Statement,
}

impl DebuggerStatement {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Statement::new(NodeKind::DebuggerStatement) } }

    pub const KIND: NodeKind = NodeKind::DebuggerStatement;
}

impl New for DebuggerStatement {
    #[inline(always)]
    unsafe fn new() -> Self { DebuggerStatement::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithStatement {
    pub base: Statement,
    pub object: *mut Expression,
    pub body: *mut Statement,
}

impl WithStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::WithStatement),
            object: std::ptr::null_mut::<Expression>(),
            body: std::ptr::null_mut::<Statement>(),
        }
    }
}

impl New for WithStatement {
    #[inline(always)]
    unsafe fn new() -> Self { WithStatement::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnStatement {
    pub base: Statement,
    /// nullable
    pub argument: *mut Expression,
}

impl ReturnStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Statement::new(NodeKind::ReturnStatement), argument: std::ptr::null_mut::<Expression>() }
    }

    pub const KIND: NodeKind = NodeKind::ReturnStatement;
}

impl New for ReturnStatement {
    #[inline(always)]
    unsafe fn new() -> Self { ReturnStatement::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LabeledStatement {
    pub base: Statement,
    pub label: *mut Identifier,
    pub body: *mut Statement,
}

impl LabeledStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::LabeledStatement),
            label: std::ptr::null_mut::<Identifier>(),
            body: std::ptr::null_mut::<Statement>(),
        }
    }
}

impl New for LabeledStatement {
    #[inline(always)]
    unsafe fn new() -> Self { LabeledStatement::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakStatement {
    pub base: Statement,
    /// nullable
    pub label: *mut Identifier,
}

impl BreakStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Statement::new(NodeKind::BreakStatement), label: std::ptr::null_mut::<Identifier>() }
    }

    pub const KIND: NodeKind = NodeKind::BreakStatement;
}

impl New for BreakStatement {
    #[inline(always)]
    unsafe fn new() -> Self { BreakStatement::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinueStatement {
    pub base: Statement,
    /// nullable
    pub label: *mut Identifier,
}

impl ContinueStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Statement::new(NodeKind::ContinueStatement), label: std::ptr::null_mut::<Identifier>() }
    }

    pub const KIND: NodeKind = NodeKind::ContinueStatement;
}

impl New for ContinueStatement {
    #[inline(always)]
    unsafe fn new() -> Self { ContinueStatement::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfStatement {
    pub base: Statement,
    pub test: *mut Expression,
    pub consequent: *mut Statement,
    /// nullable
    pub alternate: *mut Statement,
}

impl IfStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::IfStatement),
            test: std::ptr::null_mut::<Expression>(),
            consequent: std::ptr::null_mut::<Statement>(),
            alternate: std::ptr::null_mut::<Statement>(),
        }
    }

    pub const KIND: NodeKind = NodeKind::IfStatement;
}

impl New for IfStatement {
    #[inline(always)]
    unsafe fn new() -> Self { IfStatement::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchCase {
    pub base: Node,
    /// nullptr for `default:`
    pub test: *mut Expression,
    pub consequent: VectorStatementPtrAllocator,
}

impl SwitchCase {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut Node) = (*p1).base;
        (*this).test = (*p1).test;
        VectorStatementPtrAllocator::construct_copy(&raw mut (*this).consequent, &raw const (*p1).consequent);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorStatementPtrAllocator::destroy(&raw mut (*this).consequent); }
}

impl ConstructCopy for SwitchCase {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { SwitchCase::construct_copy(this, p1) }
}

impl Destroy for SwitchCase {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SwitchCase::destroy(this) }
}

impl SwitchCase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(NodeKind::SwitchCase),
            test: std::ptr::null_mut::<Expression>(),
            consequent: VectorStatementPtrAllocator::new(),
        }
    }
}

impl New_2 for SwitchCase {
    #[inline(always)]
    unsafe fn new() -> Self { SwitchCase::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchStatement {
    pub base: Statement,
    pub discriminant: *mut Expression,
    pub cases: VectorSwitchCase,
}

impl SwitchStatement {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut Statement) = (*p1).base;
        (*this).discriminant = (*p1).discriminant;
        VectorSwitchCase::construct_copy(&raw mut (*this).cases, &raw const (*p1).cases);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorSwitchCase::destroy(&raw mut (*this).cases); }
}

impl ConstructCopy for SwitchStatement {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { SwitchStatement::construct_copy(this, p1) }
}

impl Destroy for SwitchStatement {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SwitchStatement::destroy(this) }
}

impl SwitchStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::SwitchStatement),
            discriminant: std::ptr::null_mut::<Expression>(),
            cases: VectorSwitchCase::new(),
        }
    }
}

impl New_2 for SwitchStatement {
    #[inline(always)]
    unsafe fn new() -> Self { SwitchStatement::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowStatement {
    pub base: Statement,
    pub argument: *mut Expression,
}

impl ThrowStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Statement::new(NodeKind::ThrowStatement), argument: std::ptr::null_mut::<Expression>() }
    }
}

impl New for ThrowStatement {
    #[inline(always)]
    unsafe fn new() -> Self { ThrowStatement::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CatchClause {
    pub base: Node,
    /// Identifier or pattern; nullptr if omitted
    pub param: *mut Expression,
    pub body: *mut BlockStatement,
}

impl CatchClause {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(NodeKind::CatchClause),
            param: std::ptr::null_mut::<Expression>(),
            body: std::ptr::null_mut::<BlockStatement>(),
        }
    }
}

impl New for CatchClause {
    #[inline(always)]
    unsafe fn new() -> Self { CatchClause::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryStatement {
    pub base: Statement,
    pub block: *mut BlockStatement,
    /// nullable
    pub handler: *mut CatchClause,
    /// nullable
    pub finalizer: *mut BlockStatement,
}

impl TryStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::TryStatement),
            block: std::ptr::null_mut::<BlockStatement>(),
            handler: std::ptr::null_mut::<CatchClause>(),
            finalizer: std::ptr::null_mut::<BlockStatement>(),
        }
    }

    pub const KIND: NodeKind = NodeKind::TryStatement;
}

impl New for TryStatement {
    #[inline(always)]
    unsafe fn new() -> Self { TryStatement::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WhileStatement {
    pub base: Statement,
    pub test: *mut Expression,
    pub body: *mut Statement,
}

impl WhileStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::WhileStatement),
            test: std::ptr::null_mut::<Expression>(),
            body: std::ptr::null_mut::<Statement>(),
        }
    }

    pub const KIND: NodeKind = NodeKind::WhileStatement;
}

impl New for WhileStatement {
    #[inline(always)]
    unsafe fn new() -> Self { WhileStatement::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoWhileStatement {
    pub base: Statement,
    pub body: *mut Statement,
    pub test: *mut Expression,
}

impl DoWhileStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::DoWhileStatement),
            body: std::ptr::null_mut::<Statement>(),
            test: std::ptr::null_mut::<Expression>(),
        }
    }
}

impl New for DoWhileStatement {
    #[inline(always)]
    unsafe fn new() -> Self { DoWhileStatement::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForStatement {
    pub base: Statement,
    /// VariableDeclaration or Expression; nullable
    pub init: *mut Node,
    /// nullable
    pub test: *mut Expression,
    /// nullable
    pub update: *mut Expression,
    pub body: *mut Statement,
}

impl ForStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::ForStatement),
            init: std::ptr::null_mut::<Node>(),
            test: std::ptr::null_mut::<Expression>(),
            update: std::ptr::null_mut::<Expression>(),
            body: std::ptr::null_mut::<Statement>(),
        }
    }

    pub const KIND: NodeKind = NodeKind::ForStatement;
}

impl New for ForStatement {
    #[inline(always)]
    unsafe fn new() -> Self { ForStatement::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInStatement {
    pub base: Statement,
    /// VariableDeclaration or pattern/Identifier/Member
    pub left: *mut Node,
    pub right: *mut Expression,
    pub body: *mut Statement,
}

impl ForInStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::ForInStatement),
            left: std::ptr::null_mut::<Node>(),
            right: std::ptr::null_mut::<Expression>(),
            body: std::ptr::null_mut::<Statement>(),
        }
    }

    pub const KIND: NodeKind = NodeKind::ForInStatement;
}

impl New for ForInStatement {
    #[inline(always)]
    unsafe fn new() -> Self { ForInStatement::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfStatement {
    pub base: Statement,
    pub left: *mut Node,
    pub right: *mut Expression,
    pub body: *mut Statement,
    pub is_await: bool,
}

impl ForOfStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::ForOfStatement),
            left: std::ptr::null_mut::<Node>(),
            right: std::ptr::null_mut::<Expression>(),
            body: std::ptr::null_mut::<Statement>(),
            is_await: false,
        }
    }

    pub const KIND: NodeKind = NodeKind::ForOfStatement;
}

impl New for ForOfStatement {
    #[inline(always)]
    unsafe fn new() -> Self { ForOfStatement::new() }
}

/// Fields shared by all function-like nodes. Not a Node itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionData {
    /// nullable (not Node::id)
    pub name: *mut Identifier,
    /// Identifier / patterns / RestElement
    pub params: VectorExpressionPtrAllocator,
    /// nullptr for concise arrow bodies
    pub body: *mut BlockStatement,
    /// concise arrow body
    pub expression_body: *mut Expression,
    pub is_async: bool,
    pub is_generator: bool,
    pub is_arrow: bool,
    /// body (or enclosing code) is strict
    pub strict: bool,
}

impl FunctionData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            name: std::ptr::null_mut::<Identifier>(),
            params: VectorExpressionPtrAllocator::new(),
            body: std::ptr::null_mut::<BlockStatement>(),
            expression_body: std::ptr::null_mut::<Expression>(),
            is_async: false,
            is_generator: false,
            is_arrow: false,
            strict: false,
        }
    }

    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        (*this).name = (*p1).name;
        VectorExpressionPtrAllocator::construct_copy(&raw mut (*this).params, &raw const (*p1).params);
        (*this).body = (*p1).body;
        (*this).expression_body = (*p1).expression_body;
        (*this).is_async = (*p1).is_async;
        (*this).is_generator = (*p1).is_generator;
        (*this).is_arrow = (*p1).is_arrow;
        (*this).strict = (*p1).strict;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorExpressionPtrAllocator::destroy(&raw mut (*this).params); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionDeclaration {
    pub base_statement: Statement,
    pub base_function_data: FunctionData,
}

impl FunctionDeclaration {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut Statement) = (*p1).base_statement;
        FunctionData::construct_copy(&raw mut (*this).base_function_data, &raw const (*p1).base_function_data);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FunctionData::destroy(&raw mut (*this).base_function_data); }
}

impl ConstructCopy for FunctionDeclaration {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { FunctionDeclaration::construct_copy(this, p1) }
}

impl Destroy for FunctionDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { FunctionDeclaration::destroy(this) }
}

impl FunctionDeclaration {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base_statement: Statement::new(NodeKind::FunctionDeclaration), base_function_data: FunctionData::new() }
    }

    pub const KIND: NodeKind = NodeKind::FunctionDeclaration;
}

impl New_2 for FunctionDeclaration {
    #[inline(always)]
    unsafe fn new() -> Self { FunctionDeclaration::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableDeclarator {
    pub base: Node,
    /// Identifier or pattern
    pub target: *mut Expression,
    /// nullable
    pub init: *mut Expression,
}

impl VariableDeclarator {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(NodeKind::VariableDeclarator),
            target: std::ptr::null_mut::<Expression>(),
            init: std::ptr::null_mut::<Expression>(),
        }
    }

    pub const KIND: NodeKind = NodeKind::VariableDeclarator;
}

impl New for VariableDeclarator {
    #[inline(always)]
    unsafe fn new() -> Self { VariableDeclarator::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableDeclaration {
    pub base: Statement,
    pub declaration_kind: VariableKind,
    pub declarations: VectorVariableDeclarator,
}

impl VariableDeclaration {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut Statement) = (*p1).base;
        (*this).declaration_kind = (*p1).declaration_kind;
        VectorVariableDeclarator::construct_copy(&raw mut (*this).declarations, &raw const (*p1).declarations);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorVariableDeclarator::destroy(&raw mut (*this).declarations); }
}

impl ConstructCopy for VariableDeclaration {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { VariableDeclaration::construct_copy(this, p1) }
}

impl Destroy for VariableDeclaration {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { VariableDeclaration::destroy(this) }
}

impl VariableDeclaration {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::VariableDeclaration),
            declaration_kind: VariableKind::Var,
            declarations: VectorVariableDeclarator::new(),
        }
    }

    pub const KIND: NodeKind = NodeKind::VariableDeclaration;
}

impl New_2 for VariableDeclaration {
    #[inline(always)]
    unsafe fn new() -> Self { VariableDeclaration::new() }
}

/// Fields shared by class declarations and expressions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassData {
    /// nullable (not Node::id)
    pub name: *mut Identifier,
    /// nullable
    pub super_class: *mut Expression,
    pub body: *mut ClassBody,
}

impl ClassData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            name: std::ptr::null_mut::<Identifier>(),
            super_class: std::ptr::null_mut::<Expression>(),
            body: std::ptr::null_mut::<ClassBody>(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassDeclaration {
    pub base_statement: Statement,
    pub base_class_data: ClassData,
}

impl ClassDeclaration {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base_statement: Statement::new(NodeKind::ClassDeclaration), base_class_data: ClassData::new() }
    }

    pub const KIND: NodeKind = NodeKind::ClassDeclaration;
}

impl New for ClassDeclaration {
    #[inline(always)]
    unsafe fn new() -> Self { ClassDeclaration::new() }
}

// --- Expressions -----------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Identifier {
    pub base: Expression,
    /// cooked (escapes resolved), UTF-8
    pub name: basic_string_view<i8, CharTraitsI8>,
}

impl Identifier {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(NodeKind::Identifier), name: basic_string_view::<i8, CharTraitsI8>::new() }
    }

    pub const KIND: NodeKind = NodeKind::Identifier;
}

impl New for Identifier {
    #[inline(always)]
    unsafe fn new() -> Self { Identifier::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivateIdentifier {
    pub base: Expression,
    /// without the leading '#'
    pub name: basic_string_view<i8, CharTraitsI8>,
}

impl PrivateIdentifier {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(NodeKind::PrivateIdentifier), name: basic_string_view::<i8, CharTraitsI8>::new() }
    }

    pub const KIND: NodeKind = NodeKind::PrivateIdentifier;
}

impl New for PrivateIdentifier {
    #[inline(always)]
    unsafe fn new() -> Self { PrivateIdentifier::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullLiteral {
    pub base: Expression,
}

impl NullLiteral {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Expression::new(NodeKind::NullLiteral) } }
}

impl New for NullLiteral {
    #[inline(always)]
    unsafe fn new() -> Self { NullLiteral::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BooleanLiteral {
    pub base: Expression,
    pub value: bool,
}

impl BooleanLiteral {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Expression::new(NodeKind::BooleanLiteral), value: false } }
}

impl New for BooleanLiteral {
    #[inline(always)]
    unsafe fn new() -> Self { BooleanLiteral::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumericLiteral {
    pub base: Expression,
    pub value: f64,
    /// source text when parsed, empty when synthesized
    pub raw: basic_string_view<i8, CharTraitsI8>,
}

impl NumericLiteral {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::NumericLiteral),
            value: 0.0,
            raw: basic_string_view::<i8, CharTraitsI8>::new(),
        }
    }

    pub const KIND: NodeKind = NodeKind::NumericLiteral;
}

impl New for NumericLiteral {
    #[inline(always)]
    unsafe fn new() -> Self { NumericLiteral::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntLiteral {
    pub base: Expression,
    /// including the trailing 'n'
    pub raw: basic_string_view<i8, CharTraitsI8>,
}

impl BigIntLiteral {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(NodeKind::BigIntLiteral), raw: basic_string_view::<i8, CharTraitsI8>::new() }
    }
}

impl New for BigIntLiteral {
    #[inline(always)]
    unsafe fn new() -> Self { BigIntLiteral::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLiteral {
    pub base: Expression,
    /// cooked, WTF-8 (lone surrogates encoded as 3 bytes)
    pub value: basic_string<i8>,
    /// source text including quotes, or empty
    pub raw: basic_string_view<i8, CharTraitsI8>,
}

impl StringLiteral {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        <basic_string<i8>>::construct_copy(&raw mut (*this).value, &raw const (*p1).value);
        (*this).raw = (*p1).raw;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).value); }
}

impl ConstructCopy for StringLiteral {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { StringLiteral::construct_copy(this, p1) }
}

impl Destroy for StringLiteral {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { StringLiteral::destroy(this) }
}

impl StringLiteral {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut Expression) = Expression::new(NodeKind::StringLiteral);
        <basic_string<i8>>::construct(&raw mut (*this).value);
        (*this).raw = basic_string_view::<i8, CharTraitsI8>::new();
    }

    pub const KIND: NodeKind = NodeKind::StringLiteral;
}

pub trait Construct: Sized {
    unsafe fn construct(this: *mut Self);
}

impl Construct for StringLiteral {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { StringLiteral::construct(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpLiteral {
    pub base: Expression,
    pub pattern: basic_string_view<i8, CharTraitsI8>,
    pub regexp_flags: basic_string_view<i8, CharTraitsI8>,
}

impl RegExpLiteral {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::RegExpLiteral),
            pattern: basic_string_view::<i8, CharTraitsI8>::new(),
            regexp_flags: basic_string_view::<i8, CharTraitsI8>::new(),
        }
    }
}

impl New for RegExpLiteral {
    #[inline(always)]
    unsafe fn new() -> Self { RegExpLiteral::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThisExpression {
    pub base: Expression,
}

impl ThisExpression {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Expression::new(NodeKind::ThisExpression) } }

    pub const KIND: NodeKind = NodeKind::ThisExpression;
}

impl New for ThisExpression {
    #[inline(always)]
    unsafe fn new() -> Self { ThisExpression::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Super {
    pub base: Expression,
}

impl Super {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Expression::new(NodeKind::Super) } }

    pub const KIND: NodeKind = NodeKind::Super;
}

impl New for Super {
    #[inline(always)]
    unsafe fn new() -> Self { Super::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayExpression {
    pub base: Expression,
    /// nullptr entries are holes
    pub elements: VectorExpressionPtrAllocator,
}

impl ArrayExpression {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        VectorExpressionPtrAllocator::construct_copy(&raw mut (*this).elements, &raw const (*p1).elements);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorExpressionPtrAllocator::destroy(&raw mut (*this).elements); }
}

impl ConstructCopy for ArrayExpression {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { ArrayExpression::construct_copy(this, p1) }
}

impl Destroy for ArrayExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ArrayExpression::destroy(this) }
}

impl ArrayExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(NodeKind::ArrayExpression), elements: VectorExpressionPtrAllocator::new() }
    }

    pub const KIND: NodeKind = NodeKind::ArrayExpression;
}

impl New_2 for ArrayExpression {
    #[inline(always)]
    unsafe fn new() -> Self { ArrayExpression::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Property {
    pub base: Node,
    /// Identifier, String/Numeric/BigInt literal,
    /// PrivateIdentifier, or any expr if computed
    pub key: *mut Expression,
    /// FunctionExpression for methods/accessors
    pub value: *mut Expression,
    pub property_kind: PropertyKind,
    pub computed: bool,
    pub shorthand: bool,
    pub method: bool,
}

impl Property {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(NodeKind::Property),
            key: std::ptr::null_mut::<Expression>(),
            value: std::ptr::null_mut::<Expression>(),
            property_kind: PropertyKind::Init,
            computed: false,
            shorthand: false,
            method: false,
        }
    }

    pub const KIND: NodeKind = NodeKind::Property;
}

impl New for Property {
    #[inline(always)]
    unsafe fn new() -> Self { Property::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectExpression {
    pub base: Expression,
    /// Property or SpreadElement
    pub properties: VectorNodePtrAllocator,
}

impl ObjectExpression {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        VectorNodePtrAllocator::construct_copy(&raw mut (*this).properties, &raw const (*p1).properties);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorNodePtrAllocator::destroy(&raw mut (*this).properties); }
}

impl ConstructCopy for ObjectExpression {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { ObjectExpression::construct_copy(this, p1) }
}

impl Destroy for ObjectExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ObjectExpression::destroy(this) }
}

impl ObjectExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(NodeKind::ObjectExpression), properties: VectorNodePtrAllocator::new() }
    }

    pub const KIND: NodeKind = NodeKind::ObjectExpression;
}

impl New_2 for ObjectExpression {
    #[inline(always)]
    unsafe fn new() -> Self { ObjectExpression::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionExpression {
    pub base_expression: Expression,
    pub base_function_data: FunctionData,
}

impl FunctionExpression {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base_expression;
        FunctionData::construct_copy(&raw mut (*this).base_function_data, &raw const (*p1).base_function_data);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FunctionData::destroy(&raw mut (*this).base_function_data); }
}

impl ConstructCopy for FunctionExpression {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { FunctionExpression::construct_copy(this, p1) }
}

impl Destroy for FunctionExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { FunctionExpression::destroy(this) }
}

impl FunctionExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base_expression: Expression::new(NodeKind::FunctionExpression), base_function_data: FunctionData::new() }
    }

    pub const KIND: NodeKind = NodeKind::FunctionExpression;
}

impl New_2 for FunctionExpression {
    #[inline(always)]
    unsafe fn new() -> Self { FunctionExpression::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrowFunctionExpression {
    pub base_expression: Expression,
    pub base_function_data: FunctionData,
}

impl ArrowFunctionExpression {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base_expression;
        FunctionData::construct_copy(&raw mut (*this).base_function_data, &raw const (*p1).base_function_data);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FunctionData::destroy(&raw mut (*this).base_function_data); }
}

impl ConstructCopy for ArrowFunctionExpression {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { ArrowFunctionExpression::construct_copy(this, p1) }
}

impl Destroy for ArrowFunctionExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ArrowFunctionExpression::destroy(this) }
}

impl ArrowFunctionExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base_expression: Expression::new(NodeKind::ArrowFunctionExpression),
            base_function_data: FunctionData::new(),
        }
    }

    pub const KIND: NodeKind = NodeKind::ArrowFunctionExpression;
}

impl New_2 for ArrowFunctionExpression {
    #[inline(always)]
    unsafe fn new() -> Self { ArrowFunctionExpression::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassExpression {
    pub base_expression: Expression,
    pub base_class_data: ClassData,
}

impl ClassExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base_expression: Expression::new(NodeKind::ClassExpression), base_class_data: ClassData::new() }
    }

    pub const KIND: NodeKind = NodeKind::ClassExpression;
}

impl New for ClassExpression {
    #[inline(always)]
    unsafe fn new() -> Self { ClassExpression::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryExpression {
    pub base: Expression,
    pub op: UnaryOp,
    pub argument: *mut Expression,
}

impl UnaryExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::UnaryExpression),
            op: UnaryOp::Minus,
            argument: std::ptr::null_mut::<Expression>(),
        }
    }

    pub const KIND: NodeKind = NodeKind::UnaryExpression;
}

impl New for UnaryExpression {
    #[inline(always)]
    unsafe fn new() -> Self { UnaryExpression::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdateExpression {
    pub base: Expression,
    pub op: UpdateOp,
    pub prefix: bool,
    pub argument: *mut Expression,
}

impl UpdateExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::UpdateExpression),
            op: UpdateOp::Increment,
            prefix: false,
            argument: std::ptr::null_mut::<Expression>(),
        }
    }

    pub const KIND: NodeKind = NodeKind::UpdateExpression;
}

impl New for UpdateExpression {
    #[inline(always)]
    unsafe fn new() -> Self { UpdateExpression::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryExpression {
    pub base: Expression,
    pub op: BinaryOp,
    /// PrivateIdentifier for `#x in obj`
    pub left: *mut Expression,
    pub right: *mut Expression,
}

impl BinaryExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::BinaryExpression),
            op: BinaryOp::Add,
            left: std::ptr::null_mut::<Expression>(),
            right: std::ptr::null_mut::<Expression>(),
        }
    }

    pub const KIND: NodeKind = NodeKind::BinaryExpression;
}

impl New for BinaryExpression {
    #[inline(always)]
    unsafe fn new() -> Self { BinaryExpression::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogicalExpression {
    pub base: Expression,
    pub op: LogicalOp,
    pub left: *mut Expression,
    pub right: *mut Expression,
}

impl LogicalExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::LogicalExpression),
            op: LogicalOp::And,
            left: std::ptr::null_mut::<Expression>(),
            right: std::ptr::null_mut::<Expression>(),
        }
    }

    pub const KIND: NodeKind = NodeKind::LogicalExpression;
}

impl New for LogicalExpression {
    #[inline(always)]
    unsafe fn new() -> Self { LogicalExpression::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssignmentExpression {
    pub base: Expression,
    pub op: AssignOp,
    /// Identifier, MemberExpression or pattern
    pub left: *mut Expression,
    pub right: *mut Expression,
}

impl AssignmentExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::AssignmentExpression),
            op: AssignOp::Assign,
            left: std::ptr::null_mut::<Expression>(),
            right: std::ptr::null_mut::<Expression>(),
        }
    }

    pub const KIND: NodeKind = NodeKind::AssignmentExpression;
}

impl New for AssignmentExpression {
    #[inline(always)]
    unsafe fn new() -> Self { AssignmentExpression::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberExpression {
    pub base: Expression,
    /// may be Super
    pub object: *mut Expression,
    /// Identifier/PrivateIdentifier or expr
    pub property: *mut Expression,
    pub computed: bool,
    /// `a?.b`
    pub optional: bool,
}

impl MemberExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::MemberExpression),
            object: std::ptr::null_mut::<Expression>(),
            property: std::ptr::null_mut::<Expression>(),
            computed: false,
            optional: false,
        }
    }

    pub const KIND: NodeKind = NodeKind::MemberExpression;
}

impl New for MemberExpression {
    #[inline(always)]
    unsafe fn new() -> Self { MemberExpression::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalExpression {
    pub base: Expression,
    pub test: *mut Expression,
    pub consequent: *mut Expression,
    pub alternate: *mut Expression,
}

impl ConditionalExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::ConditionalExpression),
            test: std::ptr::null_mut::<Expression>(),
            consequent: std::ptr::null_mut::<Expression>(),
            alternate: std::ptr::null_mut::<Expression>(),
        }
    }
}

impl New for ConditionalExpression {
    #[inline(always)]
    unsafe fn new() -> Self { ConditionalExpression::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallExpression {
    pub base: Expression,
    /// may be Super
    pub callee: *mut Expression,
    /// SpreadElement allowed
    pub arguments: VectorExpressionPtrAllocator,
    /// `f?.()`
    pub optional: bool,
}

impl CallExpression {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        (*this).callee = (*p1).callee;
        VectorExpressionPtrAllocator::construct_copy(&raw mut (*this).arguments, &raw const (*p1).arguments);
        (*this).optional = (*p1).optional;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorExpressionPtrAllocator::destroy(&raw mut (*this).arguments); }
}

impl ConstructCopy for CallExpression {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { CallExpression::construct_copy(this, p1) }
}

impl Destroy for CallExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { CallExpression::destroy(this) }
}

impl CallExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::CallExpression),
            callee: std::ptr::null_mut::<Expression>(),
            arguments: VectorExpressionPtrAllocator::new(),
            optional: false,
        }
    }

    pub const KIND: NodeKind = NodeKind::CallExpression;
}

impl New_2 for CallExpression {
    #[inline(always)]
    unsafe fn new() -> Self { CallExpression::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewExpression {
    pub base: Expression,
    pub callee: *mut Expression,
    pub arguments: VectorExpressionPtrAllocator,
}

impl NewExpression {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        (*this).callee = (*p1).callee;
        VectorExpressionPtrAllocator::construct_copy(&raw mut (*this).arguments, &raw const (*p1).arguments);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorExpressionPtrAllocator::destroy(&raw mut (*this).arguments); }
}

impl ConstructCopy for NewExpression {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { NewExpression::construct_copy(this, p1) }
}

impl Destroy for NewExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { NewExpression::destroy(this) }
}

impl NewExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::NewExpression),
            callee: std::ptr::null_mut::<Expression>(),
            arguments: VectorExpressionPtrAllocator::new(),
        }
    }

    pub const KIND: NodeKind = NodeKind::NewExpression;
}

impl New_2 for NewExpression {
    #[inline(always)]
    unsafe fn new() -> Self { NewExpression::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceExpression {
    pub base: Expression,
    pub expressions: VectorExpressionPtrAllocator,
}

impl SequenceExpression {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        VectorExpressionPtrAllocator::construct_copy(&raw mut (*this).expressions, &raw const (*p1).expressions);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorExpressionPtrAllocator::destroy(&raw mut (*this).expressions); }
}

impl ConstructCopy for SequenceExpression {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { SequenceExpression::construct_copy(this, p1) }
}

impl Destroy for SequenceExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { SequenceExpression::destroy(this) }
}

impl SequenceExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(NodeKind::SequenceExpression), expressions: VectorExpressionPtrAllocator::new() }
    }
}

impl New_2 for SequenceExpression {
    #[inline(always)]
    unsafe fn new() -> Self { SequenceExpression::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YieldExpression {
    pub base: Expression,
    /// nullable
    pub argument: *mut Expression,
    pub delegate: bool,
}

impl YieldExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::YieldExpression),
            argument: std::ptr::null_mut::<Expression>(),
            delegate: false,
        }
    }
}

impl New for YieldExpression {
    #[inline(always)]
    unsafe fn new() -> Self { YieldExpression::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitExpression {
    pub base: Expression,
    pub argument: *mut Expression,
}

impl AwaitExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(NodeKind::AwaitExpression), argument: std::ptr::null_mut::<Expression>() }
    }

    pub const KIND: NodeKind = NodeKind::AwaitExpression;
}

impl New for AwaitExpression {
    #[inline(always)]
    unsafe fn new() -> Self { AwaitExpression::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateElement {
    pub base: Node,
    pub raw: basic_string_view<i8, CharTraitsI8>,
    pub cooked: basic_string<i8>,
    /// false for invalid escapes in tagged templates
    pub cooked_valid: bool,
    pub tail: bool,
}

impl TemplateElement {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut Node) = (*p1).base;
        (*this).raw = (*p1).raw;
        <basic_string<i8>>::construct_copy(&raw mut (*this).cooked, &raw const (*p1).cooked);
        (*this).cooked_valid = (*p1).cooked_valid;
        (*this).tail = (*p1).tail;
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).cooked); }
}

impl ConstructCopy for TemplateElement {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { TemplateElement::construct_copy(this, p1) }
}

impl Destroy for TemplateElement {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TemplateElement::destroy(this) }
}

impl TemplateElement {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        *(this as *mut Node) = Node::new(NodeKind::TemplateElement);
        (*this).raw = basic_string_view::<i8, CharTraitsI8>::new();
        <basic_string<i8>>::construct(&raw mut (*this).cooked);
        (*this).cooked_valid = true;
        (*this).tail = false;
    }
}

impl Construct for TemplateElement {
    #[inline(always)]
    unsafe fn construct(this: *mut Self) { TemplateElement::construct(this) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateLiteral {
    pub base: Expression,
    /// quasis.size() == expressions.size() + 1
    pub quasis: VectorTemplateElement,
    pub expressions: VectorExpressionPtrAllocator,
}

impl TemplateLiteral {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        VectorTemplateElement::construct_copy(&raw mut (*this).quasis, &raw const (*p1).quasis);
        VectorExpressionPtrAllocator::construct_copy(&raw mut (*this).expressions, &raw const (*p1).expressions);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorExpressionPtrAllocator::destroy(&raw mut (*this).expressions);
        VectorTemplateElement::destroy(&raw mut (*this).quasis);
    }
}

impl ConstructCopy for TemplateLiteral {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { TemplateLiteral::construct_copy(this, p1) }
}

impl Destroy for TemplateLiteral {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { TemplateLiteral::destroy(this) }
}

impl TemplateLiteral {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::TemplateLiteral),
            quasis: VectorTemplateElement::new(),
            expressions: VectorExpressionPtrAllocator::new(),
        }
    }

    pub const KIND: NodeKind = NodeKind::TemplateLiteral;
}

impl New_2 for TemplateLiteral {
    #[inline(always)]
    unsafe fn new() -> Self { TemplateLiteral::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedTemplateExpression {
    pub base: Expression,
    pub tag: *mut Expression,
    pub quasi: *mut TemplateLiteral,
}

impl TaggedTemplateExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::TaggedTemplateExpression),
            tag: std::ptr::null_mut::<Expression>(),
            quasi: std::ptr::null_mut::<TemplateLiteral>(),
        }
    }
}

impl New for TaggedTemplateExpression {
    #[inline(always)]
    unsafe fn new() -> Self { TaggedTemplateExpression::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetaProperty {
    pub base: Expression,
    pub meta_kind: MetaPropertyKind,
}

impl MetaProperty {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(NodeKind::MetaProperty), meta_kind: MetaPropertyKind::NewTarget }
    }
}

impl New for MetaProperty {
    #[inline(always)]
    unsafe fn new() -> Self { MetaProperty::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportExpression {
    pub base: Expression,
    pub source: *mut Expression,
    /// nullable
    pub options: *mut Expression,
    /// `import.defer(...)` (deferred import evaluation proposal).
    pub is_defer: bool,
}

impl ImportExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::ImportExpression),
            source: std::ptr::null_mut::<Expression>(),
            options: std::ptr::null_mut::<Expression>(),
            is_defer: false,
        }
    }

    pub const KIND: NodeKind = NodeKind::ImportExpression;
}

impl New for ImportExpression {
    #[inline(always)]
    unsafe fn new() -> Self { ImportExpression::new() }
}

/// Wraps an optional chain (`a?.b.c`) so that short-circuiting extent and
/// parenthesization are explicit.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChainExpression {
    pub base: Expression,
    /// MemberExpression or CallExpression
    pub expression: *mut Expression,
}

impl ChainExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(NodeKind::ChainExpression), expression: std::ptr::null_mut::<Expression>() }
    }

    pub const KIND: NodeKind = NodeKind::ChainExpression;
}

impl New for ChainExpression {
    #[inline(always)]
    unsafe fn new() -> Self { ChainExpression::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpreadElement {
    pub base: Expression,
    pub argument: *mut Expression,
}

impl SpreadElement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(NodeKind::SpreadElement), argument: std::ptr::null_mut::<Expression>() }
    }

    pub const KIND: NodeKind = NodeKind::SpreadElement;
}

impl New for SpreadElement {
    #[inline(always)]
    unsafe fn new() -> Self { SpreadElement::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPattern {
    pub base: Expression,
    /// Property (value is a pattern) or RestElement
    pub properties: VectorNodePtrAllocator,
}

impl ObjectPattern {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        VectorNodePtrAllocator::construct_copy(&raw mut (*this).properties, &raw const (*p1).properties);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorNodePtrAllocator::destroy(&raw mut (*this).properties); }
}

impl ConstructCopy for ObjectPattern {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { ObjectPattern::construct_copy(this, p1) }
}

impl Destroy for ObjectPattern {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ObjectPattern::destroy(this) }
}

impl ObjectPattern {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(NodeKind::ObjectPattern), properties: VectorNodePtrAllocator::new() }
    }
}

impl New_2 for ObjectPattern {
    #[inline(always)]
    unsafe fn new() -> Self { ObjectPattern::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayPattern {
    pub base: Expression,
    /// nullptr entries are holes
    pub elements: VectorExpressionPtrAllocator,
}

impl ArrayPattern {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        VectorExpressionPtrAllocator::construct_copy(&raw mut (*this).elements, &raw const (*p1).elements);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorExpressionPtrAllocator::destroy(&raw mut (*this).elements); }
}

impl ConstructCopy for ArrayPattern {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { ArrayPattern::construct_copy(this, p1) }
}

impl Destroy for ArrayPattern {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ArrayPattern::destroy(this) }
}

impl ArrayPattern {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(NodeKind::ArrayPattern), elements: VectorExpressionPtrAllocator::new() }
    }
}

impl New_2 for ArrayPattern {
    #[inline(always)]
    unsafe fn new() -> Self { ArrayPattern::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RestElement {
    pub base: Expression,
    pub argument: *mut Expression,
}

impl RestElement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(NodeKind::RestElement), argument: std::ptr::null_mut::<Expression>() }
    }

    pub const KIND: NodeKind = NodeKind::RestElement;
}

impl New for RestElement {
    #[inline(always)]
    unsafe fn new() -> Self { RestElement::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssignmentPattern {
    pub base: Expression,
    pub left: *mut Expression,
    pub right: *mut Expression,
}

impl AssignmentPattern {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::AssignmentPattern),
            left: std::ptr::null_mut::<Expression>(),
            right: std::ptr::null_mut::<Expression>(),
        }
    }

    pub const KIND: NodeKind = NodeKind::AssignmentPattern;
}

impl New for AssignmentPattern {
    #[inline(always)]
    unsafe fn new() -> Self { AssignmentPattern::new() }
}

/// `%Name(args)` with --allow-natives-syntax.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeCallExpression {
    pub base: Expression,
    /// without the '%'
    pub name: basic_string_view<i8, CharTraitsI8>,
    pub arguments: VectorExpressionPtrAllocator,
}

impl NativeCallExpression {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        (*this).name = (*p1).name;
        VectorExpressionPtrAllocator::construct_copy(&raw mut (*this).arguments, &raw const (*p1).arguments);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorExpressionPtrAllocator::destroy(&raw mut (*this).arguments); }
}

impl ConstructCopy for NativeCallExpression {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { NativeCallExpression::construct_copy(this, p1) }
}

impl Destroy for NativeCallExpression {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { NativeCallExpression::destroy(this) }
}

impl NativeCallExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::NativeCallExpression),
            name: basic_string_view::<i8, CharTraitsI8>::new(),
            arguments: VectorExpressionPtrAllocator::new(),
        }
    }
}

impl New_2 for NativeCallExpression {
    #[inline(always)]
    unsafe fn new() -> Self { NativeCallExpression::new() }
}

// --- Classes ---------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MethodDefinition {
    pub base: Node,
    pub key: *mut Expression,
    pub value: *mut FunctionExpression,
    pub method_kind: MethodKind,
    pub computed: bool,
    pub is_static: bool,
}

impl MethodDefinition {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(NodeKind::MethodDefinition),
            key: std::ptr::null_mut::<Expression>(),
            value: std::ptr::null_mut::<FunctionExpression>(),
            method_kind: MethodKind::Method,
            computed: false,
            is_static: false,
        }
    }

    pub const KIND: NodeKind = NodeKind::MethodDefinition;
}

impl New for MethodDefinition {
    #[inline(always)]
    unsafe fn new() -> Self { MethodDefinition::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDefinition {
    pub base: Node,
    pub key: *mut Expression,
    /// nullable
    pub value: *mut Expression,
    pub computed: bool,
    pub is_static: bool,
    /// `accessor x = 1;` auto-accessor (decorators proposal, --js-decorators).
    pub is_auto_accessor: bool,
}

impl PropertyDefinition {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(NodeKind::PropertyDefinition),
            key: std::ptr::null_mut::<Expression>(),
            value: std::ptr::null_mut::<Expression>(),
            computed: false,
            is_static: false,
            is_auto_accessor: false,
        }
    }

    pub const KIND: NodeKind = NodeKind::PropertyDefinition;
}

impl New for PropertyDefinition {
    #[inline(always)]
    unsafe fn new() -> Self { PropertyDefinition::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticBlock {
    pub base: Node,
    pub body: VectorStatementPtrAllocator,
}

impl StaticBlock {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut Node) = (*p1).base;
        VectorStatementPtrAllocator::construct_copy(&raw mut (*this).body, &raw const (*p1).body);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorStatementPtrAllocator::destroy(&raw mut (*this).body); }
}

impl ConstructCopy for StaticBlock {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { StaticBlock::construct_copy(this, p1) }
}

impl Destroy for StaticBlock {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { StaticBlock::destroy(this) }
}

impl StaticBlock {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Node::new(NodeKind::StaticBlock), body: VectorStatementPtrAllocator::new() }
    }
}

impl New_2 for StaticBlock {
    #[inline(always)]
    unsafe fn new() -> Self { StaticBlock::new() }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassBody {
    pub base: Node,
    /// MethodDefinition/PropertyDefinition/StaticBlock
    pub members: VectorNodePtrAllocator,
}

impl ClassBody {
    #[inline]
    pub unsafe fn construct_copy(this: *mut Self, p1: *const Self) {
        *(this as *mut Node) = (*p1).base;
        VectorNodePtrAllocator::construct_copy(&raw mut (*this).members, &raw const (*p1).members);
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { VectorNodePtrAllocator::destroy(&raw mut (*this).members); }
}

impl ConstructCopy for ClassBody {
    #[inline(always)]
    unsafe fn construct_copy(this: *mut Self, p1: *const Self) { ClassBody::construct_copy(this, p1) }
}

impl Destroy for ClassBody {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { ClassBody::destroy(this) }
}

impl ClassBody {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Node::new(NodeKind::ClassBody), members: VectorNodePtrAllocator::new() }
    }

    pub const KIND: NodeKind = NodeKind::ClassBody;
}

impl New_2 for ClassBody {
    #[inline(always)]
    unsafe fn new() -> Self { ClassBody::new() }
}

/// Calls `f(Node*)` for every non-null child, in source order.
pub unsafe fn for_each_child<F: Copy>(node: *mut Node, f: *mut F)
where
    F: Call,
{
    for_each_child_slot::<ForEachChildClosure<F>>(node, &mut ForEachChildClosure::<F> { f });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachChildClosure<F> {
    pub f: *mut F,
}

impl<F: Copy> ForEachChildClosure<F> {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node)
    where
        F: Call,
    {
        if !(*slot).is_null() {
            <F as Call>::call((*this).f, *slot);
        }
    }
}

pub type ForEachChildClosureWalkClosure_6 =
    ForEachChildClosure<WalkClosure<*mut ValueExpressionsClosure, ValueExpressionsClosure>>;

pub type ForEachChildClosureWalkClosure_9 =
    ForEachChildClosure<WalkClosure<*mut SpliceMutatorSpliceClosure_5, SpliceMutatorSpliceClosure_5>>;

pub type ForEachChildClosureWalkClosure_7 =
    ForEachChildClosure<WalkClosure<*mut SpliceMutatorSpliceClosure_3, SpliceMutatorSpliceClosure_3>>;

pub type ForEachChildClosureWalkClosure_3 = ForEachChildClosure<WalkClosure<*mut UsesClosure, UsesClosure>>;

pub type ForEachChildClosureWalkClosure_18 =
    ForEachChildClosure<WalkClosure<*mut CountNodesClosure, CountNodesClosure>>;

pub type ForEachChildClosureWalkClosure_14 = ForEachChildClosure<WalkClosure<*mut FindNodeClosure, FindNodeClosure>>;

pub type ForEachChildClosureWalkClosure_12 = ForEachChildClosure<WalkClosure<*mut MentionsClosure, MentionsClosure>>;

pub type ForEachChildClosureWalkClosure_21 =
    ForEachChildClosure<WalkClosure<*mut BuilderBuildParentMapClosure, BuilderBuildParentMapClosure>>;

pub type ForEachChildClosureWalkClosure_15 =
    ForEachChildClosure<WalkClosure<*mut GeneratedKindsClosure, GeneratedKindsClosure>>;

pub type ForEachChildClosureWalkClosure_4 =
    ForEachChildClosure<WalkClosure<ForEachStatementListClosure<SlotOfClosure>>>;

pub type ForEachChildClosureWalkClosure_10 =
    ForEachChildClosure<WalkClosure<*mut ScopeBuilderFillMissingScopesClosure, ScopeBuilderFillMissingScopesClosure>>;

pub type ForEachChildClosureWalkClosure_20 =
    ForEachChildClosure<WalkClosure<*mut MemberSlotsClosure, MemberSlotsClosure>>;

pub type ForEachChildClosureWalkClosure =
    ForEachChildClosure<WalkClosure<*mut BuilderEscapingBindingsClosure, BuilderEscapingBindingsClosure>>;

pub type ForEachChildClosureWalkClosure_17 =
    ForEachChildClosure<WalkClosure<*mut SpliceMutatorSpliceClosure_4, SpliceMutatorSpliceClosure_4>>;

pub type ForEachChildClosureWalkClosure_16 = ForEachChildClosure<
    WalkClosure<*mut UsesPrivateNameOfEnclosingClassClosure, UsesPrivateNameOfEnclosingClassClosure>,
>;

pub type ForEachChildClosureWalkClosure_5 = ForEachChildClosure<WalkClosure<*mut CollectClosure, CollectClosure>>;

pub type ForEachChildClosureWalkClosure_11 =
    ForEachChildClosure<WalkClosure<*mut SpliceMutatorSpliceClosure, SpliceMutatorSpliceClosure>>;

pub type ForEachChildClosureWalkClosure_13 = ForEachChildClosure<WalkClosure<*mut AnchorClosure, AnchorClosure>>;

pub type ForEachChildClosureWalkClosure_2 =
    ForEachChildClosure<WalkClosure<ForEachStatementListClosure<StatementSlotsClosure>>>;

pub type ForEachChildClosureWalkClosure_19 =
    ForEachChildClosure<WalkClosure<*mut SpliceMutatorSpliceClosure_2, SpliceMutatorSpliceClosure_2>>;

pub type ForEachChildClosureWalkClosure_8 =
    ForEachChildClosure<WalkClosure<ForEachStatementListClosure<InsertionSlotsClosure>>>;

impl<F: Copy> Call_2 for ForEachChildClosure<F>
where
    F: Call,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, slot: *mut *mut Node) { ForEachChildClosure::<F>::call(this, slot) }
}

/// Pre-order traversal of the whole subtree; `f(Node*)` returns false to skip
/// the node's children.
pub unsafe fn walk<T: Copy, F: Copy>(node: *mut Node, f: *mut T)
where
    T: selftest_selection::Call_2,
{
    if node.is_null() {
        return;
    }
    if !<T as selftest_selection::Call_2>::call(f, node) {
        return;
    }
    for_each_child::<WalkClosure<F, T>>(node, &mut WalkClosure::<F, T> { f, _of: std::marker::PhantomData });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WalkClosure<F, T = F> {
    pub f: *mut T,
    pub _of: std::marker::PhantomData<F>,
}

impl<F: Copy, T: Copy> WalkClosure<F, T> {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node)
    where
        T: selftest_selection::Call_2,
    {
        walk::<T, *mut T>(child, (*this).f);
    }
}

pub type WalkClosureForEachStatementListClosure_3 =
    WalkClosure<*mut ForEachStatementListClosure<SlotOfClosure>, ForEachStatementListClosure<SlotOfClosure>>;

pub type WalkClosureForEachStatementListClosure = WalkClosure<
    *mut ForEachStatementListClosure<StatementSlotsClosure>,
    ForEachStatementListClosure<StatementSlotsClosure>,
>;

pub type WalkClosureForEachStatementListClosure_2 = WalkClosure<
    *mut ForEachStatementListClosure<InsertionSlotsClosure>,
    ForEachStatementListClosure<InsertionSlotsClosure>,
>;

impl<F: Copy, T: Copy> Call for WalkClosure<F, T>
where
    T: selftest_selection::Call_2,
{
    #[inline(always)]
    unsafe fn call(this: *const Self, child: *mut Node) { WalkClosure::<F, T>::call(this, child) }
}

pub unsafe fn node_kind_name(kind: NodeKind) -> *const i8 {
    match kind {
        NodeKind::ExpressionStatement => c"ExpressionStatement".as_ptr(),
        NodeKind::BlockStatement => c"BlockStatement".as_ptr(),
        NodeKind::EmptyStatement => c"EmptyStatement".as_ptr(),
        NodeKind::DebuggerStatement => c"DebuggerStatement".as_ptr(),
        NodeKind::WithStatement => c"WithStatement".as_ptr(),
        NodeKind::ReturnStatement => c"ReturnStatement".as_ptr(),
        NodeKind::LabeledStatement => c"LabeledStatement".as_ptr(),
        NodeKind::BreakStatement => c"BreakStatement".as_ptr(),
        NodeKind::ContinueStatement => c"ContinueStatement".as_ptr(),
        NodeKind::IfStatement => c"IfStatement".as_ptr(),
        NodeKind::SwitchStatement => c"SwitchStatement".as_ptr(),
        NodeKind::ThrowStatement => c"ThrowStatement".as_ptr(),
        NodeKind::TryStatement => c"TryStatement".as_ptr(),
        NodeKind::WhileStatement => c"WhileStatement".as_ptr(),
        NodeKind::DoWhileStatement => c"DoWhileStatement".as_ptr(),
        NodeKind::ForStatement => c"ForStatement".as_ptr(),
        NodeKind::ForInStatement => c"ForInStatement".as_ptr(),
        NodeKind::ForOfStatement => c"ForOfStatement".as_ptr(),
        NodeKind::FunctionDeclaration => c"FunctionDeclaration".as_ptr(),
        NodeKind::VariableDeclaration => c"VariableDeclaration".as_ptr(),
        NodeKind::ClassDeclaration => c"ClassDeclaration".as_ptr(),
        NodeKind::Identifier => c"Identifier".as_ptr(),
        NodeKind::PrivateIdentifier => c"PrivateIdentifier".as_ptr(),
        NodeKind::NullLiteral => c"NullLiteral".as_ptr(),
        NodeKind::BooleanLiteral => c"BooleanLiteral".as_ptr(),
        NodeKind::NumericLiteral => c"NumericLiteral".as_ptr(),
        NodeKind::BigIntLiteral => c"BigIntLiteral".as_ptr(),
        NodeKind::StringLiteral => c"StringLiteral".as_ptr(),
        NodeKind::RegExpLiteral => c"RegExpLiteral".as_ptr(),
        NodeKind::ThisExpression => c"ThisExpression".as_ptr(),
        NodeKind::Super => c"Super".as_ptr(),
        NodeKind::ArrayExpression => c"ArrayExpression".as_ptr(),
        NodeKind::ObjectExpression => c"ObjectExpression".as_ptr(),
        NodeKind::FunctionExpression => c"FunctionExpression".as_ptr(),
        NodeKind::ArrowFunctionExpression => c"ArrowFunctionExpression".as_ptr(),
        NodeKind::ClassExpression => c"ClassExpression".as_ptr(),
        NodeKind::UnaryExpression => c"UnaryExpression".as_ptr(),
        NodeKind::UpdateExpression => c"UpdateExpression".as_ptr(),
        NodeKind::BinaryExpression => c"BinaryExpression".as_ptr(),
        NodeKind::LogicalExpression => c"LogicalExpression".as_ptr(),
        NodeKind::AssignmentExpression => c"AssignmentExpression".as_ptr(),
        NodeKind::MemberExpression => c"MemberExpression".as_ptr(),
        NodeKind::ConditionalExpression => c"ConditionalExpression".as_ptr(),
        NodeKind::CallExpression => c"CallExpression".as_ptr(),
        NodeKind::NewExpression => c"NewExpression".as_ptr(),
        NodeKind::SequenceExpression => c"SequenceExpression".as_ptr(),
        NodeKind::YieldExpression => c"YieldExpression".as_ptr(),
        NodeKind::AwaitExpression => c"AwaitExpression".as_ptr(),
        NodeKind::TemplateLiteral => c"TemplateLiteral".as_ptr(),
        NodeKind::TaggedTemplateExpression => c"TaggedTemplateExpression".as_ptr(),
        NodeKind::MetaProperty => c"MetaProperty".as_ptr(),
        NodeKind::ImportExpression => c"ImportExpression".as_ptr(),
        NodeKind::ChainExpression => c"ChainExpression".as_ptr(),
        NodeKind::SpreadElement => c"SpreadElement".as_ptr(),
        NodeKind::ObjectPattern => c"ObjectPattern".as_ptr(),
        NodeKind::ArrayPattern => c"ArrayPattern".as_ptr(),
        NodeKind::RestElement => c"RestElement".as_ptr(),
        NodeKind::AssignmentPattern => c"AssignmentPattern".as_ptr(),
        NodeKind::NativeCallExpression => c"NativeCallExpression".as_ptr(),
        NodeKind::Program => c"Program".as_ptr(),
        NodeKind::VariableDeclarator => c"VariableDeclarator".as_ptr(),
        NodeKind::SwitchCase => c"SwitchCase".as_ptr(),
        NodeKind::CatchClause => c"CatchClause".as_ptr(),
        NodeKind::Property => c"Property".as_ptr(),
        NodeKind::ClassBody => c"ClassBody".as_ptr(),
        NodeKind::MethodDefinition => c"MethodDefinition".as_ptr(),
        NodeKind::PropertyDefinition => c"PropertyDefinition".as_ptr(),
        NodeKind::StaticBlock => c"StaticBlock".as_ptr(),
        NodeKind::TemplateElement => c"TemplateElement".as_ptr(),
    }
}

pub unsafe fn is_statement_kind(kind: NodeKind) -> bool {
    match kind {
        NodeKind::ExpressionStatement
        | NodeKind::BlockStatement
        | NodeKind::EmptyStatement
        | NodeKind::DebuggerStatement
        | NodeKind::WithStatement
        | NodeKind::ReturnStatement
        | NodeKind::LabeledStatement
        | NodeKind::BreakStatement
        | NodeKind::ContinueStatement
        | NodeKind::IfStatement
        | NodeKind::SwitchStatement
        | NodeKind::ThrowStatement
        | NodeKind::TryStatement
        | NodeKind::WhileStatement
        | NodeKind::DoWhileStatement
        | NodeKind::ForStatement
        | NodeKind::ForInStatement
        | NodeKind::ForOfStatement
        | NodeKind::FunctionDeclaration
        | NodeKind::VariableDeclaration
        | NodeKind::ClassDeclaration => true,
        _ => false,
    }
}

pub unsafe fn is_expression_kind(kind: NodeKind) -> bool {
    match kind {
        NodeKind::Identifier
        | NodeKind::PrivateIdentifier
        | NodeKind::NullLiteral
        | NodeKind::BooleanLiteral
        | NodeKind::NumericLiteral
        | NodeKind::BigIntLiteral
        | NodeKind::StringLiteral
        | NodeKind::RegExpLiteral
        | NodeKind::ThisExpression
        | NodeKind::Super
        | NodeKind::ArrayExpression
        | NodeKind::ObjectExpression
        | NodeKind::FunctionExpression
        | NodeKind::ArrowFunctionExpression
        | NodeKind::ClassExpression
        | NodeKind::UnaryExpression
        | NodeKind::UpdateExpression
        | NodeKind::BinaryExpression
        | NodeKind::LogicalExpression
        | NodeKind::AssignmentExpression
        | NodeKind::MemberExpression
        | NodeKind::ConditionalExpression
        | NodeKind::CallExpression
        | NodeKind::NewExpression
        | NodeKind::SequenceExpression
        | NodeKind::YieldExpression
        | NodeKind::AwaitExpression
        | NodeKind::TemplateLiteral
        | NodeKind::TaggedTemplateExpression
        | NodeKind::MetaProperty
        | NodeKind::ImportExpression
        | NodeKind::ChainExpression
        | NodeKind::SpreadElement
        | NodeKind::ObjectPattern
        | NodeKind::ArrayPattern
        | NodeKind::RestElement
        | NodeKind::AssignmentPattern
        | NodeKind::NativeCallExpression => true,
        _ => false,
    }
}

impl Node {
    /// ObjectPattern/ArrayPattern/AssignmentPattern/Rest
    pub unsafe fn is_pattern(this: *const Self) -> bool {
        match (*this).kind {
            NodeKind::ObjectPattern | NodeKind::ArrayPattern | NodeKind::AssignmentPattern | NodeKind::RestElement => {
                true
            }
            _ => false,
        }
    }

    /// FunctionDeclaration/FunctionExpression/Arrow
    pub unsafe fn is_function(this: *const Self) -> bool {
        match (*this).kind {
            NodeKind::FunctionDeclaration | NodeKind::FunctionExpression | NodeKind::ArrowFunctionExpression => true,
            _ => false,
        }
    }

    /// ClassDeclaration/ClassExpression
    pub unsafe fn is_class(this: *const Self) -> bool {
        matches!((*this).kind, NodeKind::ClassDeclaration | NodeKind::ClassExpression)
    }
}

pub unsafe fn operator_text(op: UnaryOp) -> *const i8 {
    match op {
        UnaryOp::Minus => c"-".as_ptr(),
        UnaryOp::Plus => c"+".as_ptr(),
        UnaryOp::Not => c"!".as_ptr(),
        UnaryOp::BitNot => c"~".as_ptr(),
        UnaryOp::Typeof => c"typeof".as_ptr(),
        UnaryOp::Void => c"void".as_ptr(),
        UnaryOp::Delete => c"delete".as_ptr(),
    }
}

pub unsafe fn operator_text_update_op(op: UpdateOp) -> *const i8 {
    match op {
        UpdateOp::Increment => c"++".as_ptr(),
        UpdateOp::Decrement => c"--".as_ptr(),
    }
}

pub unsafe fn operator_text_binary_op(op: BinaryOp) -> *const i8 {
    match op {
        BinaryOp::Eq => c"==".as_ptr(),
        BinaryOp::NotEq => c"!=".as_ptr(),
        BinaryOp::StrictEq => c"===".as_ptr(),
        BinaryOp::StrictNotEq => c"!==".as_ptr(),
        BinaryOp::LessThan => c"<".as_ptr(),
        BinaryOp::LessThanEq => c"<=".as_ptr(),
        BinaryOp::GreaterThan => c">".as_ptr(),
        BinaryOp::GreaterThanEq => c">=".as_ptr(),
        BinaryOp::ShiftLeft => c"<<".as_ptr(),
        BinaryOp::ShiftRight => c">>".as_ptr(),
        BinaryOp::ShiftRightLogical => c">>>".as_ptr(),
        BinaryOp::Add => c"+".as_ptr(),
        BinaryOp::Sub => c"-".as_ptr(),
        BinaryOp::Mul => c"*".as_ptr(),
        BinaryOp::Div => c"/".as_ptr(),
        BinaryOp::Mod => c"%".as_ptr(),
        BinaryOp::Exp => c"**".as_ptr(),
        BinaryOp::BitOr => c"|".as_ptr(),
        BinaryOp::BitXor => c"^".as_ptr(),
        BinaryOp::BitAnd => c"&".as_ptr(),
        BinaryOp::In => c"in".as_ptr(),
        BinaryOp::Instanceof => c"instanceof".as_ptr(),
    }
}

pub unsafe fn operator_text_logical_op(op: LogicalOp) -> *const i8 {
    match op {
        LogicalOp::Or => c"||".as_ptr(),
        LogicalOp::And => c"&&".as_ptr(),
        LogicalOp::Nullish => c"??".as_ptr(),
    }
}

pub unsafe fn operator_text_assign_op(op: AssignOp) -> *const i8 {
    match op {
        AssignOp::Assign => c"=".as_ptr(),
        AssignOp::AddAssign => c"+=".as_ptr(),
        AssignOp::SubAssign => c"-=".as_ptr(),
        AssignOp::MulAssign => c"*=".as_ptr(),
        AssignOp::DivAssign => c"/=".as_ptr(),
        AssignOp::ModAssign => c"%=".as_ptr(),
        AssignOp::ExpAssign => c"**=".as_ptr(),
        AssignOp::ShiftLeftAssign => c"<<=".as_ptr(),
        AssignOp::ShiftRightAssign => c">>=".as_ptr(),
        AssignOp::ShiftRightLogicalAssign => c">>>=".as_ptr(),
        AssignOp::BitOrAssign => c"|=".as_ptr(),
        AssignOp::BitXorAssign => c"^=".as_ptr(),
        AssignOp::BitAndAssign => c"&=".as_ptr(),
        AssignOp::OrAssign => c"||=".as_ptr(),
        AssignOp::AndAssign => c"&&=".as_ptr(),
        AssignOp::NullishAssign => c"??=".as_ptr(),
    }
}

/// Binary operator precedence (higher binds tighter), 1 = `??`, 2 = `||`,
/// 3 = `&&`, 4 = `|`, 5 = `^`, 6 = `&`, 7 = equality, 8 = relational,
/// 9 = shift, 10 = additive, 11 = multiplicative, 12 = `**`.
pub unsafe fn binary_precedence(op: BinaryOp) -> i32 {
    match op {
        BinaryOp::BitOr => 4,
        BinaryOp::BitXor => 5,
        BinaryOp::BitAnd => 6,
        BinaryOp::Eq | BinaryOp::NotEq | BinaryOp::StrictEq | BinaryOp::StrictNotEq => 7,
        BinaryOp::LessThan
        | BinaryOp::LessThanEq
        | BinaryOp::GreaterThan
        | BinaryOp::GreaterThanEq
        | BinaryOp::In
        | BinaryOp::Instanceof => 8,
        BinaryOp::ShiftLeft | BinaryOp::ShiftRight | BinaryOp::ShiftRightLogical => 9,
        BinaryOp::Add | BinaryOp::Sub => 10,
        BinaryOp::Mul | BinaryOp::Div | BinaryOp::Mod => 11,
        BinaryOp::Exp => 12,
    }
}

pub unsafe fn logical_precedence(op: LogicalOp) -> i32 {
    match op {
        LogicalOp::Nullish => 1,
        LogicalOp::Or => 2,
        LogicalOp::And => 3,
    }
}

pub unsafe fn variable_kind_text(kind: VariableKind) -> *const i8 {
    match kind {
        VariableKind::Var => c"var".as_ptr(),
        VariableKind::Let => c"let".as_ptr(),
        VariableKind::Const => c"const".as_ptr(),
        VariableKind::Using => c"using".as_ptr(),
        VariableKind::AwaitUsing => c"await using".as_ptr(),
    }
}

// ---------------------------------------------------------------------------
// Helpers.

/// Returns the FunctionData of a function-like node, or nullptr.
pub unsafe fn as_function_data(node: *mut Node) -> *mut FunctionData {
    if node.is_null() {
        return std::ptr::null_mut::<FunctionData>();
    }
    match (*node).kind {
        NodeKind::FunctionDeclaration => {
            let p_ = Node::cast::<FunctionDeclaration>(node);
            if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_function_data }
        }
        NodeKind::FunctionExpression => {
            let p_ = Node::cast::<FunctionExpression>(node);
            if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_function_data }
        }
        NodeKind::ArrowFunctionExpression => {
            let p_ = Node::cast::<ArrowFunctionExpression>(node);
            if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_function_data }
        }
        _ => std::ptr::null_mut::<FunctionData>(),
    }
}

pub unsafe fn as_function_data_2(node: *const Node) -> *const FunctionData { as_function_data(node as *mut Node) }

pub unsafe fn as_class_data(node: *mut Node) -> *mut ClassData {
    if node.is_null() {
        return std::ptr::null_mut::<ClassData>();
    }
    match (*node).kind {
        NodeKind::ClassDeclaration => {
            let p_ = Node::cast::<ClassDeclaration>(node);
            if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_class_data }
        }
        NodeKind::ClassExpression => {
            let p_ = Node::cast::<ClassExpression>(node);
            if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_class_data }
        }
        _ => std::ptr::null_mut::<ClassData>(),
    }
}

pub unsafe fn as_class_data_2(node: *const Node) -> *const ClassData { as_class_data(node as *mut Node) }

pub unsafe fn count_nodes(node: *const Node) -> usize {
    let mut count: usize = 0;
    walk::<CountNodesClosure, CountNodesClosure>(node as *mut Node, &mut CountNodesClosure { count: &raw mut count });
    count
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountNodesClosure {
    pub count: *mut usize,
}

impl CountNodesClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, visited: *mut Node) -> bool {
        *(*this).count = (*(*this).count).wrapping_add(1);
        true
    }
}

impl selftest_selection::Call_2 for CountNodesClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, visited: *mut Node) -> bool { CountNodesClosure::call(this, visited) }
}

// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/ast.cc, experimental/redline/fast/ast.h

use crate::experimental::redline::fast::arena::{Destroy, New, NewCopy, New_2};
use crate::experimental::redline::fast::ast_visit::for_each_child_slot;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;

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
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::TemplateElement as u8 {
            rt::no_enumerator();
        }
        unsafe { std::mem::transmute(number) }
    }
}

pub const NUM_NODE_KINDS: i32 = 69;

impl UnaryOp {
    // The one with this number. There has to be one.
    #[inline(always)]
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Delete as u8 {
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
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Instanceof as u8 {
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
    pub const fn from_raw(number: u8) -> Self {
        if number > Self::Nullish as u8 {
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
    pub unsafe fn is<const N: u8>(self) -> bool { self.kind == NodeKind::from_raw(N) }

    #[inline]
    pub unsafe fn as_mut<T: Copy, const N: u8>(this: *mut Self) -> *mut T {
        if (*this).kind == NodeKind::from_raw(N) { this as *mut T } else { std::ptr::null_mut::<T>() }
    }

    #[inline]
    pub unsafe fn as_<T: Copy, const N: u8>(this: *const Self) -> *const T {
        if (*this).kind == NodeKind::from_raw(N) { this as *const T } else { std::ptr::null::<T>() }
    }

    #[inline]
    pub unsafe fn cast_mut<T: Copy>(this: *mut Self) -> *mut T { this as *mut T }

    #[inline]
    pub unsafe fn cast<T: Copy>(this: *const Self) -> *const T { this as *const T }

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
    pub body: vector<*mut Statement, allocator<*mut Statement>>,
    /// has a "use strict" directive
    pub strict: bool,
}

impl Program {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base: (*other).base,
            body: vector::<*mut Statement, allocator<*mut Statement>>::new_copy(&raw const (*other).body),
            strict: (*other).strict,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut Statement, allocator<*mut Statement>>::destroy(&raw mut (*this).body);
    }
}

rt::forward!(Program as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
rt::forward!(Program as Destroy: destroy(this: *mut Self) = Self::destroy);

impl Program {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(NodeKind::Program),
            body: vector::<*mut Statement, allocator<*mut Statement>>::new(),
            strict: false,
        }
    }

    pub const KIND: NodeKind = NodeKind::Program;
}

rt::forward!(Program as New_2: new() -> Self = Self::new);

// --- Statements ------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionStatement {
    pub base: Statement,
    pub expression: *mut Expression,
    /// For directive prologue entries (e.g. "use strict"): the raw string
    /// literal text without quotes. Empty for ordinary statements.
    pub directive: string_view,
    pub is_directive: bool,
}

impl ExpressionStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::ExpressionStatement),
            expression: std::ptr::null_mut::<Expression>(),
            directive: string_view::new(),
            is_directive: false,
        }
    }

    pub const KIND: NodeKind = NodeKind::ExpressionStatement;
}

rt::forward!(ExpressionStatement as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockStatement {
    pub base: Statement,
    pub body: vector<*mut Statement, allocator<*mut Statement>>,
}

impl BlockStatement {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base: (*other).base,
            body: vector::<*mut Statement, allocator<*mut Statement>>::new_copy(&raw const (*other).body),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut Statement, allocator<*mut Statement>>::destroy(&raw mut (*this).body);
    }
}

rt::forward!(BlockStatement as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
rt::forward!(BlockStatement as Destroy: destroy(this: *mut Self) = Self::destroy);

impl BlockStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::BlockStatement),
            body: vector::<*mut Statement, allocator<*mut Statement>>::new(),
        }
    }

    pub const KIND: NodeKind = NodeKind::BlockStatement;
}

rt::forward!(BlockStatement as New_2: new() -> Self = Self::new);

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

rt::forward!(EmptyStatement as New: new() -> Self = Self::new);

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

rt::forward!(DebuggerStatement as New: new() -> Self = Self::new);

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

rt::forward!(WithStatement as New: new() -> Self = Self::new);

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

rt::forward!(ReturnStatement as New: new() -> Self = Self::new);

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

rt::forward!(LabeledStatement as New: new() -> Self = Self::new);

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

rt::forward!(BreakStatement as New: new() -> Self = Self::new);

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

rt::forward!(ContinueStatement as New: new() -> Self = Self::new);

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

rt::forward!(IfStatement as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchCase {
    pub base: Node,
    /// nullptr for `default:`
    pub test: *mut Expression,
    pub consequent: vector<*mut Statement, allocator<*mut Statement>>,
}

impl SwitchCase {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base: (*other).base,
            test: (*other).test,
            consequent: vector::<*mut Statement, allocator<*mut Statement>>::new_copy(&raw const (*other).consequent),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut Statement, allocator<*mut Statement>>::destroy(&raw mut (*this).consequent);
    }
}

rt::forward!(SwitchCase as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
rt::forward!(SwitchCase as Destroy: destroy(this: *mut Self) = Self::destroy);

impl SwitchCase {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(NodeKind::SwitchCase),
            test: std::ptr::null_mut::<Expression>(),
            consequent: vector::<*mut Statement, allocator<*mut Statement>>::new(),
        }
    }
}

rt::forward!(SwitchCase as New_2: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchStatement {
    pub base: Statement,
    pub discriminant: *mut Expression,
    pub cases: vector<*mut SwitchCase, allocator<*mut SwitchCase>>,
}

impl SwitchStatement {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base: (*other).base,
            discriminant: (*other).discriminant,
            cases: vector::<*mut SwitchCase, allocator<*mut SwitchCase>>::new_copy(&raw const (*other).cases),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut SwitchCase, allocator<*mut SwitchCase>>::destroy(&raw mut (*this).cases);
    }
}

rt::forward!(SwitchStatement as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
rt::forward!(SwitchStatement as Destroy: destroy(this: *mut Self) = Self::destroy);

impl SwitchStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::SwitchStatement),
            discriminant: std::ptr::null_mut::<Expression>(),
            cases: vector::<*mut SwitchCase, allocator<*mut SwitchCase>>::new(),
        }
    }
}

rt::forward!(SwitchStatement as New_2: new() -> Self = Self::new);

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

rt::forward!(ThrowStatement as New: new() -> Self = Self::new);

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

rt::forward!(CatchClause as New: new() -> Self = Self::new);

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

rt::forward!(TryStatement as New: new() -> Self = Self::new);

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

rt::forward!(WhileStatement as New: new() -> Self = Self::new);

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

rt::forward!(DoWhileStatement as New: new() -> Self = Self::new);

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

rt::forward!(ForStatement as New: new() -> Self = Self::new);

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

rt::forward!(ForInStatement as New: new() -> Self = Self::new);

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

rt::forward!(ForOfStatement as New: new() -> Self = Self::new);

/// Fields shared by all function-like nodes. Not a Node itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionData {
    /// nullable (not Node::id)
    pub name: *mut Identifier,
    /// Identifier / patterns / RestElement
    pub params: vector<*mut Expression, allocator<*mut Expression>>,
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
            params: vector::<*mut Expression, allocator<*mut Expression>>::new(),
            body: std::ptr::null_mut::<BlockStatement>(),
            expression_body: std::ptr::null_mut::<Expression>(),
            is_async: false,
            is_generator: false,
            is_arrow: false,
            strict: false,
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            name: (*other).name,
            params: vector::<*mut Expression, allocator<*mut Expression>>::new_copy(&raw const (*other).params),
            body: (*other).body,
            expression_body: (*other).expression_body,
            is_async: (*other).is_async,
            is_generator: (*other).is_generator,
            is_arrow: (*other).is_arrow,
            strict: (*other).strict,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut Expression, allocator<*mut Expression>>::destroy(&raw mut (*this).params);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionDeclaration {
    pub base_statement: Statement,
    pub base_function_data: FunctionData,
}

impl FunctionDeclaration {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base_statement: (*other).base_statement,
            base_function_data: FunctionData::new_copy(
                (other as *const u8).add(size_of::<Statement>()) as *const FunctionData
            ),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FunctionData::destroy(rt::base_after::<Statement, _, _>(this)); }
}

rt::forward!(FunctionDeclaration as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
rt::forward!(FunctionDeclaration as Destroy: destroy(this: *mut Self) = Self::destroy);

impl FunctionDeclaration {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base_statement: Statement::new(NodeKind::FunctionDeclaration), base_function_data: FunctionData::new() }
    }

    pub const KIND: NodeKind = NodeKind::FunctionDeclaration;
}

rt::forward!(FunctionDeclaration as New_2: new() -> Self = Self::new);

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

rt::forward!(VariableDeclarator as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableDeclaration {
    pub base: Statement,
    pub declaration_kind: VariableKind,
    pub declarations: vector<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>,
}

impl VariableDeclaration {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base: (*other).base,
            declaration_kind: (*other).declaration_kind,
            declarations: vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::new_copy(
                &raw const (*other).declarations,
            ),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::destroy(&raw mut (*this).declarations);
    }
}

rt::forward!(VariableDeclaration as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
rt::forward!(VariableDeclaration as Destroy: destroy(this: *mut Self) = Self::destroy);

impl VariableDeclaration {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::VariableDeclaration),
            declaration_kind: VariableKind::Var,
            declarations: vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::new(),
        }
    }

    pub const KIND: NodeKind = NodeKind::VariableDeclaration;
}

rt::forward!(VariableDeclaration as New_2: new() -> Self = Self::new);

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

rt::forward!(ClassDeclaration as New: new() -> Self = Self::new);

// --- Expressions -----------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Identifier {
    pub base: Expression,
    /// cooked (escapes resolved), UTF-8
    pub name: string_view,
}

impl Identifier {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Expression::new(NodeKind::Identifier), name: string_view::new() } }

    pub const KIND: NodeKind = NodeKind::Identifier;
}

rt::forward!(Identifier as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivateIdentifier {
    pub base: Expression,
    /// without the leading '#'
    pub name: string_view,
}

impl PrivateIdentifier {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(NodeKind::PrivateIdentifier), name: string_view::new() }
    }

    pub const KIND: NodeKind = NodeKind::PrivateIdentifier;
}

rt::forward!(PrivateIdentifier as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullLiteral {
    pub base: Expression,
}

impl NullLiteral {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Expression::new(NodeKind::NullLiteral) } }
}

rt::forward!(NullLiteral as New: new() -> Self = Self::new);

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

rt::forward!(BooleanLiteral as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumericLiteral {
    pub base: Expression,
    pub value: f64,
    /// source text when parsed, empty when synthesized
    pub raw: string_view,
}

impl NumericLiteral {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(NodeKind::NumericLiteral), value: 0.0, raw: string_view::new() }
    }

    pub const KIND: NodeKind = NodeKind::NumericLiteral;
}

rt::forward!(NumericLiteral as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntLiteral {
    pub base: Expression,
    /// including the trailing 'n'
    pub raw: string_view,
}

impl BigIntLiteral {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Expression::new(NodeKind::BigIntLiteral), raw: string_view::new() } }
}

rt::forward!(BigIntLiteral as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLiteral {
    pub base: Expression,
    /// cooked, WTF-8 (lone surrogates encoded as 3 bytes)
    pub value: string,
    /// source text including quotes, or empty
    pub raw: string_view,
}

impl StringLiteral {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self { base: (*other).base, value: string::new_copy(&raw const (*other).value), raw: (*other).raw }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).value); }
}

rt::forward!(StringLiteral as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
rt::forward!(StringLiteral as Destroy: destroy(this: *mut Self) = Self::destroy);

impl StringLiteral {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(NodeKind::StringLiteral), value: string::new(), raw: string_view::new() }
    }

    pub const KIND: NodeKind = NodeKind::StringLiteral;
}

rt::forward!(StringLiteral as New_2: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpLiteral {
    pub base: Expression,
    pub pattern: string_view,
    pub regexp_flags: string_view,
}

impl RegExpLiteral {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::RegExpLiteral),
            pattern: string_view::new(),
            regexp_flags: string_view::new(),
        }
    }
}

rt::forward!(RegExpLiteral as New: new() -> Self = Self::new);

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

rt::forward!(ThisExpression as New: new() -> Self = Self::new);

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

rt::forward!(Super as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayExpression {
    pub base: Expression,
    /// nullptr entries are holes
    pub elements: vector<*mut Expression, allocator<*mut Expression>>,
}

impl ArrayExpression {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base: (*other).base,
            elements: vector::<*mut Expression, allocator<*mut Expression>>::new_copy(&raw const (*other).elements),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut Expression, allocator<*mut Expression>>::destroy(&raw mut (*this).elements);
    }
}

rt::forward!(ArrayExpression as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
rt::forward!(ArrayExpression as Destroy: destroy(this: *mut Self) = Self::destroy);

impl ArrayExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::ArrayExpression),
            elements: vector::<*mut Expression, allocator<*mut Expression>>::new(),
        }
    }

    pub const KIND: NodeKind = NodeKind::ArrayExpression;
}

rt::forward!(ArrayExpression as New_2: new() -> Self = Self::new);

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

rt::forward!(Property as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectExpression {
    pub base: Expression,
    /// Property or SpreadElement
    pub properties: vector<*mut Node, allocator<*mut Node>>,
}

impl ObjectExpression {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base: (*other).base,
            properties: vector::<*mut Node, allocator<*mut Node>>::new_copy(&raw const (*other).properties),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut Node, allocator<*mut Node>>::destroy(&raw mut (*this).properties);
    }
}

rt::forward!(ObjectExpression as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
rt::forward!(ObjectExpression as Destroy: destroy(this: *mut Self) = Self::destroy);

impl ObjectExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::ObjectExpression),
            properties: vector::<*mut Node, allocator<*mut Node>>::new(),
        }
    }

    pub const KIND: NodeKind = NodeKind::ObjectExpression;
}

rt::forward!(ObjectExpression as New_2: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionExpression {
    pub base_expression: Expression,
    pub base_function_data: FunctionData,
}

impl FunctionExpression {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base_expression: (*other).base_expression,
            base_function_data: FunctionData::new_copy(
                (other as *const u8).add(size_of::<Expression>()) as *const FunctionData
            ),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FunctionData::destroy(rt::base_after::<Expression, _, _>(this)); }
}

rt::forward!(FunctionExpression as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
rt::forward!(FunctionExpression as Destroy: destroy(this: *mut Self) = Self::destroy);

impl FunctionExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base_expression: Expression::new(NodeKind::FunctionExpression), base_function_data: FunctionData::new() }
    }

    pub const KIND: NodeKind = NodeKind::FunctionExpression;
}

rt::forward!(FunctionExpression as New_2: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrowFunctionExpression {
    pub base_expression: Expression,
    pub base_function_data: FunctionData,
}

impl ArrowFunctionExpression {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base_expression: (*other).base_expression,
            base_function_data: FunctionData::new_copy(
                (other as *const u8).add(size_of::<Expression>()) as *const FunctionData
            ),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { FunctionData::destroy(rt::base_after::<Expression, _, _>(this)); }
}

rt::forward!(ArrowFunctionExpression as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
rt::forward!(ArrowFunctionExpression as Destroy: destroy(this: *mut Self) = Self::destroy);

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

rt::forward!(ArrowFunctionExpression as New_2: new() -> Self = Self::new);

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

rt::forward!(ClassExpression as New: new() -> Self = Self::new);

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

rt::forward!(UnaryExpression as New: new() -> Self = Self::new);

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

rt::forward!(UpdateExpression as New: new() -> Self = Self::new);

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

rt::forward!(BinaryExpression as New: new() -> Self = Self::new);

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

rt::forward!(LogicalExpression as New: new() -> Self = Self::new);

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

rt::forward!(AssignmentExpression as New: new() -> Self = Self::new);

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

rt::forward!(MemberExpression as New: new() -> Self = Self::new);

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

rt::forward!(ConditionalExpression as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallExpression {
    pub base: Expression,
    /// may be Super
    pub callee: *mut Expression,
    /// SpreadElement allowed
    pub arguments: vector<*mut Expression, allocator<*mut Expression>>,
    /// `f?.()`
    pub optional: bool,
}

impl CallExpression {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base: (*other).base,
            callee: (*other).callee,
            arguments: vector::<*mut Expression, allocator<*mut Expression>>::new_copy(&raw const (*other).arguments),
            optional: (*other).optional,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut Expression, allocator<*mut Expression>>::destroy(&raw mut (*this).arguments);
    }
}

rt::forward!(CallExpression as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
rt::forward!(CallExpression as Destroy: destroy(this: *mut Self) = Self::destroy);

impl CallExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::CallExpression),
            callee: std::ptr::null_mut::<Expression>(),
            arguments: vector::<*mut Expression, allocator<*mut Expression>>::new(),
            optional: false,
        }
    }

    pub const KIND: NodeKind = NodeKind::CallExpression;
}

rt::forward!(CallExpression as New_2: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewExpression {
    pub base: Expression,
    pub callee: *mut Expression,
    pub arguments: vector<*mut Expression, allocator<*mut Expression>>,
}

impl NewExpression {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base: (*other).base,
            callee: (*other).callee,
            arguments: vector::<*mut Expression, allocator<*mut Expression>>::new_copy(&raw const (*other).arguments),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut Expression, allocator<*mut Expression>>::destroy(&raw mut (*this).arguments);
    }
}

rt::forward!(NewExpression as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
rt::forward!(NewExpression as Destroy: destroy(this: *mut Self) = Self::destroy);

impl NewExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::NewExpression),
            callee: std::ptr::null_mut::<Expression>(),
            arguments: vector::<*mut Expression, allocator<*mut Expression>>::new(),
        }
    }

    pub const KIND: NodeKind = NodeKind::NewExpression;
}

rt::forward!(NewExpression as New_2: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceExpression {
    pub base: Expression,
    pub expressions: vector<*mut Expression, allocator<*mut Expression>>,
}

impl SequenceExpression {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base: (*other).base,
            expressions: vector::<*mut Expression, allocator<*mut Expression>>::new_copy(
                &raw const (*other).expressions,
            ),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut Expression, allocator<*mut Expression>>::destroy(&raw mut (*this).expressions);
    }
}

rt::forward!(SequenceExpression as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
rt::forward!(SequenceExpression as Destroy: destroy(this: *mut Self) = Self::destroy);

impl SequenceExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::SequenceExpression),
            expressions: vector::<*mut Expression, allocator<*mut Expression>>::new(),
        }
    }
}

rt::forward!(SequenceExpression as New_2: new() -> Self = Self::new);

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

rt::forward!(YieldExpression as New: new() -> Self = Self::new);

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

rt::forward!(AwaitExpression as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateElement {
    pub base: Node,
    pub raw: string_view,
    pub cooked: string,
    /// false for invalid escapes in tagged templates
    pub cooked_valid: bool,
    pub tail: bool,
}

impl TemplateElement {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base: (*other).base,
            raw: (*other).raw,
            cooked: string::new_copy(&raw const (*other).cooked),
            cooked_valid: (*other).cooked_valid,
            tail: (*other).tail,
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).cooked); }
}

rt::forward!(TemplateElement as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
rt::forward!(TemplateElement as Destroy: destroy(this: *mut Self) = Self::destroy);

impl TemplateElement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(NodeKind::TemplateElement),
            raw: string_view::new(),
            cooked: string::new(),
            cooked_valid: true,
            tail: false,
        }
    }
}

rt::forward!(TemplateElement as New_2: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateLiteral {
    pub base: Expression,
    /// quasis.size() == expressions.size() + 1
    pub quasis: vector<*mut TemplateElement, allocator<*mut TemplateElement>>,
    pub expressions: vector<*mut Expression, allocator<*mut Expression>>,
}

impl TemplateLiteral {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base: (*other).base,
            quasis: vector::<*mut TemplateElement, allocator<*mut TemplateElement>>::new_copy(
                &raw const (*other).quasis,
            ),
            expressions: vector::<*mut Expression, allocator<*mut Expression>>::new_copy(
                &raw const (*other).expressions,
            ),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut Expression, allocator<*mut Expression>>::destroy(&raw mut (*this).expressions);
        vector::<*mut TemplateElement, allocator<*mut TemplateElement>>::destroy(&raw mut (*this).quasis);
    }
}

rt::forward!(TemplateLiteral as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
rt::forward!(TemplateLiteral as Destroy: destroy(this: *mut Self) = Self::destroy);

impl TemplateLiteral {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::TemplateLiteral),
            quasis: vector::<*mut TemplateElement, allocator<*mut TemplateElement>>::new(),
            expressions: vector::<*mut Expression, allocator<*mut Expression>>::new(),
        }
    }

    pub const KIND: NodeKind = NodeKind::TemplateLiteral;
}

rt::forward!(TemplateLiteral as New_2: new() -> Self = Self::new);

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

rt::forward!(TaggedTemplateExpression as New: new() -> Self = Self::new);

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

rt::forward!(MetaProperty as New: new() -> Self = Self::new);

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

rt::forward!(ImportExpression as New: new() -> Self = Self::new);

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

rt::forward!(ChainExpression as New: new() -> Self = Self::new);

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

rt::forward!(SpreadElement as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPattern {
    pub base: Expression,
    /// Property (value is a pattern) or RestElement
    pub properties: vector<*mut Node, allocator<*mut Node>>,
}

impl ObjectPattern {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base: (*other).base,
            properties: vector::<*mut Node, allocator<*mut Node>>::new_copy(&raw const (*other).properties),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut Node, allocator<*mut Node>>::destroy(&raw mut (*this).properties);
    }
}

rt::forward!(ObjectPattern as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
rt::forward!(ObjectPattern as Destroy: destroy(this: *mut Self) = Self::destroy);

impl ObjectPattern {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::ObjectPattern),
            properties: vector::<*mut Node, allocator<*mut Node>>::new(),
        }
    }
}

rt::forward!(ObjectPattern as New_2: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayPattern {
    pub base: Expression,
    /// nullptr entries are holes
    pub elements: vector<*mut Expression, allocator<*mut Expression>>,
}

impl ArrayPattern {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base: (*other).base,
            elements: vector::<*mut Expression, allocator<*mut Expression>>::new_copy(&raw const (*other).elements),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut Expression, allocator<*mut Expression>>::destroy(&raw mut (*this).elements);
    }
}

rt::forward!(ArrayPattern as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
rt::forward!(ArrayPattern as Destroy: destroy(this: *mut Self) = Self::destroy);

impl ArrayPattern {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::ArrayPattern),
            elements: vector::<*mut Expression, allocator<*mut Expression>>::new(),
        }
    }
}

rt::forward!(ArrayPattern as New_2: new() -> Self = Self::new);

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

rt::forward!(RestElement as New: new() -> Self = Self::new);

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

rt::forward!(AssignmentPattern as New: new() -> Self = Self::new);

/// `%Name(args)` with --allow-natives-syntax.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeCallExpression {
    pub base: Expression,
    /// without the '%'
    pub name: string_view,
    pub arguments: vector<*mut Expression, allocator<*mut Expression>>,
}

impl NativeCallExpression {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base: (*other).base,
            name: (*other).name,
            arguments: vector::<*mut Expression, allocator<*mut Expression>>::new_copy(&raw const (*other).arguments),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut Expression, allocator<*mut Expression>>::destroy(&raw mut (*this).arguments);
    }
}

rt::forward!(NativeCallExpression as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
rt::forward!(NativeCallExpression as Destroy: destroy(this: *mut Self) = Self::destroy);

impl NativeCallExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::NativeCallExpression),
            name: string_view::new(),
            arguments: vector::<*mut Expression, allocator<*mut Expression>>::new(),
        }
    }
}

rt::forward!(NativeCallExpression as New_2: new() -> Self = Self::new);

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

rt::forward!(MethodDefinition as New: new() -> Self = Self::new);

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

rt::forward!(PropertyDefinition as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticBlock {
    pub base: Node,
    pub body: vector<*mut Statement, allocator<*mut Statement>>,
}

impl StaticBlock {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base: (*other).base,
            body: vector::<*mut Statement, allocator<*mut Statement>>::new_copy(&raw const (*other).body),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut Statement, allocator<*mut Statement>>::destroy(&raw mut (*this).body);
    }
}

rt::forward!(StaticBlock as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
rt::forward!(StaticBlock as Destroy: destroy(this: *mut Self) = Self::destroy);

impl StaticBlock {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(NodeKind::StaticBlock),
            body: vector::<*mut Statement, allocator<*mut Statement>>::new(),
        }
    }
}

rt::forward!(StaticBlock as New_2: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassBody {
    pub base: Node,
    /// MethodDefinition/PropertyDefinition/StaticBlock
    pub members: vector<*mut Node, allocator<*mut Node>>,
}

impl ClassBody {
    #[inline]
    pub unsafe fn new_copy(other: *const Self) -> Self {
        Self {
            base: (*other).base,
            members: vector::<*mut Node, allocator<*mut Node>>::new_copy(&raw const (*other).members),
        }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        vector::<*mut Node, allocator<*mut Node>>::destroy(&raw mut (*this).members);
    }
}

rt::forward!(ClassBody as NewCopy: new_copy(other: *const Self) -> Self = Self::new_copy);
rt::forward!(ClassBody as Destroy: destroy(this: *mut Self) = Self::destroy);

impl ClassBody {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Node::new(NodeKind::ClassBody), members: vector::<*mut Node, allocator<*mut Node>>::new() }
    }

    pub const KIND: NodeKind = NodeKind::ClassBody;
}

rt::forward!(ClassBody as New_2: new() -> Self = Self::new);

/// Calls `f(Node*)` for every non-null child, in source order.
pub unsafe fn for_each_child(node: *mut Node, f: impl Fn(*mut Node) + Copy) {
    for_each_child_slot(node, move |slot: *mut *mut Node| {
        if !(*slot).is_null() {
            f(*slot);
        }
    });
}

/// Pre-order traversal of the whole subtree; `f(Node*)` returns false to skip
/// the node's children.
pub unsafe fn walk(node: *mut Node, f: impl Fn(*mut Node) -> bool + Copy) {
    if node.is_null() {
        return;
    }
    if !f(node) {
        return;
    }
    for_each_child(node, move |child: *mut Node| {
        walk(child, f);
    });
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
pub unsafe fn as_function_data_mut(node: *mut Node) -> *mut FunctionData {
    if node.is_null() {
        return std::ptr::null_mut::<FunctionData>();
    }
    match (*node).kind {
        NodeKind::FunctionDeclaration => {
            let p_ = Node::cast_mut::<FunctionDeclaration>(node);
            if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { rt::base_after::<Statement, _, _>(p_) }
        }
        NodeKind::FunctionExpression => {
            let p_ = Node::cast_mut::<FunctionExpression>(node);
            if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { rt::base_after::<Expression, _, _>(p_) }
        }
        NodeKind::ArrowFunctionExpression => {
            let p_ = Node::cast_mut::<ArrowFunctionExpression>(node);
            if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { rt::base_after::<Expression, _, _>(p_) }
        }
        _ => std::ptr::null_mut::<FunctionData>(),
    }
}

pub unsafe fn as_function_data(node: *const Node) -> *const FunctionData { as_function_data_mut(node as *mut Node) }

pub unsafe fn as_class_data_mut(node: *mut Node) -> *mut ClassData {
    if node.is_null() {
        return std::ptr::null_mut::<ClassData>();
    }
    match (*node).kind {
        NodeKind::ClassDeclaration => {
            let p_ = Node::cast_mut::<ClassDeclaration>(node);
            if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { rt::base_after::<Statement, _, _>(p_) }
        }
        NodeKind::ClassExpression => {
            let p_ = Node::cast_mut::<ClassExpression>(node);
            if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { rt::base_after::<Expression, _, _>(p_) }
        }
        _ => std::ptr::null_mut::<ClassData>(),
    }
}

pub unsafe fn as_class_data(node: *const Node) -> *const ClassData { as_class_data_mut(node as *mut Node) }

pub unsafe fn count_nodes(node: *const Node) -> usize {
    let mut count: usize = 0;
    walk(node as *mut Node, {
        let count = &raw mut count;
        move |visited: *mut Node| -> bool {
            *count = (*count).wrapping_add(1);
            true
        }
    });
    count
}

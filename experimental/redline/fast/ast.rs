// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/ast.cc, experimental/redline/fast/ast.h

use crate::experimental::redline::fast::arena::New;
use crate::experimental::redline::fast::ast_visit::for_each_child_slot;
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::string_view;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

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
    pub unsafe fn as_mut<T: Copy, const N: u8>(&self) -> Ptr<T> {
        if self.kind == NodeKind::from_raw(N) { self.p().cast() } else { Ptr::null() }
    }

    #[inline]
    pub unsafe fn as_<T: Copy, const N: u8>(&self) -> Ptr<T> {
        if self.kind == NodeKind::from_raw(N) { self.p().cast() } else { Ptr::null() }
    }

    #[inline]
    pub unsafe fn cast_mut<T: Copy>(&self) -> Ptr<T> { self.p().cast() }

    #[inline]
    pub unsafe fn cast<T: Copy>(&self) -> Ptr<T> { self.p().cast() }

    #[inline]
    pub unsafe fn is_statement(self) -> bool { is_statement_kind(self.kind) }

    #[inline]
    pub unsafe fn is_expression(self) -> bool { is_expression_kind(self.kind) }

    #[inline]
    pub unsafe fn kind_name(self) -> Ptr<i8> { node_kind_name(self.kind) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Statement {
    pub base: Node,
}

rt::derives!(Statement, base: Node);

impl Statement {
    #[inline]
    pub unsafe fn new(p1: NodeKind) -> Self { Self { base: Node::new(p1) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Expression {
    pub base: Node,
}

rt::derives!(Expression, base: Node);

impl Expression {
    #[inline]
    pub unsafe fn new(p1: NodeKind) -> Self { Self { base: Node::new(p1) } }
}

// --- Program ---------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Program {
    pub base: Node,
    pub body: vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
    /// has a "use strict" directive
    pub strict: bool,
}

rt::derives!(Program, base: Node);

impl Program {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { base: other.base, body: vector::new_copy(other.body.p()), strict: other.strict }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.body.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(NodeKind::Program),
            body: vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new(),
            strict: false,
        }
    }

    pub const KIND: NodeKind = NodeKind::Program;
}

// --- Statements ------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionStatement {
    pub base: Statement,
    pub expression: Ptr<Expression>,
    /// For directive prologue entries (e.g. "use strict"): the raw string
    /// literal text without quotes. Empty for ordinary statements.
    pub directive: string_view,
    pub is_directive: bool,
}

rt::derives!(ExpressionStatement, base: Statement);

impl ExpressionStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::ExpressionStatement),
            expression: Ptr::null(),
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
    pub body: vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
}

rt::derives!(BlockStatement, base: Statement);

impl BlockStatement {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { base: other.base, body: vector::new_copy(other.body.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.body.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::BlockStatement),
            body: vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new(),
        }
    }

    pub const KIND: NodeKind = NodeKind::BlockStatement;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyStatement {
    pub base: Statement,
}

rt::derives!(EmptyStatement, base: Statement);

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

rt::derives!(DebuggerStatement, base: Statement);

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
    pub object: Ptr<Expression>,
    pub body: Ptr<Statement>,
}

rt::derives!(WithStatement, base: Statement);

impl WithStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Statement::new(NodeKind::WithStatement), object: Ptr::null(), body: Ptr::null() }
    }
}

rt::forward!(WithStatement as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnStatement {
    pub base: Statement,
    /// nullable
    pub argument: Ptr<Expression>,
}

rt::derives!(ReturnStatement, base: Statement);

impl ReturnStatement {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Statement::new(NodeKind::ReturnStatement), argument: Ptr::null() } }

    pub const KIND: NodeKind = NodeKind::ReturnStatement;
}

rt::forward!(ReturnStatement as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LabeledStatement {
    pub base: Statement,
    pub label: Ptr<Identifier>,
    pub body: Ptr<Statement>,
}

rt::derives!(LabeledStatement, base: Statement);

impl LabeledStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Statement::new(NodeKind::LabeledStatement), label: Ptr::null(), body: Ptr::null() }
    }
}

rt::forward!(LabeledStatement as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakStatement {
    pub base: Statement,
    /// nullable
    pub label: Ptr<Identifier>,
}

rt::derives!(BreakStatement, base: Statement);

impl BreakStatement {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Statement::new(NodeKind::BreakStatement), label: Ptr::null() } }

    pub const KIND: NodeKind = NodeKind::BreakStatement;
}

rt::forward!(BreakStatement as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinueStatement {
    pub base: Statement,
    /// nullable
    pub label: Ptr<Identifier>,
}

rt::derives!(ContinueStatement, base: Statement);

impl ContinueStatement {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Statement::new(NodeKind::ContinueStatement), label: Ptr::null() } }

    pub const KIND: NodeKind = NodeKind::ContinueStatement;
}

rt::forward!(ContinueStatement as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfStatement {
    pub base: Statement,
    pub test: Ptr<Expression>,
    pub consequent: Ptr<Statement>,
    /// nullable
    pub alternate: Ptr<Statement>,
}

rt::derives!(IfStatement, base: Statement);

impl IfStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::IfStatement),
            test: Ptr::null(),
            consequent: Ptr::null(),
            alternate: Ptr::null(),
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
    pub test: Ptr<Expression>,
    pub consequent: vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
}

rt::derives!(SwitchCase, base: Node);

impl SwitchCase {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { base: other.base, test: other.test, consequent: vector::new_copy(other.consequent.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.consequent.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(NodeKind::SwitchCase),
            test: Ptr::null(),
            consequent: vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchStatement {
    pub base: Statement,
    pub discriminant: Ptr<Expression>,
    pub cases: vector<Ptr<SwitchCase>, allocator<Ptr<SwitchCase>>>,
}

rt::derives!(SwitchStatement, base: Statement);

impl SwitchStatement {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { base: other.base, discriminant: other.discriminant, cases: vector::new_copy(other.cases.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.cases.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::SwitchStatement),
            discriminant: Ptr::null(),
            cases: vector::<Ptr<SwitchCase>, allocator<Ptr<SwitchCase>>>::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowStatement {
    pub base: Statement,
    pub argument: Ptr<Expression>,
}

rt::derives!(ThrowStatement, base: Statement);

impl ThrowStatement {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Statement::new(NodeKind::ThrowStatement), argument: Ptr::null() } }
}

rt::forward!(ThrowStatement as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CatchClause {
    pub base: Node,
    /// Identifier or pattern; nullptr if omitted
    pub param: Ptr<Expression>,
    pub body: Ptr<BlockStatement>,
}

rt::derives!(CatchClause, base: Node);

impl CatchClause {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Node::new(NodeKind::CatchClause), param: Ptr::null(), body: Ptr::null() }
    }
}

rt::forward!(CatchClause as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryStatement {
    pub base: Statement,
    pub block: Ptr<BlockStatement>,
    /// nullable
    pub handler: Ptr<CatchClause>,
    /// nullable
    pub finalizer: Ptr<BlockStatement>,
}

rt::derives!(TryStatement, base: Statement);

impl TryStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::TryStatement),
            block: Ptr::null(),
            handler: Ptr::null(),
            finalizer: Ptr::null(),
        }
    }

    pub const KIND: NodeKind = NodeKind::TryStatement;
}

rt::forward!(TryStatement as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WhileStatement {
    pub base: Statement,
    pub test: Ptr<Expression>,
    pub body: Ptr<Statement>,
}

rt::derives!(WhileStatement, base: Statement);

impl WhileStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Statement::new(NodeKind::WhileStatement), test: Ptr::null(), body: Ptr::null() }
    }

    pub const KIND: NodeKind = NodeKind::WhileStatement;
}

rt::forward!(WhileStatement as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoWhileStatement {
    pub base: Statement,
    pub body: Ptr<Statement>,
    pub test: Ptr<Expression>,
}

rt::derives!(DoWhileStatement, base: Statement);

impl DoWhileStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Statement::new(NodeKind::DoWhileStatement), body: Ptr::null(), test: Ptr::null() }
    }
}

rt::forward!(DoWhileStatement as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForStatement {
    pub base: Statement,
    /// VariableDeclaration or Expression; nullable
    pub init: Ptr<Node>,
    /// nullable
    pub test: Ptr<Expression>,
    /// nullable
    pub update: Ptr<Expression>,
    pub body: Ptr<Statement>,
}

rt::derives!(ForStatement, base: Statement);

impl ForStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::ForStatement),
            init: Ptr::null(),
            test: Ptr::null(),
            update: Ptr::null(),
            body: Ptr::null(),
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
    pub left: Ptr<Node>,
    pub right: Ptr<Expression>,
    pub body: Ptr<Statement>,
}

rt::derives!(ForInStatement, base: Statement);

impl ForInStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::ForInStatement),
            left: Ptr::null(),
            right: Ptr::null(),
            body: Ptr::null(),
        }
    }

    pub const KIND: NodeKind = NodeKind::ForInStatement;
}

rt::forward!(ForInStatement as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfStatement {
    pub base: Statement,
    pub left: Ptr<Node>,
    pub right: Ptr<Expression>,
    pub body: Ptr<Statement>,
    pub is_await: bool,
}

rt::derives!(ForOfStatement, base: Statement);

impl ForOfStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::ForOfStatement),
            left: Ptr::null(),
            right: Ptr::null(),
            body: Ptr::null(),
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
    pub name: Ptr<Identifier>,
    /// Identifier / patterns / RestElement
    pub params: vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
    /// nullptr for concise arrow bodies
    pub body: Ptr<BlockStatement>,
    /// concise arrow body
    pub expression_body: Ptr<Expression>,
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
            name: Ptr::null(),
            params: vector::new(),
            body: Ptr::null(),
            expression_body: Ptr::null(),
            is_async: false,
            is_generator: false,
            is_arrow: false,
            strict: false,
        }
    }

    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            name: other.name,
            params: vector::new_copy(other.params.p()),
            body: other.body,
            expression_body: other.expression_body,
            is_async: other.is_async,
            is_generator: other.is_generator,
            is_arrow: other.is_arrow,
            strict: other.strict,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.params.destroy(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionDeclaration {
    pub base_statement: Statement,
    pub base_function_data: FunctionData,
}

rt::derives!(FunctionDeclaration, base_statement: Statement);

impl FunctionDeclaration {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            base_statement: other.base_statement,
            base_function_data: FunctionData::new_copy(other.cast::<u8>().add(size_of::<Statement>()).cast()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { rt::base_after!(self.p(), Statement, FunctionData).destroy(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base_statement: Statement::new(NodeKind::FunctionDeclaration), base_function_data: FunctionData::new() }
    }

    pub const KIND: NodeKind = NodeKind::FunctionDeclaration;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableDeclarator {
    pub base: Node,
    /// Identifier or pattern
    pub target: Ptr<Expression>,
    /// nullable
    pub init: Ptr<Expression>,
}

rt::derives!(VariableDeclarator, base: Node);

impl VariableDeclarator {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Node::new(NodeKind::VariableDeclarator), target: Ptr::null(), init: Ptr::null() }
    }

    pub const KIND: NodeKind = NodeKind::VariableDeclarator;
}

rt::forward!(VariableDeclarator as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableDeclaration {
    pub base: Statement,
    pub declaration_kind: VariableKind,
    pub declarations: vector<Ptr<VariableDeclarator>, allocator<Ptr<VariableDeclarator>>>,
}

rt::derives!(VariableDeclaration, base: Statement);

impl VariableDeclaration {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            base: other.base,
            declaration_kind: other.declaration_kind,
            declarations: vector::new_copy(other.declarations.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.declarations.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(NodeKind::VariableDeclaration),
            declaration_kind: VariableKind::Var,
            declarations: vector::<Ptr<VariableDeclarator>, allocator<Ptr<VariableDeclarator>>>::new(),
        }
    }

    pub const KIND: NodeKind = NodeKind::VariableDeclaration;
}

/// Fields shared by class declarations and expressions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassData {
    /// nullable (not Node::id)
    pub name: Ptr<Identifier>,
    /// nullable
    pub super_class: Ptr<Expression>,
    pub body: Ptr<ClassBody>,
}

impl ClassData {
    #[inline]
    pub unsafe fn new() -> Self { Self { name: Ptr::null(), super_class: Ptr::null(), body: Ptr::null() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassDeclaration {
    pub base_statement: Statement,
    pub base_class_data: ClassData,
}

rt::derives!(ClassDeclaration, base_statement: Statement);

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

rt::derives!(Identifier, base: Expression);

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

rt::derives!(PrivateIdentifier, base: Expression);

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

rt::derives!(NullLiteral, base: Expression);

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

rt::derives!(BooleanLiteral, base: Expression);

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

rt::derives!(NumericLiteral, base: Expression);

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

rt::derives!(BigIntLiteral, base: Expression);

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

rt::derives!(StringLiteral, base: Expression);

impl StringLiteral {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { base: other.base, value: string::new_copy(other.value.p()), raw: other.raw }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.value.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(NodeKind::StringLiteral), value: string::new(), raw: string_view::new() }
    }

    pub const KIND: NodeKind = NodeKind::StringLiteral;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpLiteral {
    pub base: Expression,
    pub pattern: string_view,
    pub regexp_flags: string_view,
}

rt::derives!(RegExpLiteral, base: Expression);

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

rt::derives!(ThisExpression, base: Expression);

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

rt::derives!(Super, base: Expression);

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
    pub elements: vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
}

rt::derives!(ArrayExpression, base: Expression);

impl ArrayExpression {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { base: other.base, elements: vector::new_copy(other.elements.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.elements.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::ArrayExpression),
            elements: vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new(),
        }
    }

    pub const KIND: NodeKind = NodeKind::ArrayExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Property {
    pub base: Node,
    /// Identifier, String/Numeric/BigInt literal,
    /// PrivateIdentifier, or any expr if computed
    pub key: Ptr<Expression>,
    /// FunctionExpression for methods/accessors
    pub value: Ptr<Expression>,
    pub property_kind: PropertyKind,
    pub computed: bool,
    pub shorthand: bool,
    pub method: bool,
}

rt::derives!(Property, base: Node);

impl Property {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(NodeKind::Property),
            key: Ptr::null(),
            value: Ptr::null(),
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
    pub properties: vector<Ptr<Node>, allocator<Ptr<Node>>>,
}

rt::derives!(ObjectExpression, base: Expression);

impl ObjectExpression {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { base: other.base, properties: vector::new_copy(other.properties.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.properties.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::ObjectExpression),
            properties: vector::<Ptr<Node>, allocator<Ptr<Node>>>::new(),
        }
    }

    pub const KIND: NodeKind = NodeKind::ObjectExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionExpression {
    pub base_expression: Expression,
    pub base_function_data: FunctionData,
}

rt::derives!(FunctionExpression, base_expression: Expression);

impl FunctionExpression {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            base_expression: other.base_expression,
            base_function_data: FunctionData::new_copy(other.cast::<u8>().add(size_of::<Expression>()).cast()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { rt::base_after!(self.p(), Expression, FunctionData).destroy(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base_expression: Expression::new(NodeKind::FunctionExpression), base_function_data: FunctionData::new() }
    }

    pub const KIND: NodeKind = NodeKind::FunctionExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrowFunctionExpression {
    pub base_expression: Expression,
    pub base_function_data: FunctionData,
}

rt::derives!(ArrowFunctionExpression, base_expression: Expression);

impl ArrowFunctionExpression {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            base_expression: other.base_expression,
            base_function_data: FunctionData::new_copy(other.cast::<u8>().add(size_of::<Expression>()).cast()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { rt::base_after!(self.p(), Expression, FunctionData).destroy(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base_expression: Expression::new(NodeKind::ArrowFunctionExpression),
            base_function_data: FunctionData::new(),
        }
    }

    pub const KIND: NodeKind = NodeKind::ArrowFunctionExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassExpression {
    pub base_expression: Expression,
    pub base_class_data: ClassData,
}

rt::derives!(ClassExpression, base_expression: Expression);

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
    pub argument: Ptr<Expression>,
}

rt::derives!(UnaryExpression, base: Expression);

impl UnaryExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(NodeKind::UnaryExpression), op: UnaryOp::Minus, argument: Ptr::null() }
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
    pub argument: Ptr<Expression>,
}

rt::derives!(UpdateExpression, base: Expression);

impl UpdateExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::UpdateExpression),
            op: UpdateOp::Increment,
            prefix: false,
            argument: Ptr::null(),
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
    pub left: Ptr<Expression>,
    pub right: Ptr<Expression>,
}

rt::derives!(BinaryExpression, base: Expression);

impl BinaryExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::BinaryExpression),
            op: BinaryOp::Add,
            left: Ptr::null(),
            right: Ptr::null(),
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
    pub left: Ptr<Expression>,
    pub right: Ptr<Expression>,
}

rt::derives!(LogicalExpression, base: Expression);

impl LogicalExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::LogicalExpression),
            op: LogicalOp::And,
            left: Ptr::null(),
            right: Ptr::null(),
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
    pub left: Ptr<Expression>,
    pub right: Ptr<Expression>,
}

rt::derives!(AssignmentExpression, base: Expression);

impl AssignmentExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::AssignmentExpression),
            op: AssignOp::Assign,
            left: Ptr::null(),
            right: Ptr::null(),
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
    pub object: Ptr<Expression>,
    /// Identifier/PrivateIdentifier or expr
    pub property: Ptr<Expression>,
    pub computed: bool,
    /// `a?.b`
    pub optional: bool,
}

rt::derives!(MemberExpression, base: Expression);

impl MemberExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::MemberExpression),
            object: Ptr::null(),
            property: Ptr::null(),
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
    pub test: Ptr<Expression>,
    pub consequent: Ptr<Expression>,
    pub alternate: Ptr<Expression>,
}

rt::derives!(ConditionalExpression, base: Expression);

impl ConditionalExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::ConditionalExpression),
            test: Ptr::null(),
            consequent: Ptr::null(),
            alternate: Ptr::null(),
        }
    }
}

rt::forward!(ConditionalExpression as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallExpression {
    pub base: Expression,
    /// may be Super
    pub callee: Ptr<Expression>,
    /// SpreadElement allowed
    pub arguments: vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
    /// `f?.()`
    pub optional: bool,
}

rt::derives!(CallExpression, base: Expression);

impl CallExpression {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            base: other.base,
            callee: other.callee,
            arguments: vector::new_copy(other.arguments.p()),
            optional: other.optional,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.arguments.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::CallExpression),
            callee: Ptr::null(),
            arguments: vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new(),
            optional: false,
        }
    }

    pub const KIND: NodeKind = NodeKind::CallExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewExpression {
    pub base: Expression,
    pub callee: Ptr<Expression>,
    pub arguments: vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
}

rt::derives!(NewExpression, base: Expression);

impl NewExpression {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { base: other.base, callee: other.callee, arguments: vector::new_copy(other.arguments.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.arguments.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::NewExpression),
            callee: Ptr::null(),
            arguments: vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new(),
        }
    }

    pub const KIND: NodeKind = NodeKind::NewExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceExpression {
    pub base: Expression,
    pub expressions: vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
}

rt::derives!(SequenceExpression, base: Expression);

impl SequenceExpression {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { base: other.base, expressions: vector::new_copy(other.expressions.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.expressions.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::SequenceExpression),
            expressions: vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YieldExpression {
    pub base: Expression,
    /// nullable
    pub argument: Ptr<Expression>,
    pub delegate: bool,
}

rt::derives!(YieldExpression, base: Expression);

impl YieldExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(NodeKind::YieldExpression), argument: Ptr::null(), delegate: false }
    }
}

rt::forward!(YieldExpression as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitExpression {
    pub base: Expression,
    pub argument: Ptr<Expression>,
}

rt::derives!(AwaitExpression, base: Expression);

impl AwaitExpression {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Expression::new(NodeKind::AwaitExpression), argument: Ptr::null() } }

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

rt::derives!(TemplateElement, base: Node);

impl TemplateElement {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            base: other.base,
            raw: other.raw,
            cooked: string::new_copy(other.cooked.p()),
            cooked_valid: other.cooked_valid,
            tail: other.tail,
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.cooked.destroy(); }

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

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateLiteral {
    pub base: Expression,
    /// quasis.size() == expressions.size() + 1
    pub quasis: vector<Ptr<TemplateElement>, allocator<Ptr<TemplateElement>>>,
    pub expressions: vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
}

rt::derives!(TemplateLiteral, base: Expression);

impl TemplateLiteral {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self {
            base: other.base,
            quasis: vector::new_copy(other.quasis.p()),
            expressions: vector::new_copy(other.expressions.p()),
        }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        self.expressions.destroy();
        self.quasis.destroy();
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::TemplateLiteral),
            quasis: vector::<Ptr<TemplateElement>, allocator<Ptr<TemplateElement>>>::new(),
            expressions: vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new(),
        }
    }

    pub const KIND: NodeKind = NodeKind::TemplateLiteral;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedTemplateExpression {
    pub base: Expression,
    pub tag: Ptr<Expression>,
    pub quasi: Ptr<TemplateLiteral>,
}

rt::derives!(TaggedTemplateExpression, base: Expression);

impl TaggedTemplateExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(NodeKind::TaggedTemplateExpression), tag: Ptr::null(), quasi: Ptr::null() }
    }
}

rt::forward!(TaggedTemplateExpression as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetaProperty {
    pub base: Expression,
    pub meta_kind: MetaPropertyKind,
}

rt::derives!(MetaProperty, base: Expression);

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
    pub source: Ptr<Expression>,
    /// nullable
    pub options: Ptr<Expression>,
    /// `import.defer(...)` (deferred import evaluation proposal).
    pub is_defer: bool,
}

rt::derives!(ImportExpression, base: Expression);

impl ImportExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::ImportExpression),
            source: Ptr::null(),
            options: Ptr::null(),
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
    pub expression: Ptr<Expression>,
}

rt::derives!(ChainExpression, base: Expression);

impl ChainExpression {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Expression::new(NodeKind::ChainExpression), expression: Ptr::null() } }

    pub const KIND: NodeKind = NodeKind::ChainExpression;
}

rt::forward!(ChainExpression as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpreadElement {
    pub base: Expression,
    pub argument: Ptr<Expression>,
}

rt::derives!(SpreadElement, base: Expression);

impl SpreadElement {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Expression::new(NodeKind::SpreadElement), argument: Ptr::null() } }

    pub const KIND: NodeKind = NodeKind::SpreadElement;
}

rt::forward!(SpreadElement as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPattern {
    pub base: Expression,
    /// Property (value is a pattern) or RestElement
    pub properties: vector<Ptr<Node>, allocator<Ptr<Node>>>,
}

rt::derives!(ObjectPattern, base: Expression);

impl ObjectPattern {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { base: other.base, properties: vector::new_copy(other.properties.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.properties.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::ObjectPattern),
            properties: vector::<Ptr<Node>, allocator<Ptr<Node>>>::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayPattern {
    pub base: Expression,
    /// nullptr entries are holes
    pub elements: vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
}

rt::derives!(ArrayPattern, base: Expression);

impl ArrayPattern {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { base: other.base, elements: vector::new_copy(other.elements.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.elements.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::ArrayPattern),
            elements: vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RestElement {
    pub base: Expression,
    pub argument: Ptr<Expression>,
}

rt::derives!(RestElement, base: Expression);

impl RestElement {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Expression::new(NodeKind::RestElement), argument: Ptr::null() } }

    pub const KIND: NodeKind = NodeKind::RestElement;
}

rt::forward!(RestElement as New: new() -> Self = Self::new);

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssignmentPattern {
    pub base: Expression,
    pub left: Ptr<Expression>,
    pub right: Ptr<Expression>,
}

rt::derives!(AssignmentPattern, base: Expression);

impl AssignmentPattern {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(NodeKind::AssignmentPattern), left: Ptr::null(), right: Ptr::null() }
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
    pub arguments: vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
}

rt::derives!(NativeCallExpression, base: Expression);

impl NativeCallExpression {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { base: other.base, name: other.name, arguments: vector::new_copy(other.arguments.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.arguments.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(NodeKind::NativeCallExpression),
            name: string_view::new(),
            arguments: vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new(),
        }
    }
}

// --- Classes ---------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MethodDefinition {
    pub base: Node,
    pub key: Ptr<Expression>,
    pub value: Ptr<FunctionExpression>,
    pub method_kind: MethodKind,
    pub computed: bool,
    pub is_static: bool,
}

rt::derives!(MethodDefinition, base: Node);

impl MethodDefinition {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(NodeKind::MethodDefinition),
            key: Ptr::null(),
            value: Ptr::null(),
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
    pub key: Ptr<Expression>,
    /// nullable
    pub value: Ptr<Expression>,
    pub computed: bool,
    pub is_static: bool,
    /// `accessor x = 1;` auto-accessor (decorators proposal, --js-decorators).
    pub is_auto_accessor: bool,
}

rt::derives!(PropertyDefinition, base: Node);

impl PropertyDefinition {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(NodeKind::PropertyDefinition),
            key: Ptr::null(),
            value: Ptr::null(),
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
    pub body: vector<Ptr<Statement>, allocator<Ptr<Statement>>>,
}

rt::derives!(StaticBlock, base: Node);

impl StaticBlock {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { base: other.base, body: vector::new_copy(other.body.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.body.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(NodeKind::StaticBlock),
            body: vector::<Ptr<Statement>, allocator<Ptr<Statement>>>::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassBody {
    pub base: Node,
    /// MethodDefinition/PropertyDefinition/StaticBlock
    pub members: vector<Ptr<Node>, allocator<Ptr<Node>>>,
}

rt::derives!(ClassBody, base: Node);

impl ClassBody {
    #[inline]
    pub unsafe fn new_copy(other: Ptr<Self>) -> Self {
        Self { base: other.base, members: vector::new_copy(other.members.p()) }
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.members.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Node::new(NodeKind::ClassBody), members: vector::<Ptr<Node>, allocator<Ptr<Node>>>::new() }
    }

    pub const KIND: NodeKind = NodeKind::ClassBody;
}

/// Calls `f(Node*)` for every non-null child, in source order.
pub unsafe fn for_each_child(node: Ptr<Node>, f: impl Fn(Ptr<Node>) + Copy) {
    for_each_child_slot(node, move |slot: Ptr<Ptr<Node>>| {
        if !(*slot).is_null() {
            f(*slot);
        }
    });
}

/// Pre-order traversal of the whole subtree; `f(Node*)` returns false to skip
/// the node's children.
pub unsafe fn walk(node: Ptr<Node>, f: impl Fn(Ptr<Node>) -> bool + Copy) {
    if node.is_null() {
        return;
    }
    if !f(node) {
        return;
    }
    for_each_child(node, move |child: Ptr<Node>| {
        walk(child, f);
    });
}

pub unsafe fn node_kind_name(kind: NodeKind) -> Ptr<i8> {
    match kind {
        NodeKind::ExpressionStatement => c"ExpressionStatement".p(),
        NodeKind::BlockStatement => c"BlockStatement".p(),
        NodeKind::EmptyStatement => c"EmptyStatement".p(),
        NodeKind::DebuggerStatement => c"DebuggerStatement".p(),
        NodeKind::WithStatement => c"WithStatement".p(),
        NodeKind::ReturnStatement => c"ReturnStatement".p(),
        NodeKind::LabeledStatement => c"LabeledStatement".p(),
        NodeKind::BreakStatement => c"BreakStatement".p(),
        NodeKind::ContinueStatement => c"ContinueStatement".p(),
        NodeKind::IfStatement => c"IfStatement".p(),
        NodeKind::SwitchStatement => c"SwitchStatement".p(),
        NodeKind::ThrowStatement => c"ThrowStatement".p(),
        NodeKind::TryStatement => c"TryStatement".p(),
        NodeKind::WhileStatement => c"WhileStatement".p(),
        NodeKind::DoWhileStatement => c"DoWhileStatement".p(),
        NodeKind::ForStatement => c"ForStatement".p(),
        NodeKind::ForInStatement => c"ForInStatement".p(),
        NodeKind::ForOfStatement => c"ForOfStatement".p(),
        NodeKind::FunctionDeclaration => c"FunctionDeclaration".p(),
        NodeKind::VariableDeclaration => c"VariableDeclaration".p(),
        NodeKind::ClassDeclaration => c"ClassDeclaration".p(),
        NodeKind::Identifier => c"Identifier".p(),
        NodeKind::PrivateIdentifier => c"PrivateIdentifier".p(),
        NodeKind::NullLiteral => c"NullLiteral".p(),
        NodeKind::BooleanLiteral => c"BooleanLiteral".p(),
        NodeKind::NumericLiteral => c"NumericLiteral".p(),
        NodeKind::BigIntLiteral => c"BigIntLiteral".p(),
        NodeKind::StringLiteral => c"StringLiteral".p(),
        NodeKind::RegExpLiteral => c"RegExpLiteral".p(),
        NodeKind::ThisExpression => c"ThisExpression".p(),
        NodeKind::Super => c"Super".p(),
        NodeKind::ArrayExpression => c"ArrayExpression".p(),
        NodeKind::ObjectExpression => c"ObjectExpression".p(),
        NodeKind::FunctionExpression => c"FunctionExpression".p(),
        NodeKind::ArrowFunctionExpression => c"ArrowFunctionExpression".p(),
        NodeKind::ClassExpression => c"ClassExpression".p(),
        NodeKind::UnaryExpression => c"UnaryExpression".p(),
        NodeKind::UpdateExpression => c"UpdateExpression".p(),
        NodeKind::BinaryExpression => c"BinaryExpression".p(),
        NodeKind::LogicalExpression => c"LogicalExpression".p(),
        NodeKind::AssignmentExpression => c"AssignmentExpression".p(),
        NodeKind::MemberExpression => c"MemberExpression".p(),
        NodeKind::ConditionalExpression => c"ConditionalExpression".p(),
        NodeKind::CallExpression => c"CallExpression".p(),
        NodeKind::NewExpression => c"NewExpression".p(),
        NodeKind::SequenceExpression => c"SequenceExpression".p(),
        NodeKind::YieldExpression => c"YieldExpression".p(),
        NodeKind::AwaitExpression => c"AwaitExpression".p(),
        NodeKind::TemplateLiteral => c"TemplateLiteral".p(),
        NodeKind::TaggedTemplateExpression => c"TaggedTemplateExpression".p(),
        NodeKind::MetaProperty => c"MetaProperty".p(),
        NodeKind::ImportExpression => c"ImportExpression".p(),
        NodeKind::ChainExpression => c"ChainExpression".p(),
        NodeKind::SpreadElement => c"SpreadElement".p(),
        NodeKind::ObjectPattern => c"ObjectPattern".p(),
        NodeKind::ArrayPattern => c"ArrayPattern".p(),
        NodeKind::RestElement => c"RestElement".p(),
        NodeKind::AssignmentPattern => c"AssignmentPattern".p(),
        NodeKind::NativeCallExpression => c"NativeCallExpression".p(),
        NodeKind::Program => c"Program".p(),
        NodeKind::VariableDeclarator => c"VariableDeclarator".p(),
        NodeKind::SwitchCase => c"SwitchCase".p(),
        NodeKind::CatchClause => c"CatchClause".p(),
        NodeKind::Property => c"Property".p(),
        NodeKind::ClassBody => c"ClassBody".p(),
        NodeKind::MethodDefinition => c"MethodDefinition".p(),
        NodeKind::PropertyDefinition => c"PropertyDefinition".p(),
        NodeKind::StaticBlock => c"StaticBlock".p(),
        NodeKind::TemplateElement => c"TemplateElement".p(),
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
    pub unsafe fn is_pattern(&self) -> bool {
        match self.kind {
            NodeKind::ObjectPattern | NodeKind::ArrayPattern | NodeKind::AssignmentPattern | NodeKind::RestElement => {
                true
            }
            _ => false,
        }
    }

    /// FunctionDeclaration/FunctionExpression/Arrow
    pub unsafe fn is_function(&self) -> bool {
        match self.kind {
            NodeKind::FunctionDeclaration | NodeKind::FunctionExpression | NodeKind::ArrowFunctionExpression => true,
            _ => false,
        }
    }

    /// ClassDeclaration/ClassExpression
    pub unsafe fn is_class(&self) -> bool {
        matches!(self.kind, NodeKind::ClassDeclaration | NodeKind::ClassExpression)
    }
}

pub unsafe fn operator_text(op: UnaryOp) -> Ptr<i8> {
    match op {
        UnaryOp::Minus => c"-".p(),
        UnaryOp::Plus => c"+".p(),
        UnaryOp::Not => c"!".p(),
        UnaryOp::BitNot => c"~".p(),
        UnaryOp::Typeof => c"typeof".p(),
        UnaryOp::Void => c"void".p(),
        UnaryOp::Delete => c"delete".p(),
    }
}

pub unsafe fn operator_text_update_op(op: UpdateOp) -> Ptr<i8> {
    match op {
        UpdateOp::Increment => c"++".p(),
        UpdateOp::Decrement => c"--".p(),
    }
}

pub unsafe fn operator_text_binary_op(op: BinaryOp) -> Ptr<i8> {
    match op {
        BinaryOp::Eq => c"==".p(),
        BinaryOp::NotEq => c"!=".p(),
        BinaryOp::StrictEq => c"===".p(),
        BinaryOp::StrictNotEq => c"!==".p(),
        BinaryOp::LessThan => c"<".p(),
        BinaryOp::LessThanEq => c"<=".p(),
        BinaryOp::GreaterThan => c">".p(),
        BinaryOp::GreaterThanEq => c">=".p(),
        BinaryOp::ShiftLeft => c"<<".p(),
        BinaryOp::ShiftRight => c">>".p(),
        BinaryOp::ShiftRightLogical => c">>>".p(),
        BinaryOp::Add => c"+".p(),
        BinaryOp::Sub => c"-".p(),
        BinaryOp::Mul => c"*".p(),
        BinaryOp::Div => c"/".p(),
        BinaryOp::Mod => c"%".p(),
        BinaryOp::Exp => c"**".p(),
        BinaryOp::BitOr => c"|".p(),
        BinaryOp::BitXor => c"^".p(),
        BinaryOp::BitAnd => c"&".p(),
        BinaryOp::In => c"in".p(),
        BinaryOp::Instanceof => c"instanceof".p(),
    }
}

pub unsafe fn operator_text_logical_op(op: LogicalOp) -> Ptr<i8> {
    match op {
        LogicalOp::Or => c"||".p(),
        LogicalOp::And => c"&&".p(),
        LogicalOp::Nullish => c"??".p(),
    }
}

pub unsafe fn operator_text_assign_op(op: AssignOp) -> Ptr<i8> {
    match op {
        AssignOp::Assign => c"=".p(),
        AssignOp::AddAssign => c"+=".p(),
        AssignOp::SubAssign => c"-=".p(),
        AssignOp::MulAssign => c"*=".p(),
        AssignOp::DivAssign => c"/=".p(),
        AssignOp::ModAssign => c"%=".p(),
        AssignOp::ExpAssign => c"**=".p(),
        AssignOp::ShiftLeftAssign => c"<<=".p(),
        AssignOp::ShiftRightAssign => c">>=".p(),
        AssignOp::ShiftRightLogicalAssign => c">>>=".p(),
        AssignOp::BitOrAssign => c"|=".p(),
        AssignOp::BitXorAssign => c"^=".p(),
        AssignOp::BitAndAssign => c"&=".p(),
        AssignOp::OrAssign => c"||=".p(),
        AssignOp::AndAssign => c"&&=".p(),
        AssignOp::NullishAssign => c"??=".p(),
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

pub unsafe fn variable_kind_text(kind: VariableKind) -> Ptr<i8> {
    match kind {
        VariableKind::Var => c"var".p(),
        VariableKind::Let => c"let".p(),
        VariableKind::Const => c"const".p(),
        VariableKind::Using => c"using".p(),
        VariableKind::AwaitUsing => c"await using".p(),
    }
}

// ---------------------------------------------------------------------------
// Helpers.

/// Returns the FunctionData of a function-like node, or nullptr.
pub unsafe fn as_function_data_mut(node: Ptr<Node>) -> Ptr<FunctionData> {
    if node.is_null() {
        return Ptr::null();
    }
    match node.kind {
        NodeKind::FunctionDeclaration => {
            let p_ = (*node).cast_mut::<FunctionDeclaration>();
            if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<Statement>()).cast() }
        }
        NodeKind::FunctionExpression => {
            let p_ = (*node).cast_mut::<FunctionExpression>();
            if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<Expression>()).cast() }
        }
        NodeKind::ArrowFunctionExpression => {
            let p_ = (*node).cast_mut::<ArrowFunctionExpression>();
            if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<Expression>()).cast() }
        }
        _ => Ptr::null(),
    }
}

pub unsafe fn as_function_data(node: Ptr<Node>) -> Ptr<FunctionData> { as_function_data_mut(node) }

pub unsafe fn as_class_data_mut(node: Ptr<Node>) -> Ptr<ClassData> {
    if node.is_null() {
        return Ptr::null();
    }
    match node.kind {
        NodeKind::ClassDeclaration => {
            let p_ = (*node).cast_mut::<ClassDeclaration>();
            if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<Statement>()).cast() }
        }
        NodeKind::ClassExpression => {
            let p_ = (*node).cast_mut::<ClassExpression>();
            if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<Expression>()).cast() }
        }
        _ => Ptr::null(),
    }
}

pub unsafe fn as_class_data(node: Ptr<Node>) -> Ptr<ClassData> { as_class_data_mut(node) }

pub unsafe fn count_nodes(node: Ptr<Node>) -> usize {
    let mut count: usize = 0;
    walk(node, {
        let count = count.p();
        move |visited: Ptr<Node>| -> bool {
            *count.m() = (*count).wrapping_add(1);
            true
        }
    });
    count
}

// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/parser.cc, experimental/redline/fast/parser.h

use crate::experimental::redline::base::log::string_printf;
use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrayPattern, ArrowFunctionExpression, AssignOp, AssignmentExpression, AssignmentPattern,
    AwaitExpression, BigIntLiteral, BinaryExpression, BinaryOp, BlockStatement, BooleanLiteral, BreakStatement,
    CallExpression, CatchClause, ChainExpression, ClassBody, ClassData, ClassDeclaration, ClassExpression,
    ConditionalExpression, ContinueStatement, DebuggerStatement, DoWhileStatement, EmptyStatement, Expression,
    ExpressionStatement, ForInStatement, ForOfStatement, ForStatement, FunctionData, FunctionDeclaration,
    FunctionExpression, Identifier, IfStatement, ImportExpression, LabeledStatement, LogicalExpression, LogicalOp,
    MemberExpression, MetaProperty, MetaPropertyKind, MethodDefinition, MethodKind, NativeCallExpression,
    NewExpression, Node, NodeKind, NullLiteral, NumericLiteral, ObjectExpression, ObjectPattern, PrivateIdentifier,
    Program, Property, PropertyDefinition, PropertyKind, RegExpLiteral, RestElement, ReturnStatement,
    SequenceExpression, SpreadElement, Statement, StaticBlock, StringLiteral, Super, SwitchCase, SwitchStatement,
    TaggedTemplateExpression, TemplateElement, TemplateLiteral, ThisExpression, ThrowStatement, TryStatement,
    UnaryExpression, UnaryOp, UpdateExpression, UpdateOp, VariableDeclaration, VariableDeclarator, VariableKind,
    WhileStatement, WithStatement, YieldExpression,
};
use crate::experimental::redline::fast::lexer::{Lexer, LexerState, Tok, Token, is_keyword};
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{allocator, default_delete, make_unique, unique_ptr};
use crate::lib::string::{add_str_copy, add_string, add_string_string, eq_str, string};
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseOptions {
    /// Accept `%RuntimeFunction(...)` calls (d8 --allow-natives-syntax).
    pub allow_natives_syntax: bool,
    /// Parse as strict code from the start.
    pub strict: bool,
}

impl ParseOptions {
    #[inline]
    pub unsafe fn new() -> Self { Self { allow_natives_syntax: true, strict: false } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseError {
    pub message: string,
    /// byte offset
    pub position: i32,
    /// 1-based
    pub line: i32,
    /// 1-based, in bytes
    pub column: i32,
}

impl ParseError {
    #[inline]
    pub unsafe fn new() -> Self { Self { message: string::new(), position: -1, line: 0, column: 0 } }

    #[inline]
    pub unsafe fn assign(&self, other: Ptr<Self>) -> Ptr<Self> {
        self.message.assign_str_str_2(other.message.p());
        self.m().position = other.position;
        self.m().line = other.line;
        self.m().column = other.column;
        self.p()
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.message.destroy(); }
}

impl rt::Destroy for ParseError {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParseError) { ParseError::destroy(&*this) }
}

/// A recursive-descent parser for ECMAScript scripts (ES2024 plus the V8
/// extensions used by tests: natives syntax, `using` declarations, HTML
/// comments). It is deliberately lenient about early errors that do not
/// affect the tree shape (the target engine reports those); it must reject
/// what it cannot represent and must never produce a tree that prints to a
/// program with different semantics than the input.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Parser {
    pub tree: Ptr<Tree>,
    pub source: string_view,
    pub options: ParseOptions,
    pub lexer: Lexer,
    pub prev_token_end: i32,
    pub failed: bool,
    pub error: ParseError,
    pub function_state: ParserFunctionState,
    pub function_stack: vector<ParserFunctionState, allocator<ParserFunctionState>>,
    /// Nesting depth guard against pathological inputs.
    pub depth: i32,
}

impl Parser {
    #[inline]
    pub unsafe fn destroy(&self) {
        self.function_stack.destroy();
        self.error.destroy();
        self.lexer.destroy();
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParserFunctionState {
    pub is_async: bool,
    pub is_generator: bool,
    pub is_arrow: bool,
    /// false at the top level
    pub in_function: bool,
    pub in_class_field_init: bool,
    pub in_static_block: bool,
    pub strict: bool,
}

impl ParserFunctionState {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            is_async: false,
            is_generator: false,
            is_arrow: false,
            in_function: false,
            in_class_field_init: false,
            in_static_block: false,
            strict: false,
        }
    }
}

impl Parser {
    /// --- token helpers ---
    #[inline]
    pub unsafe fn cur(&self) -> Ptr<Token> { self.lexer.current() }

    #[inline]
    pub unsafe fn peek_type(&self) -> Tok { self.lexer.current().type_ }

    #[inline]
    pub unsafe fn check(&self, type_: Tok) -> bool { self.peek_type() == type_ }

    #[inline]
    pub unsafe fn check_name(&self, name: string_view) -> bool {
        matches!(self.peek_type(), Tok::Name)
            && !self.cur().has_escape
            && eq(name, self.cur().value.to_basic_string_view())
    }

    #[inline]
    pub unsafe fn has_error(&self) -> bool { self.failed }

    #[inline]
    pub unsafe fn start_pos(&self) -> i32 { self.cur().start }

    #[inline]
    pub unsafe fn prev_end(&self) -> i32 { self.prev_token_end }

    /// True if `e` is an arrow function that was not wrapped in parentheses:
    /// nothing (no operator, subscript or `?`) may follow it. A parenthesized
    /// arrow ends before the `)` that was consumed after it.
    #[inline]
    pub unsafe fn is_bare_arrow(&self, e: Ptr<Expression>) -> bool {
        e.is::<{ ArrowFunctionExpression::KIND as u8 }>() && e.end == self.prev_end()
    }

    #[inline]
    pub unsafe fn make<T: Copy>(&self, start: i32) -> Ptr<T>
    where
        Tree: Make<T>,
    {
        <Tree as Make<T>>::make(&self.tree, start, -1)
    }

    #[inline]
    pub unsafe fn finish_array_expression(&self, node: Ptr<ArrayExpression>) -> Ptr<ArrayExpression> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_array_pattern(&self, node: Ptr<ArrayPattern>) -> Ptr<ArrayPattern> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_arrow_function_expression(
        &self,
        node: Ptr<ArrowFunctionExpression>,
    ) -> Ptr<ArrowFunctionExpression> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_assignment_expression(&self, node: Ptr<AssignmentExpression>) -> Ptr<AssignmentExpression> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_assignment_pattern(&self, node: Ptr<AssignmentPattern>) -> Ptr<AssignmentPattern> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_await_expression(&self, node: Ptr<AwaitExpression>) -> Ptr<AwaitExpression> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_bigint_literal(&self, node: Ptr<BigIntLiteral>) -> Ptr<BigIntLiteral> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_binary_expression(&self, node: Ptr<BinaryExpression>) -> Ptr<BinaryExpression> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_block_statement(&self, node: Ptr<BlockStatement>) -> Ptr<BlockStatement> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_boolean_literal(&self, node: Ptr<BooleanLiteral>) -> Ptr<BooleanLiteral> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_break_statement(&self, node: Ptr<BreakStatement>) -> Ptr<BreakStatement> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_call_expression(&self, node: Ptr<CallExpression>) -> Ptr<CallExpression> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_catch_clause(&self, node: Ptr<CatchClause>) -> Ptr<CatchClause> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_chain_expression(&self, node: Ptr<ChainExpression>) -> Ptr<ChainExpression> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_class_body(&self, node: Ptr<ClassBody>) -> Ptr<ClassBody> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_class_declaration(&self, node: Ptr<ClassDeclaration>) -> Ptr<ClassDeclaration> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_class_expression(&self, node: Ptr<ClassExpression>) -> Ptr<ClassExpression> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_conditional_expression(&self, node: Ptr<ConditionalExpression>) -> Ptr<ConditionalExpression> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_continue_statement(&self, node: Ptr<ContinueStatement>) -> Ptr<ContinueStatement> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_debugger_statement(&self, node: Ptr<DebuggerStatement>) -> Ptr<DebuggerStatement> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_do_while_statement(&self, node: Ptr<DoWhileStatement>) -> Ptr<DoWhileStatement> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_empty_statement(&self, node: Ptr<EmptyStatement>) -> Ptr<EmptyStatement> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_expression_statement(&self, node: Ptr<ExpressionStatement>) -> Ptr<ExpressionStatement> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_for_in_statement(&self, node: Ptr<ForInStatement>) -> Ptr<ForInStatement> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_for_of_statement(&self, node: Ptr<ForOfStatement>) -> Ptr<ForOfStatement> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_for_statement(&self, node: Ptr<ForStatement>) -> Ptr<ForStatement> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_function_declaration(&self, node: Ptr<FunctionDeclaration>) -> Ptr<FunctionDeclaration> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_function_expression(&self, node: Ptr<FunctionExpression>) -> Ptr<FunctionExpression> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_identifier(&self, node: Ptr<Identifier>) -> Ptr<Identifier> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_if_statement(&self, node: Ptr<IfStatement>) -> Ptr<IfStatement> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_import_expression(&self, node: Ptr<ImportExpression>) -> Ptr<ImportExpression> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_labeled_statement(&self, node: Ptr<LabeledStatement>) -> Ptr<LabeledStatement> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_logical_expression(&self, node: Ptr<LogicalExpression>) -> Ptr<LogicalExpression> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_member_expression(&self, node: Ptr<MemberExpression>) -> Ptr<MemberExpression> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_meta_property(&self, node: Ptr<MetaProperty>) -> Ptr<MetaProperty> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_method_definition(&self, node: Ptr<MethodDefinition>) -> Ptr<MethodDefinition> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_native_call_expression(&self, node: Ptr<NativeCallExpression>) -> Ptr<NativeCallExpression> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_new_expression(&self, node: Ptr<NewExpression>) -> Ptr<NewExpression> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_null_literal(&self, node: Ptr<NullLiteral>) -> Ptr<NullLiteral> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_numeric_literal(&self, node: Ptr<NumericLiteral>) -> Ptr<NumericLiteral> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_object_expression(&self, node: Ptr<ObjectExpression>) -> Ptr<ObjectExpression> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_object_pattern(&self, node: Ptr<ObjectPattern>) -> Ptr<ObjectPattern> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_private_identifier(&self, node: Ptr<PrivateIdentifier>) -> Ptr<PrivateIdentifier> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_property(&self, node: Ptr<Property>) -> Ptr<Property> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_property_definition(&self, node: Ptr<PropertyDefinition>) -> Ptr<PropertyDefinition> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_regexp_literal(&self, node: Ptr<RegExpLiteral>) -> Ptr<RegExpLiteral> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_rest_element(&self, node: Ptr<RestElement>) -> Ptr<RestElement> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_return_statement(&self, node: Ptr<ReturnStatement>) -> Ptr<ReturnStatement> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_sequence_expression(&self, node: Ptr<SequenceExpression>) -> Ptr<SequenceExpression> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_spread_element(&self, node: Ptr<SpreadElement>) -> Ptr<SpreadElement> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_static_block(&self, node: Ptr<StaticBlock>) -> Ptr<StaticBlock> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_string_literal(&self, node: Ptr<StringLiteral>) -> Ptr<StringLiteral> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_super(&self, node: Ptr<Super>) -> Ptr<Super> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_switch_case(&self, node: Ptr<SwitchCase>) -> Ptr<SwitchCase> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_switch_statement(&self, node: Ptr<SwitchStatement>) -> Ptr<SwitchStatement> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_tagged_template_expression(
        &self,
        node: Ptr<TaggedTemplateExpression>,
    ) -> Ptr<TaggedTemplateExpression> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_template_literal(&self, node: Ptr<TemplateLiteral>) -> Ptr<TemplateLiteral> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_this_expression(&self, node: Ptr<ThisExpression>) -> Ptr<ThisExpression> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_throw_statement(&self, node: Ptr<ThrowStatement>) -> Ptr<ThrowStatement> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_try_statement(&self, node: Ptr<TryStatement>) -> Ptr<TryStatement> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_unary_expression(&self, node: Ptr<UnaryExpression>) -> Ptr<UnaryExpression> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_update_expression(&self, node: Ptr<UpdateExpression>) -> Ptr<UpdateExpression> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_variable_declaration(&self, node: Ptr<VariableDeclaration>) -> Ptr<VariableDeclaration> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_variable_declarator(&self, node: Ptr<VariableDeclarator>) -> Ptr<VariableDeclarator> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_while_statement(&self, node: Ptr<WhileStatement>) -> Ptr<WhileStatement> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_with_statement(&self, node: Ptr<WithStatement>) -> Ptr<WithStatement> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn finish_yield_expression(&self, node: Ptr<YieldExpression>) -> Ptr<YieldExpression> {
        node.m().end = self.prev_end();
        node
    }

    #[inline]
    pub unsafe fn intern(&self, text: Ptr<string>) -> string_view { self.tree.intern(text.to_basic_string_view()) }

    #[inline]
    pub unsafe fn slice(&self, start: i32, end: i32) -> string_view {
        self.source.substr_i8(start as usize, end.wrapping_sub(start) as usize)
    }
}

impl rt::Destroy for Parser {
    #[inline(always)]
    unsafe fn destroy(this: *mut Parser) { Parser::destroy(&*this) }
}

pub trait Make<T>: Sized {
    unsafe fn make(&self, start: i32, end: i32) -> Ptr<T>;
}

pub const MAX_DEPTH: i32 = 1200;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DepthGuard {
    pub depth: Ptr<i32>,
}

impl DepthGuard {
    #[inline]
    pub unsafe fn new(depth: Ptr<i32>) -> Self {
        let this = Self { depth };
        *this.depth.m() = (*this.depth).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { *self.depth.m() = (*self.depth).wrapping_sub(1); }
}

impl rt::Destroy for DepthGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut DepthGuard) { DepthGuard::destroy(&*this) }
}

pub unsafe fn is_strict_reserved_word(name: string_view) -> bool {
    eq(name, string_view::of(c"let"))
        || eq(name, string_view::of(c"static"))
        || eq(name, string_view::of(c"implements"))
        || eq(name, string_view::of(c"interface"))
        || eq(name, string_view::of(c"package"))
        || eq(name, string_view::of(c"private"))
        || eq(name, string_view::of(c"protected"))
        || eq(name, string_view::of(c"public"))
}

pub unsafe fn binary_precedence_of_token(
    tok: Tok,
    no_in: bool,
    bin_op: Ptr<BinaryOp>,
    log_op: Ptr<LogicalOp>,
    is_logical: Ptr<bool>,
) -> i32 {
    *is_logical.m() = false;
    match tok {
        Tok::Nullish => {
            *is_logical.m() = true;
            *log_op.m() = LogicalOp::Nullish;
            1
        }
        Tok::Or => {
            *is_logical.m() = true;
            *log_op.m() = LogicalOp::Or;
            2
        }
        Tok::And => {
            *is_logical.m() = true;
            *log_op.m() = LogicalOp::And;
            3
        }
        Tok::BitOr => {
            *bin_op.m() = BinaryOp::BitOr;
            4
        }
        Tok::BitXor => {
            *bin_op.m() = BinaryOp::BitXor;
            5
        }
        Tok::BitAnd => {
            *bin_op.m() = BinaryOp::BitAnd;
            6
        }
        Tok::Eq => {
            *bin_op.m() = BinaryOp::Eq;
            7
        }
        Tok::NotEq => {
            *bin_op.m() = BinaryOp::NotEq;
            7
        }
        Tok::StrictEq => {
            *bin_op.m() = BinaryOp::StrictEq;
            7
        }
        Tok::StrictNotEq => {
            *bin_op.m() = BinaryOp::StrictNotEq;
            7
        }
        Tok::LessThan => {
            *bin_op.m() = BinaryOp::LessThan;
            8
        }
        Tok::LessThanEq => {
            *bin_op.m() = BinaryOp::LessThanEq;
            8
        }
        Tok::GreaterThan => {
            *bin_op.m() = BinaryOp::GreaterThan;
            8
        }
        Tok::GreaterThanEq => {
            *bin_op.m() = BinaryOp::GreaterThanEq;
            8
        }
        Tok::Instanceof => {
            *bin_op.m() = BinaryOp::Instanceof;
            8
        }
        Tok::In => {
            if no_in {
                return 0;
            }
            *bin_op.m() = BinaryOp::In;
            8
        }
        Tok::Shl => {
            *bin_op.m() = BinaryOp::ShiftLeft;
            9
        }
        Tok::Sar => {
            *bin_op.m() = BinaryOp::ShiftRight;
            9
        }
        Tok::Shr => {
            *bin_op.m() = BinaryOp::ShiftRightLogical;
            9
        }
        Tok::Add => {
            *bin_op.m() = BinaryOp::Add;
            10
        }
        Tok::Sub => {
            *bin_op.m() = BinaryOp::Sub;
            10
        }
        Tok::Mul => {
            *bin_op.m() = BinaryOp::Mul;
            11
        }
        Tok::Div => {
            *bin_op.m() = BinaryOp::Div;
            11
        }
        Tok::Mod => {
            *bin_op.m() = BinaryOp::Mod;
            11
        }
        Tok::Exp => {
            *bin_op.m() = BinaryOp::Exp;
            12
        }
        _ => 0,
    }
}

pub unsafe fn assign_op_of_token(tok: Tok, op: Ptr<AssignOp>) -> bool {
    match tok {
        Tok::Assign => {
            *op.m() = AssignOp::Assign;
            true
        }
        Tok::AssignAdd => {
            *op.m() = AssignOp::AddAssign;
            true
        }
        Tok::AssignSub => {
            *op.m() = AssignOp::SubAssign;
            true
        }
        Tok::AssignMul => {
            *op.m() = AssignOp::MulAssign;
            true
        }
        Tok::AssignDiv => {
            *op.m() = AssignOp::DivAssign;
            true
        }
        Tok::AssignMod => {
            *op.m() = AssignOp::ModAssign;
            true
        }
        Tok::AssignExp => {
            *op.m() = AssignOp::ExpAssign;
            true
        }
        Tok::AssignShl => {
            *op.m() = AssignOp::ShiftLeftAssign;
            true
        }
        Tok::AssignSar => {
            *op.m() = AssignOp::ShiftRightAssign;
            true
        }
        Tok::AssignShr => {
            *op.m() = AssignOp::ShiftRightLogicalAssign;
            true
        }
        Tok::AssignBitAnd => {
            *op.m() = AssignOp::BitAndAssign;
            true
        }
        Tok::AssignBitOr => {
            *op.m() = AssignOp::BitOrAssign;
            true
        }
        Tok::AssignBitXor => {
            *op.m() = AssignOp::BitXorAssign;
            true
        }
        Tok::AssignAnd => {
            *op.m() = AssignOp::AndAssign;
            true
        }
        Tok::AssignOr => {
            *op.m() = AssignOp::OrAssign;
            true
        }
        Tok::AssignNullish => {
            *op.m() = AssignOp::NullishAssign;
            true
        }
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// ParseError

/// Computes line/column for a byte offset.
pub unsafe fn compute_line_column(source: string_view, position: i32, line: Ptr<i32>, column: Ptr<i32>) {
    *line.m() = 1;
    *column.m() = 1;
    if position < 0 {
        return;
    }
    let limit = (position as usize).min(source.size());
    for i in 0..limit {
        if *source.index(i) as u8 == b'\n' {
            *line.m() = (*line).wrapping_add(1);
            *column.m() = 1;
        } else {
            *column.m() = (*column).wrapping_add(1);
        }
    }
}

impl ParseError {
    pub unsafe fn to_string(&self, ret: Ptr<string>) {
        string_printf(ret, c"%d:%d: %s".p(), rt::va!(self.line, self.column, self.message.c_str()));
    }
}

impl Parser {
    // ---------------------------------------------------------------------------
    // Entry points

    /// Parses a script. Returns nullptr and fills `error` on failure.
    pub unsafe fn parse_script(
        source: string_view,
        options: Ptr<ParseOptions>,
        error: Ptr<ParseError>,
    ) -> unique_ptr<Tree, default_delete<Tree>> {
        rt::scoped!(unique_ptr<Tree, default_delete<Tree>>, tree = make_unique::<_, unique_ptr<Tree, default_delete<Tree>>>(Tree::new()));
        tree.set_source(source);
        rt::object!(parser = Self::construct(tree.get(), tree.source(), options));
        let program = parser.parse_program();
        if program.is_null() || parser.has_error() {
            if !error.is_null() {
                error.assign(parser.error.p());
            }
            return unique_ptr::from_ptrrtcvoid(Ptr::null());
        }
        tree.set_root(program);
        unique_ptr::new_move(tree.p())
    }

    /// Parses a single expression (for the shell). Returns nullptr on failure.
    pub unsafe fn parse_expression_into(
        tree: Ptr<Tree>,
        source: string_view,
        options: Ptr<ParseOptions>,
        error: Ptr<ParseError>,
    ) -> Ptr<Expression> {
        let interned = tree.intern(source);
        rt::object!(parser = Self::construct(tree, interned, options));
        parser.advance();
        let expression = parser.parse_expression(false);
        if !expression.is_null() && !parser.has_error() && !parser.check(Tok::EOF) {
            parser.fail_unexpected();
        }
        if expression.is_null() || parser.has_error() {
            if !error.is_null() {
                error.assign(parser.error.p());
            }
            return Ptr::null();
        }
        expression
    }

    pub unsafe fn construct(&self, tree: Ptr<Tree>, source: string_view, options: Ptr<ParseOptions>) {
        self.m().tree = tree;
        self.m().source = source;
        self.m().options = *options;
        self.lexer.construct(source);
        self.m().prev_token_end = 0;
        self.m().failed = false;
        self.m().error = ParseError::new();
        self.m().function_state = ParserFunctionState::new();
        self.m().function_stack = vector::<ParserFunctionState, allocator<ParserFunctionState>>::new();
        self.m().depth = 0;
        self.m().function_state.strict = options.strict;
    }

    // ---------------------------------------------------------------------------
    // Token helpers

    pub unsafe fn advance(&self) {
        self.m().prev_token_end = self.cur().end;
        self.lexer.next();
        if self.lexer.has_error() && !self.failed {
            self.fail(self.lexer.error(), self.lexer.error_pos());
        }
    }

    pub unsafe fn eat(&self, type_: Tok) -> bool {
        if !self.check(type_) {
            return false;
        }
        self.advance();
        true
    }

    pub unsafe fn eat_name(&self, name: string_view) -> bool {
        if !self.check_name(name) {
            return false;
        }
        self.advance();
        true
    }

    pub unsafe fn expect(&self, type_: Tok) -> bool {
        if self.check(type_) {
            self.advance();
            return true;
        }
        self.fail_unexpected()
    }

    pub unsafe fn expect_name(&self, name: string_view) -> bool {
        if self.check_name(name) {
            self.advance();
            return true;
        }
        self.fail_unexpected()
    }

    pub unsafe fn can_insert_semicolon(&self) -> bool {
        self.check(Tok::EOF) || self.check(Tok::RightBrace) || self.cur().newline_before
    }

    pub unsafe fn consume_semicolon(&self) -> bool {
        if self.eat(Tok::Semicolon) {
            return true;
        }
        if self.can_insert_semicolon() {
            return true;
        }
        self.fail_unexpected()
    }

    /// Looks at the token after the current one without consuming anything.
    pub unsafe fn peek_next(&self, ret: Ptr<Token>) {
        rt::object!(LexerState, mut state = self.lexer.save());
        *ret.m() = Token::new_copy(self.lexer.next());
        let _next = rt::guard(ret);
        self.lexer.restore(state.p());
        core::mem::forget(_next);
    }

    pub unsafe fn peek_next2(&self, ret: Ptr<Token>) {
        rt::object!(LexerState, mut state = self.lexer.save());
        self.lexer.next();
        *ret.m() = Token::new_copy(self.lexer.next());
        let _next2 = rt::guard(ret);
        self.lexer.restore(state.p());
        core::mem::forget(_next2);
    }

    /// Errors.
    pub unsafe fn fail(&self, message: Ptr<string>, position: i32) -> bool {
        if !self.failed {
            self.m().failed = true;
            self.error.message.assign_str_str_2(message);
            self.m().error.position = position;
            compute_line_column(self.source, position, self.error.line.p(), self.error.column.p());
        }
        false
    }

    pub unsafe fn fail_unexpected(&self) -> bool {
        if self.failed {
            return false;
        }
        let token = self.cur();
        rt::scoped!(string, message = string::new());
        match token.type_ {
            Tok::EOF => {
                message.assign_str_2(c"Unexpected end of input".p());
            }
            Tok::Number | Tok::BigInt => {
                message.assign_str_2(c"Unexpected number".p());
            }
            Tok::String => {
                message.assign_str_2(c"Unexpected string".p());
            }
            Tok::TemplateHead | Tok::NoSubstitutionTemplate | Tok::TemplateMiddle | Tok::TemplateTail => {
                message.assign_str_2(c"Unexpected template string".p());
            }
            Tok::Name => {
                rt::temp!(t, string);
                rt::temp!(t_2, string);
                message.assign_move({
                    if self.is_reserved_word_in_context(token.value.to_basic_string_view()) {
                        *t_2.p().m() = string::with_value(c"Unexpected reserved word".p(), rt::zeroed!(allocator<i8>));
                    } else {
                        add_str_copy(t.p(), c"Unexpected identifier '".p(), token.value.p());
                        add_string(t_2.p(), t.live(), c"'".p());
                    }
                    t_2.live()
                });
            }
            Tok::Illegal => {
                message.assign_str_2(c"Invalid or unexpected token".p());
            }
            _ => {
                rt::scoped!(string, t = string::with_value(c"Unexpected token '".p(), rt::zeroed!(allocator<i8>)));
                rt::scoped!(
                    string,
                    t_2 = string::with_string_view(self.lexer.token_text(token), rt::zeroed!(allocator<i8>))
                );
                rt::object!(string, t_4 = add_string_string(t.p(), t_2.p()));
                rt::object!(string, t_3 = add_string(t_4, c"'".p()));
                message.assign_move(t_3);
            }
        }
        self.fail(message.p(), token.start)
    }

    // ---------------------------------------------------------------------------
    // Identifier classification

    pub unsafe fn is_reserved_word_in_context(&self, name: string_view) -> bool {
        if eq(name, string_view::of(c"yield")) {
            return self.function_state.strict || self.function_state.is_generator;
        }
        if eq(name, string_view::of(c"await")) {
            return self.function_state.is_async || self.function_state.in_static_block;
        }
        if self.function_state.strict && is_strict_reserved_word(name) {
            return true;
        }
        false
    }

    /// Identifier classification.
    /// Name usable as a binding/reference
    pub unsafe fn is_identifier_token(&self) -> bool {
        if !self.check(Tok::Name) {
            return false;
        }
        if self.cur().has_escape {
            // lenient
            return true;
        }
        !self.is_reserved_word_in_context(self.cur().value.to_basic_string_view())
    }

    pub unsafe fn token_can_start_property_name(type_: Tok) -> bool {
        match type_ {
            Tok::Name | Tok::PrivateName | Tok::String | Tok::Number | Tok::BigInt | Tok::LeftBracket => true,
            _ => is_keyword(type_),
        }
    }

    pub unsafe fn is_let_declaration_start(&self) -> bool {
        // Current token is the name `let`.
        if self.function_state.strict {
            return true;
        }
        rt::object!(Token, next = self.peek_next());
        if matches!(next.type_, Tok::LeftBracket | Tok::LeftBrace) {
            return true;
        }
        if matches!(next.type_, Tok::Name) {
            // `let` followed by an identifier (on any line) is a declaration; `let`
            // followed by a keyword such as `in` or `instanceof` is an identifier.
            return true;
        }
        false
    }

    pub unsafe fn is_using_declaration_start(&self) -> bool {
        // Current token is the name `using`; a declaration if followed on the
        // same line by a binding identifier that is not `in`/`of`.
        rt::object!(Token, next = self.peek_next());
        if next.newline_before {
            return false;
        }
        if !matches!(next.type_, Tok::Name) {
            return false;
        }
        if eq_str(next.value.p(), c"of".p()) && !next.has_escape {
            // `for (using of x)` iterates with the identifier `using`, but V8 (and
            // the spec) accept `using of = 1` as a declaration of `of` in C-style
            // for loops and plain statements, and `for (using of of x)` declares `of`.
            rt::object!(Token, next2 = self.peek_next2());
            return matches!(next2.type_, Tok::Assign)
                || (matches!(next2.type_, Tok::Name) && !next2.has_escape && eq_str(next2.value.p(), c"of".p()));
        }
        true
    }

    pub unsafe fn token_starts_expression(&self) -> bool {
        match self.peek_type() {
            Tok::Name
            | Tok::PrivateName
            | Tok::Number
            | Tok::BigInt
            | Tok::String
            | Tok::TemplateHead
            | Tok::NoSubstitutionTemplate
            | Tok::RegExp
            | Tok::LeftParen
            | Tok::LeftBracket
            | Tok::LeftBrace
            | Tok::Add
            | Tok::Sub
            | Tok::Not
            | Tok::BitNot
            | Tok::Inc
            | Tok::Dec
            | Tok::Div
            | Tok::AssignDiv
            | Tok::This
            | Tok::Super
            | Tok::New
            | Tok::Function
            | Tok::Class
            | Tok::Typeof
            | Tok::Void
            | Tok::Delete
            | Tok::Null
            | Tok::True
            | Tok::False
            | Tok::Import
            | Tok::Mod => true,
            _ => false,
        }
    }

    // ---------------------------------------------------------------------------
    // Program and statements

    /// --- program & statements ---
    pub unsafe fn parse_program(&self) -> Ptr<Program> {
        let program = self.make::<Program>(0);
        self.advance();
        if self.has_error() {
            return Ptr::null();
        }
        let mut strict = self.function_state.strict;
        if !self.parse_directive_prologue(program.body.p(), strict.p()) {
            return Ptr::null();
        }
        program.m().strict = strict;
        while !self.check(Tok::EOF) {
            if self.has_error() {
                return Ptr::null();
            }
            let statement = self.parse_statement_list_item();
            if statement.is_null() {
                return Ptr::null();
            }
            program.body.push_back_copy(statement);
        }
        program.m().end = self.source.size() as i32;
        program
    }

    /// Parses leading string-literal expression statements. Sets *strict when a
    /// "use strict" directive is found (and switches the parser to strict mode).
    pub unsafe fn parse_directive_prologue(
        &self,
        body: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>,
        strict: Ptr<bool>,
    ) -> bool {
        while self.check(Tok::String) {
            rt::scoped!(Token, string_token = Token::new_copy(self.cur()));
            let start = self.start_pos();
            let statement = self.parse_statement_list_item();
            if statement.is_null() {
                return false;
            }
            body.push_back_copy(statement);
            let expression_statement = statement.as_mut::<ExpressionStatement, { ExpressionStatement::KIND as u8 }>();
            if expression_statement.is_null() {
                return true;
            }
            let literal = expression_statement.expression.as_mut::<StringLiteral, { StringLiteral::KIND as u8 }>();
            if literal.is_null() || literal.start != start || literal.end != string_token.end {
                // e.g. "a" + b; or "a".length; -- not a directive
                return true;
            }
            expression_statement.m().is_directive = true;
            expression_statement.m().directive =
                self.slice(string_token.start.wrapping_add(1), string_token.end.wrapping_sub(1));
            if eq(expression_statement.directive, string_view::of(c"use strict")) {
                *strict.m() = true;
                self.m().function_state.strict = true;
            }
        }
        true
    }

    pub unsafe fn parse_statement_list_item(&self) -> Ptr<Statement> { self.parse_statement(false) }

    /// `single_statement` is true for the body of if/loops/with/labels, where
    /// declarations are not allowed (`if (x) let y;` is `let` the identifier
    /// followed by an error, `if (x) const y = 1;` is a syntax_error). Annex B
    /// allows plain function declarations there in sloppy mode.
    pub unsafe fn parse_statement(&self, single_statement: bool) -> Ptr<Statement> {
        let _guard = rt::scoped(DepthGuard::new(self.depth.p()));
        if self.depth > MAX_DEPTH {
            self.fail(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Maximum nesting depth exceeded".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                self.start_pos(),
            );
            return Ptr::null();
        }
        if self.has_error() {
            return Ptr::null();
        }
        let start = self.start_pos();
        match self.peek_type() {
            Tok::LeftBrace => self.parse_block().cast(),
            Tok::Semicolon => {
                self.advance();
                self.finish_empty_statement(self.make::<EmptyStatement>(start)).cast()
            }
            Tok::Var => self.parse_variable_statement(VariableKind::Var, start),
            Tok::Const => {
                if single_statement {
                    self.fail(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Lexical declaration cannot appear in a single-statement context".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        start,
                    );
                    return Ptr::null();
                }
                self.parse_variable_statement(VariableKind::Const, start)
            }
            Tok::If => self.parse_if_statement(),
            Tok::For => self.parse_for_statement(),
            Tok::While => self.parse_while_statement(),
            Tok::Do => self.parse_do_while_statement(),
            Tok::Continue => self.parse_break_continue(false),
            Tok::Break => self.parse_break_continue(true),
            Tok::Return => self.parse_return_statement(),
            Tok::With => self.parse_with_statement(),
            Tok::Switch => self.parse_switch_statement(),
            Tok::Throw => self.parse_throw_statement(),
            Tok::Try => self.parse_try_statement(),
            Tok::Debugger => {
                self.advance();
                if !self.consume_semicolon() {
                    return Ptr::null();
                }
                self.finish_debugger_statement(self.make::<DebuggerStatement>(start)).cast()
            }
            Tok::Function => {
                if single_statement
                    && (self.function_state.strict || {
                        rt::object!(Token, t = self.peek_next());
                        matches!(t.type_, Tok::Mul)
                    })
                {
                    self.fail(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Function declarations are not allowed in a single-statement context".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        start,
                    );
                    return Ptr::null();
                }
                self.parse_function_declaration(start, false)
            }
            Tok::Class => {
                if single_statement {
                    self.fail(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Class declaration cannot appear in a single-statement context".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        start,
                    );
                    return Ptr::null();
                }
                self.parse_class_declaration()
            }
            Tok::Import => {
                rt::object!(Token, next = self.peek_next());
                if matches!(next.type_, Tok::LeftParen | Tok::Period) {
                    return self.parse_expression_or_labeled_statement();
                }
                self.fail(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Cannot use import statement outside a module".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    start,
                );
                Ptr::null()
            }
            Tok::Export => {
                self.fail(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Unexpected token 'export'".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    start,
                );
                Ptr::null()
            }
            Tok::Name => {
                if self.cur().has_escape {
                    return self.parse_expression_or_labeled_statement();
                }
                let name = self.cur().value.p();
                if eq_str(name, c"let".p()) {
                    if single_statement {
                        // ExpressionStatement has a [lookahead != `let [`] restriction;
                        // any other `let` here is an identifier (and `let x` is an error
                        // reported when the `x` is not followed by a terminator).
                        if {
                            rt::object!(Token, t = self.peek_next());
                            matches!(t.type_, Tok::LeftBracket)
                        } {
                            self.fail(
                                Ptr::to(
                                    &mut rt::scoped(string::with_value(
                                        c"Lexical declaration cannot appear in a single-statement context".p(),
                                        rt::zeroed!(allocator<i8>),
                                    ))
                                    .0,
                                ),
                                start,
                            );
                            return Ptr::null();
                        }
                    } else if self.is_let_declaration_start() {
                        return self.parse_variable_statement(VariableKind::Let, start);
                    }
                }
                if eq_str(name, c"async".p()) {
                    rt::object!(Token, next = self.peek_next());
                    if matches!(next.type_, Tok::Function) && !next.newline_before {
                        if single_statement {
                            self.fail(
                                Ptr::to(
                                    &mut rt::scoped(string::with_value(
                                        c"Async functions can only be declared at the top level or inside a block".p(),
                                        rt::zeroed!(allocator<i8>),
                                    ))
                                    .0,
                                ),
                                start,
                            );
                            return Ptr::null();
                        }
                        self.advance();
                        return self.parse_function_declaration(start, true);
                    }
                }
                if eq_str(name, c"using".p()) && !single_statement && self.is_using_declaration_start() {
                    return self.parse_variable_statement(VariableKind::Using, start);
                }
                if eq_str(name, c"await".p()) && !single_statement && self.function_state.is_async {
                    rt::object!(Token, next = self.peek_next());
                    if matches!(next.type_, Tok::Name)
                        && !next.has_escape
                        && eq_str(next.value.p(), c"using".p())
                        && !next.newline_before
                    {
                        rt::object!(Token, next2 = self.peek_next2());
                        if matches!(next2.type_, Tok::Name) && !next2.newline_before {
                            self.advance(); // await
                            return self.parse_variable_statement(VariableKind::AwaitUsing, start);
                        }
                    }
                }
                self.parse_expression_or_labeled_statement()
            }
            _ => self.parse_expression_or_labeled_statement(),
        }
    }

    pub unsafe fn parse_block(&self) -> Ptr<BlockStatement> {
        let block = self.make::<BlockStatement>(self.start_pos());
        if !self.expect(Tok::LeftBrace) {
            return Ptr::null();
        }
        while !self.check(Tok::RightBrace) {
            if self.has_error() || self.check(Tok::EOF) {
                self.fail_unexpected();
                return Ptr::null();
            }
            let statement = self.parse_statement_list_item();
            if statement.is_null() {
                return Ptr::null();
            }
            block.body.push_back_copy(statement);
        }
        self.advance();
        self.finish_block_statement(block)
    }

    pub unsafe fn parse_variable_statement(&self, kind: VariableKind, start: i32) -> Ptr<Statement> {
        self.advance(); // var / let / const / using
        let declaration = self.parse_variable_declaration_list(kind, start, false, false);
        if declaration.is_null() {
            return Ptr::null();
        }
        if !self.consume_semicolon() {
            return Ptr::null();
        }
        self.finish_variable_declaration(declaration).cast()
    }

    pub unsafe fn parse_variable_declaration_list(
        &self,
        kind: VariableKind,
        start: i32,
        no_in: bool,
        for_init: bool,
    ) -> Ptr<VariableDeclaration> {
        let declaration = self.make::<VariableDeclaration>(start);
        declaration.m().declaration_kind = kind;
        loop {
            let declarator = self.make::<VariableDeclarator>(self.start_pos());
            declarator.m().target = self.parse_binding_pattern();
            if declarator.target.is_null() {
                return Ptr::null();
            }
            if self.eat(Tok::Assign) {
                declarator.m().init = self.parse_assignment(no_in);
                if declarator.init.is_null() {
                    return Ptr::null();
                }
            } else if !for_init
                && (matches!(kind, VariableKind::Const) || !declarator.target.is::<{ Identifier::KIND as u8 }>())
            {
                // `const x;` and `let {a};` are errors; the target rejects them too,
                // but a missing initializer makes the tree lie about the semantics.
                self.fail(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Missing initializer in declaration".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    self.prev_end(),
                );
                return Ptr::null();
            }
            self.finish_variable_declarator(declarator);
            declaration.declarations.push_back_copy(declarator);
            if !self.eat(Tok::Comma) {
                break;
            }
        }
        self.finish_variable_declaration(declaration)
    }

    pub unsafe fn parse_if_statement(&self) -> Ptr<Statement> {
        let statement = self.make::<IfStatement>(self.start_pos());
        self.advance();
        if !self.expect(Tok::LeftParen) {
            return Ptr::null();
        }
        statement.m().test = self.parse_expression(false);
        if statement.test.is_null() {
            return Ptr::null();
        }
        if !self.expect(Tok::RightParen) {
            return Ptr::null();
        }
        statement.m().consequent = self.parse_statement(true);
        if statement.consequent.is_null() {
            return Ptr::null();
        }
        if self.eat(Tok::Else) {
            statement.m().alternate = self.parse_statement(true);
            if statement.alternate.is_null() {
                return Ptr::null();
            }
        }
        self.finish_if_statement(statement).cast()
    }

    pub unsafe fn parse_for_statement(&self) -> Ptr<Statement> {
        let start = self.start_pos();
        self.advance(); // for
        let mut is_await = false;
        if self.check_name(string_view::of(c"await")) {
            is_await = true;
            self.advance();
        }
        if !self.expect(Tok::LeftParen) {
            return Ptr::null();
        }
        let mut init: Ptr<Node> = Ptr::null();
        let mut left: Ptr<Node> = Ptr::null();
        let mut is_declaration = false;
        let mut kind = VariableKind::Var;
        if self.check(Tok::Var) {
            is_declaration = true;
            kind = VariableKind::Var;
        } else if self.check(Tok::Const) {
            is_declaration = true;
            kind = VariableKind::Const;
        } else if self.check_name(string_view::of(c"let")) && self.is_let_declaration_start() {
            is_declaration = true;
            kind = VariableKind::Let;
        } else if self.check_name(string_view::of(c"using")) && self.is_using_declaration_start() {
            is_declaration = true;
            kind = VariableKind::Using;
        } else if self.check_name(string_view::of(c"await")) && self.function_state.is_async {
            rt::object!(Token, next = self.peek_next());
            if matches!(next.type_, Tok::Name)
                && !next.has_escape
                && eq_str(next.value.p(), c"using".p())
                && !next.newline_before
            {
                rt::object!(Token, next2 = self.peek_next2());
                if matches!(next2.type_, Tok::Name) && !next2.newline_before {
                    self.advance();
                    is_declaration = true;
                    kind = VariableKind::AwaitUsing;
                }
            }
        }
        if self.check(Tok::Semicolon) {
            // for (;;)
        } else if is_declaration {
            let declaration_start = self.start_pos();
            self.advance(); // var / let / const / using
            let declaration = self.parse_variable_declaration_list(kind, declaration_start, true, true);
            if declaration.is_null() {
                return Ptr::null();
            }
            if self.check(Tok::In) || self.check_name(string_view::of(c"of")) {
                left = declaration.base.base.p();
            } else {
                init = declaration.base.base.p();
            }
        } else {
            let mut expression = self.parse_expression(true);
            if expression.is_null() {
                return Ptr::null();
            }
            if self.check(Tok::In) || self.check_name(string_view::of(c"of")) {
                if expression.is::<{ ObjectExpression::KIND as u8 }>()
                    || expression.is::<{ ArrayExpression::KIND as u8 }>()
                {
                    expression = self.to_pattern(expression, false);
                    if expression.is_null() {
                        return Ptr::null();
                    }
                } else if !self.is_valid_simple_assignment_target(expression) {
                    self.fail(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Invalid left-hand side in for-loop".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        expression.start,
                    );
                    return Ptr::null();
                }
                left = expression.cast();
            } else {
                init = expression.cast();
            }
        }
        if !left.is_null() {
            let is_of = self.check_name(string_view::of(c"of"));
            self.advance(); // in / of
            let right: Ptr<Expression> =
                if is_of { self.parse_assignment(false) } else { self.parse_expression(false) };
            if right.is_null() {
                return Ptr::null();
            }
            if !self.expect(Tok::RightParen) {
                return Ptr::null();
            }
            let body = self.parse_statement(true);
            if body.is_null() {
                return Ptr::null();
            }
            if is_of {
                let statement = self.make::<ForOfStatement>(start);
                statement.m().left = left;
                statement.m().right = right;
                statement.m().body = body;
                statement.m().is_await = is_await;
                return self.finish_for_of_statement(statement).cast();
            }
            if is_await {
                self.fail(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(c"Unexpected token 'in'".p(), rt::zeroed!(allocator<i8>))).0,
                    ),
                    start,
                );
                return Ptr::null();
            }
            let statement = self.make::<ForInStatement>(start);
            statement.m().left = left;
            statement.m().right = right;
            statement.m().body = body;
            return self.finish_for_in_statement(statement).cast();
        }
        if is_await {
            self.fail_unexpected();
            return Ptr::null();
        }
        let statement = self.make::<ForStatement>(start);
        statement.m().init = init;
        if !self.expect(Tok::Semicolon) {
            return Ptr::null();
        }
        if !self.check(Tok::Semicolon) {
            statement.m().test = self.parse_expression(false);
            if statement.test.is_null() {
                return Ptr::null();
            }
        }
        if !self.expect(Tok::Semicolon) {
            return Ptr::null();
        }
        if !self.check(Tok::RightParen) {
            statement.m().update = self.parse_expression(false);
            if statement.update.is_null() {
                return Ptr::null();
            }
        }
        if !self.expect(Tok::RightParen) {
            return Ptr::null();
        }
        statement.m().body = self.parse_statement(true);
        if statement.body.is_null() {
            return Ptr::null();
        }
        self.finish_for_statement(statement).cast()
    }

    pub unsafe fn parse_while_statement(&self) -> Ptr<Statement> {
        let statement = self.make::<WhileStatement>(self.start_pos());
        self.advance();
        if !self.expect(Tok::LeftParen) {
            return Ptr::null();
        }
        statement.m().test = self.parse_expression(false);
        if statement.test.is_null() {
            return Ptr::null();
        }
        if !self.expect(Tok::RightParen) {
            return Ptr::null();
        }
        statement.m().body = self.parse_statement(true);
        if statement.body.is_null() {
            return Ptr::null();
        }
        self.finish_while_statement(statement).cast()
    }

    pub unsafe fn parse_do_while_statement(&self) -> Ptr<Statement> {
        let statement = self.make::<DoWhileStatement>(self.start_pos());
        self.advance();
        statement.m().body = self.parse_statement(true);
        if statement.body.is_null() {
            return Ptr::null();
        }
        if !self.expect(Tok::While) {
            return Ptr::null();
        }
        if !self.expect(Tok::LeftParen) {
            return Ptr::null();
        }
        statement.m().test = self.parse_expression(false);
        if statement.test.is_null() {
            return Ptr::null();
        }
        if !self.expect(Tok::RightParen) {
            return Ptr::null();
        }
        // A semicolon after do-while is optional even without a newline.
        self.eat(Tok::Semicolon);
        self.finish_do_while_statement(statement).cast()
    }

    pub unsafe fn parse_break_continue(&self, is_break: bool) -> Ptr<Statement> {
        let start = self.start_pos();
        self.advance();
        let mut label: Ptr<Identifier> = Ptr::null();
        if self.check(Tok::Name) && !self.cur().newline_before && self.is_identifier_token() {
            label = self.parse_binding_identifier();
            if label.is_null() {
                return Ptr::null();
            }
        }
        if !self.consume_semicolon() {
            return Ptr::null();
        }
        if is_break {
            let statement = self.make::<BreakStatement>(start);
            statement.m().label = label;
            return self.finish_break_statement(statement).cast();
        }
        let statement = self.make::<ContinueStatement>(start);
        statement.m().label = label;
        self.finish_continue_statement(statement).cast()
    }

    pub unsafe fn parse_return_statement(&self) -> Ptr<Statement> {
        let statement = self.make::<ReturnStatement>(self.start_pos());
        self.advance();
        if !self.check(Tok::Semicolon) && !self.can_insert_semicolon() {
            statement.m().argument = self.parse_expression(false);
            if statement.argument.is_null() {
                return Ptr::null();
            }
        }
        if !self.consume_semicolon() {
            return Ptr::null();
        }
        self.finish_return_statement(statement).cast()
    }

    pub unsafe fn parse_with_statement(&self) -> Ptr<Statement> {
        let statement = self.make::<WithStatement>(self.start_pos());
        self.advance();
        if !self.expect(Tok::LeftParen) {
            return Ptr::null();
        }
        statement.m().object = self.parse_expression(false);
        if statement.object.is_null() {
            return Ptr::null();
        }
        if !self.expect(Tok::RightParen) {
            return Ptr::null();
        }
        statement.m().body = self.parse_statement(true);
        if statement.body.is_null() {
            return Ptr::null();
        }
        self.finish_with_statement(statement).cast()
    }

    pub unsafe fn parse_switch_statement(&self) -> Ptr<Statement> {
        let statement = self.make::<SwitchStatement>(self.start_pos());
        self.advance();
        if !self.expect(Tok::LeftParen) {
            return Ptr::null();
        }
        statement.m().discriminant = self.parse_expression(false);
        if statement.discriminant.is_null() {
            return Ptr::null();
        }
        if !self.expect(Tok::RightParen) {
            return Ptr::null();
        }
        if !self.expect(Tok::LeftBrace) {
            return Ptr::null();
        }
        while !self.check(Tok::RightBrace) {
            if self.has_error() {
                return Ptr::null();
            }
            let switch_case = self.make::<SwitchCase>(self.start_pos());
            if self.eat(Tok::Case) {
                switch_case.m().test = self.parse_expression(false);
                if switch_case.test.is_null() {
                    return Ptr::null();
                }
            } else if !self.expect(Tok::Default) {
                return Ptr::null();
            }
            if !self.expect(Tok::Colon) {
                return Ptr::null();
            }
            while !self.check(Tok::Case) && !self.check(Tok::Default) && !self.check(Tok::RightBrace) {
                if self.has_error() || self.check(Tok::EOF) {
                    self.fail_unexpected();
                    return Ptr::null();
                }
                let consequent = self.parse_statement_list_item();
                if consequent.is_null() {
                    return Ptr::null();
                }
                switch_case.consequent.push_back_copy(consequent);
            }
            statement.cases.push_back_move(self.finish_switch_case(switch_case));
        }
        self.advance();
        self.finish_switch_statement(statement).cast()
    }

    pub unsafe fn parse_throw_statement(&self) -> Ptr<Statement> {
        let statement = self.make::<ThrowStatement>(self.start_pos());
        self.advance();
        if self.cur().newline_before {
            self.fail(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Illegal newline after throw".p(), rt::zeroed!(allocator<i8>)))
                        .0,
                ),
                self.start_pos(),
            );
            return Ptr::null();
        }
        statement.m().argument = self.parse_expression(false);
        if statement.argument.is_null() {
            return Ptr::null();
        }
        if !self.consume_semicolon() {
            return Ptr::null();
        }
        self.finish_throw_statement(statement).cast()
    }

    pub unsafe fn parse_try_statement(&self) -> Ptr<Statement> {
        let statement = self.make::<TryStatement>(self.start_pos());
        self.advance();
        statement.m().block = self.parse_block();
        if statement.block.is_null() {
            return Ptr::null();
        }
        if self.check(Tok::Catch) {
            let handler = self.make::<CatchClause>(self.start_pos());
            self.advance();
            if self.eat(Tok::LeftParen) {
                handler.m().param = self.parse_binding_pattern();
                if handler.param.is_null() {
                    return Ptr::null();
                }
                if !self.expect(Tok::RightParen) {
                    return Ptr::null();
                }
            }
            handler.m().body = self.parse_block();
            if handler.body.is_null() {
                return Ptr::null();
            }
            statement.m().handler = self.finish_catch_clause(handler);
        }
        if self.eat(Tok::Finally) {
            statement.m().finalizer = self.parse_block();
            if statement.finalizer.is_null() {
                return Ptr::null();
            }
        }
        if statement.handler.is_null() && statement.finalizer.is_null() {
            self.fail(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Missing catch or finally after try".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                self.start_pos(),
            );
            return Ptr::null();
        }
        self.finish_try_statement(statement).cast()
    }

    pub unsafe fn parse_expression_or_labeled_statement(&self) -> Ptr<Statement> {
        let start = self.start_pos();
        if self.check(Tok::Name) && self.is_identifier_token() {
            rt::object!(Token, next = self.peek_next());
            if matches!(next.type_, Tok::Colon) {
                let statement = self.make::<LabeledStatement>(start);
                statement.m().label = self.parse_binding_identifier();
                if statement.label.is_null() {
                    return Ptr::null();
                }
                self.advance(); // ':'
                statement.m().body = self.parse_statement(true);
                if statement.body.is_null() {
                    return Ptr::null();
                }
                return self.finish_labeled_statement(statement).cast();
            }
        }
        let statement = self.make::<ExpressionStatement>(start);
        statement.m().expression = self.parse_expression(false);
        if statement.expression.is_null() {
            return Ptr::null();
        }
        if !self.consume_semicolon() {
            return Ptr::null();
        }
        self.finish_expression_statement(statement).cast()
    }

    pub unsafe fn parse_function_declaration(&self, start: i32, is_async: bool) -> Ptr<Statement> {
        let fn_ = self.make::<FunctionDeclaration>(start);
        fn_.m().base_function_data.is_async = is_async;
        self.advance(); // function
        fn_.m().base_function_data.is_generator = self.eat(Tok::Mul);
        fn_.m().base_function_data.name = self.parse_binding_identifier();
        if fn_.base_function_data.name.is_null() {
            return Ptr::null();
        }
        if !self.parse_function_rest(
            if fn_.is_null() { Ptr::null() } else { fn_.cast::<u8>().add(size_of::<Statement>()).cast() },
            start,
            false,
            false,
            false,
            false,
        ) {
            return Ptr::null();
        }
        self.finish_function_declaration(fn_).cast()
    }

    pub unsafe fn parse_class_declaration(&self) -> Ptr<Statement> {
        let cls = self.make::<ClassDeclaration>(self.start_pos());
        if !self.parse_class(if cls.is_null() { Ptr::null() } else { cls.base_class_data.p() }, cls.start, false) {
            return Ptr::null();
        }
        if cls.base_class_data.name.is_null() {
            self.fail(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Class declarations require a name".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                cls.start,
            );
            return Ptr::null();
        }
        self.finish_class_declaration(cls).cast()
    }

    // ---------------------------------------------------------------------------
    // Functions and classes

    /// --- functions & classes ---
    pub unsafe fn parse_function_rest(
        &self,
        fn_: Ptr<FunctionData>,
        p2: i32,
        p3: bool,
        p4: bool,
        p5: bool,
        p6: bool,
    ) -> bool {
        self.function_stack.push_back_copy(self.function_state);
        let mut state = ParserFunctionState::new();
        state.is_async = fn_.is_async;
        state.is_generator = fn_.is_generator;
        state.is_arrow = false;
        state.in_function = true;
        state.strict = self.function_state.strict;
        self.m().function_state = state;
        let ok = self.parse_formal_parameters(fn_) && self.parse_function_body(fn_);
        fn_.m().strict = self.function_state.strict;
        self.m().function_state = *self.function_stack.back_mut();
        self.function_stack.pop_back();
        ok
    }

    pub unsafe fn parse_formal_parameters(&self, fn_: Ptr<FunctionData>) -> bool {
        if !self.expect(Tok::LeftParen) {
            return false;
        }
        while !self.check(Tok::RightParen) {
            if self.has_error() {
                return false;
            }
            if self.check(Tok::Ellipsis) {
                let rest = self.make::<RestElement>(self.start_pos());
                self.advance();
                rest.m().argument = self.parse_binding_pattern();
                if rest.argument.is_null() {
                    return false;
                }
                fn_.params.push_back_move(self.finish_rest_element(rest).cast());
                if !self.check(Tok::RightParen) {
                    return self.fail_unexpected();
                }
                break;
            }
            let param = self.parse_binding_element();
            if param.is_null() {
                return false;
            }
            fn_.params.push_back_copy(param);
            if !self.check(Tok::RightParen) && !self.expect(Tok::Comma) {
                return false;
            }
        }
        self.expect(Tok::RightParen)
    }

    pub unsafe fn parse_function_body(&self, fn_: Ptr<FunctionData>) -> bool {
        let body = self.make::<BlockStatement>(self.start_pos());
        if !self.expect(Tok::LeftBrace) {
            return false;
        }
        let mut strict = self.function_state.strict;
        if !self.parse_directive_prologue(body.body.p(), strict.p()) {
            return false;
        }
        while !self.check(Tok::RightBrace) {
            if self.has_error() || self.check(Tok::EOF) {
                return self.fail_unexpected();
            }
            let statement = self.parse_statement_list_item();
            if statement.is_null() {
                return false;
            }
            body.body.push_back_copy(statement);
        }
        self.advance();
        fn_.m().body = self.finish_block_statement(body);
        true
    }

    pub unsafe fn parse_arrow_body(&self, arrow: Ptr<ArrowFunctionExpression>) -> bool {
        if self.check(Tok::LeftBrace) {
            return self.parse_function_body(if arrow.is_null() {
                Ptr::null()
            } else {
                arrow.cast::<u8>().add(size_of::<Expression>()).cast()
            });
        }
        arrow.m().base_function_data.expression_body = self.parse_assignment(false);
        !arrow.base_function_data.expression_body.is_null()
    }

    pub unsafe fn parse_arrow_from_params(
        &self,
        params: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>,
        start: i32,
        is_async: bool,
    ) -> Ptr<Expression> {
        let arrow = self.make::<ArrowFunctionExpression>(start);
        arrow.m().base_function_data.is_arrow = true;
        arrow.m().base_function_data.is_async = is_async;
        let mut i: usize = 0;
        while i < params.size() {
            let mut param = *params.index_mut(i);
            let spread = param.as_mut::<SpreadElement, { SpreadElement::KIND as u8 }>();
            if !spread.is_null() {
                if i + 1 != params.size() {
                    self.fail(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Rest parameter must be last formal parameter".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        spread.start,
                    );
                    return Ptr::null();
                }
                let rest = self.make::<RestElement>(spread.start);
                rest.m().argument = self.to_pattern(spread.argument, true);
                if rest.argument.is_null() {
                    return Ptr::null();
                }
                rest.m().end = spread.end;
                param = rest.cast();
            } else {
                param = self.to_pattern(param, true);
                if param.is_null() {
                    return Ptr::null();
                }
            }
            arrow.base_function_data.params.push_back_copy(param);
            i += 1;
        }
        self.function_stack.push_back_copy(self.function_state);
        let mut state = ParserFunctionState::new();
        state.is_async = is_async;
        state.is_generator = false;
        state.is_arrow = true;
        state.in_function = true;
        state.strict = self.function_state.strict;
        self.m().function_state = state;
        let ok = self.parse_arrow_body(arrow);
        arrow.m().base_function_data.strict = self.function_state.strict;
        self.m().function_state = *self.function_stack.back_mut();
        self.function_stack.pop_back();
        if !ok {
            return Ptr::null();
        }
        self.finish_arrow_function_expression(arrow).cast()
    }

    pub unsafe fn parse_class(&self, cls: Ptr<ClassData>, p2: i32, p3: bool) -> bool {
        // A class expression in the heritage clause recurses into parse_class
        // through parse_left_hand_side and parse_primary, which have no guard.
        let _guard = rt::scoped(DepthGuard::new(self.depth.p()));
        if self.depth > MAX_DEPTH {
            self.fail(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Maximum nesting depth exceeded".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                self.start_pos(),
            );
            return false;
        }
        self.advance(); // class
        let saved_strict = self.function_state.strict;
        self.m().function_state.strict = true;
        if self.check(Tok::Name) && !self.check_name(string_view::of(c"extends")) {
            cls.m().name = self.parse_binding_identifier();
            if cls.name.is_null() {
                return false;
            }
        }
        if self.eat(Tok::Extends) {
            cls.m().super_class = self.parse_left_hand_side();
            if cls.super_class.is_null() {
                return false;
            }
        }
        let body = self.make::<ClassBody>(self.start_pos());
        if !self.expect(Tok::LeftBrace) {
            return false;
        }
        while !self.check(Tok::RightBrace) {
            if self.has_error() || self.check(Tok::EOF) {
                return self.fail_unexpected();
            }
            if self.eat(Tok::Semicolon) {
                continue;
            }
            let member = self.parse_class_member();
            if member.is_null() {
                return false;
            }
            body.members.push_back_copy(member);
        }
        self.advance();
        cls.m().body = self.finish_class_body(body);
        self.m().function_state.strict = saved_strict;
        true
    }

    pub unsafe fn parse_class_member(&self) -> Ptr<Node> {
        let start = self.start_pos();
        let mut is_static = false;
        if self.check_name(string_view::of(c"static")) {
            rt::object!(Token, next = self.peek_next());
            if matches!(next.type_, Tok::LeftBrace) {
                // static { ... }
                self.advance();
                let block = self.make::<StaticBlock>(start);
                self.advance(); // '{'
                self.function_stack.push_back_copy(self.function_state);
                let mut state = ParserFunctionState::new();
                state.in_function = true;
                state.in_static_block = true;
                state.strict = true;
                self.m().function_state = state;
                let mut ok = true;
                while !self.check(Tok::RightBrace) {
                    if self.has_error() || self.check(Tok::EOF) {
                        ok = self.fail_unexpected();
                        break;
                    }
                    let statement = self.parse_statement_list_item();
                    if statement.is_null() {
                        ok = false;
                        break;
                    }
                    block.body.push_back_copy(statement);
                }
                self.m().function_state = *self.function_stack.back_mut();
                self.function_stack.pop_back();
                if !ok {
                    return Ptr::null();
                }
                self.advance(); // '}'
                return self.finish_static_block(block).cast();
            }
            let mut is_modifier =
                !matches!(next.type_, Tok::LeftParen | Tok::Assign | Tok::Semicolon | Tok::RightBrace);
            if is_modifier {
                is_static = true;
                self.advance();
            }
        }
        let mut method_kind = MethodKind::Method;
        let mut is_async = false;
        let mut is_generator = false;
        let mut is_accessor = false;
        if self.check_name(string_view::of(c"get"))
            || self.check_name(string_view::of(c"set"))
            || self.check_name(string_view::of(c"async"))
        {
            rt::object!(Token, next = self.peek_next());
            let mut is_modifier =
                !(matches!(next.type_, Tok::LeftParen | Tok::Assign | Tok::Semicolon | Tok::RightBrace)
                    || (eq_str(self.cur().value.p(), c"async".p()) && next.newline_before));
            // `get`/`set` must be followed by a property name; `get\n*m() {}` is a
            // field named `get` (ASI) followed by a generator method.
            if is_modifier
                && !eq_str(self.cur().value.p(), c"async".p())
                && !Self::token_can_start_property_name(next.type_)
            {
                is_modifier = false;
            }
            if is_modifier {
                if eq_str(self.cur().value.p(), c"get".p()) {
                    method_kind = MethodKind::Get;
                    is_accessor = true;
                } else if eq_str(self.cur().value.p(), c"set".p()) {
                    method_kind = MethodKind::Set;
                    is_accessor = true;
                } else {
                    is_async = true;
                }
                self.advance();
            }
        }
        if self.check(Tok::Mul) {
            is_generator = true;
            self.advance();
        }
        // `accessor` [no LineTerminator here] ClassElementName: an auto-accessor
        // field. Otherwise `accessor` is an ordinary field or method name.
        let mut is_auto_accessor = false;
        if !is_accessor && !is_async && !is_generator && self.check_name(string_view::of(c"accessor")) {
            rt::object!(Token, next = self.peek_next());
            let mut is_modifier =
                !(matches!(next.type_, Tok::LeftParen | Tok::Assign | Tok::Semicolon | Tok::RightBrace)
                    || next.newline_before);
            if is_modifier {
                is_auto_accessor = true;
                self.advance();
            }
        }
        let mut computed = false;
        let key_start = self.start_pos();
        let key = self.parse_property_key(computed.p(), true);
        if key.is_null() {
            return Ptr::null();
        }
        if !is_auto_accessor && (self.check(Tok::LeftParen) || is_accessor || is_async || is_generator) {
            let method = self.make::<MethodDefinition>(start);
            method.m().key = key;
            method.m().computed = computed;
            method.m().is_static = is_static;
            method.m().method_kind = method_kind;
            if !is_static && !computed && matches!(method_kind, MethodKind::Method) {
                let mut is_constructor = false;
                let id = key.as_mut::<Identifier, { Identifier::KIND as u8 }>();
                if !id.is_null() {
                    is_constructor = eq(id.name, string_view::of(c"constructor"));
                } else {
                    let str_ = key.as_mut::<StringLiteral, { StringLiteral::KIND as u8 }>();
                    if !str_.is_null() {
                        is_constructor = eq_str(str_.value.p(), c"constructor".p());
                    }
                }
                if is_constructor {
                    method.m().method_kind = MethodKind::Constructor;
                }
            }
            let fn_ = self.make::<FunctionExpression>(key_start);
            fn_.m().base_function_data.is_async = is_async;
            fn_.m().base_function_data.is_generator = is_generator;
            if !self.parse_function_rest(
                if fn_.is_null() { Ptr::null() } else { fn_.cast::<u8>().add(size_of::<Expression>()).cast() },
                key_start,
                true,
                matches!(method_kind, MethodKind::Get),
                matches!(method_kind, MethodKind::Set),
                matches!(method.method_kind, MethodKind::Constructor),
            ) {
                return Ptr::null();
            }
            method.m().value = self.finish_function_expression(fn_);
            return self.finish_method_definition(method).cast();
        }
        // Field definition.
        let field = self.make::<PropertyDefinition>(start);
        field.m().key = key;
        field.m().computed = computed;
        field.m().is_static = is_static;
        field.m().is_auto_accessor = is_auto_accessor;
        if self.eat(Tok::Assign) {
            self.function_stack.push_back_copy(self.function_state);
            let mut state = ParserFunctionState::new();
            state.in_function = true;
            state.in_class_field_init = true;
            state.strict = true;
            self.m().function_state = state;
            field.m().value = self.parse_assignment(false);
            self.m().function_state = *self.function_stack.back_mut();
            self.function_stack.pop_back();
            if field.value.is_null() {
                return Ptr::null();
            }
        }
        if !self.consume_semicolon() {
            return Ptr::null();
        }
        self.finish_property_definition(field).cast()
    }

    pub unsafe fn parse_property_key(&self, computed: Ptr<bool>, allow_private: bool) -> Ptr<Expression> {
        *computed.m() = false;
        let start = self.start_pos();
        match self.peek_type() {
            Tok::String => {
                let literal = self.make::<StringLiteral>(start);
                literal.value.assign_str_str_2(self.cur().value.p());
                literal.m().raw = self.slice(self.cur().start, self.cur().end);
                self.advance();
                self.finish_string_literal(literal).cast()
            }
            Tok::Number => {
                let literal = self.make::<NumericLiteral>(start);
                literal.m().value = self.cur().number_value;
                literal.m().raw = self.slice(self.cur().start, self.cur().end);
                self.advance();
                self.finish_numeric_literal(literal).cast()
            }
            Tok::BigInt => {
                let literal = self.make::<BigIntLiteral>(start);
                literal.m().raw = self.slice(self.cur().start, self.cur().end);
                self.advance();
                self.finish_bigint_literal(literal).cast()
            }
            Tok::LeftBracket => {
                self.advance();
                *computed.m() = true;
                let key = self.parse_assignment(false);
                if key.is_null() {
                    return Ptr::null();
                }
                if !self.expect(Tok::RightBracket) {
                    return Ptr::null();
                }
                key
            }
            Tok::PrivateName => {
                if !allow_private {
                    self.fail_unexpected();
                    return Ptr::null();
                }
                let id = self.make::<PrivateIdentifier>(start);
                id.m().name = self.intern(self.cur().value.p());
                self.advance();
                self.finish_private_identifier(id).cast()
            }
            _ => {
                if self.check(Tok::Name) || is_keyword(self.peek_type()) {
                    return self.parse_identifier_name().cast();
                }
                self.fail_unexpected();
                Ptr::null()
            }
        }
    }

    // ---------------------------------------------------------------------------
    // Expressions

    /// --- expressions ---
    pub unsafe fn parse_expression(&self, no_in: bool) -> Ptr<Expression> {
        let start = self.start_pos();
        let expression = self.parse_assignment(no_in);
        if expression.is_null() {
            return Ptr::null();
        }
        if !self.check(Tok::Comma) {
            return expression;
        }
        let sequence = self.make::<SequenceExpression>(start);
        sequence.expressions.push_back_copy(expression);
        while self.eat(Tok::Comma) {
            let next = self.parse_assignment(no_in);
            if next.is_null() {
                return Ptr::null();
            }
            sequence.expressions.push_back_copy(next);
        }
        self.finish_sequence_expression(sequence).cast()
    }

    pub unsafe fn parse_assignment(&self, no_in: bool) -> Ptr<Expression> {
        let _guard = rt::scoped(DepthGuard::new(self.depth.p()));
        if self.depth > MAX_DEPTH {
            self.fail(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Maximum nesting depth exceeded".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                self.start_pos(),
            );
            return Ptr::null();
        }
        if self.has_error() {
            return Ptr::null();
        }
        if self.check_name(string_view::of(c"yield"))
            && (self.function_state.is_generator || self.function_state.strict)
        {
            if self.function_state.is_generator {
                return self.parse_yield(no_in);
            }
            // `yield` in strict non-generator code is a reserved word.
            self.fail_unexpected();
            return Ptr::null();
        }
        let start = self.start_pos();
        // Single-identifier arrow function: x => ...
        if self.check(Tok::Name) && self.is_identifier_token() && !self.check_name(string_view::of(c"async")) {
            rt::object!(Token, next = self.peek_next());
            if matches!(next.type_, Tok::Arrow) && !next.newline_before {
                let param = self.parse_binding_identifier();
                if param.is_null() {
                    return Ptr::null();
                }
                self.advance(); // =>
                return self.parse_arrow_from_params(
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[param.cast()]))).0),
                    start,
                    false,
                );
            }
        }
        if self.check_name(string_view::of(c"async")) {
            // async x => ... (async function/arrow with parens are handled by the
            // primary expression parser), or `async => ...` with async as the
            // parameter name.
            rt::object!(Token, next = self.peek_next());
            if matches!(next.type_, Tok::Arrow) && !next.newline_before {
                let param = self.parse_binding_identifier();
                if param.is_null() {
                    return Ptr::null();
                }
                self.advance(); // =>
                return self.parse_arrow_from_params(
                    Ptr::to(&mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[param.cast()]))).0),
                    start,
                    false,
                );
            }
            if matches!(next.type_, Tok::Name) && !next.newline_before {
                rt::object!(Token, next2 = self.peek_next2());
                if matches!(next2.type_, Tok::Arrow) && !next2.newline_before {
                    self.advance(); // async
                    self.function_stack.push_back_copy(self.function_state);
                    self.m().function_state.is_async = true;
                    let param = self.parse_binding_identifier();
                    self.m().function_state = *self.function_stack.back_mut();
                    self.function_stack.pop_back();
                    if param.is_null() {
                        return Ptr::null();
                    }
                    self.advance(); // =>
                    return self.parse_arrow_from_params(
                        Ptr::to(
                            &mut rt::scoped(vector::from_initializer_list(initializer_list::of(&[param.cast()]))).0,
                        ),
                        start,
                        true,
                    );
                }
            }
        }
        let mut left = self.parse_conditional(no_in);
        if left.is_null() {
            return Ptr::null();
        }
        let mut op = AssignOp::Assign;
        if !assign_op_of_token(self.peek_type(), op.p()) {
            return left;
        }
        if self.is_bare_arrow(left) {
            self.fail_unexpected();
            return Ptr::null();
        }
        if matches!(op, AssignOp::Assign)
            && (left.is::<{ ObjectExpression::KIND as u8 }>() || left.is::<{ ArrayExpression::KIND as u8 }>())
        {
            left = self.to_pattern(left, false);
            if left.is_null() {
                return Ptr::null();
            }
        } else if !self.is_valid_simple_assignment_target(left) {
            self.fail(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Invalid left-hand side in assignment".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                left.start,
            );
            return Ptr::null();
        }
        self.advance(); // operator
        let assignment = self.make::<AssignmentExpression>(left.start);
        assignment.m().op = op;
        assignment.m().left = left;
        assignment.m().right = self.parse_assignment(no_in);
        if assignment.right.is_null() {
            return Ptr::null();
        }
        self.finish_assignment_expression(assignment).cast()
    }

    pub unsafe fn parse_yield(&self, no_in: bool) -> Ptr<Expression> {
        let yield_ = self.make::<YieldExpression>(self.start_pos());
        self.advance(); // yield
        if self.cur().newline_before {
            return self.finish_yield_expression(yield_).cast();
        }
        if self.eat(Tok::Mul) {
            yield_.m().delegate = true;
            yield_.m().argument = self.parse_assignment(no_in);
            if yield_.argument.is_null() {
                return Ptr::null();
            }
            return self.finish_yield_expression(yield_).cast();
        }
        if self.token_starts_expression() {
            yield_.m().argument = self.parse_assignment(no_in);
            if yield_.argument.is_null() {
                return Ptr::null();
            }
        }
        self.finish_yield_expression(yield_).cast()
    }

    pub unsafe fn parse_conditional(&self, no_in: bool) -> Ptr<Expression> {
        let start = self.start_pos();
        let test = self.parse_binary(0, no_in);
        if test.is_null() {
            return Ptr::null();
        }
        if !self.check(Tok::Question) {
            return test;
        }
        if self.is_bare_arrow(test) {
            return test;
        }
        self.advance();
        let conditional = self.make::<ConditionalExpression>(start);
        conditional.m().test = test;
        conditional.m().consequent = self.parse_assignment(false);
        if conditional.consequent.is_null() {
            return Ptr::null();
        }
        if !self.expect(Tok::Colon) {
            return Ptr::null();
        }
        conditional.m().alternate = self.parse_assignment(no_in);
        if conditional.alternate.is_null() {
            return Ptr::null();
        }
        self.finish_conditional_expression(conditional).cast()
    }

    pub unsafe fn parse_binary(&self, min_precedence: i32, no_in: bool) -> Ptr<Expression> {
        // The right operand of a right-associative operator (`**`) recurses into
        // parse_binary, so this frame counts toward the nesting depth.
        let _guard = rt::scoped(DepthGuard::new(self.depth.p()));
        if self.depth > MAX_DEPTH {
            self.fail(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Maximum nesting depth exceeded".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                self.start_pos(),
            );
            return Ptr::null();
        }
        let start = self.start_pos();
        let mut left: Ptr<Expression>;
        if self.check(Tok::PrivateName) {
            // `#x in obj`
            rt::object!(Token, next = self.peek_next());
            if !matches!(next.type_, Tok::In) || no_in {
                self.fail_unexpected();
                return Ptr::null();
            }
            let id = self.make::<PrivateIdentifier>(start);
            id.m().name = self.intern(self.cur().value.p());
            self.advance();
            left = self.finish_private_identifier(id).cast();
        } else {
            left = self.parse_unary();
            if left.is_null() {
                return Ptr::null();
            }
            if self.is_bare_arrow(left) {
                return left;
            }
        }
        let mut chain_depth: i32 = 0;
        loop {
            let mut bin_op = BinaryOp::Add;
            let mut log_op = LogicalOp::And;
            let mut is_logical = false;
            let precedence =
                binary_precedence_of_token(self.peek_type(), no_in, bin_op.p(), log_op.p(), is_logical.p());
            if precedence == 0 || precedence <= min_precedence {
                break;
            }
            chain_depth = chain_depth.wrapping_add(1);
            if self.depth.wrapping_add(chain_depth) > MAX_DEPTH {
                self.fail(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Maximum nesting depth exceeded".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    self.start_pos(),
                );
                return Ptr::null();
            }
            self.advance();
            // `**` is right-associative.
            let right_min: i32 =
                if matches!(bin_op, BinaryOp::Exp) && !is_logical { precedence - 1 } else { precedence };
            let right = self.parse_binary(right_min, no_in);
            if right.is_null() {
                return Ptr::null();
            }
            if is_logical {
                let logical = self.make::<LogicalExpression>(start);
                logical.m().op = log_op;
                logical.m().left = left;
                logical.m().right = right;
                left = self.finish_logical_expression(logical).cast();
            } else {
                let binary = self.make::<BinaryExpression>(start);
                binary.m().op = bin_op;
                binary.m().left = left;
                binary.m().right = right;
                left = self.finish_binary_expression(binary).cast();
            }
        }
        left
    }

    pub unsafe fn parse_unary(&self) -> Ptr<Expression> {
        let _guard = rt::scoped(DepthGuard::new(self.depth.p()));
        if self.depth > MAX_DEPTH {
            self.fail(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Maximum nesting depth exceeded".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                self.start_pos(),
            );
            return Ptr::null();
        }
        let start = self.start_pos();
        let mut op = UnaryOp::Minus;
        let mut is_unary = true;
        match self.peek_type() {
            Tok::Sub => {
                op = UnaryOp::Minus;
            }
            Tok::Add => {
                op = UnaryOp::Plus;
            }
            Tok::Not => {
                op = UnaryOp::Not;
            }
            Tok::BitNot => {
                op = UnaryOp::BitNot;
            }
            Tok::Typeof => {
                op = UnaryOp::Typeof;
            }
            Tok::Void => {
                op = UnaryOp::Void;
            }
            Tok::Delete => {
                op = UnaryOp::Delete;
            }
            _ => {
                is_unary = false;
                op = UnaryOp::Minus;
            }
        }
        if is_unary {
            self.advance();
            let unary = self.make::<UnaryExpression>(start);
            unary.m().op = op;
            unary.m().argument = self.parse_unary();
            if unary.argument.is_null() {
                return Ptr::null();
            }
            return self.finish_unary_expression(unary).cast();
        }
        if self.check(Tok::Inc) || self.check(Tok::Dec) {
            let update = self.make::<UpdateExpression>(start);
            update.m().op = if self.check(Tok::Inc) { UpdateOp::Increment } else { UpdateOp::Decrement };
            update.m().prefix = true;
            self.advance();
            update.m().argument = self.parse_unary();
            if update.argument.is_null() {
                return Ptr::null();
            }
            if !self.is_valid_simple_assignment_target(update.argument) {
                self.fail(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Invalid left-hand side expression in prefix operation".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    update.argument.start,
                );
                return Ptr::null();
            }
            return self.finish_update_expression(update).cast();
        }
        if self.check_name(string_view::of(c"await")) && self.function_state.is_async {
            let await_expression = self.make::<AwaitExpression>(start);
            self.advance();
            await_expression.m().argument = self.parse_unary();
            if await_expression.argument.is_null() {
                return Ptr::null();
            }
            return self.finish_await_expression(await_expression).cast();
        }
        self.parse_postfix()
    }

    pub unsafe fn parse_postfix(&self) -> Ptr<Expression> {
        let start = self.start_pos();
        let expression = self.parse_left_hand_side();
        if expression.is_null() {
            return Ptr::null();
        }
        if (self.check(Tok::Inc) || self.check(Tok::Dec)) && !self.cur().newline_before {
            if !self.is_valid_simple_assignment_target(expression) {
                self.fail(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Invalid left-hand side expression in postfix operation".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    expression.start,
                );
                return Ptr::null();
            }
            let update = self.make::<UpdateExpression>(start);
            update.m().op = if self.check(Tok::Inc) { UpdateOp::Increment } else { UpdateOp::Decrement };
            update.m().prefix = false;
            update.m().argument = expression;
            self.advance();
            return self.finish_update_expression(update).cast();
        }
        expression
    }

    pub unsafe fn parse_left_hand_side(&self) -> Ptr<Expression> {
        let start = self.start_pos();
        let base = self.parse_primary();
        if base.is_null() {
            return Ptr::null();
        }
        if self.is_bare_arrow(base) {
            return base;
        }
        self.parse_subscripts(base, start, false)
    }

    pub unsafe fn parse_subscripts(&self, mut base: Ptr<Expression>, start: i32, no_calls: bool) -> Ptr<Expression> {
        let mut maybe_async_arrow = false;
        let id = base.as_mut::<Identifier, { Identifier::KIND as u8 }>();
        if !id.is_null() {
            maybe_async_arrow =
                eq(id.name, string_view::of(c"async")) && !self.cur().newline_before && base.end == self.prev_end();
        }
        let mut optional_chained = false;
        let mut chain_depth: i32 = 0;
        loop {
            if self.has_error() {
                return Ptr::null();
            }
            if self.check(Tok::Period) {
                self.advance();
                let member = self.make::<MemberExpression>(start);
                member.m().object = base;
                if self.check(Tok::PrivateName) {
                    let id = self.make::<PrivateIdentifier>(self.start_pos());
                    id.m().name = self.intern(self.cur().value.p());
                    self.advance();
                    member.m().property = self.finish_private_identifier(id).cast();
                } else {
                    member.m().property = self.parse_identifier_name().cast();
                    if member.property.is_null() {
                        return Ptr::null();
                    }
                }
                base = self.finish_member_expression(member).cast();
            } else if self.check(Tok::QuestionPeriod) {
                self.advance();
                optional_chained = true;
                if self.check(Tok::LeftParen) {
                    if no_calls {
                        self.fail_unexpected();
                        return Ptr::null();
                    }
                    let call = self.make::<CallExpression>(start);
                    call.m().callee = base;
                    call.m().optional = true;
                    if !self.parse_arguments(call.arguments.p()) {
                        return Ptr::null();
                    }
                    base = self.finish_call_expression(call).cast();
                } else if self.check(Tok::LeftBracket) {
                    self.advance();
                    let member = self.make::<MemberExpression>(start);
                    member.m().object = base;
                    member.m().computed = true;
                    member.m().optional = true;
                    member.m().property = self.parse_expression(false);
                    if member.property.is_null() {
                        return Ptr::null();
                    }
                    if !self.expect(Tok::RightBracket) {
                        return Ptr::null();
                    }
                    base = self.finish_member_expression(member).cast();
                } else if self.check(Tok::PrivateName) {
                    let member = self.make::<MemberExpression>(start);
                    member.m().object = base;
                    member.m().optional = true;
                    let id = self.make::<PrivateIdentifier>(self.start_pos());
                    id.m().name = self.intern(self.cur().value.p());
                    self.advance();
                    member.m().property = self.finish_private_identifier(id).cast();
                    base = self.finish_member_expression(member).cast();
                } else {
                    let member = self.make::<MemberExpression>(start);
                    member.m().object = base;
                    member.m().optional = true;
                    member.m().property = self.parse_identifier_name().cast();
                    if member.property.is_null() {
                        return Ptr::null();
                    }
                    base = self.finish_member_expression(member).cast();
                }
            } else if self.check(Tok::LeftBracket) {
                self.advance();
                let member = self.make::<MemberExpression>(start);
                member.m().object = base;
                member.m().computed = true;
                member.m().property = self.parse_expression(false);
                if member.property.is_null() {
                    return Ptr::null();
                }
                if !self.expect(Tok::RightBracket) {
                    return Ptr::null();
                }
                base = self.finish_member_expression(member).cast();
            } else if !no_calls && self.check(Tok::LeftParen) {
                rt::scoped!(
                    vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
                    arguments = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
                );
                if !self.parse_arguments(arguments.p()) {
                    return Ptr::null();
                }
                if maybe_async_arrow && self.check(Tok::Arrow) && !self.cur().newline_before {
                    self.advance(); // =>
                    return self.parse_arrow_from_params(
                        Ptr::to(&mut rt::scoped(vector::new_move(arguments.p())).0),
                        start,
                        true,
                    );
                }
                let call = self.make::<CallExpression>(start);
                call.m().callee = base;
                call.arguments.assign_move(arguments.p());
                base = self.finish_call_expression(call).cast();
            } else if self.check(Tok::TemplateHead) || self.check(Tok::NoSubstitutionTemplate) {
                if optional_chained {
                    self.fail(
                        Ptr::to(
                            &mut rt::scoped(string::with_value(
                                c"Invalid tagged template on optional chain".p(),
                                rt::zeroed!(allocator<i8>),
                            ))
                            .0,
                        ),
                        self.start_pos(),
                    );
                    return Ptr::null();
                }
                let tagged = self.make::<TaggedTemplateExpression>(start);
                tagged.m().tag = base;
                let quasi = self.parse_template_literal(true);
                if quasi.is_null() {
                    return Ptr::null();
                }
                tagged.m().quasi = (*quasi).cast_mut::<TemplateLiteral>();
                base = self.finish_tagged_template_expression(tagged).cast();
            } else {
                break;
            }
            chain_depth = chain_depth.wrapping_add(1);
            if self.depth.wrapping_add(chain_depth) > MAX_DEPTH {
                self.fail(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Maximum nesting depth exceeded".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    self.start_pos(),
                );
                return Ptr::null();
            }
            maybe_async_arrow = false;
        }
        if optional_chained {
            let chain = self.make::<ChainExpression>(start);
            chain.m().expression = base;
            return self.finish_chain_expression(chain).cast();
        }
        base
    }

    pub unsafe fn parse_arguments(&self, arguments: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>) -> bool {
        if !self.expect(Tok::LeftParen) {
            return false;
        }
        while !self.check(Tok::RightParen) {
            if self.has_error() {
                return false;
            }
            let argument = self.parse_spread_or_assignment();
            if argument.is_null() {
                return false;
            }
            arguments.push_back_copy(argument);
            if !self.check(Tok::RightParen) && !self.expect(Tok::Comma) {
                return false;
            }
        }
        self.expect(Tok::RightParen)
    }

    pub unsafe fn parse_spread_or_assignment(&self) -> Ptr<Expression> {
        if self.check(Tok::Ellipsis) {
            let spread = self.make::<SpreadElement>(self.start_pos());
            self.advance();
            spread.m().argument = self.parse_assignment(false);
            if spread.argument.is_null() {
                return Ptr::null();
            }
            return self.finish_spread_element(spread).cast();
        }
        self.parse_assignment(false)
    }

    pub unsafe fn parse_new_expression(&self) -> Ptr<Expression> {
        let _guard = rt::scoped(DepthGuard::new(self.depth.p()));
        if self.depth > MAX_DEPTH {
            self.fail(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Maximum nesting depth exceeded".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                self.start_pos(),
            );
            return Ptr::null();
        }
        let start = self.start_pos();
        self.advance(); // new
        if self.eat(Tok::Period) {
            if !self.check_name(string_view::of(c"target")) {
                self.fail_unexpected();
                return Ptr::null();
            }
            self.advance();
            let meta = self.make::<MetaProperty>(start);
            meta.m().meta_kind = MetaPropertyKind::NewTarget;
            return self.finish_meta_property(meta).cast();
        }
        let new_expression = self.make::<NewExpression>(start);
        let callee_start = self.start_pos();
        let mut callee: Ptr<Expression> = if self.check(Tok::New) {
            self.parse_new_expression()
        } else if self.check(Tok::Import) {
            self.fail(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Cannot use new with import".p(), rt::zeroed!(allocator<i8>)))
                        .0,
                ),
                self.start_pos(),
            );
            return Ptr::null();
        } else {
            self.parse_primary()
        };
        if callee.is_null() {
            return Ptr::null();
        }
        callee = self.parse_subscripts(callee, callee_start, true);
        if callee.is_null() {
            return Ptr::null();
        }
        if callee.is::<{ ChainExpression::KIND as u8 }>() {
            self.fail(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Invalid optional chain from new expression".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                callee.start,
            );
            return Ptr::null();
        }
        new_expression.m().callee = callee;
        if self.check(Tok::LeftParen) && !self.parse_arguments(new_expression.arguments.p()) {
            return Ptr::null();
        }
        self.finish_new_expression(new_expression).cast()
    }

    pub unsafe fn parse_super(&self) -> Ptr<Expression> {
        let super_ = self.make::<Super>(self.start_pos());
        self.advance();
        if !self.check(Tok::LeftParen) && !self.check(Tok::Period) && !self.check(Tok::LeftBracket) {
            self.fail(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"'super' keyword unexpected here".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                super_.start,
            );
            return Ptr::null();
        }
        self.finish_super(super_).cast()
    }

    pub unsafe fn parse_import_expression_or_meta(&self) -> Ptr<Expression> {
        let start = self.start_pos();
        self.advance(); // import
        let mut is_defer = false;
        if self.eat(Tok::Period) {
            if self.check_name(string_view::of(c"defer")) {
                self.advance();
                is_defer = true;
            } else {
                if !self.expect_name(string_view::of(c"meta")) {
                    return Ptr::null();
                }
                let meta = self.make::<MetaProperty>(start);
                meta.m().meta_kind = MetaPropertyKind::ImportMeta;
                return self.finish_meta_property(meta).cast();
            }
        }
        let import = self.make::<ImportExpression>(start);
        import.m().is_defer = is_defer;
        if !self.expect(Tok::LeftParen) {
            return Ptr::null();
        }
        import.m().source = self.parse_assignment(false);
        if import.source.is_null() {
            return Ptr::null();
        }
        if self.eat(Tok::Comma) && !self.check(Tok::RightParen) {
            import.m().options = self.parse_assignment(false);
            if import.options.is_null() {
                return Ptr::null();
            }
            self.eat(Tok::Comma);
        }
        if !self.expect(Tok::RightParen) {
            return Ptr::null();
        }
        self.finish_import_expression(import).cast()
    }

    pub unsafe fn parse_native_call(&self) -> Ptr<Expression> {
        let call = self.make::<NativeCallExpression>(self.start_pos());
        self.advance(); // %
        if !self.check(Tok::Name) && !is_keyword(self.peek_type()) {
            self.fail_unexpected();
            return Ptr::null();
        }
        call.m().name = self.intern(self.cur().value.p());
        self.advance();
        if !self.parse_arguments(call.arguments.p()) {
            return Ptr::null();
        }
        self.finish_native_call_expression(call).cast()
    }

    pub unsafe fn parse_primary(&self) -> Ptr<Expression> {
        let start = self.start_pos();
        match self.peek_type() {
            Tok::This => {
                self.advance();
                self.finish_this_expression(self.make::<ThisExpression>(start)).cast()
            }
            Tok::Null => {
                self.advance();
                self.finish_null_literal(self.make::<NullLiteral>(start)).cast()
            }
            Tok::True | Tok::False => {
                let literal = self.make::<BooleanLiteral>(start);
                literal.m().value = self.check(Tok::True);
                self.advance();
                self.finish_boolean_literal(literal).cast()
            }
            Tok::Number => {
                let literal = self.make::<NumericLiteral>(start);
                literal.m().value = self.cur().number_value;
                literal.m().raw = self.slice(self.cur().start, self.cur().end);
                self.advance();
                self.finish_numeric_literal(literal).cast()
            }
            Tok::BigInt => {
                let literal = self.make::<BigIntLiteral>(start);
                literal.m().raw = self.slice(self.cur().start, self.cur().end);
                self.advance();
                self.finish_bigint_literal(literal).cast()
            }
            Tok::String => {
                let literal = self.make::<StringLiteral>(start);
                literal.value.assign_str_str_2(self.cur().value.p());
                literal.m().raw = self.slice(self.cur().start, self.cur().end);
                self.advance();
                self.finish_string_literal(literal).cast()
            }
            Tok::Div | Tok::AssignDiv => {
                if !self.lexer.rescan_as_regexp() {
                    self.fail(
                        Ptr::to(
                            &mut rt::scoped(if self.lexer.has_error() {
                                string::new_copy(self.lexer.error())
                            } else {
                                string::with_value(c"Invalid regular expression".p(), rt::zeroed!(allocator<i8>))
                            })
                            .0,
                        ),
                        start,
                    );
                    return Ptr::null();
                }
                let literal = self.make::<RegExpLiteral>(start);
                literal.m().pattern = self.intern(self.cur().value.p());
                literal.m().regexp_flags = self.intern(self.cur().flags.p());
                self.advance();
                self.finish_regexp_literal(literal).cast()
            }
            Tok::TemplateHead | Tok::NoSubstitutionTemplate => self.parse_template_literal(false),
            Tok::LeftParen => self.parse_parenthesized(),
            Tok::LeftBracket => self.parse_array_literal(),
            Tok::LeftBrace => self.parse_object_literal(),
            Tok::Function => self.parse_function_expression(start, false),
            Tok::Class => {
                let cls = self.make::<ClassExpression>(start);
                if !self.parse_class(if cls.is_null() { Ptr::null() } else { cls.base_class_data.p() }, start, true) {
                    return Ptr::null();
                }
                self.finish_class_expression(cls).cast()
            }
            Tok::New => self.parse_new_expression(),
            Tok::Super => self.parse_super(),
            Tok::Import => self.parse_import_expression_or_meta(),
            Tok::Mod => {
                if self.options.allow_natives_syntax {
                    return self.parse_native_call();
                }
                self.fail_unexpected();
                Ptr::null()
            }
            Tok::Name => {
                if self.check_name(string_view::of(c"async")) {
                    rt::object!(Token, next = self.peek_next());
                    if matches!(next.type_, Tok::Function) && !next.newline_before {
                        self.advance(); // async
                        return self.parse_function_expression(start, true);
                    }
                }
                self.parse_identifier_reference()
            }
            _ => {
                self.fail_unexpected();
                Ptr::null()
            }
        }
    }

    pub unsafe fn parse_identifier_reference(&self) -> Ptr<Expression> {
        if !self.is_identifier_token() {
            self.fail_unexpected();
            return Ptr::null();
        }
        let id = self.make::<Identifier>(self.start_pos());
        id.m().name = self.intern(self.cur().value.p());
        self.advance();
        self.finish_identifier(id).cast()
    }

    /// any name incl. reserved words
    pub unsafe fn parse_identifier_name(&self) -> Ptr<Identifier> {
        if !self.check(Tok::Name) && !is_keyword(self.peek_type()) {
            self.fail_unexpected();
            return Ptr::null();
        }
        let id = self.make::<Identifier>(self.start_pos());
        id.m().name = self.intern(self.cur().value.p());
        self.advance();
        self.finish_identifier(id)
    }

    pub unsafe fn parse_binding_identifier(&self) -> Ptr<Identifier> {
        if !self.is_identifier_token() {
            self.fail_unexpected();
            return Ptr::null();
        }
        let id = self.make::<Identifier>(self.start_pos());
        id.m().name = self.intern(self.cur().value.p());
        self.advance();
        self.finish_identifier(id)
    }

    /// Identifier / ObjectPattern / ArrayPattern
    pub unsafe fn parse_binding_pattern(&self) -> Ptr<Expression> {
        let _guard = rt::scoped(DepthGuard::new(self.depth.p()));
        if self.depth > MAX_DEPTH {
            self.fail(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Maximum nesting depth exceeded".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                self.start_pos(),
            );
            return Ptr::null();
        }
        let start = self.start_pos();
        if self.check(Tok::LeftBracket) {
            let pattern = self.make::<ArrayPattern>(start);
            self.advance();
            while !self.check(Tok::RightBracket) {
                if self.has_error() {
                    return Ptr::null();
                }
                if self.check(Tok::Comma) {
                    self.advance();
                    pattern.elements.push_back_move(Ptr::null());
                    continue;
                }
                if self.check(Tok::Ellipsis) {
                    let rest = self.make::<RestElement>(self.start_pos());
                    self.advance();
                    rest.m().argument = self.parse_binding_pattern();
                    if rest.argument.is_null() {
                        return Ptr::null();
                    }
                    pattern.elements.push_back_move(self.finish_rest_element(rest).cast());
                    if !self.check(Tok::RightBracket) {
                        self.fail_unexpected();
                        return Ptr::null();
                    }
                    break;
                }
                let element = self.parse_binding_element();
                if element.is_null() {
                    return Ptr::null();
                }
                pattern.elements.push_back_copy(element);
                if !self.check(Tok::RightBracket) && !self.expect(Tok::Comma) {
                    return Ptr::null();
                }
            }
            if !self.expect(Tok::RightBracket) {
                return Ptr::null();
            }
            return self.finish_array_pattern(pattern).cast();
        }
        if self.check(Tok::LeftBrace) {
            let pattern = self.make::<ObjectPattern>(start);
            self.advance();
            while !self.check(Tok::RightBrace) {
                if self.has_error() {
                    return Ptr::null();
                }
                if self.check(Tok::Ellipsis) {
                    let rest = self.make::<RestElement>(self.start_pos());
                    self.advance();
                    rest.m().argument = self.parse_binding_identifier().cast();
                    if rest.argument.is_null() {
                        return Ptr::null();
                    }
                    pattern.properties.push_back_move(self.finish_rest_element(rest).cast());
                    if !self.check(Tok::RightBrace) {
                        self.fail_unexpected();
                        return Ptr::null();
                    }
                    break;
                }
                let property = self.make::<Property>(self.start_pos());
                let mut computed = false;
                let key_is_plain_name = self.check(Tok::Name);
                property.m().key = self.parse_property_key(computed.p(), false);
                if property.key.is_null() {
                    return Ptr::null();
                }
                property.m().computed = computed;
                if self.eat(Tok::Colon) {
                    property.m().value = self.parse_binding_element();
                    if property.value.is_null() {
                        return Ptr::null();
                    }
                } else {
                    if !key_is_plain_name || computed {
                        self.fail_unexpected();
                        return Ptr::null();
                    }
                    let key = (*property.key).cast_mut::<Identifier>();
                    if self.is_reserved_word_in_context(key.name) {
                        self.fail(
                            Ptr::to(
                                &mut rt::scoped(string::with_value(
                                    c"Unexpected reserved word".p(),
                                    rt::zeroed!(allocator<i8>),
                                ))
                                .0,
                            ),
                            key.start,
                        );
                        return Ptr::null();
                    }
                    property.m().shorthand = true;
                    let value = self.make::<Identifier>(key.start);
                    value.m().name = key.name;
                    value.m().end = key.end;
                    if self.check(Tok::Assign) {
                        self.advance();
                        let with_default = self.make::<AssignmentPattern>(key.start);
                        with_default.m().left = value.cast();
                        with_default.m().right = self.parse_assignment(false);
                        if with_default.right.is_null() {
                            return Ptr::null();
                        }
                        property.m().value = self.finish_assignment_pattern(with_default).cast();
                    } else {
                        property.m().value = value.cast();
                    }
                }
                pattern.properties.push_back_move(self.finish_property(property).cast());
                if !self.check(Tok::RightBrace) && !self.expect(Tok::Comma) {
                    return Ptr::null();
                }
            }
            if !self.expect(Tok::RightBrace) {
                return Ptr::null();
            }
            return self.finish_object_pattern(pattern).cast();
        }
        self.parse_binding_identifier().cast()
    }

    /// pattern with optional default
    pub unsafe fn parse_binding_element(&self) -> Ptr<Expression> {
        let start = self.start_pos();
        let target = self.parse_binding_pattern();
        if target.is_null() {
            return Ptr::null();
        }
        if !self.check(Tok::Assign) {
            return target;
        }
        self.advance();
        let pattern = self.make::<AssignmentPattern>(start);
        pattern.m().left = target;
        pattern.m().right = self.parse_assignment(false);
        if pattern.right.is_null() {
            return Ptr::null();
        }
        self.finish_assignment_pattern(pattern).cast()
    }

    pub unsafe fn parse_parenthesized(&self) -> Ptr<Expression> {
        let start = self.start_pos();
        self.advance(); // (
        rt::scoped!(
            vector<Ptr<Expression>, allocator<Ptr<Expression>>>,
            items = vector::<Ptr<Expression>, allocator<Ptr<Expression>>>::new()
        );
        let mut has_rest = false;
        let mut trailing_comma = false;
        let mut trailing_comma_pos: i32 = -1;
        while !self.check(Tok::RightParen) {
            if self.has_error() {
                return Ptr::null();
            }
            if self.check(Tok::Ellipsis) {
                let spread = self.make::<SpreadElement>(self.start_pos());
                self.advance();
                spread.m().argument = self.parse_binding_pattern();
                if spread.argument.is_null() {
                    return Ptr::null();
                }
                items.push_back_move(self.finish_spread_element(spread).cast());
                has_rest = true;
                if !self.check(Tok::RightParen) {
                    self.fail_unexpected();
                    return Ptr::null();
                }
                break;
            }
            let item = self.parse_assignment(false);
            if item.is_null() {
                return Ptr::null();
            }
            items.push_back_copy(item);
            if self.check(Tok::RightParen) {
                break;
            }
            trailing_comma_pos = self.start_pos();
            if !self.expect(Tok::Comma) {
                return Ptr::null();
            }
            trailing_comma = self.check(Tok::RightParen);
        }
        if !self.expect(Tok::RightParen) {
            return Ptr::null();
        }
        if self.check(Tok::Arrow) && !self.cur().newline_before {
            self.advance(); // =>
            return self.parse_arrow_from_params(Ptr::to(&mut rt::scoped(vector::new_move(items.p())).0), start, false);
        }
        if items.empty() || has_rest || trailing_comma {
            self.fail(
                Ptr::to(&mut rt::scoped(string::with_value(c"Unexpected token".p(), rt::zeroed!(allocator<i8>))).0),
                if has_rest || items.empty() { self.prev_end() } else { trailing_comma_pos },
            );
            return Ptr::null();
        }
        if items.size() == 1 {
            return *items.index_mut(0);
        }
        let sequence = self.make::<SequenceExpression>((*items.index_mut(0)).start);
        sequence.expressions.assign_move(items.p());
        sequence.m().end = (*sequence.expressions.back_mut()).end;
        sequence.cast()
    }

    pub unsafe fn parse_array_literal(&self) -> Ptr<Expression> {
        let array = self.make::<ArrayExpression>(self.start_pos());
        self.advance(); // [
        while !self.check(Tok::RightBracket) {
            if self.has_error() {
                return Ptr::null();
            }
            if self.check(Tok::Comma) {
                self.advance();
                array.elements.push_back_move(Ptr::null());
                continue;
            }
            let element = self.parse_spread_or_assignment();
            if element.is_null() {
                return Ptr::null();
            }
            array.elements.push_back_copy(element);
            if !self.check(Tok::RightBracket) && !self.expect(Tok::Comma) {
                return Ptr::null();
            }
        }
        self.advance(); // ]
        self.finish_array_expression(array).cast()
    }

    pub unsafe fn parse_object_literal(&self) -> Ptr<Expression> {
        let object = self.make::<ObjectExpression>(self.start_pos());
        self.advance(); // {
        while !self.check(Tok::RightBrace) {
            if self.has_error() {
                return Ptr::null();
            }
            let property = self.parse_object_property();
            if property.is_null() {
                return Ptr::null();
            }
            object.properties.push_back_copy(property);
            if !self.check(Tok::RightBrace) && !self.expect(Tok::Comma) {
                return Ptr::null();
            }
        }
        self.advance(); // }
        self.finish_object_expression(object).cast()
    }

    pub unsafe fn parse_object_property(&self) -> Ptr<Node> {
        let start = self.start_pos();
        if self.check(Tok::Ellipsis) {
            let spread = self.make::<SpreadElement>(start);
            self.advance();
            spread.m().argument = self.parse_assignment(false);
            if spread.argument.is_null() {
                return Ptr::null();
            }
            return self.finish_spread_element(spread).cast();
        }
        let property = self.make::<Property>(start);
        let mut is_async = false;
        let mut is_generator = false;
        if self.check_name(string_view::of(c"get"))
            || self.check_name(string_view::of(c"set"))
            || self.check_name(string_view::of(c"async"))
        {
            rt::object!(Token, next = self.peek_next());
            let is_modifier =
                !(matches!(next.type_, Tok::Comma | Tok::Colon | Tok::LeftParen | Tok::RightBrace | Tok::Assign)
                    || (eq_str(self.cur().value.p(), c"async".p()) && next.newline_before));
            if is_modifier {
                if eq_str(self.cur().value.p(), c"get".p()) {
                    property.m().property_kind = PropertyKind::Get;
                } else if eq_str(self.cur().value.p(), c"set".p()) {
                    property.m().property_kind = PropertyKind::Set;
                } else {
                    is_async = true;
                }
                self.advance();
            }
        }
        if self.check(Tok::Mul) {
            is_generator = true;
            self.advance();
        }
        let mut computed = false;
        let key_is_plain_name = self.check(Tok::Name);
        let key_start = self.start_pos();
        property.m().key = self.parse_property_key(computed.p(), false);
        if property.key.is_null() {
            return Ptr::null();
        }
        property.m().computed = computed;
        let is_accessor = !matches!(property.property_kind, PropertyKind::Init);
        if self.check(Tok::LeftParen) || is_accessor || is_async || is_generator {
            let fn_ = self.make::<FunctionExpression>(key_start);
            fn_.m().base_function_data.is_async = is_async;
            fn_.m().base_function_data.is_generator = is_generator;
            if !self.parse_function_rest(
                if fn_.is_null() { Ptr::null() } else { fn_.cast::<u8>().add(size_of::<Expression>()).cast() },
                key_start,
                true,
                matches!(property.property_kind, PropertyKind::Get),
                matches!(property.property_kind, PropertyKind::Set),
                false,
            ) {
                return Ptr::null();
            }
            property.m().value = self.finish_function_expression(fn_).cast();
            property.m().method = !is_accessor;
            return self.finish_property(property).cast();
        }
        if self.eat(Tok::Colon) {
            property.m().value = self.parse_assignment(false);
            if property.value.is_null() {
                return Ptr::null();
            }
            return self.finish_property(property).cast();
        }
        // Shorthand `{a}` or cover-initialized `{a = 1}` (only valid as a pattern).
        if !key_is_plain_name || computed {
            self.fail_unexpected();
            return Ptr::null();
        }
        let key = (*property.key).cast_mut::<Identifier>();
        if self.is_reserved_word_in_context(key.name) {
            self.fail(
                Ptr::to(
                    &mut rt::scoped(string::with_value(c"Unexpected reserved word".p(), rt::zeroed!(allocator<i8>))).0,
                ),
                key.start,
            );
            return Ptr::null();
        }
        property.m().shorthand = true;
        let value = self.make::<Identifier>(key.start);
        value.m().name = key.name;
        value.m().end = key.end;
        if self.check(Tok::Assign) {
            self.advance();
            let with_default = self.make::<AssignmentPattern>(key.start);
            with_default.m().left = value.cast();
            with_default.m().right = self.parse_assignment(false);
            if with_default.right.is_null() {
                return Ptr::null();
            }
            property.m().value = self.finish_assignment_pattern(with_default).cast();
        } else {
            property.m().value = value.cast();
        }
        self.finish_property(property).cast()
    }

    pub unsafe fn parse_template_literal(&self, tagged: bool) -> Ptr<Expression> {
        let literal = self.make::<TemplateLiteral>(self.start_pos());
        let add_quasi = move |token: Ptr<Token>| -> bool {
            let element = self.make::<TemplateElement>(token.start);
            let is_tail = matches!(token.type_, Tok::NoSubstitutionTemplate | Tok::TemplateTail);
            // Strip the delimiters: a leading '`' or '}' and a trailing '`' or '${'.
            let raw_start = token.start.wrapping_add(1);
            let raw_end = token.end.wrapping_sub(if is_tail { 1 } else { 2 });
            element.m().raw = self.slice(raw_start, raw_end);
            element.cooked.assign_str_str_2(token.value.p());
            element.m().cooked_valid = token.cooked_valid;
            element.m().tail = is_tail;
            if !tagged && !token.cooked_valid {
                self.fail(
                    Ptr::to(
                        &mut rt::scoped(string::with_value(
                            c"Invalid escape sequence in template".p(),
                            rt::zeroed!(allocator<i8>),
                        ))
                        .0,
                    ),
                    token.start,
                );
                return false;
            }
            element.m().end = token.end;
            literal.quasis.push_back_copy(element);
            true
        };
        rt::scoped!(Token, token = Token::new_copy(self.cur()));
        if !add_quasi(token.p()) {
            return Ptr::null();
        }
        if matches!(token.type_, Tok::NoSubstitutionTemplate) {
            self.advance();
            return self.finish_template_literal(literal).cast();
        }
        self.advance(); // past the head
        loop {
            if self.has_error() {
                return Ptr::null();
            }
            let expression = self.parse_expression(false);
            if expression.is_null() {
                return Ptr::null();
            }
            literal.expressions.push_back_copy(expression);
            if !self.check(Tok::RightBrace) {
                self.fail_unexpected();
                return Ptr::null();
            }
            if !self.lexer.rescan_as_template_continuation() {
                self.fail(
                    Ptr::to(
                        &mut rt::scoped(if self.lexer.has_error() {
                            string::new_copy(self.lexer.error())
                        } else {
                            string::with_value(c"Unterminated template".p(), rt::zeroed!(allocator<i8>))
                        })
                        .0,
                    ),
                    self.start_pos(),
                );
                return Ptr::null();
            }
            token.assign(self.cur());
            if !add_quasi(token.p()) {
                return Ptr::null();
            }
            self.advance();
            if matches!(token.type_, Tok::TemplateTail) {
                break;
            }
        }
        self.finish_template_literal(literal).cast()
    }

    pub unsafe fn parse_function_expression(&self, start: i32, is_async: bool) -> Ptr<Expression> {
        let fn_ = self.make::<FunctionExpression>(start);
        fn_.m().base_function_data.is_async = is_async;
        self.advance(); // function
        fn_.m().base_function_data.is_generator = self.eat(Tok::Mul);
        if !self.check(Tok::LeftParen) {
            // The name of a function expression is bound inside the function, so
            // yield/await keyword-ness follows the function's own kind.
            self.function_stack.push_back_copy(self.function_state);
            self.m().function_state.is_async = is_async;
            self.m().function_state.is_generator = fn_.base_function_data.is_generator;
            self.m().function_state.in_static_block = false;
            fn_.m().base_function_data.name = self.parse_binding_identifier();
            self.m().function_state = *self.function_stack.back_mut();
            self.function_stack.pop_back();
            if fn_.base_function_data.name.is_null() {
                return Ptr::null();
            }
        }
        if !self.parse_function_rest(
            if fn_.is_null() { Ptr::null() } else { fn_.cast::<u8>().add(size_of::<Expression>()).cast() },
            start,
            false,
            false,
            false,
            false,
        ) {
            return Ptr::null();
        }
        self.finish_function_expression(fn_).cast()
    }

    // ---------------------------------------------------------------------------
    // Cover grammar

    pub unsafe fn is_valid_simple_assignment_target(&self, expression: Ptr<Expression>) -> bool {
        match expression.kind {
            // Web compat: V8 accepts `f() = 1`, `f() += 1`, `f()++` and
            // `for (f() in o)` in any mode and throws a reference_error at runtime.
            NodeKind::Identifier | NodeKind::MemberExpression | NodeKind::CallExpression => true,
            _ => false,
        }
    }

    /// Cover grammar: reinterprets an expression as an assignment/binding
    /// pattern. Returns nullptr (with an error) if that is not possible.
    pub unsafe fn to_pattern(&self, expression: Ptr<Expression>, binding: bool) -> Ptr<Expression> {
        let _guard = rt::scoped(DepthGuard::new(self.depth.p()));
        if self.depth > MAX_DEPTH {
            self.fail(
                Ptr::to(
                    &mut rt::scoped(string::with_value(
                        c"Maximum nesting depth exceeded".p(),
                        rt::zeroed!(allocator<i8>),
                    ))
                    .0,
                ),
                expression.start,
            );
            return Ptr::null();
        }
        match expression.kind {
            NodeKind::Identifier => return expression,
            NodeKind::MemberExpression => 'switch: {
                if binding {
                    break 'switch;
                }
                return expression;
            }
            NodeKind::ObjectPattern | NodeKind::ArrayPattern | NodeKind::AssignmentPattern | NodeKind::RestElement => {
                return expression;
            }
            NodeKind::ObjectExpression => {
                let object = (*expression).cast_mut::<ObjectExpression>();
                let pattern = self.make::<ObjectPattern>(object.start);
                pattern.m().end = object.end;
                let mut i: usize = 0;
                while i < object.properties.size() {
                    'next: {
                        let entry = *object.properties.index_mut(i);
                        let spread = entry.as_mut::<SpreadElement, { SpreadElement::KIND as u8 }>();
                        if !spread.is_null() {
                            if i + 1 != object.properties.size() {
                                self.fail(
                                    Ptr::to(
                                        &mut rt::scoped(string::with_value(
                                            c"Rest element must be last element".p(),
                                            rt::zeroed!(allocator<i8>),
                                        ))
                                        .0,
                                    ),
                                    spread.start,
                                );
                                return Ptr::null();
                            }
                            let rest = self.make::<RestElement>(spread.start);
                            rest.m().end = spread.end;
                            rest.m().argument = self.to_pattern(spread.argument, binding);
                            if rest.argument.is_null() {
                                return Ptr::null();
                            }
                            pattern.properties.push_back_move(rest.base.base.p());
                            break 'next;
                        }
                        let property = (*entry).cast_mut::<Property>();
                        if property.method || !matches!(property.property_kind, PropertyKind::Init) {
                            self.fail(
                                Ptr::to(
                                    &mut rt::scoped(string::with_value(
                                        c"Invalid destructuring assignment target".p(),
                                        rt::zeroed!(allocator<i8>),
                                    ))
                                    .0,
                                ),
                                property.start,
                            );
                            return Ptr::null();
                        }
                        property.m().value = self.to_pattern(property.value, binding);
                        if property.value.is_null() {
                            return Ptr::null();
                        }
                        pattern.properties.push_back_move(property.cast());
                    }
                    i += 1;
                }
                return pattern.cast();
            }
            NodeKind::ArrayExpression => {
                let array = (*expression).cast_mut::<ArrayExpression>();
                let pattern = self.make::<ArrayPattern>(array.start);
                pattern.m().end = array.end;
                let mut i: usize = 0;
                while i < array.elements.size() {
                    'next: {
                        let element = *array.elements.index_mut(i);
                        if element.is_null() {
                            pattern.elements.push_back_move(Ptr::null());
                            break 'next;
                        }
                        let spread = element.as_mut::<SpreadElement, { SpreadElement::KIND as u8 }>();
                        if !spread.is_null() {
                            if i + 1 != array.elements.size() {
                                self.fail(
                                    Ptr::to(
                                        &mut rt::scoped(string::with_value(
                                            c"Rest element must be last element".p(),
                                            rt::zeroed!(allocator<i8>),
                                        ))
                                        .0,
                                    ),
                                    spread.start,
                                );
                                return Ptr::null();
                            }
                            let rest = self.make::<RestElement>(spread.start);
                            rest.m().end = spread.end;
                            rest.m().argument = self.to_pattern(spread.argument, binding);
                            if rest.argument.is_null() {
                                return Ptr::null();
                            }
                            pattern.elements.push_back_move(rest.cast());
                            break 'next;
                        }
                        let converted = self.to_pattern(element, binding);
                        if converted.is_null() {
                            return Ptr::null();
                        }
                        pattern.elements.push_back_copy(converted);
                    }
                    i += 1;
                }
                return pattern.cast();
            }
            NodeKind::AssignmentExpression => 'switch: {
                let assignment = (*expression).cast_mut::<AssignmentExpression>();
                if !matches!(assignment.op, AssignOp::Assign) {
                    break 'switch;
                }
                let pattern = self.make::<AssignmentPattern>(assignment.start);
                pattern.m().end = assignment.end;
                pattern.m().left = self.to_pattern(assignment.left, binding);
                if pattern.left.is_null() {
                    return Ptr::null();
                }
                pattern.m().right = assignment.right;
                return pattern.cast();
            }
            _ => {}
        }
        self.fail(
            Ptr::to(
                &mut rt::scoped(string::with_value(
                    if binding {
                        c"Invalid destructuring assignment target".p()
                    } else {
                        c"Invalid left-hand side in assignment".p()
                    },
                    rt::zeroed!(allocator<i8>),
                ))
                .0,
            ),
            expression.start,
        );
        Ptr::null()
    }
}

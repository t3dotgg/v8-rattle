// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/parser.cc, experimental/redline/fast/parser.h

use crate::experimental::redline::base::log::string_printf;
use crate::experimental::redline::fast::arena::{ArenaMakeClosure, ToFn, ToFn_3};
use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrayPattern, ArrowFunctionExpression, AssignOp, AssignmentExpression, AssignmentPattern,
    AwaitExpression, BigIntLiteral, BinaryExpression, BinaryOp, BlockStatement, BooleanLiteral, BreakStatement,
    CallExpression, CatchClause, ChainExpression, ClassBody, ClassData, ClassDeclaration, ClassExpression,
    ConditionalExpression, Construct, ContinueStatement, DebuggerStatement, DoWhileStatement, EmptyStatement,
    Expression, ExpressionStatement, ForInStatement, ForOfStatement, ForStatement, FunctionData, FunctionDeclaration,
    FunctionExpression, Identifier, IfStatement, ImportExpression, LabeledStatement, LogicalExpression, LogicalOp,
    MemberExpression, MetaProperty, MetaPropertyKind, MethodDefinition, MethodKind, NativeCallExpression, New,
    NewExpression, New_2, Node, NodeKind, NullLiteral, NumericLiteral, ObjectExpression, ObjectPattern,
    PrivateIdentifier, Program, Property, PropertyDefinition, PropertyKind, RegExpLiteral, RestElement,
    ReturnStatement, SequenceExpression, SpreadElement, Statement, StaticBlock, StringLiteral, Super, SwitchCase,
    SwitchStatement, TaggedTemplateExpression, TemplateElement, TemplateLiteral, ThisExpression, ThrowStatement,
    TryStatement, UnaryExpression, UnaryOp, UpdateExpression, UpdateOp, VariableDeclaration, VariableDeclarator,
    VariableKind, WhileStatement, WithStatement, YieldExpression,
};
use crate::experimental::redline::fast::lexer::{Lexer, LexerState, Tok, Token, is_keyword};
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::initializer_list::initializer_list;
use crate::lib::memory::{UniquePtrTree, allocator, make_unique};
use crate::lib::string::{CharTraitsI8, add_move_move, add_move_str, add_str, basic_string, eq_str};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::vector::{
    VectorExpressionPtrAllocator, VectorFunctionState, VectorNodePtrAllocator, VectorStatementPtrAllocator,
    VectorSwitchCase, VectorTemplateElement, VectorVariableDeclarator,
};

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
    pub message: basic_string<i8>,
    /// byte offset
    pub position: i32,
    /// 1-based
    pub line: i32,
    /// 1-based, in bytes
    pub column: i32,
}

impl ParseError {
    #[inline]
    pub unsafe fn construct(this: *mut Self) {
        <basic_string<i8>>::construct(&raw mut (*this).message);
        (*this).position = -1;
        (*this).line = 0;
        (*this).column = 0;
    }

    #[inline]
    pub unsafe fn assign(this: *mut Self, p1: *const Self) -> *mut Self {
        <basic_string<i8>>::assign_str_str_2(&raw mut (*this).message, &raw const (*p1).message);
        (*this).position = (*p1).position;
        (*this).line = (*p1).line;
        (*this).column = (*p1).column;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).message); }
}

impl rt::Destroy for ParseError {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParseError) { ParseError::destroy(this) }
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
    pub tree: *mut Tree,
    pub source: basic_string_view<i8, CharTraitsI8>,
    pub options: ParseOptions,
    pub lexer: Lexer,
    pub prev_token_end: i32,
    pub failed: bool,
    pub error: ParseError,
    pub function_state: ParserFunctionState,
    pub function_stack: VectorFunctionState,
    /// Nesting depth guard against pathological inputs.
    pub depth: i32,
}

impl Parser {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        VectorFunctionState::destroy(&raw mut (*this).function_stack);
        ParseError::destroy(&raw mut (*this).error);
        Lexer::destroy(&raw mut (*this).lexer);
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
    pub unsafe fn cur(this: *const Self) -> *const Token { Lexer::current(&raw const (*this).lexer) }

    #[inline]
    pub unsafe fn peek_type(this: *const Self) -> Tok { (*Lexer::current(&raw const (*this).lexer)).type_ }

    #[inline]
    pub unsafe fn check(this: *const Self, type_: Tok) -> bool { Self::peek_type(this) == type_ }

    #[inline]
    pub unsafe fn check_name(this: *const Self, name: basic_string_view<i8, CharTraitsI8>) -> bool {
        matches!(Self::peek_type(this), Tok::Name)
            && !(*Self::cur(this)).has_escape
            && eq(name, <basic_string<i8>>::to_string_view(&raw const (*Self::cur(this)).value))
    }

    #[inline]
    pub unsafe fn has_error(this: *const Self) -> bool { (*this).failed }

    #[inline]
    pub unsafe fn start_pos(this: *const Self) -> i32 { (*Self::cur(this)).start }

    #[inline]
    pub unsafe fn prev_end(this: *const Self) -> i32 { (*this).prev_token_end }

    /// True if `e` is an arrow function that was not wrapped in parentheses:
    /// nothing (no operator, subscript or `?`) may follow it. A parenthesized
    /// arrow ends before the `)` that was consumed after it.
    #[inline]
    pub unsafe fn is_bare_arrow(this: *const Self, e: *const Expression) -> bool {
        (*e).base.is::<{ ArrowFunctionExpression::KIND as u8 }>() && (*e).base.end == Self::prev_end(this)
    }

    #[inline]
    pub unsafe fn make_2<T: Copy>(this: *mut Self, start: i32) -> *mut T
    where
        T: New_2,
        ArenaMakeClosure<T>: ToFn,
    {
        Tree::make_2::<T>((*this).tree, start, -1)
    }

    #[inline]
    pub unsafe fn make<T: Copy>(this: *mut Self, start: i32) -> *mut T
    where
        T: New,
    {
        Tree::make::<T>((*this).tree, start, -1)
    }

    #[inline]
    pub unsafe fn make_3<T: Copy>(this: *mut Self, start: i32) -> *mut T
    where
        T: Construct,
        ArenaMakeClosure<T>: ToFn_3,
    {
        Tree::make_3::<T>((*this).tree, start, -1)
    }

    #[inline]
    pub unsafe fn finish<T: Copy>(this: *mut Self, node: *mut T) -> *mut T {
        (*(node as *mut Node)).end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn intern(this: *mut Self, text: *const basic_string<i8>) -> basic_string_view<i8, CharTraitsI8> {
        Tree::intern((*this).tree, <basic_string<i8>>::to_string_view(text))
    }

    #[inline]
    pub unsafe fn slice(this: *const Self, start: i32, end: i32) -> basic_string_view<i8, CharTraitsI8> {
        (*this).source.substr_i8(start as usize, end.wrapping_sub(start) as usize)
    }
}

impl rt::Destroy for Parser {
    #[inline(always)]
    unsafe fn destroy(this: *mut Parser) { Parser::destroy(this) }
}

pub const MAX_DEPTH: i32 = 1200;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DepthGuard {
    pub depth: *mut i32,
}

impl DepthGuard {
    #[inline]
    pub unsafe fn new(depth: *mut i32) -> Self {
        let this = Self { depth };
        *this.depth = (*this.depth).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { *(*this).depth = (*(*this).depth).wrapping_sub(1); }
}

impl rt::Destroy for DepthGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut DepthGuard) { DepthGuard::destroy(this) }
}

pub unsafe fn is_strict_reserved_word(name: basic_string_view<i8, CharTraitsI8>) -> bool {
    eq(
        name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"let".as_ptr(), __size: 3, _of: std::marker::PhantomData },
    ) || eq(
        name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"static".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    ) || eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"implements".as_ptr(),
            __size: 10,
            _of: std::marker::PhantomData,
        },
    ) || eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"interface".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    ) || eq(
        name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"package".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ) || eq(
        name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"private".as_ptr(), __size: 7, _of: std::marker::PhantomData },
    ) || eq(
        name,
        basic_string_view::<i8, CharTraitsI8> {
            __data: c"protected".as_ptr(),
            __size: 9,
            _of: std::marker::PhantomData,
        },
    ) || eq(
        name,
        basic_string_view::<i8, CharTraitsI8> { __data: c"public".as_ptr(), __size: 6, _of: std::marker::PhantomData },
    )
}

pub unsafe fn binary_precedence_of_token(
    tok: Tok,
    no_in: bool,
    bin_op: *mut BinaryOp,
    log_op: *mut LogicalOp,
    is_logical: *mut bool,
) -> i32 {
    *is_logical = false;
    match tok {
        Tok::Nullish => {
            *is_logical = true;
            *log_op = LogicalOp::Nullish;
            1
        }
        Tok::Or => {
            *is_logical = true;
            *log_op = LogicalOp::Or;
            2
        }
        Tok::And => {
            *is_logical = true;
            *log_op = LogicalOp::And;
            3
        }
        Tok::BitOr => {
            *bin_op = BinaryOp::BitOr;
            4
        }
        Tok::BitXor => {
            *bin_op = BinaryOp::BitXor;
            5
        }
        Tok::BitAnd => {
            *bin_op = BinaryOp::BitAnd;
            6
        }
        Tok::Eq => {
            *bin_op = BinaryOp::Eq;
            7
        }
        Tok::NotEq => {
            *bin_op = BinaryOp::NotEq;
            7
        }
        Tok::StrictEq => {
            *bin_op = BinaryOp::StrictEq;
            7
        }
        Tok::StrictNotEq => {
            *bin_op = BinaryOp::StrictNotEq;
            7
        }
        Tok::LessThan => {
            *bin_op = BinaryOp::LessThan;
            8
        }
        Tok::LessThanEq => {
            *bin_op = BinaryOp::LessThanEq;
            8
        }
        Tok::GreaterThan => {
            *bin_op = BinaryOp::GreaterThan;
            8
        }
        Tok::GreaterThanEq => {
            *bin_op = BinaryOp::GreaterThanEq;
            8
        }
        Tok::Instanceof => {
            *bin_op = BinaryOp::Instanceof;
            8
        }
        Tok::In => {
            if no_in {
                return 0;
            }
            *bin_op = BinaryOp::In;
            8
        }
        Tok::Shl => {
            *bin_op = BinaryOp::ShiftLeft;
            9
        }
        Tok::Sar => {
            *bin_op = BinaryOp::ShiftRight;
            9
        }
        Tok::Shr => {
            *bin_op = BinaryOp::ShiftRightLogical;
            9
        }
        Tok::Add => {
            *bin_op = BinaryOp::Add;
            10
        }
        Tok::Sub => {
            *bin_op = BinaryOp::Sub;
            10
        }
        Tok::Mul => {
            *bin_op = BinaryOp::Mul;
            11
        }
        Tok::Div => {
            *bin_op = BinaryOp::Div;
            11
        }
        Tok::Mod => {
            *bin_op = BinaryOp::Mod;
            11
        }
        Tok::Exp => {
            *bin_op = BinaryOp::Exp;
            12
        }
        _ => 0,
    }
}

pub unsafe fn assign_op_of_token(tok: Tok, op: *mut AssignOp) -> bool {
    match tok {
        Tok::Assign => {
            *op = AssignOp::Assign;
            true
        }
        Tok::AssignAdd => {
            *op = AssignOp::AddAssign;
            true
        }
        Tok::AssignSub => {
            *op = AssignOp::SubAssign;
            true
        }
        Tok::AssignMul => {
            *op = AssignOp::MulAssign;
            true
        }
        Tok::AssignDiv => {
            *op = AssignOp::DivAssign;
            true
        }
        Tok::AssignMod => {
            *op = AssignOp::ModAssign;
            true
        }
        Tok::AssignExp => {
            *op = AssignOp::ExpAssign;
            true
        }
        Tok::AssignShl => {
            *op = AssignOp::ShiftLeftAssign;
            true
        }
        Tok::AssignSar => {
            *op = AssignOp::ShiftRightAssign;
            true
        }
        Tok::AssignShr => {
            *op = AssignOp::ShiftRightLogicalAssign;
            true
        }
        Tok::AssignBitAnd => {
            *op = AssignOp::BitAndAssign;
            true
        }
        Tok::AssignBitOr => {
            *op = AssignOp::BitOrAssign;
            true
        }
        Tok::AssignBitXor => {
            *op = AssignOp::BitXorAssign;
            true
        }
        Tok::AssignAnd => {
            *op = AssignOp::AndAssign;
            true
        }
        Tok::AssignOr => {
            *op = AssignOp::OrAssign;
            true
        }
        Tok::AssignNullish => {
            *op = AssignOp::NullishAssign;
            true
        }
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// ParseError

/// Computes line/column for a byte offset.
pub unsafe fn compute_line_column(
    source: basic_string_view<i8, CharTraitsI8>,
    position: i32,
    line: *mut i32,
    column: *mut i32,
) {
    *line = 1;
    *column = 1;
    if position < 0 {
        return;
    }
    let limit = (position as usize).min(source.size());
    for i in 0..limit {
        if *source.index(i) as u8 == b'\n' {
            *line = (*line).wrapping_add(1);
            *column = 1;
        } else {
            *column = (*column).wrapping_add(1);
        }
    }
}

impl ParseError {
    pub unsafe fn to_string(ret: *mut basic_string<i8>, this: *const Self) {
        string_printf(
            ret,
            c"%d:%d: %s".as_ptr(),
            rt::va!((*this).line, (*this).column, <basic_string<i8>>::c_str(&raw const (*this).message)),
        );
    }
}

impl Parser {
    // ---------------------------------------------------------------------------
    // Entry points

    /// Parses a script. Returns nullptr and fills `error` on failure.
    pub unsafe fn parse_script(
        source: basic_string_view<i8, CharTraitsI8>,
        options: *const ParseOptions,
        error: *mut ParseError,
    ) -> UniquePtrTree {
        rt::scoped!(UniquePtrTree, tree = make_unique::<Tree>(Tree::new()));
        Tree::set_source(tree.arrow(), source);
        rt::object!(parser = Self::construct(tree.get(), Tree::source(tree.arrow()), options));
        let program = Self::parse_program(parser);
        if program.is_null() || Self::has_error(parser) {
            if !error.is_null() {
                ParseError::assign(error, &raw const (*parser).error);
            }
            return UniquePtrTree::from_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        Tree::set_root(tree.arrow(), program);
        UniquePtrTree::new_move(&raw mut tree)
    }

    /// Parses a single expression (for the shell). Returns nullptr on failure.
    pub unsafe fn parse_expression_into(
        tree: *mut Tree,
        source: basic_string_view<i8, CharTraitsI8>,
        options: *const ParseOptions,
        error: *mut ParseError,
    ) -> *mut Expression {
        let interned = Tree::intern(tree, source);
        rt::object!(parser = Self::construct(tree, interned, options));
        Self::advance(parser);
        let expression = Self::parse_expression(parser, false);
        if !expression.is_null() && !Self::has_error(parser) && !Self::check(parser, Tok::EOF) {
            Self::fail_unexpected(parser);
        }
        if expression.is_null() || Self::has_error(parser) {
            if !error.is_null() {
                ParseError::assign(error, &raw const (*parser).error);
            }
            return std::ptr::null_mut::<Expression>();
        }
        expression
    }

    pub unsafe fn construct(
        this: *mut Self,
        tree: *mut Tree,
        source: basic_string_view<i8, CharTraitsI8>,
        options: *const ParseOptions,
    ) {
        (*this).tree = tree;
        (*this).source = source;
        (*this).options = *options;
        Lexer::construct(&raw mut (*this).lexer, source);
        (*this).prev_token_end = 0;
        (*this).failed = false;
        ParseError::construct(&raw mut (*this).error);
        (*this).function_state = ParserFunctionState::new();
        (*this).function_stack = VectorFunctionState::new();
        (*this).depth = 0;
        (*this).function_state.strict = (*options).strict;
    }

    // ---------------------------------------------------------------------------
    // Token helpers

    pub unsafe fn advance(this: *mut Self) {
        (*this).prev_token_end = (*Self::cur(this)).end;
        Lexer::next(&raw mut (*this).lexer);
        if Lexer::has_error(&raw const (*this).lexer) && !(*this).failed {
            Self::fail(this, Lexer::error(&raw const (*this).lexer), Lexer::error_pos(&raw const (*this).lexer));
        }
    }

    pub unsafe fn eat(this: *mut Self, type_: Tok) -> bool {
        if !Self::check(this, type_) {
            return false;
        }
        Self::advance(this);
        true
    }

    pub unsafe fn eat_name(this: *mut Self, name: basic_string_view<i8, CharTraitsI8>) -> bool {
        if !Self::check_name(this, name) {
            return false;
        }
        Self::advance(this);
        true
    }

    pub unsafe fn expect(this: *mut Self, type_: Tok) -> bool {
        if Self::check(this, type_) {
            Self::advance(this);
            return true;
        }
        Self::fail_unexpected(this)
    }

    pub unsafe fn expect_name(this: *mut Self, name: basic_string_view<i8, CharTraitsI8>) -> bool {
        if Self::check_name(this, name) {
            Self::advance(this);
            return true;
        }
        Self::fail_unexpected(this)
    }

    pub unsafe fn can_insert_semicolon(this: *const Self) -> bool {
        Self::check(this, Tok::EOF) || Self::check(this, Tok::RightBrace) || (*Self::cur(this)).newline_before
    }

    pub unsafe fn consume_semicolon(this: *mut Self) -> bool {
        if Self::eat(this, Tok::Semicolon) {
            return true;
        }
        if Self::can_insert_semicolon(this) {
            return true;
        }
        Self::fail_unexpected(this)
    }

    /// Looks at the token after the current one without consuming anything.
    pub unsafe fn peek_next(ret: *mut Token, this: *mut Self) {
        let mut state = rt::room!(LexerState);
        Lexer::save(&raw mut state, &raw const (*this).lexer);
        let _state = rt::guard(&raw mut state);
        Token::construct_copy(ret, Lexer::next(&raw mut (*this).lexer));
        let _next = rt::guard(ret);
        Lexer::restore(&raw mut (*this).lexer, &raw const state);
        core::mem::forget(_next);
    }

    pub unsafe fn peek_next2(ret: *mut Token, this: *mut Self) {
        let mut state = rt::room!(LexerState);
        Lexer::save(&raw mut state, &raw const (*this).lexer);
        let _state = rt::guard(&raw mut state);
        Lexer::next(&raw mut (*this).lexer);
        Token::construct_copy(ret, Lexer::next(&raw mut (*this).lexer));
        let _next2 = rt::guard(ret);
        Lexer::restore(&raw mut (*this).lexer, &raw const state);
        core::mem::forget(_next2);
    }

    /// Errors.
    pub unsafe fn fail(this: *mut Self, message: *const basic_string<i8>, position: i32) -> bool {
        if !(*this).failed {
            (*this).failed = true;
            <basic_string<i8>>::assign_str_str_2(&raw mut (*this).error.message, message);
            (*this).error.position = position;
            compute_line_column((*this).source, position, &raw mut (*this).error.line, &raw mut (*this).error.column);
        }
        false
    }

    pub unsafe fn fail_unexpected(this: *mut Self) -> bool {
        if (*this).failed {
            return false;
        }
        let token = Self::cur(this);
        rt::object!(basic_string<i8>, message = <basic_string<i8>>::construct());
        match (*token).type_ {
            Tok::EOF => {
                <basic_string<i8>>::assign_str_2(message, c"Unexpected end of input".as_ptr());
            }
            Tok::Number | Tok::BigInt => {
                <basic_string<i8>>::assign_str_2(message, c"Unexpected number".as_ptr());
            }
            Tok::String => {
                <basic_string<i8>>::assign_str_2(message, c"Unexpected string".as_ptr());
            }
            Tok::TemplateHead | Tok::NoSubstitutionTemplate | Tok::TemplateMiddle | Tok::TemplateTail => {
                <basic_string<i8>>::assign_str_2(message, c"Unexpected template string".as_ptr());
            }
            Tok::Name => {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                if Self::is_reserved_word_in_context(
                    this,
                    <basic_string<i8>>::to_string_view(&raw const (*token).value),
                ) {
                    <basic_string<i8>>::construct_with_s(
                        t_2.p(),
                        c"Unexpected reserved word".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                } else {
                    add_move_str(
                        t_2.p(),
                        {
                            add_str(t.p(), c"Unexpected identifier '".as_ptr(), &raw const (*token).value);
                            t.live()
                        },
                        c"'".as_ptr(),
                    );
                }
                <basic_string<i8>>::assign_move(message, t_2.live());
            }
            Tok::Illegal => {
                <basic_string<i8>>::assign_str_2(message, c"Invalid or unexpected token".as_ptr());
            }
            _ => {
                rt::temp!(t, basic_string<i8>);
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                add_move_str(
                    t_3.p(),
                    {
                        add_move_move(
                            t_4.p(),
                            {
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"Unexpected token '".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t.live()
                            },
                            {
                                <basic_string<i8>>::construct_with_t(
                                    t_2.p(),
                                    Lexer::token_text(&raw const (*this).lexer, token),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_2.live()
                            },
                        );
                        t_4.live()
                    },
                    c"'".as_ptr(),
                );
                <basic_string<i8>>::assign_move(message, t_3.live());
            }
        }
        Self::fail(this, message, (*token).start)
    }

    // ---------------------------------------------------------------------------
    // Identifier classification

    pub unsafe fn is_reserved_word_in_context(this: *const Self, name: basic_string_view<i8, CharTraitsI8>) -> bool {
        if eq(
            name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"yield".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ) {
            return (*this).function_state.strict || (*this).function_state.is_generator;
        }
        if eq(
            name,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"await".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ) {
            return (*this).function_state.is_async || (*this).function_state.in_static_block;
        }
        if (*this).function_state.strict && is_strict_reserved_word(name) {
            return true;
        }
        false
    }

    /// Identifier classification.
    /// Name usable as a binding/reference
    pub unsafe fn is_identifier_token(this: *const Self) -> bool {
        if !Self::check(this, Tok::Name) {
            return false;
        }
        if (*Self::cur(this)).has_escape {
            // lenient
            return true;
        }
        !Self::is_reserved_word_in_context(
            this,
            <basic_string<i8>>::to_string_view(&raw const (*Self::cur(this)).value),
        )
    }

    pub unsafe fn token_can_start_property_name(type_: Tok) -> bool {
        match type_ {
            Tok::Name | Tok::PrivateName | Tok::String | Tok::Number | Tok::BigInt | Tok::LeftBracket => true,
            _ => is_keyword(type_),
        }
    }

    pub unsafe fn is_let_declaration_start(this: *mut Self) -> bool {
        // Current token is the name `let`.
        if (*this).function_state.strict {
            return true;
        }
        rt::object!(Token, next = Self::peek_next(this));
        if matches!((*next).type_, Tok::LeftBracket | Tok::LeftBrace) {
            return true;
        }
        if matches!((*next).type_, Tok::Name) {
            // `let` followed by an identifier (on any line) is a declaration; `let`
            // followed by a keyword such as `in` or `instanceof` is an identifier.
            return true;
        }
        false
    }

    pub unsafe fn is_using_declaration_start(this: *mut Self) -> bool {
        // Current token is the name `using`; a declaration if followed on the
        // same line by a binding identifier that is not `in`/`of`.
        rt::object!(Token, next = Self::peek_next(this));
        if (*next).newline_before {
            return false;
        }
        if !matches!((*next).type_, Tok::Name) {
            return false;
        }
        if eq_str(&raw const (*next).value, c"of".as_ptr()) && !(*next).has_escape {
            // `for (using of x)` iterates with the identifier `using`, but V8 (and
            // the spec) accept `using of = 1` as a declaration of `of` in C-style
            // for loops and plain statements, and `for (using of of x)` declares `of`.
            rt::object!(Token, next2 = Self::peek_next2(this));
            return matches!((*next2).type_, Tok::Assign)
                || (matches!((*next2).type_, Tok::Name)
                    && !(*next2).has_escape
                    && eq_str(&raw const (*next2).value, c"of".as_ptr()));
        }
        true
    }

    pub unsafe fn token_starts_expression(this: *const Self) -> bool {
        match Self::peek_type(this) {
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
    pub unsafe fn parse_program(this: *mut Self) -> *mut Program {
        let program = Self::make_2::<Program>(this, 0);
        Self::advance(this);
        if Self::has_error(this) {
            return std::ptr::null_mut::<Program>();
        }
        let mut strict = (*this).function_state.strict;
        if !Self::parse_directive_prologue(this, &raw mut (*program).body, &raw mut strict) {
            return std::ptr::null_mut::<Program>();
        }
        (*program).strict = strict;
        while !Self::check(this, Tok::EOF) {
            if Self::has_error(this) {
                return std::ptr::null_mut::<Program>();
            }
            let statement = Self::parse_statement_list_item(this);
            if statement.is_null() {
                return std::ptr::null_mut::<Program>();
            }
            VectorStatementPtrAllocator::push_back(&raw mut (*program).body, statement);
        }
        (*program).base.end = (*this).source.size() as i32;
        program
    }

    /// Parses leading string-literal expression statements. Sets *strict when a
    /// "use strict" directive is found (and switches the parser to strict mode).
    pub unsafe fn parse_directive_prologue(
        this: *mut Self,
        body: *mut VectorStatementPtrAllocator,
        strict: *mut bool,
    ) -> bool {
        while Self::check(this, Tok::String) {
            rt::object!(string_token = Token::construct_copy(Self::cur(this)));
            let start = Self::start_pos(this);
            let statement = Self::parse_statement_list_item(this);
            if statement.is_null() {
                return false;
            }
            VectorStatementPtrAllocator::push_back(body, statement);
            let expression_statement =
                Node::as_::<ExpressionStatement, { ExpressionStatement::KIND as u8 }>(statement as *mut Node);
            if expression_statement.is_null() {
                return true;
            }
            let literal = Node::as_::<StringLiteral, { StringLiteral::KIND as u8 }>(
                (*expression_statement).expression as *mut Node,
            );
            if literal.is_null()
                || (*literal).base.base.start != start
                || (*literal).base.base.end != (*string_token).end
            {
                // e.g. "a" + b; or "a".length; -- not a directive
                return true;
            }
            (*expression_statement).is_directive = true;
            (*expression_statement).directive =
                Self::slice(this, (*string_token).start.wrapping_add(1), (*string_token).end.wrapping_sub(1));
            if eq(
                (*expression_statement).directive,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"use strict".as_ptr(),
                    __size: 10,
                    _of: std::marker::PhantomData,
                },
            ) {
                *strict = true;
                (*this).function_state.strict = true;
            }
        }
        true
    }

    pub unsafe fn parse_statement_list_item(this: *mut Self) -> *mut Statement { Self::parse_statement(this, false) }

    /// `single_statement` is true for the body of if/loops/with/labels, where
    /// declarations are not allowed (`if (x) let y;` is `let` the identifier
    /// followed by an error, `if (x) const y = 1;` is a syntax_error). Annex B
    /// allows plain function declarations there in sloppy mode.
    pub unsafe fn parse_statement(this: *mut Self, single_statement: bool) -> *mut Statement {
        let _guard = rt::scoped(DepthGuard::new(&raw mut (*this).depth));
        if (*this).depth > MAX_DEPTH {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Maximum nesting depth exceeded".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::fail(this, t.live(), Self::start_pos(this));
            }
            return std::ptr::null_mut::<Statement>();
        }
        if Self::has_error(this) {
            return std::ptr::null_mut::<Statement>();
        }
        let start = Self::start_pos(this);
        match Self::peek_type(this) {
            Tok::LeftBrace => Self::parse_block(this) as *mut Statement,
            Tok::Semicolon => {
                Self::advance(this);
                Self::finish::<EmptyStatement>(this, Self::make::<EmptyStatement>(this, start)) as *mut Statement
            }
            Tok::Var => Self::parse_variable_statement(this, VariableKind::Var, start),
            Tok::Const => {
                if single_statement {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Lexical declaration cannot appear in a single-statement context".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        Self::fail(this, t.live(), start);
                    }
                    return std::ptr::null_mut::<Statement>();
                }
                Self::parse_variable_statement(this, VariableKind::Const, start)
            }
            Tok::If => Self::parse_if_statement(this),
            Tok::For => Self::parse_for_statement(this),
            Tok::While => Self::parse_while_statement(this),
            Tok::Do => Self::parse_do_while_statement(this),
            Tok::Continue => Self::parse_break_continue(this, false),
            Tok::Break => Self::parse_break_continue(this, true),
            Tok::Return => Self::parse_return_statement(this),
            Tok::With => Self::parse_with_statement(this),
            Tok::Switch => Self::parse_switch_statement(this),
            Tok::Throw => Self::parse_throw_statement(this),
            Tok::Try => Self::parse_try_statement(this),
            Tok::Debugger => {
                Self::advance(this);
                if !Self::consume_semicolon(this) {
                    return std::ptr::null_mut::<Statement>();
                }
                Self::finish::<DebuggerStatement>(this, Self::make::<DebuggerStatement>(this, start)) as *mut Statement
            }
            Tok::Function => {
                if {
                    rt::temp!(t, Token);
                    single_statement
                        && ((*this).function_state.strict
                            || matches!(
                                (*{
                                    Self::peek_next(t.p(), this);
                                    t.live()
                                })
                                .type_,
                                Tok::Mul
                            ))
                } {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Function declarations are not allowed in a single-statement context".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        Self::fail(this, t.live(), start);
                    }
                    return std::ptr::null_mut::<Statement>();
                }
                Self::parse_function_declaration(this, start, false)
            }
            Tok::Class => {
                if single_statement {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Class declaration cannot appear in a single-statement context".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        Self::fail(this, t.live(), start);
                    }
                    return std::ptr::null_mut::<Statement>();
                }
                Self::parse_class_declaration(this)
            }
            Tok::Import => {
                rt::object!(Token, next = Self::peek_next(this));
                if matches!((*next).type_, Tok::LeftParen | Tok::Period) {
                    return Self::parse_expression_or_labeled_statement(this);
                }
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Cannot use import statement outside a module".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::fail(this, t.live(), start);
                }
                std::ptr::null_mut::<Statement>()
            }
            Tok::Export => {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Unexpected token 'export'".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::fail(this, t.live(), start);
                }
                std::ptr::null_mut::<Statement>()
            }
            Tok::Name => {
                if (*Self::cur(this)).has_escape {
                    return Self::parse_expression_or_labeled_statement(this);
                }
                let name = &raw const (*Self::cur(this)).value;
                if eq_str(name, c"let".as_ptr()) {
                    if single_statement {
                        // ExpressionStatement has a [lookahead != `let [`] restriction;
                        // any other `let` here is an identifier (and `let x` is an error
                        // reported when the `x` is not followed by a terminator).
                        if {
                            rt::temp!(t, Token);
                            Self::peek_next(t.p(), this);
                            matches!((*t.live()).type_, Tok::LeftBracket)
                        } {
                            {
                                rt::temp!(t, basic_string<i8>);
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"Lexical declaration cannot appear in a single-statement context".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                Self::fail(this, t.live(), start);
                            }
                            return std::ptr::null_mut::<Statement>();
                        }
                    } else if Self::is_let_declaration_start(this) {
                        return Self::parse_variable_statement(this, VariableKind::Let, start);
                    }
                }
                if eq_str(name, c"async".as_ptr()) {
                    rt::object!(Token, next = Self::peek_next(this));
                    if matches!((*next).type_, Tok::Function) && !(*next).newline_before {
                        if single_statement {
                            {
                                rt::temp!(t, basic_string<i8>);
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"Async functions can only be declared at the top level or inside a block".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                Self::fail(this, t.live(), start);
                            }
                            return std::ptr::null_mut::<Statement>();
                        }
                        Self::advance(this);
                        return Self::parse_function_declaration(this, start, true);
                    }
                }
                if eq_str(name, c"using".as_ptr()) && !single_statement && Self::is_using_declaration_start(this) {
                    return Self::parse_variable_statement(this, VariableKind::Using, start);
                }
                if eq_str(name, c"await".as_ptr()) && !single_statement && (*this).function_state.is_async {
                    rt::object!(Token, next = Self::peek_next(this));
                    if matches!((*next).type_, Tok::Name)
                        && !(*next).has_escape
                        && eq_str(&raw const (*next).value, c"using".as_ptr())
                        && !(*next).newline_before
                    {
                        rt::object!(Token, next2 = Self::peek_next2(this));
                        if matches!((*next2).type_, Tok::Name) && !(*next2).newline_before {
                            Self::advance(this); // await
                            return Self::parse_variable_statement(this, VariableKind::AwaitUsing, start);
                        }
                    }
                }
                Self::parse_expression_or_labeled_statement(this)
            }
            _ => Self::parse_expression_or_labeled_statement(this),
        }
    }

    pub unsafe fn parse_block(this: *mut Self) -> *mut BlockStatement {
        let block = Self::make_2::<BlockStatement>(this, Self::start_pos(this));
        if !Self::expect(this, Tok::LeftBrace) {
            return std::ptr::null_mut::<BlockStatement>();
        }
        while !Self::check(this, Tok::RightBrace) {
            if Self::has_error(this) || Self::check(this, Tok::EOF) {
                Self::fail_unexpected(this);
                return std::ptr::null_mut::<BlockStatement>();
            }
            let statement = Self::parse_statement_list_item(this);
            if statement.is_null() {
                return std::ptr::null_mut::<BlockStatement>();
            }
            VectorStatementPtrAllocator::push_back(&raw mut (*block).body, statement);
        }
        Self::advance(this);
        Self::finish::<BlockStatement>(this, block)
    }

    pub unsafe fn parse_variable_statement(this: *mut Self, kind: VariableKind, start: i32) -> *mut Statement {
        Self::advance(this); // var / let / const / using
        let declaration = Self::parse_variable_declaration_list(this, kind, start, false, false);
        if declaration.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::consume_semicolon(this) {
            return std::ptr::null_mut::<Statement>();
        }
        Self::finish::<VariableDeclaration>(this, declaration) as *mut Statement
    }

    pub unsafe fn parse_variable_declaration_list(
        this: *mut Self,
        kind: VariableKind,
        start: i32,
        no_in: bool,
        for_init: bool,
    ) -> *mut VariableDeclaration {
        let declaration = Self::make_2::<VariableDeclaration>(this, start);
        (*declaration).declaration_kind = kind;
        loop {
            let declarator = Self::make::<VariableDeclarator>(this, Self::start_pos(this));
            (*declarator).target = Self::parse_binding_pattern(this);
            if (*declarator).target.is_null() {
                return std::ptr::null_mut::<VariableDeclaration>();
            }
            if Self::eat(this, Tok::Assign) {
                (*declarator).init = Self::parse_assignment(this, no_in);
                if (*declarator).init.is_null() {
                    return std::ptr::null_mut::<VariableDeclaration>();
                }
            } else if !for_init
                && (matches!(kind, VariableKind::Const)
                    || !(*(*declarator).target).base.is::<{ Identifier::KIND as u8 }>())
            {
                // `const x;` and `let {a};` are errors; the target rejects them too,
                // but a missing initializer makes the tree lie about the semantics.
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Missing initializer in declaration".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::fail(this, t.live(), Self::prev_end(this));
                }
                return std::ptr::null_mut::<VariableDeclaration>();
            }
            Self::finish::<VariableDeclarator>(this, declarator);
            VectorVariableDeclarator::push_back(&raw mut (*declaration).declarations, declarator);
            if !Self::eat(this, Tok::Comma) {
                break;
            }
        }
        Self::finish::<VariableDeclaration>(this, declaration)
    }

    pub unsafe fn parse_if_statement(this: *mut Self) -> *mut Statement {
        let statement = Self::make::<IfStatement>(this, Self::start_pos(this));
        Self::advance(this);
        if !Self::expect(this, Tok::LeftParen) {
            return std::ptr::null_mut::<Statement>();
        }
        (*statement).test = Self::parse_expression(this, false);
        if (*statement).test.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::expect(this, Tok::RightParen) {
            return std::ptr::null_mut::<Statement>();
        }
        (*statement).consequent = Self::parse_statement(this, true);
        if (*statement).consequent.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if Self::eat(this, Tok::Else) {
            (*statement).alternate = Self::parse_statement(this, true);
            if (*statement).alternate.is_null() {
                return std::ptr::null_mut::<Statement>();
            }
        }
        Self::finish::<IfStatement>(this, statement) as *mut Statement
    }

    pub unsafe fn parse_for_statement(this: *mut Self) -> *mut Statement {
        let start = Self::start_pos(this);
        Self::advance(this); // for
        let mut is_await = false;
        if Self::check_name(
            this,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"await".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ) {
            is_await = true;
            Self::advance(this);
        }
        if !Self::expect(this, Tok::LeftParen) {
            return std::ptr::null_mut::<Statement>();
        }
        let mut init: *mut Node = std::ptr::null_mut::<Node>();
        let mut left: *mut Node = std::ptr::null_mut::<Node>();
        let mut is_declaration = false;
        let mut kind = VariableKind::Var;
        if Self::check(this, Tok::Var) {
            is_declaration = true;
            kind = VariableKind::Var;
        } else if Self::check(this, Tok::Const) {
            is_declaration = true;
            kind = VariableKind::Const;
        } else if Self::check_name(
            this,
            basic_string_view::<i8, CharTraitsI8> { __data: c"let".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ) && Self::is_let_declaration_start(this)
        {
            is_declaration = true;
            kind = VariableKind::Let;
        } else if Self::check_name(
            this,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"using".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ) && Self::is_using_declaration_start(this)
        {
            is_declaration = true;
            kind = VariableKind::Using;
        } else if Self::check_name(
            this,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"await".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ) && (*this).function_state.is_async
        {
            rt::object!(Token, next = Self::peek_next(this));
            if matches!((*next).type_, Tok::Name)
                && !(*next).has_escape
                && eq_str(&raw const (*next).value, c"using".as_ptr())
                && !(*next).newline_before
            {
                rt::object!(Token, next2 = Self::peek_next2(this));
                if matches!((*next2).type_, Tok::Name) && !(*next2).newline_before {
                    Self::advance(this);
                    is_declaration = true;
                    kind = VariableKind::AwaitUsing;
                }
            }
        }
        if Self::check(this, Tok::Semicolon) {
            // for (;;)
        } else if is_declaration {
            let declaration_start = Self::start_pos(this);
            Self::advance(this); // var / let / const / using
            let declaration = Self::parse_variable_declaration_list(this, kind, declaration_start, true, true);
            if declaration.is_null() {
                return std::ptr::null_mut::<Statement>();
            }
            if Self::check(this, Tok::In)
                || Self::check_name(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"of".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                )
            {
                left = &raw mut (*declaration).base.base;
            } else {
                init = &raw mut (*declaration).base.base;
            }
        } else {
            let mut expression = Self::parse_expression(this, true);
            if expression.is_null() {
                return std::ptr::null_mut::<Statement>();
            }
            if Self::check(this, Tok::In)
                || Self::check_name(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"of".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                )
            {
                if (*expression).base.is::<{ ObjectExpression::KIND as u8 }>()
                    || (*expression).base.is::<{ ArrayExpression::KIND as u8 }>()
                {
                    expression = Self::to_pattern(this, expression, false);
                    if expression.is_null() {
                        return std::ptr::null_mut::<Statement>();
                    }
                } else if !Self::is_valid_simple_assignment_target(this, expression) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Invalid left-hand side in for-loop".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        Self::fail(this, t.live(), (*expression).base.start);
                    }
                    return std::ptr::null_mut::<Statement>();
                }
                left = expression as *mut Node;
            } else {
                init = expression as *mut Node;
            }
        }
        if !left.is_null() {
            let is_of = Self::check_name(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"of".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
            );
            Self::advance(this); // in / of
            let right: *mut Expression =
                if is_of { Self::parse_assignment(this, false) } else { Self::parse_expression(this, false) };
            if right.is_null() {
                return std::ptr::null_mut::<Statement>();
            }
            if !Self::expect(this, Tok::RightParen) {
                return std::ptr::null_mut::<Statement>();
            }
            let body = Self::parse_statement(this, true);
            if body.is_null() {
                return std::ptr::null_mut::<Statement>();
            }
            if is_of {
                let statement = Self::make::<ForOfStatement>(this, start);
                (*statement).left = left;
                (*statement).right = right;
                (*statement).body = body;
                (*statement).is_await = is_await;
                return Self::finish::<ForOfStatement>(this, statement) as *mut Statement;
            }
            if is_await {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Unexpected token 'in'".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::fail(this, t.live(), start);
                }
                return std::ptr::null_mut::<Statement>();
            }
            let statement = Self::make::<ForInStatement>(this, start);
            (*statement).left = left;
            (*statement).right = right;
            (*statement).body = body;
            return Self::finish::<ForInStatement>(this, statement) as *mut Statement;
        }
        if is_await {
            Self::fail_unexpected(this);
            return std::ptr::null_mut::<Statement>();
        }
        let statement = Self::make::<ForStatement>(this, start);
        (*statement).init = init;
        if !Self::expect(this, Tok::Semicolon) {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::check(this, Tok::Semicolon) {
            (*statement).test = Self::parse_expression(this, false);
            if (*statement).test.is_null() {
                return std::ptr::null_mut::<Statement>();
            }
        }
        if !Self::expect(this, Tok::Semicolon) {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::check(this, Tok::RightParen) {
            (*statement).update = Self::parse_expression(this, false);
            if (*statement).update.is_null() {
                return std::ptr::null_mut::<Statement>();
            }
        }
        if !Self::expect(this, Tok::RightParen) {
            return std::ptr::null_mut::<Statement>();
        }
        (*statement).body = Self::parse_statement(this, true);
        if (*statement).body.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        Self::finish::<ForStatement>(this, statement) as *mut Statement
    }

    pub unsafe fn parse_while_statement(this: *mut Self) -> *mut Statement {
        let statement = Self::make::<WhileStatement>(this, Self::start_pos(this));
        Self::advance(this);
        if !Self::expect(this, Tok::LeftParen) {
            return std::ptr::null_mut::<Statement>();
        }
        (*statement).test = Self::parse_expression(this, false);
        if (*statement).test.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::expect(this, Tok::RightParen) {
            return std::ptr::null_mut::<Statement>();
        }
        (*statement).body = Self::parse_statement(this, true);
        if (*statement).body.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        Self::finish::<WhileStatement>(this, statement) as *mut Statement
    }

    pub unsafe fn parse_do_while_statement(this: *mut Self) -> *mut Statement {
        let statement = Self::make::<DoWhileStatement>(this, Self::start_pos(this));
        Self::advance(this);
        (*statement).body = Self::parse_statement(this, true);
        if (*statement).body.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::expect(this, Tok::While) {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::expect(this, Tok::LeftParen) {
            return std::ptr::null_mut::<Statement>();
        }
        (*statement).test = Self::parse_expression(this, false);
        if (*statement).test.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::expect(this, Tok::RightParen) {
            return std::ptr::null_mut::<Statement>();
        }
        // A semicolon after do-while is optional even without a newline.
        Self::eat(this, Tok::Semicolon);
        Self::finish::<DoWhileStatement>(this, statement) as *mut Statement
    }

    pub unsafe fn parse_break_continue(this: *mut Self, is_break: bool) -> *mut Statement {
        let start = Self::start_pos(this);
        Self::advance(this);
        let mut label: *mut Identifier = std::ptr::null_mut::<Identifier>();
        if Self::check(this, Tok::Name) && !(*Self::cur(this)).newline_before && Self::is_identifier_token(this) {
            label = Self::parse_binding_identifier(this);
            if label.is_null() {
                return std::ptr::null_mut::<Statement>();
            }
        }
        if !Self::consume_semicolon(this) {
            return std::ptr::null_mut::<Statement>();
        }
        if is_break {
            let statement = Self::make::<BreakStatement>(this, start);
            (*statement).label = label;
            return Self::finish::<BreakStatement>(this, statement) as *mut Statement;
        }
        let statement = Self::make::<ContinueStatement>(this, start);
        (*statement).label = label;
        Self::finish::<ContinueStatement>(this, statement) as *mut Statement
    }

    pub unsafe fn parse_return_statement(this: *mut Self) -> *mut Statement {
        let statement = Self::make::<ReturnStatement>(this, Self::start_pos(this));
        Self::advance(this);
        if !Self::check(this, Tok::Semicolon) && !Self::can_insert_semicolon(this) {
            (*statement).argument = Self::parse_expression(this, false);
            if (*statement).argument.is_null() {
                return std::ptr::null_mut::<Statement>();
            }
        }
        if !Self::consume_semicolon(this) {
            return std::ptr::null_mut::<Statement>();
        }
        Self::finish::<ReturnStatement>(this, statement) as *mut Statement
    }

    pub unsafe fn parse_with_statement(this: *mut Self) -> *mut Statement {
        let statement = Self::make::<WithStatement>(this, Self::start_pos(this));
        Self::advance(this);
        if !Self::expect(this, Tok::LeftParen) {
            return std::ptr::null_mut::<Statement>();
        }
        (*statement).object = Self::parse_expression(this, false);
        if (*statement).object.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::expect(this, Tok::RightParen) {
            return std::ptr::null_mut::<Statement>();
        }
        (*statement).body = Self::parse_statement(this, true);
        if (*statement).body.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        Self::finish::<WithStatement>(this, statement) as *mut Statement
    }

    pub unsafe fn parse_switch_statement(this: *mut Self) -> *mut Statement {
        let statement = Self::make_2::<SwitchStatement>(this, Self::start_pos(this));
        Self::advance(this);
        if !Self::expect(this, Tok::LeftParen) {
            return std::ptr::null_mut::<Statement>();
        }
        (*statement).discriminant = Self::parse_expression(this, false);
        if (*statement).discriminant.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::expect(this, Tok::RightParen) {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::expect(this, Tok::LeftBrace) {
            return std::ptr::null_mut::<Statement>();
        }
        while !Self::check(this, Tok::RightBrace) {
            if Self::has_error(this) {
                return std::ptr::null_mut::<Statement>();
            }
            let switch_case = Self::make_2::<SwitchCase>(this, Self::start_pos(this));
            if Self::eat(this, Tok::Case) {
                (*switch_case).test = Self::parse_expression(this, false);
                if (*switch_case).test.is_null() {
                    return std::ptr::null_mut::<Statement>();
                }
            } else if !Self::expect(this, Tok::Default) {
                return std::ptr::null_mut::<Statement>();
            }
            if !Self::expect(this, Tok::Colon) {
                return std::ptr::null_mut::<Statement>();
            }
            while !Self::check(this, Tok::Case)
                && !Self::check(this, Tok::Default)
                && !Self::check(this, Tok::RightBrace)
            {
                if Self::has_error(this) || Self::check(this, Tok::EOF) {
                    Self::fail_unexpected(this);
                    return std::ptr::null_mut::<Statement>();
                }
                let consequent = Self::parse_statement_list_item(this);
                if consequent.is_null() {
                    return std::ptr::null_mut::<Statement>();
                }
                VectorStatementPtrAllocator::push_back(&raw mut (*switch_case).consequent, consequent);
            }
            VectorSwitchCase::push_back_move_move(
                &raw mut (*statement).cases,
                Self::finish::<SwitchCase>(this, switch_case),
            );
        }
        Self::advance(this);
        Self::finish::<SwitchStatement>(this, statement) as *mut Statement
    }

    pub unsafe fn parse_throw_statement(this: *mut Self) -> *mut Statement {
        let statement = Self::make::<ThrowStatement>(this, Self::start_pos(this));
        Self::advance(this);
        if (*Self::cur(this)).newline_before {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Illegal newline after throw".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::fail(this, t.live(), Self::start_pos(this));
            }
            return std::ptr::null_mut::<Statement>();
        }
        (*statement).argument = Self::parse_expression(this, false);
        if (*statement).argument.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::consume_semicolon(this) {
            return std::ptr::null_mut::<Statement>();
        }
        Self::finish::<ThrowStatement>(this, statement) as *mut Statement
    }

    pub unsafe fn parse_try_statement(this: *mut Self) -> *mut Statement {
        let statement = Self::make::<TryStatement>(this, Self::start_pos(this));
        Self::advance(this);
        (*statement).block = Self::parse_block(this);
        if (*statement).block.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if Self::check(this, Tok::Catch) {
            let handler = Self::make::<CatchClause>(this, Self::start_pos(this));
            Self::advance(this);
            if Self::eat(this, Tok::LeftParen) {
                (*handler).param = Self::parse_binding_pattern(this);
                if (*handler).param.is_null() {
                    return std::ptr::null_mut::<Statement>();
                }
                if !Self::expect(this, Tok::RightParen) {
                    return std::ptr::null_mut::<Statement>();
                }
            }
            (*handler).body = Self::parse_block(this);
            if (*handler).body.is_null() {
                return std::ptr::null_mut::<Statement>();
            }
            (*statement).handler = Self::finish::<CatchClause>(this, handler);
        }
        if Self::eat(this, Tok::Finally) {
            (*statement).finalizer = Self::parse_block(this);
            if (*statement).finalizer.is_null() {
                return std::ptr::null_mut::<Statement>();
            }
        }
        if (*statement).handler.is_null() && (*statement).finalizer.is_null() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Missing catch or finally after try".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::fail(this, t.live(), Self::start_pos(this));
            }
            return std::ptr::null_mut::<Statement>();
        }
        Self::finish::<TryStatement>(this, statement) as *mut Statement
    }

    pub unsafe fn parse_expression_or_labeled_statement(this: *mut Self) -> *mut Statement {
        let start = Self::start_pos(this);
        if Self::check(this, Tok::Name) && Self::is_identifier_token(this) {
            rt::object!(Token, next = Self::peek_next(this));
            if matches!((*next).type_, Tok::Colon) {
                let statement = Self::make::<LabeledStatement>(this, start);
                (*statement).label = Self::parse_binding_identifier(this);
                if (*statement).label.is_null() {
                    return std::ptr::null_mut::<Statement>();
                }
                Self::advance(this); // ':'
                (*statement).body = Self::parse_statement(this, true);
                if (*statement).body.is_null() {
                    return std::ptr::null_mut::<Statement>();
                }
                return Self::finish::<LabeledStatement>(this, statement) as *mut Statement;
            }
        }
        let statement = Self::make::<ExpressionStatement>(this, start);
        (*statement).expression = Self::parse_expression(this, false);
        if (*statement).expression.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::consume_semicolon(this) {
            return std::ptr::null_mut::<Statement>();
        }
        Self::finish::<ExpressionStatement>(this, statement) as *mut Statement
    }

    pub unsafe fn parse_function_declaration(this: *mut Self, start: i32, is_async: bool) -> *mut Statement {
        let fn_ = Self::make_2::<FunctionDeclaration>(this, start);
        (*fn_).base_function_data.is_async = is_async;
        Self::advance(this); // function
        (*fn_).base_function_data.is_generator = Self::eat(this, Tok::Mul);
        (*fn_).base_function_data.name = Self::parse_binding_identifier(this);
        if (*fn_).base_function_data.name.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::parse_function_rest(
            this,
            if fn_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*fn_).base_function_data },
            start,
            false,
            false,
            false,
            false,
        ) {
            return std::ptr::null_mut::<Statement>();
        }
        Self::finish::<FunctionDeclaration>(this, fn_) as *mut Statement
    }

    pub unsafe fn parse_class_declaration(this: *mut Self) -> *mut Statement {
        let cls = Self::make::<ClassDeclaration>(this, Self::start_pos(this));
        if !Self::parse_class(
            this,
            if cls.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*cls).base_class_data },
            (*cls).base_statement.base.start,
            false,
        ) {
            return std::ptr::null_mut::<Statement>();
        }
        if (*cls).base_class_data.name.is_null() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Class declarations require a name".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::fail(this, t.live(), (*cls).base_statement.base.start);
            }
            return std::ptr::null_mut::<Statement>();
        }
        Self::finish::<ClassDeclaration>(this, cls) as *mut Statement
    }

    // ---------------------------------------------------------------------------
    // Functions and classes

    /// --- functions & classes ---
    pub unsafe fn parse_function_rest(
        this: *mut Self,
        fn_: *mut FunctionData,
        p2: i32,
        p3: bool,
        p4: bool,
        p5: bool,
        p6: bool,
    ) -> bool {
        VectorFunctionState::push_back(&raw mut (*this).function_stack, (*this).function_state);
        let mut state = ParserFunctionState::new();
        state.is_async = (*fn_).is_async;
        state.is_generator = (*fn_).is_generator;
        state.is_arrow = false;
        state.in_function = true;
        state.strict = (*this).function_state.strict;
        (*this).function_state = state;
        let ok = Self::parse_formal_parameters(this, fn_) && Self::parse_function_body(this, fn_);
        (*fn_).strict = (*this).function_state.strict;
        (*this).function_state = *VectorFunctionState::back(&raw mut (*this).function_stack);
        VectorFunctionState::pop_back(&raw mut (*this).function_stack);
        ok
    }

    pub unsafe fn parse_formal_parameters(this: *mut Self, fn_: *mut FunctionData) -> bool {
        if !Self::expect(this, Tok::LeftParen) {
            return false;
        }
        while !Self::check(this, Tok::RightParen) {
            if Self::has_error(this) {
                return false;
            }
            if Self::check(this, Tok::Ellipsis) {
                let rest = Self::make::<RestElement>(this, Self::start_pos(this));
                Self::advance(this);
                (*rest).argument = Self::parse_binding_pattern(this);
                if (*rest).argument.is_null() {
                    return false;
                }
                VectorExpressionPtrAllocator::push_back_move_move(
                    &raw mut (*fn_).params,
                    Self::finish::<RestElement>(this, rest) as *mut Expression,
                );
                if !Self::check(this, Tok::RightParen) {
                    return Self::fail_unexpected(this);
                }
                break;
            }
            let param = Self::parse_binding_element(this);
            if param.is_null() {
                return false;
            }
            VectorExpressionPtrAllocator::push_back(&raw mut (*fn_).params, param);
            if !Self::check(this, Tok::RightParen) && !Self::expect(this, Tok::Comma) {
                return false;
            }
        }
        Self::expect(this, Tok::RightParen)
    }

    pub unsafe fn parse_function_body(this: *mut Self, fn_: *mut FunctionData) -> bool {
        let body = Self::make_2::<BlockStatement>(this, Self::start_pos(this));
        if !Self::expect(this, Tok::LeftBrace) {
            return false;
        }
        let mut strict = (*this).function_state.strict;
        if !Self::parse_directive_prologue(this, &raw mut (*body).body, &raw mut strict) {
            return false;
        }
        while !Self::check(this, Tok::RightBrace) {
            if Self::has_error(this) || Self::check(this, Tok::EOF) {
                return Self::fail_unexpected(this);
            }
            let statement = Self::parse_statement_list_item(this);
            if statement.is_null() {
                return false;
            }
            VectorStatementPtrAllocator::push_back(&raw mut (*body).body, statement);
        }
        Self::advance(this);
        (*fn_).body = Self::finish::<BlockStatement>(this, body);
        true
    }

    pub unsafe fn parse_arrow_body(this: *mut Self, arrow: *mut ArrowFunctionExpression) -> bool {
        if Self::check(this, Tok::LeftBrace) {
            return Self::parse_function_body(
                this,
                if arrow.is_null() {
                    std::ptr::null_mut::<FunctionData>()
                } else {
                    &raw mut (*arrow).base_function_data
                },
            );
        }
        (*arrow).base_function_data.expression_body = Self::parse_assignment(this, false);
        !(*arrow).base_function_data.expression_body.is_null()
    }

    pub unsafe fn parse_arrow_from_params(
        this: *mut Self,
        params: *mut VectorExpressionPtrAllocator,
        start: i32,
        is_async: bool,
    ) -> *mut Expression {
        let arrow = Self::make_2::<ArrowFunctionExpression>(this, start);
        (*arrow).base_function_data.is_arrow = true;
        (*arrow).base_function_data.is_async = is_async;
        let mut i: usize = 0;
        while i < VectorExpressionPtrAllocator::size(params) {
            let mut param = *VectorExpressionPtrAllocator::index(params, i);
            let spread = Node::as_::<SpreadElement, { SpreadElement::KIND as u8 }>(param as *mut Node);
            if !spread.is_null() {
                if i + 1 != VectorExpressionPtrAllocator::size(params) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Rest parameter must be last formal parameter".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        Self::fail(this, t.live(), (*spread).base.base.start);
                    }
                    return std::ptr::null_mut::<Expression>();
                }
                let rest = Self::make::<RestElement>(this, (*spread).base.base.start);
                (*rest).argument = Self::to_pattern(this, (*spread).argument, true);
                if (*rest).argument.is_null() {
                    return std::ptr::null_mut::<Expression>();
                }
                (*rest).base.base.end = (*spread).base.base.end;
                param = rest as *mut Expression;
            } else {
                param = Self::to_pattern(this, param, true);
                if param.is_null() {
                    return std::ptr::null_mut::<Expression>();
                }
            }
            VectorExpressionPtrAllocator::push_back(&raw mut (*arrow).base_function_data.params, param);
            i += 1;
        }
        VectorFunctionState::push_back(&raw mut (*this).function_stack, (*this).function_state);
        let mut state = ParserFunctionState::new();
        state.is_async = is_async;
        state.is_generator = false;
        state.is_arrow = true;
        state.in_function = true;
        state.strict = (*this).function_state.strict;
        (*this).function_state = state;
        let ok = Self::parse_arrow_body(this, arrow);
        (*arrow).base_function_data.strict = (*this).function_state.strict;
        (*this).function_state = *VectorFunctionState::back(&raw mut (*this).function_stack);
        VectorFunctionState::pop_back(&raw mut (*this).function_stack);
        if !ok {
            return std::ptr::null_mut::<Expression>();
        }
        Self::finish::<ArrowFunctionExpression>(this, arrow) as *mut Expression
    }

    pub unsafe fn parse_class(this: *mut Self, cls: *mut ClassData, p2: i32, p3: bool) -> bool {
        // A class expression in the heritage clause recurses into parse_class
        // through parse_left_hand_side and parse_primary, which have no guard.
        let _guard = rt::scoped(DepthGuard::new(&raw mut (*this).depth));
        if (*this).depth > MAX_DEPTH {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Maximum nesting depth exceeded".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::fail(this, t.live(), Self::start_pos(this));
            }
            return false;
        }
        Self::advance(this); // class
        let saved_strict = (*this).function_state.strict;
        (*this).function_state.strict = true;
        if Self::check(this, Tok::Name)
            && !Self::check_name(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"extends".as_ptr(),
                    __size: 7,
                    _of: std::marker::PhantomData,
                },
            )
        {
            (*cls).name = Self::parse_binding_identifier(this);
            if (*cls).name.is_null() {
                return false;
            }
        }
        if Self::eat(this, Tok::Extends) {
            (*cls).super_class = Self::parse_left_hand_side(this);
            if (*cls).super_class.is_null() {
                return false;
            }
        }
        let body = Self::make_2::<ClassBody>(this, Self::start_pos(this));
        if !Self::expect(this, Tok::LeftBrace) {
            return false;
        }
        while !Self::check(this, Tok::RightBrace) {
            if Self::has_error(this) || Self::check(this, Tok::EOF) {
                return Self::fail_unexpected(this);
            }
            if Self::eat(this, Tok::Semicolon) {
                continue;
            }
            let member = Self::parse_class_member(this);
            if member.is_null() {
                return false;
            }
            VectorNodePtrAllocator::push_back(&raw mut (*body).members, member);
        }
        Self::advance(this);
        (*cls).body = Self::finish::<ClassBody>(this, body);
        (*this).function_state.strict = saved_strict;
        true
    }

    pub unsafe fn parse_class_member(this: *mut Self) -> *mut Node {
        let start = Self::start_pos(this);
        let mut is_static = false;
        if Self::check_name(
            this,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"static".as_ptr(),
                __size: 6,
                _of: std::marker::PhantomData,
            },
        ) {
            rt::object!(Token, next = Self::peek_next(this));
            if matches!((*next).type_, Tok::LeftBrace) {
                // static { ... }
                Self::advance(this);
                let block = Self::make_2::<StaticBlock>(this, start);
                Self::advance(this); // '{'
                VectorFunctionState::push_back(&raw mut (*this).function_stack, (*this).function_state);
                let mut state = ParserFunctionState::new();
                state.in_function = true;
                state.in_static_block = true;
                state.strict = true;
                (*this).function_state = state;
                let mut ok = true;
                while !Self::check(this, Tok::RightBrace) {
                    if Self::has_error(this) || Self::check(this, Tok::EOF) {
                        ok = Self::fail_unexpected(this);
                        break;
                    }
                    let statement = Self::parse_statement_list_item(this);
                    if statement.is_null() {
                        ok = false;
                        break;
                    }
                    VectorStatementPtrAllocator::push_back(&raw mut (*block).body, statement);
                }
                (*this).function_state = *VectorFunctionState::back(&raw mut (*this).function_stack);
                VectorFunctionState::pop_back(&raw mut (*this).function_stack);
                if !ok {
                    return std::ptr::null_mut::<Node>();
                }
                Self::advance(this); // '}'
                return Self::finish::<StaticBlock>(this, block) as *mut Node;
            }
            let mut is_modifier =
                !matches!((*next).type_, Tok::LeftParen | Tok::Assign | Tok::Semicolon | Tok::RightBrace);
            if is_modifier {
                is_static = true;
                Self::advance(this);
            }
        }
        let mut method_kind = MethodKind::Method;
        let mut is_async = false;
        let mut is_generator = false;
        let mut is_accessor = false;
        if Self::check_name(
            this,
            basic_string_view::<i8, CharTraitsI8> { __data: c"get".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ) || Self::check_name(
            this,
            basic_string_view::<i8, CharTraitsI8> { __data: c"set".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ) || Self::check_name(
            this,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"async".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ) {
            rt::object!(Token, next = Self::peek_next(this));
            let mut is_modifier =
                !(matches!((*next).type_, Tok::LeftParen | Tok::Assign | Tok::Semicolon | Tok::RightBrace)
                    || (eq_str(&raw const (*Self::cur(this)).value, c"async".as_ptr()) && (*next).newline_before));
            // `get`/`set` must be followed by a property name; `get\n*m() {}` is a
            // field named `get` (ASI) followed by a generator method.
            if is_modifier
                && !eq_str(&raw const (*Self::cur(this)).value, c"async".as_ptr())
                && !Self::token_can_start_property_name((*next).type_)
            {
                is_modifier = false;
            }
            if is_modifier {
                if eq_str(&raw const (*Self::cur(this)).value, c"get".as_ptr()) {
                    method_kind = MethodKind::Get;
                    is_accessor = true;
                } else if eq_str(&raw const (*Self::cur(this)).value, c"set".as_ptr()) {
                    method_kind = MethodKind::Set;
                    is_accessor = true;
                } else {
                    is_async = true;
                }
                Self::advance(this);
            }
        }
        if Self::check(this, Tok::Mul) {
            is_generator = true;
            Self::advance(this);
        }
        // `accessor` [no LineTerminator here] ClassElementName: an auto-accessor
        // field. Otherwise `accessor` is an ordinary field or method name.
        let mut is_auto_accessor = false;
        if !is_accessor
            && !is_async
            && !is_generator
            && Self::check_name(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"accessor".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            )
        {
            rt::object!(Token, next = Self::peek_next(this));
            let mut is_modifier =
                !(matches!((*next).type_, Tok::LeftParen | Tok::Assign | Tok::Semicolon | Tok::RightBrace)
                    || (*next).newline_before);
            if is_modifier {
                is_auto_accessor = true;
                Self::advance(this);
            }
        }
        let mut computed = false;
        let key_start = Self::start_pos(this);
        let key = Self::parse_property_key(this, &raw mut computed, true);
        if key.is_null() {
            return std::ptr::null_mut::<Node>();
        }
        if !is_auto_accessor && (Self::check(this, Tok::LeftParen) || is_accessor || is_async || is_generator) {
            let method = Self::make::<MethodDefinition>(this, start);
            (*method).key = key;
            (*method).computed = computed;
            (*method).is_static = is_static;
            (*method).method_kind = method_kind;
            if !is_static && !computed && matches!(method_kind, MethodKind::Method) {
                let mut is_constructor = false;
                let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>(key as *mut Node);
                if !id.is_null() {
                    is_constructor = eq(
                        (*id).name,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"constructor".as_ptr(),
                            __size: 11,
                            _of: std::marker::PhantomData,
                        },
                    );
                } else {
                    let str_ = Node::as_::<StringLiteral, { StringLiteral::KIND as u8 }>(key as *mut Node);
                    if !str_.is_null() {
                        is_constructor = eq_str(&raw const (*str_).value, c"constructor".as_ptr());
                    }
                }
                if is_constructor {
                    (*method).method_kind = MethodKind::Constructor;
                }
            }
            let fn_ = Self::make_2::<FunctionExpression>(this, key_start);
            (*fn_).base_function_data.is_async = is_async;
            (*fn_).base_function_data.is_generator = is_generator;
            if !Self::parse_function_rest(
                this,
                if fn_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*fn_).base_function_data },
                key_start,
                true,
                matches!(method_kind, MethodKind::Get),
                matches!(method_kind, MethodKind::Set),
                matches!((*method).method_kind, MethodKind::Constructor),
            ) {
                return std::ptr::null_mut::<Node>();
            }
            (*method).value = Self::finish::<FunctionExpression>(this, fn_);
            return Self::finish::<MethodDefinition>(this, method) as *mut Node;
        }
        // Field definition.
        let field = Self::make::<PropertyDefinition>(this, start);
        (*field).key = key;
        (*field).computed = computed;
        (*field).is_static = is_static;
        (*field).is_auto_accessor = is_auto_accessor;
        if Self::eat(this, Tok::Assign) {
            VectorFunctionState::push_back(&raw mut (*this).function_stack, (*this).function_state);
            let mut state = ParserFunctionState::new();
            state.in_function = true;
            state.in_class_field_init = true;
            state.strict = true;
            (*this).function_state = state;
            (*field).value = Self::parse_assignment(this, false);
            (*this).function_state = *VectorFunctionState::back(&raw mut (*this).function_stack);
            VectorFunctionState::pop_back(&raw mut (*this).function_stack);
            if (*field).value.is_null() {
                return std::ptr::null_mut::<Node>();
            }
        }
        if !Self::consume_semicolon(this) {
            return std::ptr::null_mut::<Node>();
        }
        Self::finish::<PropertyDefinition>(this, field) as *mut Node
    }

    pub unsafe fn parse_property_key(this: *mut Self, computed: *mut bool, allow_private: bool) -> *mut Expression {
        *computed = false;
        let start = Self::start_pos(this);
        match Self::peek_type(this) {
            Tok::String => {
                let literal = Self::make_3::<StringLiteral>(this, start);
                <basic_string<i8>>::assign_str_str_2(&raw mut (*literal).value, &raw const (*Self::cur(this)).value);
                (*literal).raw = Self::slice(this, (*Self::cur(this)).start, (*Self::cur(this)).end);
                Self::advance(this);
                Self::finish::<StringLiteral>(this, literal) as *mut Expression
            }
            Tok::Number => {
                let literal = Self::make::<NumericLiteral>(this, start);
                (*literal).value = (*Self::cur(this)).number_value;
                (*literal).raw = Self::slice(this, (*Self::cur(this)).start, (*Self::cur(this)).end);
                Self::advance(this);
                Self::finish::<NumericLiteral>(this, literal) as *mut Expression
            }
            Tok::BigInt => {
                let literal = Self::make::<BigIntLiteral>(this, start);
                (*literal).raw = Self::slice(this, (*Self::cur(this)).start, (*Self::cur(this)).end);
                Self::advance(this);
                Self::finish::<BigIntLiteral>(this, literal) as *mut Expression
            }
            Tok::LeftBracket => {
                Self::advance(this);
                *computed = true;
                let key = Self::parse_assignment(this, false);
                if key.is_null() {
                    return std::ptr::null_mut::<Expression>();
                }
                if !Self::expect(this, Tok::RightBracket) {
                    return std::ptr::null_mut::<Expression>();
                }
                key
            }
            Tok::PrivateName => {
                if !allow_private {
                    Self::fail_unexpected(this);
                    return std::ptr::null_mut::<Expression>();
                }
                let id = Self::make::<PrivateIdentifier>(this, start);
                (*id).name = Self::intern(this, &raw const (*Self::cur(this)).value);
                Self::advance(this);
                Self::finish::<PrivateIdentifier>(this, id) as *mut Expression
            }
            _ => {
                if Self::check(this, Tok::Name) || is_keyword(Self::peek_type(this)) {
                    return Self::parse_identifier_name(this) as *mut Expression;
                }
                Self::fail_unexpected(this);
                std::ptr::null_mut::<Expression>()
            }
        }
    }

    // ---------------------------------------------------------------------------
    // Expressions

    /// --- expressions ---
    pub unsafe fn parse_expression(this: *mut Self, no_in: bool) -> *mut Expression {
        let start = Self::start_pos(this);
        let expression = Self::parse_assignment(this, no_in);
        if expression.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        if !Self::check(this, Tok::Comma) {
            return expression;
        }
        let sequence = Self::make_2::<SequenceExpression>(this, start);
        VectorExpressionPtrAllocator::push_back(&raw mut (*sequence).expressions, expression);
        while Self::eat(this, Tok::Comma) {
            let next = Self::parse_assignment(this, no_in);
            if next.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            VectorExpressionPtrAllocator::push_back(&raw mut (*sequence).expressions, next);
        }
        Self::finish::<SequenceExpression>(this, sequence) as *mut Expression
    }

    pub unsafe fn parse_assignment(this: *mut Self, no_in: bool) -> *mut Expression {
        let _guard = rt::scoped(DepthGuard::new(&raw mut (*this).depth));
        if (*this).depth > MAX_DEPTH {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Maximum nesting depth exceeded".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::fail(this, t.live(), Self::start_pos(this));
            }
            return std::ptr::null_mut::<Expression>();
        }
        if Self::has_error(this) {
            return std::ptr::null_mut::<Expression>();
        }
        if Self::check_name(
            this,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"yield".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ) && ((*this).function_state.is_generator || (*this).function_state.strict)
        {
            if (*this).function_state.is_generator {
                return Self::parse_yield(this, no_in);
            }
            // `yield` in strict non-generator code is a reserved word.
            Self::fail_unexpected(this);
            return std::ptr::null_mut::<Expression>();
        }
        let start = Self::start_pos(this);
        // Single-identifier arrow function: x => ...
        if Self::check(this, Tok::Name)
            && Self::is_identifier_token(this)
            && !Self::check_name(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"async".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
            )
        {
            rt::object!(Token, next = Self::peek_next(this));
            if matches!((*next).type_, Tok::Arrow) && !(*next).newline_before {
                let param = Self::parse_binding_identifier(this);
                if param.is_null() {
                    return std::ptr::null_mut::<Expression>();
                }
                Self::advance(this); // =>
                return {
                    let mut t = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_2, VectorExpressionPtrAllocator);
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t = [param as *mut Expression];
                                &raw const t
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    Self::parse_arrow_from_params(this, t_2.live(), start, false)
                };
            }
        }
        if Self::check_name(
            this,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"async".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ) {
            // async x => ... (async function/arrow with parens are handled by the
            // primary expression parser), or `async => ...` with async as the
            // parameter name.
            rt::object!(Token, next = Self::peek_next(this));
            if matches!((*next).type_, Tok::Arrow) && !(*next).newline_before {
                let param = Self::parse_binding_identifier(this);
                if param.is_null() {
                    return std::ptr::null_mut::<Expression>();
                }
                Self::advance(this); // =>
                return {
                    let mut t = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_2, VectorExpressionPtrAllocator);
                    VectorExpressionPtrAllocator::construct_from_initializer_list(
                        t_2.p(),
                        initializer_list::<*mut Expression> {
                            __begin: {
                                t = [param as *mut Expression];
                                &raw const t
                            } as *const *mut Expression,
                            __size: 1,
                        },
                    );
                    Self::parse_arrow_from_params(this, t_2.live(), start, false)
                };
            }
            if matches!((*next).type_, Tok::Name) && !(*next).newline_before {
                rt::object!(Token, next2 = Self::peek_next2(this));
                if matches!((*next2).type_, Tok::Arrow) && !(*next2).newline_before {
                    Self::advance(this); // async
                    VectorFunctionState::push_back(&raw mut (*this).function_stack, (*this).function_state);
                    (*this).function_state.is_async = true;
                    let param = Self::parse_binding_identifier(this);
                    (*this).function_state = *VectorFunctionState::back(&raw mut (*this).function_stack);
                    VectorFunctionState::pop_back(&raw mut (*this).function_stack);
                    if param.is_null() {
                        return std::ptr::null_mut::<Expression>();
                    }
                    Self::advance(this); // =>
                    return {
                        let mut t = rt::room!([*mut Expression; 1]);
                        rt::temp!(t_2, VectorExpressionPtrAllocator);
                        VectorExpressionPtrAllocator::construct_from_initializer_list(
                            t_2.p(),
                            initializer_list::<*mut Expression> {
                                __begin: {
                                    t = [param as *mut Expression];
                                    &raw const t
                                } as *const *mut Expression,
                                __size: 1,
                            },
                        );
                        Self::parse_arrow_from_params(this, t_2.live(), start, true)
                    };
                }
            }
        }
        let mut left = Self::parse_conditional(this, no_in);
        if left.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        let mut op = AssignOp::Assign;
        if !assign_op_of_token(Self::peek_type(this), &raw mut op) {
            return left;
        }
        if Self::is_bare_arrow(this, left) {
            Self::fail_unexpected(this);
            return std::ptr::null_mut::<Expression>();
        }
        if matches!(op, AssignOp::Assign)
            && ((*left).base.is::<{ ObjectExpression::KIND as u8 }>()
                || (*left).base.is::<{ ArrayExpression::KIND as u8 }>())
        {
            left = Self::to_pattern(this, left, false);
            if left.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
        } else if !Self::is_valid_simple_assignment_target(this, left) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Invalid left-hand side in assignment".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::fail(this, t.live(), (*left).base.start);
            }
            return std::ptr::null_mut::<Expression>();
        }
        Self::advance(this); // operator
        let assignment = Self::make::<AssignmentExpression>(this, (*left).base.start);
        (*assignment).op = op;
        (*assignment).left = left;
        (*assignment).right = Self::parse_assignment(this, no_in);
        if (*assignment).right.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        Self::finish::<AssignmentExpression>(this, assignment) as *mut Expression
    }

    pub unsafe fn parse_yield(this: *mut Self, no_in: bool) -> *mut Expression {
        let yield_ = Self::make::<YieldExpression>(this, Self::start_pos(this));
        Self::advance(this); // yield
        if (*Self::cur(this)).newline_before {
            return Self::finish::<YieldExpression>(this, yield_) as *mut Expression;
        }
        if Self::eat(this, Tok::Mul) {
            (*yield_).delegate = true;
            (*yield_).argument = Self::parse_assignment(this, no_in);
            if (*yield_).argument.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            return Self::finish::<YieldExpression>(this, yield_) as *mut Expression;
        }
        if Self::token_starts_expression(this) {
            (*yield_).argument = Self::parse_assignment(this, no_in);
            if (*yield_).argument.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
        }
        Self::finish::<YieldExpression>(this, yield_) as *mut Expression
    }

    pub unsafe fn parse_conditional(this: *mut Self, no_in: bool) -> *mut Expression {
        let start = Self::start_pos(this);
        let test = Self::parse_binary(this, 0, no_in);
        if test.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        if !Self::check(this, Tok::Question) {
            return test;
        }
        if Self::is_bare_arrow(this, test) {
            return test;
        }
        Self::advance(this);
        let conditional = Self::make::<ConditionalExpression>(this, start);
        (*conditional).test = test;
        (*conditional).consequent = Self::parse_assignment(this, false);
        if (*conditional).consequent.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        if !Self::expect(this, Tok::Colon) {
            return std::ptr::null_mut::<Expression>();
        }
        (*conditional).alternate = Self::parse_assignment(this, no_in);
        if (*conditional).alternate.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        Self::finish::<ConditionalExpression>(this, conditional) as *mut Expression
    }

    pub unsafe fn parse_binary(this: *mut Self, min_precedence: i32, no_in: bool) -> *mut Expression {
        // The right operand of a right-associative operator (`**`) recurses into
        // parse_binary, so this frame counts toward the nesting depth.
        let _guard = rt::scoped(DepthGuard::new(&raw mut (*this).depth));
        if (*this).depth > MAX_DEPTH {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Maximum nesting depth exceeded".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::fail(this, t.live(), Self::start_pos(this));
            }
            return std::ptr::null_mut::<Expression>();
        }
        let start = Self::start_pos(this);
        let mut left: *mut Expression;
        if Self::check(this, Tok::PrivateName) {
            // `#x in obj`
            rt::object!(Token, next = Self::peek_next(this));
            if !matches!((*next).type_, Tok::In) || no_in {
                Self::fail_unexpected(this);
                return std::ptr::null_mut::<Expression>();
            }
            let id = Self::make::<PrivateIdentifier>(this, start);
            (*id).name = Self::intern(this, &raw const (*Self::cur(this)).value);
            Self::advance(this);
            left = Self::finish::<PrivateIdentifier>(this, id) as *mut Expression;
        } else {
            left = Self::parse_unary(this);
            if left.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            if Self::is_bare_arrow(this, left) {
                return left;
            }
        }
        let mut chain_depth: i32 = 0;
        loop {
            let mut bin_op = BinaryOp::Add;
            let mut log_op = LogicalOp::And;
            let mut is_logical = false;
            let precedence = binary_precedence_of_token(
                Self::peek_type(this),
                no_in,
                &raw mut bin_op,
                &raw mut log_op,
                &raw mut is_logical,
            );
            if precedence == 0 || precedence <= min_precedence {
                break;
            }
            chain_depth = chain_depth.wrapping_add(1);
            if (*this).depth.wrapping_add(chain_depth) > MAX_DEPTH {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Maximum nesting depth exceeded".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::fail(this, t.live(), Self::start_pos(this));
                }
                return std::ptr::null_mut::<Expression>();
            }
            Self::advance(this);
            // `**` is right-associative.
            let right_min: i32 =
                if matches!(bin_op, BinaryOp::Exp) && !is_logical { precedence - 1 } else { precedence };
            let right = Self::parse_binary(this, right_min, no_in);
            if right.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            if is_logical {
                let logical = Self::make::<LogicalExpression>(this, start);
                (*logical).op = log_op;
                (*logical).left = left;
                (*logical).right = right;
                left = Self::finish::<LogicalExpression>(this, logical) as *mut Expression;
            } else {
                let binary = Self::make::<BinaryExpression>(this, start);
                (*binary).op = bin_op;
                (*binary).left = left;
                (*binary).right = right;
                left = Self::finish::<BinaryExpression>(this, binary) as *mut Expression;
            }
        }
        left
    }

    pub unsafe fn parse_unary(this: *mut Self) -> *mut Expression {
        let _guard = rt::scoped(DepthGuard::new(&raw mut (*this).depth));
        if (*this).depth > MAX_DEPTH {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Maximum nesting depth exceeded".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::fail(this, t.live(), Self::start_pos(this));
            }
            return std::ptr::null_mut::<Expression>();
        }
        let start = Self::start_pos(this);
        let mut op = UnaryOp::Minus;
        let mut is_unary = true;
        match Self::peek_type(this) {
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
            Self::advance(this);
            let unary = Self::make::<UnaryExpression>(this, start);
            (*unary).op = op;
            (*unary).argument = Self::parse_unary(this);
            if (*unary).argument.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            return Self::finish::<UnaryExpression>(this, unary) as *mut Expression;
        }
        if Self::check(this, Tok::Inc) || Self::check(this, Tok::Dec) {
            let update = Self::make::<UpdateExpression>(this, start);
            (*update).op = if Self::check(this, Tok::Inc) { UpdateOp::Increment } else { UpdateOp::Decrement };
            (*update).prefix = true;
            Self::advance(this);
            (*update).argument = Self::parse_unary(this);
            if (*update).argument.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            if !Self::is_valid_simple_assignment_target(this, (*update).argument) {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Invalid left-hand side expression in prefix operation".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::fail(this, t.live(), (*(*update).argument).base.start);
                }
                return std::ptr::null_mut::<Expression>();
            }
            return Self::finish::<UpdateExpression>(this, update) as *mut Expression;
        }
        if Self::check_name(
            this,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"await".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ) && (*this).function_state.is_async
        {
            let await_expression = Self::make::<AwaitExpression>(this, start);
            Self::advance(this);
            (*await_expression).argument = Self::parse_unary(this);
            if (*await_expression).argument.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            return Self::finish::<AwaitExpression>(this, await_expression) as *mut Expression;
        }
        Self::parse_postfix(this)
    }

    pub unsafe fn parse_postfix(this: *mut Self) -> *mut Expression {
        let start = Self::start_pos(this);
        let expression = Self::parse_left_hand_side(this);
        if expression.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        if (Self::check(this, Tok::Inc) || Self::check(this, Tok::Dec)) && !(*Self::cur(this)).newline_before {
            if !Self::is_valid_simple_assignment_target(this, expression) {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Invalid left-hand side expression in postfix operation".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::fail(this, t.live(), (*expression).base.start);
                }
                return std::ptr::null_mut::<Expression>();
            }
            let update = Self::make::<UpdateExpression>(this, start);
            (*update).op = if Self::check(this, Tok::Inc) { UpdateOp::Increment } else { UpdateOp::Decrement };
            (*update).prefix = false;
            (*update).argument = expression;
            Self::advance(this);
            return Self::finish::<UpdateExpression>(this, update) as *mut Expression;
        }
        expression
    }

    pub unsafe fn parse_left_hand_side(this: *mut Self) -> *mut Expression {
        let start = Self::start_pos(this);
        let base = Self::parse_primary(this);
        if base.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        if Self::is_bare_arrow(this, base) {
            return base;
        }
        Self::parse_subscripts(this, base, start, false)
    }

    pub unsafe fn parse_subscripts(
        this: *mut Self,
        mut base: *mut Expression,
        start: i32,
        no_calls: bool,
    ) -> *mut Expression {
        let mut maybe_async_arrow = false;
        let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>(base as *mut Node);
        if !id.is_null() {
            maybe_async_arrow = eq(
                (*id).name,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"async".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
            ) && !(*Self::cur(this)).newline_before
                && (*base).base.end == Self::prev_end(this);
        }
        let mut optional_chained = false;
        let mut chain_depth: i32 = 0;
        loop {
            if Self::has_error(this) {
                return std::ptr::null_mut::<Expression>();
            }
            if Self::check(this, Tok::Period) {
                Self::advance(this);
                let member = Self::make::<MemberExpression>(this, start);
                (*member).object = base;
                if Self::check(this, Tok::PrivateName) {
                    let id = Self::make::<PrivateIdentifier>(this, Self::start_pos(this));
                    (*id).name = Self::intern(this, &raw const (*Self::cur(this)).value);
                    Self::advance(this);
                    (*member).property = Self::finish::<PrivateIdentifier>(this, id) as *mut Expression;
                } else {
                    (*member).property = Self::parse_identifier_name(this) as *mut Expression;
                    if (*member).property.is_null() {
                        return std::ptr::null_mut::<Expression>();
                    }
                }
                base = Self::finish::<MemberExpression>(this, member) as *mut Expression;
            } else if Self::check(this, Tok::QuestionPeriod) {
                Self::advance(this);
                optional_chained = true;
                if Self::check(this, Tok::LeftParen) {
                    if no_calls {
                        Self::fail_unexpected(this);
                        return std::ptr::null_mut::<Expression>();
                    }
                    let call = Self::make_2::<CallExpression>(this, start);
                    (*call).callee = base;
                    (*call).optional = true;
                    if !Self::parse_arguments(this, &raw mut (*call).arguments) {
                        return std::ptr::null_mut::<Expression>();
                    }
                    base = Self::finish::<CallExpression>(this, call) as *mut Expression;
                } else if Self::check(this, Tok::LeftBracket) {
                    Self::advance(this);
                    let member = Self::make::<MemberExpression>(this, start);
                    (*member).object = base;
                    (*member).computed = true;
                    (*member).optional = true;
                    (*member).property = Self::parse_expression(this, false);
                    if (*member).property.is_null() {
                        return std::ptr::null_mut::<Expression>();
                    }
                    if !Self::expect(this, Tok::RightBracket) {
                        return std::ptr::null_mut::<Expression>();
                    }
                    base = Self::finish::<MemberExpression>(this, member) as *mut Expression;
                } else if Self::check(this, Tok::PrivateName) {
                    let member = Self::make::<MemberExpression>(this, start);
                    (*member).object = base;
                    (*member).optional = true;
                    let id = Self::make::<PrivateIdentifier>(this, Self::start_pos(this));
                    (*id).name = Self::intern(this, &raw const (*Self::cur(this)).value);
                    Self::advance(this);
                    (*member).property = Self::finish::<PrivateIdentifier>(this, id) as *mut Expression;
                    base = Self::finish::<MemberExpression>(this, member) as *mut Expression;
                } else {
                    let member = Self::make::<MemberExpression>(this, start);
                    (*member).object = base;
                    (*member).optional = true;
                    (*member).property = Self::parse_identifier_name(this) as *mut Expression;
                    if (*member).property.is_null() {
                        return std::ptr::null_mut::<Expression>();
                    }
                    base = Self::finish::<MemberExpression>(this, member) as *mut Expression;
                }
            } else if Self::check(this, Tok::LeftBracket) {
                Self::advance(this);
                let member = Self::make::<MemberExpression>(this, start);
                (*member).object = base;
                (*member).computed = true;
                (*member).property = Self::parse_expression(this, false);
                if (*member).property.is_null() {
                    return std::ptr::null_mut::<Expression>();
                }
                if !Self::expect(this, Tok::RightBracket) {
                    return std::ptr::null_mut::<Expression>();
                }
                base = Self::finish::<MemberExpression>(this, member) as *mut Expression;
            } else if !no_calls && Self::check(this, Tok::LeftParen) {
                rt::scoped!(VectorExpressionPtrAllocator, arguments = VectorExpressionPtrAllocator::new());
                if !Self::parse_arguments(this, &raw mut arguments) {
                    return std::ptr::null_mut::<Expression>();
                }
                if maybe_async_arrow && Self::check(this, Tok::Arrow) && !(*Self::cur(this)).newline_before {
                    Self::advance(this); // =>
                    return Self::parse_arrow_from_params(
                        this,
                        &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut arguments)).0,
                        start,
                        true,
                    );
                }
                let call = Self::make_2::<CallExpression>(this, start);
                (*call).callee = base;
                VectorExpressionPtrAllocator::assign_move(&raw mut (*call).arguments, &raw mut arguments);
                base = Self::finish::<CallExpression>(this, call) as *mut Expression;
            } else if Self::check(this, Tok::TemplateHead) || Self::check(this, Tok::NoSubstitutionTemplate) {
                if optional_chained {
                    {
                        rt::temp!(t, basic_string<i8>);
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Invalid tagged template on optional chain".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        Self::fail(this, t.live(), Self::start_pos(this));
                    }
                    return std::ptr::null_mut::<Expression>();
                }
                let tagged = Self::make::<TaggedTemplateExpression>(this, start);
                (*tagged).tag = base;
                let quasi = Self::parse_template_literal(this, true);
                if quasi.is_null() {
                    return std::ptr::null_mut::<Expression>();
                }
                (*tagged).quasi = Node::cast::<TemplateLiteral>(quasi as *mut Node);
                base = Self::finish::<TaggedTemplateExpression>(this, tagged) as *mut Expression;
            } else {
                break;
            }
            chain_depth = chain_depth.wrapping_add(1);
            if (*this).depth.wrapping_add(chain_depth) > MAX_DEPTH {
                {
                    rt::temp!(t, basic_string<i8>);
                    <basic_string<i8>>::construct_with_s(
                        t.p(),
                        c"Maximum nesting depth exceeded".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::fail(this, t.live(), Self::start_pos(this));
                }
                return std::ptr::null_mut::<Expression>();
            }
            maybe_async_arrow = false;
        }
        if optional_chained {
            let chain = Self::make::<ChainExpression>(this, start);
            (*chain).expression = base;
            return Self::finish::<ChainExpression>(this, chain) as *mut Expression;
        }
        base
    }

    pub unsafe fn parse_arguments(this: *mut Self, arguments: *mut VectorExpressionPtrAllocator) -> bool {
        if !Self::expect(this, Tok::LeftParen) {
            return false;
        }
        while !Self::check(this, Tok::RightParen) {
            if Self::has_error(this) {
                return false;
            }
            let argument = Self::parse_spread_or_assignment(this);
            if argument.is_null() {
                return false;
            }
            VectorExpressionPtrAllocator::push_back(arguments, argument);
            if !Self::check(this, Tok::RightParen) && !Self::expect(this, Tok::Comma) {
                return false;
            }
        }
        Self::expect(this, Tok::RightParen)
    }

    pub unsafe fn parse_spread_or_assignment(this: *mut Self) -> *mut Expression {
        if Self::check(this, Tok::Ellipsis) {
            let spread = Self::make::<SpreadElement>(this, Self::start_pos(this));
            Self::advance(this);
            (*spread).argument = Self::parse_assignment(this, false);
            if (*spread).argument.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            return Self::finish::<SpreadElement>(this, spread) as *mut Expression;
        }
        Self::parse_assignment(this, false)
    }

    pub unsafe fn parse_new_expression(this: *mut Self) -> *mut Expression {
        let _guard = rt::scoped(DepthGuard::new(&raw mut (*this).depth));
        if (*this).depth > MAX_DEPTH {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Maximum nesting depth exceeded".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::fail(this, t.live(), Self::start_pos(this));
            }
            return std::ptr::null_mut::<Expression>();
        }
        let start = Self::start_pos(this);
        Self::advance(this); // new
        if Self::eat(this, Tok::Period) {
            if !Self::check_name(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"target".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            ) {
                Self::fail_unexpected(this);
                return std::ptr::null_mut::<Expression>();
            }
            Self::advance(this);
            let meta = Self::make::<MetaProperty>(this, start);
            (*meta).meta_kind = MetaPropertyKind::NewTarget;
            return Self::finish::<MetaProperty>(this, meta) as *mut Expression;
        }
        let new_expression = Self::make_2::<NewExpression>(this, start);
        let callee_start = Self::start_pos(this);
        let mut callee: *mut Expression = if Self::check(this, Tok::New) {
            Self::parse_new_expression(this)
        } else if Self::check(this, Tok::Import) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Cannot use new with import".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::fail(this, t.live(), Self::start_pos(this));
            }
            return std::ptr::null_mut::<Expression>();
        } else {
            Self::parse_primary(this)
        };
        if callee.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        callee = Self::parse_subscripts(this, callee, callee_start, true);
        if callee.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        if (*callee).base.is::<{ ChainExpression::KIND as u8 }>() {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Invalid optional chain from new expression".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::fail(this, t.live(), (*callee).base.start);
            }
            return std::ptr::null_mut::<Expression>();
        }
        (*new_expression).callee = callee;
        if Self::check(this, Tok::LeftParen) && !Self::parse_arguments(this, &raw mut (*new_expression).arguments) {
            return std::ptr::null_mut::<Expression>();
        }
        Self::finish::<NewExpression>(this, new_expression) as *mut Expression
    }

    pub unsafe fn parse_super(this: *mut Self) -> *mut Expression {
        let super_ = Self::make::<Super>(this, Self::start_pos(this));
        Self::advance(this);
        if !Self::check(this, Tok::LeftParen) && !Self::check(this, Tok::Period) && !Self::check(this, Tok::LeftBracket)
        {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"'super' keyword unexpected here".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::fail(this, t.live(), (*super_).base.base.start);
            }
            return std::ptr::null_mut::<Expression>();
        }
        Self::finish::<Super>(this, super_) as *mut Expression
    }

    pub unsafe fn parse_import_expression_or_meta(this: *mut Self) -> *mut Expression {
        let start = Self::start_pos(this);
        Self::advance(this); // import
        let mut is_defer = false;
        if Self::eat(this, Tok::Period) {
            if Self::check_name(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"defer".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
            ) {
                Self::advance(this);
                is_defer = true;
            } else {
                if !Self::expect_name(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"meta".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return std::ptr::null_mut::<Expression>();
                }
                let meta = Self::make::<MetaProperty>(this, start);
                (*meta).meta_kind = MetaPropertyKind::ImportMeta;
                return Self::finish::<MetaProperty>(this, meta) as *mut Expression;
            }
        }
        let import = Self::make::<ImportExpression>(this, start);
        (*import).is_defer = is_defer;
        if !Self::expect(this, Tok::LeftParen) {
            return std::ptr::null_mut::<Expression>();
        }
        (*import).source = Self::parse_assignment(this, false);
        if (*import).source.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        if Self::eat(this, Tok::Comma) && !Self::check(this, Tok::RightParen) {
            (*import).options = Self::parse_assignment(this, false);
            if (*import).options.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            Self::eat(this, Tok::Comma);
        }
        if !Self::expect(this, Tok::RightParen) {
            return std::ptr::null_mut::<Expression>();
        }
        Self::finish::<ImportExpression>(this, import) as *mut Expression
    }

    pub unsafe fn parse_native_call(this: *mut Self) -> *mut Expression {
        let call = Self::make_2::<NativeCallExpression>(this, Self::start_pos(this));
        Self::advance(this); // %
        if !Self::check(this, Tok::Name) && !is_keyword(Self::peek_type(this)) {
            Self::fail_unexpected(this);
            return std::ptr::null_mut::<Expression>();
        }
        (*call).name = Self::intern(this, &raw const (*Self::cur(this)).value);
        Self::advance(this);
        if !Self::parse_arguments(this, &raw mut (*call).arguments) {
            return std::ptr::null_mut::<Expression>();
        }
        Self::finish::<NativeCallExpression>(this, call) as *mut Expression
    }

    pub unsafe fn parse_primary(this: *mut Self) -> *mut Expression {
        let start = Self::start_pos(this);
        match Self::peek_type(this) {
            Tok::This => {
                Self::advance(this);
                Self::finish::<ThisExpression>(this, Self::make::<ThisExpression>(this, start)) as *mut Expression
            }
            Tok::Null => {
                Self::advance(this);
                Self::finish::<NullLiteral>(this, Self::make::<NullLiteral>(this, start)) as *mut Expression
            }
            Tok::True | Tok::False => {
                let literal = Self::make::<BooleanLiteral>(this, start);
                (*literal).value = Self::check(this, Tok::True);
                Self::advance(this);
                Self::finish::<BooleanLiteral>(this, literal) as *mut Expression
            }
            Tok::Number => {
                let literal = Self::make::<NumericLiteral>(this, start);
                (*literal).value = (*Self::cur(this)).number_value;
                (*literal).raw = Self::slice(this, (*Self::cur(this)).start, (*Self::cur(this)).end);
                Self::advance(this);
                Self::finish::<NumericLiteral>(this, literal) as *mut Expression
            }
            Tok::BigInt => {
                let literal = Self::make::<BigIntLiteral>(this, start);
                (*literal).raw = Self::slice(this, (*Self::cur(this)).start, (*Self::cur(this)).end);
                Self::advance(this);
                Self::finish::<BigIntLiteral>(this, literal) as *mut Expression
            }
            Tok::String => {
                let literal = Self::make_3::<StringLiteral>(this, start);
                <basic_string<i8>>::assign_str_str_2(&raw mut (*literal).value, &raw const (*Self::cur(this)).value);
                (*literal).raw = Self::slice(this, (*Self::cur(this)).start, (*Self::cur(this)).end);
                Self::advance(this);
                Self::finish::<StringLiteral>(this, literal) as *mut Expression
            }
            Tok::Div | Tok::AssignDiv => {
                if !Lexer::rescan_as_regexp(&raw mut (*this).lexer) {
                    {
                        rt::temp!(t, basic_string<i8>);
                        if Lexer::has_error(&raw const (*this).lexer) {
                            <basic_string<i8>>::construct_copy(t.p(), Lexer::error(&raw const (*this).lexer));
                        } else {
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"Invalid regular expression".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                        }
                        Self::fail(this, t.live(), start);
                    }
                    return std::ptr::null_mut::<Expression>();
                }
                let literal = Self::make::<RegExpLiteral>(this, start);
                (*literal).pattern = Self::intern(this, &raw const (*Self::cur(this)).value);
                (*literal).regexp_flags = Self::intern(this, &raw const (*Self::cur(this)).flags);
                Self::advance(this);
                Self::finish::<RegExpLiteral>(this, literal) as *mut Expression
            }
            Tok::TemplateHead | Tok::NoSubstitutionTemplate => Self::parse_template_literal(this, false),
            Tok::LeftParen => Self::parse_parenthesized(this),
            Tok::LeftBracket => Self::parse_array_literal(this),
            Tok::LeftBrace => Self::parse_object_literal(this),
            Tok::Function => Self::parse_function_expression(this, start, false),
            Tok::Class => {
                let cls = Self::make::<ClassExpression>(this, start);
                if !Self::parse_class(
                    this,
                    if cls.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*cls).base_class_data },
                    start,
                    true,
                ) {
                    return std::ptr::null_mut::<Expression>();
                }
                Self::finish::<ClassExpression>(this, cls) as *mut Expression
            }
            Tok::New => Self::parse_new_expression(this),
            Tok::Super => Self::parse_super(this),
            Tok::Import => Self::parse_import_expression_or_meta(this),
            Tok::Mod => {
                if (*this).options.allow_natives_syntax {
                    return Self::parse_native_call(this);
                }
                Self::fail_unexpected(this);
                std::ptr::null_mut::<Expression>()
            }
            Tok::Name => {
                if Self::check_name(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"async".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    rt::object!(Token, next = Self::peek_next(this));
                    if matches!((*next).type_, Tok::Function) && !(*next).newline_before {
                        Self::advance(this); // async
                        return Self::parse_function_expression(this, start, true);
                    }
                }
                Self::parse_identifier_reference(this)
            }
            _ => {
                Self::fail_unexpected(this);
                std::ptr::null_mut::<Expression>()
            }
        }
    }

    pub unsafe fn parse_identifier_reference(this: *mut Self) -> *mut Expression {
        if !Self::is_identifier_token(this) {
            Self::fail_unexpected(this);
            return std::ptr::null_mut::<Expression>();
        }
        let id = Self::make::<Identifier>(this, Self::start_pos(this));
        (*id).name = Self::intern(this, &raw const (*Self::cur(this)).value);
        Self::advance(this);
        Self::finish::<Identifier>(this, id) as *mut Expression
    }

    /// any name incl. reserved words
    pub unsafe fn parse_identifier_name(this: *mut Self) -> *mut Identifier {
        if !Self::check(this, Tok::Name) && !is_keyword(Self::peek_type(this)) {
            Self::fail_unexpected(this);
            return std::ptr::null_mut::<Identifier>();
        }
        let id = Self::make::<Identifier>(this, Self::start_pos(this));
        (*id).name = Self::intern(this, &raw const (*Self::cur(this)).value);
        Self::advance(this);
        Self::finish::<Identifier>(this, id)
    }

    pub unsafe fn parse_binding_identifier(this: *mut Self) -> *mut Identifier {
        if !Self::is_identifier_token(this) {
            Self::fail_unexpected(this);
            return std::ptr::null_mut::<Identifier>();
        }
        let id = Self::make::<Identifier>(this, Self::start_pos(this));
        (*id).name = Self::intern(this, &raw const (*Self::cur(this)).value);
        Self::advance(this);
        Self::finish::<Identifier>(this, id)
    }

    /// Identifier / ObjectPattern / ArrayPattern
    pub unsafe fn parse_binding_pattern(this: *mut Self) -> *mut Expression {
        let _guard = rt::scoped(DepthGuard::new(&raw mut (*this).depth));
        if (*this).depth > MAX_DEPTH {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Maximum nesting depth exceeded".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::fail(this, t.live(), Self::start_pos(this));
            }
            return std::ptr::null_mut::<Expression>();
        }
        let start = Self::start_pos(this);
        if Self::check(this, Tok::LeftBracket) {
            let pattern = Self::make_2::<ArrayPattern>(this, start);
            Self::advance(this);
            while !Self::check(this, Tok::RightBracket) {
                if Self::has_error(this) {
                    return std::ptr::null_mut::<Expression>();
                }
                if Self::check(this, Tok::Comma) {
                    Self::advance(this);
                    VectorExpressionPtrAllocator::push_back_move_move(
                        &raw mut (*pattern).elements,
                        std::ptr::null_mut::<Expression>(),
                    );
                    continue;
                }
                if Self::check(this, Tok::Ellipsis) {
                    let rest = Self::make::<RestElement>(this, Self::start_pos(this));
                    Self::advance(this);
                    (*rest).argument = Self::parse_binding_pattern(this);
                    if (*rest).argument.is_null() {
                        return std::ptr::null_mut::<Expression>();
                    }
                    VectorExpressionPtrAllocator::push_back_move_move(
                        &raw mut (*pattern).elements,
                        Self::finish::<RestElement>(this, rest) as *mut Expression,
                    );
                    if !Self::check(this, Tok::RightBracket) {
                        Self::fail_unexpected(this);
                        return std::ptr::null_mut::<Expression>();
                    }
                    break;
                }
                let element = Self::parse_binding_element(this);
                if element.is_null() {
                    return std::ptr::null_mut::<Expression>();
                }
                VectorExpressionPtrAllocator::push_back(&raw mut (*pattern).elements, element);
                if !Self::check(this, Tok::RightBracket) && !Self::expect(this, Tok::Comma) {
                    return std::ptr::null_mut::<Expression>();
                }
            }
            if !Self::expect(this, Tok::RightBracket) {
                return std::ptr::null_mut::<Expression>();
            }
            return Self::finish::<ArrayPattern>(this, pattern) as *mut Expression;
        }
        if Self::check(this, Tok::LeftBrace) {
            let pattern = Self::make_2::<ObjectPattern>(this, start);
            Self::advance(this);
            while !Self::check(this, Tok::RightBrace) {
                if Self::has_error(this) {
                    return std::ptr::null_mut::<Expression>();
                }
                if Self::check(this, Tok::Ellipsis) {
                    let rest = Self::make::<RestElement>(this, Self::start_pos(this));
                    Self::advance(this);
                    (*rest).argument = Self::parse_binding_identifier(this) as *mut Expression;
                    if (*rest).argument.is_null() {
                        return std::ptr::null_mut::<Expression>();
                    }
                    VectorNodePtrAllocator::push_back_move_move(
                        &raw mut (*pattern).properties,
                        Self::finish::<RestElement>(this, rest) as *mut Node,
                    );
                    if !Self::check(this, Tok::RightBrace) {
                        Self::fail_unexpected(this);
                        return std::ptr::null_mut::<Expression>();
                    }
                    break;
                }
                let property = Self::make::<Property>(this, Self::start_pos(this));
                let mut computed = false;
                let key_is_plain_name = Self::check(this, Tok::Name);
                (*property).key = Self::parse_property_key(this, &raw mut computed, false);
                if (*property).key.is_null() {
                    return std::ptr::null_mut::<Expression>();
                }
                (*property).computed = computed;
                if Self::eat(this, Tok::Colon) {
                    (*property).value = Self::parse_binding_element(this);
                    if (*property).value.is_null() {
                        return std::ptr::null_mut::<Expression>();
                    }
                } else {
                    if !key_is_plain_name || computed {
                        Self::fail_unexpected(this);
                        return std::ptr::null_mut::<Expression>();
                    }
                    let key = Node::cast::<Identifier>((*property).key as *mut Node);
                    if Self::is_reserved_word_in_context(this, (*key).name) {
                        {
                            rt::temp!(t, basic_string<i8>);
                            <basic_string<i8>>::construct_with_s(
                                t.p(),
                                c"Unexpected reserved word".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            Self::fail(this, t.live(), (*key).base.base.start);
                        }
                        return std::ptr::null_mut::<Expression>();
                    }
                    (*property).shorthand = true;
                    let value = Self::make::<Identifier>(this, (*key).base.base.start);
                    (*value).name = (*key).name;
                    (*value).base.base.end = (*key).base.base.end;
                    if Self::check(this, Tok::Assign) {
                        Self::advance(this);
                        let with_default = Self::make::<AssignmentPattern>(this, (*key).base.base.start);
                        (*with_default).left = value as *mut Expression;
                        (*with_default).right = Self::parse_assignment(this, false);
                        if (*with_default).right.is_null() {
                            return std::ptr::null_mut::<Expression>();
                        }
                        (*property).value = Self::finish::<AssignmentPattern>(this, with_default) as *mut Expression;
                    } else {
                        (*property).value = value as *mut Expression;
                    }
                }
                VectorNodePtrAllocator::push_back_move_move(
                    &raw mut (*pattern).properties,
                    Self::finish::<Property>(this, property) as *mut Node,
                );
                if !Self::check(this, Tok::RightBrace) && !Self::expect(this, Tok::Comma) {
                    return std::ptr::null_mut::<Expression>();
                }
            }
            if !Self::expect(this, Tok::RightBrace) {
                return std::ptr::null_mut::<Expression>();
            }
            return Self::finish::<ObjectPattern>(this, pattern) as *mut Expression;
        }
        Self::parse_binding_identifier(this) as *mut Expression
    }

    /// pattern with optional default
    pub unsafe fn parse_binding_element(this: *mut Self) -> *mut Expression {
        let start = Self::start_pos(this);
        let target = Self::parse_binding_pattern(this);
        if target.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        if !Self::check(this, Tok::Assign) {
            return target;
        }
        Self::advance(this);
        let pattern = Self::make::<AssignmentPattern>(this, start);
        (*pattern).left = target;
        (*pattern).right = Self::parse_assignment(this, false);
        if (*pattern).right.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        Self::finish::<AssignmentPattern>(this, pattern) as *mut Expression
    }

    pub unsafe fn parse_parenthesized(this: *mut Self) -> *mut Expression {
        let start = Self::start_pos(this);
        Self::advance(this); // (
        rt::scoped!(VectorExpressionPtrAllocator, items = VectorExpressionPtrAllocator::new());
        let mut has_rest = false;
        let mut trailing_comma = false;
        let mut trailing_comma_pos: i32 = -1;
        while !Self::check(this, Tok::RightParen) {
            if Self::has_error(this) {
                return std::ptr::null_mut::<Expression>();
            }
            if Self::check(this, Tok::Ellipsis) {
                let spread = Self::make::<SpreadElement>(this, Self::start_pos(this));
                Self::advance(this);
                (*spread).argument = Self::parse_binding_pattern(this);
                if (*spread).argument.is_null() {
                    return std::ptr::null_mut::<Expression>();
                }
                VectorExpressionPtrAllocator::push_back_move_move(
                    &raw mut items,
                    Self::finish::<SpreadElement>(this, spread) as *mut Expression,
                );
                has_rest = true;
                if !Self::check(this, Tok::RightParen) {
                    Self::fail_unexpected(this);
                    return std::ptr::null_mut::<Expression>();
                }
                break;
            }
            let item = Self::parse_assignment(this, false);
            if item.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            VectorExpressionPtrAllocator::push_back(&raw mut items, item);
            if Self::check(this, Tok::RightParen) {
                break;
            }
            trailing_comma_pos = Self::start_pos(this);
            if !Self::expect(this, Tok::Comma) {
                return std::ptr::null_mut::<Expression>();
            }
            trailing_comma = Self::check(this, Tok::RightParen);
        }
        if !Self::expect(this, Tok::RightParen) {
            return std::ptr::null_mut::<Expression>();
        }
        if Self::check(this, Tok::Arrow) && !(*Self::cur(this)).newline_before {
            Self::advance(this); // =>
            return Self::parse_arrow_from_params(
                this,
                &mut rt::scoped(VectorExpressionPtrAllocator::new_move(&raw mut items)).0,
                start,
                false,
            );
        }
        if VectorExpressionPtrAllocator::empty(&raw const items) || has_rest || trailing_comma {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(t.p(), c"Unexpected token".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::fail(
                    this,
                    t.live(),
                    if has_rest || VectorExpressionPtrAllocator::empty(&raw const items) {
                        Self::prev_end(this)
                    } else {
                        trailing_comma_pos
                    },
                );
            }
            return std::ptr::null_mut::<Expression>();
        }
        if VectorExpressionPtrAllocator::size(&raw const items) == 1 {
            return *VectorExpressionPtrAllocator::index(&raw mut items, 0);
        }
        let sequence = Self::make_2::<SequenceExpression>(
            this,
            (**VectorExpressionPtrAllocator::index(&raw mut items, 0)).base.start,
        );
        VectorExpressionPtrAllocator::assign_move(&raw mut (*sequence).expressions, &raw mut items);
        (*sequence).base.base.end = (**VectorExpressionPtrAllocator::back(&raw mut (*sequence).expressions)).base.end;
        sequence as *mut Expression
    }

    pub unsafe fn parse_array_literal(this: *mut Self) -> *mut Expression {
        let array = Self::make_2::<ArrayExpression>(this, Self::start_pos(this));
        Self::advance(this); // [
        while !Self::check(this, Tok::RightBracket) {
            if Self::has_error(this) {
                return std::ptr::null_mut::<Expression>();
            }
            if Self::check(this, Tok::Comma) {
                Self::advance(this);
                VectorExpressionPtrAllocator::push_back_move_move(
                    &raw mut (*array).elements,
                    std::ptr::null_mut::<Expression>(),
                );
                continue;
            }
            let element = Self::parse_spread_or_assignment(this);
            if element.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            VectorExpressionPtrAllocator::push_back(&raw mut (*array).elements, element);
            if !Self::check(this, Tok::RightBracket) && !Self::expect(this, Tok::Comma) {
                return std::ptr::null_mut::<Expression>();
            }
        }
        Self::advance(this); // ]
        Self::finish::<ArrayExpression>(this, array) as *mut Expression
    }

    pub unsafe fn parse_object_literal(this: *mut Self) -> *mut Expression {
        let object = Self::make_2::<ObjectExpression>(this, Self::start_pos(this));
        Self::advance(this); // {
        while !Self::check(this, Tok::RightBrace) {
            if Self::has_error(this) {
                return std::ptr::null_mut::<Expression>();
            }
            let property = Self::parse_object_property(this);
            if property.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            VectorNodePtrAllocator::push_back(&raw mut (*object).properties, property);
            if !Self::check(this, Tok::RightBrace) && !Self::expect(this, Tok::Comma) {
                return std::ptr::null_mut::<Expression>();
            }
        }
        Self::advance(this); // }
        Self::finish::<ObjectExpression>(this, object) as *mut Expression
    }

    pub unsafe fn parse_object_property(this: *mut Self) -> *mut Node {
        let start = Self::start_pos(this);
        if Self::check(this, Tok::Ellipsis) {
            let spread = Self::make::<SpreadElement>(this, start);
            Self::advance(this);
            (*spread).argument = Self::parse_assignment(this, false);
            if (*spread).argument.is_null() {
                return std::ptr::null_mut::<Node>();
            }
            return Self::finish::<SpreadElement>(this, spread) as *mut Node;
        }
        let property = Self::make::<Property>(this, start);
        let mut is_async = false;
        let mut is_generator = false;
        if Self::check_name(
            this,
            basic_string_view::<i8, CharTraitsI8> { __data: c"get".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ) || Self::check_name(
            this,
            basic_string_view::<i8, CharTraitsI8> { __data: c"set".as_ptr(), __size: 3, _of: std::marker::PhantomData },
        ) || Self::check_name(
            this,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"async".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        ) {
            rt::object!(Token, next = Self::peek_next(this));
            let is_modifier =
                !(matches!((*next).type_, Tok::Comma | Tok::Colon | Tok::LeftParen | Tok::RightBrace | Tok::Assign)
                    || (eq_str(&raw const (*Self::cur(this)).value, c"async".as_ptr()) && (*next).newline_before));
            if is_modifier {
                if eq_str(&raw const (*Self::cur(this)).value, c"get".as_ptr()) {
                    (*property).property_kind = PropertyKind::Get;
                } else if eq_str(&raw const (*Self::cur(this)).value, c"set".as_ptr()) {
                    (*property).property_kind = PropertyKind::Set;
                } else {
                    is_async = true;
                }
                Self::advance(this);
            }
        }
        if Self::check(this, Tok::Mul) {
            is_generator = true;
            Self::advance(this);
        }
        let mut computed = false;
        let key_is_plain_name = Self::check(this, Tok::Name);
        let key_start = Self::start_pos(this);
        (*property).key = Self::parse_property_key(this, &raw mut computed, false);
        if (*property).key.is_null() {
            return std::ptr::null_mut::<Node>();
        }
        (*property).computed = computed;
        let is_accessor = !matches!((*property).property_kind, PropertyKind::Init);
        if Self::check(this, Tok::LeftParen) || is_accessor || is_async || is_generator {
            let fn_ = Self::make_2::<FunctionExpression>(this, key_start);
            (*fn_).base_function_data.is_async = is_async;
            (*fn_).base_function_data.is_generator = is_generator;
            if !Self::parse_function_rest(
                this,
                if fn_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*fn_).base_function_data },
                key_start,
                true,
                matches!((*property).property_kind, PropertyKind::Get),
                matches!((*property).property_kind, PropertyKind::Set),
                false,
            ) {
                return std::ptr::null_mut::<Node>();
            }
            (*property).value = Self::finish::<FunctionExpression>(this, fn_) as *mut Expression;
            (*property).method = !is_accessor;
            return Self::finish::<Property>(this, property) as *mut Node;
        }
        if Self::eat(this, Tok::Colon) {
            (*property).value = Self::parse_assignment(this, false);
            if (*property).value.is_null() {
                return std::ptr::null_mut::<Node>();
            }
            return Self::finish::<Property>(this, property) as *mut Node;
        }
        // Shorthand `{a}` or cover-initialized `{a = 1}` (only valid as a pattern).
        if !key_is_plain_name || computed {
            Self::fail_unexpected(this);
            return std::ptr::null_mut::<Node>();
        }
        let key = Node::cast::<Identifier>((*property).key as *mut Node);
        if Self::is_reserved_word_in_context(this, (*key).name) {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Unexpected reserved word".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::fail(this, t.live(), (*key).base.base.start);
            }
            return std::ptr::null_mut::<Node>();
        }
        (*property).shorthand = true;
        let value = Self::make::<Identifier>(this, (*key).base.base.start);
        (*value).name = (*key).name;
        (*value).base.base.end = (*key).base.base.end;
        if Self::check(this, Tok::Assign) {
            Self::advance(this);
            let with_default = Self::make::<AssignmentPattern>(this, (*key).base.base.start);
            (*with_default).left = value as *mut Expression;
            (*with_default).right = Self::parse_assignment(this, false);
            if (*with_default).right.is_null() {
                return std::ptr::null_mut::<Node>();
            }
            (*property).value = Self::finish::<AssignmentPattern>(this, with_default) as *mut Expression;
        } else {
            (*property).value = value as *mut Expression;
        }
        Self::finish::<Property>(this, property) as *mut Node
    }

    pub unsafe fn parse_template_literal(this: *mut Self, mut tagged: bool) -> *mut Expression {
        let mut literal = Self::make_2::<TemplateLiteral>(this, Self::start_pos(this));
        let add_quasi = ParseTemplateLiteralClosure { this_: this, tagged: &raw mut tagged, literal: &raw mut literal };
        rt::object!(token = Token::construct_copy(Self::cur(this)));
        if !ParseTemplateLiteralClosure::call(&raw const add_quasi, token) {
            return std::ptr::null_mut::<Expression>();
        }
        if matches!((*token).type_, Tok::NoSubstitutionTemplate) {
            Self::advance(this);
            return Self::finish::<TemplateLiteral>(this, literal) as *mut Expression;
        }
        Self::advance(this); // past the head
        loop {
            if Self::has_error(this) {
                return std::ptr::null_mut::<Expression>();
            }
            let expression = Self::parse_expression(this, false);
            if expression.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            VectorExpressionPtrAllocator::push_back(&raw mut (*literal).expressions, expression);
            if !Self::check(this, Tok::RightBrace) {
                Self::fail_unexpected(this);
                return std::ptr::null_mut::<Expression>();
            }
            if !Lexer::rescan_as_template_continuation(&raw mut (*this).lexer) {
                {
                    rt::temp!(t, basic_string<i8>);
                    if Lexer::has_error(&raw const (*this).lexer) {
                        <basic_string<i8>>::construct_copy(t.p(), Lexer::error(&raw const (*this).lexer));
                    } else {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Unterminated template".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                    }
                    Self::fail(this, t.live(), Self::start_pos(this));
                }
                return std::ptr::null_mut::<Expression>();
            }
            Token::assign(token, Self::cur(this));
            if !ParseTemplateLiteralClosure::call(&raw const add_quasi, token) {
                return std::ptr::null_mut::<Expression>();
            }
            Self::advance(this);
            if matches!((*token).type_, Tok::TemplateTail) {
                break;
            }
        }
        Self::finish::<TemplateLiteral>(this, literal) as *mut Expression
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ParseTemplateLiteralClosure {
    pub this_: *mut Parser,
    pub tagged: *mut bool,
    pub literal: *mut *mut TemplateLiteral,
}

impl ParseTemplateLiteralClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, token: *const Token) -> bool {
        let element = Parser::make_3::<TemplateElement>((*this).this_, (*token).start);
        let is_tail = matches!((*token).type_, Tok::NoSubstitutionTemplate | Tok::TemplateTail);
        // Strip the delimiters: a leading '`' or '}' and a trailing '`' or '${'.
        let raw_start = (*token).start.wrapping_add(1);
        let raw_end = (*token).end.wrapping_sub(if is_tail { 1 } else { 2 });
        (*element).raw = Parser::slice((*this).this_, raw_start, raw_end);
        <basic_string<i8>>::assign_str_str_2(&raw mut (*element).cooked, &raw const (*token).value);
        (*element).cooked_valid = (*token).cooked_valid;
        (*element).tail = is_tail;
        if !*(*this).tagged && !(*token).cooked_valid {
            {
                rt::temp!(t, basic_string<i8>);
                Parser::fail(
                    (*this).this_,
                    {
                        <basic_string<i8>>::construct_with_s(
                            t.p(),
                            c"Invalid escape sequence in template".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t.live()
                    },
                    (*token).start,
                );
            }
            return false;
        }
        (*element).base.end = (*token).end;
        VectorTemplateElement::push_back(&raw mut (**(*this).literal).quasis, element);
        true
    }
}

impl Parser {
    pub unsafe fn parse_function_expression(this: *mut Self, start: i32, is_async: bool) -> *mut Expression {
        let fn_ = Self::make_2::<FunctionExpression>(this, start);
        (*fn_).base_function_data.is_async = is_async;
        Self::advance(this); // function
        (*fn_).base_function_data.is_generator = Self::eat(this, Tok::Mul);
        if !Self::check(this, Tok::LeftParen) {
            // The name of a function expression is bound inside the function, so
            // yield/await keyword-ness follows the function's own kind.
            VectorFunctionState::push_back(&raw mut (*this).function_stack, (*this).function_state);
            (*this).function_state.is_async = is_async;
            (*this).function_state.is_generator = (*fn_).base_function_data.is_generator;
            (*this).function_state.in_static_block = false;
            (*fn_).base_function_data.name = Self::parse_binding_identifier(this);
            (*this).function_state = *VectorFunctionState::back(&raw mut (*this).function_stack);
            VectorFunctionState::pop_back(&raw mut (*this).function_stack);
            if (*fn_).base_function_data.name.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
        }
        if !Self::parse_function_rest(
            this,
            if fn_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*fn_).base_function_data },
            start,
            false,
            false,
            false,
            false,
        ) {
            return std::ptr::null_mut::<Expression>();
        }
        Self::finish::<FunctionExpression>(this, fn_) as *mut Expression
    }

    // ---------------------------------------------------------------------------
    // Cover grammar

    pub unsafe fn is_valid_simple_assignment_target(this: *const Self, expression: *mut Expression) -> bool {
        match (*expression).base.kind {
            // Web compat: V8 accepts `f() = 1`, `f() += 1`, `f()++` and
            // `for (f() in o)` in any mode and throws a reference_error at runtime.
            NodeKind::Identifier | NodeKind::MemberExpression | NodeKind::CallExpression => true,
            _ => false,
        }
    }

    /// Cover grammar: reinterprets an expression as an assignment/binding
    /// pattern. Returns nullptr (with an error) if that is not possible.
    pub unsafe fn to_pattern(this: *mut Self, expression: *mut Expression, binding: bool) -> *mut Expression {
        let _guard = rt::scoped(DepthGuard::new(&raw mut (*this).depth));
        if (*this).depth > MAX_DEPTH {
            {
                rt::temp!(t, basic_string<i8>);
                <basic_string<i8>>::construct_with_s(
                    t.p(),
                    c"Maximum nesting depth exceeded".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::fail(this, t.live(), (*expression).base.start);
            }
            return std::ptr::null_mut::<Expression>();
        }
        match (*expression).base.kind {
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
                let object = Node::cast::<ObjectExpression>(expression as *mut Node);
                let pattern = Self::make_2::<ObjectPattern>(this, (*object).base.base.start);
                (*pattern).base.base.end = (*object).base.base.end;
                let mut i: usize = 0;
                while i < VectorNodePtrAllocator::size(&raw const (*object).properties) {
                    'next: {
                        let entry = *VectorNodePtrAllocator::index(&raw mut (*object).properties, i);
                        let spread = Node::as_::<SpreadElement, { SpreadElement::KIND as u8 }>(entry);
                        if !spread.is_null() {
                            if i + 1 != VectorNodePtrAllocator::size(&raw const (*object).properties) {
                                {
                                    rt::temp!(t, basic_string<i8>);
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"Rest element must be last element".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    Self::fail(this, t.live(), (*spread).base.base.start);
                                }
                                return std::ptr::null_mut::<Expression>();
                            }
                            let rest = Self::make::<RestElement>(this, (*spread).base.base.start);
                            (*rest).base.base.end = (*spread).base.base.end;
                            (*rest).argument = Self::to_pattern(this, (*spread).argument, binding);
                            if (*rest).argument.is_null() {
                                return std::ptr::null_mut::<Expression>();
                            }
                            VectorNodePtrAllocator::push_back_move_move(
                                &raw mut (*pattern).properties,
                                &raw mut (*rest).base.base,
                            );
                            break 'next;
                        }
                        let property = Node::cast::<Property>(entry);
                        if (*property).method || !matches!((*property).property_kind, PropertyKind::Init) {
                            {
                                rt::temp!(t, basic_string<i8>);
                                <basic_string<i8>>::construct_with_s(
                                    t.p(),
                                    c"Invalid destructuring assignment target".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                Self::fail(this, t.live(), (*property).base.start);
                            }
                            return std::ptr::null_mut::<Expression>();
                        }
                        (*property).value = Self::to_pattern(this, (*property).value, binding);
                        if (*property).value.is_null() {
                            return std::ptr::null_mut::<Expression>();
                        }
                        VectorNodePtrAllocator::push_back_move_move(
                            &raw mut (*pattern).properties,
                            property as *mut Node,
                        );
                    }
                    i += 1;
                }
                return pattern as *mut Expression;
            }
            NodeKind::ArrayExpression => {
                let array = Node::cast::<ArrayExpression>(expression as *mut Node);
                let pattern = Self::make_2::<ArrayPattern>(this, (*array).base.base.start);
                (*pattern).base.base.end = (*array).base.base.end;
                let mut i: usize = 0;
                while i < VectorExpressionPtrAllocator::size(&raw const (*array).elements) {
                    'next: {
                        let element = *VectorExpressionPtrAllocator::index(&raw mut (*array).elements, i);
                        if element.is_null() {
                            VectorExpressionPtrAllocator::push_back_move_move(
                                &raw mut (*pattern).elements,
                                std::ptr::null_mut::<Expression>(),
                            );
                            break 'next;
                        }
                        let spread = Node::as_::<SpreadElement, { SpreadElement::KIND as u8 }>(element as *mut Node);
                        if !spread.is_null() {
                            if i + 1 != VectorExpressionPtrAllocator::size(&raw const (*array).elements) {
                                {
                                    rt::temp!(t, basic_string<i8>);
                                    <basic_string<i8>>::construct_with_s(
                                        t.p(),
                                        c"Rest element must be last element".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    Self::fail(this, t.live(), (*spread).base.base.start);
                                }
                                return std::ptr::null_mut::<Expression>();
                            }
                            let rest = Self::make::<RestElement>(this, (*spread).base.base.start);
                            (*rest).base.base.end = (*spread).base.base.end;
                            (*rest).argument = Self::to_pattern(this, (*spread).argument, binding);
                            if (*rest).argument.is_null() {
                                return std::ptr::null_mut::<Expression>();
                            }
                            VectorExpressionPtrAllocator::push_back_move_move(
                                &raw mut (*pattern).elements,
                                rest as *mut Expression,
                            );
                            break 'next;
                        }
                        let converted = Self::to_pattern(this, element, binding);
                        if converted.is_null() {
                            return std::ptr::null_mut::<Expression>();
                        }
                        VectorExpressionPtrAllocator::push_back(&raw mut (*pattern).elements, converted);
                    }
                    i += 1;
                }
                return pattern as *mut Expression;
            }
            NodeKind::AssignmentExpression => 'switch: {
                let assignment = Node::cast::<AssignmentExpression>(expression as *mut Node);
                if !matches!((*assignment).op, AssignOp::Assign) {
                    break 'switch;
                }
                let pattern = Self::make::<AssignmentPattern>(this, (*assignment).base.base.start);
                (*pattern).base.base.end = (*assignment).base.base.end;
                (*pattern).left = Self::to_pattern(this, (*assignment).left, binding);
                if (*pattern).left.is_null() {
                    return std::ptr::null_mut::<Expression>();
                }
                (*pattern).right = (*assignment).right;
                return pattern as *mut Expression;
            }
            _ => {}
        }
        {
            rt::temp!(t, basic_string<i8>);
            <basic_string<i8>>::construct_with_s(
                t.p(),
                if binding {
                    c"Invalid destructuring assignment target".as_ptr()
                } else {
                    c"Invalid left-hand side in assignment".as_ptr()
                },
                rt::zeroed!(allocator<i8>),
            );
            Self::fail(this, t.live(), (*expression).base.start);
        }
        std::ptr::null_mut::<Expression>()
    }
}

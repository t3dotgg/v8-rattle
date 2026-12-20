// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/parser.cc, experimental/redline/fast/parser.h

use crate::experimental::redline::base::log::StringPrintf;
use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrayPattern, ArrowFunctionExpression, AssignOp, AssignmentExpression, AssignmentPattern,
    AwaitExpression, BigIntLiteral, BinaryExpression, BinaryOp, BlockStatement, BooleanLiteral, BreakStatement,
    CallExpression, CatchClause, ChainExpression, ClassBody, ClassData, ClassDeclaration, ClassExpression,
    ConditionalExpression, ContinueStatement, DebuggerStatement, DoWhileStatement, EmptyStatement, Expression,
    ExpressionStatement, ForInStatement, ForOfStatement, ForStatement, FunctionData, FunctionDeclaration,
    FunctionExpression, Identifier, IfStatement, ImportExpression, LabeledStatement, LogicalExpression, LogicalOp,
    MemberExpression, MetaProperty, MethodDefinition, NativeCallExpression, NewExpression, Node, NullLiteral,
    NumericLiteral, ObjectExpression, ObjectPattern, PrivateIdentifier, Program, Property, PropertyDefinition,
    RegExpLiteral, RestElement, ReturnStatement, SequenceExpression, SpreadElement, Statement, StaticBlock,
    StringLiteral, Super, SwitchCase, SwitchStatement, TaggedTemplateExpression, TemplateElement, TemplateLiteral,
    ThisExpression, ThrowStatement, TryStatement, UnaryExpression, UnaryOp, UpdateExpression, VariableDeclaration,
    VariableDeclarator, VariableKind, WhileStatement, WithStatement, YieldExpression, assign_op, binary_op, logical_op,
    meta_property_kind, method_kind, node_kind, property_kind, unary_op, update_op, variable_kind,
};
use crate::experimental::redline::fast::lexer::{IsKeyword, Lexer, Lexer_State, Tok, Token, tok};
use crate::experimental::redline::fast::tree::Tree;
use crate::lib::__memory::allocator::allocator;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_Tree};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{
    __Cr_vector_Expression_ptr_1a37f, __Cr_vector_Node_ptr_bfb49, __Cr_vector_Statement_ptr_35b77,
    vector_FunctionState, vector_SwitchCase_ptr, vector_TemplateElement_ptr, vector_VariableDeclarator_ptr,
};
use crate::lib::initializer_list::initializer_list;
use crate::lib::string::{
    basic_string, op_add_i8_char_traits_i8_allocator_i8, op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753,
    op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734, op_eq_i8_char_traits_i8_allocator_i8,
};
use crate::lib::string_view::{basic_string_view, op_eq_i8_char_traits_i8_1};

pub const kMaxDepth: i32 = 1200;

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DepthGuard {
    pub depth_: *mut i32,
}

impl rt::Destroy for DepthGuard {
    #[inline(always)]
    unsafe fn destroy(this: *mut DepthGuard) { DepthGuard::dtor(this) }
}

impl DepthGuard {
    #[inline]
    pub unsafe fn new(depth: *mut i32) -> Self {
        let this = Self { depth_: depth };
        *this.depth_ = (*this.depth_).wrapping_add(1);
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { *(*this).depth_ = (*(*this).depth_).wrapping_sub(1); }
}

pub unsafe fn IsStrictReservedWord(name: basic_string_view<i8, char_traits_i8>) -> bool {
    op_eq_i8_char_traits_i8_1(
        name,
        basic_string_view::<i8, char_traits_i8> { __data_: c"let".as_ptr(), __size_: 3, _of: std::marker::PhantomData },
    ) || op_eq_i8_char_traits_i8_1(
        name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"static".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    ) || op_eq_i8_char_traits_i8_1(
        name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"implements".as_ptr(),
            __size_: 10,
            _of: std::marker::PhantomData,
        },
    ) || op_eq_i8_char_traits_i8_1(
        name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"interface".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
    ) || op_eq_i8_char_traits_i8_1(
        name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"package".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    ) || op_eq_i8_char_traits_i8_1(
        name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"private".as_ptr(),
            __size_: 7,
            _of: std::marker::PhantomData,
        },
    ) || op_eq_i8_char_traits_i8_1(
        name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"protected".as_ptr(),
            __size_: 9,
            _of: std::marker::PhantomData,
        },
    ) || op_eq_i8_char_traits_i8_1(
        name,
        basic_string_view::<i8, char_traits_i8> {
            __data_: c"public".as_ptr(),
            __size_: 6,
            _of: std::marker::PhantomData,
        },
    )
}

pub unsafe fn BinaryPrecedenceOfToken(
    tok: Tok,
    no_in: bool,
    bin_op: *mut BinaryOp,
    log_op: *mut LogicalOp,
    is_logical: *mut bool,
) -> i32 {
    *is_logical = false;
    match tok {
        tok::kNullish => {
            *is_logical = true;
            *log_op = logical_op::kNullish;
            1
        }
        tok::kOr => {
            *is_logical = true;
            *log_op = logical_op::kOr;
            2
        }
        tok::kAnd => {
            *is_logical = true;
            *log_op = logical_op::kAnd;
            3
        }
        tok::kBitOr => {
            *bin_op = binary_op::kBitOr;
            4
        }
        tok::kBitXor => {
            *bin_op = binary_op::kBitXor;
            5
        }
        tok::kBitAnd => {
            *bin_op = binary_op::kBitAnd;
            6
        }
        tok::kEq => {
            *bin_op = binary_op::kEq;
            7
        }
        tok::kNotEq => {
            *bin_op = binary_op::kNotEq;
            7
        }
        tok::kStrictEq => {
            *bin_op = binary_op::kStrictEq;
            7
        }
        tok::kStrictNotEq => {
            *bin_op = binary_op::kStrictNotEq;
            7
        }
        tok::kLessThan => {
            *bin_op = binary_op::kLessThan;
            8
        }
        tok::kLessThanEq => {
            *bin_op = binary_op::kLessThanEq;
            8
        }
        tok::kGreaterThan => {
            *bin_op = binary_op::kGreaterThan;
            8
        }
        tok::kGreaterThanEq => {
            *bin_op = binary_op::kGreaterThanEq;
            8
        }
        tok::kInstanceof => {
            *bin_op = binary_op::kInstanceof;
            8
        }
        tok::kIn => {
            if no_in {
                return 0;
            }
            *bin_op = binary_op::kIn;
            8
        }
        tok::kShl => {
            *bin_op = binary_op::kShiftLeft;
            9
        }
        tok::kSar => {
            *bin_op = binary_op::kShiftRight;
            9
        }
        tok::kShr => {
            *bin_op = binary_op::kShiftRightLogical;
            9
        }
        tok::kAdd => {
            *bin_op = binary_op::kAdd;
            10
        }
        tok::kSub => {
            *bin_op = binary_op::kSub;
            10
        }
        tok::kMul => {
            *bin_op = binary_op::kMul;
            11
        }
        tok::kDiv => {
            *bin_op = binary_op::kDiv;
            11
        }
        tok::kMod => {
            *bin_op = binary_op::kMod;
            11
        }
        tok::kExp => {
            *bin_op = binary_op::kExp;
            12
        }
        _ => 0,
    }
}

pub unsafe fn AssignOpOfToken(tok: Tok, op: *mut AssignOp) -> bool {
    match tok {
        tok::kAssign => {
            *op = assign_op::kAssign;
            true
        }
        tok::kAssignAdd => {
            *op = assign_op::kAddAssign;
            true
        }
        tok::kAssignSub => {
            *op = assign_op::kSubAssign;
            true
        }
        tok::kAssignMul => {
            *op = assign_op::kMulAssign;
            true
        }
        tok::kAssignDiv => {
            *op = assign_op::kDivAssign;
            true
        }
        tok::kAssignMod => {
            *op = assign_op::kModAssign;
            true
        }
        tok::kAssignExp => {
            *op = assign_op::kExpAssign;
            true
        }
        tok::kAssignShl => {
            *op = assign_op::kShiftLeftAssign;
            true
        }
        tok::kAssignSar => {
            *op = assign_op::kShiftRightAssign;
            true
        }
        tok::kAssignShr => {
            *op = assign_op::kShiftRightLogicalAssign;
            true
        }
        tok::kAssignBitAnd => {
            *op = assign_op::kBitAndAssign;
            true
        }
        tok::kAssignBitOr => {
            *op = assign_op::kBitOrAssign;
            true
        }
        tok::kAssignBitXor => {
            *op = assign_op::kBitXorAssign;
            true
        }
        tok::kAssignAnd => {
            *op = assign_op::kAndAssign;
            true
        }
        tok::kAssignOr => {
            *op = assign_op::kOrAssign;
            true
        }
        tok::kAssignNullish => {
            *op = assign_op::kNullishAssign;
            true
        }
        _ => false,
    }
}

// ---------------------------------------------------------------------------
// ParseError

/// Computes line/column for a byte offset.
pub unsafe fn ComputeLineColumn(
    source: basic_string_view<i8, char_traits_i8>,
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
        if *source.op_index(i) as u8 == b'\n' {
            *line = (*line).wrapping_add(1);
            *column = 1;
        } else {
            *column = (*column).wrapping_add(1);
        }
    }
}

impl ParseError {
    pub unsafe fn ToString(ret: *mut basic_string<i8>, this: *const Self) {
        StringPrintf(
            ret,
            c"%d:%d: %s".as_ptr(),
            rt::va!(
                (*this).line,
                (*this).column,
                <basic_string<i8>>::__Cr_c_str_const_e0295(&raw const (*this).message)
            ),
        );
    }
}

impl Parser {
    // ---------------------------------------------------------------------------
    // Entry points

    /// Parses a script. Returns nullptr and fills `error` on failure.
    pub unsafe fn ParseScript(
        source: basic_string_view<i8, char_traits_i8>,
        options: *const ParseOptions,
        error: *mut ParseError,
    ) -> unique_ptr_Tree {
        let mut tree = make_unique_T_712::<Tree>(Tree::new());
        let _tree = rt::guard(&raw mut tree);
        Tree::SetSource(tree.op_arrow(), source);
        rt::local!(parser, Self);
        Self::ctor(parser, tree.get(), Tree::source(tree.op_arrow()), options);
        let _parser = rt::guard(parser);
        let program = Self::ParseProgram(parser);
        if program.is_null() || Self::has_error(parser) {
            if !error.is_null() {
                ParseError::op_assign(error, &raw const (*parser).error_);
            }
            return unique_ptr_Tree::new_mutrtcvoid(std::ptr::null_mut::<rt::c_void>());
        }
        Tree::set_root(tree.op_arrow(), program);
        unique_ptr_Tree::new(&raw mut tree)
    }

    /// Parses a single expression (for the shell). Returns nullptr on failure.
    pub unsafe fn ParseExpressionInto(
        tree: *mut Tree,
        source: basic_string_view<i8, char_traits_i8>,
        options: *const ParseOptions,
        error: *mut ParseError,
    ) -> *mut Expression {
        let interned = Tree::Intern(tree, source);
        rt::local!(parser, Self);
        Self::ctor(parser, tree, interned, options);
        let _parser = rt::guard(parser);
        Self::Advance(parser);
        let expression = Self::ParseExpression(parser, false);
        if !expression.is_null() && !Self::has_error(parser) && !Self::Check(parser, tok::kEOF) {
            Self::FailUnexpected(parser);
        }
        if expression.is_null() || Self::has_error(parser) {
            if !error.is_null() {
                ParseError::op_assign(error, &raw const (*parser).error_);
            }
            return std::ptr::null_mut::<Expression>();
        }
        expression
    }

    pub unsafe fn ctor(
        this: *mut Self,
        tree: *mut Tree,
        source: basic_string_view<i8, char_traits_i8>,
        options: *const ParseOptions,
    ) {
        (*this).tree_ = tree;
        (*this).source_ = source;
        (*this).options_ = *options;
        Lexer::ctor(&raw mut (*this).lexer_, source);
        (*this).prev_token_end_ = 0;
        (*this).failed_ = false;
        ParseError::ctor(&raw mut (*this).error_);
        (*this).function_state_ = Parser_FunctionState::new();
        (*this).function_stack_ = vector_FunctionState::new();
        (*this).depth_ = 0;
        (*this).function_state_.strict = (*options).strict;
    }

    // ---------------------------------------------------------------------------
    // Token helpers

    pub unsafe fn Advance(this: *mut Self) {
        (*this).prev_token_end_ = (*Self::cur(this)).end;
        Lexer::Next(&raw mut (*this).lexer_);
        if Lexer::has_error(&raw const (*this).lexer_) && !(*this).failed_ {
            Self::Fail(this, Lexer::error(&raw const (*this).lexer_), Lexer::error_pos(&raw const (*this).lexer_));
        }
    }

    pub unsafe fn Eat(this: *mut Self, type_: Tok) -> bool {
        if !Self::Check(this, type_) {
            return false;
        }
        Self::Advance(this);
        true
    }

    pub unsafe fn EatName(this: *mut Self, name: basic_string_view<i8, char_traits_i8>) -> bool {
        if !Self::CheckName(this, name) {
            return false;
        }
        Self::Advance(this);
        true
    }

    pub unsafe fn Expect(this: *mut Self, type_: Tok) -> bool {
        if Self::Check(this, type_) {
            Self::Advance(this);
            return true;
        }
        Self::FailUnexpected(this)
    }

    pub unsafe fn ExpectName(this: *mut Self, name: basic_string_view<i8, char_traits_i8>) -> bool {
        if Self::CheckName(this, name) {
            Self::Advance(this);
            return true;
        }
        Self::FailUnexpected(this)
    }

    pub unsafe fn CanInsertSemicolon(this: *const Self) -> bool {
        Self::Check(this, tok::kEOF) || Self::Check(this, tok::kRightBrace) || (*Self::cur(this)).newline_before
    }

    pub unsafe fn ConsumeSemicolon(this: *mut Self) -> bool {
        if Self::Eat(this, tok::kSemicolon) {
            return true;
        }
        if Self::CanInsertSemicolon(this) {
            return true;
        }
        Self::FailUnexpected(this)
    }

    /// Looks at the token after the current one without consuming anything.
    pub unsafe fn PeekNext(ret: *mut Token, this: *mut Self) {
        let mut state = rt::room!(Lexer_State);
        Lexer::Save(&raw mut state, &raw const (*this).lexer_);
        let _state = rt::guard(&raw mut state);
        Token::ctor_Token_ref(ret, Lexer::Next(&raw mut (*this).lexer_));
        let _next = rt::guard(ret);
        Lexer::Restore(&raw mut (*this).lexer_, &raw const state);
        core::mem::forget(_next);
    }

    pub unsafe fn PeekNext2(ret: *mut Token, this: *mut Self) {
        let mut state = rt::room!(Lexer_State);
        Lexer::Save(&raw mut state, &raw const (*this).lexer_);
        let _state = rt::guard(&raw mut state);
        Lexer::Next(&raw mut (*this).lexer_);
        Token::ctor_Token_ref(ret, Lexer::Next(&raw mut (*this).lexer_));
        let _next2 = rt::guard(ret);
        Lexer::Restore(&raw mut (*this).lexer_, &raw const state);
        core::mem::forget(_next2);
    }

    /// Errors.
    pub unsafe fn Fail(this: *mut Self, message: *const basic_string<i8>, position: i32) -> bool {
        if !(*this).failed_ {
            (*this).failed_ = true;
            <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).error_.message, message);
            (*this).error_.position = position;
            ComputeLineColumn((*this).source_, position, &raw mut (*this).error_.line, &raw mut (*this).error_.column);
        }
        false
    }

    pub unsafe fn FailUnexpected(this: *mut Self) -> bool {
        if (*this).failed_ {
            return false;
        }
        let token = Self::cur(this);
        rt::local!(message, basic_string<i8>);
        <basic_string<i8>>::ctor(message);
        let _message = rt::guard(message);
        match (*token).type_ {
            tok::kEOF => {
                <basic_string<i8>>::op_assign_i8_ptr(message, c"Unexpected end of input".as_ptr());
            }
            tok::kNumber | tok::kBigInt => {
                <basic_string<i8>>::op_assign_i8_ptr(message, c"Unexpected number".as_ptr());
            }
            tok::kString => {
                <basic_string<i8>>::op_assign_i8_ptr(message, c"Unexpected string".as_ptr());
            }
            tok::kTemplateHead | tok::kNoSubstitutionTemplate | tok::kTemplateMiddle | tok::kTemplateTail => {
                <basic_string<i8>>::op_assign_i8_ptr(message, c"Unexpected template string".as_ptr());
            }
            tok::kName => {
                rt::temp!(t_2, basic_string<i8>);
                rt::temp!(t_1, basic_string<i8>);
                if Self::IsReservedWordInContext(this, <basic_string<i8>>::to_string_view(&raw const (*token).value)) {
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"Unexpected reserved word".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                } else {
                    op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                        t_1.p(),
                        {
                            op_add_i8_char_traits_i8_allocator_i8(
                                t_2.p(),
                                c"Unexpected identifier '".as_ptr(),
                                &raw const (*token).value,
                            );
                            t_2.live()
                        },
                        c"'".as_ptr(),
                    );
                }
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(message, t_1.live());
            }
            tok::kIllegal => {
                <basic_string<i8>>::op_assign_i8_ptr(message, c"Invalid or unexpected token".as_ptr());
            }
            _ => {
                rt::temp!(t_5, basic_string<i8>);
                rt::temp!(t_6, basic_string<i8>);
                rt::temp!(t_4, basic_string<i8>);
                rt::temp!(t_3, basic_string<i8>);
                op_add_i8_char_traits_i8_allocator_i8_string_ref_i8_ptr_3753(
                    t_3.p(),
                    {
                        op_add_i8_char_traits_i8_allocator_i8_string_ref_string_ref_3734(
                            t_4.p(),
                            {
                                <basic_string<i8>>::ctor_0(
                                    t_5.p(),
                                    c"Unexpected token '".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_5.live()
                            },
                            {
                                <basic_string<i8>>::ctor_string_view_0(
                                    t_6.p(),
                                    Lexer::TokenText(&raw const (*this).lexer_, token),
                                    rt::zeroed!(allocator<i8>),
                                );
                                t_6.live()
                            },
                        );
                        t_4.live()
                    },
                    c"'".as_ptr(),
                );
                <basic_string<i8>>::__Cr_op_assign_string_ref_7549b(message, t_3.live());
            }
        }
        Self::Fail(this, message, (*token).start)
    }

    // ---------------------------------------------------------------------------
    // Identifier classification

    pub unsafe fn IsReservedWordInContext(this: *const Self, name: basic_string_view<i8, char_traits_i8>) -> bool {
        if op_eq_i8_char_traits_i8_1(
            name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"yield".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ) {
            return (*this).function_state_.strict || (*this).function_state_.is_generator;
        }
        if op_eq_i8_char_traits_i8_1(
            name,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"await".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ) {
            return (*this).function_state_.is_async || (*this).function_state_.in_static_block;
        }
        if (*this).function_state_.strict && IsStrictReservedWord(name) {
            return true;
        }
        false
    }

    /// Identifier classification.
    /// kName usable as a binding/reference
    pub unsafe fn IsIdentifierToken(this: *const Self) -> bool {
        if !Self::Check(this, tok::kName) {
            return false;
        }
        if (*Self::cur(this)).has_escape {
            // lenient
            return true;
        }
        !Self::IsReservedWordInContext(this, <basic_string<i8>>::to_string_view(&raw const (*Self::cur(this)).value))
    }

    pub unsafe fn TokenCanStartPropertyName(type_: Tok) -> bool {
        match type_ {
            tok::kName | tok::kPrivateName | tok::kString | tok::kNumber | tok::kBigInt | tok::kLeftBracket => true,
            _ => IsKeyword(type_),
        }
    }

    pub unsafe fn IsLetDeclarationStart(this: *mut Self) -> bool {
        // Current token is the name `let`.
        if (*this).function_state_.strict {
            return true;
        }
        rt::local!(next, Token);
        Self::PeekNext(next, this);
        let _next = rt::guard(next);
        if (*next).type_ == tok::kLeftBracket || (*next).type_ == tok::kLeftBrace {
            return true;
        }
        if (*next).type_ == tok::kName {
            // `let` followed by an identifier (on any line) is a declaration; `let`
            // followed by a keyword such as `in` or `instanceof` is an identifier.
            return true;
        }
        false
    }

    pub unsafe fn IsUsingDeclarationStart(this: *mut Self) -> bool {
        // Current token is the name `using`; a declaration if followed on the
        // same line by a binding identifier that is not `in`/`of`.
        rt::local!(next, Token);
        Self::PeekNext(next, this);
        let _next = rt::guard(next);
        if (*next).newline_before {
            return false;
        }
        if (*next).type_ != tok::kName {
            return false;
        }
        if op_eq_i8_char_traits_i8_allocator_i8(&raw const (*next).value, c"of".as_ptr()) && !(*next).has_escape {
            // `for (using of x)` iterates with the identifier `using`, but V8 (and
            // the spec) accept `using of = 1` as a declaration of `of` in C-style
            // for loops and plain statements, and `for (using of of x)` declares `of`.
            rt::local!(next2, Token);
            Self::PeekNext2(next2, this);
            let _next2 = rt::guard(next2);
            return (*next2).type_ == tok::kAssign
                || ((*next2).type_ == tok::kName
                    && !(*next2).has_escape
                    && op_eq_i8_char_traits_i8_allocator_i8(&raw const (*next2).value, c"of".as_ptr()));
        }
        true
    }

    pub unsafe fn TokenStartsExpression(this: *const Self) -> bool {
        match Self::peek_type(this) {
            tok::kName
            | tok::kPrivateName
            | tok::kNumber
            | tok::kBigInt
            | tok::kString
            | tok::kTemplateHead
            | tok::kNoSubstitutionTemplate
            | tok::kRegExp
            | tok::kLeftParen
            | tok::kLeftBracket
            | tok::kLeftBrace
            | tok::kAdd
            | tok::kSub
            | tok::kNot
            | tok::kBitNot
            | tok::kInc
            | tok::kDec
            | tok::kDiv
            | tok::kAssignDiv
            | tok::kThis
            | tok::kSuper
            | tok::kNew
            | tok::kFunction
            | tok::kClass
            | tok::kTypeof
            | tok::kVoid
            | tok::kDelete
            | tok::kNull
            | tok::kTrue
            | tok::kFalse
            | tok::kImport
            | tok::kMod => true,
            _ => false,
        }
    }

    // ---------------------------------------------------------------------------
    // Program and statements

    /// --- program & statements ---
    pub unsafe fn ParseProgram(this: *mut Self) -> *mut Program {
        let program = Self::New_Program(this, 0);
        Self::Advance(this);
        if Self::has_error(this) {
            return std::ptr::null_mut::<Program>();
        }
        let mut strict = (*this).function_state_.strict;
        if !Self::ParseDirectivePrologue(this, &raw mut (*program).body, &raw mut strict) {
            return std::ptr::null_mut::<Program>();
        }
        (*program).strict = strict;
        while !Self::Check(this, tok::kEOF) {
            if Self::has_error(this) {
                return std::ptr::null_mut::<Program>();
            }
            let statement = Self::ParseStatementListItem(this);
            if statement.is_null() {
                return std::ptr::null_mut::<Program>();
            }
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(&raw mut (*program).body, statement);
        }
        (*program).base.end = (*this).source_.size() as i32;
        program
    }

    /// Parses leading string-literal expression statements. Sets *strict when a
    /// "use strict" directive is found (and switches the parser to strict mode).
    pub unsafe fn ParseDirectivePrologue(
        this: *mut Self,
        body: *mut __Cr_vector_Statement_ptr_35b77,
        strict: *mut bool,
    ) -> bool {
        while Self::Check(this, tok::kString) {
            rt::local!(string_token, Token);
            Token::ctor_Token_ref(string_token, Self::cur(this));
            let _string_token = rt::guard(string_token);
            let start = Self::start_pos(this);
            let statement = Self::ParseStatementListItem(this);
            if statement.is_null() {
                return false;
            }
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(body, statement);
            let expression_statement =
                Node::As::<ExpressionStatement, { ExpressionStatement::kKind }>(statement as *mut Node);
            if expression_statement.is_null() {
                return true;
            }
            let literal =
                Node::As::<StringLiteral, { StringLiteral::kKind }>((*expression_statement).expression as *mut Node);
            if literal.is_null()
                || (*literal).base.base.start != start
                || (*literal).base.base.end != (*string_token).end
            {
                // e.g. "a" + b; or "a".length; -- not a directive
                return true;
            }
            (*expression_statement).is_directive = true;
            (*expression_statement).directive =
                Self::Slice(this, (*string_token).start.wrapping_add(1), (*string_token).end.wrapping_sub(1));
            if op_eq_i8_char_traits_i8_1(
                (*expression_statement).directive,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"use strict".as_ptr(),
                    __size_: 10,
                    _of: std::marker::PhantomData,
                },
            ) {
                *strict = true;
                (*this).function_state_.strict = true;
            }
        }
        true
    }

    pub unsafe fn ParseStatementListItem(this: *mut Self) -> *mut Statement { Self::ParseStatement(this, false) }

    /// `single_statement` is true for the body of if/loops/with/labels, where
    /// declarations are not allowed (`if (x) let y;` is `let` the identifier
    /// followed by an error, `if (x) const y = 1;` is a SyntaxError). Annex B
    /// allows plain function declarations there in sloppy mode.
    pub unsafe fn ParseStatement(this: *mut Self, single_statement: bool) -> *mut Statement {
        let _guard = rt::scoped(DepthGuard::new(&raw mut (*this).depth_));
        if (*this).depth_ > kMaxDepth {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"Maximum nesting depth exceeded".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::Fail(this, t_1.live(), Self::start_pos(this));
            }
            return std::ptr::null_mut::<Statement>();
        }
        if Self::has_error(this) {
            return std::ptr::null_mut::<Statement>();
        }
        let start = Self::start_pos(this);
        match Self::peek_type(this) {
            tok::kLeftBrace => Self::ParseBlock(this) as *mut Statement,
            tok::kSemicolon => {
                Self::Advance(this);
                Self::Finish_EmptyStatement(this, Self::New_EmptyStatement(this, start)) as *mut Statement
            }
            tok::kVar => Self::ParseVariableStatement(this, variable_kind::kVar, start),
            tok::kConst => {
                if single_statement {
                    {
                        rt::temp!(t_2, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_2.p(),
                            c"Lexical declaration cannot appear in a single-statement context".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        Self::Fail(this, t_2.live(), start);
                    }
                    return std::ptr::null_mut::<Statement>();
                }
                Self::ParseVariableStatement(this, variable_kind::kConst, start)
            }
            tok::kIf => Self::ParseIfStatement(this),
            tok::kFor => Self::ParseForStatement(this),
            tok::kWhile => Self::ParseWhileStatement(this),
            tok::kDo => Self::ParseDoWhileStatement(this),
            tok::kContinue => Self::ParseBreakContinue(this, false),
            tok::kBreak => Self::ParseBreakContinue(this, true),
            tok::kReturn => Self::ParseReturnStatement(this),
            tok::kWith => Self::ParseWithStatement(this),
            tok::kSwitch => Self::ParseSwitchStatement(this),
            tok::kThrow => Self::ParseThrowStatement(this),
            tok::kTry => Self::ParseTryStatement(this),
            tok::kDebugger => {
                Self::Advance(this);
                if !Self::ConsumeSemicolon(this) {
                    return std::ptr::null_mut::<Statement>();
                }
                Self::Finish_DebuggerStatement(this, Self::New_DebuggerStatement(this, start)) as *mut Statement
            }
            tok::kFunction => {
                if {
                    rt::temp!(t_3, Token);
                    single_statement
                        && ((*this).function_state_.strict
                            || (*{
                                Self::PeekNext(t_3.p(), this);
                                t_3.live()
                            })
                            .type_
                                == tok::kMul)
                } {
                    {
                        rt::temp!(t_4, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_4.p(),
                            c"Function declarations are not allowed in a single-statement context".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        Self::Fail(this, t_4.live(), start);
                    }
                    return std::ptr::null_mut::<Statement>();
                }
                Self::ParseFunctionDeclaration(this, start, false)
            }
            tok::kClass => {
                if single_statement {
                    {
                        rt::temp!(t_5, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_5.p(),
                            c"Class declaration cannot appear in a single-statement context".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        Self::Fail(this, t_5.live(), start);
                    }
                    return std::ptr::null_mut::<Statement>();
                }
                Self::ParseClassDeclaration(this)
            }
            tok::kImport => {
                rt::local!(next, Token);
                Self::PeekNext(next, this);
                let _next = rt::guard(next);
                if (*next).type_ == tok::kLeftParen || (*next).type_ == tok::kPeriod {
                    return Self::ParseExpressionOrLabeledStatement(this);
                }
                {
                    rt::temp!(t_6, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_6.p(),
                        c"Cannot use import statement outside a module".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::Fail(this, t_6.live(), start);
                }
                std::ptr::null_mut::<Statement>()
            }
            tok::kExport => {
                {
                    rt::temp!(t_7, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_7.p(),
                        c"Unexpected token 'export'".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::Fail(this, t_7.live(), start);
                }
                std::ptr::null_mut::<Statement>()
            }
            tok::kName => {
                if (*Self::cur(this)).has_escape {
                    return Self::ParseExpressionOrLabeledStatement(this);
                }
                let name = &raw const (*Self::cur(this)).value;
                if op_eq_i8_char_traits_i8_allocator_i8(name, c"let".as_ptr()) {
                    if single_statement {
                        // ExpressionStatement has a [lookahead != `let [`] restriction;
                        // any other `let` here is an identifier (and `let x` is an error
                        // reported when the `x` is not followed by a terminator).
                        if {
                            rt::temp!(t_8, Token);
                            Self::PeekNext(t_8.p(), this);
                            (*t_8.live()).type_ == tok::kLeftBracket
                        } {
                            {
                                rt::temp!(t_9, basic_string<i8>);
                                <basic_string<i8>>::ctor_0(
                                    t_9.p(),
                                    c"Lexical declaration cannot appear in a single-statement context".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                Self::Fail(this, t_9.live(), start);
                            }
                            return std::ptr::null_mut::<Statement>();
                        }
                    } else if Self::IsLetDeclarationStart(this) {
                        return Self::ParseVariableStatement(this, variable_kind::kLet, start);
                    }
                }
                if op_eq_i8_char_traits_i8_allocator_i8(name, c"async".as_ptr()) {
                    rt::local!(next, Token);
                    Self::PeekNext(next, this);
                    let _next_2 = rt::guard(next);
                    if (*next).type_ == tok::kFunction && !(*next).newline_before {
                        if single_statement {
                            {
                                rt::temp!(t_10, basic_string<i8>);
                                <basic_string<i8>>::ctor_0(
                                    t_10.p(),
                                    c"Async functions can only be declared at the top level or inside a block".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                Self::Fail(this, t_10.live(), start);
                            }
                            return std::ptr::null_mut::<Statement>();
                        }
                        Self::Advance(this);
                        return Self::ParseFunctionDeclaration(this, start, true);
                    }
                }
                if op_eq_i8_char_traits_i8_allocator_i8(name, c"using".as_ptr())
                    && !single_statement
                    && Self::IsUsingDeclarationStart(this)
                {
                    return Self::ParseVariableStatement(this, variable_kind::kUsing, start);
                }
                if op_eq_i8_char_traits_i8_allocator_i8(name, c"await".as_ptr())
                    && !single_statement
                    && (*this).function_state_.is_async
                {
                    rt::local!(next, Token);
                    Self::PeekNext(next, this);
                    let _next_3 = rt::guard(next);
                    if (*next).type_ == tok::kName
                        && !(*next).has_escape
                        && op_eq_i8_char_traits_i8_allocator_i8(&raw const (*next).value, c"using".as_ptr())
                        && !(*next).newline_before
                    {
                        rt::local!(next2, Token);
                        Self::PeekNext2(next2, this);
                        let _next2 = rt::guard(next2);
                        if (*next2).type_ == tok::kName && !(*next2).newline_before {
                            Self::Advance(this); // await
                            return Self::ParseVariableStatement(this, variable_kind::kAwaitUsing, start);
                        }
                    }
                }
                Self::ParseExpressionOrLabeledStatement(this)
            }
            _ => Self::ParseExpressionOrLabeledStatement(this),
        }
    }

    pub unsafe fn ParseBlock(this: *mut Self) -> *mut BlockStatement {
        let block = Self::New_BlockStatement(this, Self::start_pos(this));
        if !Self::Expect(this, tok::kLeftBrace) {
            return std::ptr::null_mut::<BlockStatement>();
        }
        while !Self::Check(this, tok::kRightBrace) {
            if Self::has_error(this) || Self::Check(this, tok::kEOF) {
                Self::FailUnexpected(this);
                return std::ptr::null_mut::<BlockStatement>();
            }
            let statement = Self::ParseStatementListItem(this);
            if statement.is_null() {
                return std::ptr::null_mut::<BlockStatement>();
            }
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(&raw mut (*block).body, statement);
        }
        Self::Advance(this);
        Self::Finish_BlockStatement(this, block)
    }

    pub unsafe fn ParseVariableStatement(this: *mut Self, kind: VariableKind, start: i32) -> *mut Statement {
        Self::Advance(this); // var / let / const / using
        let declaration = Self::ParseVariableDeclarationList(this, kind, start, false, false);
        if declaration.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::ConsumeSemicolon(this) {
            return std::ptr::null_mut::<Statement>();
        }
        Self::Finish_VariableDeclaration(this, declaration) as *mut Statement
    }

    pub unsafe fn ParseVariableDeclarationList(
        this: *mut Self,
        kind: VariableKind,
        start: i32,
        no_in: bool,
        for_init: bool,
    ) -> *mut VariableDeclaration {
        let declaration = Self::New_VariableDeclaration(this, start);
        (*declaration).declaration_kind = kind;
        loop {
            let declarator = Self::New_VariableDeclarator(this, Self::start_pos(this));
            (*declarator).target = Self::ParseBindingPattern(this);
            if (*declarator).target.is_null() {
                return std::ptr::null_mut::<VariableDeclaration>();
            }
            if Self::Eat(this, tok::kAssign) {
                (*declarator).init = Self::ParseAssignment(this, no_in);
                if (*declarator).init.is_null() {
                    return std::ptr::null_mut::<VariableDeclaration>();
                }
            } else if !for_init
                && (kind == variable_kind::kConst || !(*(*declarator).target).base.Is::<{ Identifier::kKind }>())
            {
                // `const x;` and `let {a};` are errors; the target rejects them too,
                // but a missing initializer makes the tree lie about the semantics.
                {
                    rt::temp!(t_1, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"Missing initializer in declaration".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::Fail(this, t_1.live(), Self::prev_end(this));
                }
                return std::ptr::null_mut::<VariableDeclaration>();
            }
            Self::Finish_VariableDeclarator(this, declarator);
            vector_VariableDeclarator_ptr::__Cr_push_back_T_7444b(&raw mut (*declaration).declarations, declarator);
            if !Self::Eat(this, tok::kComma) {
                break;
            }
        }
        Self::Finish_VariableDeclaration(this, declaration)
    }

    pub unsafe fn ParseIfStatement(this: *mut Self) -> *mut Statement {
        let statement = Self::New_IfStatement(this, Self::start_pos(this));
        Self::Advance(this);
        if !Self::Expect(this, tok::kLeftParen) {
            return std::ptr::null_mut::<Statement>();
        }
        (*statement).test = Self::ParseExpression(this, false);
        if (*statement).test.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::Expect(this, tok::kRightParen) {
            return std::ptr::null_mut::<Statement>();
        }
        (*statement).consequent = Self::ParseStatement(this, true);
        if (*statement).consequent.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if Self::Eat(this, tok::kElse) {
            (*statement).alternate = Self::ParseStatement(this, true);
            if (*statement).alternate.is_null() {
                return std::ptr::null_mut::<Statement>();
            }
        }
        Self::Finish_IfStatement(this, statement) as *mut Statement
    }

    pub unsafe fn ParseForStatement(this: *mut Self) -> *mut Statement {
        let start = Self::start_pos(this);
        Self::Advance(this); // for
        let mut is_await = false;
        if Self::CheckName(
            this,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"await".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ) {
            is_await = true;
            Self::Advance(this);
        }
        if !Self::Expect(this, tok::kLeftParen) {
            return std::ptr::null_mut::<Statement>();
        }
        let mut init: *mut Node = std::ptr::null_mut::<Node>();
        let mut left: *mut Node = std::ptr::null_mut::<Node>();
        let mut is_declaration = false;
        let mut kind = variable_kind::kVar;
        if Self::Check(this, tok::kVar) {
            is_declaration = true;
            kind = variable_kind::kVar;
        } else if Self::Check(this, tok::kConst) {
            is_declaration = true;
            kind = variable_kind::kConst;
        } else if Self::CheckName(
            this,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"let".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ) && Self::IsLetDeclarationStart(this)
        {
            is_declaration = true;
            kind = variable_kind::kLet;
        } else if Self::CheckName(
            this,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"using".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ) && Self::IsUsingDeclarationStart(this)
        {
            is_declaration = true;
            kind = variable_kind::kUsing;
        } else if Self::CheckName(
            this,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"await".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ) && (*this).function_state_.is_async
        {
            rt::local!(next, Token);
            Self::PeekNext(next, this);
            let _next = rt::guard(next);
            if (*next).type_ == tok::kName
                && !(*next).has_escape
                && op_eq_i8_char_traits_i8_allocator_i8(&raw const (*next).value, c"using".as_ptr())
                && !(*next).newline_before
            {
                rt::local!(next2, Token);
                Self::PeekNext2(next2, this);
                let _next2 = rt::guard(next2);
                if (*next2).type_ == tok::kName && !(*next2).newline_before {
                    Self::Advance(this);
                    is_declaration = true;
                    kind = variable_kind::kAwaitUsing;
                }
            }
        }
        if Self::Check(this, tok::kSemicolon) {
            // for (;;)
        } else if is_declaration {
            let declaration_start = Self::start_pos(this);
            Self::Advance(this); // var / let / const / using
            let declaration = Self::ParseVariableDeclarationList(this, kind, declaration_start, true, true);
            if declaration.is_null() {
                return std::ptr::null_mut::<Statement>();
            }
            if Self::Check(this, tok::kIn)
                || Self::CheckName(
                    this,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"of".as_ptr(),
                        __size_: 2,
                        _of: std::marker::PhantomData,
                    },
                )
            {
                left = &raw mut (*declaration).base.base;
            } else {
                init = &raw mut (*declaration).base.base;
            }
        } else {
            let mut expression = Self::ParseExpression(this, true);
            if expression.is_null() {
                return std::ptr::null_mut::<Statement>();
            }
            if Self::Check(this, tok::kIn)
                || Self::CheckName(
                    this,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"of".as_ptr(),
                        __size_: 2,
                        _of: std::marker::PhantomData,
                    },
                )
            {
                if (*expression).base.Is::<{ ObjectExpression::kKind }>()
                    || (*expression).base.Is::<{ ArrayExpression::kKind }>()
                {
                    expression = Self::ToPattern(this, expression, false);
                    if expression.is_null() {
                        return std::ptr::null_mut::<Statement>();
                    }
                } else if !Self::IsValidSimpleAssignmentTarget(this, expression) {
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"Invalid left-hand side in for-loop".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        Self::Fail(this, t_1.live(), (*expression).base.start);
                    }
                    return std::ptr::null_mut::<Statement>();
                }
                left = expression as *mut Node;
            } else {
                init = expression as *mut Node;
            }
        }
        if !left.is_null() {
            let is_of = Self::CheckName(
                this,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"of".as_ptr(),
                    __size_: 2,
                    _of: std::marker::PhantomData,
                },
            );
            Self::Advance(this); // in / of
            let right: *mut Expression =
                if is_of { Self::ParseAssignment(this, false) } else { Self::ParseExpression(this, false) };
            if right.is_null() {
                return std::ptr::null_mut::<Statement>();
            }
            if !Self::Expect(this, tok::kRightParen) {
                return std::ptr::null_mut::<Statement>();
            }
            let body = Self::ParseStatement(this, true);
            if body.is_null() {
                return std::ptr::null_mut::<Statement>();
            }
            if is_of {
                let statement = Self::New_ForOfStatement(this, start);
                (*statement).left = left;
                (*statement).right = right;
                (*statement).body = body;
                (*statement).is_await = is_await;
                return Self::Finish_ForOfStatement(this, statement) as *mut Statement;
            }
            if is_await {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(t_2.p(), c"Unexpected token 'in'".as_ptr(), rt::zeroed!(allocator<i8>));
                    Self::Fail(this, t_2.live(), start);
                }
                return std::ptr::null_mut::<Statement>();
            }
            let statement = Self::New_ForInStatement(this, start);
            (*statement).left = left;
            (*statement).right = right;
            (*statement).body = body;
            return Self::Finish_ForInStatement(this, statement) as *mut Statement;
        }
        if is_await {
            Self::FailUnexpected(this);
            return std::ptr::null_mut::<Statement>();
        }
        let statement = Self::New_ForStatement(this, start);
        (*statement).init = init;
        if !Self::Expect(this, tok::kSemicolon) {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::Check(this, tok::kSemicolon) {
            (*statement).test = Self::ParseExpression(this, false);
            if (*statement).test.is_null() {
                return std::ptr::null_mut::<Statement>();
            }
        }
        if !Self::Expect(this, tok::kSemicolon) {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::Check(this, tok::kRightParen) {
            (*statement).update = Self::ParseExpression(this, false);
            if (*statement).update.is_null() {
                return std::ptr::null_mut::<Statement>();
            }
        }
        if !Self::Expect(this, tok::kRightParen) {
            return std::ptr::null_mut::<Statement>();
        }
        (*statement).body = Self::ParseStatement(this, true);
        if (*statement).body.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        Self::Finish_ForStatement(this, statement) as *mut Statement
    }

    pub unsafe fn ParseWhileStatement(this: *mut Self) -> *mut Statement {
        let statement = Self::New_WhileStatement(this, Self::start_pos(this));
        Self::Advance(this);
        if !Self::Expect(this, tok::kLeftParen) {
            return std::ptr::null_mut::<Statement>();
        }
        (*statement).test = Self::ParseExpression(this, false);
        if (*statement).test.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::Expect(this, tok::kRightParen) {
            return std::ptr::null_mut::<Statement>();
        }
        (*statement).body = Self::ParseStatement(this, true);
        if (*statement).body.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        Self::Finish_WhileStatement(this, statement) as *mut Statement
    }

    pub unsafe fn ParseDoWhileStatement(this: *mut Self) -> *mut Statement {
        let statement = Self::New_DoWhileStatement(this, Self::start_pos(this));
        Self::Advance(this);
        (*statement).body = Self::ParseStatement(this, true);
        if (*statement).body.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::Expect(this, tok::kWhile) {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::Expect(this, tok::kLeftParen) {
            return std::ptr::null_mut::<Statement>();
        }
        (*statement).test = Self::ParseExpression(this, false);
        if (*statement).test.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::Expect(this, tok::kRightParen) {
            return std::ptr::null_mut::<Statement>();
        }
        // A semicolon after do-while is optional even without a newline.
        Self::Eat(this, tok::kSemicolon);
        Self::Finish_DoWhileStatement(this, statement) as *mut Statement
    }

    pub unsafe fn ParseBreakContinue(this: *mut Self, is_break: bool) -> *mut Statement {
        let start = Self::start_pos(this);
        Self::Advance(this);
        let mut label: *mut Identifier = std::ptr::null_mut::<Identifier>();
        if Self::Check(this, tok::kName) && !(*Self::cur(this)).newline_before && Self::IsIdentifierToken(this) {
            label = Self::ParseBindingIdentifier(this);
            if label.is_null() {
                return std::ptr::null_mut::<Statement>();
            }
        }
        if !Self::ConsumeSemicolon(this) {
            return std::ptr::null_mut::<Statement>();
        }
        if is_break {
            let statement = Self::New_BreakStatement(this, start);
            (*statement).label = label;
            return Self::Finish_BreakStatement(this, statement) as *mut Statement;
        }
        let statement = Self::New_ContinueStatement(this, start);
        (*statement).label = label;
        Self::Finish_ContinueStatement(this, statement) as *mut Statement
    }

    pub unsafe fn ParseReturnStatement(this: *mut Self) -> *mut Statement {
        let statement = Self::New_ReturnStatement(this, Self::start_pos(this));
        Self::Advance(this);
        if !Self::Check(this, tok::kSemicolon) && !Self::CanInsertSemicolon(this) {
            (*statement).argument = Self::ParseExpression(this, false);
            if (*statement).argument.is_null() {
                return std::ptr::null_mut::<Statement>();
            }
        }
        if !Self::ConsumeSemicolon(this) {
            return std::ptr::null_mut::<Statement>();
        }
        Self::Finish_ReturnStatement(this, statement) as *mut Statement
    }

    pub unsafe fn ParseWithStatement(this: *mut Self) -> *mut Statement {
        let statement = Self::New_WithStatement(this, Self::start_pos(this));
        Self::Advance(this);
        if !Self::Expect(this, tok::kLeftParen) {
            return std::ptr::null_mut::<Statement>();
        }
        (*statement).object = Self::ParseExpression(this, false);
        if (*statement).object.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::Expect(this, tok::kRightParen) {
            return std::ptr::null_mut::<Statement>();
        }
        (*statement).body = Self::ParseStatement(this, true);
        if (*statement).body.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        Self::Finish_WithStatement(this, statement) as *mut Statement
    }

    pub unsafe fn ParseSwitchStatement(this: *mut Self) -> *mut Statement {
        let statement = Self::New_SwitchStatement(this, Self::start_pos(this));
        Self::Advance(this);
        if !Self::Expect(this, tok::kLeftParen) {
            return std::ptr::null_mut::<Statement>();
        }
        (*statement).discriminant = Self::ParseExpression(this, false);
        if (*statement).discriminant.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::Expect(this, tok::kRightParen) {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::Expect(this, tok::kLeftBrace) {
            return std::ptr::null_mut::<Statement>();
        }
        while !Self::Check(this, tok::kRightBrace) {
            if Self::has_error(this) {
                return std::ptr::null_mut::<Statement>();
            }
            let switch_case = Self::New_SwitchCase(this, Self::start_pos(this));
            if Self::Eat(this, tok::kCase) {
                (*switch_case).test = Self::ParseExpression(this, false);
                if (*switch_case).test.is_null() {
                    return std::ptr::null_mut::<Statement>();
                }
            } else if !Self::Expect(this, tok::kDefault) {
                return std::ptr::null_mut::<Statement>();
            }
            if !Self::Expect(this, tok::kColon) {
                return std::ptr::null_mut::<Statement>();
            }
            while !Self::Check(this, tok::kCase)
                && !Self::Check(this, tok::kDefault)
                && !Self::Check(this, tok::kRightBrace)
            {
                if Self::has_error(this) || Self::Check(this, tok::kEOF) {
                    Self::FailUnexpected(this);
                    return std::ptr::null_mut::<Statement>();
                }
                let consequent = Self::ParseStatementListItem(this);
                if consequent.is_null() {
                    return std::ptr::null_mut::<Statement>();
                }
                __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(&raw mut (*switch_case).consequent, consequent);
            }
            vector_SwitchCase_ptr::__Cr_push_back_T_780bf(
                &raw mut (*statement).cases,
                Self::Finish_SwitchCase(this, switch_case),
            );
        }
        Self::Advance(this);
        Self::Finish_SwitchStatement(this, statement) as *mut Statement
    }

    pub unsafe fn ParseThrowStatement(this: *mut Self) -> *mut Statement {
        let statement = Self::New_ThrowStatement(this, Self::start_pos(this));
        Self::Advance(this);
        if (*Self::cur(this)).newline_before {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"Illegal newline after throw".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::Fail(this, t_1.live(), Self::start_pos(this));
            }
            return std::ptr::null_mut::<Statement>();
        }
        (*statement).argument = Self::ParseExpression(this, false);
        if (*statement).argument.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::ConsumeSemicolon(this) {
            return std::ptr::null_mut::<Statement>();
        }
        Self::Finish_ThrowStatement(this, statement) as *mut Statement
    }

    pub unsafe fn ParseTryStatement(this: *mut Self) -> *mut Statement {
        let statement = Self::New_TryStatement(this, Self::start_pos(this));
        Self::Advance(this);
        (*statement).block = Self::ParseBlock(this);
        if (*statement).block.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if Self::Check(this, tok::kCatch) {
            let handler = Self::New_CatchClause(this, Self::start_pos(this));
            Self::Advance(this);
            if Self::Eat(this, tok::kLeftParen) {
                (*handler).param = Self::ParseBindingPattern(this);
                if (*handler).param.is_null() {
                    return std::ptr::null_mut::<Statement>();
                }
                if !Self::Expect(this, tok::kRightParen) {
                    return std::ptr::null_mut::<Statement>();
                }
            }
            (*handler).body = Self::ParseBlock(this);
            if (*handler).body.is_null() {
                return std::ptr::null_mut::<Statement>();
            }
            (*statement).handler = Self::Finish_CatchClause(this, handler);
        }
        if Self::Eat(this, tok::kFinally) {
            (*statement).finalizer = Self::ParseBlock(this);
            if (*statement).finalizer.is_null() {
                return std::ptr::null_mut::<Statement>();
            }
        }
        if (*statement).handler.is_null() && (*statement).finalizer.is_null() {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"Missing catch or finally after try".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::Fail(this, t_1.live(), Self::start_pos(this));
            }
            return std::ptr::null_mut::<Statement>();
        }
        Self::Finish_TryStatement(this, statement) as *mut Statement
    }

    pub unsafe fn ParseExpressionOrLabeledStatement(this: *mut Self) -> *mut Statement {
        let start = Self::start_pos(this);
        if Self::Check(this, tok::kName) && Self::IsIdentifierToken(this) {
            rt::local!(next, Token);
            Self::PeekNext(next, this);
            let _next = rt::guard(next);
            if (*next).type_ == tok::kColon {
                let statement = Self::New_LabeledStatement(this, start);
                (*statement).label = Self::ParseBindingIdentifier(this);
                if (*statement).label.is_null() {
                    return std::ptr::null_mut::<Statement>();
                }
                Self::Advance(this); // ':'
                (*statement).body = Self::ParseStatement(this, true);
                if (*statement).body.is_null() {
                    return std::ptr::null_mut::<Statement>();
                }
                return Self::Finish_LabeledStatement(this, statement) as *mut Statement;
            }
        }
        let statement = Self::New_ExpressionStatement(this, start);
        (*statement).expression = Self::ParseExpression(this, false);
        if (*statement).expression.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::ConsumeSemicolon(this) {
            return std::ptr::null_mut::<Statement>();
        }
        Self::Finish_ExpressionStatement(this, statement) as *mut Statement
    }

    pub unsafe fn ParseFunctionDeclaration(this: *mut Self, start: i32, is_async: bool) -> *mut Statement {
        let fn_ = Self::New_FunctionDeclaration(this, start);
        (*fn_).base_FunctionData.is_async = is_async;
        Self::Advance(this); // function
        (*fn_).base_FunctionData.is_generator = Self::Eat(this, tok::kMul);
        (*fn_).base_FunctionData.name = Self::ParseBindingIdentifier(this);
        if (*fn_).base_FunctionData.name.is_null() {
            return std::ptr::null_mut::<Statement>();
        }
        if !Self::ParseFunctionRest(
            this,
            if fn_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*fn_).base_FunctionData },
            start,
            false,
            false,
            false,
            false,
        ) {
            return std::ptr::null_mut::<Statement>();
        }
        Self::Finish_FunctionDeclaration(this, fn_) as *mut Statement
    }

    pub unsafe fn ParseClassDeclaration(this: *mut Self) -> *mut Statement {
        let cls = Self::New_ClassDeclaration(this, Self::start_pos(this));
        if !Self::ParseClass(
            this,
            if cls.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*cls).base_ClassData },
            (*cls).base_Statement.base.start,
            false,
        ) {
            return std::ptr::null_mut::<Statement>();
        }
        if (*cls).base_ClassData.name.is_null() {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"Class declarations require a name".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::Fail(this, t_1.live(), (*cls).base_Statement.base.start);
            }
            return std::ptr::null_mut::<Statement>();
        }
        Self::Finish_ClassDeclaration(this, cls) as *mut Statement
    }

    // ---------------------------------------------------------------------------
    // Functions and classes

    /// --- functions & classes ---
    pub unsafe fn ParseFunctionRest(
        this: *mut Self,
        fn_: *mut FunctionData,
        p2: i32,
        p3: bool,
        p4: bool,
        p5: bool,
        p6: bool,
    ) -> bool {
        vector_FunctionState::__Cr_push_back_T_7444b(&raw mut (*this).function_stack_, (*this).function_state_);
        let mut state = Parser_FunctionState::new();
        state.is_async = (*fn_).is_async;
        state.is_generator = (*fn_).is_generator;
        state.is_arrow = false;
        state.in_function = true;
        state.strict = (*this).function_state_.strict;
        (*this).function_state_ = state;
        let ok = Self::ParseFormalParameters(this, fn_) && Self::ParseFunctionBody(this, fn_);
        (*fn_).strict = (*this).function_state_.strict;
        (*this).function_state_ = *vector_FunctionState::back(&raw mut (*this).function_stack_);
        vector_FunctionState::__Cr_pop_back_a6347(&raw mut (*this).function_stack_);
        ok
    }

    pub unsafe fn ParseFormalParameters(this: *mut Self, fn_: *mut FunctionData) -> bool {
        if !Self::Expect(this, tok::kLeftParen) {
            return false;
        }
        while !Self::Check(this, tok::kRightParen) {
            if Self::has_error(this) {
                return false;
            }
            if Self::Check(this, tok::kEllipsis) {
                let rest = Self::New_RestElement(this, Self::start_pos(this));
                Self::Advance(this);
                (*rest).argument = Self::ParseBindingPattern(this);
                if (*rest).argument.is_null() {
                    return false;
                }
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    &raw mut (*fn_).params,
                    Self::Finish_RestElement(this, rest) as *mut Expression,
                );
                if !Self::Check(this, tok::kRightParen) {
                    return Self::FailUnexpected(this);
                }
                break;
            }
            let param = Self::ParseBindingElement(this);
            if param.is_null() {
                return false;
            }
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_7444b(&raw mut (*fn_).params, param);
            if !Self::Check(this, tok::kRightParen) && !Self::Expect(this, tok::kComma) {
                return false;
            }
        }
        Self::Expect(this, tok::kRightParen)
    }

    pub unsafe fn ParseFunctionBody(this: *mut Self, fn_: *mut FunctionData) -> bool {
        let body = Self::New_BlockStatement(this, Self::start_pos(this));
        if !Self::Expect(this, tok::kLeftBrace) {
            return false;
        }
        let mut strict = (*this).function_state_.strict;
        if !Self::ParseDirectivePrologue(this, &raw mut (*body).body, &raw mut strict) {
            return false;
        }
        while !Self::Check(this, tok::kRightBrace) {
            if Self::has_error(this) || Self::Check(this, tok::kEOF) {
                return Self::FailUnexpected(this);
            }
            let statement = Self::ParseStatementListItem(this);
            if statement.is_null() {
                return false;
            }
            __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(&raw mut (*body).body, statement);
        }
        Self::Advance(this);
        (*fn_).body = Self::Finish_BlockStatement(this, body);
        true
    }

    pub unsafe fn ParseArrowBody(this: *mut Self, arrow: *mut ArrowFunctionExpression) -> bool {
        if Self::Check(this, tok::kLeftBrace) {
            return Self::ParseFunctionBody(
                this,
                if arrow.is_null() {
                    std::ptr::null_mut::<FunctionData>()
                } else {
                    &raw mut (*arrow).base_FunctionData
                },
            );
        }
        (*arrow).base_FunctionData.expression_body = Self::ParseAssignment(this, false);
        !(*arrow).base_FunctionData.expression_body.is_null()
    }

    pub unsafe fn ParseArrowFromParams(
        this: *mut Self,
        params: *mut __Cr_vector_Expression_ptr_1a37f,
        start: i32,
        is_async: bool,
    ) -> *mut Expression {
        let arrow = Self::New_ArrowFunctionExpression(this, start);
        (*arrow).base_FunctionData.is_arrow = true;
        (*arrow).base_FunctionData.is_async = is_async;
        let mut i: usize = 0;
        while i < __Cr_vector_Expression_ptr_1a37f::size(params) {
            let mut param = *__Cr_vector_Expression_ptr_1a37f::op_index(params, i);
            let spread = Node::As::<SpreadElement, { SpreadElement::kKind }>(param as *mut Node);
            if !spread.is_null() {
                if i.wrapping_add(1) != __Cr_vector_Expression_ptr_1a37f::size(params) {
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"Rest parameter must be last formal parameter".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        Self::Fail(this, t_1.live(), (*spread).base.base.start);
                    }
                    return std::ptr::null_mut::<Expression>();
                }
                let rest = Self::New_RestElement(this, (*spread).base.base.start);
                (*rest).argument = Self::ToPattern(this, (*spread).argument, true);
                if (*rest).argument.is_null() {
                    return std::ptr::null_mut::<Expression>();
                }
                (*rest).base.base.end = (*spread).base.base.end;
                param = rest as *mut Expression;
            } else {
                param = Self::ToPattern(this, param, true);
                if param.is_null() {
                    return std::ptr::null_mut::<Expression>();
                }
            }
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_7444b(&raw mut (*arrow).base_FunctionData.params, param);
            i = i.wrapping_add(1);
        }
        vector_FunctionState::__Cr_push_back_T_7444b(&raw mut (*this).function_stack_, (*this).function_state_);
        let mut state = Parser_FunctionState::new();
        state.is_async = is_async;
        state.is_generator = false;
        state.is_arrow = true;
        state.in_function = true;
        state.strict = (*this).function_state_.strict;
        (*this).function_state_ = state;
        let ok = Self::ParseArrowBody(this, arrow);
        (*arrow).base_FunctionData.strict = (*this).function_state_.strict;
        (*this).function_state_ = *vector_FunctionState::back(&raw mut (*this).function_stack_);
        vector_FunctionState::__Cr_pop_back_a6347(&raw mut (*this).function_stack_);
        if !ok {
            return std::ptr::null_mut::<Expression>();
        }
        Self::Finish_ArrowFunctionExpression(this, arrow) as *mut Expression
    }

    pub unsafe fn ParseClass(this: *mut Self, cls: *mut ClassData, p2: i32, p3: bool) -> bool {
        // A class expression in the heritage clause recurses into ParseClass
        // through ParseLeftHandSide and ParsePrimary, which have no guard.
        let _guard = rt::scoped(DepthGuard::new(&raw mut (*this).depth_));
        if (*this).depth_ > kMaxDepth {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"Maximum nesting depth exceeded".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::Fail(this, t_1.live(), Self::start_pos(this));
            }
            return false;
        }
        Self::Advance(this); // class
        let saved_strict = (*this).function_state_.strict;
        (*this).function_state_.strict = true;
        if Self::Check(this, tok::kName)
            && !Self::CheckName(
                this,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"extends".as_ptr(),
                    __size_: 7,
                    _of: std::marker::PhantomData,
                },
            )
        {
            (*cls).name = Self::ParseBindingIdentifier(this);
            if (*cls).name.is_null() {
                return false;
            }
        }
        if Self::Eat(this, tok::kExtends) {
            (*cls).super_class = Self::ParseLeftHandSide(this);
            if (*cls).super_class.is_null() {
                return false;
            }
        }
        let body = Self::New_ClassBody(this, Self::start_pos(this));
        if !Self::Expect(this, tok::kLeftBrace) {
            return false;
        }
        while !Self::Check(this, tok::kRightBrace) {
            if Self::has_error(this) || Self::Check(this, tok::kEOF) {
                return Self::FailUnexpected(this);
            }
            if Self::Eat(this, tok::kSemicolon) {
                continue;
            }
            let member = Self::ParseClassMember(this);
            if member.is_null() {
                return false;
            }
            __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_7444b(&raw mut (*body).members, member);
        }
        Self::Advance(this);
        (*cls).body = Self::Finish_ClassBody(this, body);
        (*this).function_state_.strict = saved_strict;
        true
    }

    pub unsafe fn ParseClassMember(this: *mut Self) -> *mut Node {
        let start = Self::start_pos(this);
        let mut is_static = false;
        if Self::CheckName(
            this,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"static".as_ptr(),
                __size_: 6,
                _of: std::marker::PhantomData,
            },
        ) {
            rt::local!(next, Token);
            Self::PeekNext(next, this);
            let _next = rt::guard(next);
            if (*next).type_ == tok::kLeftBrace {
                // static { ... }
                Self::Advance(this);
                let block = Self::New_StaticBlock(this, start);
                Self::Advance(this); // '{'
                vector_FunctionState::__Cr_push_back_T_7444b(&raw mut (*this).function_stack_, (*this).function_state_);
                let mut state = Parser_FunctionState::new();
                state.in_function = true;
                state.in_static_block = true;
                state.strict = true;
                (*this).function_state_ = state;
                let mut ok = true;
                while !Self::Check(this, tok::kRightBrace) {
                    if Self::has_error(this) || Self::Check(this, tok::kEOF) {
                        ok = Self::FailUnexpected(this);
                        break;
                    }
                    let statement = Self::ParseStatementListItem(this);
                    if statement.is_null() {
                        ok = false;
                        break;
                    }
                    __Cr_vector_Statement_ptr_35b77::__Cr_push_back_T_7444b(&raw mut (*block).body, statement);
                }
                (*this).function_state_ = *vector_FunctionState::back(&raw mut (*this).function_stack_);
                vector_FunctionState::__Cr_pop_back_a6347(&raw mut (*this).function_stack_);
                if !ok {
                    return std::ptr::null_mut::<Node>();
                }
                Self::Advance(this); // '}'
                return Self::Finish_StaticBlock(this, block) as *mut Node;
            }
            let mut is_modifier = !((*next).type_ == tok::kLeftParen
                || (*next).type_ == tok::kAssign
                || (*next).type_ == tok::kSemicolon
                || (*next).type_ == tok::kRightBrace);
            if is_modifier {
                is_static = true;
                Self::Advance(this);
            }
        }
        let mut method_kind = method_kind::kMethod;
        let mut is_async = false;
        let mut is_generator = false;
        let mut is_accessor = false;
        if Self::CheckName(
            this,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"get".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ) || Self::CheckName(
            this,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"set".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ) || Self::CheckName(
            this,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"async".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ) {
            rt::local!(next, Token);
            Self::PeekNext(next, this);
            let _next_2 = rt::guard(next);
            let mut is_modifier = !((*next).type_ == tok::kLeftParen
                || (*next).type_ == tok::kAssign
                || (*next).type_ == tok::kSemicolon
                || (*next).type_ == tok::kRightBrace
                || (op_eq_i8_char_traits_i8_allocator_i8(&raw const (*Self::cur(this)).value, c"async".as_ptr())
                    && (*next).newline_before));
            // `get`/`set` must be followed by a property name; `get\n*m() {}` is a
            // field named `get` (ASI) followed by a generator method.
            if is_modifier
                && !op_eq_i8_char_traits_i8_allocator_i8(&raw const (*Self::cur(this)).value, c"async".as_ptr())
                && !Self::TokenCanStartPropertyName((*next).type_)
            {
                is_modifier = false;
            }
            if is_modifier {
                if op_eq_i8_char_traits_i8_allocator_i8(&raw const (*Self::cur(this)).value, c"get".as_ptr()) {
                    method_kind = method_kind::kGet;
                    is_accessor = true;
                } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const (*Self::cur(this)).value, c"set".as_ptr()) {
                    method_kind = method_kind::kSet;
                    is_accessor = true;
                } else {
                    is_async = true;
                }
                Self::Advance(this);
            }
        }
        if Self::Check(this, tok::kMul) {
            is_generator = true;
            Self::Advance(this);
        }
        // `accessor` [no LineTerminator here] ClassElementName: an auto-accessor
        // field. Otherwise `accessor` is an ordinary field or method name.
        let mut is_auto_accessor = false;
        if !is_accessor
            && !is_async
            && !is_generator
            && Self::CheckName(
                this,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"accessor".as_ptr(),
                    __size_: 8,
                    _of: std::marker::PhantomData,
                },
            )
        {
            rt::local!(next, Token);
            Self::PeekNext(next, this);
            let _next_3 = rt::guard(next);
            let mut is_modifier = !((*next).type_ == tok::kLeftParen
                || (*next).type_ == tok::kAssign
                || (*next).type_ == tok::kSemicolon
                || (*next).type_ == tok::kRightBrace
                || (*next).newline_before);
            if is_modifier {
                is_auto_accessor = true;
                Self::Advance(this);
            }
        }
        let mut computed = false;
        let key_start = Self::start_pos(this);
        let key = Self::ParsePropertyKey(this, &raw mut computed, true);
        if key.is_null() {
            return std::ptr::null_mut::<Node>();
        }
        if !is_auto_accessor && (Self::Check(this, tok::kLeftParen) || is_accessor || is_async || is_generator) {
            let method = Self::New_MethodDefinition(this, start);
            (*method).key = key;
            (*method).computed = computed;
            (*method).is_static = is_static;
            (*method).method_kind = method_kind;
            if !is_static && !computed && method_kind == method_kind::kMethod {
                let mut is_constructor = false;
                let id = Node::As::<Identifier, { Identifier::kKind }>(key as *mut Node);
                if !id.is_null() {
                    is_constructor = op_eq_i8_char_traits_i8_1(
                        (*id).name,
                        basic_string_view::<i8, char_traits_i8> {
                            __data_: c"constructor".as_ptr(),
                            __size_: 11,
                            _of: std::marker::PhantomData,
                        },
                    );
                } else {
                    let str_ = Node::As::<StringLiteral, { StringLiteral::kKind }>(key as *mut Node);
                    if !str_.is_null() {
                        is_constructor =
                            op_eq_i8_char_traits_i8_allocator_i8(&raw const (*str_).value, c"constructor".as_ptr());
                    }
                }
                if is_constructor {
                    (*method).method_kind = method_kind::kConstructor;
                }
            }
            let fn_ = Self::New_FunctionExpression(this, key_start);
            (*fn_).base_FunctionData.is_async = is_async;
            (*fn_).base_FunctionData.is_generator = is_generator;
            if !Self::ParseFunctionRest(
                this,
                if fn_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*fn_).base_FunctionData },
                key_start,
                true,
                method_kind == method_kind::kGet,
                method_kind == method_kind::kSet,
                (*method).method_kind == method_kind::kConstructor,
            ) {
                return std::ptr::null_mut::<Node>();
            }
            (*method).value = Self::Finish_FunctionExpression(this, fn_);
            return Self::Finish_MethodDefinition(this, method) as *mut Node;
        }
        // Field definition.
        let field = Self::New_PropertyDefinition(this, start);
        (*field).key = key;
        (*field).computed = computed;
        (*field).is_static = is_static;
        (*field).is_auto_accessor = is_auto_accessor;
        if Self::Eat(this, tok::kAssign) {
            vector_FunctionState::__Cr_push_back_T_7444b(&raw mut (*this).function_stack_, (*this).function_state_);
            let mut state = Parser_FunctionState::new();
            state.in_function = true;
            state.in_class_field_init = true;
            state.strict = true;
            (*this).function_state_ = state;
            (*field).value = Self::ParseAssignment(this, false);
            (*this).function_state_ = *vector_FunctionState::back(&raw mut (*this).function_stack_);
            vector_FunctionState::__Cr_pop_back_a6347(&raw mut (*this).function_stack_);
            if (*field).value.is_null() {
                return std::ptr::null_mut::<Node>();
            }
        }
        if !Self::ConsumeSemicolon(this) {
            return std::ptr::null_mut::<Node>();
        }
        Self::Finish_PropertyDefinition(this, field) as *mut Node
    }

    pub unsafe fn ParsePropertyKey(this: *mut Self, computed: *mut bool, allow_private: bool) -> *mut Expression {
        *computed = false;
        let start = Self::start_pos(this);
        match Self::peek_type(this) {
            tok::kString => {
                let literal = Self::New_StringLiteral(this, start);
                <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
                    &raw mut (*literal).value,
                    &raw const (*Self::cur(this)).value,
                );
                (*literal).raw = Self::Slice(this, (*Self::cur(this)).start, (*Self::cur(this)).end);
                Self::Advance(this);
                Self::Finish_StringLiteral(this, literal) as *mut Expression
            }
            tok::kNumber => {
                let literal = Self::New_NumericLiteral(this, start);
                (*literal).value = (*Self::cur(this)).number_value;
                (*literal).raw = Self::Slice(this, (*Self::cur(this)).start, (*Self::cur(this)).end);
                Self::Advance(this);
                Self::Finish_NumericLiteral(this, literal) as *mut Expression
            }
            tok::kBigInt => {
                let literal = Self::New_BigIntLiteral(this, start);
                (*literal).raw = Self::Slice(this, (*Self::cur(this)).start, (*Self::cur(this)).end);
                Self::Advance(this);
                Self::Finish_BigIntLiteral(this, literal) as *mut Expression
            }
            tok::kLeftBracket => {
                Self::Advance(this);
                *computed = true;
                let key = Self::ParseAssignment(this, false);
                if key.is_null() {
                    return std::ptr::null_mut::<Expression>();
                }
                if !Self::Expect(this, tok::kRightBracket) {
                    return std::ptr::null_mut::<Expression>();
                }
                key
            }
            tok::kPrivateName => {
                if !allow_private {
                    Self::FailUnexpected(this);
                    return std::ptr::null_mut::<Expression>();
                }
                let id = Self::New_PrivateIdentifier(this, start);
                (*id).name = Self::Intern(this, &raw const (*Self::cur(this)).value);
                Self::Advance(this);
                Self::Finish_PrivateIdentifier(this, id) as *mut Expression
            }
            _ => {
                if Self::Check(this, tok::kName) || IsKeyword(Self::peek_type(this)) {
                    return Self::ParseIdentifierName(this) as *mut Expression;
                }
                Self::FailUnexpected(this);
                std::ptr::null_mut::<Expression>()
            }
        }
    }

    // ---------------------------------------------------------------------------
    // Expressions

    /// --- expressions ---
    pub unsafe fn ParseExpression(this: *mut Self, no_in: bool) -> *mut Expression {
        let start = Self::start_pos(this);
        let expression = Self::ParseAssignment(this, no_in);
        if expression.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        if !Self::Check(this, tok::kComma) {
            return expression;
        }
        let sequence = Self::New_SequenceExpression(this, start);
        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_7444b(&raw mut (*sequence).expressions, expression);
        while Self::Eat(this, tok::kComma) {
            let next = Self::ParseAssignment(this, no_in);
            if next.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_7444b(&raw mut (*sequence).expressions, next);
        }
        Self::Finish_SequenceExpression(this, sequence) as *mut Expression
    }

    pub unsafe fn ParseAssignment(this: *mut Self, no_in: bool) -> *mut Expression {
        let _guard = rt::scoped(DepthGuard::new(&raw mut (*this).depth_));
        if (*this).depth_ > kMaxDepth {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"Maximum nesting depth exceeded".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::Fail(this, t_1.live(), Self::start_pos(this));
            }
            return std::ptr::null_mut::<Expression>();
        }
        if Self::has_error(this) {
            return std::ptr::null_mut::<Expression>();
        }
        if Self::CheckName(
            this,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"yield".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ) && ((*this).function_state_.is_generator || (*this).function_state_.strict)
        {
            if (*this).function_state_.is_generator {
                return Self::ParseYield(this, no_in);
            }
            // `yield` in strict non-generator code is a reserved word.
            Self::FailUnexpected(this);
            return std::ptr::null_mut::<Expression>();
        }
        let start = Self::start_pos(this);
        // Single-identifier arrow function: x => ...
        if Self::Check(this, tok::kName)
            && Self::IsIdentifierToken(this)
            && !Self::CheckName(
                this,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"async".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
            )
        {
            rt::local!(next, Token);
            Self::PeekNext(next, this);
            let _next = rt::guard(next);
            if (*next).type_ == tok::kArrow && !(*next).newline_before {
                let param = Self::ParseBindingIdentifier(this);
                if param.is_null() {
                    return std::ptr::null_mut::<Expression>();
                }
                Self::Advance(this); // =>
                return {
                    let mut t_3 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_2, __Cr_vector_Expression_ptr_1a37f);
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_2.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_3 = [param as *mut Expression];
                                &raw const t_3
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    Self::ParseArrowFromParams(this, t_2.live(), start, false)
                };
            }
        }
        if Self::CheckName(
            this,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"async".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ) {
            // async x => ... (async function/arrow with parens are handled by the
            // primary expression parser), or `async => ...` with async as the
            // parameter name.
            rt::local!(next, Token);
            Self::PeekNext(next, this);
            let _next_2 = rt::guard(next);
            if (*next).type_ == tok::kArrow && !(*next).newline_before {
                let param = Self::ParseBindingIdentifier(this);
                if param.is_null() {
                    return std::ptr::null_mut::<Expression>();
                }
                Self::Advance(this); // =>
                return {
                    let mut t_5 = rt::room!([*mut Expression; 1]);
                    rt::temp!(t_4, __Cr_vector_Expression_ptr_1a37f);
                    __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                        t_4.p(),
                        initializer_list::<*mut Expression> {
                            __begin_: {
                                t_5 = [param as *mut Expression];
                                &raw const t_5
                            } as *const *mut Expression,
                            __size_: 1,
                        },
                    );
                    Self::ParseArrowFromParams(this, t_4.live(), start, false)
                };
            }
            if (*next).type_ == tok::kName && !(*next).newline_before {
                rt::local!(next2, Token);
                Self::PeekNext2(next2, this);
                let _next2 = rt::guard(next2);
                if (*next2).type_ == tok::kArrow && !(*next2).newline_before {
                    Self::Advance(this); // async
                    vector_FunctionState::__Cr_push_back_T_7444b(
                        &raw mut (*this).function_stack_,
                        (*this).function_state_,
                    );
                    (*this).function_state_.is_async = true;
                    let param = Self::ParseBindingIdentifier(this);
                    (*this).function_state_ = *vector_FunctionState::back(&raw mut (*this).function_stack_);
                    vector_FunctionState::__Cr_pop_back_a6347(&raw mut (*this).function_stack_);
                    if param.is_null() {
                        return std::ptr::null_mut::<Expression>();
                    }
                    Self::Advance(this); // =>
                    return {
                        let mut t_7 = rt::room!([*mut Expression; 1]);
                        rt::temp!(t_6, __Cr_vector_Expression_ptr_1a37f);
                        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_494ed(
                            t_6.p(),
                            initializer_list::<*mut Expression> {
                                __begin_: {
                                    t_7 = [param as *mut Expression];
                                    &raw const t_7
                                } as *const *mut Expression,
                                __size_: 1,
                            },
                        );
                        Self::ParseArrowFromParams(this, t_6.live(), start, true)
                    };
                }
            }
        }
        let mut left = Self::ParseConditional(this, no_in);
        if left.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        let mut op: AssignOp = 0;
        if !AssignOpOfToken(Self::peek_type(this), &raw mut op) {
            return left;
        }
        if Self::IsBareArrow(this, left) {
            Self::FailUnexpected(this);
            return std::ptr::null_mut::<Expression>();
        }
        if op == assign_op::kAssign
            && ((*left).base.Is::<{ ObjectExpression::kKind }>() || (*left).base.Is::<{ ArrayExpression::kKind }>())
        {
            left = Self::ToPattern(this, left, false);
            if left.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
        } else if !Self::IsValidSimpleAssignmentTarget(this, left) {
            {
                rt::temp!(t_8, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_8.p(),
                    c"Invalid left-hand side in assignment".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::Fail(this, t_8.live(), (*left).base.start);
            }
            return std::ptr::null_mut::<Expression>();
        }
        Self::Advance(this); // operator
        let assignment = Self::New_AssignmentExpression(this, (*left).base.start);
        (*assignment).op = op;
        (*assignment).left = left;
        (*assignment).right = Self::ParseAssignment(this, no_in);
        if (*assignment).right.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        Self::Finish_AssignmentExpression(this, assignment) as *mut Expression
    }

    pub unsafe fn ParseYield(this: *mut Self, no_in: bool) -> *mut Expression {
        let yield_ = Self::New_YieldExpression(this, Self::start_pos(this));
        Self::Advance(this); // yield
        if (*Self::cur(this)).newline_before {
            return Self::Finish_YieldExpression(this, yield_) as *mut Expression;
        }
        if Self::Eat(this, tok::kMul) {
            (*yield_).delegate = true;
            (*yield_).argument = Self::ParseAssignment(this, no_in);
            if (*yield_).argument.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            return Self::Finish_YieldExpression(this, yield_) as *mut Expression;
        }
        if Self::TokenStartsExpression(this) {
            (*yield_).argument = Self::ParseAssignment(this, no_in);
            if (*yield_).argument.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
        }
        Self::Finish_YieldExpression(this, yield_) as *mut Expression
    }

    pub unsafe fn ParseConditional(this: *mut Self, no_in: bool) -> *mut Expression {
        let start = Self::start_pos(this);
        let test = Self::ParseBinary(this, 0, no_in);
        if test.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        if !Self::Check(this, tok::kQuestion) {
            return test;
        }
        if Self::IsBareArrow(this, test) {
            return test;
        }
        Self::Advance(this);
        let conditional = Self::New_ConditionalExpression(this, start);
        (*conditional).test = test;
        (*conditional).consequent = Self::ParseAssignment(this, false);
        if (*conditional).consequent.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        if !Self::Expect(this, tok::kColon) {
            return std::ptr::null_mut::<Expression>();
        }
        (*conditional).alternate = Self::ParseAssignment(this, no_in);
        if (*conditional).alternate.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        Self::Finish_ConditionalExpression(this, conditional) as *mut Expression
    }

    pub unsafe fn ParseBinary(this: *mut Self, min_precedence: i32, no_in: bool) -> *mut Expression {
        // The right operand of a right-associative operator (`**`) recurses into
        // ParseBinary, so this frame counts toward the nesting depth.
        let _guard = rt::scoped(DepthGuard::new(&raw mut (*this).depth_));
        if (*this).depth_ > kMaxDepth {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"Maximum nesting depth exceeded".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::Fail(this, t_1.live(), Self::start_pos(this));
            }
            return std::ptr::null_mut::<Expression>();
        }
        let start = Self::start_pos(this);
        let mut left: *mut Expression;
        if Self::Check(this, tok::kPrivateName) {
            // `#x in obj`
            rt::local!(next, Token);
            Self::PeekNext(next, this);
            let _next = rt::guard(next);
            if (*next).type_ != tok::kIn || no_in {
                Self::FailUnexpected(this);
                return std::ptr::null_mut::<Expression>();
            }
            let id = Self::New_PrivateIdentifier(this, start);
            (*id).name = Self::Intern(this, &raw const (*Self::cur(this)).value);
            Self::Advance(this);
            left = Self::Finish_PrivateIdentifier(this, id) as *mut Expression;
        } else {
            left = Self::ParseUnary(this);
            if left.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            if Self::IsBareArrow(this, left) {
                return left;
            }
        }
        let mut chain_depth: i32 = 0;
        loop {
            let mut bin_op = binary_op::kAdd;
            let mut log_op = logical_op::kAnd;
            let mut is_logical = false;
            let precedence = BinaryPrecedenceOfToken(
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
            if (*this).depth_.wrapping_add(chain_depth) > kMaxDepth {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_2.p(),
                        c"Maximum nesting depth exceeded".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::Fail(this, t_2.live(), Self::start_pos(this));
                }
                return std::ptr::null_mut::<Expression>();
            }
            Self::Advance(this);
            // `**` is right-associative.
            let right_min: i32 =
                if bin_op == binary_op::kExp && !is_logical { precedence.wrapping_sub(1) } else { precedence };
            let right = Self::ParseBinary(this, right_min, no_in);
            if right.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            if is_logical {
                let logical = Self::New_LogicalExpression(this, start);
                (*logical).op = log_op;
                (*logical).left = left;
                (*logical).right = right;
                left = Self::Finish_LogicalExpression(this, logical) as *mut Expression;
            } else {
                let binary = Self::New_BinaryExpression(this, start);
                (*binary).op = bin_op;
                (*binary).left = left;
                (*binary).right = right;
                left = Self::Finish_BinaryExpression(this, binary) as *mut Expression;
            }
        }
        left
    }

    pub unsafe fn ParseUnary(this: *mut Self) -> *mut Expression {
        let _guard = rt::scoped(DepthGuard::new(&raw mut (*this).depth_));
        if (*this).depth_ > kMaxDepth {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"Maximum nesting depth exceeded".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::Fail(this, t_1.live(), Self::start_pos(this));
            }
            return std::ptr::null_mut::<Expression>();
        }
        let start = Self::start_pos(this);
        let mut is_unary = true;
        let op: UnaryOp = match Self::peek_type(this) {
            tok::kSub => unary_op::kMinus,
            tok::kAdd => unary_op::kPlus,
            tok::kNot => unary_op::kNot,
            tok::kBitNot => unary_op::kBitNot,
            tok::kTypeof => unary_op::kTypeof,
            tok::kVoid => unary_op::kVoid,
            tok::kDelete => unary_op::kDelete,
            _ => {
                is_unary = false;
                unary_op::kMinus
            }
        };
        if is_unary {
            Self::Advance(this);
            let unary = Self::New_UnaryExpression(this, start);
            (*unary).op = op;
            (*unary).argument = Self::ParseUnary(this);
            if (*unary).argument.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            return Self::Finish_UnaryExpression(this, unary) as *mut Expression;
        }
        if Self::Check(this, tok::kInc) || Self::Check(this, tok::kDec) {
            let update = Self::New_UpdateExpression(this, start);
            (*update).op = if Self::Check(this, tok::kInc) { update_op::kIncrement } else { update_op::kDecrement };
            (*update).prefix = true;
            Self::Advance(this);
            (*update).argument = Self::ParseUnary(this);
            if (*update).argument.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            if !Self::IsValidSimpleAssignmentTarget(this, (*update).argument) {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_2.p(),
                        c"Invalid left-hand side expression in prefix operation".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::Fail(this, t_2.live(), (*(*update).argument).base.start);
                }
                return std::ptr::null_mut::<Expression>();
            }
            return Self::Finish_UpdateExpression(this, update) as *mut Expression;
        }
        if Self::CheckName(
            this,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"await".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ) && (*this).function_state_.is_async
        {
            let await_expression = Self::New_AwaitExpression(this, start);
            Self::Advance(this);
            (*await_expression).argument = Self::ParseUnary(this);
            if (*await_expression).argument.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            return Self::Finish_AwaitExpression(this, await_expression) as *mut Expression;
        }
        Self::ParsePostfix(this)
    }

    pub unsafe fn ParsePostfix(this: *mut Self) -> *mut Expression {
        let start = Self::start_pos(this);
        let expression = Self::ParseLeftHandSide(this);
        if expression.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        if (Self::Check(this, tok::kInc) || Self::Check(this, tok::kDec)) && !(*Self::cur(this)).newline_before {
            if !Self::IsValidSimpleAssignmentTarget(this, expression) {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_1.p(),
                        c"Invalid left-hand side expression in postfix operation".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::Fail(this, t_1.live(), (*expression).base.start);
                }
                return std::ptr::null_mut::<Expression>();
            }
            let update = Self::New_UpdateExpression(this, start);
            (*update).op = if Self::Check(this, tok::kInc) { update_op::kIncrement } else { update_op::kDecrement };
            (*update).prefix = false;
            (*update).argument = expression;
            Self::Advance(this);
            return Self::Finish_UpdateExpression(this, update) as *mut Expression;
        }
        expression
    }

    pub unsafe fn ParseLeftHandSide(this: *mut Self) -> *mut Expression {
        let start = Self::start_pos(this);
        let base = Self::ParsePrimary(this);
        if base.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        if Self::IsBareArrow(this, base) {
            return base;
        }
        Self::ParseSubscripts(this, base, start, false)
    }

    pub unsafe fn ParseSubscripts(
        this: *mut Self,
        mut base: *mut Expression,
        start: i32,
        no_calls: bool,
    ) -> *mut Expression {
        let mut maybe_async_arrow = false;
        let id = Node::As::<Identifier, { Identifier::kKind }>(base as *mut Node);
        if !id.is_null() {
            maybe_async_arrow = op_eq_i8_char_traits_i8_1(
                (*id).name,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"async".as_ptr(),
                    __size_: 5,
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
            if Self::Check(this, tok::kPeriod) {
                Self::Advance(this);
                let member = Self::New_MemberExpression(this, start);
                (*member).object = base;
                if Self::Check(this, tok::kPrivateName) {
                    let id = Self::New_PrivateIdentifier(this, Self::start_pos(this));
                    (*id).name = Self::Intern(this, &raw const (*Self::cur(this)).value);
                    Self::Advance(this);
                    (*member).property = Self::Finish_PrivateIdentifier(this, id) as *mut Expression;
                } else {
                    (*member).property = Self::ParseIdentifierName(this) as *mut Expression;
                    if (*member).property.is_null() {
                        return std::ptr::null_mut::<Expression>();
                    }
                }
                base = Self::Finish_MemberExpression(this, member) as *mut Expression;
            } else if Self::Check(this, tok::kQuestionPeriod) {
                Self::Advance(this);
                optional_chained = true;
                if Self::Check(this, tok::kLeftParen) {
                    if no_calls {
                        Self::FailUnexpected(this);
                        return std::ptr::null_mut::<Expression>();
                    }
                    let call = Self::New_CallExpression(this, start);
                    (*call).callee = base;
                    (*call).optional = true;
                    if !Self::ParseArguments(this, &raw mut (*call).arguments) {
                        return std::ptr::null_mut::<Expression>();
                    }
                    base = Self::Finish_CallExpression(this, call) as *mut Expression;
                } else if Self::Check(this, tok::kLeftBracket) {
                    Self::Advance(this);
                    let member = Self::New_MemberExpression(this, start);
                    (*member).object = base;
                    (*member).computed = true;
                    (*member).optional = true;
                    (*member).property = Self::ParseExpression(this, false);
                    if (*member).property.is_null() {
                        return std::ptr::null_mut::<Expression>();
                    }
                    if !Self::Expect(this, tok::kRightBracket) {
                        return std::ptr::null_mut::<Expression>();
                    }
                    base = Self::Finish_MemberExpression(this, member) as *mut Expression;
                } else if Self::Check(this, tok::kPrivateName) {
                    let member = Self::New_MemberExpression(this, start);
                    (*member).object = base;
                    (*member).optional = true;
                    let id = Self::New_PrivateIdentifier(this, Self::start_pos(this));
                    (*id).name = Self::Intern(this, &raw const (*Self::cur(this)).value);
                    Self::Advance(this);
                    (*member).property = Self::Finish_PrivateIdentifier(this, id) as *mut Expression;
                    base = Self::Finish_MemberExpression(this, member) as *mut Expression;
                } else {
                    let member = Self::New_MemberExpression(this, start);
                    (*member).object = base;
                    (*member).optional = true;
                    (*member).property = Self::ParseIdentifierName(this) as *mut Expression;
                    if (*member).property.is_null() {
                        return std::ptr::null_mut::<Expression>();
                    }
                    base = Self::Finish_MemberExpression(this, member) as *mut Expression;
                }
            } else if Self::Check(this, tok::kLeftBracket) {
                Self::Advance(this);
                let member = Self::New_MemberExpression(this, start);
                (*member).object = base;
                (*member).computed = true;
                (*member).property = Self::ParseExpression(this, false);
                if (*member).property.is_null() {
                    return std::ptr::null_mut::<Expression>();
                }
                if !Self::Expect(this, tok::kRightBracket) {
                    return std::ptr::null_mut::<Expression>();
                }
                base = Self::Finish_MemberExpression(this, member) as *mut Expression;
            } else if !no_calls && Self::Check(this, tok::kLeftParen) {
                let mut arguments = __Cr_vector_Expression_ptr_1a37f::new();
                let _arguments = rt::guard(&raw mut arguments);
                if !Self::ParseArguments(this, &raw mut arguments) {
                    return std::ptr::null_mut::<Expression>();
                }
                if maybe_async_arrow && Self::Check(this, tok::kArrow) && !(*Self::cur(this)).newline_before {
                    Self::Advance(this); // =>
                    return Self::ParseArrowFromParams(
                        this,
                        &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut arguments)).0,
                        start,
                        true,
                    );
                }
                let call = Self::New_CallExpression(this, start);
                (*call).callee = base;
                __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(
                    &raw mut (*call).arguments,
                    &raw mut arguments,
                );
                base = Self::Finish_CallExpression(this, call) as *mut Expression;
            } else if Self::Check(this, tok::kTemplateHead) || Self::Check(this, tok::kNoSubstitutionTemplate) {
                if optional_chained {
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"Invalid tagged template on optional chain".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        Self::Fail(this, t_1.live(), Self::start_pos(this));
                    }
                    return std::ptr::null_mut::<Expression>();
                }
                let tagged = Self::New_TaggedTemplateExpression(this, start);
                (*tagged).tag = base;
                let quasi = Self::ParseTemplateLiteral(this, true);
                if quasi.is_null() {
                    return std::ptr::null_mut::<Expression>();
                }
                (*tagged).quasi = Node::Cast::<TemplateLiteral>(quasi as *mut Node);
                base = Self::Finish_TaggedTemplateExpression(this, tagged) as *mut Expression;
            } else {
                break;
            }
            chain_depth = chain_depth.wrapping_add(1);
            if (*this).depth_.wrapping_add(chain_depth) > kMaxDepth {
                {
                    rt::temp!(t_2, basic_string<i8>);
                    <basic_string<i8>>::ctor_0(
                        t_2.p(),
                        c"Maximum nesting depth exceeded".as_ptr(),
                        rt::zeroed!(allocator<i8>),
                    );
                    Self::Fail(this, t_2.live(), Self::start_pos(this));
                }
                return std::ptr::null_mut::<Expression>();
            }
            maybe_async_arrow = false;
        }
        if optional_chained {
            let chain = Self::New_ChainExpression(this, start);
            (*chain).expression = base;
            return Self::Finish_ChainExpression(this, chain) as *mut Expression;
        }
        base
    }

    pub unsafe fn ParseArguments(this: *mut Self, arguments: *mut __Cr_vector_Expression_ptr_1a37f) -> bool {
        if !Self::Expect(this, tok::kLeftParen) {
            return false;
        }
        while !Self::Check(this, tok::kRightParen) {
            if Self::has_error(this) {
                return false;
            }
            let argument = Self::ParseSpreadOrAssignment(this);
            if argument.is_null() {
                return false;
            }
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_7444b(arguments, argument);
            if !Self::Check(this, tok::kRightParen) && !Self::Expect(this, tok::kComma) {
                return false;
            }
        }
        Self::Expect(this, tok::kRightParen)
    }

    pub unsafe fn ParseSpreadOrAssignment(this: *mut Self) -> *mut Expression {
        if Self::Check(this, tok::kEllipsis) {
            let spread = Self::New_SpreadElement(this, Self::start_pos(this));
            Self::Advance(this);
            (*spread).argument = Self::ParseAssignment(this, false);
            if (*spread).argument.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            return Self::Finish_SpreadElement(this, spread) as *mut Expression;
        }
        Self::ParseAssignment(this, false)
    }

    pub unsafe fn ParseNewExpression(this: *mut Self) -> *mut Expression {
        let _guard = rt::scoped(DepthGuard::new(&raw mut (*this).depth_));
        if (*this).depth_ > kMaxDepth {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"Maximum nesting depth exceeded".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::Fail(this, t_1.live(), Self::start_pos(this));
            }
            return std::ptr::null_mut::<Expression>();
        }
        let start = Self::start_pos(this);
        Self::Advance(this); // new
        if Self::Eat(this, tok::kPeriod) {
            if !Self::CheckName(
                this,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"target".as_ptr(),
                    __size_: 6,
                    _of: std::marker::PhantomData,
                },
            ) {
                Self::FailUnexpected(this);
                return std::ptr::null_mut::<Expression>();
            }
            Self::Advance(this);
            let meta = Self::New_MetaProperty(this, start);
            (*meta).meta_kind = meta_property_kind::kNewTarget;
            return Self::Finish_MetaProperty(this, meta) as *mut Expression;
        }
        let new_expression = Self::New_NewExpression(this, start);
        let callee_start = Self::start_pos(this);
        let mut callee: *mut Expression = if Self::Check(this, tok::kNew) {
            Self::ParseNewExpression(this)
        } else if Self::Check(this, tok::kImport) {
            {
                rt::temp!(t_2, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_2.p(), c"Cannot use new with import".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::Fail(this, t_2.live(), Self::start_pos(this));
            }
            return std::ptr::null_mut::<Expression>();
        } else {
            Self::ParsePrimary(this)
        };
        if callee.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        callee = Self::ParseSubscripts(this, callee, callee_start, true);
        if callee.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        if (*callee).base.Is::<{ ChainExpression::kKind }>() {
            {
                rt::temp!(t_3, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_3.p(),
                    c"Invalid optional chain from new expression".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::Fail(this, t_3.live(), (*callee).base.start);
            }
            return std::ptr::null_mut::<Expression>();
        }
        (*new_expression).callee = callee;
        if Self::Check(this, tok::kLeftParen) && !Self::ParseArguments(this, &raw mut (*new_expression).arguments) {
            return std::ptr::null_mut::<Expression>();
        }
        Self::Finish_NewExpression(this, new_expression) as *mut Expression
    }

    pub unsafe fn ParseSuper(this: *mut Self) -> *mut Expression {
        let super_ = Self::New_Super(this, Self::start_pos(this));
        Self::Advance(this);
        if !Self::Check(this, tok::kLeftParen)
            && !Self::Check(this, tok::kPeriod)
            && !Self::Check(this, tok::kLeftBracket)
        {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"'super' keyword unexpected here".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::Fail(this, t_1.live(), (*super_).base.base.start);
            }
            return std::ptr::null_mut::<Expression>();
        }
        Self::Finish_Super(this, super_) as *mut Expression
    }

    pub unsafe fn ParseImportExpressionOrMeta(this: *mut Self) -> *mut Expression {
        let start = Self::start_pos(this);
        Self::Advance(this); // import
        let mut is_defer = false;
        if Self::Eat(this, tok::kPeriod) {
            if Self::CheckName(
                this,
                basic_string_view::<i8, char_traits_i8> {
                    __data_: c"defer".as_ptr(),
                    __size_: 5,
                    _of: std::marker::PhantomData,
                },
            ) {
                Self::Advance(this);
                is_defer = true;
            } else {
                if !Self::ExpectName(
                    this,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"meta".as_ptr(),
                        __size_: 4,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    return std::ptr::null_mut::<Expression>();
                }
                let meta = Self::New_MetaProperty(this, start);
                (*meta).meta_kind = meta_property_kind::kImportMeta;
                return Self::Finish_MetaProperty(this, meta) as *mut Expression;
            }
        }
        let import = Self::New_ImportExpression(this, start);
        (*import).is_defer = is_defer;
        if !Self::Expect(this, tok::kLeftParen) {
            return std::ptr::null_mut::<Expression>();
        }
        (*import).source = Self::ParseAssignment(this, false);
        if (*import).source.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        if Self::Eat(this, tok::kComma) && !Self::Check(this, tok::kRightParen) {
            (*import).options = Self::ParseAssignment(this, false);
            if (*import).options.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            Self::Eat(this, tok::kComma);
        }
        if !Self::Expect(this, tok::kRightParen) {
            return std::ptr::null_mut::<Expression>();
        }
        Self::Finish_ImportExpression(this, import) as *mut Expression
    }

    pub unsafe fn ParseNativeCall(this: *mut Self) -> *mut Expression {
        let call = Self::New_NativeCallExpression(this, Self::start_pos(this));
        Self::Advance(this); // %
        if !Self::Check(this, tok::kName) && !IsKeyword(Self::peek_type(this)) {
            Self::FailUnexpected(this);
            return std::ptr::null_mut::<Expression>();
        }
        (*call).name = Self::Intern(this, &raw const (*Self::cur(this)).value);
        Self::Advance(this);
        if !Self::ParseArguments(this, &raw mut (*call).arguments) {
            return std::ptr::null_mut::<Expression>();
        }
        Self::Finish_NativeCallExpression(this, call) as *mut Expression
    }

    pub unsafe fn ParsePrimary(this: *mut Self) -> *mut Expression {
        let start = Self::start_pos(this);
        match Self::peek_type(this) {
            tok::kThis => {
                Self::Advance(this);
                Self::Finish_ThisExpression(this, Self::New_ThisExpression(this, start)) as *mut Expression
            }
            tok::kNull => {
                Self::Advance(this);
                Self::Finish_NullLiteral(this, Self::New_NullLiteral(this, start)) as *mut Expression
            }
            tok::kTrue | tok::kFalse => {
                let literal = Self::New_BooleanLiteral(this, start);
                (*literal).value = Self::Check(this, tok::kTrue);
                Self::Advance(this);
                Self::Finish_BooleanLiteral(this, literal) as *mut Expression
            }
            tok::kNumber => {
                let literal = Self::New_NumericLiteral(this, start);
                (*literal).value = (*Self::cur(this)).number_value;
                (*literal).raw = Self::Slice(this, (*Self::cur(this)).start, (*Self::cur(this)).end);
                Self::Advance(this);
                Self::Finish_NumericLiteral(this, literal) as *mut Expression
            }
            tok::kBigInt => {
                let literal = Self::New_BigIntLiteral(this, start);
                (*literal).raw = Self::Slice(this, (*Self::cur(this)).start, (*Self::cur(this)).end);
                Self::Advance(this);
                Self::Finish_BigIntLiteral(this, literal) as *mut Expression
            }
            tok::kString => {
                let literal = Self::New_StringLiteral(this, start);
                <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(
                    &raw mut (*literal).value,
                    &raw const (*Self::cur(this)).value,
                );
                (*literal).raw = Self::Slice(this, (*Self::cur(this)).start, (*Self::cur(this)).end);
                Self::Advance(this);
                Self::Finish_StringLiteral(this, literal) as *mut Expression
            }
            tok::kDiv | tok::kAssignDiv => {
                if !Lexer::RescanAsRegExp(&raw mut (*this).lexer_) {
                    {
                        rt::temp!(t_1, basic_string<i8>);
                        if Lexer::has_error(&raw const (*this).lexer_) {
                            <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                                t_1.p(),
                                Lexer::error(&raw const (*this).lexer_),
                            );
                        } else {
                            <basic_string<i8>>::ctor_0(
                                t_1.p(),
                                c"Invalid regular expression".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                        }
                        Self::Fail(this, t_1.live(), start);
                    }
                    return std::ptr::null_mut::<Expression>();
                }
                let literal = Self::New_RegExpLiteral(this, start);
                (*literal).pattern = Self::Intern(this, &raw const (*Self::cur(this)).value);
                (*literal).regexp_flags = Self::Intern(this, &raw const (*Self::cur(this)).flags);
                Self::Advance(this);
                Self::Finish_RegExpLiteral(this, literal) as *mut Expression
            }
            tok::kTemplateHead | tok::kNoSubstitutionTemplate => Self::ParseTemplateLiteral(this, false),
            tok::kLeftParen => Self::ParseParenthesized(this),
            tok::kLeftBracket => Self::ParseArrayLiteral(this),
            tok::kLeftBrace => Self::ParseObjectLiteral(this),
            tok::kFunction => Self::ParseFunctionExpression(this, start, false),
            tok::kClass => {
                let cls = Self::New_ClassExpression(this, start);
                if !Self::ParseClass(
                    this,
                    if cls.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*cls).base_ClassData },
                    start,
                    true,
                ) {
                    return std::ptr::null_mut::<Expression>();
                }
                Self::Finish_ClassExpression(this, cls) as *mut Expression
            }
            tok::kNew => Self::ParseNewExpression(this),
            tok::kSuper => Self::ParseSuper(this),
            tok::kImport => Self::ParseImportExpressionOrMeta(this),
            tok::kMod => {
                if (*this).options_.allow_natives_syntax {
                    return Self::ParseNativeCall(this);
                }
                Self::FailUnexpected(this);
                std::ptr::null_mut::<Expression>()
            }
            tok::kName => {
                if Self::CheckName(
                    this,
                    basic_string_view::<i8, char_traits_i8> {
                        __data_: c"async".as_ptr(),
                        __size_: 5,
                        _of: std::marker::PhantomData,
                    },
                ) {
                    rt::local!(next, Token);
                    Self::PeekNext(next, this);
                    let _next = rt::guard(next);
                    if (*next).type_ == tok::kFunction && !(*next).newline_before {
                        Self::Advance(this); // async
                        return Self::ParseFunctionExpression(this, start, true);
                    }
                }
                Self::ParseIdentifierReference(this)
            }
            _ => {
                Self::FailUnexpected(this);
                std::ptr::null_mut::<Expression>()
            }
        }
    }

    pub unsafe fn ParseIdentifierReference(this: *mut Self) -> *mut Expression {
        if !Self::IsIdentifierToken(this) {
            Self::FailUnexpected(this);
            return std::ptr::null_mut::<Expression>();
        }
        let id = Self::New_Identifier(this, Self::start_pos(this));
        (*id).name = Self::Intern(this, &raw const (*Self::cur(this)).value);
        Self::Advance(this);
        Self::Finish_Identifier(this, id) as *mut Expression
    }

    /// any name incl. reserved words
    pub unsafe fn ParseIdentifierName(this: *mut Self) -> *mut Identifier {
        if !Self::Check(this, tok::kName) && !IsKeyword(Self::peek_type(this)) {
            Self::FailUnexpected(this);
            return std::ptr::null_mut::<Identifier>();
        }
        let id = Self::New_Identifier(this, Self::start_pos(this));
        (*id).name = Self::Intern(this, &raw const (*Self::cur(this)).value);
        Self::Advance(this);
        Self::Finish_Identifier(this, id)
    }

    pub unsafe fn ParseBindingIdentifier(this: *mut Self) -> *mut Identifier {
        if !Self::IsIdentifierToken(this) {
            Self::FailUnexpected(this);
            return std::ptr::null_mut::<Identifier>();
        }
        let id = Self::New_Identifier(this, Self::start_pos(this));
        (*id).name = Self::Intern(this, &raw const (*Self::cur(this)).value);
        Self::Advance(this);
        Self::Finish_Identifier(this, id)
    }

    /// Identifier / ObjectPattern / ArrayPattern
    pub unsafe fn ParseBindingPattern(this: *mut Self) -> *mut Expression {
        let _guard = rt::scoped(DepthGuard::new(&raw mut (*this).depth_));
        if (*this).depth_ > kMaxDepth {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"Maximum nesting depth exceeded".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::Fail(this, t_1.live(), Self::start_pos(this));
            }
            return std::ptr::null_mut::<Expression>();
        }
        let start = Self::start_pos(this);
        if Self::Check(this, tok::kLeftBracket) {
            let pattern = Self::New_ArrayPattern(this, start);
            Self::Advance(this);
            while !Self::Check(this, tok::kRightBracket) {
                if Self::has_error(this) {
                    return std::ptr::null_mut::<Expression>();
                }
                if Self::Check(this, tok::kComma) {
                    Self::Advance(this);
                    __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                        &raw mut (*pattern).elements,
                        std::ptr::null_mut::<Expression>(),
                    );
                    continue;
                }
                if Self::Check(this, tok::kEllipsis) {
                    let rest = Self::New_RestElement(this, Self::start_pos(this));
                    Self::Advance(this);
                    (*rest).argument = Self::ParseBindingPattern(this);
                    if (*rest).argument.is_null() {
                        return std::ptr::null_mut::<Expression>();
                    }
                    __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                        &raw mut (*pattern).elements,
                        Self::Finish_RestElement(this, rest) as *mut Expression,
                    );
                    if !Self::Check(this, tok::kRightBracket) {
                        Self::FailUnexpected(this);
                        return std::ptr::null_mut::<Expression>();
                    }
                    break;
                }
                let element = Self::ParseBindingElement(this);
                if element.is_null() {
                    return std::ptr::null_mut::<Expression>();
                }
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_7444b(&raw mut (*pattern).elements, element);
                if !Self::Check(this, tok::kRightBracket) && !Self::Expect(this, tok::kComma) {
                    return std::ptr::null_mut::<Expression>();
                }
            }
            if !Self::Expect(this, tok::kRightBracket) {
                return std::ptr::null_mut::<Expression>();
            }
            return Self::Finish_ArrayPattern(this, pattern) as *mut Expression;
        }
        if Self::Check(this, tok::kLeftBrace) {
            let pattern = Self::New_ObjectPattern(this, start);
            Self::Advance(this);
            while !Self::Check(this, tok::kRightBrace) {
                if Self::has_error(this) {
                    return std::ptr::null_mut::<Expression>();
                }
                if Self::Check(this, tok::kEllipsis) {
                    let rest = Self::New_RestElement(this, Self::start_pos(this));
                    Self::Advance(this);
                    (*rest).argument = Self::ParseBindingIdentifier(this) as *mut Expression;
                    if (*rest).argument.is_null() {
                        return std::ptr::null_mut::<Expression>();
                    }
                    __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                        &raw mut (*pattern).properties,
                        Self::Finish_RestElement(this, rest) as *mut Node,
                    );
                    if !Self::Check(this, tok::kRightBrace) {
                        Self::FailUnexpected(this);
                        return std::ptr::null_mut::<Expression>();
                    }
                    break;
                }
                let property = Self::New_Property(this, Self::start_pos(this));
                let mut computed = false;
                let key_is_plain_name = Self::Check(this, tok::kName);
                (*property).key = Self::ParsePropertyKey(this, &raw mut computed, false);
                if (*property).key.is_null() {
                    return std::ptr::null_mut::<Expression>();
                }
                (*property).computed = computed;
                if Self::Eat(this, tok::kColon) {
                    (*property).value = Self::ParseBindingElement(this);
                    if (*property).value.is_null() {
                        return std::ptr::null_mut::<Expression>();
                    }
                } else {
                    if !key_is_plain_name || computed {
                        Self::FailUnexpected(this);
                        return std::ptr::null_mut::<Expression>();
                    }
                    let key = Node::Cast::<Identifier>((*property).key as *mut Node);
                    if Self::IsReservedWordInContext(this, (*key).name) {
                        {
                            rt::temp!(t_2, basic_string<i8>);
                            <basic_string<i8>>::ctor_0(
                                t_2.p(),
                                c"Unexpected reserved word".as_ptr(),
                                rt::zeroed!(allocator<i8>),
                            );
                            Self::Fail(this, t_2.live(), (*key).base.base.start);
                        }
                        return std::ptr::null_mut::<Expression>();
                    }
                    (*property).shorthand = true;
                    let value = Self::New_Identifier(this, (*key).base.base.start);
                    (*value).name = (*key).name;
                    (*value).base.base.end = (*key).base.base.end;
                    if Self::Check(this, tok::kAssign) {
                        Self::Advance(this);
                        let with_default = Self::New_AssignmentPattern(this, (*key).base.base.start);
                        (*with_default).left = value as *mut Expression;
                        (*with_default).right = Self::ParseAssignment(this, false);
                        if (*with_default).right.is_null() {
                            return std::ptr::null_mut::<Expression>();
                        }
                        (*property).value = Self::Finish_AssignmentPattern(this, with_default) as *mut Expression;
                    } else {
                        (*property).value = value as *mut Expression;
                    }
                }
                __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                    &raw mut (*pattern).properties,
                    Self::Finish_Property(this, property) as *mut Node,
                );
                if !Self::Check(this, tok::kRightBrace) && !Self::Expect(this, tok::kComma) {
                    return std::ptr::null_mut::<Expression>();
                }
            }
            if !Self::Expect(this, tok::kRightBrace) {
                return std::ptr::null_mut::<Expression>();
            }
            return Self::Finish_ObjectPattern(this, pattern) as *mut Expression;
        }
        Self::ParseBindingIdentifier(this) as *mut Expression
    }

    /// pattern with optional default
    pub unsafe fn ParseBindingElement(this: *mut Self) -> *mut Expression {
        let start = Self::start_pos(this);
        let target = Self::ParseBindingPattern(this);
        if target.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        if !Self::Check(this, tok::kAssign) {
            return target;
        }
        Self::Advance(this);
        let pattern = Self::New_AssignmentPattern(this, start);
        (*pattern).left = target;
        (*pattern).right = Self::ParseAssignment(this, false);
        if (*pattern).right.is_null() {
            return std::ptr::null_mut::<Expression>();
        }
        Self::Finish_AssignmentPattern(this, pattern) as *mut Expression
    }

    pub unsafe fn ParseParenthesized(this: *mut Self) -> *mut Expression {
        let start = Self::start_pos(this);
        Self::Advance(this); // (
        let mut items = __Cr_vector_Expression_ptr_1a37f::new();
        let _items = rt::guard(&raw mut items);
        let mut has_rest = false;
        let mut trailing_comma = false;
        let mut trailing_comma_pos: i32 = -1;
        while !Self::Check(this, tok::kRightParen) {
            if Self::has_error(this) {
                return std::ptr::null_mut::<Expression>();
            }
            if Self::Check(this, tok::kEllipsis) {
                let spread = Self::New_SpreadElement(this, Self::start_pos(this));
                Self::Advance(this);
                (*spread).argument = Self::ParseBindingPattern(this);
                if (*spread).argument.is_null() {
                    return std::ptr::null_mut::<Expression>();
                }
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    &raw mut items,
                    Self::Finish_SpreadElement(this, spread) as *mut Expression,
                );
                has_rest = true;
                if !Self::Check(this, tok::kRightParen) {
                    Self::FailUnexpected(this);
                    return std::ptr::null_mut::<Expression>();
                }
                break;
            }
            let item = Self::ParseAssignment(this, false);
            if item.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_7444b(&raw mut items, item);
            if Self::Check(this, tok::kRightParen) {
                break;
            }
            trailing_comma_pos = Self::start_pos(this);
            if !Self::Expect(this, tok::kComma) {
                return std::ptr::null_mut::<Expression>();
            }
            trailing_comma = Self::Check(this, tok::kRightParen);
        }
        if !Self::Expect(this, tok::kRightParen) {
            return std::ptr::null_mut::<Expression>();
        }
        if Self::Check(this, tok::kArrow) && !(*Self::cur(this)).newline_before {
            Self::Advance(this); // =>
            return Self::ParseArrowFromParams(
                this,
                &mut rt::scoped(__Cr_vector_Expression_ptr_1a37f::__Cr_new_T_8c437(&raw mut items)).0,
                start,
                false,
            );
        }
        if __Cr_vector_Expression_ptr_1a37f::empty(&raw const items) || has_rest || trailing_comma {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_1.p(), c"Unexpected token".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::Fail(
                    this,
                    t_1.live(),
                    if has_rest || __Cr_vector_Expression_ptr_1a37f::empty(&raw const items) {
                        Self::prev_end(this)
                    } else {
                        trailing_comma_pos
                    },
                );
            }
            return std::ptr::null_mut::<Expression>();
        }
        if __Cr_vector_Expression_ptr_1a37f::size(&raw const items) == 1 {
            return *__Cr_vector_Expression_ptr_1a37f::op_index(&raw mut items, 0);
        }
        let sequence = Self::New_SequenceExpression(
            this,
            (**__Cr_vector_Expression_ptr_1a37f::op_index(&raw mut items, 0)).base.start,
        );
        __Cr_vector_Expression_ptr_1a37f::__Cr_op_assign_T_3184f(&raw mut (*sequence).expressions, &raw mut items);
        (*sequence).base.base.end =
            (**__Cr_vector_Expression_ptr_1a37f::back(&raw mut (*sequence).expressions)).base.end;
        sequence as *mut Expression
    }

    pub unsafe fn ParseArrayLiteral(this: *mut Self) -> *mut Expression {
        let array = Self::New_ArrayExpression(this, Self::start_pos(this));
        Self::Advance(this); // [
        while !Self::Check(this, tok::kRightBracket) {
            if Self::has_error(this) {
                return std::ptr::null_mut::<Expression>();
            }
            if Self::Check(this, tok::kComma) {
                Self::Advance(this);
                __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                    &raw mut (*array).elements,
                    std::ptr::null_mut::<Expression>(),
                );
                continue;
            }
            let element = Self::ParseSpreadOrAssignment(this);
            if element.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_7444b(&raw mut (*array).elements, element);
            if !Self::Check(this, tok::kRightBracket) && !Self::Expect(this, tok::kComma) {
                return std::ptr::null_mut::<Expression>();
            }
        }
        Self::Advance(this); // ]
        Self::Finish_ArrayExpression(this, array) as *mut Expression
    }

    pub unsafe fn ParseObjectLiteral(this: *mut Self) -> *mut Expression {
        let object = Self::New_ObjectExpression(this, Self::start_pos(this));
        Self::Advance(this); // {
        while !Self::Check(this, tok::kRightBrace) {
            if Self::has_error(this) {
                return std::ptr::null_mut::<Expression>();
            }
            let property = Self::ParseObjectProperty(this);
            if property.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_7444b(&raw mut (*object).properties, property);
            if !Self::Check(this, tok::kRightBrace) && !Self::Expect(this, tok::kComma) {
                return std::ptr::null_mut::<Expression>();
            }
        }
        Self::Advance(this); // }
        Self::Finish_ObjectExpression(this, object) as *mut Expression
    }

    pub unsafe fn ParseObjectProperty(this: *mut Self) -> *mut Node {
        let start = Self::start_pos(this);
        if Self::Check(this, tok::kEllipsis) {
            let spread = Self::New_SpreadElement(this, start);
            Self::Advance(this);
            (*spread).argument = Self::ParseAssignment(this, false);
            if (*spread).argument.is_null() {
                return std::ptr::null_mut::<Node>();
            }
            return Self::Finish_SpreadElement(this, spread) as *mut Node;
        }
        let property = Self::New_Property(this, start);
        let mut is_async = false;
        let mut is_generator = false;
        if Self::CheckName(
            this,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"get".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ) || Self::CheckName(
            this,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"set".as_ptr(),
                __size_: 3,
                _of: std::marker::PhantomData,
            },
        ) || Self::CheckName(
            this,
            basic_string_view::<i8, char_traits_i8> {
                __data_: c"async".as_ptr(),
                __size_: 5,
                _of: std::marker::PhantomData,
            },
        ) {
            rt::local!(next, Token);
            Self::PeekNext(next, this);
            let _next = rt::guard(next);
            let is_modifier = !((*next).type_ == tok::kComma
                || (*next).type_ == tok::kColon
                || (*next).type_ == tok::kLeftParen
                || (*next).type_ == tok::kRightBrace
                || (*next).type_ == tok::kAssign
                || (op_eq_i8_char_traits_i8_allocator_i8(&raw const (*Self::cur(this)).value, c"async".as_ptr())
                    && (*next).newline_before));
            if is_modifier {
                if op_eq_i8_char_traits_i8_allocator_i8(&raw const (*Self::cur(this)).value, c"get".as_ptr()) {
                    (*property).property_kind = property_kind::kGet;
                } else if op_eq_i8_char_traits_i8_allocator_i8(&raw const (*Self::cur(this)).value, c"set".as_ptr()) {
                    (*property).property_kind = property_kind::kSet;
                } else {
                    is_async = true;
                }
                Self::Advance(this);
            }
        }
        if Self::Check(this, tok::kMul) {
            is_generator = true;
            Self::Advance(this);
        }
        let mut computed = false;
        let key_is_plain_name = Self::Check(this, tok::kName);
        let key_start = Self::start_pos(this);
        (*property).key = Self::ParsePropertyKey(this, &raw mut computed, false);
        if (*property).key.is_null() {
            return std::ptr::null_mut::<Node>();
        }
        (*property).computed = computed;
        let is_accessor = (*property).property_kind != property_kind::kInit;
        if Self::Check(this, tok::kLeftParen) || is_accessor || is_async || is_generator {
            let fn_ = Self::New_FunctionExpression(this, key_start);
            (*fn_).base_FunctionData.is_async = is_async;
            (*fn_).base_FunctionData.is_generator = is_generator;
            if !Self::ParseFunctionRest(
                this,
                if fn_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*fn_).base_FunctionData },
                key_start,
                true,
                (*property).property_kind == property_kind::kGet,
                (*property).property_kind == property_kind::kSet,
                false,
            ) {
                return std::ptr::null_mut::<Node>();
            }
            (*property).value = Self::Finish_FunctionExpression(this, fn_) as *mut Expression;
            (*property).method = !is_accessor;
            return Self::Finish_Property(this, property) as *mut Node;
        }
        if Self::Eat(this, tok::kColon) {
            (*property).value = Self::ParseAssignment(this, false);
            if (*property).value.is_null() {
                return std::ptr::null_mut::<Node>();
            }
            return Self::Finish_Property(this, property) as *mut Node;
        }
        // Shorthand `{a}` or cover-initialized `{a = 1}` (only valid as a pattern).
        if !key_is_plain_name || computed {
            Self::FailUnexpected(this);
            return std::ptr::null_mut::<Node>();
        }
        let key = Node::Cast::<Identifier>((*property).key as *mut Node);
        if Self::IsReservedWordInContext(this, (*key).name) {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(t_1.p(), c"Unexpected reserved word".as_ptr(), rt::zeroed!(allocator<i8>));
                Self::Fail(this, t_1.live(), (*key).base.base.start);
            }
            return std::ptr::null_mut::<Node>();
        }
        (*property).shorthand = true;
        let value = Self::New_Identifier(this, (*key).base.base.start);
        (*value).name = (*key).name;
        (*value).base.base.end = (*key).base.base.end;
        if Self::Check(this, tok::kAssign) {
            Self::Advance(this);
            let with_default = Self::New_AssignmentPattern(this, (*key).base.base.start);
            (*with_default).left = value as *mut Expression;
            (*with_default).right = Self::ParseAssignment(this, false);
            if (*with_default).right.is_null() {
                return std::ptr::null_mut::<Node>();
            }
            (*property).value = Self::Finish_AssignmentPattern(this, with_default) as *mut Expression;
        } else {
            (*property).value = value as *mut Expression;
        }
        Self::Finish_Property(this, property) as *mut Node
    }

    pub unsafe fn ParseTemplateLiteral(this: *mut Self, mut tagged: bool) -> *mut Expression {
        let mut literal = Self::New_TemplateLiteral(this, Self::start_pos(this));
        let add_quasi =
            Parser_ParseTemplateLiteral_Lambda { this_: this, tagged: &raw mut tagged, literal: &raw mut literal };
        rt::local!(token, Token);
        Token::ctor_Token_ref(token, Self::cur(this));
        let _token = rt::guard(token);
        if !Parser_ParseTemplateLiteral_Lambda::call(&raw const add_quasi, token) {
            return std::ptr::null_mut::<Expression>();
        }
        if (*token).type_ == tok::kNoSubstitutionTemplate {
            Self::Advance(this);
            return Self::Finish_TemplateLiteral(this, literal) as *mut Expression;
        }
        Self::Advance(this); // past the head
        loop {
            if Self::has_error(this) {
                return std::ptr::null_mut::<Expression>();
            }
            let expression = Self::ParseExpression(this, false);
            if expression.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_7444b(&raw mut (*literal).expressions, expression);
            if !Self::Check(this, tok::kRightBrace) {
                Self::FailUnexpected(this);
                return std::ptr::null_mut::<Expression>();
            }
            if !Lexer::RescanAsTemplateContinuation(&raw mut (*this).lexer_) {
                {
                    rt::temp!(t_1, basic_string<i8>);
                    if Lexer::has_error(&raw const (*this).lexer_) {
                        <basic_string<i8>>::__Cr_ctor_string_ref_366d5(
                            t_1.p(),
                            Lexer::error(&raw const (*this).lexer_),
                        );
                    } else {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"Unterminated template".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                    }
                    Self::Fail(this, t_1.live(), Self::start_pos(this));
                }
                return std::ptr::null_mut::<Expression>();
            }
            Token::fast_op_assign_Token_ref_55e5a(token, Self::cur(this));
            if !Parser_ParseTemplateLiteral_Lambda::call(&raw const add_quasi, token) {
                return std::ptr::null_mut::<Expression>();
            }
            Self::Advance(this);
            if (*token).type_ == tok::kTemplateTail {
                break;
            }
        }
        Self::Finish_TemplateLiteral(this, literal) as *mut Expression
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Parser_ParseTemplateLiteral_Lambda {
    pub this_: *mut Parser,
    pub tagged: *mut bool,
    pub literal: *mut *mut TemplateLiteral,
}

impl Parser_ParseTemplateLiteral_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, token: *const Token) -> bool {
        let element = Parser::New_TemplateElement((*this).this_, (*token).start);
        let is_tail = (*token).type_ == tok::kNoSubstitutionTemplate || (*token).type_ == tok::kTemplateTail;
        // Strip the delimiters: a leading '`' or '}' and a trailing '`' or '${'.
        let raw_start = (*token).start.wrapping_add(1);
        let raw_end = (*token).end.wrapping_sub(if is_tail { 1 } else { 2 });
        (*element).raw = Parser::Slice((*this).this_, raw_start, raw_end);
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*element).cooked, &raw const (*token).value);
        (*element).cooked_valid = (*token).cooked_valid;
        (*element).tail = is_tail;
        if !*(*this).tagged && !(*token).cooked_valid {
            {
                rt::temp!(t_1, basic_string<i8>);
                Parser::Fail(
                    (*this).this_,
                    {
                        <basic_string<i8>>::ctor_0(
                            t_1.p(),
                            c"Invalid escape sequence in template".as_ptr(),
                            rt::zeroed!(allocator<i8>),
                        );
                        t_1.live()
                    },
                    (*token).start,
                );
            }
            return false;
        }
        (*element).base.end = (*token).end;
        vector_TemplateElement_ptr::__Cr_push_back_T_7444b(&raw mut (**(*this).literal).quasis, element);
        true
    }
}

impl Parser {
    pub unsafe fn ParseFunctionExpression(this: *mut Self, start: i32, is_async: bool) -> *mut Expression {
        let fn_ = Self::New_FunctionExpression(this, start);
        (*fn_).base_FunctionData.is_async = is_async;
        Self::Advance(this); // function
        (*fn_).base_FunctionData.is_generator = Self::Eat(this, tok::kMul);
        if !Self::Check(this, tok::kLeftParen) {
            // The name of a function expression is bound inside the function, so
            // yield/await keyword-ness follows the function's own kind.
            vector_FunctionState::__Cr_push_back_T_7444b(&raw mut (*this).function_stack_, (*this).function_state_);
            (*this).function_state_.is_async = is_async;
            (*this).function_state_.is_generator = (*fn_).base_FunctionData.is_generator;
            (*this).function_state_.in_static_block = false;
            (*fn_).base_FunctionData.name = Self::ParseBindingIdentifier(this);
            (*this).function_state_ = *vector_FunctionState::back(&raw mut (*this).function_stack_);
            vector_FunctionState::__Cr_pop_back_a6347(&raw mut (*this).function_stack_);
            if (*fn_).base_FunctionData.name.is_null() {
                return std::ptr::null_mut::<Expression>();
            }
        }
        if !Self::ParseFunctionRest(
            this,
            if fn_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*fn_).base_FunctionData },
            start,
            false,
            false,
            false,
            false,
        ) {
            return std::ptr::null_mut::<Expression>();
        }
        Self::Finish_FunctionExpression(this, fn_) as *mut Expression
    }

    // ---------------------------------------------------------------------------
    // Cover grammar

    pub unsafe fn IsValidSimpleAssignmentTarget(this: *const Self, expression: *mut Expression) -> bool {
        match (*expression).base.kind {
            // Web compat: V8 accepts `f() = 1`, `f() += 1`, `f()++` and
            // `for (f() in o)` in any mode and throws a ReferenceError at runtime.
            node_kind::kIdentifier | node_kind::kMemberExpression | node_kind::kCallExpression => true,
            _ => false,
        }
    }

    /// Cover grammar: reinterprets an expression as an assignment/binding
    /// pattern. Returns nullptr (with an error) if that is not possible.
    pub unsafe fn ToPattern(this: *mut Self, expression: *mut Expression, binding: bool) -> *mut Expression {
        let _guard = rt::scoped(DepthGuard::new(&raw mut (*this).depth_));
        if (*this).depth_ > kMaxDepth {
            {
                rt::temp!(t_1, basic_string<i8>);
                <basic_string<i8>>::ctor_0(
                    t_1.p(),
                    c"Maximum nesting depth exceeded".as_ptr(),
                    rt::zeroed!(allocator<i8>),
                );
                Self::Fail(this, t_1.live(), (*expression).base.start);
            }
            return std::ptr::null_mut::<Expression>();
        }
        match (*expression).base.kind {
            node_kind::kIdentifier => return expression,
            node_kind::kMemberExpression => 'switch: {
                if binding {
                    break 'switch;
                }
                return expression;
            }
            node_kind::kObjectPattern
            | node_kind::kArrayPattern
            | node_kind::kAssignmentPattern
            | node_kind::kRestElement => return expression,
            node_kind::kObjectExpression => {
                let object = Node::Cast::<ObjectExpression>(expression as *mut Node);
                let pattern = Self::New_ObjectPattern(this, (*object).base.base.start);
                (*pattern).base.base.end = (*object).base.base.end;
                let mut i: usize = 0;
                while i < __Cr_vector_Node_ptr_bfb49::size(&raw const (*object).properties) {
                    'next: {
                        let entry = *__Cr_vector_Node_ptr_bfb49::op_index(&raw mut (*object).properties, i);
                        let spread = Node::As::<SpreadElement, { SpreadElement::kKind }>(entry);
                        if !spread.is_null() {
                            if i.wrapping_add(1) != __Cr_vector_Node_ptr_bfb49::size(&raw const (*object).properties) {
                                {
                                    rt::temp!(t_2, basic_string<i8>);
                                    <basic_string<i8>>::ctor_0(
                                        t_2.p(),
                                        c"Rest element must be last element".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    Self::Fail(this, t_2.live(), (*spread).base.base.start);
                                }
                                return std::ptr::null_mut::<Expression>();
                            }
                            let rest = Self::New_RestElement(this, (*spread).base.base.start);
                            (*rest).base.base.end = (*spread).base.base.end;
                            (*rest).argument = Self::ToPattern(this, (*spread).argument, binding);
                            if (*rest).argument.is_null() {
                                return std::ptr::null_mut::<Expression>();
                            }
                            __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                                &raw mut (*pattern).properties,
                                &raw mut (*rest).base.base,
                            );
                            break 'next;
                        }
                        let property = Node::Cast::<Property>(entry);
                        if (*property).method || (*property).property_kind != property_kind::kInit {
                            {
                                rt::temp!(t_3, basic_string<i8>);
                                <basic_string<i8>>::ctor_0(
                                    t_3.p(),
                                    c"Invalid destructuring assignment target".as_ptr(),
                                    rt::zeroed!(allocator<i8>),
                                );
                                Self::Fail(this, t_3.live(), (*property).base.start);
                            }
                            return std::ptr::null_mut::<Expression>();
                        }
                        (*property).value = Self::ToPattern(this, (*property).value, binding);
                        if (*property).value.is_null() {
                            return std::ptr::null_mut::<Expression>();
                        }
                        __Cr_vector_Node_ptr_bfb49::__Cr_push_back_T_780bf(
                            &raw mut (*pattern).properties,
                            property as *mut Node,
                        );
                    }
                    i = i.wrapping_add(1);
                }
                return pattern as *mut Expression;
            }
            node_kind::kArrayExpression => {
                let array = Node::Cast::<ArrayExpression>(expression as *mut Node);
                let pattern = Self::New_ArrayPattern(this, (*array).base.base.start);
                (*pattern).base.base.end = (*array).base.base.end;
                let mut i: usize = 0;
                while i < __Cr_vector_Expression_ptr_1a37f::size(&raw const (*array).elements) {
                    'next: {
                        let element = *__Cr_vector_Expression_ptr_1a37f::op_index(&raw mut (*array).elements, i);
                        if element.is_null() {
                            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                                &raw mut (*pattern).elements,
                                std::ptr::null_mut::<Expression>(),
                            );
                            break 'next;
                        }
                        let spread = Node::As::<SpreadElement, { SpreadElement::kKind }>(element as *mut Node);
                        if !spread.is_null() {
                            if i.wrapping_add(1) != __Cr_vector_Expression_ptr_1a37f::size(&raw const (*array).elements)
                            {
                                {
                                    rt::temp!(t_4, basic_string<i8>);
                                    <basic_string<i8>>::ctor_0(
                                        t_4.p(),
                                        c"Rest element must be last element".as_ptr(),
                                        rt::zeroed!(allocator<i8>),
                                    );
                                    Self::Fail(this, t_4.live(), (*spread).base.base.start);
                                }
                                return std::ptr::null_mut::<Expression>();
                            }
                            let rest = Self::New_RestElement(this, (*spread).base.base.start);
                            (*rest).base.base.end = (*spread).base.base.end;
                            (*rest).argument = Self::ToPattern(this, (*spread).argument, binding);
                            if (*rest).argument.is_null() {
                                return std::ptr::null_mut::<Expression>();
                            }
                            __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_780bf(
                                &raw mut (*pattern).elements,
                                rest as *mut Expression,
                            );
                            break 'next;
                        }
                        let converted = Self::ToPattern(this, element, binding);
                        if converted.is_null() {
                            return std::ptr::null_mut::<Expression>();
                        }
                        __Cr_vector_Expression_ptr_1a37f::__Cr_push_back_T_7444b(
                            &raw mut (*pattern).elements,
                            converted,
                        );
                    }
                    i = i.wrapping_add(1);
                }
                return pattern as *mut Expression;
            }
            node_kind::kAssignmentExpression => 'switch: {
                let assignment = Node::Cast::<AssignmentExpression>(expression as *mut Node);
                if (*assignment).op != assign_op::kAssign {
                    break 'switch;
                }
                let pattern = Self::New_AssignmentPattern(this, (*assignment).base.base.start);
                (*pattern).base.base.end = (*assignment).base.base.end;
                (*pattern).left = Self::ToPattern(this, (*assignment).left, binding);
                if (*pattern).left.is_null() {
                    return std::ptr::null_mut::<Expression>();
                }
                (*pattern).right = (*assignment).right;
                return pattern as *mut Expression;
            }
            _ => {}
        }
        {
            rt::temp!(t_5, basic_string<i8>);
            <basic_string<i8>>::ctor_0(
                t_5.p(),
                if binding {
                    c"Invalid destructuring assignment target".as_ptr()
                } else {
                    c"Invalid left-hand side in assignment".as_ptr()
                },
                rt::zeroed!(allocator<i8>),
            );
            Self::Fail(this, t_5.live(), (*expression).base.start);
        }
        std::ptr::null_mut::<Expression>()
    }
}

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

impl rt::Destroy for ParseError {
    #[inline(always)]
    unsafe fn destroy(this: *mut ParseError) { ParseError::dtor(this) }
}

impl ParseError {
    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        <basic_string<i8>>::ctor(&raw mut (*this).message);
        (*this).position = -1;
        (*this).line = 0;
        (*this).column = 0;
    }

    #[inline]
    pub unsafe fn op_assign(this: *mut Self, p1: *const Self) -> *mut Self {
        <basic_string<i8>>::__Cr_op_assign_string_ref_d0e05(&raw mut (*this).message, &raw const (*p1).message);
        (*this).position = (*p1).position;
        (*this).line = (*p1).line;
        (*this).column = (*p1).column;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { <basic_string<i8>>::__Cr_dtor_8796b(&raw mut (*this).message); }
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
    pub tree_: *mut Tree,
    pub source_: basic_string_view<i8, char_traits_i8>,
    pub options_: ParseOptions,
    pub lexer_: Lexer,
    pub prev_token_end_: i32,
    pub failed_: bool,
    pub error_: ParseError,
    pub function_state_: Parser_FunctionState,
    pub function_stack_: vector_FunctionState,
    /// Nesting depth guard against pathological inputs.
    pub depth_: i32,
}

impl rt::Destroy for Parser {
    #[inline(always)]
    unsafe fn destroy(this: *mut Parser) { Parser::dtor(this) }
}

impl Parser {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_FunctionState::__Cr_dtor_6810b(&raw mut (*this).function_stack_);
        ParseError::dtor(&raw mut (*this).error_);
        Lexer::dtor(&raw mut (*this).lexer_);
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Parser_FunctionState {
    pub is_async: bool,
    pub is_generator: bool,
    pub is_arrow: bool,
    /// false at the top level
    pub in_function: bool,
    pub in_class_field_init: bool,
    pub in_static_block: bool,
    pub strict: bool,
}

impl Parser_FunctionState {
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
    pub unsafe fn cur(this: *const Self) -> *const Token { Lexer::current(&raw const (*this).lexer_) }

    #[inline]
    pub unsafe fn peek_type(this: *const Self) -> Tok { (*Lexer::current(&raw const (*this).lexer_)).type_ }

    #[inline]
    pub unsafe fn Check(this: *const Self, type_: Tok) -> bool { Self::peek_type(this) == type_ }

    #[inline]
    pub unsafe fn CheckName(this: *const Self, name: basic_string_view<i8, char_traits_i8>) -> bool {
        Self::peek_type(this) == tok::kName
            && !(*Self::cur(this)).has_escape
            && op_eq_i8_char_traits_i8_1(name, <basic_string<i8>>::to_string_view(&raw const (*Self::cur(this)).value))
    }

    #[inline]
    pub unsafe fn has_error(this: *const Self) -> bool { (*this).failed_ }

    #[inline]
    pub unsafe fn start_pos(this: *const Self) -> i32 { (*Self::cur(this)).start }

    #[inline]
    pub unsafe fn prev_end(this: *const Self) -> i32 { (*this).prev_token_end_ }

    /// True if `e` is an arrow function that was not wrapped in parentheses:
    /// nothing (no operator, subscript or `?`) may follow it. A parenthesized
    /// arrow ends before the `)` that was consumed after it.
    #[inline]
    pub unsafe fn IsBareArrow(this: *const Self, e: *const Expression) -> bool {
        (*e).base.Is::<{ ArrowFunctionExpression::kKind }>() && (*e).base.end == Self::prev_end(this)
    }

    #[inline]
    pub unsafe fn New_ArrayExpression(this: *mut Self, start: i32) -> *mut ArrayExpression {
        Tree::New_ArrayExpression((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_ArrayPattern(this: *mut Self, start: i32) -> *mut ArrayPattern {
        Tree::New_ArrayPattern((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_ArrowFunctionExpression(this: *mut Self, start: i32) -> *mut ArrowFunctionExpression {
        Tree::New_ArrowFunctionExpression((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_AssignmentExpression(this: *mut Self, start: i32) -> *mut AssignmentExpression {
        Tree::New_AssignmentExpression((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_AssignmentPattern(this: *mut Self, start: i32) -> *mut AssignmentPattern {
        Tree::New_AssignmentPattern((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_AwaitExpression(this: *mut Self, start: i32) -> *mut AwaitExpression {
        Tree::New_AwaitExpression((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_BigIntLiteral(this: *mut Self, start: i32) -> *mut BigIntLiteral {
        Tree::New_BigIntLiteral((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_BinaryExpression(this: *mut Self, start: i32) -> *mut BinaryExpression {
        Tree::New_BinaryExpression((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_BlockStatement(this: *mut Self, start: i32) -> *mut BlockStatement {
        Tree::New_BlockStatement((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_BooleanLiteral(this: *mut Self, start: i32) -> *mut BooleanLiteral {
        Tree::New_BooleanLiteral((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_BreakStatement(this: *mut Self, start: i32) -> *mut BreakStatement {
        Tree::New_BreakStatement((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_CallExpression(this: *mut Self, start: i32) -> *mut CallExpression {
        Tree::New_CallExpression((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_CatchClause(this: *mut Self, start: i32) -> *mut CatchClause {
        Tree::New_CatchClause((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_ChainExpression(this: *mut Self, start: i32) -> *mut ChainExpression {
        Tree::New_ChainExpression((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_ClassBody(this: *mut Self, start: i32) -> *mut ClassBody {
        Tree::New_ClassBody((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_ClassDeclaration(this: *mut Self, start: i32) -> *mut ClassDeclaration {
        Tree::New_ClassDeclaration((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_ClassExpression(this: *mut Self, start: i32) -> *mut ClassExpression {
        Tree::New_ClassExpression((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_ConditionalExpression(this: *mut Self, start: i32) -> *mut ConditionalExpression {
        Tree::New_ConditionalExpression((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_ContinueStatement(this: *mut Self, start: i32) -> *mut ContinueStatement {
        Tree::New_ContinueStatement((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_DebuggerStatement(this: *mut Self, start: i32) -> *mut DebuggerStatement {
        Tree::New_DebuggerStatement((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_DoWhileStatement(this: *mut Self, start: i32) -> *mut DoWhileStatement {
        Tree::New_DoWhileStatement((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_EmptyStatement(this: *mut Self, start: i32) -> *mut EmptyStatement {
        Tree::New_EmptyStatement((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_ExpressionStatement(this: *mut Self, start: i32) -> *mut ExpressionStatement {
        Tree::New_ExpressionStatement((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_ForInStatement(this: *mut Self, start: i32) -> *mut ForInStatement {
        Tree::New_ForInStatement((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_ForOfStatement(this: *mut Self, start: i32) -> *mut ForOfStatement {
        Tree::New_ForOfStatement((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_ForStatement(this: *mut Self, start: i32) -> *mut ForStatement {
        Tree::New_ForStatement((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_FunctionDeclaration(this: *mut Self, start: i32) -> *mut FunctionDeclaration {
        Tree::New_FunctionDeclaration((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_FunctionExpression(this: *mut Self, start: i32) -> *mut FunctionExpression {
        Tree::New_FunctionExpression((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_Identifier(this: *mut Self, start: i32) -> *mut Identifier {
        Tree::New_Identifier((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_IfStatement(this: *mut Self, start: i32) -> *mut IfStatement {
        Tree::New_IfStatement((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_ImportExpression(this: *mut Self, start: i32) -> *mut ImportExpression {
        Tree::New_ImportExpression((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_LabeledStatement(this: *mut Self, start: i32) -> *mut LabeledStatement {
        Tree::New_LabeledStatement((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_LogicalExpression(this: *mut Self, start: i32) -> *mut LogicalExpression {
        Tree::New_LogicalExpression((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_MemberExpression(this: *mut Self, start: i32) -> *mut MemberExpression {
        Tree::New_MemberExpression((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_MetaProperty(this: *mut Self, start: i32) -> *mut MetaProperty {
        Tree::New_MetaProperty((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_MethodDefinition(this: *mut Self, start: i32) -> *mut MethodDefinition {
        Tree::New_MethodDefinition((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_NativeCallExpression(this: *mut Self, start: i32) -> *mut NativeCallExpression {
        Tree::New_NativeCallExpression((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_NewExpression(this: *mut Self, start: i32) -> *mut NewExpression {
        Tree::New_NewExpression((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_NullLiteral(this: *mut Self, start: i32) -> *mut NullLiteral {
        Tree::New_NullLiteral((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_NumericLiteral(this: *mut Self, start: i32) -> *mut NumericLiteral {
        Tree::New_NumericLiteral((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_ObjectExpression(this: *mut Self, start: i32) -> *mut ObjectExpression {
        Tree::New_ObjectExpression((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_ObjectPattern(this: *mut Self, start: i32) -> *mut ObjectPattern {
        Tree::New_ObjectPattern((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_PrivateIdentifier(this: *mut Self, start: i32) -> *mut PrivateIdentifier {
        Tree::New_PrivateIdentifier((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_Program(this: *mut Self, start: i32) -> *mut Program {
        Tree::New_Program((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_Property(this: *mut Self, start: i32) -> *mut Property {
        Tree::New_Property((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_PropertyDefinition(this: *mut Self, start: i32) -> *mut PropertyDefinition {
        Tree::New_PropertyDefinition((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_RegExpLiteral(this: *mut Self, start: i32) -> *mut RegExpLiteral {
        Tree::New_RegExpLiteral((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_RestElement(this: *mut Self, start: i32) -> *mut RestElement {
        Tree::New_RestElement((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_ReturnStatement(this: *mut Self, start: i32) -> *mut ReturnStatement {
        Tree::New_ReturnStatement((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_SequenceExpression(this: *mut Self, start: i32) -> *mut SequenceExpression {
        Tree::New_SequenceExpression((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_SpreadElement(this: *mut Self, start: i32) -> *mut SpreadElement {
        Tree::New_SpreadElement((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_StaticBlock(this: *mut Self, start: i32) -> *mut StaticBlock {
        Tree::New_StaticBlock((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_StringLiteral(this: *mut Self, start: i32) -> *mut StringLiteral {
        Tree::New_StringLiteral((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_Super(this: *mut Self, start: i32) -> *mut Super { Tree::New_Super((*this).tree_, start, -1) }

    #[inline]
    pub unsafe fn New_SwitchCase(this: *mut Self, start: i32) -> *mut SwitchCase {
        Tree::New_SwitchCase((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_SwitchStatement(this: *mut Self, start: i32) -> *mut SwitchStatement {
        Tree::New_SwitchStatement((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_TaggedTemplateExpression(this: *mut Self, start: i32) -> *mut TaggedTemplateExpression {
        Tree::New_TaggedTemplateExpression((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_TemplateElement(this: *mut Self, start: i32) -> *mut TemplateElement {
        Tree::New_TemplateElement((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_TemplateLiteral(this: *mut Self, start: i32) -> *mut TemplateLiteral {
        Tree::New_TemplateLiteral((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_ThisExpression(this: *mut Self, start: i32) -> *mut ThisExpression {
        Tree::New_ThisExpression((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_ThrowStatement(this: *mut Self, start: i32) -> *mut ThrowStatement {
        Tree::New_ThrowStatement((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_TryStatement(this: *mut Self, start: i32) -> *mut TryStatement {
        Tree::New_TryStatement((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_UnaryExpression(this: *mut Self, start: i32) -> *mut UnaryExpression {
        Tree::New_UnaryExpression((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_UpdateExpression(this: *mut Self, start: i32) -> *mut UpdateExpression {
        Tree::New_UpdateExpression((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_VariableDeclaration(this: *mut Self, start: i32) -> *mut VariableDeclaration {
        Tree::New_VariableDeclaration((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_VariableDeclarator(this: *mut Self, start: i32) -> *mut VariableDeclarator {
        Tree::New_VariableDeclarator((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_WhileStatement(this: *mut Self, start: i32) -> *mut WhileStatement {
        Tree::New_WhileStatement((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_WithStatement(this: *mut Self, start: i32) -> *mut WithStatement {
        Tree::New_WithStatement((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn New_YieldExpression(this: *mut Self, start: i32) -> *mut YieldExpression {
        Tree::New_YieldExpression((*this).tree_, start, -1)
    }

    #[inline]
    pub unsafe fn Finish_ArrayExpression(this: *mut Self, node: *mut ArrayExpression) -> *mut ArrayExpression {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_ArrayPattern(this: *mut Self, node: *mut ArrayPattern) -> *mut ArrayPattern {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_ArrowFunctionExpression(
        this: *mut Self,
        node: *mut ArrowFunctionExpression,
    ) -> *mut ArrowFunctionExpression {
        (*node).base_Expression.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_AssignmentExpression(
        this: *mut Self,
        node: *mut AssignmentExpression,
    ) -> *mut AssignmentExpression {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_AssignmentPattern(this: *mut Self, node: *mut AssignmentPattern) -> *mut AssignmentPattern {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_AwaitExpression(this: *mut Self, node: *mut AwaitExpression) -> *mut AwaitExpression {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_BigIntLiteral(this: *mut Self, node: *mut BigIntLiteral) -> *mut BigIntLiteral {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_BinaryExpression(this: *mut Self, node: *mut BinaryExpression) -> *mut BinaryExpression {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_BlockStatement(this: *mut Self, node: *mut BlockStatement) -> *mut BlockStatement {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_BooleanLiteral(this: *mut Self, node: *mut BooleanLiteral) -> *mut BooleanLiteral {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_BreakStatement(this: *mut Self, node: *mut BreakStatement) -> *mut BreakStatement {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_CallExpression(this: *mut Self, node: *mut CallExpression) -> *mut CallExpression {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_CatchClause(this: *mut Self, node: *mut CatchClause) -> *mut CatchClause {
        (*node).base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_ChainExpression(this: *mut Self, node: *mut ChainExpression) -> *mut ChainExpression {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_ClassBody(this: *mut Self, node: *mut ClassBody) -> *mut ClassBody {
        (*node).base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_ClassDeclaration(this: *mut Self, node: *mut ClassDeclaration) -> *mut ClassDeclaration {
        (*node).base_Statement.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_ClassExpression(this: *mut Self, node: *mut ClassExpression) -> *mut ClassExpression {
        (*node).base_Expression.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_ConditionalExpression(
        this: *mut Self,
        node: *mut ConditionalExpression,
    ) -> *mut ConditionalExpression {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_ContinueStatement(this: *mut Self, node: *mut ContinueStatement) -> *mut ContinueStatement {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_DebuggerStatement(this: *mut Self, node: *mut DebuggerStatement) -> *mut DebuggerStatement {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_DoWhileStatement(this: *mut Self, node: *mut DoWhileStatement) -> *mut DoWhileStatement {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_EmptyStatement(this: *mut Self, node: *mut EmptyStatement) -> *mut EmptyStatement {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_ExpressionStatement(
        this: *mut Self,
        node: *mut ExpressionStatement,
    ) -> *mut ExpressionStatement {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_ForInStatement(this: *mut Self, node: *mut ForInStatement) -> *mut ForInStatement {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_ForOfStatement(this: *mut Self, node: *mut ForOfStatement) -> *mut ForOfStatement {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_ForStatement(this: *mut Self, node: *mut ForStatement) -> *mut ForStatement {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_FunctionDeclaration(
        this: *mut Self,
        node: *mut FunctionDeclaration,
    ) -> *mut FunctionDeclaration {
        (*node).base_Statement.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_FunctionExpression(this: *mut Self, node: *mut FunctionExpression) -> *mut FunctionExpression {
        (*node).base_Expression.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_Identifier(this: *mut Self, node: *mut Identifier) -> *mut Identifier {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_IfStatement(this: *mut Self, node: *mut IfStatement) -> *mut IfStatement {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_ImportExpression(this: *mut Self, node: *mut ImportExpression) -> *mut ImportExpression {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_LabeledStatement(this: *mut Self, node: *mut LabeledStatement) -> *mut LabeledStatement {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_LogicalExpression(this: *mut Self, node: *mut LogicalExpression) -> *mut LogicalExpression {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_MemberExpression(this: *mut Self, node: *mut MemberExpression) -> *mut MemberExpression {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_MetaProperty(this: *mut Self, node: *mut MetaProperty) -> *mut MetaProperty {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_MethodDefinition(this: *mut Self, node: *mut MethodDefinition) -> *mut MethodDefinition {
        (*node).base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_NativeCallExpression(
        this: *mut Self,
        node: *mut NativeCallExpression,
    ) -> *mut NativeCallExpression {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_NewExpression(this: *mut Self, node: *mut NewExpression) -> *mut NewExpression {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_NullLiteral(this: *mut Self, node: *mut NullLiteral) -> *mut NullLiteral {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_NumericLiteral(this: *mut Self, node: *mut NumericLiteral) -> *mut NumericLiteral {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_ObjectExpression(this: *mut Self, node: *mut ObjectExpression) -> *mut ObjectExpression {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_ObjectPattern(this: *mut Self, node: *mut ObjectPattern) -> *mut ObjectPattern {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_PrivateIdentifier(this: *mut Self, node: *mut PrivateIdentifier) -> *mut PrivateIdentifier {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_Property(this: *mut Self, node: *mut Property) -> *mut Property {
        (*node).base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_PropertyDefinition(this: *mut Self, node: *mut PropertyDefinition) -> *mut PropertyDefinition {
        (*node).base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_RegExpLiteral(this: *mut Self, node: *mut RegExpLiteral) -> *mut RegExpLiteral {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_RestElement(this: *mut Self, node: *mut RestElement) -> *mut RestElement {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_ReturnStatement(this: *mut Self, node: *mut ReturnStatement) -> *mut ReturnStatement {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_SequenceExpression(this: *mut Self, node: *mut SequenceExpression) -> *mut SequenceExpression {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_SpreadElement(this: *mut Self, node: *mut SpreadElement) -> *mut SpreadElement {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_StaticBlock(this: *mut Self, node: *mut StaticBlock) -> *mut StaticBlock {
        (*node).base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_StringLiteral(this: *mut Self, node: *mut StringLiteral) -> *mut StringLiteral {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_Super(this: *mut Self, node: *mut Super) -> *mut Super {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_SwitchCase(this: *mut Self, node: *mut SwitchCase) -> *mut SwitchCase {
        (*node).base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_SwitchStatement(this: *mut Self, node: *mut SwitchStatement) -> *mut SwitchStatement {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_TaggedTemplateExpression(
        this: *mut Self,
        node: *mut TaggedTemplateExpression,
    ) -> *mut TaggedTemplateExpression {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_TemplateLiteral(this: *mut Self, node: *mut TemplateLiteral) -> *mut TemplateLiteral {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_ThisExpression(this: *mut Self, node: *mut ThisExpression) -> *mut ThisExpression {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_ThrowStatement(this: *mut Self, node: *mut ThrowStatement) -> *mut ThrowStatement {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_TryStatement(this: *mut Self, node: *mut TryStatement) -> *mut TryStatement {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_UnaryExpression(this: *mut Self, node: *mut UnaryExpression) -> *mut UnaryExpression {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_UpdateExpression(this: *mut Self, node: *mut UpdateExpression) -> *mut UpdateExpression {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_VariableDeclaration(
        this: *mut Self,
        node: *mut VariableDeclaration,
    ) -> *mut VariableDeclaration {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_VariableDeclarator(this: *mut Self, node: *mut VariableDeclarator) -> *mut VariableDeclarator {
        (*node).base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_WhileStatement(this: *mut Self, node: *mut WhileStatement) -> *mut WhileStatement {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_WithStatement(this: *mut Self, node: *mut WithStatement) -> *mut WithStatement {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Finish_YieldExpression(this: *mut Self, node: *mut YieldExpression) -> *mut YieldExpression {
        (*node).base.base.end = Self::prev_end(this);
        node
    }

    #[inline]
    pub unsafe fn Intern(this: *mut Self, text: *const basic_string<i8>) -> basic_string_view<i8, char_traits_i8> {
        Tree::Intern((*this).tree_, <basic_string<i8>>::to_string_view(text))
    }

    #[inline]
    pub unsafe fn Slice(this: *const Self, start: i32, end: i32) -> basic_string_view<i8, char_traits_i8> {
        (*this).source_.__Cr_substr_usize_usize_const_620df(start as usize, end.wrapping_sub(start) as usize)
    }
}

// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/printer.cc, experimental/redline/fast/printer.h

use crate::experimental::redline::base::log::string_printf;
use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrayPattern, ArrowFunctionExpression, AssignmentExpression, AssignmentPattern, AwaitExpression,
    BigIntLiteral, BinaryExpression, BinaryOp, BlockStatement, BooleanLiteral, BreakStatement, CallExpression,
    CatchClause, ChainExpression, ClassBody, ClassData, ClassDeclaration, ClassExpression, ConditionalExpression,
    ContinueStatement, DoWhileStatement, EmptyStatement, Expression, ExpressionStatement, ForInStatement,
    ForOfStatement, ForStatement, FunctionData, FunctionDeclaration, FunctionExpression, Identifier, IfStatement,
    ImportExpression, LabeledStatement, LogicalExpression, LogicalOp, MemberExpression, MetaProperty, MetaPropertyKind,
    MethodDefinition, MethodKind, NativeCallExpression, NewExpression, Node, NodeKind, NumericLiteral,
    ObjectExpression, ObjectPattern, PrivateIdentifier, Program, Property, PropertyDefinition, PropertyKind,
    RegExpLiteral, RestElement, ReturnStatement, SequenceExpression, SpreadElement, Statement, StaticBlock,
    StringLiteral, SwitchCase, SwitchStatement, TaggedTemplateExpression, TemplateElement, TemplateLiteral,
    ThrowStatement, TryStatement, UnaryExpression, UnaryOp, UpdateExpression, UpdateOp, VariableDeclaration,
    VariableDeclarator, WhileStatement, WithStatement, YieldExpression, binary_precedence, logical_precedence,
    operator_text, operator_text_assign_op, operator_text_binary_op, operator_text_logical_op, operator_text_update_op,
    variable_kind_text,
};
use crate::experimental::redline::fast::lexer::{append_utf8, decode_utf8};
use crate::lib::iterator::{__wrap_iter, eq_wrap_iter_wrap_iter};
use crate::lib::math::{isinf_f64, isnan_f64};
use crate::lib::memory::allocator;
use crate::lib::string::{CharTraitsI8, basic_string};
use crate::lib::string_view::{basic_string_view, eq};
use crate::lib::vector::{
    VectorExpressionPtrAllocator, VectorNodePtrAllocator, VectorNodeSpan, VectorStatementPtrAllocator,
    VectorSwitchCase, VectorTemplateElement, VectorVariableDeclarator,
};
use crate::src::base::vector::Vector;
use crate::src::copies::lib::math::signbit_f64;
use crate::src::numbers::conversions::{DOUBLE_TO_STRING_MIN_BUFFER_SIZE, double_to_string_view};

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintOptions {
    /// Newlines and two-space indentation (otherwise everything on one line).
    pub pretty: bool,
    /// Append `// nN` comments with node ids after each statement.
    pub node_ids: bool,
}

impl PrintOptions {
    #[inline]
    pub unsafe fn new() -> Self { Self { pretty: true, node_ids: false } }
}

/// Output byte range of a printed node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeSpan {
    pub node_id: u32,
    pub start: i32,
    pub end: i32,
}

/// Expression precedence levels used by the printer (higher binds tighter).
#[repr(i32)]
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Precedence {
    PrecSequence = 0,
    /// assignment, arrow, yield
    PrecAssign = 1,
    PrecConditional = 2,
    PrecNullish = 3,
    PrecOr = 4,
    PrecAnd = 5,
    PrecBitOr = 6,
    PrecBitXor = 7,
    PrecBitAnd = 8,
    PrecEquality = 9,
    PrecRelational = 10,
    PrecShift = 11,
    PrecAdditive = 12,
    PrecMultiplicative = 13,
    PrecExponent = 14,
    PrecUnary = 15,
    PrecPostfix = 16,
    /// call, optional chain
    PrecCall = 18,
    /// member, new with arguments, tagged template
    PrecMember = 19,
    PrecPrimary = 20,
}

pub unsafe fn binary_prec(op: BinaryOp) -> i32 { 2i32.wrapping_add(binary_precedence(op)) }

pub unsafe fn logical_prec(op: LogicalOp) -> i32 { 2i32.wrapping_add(logical_precedence(op)) }

pub unsafe fn is_all_digits(text: basic_string_view<i8, CharTraitsI8>) -> bool {
    if text.empty() {
        return false;
    }
    for c in rt::values(text.begin().__i, text.end().__i) {
        if !(c >= b'0' as i8 && c <= b'9' as i8) && c as u8 != b'_' {
            return false;
        }
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Printer {
    pub options: *const PrintOptions,
    pub spans: *mut VectorNodeSpan,
    pub out: basic_string<i8>,
    pub indent: i32,
    pub no_in: bool,
}

impl Printer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { <basic_string<i8>>::destroy(&raw mut (*this).out); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanScope {
    pub printer: *mut Printer,
    pub node: *const Node,
    pub start: i32,
}

impl SpanScope {
    #[inline]
    pub unsafe fn new(printer: *mut Printer, node: *const Node) -> Self {
        Self { printer, node, start: <basic_string<i8>>::size(&raw const (*printer).out) as i32 }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*(*this).printer).spans.is_null() {
            VectorNodeSpan::push_back_move_move(
                (*(*this).printer).spans,
                NodeSpan {
                    node_id: (*(*this).node).id,
                    start: (*this).start,
                    end: <basic_string<i8>>::size(&raw const (*(*this).printer).out) as i32,
                },
            );
        }
    }
}

impl rt::Destroy for SpanScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpanScope) { SpanScope::destroy(this) }
}

/// Clears the "no `in`" restriction inside brackets/braces/function bodies.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowIn {
    pub printer: *mut Printer,
    pub saved: bool,
}

impl AllowIn {
    #[inline]
    pub unsafe fn new(printer: *mut Printer) -> Self {
        let this = Self { printer, saved: (*printer).no_in };
        (*this.printer).no_in = false;
        this
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) { (*(*this).printer).no_in = (*this).saved; }
}

impl rt::Destroy for AllowIn {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllowIn) { AllowIn::destroy(this) }
}

impl Printer {
    #[inline]
    pub unsafe fn construct(this: *mut Self, options: *const PrintOptions, spans: *mut VectorNodeSpan) {
        (*this).options = options;
        (*this).spans = spans;
        <basic_string<i8>>::construct(&raw mut (*this).out);
        (*this).indent = 0;
        (*this).no_in = false;
    }

    #[inline]
    pub unsafe fn finish(ret: *mut basic_string<i8>, this: *mut Self) {
        <basic_string<i8>>::construct_move(ret, &raw mut (*this).out);
    }

    #[inline]
    pub unsafe fn print_node(this: *mut Self, node: *const Node) {
        if (*node).is_expression() {
            Self::print_expression(this, Node::cast_const::<Expression>(node), Precedence::PrecSequence as i32);
        } else if (*node).is_statement() {
            Self::print_statement(this, Node::cast_const::<Statement>(node));
        } else {
            match (*node).kind {
                NodeKind::Program => {
                    Self::print_program(this, Node::cast_const::<Program>(node));
                }
                NodeKind::VariableDeclarator => {
                    Self::print_declarator(this, Node::cast_const::<VariableDeclarator>(node));
                }
                NodeKind::SwitchCase => {
                    Self::print_switch_case(this, Node::cast_const::<SwitchCase>(node));
                }
                NodeKind::CatchClause => {
                    Self::print_catch_clause(this, Node::cast_const::<CatchClause>(node));
                }
                NodeKind::Property => {
                    Self::print_property(this, Node::cast_const::<Property>(node));
                }
                NodeKind::ClassBody => {
                    Self::print_class_body(this, Node::cast_const::<ClassBody>(node));
                }
                NodeKind::MethodDefinition | NodeKind::PropertyDefinition | NodeKind::StaticBlock => {
                    Self::print_class_member(this, node);
                }
                NodeKind::TemplateElement => {
                    Self::emit(this, (*Node::cast_const::<TemplateElement>(node)).raw);
                }
                _ => {
                    Self::emit(
                        this,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"/* ? */".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        },
                    );
                }
            }
        }
    }

    #[inline]
    pub unsafe fn emit(this: *mut Self, text: basic_string_view<i8, CharTraitsI8>) {
        <basic_string<i8>>::append_string_view(&raw mut (*this).out, text);
    }

    #[inline]
    pub unsafe fn emit_i8(this: *mut Self, c: i8) { <basic_string<i8>>::push_back(&raw mut (*this).out, c); }

    #[inline]
    pub unsafe fn newline(this: *mut Self) {
        if !(*(*this).options).pretty {
            Self::emit_i8(this, b' ' as i8);
            return;
        }
        Self::emit_i8(this, b'\n' as i8);
        let mut i: i32 = 0;
        while i < (*this).indent {
            Self::emit(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"  ".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
            );
            i += 1;
        }
    }

    /// With PrintOptions::node_ids, simple statements get a trailing
    /// `// nN` comment and compound statements (blocks, loops, functions, ...)
    /// a leading `/*nN*/` marker, so that every statement id is visible.
    #[inline]
    pub unsafe fn is_simple_statement(kind: NodeKind) -> bool {
        match kind {
            NodeKind::ExpressionStatement
            | NodeKind::VariableDeclaration
            | NodeKind::ReturnStatement
            | NodeKind::ThrowStatement
            | NodeKind::BreakStatement
            | NodeKind::ContinueStatement
            | NodeKind::EmptyStatement
            | NodeKind::DebuggerStatement => true,
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn emit_leading_node_id(this: *mut Self, node: *const Node) {
        if (*(*this).options).node_ids && !Self::is_simple_statement((*node).kind) {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(t.p(), c"/*n%u*/ ".as_ptr(), rt::va!((*node).id));
                Self::emit(this, <basic_string<i8>>::to_string_view(t.live()));
            }
        }
    }

    #[inline]
    pub unsafe fn emit_trailing_node_id(this: *mut Self, node: *const Node) {
        if (*(*this).options).node_ids && Self::is_simple_statement((*node).kind) {
            {
                rt::temp!(t, basic_string<i8>);
                string_printf(t.p(), c"  // n%u".as_ptr(), rt::va!((*node).id));
                Self::emit(this, <basic_string<i8>>::to_string_view(t.live()));
            }
        }
    }

    // --- program & statements ---

    #[inline]
    pub unsafe fn print_program(this: *mut Self, program: *const Program) {
        let _span = rt::scoped(SpanScope::new(this, program as *const Node));
        let mut i: usize = 0;
        while i < VectorStatementPtrAllocator::size(&raw const (*program).body) {
            if i > 0 {
                Self::newline(this);
            }
            Self::print_statement(this, *VectorStatementPtrAllocator::index_const(&raw const (*program).body, i));
            i += 1;
        }
        if (*(*this).options).pretty && !VectorStatementPtrAllocator::empty(&raw const (*program).body) {
            Self::emit_i8(this, b'\n' as i8);
        }
    }

    #[inline]
    pub unsafe fn print_statement_list(this: *mut Self, statements: *const VectorStatementPtrAllocator) {
        (*this).indent = (*this).indent.wrapping_add(1);
        let mut begin = VectorStatementPtrAllocator::begin_const(statements);
        let end = VectorStatementPtrAllocator::end_const(statements);
        while !eq_wrap_iter_wrap_iter::<*mut Statement>(begin, end) {
            let statement = *begin.deref() as *const Statement;
            Self::newline(this);
            Self::print_statement(this, statement);
            __wrap_iter::<*const *mut Statement>::inc(&raw mut begin);
        }
        (*this).indent = (*this).indent.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn print_block(this: *mut Self, block: *const BlockStatement) {
        let _span = rt::scoped(SpanScope::new(this, &raw const (*block).base.base));
        let _allow_in = rt::scoped(AllowIn::new(this));
        Self::emit_i8(this, b'{' as i8);
        if VectorStatementPtrAllocator::empty(&raw const (*block).body) {
            Self::emit_i8(this, b'}' as i8);
            return;
        }
        Self::print_statement_list(this, &raw const (*block).body);
        Self::newline(this);
        Self::emit_i8(this, b'}' as i8);
    }

    /// Prints the body of if/loops/with/labeled statements.
    #[inline]
    pub unsafe fn print_body(this: *mut Self, body: *const Statement) {
        if (*body).base.is::<{ BlockStatement::KIND as u8 }>() {
            Self::emit_i8(this, b' ' as i8);
            Self::print_block(this, Node::cast_const::<BlockStatement>(body as *const Node));
            return;
        }
        if (*body).base.is::<{ EmptyStatement::KIND as u8 }>() {
            Self::emit_i8(this, b';' as i8);
            return;
        }
        (*this).indent = (*this).indent.wrapping_add(1);
        Self::newline(this);
        Self::print_statement(this, body);
        (*this).indent = (*this).indent.wrapping_sub(1);
    }

    /// True if `statement` ends with an `if` without `else` (so that an `else`
    /// following it would bind to the wrong `if`).
    #[inline]
    pub unsafe fn ends_with_dangling_if(mut statement: *const Statement) -> bool {
        while !statement.is_null() {
            match (*statement).base.kind {
                NodeKind::IfStatement => {
                    let if_statement = Node::cast_const::<IfStatement>(statement as *const Node);
                    if (*if_statement).alternate.is_null() {
                        return true;
                    }
                    statement = (*if_statement).alternate;
                }
                NodeKind::LabeledStatement => {
                    statement = (*Node::cast_const::<LabeledStatement>(statement as *const Node)).body;
                }
                NodeKind::WithStatement => {
                    statement = (*Node::cast_const::<WithStatement>(statement as *const Node)).body;
                }
                NodeKind::WhileStatement => {
                    statement = (*Node::cast_const::<WhileStatement>(statement as *const Node)).body;
                }
                NodeKind::ForStatement => {
                    statement = (*Node::cast_const::<ForStatement>(statement as *const Node)).body;
                }
                NodeKind::ForInStatement => {
                    statement = (*Node::cast_const::<ForInStatement>(statement as *const Node)).body;
                }
                NodeKind::ForOfStatement => {
                    statement = (*Node::cast_const::<ForOfStatement>(statement as *const Node)).body;
                }
                _ => return false,
            }
        }
        false
    }

    #[inline]
    pub unsafe fn print_statement(this: *mut Self, statement: *const Statement) {
        let _span = rt::scoped(SpanScope::new(this, statement as *const Node));
        Self::emit_leading_node_id(this, statement as *const Node);
        match (*statement).base.kind {
            NodeKind::ExpressionStatement => {
                let s = Node::cast_const::<ExpressionStatement>(statement as *const Node);
                if (*s).is_directive
                    && (*(*s).expression).base.is::<{ StringLiteral::KIND as u8 }>()
                    && !(*Node::cast::<StringLiteral>((*s).expression as *mut Node)).raw.empty()
                {
                    Self::emit(this, (*Node::cast::<StringLiteral>((*s).expression as *mut Node)).raw);
                } else if Self::starts_with_forbidden_token((*s).expression) {
                    Self::emit_i8(this, b'(' as i8);
                    {
                        let _allow_in = rt::scoped(AllowIn::new(this));
                        Self::print_expression(this, (*s).expression, Precedence::PrecSequence as i32);
                    }
                    Self::emit_i8(this, b')' as i8);
                } else {
                    Self::print_expression(this, (*s).expression, Precedence::PrecSequence as i32);
                }
                Self::emit_i8(this, b';' as i8);
            }
            NodeKind::BlockStatement => {
                Self::print_block(this, Node::cast_const::<BlockStatement>(statement as *const Node));
            }
            NodeKind::EmptyStatement => {
                Self::emit_i8(this, b';' as i8);
            }
            NodeKind::DebuggerStatement => {
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"debugger;".as_ptr(),
                        __size: 9,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            NodeKind::WithStatement => {
                let s = Node::cast_const::<WithStatement>(statement as *const Node);
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"with (".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                );
                Self::print_expression(this, (*s).object, Precedence::PrecSequence as i32);
                Self::emit_i8(this, b')' as i8);
                Self::print_body(this, (*s).body);
            }
            NodeKind::ReturnStatement => {
                let s = Node::cast_const::<ReturnStatement>(statement as *const Node);
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"return".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                );
                if !(*s).argument.is_null() {
                    Self::emit_i8(this, b' ' as i8);
                    Self::print_expression(this, (*s).argument, Precedence::PrecSequence as i32);
                }
                Self::emit_i8(this, b';' as i8);
            }
            NodeKind::LabeledStatement => {
                let s = Node::cast_const::<LabeledStatement>(statement as *const Node);
                Self::emit(this, (*(*s).label).name);
                Self::emit_i8(this, b':' as i8);
                if (*(*s).body).base.is::<{ BlockStatement::KIND as u8 }>() {
                    Self::emit_i8(this, b' ' as i8);
                    Self::print_block(this, Node::cast::<BlockStatement>((*s).body as *mut Node));
                } else {
                    Self::emit_i8(this, b' ' as i8);
                    Self::print_statement(this, (*s).body);
                }
            }
            NodeKind::BreakStatement => {
                let s = Node::cast_const::<BreakStatement>(statement as *const Node);
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"break".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                );
                if !(*s).label.is_null() {
                    Self::emit_i8(this, b' ' as i8);
                    Self::emit(this, (*(*s).label).name);
                }
                Self::emit_i8(this, b';' as i8);
            }
            NodeKind::ContinueStatement => {
                let s = Node::cast_const::<ContinueStatement>(statement as *const Node);
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"continue".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                );
                if !(*s).label.is_null() {
                    Self::emit_i8(this, b' ' as i8);
                    Self::emit(this, (*(*s).label).name);
                }
                Self::emit_i8(this, b';' as i8);
            }
            NodeKind::IfStatement => {
                let s = Node::cast_const::<IfStatement>(statement as *const Node);
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"if (".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                );
                Self::print_expression(this, (*s).test, Precedence::PrecSequence as i32);
                Self::emit_i8(this, b')' as i8);
                if !(*s).alternate.is_null()
                    && !(*(*s).consequent).base.is::<{ BlockStatement::KIND as u8 }>()
                    && Self::ends_with_dangling_if((*s).consequent)
                {
                    Self::emit(
                        this,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c" {".as_ptr(),
                            __size: 2,
                            _of: std::marker::PhantomData,
                        },
                    );
                    (*this).indent = (*this).indent.wrapping_add(1);
                    Self::newline(this);
                    Self::print_statement(this, (*s).consequent);
                    (*this).indent = (*this).indent.wrapping_sub(1);
                    Self::newline(this);
                    Self::emit_i8(this, b'}' as i8);
                } else {
                    Self::print_body(this, (*s).consequent);
                }
                if !(*s).alternate.is_null() {
                    if (*(*s).consequent).base.is::<{ BlockStatement::KIND as u8 }>() {
                        Self::emit_i8(this, b' ' as i8);
                    } else {
                        Self::newline(this);
                    }
                    Self::emit(
                        this,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"else".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        },
                    );
                    if (*(*s).alternate).base.is::<{ IfStatement::KIND as u8 }>() {
                        Self::emit_i8(this, b' ' as i8);
                        Self::print_statement(this, (*s).alternate);
                    } else {
                        Self::print_body(this, (*s).alternate);
                    }
                }
            }
            NodeKind::SwitchStatement => {
                let s = Node::cast_const::<SwitchStatement>(statement as *const Node);
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"switch (".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                );
                Self::print_expression(this, (*s).discriminant, Precedence::PrecSequence as i32);
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c") {".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                );
                (*this).indent = (*this).indent.wrapping_add(1);
                let mut begin = VectorSwitchCase::begin_const(&raw const (*s).cases);
                let end = VectorSwitchCase::end_const(&raw const (*s).cases);
                while !eq_wrap_iter_wrap_iter::<*mut SwitchCase>(begin, end) {
                    let switch_case = *begin.deref() as *const SwitchCase;
                    Self::newline(this);
                    Self::print_switch_case(this, switch_case);
                    __wrap_iter::<*const *mut SwitchCase>::inc(&raw mut begin);
                }
                (*this).indent = (*this).indent.wrapping_sub(1);
                Self::newline(this);
                Self::emit_i8(this, b'}' as i8);
            }
            NodeKind::ThrowStatement => {
                let s = Node::cast_const::<ThrowStatement>(statement as *const Node);
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"throw ".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                );
                Self::print_expression(this, (*s).argument, Precedence::PrecSequence as i32);
                Self::emit_i8(this, b';' as i8);
            }
            NodeKind::TryStatement => {
                let s = Node::cast_const::<TryStatement>(statement as *const Node);
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"try ".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                );
                Self::print_block(this, (*s).block);
                if !(*s).handler.is_null() {
                    Self::emit_i8(this, b' ' as i8);
                    Self::print_catch_clause(this, (*s).handler);
                }
                if !(*s).finalizer.is_null() {
                    Self::emit(
                        this,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c" finally ".as_ptr(),
                            __size: 9,
                            _of: std::marker::PhantomData,
                        },
                    );
                    Self::print_block(this, (*s).finalizer);
                }
            }
            NodeKind::WhileStatement => {
                let s = Node::cast_const::<WhileStatement>(statement as *const Node);
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"while (".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                );
                Self::print_expression(this, (*s).test, Precedence::PrecSequence as i32);
                Self::emit_i8(this, b')' as i8);
                Self::print_body(this, (*s).body);
            }
            NodeKind::DoWhileStatement => {
                let s = Node::cast_const::<DoWhileStatement>(statement as *const Node);
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"do".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                );
                Self::print_body(this, (*s).body);
                if (*(*s).body).base.is::<{ BlockStatement::KIND as u8 }>() {
                    Self::emit_i8(this, b' ' as i8);
                } else {
                    Self::newline(this);
                }
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"while (".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                );
                Self::print_expression(this, (*s).test, Precedence::PrecSequence as i32);
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c");".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            NodeKind::ForStatement => {
                let s = Node::cast_const::<ForStatement>(statement as *const Node);
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"for (".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                );
                if !(*s).init.is_null() {
                    let saved = (*this).no_in;
                    (*this).no_in = true;
                    if (*(*s).init).is::<{ VariableDeclaration::KIND as u8 }>() {
                        Self::print_variable_declaration(this, Node::cast::<VariableDeclaration>((*s).init), false);
                    } else {
                        Self::print_expression(
                            this,
                            Node::cast::<Expression>((*s).init),
                            Precedence::PrecSequence as i32,
                        );
                    }
                    (*this).no_in = saved;
                }
                Self::emit_i8(this, b';' as i8);
                if !(*s).test.is_null() {
                    Self::emit_i8(this, b' ' as i8);
                    Self::print_expression(this, (*s).test, Precedence::PrecSequence as i32);
                }
                Self::emit_i8(this, b';' as i8);
                if !(*s).update.is_null() {
                    Self::emit_i8(this, b' ' as i8);
                    Self::print_expression(this, (*s).update, Precedence::PrecSequence as i32);
                }
                Self::emit_i8(this, b')' as i8);
                Self::print_body(this, (*s).body);
            }
            NodeKind::ForInStatement => {
                let s = Node::cast_const::<ForInStatement>(statement as *const Node);
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"for (".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                );
                Self::print_for_each_left(this, (*s).left, false);
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c" in ".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                );
                Self::print_expression(this, (*s).right, Precedence::PrecSequence as i32);
                Self::emit_i8(this, b')' as i8);
                Self::print_body(this, (*s).body);
            }
            NodeKind::ForOfStatement => {
                let s = Node::cast_const::<ForOfStatement>(statement as *const Node);
                Self::emit(
                    this,
                    if (*s).is_await {
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"for await (".as_ptr(),
                            __size: 11,
                            _of: std::marker::PhantomData,
                        }
                    } else {
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"for (".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData,
                        }
                    },
                );
                Self::print_for_each_left(this, (*s).left, true);
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c" of ".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                );
                Self::print_expression(this, (*s).right, Precedence::PrecAssign as i32);
                Self::emit_i8(this, b')' as i8);
                Self::print_body(this, (*s).body);
            }
            NodeKind::FunctionDeclaration => {
                let p_ = Node::cast_const::<FunctionDeclaration>(statement as *const Node);
                Self::print_function(
                    this,
                    if p_.is_null() { std::ptr::null::<FunctionData>() } else { &raw const (*p_).base_function_data },
                    statement as *const Node,
                );
            }
            NodeKind::VariableDeclaration => {
                Self::print_variable_declaration(
                    this,
                    Node::cast_const::<VariableDeclaration>(statement as *const Node),
                    true,
                );
            }
            NodeKind::ClassDeclaration => {
                let p_ = Node::cast_const::<ClassDeclaration>(statement as *const Node);
                Self::print_class(
                    this,
                    if p_.is_null() { std::ptr::null::<ClassData>() } else { &raw const (*p_).base_class_data },
                    statement as *const Node,
                );
            }
            _ => {
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"/* unknown statement */;".as_ptr(),
                        __size: 24,
                        _of: std::marker::PhantomData,
                    },
                );
            }
        }
        Self::emit_trailing_node_id(this, statement as *const Node);
    }

    #[inline]
    pub unsafe fn print_for_each_left(this: *mut Self, left: *const Node, for_of: bool) {
        let saved = (*this).no_in;
        (*this).no_in = true;
        if (*left).is::<{ VariableDeclaration::KIND as u8 }>() {
            Self::print_variable_declaration(this, Node::cast_const::<VariableDeclaration>(left), false);
        } else {
            // `for (async of ...)` is forbidden, but `for ((async) of ...)` is
            // fine; the caller tells us whether this is a for-of head.
            let expression = Node::cast_const::<Expression>(left);
            let is_async_identifier = (*expression).base.is::<{ Identifier::KIND as u8 }>()
                && eq(
                    (*Node::cast_const::<Identifier>(expression as *const Node)).name,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"async".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                );
            if is_async_identifier && for_of {
                Self::emit_i8(this, b'(' as i8);
                Self::print_expression(this, expression, Precedence::PrecSequence as i32);
                Self::emit_i8(this, b')' as i8);
            } else {
                Self::print_expression(this, expression, Precedence::PrecCall as i32);
            }
        }
        (*this).no_in = saved;
    }

    #[inline]
    pub unsafe fn print_switch_case(this: *mut Self, switch_case: *const SwitchCase) {
        let _span = rt::scoped(SpanScope::new(this, switch_case as *const Node));
        if !(*switch_case).test.is_null() {
            Self::emit(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"case ".as_ptr(),
                    __size: 5,
                    _of: std::marker::PhantomData,
                },
            );
            Self::print_expression(this, (*switch_case).test, Precedence::PrecSequence as i32);
            Self::emit_i8(this, b':' as i8);
        } else {
            Self::emit(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"default:".as_ptr(),
                    __size: 8,
                    _of: std::marker::PhantomData,
                },
            );
        }
        Self::print_statement_list(this, &raw const (*switch_case).consequent);
    }

    #[inline]
    pub unsafe fn print_catch_clause(this: *mut Self, handler: *const CatchClause) {
        let _span = rt::scoped(SpanScope::new(this, handler as *const Node));
        Self::emit(
            this,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"catch".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        );
        if !(*handler).param.is_null() {
            Self::emit(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c" (".as_ptr(),
                    __size: 2,
                    _of: std::marker::PhantomData,
                },
            );
            Self::print_pattern(this, (*handler).param);
            Self::emit_i8(this, b')' as i8);
        }
        Self::emit_i8(this, b' ' as i8);
        Self::print_block(this, (*handler).body);
    }

    #[inline]
    pub unsafe fn print_variable_declaration(
        this: *mut Self,
        declaration: *const VariableDeclaration,
        with_semicolon: bool,
    ) {
        let _span = rt::scoped(SpanScope::new(this, &raw const (*declaration).base.base));
        Self::emit(
            this,
            basic_string_view::<i8, CharTraitsI8>::from_s(variable_kind_text((*declaration).declaration_kind)),
        );
        Self::emit_i8(this, b' ' as i8);
        let mut i: usize = 0;
        while i < VectorVariableDeclarator::size(&raw const (*declaration).declarations) {
            if i > 0 {
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c", ".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            Self::print_declarator(
                this,
                *VectorVariableDeclarator::index_const(&raw const (*declaration).declarations, i),
            );
            i += 1;
        }
        if with_semicolon {
            Self::emit_i8(this, b';' as i8);
        }
    }

    #[inline]
    pub unsafe fn print_declarator(this: *mut Self, declarator: *const VariableDeclarator) {
        let _span = rt::scoped(SpanScope::new(this, declarator as *const Node));
        Self::print_pattern(this, (*declarator).target);
        if !(*declarator).init.is_null() {
            Self::emit(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c" = ".as_ptr(),
                    __size: 3,
                    _of: std::marker::PhantomData,
                },
            );
            Self::print_expression(this, (*declarator).init, Precedence::PrecAssign as i32);
        }
    }

    // --- functions & classes ---

    #[inline]
    pub unsafe fn print_params(this: *mut Self, params: *const VectorExpressionPtrAllocator) {
        let _allow_in = rt::scoped(AllowIn::new(this));
        Self::emit_i8(this, b'(' as i8);
        let mut i: usize = 0;
        while i < VectorExpressionPtrAllocator::size(params) {
            if i > 0 {
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c", ".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            Self::print_pattern(this, *VectorExpressionPtrAllocator::index_const(params, i));
            i += 1;
        }
        Self::emit_i8(this, b')' as i8);
    }

    #[inline]
    pub unsafe fn print_function_body(this: *mut Self, body: *const BlockStatement) {
        let _allow_in = rt::scoped(AllowIn::new(this));
        Self::print_block(this, body);
    }

    #[inline]
    pub unsafe fn print_function(this: *mut Self, fn_: *const FunctionData, node: *const Node) {
        let _span = rt::scoped(SpanScope::new(this, node));
        if (*fn_).is_async {
            Self::emit(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"async ".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            );
        }
        Self::emit(
            this,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"function".as_ptr(),
                __size: 8,
                _of: std::marker::PhantomData,
            },
        );
        if (*fn_).is_generator {
            Self::emit_i8(this, b'*' as i8);
        }
        if !(*fn_).name.is_null() {
            Self::emit_i8(this, b' ' as i8);
            Self::emit(this, (*(*fn_).name).name);
        }
        Self::print_params(this, &raw const (*fn_).params);
        Self::emit_i8(this, b' ' as i8);
        Self::print_function_body(this, (*fn_).body);
    }

    #[inline]
    pub unsafe fn print_arrow(this: *mut Self, arrow: *const ArrowFunctionExpression) {
        if (*arrow).base_function_data.is_async {
            Self::emit(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c"async ".as_ptr(),
                    __size: 6,
                    _of: std::marker::PhantomData,
                },
            );
        }
        Self::print_params(this, &raw const (*arrow).base_function_data.params);
        Self::emit(
            this,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c" => ".as_ptr(),
                __size: 4,
                _of: std::marker::PhantomData,
            },
        );
        if !(*arrow).base_function_data.body.is_null() {
            Self::print_function_body(this, (*arrow).base_function_data.body);
            return;
        }
        let body = (*arrow).base_function_data.expression_body as *const Expression;
        if (*body).base.is::<{ ObjectExpression::KIND as u8 }>() || Self::starts_with_object_literal(body) {
            Self::emit_i8(this, b'(' as i8);
            let _allow_in = rt::scoped(AllowIn::new(this));
            Self::print_expression(this, body, Precedence::PrecSequence as i32);
            Self::emit_i8(this, b')' as i8);
        } else {
            Self::print_expression(this, body, Precedence::PrecAssign as i32);
        }
    }

    #[inline]
    pub unsafe fn print_class(this: *mut Self, cls: *const ClassData, node: *const Node) {
        let _span = rt::scoped(SpanScope::new(this, node));
        let _allow_in = rt::scoped(AllowIn::new(this));
        Self::emit(
            this,
            basic_string_view::<i8, CharTraitsI8> {
                __data: c"class".as_ptr(),
                __size: 5,
                _of: std::marker::PhantomData,
            },
        );
        if !(*cls).name.is_null() {
            Self::emit_i8(this, b' ' as i8);
            Self::emit(this, (*(*cls).name).name);
        }
        if !(*cls).super_class.is_null() {
            Self::emit(
                this,
                basic_string_view::<i8, CharTraitsI8> {
                    __data: c" extends ".as_ptr(),
                    __size: 9,
                    _of: std::marker::PhantomData,
                },
            );
            Self::print_expression(this, (*cls).super_class, Precedence::PrecCall as i32);
        }
        Self::emit_i8(this, b' ' as i8);
        Self::print_class_body(this, (*cls).body);
    }

    #[inline]
    pub unsafe fn print_class_body(this: *mut Self, body: *const ClassBody) {
        let _span = rt::scoped(SpanScope::new(this, body as *const Node));
        Self::emit_i8(this, b'{' as i8);
        if VectorNodePtrAllocator::empty(&raw const (*body).members) {
            Self::emit_i8(this, b'}' as i8);
            return;
        }
        (*this).indent = (*this).indent.wrapping_add(1);
        let mut begin = VectorNodePtrAllocator::begin_const(&raw const (*body).members);
        let end = VectorNodePtrAllocator::end_const(&raw const (*body).members);
        while !eq_wrap_iter_wrap_iter::<*mut Node>(begin, end) {
            let member = *begin.deref() as *const Node;
            Self::newline(this);
            Self::print_class_member(this, member);
            __wrap_iter::<*const *mut Node>::inc(&raw mut begin);
        }
        (*this).indent = (*this).indent.wrapping_sub(1);
        Self::newline(this);
        Self::emit_i8(this, b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_property_key(this: *mut Self, key: *const Expression, computed: bool) {
        if computed {
            Self::emit_i8(this, b'[' as i8);
            let _allow_in = rt::scoped(AllowIn::new(this));
            Self::print_expression(this, key, Precedence::PrecAssign as i32);
            Self::emit_i8(this, b']' as i8);
            return;
        }
        match (*key).base.kind {
            NodeKind::Identifier => {
                Self::emit(this, (*Node::cast_const::<Identifier>(key as *const Node)).name);
            }
            NodeKind::PrivateIdentifier => {
                Self::emit_i8(this, b'#' as i8);
                Self::emit(this, (*Node::cast_const::<PrivateIdentifier>(key as *const Node)).name);
            }
            NodeKind::StringLiteral => {
                Self::print_string_literal(this, Node::cast_const::<StringLiteral>(key as *const Node));
            }
            NodeKind::NumericLiteral => {
                Self::print_numeric_literal(this, Node::cast_const::<NumericLiteral>(key as *const Node), false);
            }
            NodeKind::BigIntLiteral => {
                Self::emit(this, (*Node::cast_const::<BigIntLiteral>(key as *const Node)).raw);
            }
            _ => {
                // Not a valid non-computed key; print computed to stay parseable.
                Self::emit_i8(this, b'[' as i8);
                Self::print_expression(this, key, Precedence::PrecAssign as i32);
                Self::emit_i8(this, b']' as i8);
            }
        }
    }

    #[inline]
    pub unsafe fn print_method_signature_and_body(this: *mut Self, fn_: *const FunctionExpression) {
        Self::print_params(this, &raw const (*fn_).base_function_data.params);
        Self::emit_i8(this, b' ' as i8);
        Self::print_function_body(this, (*fn_).base_function_data.body);
    }

    #[inline]
    pub unsafe fn print_class_member(this: *mut Self, member: *const Node) {
        let _span = rt::scoped(SpanScope::new(this, member));
        match (*member).kind {
            NodeKind::MethodDefinition => {
                let m = Node::cast_const::<MethodDefinition>(member);
                if (*m).is_static {
                    Self::emit(
                        this,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"static ".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        },
                    );
                }
                if matches!((*m).method_kind, MethodKind::Get) {
                    Self::emit(
                        this,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"get ".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        },
                    );
                }
                if matches!((*m).method_kind, MethodKind::Set) {
                    Self::emit(
                        this,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"set ".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        },
                    );
                }
                if (*(*m).value).base_function_data.is_async {
                    Self::emit(
                        this,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"async ".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        },
                    );
                }
                if (*(*m).value).base_function_data.is_generator {
                    Self::emit_i8(this, b'*' as i8);
                }
                Self::print_property_key(this, (*m).key, (*m).computed);
                Self::print_method_signature_and_body(this, (*m).value);
            }
            NodeKind::PropertyDefinition => {
                let p = Node::cast_const::<PropertyDefinition>(member);
                if (*p).is_static {
                    Self::emit(
                        this,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"static ".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        },
                    );
                }
                if (*p).is_auto_accessor {
                    Self::emit(
                        this,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"accessor ".as_ptr(),
                            __size: 9,
                            _of: std::marker::PhantomData,
                        },
                    );
                }
                Self::print_property_key(this, (*p).key, (*p).computed);
                if !(*p).value.is_null() {
                    Self::emit(
                        this,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c" = ".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData,
                        },
                    );
                    let _allow_in = rt::scoped(AllowIn::new(this));
                    Self::print_expression(this, (*p).value, Precedence::PrecAssign as i32);
                }
                Self::emit_i8(this, b';' as i8);
            }
            NodeKind::StaticBlock => {
                let block = Node::cast_const::<StaticBlock>(member);
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"static {".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                );
                Self::print_statement_list(this, &raw const (*block).body);
                Self::newline(this);
                Self::emit_i8(this, b'}' as i8);
            }
            _ => {
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"/* ? */;".as_ptr(),
                        __size: 8,
                        _of: std::marker::PhantomData,
                    },
                );
            }
        }
    }

    // --- object literal properties and patterns ---

    #[inline]
    pub unsafe fn print_property(this: *mut Self, property: *const Property) {
        let _span = rt::scoped(SpanScope::new(this, property as *const Node));
        if matches!((*property).property_kind, PropertyKind::Get | PropertyKind::Set) || (*property).method {
            let fn_ = Node::cast::<FunctionExpression>((*property).value as *mut Node);
            if matches!((*property).property_kind, PropertyKind::Get) {
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"get ".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            if matches!((*property).property_kind, PropertyKind::Set) {
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"set ".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            if (*fn_).base_function_data.is_async {
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"async ".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            if (*fn_).base_function_data.is_generator {
                Self::emit_i8(this, b'*' as i8);
            }
            Self::print_property_key(this, (*property).key, (*property).computed);
            Self::print_method_signature_and_body(this, fn_);
            return;
        }
        if (*property).shorthand && !(*property).computed && (*(*property).key).base.is::<{ Identifier::KIND as u8 }>()
        {
            // `{a}` or `{a = 1}` (in patterns).
            let with_default =
                Node::as_::<AssignmentPattern, { AssignmentPattern::KIND as u8 }>((*property).value as *mut Node);
            if !with_default.is_null() {
                let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>((*with_default).left as *mut Node);
                if !id.is_null() {
                    if eq((*id).name, (*Node::cast::<Identifier>((*property).key as *mut Node)).name) {
                        Self::emit(this, (*id).name);
                        Self::emit(
                            this,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c" = ".as_ptr(),
                                __size: 3,
                                _of: std::marker::PhantomData,
                            },
                        );
                        Self::print_expression(this, (*with_default).right, Precedence::PrecAssign as i32);
                        return;
                    }
                }
            } else {
                let id = Node::as_::<Identifier, { Identifier::KIND as u8 }>((*property).value as *mut Node);
                if !id.is_null() {
                    if eq((*id).name, (*Node::cast::<Identifier>((*property).key as *mut Node)).name) {
                        Self::emit(this, (*id).name);
                        return;
                    }
                }
            }
        }
        Self::print_property_key(this, (*property).key, (*property).computed);
        Self::emit(
            this,
            basic_string_view::<i8, CharTraitsI8> { __data: c": ".as_ptr(), __size: 2, _of: std::marker::PhantomData },
        );
        Self::print_pattern(this, (*property).value);
    }

    /// Prints a binding/assignment target (patterns or plain expressions).
    #[inline]
    pub unsafe fn print_pattern(this: *mut Self, pattern: *const Expression) {
        match (*pattern).base.kind {
            NodeKind::ObjectPattern => {
                let _span = rt::scoped(SpanScope::new(this, pattern as *const Node));
                let _allow_in = rt::scoped(AllowIn::new(this));
                let p = Node::cast_const::<ObjectPattern>(pattern as *const Node);
                Self::emit_i8(this, b'{' as i8);
                let mut i: usize = 0;
                while i < VectorNodePtrAllocator::size(&raw const (*p).properties) {
                    if i > 0 {
                        Self::emit(
                            this,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c", ".as_ptr(),
                                __size: 2,
                                _of: std::marker::PhantomData,
                            },
                        );
                    }
                    let entry = *VectorNodePtrAllocator::index_const(&raw const (*p).properties, i) as *const Node;
                    let rest = Node::as_const::<RestElement, { RestElement::KIND as u8 }>(entry);
                    if !rest.is_null() {
                        let _rest_span = rt::scoped(SpanScope::new(this, &raw const (*rest).base.base));
                        Self::emit(
                            this,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"...".as_ptr(),
                                __size: 3,
                                _of: std::marker::PhantomData,
                            },
                        );
                        Self::print_pattern(this, (*rest).argument);
                    } else {
                        Self::print_property(this, Node::cast_const::<Property>(entry));
                    }
                    i += 1;
                }
                Self::emit_i8(this, b'}' as i8);
            }
            NodeKind::ArrayPattern => {
                let _span = rt::scoped(SpanScope::new(this, pattern as *const Node));
                let _allow_in = rt::scoped(AllowIn::new(this));
                let p = Node::cast_const::<ArrayPattern>(pattern as *const Node);
                Self::emit_i8(this, b'[' as i8);
                let mut i: usize = 0;
                while i < VectorExpressionPtrAllocator::size(&raw const (*p).elements) {
                    'next: {
                        if i > 0 {
                            Self::emit(
                                this,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c", ".as_ptr(),
                                    __size: 2,
                                    _of: std::marker::PhantomData,
                                },
                            );
                        }
                        let element = *VectorExpressionPtrAllocator::index_const(&raw const (*p).elements, i)
                            as *const Expression;
                        if element.is_null() {
                            if i + 1 == VectorExpressionPtrAllocator::size(&raw const (*p).elements) {
                                Self::emit_i8(this, b',' as i8);
                            }
                            break 'next;
                        }
                        Self::print_pattern(this, element);
                    }
                    i += 1;
                }
                Self::emit_i8(this, b']' as i8);
            }
            NodeKind::RestElement => {
                let _span = rt::scoped(SpanScope::new(this, pattern as *const Node));
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"...".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                );
                Self::print_pattern(this, (*Node::cast_const::<RestElement>(pattern as *const Node)).argument);
            }
            NodeKind::AssignmentPattern => {
                let _span = rt::scoped(SpanScope::new(this, pattern as *const Node));
                let p = Node::cast_const::<AssignmentPattern>(pattern as *const Node);
                Self::print_pattern(this, (*p).left);
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c" = ".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                );
                Self::print_expression(this, (*p).right, Precedence::PrecAssign as i32);
            }
            _ => {
                Self::print_expression(this, pattern, Precedence::PrecAssign as i32);
            }
        }
    }

    // --- expressions ---

    #[inline]
    pub unsafe fn precedence_of(e: *const Expression) -> i32 {
        match (*e).base.kind {
            NodeKind::SequenceExpression => Precedence::PrecSequence as i32,
            NodeKind::AssignmentExpression | NodeKind::ArrowFunctionExpression | NodeKind::YieldExpression => {
                Precedence::PrecAssign as i32
            }
            NodeKind::ConditionalExpression => Precedence::PrecConditional as i32,
            NodeKind::LogicalExpression => logical_prec((*Node::cast_const::<LogicalExpression>(e as *const Node)).op),
            NodeKind::BinaryExpression => binary_prec((*Node::cast_const::<BinaryExpression>(e as *const Node)).op),
            NodeKind::UnaryExpression | NodeKind::AwaitExpression => Precedence::PrecUnary as i32,
            NodeKind::UpdateExpression => {
                (if (*Node::cast_const::<UpdateExpression>(e as *const Node)).prefix {
                    Precedence::PrecUnary
                } else {
                    Precedence::PrecPostfix
                }) as i32
            }
            NodeKind::CallExpression | NodeKind::ChainExpression | NodeKind::ImportExpression => {
                Precedence::PrecCall as i32
            }
            NodeKind::MemberExpression
            | NodeKind::NewExpression
            | NodeKind::TaggedTemplateExpression
            | NodeKind::MetaProperty => Precedence::PrecMember as i32,
            NodeKind::NumericLiteral => {
                (if (*Node::cast_const::<NumericLiteral>(e as *const Node)).value < 0.0
                    || signbit_f64((*Node::cast_const::<NumericLiteral>(e as *const Node)).value)
                {
                    Precedence::PrecUnary
                } else {
                    Precedence::PrecPrimary
                }) as i32
            }
            _ => Precedence::PrecPrimary as i32,
        }
    }

    /// Expression statements may not start with `{`, `function`, `class`,
    /// `async function` or `let [`.
    #[inline]
    pub unsafe fn starts_with_forbidden_token(mut e: *const Expression) -> bool {
        let mut parent: *const Expression = std::ptr::null::<Expression>();
        loop {
            match (*e).base.kind {
                NodeKind::ObjectExpression
                | NodeKind::ObjectPattern
                | NodeKind::FunctionExpression
                | NodeKind::ClassExpression => return true,
                NodeKind::Identifier => {
                    return eq(
                        (*Node::cast_const::<Identifier>(e as *const Node)).name,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"let".as_ptr(),
                            __size: 3,
                            _of: std::marker::PhantomData,
                        },
                    ) && !parent.is_null()
                        && (*parent).base.is::<{ MemberExpression::KIND as u8 }>()
                        && (*Node::cast_const::<MemberExpression>(parent as *const Node)).computed;
                }
                NodeKind::SequenceExpression => {
                    parent = e;
                    e = *VectorExpressionPtrAllocator::front_const(
                        &raw const (*Node::cast_const::<SequenceExpression>(e as *const Node)).expressions,
                    );
                }
                NodeKind::AssignmentExpression => {
                    parent = e;
                    e = (*Node::cast_const::<AssignmentExpression>(e as *const Node)).left;
                }
                NodeKind::ConditionalExpression => {
                    parent = e;
                    e = (*Node::cast_const::<ConditionalExpression>(e as *const Node)).test;
                }
                NodeKind::BinaryExpression => {
                    parent = e;
                    e = (*Node::cast_const::<BinaryExpression>(e as *const Node)).left;
                }
                NodeKind::LogicalExpression => {
                    parent = e;
                    e = (*Node::cast_const::<LogicalExpression>(e as *const Node)).left;
                }
                NodeKind::CallExpression => {
                    parent = e;
                    e = (*Node::cast_const::<CallExpression>(e as *const Node)).callee;
                }
                NodeKind::MemberExpression => {
                    parent = e;
                    e = (*Node::cast_const::<MemberExpression>(e as *const Node)).object;
                }
                NodeKind::TaggedTemplateExpression => {
                    parent = e;
                    e = (*Node::cast_const::<TaggedTemplateExpression>(e as *const Node)).tag;
                }
                NodeKind::ChainExpression => {
                    parent = e;
                    e = (*Node::cast_const::<ChainExpression>(e as *const Node)).expression;
                }
                NodeKind::UpdateExpression => {
                    if (*Node::cast_const::<UpdateExpression>(e as *const Node)).prefix {
                        return false;
                    }
                    parent = e;
                    e = (*Node::cast_const::<UpdateExpression>(e as *const Node)).argument;
                }
                _ => return false,
            }
        }
    }

    #[inline]
    pub unsafe fn starts_with_object_literal(mut e: *const Expression) -> bool {
        loop {
            match (*e).base.kind {
                NodeKind::ObjectExpression | NodeKind::ObjectPattern => return true,
                NodeKind::SequenceExpression => {
                    e = *VectorExpressionPtrAllocator::front_const(
                        &raw const (*Node::cast_const::<SequenceExpression>(e as *const Node)).expressions,
                    );
                }
                NodeKind::AssignmentExpression => {
                    e = (*Node::cast_const::<AssignmentExpression>(e as *const Node)).left;
                }
                NodeKind::ConditionalExpression => {
                    e = (*Node::cast_const::<ConditionalExpression>(e as *const Node)).test;
                }
                NodeKind::BinaryExpression => {
                    e = (*Node::cast_const::<BinaryExpression>(e as *const Node)).left;
                }
                NodeKind::LogicalExpression => {
                    e = (*Node::cast_const::<LogicalExpression>(e as *const Node)).left;
                }
                NodeKind::CallExpression => {
                    e = (*Node::cast_const::<CallExpression>(e as *const Node)).callee;
                }
                NodeKind::MemberExpression => {
                    e = (*Node::cast_const::<MemberExpression>(e as *const Node)).object;
                }
                NodeKind::TaggedTemplateExpression => {
                    e = (*Node::cast_const::<TaggedTemplateExpression>(e as *const Node)).tag;
                }
                NodeKind::ChainExpression => {
                    e = (*Node::cast_const::<ChainExpression>(e as *const Node)).expression;
                }
                NodeKind::UpdateExpression => {
                    if (*Node::cast_const::<UpdateExpression>(e as *const Node)).prefix {
                        return false;
                    }
                    e = (*Node::cast_const::<UpdateExpression>(e as *const Node)).argument;
                }
                _ => return false,
            }
        }
    }

    /// True if the member/call spine of a `new` callee contains a call, which
    /// would otherwise capture the `new` arguments.
    #[inline]
    pub unsafe fn new_callee_needs_parens(mut e: *const Expression) -> bool {
        loop {
            match (*e).base.kind {
                NodeKind::CallExpression | NodeKind::ChainExpression | NodeKind::ImportExpression => return true,
                NodeKind::MemberExpression => {
                    e = (*Node::cast_const::<MemberExpression>(e as *const Node)).object;
                }
                NodeKind::TaggedTemplateExpression => {
                    e = (*Node::cast_const::<TaggedTemplateExpression>(e as *const Node)).tag;
                }
                _ => return false,
            }
        }
    }

    #[inline]
    pub unsafe fn print_parenthesized(this: *mut Self, e: *const Expression) {
        Self::emit_i8(this, b'(' as i8);
        let _allow_in = rt::scoped(AllowIn::new(this));
        Self::print_expression(this, e, Precedence::PrecSequence as i32);
        Self::emit_i8(this, b')' as i8);
    }

    #[inline]
    pub unsafe fn print_expression(this: *mut Self, e: *const Expression, min_precedence: i32) {
        let _span = rt::scoped(SpanScope::new(this, e as *const Node));
        if Self::precedence_of(e) < min_precedence {
            Self::print_parenthesized(this, e);
            return;
        }
        match (*e).base.kind {
            NodeKind::Identifier => {
                Self::emit(this, (*Node::cast_const::<Identifier>(e as *const Node)).name);
            }
            NodeKind::PrivateIdentifier => {
                Self::emit_i8(this, b'#' as i8);
                Self::emit(this, (*Node::cast_const::<PrivateIdentifier>(e as *const Node)).name);
            }
            NodeKind::NullLiteral => {
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"null".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            NodeKind::BooleanLiteral => {
                Self::emit(
                    this,
                    if (*Node::cast_const::<BooleanLiteral>(e as *const Node)).value {
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"true".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        }
                    } else {
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"false".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData,
                        }
                    },
                );
            }
            NodeKind::NumericLiteral => {
                Self::print_numeric_literal(this, Node::cast_const::<NumericLiteral>(e as *const Node), true);
            }
            NodeKind::BigIntLiteral => {
                Self::emit(this, (*Node::cast_const::<BigIntLiteral>(e as *const Node)).raw);
            }
            NodeKind::StringLiteral => {
                Self::print_string_literal(this, Node::cast_const::<StringLiteral>(e as *const Node));
            }
            NodeKind::RegExpLiteral => {
                let r = Node::cast_const::<RegExpLiteral>(e as *const Node);
                Self::emit_i8(this, b'/' as i8);
                Self::emit(this, (*r).pattern);
                Self::emit_i8(this, b'/' as i8);
                Self::emit(this, (*r).regexp_flags);
            }
            NodeKind::ThisExpression => {
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"this".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            NodeKind::Super => {
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"super".as_ptr(),
                        __size: 5,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            NodeKind::ArrayExpression => {
                let a = Node::cast_const::<ArrayExpression>(e as *const Node);
                let _allow_in = rt::scoped(AllowIn::new(this));
                Self::emit_i8(this, b'[' as i8);
                let mut i: usize = 0;
                while i < VectorExpressionPtrAllocator::size(&raw const (*a).elements) {
                    'next: {
                        if i > 0 {
                            Self::emit(
                                this,
                                basic_string_view::<i8, CharTraitsI8> {
                                    __data: c", ".as_ptr(),
                                    __size: 2,
                                    _of: std::marker::PhantomData,
                                },
                            );
                        }
                        let element = *VectorExpressionPtrAllocator::index_const(&raw const (*a).elements, i)
                            as *const Expression;
                        if element.is_null() {
                            if i + 1 == VectorExpressionPtrAllocator::size(&raw const (*a).elements) {
                                Self::emit_i8(this, b',' as i8);
                            }
                            break 'next;
                        }
                        Self::print_expression(this, element, Precedence::PrecAssign as i32);
                    }
                    i += 1;
                }
                Self::emit_i8(this, b']' as i8);
            }
            NodeKind::ObjectExpression => {
                let o = Node::cast_const::<ObjectExpression>(e as *const Node);
                let _allow_in = rt::scoped(AllowIn::new(this));
                Self::emit_i8(this, b'{' as i8);
                let mut i: usize = 0;
                while i < VectorNodePtrAllocator::size(&raw const (*o).properties) {
                    if i > 0 {
                        Self::emit(
                            this,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c", ".as_ptr(),
                                __size: 2,
                                _of: std::marker::PhantomData,
                            },
                        );
                    }
                    let entry = *VectorNodePtrAllocator::index_const(&raw const (*o).properties, i) as *const Node;
                    let spread = Node::as_const::<SpreadElement, { SpreadElement::KIND as u8 }>(entry);
                    if !spread.is_null() {
                        let _spread_span = rt::scoped(SpanScope::new(this, &raw const (*spread).base.base));
                        Self::emit(
                            this,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"...".as_ptr(),
                                __size: 3,
                                _of: std::marker::PhantomData,
                            },
                        );
                        Self::print_expression(this, (*spread).argument, Precedence::PrecAssign as i32);
                    } else {
                        Self::print_property(this, Node::cast_const::<Property>(entry));
                    }
                    i += 1;
                }
                Self::emit_i8(this, b'}' as i8);
            }
            NodeKind::FunctionExpression => {
                let p_ = Node::cast_const::<FunctionExpression>(e as *const Node);
                Self::print_function(
                    this,
                    if p_.is_null() { std::ptr::null::<FunctionData>() } else { &raw const (*p_).base_function_data },
                    e as *const Node,
                );
            }
            NodeKind::ArrowFunctionExpression => {
                Self::print_arrow(this, Node::cast_const::<ArrowFunctionExpression>(e as *const Node));
            }
            NodeKind::ClassExpression => {
                let p_ = Node::cast_const::<ClassExpression>(e as *const Node);
                Self::print_class(
                    this,
                    if p_.is_null() { std::ptr::null::<ClassData>() } else { &raw const (*p_).base_class_data },
                    e as *const Node,
                );
            }
            NodeKind::UnaryExpression => {
                let u = Node::cast_const::<UnaryExpression>(e as *const Node);
                let op = operator_text((*u).op);
                Self::emit(this, basic_string_view::<i8, CharTraitsI8>::from_s(op));
                let keyword = matches!((*u).op, UnaryOp::Typeof | UnaryOp::Void | UnaryOp::Delete);
                let mut same_sign = false;
                let inner = Node::as_::<UnaryExpression, { UnaryExpression::KIND as u8 }>((*u).argument as *mut Node);
                if !inner.is_null() {
                    same_sign = (matches!((*u).op, UnaryOp::Minus) && matches!((*inner).op, UnaryOp::Minus))
                        || (matches!((*u).op, UnaryOp::Plus) && matches!((*inner).op, UnaryOp::Plus));
                } else {
                    let update =
                        Node::as_::<UpdateExpression, { UpdateExpression::KIND as u8 }>((*u).argument as *mut Node);
                    if !update.is_null() {
                        same_sign = (*update).prefix
                            && ((matches!((*u).op, UnaryOp::Minus) && matches!((*update).op, UpdateOp::Decrement))
                                || (matches!((*u).op, UnaryOp::Plus) && matches!((*update).op, UpdateOp::Increment)));
                    } else {
                        let number =
                            Node::as_::<NumericLiteral, { NumericLiteral::KIND as u8 }>((*u).argument as *mut Node);
                        if !number.is_null() {
                            same_sign = matches!((*u).op, UnaryOp::Minus) && signbit_f64((*number).value);
                        }
                    }
                }
                if keyword || same_sign {
                    Self::emit_i8(this, b' ' as i8);
                }
                Self::print_expression(this, (*u).argument, Precedence::PrecUnary as i32);
            }
            NodeKind::UpdateExpression => {
                let u = Node::cast_const::<UpdateExpression>(e as *const Node);
                if (*u).prefix {
                    Self::emit(this, basic_string_view::<i8, CharTraitsI8>::from_s(operator_text_update_op((*u).op)));
                    Self::print_expression(this, (*u).argument, Precedence::PrecUnary as i32);
                } else {
                    Self::print_expression(this, (*u).argument, Precedence::PrecPostfix as i32);
                    Self::emit(this, basic_string_view::<i8, CharTraitsI8>::from_s(operator_text_update_op((*u).op)));
                }
            }
            NodeKind::BinaryExpression => 'switch: {
                let b = Node::cast_const::<BinaryExpression>(e as *const Node);
                if matches!((*b).op, BinaryOp::In) && (*this).no_in {
                    Self::print_parenthesized(this, e);
                    break 'switch;
                }
                let prec = binary_prec((*b).op);
                if matches!((*b).op, BinaryOp::Exp) {
                    // Right-associative; a unary expression on the left is a syntax
                    // error without parentheses.
                    let left_parens = (*(*b).left).base.is::<{ UnaryExpression::KIND as u8 }>()
                        || (*(*b).left).base.is::<{ AwaitExpression::KIND as u8 }>();
                    if left_parens {
                        Self::print_parenthesized(this, (*b).left);
                    } else {
                        Self::print_expression(this, (*b).left, prec.wrapping_add(1));
                    }
                    Self::emit(
                        this,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c" ** ".as_ptr(),
                            __size: 4,
                            _of: std::marker::PhantomData,
                        },
                    );
                    Self::print_expression(this, (*b).right, prec);
                } else {
                    Self::print_expression(this, (*b).left, prec);
                    Self::emit_i8(this, b' ' as i8);
                    Self::emit(this, basic_string_view::<i8, CharTraitsI8>::from_s(operator_text_binary_op((*b).op)));
                    Self::emit_i8(this, b' ' as i8);
                    Self::print_expression(this, (*b).right, prec.wrapping_add(1));
                }
            }
            NodeKind::LogicalExpression => {
                let mut l = Node::cast_const::<LogicalExpression>(e as *const Node);
                let prec = logical_prec((*l).op);
                let needs_mixing_parens = PrintExpressionClosure { l: &raw mut l };
                if PrintExpressionClosure::call(&raw const needs_mixing_parens, (*l).left) {
                    Self::print_parenthesized(this, (*l).left);
                } else {
                    Self::print_expression(this, (*l).left, prec);
                }
                Self::emit_i8(this, b' ' as i8);
                Self::emit(this, basic_string_view::<i8, CharTraitsI8>::from_s(operator_text_logical_op((*l).op)));
                Self::emit_i8(this, b' ' as i8);
                if PrintExpressionClosure::call(&raw const needs_mixing_parens, (*l).right) {
                    Self::print_parenthesized(this, (*l).right);
                } else {
                    Self::print_expression(this, (*l).right, prec.wrapping_add(1));
                }
            }
            NodeKind::AssignmentExpression => {
                let a = Node::cast_const::<AssignmentExpression>(e as *const Node);
                Self::print_pattern(this, (*a).left);
                Self::emit_i8(this, b' ' as i8);
                Self::emit(this, basic_string_view::<i8, CharTraitsI8>::from_s(operator_text_assign_op((*a).op)));
                Self::emit_i8(this, b' ' as i8);
                Self::print_expression(this, (*a).right, Precedence::PrecAssign as i32);
            }
            NodeKind::MemberExpression => {
                let m = Node::cast_const::<MemberExpression>(e as *const Node);
                Self::print_member_object(this, (*m).object);
                if (*m).computed {
                    Self::emit(
                        this,
                        if (*m).optional {
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"?.[".as_ptr(),
                                __size: 3,
                                _of: std::marker::PhantomData,
                            }
                        } else {
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"[".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            }
                        },
                    );
                    let _allow_in = rt::scoped(AllowIn::new(this));
                    Self::print_expression(this, (*m).property, Precedence::PrecSequence as i32);
                    Self::emit_i8(this, b']' as i8);
                } else {
                    Self::emit(
                        this,
                        if (*m).optional {
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c"?.".as_ptr(),
                                __size: 2,
                                _of: std::marker::PhantomData,
                            }
                        } else {
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c".".as_ptr(),
                                __size: 1,
                                _of: std::marker::PhantomData,
                            }
                        },
                    );
                    let priv_ =
                        Node::as_::<PrivateIdentifier, { PrivateIdentifier::KIND as u8 }>((*m).property as *mut Node);
                    if !priv_.is_null() {
                        Self::emit_i8(this, b'#' as i8);
                        Self::emit(this, (*priv_).name);
                    } else {
                        Self::emit(this, (*Node::cast::<Identifier>((*m).property as *mut Node)).name);
                    }
                }
            }
            NodeKind::ConditionalExpression => {
                let c = Node::cast_const::<ConditionalExpression>(e as *const Node);
                Self::print_expression(this, (*c).test, Precedence::PrecNullish as i32);
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c" ? ".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                );
                {
                    let _allow_in = rt::scoped(AllowIn::new(this));
                    Self::print_expression(this, (*c).consequent, Precedence::PrecAssign as i32);
                }
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c" : ".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                );
                Self::print_expression(this, (*c).alternate, Precedence::PrecAssign as i32);
            }
            NodeKind::CallExpression => {
                let c = Node::cast_const::<CallExpression>(e as *const Node);
                if (*(*c).callee).base.is::<{ ChainExpression::KIND as u8 }>() {
                    Self::print_parenthesized(this, (*c).callee);
                } else {
                    Self::print_expression(this, (*c).callee, Precedence::PrecCall as i32);
                }
                if (*c).optional {
                    Self::emit(
                        this,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"?.".as_ptr(),
                            __size: 2,
                            _of: std::marker::PhantomData,
                        },
                    );
                }
                Self::print_arguments(this, &raw const (*c).arguments);
            }
            NodeKind::NewExpression => {
                let n = Node::cast_const::<NewExpression>(e as *const Node);
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"new ".as_ptr(),
                        __size: 4,
                        _of: std::marker::PhantomData,
                    },
                );
                if Self::new_callee_needs_parens((*n).callee) {
                    Self::print_parenthesized(this, (*n).callee);
                } else {
                    Self::print_expression(this, (*n).callee, Precedence::PrecMember as i32);
                }
                Self::print_arguments(this, &raw const (*n).arguments);
            }
            NodeKind::SequenceExpression => {
                let s = Node::cast_const::<SequenceExpression>(e as *const Node);
                let mut i: usize = 0;
                while i < VectorExpressionPtrAllocator::size(&raw const (*s).expressions) {
                    if i > 0 {
                        Self::emit(
                            this,
                            basic_string_view::<i8, CharTraitsI8> {
                                __data: c", ".as_ptr(),
                                __size: 2,
                                _of: std::marker::PhantomData,
                            },
                        );
                    }
                    Self::print_expression(
                        this,
                        *VectorExpressionPtrAllocator::index_const(&raw const (*s).expressions, i),
                        Precedence::PrecAssign as i32,
                    );
                    i += 1;
                }
            }
            NodeKind::YieldExpression => {
                let y = Node::cast_const::<YieldExpression>(e as *const Node);
                Self::emit(
                    this,
                    if (*y).delegate {
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"yield*".as_ptr(),
                            __size: 6,
                            _of: std::marker::PhantomData,
                        }
                    } else {
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"yield".as_ptr(),
                            __size: 5,
                            _of: std::marker::PhantomData,
                        }
                    },
                );
                if !(*y).argument.is_null() {
                    Self::emit_i8(this, b' ' as i8);
                    Self::print_expression(this, (*y).argument, Precedence::PrecAssign as i32);
                }
            }
            NodeKind::AwaitExpression => {
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"await ".as_ptr(),
                        __size: 6,
                        _of: std::marker::PhantomData,
                    },
                );
                Self::print_expression(
                    this,
                    (*Node::cast_const::<AwaitExpression>(e as *const Node)).argument,
                    Precedence::PrecUnary as i32,
                );
            }
            NodeKind::TemplateLiteral => {
                Self::print_template(this, Node::cast_const::<TemplateLiteral>(e as *const Node));
            }
            NodeKind::TaggedTemplateExpression => {
                let t = Node::cast_const::<TaggedTemplateExpression>(e as *const Node);
                if (*(*t).tag).base.is::<{ ChainExpression::KIND as u8 }>() {
                    Self::print_parenthesized(this, (*t).tag);
                } else {
                    Self::print_expression(this, (*t).tag, Precedence::PrecCall as i32);
                }
                Self::print_template(this, (*t).quasi);
            }
            NodeKind::MetaProperty => {
                Self::emit(
                    this,
                    if matches!(
                        (*Node::cast_const::<MetaProperty>(e as *const Node)).meta_kind,
                        MetaPropertyKind::NewTarget
                    ) {
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"new.target".as_ptr(),
                            __size: 10,
                            _of: std::marker::PhantomData,
                        }
                    } else {
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"import.meta".as_ptr(),
                            __size: 11,
                            _of: std::marker::PhantomData,
                        }
                    },
                );
            }
            NodeKind::ImportExpression => {
                let mut i = Node::cast_const::<ImportExpression>(e as *const Node);
                let _allow_in = rt::scoped(AllowIn::new(this));
                Self::emit(
                    this,
                    if (*i).is_defer {
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"import.defer(".as_ptr(),
                            __size: 13,
                            _of: std::marker::PhantomData,
                        }
                    } else {
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c"import(".as_ptr(),
                            __size: 7,
                            _of: std::marker::PhantomData,
                        }
                    },
                );
                Self::print_expression(this, (*i).source, Precedence::PrecAssign as i32);
                if !(*i).options.is_null() {
                    Self::emit(
                        this,
                        basic_string_view::<i8, CharTraitsI8> {
                            __data: c", ".as_ptr(),
                            __size: 2,
                            _of: std::marker::PhantomData,
                        },
                    );
                    Self::print_expression(this, (*i).options, Precedence::PrecAssign as i32);
                }
                Self::emit_i8(this, b')' as i8);
            }
            NodeKind::ChainExpression => {
                Self::print_expression(
                    this,
                    (*Node::cast_const::<ChainExpression>(e as *const Node)).expression,
                    Precedence::PrecCall as i32,
                );
            }
            NodeKind::SpreadElement => {
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"...".as_ptr(),
                        __size: 3,
                        _of: std::marker::PhantomData,
                    },
                );
                Self::print_expression(
                    this,
                    (*Node::cast_const::<SpreadElement>(e as *const Node)).argument,
                    Precedence::PrecAssign as i32,
                );
            }
            NodeKind::ObjectPattern | NodeKind::ArrayPattern | NodeKind::RestElement | NodeKind::AssignmentPattern => {
                Self::print_pattern(this, e);
            }
            NodeKind::NativeCallExpression => {
                let n = Node::cast_const::<NativeCallExpression>(e as *const Node);
                Self::emit_i8(this, b'%' as i8);
                Self::emit(this, (*n).name);
                Self::print_arguments(this, &raw const (*n).arguments);
            }
            _ => {
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"/* ? */".as_ptr(),
                        __size: 7,
                        _of: std::marker::PhantomData,
                    },
                );
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintExpressionClosure {
    pub l: *mut *const LogicalExpression,
}

impl PrintExpressionClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *const Expression) -> bool {
        let inner = Node::as_const::<LogicalExpression, { LogicalExpression::KIND as u8 }>(child as *const Node);
        if inner.is_null() {
            return false;
        }
        let outer_nullish = matches!((**(*this).l).op, LogicalOp::Nullish);
        let inner_nullish = matches!((*inner).op, LogicalOp::Nullish);
        outer_nullish != inner_nullish
    }
}

impl Printer {
    #[inline]
    pub unsafe fn print_member_object(this: *mut Self, object: *const Expression) {
        if (*object).base.is::<{ ChainExpression::KIND as u8 }>() {
            Self::print_parenthesized(this, object);
            return;
        }
        let number = Node::as_const::<NumericLiteral, { NumericLiteral::KIND as u8 }>(object as *const Node);
        if !number.is_null() {
            let raw = (*number).raw;
            if raw.empty() || is_all_digits(raw) {
                Self::print_parenthesized(this, object);
                return;
            }
        }
        Self::print_expression(this, object, Precedence::PrecCall as i32);
    }

    #[inline]
    pub unsafe fn print_arguments(this: *mut Self, arguments: *const VectorExpressionPtrAllocator) {
        let _allow_in = rt::scoped(AllowIn::new(this));
        Self::emit_i8(this, b'(' as i8);
        let mut i: usize = 0;
        while i < VectorExpressionPtrAllocator::size(arguments) {
            if i > 0 {
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c", ".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                );
            }
            Self::print_expression(
                this,
                *VectorExpressionPtrAllocator::index_const(arguments, i),
                Precedence::PrecAssign as i32,
            );
            i += 1;
        }
        Self::emit_i8(this, b')' as i8);
    }

    #[inline]
    pub unsafe fn print_template(this: *mut Self, t: *const TemplateLiteral) {
        let _span = rt::scoped(SpanScope::new(this, &raw const (*t).base.base));
        let _allow_in = rt::scoped(AllowIn::new(this));
        Self::emit_i8(this, b'`' as i8);
        let mut i: usize = 0;
        while i < VectorTemplateElement::size(&raw const (*t).quasis) {
            Self::emit(this, (**VectorTemplateElement::index_const(&raw const (*t).quasis, i)).raw);
            if i < VectorExpressionPtrAllocator::size(&raw const (*t).expressions) {
                Self::emit(
                    this,
                    basic_string_view::<i8, CharTraitsI8> {
                        __data: c"${".as_ptr(),
                        __size: 2,
                        _of: std::marker::PhantomData,
                    },
                );
                Self::print_expression(
                    this,
                    *VectorExpressionPtrAllocator::index_const(&raw const (*t).expressions, i),
                    Precedence::PrecSequence as i32,
                );
                Self::emit_i8(this, b'}' as i8);
            }
            i += 1;
        }
        Self::emit_i8(this, b'`' as i8);
    }

    #[inline]
    pub unsafe fn print_string_literal(this: *mut Self, s: *const StringLiteral) {
        if !(*s).raw.empty() {
            Self::emit(this, (*s).raw);
        } else {
            {
                rt::temp!(t, basic_string<i8>);
                quote_js_string(t.p(), <basic_string<i8>>::to_string_view(&raw const (*s).value));
                Self::emit(this, <basic_string<i8>>::to_string_view(t.live()));
            }
        }
    }

    #[inline]
    pub unsafe fn print_numeric_literal(this: *mut Self, n: *const NumericLiteral, allow_parens: bool) {
        if !(*n).raw.empty() {
            Self::emit(this, (*n).raw);
            return;
        }
        rt::object!(basic_string<i8>, text = number_to_js((*n).value));
        if *<basic_string<i8>>::index_mut(text, 0) as u8 == b'-' && allow_parens {
            Self::emit_i8(this, b'(' as i8);
            Self::emit(this, <basic_string<i8>>::to_string_view(text));
            Self::emit_i8(this, b')' as i8);
        } else {
            Self::emit(this, <basic_string<i8>>::to_string_view(text));
        }
    }
}

impl rt::Destroy for Printer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Printer) { Printer::destroy(this) }
}

/// Quotes a cooked (WTF-8) string as a double-quoted JS string literal.
pub unsafe fn quote_js_string(ret: *mut basic_string<i8>, value: basic_string_view<i8, CharTraitsI8>) {
    <basic_string<i8>>::construct(ret);
    let _out = rt::guard(ret);
    <basic_string<i8>>::reserve(ret, value.size().wrapping_add(2));
    <basic_string<i8>>::push_back(ret, b'"' as i8);
    let mut pos: usize = 0;
    while pos < value.size() {
        let mut length: usize = 0;
        let c = decode_utf8(value, pos, &raw mut length);
        pos = pos.wrapping_add(length);
        match c {
            34 /* '"' */ => {
                <basic_string<i8>>::add_assign_2(ret, c"\\\"".as_ptr());
            }
            92 /* '\\' */ => {
                <basic_string<i8>>::add_assign_2(ret, c"\\\\".as_ptr());
            }
            10 /* '\n' */ => {
                <basic_string<i8>>::add_assign_2(ret, c"\\n".as_ptr());
            }
            13 /* '\r' */ => {
                <basic_string<i8>>::add_assign_2(ret, c"\\r".as_ptr());
            }
            9 /* '\t' */ => {
                <basic_string<i8>>::add_assign_2(ret, c"\\t".as_ptr());
            }
            8 => {
                <basic_string<i8>>::add_assign_2(ret, c"\\b".as_ptr());
            }
            12 => {
                <basic_string<i8>>::add_assign_2(ret, c"\\f".as_ptr());
            }
            11 => {
                <basic_string<i8>>::add_assign_2(ret, c"\\v".as_ptr());
            }
            0 => {
                <basic_string<i8>>::add_assign_2(ret, c"\\0".as_ptr());
            }
            8232 => {
                <basic_string<i8>>::add_assign_2(ret, c"\\u2028".as_ptr());
            }
            8233 => {
                <basic_string<i8>>::add_assign_2(ret, c"\\u2029".as_ptr());
            }
            _ => {
                if c < 0x20 || c == 0x7F {
                    {
                        rt::temp!(t, basic_string<i8>);
                        string_printf(t.p(), c"\\x%02X".as_ptr(), rt::va!(c));
                        <basic_string<i8>>::add_assign(ret, t.live());
                    }
                } else if c >= 0xD800 && c <= 0xDFFF {
                    // Lone surrogate (WTF-8): must be escaped.
                    {
                        rt::temp!(t, basic_string<i8>);
                        string_printf(t.p(), c"\\u%04X".as_ptr(), rt::va!(c));
                        <basic_string<i8>>::add_assign(ret, t.live());
                    }
                } else if c < 0x80 {
                    <basic_string<i8>>::push_back(ret, c as i8);
                } else if c == 0xFFFD && length == 1 {
                    // Malformed input byte; escape it so the output is valid UTF-8.
                    {
                        rt::temp!(t, basic_string<i8>);
                        string_printf(t.p(), c"\\x%02X".as_ptr(), rt::va!(*value.index(pos.wrapping_sub(1)) as u8 as u32));
                        <basic_string<i8>>::add_assign(ret, t.live());
                    }
                } else {
                    append_utf8(ret, c);
                }
            }
        }
    }
    <basic_string<i8>>::push_back(ret, b'"' as i8);
    core::mem::forget(_out);
}

/// Shortest round-trip representation of a double as a JS numeric literal
/// (negative values get a leading '-').
pub unsafe fn number_to_js(ret: *mut basic_string<i8>, value: f64) {
    if isnan_f64(value) {
        <basic_string<i8>>::construct_with_s(ret, c"NaN".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    if isinf_f64(value) {
        <basic_string<i8>>::construct_with_s(
            ret,
            if value < 0.0 { c"-Infinity".as_ptr() } else { c"Infinity".as_ptr() },
            rt::zeroed!(allocator<i8>),
        );
        return;
    }
    if value == 0.0 {
        <basic_string<i8>>::construct_with_s(
            ret,
            if signbit_f64(value) { c"-0".as_ptr() } else { c"0".as_ptr() },
            rt::zeroed!(allocator<i8>),
        );
        return;
    }
    rt::local!(buffer, [i8; DOUBLE_TO_STRING_MIN_BUFFER_SIZE as usize]);
    let text = double_to_string_view(
        value,
        Vector::<i8>::with_data(buffer as *mut i8, size_of::<[i8; DOUBLE_TO_STRING_MIN_BUFFER_SIZE as usize]>()),
    );
    <basic_string<i8>>::construct_with_t(ret, text, rt::zeroed!(allocator<i8>));
}

/// Prints a FAST subtree as JavaScript source. The output re-parses to a tree
/// with identical semantics (parentheses are derived from precedence, ASI
/// hazards are avoided by always emitting semicolons).
pub unsafe fn print(ret: *mut basic_string<i8>, node: *const Node, options: *const PrintOptions) {
    print_with_spans(ret, node, options, std::ptr::null_mut::<VectorNodeSpan>());
}

pub unsafe fn print_with_spans(
    ret: *mut basic_string<i8>,
    node: *const Node,
    options: *const PrintOptions,
    spans: *mut VectorNodeSpan,
) {
    rt::object!(printer = Printer::construct(options, spans));
    if !node.is_null() {
        Printer::print_node(printer, node);
    }
    Printer::finish(ret, printer);
}

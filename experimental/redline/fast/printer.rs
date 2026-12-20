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
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::vector;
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

pub unsafe fn is_all_digits(text: string_view) -> bool {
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
    pub spans: *mut vector<NodeSpan, allocator<NodeSpan>>,
    pub out: string,
    pub indent: i32,
    pub no_in: bool,
}

impl Printer {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { string::destroy(&raw mut (*this).out); }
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
        Self { printer, node, start: string::size(&raw const (*printer).out) as i32 }
    }

    #[inline]
    pub unsafe fn destroy(this: *mut Self) {
        if !(*(*this).printer).spans.is_null() {
            vector::<NodeSpan, allocator<NodeSpan>>::push_back_move(
                (*(*this).printer).spans,
                NodeSpan {
                    node_id: (*(*this).node).id,
                    start: (*this).start,
                    end: string::size(&raw const (*(*this).printer).out) as i32,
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
    pub unsafe fn new(options: *const PrintOptions, spans: *mut vector<NodeSpan, allocator<NodeSpan>>) -> Self {
        Self { options, spans, out: string::new(), indent: 0, no_in: false }
    }

    #[inline]
    pub unsafe fn finish(ret: *mut string, this: *mut Self) { *ret = string::new_move(&raw mut (*this).out); }

    #[inline]
    pub unsafe fn print_node(this: *mut Self, node: *const Node) {
        if (*node).is_expression() {
            Self::print_expression(this, Node::cast::<Expression>(node), Precedence::PrecSequence as i32);
        } else if (*node).is_statement() {
            Self::print_statement(this, Node::cast::<Statement>(node));
        } else {
            match (*node).kind {
                NodeKind::Program => {
                    Self::print_program(this, Node::cast::<Program>(node));
                }
                NodeKind::VariableDeclarator => {
                    Self::print_declarator(this, Node::cast::<VariableDeclarator>(node));
                }
                NodeKind::SwitchCase => {
                    Self::print_switch_case(this, Node::cast::<SwitchCase>(node));
                }
                NodeKind::CatchClause => {
                    Self::print_catch_clause(this, Node::cast::<CatchClause>(node));
                }
                NodeKind::Property => {
                    Self::print_property(this, Node::cast::<Property>(node));
                }
                NodeKind::ClassBody => {
                    Self::print_class_body(this, Node::cast::<ClassBody>(node));
                }
                NodeKind::MethodDefinition | NodeKind::PropertyDefinition | NodeKind::StaticBlock => {
                    Self::print_class_member(this, node);
                }
                NodeKind::TemplateElement => {
                    Self::emit(this, (*Node::cast::<TemplateElement>(node)).raw);
                }
                _ => {
                    Self::emit(this, string_view::of(c"/* ? */"));
                }
            }
        }
    }

    #[inline]
    pub unsafe fn emit(this: *mut Self, text: string_view) { string::append_string_view(&raw mut (*this).out, text); }

    #[inline]
    pub unsafe fn emit_i8(this: *mut Self, c: i8) { string::push_back(&raw mut (*this).out, c); }

    #[inline]
    pub unsafe fn newline(this: *mut Self) {
        if !(*(*this).options).pretty {
            Self::emit_i8(this, b' ' as i8);
            return;
        }
        Self::emit_i8(this, b'\n' as i8);
        let mut i: i32 = 0;
        while i < (*this).indent {
            Self::emit(this, string_view::of(c"  "));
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
                rt::temp!(t, string);
                string_printf(t.p(), c"/*n%u*/ ".as_ptr(), rt::va!((*node).id));
                Self::emit(this, string::to_string_view(t.live()));
            }
        }
    }

    #[inline]
    pub unsafe fn emit_trailing_node_id(this: *mut Self, node: *const Node) {
        if (*(*this).options).node_ids && Self::is_simple_statement((*node).kind) {
            {
                rt::temp!(t, string);
                string_printf(t.p(), c"  // n%u".as_ptr(), rt::va!((*node).id));
                Self::emit(this, string::to_string_view(t.live()));
            }
        }
    }

    // --- program & statements ---

    #[inline]
    pub unsafe fn print_program(this: *mut Self, program: *const Program) {
        let _span = rt::scoped(SpanScope::new(this, program as *const Node));
        let mut i: usize = 0;
        while i < vector::<*mut Statement, allocator<*mut Statement>>::size(&raw const (*program).body) {
            if i > 0 {
                Self::newline(this);
            }
            Self::print_statement(
                this,
                *vector::<*mut Statement, allocator<*mut Statement>>::index(&raw const (*program).body, i),
            );
            i += 1;
        }
        if (*(*this).options).pretty
            && !vector::<*mut Statement, allocator<*mut Statement>>::empty(&raw const (*program).body)
        {
            Self::emit_i8(this, b'\n' as i8);
        }
    }

    #[inline]
    pub unsafe fn print_statement_list(
        this: *mut Self,
        statements: *const vector<*mut Statement, allocator<*mut Statement>>,
    ) {
        (*this).indent = (*this).indent.wrapping_add(1);
        let mut begin = vector::<*mut Statement, allocator<*mut Statement>>::begin(statements);
        let end = vector::<*mut Statement, allocator<*mut Statement>>::end(statements);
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
        if vector::<*mut Statement, allocator<*mut Statement>>::empty(&raw const (*block).body) {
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
            Self::print_block(this, Node::cast::<BlockStatement>(body as *const Node));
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
                    let if_statement = Node::cast::<IfStatement>(statement as *const Node);
                    if (*if_statement).alternate.is_null() {
                        return true;
                    }
                    statement = (*if_statement).alternate;
                }
                NodeKind::LabeledStatement => {
                    statement = (*Node::cast::<LabeledStatement>(statement as *const Node)).body;
                }
                NodeKind::WithStatement => {
                    statement = (*Node::cast::<WithStatement>(statement as *const Node)).body;
                }
                NodeKind::WhileStatement => {
                    statement = (*Node::cast::<WhileStatement>(statement as *const Node)).body;
                }
                NodeKind::ForStatement => {
                    statement = (*Node::cast::<ForStatement>(statement as *const Node)).body;
                }
                NodeKind::ForInStatement => {
                    statement = (*Node::cast::<ForInStatement>(statement as *const Node)).body;
                }
                NodeKind::ForOfStatement => {
                    statement = (*Node::cast::<ForOfStatement>(statement as *const Node)).body;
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
                let s = Node::cast::<ExpressionStatement>(statement as *const Node);
                if (*s).is_directive
                    && (*(*s).expression).base.is::<{ StringLiteral::KIND as u8 }>()
                    && !(*Node::cast_mut::<StringLiteral>((*s).expression as *mut Node)).raw.empty()
                {
                    Self::emit(this, (*Node::cast_mut::<StringLiteral>((*s).expression as *mut Node)).raw);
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
                Self::print_block(this, Node::cast::<BlockStatement>(statement as *const Node));
            }
            NodeKind::EmptyStatement => {
                Self::emit_i8(this, b';' as i8);
            }
            NodeKind::DebuggerStatement => {
                Self::emit(this, string_view::of(c"debugger;"));
            }
            NodeKind::WithStatement => {
                let s = Node::cast::<WithStatement>(statement as *const Node);
                Self::emit(this, string_view::of(c"with ("));
                Self::print_expression(this, (*s).object, Precedence::PrecSequence as i32);
                Self::emit_i8(this, b')' as i8);
                Self::print_body(this, (*s).body);
            }
            NodeKind::ReturnStatement => {
                let s = Node::cast::<ReturnStatement>(statement as *const Node);
                Self::emit(this, string_view::of(c"return"));
                if !(*s).argument.is_null() {
                    Self::emit_i8(this, b' ' as i8);
                    Self::print_expression(this, (*s).argument, Precedence::PrecSequence as i32);
                }
                Self::emit_i8(this, b';' as i8);
            }
            NodeKind::LabeledStatement => {
                let s = Node::cast::<LabeledStatement>(statement as *const Node);
                Self::emit(this, (*(*s).label).name);
                Self::emit_i8(this, b':' as i8);
                if (*(*s).body).base.is::<{ BlockStatement::KIND as u8 }>() {
                    Self::emit_i8(this, b' ' as i8);
                    Self::print_block(this, Node::cast_mut::<BlockStatement>((*s).body as *mut Node));
                } else {
                    Self::emit_i8(this, b' ' as i8);
                    Self::print_statement(this, (*s).body);
                }
            }
            NodeKind::BreakStatement => {
                let s = Node::cast::<BreakStatement>(statement as *const Node);
                Self::emit(this, string_view::of(c"break"));
                if !(*s).label.is_null() {
                    Self::emit_i8(this, b' ' as i8);
                    Self::emit(this, (*(*s).label).name);
                }
                Self::emit_i8(this, b';' as i8);
            }
            NodeKind::ContinueStatement => {
                let s = Node::cast::<ContinueStatement>(statement as *const Node);
                Self::emit(this, string_view::of(c"continue"));
                if !(*s).label.is_null() {
                    Self::emit_i8(this, b' ' as i8);
                    Self::emit(this, (*(*s).label).name);
                }
                Self::emit_i8(this, b';' as i8);
            }
            NodeKind::IfStatement => {
                let s = Node::cast::<IfStatement>(statement as *const Node);
                Self::emit(this, string_view::of(c"if ("));
                Self::print_expression(this, (*s).test, Precedence::PrecSequence as i32);
                Self::emit_i8(this, b')' as i8);
                if !(*s).alternate.is_null()
                    && !(*(*s).consequent).base.is::<{ BlockStatement::KIND as u8 }>()
                    && Self::ends_with_dangling_if((*s).consequent)
                {
                    Self::emit(this, string_view::of(c" {"));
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
                    Self::emit(this, string_view::of(c"else"));
                    if (*(*s).alternate).base.is::<{ IfStatement::KIND as u8 }>() {
                        Self::emit_i8(this, b' ' as i8);
                        Self::print_statement(this, (*s).alternate);
                    } else {
                        Self::print_body(this, (*s).alternate);
                    }
                }
            }
            NodeKind::SwitchStatement => {
                let s = Node::cast::<SwitchStatement>(statement as *const Node);
                Self::emit(this, string_view::of(c"switch ("));
                Self::print_expression(this, (*s).discriminant, Precedence::PrecSequence as i32);
                Self::emit(this, string_view::of(c") {"));
                (*this).indent = (*this).indent.wrapping_add(1);
                let mut begin = vector::<*mut SwitchCase, allocator<*mut SwitchCase>>::begin(&raw const (*s).cases);
                let end = vector::<*mut SwitchCase, allocator<*mut SwitchCase>>::end(&raw const (*s).cases);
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
                let s = Node::cast::<ThrowStatement>(statement as *const Node);
                Self::emit(this, string_view::of(c"throw "));
                Self::print_expression(this, (*s).argument, Precedence::PrecSequence as i32);
                Self::emit_i8(this, b';' as i8);
            }
            NodeKind::TryStatement => {
                let s = Node::cast::<TryStatement>(statement as *const Node);
                Self::emit(this, string_view::of(c"try "));
                Self::print_block(this, (*s).block);
                if !(*s).handler.is_null() {
                    Self::emit_i8(this, b' ' as i8);
                    Self::print_catch_clause(this, (*s).handler);
                }
                if !(*s).finalizer.is_null() {
                    Self::emit(this, string_view::of(c" finally "));
                    Self::print_block(this, (*s).finalizer);
                }
            }
            NodeKind::WhileStatement => {
                let s = Node::cast::<WhileStatement>(statement as *const Node);
                Self::emit(this, string_view::of(c"while ("));
                Self::print_expression(this, (*s).test, Precedence::PrecSequence as i32);
                Self::emit_i8(this, b')' as i8);
                Self::print_body(this, (*s).body);
            }
            NodeKind::DoWhileStatement => {
                let s = Node::cast::<DoWhileStatement>(statement as *const Node);
                Self::emit(this, string_view::of(c"do"));
                Self::print_body(this, (*s).body);
                if (*(*s).body).base.is::<{ BlockStatement::KIND as u8 }>() {
                    Self::emit_i8(this, b' ' as i8);
                } else {
                    Self::newline(this);
                }
                Self::emit(this, string_view::of(c"while ("));
                Self::print_expression(this, (*s).test, Precedence::PrecSequence as i32);
                Self::emit(this, string_view::of(c");"));
            }
            NodeKind::ForStatement => {
                let s = Node::cast::<ForStatement>(statement as *const Node);
                Self::emit(this, string_view::of(c"for ("));
                if !(*s).init.is_null() {
                    let saved = (*this).no_in;
                    (*this).no_in = true;
                    if (*(*s).init).is::<{ VariableDeclaration::KIND as u8 }>() {
                        Self::print_variable_declaration(this, Node::cast_mut::<VariableDeclaration>((*s).init), false);
                    } else {
                        Self::print_expression(
                            this,
                            Node::cast_mut::<Expression>((*s).init),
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
                let s = Node::cast::<ForInStatement>(statement as *const Node);
                Self::emit(this, string_view::of(c"for ("));
                Self::print_for_each_left(this, (*s).left, false);
                Self::emit(this, string_view::of(c" in "));
                Self::print_expression(this, (*s).right, Precedence::PrecSequence as i32);
                Self::emit_i8(this, b')' as i8);
                Self::print_body(this, (*s).body);
            }
            NodeKind::ForOfStatement => {
                let s = Node::cast::<ForOfStatement>(statement as *const Node);
                Self::emit(
                    this,
                    if (*s).is_await { string_view::of(c"for await (") } else { string_view::of(c"for (") },
                );
                Self::print_for_each_left(this, (*s).left, true);
                Self::emit(this, string_view::of(c" of "));
                Self::print_expression(this, (*s).right, Precedence::PrecAssign as i32);
                Self::emit_i8(this, b')' as i8);
                Self::print_body(this, (*s).body);
            }
            NodeKind::FunctionDeclaration => {
                let p_ = Node::cast::<FunctionDeclaration>(statement as *const Node);
                Self::print_function(
                    this,
                    if p_.is_null() {
                        std::ptr::null::<FunctionData>()
                    } else {
                        (p_ as *const u8).add(size_of::<Statement>()) as *const FunctionData
                    },
                    statement as *const Node,
                );
            }
            NodeKind::VariableDeclaration => {
                Self::print_variable_declaration(
                    this,
                    Node::cast::<VariableDeclaration>(statement as *const Node),
                    true,
                );
            }
            NodeKind::ClassDeclaration => {
                let p_ = Node::cast::<ClassDeclaration>(statement as *const Node);
                Self::print_class(
                    this,
                    if p_.is_null() {
                        std::ptr::null::<ClassData>()
                    } else {
                        (p_ as *const u8).add(size_of::<Statement>()) as *const ClassData
                    },
                    statement as *const Node,
                );
            }
            _ => {
                Self::emit(this, string_view::of(c"/* unknown statement */;"));
            }
        }
        Self::emit_trailing_node_id(this, statement as *const Node);
    }

    #[inline]
    pub unsafe fn print_for_each_left(this: *mut Self, left: *const Node, for_of: bool) {
        let saved = (*this).no_in;
        (*this).no_in = true;
        if (*left).is::<{ VariableDeclaration::KIND as u8 }>() {
            Self::print_variable_declaration(this, Node::cast::<VariableDeclaration>(left), false);
        } else {
            // `for (async of ...)` is forbidden, but `for ((async) of ...)` is
            // fine; the caller tells us whether this is a for-of head.
            let expression = Node::cast::<Expression>(left);
            let is_async_identifier = (*expression).base.is::<{ Identifier::KIND as u8 }>()
                && eq((*Node::cast::<Identifier>(expression as *const Node)).name, string_view::of(c"async"));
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
            Self::emit(this, string_view::of(c"case "));
            Self::print_expression(this, (*switch_case).test, Precedence::PrecSequence as i32);
            Self::emit_i8(this, b':' as i8);
        } else {
            Self::emit(this, string_view::of(c"default:"));
        }
        Self::print_statement_list(this, &raw const (*switch_case).consequent);
    }

    #[inline]
    pub unsafe fn print_catch_clause(this: *mut Self, handler: *const CatchClause) {
        let _span = rt::scoped(SpanScope::new(this, handler as *const Node));
        Self::emit(this, string_view::of(c"catch"));
        if !(*handler).param.is_null() {
            Self::emit(this, string_view::of(c" ("));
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
        Self::emit(this, string_view::from_s(variable_kind_text((*declaration).declaration_kind)));
        Self::emit_i8(this, b' ' as i8);
        let mut i: usize = 0;
        while i < vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::size(
            &raw const (*declaration).declarations,
        ) {
            if i > 0 {
                Self::emit(this, string_view::of(c", "));
            }
            Self::print_declarator(
                this,
                *vector::<*mut VariableDeclarator, allocator<*mut VariableDeclarator>>::index(
                    &raw const (*declaration).declarations,
                    i,
                ),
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
            Self::emit(this, string_view::of(c" = "));
            Self::print_expression(this, (*declarator).init, Precedence::PrecAssign as i32);
        }
    }

    // --- functions & classes ---

    #[inline]
    pub unsafe fn print_params(this: *mut Self, params: *const vector<*mut Expression, allocator<*mut Expression>>) {
        let _allow_in = rt::scoped(AllowIn::new(this));
        Self::emit_i8(this, b'(' as i8);
        let mut i: usize = 0;
        while i < vector::<*mut Expression, allocator<*mut Expression>>::size(params) {
            if i > 0 {
                Self::emit(this, string_view::of(c", "));
            }
            Self::print_pattern(this, *vector::<*mut Expression, allocator<*mut Expression>>::index(params, i));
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
            Self::emit(this, string_view::of(c"async "));
        }
        Self::emit(this, string_view::of(c"function"));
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
            Self::emit(this, string_view::of(c"async "));
        }
        Self::print_params(this, &raw const (*arrow).base_function_data.params);
        Self::emit(this, string_view::of(c" => "));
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
        Self::emit(this, string_view::of(c"class"));
        if !(*cls).name.is_null() {
            Self::emit_i8(this, b' ' as i8);
            Self::emit(this, (*(*cls).name).name);
        }
        if !(*cls).super_class.is_null() {
            Self::emit(this, string_view::of(c" extends "));
            Self::print_expression(this, (*cls).super_class, Precedence::PrecCall as i32);
        }
        Self::emit_i8(this, b' ' as i8);
        Self::print_class_body(this, (*cls).body);
    }

    #[inline]
    pub unsafe fn print_class_body(this: *mut Self, body: *const ClassBody) {
        let _span = rt::scoped(SpanScope::new(this, body as *const Node));
        Self::emit_i8(this, b'{' as i8);
        if vector::<*mut Node, allocator<*mut Node>>::empty(&raw const (*body).members) {
            Self::emit_i8(this, b'}' as i8);
            return;
        }
        (*this).indent = (*this).indent.wrapping_add(1);
        let mut begin = vector::<*mut Node, allocator<*mut Node>>::begin(&raw const (*body).members);
        let end = vector::<*mut Node, allocator<*mut Node>>::end(&raw const (*body).members);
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
                Self::emit(this, (*Node::cast::<Identifier>(key as *const Node)).name);
            }
            NodeKind::PrivateIdentifier => {
                Self::emit_i8(this, b'#' as i8);
                Self::emit(this, (*Node::cast::<PrivateIdentifier>(key as *const Node)).name);
            }
            NodeKind::StringLiteral => {
                Self::print_string_literal(this, Node::cast::<StringLiteral>(key as *const Node));
            }
            NodeKind::NumericLiteral => {
                Self::print_numeric_literal(this, Node::cast::<NumericLiteral>(key as *const Node), false);
            }
            NodeKind::BigIntLiteral => {
                Self::emit(this, (*Node::cast::<BigIntLiteral>(key as *const Node)).raw);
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
                let m = Node::cast::<MethodDefinition>(member);
                if (*m).is_static {
                    Self::emit(this, string_view::of(c"static "));
                }
                if matches!((*m).method_kind, MethodKind::Get) {
                    Self::emit(this, string_view::of(c"get "));
                }
                if matches!((*m).method_kind, MethodKind::Set) {
                    Self::emit(this, string_view::of(c"set "));
                }
                if (*(*m).value).base_function_data.is_async {
                    Self::emit(this, string_view::of(c"async "));
                }
                if (*(*m).value).base_function_data.is_generator {
                    Self::emit_i8(this, b'*' as i8);
                }
                Self::print_property_key(this, (*m).key, (*m).computed);
                Self::print_method_signature_and_body(this, (*m).value);
            }
            NodeKind::PropertyDefinition => {
                let p = Node::cast::<PropertyDefinition>(member);
                if (*p).is_static {
                    Self::emit(this, string_view::of(c"static "));
                }
                if (*p).is_auto_accessor {
                    Self::emit(this, string_view::of(c"accessor "));
                }
                Self::print_property_key(this, (*p).key, (*p).computed);
                if !(*p).value.is_null() {
                    Self::emit(this, string_view::of(c" = "));
                    let _allow_in = rt::scoped(AllowIn::new(this));
                    Self::print_expression(this, (*p).value, Precedence::PrecAssign as i32);
                }
                Self::emit_i8(this, b';' as i8);
            }
            NodeKind::StaticBlock => {
                let block = Node::cast::<StaticBlock>(member);
                Self::emit(this, string_view::of(c"static {"));
                Self::print_statement_list(this, &raw const (*block).body);
                Self::newline(this);
                Self::emit_i8(this, b'}' as i8);
            }
            _ => {
                Self::emit(this, string_view::of(c"/* ? */;"));
            }
        }
    }

    // --- object literal properties and patterns ---

    #[inline]
    pub unsafe fn print_property(this: *mut Self, property: *const Property) {
        let _span = rt::scoped(SpanScope::new(this, property as *const Node));
        if matches!((*property).property_kind, PropertyKind::Get | PropertyKind::Set) || (*property).method {
            let fn_ = Node::cast_mut::<FunctionExpression>((*property).value as *mut Node);
            if matches!((*property).property_kind, PropertyKind::Get) {
                Self::emit(this, string_view::of(c"get "));
            }
            if matches!((*property).property_kind, PropertyKind::Set) {
                Self::emit(this, string_view::of(c"set "));
            }
            if (*rt::base_after::<Expression, _, FunctionData>(fn_)).is_async {
                Self::emit(this, string_view::of(c"async "));
            }
            if (*rt::base_after::<Expression, _, FunctionData>(fn_)).is_generator {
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
                Node::as_mut::<AssignmentPattern, { AssignmentPattern::KIND as u8 }>((*property).value as *mut Node);
            if !with_default.is_null() {
                let id = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*with_default).left as *mut Node);
                if !id.is_null() {
                    if eq((*id).name, (*Node::cast_mut::<Identifier>((*property).key as *mut Node)).name) {
                        Self::emit(this, (*id).name);
                        Self::emit(this, string_view::of(c" = "));
                        Self::print_expression(this, (*with_default).right, Precedence::PrecAssign as i32);
                        return;
                    }
                }
            } else {
                let id = Node::as_mut::<Identifier, { Identifier::KIND as u8 }>((*property).value as *mut Node);
                if !id.is_null() {
                    if eq((*id).name, (*Node::cast_mut::<Identifier>((*property).key as *mut Node)).name) {
                        Self::emit(this, (*id).name);
                        return;
                    }
                }
            }
        }
        Self::print_property_key(this, (*property).key, (*property).computed);
        Self::emit(this, string_view::of(c": "));
        Self::print_pattern(this, (*property).value);
    }

    /// Prints a binding/assignment target (patterns or plain expressions).
    #[inline]
    pub unsafe fn print_pattern(this: *mut Self, pattern: *const Expression) {
        match (*pattern).base.kind {
            NodeKind::ObjectPattern => {
                let _span = rt::scoped(SpanScope::new(this, pattern as *const Node));
                let _allow_in = rt::scoped(AllowIn::new(this));
                let p = Node::cast::<ObjectPattern>(pattern as *const Node);
                Self::emit_i8(this, b'{' as i8);
                let mut i: usize = 0;
                while i < vector::<*mut Node, allocator<*mut Node>>::size(&raw const (*p).properties) {
                    if i > 0 {
                        Self::emit(this, string_view::of(c", "));
                    }
                    let entry =
                        *vector::<*mut Node, allocator<*mut Node>>::index(&raw const (*p).properties, i) as *const Node;
                    let rest = Node::as_::<RestElement, { RestElement::KIND as u8 }>(entry);
                    if !rest.is_null() {
                        let _rest_span = rt::scoped(SpanScope::new(this, &raw const (*rest).base.base));
                        Self::emit(this, string_view::of(c"..."));
                        Self::print_pattern(this, (*rest).argument);
                    } else {
                        Self::print_property(this, Node::cast::<Property>(entry));
                    }
                    i += 1;
                }
                Self::emit_i8(this, b'}' as i8);
            }
            NodeKind::ArrayPattern => {
                let _span = rt::scoped(SpanScope::new(this, pattern as *const Node));
                let _allow_in = rt::scoped(AllowIn::new(this));
                let p = Node::cast::<ArrayPattern>(pattern as *const Node);
                Self::emit_i8(this, b'[' as i8);
                let mut i: usize = 0;
                while i < vector::<*mut Expression, allocator<*mut Expression>>::size(&raw const (*p).elements) {
                    'next: {
                        if i > 0 {
                            Self::emit(this, string_view::of(c", "));
                        }
                        let element =
                            *vector::<*mut Expression, allocator<*mut Expression>>::index(&raw const (*p).elements, i)
                                as *const Expression;
                        if element.is_null() {
                            if i + 1
                                == vector::<*mut Expression, allocator<*mut Expression>>::size(&raw const (*p).elements)
                            {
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
                Self::emit(this, string_view::of(c"..."));
                Self::print_pattern(this, (*Node::cast::<RestElement>(pattern as *const Node)).argument);
            }
            NodeKind::AssignmentPattern => {
                let _span = rt::scoped(SpanScope::new(this, pattern as *const Node));
                let p = Node::cast::<AssignmentPattern>(pattern as *const Node);
                Self::print_pattern(this, (*p).left);
                Self::emit(this, string_view::of(c" = "));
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
            NodeKind::LogicalExpression => logical_prec((*Node::cast::<LogicalExpression>(e as *const Node)).op),
            NodeKind::BinaryExpression => binary_prec((*Node::cast::<BinaryExpression>(e as *const Node)).op),
            NodeKind::UnaryExpression | NodeKind::AwaitExpression => Precedence::PrecUnary as i32,
            NodeKind::UpdateExpression => {
                (if (*Node::cast::<UpdateExpression>(e as *const Node)).prefix {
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
                (if (*Node::cast::<NumericLiteral>(e as *const Node)).value < 0.0
                    || signbit_f64((*Node::cast::<NumericLiteral>(e as *const Node)).value)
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
                    return eq((*Node::cast::<Identifier>(e as *const Node)).name, string_view::of(c"let"))
                        && !parent.is_null()
                        && (*parent).base.is::<{ MemberExpression::KIND as u8 }>()
                        && (*Node::cast::<MemberExpression>(parent as *const Node)).computed;
                }
                NodeKind::SequenceExpression => {
                    parent = e;
                    e = *vector::<*mut Expression, allocator<*mut Expression>>::front(
                        &raw const (*Node::cast::<SequenceExpression>(e as *const Node)).expressions,
                    );
                }
                NodeKind::AssignmentExpression => {
                    parent = e;
                    e = (*Node::cast::<AssignmentExpression>(e as *const Node)).left;
                }
                NodeKind::ConditionalExpression => {
                    parent = e;
                    e = (*Node::cast::<ConditionalExpression>(e as *const Node)).test;
                }
                NodeKind::BinaryExpression => {
                    parent = e;
                    e = (*Node::cast::<BinaryExpression>(e as *const Node)).left;
                }
                NodeKind::LogicalExpression => {
                    parent = e;
                    e = (*Node::cast::<LogicalExpression>(e as *const Node)).left;
                }
                NodeKind::CallExpression => {
                    parent = e;
                    e = (*Node::cast::<CallExpression>(e as *const Node)).callee;
                }
                NodeKind::MemberExpression => {
                    parent = e;
                    e = (*Node::cast::<MemberExpression>(e as *const Node)).object;
                }
                NodeKind::TaggedTemplateExpression => {
                    parent = e;
                    e = (*Node::cast::<TaggedTemplateExpression>(e as *const Node)).tag;
                }
                NodeKind::ChainExpression => {
                    parent = e;
                    e = (*Node::cast::<ChainExpression>(e as *const Node)).expression;
                }
                NodeKind::UpdateExpression => {
                    if (*Node::cast::<UpdateExpression>(e as *const Node)).prefix {
                        return false;
                    }
                    parent = e;
                    e = (*Node::cast::<UpdateExpression>(e as *const Node)).argument;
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
                    e = *vector::<*mut Expression, allocator<*mut Expression>>::front(
                        &raw const (*Node::cast::<SequenceExpression>(e as *const Node)).expressions,
                    );
                }
                NodeKind::AssignmentExpression => {
                    e = (*Node::cast::<AssignmentExpression>(e as *const Node)).left;
                }
                NodeKind::ConditionalExpression => {
                    e = (*Node::cast::<ConditionalExpression>(e as *const Node)).test;
                }
                NodeKind::BinaryExpression => {
                    e = (*Node::cast::<BinaryExpression>(e as *const Node)).left;
                }
                NodeKind::LogicalExpression => {
                    e = (*Node::cast::<LogicalExpression>(e as *const Node)).left;
                }
                NodeKind::CallExpression => {
                    e = (*Node::cast::<CallExpression>(e as *const Node)).callee;
                }
                NodeKind::MemberExpression => {
                    e = (*Node::cast::<MemberExpression>(e as *const Node)).object;
                }
                NodeKind::TaggedTemplateExpression => {
                    e = (*Node::cast::<TaggedTemplateExpression>(e as *const Node)).tag;
                }
                NodeKind::ChainExpression => {
                    e = (*Node::cast::<ChainExpression>(e as *const Node)).expression;
                }
                NodeKind::UpdateExpression => {
                    if (*Node::cast::<UpdateExpression>(e as *const Node)).prefix {
                        return false;
                    }
                    e = (*Node::cast::<UpdateExpression>(e as *const Node)).argument;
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
                    e = (*Node::cast::<MemberExpression>(e as *const Node)).object;
                }
                NodeKind::TaggedTemplateExpression => {
                    e = (*Node::cast::<TaggedTemplateExpression>(e as *const Node)).tag;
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
                Self::emit(this, (*Node::cast::<Identifier>(e as *const Node)).name);
            }
            NodeKind::PrivateIdentifier => {
                Self::emit_i8(this, b'#' as i8);
                Self::emit(this, (*Node::cast::<PrivateIdentifier>(e as *const Node)).name);
            }
            NodeKind::NullLiteral => {
                Self::emit(this, string_view::of(c"null"));
            }
            NodeKind::BooleanLiteral => {
                Self::emit(
                    this,
                    if (*Node::cast::<BooleanLiteral>(e as *const Node)).value {
                        string_view::of(c"true")
                    } else {
                        string_view::of(c"false")
                    },
                );
            }
            NodeKind::NumericLiteral => {
                Self::print_numeric_literal(this, Node::cast::<NumericLiteral>(e as *const Node), true);
            }
            NodeKind::BigIntLiteral => {
                Self::emit(this, (*Node::cast::<BigIntLiteral>(e as *const Node)).raw);
            }
            NodeKind::StringLiteral => {
                Self::print_string_literal(this, Node::cast::<StringLiteral>(e as *const Node));
            }
            NodeKind::RegExpLiteral => {
                let r = Node::cast::<RegExpLiteral>(e as *const Node);
                Self::emit_i8(this, b'/' as i8);
                Self::emit(this, (*r).pattern);
                Self::emit_i8(this, b'/' as i8);
                Self::emit(this, (*r).regexp_flags);
            }
            NodeKind::ThisExpression => {
                Self::emit(this, string_view::of(c"this"));
            }
            NodeKind::Super => {
                Self::emit(this, string_view::of(c"super"));
            }
            NodeKind::ArrayExpression => {
                let a = Node::cast::<ArrayExpression>(e as *const Node);
                let _allow_in = rt::scoped(AllowIn::new(this));
                Self::emit_i8(this, b'[' as i8);
                let mut i: usize = 0;
                while i < vector::<*mut Expression, allocator<*mut Expression>>::size(&raw const (*a).elements) {
                    'next: {
                        if i > 0 {
                            Self::emit(this, string_view::of(c", "));
                        }
                        let element =
                            *vector::<*mut Expression, allocator<*mut Expression>>::index(&raw const (*a).elements, i)
                                as *const Expression;
                        if element.is_null() {
                            if i + 1
                                == vector::<*mut Expression, allocator<*mut Expression>>::size(&raw const (*a).elements)
                            {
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
                let o = Node::cast::<ObjectExpression>(e as *const Node);
                let _allow_in = rt::scoped(AllowIn::new(this));
                Self::emit_i8(this, b'{' as i8);
                let mut i: usize = 0;
                while i < vector::<*mut Node, allocator<*mut Node>>::size(&raw const (*o).properties) {
                    if i > 0 {
                        Self::emit(this, string_view::of(c", "));
                    }
                    let entry =
                        *vector::<*mut Node, allocator<*mut Node>>::index(&raw const (*o).properties, i) as *const Node;
                    let spread = Node::as_::<SpreadElement, { SpreadElement::KIND as u8 }>(entry);
                    if !spread.is_null() {
                        let _spread_span = rt::scoped(SpanScope::new(this, &raw const (*spread).base.base));
                        Self::emit(this, string_view::of(c"..."));
                        Self::print_expression(this, (*spread).argument, Precedence::PrecAssign as i32);
                    } else {
                        Self::print_property(this, Node::cast::<Property>(entry));
                    }
                    i += 1;
                }
                Self::emit_i8(this, b'}' as i8);
            }
            NodeKind::FunctionExpression => {
                let p_ = Node::cast::<FunctionExpression>(e as *const Node);
                Self::print_function(
                    this,
                    if p_.is_null() {
                        std::ptr::null::<FunctionData>()
                    } else {
                        (p_ as *const u8).add(size_of::<Expression>()) as *const FunctionData
                    },
                    e as *const Node,
                );
            }
            NodeKind::ArrowFunctionExpression => {
                Self::print_arrow(this, Node::cast::<ArrowFunctionExpression>(e as *const Node));
            }
            NodeKind::ClassExpression => {
                let p_ = Node::cast::<ClassExpression>(e as *const Node);
                Self::print_class(
                    this,
                    if p_.is_null() {
                        std::ptr::null::<ClassData>()
                    } else {
                        (p_ as *const u8).add(size_of::<Expression>()) as *const ClassData
                    },
                    e as *const Node,
                );
            }
            NodeKind::UnaryExpression => {
                let u = Node::cast::<UnaryExpression>(e as *const Node);
                let op = operator_text((*u).op);
                Self::emit(this, string_view::from_s(op));
                let keyword = matches!((*u).op, UnaryOp::Typeof | UnaryOp::Void | UnaryOp::Delete);
                let mut same_sign = false;
                let inner =
                    Node::as_mut::<UnaryExpression, { UnaryExpression::KIND as u8 }>((*u).argument as *mut Node);
                if !inner.is_null() {
                    same_sign = (matches!((*u).op, UnaryOp::Minus) && matches!((*inner).op, UnaryOp::Minus))
                        || (matches!((*u).op, UnaryOp::Plus) && matches!((*inner).op, UnaryOp::Plus));
                } else {
                    let update =
                        Node::as_mut::<UpdateExpression, { UpdateExpression::KIND as u8 }>((*u).argument as *mut Node);
                    if !update.is_null() {
                        same_sign = (*update).prefix
                            && ((matches!((*u).op, UnaryOp::Minus) && matches!((*update).op, UpdateOp::Decrement))
                                || (matches!((*u).op, UnaryOp::Plus) && matches!((*update).op, UpdateOp::Increment)));
                    } else {
                        let number =
                            Node::as_mut::<NumericLiteral, { NumericLiteral::KIND as u8 }>((*u).argument as *mut Node);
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
                let u = Node::cast::<UpdateExpression>(e as *const Node);
                if (*u).prefix {
                    Self::emit(this, string_view::from_s(operator_text_update_op((*u).op)));
                    Self::print_expression(this, (*u).argument, Precedence::PrecUnary as i32);
                } else {
                    Self::print_expression(this, (*u).argument, Precedence::PrecPostfix as i32);
                    Self::emit(this, string_view::from_s(operator_text_update_op((*u).op)));
                }
            }
            NodeKind::BinaryExpression => 'switch: {
                let b = Node::cast::<BinaryExpression>(e as *const Node);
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
                    Self::emit(this, string_view::of(c" ** "));
                    Self::print_expression(this, (*b).right, prec);
                } else {
                    Self::print_expression(this, (*b).left, prec);
                    Self::emit_i8(this, b' ' as i8);
                    Self::emit(this, string_view::from_s(operator_text_binary_op((*b).op)));
                    Self::emit_i8(this, b' ' as i8);
                    Self::print_expression(this, (*b).right, prec.wrapping_add(1));
                }
            }
            NodeKind::LogicalExpression => {
                let l = Node::cast::<LogicalExpression>(e as *const Node);
                let prec = logical_prec((*l).op);
                let needs_mixing_parens = move |child: *const Expression| -> bool {
                    let inner = Node::as_::<LogicalExpression, { LogicalExpression::KIND as u8 }>(child as *const Node);
                    if inner.is_null() {
                        return false;
                    }
                    let outer_nullish = matches!((*l).op, LogicalOp::Nullish);
                    let inner_nullish = matches!((*inner).op, LogicalOp::Nullish);
                    outer_nullish != inner_nullish
                };
                if needs_mixing_parens((*l).left) {
                    Self::print_parenthesized(this, (*l).left);
                } else {
                    Self::print_expression(this, (*l).left, prec);
                }
                Self::emit_i8(this, b' ' as i8);
                Self::emit(this, string_view::from_s(operator_text_logical_op((*l).op)));
                Self::emit_i8(this, b' ' as i8);
                if needs_mixing_parens((*l).right) {
                    Self::print_parenthesized(this, (*l).right);
                } else {
                    Self::print_expression(this, (*l).right, prec.wrapping_add(1));
                }
            }
            NodeKind::AssignmentExpression => {
                let a = Node::cast::<AssignmentExpression>(e as *const Node);
                Self::print_pattern(this, (*a).left);
                Self::emit_i8(this, b' ' as i8);
                Self::emit(this, string_view::from_s(operator_text_assign_op((*a).op)));
                Self::emit_i8(this, b' ' as i8);
                Self::print_expression(this, (*a).right, Precedence::PrecAssign as i32);
            }
            NodeKind::MemberExpression => {
                let m = Node::cast::<MemberExpression>(e as *const Node);
                Self::print_member_object(this, (*m).object);
                if (*m).computed {
                    Self::emit(this, if (*m).optional { string_view::of(c"?.[") } else { string_view::of(c"[") });
                    let _allow_in = rt::scoped(AllowIn::new(this));
                    Self::print_expression(this, (*m).property, Precedence::PrecSequence as i32);
                    Self::emit_i8(this, b']' as i8);
                } else {
                    Self::emit(this, if (*m).optional { string_view::of(c"?.") } else { string_view::of(c".") });
                    let priv_ = Node::as_mut::<PrivateIdentifier, { PrivateIdentifier::KIND as u8 }>(
                        (*m).property as *mut Node,
                    );
                    if !priv_.is_null() {
                        Self::emit_i8(this, b'#' as i8);
                        Self::emit(this, (*priv_).name);
                    } else {
                        Self::emit(this, (*Node::cast_mut::<Identifier>((*m).property as *mut Node)).name);
                    }
                }
            }
            NodeKind::ConditionalExpression => {
                let c = Node::cast::<ConditionalExpression>(e as *const Node);
                Self::print_expression(this, (*c).test, Precedence::PrecNullish as i32);
                Self::emit(this, string_view::of(c" ? "));
                {
                    let _allow_in = rt::scoped(AllowIn::new(this));
                    Self::print_expression(this, (*c).consequent, Precedence::PrecAssign as i32);
                }
                Self::emit(this, string_view::of(c" : "));
                Self::print_expression(this, (*c).alternate, Precedence::PrecAssign as i32);
            }
            NodeKind::CallExpression => {
                let c = Node::cast::<CallExpression>(e as *const Node);
                if (*(*c).callee).base.is::<{ ChainExpression::KIND as u8 }>() {
                    Self::print_parenthesized(this, (*c).callee);
                } else {
                    Self::print_expression(this, (*c).callee, Precedence::PrecCall as i32);
                }
                if (*c).optional {
                    Self::emit(this, string_view::of(c"?."));
                }
                Self::print_arguments(this, &raw const (*c).arguments);
            }
            NodeKind::NewExpression => {
                let n = Node::cast::<NewExpression>(e as *const Node);
                Self::emit(this, string_view::of(c"new "));
                if Self::new_callee_needs_parens((*n).callee) {
                    Self::print_parenthesized(this, (*n).callee);
                } else {
                    Self::print_expression(this, (*n).callee, Precedence::PrecMember as i32);
                }
                Self::print_arguments(this, &raw const (*n).arguments);
            }
            NodeKind::SequenceExpression => {
                let s = Node::cast::<SequenceExpression>(e as *const Node);
                let mut i: usize = 0;
                while i < vector::<*mut Expression, allocator<*mut Expression>>::size(&raw const (*s).expressions) {
                    if i > 0 {
                        Self::emit(this, string_view::of(c", "));
                    }
                    Self::print_expression(
                        this,
                        *vector::<*mut Expression, allocator<*mut Expression>>::index(&raw const (*s).expressions, i),
                        Precedence::PrecAssign as i32,
                    );
                    i += 1;
                }
            }
            NodeKind::YieldExpression => {
                let y = Node::cast::<YieldExpression>(e as *const Node);
                Self::emit(this, if (*y).delegate { string_view::of(c"yield*") } else { string_view::of(c"yield") });
                if !(*y).argument.is_null() {
                    Self::emit_i8(this, b' ' as i8);
                    Self::print_expression(this, (*y).argument, Precedence::PrecAssign as i32);
                }
            }
            NodeKind::AwaitExpression => {
                Self::emit(this, string_view::of(c"await "));
                Self::print_expression(
                    this,
                    (*Node::cast::<AwaitExpression>(e as *const Node)).argument,
                    Precedence::PrecUnary as i32,
                );
            }
            NodeKind::TemplateLiteral => {
                Self::print_template(this, Node::cast::<TemplateLiteral>(e as *const Node));
            }
            NodeKind::TaggedTemplateExpression => {
                let t = Node::cast::<TaggedTemplateExpression>(e as *const Node);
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
                    if matches!((*Node::cast::<MetaProperty>(e as *const Node)).meta_kind, MetaPropertyKind::NewTarget)
                    {
                        string_view::of(c"new.target")
                    } else {
                        string_view::of(c"import.meta")
                    },
                );
            }
            NodeKind::ImportExpression => {
                let mut i = Node::cast::<ImportExpression>(e as *const Node);
                let _allow_in = rt::scoped(AllowIn::new(this));
                Self::emit(
                    this,
                    if (*i).is_defer { string_view::of(c"import.defer(") } else { string_view::of(c"import(") },
                );
                Self::print_expression(this, (*i).source, Precedence::PrecAssign as i32);
                if !(*i).options.is_null() {
                    Self::emit(this, string_view::of(c", "));
                    Self::print_expression(this, (*i).options, Precedence::PrecAssign as i32);
                }
                Self::emit_i8(this, b')' as i8);
            }
            NodeKind::ChainExpression => {
                Self::print_expression(
                    this,
                    (*Node::cast::<ChainExpression>(e as *const Node)).expression,
                    Precedence::PrecCall as i32,
                );
            }
            NodeKind::SpreadElement => {
                Self::emit(this, string_view::of(c"..."));
                Self::print_expression(
                    this,
                    (*Node::cast::<SpreadElement>(e as *const Node)).argument,
                    Precedence::PrecAssign as i32,
                );
            }
            NodeKind::ObjectPattern | NodeKind::ArrayPattern | NodeKind::RestElement | NodeKind::AssignmentPattern => {
                Self::print_pattern(this, e);
            }
            NodeKind::NativeCallExpression => {
                let n = Node::cast::<NativeCallExpression>(e as *const Node);
                Self::emit_i8(this, b'%' as i8);
                Self::emit(this, (*n).name);
                Self::print_arguments(this, &raw const (*n).arguments);
            }
            _ => {
                Self::emit(this, string_view::of(c"/* ? */"));
            }
        }
    }

    #[inline]
    pub unsafe fn print_member_object(this: *mut Self, object: *const Expression) {
        if (*object).base.is::<{ ChainExpression::KIND as u8 }>() {
            Self::print_parenthesized(this, object);
            return;
        }
        let number = Node::as_::<NumericLiteral, { NumericLiteral::KIND as u8 }>(object as *const Node);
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
    pub unsafe fn print_arguments(
        this: *mut Self,
        arguments: *const vector<*mut Expression, allocator<*mut Expression>>,
    ) {
        let _allow_in = rt::scoped(AllowIn::new(this));
        Self::emit_i8(this, b'(' as i8);
        let mut i: usize = 0;
        while i < vector::<*mut Expression, allocator<*mut Expression>>::size(arguments) {
            if i > 0 {
                Self::emit(this, string_view::of(c", "));
            }
            Self::print_expression(
                this,
                *vector::<*mut Expression, allocator<*mut Expression>>::index(arguments, i),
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
        while i < vector::<*mut TemplateElement, allocator<*mut TemplateElement>>::size(&raw const (*t).quasis) {
            Self::emit(
                this,
                (**vector::<*mut TemplateElement, allocator<*mut TemplateElement>>::index(&raw const (*t).quasis, i))
                    .raw,
            );
            if i < vector::<*mut Expression, allocator<*mut Expression>>::size(&raw const (*t).expressions) {
                Self::emit(this, string_view::of(c"${"));
                Self::print_expression(
                    this,
                    *vector::<*mut Expression, allocator<*mut Expression>>::index(&raw const (*t).expressions, i),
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
                rt::temp!(t, string);
                quote_js_string(t.p(), string::to_string_view(&raw const (*s).value));
                Self::emit(this, string::to_string_view(t.live()));
            }
        }
    }

    #[inline]
    pub unsafe fn print_numeric_literal(this: *mut Self, n: *const NumericLiteral, allow_parens: bool) {
        if !(*n).raw.empty() {
            Self::emit(this, (*n).raw);
            return;
        }
        rt::object!(string, text = number_to_js((*n).value));
        if *string::index_mut(text, 0) as u8 == b'-' && allow_parens {
            Self::emit_i8(this, b'(' as i8);
            Self::emit(this, string::to_string_view(text));
            Self::emit_i8(this, b')' as i8);
        } else {
            Self::emit(this, string::to_string_view(text));
        }
    }
}

impl rt::Destroy for Printer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Printer) { Printer::destroy(this) }
}

/// Quotes a cooked (WTF-8) string as a double-quoted JS string literal.
pub unsafe fn quote_js_string(ret: *mut string, value: string_view) {
    *ret = string::new();
    let _out = rt::guard(ret);
    string::reserve(ret, value.size().wrapping_add(2));
    string::push_back(ret, b'"' as i8);
    let mut pos: usize = 0;
    while pos < value.size() {
        let mut length: usize = 0;
        let c = decode_utf8(value, pos, &raw mut length);
        pos = pos.wrapping_add(length);
        match c {
            34 /* '"' */ => {
                string::add_assign_2(ret, c"\\\"".as_ptr());
            }
            92 /* '\\' */ => {
                string::add_assign_2(ret, c"\\\\".as_ptr());
            }
            10 /* '\n' */ => {
                string::add_assign_2(ret, c"\\n".as_ptr());
            }
            13 /* '\r' */ => {
                string::add_assign_2(ret, c"\\r".as_ptr());
            }
            9 /* '\t' */ => {
                string::add_assign_2(ret, c"\\t".as_ptr());
            }
            8 => {
                string::add_assign_2(ret, c"\\b".as_ptr());
            }
            12 => {
                string::add_assign_2(ret, c"\\f".as_ptr());
            }
            11 => {
                string::add_assign_2(ret, c"\\v".as_ptr());
            }
            0 => {
                string::add_assign_2(ret, c"\\0".as_ptr());
            }
            8232 => {
                string::add_assign_2(ret, c"\\u2028".as_ptr());
            }
            8233 => {
                string::add_assign_2(ret, c"\\u2029".as_ptr());
            }
            _ => {
                if c < 0x20 || c == 0x7F {
                    {
                        rt::temp!(t, string);
                        string_printf(t.p(), c"\\x%02X".as_ptr(), rt::va!(c));
                        string::add_assign(ret, t.live());
                    }
                } else if c >= 0xD800 && c <= 0xDFFF {
                    // Lone surrogate (WTF-8): must be escaped.
                    {
                        rt::temp!(t, string);
                        string_printf(t.p(), c"\\u%04X".as_ptr(), rt::va!(c));
                        string::add_assign(ret, t.live());
                    }
                } else if c < 0x80 {
                    string::push_back(ret, c as i8);
                } else if c == 0xFFFD && length == 1 {
                    // Malformed input byte; escape it so the output is valid UTF-8.
                    {
                        rt::temp!(t, string);
                        string_printf(t.p(), c"\\x%02X".as_ptr(), rt::va!(*value.index(pos.wrapping_sub(1)) as u8 as u32));
                        string::add_assign(ret, t.live());
                    }
                } else {
                    append_utf8(ret, c);
                }
            }
        }
    }
    string::push_back(ret, b'"' as i8);
    core::mem::forget(_out);
}

/// Shortest round-trip representation of a double as a JS numeric literal
/// (negative values get a leading '-').
pub unsafe fn number_to_js(ret: *mut string, value: f64) {
    if isnan_f64(value) {
        *ret = string::with_s(c"NaN".as_ptr(), rt::zeroed!(allocator<i8>));
        return;
    }
    if isinf_f64(value) {
        *ret = string::with_s(
            if value < 0.0 { c"-Infinity".as_ptr() } else { c"Infinity".as_ptr() },
            rt::zeroed!(allocator<i8>),
        );
        return;
    }
    if value == 0.0 {
        *ret =
            string::with_s(if signbit_f64(value) { c"-0".as_ptr() } else { c"0".as_ptr() }, rt::zeroed!(allocator<i8>));
        return;
    }
    rt::local!(buffer, [i8; DOUBLE_TO_STRING_MIN_BUFFER_SIZE as usize]);
    let text = double_to_string_view(
        value,
        Vector::<i8>::with_data(buffer as *mut i8, size_of::<[i8; DOUBLE_TO_STRING_MIN_BUFFER_SIZE as usize]>()),
    );
    *ret = string::with_t(text, rt::zeroed!(allocator<i8>));
}

/// Prints a FAST subtree as JavaScript source. The output re-parses to a tree
/// with identical semantics (parentheses are derived from precedence, ASI
/// hazards are avoided by always emitting semicolons).
pub unsafe fn print(ret: *mut string, node: *const Node, options: *const PrintOptions) {
    print_with_spans(ret, node, options, std::ptr::null_mut::<vector<NodeSpan, allocator<NodeSpan>>>());
}

pub unsafe fn print_with_spans(
    ret: *mut string,
    node: *const Node,
    options: *const PrintOptions,
    spans: *mut vector<NodeSpan, allocator<NodeSpan>>,
) {
    rt::scoped!(Printer, printer = Printer::new(options, spans));
    if !node.is_null() {
        Printer::print_node(&raw mut printer, node);
    }
    Printer::finish(ret, &raw mut printer);
}

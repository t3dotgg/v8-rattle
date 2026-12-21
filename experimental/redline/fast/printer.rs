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
use crate::lib::iterator::eq_wrap_iter;
use crate::lib::math::{isinf_f64, isnan_f64};
use crate::lib::memory::allocator;
use crate::lib::string::string;
use crate::lib::string_view::{eq, string_view};
use crate::lib::vector::vector;
use crate::src::base::vector::Vector;
use crate::src::copies::lib::math::signbit_f64;
use crate::src::numbers::conversions::{DOUBLE_TO_STRING_MIN_BUFFER_SIZE, double_to_string_view};
use rt::{Place as _, Ptr, Text as _};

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
    pub options: Ptr<PrintOptions>,
    pub spans: Ptr<vector<NodeSpan, allocator<NodeSpan>>>,
    pub out: string,
    pub indent: i32,
    pub no_in: bool,
}

impl Printer {
    #[inline]
    pub unsafe fn destroy(&self) { self.out.destroy(); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpanScope {
    pub printer: Ptr<Printer>,
    pub node: Ptr<Node>,
    pub start: i32,
}

impl SpanScope {
    #[inline]
    pub unsafe fn new(printer: Ptr<Printer>, node: Ptr<Node>) -> Self {
        Self { printer, node, start: printer.out.size() as i32 }
    }

    #[inline]
    pub unsafe fn destroy(&self) {
        if !self.printer.spans.is_null() {
            self.printer.spans.push_back_move(NodeSpan {
                node_id: self.node.id,
                start: self.start,
                end: self.printer.out.size() as i32,
            });
        }
    }
}

impl rt::Destroy for SpanScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut SpanScope) { SpanScope::destroy(&*this) }
}

/// Clears the "no `in`" restriction inside brackets/braces/function bodies.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct AllowIn {
    pub printer: Ptr<Printer>,
    pub saved: bool,
}

impl AllowIn {
    #[inline]
    pub unsafe fn new(printer: Ptr<Printer>) -> Self {
        let this = Self { printer, saved: printer.no_in };
        this.printer.m().no_in = false;
        this
    }

    #[inline]
    pub unsafe fn destroy(&self) { self.printer.m().no_in = self.saved; }
}

impl rt::Destroy for AllowIn {
    #[inline(always)]
    unsafe fn destroy(this: *mut AllowIn) { AllowIn::destroy(&*this) }
}

impl Printer {
    #[inline]
    pub unsafe fn new(options: Ptr<PrintOptions>, spans: Ptr<vector<NodeSpan, allocator<NodeSpan>>>) -> Self {
        Self { options, spans, out: string::new(), indent: 0, no_in: false }
    }

    #[inline]
    pub unsafe fn finish(&self, ret: Ptr<string>) { *ret.m() = string::new_move(self.out.p()); }

    #[inline]
    pub unsafe fn print_node(&self, node: Ptr<Node>) {
        if node.is_expression() {
            self.print_expression((*node).cast::<Expression>(), Precedence::PrecSequence as i32);
        } else if node.is_statement() {
            self.print_statement((*node).cast::<Statement>());
        } else {
            match node.kind {
                NodeKind::Program => {
                    self.print_program((*node).cast::<Program>());
                }
                NodeKind::VariableDeclarator => {
                    self.print_declarator((*node).cast::<VariableDeclarator>());
                }
                NodeKind::SwitchCase => {
                    self.print_switch_case((*node).cast::<SwitchCase>());
                }
                NodeKind::CatchClause => {
                    self.print_catch_clause((*node).cast::<CatchClause>());
                }
                NodeKind::Property => {
                    self.print_property((*node).cast::<Property>());
                }
                NodeKind::ClassBody => {
                    self.print_class_body((*node).cast::<ClassBody>());
                }
                NodeKind::MethodDefinition | NodeKind::PropertyDefinition | NodeKind::StaticBlock => {
                    self.print_class_member(node);
                }
                NodeKind::TemplateElement => {
                    self.emit((*node).cast::<TemplateElement>().raw);
                }
                _ => {
                    self.emit(string_view::of(c"/* ? */"));
                }
            }
        }
    }

    #[inline]
    pub unsafe fn emit(&self, text: string_view) { self.out.append_string_view(text); }

    #[inline]
    pub unsafe fn emit_i8(&self, c: i8) { self.out.push_back(c); }

    #[inline]
    pub unsafe fn newline(&self) {
        if !self.options.pretty {
            self.emit_i8(b' ' as i8);
            return;
        }
        self.emit_i8(b'\n' as i8);
        let mut i: i32 = 0;
        while i < self.indent {
            self.emit(string_view::of(c"  "));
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
    pub unsafe fn emit_leading_node_id(&self, node: Ptr<Node>) {
        if self.options.node_ids && !Self::is_simple_statement(node.kind) {
            rt::object!(string, t = string_printf(c"/*n%u*/ ".p(), rt::va!(node.id)));
            self.emit(t.to_basic_string_view());
        }
    }

    #[inline]
    pub unsafe fn emit_trailing_node_id(&self, node: Ptr<Node>) {
        if self.options.node_ids && Self::is_simple_statement(node.kind) {
            rt::object!(string, t = string_printf(c"  // n%u".p(), rt::va!(node.id)));
            self.emit(t.to_basic_string_view());
        }
    }

    // --- program & statements ---

    #[inline]
    pub unsafe fn print_program(&self, program: Ptr<Program>) {
        let _span = rt::scoped(SpanScope::new(self.p(), program.cast()));
        let mut i: usize = 0;
        while i < program.body.size() {
            if i > 0 {
                self.newline();
            }
            self.print_statement(*program.body.index(i));
            i += 1;
        }
        if self.options.pretty && !program.body.empty() {
            self.emit_i8(b'\n' as i8);
        }
    }

    #[inline]
    pub unsafe fn print_statement_list(&self, statements: Ptr<vector<Ptr<Statement>, allocator<Ptr<Statement>>>>) {
        self.m().indent = self.indent.wrapping_add(1);
        let begin = statements.begin();
        let end = statements.end();
        while !eq_wrap_iter(begin, end) {
            let statement = *begin.deref();
            self.newline();
            self.print_statement(statement);
            begin.inc();
        }
        self.m().indent = self.indent.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn print_block(&self, block: Ptr<BlockStatement>) {
        let _span = rt::scoped(SpanScope::new(self.p(), block.base.base.p()));
        let _allow_in = rt::scoped(AllowIn::new(self.p()));
        self.emit_i8(b'{' as i8);
        if block.body.empty() {
            self.emit_i8(b'}' as i8);
            return;
        }
        self.print_statement_list(block.body.p());
        self.newline();
        self.emit_i8(b'}' as i8);
    }

    /// Prints the body of if/loops/with/labeled statements.
    #[inline]
    pub unsafe fn print_body(&self, body: Ptr<Statement>) {
        if body.is::<{ BlockStatement::KIND as u8 }>() {
            self.emit_i8(b' ' as i8);
            self.print_block((*body).cast::<BlockStatement>());
            return;
        }
        if body.is::<{ EmptyStatement::KIND as u8 }>() {
            self.emit_i8(b';' as i8);
            return;
        }
        self.m().indent = self.indent.wrapping_add(1);
        self.newline();
        self.print_statement(body);
        self.m().indent = self.indent.wrapping_sub(1);
    }

    /// True if `statement` ends with an `if` without `else` (so that an `else`
    /// following it would bind to the wrong `if`).
    #[inline]
    pub unsafe fn ends_with_dangling_if(mut statement: Ptr<Statement>) -> bool {
        while !statement.is_null() {
            match statement.kind {
                NodeKind::IfStatement => {
                    let if_statement = (*statement).cast::<IfStatement>();
                    if if_statement.alternate.is_null() {
                        return true;
                    }
                    statement = if_statement.alternate;
                }
                NodeKind::LabeledStatement => {
                    statement = (*statement).cast::<LabeledStatement>().body;
                }
                NodeKind::WithStatement => {
                    statement = (*statement).cast::<WithStatement>().body;
                }
                NodeKind::WhileStatement => {
                    statement = (*statement).cast::<WhileStatement>().body;
                }
                NodeKind::ForStatement => {
                    statement = (*statement).cast::<ForStatement>().body;
                }
                NodeKind::ForInStatement => {
                    statement = (*statement).cast::<ForInStatement>().body;
                }
                NodeKind::ForOfStatement => {
                    statement = (*statement).cast::<ForOfStatement>().body;
                }
                _ => return false,
            }
        }
        false
    }

    #[inline]
    pub unsafe fn print_statement(&self, statement: Ptr<Statement>) {
        let _span = rt::scoped(SpanScope::new(self.p(), statement.cast()));
        self.emit_leading_node_id(statement.cast());
        match statement.kind {
            NodeKind::ExpressionStatement => {
                let s = (*statement).cast::<ExpressionStatement>();
                if s.is_directive
                    && s.expression.is::<{ StringLiteral::KIND as u8 }>()
                    && !(*s.expression).cast_mut::<StringLiteral>().raw.empty()
                {
                    self.emit((*s.expression).cast_mut::<StringLiteral>().raw);
                } else if Self::starts_with_forbidden_token(s.expression) {
                    self.emit_i8(b'(' as i8);
                    {
                        let _allow_in = rt::scoped(AllowIn::new(self.p()));
                        self.print_expression(s.expression, Precedence::PrecSequence as i32);
                    }
                    self.emit_i8(b')' as i8);
                } else {
                    self.print_expression(s.expression, Precedence::PrecSequence as i32);
                }
                self.emit_i8(b';' as i8);
            }
            NodeKind::BlockStatement => {
                self.print_block((*statement).cast::<BlockStatement>());
            }
            NodeKind::EmptyStatement => {
                self.emit_i8(b';' as i8);
            }
            NodeKind::DebuggerStatement => {
                self.emit(string_view::of(c"debugger;"));
            }
            NodeKind::WithStatement => {
                let s = (*statement).cast::<WithStatement>();
                self.emit(string_view::of(c"with ("));
                self.print_expression(s.object, Precedence::PrecSequence as i32);
                self.emit_i8(b')' as i8);
                self.print_body(s.body);
            }
            NodeKind::ReturnStatement => {
                let s = (*statement).cast::<ReturnStatement>();
                self.emit(string_view::of(c"return"));
                if !s.argument.is_null() {
                    self.emit_i8(b' ' as i8);
                    self.print_expression(s.argument, Precedence::PrecSequence as i32);
                }
                self.emit_i8(b';' as i8);
            }
            NodeKind::LabeledStatement => {
                let s = (*statement).cast::<LabeledStatement>();
                self.emit(s.label.name);
                self.emit_i8(b':' as i8);
                if s.body.is::<{ BlockStatement::KIND as u8 }>() {
                    self.emit_i8(b' ' as i8);
                    self.print_block((*s.body).cast_mut::<BlockStatement>());
                } else {
                    self.emit_i8(b' ' as i8);
                    self.print_statement(s.body);
                }
            }
            NodeKind::BreakStatement => {
                let s = (*statement).cast::<BreakStatement>();
                self.emit(string_view::of(c"break"));
                if !s.label.is_null() {
                    self.emit_i8(b' ' as i8);
                    self.emit(s.label.name);
                }
                self.emit_i8(b';' as i8);
            }
            NodeKind::ContinueStatement => {
                let s = (*statement).cast::<ContinueStatement>();
                self.emit(string_view::of(c"continue"));
                if !s.label.is_null() {
                    self.emit_i8(b' ' as i8);
                    self.emit(s.label.name);
                }
                self.emit_i8(b';' as i8);
            }
            NodeKind::IfStatement => {
                let s = (*statement).cast::<IfStatement>();
                self.emit(string_view::of(c"if ("));
                self.print_expression(s.test, Precedence::PrecSequence as i32);
                self.emit_i8(b')' as i8);
                if !s.alternate.is_null()
                    && !s.consequent.is::<{ BlockStatement::KIND as u8 }>()
                    && Self::ends_with_dangling_if(s.consequent)
                {
                    self.emit(string_view::of(c" {"));
                    self.m().indent = self.indent.wrapping_add(1);
                    self.newline();
                    self.print_statement(s.consequent);
                    self.m().indent = self.indent.wrapping_sub(1);
                    self.newline();
                    self.emit_i8(b'}' as i8);
                } else {
                    self.print_body(s.consequent);
                }
                if !s.alternate.is_null() {
                    if s.consequent.is::<{ BlockStatement::KIND as u8 }>() {
                        self.emit_i8(b' ' as i8);
                    } else {
                        self.newline();
                    }
                    self.emit(string_view::of(c"else"));
                    if s.alternate.is::<{ IfStatement::KIND as u8 }>() {
                        self.emit_i8(b' ' as i8);
                        self.print_statement(s.alternate);
                    } else {
                        self.print_body(s.alternate);
                    }
                }
            }
            NodeKind::SwitchStatement => {
                let s = (*statement).cast::<SwitchStatement>();
                self.emit(string_view::of(c"switch ("));
                self.print_expression(s.discriminant, Precedence::PrecSequence as i32);
                self.emit(string_view::of(c") {"));
                self.m().indent = self.indent.wrapping_add(1);
                let begin = s.cases.begin();
                let end = s.cases.end();
                while !eq_wrap_iter(begin, end) {
                    let switch_case = *begin.deref();
                    self.newline();
                    self.print_switch_case(switch_case);
                    begin.inc();
                }
                self.m().indent = self.indent.wrapping_sub(1);
                self.newline();
                self.emit_i8(b'}' as i8);
            }
            NodeKind::ThrowStatement => {
                let s = (*statement).cast::<ThrowStatement>();
                self.emit(string_view::of(c"throw "));
                self.print_expression(s.argument, Precedence::PrecSequence as i32);
                self.emit_i8(b';' as i8);
            }
            NodeKind::TryStatement => {
                let s = (*statement).cast::<TryStatement>();
                self.emit(string_view::of(c"try "));
                self.print_block(s.block);
                if !s.handler.is_null() {
                    self.emit_i8(b' ' as i8);
                    self.print_catch_clause(s.handler);
                }
                if !s.finalizer.is_null() {
                    self.emit(string_view::of(c" finally "));
                    self.print_block(s.finalizer);
                }
            }
            NodeKind::WhileStatement => {
                let s = (*statement).cast::<WhileStatement>();
                self.emit(string_view::of(c"while ("));
                self.print_expression(s.test, Precedence::PrecSequence as i32);
                self.emit_i8(b')' as i8);
                self.print_body(s.body);
            }
            NodeKind::DoWhileStatement => {
                let s = (*statement).cast::<DoWhileStatement>();
                self.emit(string_view::of(c"do"));
                self.print_body(s.body);
                if s.body.is::<{ BlockStatement::KIND as u8 }>() {
                    self.emit_i8(b' ' as i8);
                } else {
                    self.newline();
                }
                self.emit(string_view::of(c"while ("));
                self.print_expression(s.test, Precedence::PrecSequence as i32);
                self.emit(string_view::of(c");"));
            }
            NodeKind::ForStatement => {
                let s = (*statement).cast::<ForStatement>();
                self.emit(string_view::of(c"for ("));
                if !s.init.is_null() {
                    let saved = self.no_in;
                    self.m().no_in = true;
                    if s.init.is::<{ VariableDeclaration::KIND as u8 }>() {
                        self.print_variable_declaration((*s.init).cast_mut::<VariableDeclaration>(), false);
                    } else {
                        self.print_expression((*s.init).cast_mut::<Expression>(), Precedence::PrecSequence as i32);
                    }
                    self.m().no_in = saved;
                }
                self.emit_i8(b';' as i8);
                if !s.test.is_null() {
                    self.emit_i8(b' ' as i8);
                    self.print_expression(s.test, Precedence::PrecSequence as i32);
                }
                self.emit_i8(b';' as i8);
                if !s.update.is_null() {
                    self.emit_i8(b' ' as i8);
                    self.print_expression(s.update, Precedence::PrecSequence as i32);
                }
                self.emit_i8(b')' as i8);
                self.print_body(s.body);
            }
            NodeKind::ForInStatement => {
                let s = (*statement).cast::<ForInStatement>();
                self.emit(string_view::of(c"for ("));
                self.print_for_each_left(s.left, false);
                self.emit(string_view::of(c" in "));
                self.print_expression(s.right, Precedence::PrecSequence as i32);
                self.emit_i8(b')' as i8);
                self.print_body(s.body);
            }
            NodeKind::ForOfStatement => {
                let s = (*statement).cast::<ForOfStatement>();
                self.emit(if s.is_await { string_view::of(c"for await (") } else { string_view::of(c"for (") });
                self.print_for_each_left(s.left, true);
                self.emit(string_view::of(c" of "));
                self.print_expression(s.right, Precedence::PrecAssign as i32);
                self.emit_i8(b')' as i8);
                self.print_body(s.body);
            }
            NodeKind::FunctionDeclaration => {
                self.print_function(
                    {
                        let p_ = (*statement).cast::<FunctionDeclaration>();
                        if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<Statement>()).cast() }
                    },
                    statement.cast(),
                );
            }
            NodeKind::VariableDeclaration => {
                self.print_variable_declaration((*statement).cast::<VariableDeclaration>(), true);
            }
            NodeKind::ClassDeclaration => {
                self.print_class(
                    {
                        let p_ = (*statement).cast::<ClassDeclaration>();
                        if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<Statement>()).cast() }
                    },
                    statement.cast(),
                );
            }
            _ => {
                self.emit(string_view::of(c"/* unknown statement */;"));
            }
        }
        self.emit_trailing_node_id(statement.cast());
    }

    #[inline]
    pub unsafe fn print_for_each_left(&self, left: Ptr<Node>, for_of: bool) {
        let saved = self.no_in;
        self.m().no_in = true;
        if left.is::<{ VariableDeclaration::KIND as u8 }>() {
            self.print_variable_declaration((*left).cast::<VariableDeclaration>(), false);
        } else {
            // `for (async of ...)` is forbidden, but `for ((async) of ...)` is
            // fine; the caller tells us whether this is a for-of head.
            let expression = (*left).cast::<Expression>();
            let is_async_identifier = expression.is::<{ Identifier::KIND as u8 }>()
                && eq((*expression).cast::<Identifier>().name, string_view::of(c"async"));
            if is_async_identifier && for_of {
                self.emit_i8(b'(' as i8);
                self.print_expression(expression, Precedence::PrecSequence as i32);
                self.emit_i8(b')' as i8);
            } else {
                self.print_expression(expression, Precedence::PrecCall as i32);
            }
        }
        self.m().no_in = saved;
    }

    #[inline]
    pub unsafe fn print_switch_case(&self, switch_case: Ptr<SwitchCase>) {
        let _span = rt::scoped(SpanScope::new(self.p(), switch_case.cast()));
        if !switch_case.test.is_null() {
            self.emit(string_view::of(c"case "));
            self.print_expression(switch_case.test, Precedence::PrecSequence as i32);
            self.emit_i8(b':' as i8);
        } else {
            self.emit(string_view::of(c"default:"));
        }
        self.print_statement_list(switch_case.consequent.p());
    }

    #[inline]
    pub unsafe fn print_catch_clause(&self, handler: Ptr<CatchClause>) {
        let _span = rt::scoped(SpanScope::new(self.p(), handler.cast()));
        self.emit(string_view::of(c"catch"));
        if !handler.param.is_null() {
            self.emit(string_view::of(c" ("));
            self.print_pattern(handler.param);
            self.emit_i8(b')' as i8);
        }
        self.emit_i8(b' ' as i8);
        self.print_block(handler.body);
    }

    #[inline]
    pub unsafe fn print_variable_declaration(&self, declaration: Ptr<VariableDeclaration>, with_semicolon: bool) {
        let _span = rt::scoped(SpanScope::new(self.p(), declaration.base.base.p()));
        self.emit(string_view::from_value(variable_kind_text(declaration.declaration_kind)));
        self.emit_i8(b' ' as i8);
        let mut i: usize = 0;
        while i < declaration.declarations.size() {
            if i > 0 {
                self.emit(string_view::of(c", "));
            }
            self.print_declarator(*declaration.declarations.index(i));
            i += 1;
        }
        if with_semicolon {
            self.emit_i8(b';' as i8);
        }
    }

    #[inline]
    pub unsafe fn print_declarator(&self, declarator: Ptr<VariableDeclarator>) {
        let _span = rt::scoped(SpanScope::new(self.p(), declarator.cast()));
        self.print_pattern(declarator.target);
        if !declarator.init.is_null() {
            self.emit(string_view::of(c" = "));
            self.print_expression(declarator.init, Precedence::PrecAssign as i32);
        }
    }

    // --- functions & classes ---

    #[inline]
    pub unsafe fn print_params(&self, params: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>) {
        let _allow_in = rt::scoped(AllowIn::new(self.p()));
        self.emit_i8(b'(' as i8);
        let mut i: usize = 0;
        while i < params.size() {
            if i > 0 {
                self.emit(string_view::of(c", "));
            }
            self.print_pattern(*params.index(i));
            i += 1;
        }
        self.emit_i8(b')' as i8);
    }

    #[inline]
    pub unsafe fn print_function_body(&self, body: Ptr<BlockStatement>) {
        let _allow_in = rt::scoped(AllowIn::new(self.p()));
        self.print_block(body);
    }

    #[inline]
    pub unsafe fn print_function(&self, fn_: Ptr<FunctionData>, node: Ptr<Node>) {
        let _span = rt::scoped(SpanScope::new(self.p(), node));
        if fn_.is_async {
            self.emit(string_view::of(c"async "));
        }
        self.emit(string_view::of(c"function"));
        if fn_.is_generator {
            self.emit_i8(b'*' as i8);
        }
        if !fn_.name.is_null() {
            self.emit_i8(b' ' as i8);
            self.emit(fn_.name.name);
        }
        self.print_params(fn_.params.p());
        self.emit_i8(b' ' as i8);
        self.print_function_body(fn_.body);
    }

    #[inline]
    pub unsafe fn print_arrow(&self, arrow: Ptr<ArrowFunctionExpression>) {
        if arrow.base_function_data.is_async {
            self.emit(string_view::of(c"async "));
        }
        self.print_params(arrow.base_function_data.params.p());
        self.emit(string_view::of(c" => "));
        if !arrow.base_function_data.body.is_null() {
            self.print_function_body(arrow.base_function_data.body);
            return;
        }
        let body = arrow.base_function_data.expression_body;
        if body.is::<{ ObjectExpression::KIND as u8 }>() || Self::starts_with_object_literal(body) {
            self.emit_i8(b'(' as i8);
            let _allow_in = rt::scoped(AllowIn::new(self.p()));
            self.print_expression(body, Precedence::PrecSequence as i32);
            self.emit_i8(b')' as i8);
        } else {
            self.print_expression(body, Precedence::PrecAssign as i32);
        }
    }

    #[inline]
    pub unsafe fn print_class(&self, cls: Ptr<ClassData>, node: Ptr<Node>) {
        let _span = rt::scoped(SpanScope::new(self.p(), node));
        let _allow_in = rt::scoped(AllowIn::new(self.p()));
        self.emit(string_view::of(c"class"));
        if !cls.name.is_null() {
            self.emit_i8(b' ' as i8);
            self.emit(cls.name.name);
        }
        if !cls.super_class.is_null() {
            self.emit(string_view::of(c" extends "));
            self.print_expression(cls.super_class, Precedence::PrecCall as i32);
        }
        self.emit_i8(b' ' as i8);
        self.print_class_body(cls.body);
    }

    #[inline]
    pub unsafe fn print_class_body(&self, body: Ptr<ClassBody>) {
        let _span = rt::scoped(SpanScope::new(self.p(), body.cast()));
        self.emit_i8(b'{' as i8);
        if body.members.empty() {
            self.emit_i8(b'}' as i8);
            return;
        }
        self.m().indent = self.indent.wrapping_add(1);
        let begin = body.members.begin();
        let end = body.members.end();
        while !eq_wrap_iter(begin, end) {
            let member = *begin.deref();
            self.newline();
            self.print_class_member(member);
            begin.inc();
        }
        self.m().indent = self.indent.wrapping_sub(1);
        self.newline();
        self.emit_i8(b'}' as i8);
    }

    #[inline]
    pub unsafe fn print_property_key(&self, key: Ptr<Expression>, computed: bool) {
        if computed {
            self.emit_i8(b'[' as i8);
            let _allow_in = rt::scoped(AllowIn::new(self.p()));
            self.print_expression(key, Precedence::PrecAssign as i32);
            self.emit_i8(b']' as i8);
            return;
        }
        match key.kind {
            NodeKind::Identifier => {
                self.emit((*key).cast::<Identifier>().name);
            }
            NodeKind::PrivateIdentifier => {
                self.emit_i8(b'#' as i8);
                self.emit((*key).cast::<PrivateIdentifier>().name);
            }
            NodeKind::StringLiteral => {
                self.print_string_literal((*key).cast::<StringLiteral>());
            }
            NodeKind::NumericLiteral => {
                self.print_numeric_literal((*key).cast::<NumericLiteral>(), false);
            }
            NodeKind::BigIntLiteral => {
                self.emit((*key).cast::<BigIntLiteral>().raw);
            }
            _ => {
                // Not a valid non-computed key; print computed to stay parseable.
                self.emit_i8(b'[' as i8);
                self.print_expression(key, Precedence::PrecAssign as i32);
                self.emit_i8(b']' as i8);
            }
        }
    }

    #[inline]
    pub unsafe fn print_method_signature_and_body(&self, fn_: Ptr<FunctionExpression>) {
        self.print_params(fn_.base_function_data.params.p());
        self.emit_i8(b' ' as i8);
        self.print_function_body(fn_.base_function_data.body);
    }

    #[inline]
    pub unsafe fn print_class_member(&self, member: Ptr<Node>) {
        let _span = rt::scoped(SpanScope::new(self.p(), member));
        match member.kind {
            NodeKind::MethodDefinition => {
                let m = (*member).cast::<MethodDefinition>();
                if m.is_static {
                    self.emit(string_view::of(c"static "));
                }
                if matches!(m.method_kind, MethodKind::Get) {
                    self.emit(string_view::of(c"get "));
                }
                if matches!(m.method_kind, MethodKind::Set) {
                    self.emit(string_view::of(c"set "));
                }
                if m.value.base_function_data.is_async {
                    self.emit(string_view::of(c"async "));
                }
                if m.value.base_function_data.is_generator {
                    self.emit_i8(b'*' as i8);
                }
                self.print_property_key(m.key, m.computed);
                self.print_method_signature_and_body(m.value);
            }
            NodeKind::PropertyDefinition => {
                let p = (*member).cast::<PropertyDefinition>();
                if p.is_static {
                    self.emit(string_view::of(c"static "));
                }
                if p.is_auto_accessor {
                    self.emit(string_view::of(c"accessor "));
                }
                self.print_property_key(p.key, p.computed);
                if !p.value.is_null() {
                    self.emit(string_view::of(c" = "));
                    let _allow_in = rt::scoped(AllowIn::new(self.p()));
                    self.print_expression(p.value, Precedence::PrecAssign as i32);
                }
                self.emit_i8(b';' as i8);
            }
            NodeKind::StaticBlock => {
                let block = (*member).cast::<StaticBlock>();
                self.emit(string_view::of(c"static {"));
                self.print_statement_list(block.body.p());
                self.newline();
                self.emit_i8(b'}' as i8);
            }
            _ => {
                self.emit(string_view::of(c"/* ? */;"));
            }
        }
    }

    // --- object literal properties and patterns ---

    #[inline]
    pub unsafe fn print_property(&self, property: Ptr<Property>) {
        let _span = rt::scoped(SpanScope::new(self.p(), property.cast()));
        if matches!(property.property_kind, PropertyKind::Get | PropertyKind::Set) || property.method {
            let fn_ = (*property.value).cast_mut::<FunctionExpression>();
            if matches!(property.property_kind, PropertyKind::Get) {
                self.emit(string_view::of(c"get "));
            }
            if matches!(property.property_kind, PropertyKind::Set) {
                self.emit(string_view::of(c"set "));
            }
            if rt::base_after!(fn_, Expression, FunctionData).is_async {
                self.emit(string_view::of(c"async "));
            }
            if rt::base_after!(fn_, Expression, FunctionData).is_generator {
                self.emit_i8(b'*' as i8);
            }
            self.print_property_key(property.key, property.computed);
            self.print_method_signature_and_body(fn_);
            return;
        }
        if property.shorthand && !property.computed && property.key.is::<{ Identifier::KIND as u8 }>() {
            // `{a}` or `{a = 1}` (in patterns).
            let with_default = property.value.as_mut::<AssignmentPattern, { AssignmentPattern::KIND as u8 }>();
            if !with_default.is_null() {
                let id = with_default.left.as_mut::<Identifier, { Identifier::KIND as u8 }>();
                if !id.is_null() {
                    if eq(id.name, (*property.key).cast_mut::<Identifier>().name) {
                        self.emit(id.name);
                        self.emit(string_view::of(c" = "));
                        self.print_expression(with_default.right, Precedence::PrecAssign as i32);
                        return;
                    }
                }
            } else {
                let id = property.value.as_mut::<Identifier, { Identifier::KIND as u8 }>();
                if !id.is_null() {
                    if eq(id.name, (*property.key).cast_mut::<Identifier>().name) {
                        self.emit(id.name);
                        return;
                    }
                }
            }
        }
        self.print_property_key(property.key, property.computed);
        self.emit(string_view::of(c": "));
        self.print_pattern(property.value);
    }

    /// Prints a binding/assignment target (patterns or plain expressions).
    #[inline]
    pub unsafe fn print_pattern(&self, pattern: Ptr<Expression>) {
        match pattern.kind {
            NodeKind::ObjectPattern => {
                let _span = rt::scoped(SpanScope::new(self.p(), pattern.cast()));
                let _allow_in = rt::scoped(AllowIn::new(self.p()));
                let p = (*pattern).cast::<ObjectPattern>();
                self.emit_i8(b'{' as i8);
                let mut i: usize = 0;
                while i < p.properties.size() {
                    if i > 0 {
                        self.emit(string_view::of(c", "));
                    }
                    let entry = *p.properties.index(i);
                    let rest = entry.as_::<RestElement, { RestElement::KIND as u8 }>();
                    if !rest.is_null() {
                        let _rest_span = rt::scoped(SpanScope::new(self.p(), rest.cast()));
                        self.emit(string_view::of(c"..."));
                        self.print_pattern(rest.argument);
                    } else {
                        self.print_property((*entry).cast::<Property>());
                    }
                    i += 1;
                }
                self.emit_i8(b'}' as i8);
            }
            NodeKind::ArrayPattern => {
                let _span = rt::scoped(SpanScope::new(self.p(), pattern.cast()));
                let _allow_in = rt::scoped(AllowIn::new(self.p()));
                let p = (*pattern).cast::<ArrayPattern>();
                self.emit_i8(b'[' as i8);
                let mut i: usize = 0;
                while i < p.elements.size() {
                    'next: {
                        if i > 0 {
                            self.emit(string_view::of(c", "));
                        }
                        let element = *p.elements.index(i);
                        if element.is_null() {
                            if i + 1 == p.elements.size() {
                                self.emit_i8(b',' as i8);
                            }
                            break 'next;
                        }
                        self.print_pattern(element);
                    }
                    i += 1;
                }
                self.emit_i8(b']' as i8);
            }
            NodeKind::RestElement => {
                let _span = rt::scoped(SpanScope::new(self.p(), pattern.cast()));
                self.emit(string_view::of(c"..."));
                self.print_pattern((*pattern).cast::<RestElement>().argument);
            }
            NodeKind::AssignmentPattern => {
                let _span = rt::scoped(SpanScope::new(self.p(), pattern.cast()));
                let p = (*pattern).cast::<AssignmentPattern>();
                self.print_pattern(p.left);
                self.emit(string_view::of(c" = "));
                self.print_expression(p.right, Precedence::PrecAssign as i32);
            }
            _ => {
                self.print_expression(pattern, Precedence::PrecAssign as i32);
            }
        }
    }

    // --- expressions ---

    #[inline]
    pub unsafe fn precedence_of(e: Ptr<Expression>) -> i32 {
        match e.kind {
            NodeKind::SequenceExpression => Precedence::PrecSequence as i32,
            NodeKind::AssignmentExpression | NodeKind::ArrowFunctionExpression | NodeKind::YieldExpression => {
                Precedence::PrecAssign as i32
            }
            NodeKind::ConditionalExpression => Precedence::PrecConditional as i32,
            NodeKind::LogicalExpression => logical_prec((*e).cast::<LogicalExpression>().op),
            NodeKind::BinaryExpression => binary_prec((*e).cast::<BinaryExpression>().op),
            NodeKind::UnaryExpression | NodeKind::AwaitExpression => Precedence::PrecUnary as i32,
            NodeKind::UpdateExpression => {
                (if (*e).cast::<UpdateExpression>().prefix { Precedence::PrecUnary } else { Precedence::PrecPostfix })
                    as i32
            }
            NodeKind::CallExpression | NodeKind::ChainExpression | NodeKind::ImportExpression => {
                Precedence::PrecCall as i32
            }
            NodeKind::MemberExpression
            | NodeKind::NewExpression
            | NodeKind::TaggedTemplateExpression
            | NodeKind::MetaProperty => Precedence::PrecMember as i32,
            NodeKind::NumericLiteral => {
                (if (*e).cast::<NumericLiteral>().value < 0.0 || signbit_f64((*e).cast::<NumericLiteral>().value) {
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
    pub unsafe fn starts_with_forbidden_token(mut e: Ptr<Expression>) -> bool {
        let mut parent: Ptr<Expression> = Ptr::null();
        loop {
            match e.kind {
                NodeKind::ObjectExpression
                | NodeKind::ObjectPattern
                | NodeKind::FunctionExpression
                | NodeKind::ClassExpression => return true,
                NodeKind::Identifier => {
                    return eq((*e).cast::<Identifier>().name, string_view::of(c"let"))
                        && !parent.is_null()
                        && parent.is::<{ MemberExpression::KIND as u8 }>()
                        && (*parent).cast::<MemberExpression>().computed;
                }
                NodeKind::SequenceExpression => {
                    parent = e;
                    e = *(*e).cast::<SequenceExpression>().expressions.front();
                }
                NodeKind::AssignmentExpression => {
                    parent = e;
                    e = (*e).cast::<AssignmentExpression>().left;
                }
                NodeKind::ConditionalExpression => {
                    parent = e;
                    e = (*e).cast::<ConditionalExpression>().test;
                }
                NodeKind::BinaryExpression => {
                    parent = e;
                    e = (*e).cast::<BinaryExpression>().left;
                }
                NodeKind::LogicalExpression => {
                    parent = e;
                    e = (*e).cast::<LogicalExpression>().left;
                }
                NodeKind::CallExpression => {
                    parent = e;
                    e = (*e).cast::<CallExpression>().callee;
                }
                NodeKind::MemberExpression => {
                    parent = e;
                    e = (*e).cast::<MemberExpression>().object;
                }
                NodeKind::TaggedTemplateExpression => {
                    parent = e;
                    e = (*e).cast::<TaggedTemplateExpression>().tag;
                }
                NodeKind::ChainExpression => {
                    parent = e;
                    e = (*e).cast::<ChainExpression>().expression;
                }
                NodeKind::UpdateExpression => {
                    if (*e).cast::<UpdateExpression>().prefix {
                        return false;
                    }
                    parent = e;
                    e = (*e).cast::<UpdateExpression>().argument;
                }
                _ => return false,
            }
        }
    }

    #[inline]
    pub unsafe fn starts_with_object_literal(mut e: Ptr<Expression>) -> bool {
        loop {
            match e.kind {
                NodeKind::ObjectExpression | NodeKind::ObjectPattern => return true,
                NodeKind::SequenceExpression => {
                    e = *(*e).cast::<SequenceExpression>().expressions.front();
                }
                NodeKind::AssignmentExpression => {
                    e = (*e).cast::<AssignmentExpression>().left;
                }
                NodeKind::ConditionalExpression => {
                    e = (*e).cast::<ConditionalExpression>().test;
                }
                NodeKind::BinaryExpression => {
                    e = (*e).cast::<BinaryExpression>().left;
                }
                NodeKind::LogicalExpression => {
                    e = (*e).cast::<LogicalExpression>().left;
                }
                NodeKind::CallExpression => {
                    e = (*e).cast::<CallExpression>().callee;
                }
                NodeKind::MemberExpression => {
                    e = (*e).cast::<MemberExpression>().object;
                }
                NodeKind::TaggedTemplateExpression => {
                    e = (*e).cast::<TaggedTemplateExpression>().tag;
                }
                NodeKind::ChainExpression => {
                    e = (*e).cast::<ChainExpression>().expression;
                }
                NodeKind::UpdateExpression => {
                    if (*e).cast::<UpdateExpression>().prefix {
                        return false;
                    }
                    e = (*e).cast::<UpdateExpression>().argument;
                }
                _ => return false,
            }
        }
    }

    /// True if the member/call spine of a `new` callee contains a call, which
    /// would otherwise capture the `new` arguments.
    #[inline]
    pub unsafe fn new_callee_needs_parens(mut e: Ptr<Expression>) -> bool {
        loop {
            match e.kind {
                NodeKind::CallExpression | NodeKind::ChainExpression | NodeKind::ImportExpression => return true,
                NodeKind::MemberExpression => {
                    e = (*e).cast::<MemberExpression>().object;
                }
                NodeKind::TaggedTemplateExpression => {
                    e = (*e).cast::<TaggedTemplateExpression>().tag;
                }
                _ => return false,
            }
        }
    }

    #[inline]
    pub unsafe fn print_parenthesized(&self, e: Ptr<Expression>) {
        self.emit_i8(b'(' as i8);
        let _allow_in = rt::scoped(AllowIn::new(self.p()));
        self.print_expression(e, Precedence::PrecSequence as i32);
        self.emit_i8(b')' as i8);
    }

    #[inline]
    pub unsafe fn print_expression(&self, e: Ptr<Expression>, min_precedence: i32) {
        let _span = rt::scoped(SpanScope::new(self.p(), e.cast()));
        if Self::precedence_of(e) < min_precedence {
            self.print_parenthesized(e);
            return;
        }
        match e.kind {
            NodeKind::Identifier => {
                self.emit((*e).cast::<Identifier>().name);
            }
            NodeKind::PrivateIdentifier => {
                self.emit_i8(b'#' as i8);
                self.emit((*e).cast::<PrivateIdentifier>().name);
            }
            NodeKind::NullLiteral => {
                self.emit(string_view::of(c"null"));
            }
            NodeKind::BooleanLiteral => {
                self.emit(if (*e).cast::<BooleanLiteral>().value {
                    string_view::of(c"true")
                } else {
                    string_view::of(c"false")
                });
            }
            NodeKind::NumericLiteral => {
                self.print_numeric_literal((*e).cast::<NumericLiteral>(), true);
            }
            NodeKind::BigIntLiteral => {
                self.emit((*e).cast::<BigIntLiteral>().raw);
            }
            NodeKind::StringLiteral => {
                self.print_string_literal((*e).cast::<StringLiteral>());
            }
            NodeKind::RegExpLiteral => {
                let r = (*e).cast::<RegExpLiteral>();
                self.emit_i8(b'/' as i8);
                self.emit(r.pattern);
                self.emit_i8(b'/' as i8);
                self.emit(r.regexp_flags);
            }
            NodeKind::ThisExpression => {
                self.emit(string_view::of(c"this"));
            }
            NodeKind::Super => {
                self.emit(string_view::of(c"super"));
            }
            NodeKind::ArrayExpression => {
                let a = (*e).cast::<ArrayExpression>();
                let _allow_in = rt::scoped(AllowIn::new(self.p()));
                self.emit_i8(b'[' as i8);
                let mut i: usize = 0;
                while i < a.elements.size() {
                    'next: {
                        if i > 0 {
                            self.emit(string_view::of(c", "));
                        }
                        let element = *a.elements.index(i);
                        if element.is_null() {
                            if i + 1 == a.elements.size() {
                                self.emit_i8(b',' as i8);
                            }
                            break 'next;
                        }
                        self.print_expression(element, Precedence::PrecAssign as i32);
                    }
                    i += 1;
                }
                self.emit_i8(b']' as i8);
            }
            NodeKind::ObjectExpression => {
                let o = (*e).cast::<ObjectExpression>();
                let _allow_in = rt::scoped(AllowIn::new(self.p()));
                self.emit_i8(b'{' as i8);
                let mut i: usize = 0;
                while i < o.properties.size() {
                    if i > 0 {
                        self.emit(string_view::of(c", "));
                    }
                    let entry = *o.properties.index(i);
                    let spread = entry.as_::<SpreadElement, { SpreadElement::KIND as u8 }>();
                    if !spread.is_null() {
                        let _spread_span = rt::scoped(SpanScope::new(self.p(), spread.cast()));
                        self.emit(string_view::of(c"..."));
                        self.print_expression(spread.argument, Precedence::PrecAssign as i32);
                    } else {
                        self.print_property((*entry).cast::<Property>());
                    }
                    i += 1;
                }
                self.emit_i8(b'}' as i8);
            }
            NodeKind::FunctionExpression => {
                self.print_function(
                    {
                        let p_ = (*e).cast::<FunctionExpression>();
                        if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<Expression>()).cast() }
                    },
                    e.cast(),
                );
            }
            NodeKind::ArrowFunctionExpression => {
                self.print_arrow((*e).cast::<ArrowFunctionExpression>());
            }
            NodeKind::ClassExpression => {
                self.print_class(
                    {
                        let p_ = (*e).cast::<ClassExpression>();
                        if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<Expression>()).cast() }
                    },
                    e.cast(),
                );
            }
            NodeKind::UnaryExpression => {
                let u = (*e).cast::<UnaryExpression>();
                let op = operator_text(u.op);
                self.emit(string_view::from_value(op));
                let keyword = matches!(u.op, UnaryOp::Typeof | UnaryOp::Void | UnaryOp::Delete);
                let mut same_sign = false;
                let inner = u.argument.as_mut::<UnaryExpression, { UnaryExpression::KIND as u8 }>();
                if !inner.is_null() {
                    same_sign = (matches!(u.op, UnaryOp::Minus) && matches!(inner.op, UnaryOp::Minus))
                        || (matches!(u.op, UnaryOp::Plus) && matches!(inner.op, UnaryOp::Plus));
                } else {
                    let update = u.argument.as_mut::<UpdateExpression, { UpdateExpression::KIND as u8 }>();
                    if !update.is_null() {
                        same_sign = update.prefix
                            && ((matches!(u.op, UnaryOp::Minus) && matches!(update.op, UpdateOp::Decrement))
                                || (matches!(u.op, UnaryOp::Plus) && matches!(update.op, UpdateOp::Increment)));
                    } else {
                        let number = u.argument.as_mut::<NumericLiteral, { NumericLiteral::KIND as u8 }>();
                        if !number.is_null() {
                            same_sign = matches!(u.op, UnaryOp::Minus) && signbit_f64(number.value);
                        }
                    }
                }
                if keyword || same_sign {
                    self.emit_i8(b' ' as i8);
                }
                self.print_expression(u.argument, Precedence::PrecUnary as i32);
            }
            NodeKind::UpdateExpression => {
                let u = (*e).cast::<UpdateExpression>();
                if u.prefix {
                    self.emit(string_view::from_value(operator_text_update_op(u.op)));
                    self.print_expression(u.argument, Precedence::PrecUnary as i32);
                } else {
                    self.print_expression(u.argument, Precedence::PrecPostfix as i32);
                    self.emit(string_view::from_value(operator_text_update_op(u.op)));
                }
            }
            NodeKind::BinaryExpression => 'switch: {
                let b = (*e).cast::<BinaryExpression>();
                if matches!(b.op, BinaryOp::In) && self.no_in {
                    self.print_parenthesized(e);
                    break 'switch;
                }
                let prec = binary_prec(b.op);
                if matches!(b.op, BinaryOp::Exp) {
                    // Right-associative; a unary expression on the left is a syntax
                    // error without parentheses.
                    let left_parens = b.left.is::<{ UnaryExpression::KIND as u8 }>()
                        || b.left.is::<{ AwaitExpression::KIND as u8 }>();
                    if left_parens {
                        self.print_parenthesized(b.left);
                    } else {
                        self.print_expression(b.left, prec.wrapping_add(1));
                    }
                    self.emit(string_view::of(c" ** "));
                    self.print_expression(b.right, prec);
                } else {
                    self.print_expression(b.left, prec);
                    self.emit_i8(b' ' as i8);
                    self.emit(string_view::from_value(operator_text_binary_op(b.op)));
                    self.emit_i8(b' ' as i8);
                    self.print_expression(b.right, prec.wrapping_add(1));
                }
            }
            NodeKind::LogicalExpression => {
                let l = (*e).cast::<LogicalExpression>();
                let prec = logical_prec(l.op);
                let needs_mixing_parens = move |child: Ptr<Expression>| -> bool {
                    let inner = child.as_::<LogicalExpression, { LogicalExpression::KIND as u8 }>();
                    if inner.is_null() {
                        return false;
                    }
                    let outer_nullish = matches!(l.op, LogicalOp::Nullish);
                    let inner_nullish = matches!(inner.op, LogicalOp::Nullish);
                    outer_nullish != inner_nullish
                };
                if needs_mixing_parens(l.left) {
                    self.print_parenthesized(l.left);
                } else {
                    self.print_expression(l.left, prec);
                }
                self.emit_i8(b' ' as i8);
                self.emit(string_view::from_value(operator_text_logical_op(l.op)));
                self.emit_i8(b' ' as i8);
                if needs_mixing_parens(l.right) {
                    self.print_parenthesized(l.right);
                } else {
                    self.print_expression(l.right, prec.wrapping_add(1));
                }
            }
            NodeKind::AssignmentExpression => {
                let a = (*e).cast::<AssignmentExpression>();
                self.print_pattern(a.left);
                self.emit_i8(b' ' as i8);
                self.emit(string_view::from_value(operator_text_assign_op(a.op)));
                self.emit_i8(b' ' as i8);
                self.print_expression(a.right, Precedence::PrecAssign as i32);
            }
            NodeKind::MemberExpression => {
                let m = (*e).cast::<MemberExpression>();
                self.print_member_object(m.object);
                if m.computed {
                    self.emit(if m.optional { string_view::of(c"?.[") } else { string_view::of(c"[") });
                    let _allow_in = rt::scoped(AllowIn::new(self.p()));
                    self.print_expression(m.property, Precedence::PrecSequence as i32);
                    self.emit_i8(b']' as i8);
                } else {
                    self.emit(if m.optional { string_view::of(c"?.") } else { string_view::of(c".") });
                    let priv_ = m.property.as_mut::<PrivateIdentifier, { PrivateIdentifier::KIND as u8 }>();
                    if !priv_.is_null() {
                        self.emit_i8(b'#' as i8);
                        self.emit(priv_.name);
                    } else {
                        self.emit((*m.property).cast_mut::<Identifier>().name);
                    }
                }
            }
            NodeKind::ConditionalExpression => {
                let c = (*e).cast::<ConditionalExpression>();
                self.print_expression(c.test, Precedence::PrecNullish as i32);
                self.emit(string_view::of(c" ? "));
                {
                    let _allow_in = rt::scoped(AllowIn::new(self.p()));
                    self.print_expression(c.consequent, Precedence::PrecAssign as i32);
                }
                self.emit(string_view::of(c" : "));
                self.print_expression(c.alternate, Precedence::PrecAssign as i32);
            }
            NodeKind::CallExpression => {
                let c = (*e).cast::<CallExpression>();
                if c.callee.is::<{ ChainExpression::KIND as u8 }>() {
                    self.print_parenthesized(c.callee);
                } else {
                    self.print_expression(c.callee, Precedence::PrecCall as i32);
                }
                if c.optional {
                    self.emit(string_view::of(c"?."));
                }
                self.print_arguments(c.arguments.p());
            }
            NodeKind::NewExpression => {
                let n = (*e).cast::<NewExpression>();
                self.emit(string_view::of(c"new "));
                if Self::new_callee_needs_parens(n.callee) {
                    self.print_parenthesized(n.callee);
                } else {
                    self.print_expression(n.callee, Precedence::PrecMember as i32);
                }
                self.print_arguments(n.arguments.p());
            }
            NodeKind::SequenceExpression => {
                let s = (*e).cast::<SequenceExpression>();
                let mut i: usize = 0;
                while i < s.expressions.size() {
                    if i > 0 {
                        self.emit(string_view::of(c", "));
                    }
                    self.print_expression(*s.expressions.index(i), Precedence::PrecAssign as i32);
                    i += 1;
                }
            }
            NodeKind::YieldExpression => {
                let y = (*e).cast::<YieldExpression>();
                self.emit(if y.delegate { string_view::of(c"yield*") } else { string_view::of(c"yield") });
                if !y.argument.is_null() {
                    self.emit_i8(b' ' as i8);
                    self.print_expression(y.argument, Precedence::PrecAssign as i32);
                }
            }
            NodeKind::AwaitExpression => {
                self.emit(string_view::of(c"await "));
                self.print_expression((*e).cast::<AwaitExpression>().argument, Precedence::PrecUnary as i32);
            }
            NodeKind::TemplateLiteral => {
                self.print_template((*e).cast::<TemplateLiteral>());
            }
            NodeKind::TaggedTemplateExpression => {
                let t = (*e).cast::<TaggedTemplateExpression>();
                if t.tag.is::<{ ChainExpression::KIND as u8 }>() {
                    self.print_parenthesized(t.tag);
                } else {
                    self.print_expression(t.tag, Precedence::PrecCall as i32);
                }
                self.print_template(t.quasi);
            }
            NodeKind::MetaProperty => {
                self.emit(if matches!((*e).cast::<MetaProperty>().meta_kind, MetaPropertyKind::NewTarget) {
                    string_view::of(c"new.target")
                } else {
                    string_view::of(c"import.meta")
                });
            }
            NodeKind::ImportExpression => {
                let mut i = (*e).cast::<ImportExpression>();
                let _allow_in = rt::scoped(AllowIn::new(self.p()));
                self.emit(if i.is_defer { string_view::of(c"import.defer(") } else { string_view::of(c"import(") });
                self.print_expression(i.source, Precedence::PrecAssign as i32);
                if !i.options.is_null() {
                    self.emit(string_view::of(c", "));
                    self.print_expression(i.options, Precedence::PrecAssign as i32);
                }
                self.emit_i8(b')' as i8);
            }
            NodeKind::ChainExpression => {
                self.print_expression((*e).cast::<ChainExpression>().expression, Precedence::PrecCall as i32);
            }
            NodeKind::SpreadElement => {
                self.emit(string_view::of(c"..."));
                self.print_expression((*e).cast::<SpreadElement>().argument, Precedence::PrecAssign as i32);
            }
            NodeKind::ObjectPattern | NodeKind::ArrayPattern | NodeKind::RestElement | NodeKind::AssignmentPattern => {
                self.print_pattern(e);
            }
            NodeKind::NativeCallExpression => {
                let n = (*e).cast::<NativeCallExpression>();
                self.emit_i8(b'%' as i8);
                self.emit(n.name);
                self.print_arguments(n.arguments.p());
            }
            _ => {
                self.emit(string_view::of(c"/* ? */"));
            }
        }
    }

    #[inline]
    pub unsafe fn print_member_object(&self, object: Ptr<Expression>) {
        if object.is::<{ ChainExpression::KIND as u8 }>() {
            self.print_parenthesized(object);
            return;
        }
        let number = object.as_::<NumericLiteral, { NumericLiteral::KIND as u8 }>();
        if !number.is_null() {
            let raw = number.raw;
            if raw.empty() || is_all_digits(raw) {
                self.print_parenthesized(object);
                return;
            }
        }
        self.print_expression(object, Precedence::PrecCall as i32);
    }

    #[inline]
    pub unsafe fn print_arguments(&self, arguments: Ptr<vector<Ptr<Expression>, allocator<Ptr<Expression>>>>) {
        let _allow_in = rt::scoped(AllowIn::new(self.p()));
        self.emit_i8(b'(' as i8);
        let mut i: usize = 0;
        while i < arguments.size() {
            if i > 0 {
                self.emit(string_view::of(c", "));
            }
            self.print_expression(*arguments.index(i), Precedence::PrecAssign as i32);
            i += 1;
        }
        self.emit_i8(b')' as i8);
    }

    #[inline]
    pub unsafe fn print_template(&self, t: Ptr<TemplateLiteral>) {
        let _span = rt::scoped(SpanScope::new(self.p(), t.base.base.p()));
        let _allow_in = rt::scoped(AllowIn::new(self.p()));
        self.emit_i8(b'`' as i8);
        let mut i: usize = 0;
        while i < t.quasis.size() {
            self.emit((*t.quasis.index(i)).raw);
            if i < t.expressions.size() {
                self.emit(string_view::of(c"${"));
                self.print_expression(*t.expressions.index(i), Precedence::PrecSequence as i32);
                self.emit_i8(b'}' as i8);
            }
            i += 1;
        }
        self.emit_i8(b'`' as i8);
    }

    #[inline]
    pub unsafe fn print_string_literal(&self, s: Ptr<StringLiteral>) {
        if !s.raw.empty() {
            self.emit(s.raw);
        } else {
            rt::object!(string, t = quote_js_string(s.value.to_basic_string_view()));
            self.emit(t.to_basic_string_view());
        }
    }

    #[inline]
    pub unsafe fn print_numeric_literal(&self, n: Ptr<NumericLiteral>, allow_parens: bool) {
        if !n.raw.empty() {
            self.emit(n.raw);
            return;
        }
        rt::object!(string, text = number_to_js(n.value));
        if *text.index_mut(0) as u8 == b'-' && allow_parens {
            self.emit_i8(b'(' as i8);
            self.emit(text.to_basic_string_view());
            self.emit_i8(b')' as i8);
        } else {
            self.emit(text.to_basic_string_view());
        }
    }
}

impl rt::Destroy for Printer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Printer) { Printer::destroy(&*this) }
}

/// Quotes a cooked (WTF-8) string as a double-quoted JS string literal.
pub unsafe fn quote_js_string(ret: Ptr<string>, value: string_view) {
    *ret.m() = string::new();
    let _out = rt::guard(ret);
    ret.reserve(value.size().wrapping_add(2));
    ret.push_back(b'"' as i8);
    let mut pos: usize = 0;
    while pos < value.size() {
        let mut length: usize = 0;
        let c = decode_utf8(value, pos, length.p());
        pos = pos.wrapping_add(length);
        match c {
            34 /* '"' */ => {
                ret.add_assign_2(c"\\\"".p());
            }
            92 /* '\\' */ => {
                ret.add_assign_2(c"\\\\".p());
            }
            10 /* '\n' */ => {
                ret.add_assign_2(c"\\n".p());
            }
            13 /* '\r' */ => {
                ret.add_assign_2(c"\\r".p());
            }
            9 /* '\t' */ => {
                ret.add_assign_2(c"\\t".p());
            }
            8 => {
                ret.add_assign_2(c"\\b".p());
            }
            12 => {
                ret.add_assign_2(c"\\f".p());
            }
            11 => {
                ret.add_assign_2(c"\\v".p());
            }
            0 => {
                ret.add_assign_2(c"\\0".p());
            }
            8232 => {
                ret.add_assign_2(c"\\u2028".p());
            }
            8233 => {
                ret.add_assign_2(c"\\u2029".p());
            }
            _ => {
                if c < 0x20 || c == 0x7F {
                    rt::object!(string, t = string_printf(c"\\x%02X".p(), rt::va!(c)));
                    ret.add_assign(t);
                } else if c >= 0xD800 && c <= 0xDFFF {
                    // Lone surrogate (WTF-8): must be escaped.
                    rt::object!(string, t = string_printf(c"\\u%04X".p(), rt::va!(c)));
                    ret.add_assign(t);
                } else if c < 0x80 {
                    ret.push_back(c as i8);
                } else if c == 0xFFFD && length == 1 {
                    // Malformed input byte; escape it so the output is valid UTF-8.
                    rt::object!(string, t = string_printf(c"\\x%02X".p(), rt::va!(*value.index(pos.wrapping_sub(1)) as u8 as u32)));
                    ret.add_assign(t);
                } else {
                    append_utf8(ret, c);
                }
            }
        }
    }
    ret.push_back(b'"' as i8);
    core::mem::forget(_out);
}

/// Shortest round-trip representation of a double as a JS numeric literal
/// (negative values get a leading '-').
pub unsafe fn number_to_js(ret: Ptr<string>, value: f64) {
    if isnan_f64(value) {
        *ret.m() = string::with_value(c"NaN".p(), rt::zeroed!(allocator<i8>));
        return;
    }
    if isinf_f64(value) {
        *ret.m() = string::with_value(
            if value < 0.0 { c"-Infinity".p() } else { c"Infinity".p() },
            rt::zeroed!(allocator<i8>),
        );
        return;
    }
    if value == 0.0 {
        *ret.m() =
            string::with_value(if signbit_f64(value) { c"-0".p() } else { c"0".p() }, rt::zeroed!(allocator<i8>));
        return;
    }
    rt::local!(buffer, [i8; DOUBLE_TO_STRING_MIN_BUFFER_SIZE as usize]);
    let text = double_to_string_view(
        value,
        Vector::with_data(buffer.cast(), size_of::<[i8; DOUBLE_TO_STRING_MIN_BUFFER_SIZE as usize]>()),
    );
    *ret.m() = string::with_string_view(text, rt::zeroed!(allocator<i8>));
}

/// Prints a FAST subtree as JavaScript source. The output re-parses to a tree
/// with identical semantics (parentheses are derived from precedence, ASI
/// hazards are avoided by always emitting semicolons).
pub unsafe fn print(ret: Ptr<string>, node: Ptr<Node>, options: Ptr<PrintOptions>) {
    print_with_spans(ret, node, options, Ptr::null());
}

pub unsafe fn print_with_spans(
    ret: Ptr<string>,
    node: Ptr<Node>,
    options: Ptr<PrintOptions>,
    spans: Ptr<vector<NodeSpan, allocator<NodeSpan>>>,
) {
    rt::scoped!(Printer, printer = Printer::new(options, spans));
    if !node.is_null() {
        printer.print_node(node);
    }
    printer.finish(ret);
}

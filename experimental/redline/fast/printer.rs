// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/printer.cc, experimental/redline/fast/printer.h

use crate::experimental::redline::base::log::StringPrintf;
use crate::experimental::redline::copies::lib::__iterator::wrap_iter::{
    __wrap_iter_const_Node_ptr_ptr, __wrap_iter_const_Statement_ptr_ptr, __wrap_iter_const_SwitchCase_ptr_ptr,
    op_eq___wrap_iter_const_Node_ptr_ptr_ref, op_eq___wrap_iter_const_Statement_ptr_ptr_ref,
    op_eq___wrap_iter_const_SwitchCase_ptr_ptr_ref,
};
use crate::experimental::redline::copies::lib::__vector::vector::{
    vector_Expression_ptr, vector_NodeSpan, vector_Node_ptr, vector_Statement_ptr, vector_SwitchCase_ptr,
    vector_TemplateElement_ptr, vector_VariableDeclarator_ptr,
};
use crate::experimental::redline::fast::ast::{
    ArrowFunctionExpression, BinaryOp, BinaryPrecedence, BlockStatement, CatchClause, ClassBody, ClassData, Expression,
    FunctionData, FunctionExpression, LogicalExpression, LogicalOp, LogicalPrecedence, Node, NodeKind, NumericLiteral,
    OperatorText, OperatorText_AssignOp, OperatorText_BinaryOp, OperatorText_LogicalOp, OperatorText_UpdateOp, Program,
    Property, Statement, StringLiteral, SwitchCase, TemplateLiteral, VariableDeclaration, VariableDeclarator,
    VariableKindText, binary_op, logical_op, meta_property_kind, method_kind, node_kind, property_kind, unary_op,
    update_op,
};
use crate::experimental::redline::fast::lexer::{AppendUtf8, DecodeUtf8};
use crate::lib::__math::traits::{isinf_f64, isnan_f64};
use crate::lib::__memory::allocator::allocator_i8;
use crate::lib::string::string;
use crate::lib::string_view::{op_eq_i8_char_traits_i8_1, string_view};
use crate::src::base::vector::Vector_i8;
use crate::src::copies::lib::__math::traits::signbit_void_f64;
use crate::src::numbers::conversions::DoubleToStringView;

// Expression precedence levels used by the printer (higher binds tighter).
pub type Precedence = i32;
pub const kPrecSequence: Precedence = 0;
pub const kPrecAssign: Precedence = 1;
pub const kPrecConditional: Precedence = 2;
pub const kPrecNullish: Precedence = 3;
pub const kPrecOr: Precedence = 4;
pub const kPrecAnd: Precedence = 5;
pub const kPrecBitOr: Precedence = 6;
pub const kPrecBitXor: Precedence = 7;
pub const kPrecBitAnd: Precedence = 8;
pub const kPrecEquality: Precedence = 9;
pub const kPrecRelational: Precedence = 10;
pub const kPrecShift: Precedence = 11;
pub const kPrecAdditive: Precedence = 12;
pub const kPrecMultiplicative: Precedence = 13;
pub const kPrecExponent: Precedence = 14;
pub const kPrecUnary: Precedence = 15;
pub const kPrecPostfix: Precedence = 16;
pub const kPrecCall: Precedence = 18;
pub const kPrecMember: Precedence = 19;
pub const kPrecPrimary: Precedence = 20;

pub unsafe fn BinaryPrec(op: BinaryOp) -> i32 { 2i32.wrapping_add(BinaryPrecedence(op)) }

pub unsafe fn LogicalPrec(op: LogicalOp) -> i32 { 2i32.wrapping_add(LogicalPrecedence(op)) }

pub unsafe fn IsAllDigits(text: string_view) -> bool {
    if text.__Cr_empty_const_13357() {
        return false;
    }
    for c in rt::values(text.__Cr_begin_const_61e5c().__i_, text.__Cr_end_const_25be7().__i_) {
        if !(c >= b'0' as i8 && c <= b'9' as i8) && c as u8 != b'_' {
            return false;
        }
    }
    true
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Printer {
    pub options_: *const PrintOptions,
    pub spans_: *mut vector_NodeSpan,
    pub out_: string,
    pub indent_: i32,
    pub no_in_: bool,
}

impl rt::Destroy for Printer {
    #[inline(always)]
    unsafe fn destroy(this: *mut Printer) { Printer::dtor(this) }
}

impl Printer {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).out_); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, options: *const PrintOptions, spans: *mut vector_NodeSpan) {
        (*this).options_ = options;
        (*this).spans_ = spans;
        string::ctor(&raw mut (*this).out_);
        (*this).indent_ = 0;
        (*this).no_in_ = false;
    }

    #[inline]
    pub unsafe fn Finish(ret: *mut string, this: *mut Self) {
        string::__Cr_ctor_string_ref_c350e(ret, &raw mut (*this).out_);
    }

    #[inline]
    pub unsafe fn PrintNode(this: *mut Self, node: *const Node) {
        if (*node).IsExpression() {
            Self::PrintExpression(this, Node::Cast_Expression_const(node), kPrecSequence);
        } else if (*node).IsStatement() {
            Self::PrintStatement(this, Node::Cast_Statement_const(node));
        } else {
            match (*node).kind {
                node_kind::kProgram => {
                    Self::PrintProgram(this, Node::Cast_Program_const(node));
                }
                node_kind::kVariableDeclarator => {
                    Self::PrintDeclarator(this, Node::Cast_VariableDeclarator_const(node));
                }
                node_kind::kSwitchCase => {
                    Self::PrintSwitchCase(this, Node::Cast_SwitchCase_const(node));
                }
                node_kind::kCatchClause => {
                    Self::PrintCatchClause(this, Node::Cast_CatchClause_const(node));
                }
                node_kind::kProperty => {
                    Self::PrintProperty(this, Node::Cast_Property_const(node));
                }
                node_kind::kClassBody => {
                    Self::PrintClassBody(this, Node::Cast_ClassBody_const(node));
                }
                node_kind::kMethodDefinition | node_kind::kPropertyDefinition | node_kind::kStaticBlock => {
                    Self::PrintClassMember(this, node);
                }
                node_kind::kTemplateElement => {
                    Self::Emit_string_view(this, (*Node::Cast_TemplateElement_const(node)).raw);
                }
                _ => {
                    Self::Emit_string_view(this, string_view { __data_: c"/* ? */".as_ptr(), __size_: 7 });
                }
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Printer_SpanScope {
    pub printer_: *mut Printer,
    pub node_: *const Node,
    pub start_: i32,
}

impl rt::Destroy for Printer_SpanScope {
    #[inline(always)]
    unsafe fn destroy(this: *mut Printer_SpanScope) { Printer_SpanScope::dtor(this) }
}

impl Printer_SpanScope {
    #[inline]
    pub unsafe fn new(printer: *mut Printer, node: *const Node) -> Self {
        Self { printer_: printer, node_: node, start_: string::size(&raw const (*printer).out_) as i32 }
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        if !(*(*this).printer_).spans_.is_null() {
            vector_NodeSpan::push_back(
                (*(*this).printer_).spans_,
                &mut NodeSpan {
                    node_id: (*(*this).node_).id,
                    start: (*this).start_,
                    end: string::size(&raw const (*(*this).printer_).out_) as i32,
                },
            );
        }
    }
}

// Clears the "no `in`" restriction inside brackets/braces/function bodies.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Printer_AllowIn {
    pub printer_: *mut Printer,
    pub saved_: bool,
}

impl rt::Destroy for Printer_AllowIn {
    #[inline(always)]
    unsafe fn destroy(this: *mut Printer_AllowIn) { Printer_AllowIn::dtor(this) }
}

impl Printer_AllowIn {
    #[inline]
    pub unsafe fn new(printer: *mut Printer) -> Self {
        let this = Self { printer_: printer, saved_: (*printer).no_in_ };
        (*this.printer_).no_in_ = false;
        this
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { (*(*this).printer_).no_in_ = (*this).saved_; }
}

impl Printer {
    #[inline]
    pub unsafe fn Emit_string_view(this: *mut Self, text: string_view) {
        string::append_string_view_0(&raw mut (*this).out_, text);
    }

    #[inline]
    pub unsafe fn Emit(this: *mut Self, c: i8) { string::push_back(&raw mut (*this).out_, c); }

    #[inline]
    pub unsafe fn Newline(this: *mut Self) {
        if !(*(*this).options_).pretty {
            Self::Emit(this, b' ' as i8);
            return;
        }
        Self::Emit(this, b'\n' as i8);
        let mut i: i32 = 0;
        while i < (*this).indent_ {
            Self::Emit_string_view(this, string_view { __data_: c"  ".as_ptr(), __size_: 2 });
            i = i.wrapping_add(1);
        }
    }

    // With PrintOptions::node_ids, simple statements get a trailing
    // `// nN` comment and compound statements (blocks, loops, functions, ...)
    // a leading `/*nN*/` marker, so that every statement id is visible.
    #[inline]
    pub unsafe fn IsSimpleStatement(kind: NodeKind) -> bool {
        match kind {
            node_kind::kExpressionStatement
            | node_kind::kVariableDeclaration
            | node_kind::kReturnStatement
            | node_kind::kThrowStatement
            | node_kind::kBreakStatement
            | node_kind::kContinueStatement
            | node_kind::kEmptyStatement
            | node_kind::kDebuggerStatement => true,
            _ => false,
        }
    }

    #[inline]
    pub unsafe fn EmitLeadingNodeId(this: *mut Self, node: *const Node) {
        if (*(*this).options_).node_ids && !Self::IsSimpleStatement((*node).kind) {
            {
                rt::temp!(t_1, string);
                StringPrintf(t_1.p(), c"/*n%u*/ ".as_ptr(), rt::va!((*node).id));
                Self::Emit_string_view(this, string::to_string_view(t_1.live()));
            }
        }
    }

    #[inline]
    pub unsafe fn EmitTrailingNodeId(this: *mut Self, node: *const Node) {
        if (*(*this).options_).node_ids && Self::IsSimpleStatement((*node).kind) {
            {
                rt::temp!(t_1, string);
                StringPrintf(t_1.p(), c"  // n%u".as_ptr(), rt::va!((*node).id));
                Self::Emit_string_view(this, string::to_string_view(t_1.live()));
            }
        }
    }

    #[inline]
    pub unsafe fn PrintProgram(this: *mut Self, program: *const Program) {
        let _span = rt::scoped(Printer_SpanScope::new(this, program as *const Node));
        let mut i: usize = 0;
        while i < vector_Statement_ptr::size(&raw const (*program).body) {
            if i > 0 {
                Self::Newline(this);
            }
            Self::PrintStatement(this, *vector_Statement_ptr::op_index_const(&raw const (*program).body, i));
            i = i.wrapping_add(1);
        }
        if (*(*this).options_).pretty && !vector_Statement_ptr::empty(&raw const (*program).body) {
            Self::Emit(this, b'\n' as i8);
        }
    }

    #[inline]
    pub unsafe fn PrintStatementList(this: *mut Self, statements: *const vector_Statement_ptr) {
        (*this).indent_ = (*this).indent_.wrapping_add(1);
        let mut begin_1 = vector_Statement_ptr::begin_const(statements);
        let end_1 = vector_Statement_ptr::end_const(statements);
        while !op_eq___wrap_iter_const_Statement_ptr_ptr_ref(begin_1, end_1) {
            let statement = *begin_1.op_deref() as *const Statement;
            Self::Newline(this);
            Self::PrintStatement(this, statement);
            __wrap_iter_const_Statement_ptr_ptr::op_inc(&raw mut begin_1);
        }
        (*this).indent_ = (*this).indent_.wrapping_sub(1);
    }

    #[inline]
    pub unsafe fn PrintBlock(this: *mut Self, block: *const BlockStatement) {
        let _span = rt::scoped(Printer_SpanScope::new(this, &raw const (*block).base.base));
        let _allow_in = rt::scoped(Printer_AllowIn::new(this));
        Self::Emit(this, b'{' as i8);
        if vector_Statement_ptr::empty(&raw const (*block).body) {
            Self::Emit(this, b'}' as i8);
            return;
        }
        Self::PrintStatementList(this, &raw const (*block).body);
        Self::Newline(this);
        Self::Emit(this, b'}' as i8);
    }

    // Prints the body of if/loops/with/labeled statements.
    #[inline]
    pub unsafe fn PrintBody(this: *mut Self, body: *const Statement) {
        if (*body).base.Is_BlockStatement() {
            Self::Emit(this, b' ' as i8);
            Self::PrintBlock(this, Node::Cast_BlockStatement_const(body as *const Node));
            return;
        }
        if (*body).base.Is_EmptyStatement() {
            Self::Emit(this, b';' as i8);
            return;
        }
        (*this).indent_ = (*this).indent_.wrapping_add(1);
        Self::Newline(this);
        Self::PrintStatement(this, body);
        (*this).indent_ = (*this).indent_.wrapping_sub(1);
    }

    // True if `statement` ends with an `if` without `else` (so that an `else`
    // following it would bind to the wrong `if`).
    #[inline]
    pub unsafe fn EndsWithDanglingIf(mut statement: *const Statement) -> bool {
        while !statement.is_null() {
            match (*statement).base.kind {
                node_kind::kIfStatement => {
                    let if_statement = Node::Cast_IfStatement_const(statement as *const Node);
                    if (*if_statement).alternate.is_null() {
                        return true;
                    }
                    statement = (*if_statement).alternate;
                }
                node_kind::kLabeledStatement => {
                    statement = (*Node::Cast_LabeledStatement_const(statement as *const Node)).body;
                }
                node_kind::kWithStatement => {
                    statement = (*Node::Cast_WithStatement_const(statement as *const Node)).body;
                }
                node_kind::kWhileStatement => {
                    statement = (*Node::Cast_WhileStatement_const(statement as *const Node)).body;
                }
                node_kind::kForStatement => {
                    statement = (*Node::Cast_ForStatement_const(statement as *const Node)).body;
                }
                node_kind::kForInStatement => {
                    statement = (*Node::Cast_ForInStatement_const(statement as *const Node)).body;
                }
                node_kind::kForOfStatement => {
                    statement = (*Node::Cast_ForOfStatement_const(statement as *const Node)).body;
                }
                _ => return false,
            }
        }
        false
    }

    #[inline]
    pub unsafe fn PrintStatement(this: *mut Self, statement: *const Statement) {
        let _span = rt::scoped(Printer_SpanScope::new(this, statement as *const Node));
        Self::EmitLeadingNodeId(this, statement as *const Node);
        match (*statement).base.kind {
            node_kind::kExpressionStatement => {
                let s = Node::Cast_ExpressionStatement_const(statement as *const Node);
                if (*s).is_directive
                    && (*(*s).expression).base.Is_StringLiteral()
                    && !(*Node::Cast_StringLiteral((*s).expression as *mut Node)).raw.__Cr_empty_const_13357()
                {
                    Self::Emit_string_view(this, (*Node::Cast_StringLiteral((*s).expression as *mut Node)).raw);
                } else if Self::StartsWithForbiddenToken((*s).expression) {
                    Self::Emit(this, b'(' as i8);
                    {
                        let _allow_in = rt::scoped(Printer_AllowIn::new(this));
                        Self::PrintExpression(this, (*s).expression, kPrecSequence);
                    }
                    Self::Emit(this, b')' as i8);
                } else {
                    Self::PrintExpression(this, (*s).expression, kPrecSequence);
                }
                Self::Emit(this, b';' as i8);
            }
            node_kind::kBlockStatement => {
                Self::PrintBlock(this, Node::Cast_BlockStatement_const(statement as *const Node));
            }
            node_kind::kEmptyStatement => {
                Self::Emit(this, b';' as i8);
            }
            node_kind::kDebuggerStatement => {
                Self::Emit_string_view(this, string_view { __data_: c"debugger;".as_ptr(), __size_: 9 });
            }
            node_kind::kWithStatement => {
                let s = Node::Cast_WithStatement_const(statement as *const Node);
                Self::Emit_string_view(this, string_view { __data_: c"with (".as_ptr(), __size_: 6 });
                Self::PrintExpression(this, (*s).object, kPrecSequence);
                Self::Emit(this, b')' as i8);
                Self::PrintBody(this, (*s).body);
            }
            node_kind::kReturnStatement => {
                let s = Node::Cast_ReturnStatement_const(statement as *const Node);
                Self::Emit_string_view(this, string_view { __data_: c"return".as_ptr(), __size_: 6 });
                if !(*s).argument.is_null() {
                    Self::Emit(this, b' ' as i8);
                    Self::PrintExpression(this, (*s).argument, kPrecSequence);
                }
                Self::Emit(this, b';' as i8);
            }
            node_kind::kLabeledStatement => {
                let s = Node::Cast_LabeledStatement_const(statement as *const Node);
                Self::Emit_string_view(this, (*(*s).label).name);
                Self::Emit(this, b':' as i8);
                if (*(*s).body).base.Is_BlockStatement() {
                    Self::Emit(this, b' ' as i8);
                    Self::PrintBlock(this, Node::Cast_BlockStatement((*s).body as *mut Node));
                } else {
                    Self::Emit(this, b' ' as i8);
                    Self::PrintStatement(this, (*s).body);
                }
            }
            node_kind::kBreakStatement => {
                let s = Node::Cast_BreakStatement_const(statement as *const Node);
                Self::Emit_string_view(this, string_view { __data_: c"break".as_ptr(), __size_: 5 });
                if !(*s).label.is_null() {
                    Self::Emit(this, b' ' as i8);
                    Self::Emit_string_view(this, (*(*s).label).name);
                }
                Self::Emit(this, b';' as i8);
            }
            node_kind::kContinueStatement => {
                let s = Node::Cast_ContinueStatement_const(statement as *const Node);
                Self::Emit_string_view(this, string_view { __data_: c"continue".as_ptr(), __size_: 8 });
                if !(*s).label.is_null() {
                    Self::Emit(this, b' ' as i8);
                    Self::Emit_string_view(this, (*(*s).label).name);
                }
                Self::Emit(this, b';' as i8);
            }
            node_kind::kIfStatement => {
                let s = Node::Cast_IfStatement_const(statement as *const Node);
                Self::Emit_string_view(this, string_view { __data_: c"if (".as_ptr(), __size_: 4 });
                Self::PrintExpression(this, (*s).test, kPrecSequence);
                Self::Emit(this, b')' as i8);
                if !(*s).alternate.is_null()
                    && !(*(*s).consequent).base.Is_BlockStatement()
                    && Self::EndsWithDanglingIf((*s).consequent)
                {
                    Self::Emit_string_view(this, string_view { __data_: c" {".as_ptr(), __size_: 2 });
                    (*this).indent_ = (*this).indent_.wrapping_add(1);
                    Self::Newline(this);
                    Self::PrintStatement(this, (*s).consequent);
                    (*this).indent_ = (*this).indent_.wrapping_sub(1);
                    Self::Newline(this);
                    Self::Emit(this, b'}' as i8);
                } else {
                    Self::PrintBody(this, (*s).consequent);
                }
                if !(*s).alternate.is_null() {
                    if (*(*s).consequent).base.Is_BlockStatement() {
                        Self::Emit(this, b' ' as i8);
                    } else {
                        Self::Newline(this);
                    }
                    Self::Emit_string_view(this, string_view { __data_: c"else".as_ptr(), __size_: 4 });
                    if (*(*s).alternate).base.Is_IfStatement() {
                        Self::Emit(this, b' ' as i8);
                        Self::PrintStatement(this, (*s).alternate);
                    } else {
                        Self::PrintBody(this, (*s).alternate);
                    }
                }
            }
            node_kind::kSwitchStatement => {
                let s = Node::Cast_SwitchStatement_const(statement as *const Node);
                Self::Emit_string_view(this, string_view { __data_: c"switch (".as_ptr(), __size_: 8 });
                Self::PrintExpression(this, (*s).discriminant, kPrecSequence);
                Self::Emit_string_view(this, string_view { __data_: c") {".as_ptr(), __size_: 3 });
                (*this).indent_ = (*this).indent_.wrapping_add(1);
                let range_1: *const vector_SwitchCase_ptr = &raw const (*s).cases;
                let mut begin_1 = vector_SwitchCase_ptr::begin_const(range_1);
                let end_1 = vector_SwitchCase_ptr::end_const(range_1);
                while !op_eq___wrap_iter_const_SwitchCase_ptr_ptr_ref(begin_1, end_1) {
                    let switch_case = *begin_1.op_deref() as *const SwitchCase;
                    Self::Newline(this);
                    Self::PrintSwitchCase(this, switch_case);
                    __wrap_iter_const_SwitchCase_ptr_ptr::op_inc(&raw mut begin_1);
                }
                (*this).indent_ = (*this).indent_.wrapping_sub(1);
                Self::Newline(this);
                Self::Emit(this, b'}' as i8);
            }
            node_kind::kThrowStatement => {
                let s = Node::Cast_ThrowStatement_const(statement as *const Node);
                Self::Emit_string_view(this, string_view { __data_: c"throw ".as_ptr(), __size_: 6 });
                Self::PrintExpression(this, (*s).argument, kPrecSequence);
                Self::Emit(this, b';' as i8);
            }
            node_kind::kTryStatement => {
                let s = Node::Cast_TryStatement_const(statement as *const Node);
                Self::Emit_string_view(this, string_view { __data_: c"try ".as_ptr(), __size_: 4 });
                Self::PrintBlock(this, (*s).block);
                if !(*s).handler.is_null() {
                    Self::Emit(this, b' ' as i8);
                    Self::PrintCatchClause(this, (*s).handler);
                }
                if !(*s).finalizer.is_null() {
                    Self::Emit_string_view(this, string_view { __data_: c" finally ".as_ptr(), __size_: 9 });
                    Self::PrintBlock(this, (*s).finalizer);
                }
            }
            node_kind::kWhileStatement => {
                let s = Node::Cast_WhileStatement_const(statement as *const Node);
                Self::Emit_string_view(this, string_view { __data_: c"while (".as_ptr(), __size_: 7 });
                Self::PrintExpression(this, (*s).test, kPrecSequence);
                Self::Emit(this, b')' as i8);
                Self::PrintBody(this, (*s).body);
            }
            node_kind::kDoWhileStatement => {
                let s = Node::Cast_DoWhileStatement_const(statement as *const Node);
                Self::Emit_string_view(this, string_view { __data_: c"do".as_ptr(), __size_: 2 });
                Self::PrintBody(this, (*s).body);
                if (*(*s).body).base.Is_BlockStatement() {
                    Self::Emit(this, b' ' as i8);
                } else {
                    Self::Newline(this);
                }
                Self::Emit_string_view(this, string_view { __data_: c"while (".as_ptr(), __size_: 7 });
                Self::PrintExpression(this, (*s).test, kPrecSequence);
                Self::Emit_string_view(this, string_view { __data_: c");".as_ptr(), __size_: 2 });
            }
            node_kind::kForStatement => {
                let s = Node::Cast_ForStatement_const(statement as *const Node);
                Self::Emit_string_view(this, string_view { __data_: c"for (".as_ptr(), __size_: 5 });
                if !(*s).init.is_null() {
                    let saved = (*this).no_in_;
                    (*this).no_in_ = true;
                    if (*(*s).init).Is_VariableDeclaration() {
                        Self::PrintVariableDeclaration(this, Node::Cast_VariableDeclaration((*s).init), false);
                    } else {
                        Self::PrintExpression(this, Node::Cast_Expression((*s).init), kPrecSequence);
                    }
                    (*this).no_in_ = saved;
                }
                Self::Emit(this, b';' as i8);
                if !(*s).test.is_null() {
                    Self::Emit(this, b' ' as i8);
                    Self::PrintExpression(this, (*s).test, kPrecSequence);
                }
                Self::Emit(this, b';' as i8);
                if !(*s).update.is_null() {
                    Self::Emit(this, b' ' as i8);
                    Self::PrintExpression(this, (*s).update, kPrecSequence);
                }
                Self::Emit(this, b')' as i8);
                Self::PrintBody(this, (*s).body);
            }
            node_kind::kForInStatement => {
                let s = Node::Cast_ForInStatement_const(statement as *const Node);
                Self::Emit_string_view(this, string_view { __data_: c"for (".as_ptr(), __size_: 5 });
                Self::PrintForEachLeft(this, (*s).left, false);
                Self::Emit_string_view(this, string_view { __data_: c" in ".as_ptr(), __size_: 4 });
                Self::PrintExpression(this, (*s).right, kPrecSequence);
                Self::Emit(this, b')' as i8);
                Self::PrintBody(this, (*s).body);
            }
            node_kind::kForOfStatement => {
                let s = Node::Cast_ForOfStatement_const(statement as *const Node);
                Self::Emit_string_view(
                    this,
                    string_view::__Cr_new_i8_ptr_1bb49(if (*s).is_await {
                        c"for await (".as_ptr()
                    } else {
                        c"for (".as_ptr()
                    }),
                );
                Self::PrintForEachLeft(this, (*s).left, true);
                Self::Emit_string_view(this, string_view { __data_: c" of ".as_ptr(), __size_: 4 });
                Self::PrintExpression(this, (*s).right, kPrecAssign);
                Self::Emit(this, b')' as i8);
                Self::PrintBody(this, (*s).body);
            }
            node_kind::kFunctionDeclaration => {
                let p_ = Node::Cast_FunctionDeclaration_const(statement as *const Node);
                Self::PrintFunction(
                    this,
                    if p_.is_null() { std::ptr::null::<FunctionData>() } else { &raw const (*p_).base_FunctionData },
                    statement as *const Node,
                );
            }
            node_kind::kVariableDeclaration => {
                Self::PrintVariableDeclaration(
                    this,
                    Node::Cast_VariableDeclaration_const(statement as *const Node),
                    true,
                );
            }
            node_kind::kClassDeclaration => {
                let p_ = Node::Cast_ClassDeclaration_const(statement as *const Node);
                Self::PrintClass(
                    this,
                    if p_.is_null() { std::ptr::null::<ClassData>() } else { &raw const (*p_).base_ClassData },
                    statement as *const Node,
                );
            }
            _ => {
                Self::Emit_string_view(
                    this,
                    string_view { __data_: c"/* unknown statement */;".as_ptr(), __size_: 24 },
                );
            }
        }
        Self::EmitTrailingNodeId(this, statement as *const Node);
    }

    #[inline]
    pub unsafe fn PrintForEachLeft(this: *mut Self, left: *const Node, for_of: bool) {
        let saved = (*this).no_in_;
        (*this).no_in_ = true;
        if (*left).Is_VariableDeclaration() {
            Self::PrintVariableDeclaration(this, Node::Cast_VariableDeclaration_const(left), false);
        } else {
            // `for (async of ...)` is forbidden, but `for ((async) of ...)` is
            // fine; the caller tells us whether this is a for-of head.
            let expression = Node::Cast_Expression_const(left);
            let is_async_identifier: bool = (*expression).base.Is_Identifier()
                && op_eq_i8_char_traits_i8_1(
                    (*Node::Cast_Identifier_const(expression as *const Node)).name,
                    string_view { __data_: c"async".as_ptr(), __size_: 5 },
                );
            if is_async_identifier && for_of {
                Self::Emit(this, b'(' as i8);
                Self::PrintExpression(this, expression, kPrecSequence);
                Self::Emit(this, b')' as i8);
            } else {
                Self::PrintExpression(this, expression, kPrecCall);
            }
        }
        (*this).no_in_ = saved;
    }

    #[inline]
    pub unsafe fn PrintSwitchCase(this: *mut Self, switch_case: *const SwitchCase) {
        let _span = rt::scoped(Printer_SpanScope::new(this, switch_case as *const Node));
        if !(*switch_case).test.is_null() {
            Self::Emit_string_view(this, string_view { __data_: c"case ".as_ptr(), __size_: 5 });
            Self::PrintExpression(this, (*switch_case).test, kPrecSequence);
            Self::Emit(this, b':' as i8);
        } else {
            Self::Emit_string_view(this, string_view { __data_: c"default:".as_ptr(), __size_: 8 });
        }
        Self::PrintStatementList(this, &raw const (*switch_case).consequent);
    }

    #[inline]
    pub unsafe fn PrintCatchClause(this: *mut Self, handler: *const CatchClause) {
        let _span = rt::scoped(Printer_SpanScope::new(this, handler as *const Node));
        Self::Emit_string_view(this, string_view { __data_: c"catch".as_ptr(), __size_: 5 });
        if !(*handler).param.is_null() {
            Self::Emit_string_view(this, string_view { __data_: c" (".as_ptr(), __size_: 2 });
            Self::PrintPattern(this, (*handler).param);
            Self::Emit(this, b')' as i8);
        }
        Self::Emit(this, b' ' as i8);
        Self::PrintBlock(this, (*handler).body);
    }

    #[inline]
    pub unsafe fn PrintVariableDeclaration(
        this: *mut Self,
        declaration: *const VariableDeclaration,
        with_semicolon: bool,
    ) {
        let _span = rt::scoped(Printer_SpanScope::new(this, &raw const (*declaration).base.base));
        Self::Emit_string_view(
            this,
            string_view::__Cr_new_i8_ptr_1bb49(VariableKindText((*declaration).declaration_kind)),
        );
        Self::Emit(this, b' ' as i8);
        let mut i: usize = 0;
        while i < vector_VariableDeclarator_ptr::size(&raw const (*declaration).declarations) {
            if i > 0 {
                Self::Emit_string_view(this, string_view { __data_: c", ".as_ptr(), __size_: 2 });
            }
            Self::PrintDeclarator(
                this,
                *vector_VariableDeclarator_ptr::op_index_const(&raw const (*declaration).declarations, i),
            );
            i = i.wrapping_add(1);
        }
        if with_semicolon {
            Self::Emit(this, b';' as i8);
        }
    }

    #[inline]
    pub unsafe fn PrintDeclarator(this: *mut Self, declarator: *const VariableDeclarator) {
        let _span = rt::scoped(Printer_SpanScope::new(this, declarator as *const Node));
        Self::PrintPattern(this, (*declarator).target);
        if !(*declarator).init.is_null() {
            Self::Emit_string_view(this, string_view { __data_: c" = ".as_ptr(), __size_: 3 });
            Self::PrintExpression(this, (*declarator).init, kPrecAssign);
        }
    }

    #[inline]
    pub unsafe fn PrintParams(this: *mut Self, params: *const vector_Expression_ptr) {
        let _allow_in = rt::scoped(Printer_AllowIn::new(this));
        Self::Emit(this, b'(' as i8);
        let mut i: usize = 0;
        while i < vector_Expression_ptr::size(params) {
            if i > 0 {
                Self::Emit_string_view(this, string_view { __data_: c", ".as_ptr(), __size_: 2 });
            }
            Self::PrintPattern(this, *vector_Expression_ptr::op_index_const(params, i));
            i = i.wrapping_add(1);
        }
        Self::Emit(this, b')' as i8);
    }

    #[inline]
    pub unsafe fn PrintFunctionBody(this: *mut Self, body: *const BlockStatement) {
        let _allow_in = rt::scoped(Printer_AllowIn::new(this));
        Self::PrintBlock(this, body);
    }

    #[inline]
    pub unsafe fn PrintFunction(this: *mut Self, fn_: *const FunctionData, node: *const Node) {
        let _span = rt::scoped(Printer_SpanScope::new(this, node));
        if (*fn_).is_async {
            Self::Emit_string_view(this, string_view { __data_: c"async ".as_ptr(), __size_: 6 });
        }
        Self::Emit_string_view(this, string_view { __data_: c"function".as_ptr(), __size_: 8 });
        if (*fn_).is_generator {
            Self::Emit(this, b'*' as i8);
        }
        if !(*fn_).name.is_null() {
            Self::Emit(this, b' ' as i8);
            Self::Emit_string_view(this, (*(*fn_).name).name);
        }
        Self::PrintParams(this, &raw const (*fn_).params);
        Self::Emit(this, b' ' as i8);
        Self::PrintFunctionBody(this, (*fn_).body);
    }

    #[inline]
    pub unsafe fn PrintArrow(this: *mut Self, arrow: *const ArrowFunctionExpression) {
        if (*arrow).base_FunctionData.is_async {
            Self::Emit_string_view(this, string_view { __data_: c"async ".as_ptr(), __size_: 6 });
        }
        Self::PrintParams(this, &raw const (*arrow).base_FunctionData.params);
        Self::Emit_string_view(this, string_view { __data_: c" => ".as_ptr(), __size_: 4 });
        if !(*arrow).base_FunctionData.body.is_null() {
            Self::PrintFunctionBody(this, (*arrow).base_FunctionData.body);
            return;
        }
        let body = (*arrow).base_FunctionData.expression_body as *const Expression;
        if (*body).base.Is_ObjectExpression() || Self::StartsWithObjectLiteral(body) {
            Self::Emit(this, b'(' as i8);
            let _allow_in = rt::scoped(Printer_AllowIn::new(this));
            Self::PrintExpression(this, body, kPrecSequence);
            Self::Emit(this, b')' as i8);
        } else {
            Self::PrintExpression(this, body, kPrecAssign);
        }
    }

    #[inline]
    pub unsafe fn PrintClass(this: *mut Self, cls: *const ClassData, node: *const Node) {
        let _span = rt::scoped(Printer_SpanScope::new(this, node));
        let _allow_in = rt::scoped(Printer_AllowIn::new(this));
        Self::Emit_string_view(this, string_view { __data_: c"class".as_ptr(), __size_: 5 });
        if !(*cls).name.is_null() {
            Self::Emit(this, b' ' as i8);
            Self::Emit_string_view(this, (*(*cls).name).name);
        }
        if !(*cls).super_class.is_null() {
            Self::Emit_string_view(this, string_view { __data_: c" extends ".as_ptr(), __size_: 9 });
            Self::PrintExpression(this, (*cls).super_class, kPrecCall);
        }
        Self::Emit(this, b' ' as i8);
        Self::PrintClassBody(this, (*cls).body);
    }

    #[inline]
    pub unsafe fn PrintClassBody(this: *mut Self, body: *const ClassBody) {
        let _span = rt::scoped(Printer_SpanScope::new(this, body as *const Node));
        Self::Emit(this, b'{' as i8);
        if vector_Node_ptr::empty(&raw const (*body).members) {
            Self::Emit(this, b'}' as i8);
            return;
        }
        (*this).indent_ = (*this).indent_.wrapping_add(1);
        let range_1: *const vector_Node_ptr = &raw const (*body).members;
        let mut begin_1 = vector_Node_ptr::begin_const(range_1);
        let end_1 = vector_Node_ptr::end_const(range_1);
        while !op_eq___wrap_iter_const_Node_ptr_ptr_ref(begin_1, end_1) {
            let member = *begin_1.op_deref() as *const Node;
            Self::Newline(this);
            Self::PrintClassMember(this, member);
            __wrap_iter_const_Node_ptr_ptr::op_inc(&raw mut begin_1);
        }
        (*this).indent_ = (*this).indent_.wrapping_sub(1);
        Self::Newline(this);
        Self::Emit(this, b'}' as i8);
    }

    #[inline]
    pub unsafe fn PrintPropertyKey(this: *mut Self, key: *const Expression, computed: bool) {
        if computed {
            Self::Emit(this, b'[' as i8);
            let _allow_in = rt::scoped(Printer_AllowIn::new(this));
            Self::PrintExpression(this, key, kPrecAssign);
            Self::Emit(this, b']' as i8);
            return;
        }
        match (*key).base.kind {
            node_kind::kIdentifier => {
                Self::Emit_string_view(this, (*Node::Cast_Identifier_const(key as *const Node)).name);
            }
            node_kind::kPrivateIdentifier => {
                Self::Emit(this, b'#' as i8);
                Self::Emit_string_view(this, (*Node::Cast_PrivateIdentifier_const(key as *const Node)).name);
            }
            node_kind::kStringLiteral => {
                Self::PrintStringLiteral(this, Node::Cast_StringLiteral_const(key as *const Node));
            }
            node_kind::kNumericLiteral => {
                Self::PrintNumericLiteral(this, Node::Cast_NumericLiteral_const(key as *const Node), false);
            }
            node_kind::kBigIntLiteral => {
                Self::Emit_string_view(this, (*Node::Cast_BigIntLiteral_const(key as *const Node)).raw);
            }
            _ => {
                // Not a valid non-computed key; print computed to stay parseable.
                Self::Emit(this, b'[' as i8);
                Self::PrintExpression(this, key, kPrecAssign);
                Self::Emit(this, b']' as i8);
            }
        }
    }

    #[inline]
    pub unsafe fn PrintMethodSignatureAndBody(this: *mut Self, fn_: *const FunctionExpression) {
        Self::PrintParams(this, &raw const (*fn_).base_FunctionData.params);
        Self::Emit(this, b' ' as i8);
        Self::PrintFunctionBody(this, (*fn_).base_FunctionData.body);
    }

    #[inline]
    pub unsafe fn PrintClassMember(this: *mut Self, member: *const Node) {
        let _span = rt::scoped(Printer_SpanScope::new(this, member));
        match (*member).kind {
            node_kind::kMethodDefinition => {
                let m = Node::Cast_MethodDefinition_const(member);
                if (*m).is_static {
                    Self::Emit_string_view(this, string_view { __data_: c"static ".as_ptr(), __size_: 7 });
                }
                if (*m).method_kind == method_kind::kGet {
                    Self::Emit_string_view(this, string_view { __data_: c"get ".as_ptr(), __size_: 4 });
                }
                if (*m).method_kind == method_kind::kSet {
                    Self::Emit_string_view(this, string_view { __data_: c"set ".as_ptr(), __size_: 4 });
                }
                if (*(*m).value).base_FunctionData.is_async {
                    Self::Emit_string_view(this, string_view { __data_: c"async ".as_ptr(), __size_: 6 });
                }
                if (*(*m).value).base_FunctionData.is_generator {
                    Self::Emit(this, b'*' as i8);
                }
                Self::PrintPropertyKey(this, (*m).key, (*m).computed);
                Self::PrintMethodSignatureAndBody(this, (*m).value);
            }
            node_kind::kPropertyDefinition => {
                let p = Node::Cast_PropertyDefinition_const(member);
                if (*p).is_static {
                    Self::Emit_string_view(this, string_view { __data_: c"static ".as_ptr(), __size_: 7 });
                }
                if (*p).is_auto_accessor {
                    Self::Emit_string_view(this, string_view { __data_: c"accessor ".as_ptr(), __size_: 9 });
                }
                Self::PrintPropertyKey(this, (*p).key, (*p).computed);
                if !(*p).value.is_null() {
                    Self::Emit_string_view(this, string_view { __data_: c" = ".as_ptr(), __size_: 3 });
                    let _allow_in = rt::scoped(Printer_AllowIn::new(this));
                    Self::PrintExpression(this, (*p).value, kPrecAssign);
                }
                Self::Emit(this, b';' as i8);
            }
            node_kind::kStaticBlock => {
                let block = Node::Cast_StaticBlock_const(member);
                Self::Emit_string_view(this, string_view { __data_: c"static {".as_ptr(), __size_: 8 });
                Self::PrintStatementList(this, &raw const (*block).body);
                Self::Newline(this);
                Self::Emit(this, b'}' as i8);
            }
            _ => {
                Self::Emit_string_view(this, string_view { __data_: c"/* ? */;".as_ptr(), __size_: 8 });
            }
        }
    }

    #[inline]
    pub unsafe fn PrintProperty(this: *mut Self, property: *const Property) {
        let _span = rt::scoped(Printer_SpanScope::new(this, property as *const Node));
        if (*property).property_kind == property_kind::kGet
            || (*property).property_kind == property_kind::kSet
            || (*property).method
        {
            let fn_ = Node::Cast_FunctionExpression((*property).value as *mut Node);
            if (*property).property_kind == property_kind::kGet {
                Self::Emit_string_view(this, string_view { __data_: c"get ".as_ptr(), __size_: 4 });
            }
            if (*property).property_kind == property_kind::kSet {
                Self::Emit_string_view(this, string_view { __data_: c"set ".as_ptr(), __size_: 4 });
            }
            if (*fn_).base_FunctionData.is_async {
                Self::Emit_string_view(this, string_view { __data_: c"async ".as_ptr(), __size_: 6 });
            }
            if (*fn_).base_FunctionData.is_generator {
                Self::Emit(this, b'*' as i8);
            }
            Self::PrintPropertyKey(this, (*property).key, (*property).computed);
            Self::PrintMethodSignatureAndBody(this, fn_);
            return;
        }
        if (*property).shorthand && !(*property).computed && (*(*property).key).base.Is_Identifier() {
            // `{a}` or `{a = 1}` (in patterns).
            let with_default = Node::As_AssignmentPattern((*property).value as *mut Node);
            if !with_default.is_null() {
                let id = Node::As_Identifier((*with_default).left as *mut Node);
                if !id.is_null() {
                    if op_eq_i8_char_traits_i8_1(
                        (*id).name,
                        (*Node::Cast_Identifier((*property).key as *mut Node)).name,
                    ) {
                        Self::Emit_string_view(this, (*id).name);
                        Self::Emit_string_view(this, string_view { __data_: c" = ".as_ptr(), __size_: 3 });
                        Self::PrintExpression(this, (*with_default).right, kPrecAssign);
                        return;
                    }
                }
            } else {
                let id = Node::As_Identifier((*property).value as *mut Node);
                if !id.is_null() {
                    if op_eq_i8_char_traits_i8_1(
                        (*id).name,
                        (*Node::Cast_Identifier((*property).key as *mut Node)).name,
                    ) {
                        Self::Emit_string_view(this, (*id).name);
                        return;
                    }
                }
            }
        }
        Self::PrintPropertyKey(this, (*property).key, (*property).computed);
        Self::Emit_string_view(this, string_view { __data_: c": ".as_ptr(), __size_: 2 });
        Self::PrintPattern(this, (*property).value);
    }

    // Prints a binding/assignment target (patterns or plain expressions).
    #[inline]
    pub unsafe fn PrintPattern(this: *mut Self, pattern: *const Expression) {
        match (*pattern).base.kind {
            node_kind::kObjectPattern => {
                let _span = rt::scoped(Printer_SpanScope::new(this, pattern as *const Node));
                let _allow_in = rt::scoped(Printer_AllowIn::new(this));
                let p = Node::Cast_ObjectPattern_const(pattern as *const Node);
                Self::Emit(this, b'{' as i8);
                let mut i: usize = 0;
                while i < vector_Node_ptr::size(&raw const (*p).properties) {
                    if i > 0 {
                        Self::Emit_string_view(this, string_view { __data_: c", ".as_ptr(), __size_: 2 });
                    }
                    let entry = *vector_Node_ptr::op_index_const(&raw const (*p).properties, i) as *const Node;
                    let rest = Node::As_RestElement(entry);
                    if !rest.is_null() {
                        let _rest_span = rt::scoped(Printer_SpanScope::new(this, &raw const (*rest).base.base));
                        Self::Emit_string_view(this, string_view { __data_: c"...".as_ptr(), __size_: 3 });
                        Self::PrintPattern(this, (*rest).argument);
                    } else {
                        Self::PrintProperty(this, Node::Cast_Property_const(entry));
                    }
                    i = i.wrapping_add(1);
                }
                Self::Emit(this, b'}' as i8);
            }
            node_kind::kArrayPattern => {
                let _span_2 = rt::scoped(Printer_SpanScope::new(this, pattern as *const Node));
                let _allow_in_2 = rt::scoped(Printer_AllowIn::new(this));
                let p = Node::Cast_ArrayPattern_const(pattern as *const Node);
                Self::Emit(this, b'[' as i8);
                let mut i: usize = 0;
                while i < vector_Expression_ptr::size(&raw const (*p).elements) {
                    'next: {
                        if i > 0 {
                            Self::Emit_string_view(this, string_view { __data_: c", ".as_ptr(), __size_: 2 });
                        }
                        let element =
                            *vector_Expression_ptr::op_index_const(&raw const (*p).elements, i) as *const Expression;
                        if element.is_null() {
                            if i.wrapping_add(1) == vector_Expression_ptr::size(&raw const (*p).elements) {
                                Self::Emit(this, b',' as i8);
                            }
                            break 'next;
                        }
                        Self::PrintPattern(this, element);
                    }
                    i = i.wrapping_add(1);
                }
                Self::Emit(this, b']' as i8);
            }
            node_kind::kRestElement => {
                let _span_3 = rt::scoped(Printer_SpanScope::new(this, pattern as *const Node));
                Self::Emit_string_view(this, string_view { __data_: c"...".as_ptr(), __size_: 3 });
                Self::PrintPattern(this, (*Node::Cast_RestElement_const(pattern as *const Node)).argument);
            }
            node_kind::kAssignmentPattern => {
                let _span_4 = rt::scoped(Printer_SpanScope::new(this, pattern as *const Node));
                let p = Node::Cast_AssignmentPattern_const(pattern as *const Node);
                Self::PrintPattern(this, (*p).left);
                Self::Emit_string_view(this, string_view { __data_: c" = ".as_ptr(), __size_: 3 });
                Self::PrintExpression(this, (*p).right, kPrecAssign);
            }
            _ => {
                Self::PrintExpression(this, pattern, kPrecAssign);
            }
        }
    }

    #[inline]
    pub unsafe fn PrecedenceOf(e: *const Expression) -> i32 {
        match (*e).base.kind {
            node_kind::kSequenceExpression => kPrecSequence,
            node_kind::kAssignmentExpression | node_kind::kArrowFunctionExpression | node_kind::kYieldExpression => {
                kPrecAssign
            }
            node_kind::kConditionalExpression => kPrecConditional,
            node_kind::kLogicalExpression => LogicalPrec((*Node::Cast_LogicalExpression_const(e as *const Node)).op),
            node_kind::kBinaryExpression => BinaryPrec((*Node::Cast_BinaryExpression_const(e as *const Node)).op),
            node_kind::kUnaryExpression | node_kind::kAwaitExpression => kPrecUnary,
            node_kind::kUpdateExpression => {
                if (*Node::Cast_UpdateExpression_const(e as *const Node)).prefix {
                    kPrecUnary
                } else {
                    kPrecPostfix
                }
            }
            node_kind::kCallExpression | node_kind::kChainExpression | node_kind::kImportExpression => kPrecCall,
            node_kind::kMemberExpression
            | node_kind::kNewExpression
            | node_kind::kTaggedTemplateExpression
            | node_kind::kMetaProperty => kPrecMember,
            node_kind::kNumericLiteral => {
                if (*Node::Cast_NumericLiteral_const(e as *const Node)).value < 0.0
                    || signbit_void_f64((*Node::Cast_NumericLiteral_const(e as *const Node)).value)
                {
                    kPrecUnary
                } else {
                    kPrecPrimary
                }
            }
            _ => kPrecPrimary,
        }
    }

    // Expression statements may not start with `{`, `function`, `class`,
    // `async function` or `let [`.
    #[inline]
    pub unsafe fn StartsWithForbiddenToken(mut e: *const Expression) -> bool {
        let mut parent: *const Expression = std::ptr::null::<Expression>();
        loop {
            match (*e).base.kind {
                node_kind::kObjectExpression
                | node_kind::kObjectPattern
                | node_kind::kFunctionExpression
                | node_kind::kClassExpression => return true,
                node_kind::kIdentifier => {
                    return op_eq_i8_char_traits_i8_1(
                        (*Node::Cast_Identifier_const(e as *const Node)).name,
                        string_view { __data_: c"let".as_ptr(), __size_: 3 },
                    ) && !parent.is_null()
                        && (*parent).base.Is_MemberExpression()
                        && (*Node::Cast_MemberExpression_const(parent as *const Node)).computed;
                }
                node_kind::kSequenceExpression => {
                    parent = e;
                    e = *vector_Expression_ptr::front(
                        &raw const (*Node::Cast_SequenceExpression_const(e as *const Node)).expressions,
                    );
                }
                node_kind::kAssignmentExpression => {
                    parent = e;
                    e = (*Node::Cast_AssignmentExpression_const(e as *const Node)).left;
                }
                node_kind::kConditionalExpression => {
                    parent = e;
                    e = (*Node::Cast_ConditionalExpression_const(e as *const Node)).test;
                }
                node_kind::kBinaryExpression => {
                    parent = e;
                    e = (*Node::Cast_BinaryExpression_const(e as *const Node)).left;
                }
                node_kind::kLogicalExpression => {
                    parent = e;
                    e = (*Node::Cast_LogicalExpression_const(e as *const Node)).left;
                }
                node_kind::kCallExpression => {
                    parent = e;
                    e = (*Node::Cast_CallExpression_const(e as *const Node)).callee;
                }
                node_kind::kMemberExpression => {
                    parent = e;
                    e = (*Node::Cast_MemberExpression_const(e as *const Node)).object;
                }
                node_kind::kTaggedTemplateExpression => {
                    parent = e;
                    e = (*Node::Cast_TaggedTemplateExpression_const(e as *const Node)).tag;
                }
                node_kind::kChainExpression => {
                    parent = e;
                    e = (*Node::Cast_ChainExpression_const(e as *const Node)).expression;
                }
                node_kind::kUpdateExpression => {
                    if (*Node::Cast_UpdateExpression_const(e as *const Node)).prefix {
                        return false;
                    }
                    parent = e;
                    e = (*Node::Cast_UpdateExpression_const(e as *const Node)).argument;
                }
                _ => return false,
            }
        }
    }

    #[inline]
    pub unsafe fn StartsWithObjectLiteral(mut e: *const Expression) -> bool {
        loop {
            match (*e).base.kind {
                node_kind::kObjectExpression | node_kind::kObjectPattern => return true,
                node_kind::kSequenceExpression => {
                    e = *vector_Expression_ptr::front(
                        &raw const (*Node::Cast_SequenceExpression_const(e as *const Node)).expressions,
                    );
                }
                node_kind::kAssignmentExpression => {
                    e = (*Node::Cast_AssignmentExpression_const(e as *const Node)).left;
                }
                node_kind::kConditionalExpression => {
                    e = (*Node::Cast_ConditionalExpression_const(e as *const Node)).test;
                }
                node_kind::kBinaryExpression => {
                    e = (*Node::Cast_BinaryExpression_const(e as *const Node)).left;
                }
                node_kind::kLogicalExpression => {
                    e = (*Node::Cast_LogicalExpression_const(e as *const Node)).left;
                }
                node_kind::kCallExpression => {
                    e = (*Node::Cast_CallExpression_const(e as *const Node)).callee;
                }
                node_kind::kMemberExpression => {
                    e = (*Node::Cast_MemberExpression_const(e as *const Node)).object;
                }
                node_kind::kTaggedTemplateExpression => {
                    e = (*Node::Cast_TaggedTemplateExpression_const(e as *const Node)).tag;
                }
                node_kind::kChainExpression => {
                    e = (*Node::Cast_ChainExpression_const(e as *const Node)).expression;
                }
                node_kind::kUpdateExpression => {
                    if (*Node::Cast_UpdateExpression_const(e as *const Node)).prefix {
                        return false;
                    }
                    e = (*Node::Cast_UpdateExpression_const(e as *const Node)).argument;
                }
                _ => return false,
            }
        }
    }

    // True if the member/call spine of a `new` callee contains a call, which
    // would otherwise capture the `new` arguments.
    #[inline]
    pub unsafe fn NewCalleeNeedsParens(mut e: *const Expression) -> bool {
        loop {
            match (*e).base.kind {
                node_kind::kCallExpression | node_kind::kChainExpression | node_kind::kImportExpression => return true,
                node_kind::kMemberExpression => {
                    e = (*Node::Cast_MemberExpression_const(e as *const Node)).object;
                }
                node_kind::kTaggedTemplateExpression => {
                    e = (*Node::Cast_TaggedTemplateExpression_const(e as *const Node)).tag;
                }
                _ => return false,
            }
        }
    }

    #[inline]
    pub unsafe fn PrintParenthesized(this: *mut Self, e: *const Expression) {
        Self::Emit(this, b'(' as i8);
        let _allow_in = rt::scoped(Printer_AllowIn::new(this));
        Self::PrintExpression(this, e, kPrecSequence);
        Self::Emit(this, b')' as i8);
    }

    #[inline]
    pub unsafe fn PrintExpression(this: *mut Self, e: *const Expression, min_precedence: i32) {
        let _span = rt::scoped(Printer_SpanScope::new(this, e as *const Node));
        if Self::PrecedenceOf(e) < min_precedence {
            Self::PrintParenthesized(this, e);
            return;
        }
        match (*e).base.kind {
            node_kind::kIdentifier => {
                Self::Emit_string_view(this, (*Node::Cast_Identifier_const(e as *const Node)).name);
            }
            node_kind::kPrivateIdentifier => {
                Self::Emit(this, b'#' as i8);
                Self::Emit_string_view(this, (*Node::Cast_PrivateIdentifier_const(e as *const Node)).name);
            }
            node_kind::kNullLiteral => {
                Self::Emit_string_view(this, string_view { __data_: c"null".as_ptr(), __size_: 4 });
            }
            node_kind::kBooleanLiteral => {
                Self::Emit_string_view(
                    this,
                    string_view::__Cr_new_i8_ptr_1bb49(if (*Node::Cast_BooleanLiteral_const(e as *const Node)).value {
                        c"true".as_ptr()
                    } else {
                        c"false".as_ptr()
                    }),
                );
            }
            node_kind::kNumericLiteral => {
                Self::PrintNumericLiteral(this, Node::Cast_NumericLiteral_const(e as *const Node), true);
            }
            node_kind::kBigIntLiteral => {
                Self::Emit_string_view(this, (*Node::Cast_BigIntLiteral_const(e as *const Node)).raw);
            }
            node_kind::kStringLiteral => {
                Self::PrintStringLiteral(this, Node::Cast_StringLiteral_const(e as *const Node));
            }
            node_kind::kRegExpLiteral => {
                let r = Node::Cast_RegExpLiteral_const(e as *const Node);
                Self::Emit(this, b'/' as i8);
                Self::Emit_string_view(this, (*r).pattern);
                Self::Emit(this, b'/' as i8);
                Self::Emit_string_view(this, (*r).regexp_flags);
            }
            node_kind::kThisExpression => {
                Self::Emit_string_view(this, string_view { __data_: c"this".as_ptr(), __size_: 4 });
            }
            node_kind::kSuper => {
                Self::Emit_string_view(this, string_view { __data_: c"super".as_ptr(), __size_: 5 });
            }
            node_kind::kArrayExpression => {
                let a = Node::Cast_ArrayExpression_const(e as *const Node);
                let _allow_in = rt::scoped(Printer_AllowIn::new(this));
                Self::Emit(this, b'[' as i8);
                let mut i: usize = 0;
                while i < vector_Expression_ptr::size(&raw const (*a).elements) {
                    'next: {
                        if i > 0 {
                            Self::Emit_string_view(this, string_view { __data_: c", ".as_ptr(), __size_: 2 });
                        }
                        let element =
                            *vector_Expression_ptr::op_index_const(&raw const (*a).elements, i) as *const Expression;
                        if element.is_null() {
                            if i.wrapping_add(1) == vector_Expression_ptr::size(&raw const (*a).elements) {
                                Self::Emit(this, b',' as i8);
                            }
                            break 'next;
                        }
                        Self::PrintExpression(this, element, kPrecAssign);
                    }
                    i = i.wrapping_add(1);
                }
                Self::Emit(this, b']' as i8);
            }
            node_kind::kObjectExpression => {
                let o = Node::Cast_ObjectExpression_const(e as *const Node);
                let _allow_in_2 = rt::scoped(Printer_AllowIn::new(this));
                Self::Emit(this, b'{' as i8);
                let mut i: usize = 0;
                while i < vector_Node_ptr::size(&raw const (*o).properties) {
                    if i > 0 {
                        Self::Emit_string_view(this, string_view { __data_: c", ".as_ptr(), __size_: 2 });
                    }
                    let entry = *vector_Node_ptr::op_index_const(&raw const (*o).properties, i) as *const Node;
                    let spread = Node::As_SpreadElement_const(entry);
                    if !spread.is_null() {
                        let _spread_span = rt::scoped(Printer_SpanScope::new(this, &raw const (*spread).base.base));
                        Self::Emit_string_view(this, string_view { __data_: c"...".as_ptr(), __size_: 3 });
                        Self::PrintExpression(this, (*spread).argument, kPrecAssign);
                    } else {
                        Self::PrintProperty(this, Node::Cast_Property_const(entry));
                    }
                    i = i.wrapping_add(1);
                }
                Self::Emit(this, b'}' as i8);
            }
            node_kind::kFunctionExpression => {
                let p_ = Node::Cast_FunctionExpression_const(e as *const Node);
                Self::PrintFunction(
                    this,
                    if p_.is_null() { std::ptr::null::<FunctionData>() } else { &raw const (*p_).base_FunctionData },
                    e as *const Node,
                );
            }
            node_kind::kArrowFunctionExpression => {
                Self::PrintArrow(this, Node::Cast_ArrowFunctionExpression_const(e as *const Node));
            }
            node_kind::kClassExpression => {
                let p_ = Node::Cast_ClassExpression_const(e as *const Node);
                Self::PrintClass(
                    this,
                    if p_.is_null() { std::ptr::null::<ClassData>() } else { &raw const (*p_).base_ClassData },
                    e as *const Node,
                );
            }
            node_kind::kUnaryExpression => {
                let u = Node::Cast_UnaryExpression_const(e as *const Node);
                let op = OperatorText((*u).op);
                Self::Emit_string_view(this, string_view::__Cr_new_i8_ptr_1bb49(op));
                let keyword: bool =
                    (*u).op == unary_op::kTypeof || (*u).op == unary_op::kVoid || (*u).op == unary_op::kDelete;
                let mut same_sign: bool = false;
                let inner = Node::As_UnaryExpression((*u).argument as *mut Node);
                if !inner.is_null() {
                    same_sign = ((*u).op == unary_op::kMinus && (*inner).op == unary_op::kMinus)
                        || ((*u).op == unary_op::kPlus && (*inner).op == unary_op::kPlus);
                } else {
                    let update = Node::As_UpdateExpression((*u).argument as *mut Node);
                    if !update.is_null() {
                        same_sign = (*update).prefix
                            && (((*u).op == unary_op::kMinus && (*update).op == update_op::kDecrement)
                                || ((*u).op == unary_op::kPlus && (*update).op == update_op::kIncrement));
                    } else {
                        let number = Node::As_NumericLiteral((*u).argument as *mut Node);
                        if !number.is_null() {
                            same_sign = (*u).op == unary_op::kMinus && signbit_void_f64((*number).value);
                        }
                    }
                }
                if keyword || same_sign {
                    Self::Emit(this, b' ' as i8);
                }
                Self::PrintExpression(this, (*u).argument, kPrecUnary);
            }
            node_kind::kUpdateExpression => {
                let u = Node::Cast_UpdateExpression_const(e as *const Node);
                if (*u).prefix {
                    Self::Emit_string_view(this, string_view::__Cr_new_i8_ptr_1bb49(OperatorText_UpdateOp((*u).op)));
                    Self::PrintExpression(this, (*u).argument, kPrecUnary);
                } else {
                    Self::PrintExpression(this, (*u).argument, kPrecPostfix);
                    Self::Emit_string_view(this, string_view::__Cr_new_i8_ptr_1bb49(OperatorText_UpdateOp((*u).op)));
                }
            }
            node_kind::kBinaryExpression => 'switch: {
                let b = Node::Cast_BinaryExpression_const(e as *const Node);
                if (*b).op == binary_op::kIn && (*this).no_in_ {
                    Self::PrintParenthesized(this, e);
                    break 'switch;
                }
                let prec = BinaryPrec((*b).op);
                if (*b).op == binary_op::kExp {
                    // Right-associative; a unary expression on the left is a syntax
                    // error without parentheses.
                    let left_parens: bool =
                        (*(*b).left).base.Is_UnaryExpression() || (*(*b).left).base.Is_AwaitExpression();
                    if left_parens {
                        Self::PrintParenthesized(this, (*b).left);
                    } else {
                        Self::PrintExpression(this, (*b).left, prec.wrapping_add(1));
                    }
                    Self::Emit_string_view(this, string_view { __data_: c" ** ".as_ptr(), __size_: 4 });
                    Self::PrintExpression(this, (*b).right, prec);
                } else {
                    Self::PrintExpression(this, (*b).left, prec);
                    Self::Emit(this, b' ' as i8);
                    Self::Emit_string_view(this, string_view::__Cr_new_i8_ptr_1bb49(OperatorText_BinaryOp((*b).op)));
                    Self::Emit(this, b' ' as i8);
                    Self::PrintExpression(this, (*b).right, prec.wrapping_add(1));
                }
            }
            node_kind::kLogicalExpression => {
                let mut l = Node::Cast_LogicalExpression_const(e as *const Node);
                let prec = LogicalPrec((*l).op);
                let needs_mixing_parens = Printer_PrintExpression_Lambda { l: &raw mut l };
                if Printer_PrintExpression_Lambda::call(&raw const needs_mixing_parens, (*l).left) {
                    Self::PrintParenthesized(this, (*l).left);
                } else {
                    Self::PrintExpression(this, (*l).left, prec);
                }
                Self::Emit(this, b' ' as i8);
                Self::Emit_string_view(this, string_view::__Cr_new_i8_ptr_1bb49(OperatorText_LogicalOp((*l).op)));
                Self::Emit(this, b' ' as i8);
                if Printer_PrintExpression_Lambda::call(&raw const needs_mixing_parens, (*l).right) {
                    Self::PrintParenthesized(this, (*l).right);
                } else {
                    Self::PrintExpression(this, (*l).right, prec.wrapping_add(1));
                }
            }
            node_kind::kAssignmentExpression => {
                let a = Node::Cast_AssignmentExpression_const(e as *const Node);
                Self::PrintPattern(this, (*a).left);
                Self::Emit(this, b' ' as i8);
                Self::Emit_string_view(this, string_view::__Cr_new_i8_ptr_1bb49(OperatorText_AssignOp((*a).op)));
                Self::Emit(this, b' ' as i8);
                Self::PrintExpression(this, (*a).right, kPrecAssign);
            }
            node_kind::kMemberExpression => {
                let m = Node::Cast_MemberExpression_const(e as *const Node);
                Self::PrintMemberObject(this, (*m).object);
                if (*m).computed {
                    Self::Emit_string_view(
                        this,
                        string_view::__Cr_new_i8_ptr_1bb49(if (*m).optional { c"?.[".as_ptr() } else { c"[".as_ptr() }),
                    );
                    let _allow_in_3 = rt::scoped(Printer_AllowIn::new(this));
                    Self::PrintExpression(this, (*m).property, kPrecSequence);
                    Self::Emit(this, b']' as i8);
                } else {
                    Self::Emit_string_view(
                        this,
                        string_view::__Cr_new_i8_ptr_1bb49(if (*m).optional { c"?.".as_ptr() } else { c".".as_ptr() }),
                    );
                    let priv_ = Node::As_PrivateIdentifier((*m).property as *mut Node);
                    if !priv_.is_null() {
                        Self::Emit(this, b'#' as i8);
                        Self::Emit_string_view(this, (*priv_).name);
                    } else {
                        Self::Emit_string_view(this, (*Node::Cast_Identifier((*m).property as *mut Node)).name);
                    }
                }
            }
            node_kind::kConditionalExpression => {
                let c = Node::Cast_ConditionalExpression_const(e as *const Node);
                Self::PrintExpression(this, (*c).test, kPrecNullish);
                Self::Emit_string_view(this, string_view { __data_: c" ? ".as_ptr(), __size_: 3 });
                {
                    let _allow_in_4 = rt::scoped(Printer_AllowIn::new(this));
                    Self::PrintExpression(this, (*c).consequent, kPrecAssign);
                }
                Self::Emit_string_view(this, string_view { __data_: c" : ".as_ptr(), __size_: 3 });
                Self::PrintExpression(this, (*c).alternate, kPrecAssign);
            }
            node_kind::kCallExpression => {
                let c = Node::Cast_CallExpression_const(e as *const Node);
                if (*(*c).callee).base.Is_ChainExpression() {
                    Self::PrintParenthesized(this, (*c).callee);
                } else {
                    Self::PrintExpression(this, (*c).callee, kPrecCall);
                }
                if (*c).optional {
                    Self::Emit_string_view(this, string_view { __data_: c"?.".as_ptr(), __size_: 2 });
                }
                Self::PrintArguments(this, &raw const (*c).arguments);
            }
            node_kind::kNewExpression => {
                let n = Node::Cast_NewExpression_const(e as *const Node);
                Self::Emit_string_view(this, string_view { __data_: c"new ".as_ptr(), __size_: 4 });
                if Self::NewCalleeNeedsParens((*n).callee) {
                    Self::PrintParenthesized(this, (*n).callee);
                } else {
                    Self::PrintExpression(this, (*n).callee, kPrecMember);
                }
                Self::PrintArguments(this, &raw const (*n).arguments);
            }
            node_kind::kSequenceExpression => {
                let s = Node::Cast_SequenceExpression_const(e as *const Node);
                let mut i: usize = 0;
                while i < vector_Expression_ptr::size(&raw const (*s).expressions) {
                    if i > 0 {
                        Self::Emit_string_view(this, string_view { __data_: c", ".as_ptr(), __size_: 2 });
                    }
                    Self::PrintExpression(
                        this,
                        *vector_Expression_ptr::op_index_const(&raw const (*s).expressions, i),
                        kPrecAssign,
                    );
                    i = i.wrapping_add(1);
                }
            }
            node_kind::kYieldExpression => {
                let y = Node::Cast_YieldExpression_const(e as *const Node);
                Self::Emit_string_view(
                    this,
                    string_view::__Cr_new_i8_ptr_1bb49(if (*y).delegate {
                        c"yield*".as_ptr()
                    } else {
                        c"yield".as_ptr()
                    }),
                );
                if !(*y).argument.is_null() {
                    Self::Emit(this, b' ' as i8);
                    Self::PrintExpression(this, (*y).argument, kPrecAssign);
                }
            }
            node_kind::kAwaitExpression => {
                Self::Emit_string_view(this, string_view { __data_: c"await ".as_ptr(), __size_: 6 });
                Self::PrintExpression(this, (*Node::Cast_AwaitExpression_const(e as *const Node)).argument, kPrecUnary);
            }
            node_kind::kTemplateLiteral => {
                Self::PrintTemplate(this, Node::Cast_TemplateLiteral_const(e as *const Node));
            }
            node_kind::kTaggedTemplateExpression => {
                let t = Node::Cast_TaggedTemplateExpression_const(e as *const Node);
                if (*(*t).tag).base.Is_ChainExpression() {
                    Self::PrintParenthesized(this, (*t).tag);
                } else {
                    Self::PrintExpression(this, (*t).tag, kPrecCall);
                }
                Self::PrintTemplate(this, (*t).quasi);
            }
            node_kind::kMetaProperty => {
                Self::Emit_string_view(
                    this,
                    string_view::__Cr_new_i8_ptr_1bb49(
                        if (*Node::Cast_MetaProperty_const(e as *const Node)).meta_kind
                            == meta_property_kind::kNewTarget
                        {
                            c"new.target".as_ptr()
                        } else {
                            c"import.meta".as_ptr()
                        },
                    ),
                );
            }
            node_kind::kImportExpression => {
                let mut i = Node::Cast_ImportExpression_const(e as *const Node);
                let _allow_in_5 = rt::scoped(Printer_AllowIn::new(this));
                Self::Emit_string_view(
                    this,
                    string_view::__Cr_new_i8_ptr_1bb49(if (*i).is_defer {
                        c"import.defer(".as_ptr()
                    } else {
                        c"import(".as_ptr()
                    }),
                );
                Self::PrintExpression(this, (*i).source, kPrecAssign);
                if !(*i).options.is_null() {
                    Self::Emit_string_view(this, string_view { __data_: c", ".as_ptr(), __size_: 2 });
                    Self::PrintExpression(this, (*i).options, kPrecAssign);
                }
                Self::Emit(this, b')' as i8);
            }
            node_kind::kChainExpression => {
                Self::PrintExpression(
                    this,
                    (*Node::Cast_ChainExpression_const(e as *const Node)).expression,
                    kPrecCall,
                );
            }
            node_kind::kSpreadElement => {
                Self::Emit_string_view(this, string_view { __data_: c"...".as_ptr(), __size_: 3 });
                Self::PrintExpression(this, (*Node::Cast_SpreadElement_const(e as *const Node)).argument, kPrecAssign);
            }
            node_kind::kObjectPattern
            | node_kind::kArrayPattern
            | node_kind::kRestElement
            | node_kind::kAssignmentPattern => {
                Self::PrintPattern(this, e);
            }
            node_kind::kNativeCallExpression => {
                let n = Node::Cast_NativeCallExpression_const(e as *const Node);
                Self::Emit(this, b'%' as i8);
                Self::Emit_string_view(this, (*n).name);
                Self::PrintArguments(this, &raw const (*n).arguments);
            }
            _ => {
                Self::Emit_string_view(this, string_view { __data_: c"/* ? */".as_ptr(), __size_: 7 });
            }
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Printer_PrintExpression_Lambda {
    pub l: *mut *const LogicalExpression,
}

impl Printer_PrintExpression_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *const Expression) -> bool {
        let inner = Node::As_LogicalExpression(child as *const Node);
        if inner.is_null() {
            return false;
        }
        let outer_nullish: bool = (**(*this).l).op == logical_op::kNullish;
        let inner_nullish: bool = (*inner).op == logical_op::kNullish;
        outer_nullish != inner_nullish
    }
}

impl Printer {
    #[inline]
    pub unsafe fn PrintMemberObject(this: *mut Self, object: *const Expression) {
        if (*object).base.Is_ChainExpression() {
            Self::PrintParenthesized(this, object);
            return;
        }
        let number = Node::As_NumericLiteral_const(object as *const Node);
        if !number.is_null() {
            let raw = (*number).raw;
            if raw.__Cr_empty_const_13357() || IsAllDigits(raw) {
                Self::PrintParenthesized(this, object);
                return;
            }
        }
        Self::PrintExpression(this, object, kPrecCall);
    }

    #[inline]
    pub unsafe fn PrintArguments(this: *mut Self, arguments: *const vector_Expression_ptr) {
        let _allow_in = rt::scoped(Printer_AllowIn::new(this));
        Self::Emit(this, b'(' as i8);
        let mut i: usize = 0;
        while i < vector_Expression_ptr::size(arguments) {
            if i > 0 {
                Self::Emit_string_view(this, string_view { __data_: c", ".as_ptr(), __size_: 2 });
            }
            Self::PrintExpression(this, *vector_Expression_ptr::op_index_const(arguments, i), kPrecAssign);
            i = i.wrapping_add(1);
        }
        Self::Emit(this, b')' as i8);
    }

    #[inline]
    pub unsafe fn PrintTemplate(this: *mut Self, t: *const TemplateLiteral) {
        let _span = rt::scoped(Printer_SpanScope::new(this, &raw const (*t).base.base));
        let _allow_in = rt::scoped(Printer_AllowIn::new(this));
        Self::Emit(this, b'`' as i8);
        let mut i: usize = 0;
        while i < vector_TemplateElement_ptr::size(&raw const (*t).quasis) {
            Self::Emit_string_view(this, (**vector_TemplateElement_ptr::op_index_const(&raw const (*t).quasis, i)).raw);
            if i < vector_Expression_ptr::size(&raw const (*t).expressions) {
                Self::Emit_string_view(this, string_view { __data_: c"${".as_ptr(), __size_: 2 });
                Self::PrintExpression(
                    this,
                    *vector_Expression_ptr::op_index_const(&raw const (*t).expressions, i),
                    kPrecSequence,
                );
                Self::Emit(this, b'}' as i8);
            }
            i = i.wrapping_add(1);
        }
        Self::Emit(this, b'`' as i8);
    }

    #[inline]
    pub unsafe fn PrintStringLiteral(this: *mut Self, s: *const StringLiteral) {
        if !(*s).raw.__Cr_empty_const_13357() {
            Self::Emit_string_view(this, (*s).raw);
        } else {
            {
                rt::temp!(t_1, string);
                QuoteJsString(t_1.p(), string::to_string_view(&raw const (*s).value));
                Self::Emit_string_view(this, string::to_string_view(t_1.live()));
            }
        }
    }

    #[inline]
    pub unsafe fn PrintNumericLiteral(this: *mut Self, n: *const NumericLiteral, allow_parens: bool) {
        if !(*n).raw.__Cr_empty_const_13357() {
            Self::Emit_string_view(this, (*n).raw);
            return;
        }
        let mut text = rt::room!(string);
        NumberToJs(&raw mut text, (*n).value);
        let _text = rt::guard(&raw mut text);
        if *string::op_index(&raw mut text, 0) as u8 == b'-' && allow_parens {
            Self::Emit(this, b'(' as i8);
            Self::Emit_string_view(this, string::to_string_view(&raw const text));
            Self::Emit(this, b')' as i8);
        } else {
            Self::Emit_string_view(this, string::to_string_view(&raw const text));
        }
    }
}

pub unsafe fn QuoteJsString(ret: *mut string, value: string_view) {
    string::ctor(ret);
    let _out = rt::guard(ret);
    string::reserve(ret, value.__Cr_size_const_ed89c().wrapping_add(2));
    string::push_back(ret, b'"' as i8);
    let mut pos: usize = 0;
    while pos < value.__Cr_size_const_ed89c() {
        let mut length: usize = 0;
        let c = DecodeUtf8(value, pos, &raw mut length);
        pos = pos.wrapping_add(length);
        match c {
            34 /* '"' */ => {
                string::op_add_assign_i8_ptr(ret, c"\\\"".as_ptr());
            }
            92 /* '\\' */ => {
                string::op_add_assign_i8_ptr(ret, c"\\\\".as_ptr());
            }
            10 /* '\n' */ => {
                string::op_add_assign_i8_ptr(ret, c"\\n".as_ptr());
            }
            13 /* '\r' */ => {
                string::op_add_assign_i8_ptr(ret, c"\\r".as_ptr());
            }
            9 /* '\t' */ => {
                string::op_add_assign_i8_ptr(ret, c"\\t".as_ptr());
            }
            8 => {
                string::op_add_assign_i8_ptr(ret, c"\\b".as_ptr());
            }
            12 => {
                string::op_add_assign_i8_ptr(ret, c"\\f".as_ptr());
            }
            11 => {
                string::op_add_assign_i8_ptr(ret, c"\\v".as_ptr());
            }
            0 => {
                string::op_add_assign_i8_ptr(ret, c"\\0".as_ptr());
            }
            8232 => {
                string::op_add_assign_i8_ptr(ret, c"\\u2028".as_ptr());
            }
            8233 => {
                string::op_add_assign_i8_ptr(ret, c"\\u2029".as_ptr());
            }
            _ => {
                if c < 0x20 || c == 0x7F {
                    {
                        rt::temp!(t_1, string);
                        StringPrintf(t_1.p(), c"\\x%02X".as_ptr(), rt::va!(c));
                        string::op_add_assign_string_ref(ret, t_1.live())
                    };
                } else if c >= 0xD800 && c <= 0xDFFF {
                    // Lone surrogate (WTF-8): must be escaped.
                    {
                        rt::temp!(t_2, string);
                        StringPrintf(t_2.p(), c"\\u%04X".as_ptr(), rt::va!(c));
                        string::op_add_assign_string_ref(ret, t_2.live())
                    };
                } else if c < 0x80 {
                    string::push_back(ret, c as i8);
                } else if c == 0xFFFD && length == 1 {
                    // Malformed input byte; escape it so the output is valid UTF-8.
                    {
                        rt::temp!(t_3, string);
                        StringPrintf(t_3.p(), c"\\x%02X".as_ptr(), rt::va!(*value.__Cr_op_index_usize_const_fff00(pos.wrapping_sub(1)) as u8 as u32));
                        string::op_add_assign_string_ref(ret, t_3.live())
                    };
                } else {
                    AppendUtf8(ret, c);
                }
            }
        }
    }
    string::push_back(ret, b'"' as i8);
    _out.forget();
}

pub unsafe fn NumberToJs(ret: *mut string, value: f64) {
    if isnan_f64(value) {
        string::ctor_0(ret, c"NaN".as_ptr(), rt::zeroed!(allocator_i8));
        return;
    }
    if isinf_f64(value) {
        string::ctor_0(
            ret,
            if value < 0.0 { c"-Infinity".as_ptr() } else { c"Infinity".as_ptr() },
            rt::zeroed!(allocator_i8),
        );
        return;
    }
    if value == 0.0 {
        string::ctor_0(
            ret,
            if signbit_void_f64(value) { c"-0".as_ptr() } else { c"0".as_ptr() },
            rt::zeroed!(allocator_i8),
        );
        return;
    }
    rt::large!(buffer, [i8; 100]);
    let text = DoubleToStringView(value, Vector_i8::new_i8_ptr(buffer as *mut i8, size_of::<[i8; 100]>()));
    string::ctor_string_view_0(ret, text, rt::zeroed!(allocator_i8));
}

pub unsafe fn Print(ret: *mut string, node: *const Node, options: *const PrintOptions) {
    Print_vector_NodeSpan_ptr(ret, node, options, std::ptr::null_mut::<vector_NodeSpan>());
}

pub unsafe fn Print_vector_NodeSpan_ptr(
    ret: *mut string,
    node: *const Node,
    options: *const PrintOptions,
    spans: *mut vector_NodeSpan,
) {
    let mut printer = rt::room!(Printer);
    Printer::ctor(&raw mut printer, options, spans);
    let _printer = rt::guard(&raw mut printer);
    if !node.is_null() {
        Printer::PrintNode(&raw mut printer, node);
    }
    Printer::Finish(ret, &raw mut printer);
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrintOptions {
    // Newlines and two-space indentation (otherwise everything on one line).
    pub pretty: bool,
    // Append `// nN` comments with node ids after each statement.
    pub node_ids: bool,
}

impl PrintOptions {
    #[inline]
    pub unsafe fn new() -> Self { Self { pretty: true, node_ids: false } }
}

// Output byte range of a printed node.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NodeSpan {
    pub node_id: u32,
    pub start: i32,
    pub end: i32,
}

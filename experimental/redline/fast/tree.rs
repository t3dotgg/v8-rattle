// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/tree.cc, experimental/redline/fast/tree.h

use crate::experimental::redline::fast::arena::Arena;
use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrayPattern, ArrowFunctionExpression, AssignmentExpression, AssignmentPattern, AwaitExpression,
    BigIntLiteral, BinaryExpression, BlockStatement, BooleanLiteral, BreakStatement, CallExpression, CatchClause,
    ChainExpression, ClassBody, ClassDeclaration, ClassExpression, ConditionalExpression, ContinueStatement,
    DebuggerStatement, DoWhileStatement, EmptyStatement, ExpressionStatement, ForInStatement, ForOfStatement,
    ForStatement, FunctionDeclaration, FunctionExpression, Identifier, IfStatement, ImportExpression, LabeledStatement,
    LogicalExpression, MemberExpression, MetaProperty, MethodDefinition, NativeCallExpression, NewExpression, Node,
    NodeKind, NullLiteral, NumericLiteral, ObjectExpression, ObjectPattern, PrivateIdentifier, Program, Property,
    PropertyDefinition, RegExpLiteral, RestElement, ReturnStatement, SequenceExpression, SpreadElement, StaticBlock,
    StringLiteral, Super, SwitchCase, SwitchStatement, TaggedTemplateExpression, TemplateElement, TemplateLiteral,
    ThisExpression, ThrowStatement, TryStatement, UnaryExpression, UpdateExpression, VariableDeclaration,
    VariableDeclarator, WhileStatement, WithStatement, YieldExpression, walk,
};
use crate::experimental::redline::fast::ast_visit::for_each_child_slot;
use crate::experimental::redline::fast::parser::Make;
use crate::lib::memory::{default_delete, make_unique, unique_ptr};
use crate::lib::string_view::string_view;
use rt::{Place as _, Ptr, Text as _};

/// Owns one program: its arena, the original source text (if any), the root
/// Program node and the node id counter.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tree {
    pub arena: Arena,
    pub root: Ptr<Program>,
    pub source: string_view,
    pub next_id: u32,
}

impl Tree {
    #[inline]
    pub unsafe fn destroy(&self) { self.arena.destroy(); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { arena: Arena::new(), root: Ptr::null(), source: string_view::new(), next_id: 0 }
    }

    #[inline]
    pub unsafe fn root(&self) -> Ptr<Program> { self.root }

    #[inline]
    pub unsafe fn set_root(&self, root: Ptr<Program>) { self.m().root = root; }

    /// Allocates a node with a fresh id.
    #[inline]
    pub unsafe fn make_array_expression(&self, start: i32, end: i32) -> Ptr<ArrayExpression> {
        let node = self.arena.make_array_expression();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_array_pattern(&self, start: i32, end: i32) -> Ptr<ArrayPattern> {
        let node = self.arena.make_array_pattern();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_arrow_function_expression(&self, start: i32, end: i32) -> Ptr<ArrowFunctionExpression> {
        let node = self.arena.make_arrow_function_expression();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_assignment_expression(&self, start: i32, end: i32) -> Ptr<AssignmentExpression> {
        let node = self.arena.make_2::<AssignmentExpression>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_assignment_pattern(&self, start: i32, end: i32) -> Ptr<AssignmentPattern> {
        let node = self.arena.make_2::<AssignmentPattern>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_await_expression(&self, start: i32, end: i32) -> Ptr<AwaitExpression> {
        let node = self.arena.make_2::<AwaitExpression>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_bigint_literal(&self, start: i32, end: i32) -> Ptr<BigIntLiteral> {
        let node = self.arena.make_2::<BigIntLiteral>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_binary_expression(&self, start: i32, end: i32) -> Ptr<BinaryExpression> {
        let node = self.arena.make_2::<BinaryExpression>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_block_statement(&self, start: i32, end: i32) -> Ptr<BlockStatement> {
        let node = self.arena.make_block_statement();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_boolean_literal(&self, start: i32, end: i32) -> Ptr<BooleanLiteral> {
        let node = self.arena.make_2::<BooleanLiteral>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_break_statement(&self, start: i32, end: i32) -> Ptr<BreakStatement> {
        let node = self.arena.make_2::<BreakStatement>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_call_expression(&self, start: i32, end: i32) -> Ptr<CallExpression> {
        let node = self.arena.make_call_expression();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_catch_clause(&self, start: i32, end: i32) -> Ptr<CatchClause> {
        let node = self.arena.make_2::<CatchClause>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_chain_expression(&self, start: i32, end: i32) -> Ptr<ChainExpression> {
        let node = self.arena.make_2::<ChainExpression>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_class_body(&self, start: i32, end: i32) -> Ptr<ClassBody> {
        let node = self.arena.make_class_body();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_class_declaration(&self, start: i32, end: i32) -> Ptr<ClassDeclaration> {
        let node = self.arena.make_2::<ClassDeclaration>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_class_expression(&self, start: i32, end: i32) -> Ptr<ClassExpression> {
        let node = self.arena.make_2::<ClassExpression>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_conditional_expression(&self, start: i32, end: i32) -> Ptr<ConditionalExpression> {
        let node = self.arena.make_2::<ConditionalExpression>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_continue_statement(&self, start: i32, end: i32) -> Ptr<ContinueStatement> {
        let node = self.arena.make_2::<ContinueStatement>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_debugger_statement(&self, start: i32, end: i32) -> Ptr<DebuggerStatement> {
        let node = self.arena.make_2::<DebuggerStatement>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_do_while_statement(&self, start: i32, end: i32) -> Ptr<DoWhileStatement> {
        let node = self.arena.make_2::<DoWhileStatement>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_empty_statement(&self, start: i32, end: i32) -> Ptr<EmptyStatement> {
        let node = self.arena.make_2::<EmptyStatement>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_expression_statement(&self, start: i32, end: i32) -> Ptr<ExpressionStatement> {
        let node = self.arena.make_2::<ExpressionStatement>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_for_in_statement(&self, start: i32, end: i32) -> Ptr<ForInStatement> {
        let node = self.arena.make_2::<ForInStatement>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_for_of_statement(&self, start: i32, end: i32) -> Ptr<ForOfStatement> {
        let node = self.arena.make_2::<ForOfStatement>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_for_statement(&self, start: i32, end: i32) -> Ptr<ForStatement> {
        let node = self.arena.make_2::<ForStatement>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_function_declaration(&self, start: i32, end: i32) -> Ptr<FunctionDeclaration> {
        let node = self.arena.make_function_declaration();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_function_expression(&self, start: i32, end: i32) -> Ptr<FunctionExpression> {
        let node = self.arena.make_function_expression();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_identifier(&self, start: i32, end: i32) -> Ptr<Identifier> {
        let node = self.arena.make_2::<Identifier>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_if_statement(&self, start: i32, end: i32) -> Ptr<IfStatement> {
        let node = self.arena.make_2::<IfStatement>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_import_expression(&self, start: i32, end: i32) -> Ptr<ImportExpression> {
        let node = self.arena.make_2::<ImportExpression>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_labeled_statement(&self, start: i32, end: i32) -> Ptr<LabeledStatement> {
        let node = self.arena.make_2::<LabeledStatement>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_logical_expression(&self, start: i32, end: i32) -> Ptr<LogicalExpression> {
        let node = self.arena.make_2::<LogicalExpression>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_member_expression(&self, start: i32, end: i32) -> Ptr<MemberExpression> {
        let node = self.arena.make_2::<MemberExpression>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_meta_property(&self, start: i32, end: i32) -> Ptr<MetaProperty> {
        let node = self.arena.make_2::<MetaProperty>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_method_definition(&self, start: i32, end: i32) -> Ptr<MethodDefinition> {
        let node = self.arena.make_2::<MethodDefinition>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_native_call_expression(&self, start: i32, end: i32) -> Ptr<NativeCallExpression> {
        let node = self.arena.make_native_call_expression();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_new_expression(&self, start: i32, end: i32) -> Ptr<NewExpression> {
        let node = self.arena.make_new_expression();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_null_literal(&self, start: i32, end: i32) -> Ptr<NullLiteral> {
        let node = self.arena.make_2::<NullLiteral>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_numeric_literal(&self, start: i32, end: i32) -> Ptr<NumericLiteral> {
        let node = self.arena.make_2::<NumericLiteral>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_object_expression(&self, start: i32, end: i32) -> Ptr<ObjectExpression> {
        let node = self.arena.make_object_expression();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_object_pattern(&self, start: i32, end: i32) -> Ptr<ObjectPattern> {
        let node = self.arena.make_object_pattern();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_private_identifier(&self, start: i32, end: i32) -> Ptr<PrivateIdentifier> {
        let node = self.arena.make_2::<PrivateIdentifier>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_program(&self, start: i32, end: i32) -> Ptr<Program> {
        let node = self.arena.make_program();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_property(&self, start: i32, end: i32) -> Ptr<Property> {
        let node = self.arena.make_2::<Property>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_property_definition(&self, start: i32, end: i32) -> Ptr<PropertyDefinition> {
        let node = self.arena.make_2::<PropertyDefinition>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_regexp_literal(&self, start: i32, end: i32) -> Ptr<RegExpLiteral> {
        let node = self.arena.make_2::<RegExpLiteral>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_rest_element(&self, start: i32, end: i32) -> Ptr<RestElement> {
        let node = self.arena.make_2::<RestElement>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_return_statement(&self, start: i32, end: i32) -> Ptr<ReturnStatement> {
        let node = self.arena.make_2::<ReturnStatement>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_sequence_expression(&self, start: i32, end: i32) -> Ptr<SequenceExpression> {
        let node = self.arena.make_sequence_expression();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_spread_element(&self, start: i32, end: i32) -> Ptr<SpreadElement> {
        let node = self.arena.make_2::<SpreadElement>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_static_block(&self, start: i32, end: i32) -> Ptr<StaticBlock> {
        let node = self.arena.make_static_block();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_string_literal(&self, start: i32, end: i32) -> Ptr<StringLiteral> {
        let node = self.arena.make_string_literal();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_super(&self, start: i32, end: i32) -> Ptr<Super> {
        let node = self.arena.make_2::<Super>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_switch_case(&self, start: i32, end: i32) -> Ptr<SwitchCase> {
        let node = self.arena.make_switch_case();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_switch_statement(&self, start: i32, end: i32) -> Ptr<SwitchStatement> {
        let node = self.arena.make_switch_statement();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_tagged_template_expression(&self, start: i32, end: i32) -> Ptr<TaggedTemplateExpression> {
        let node = self.arena.make_2::<TaggedTemplateExpression>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_template_element(&self, start: i32, end: i32) -> Ptr<TemplateElement> {
        let node = self.arena.make_template_element();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_template_literal(&self, start: i32, end: i32) -> Ptr<TemplateLiteral> {
        let node = self.arena.make_template_literal();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_this_expression(&self, start: i32, end: i32) -> Ptr<ThisExpression> {
        let node = self.arena.make_2::<ThisExpression>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_throw_statement(&self, start: i32, end: i32) -> Ptr<ThrowStatement> {
        let node = self.arena.make_2::<ThrowStatement>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_try_statement(&self, start: i32, end: i32) -> Ptr<TryStatement> {
        let node = self.arena.make_2::<TryStatement>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_unary_expression(&self, start: i32, end: i32) -> Ptr<UnaryExpression> {
        let node = self.arena.make_2::<UnaryExpression>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_update_expression(&self, start: i32, end: i32) -> Ptr<UpdateExpression> {
        let node = self.arena.make_2::<UpdateExpression>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_variable_declaration(&self, start: i32, end: i32) -> Ptr<VariableDeclaration> {
        let node = self.arena.make_variable_declaration();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_variable_declarator(&self, start: i32, end: i32) -> Ptr<VariableDeclarator> {
        let node = self.arena.make_2::<VariableDeclarator>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_while_statement(&self, start: i32, end: i32) -> Ptr<WhileStatement> {
        let node = self.arena.make_2::<WhileStatement>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_with_statement(&self, start: i32, end: i32) -> Ptr<WithStatement> {
        let node = self.arena.make_2::<WithStatement>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    #[inline]
    pub unsafe fn make_yield_expression(&self, start: i32, end: i32) -> Ptr<YieldExpression> {
        let node = self.arena.make_2::<YieldExpression>();
        let v = self.next_id;
        self.m().next_id = v.wrapping_add(1);
        node.m().id = v;
        node.m().start = start;
        node.m().end = end;
        node
    }

    /// The source this tree was parsed from (empty for generated programs).
    #[inline]
    pub unsafe fn source(&self) -> string_view { self.source }

    #[inline]
    pub unsafe fn set_source(&self, source: string_view) { self.m().source = self.arena.copy_string(source); }

    /// Copies `text` into the arena (for names and raw literal text).
    #[inline]
    pub unsafe fn intern(&self, text: string_view) -> string_view { self.arena.copy_string(text) }

    /// Number of ids handed out so far (upper bound for ids in the tree).
    #[inline]
    pub unsafe fn id_limit(&self) -> u32 { self.next_id }

    /// Deep-copies `node` (from this or any other tree) into this tree. All
    /// nodes get fresh ids; string views are re-interned here.
    #[inline]
    pub unsafe fn clone(&self, node: Ptr<Node>) -> Ptr<Node> {
        self.clone_impl(node, /* keep_ids= */ false)
    }

    #[inline]
    pub unsafe fn clone_node<T: Copy>(&self, node: Ptr<T>) -> Ptr<T> { self.clone(node.cast()).cast() }
}

rt::forward!(Tree as Make<ArrayExpression>: make(&self, start: i32, end: i32) -> Ptr<ArrayExpression> = Self::make_array_expression);
rt::forward!(Tree as Make<ArrayPattern>: make(&self, start: i32, end: i32) -> Ptr<ArrayPattern> = Self::make_array_pattern);
rt::forward!(Tree as Make<ArrowFunctionExpression>: make(&self, start: i32, end: i32) -> Ptr<ArrowFunctionExpression> = Self::make_arrow_function_expression);
rt::forward!(Tree as Make<AssignmentExpression>: make(&self, start: i32, end: i32) -> Ptr<AssignmentExpression> = Self::make_assignment_expression);
rt::forward!(Tree as Make<AssignmentPattern>: make(&self, start: i32, end: i32) -> Ptr<AssignmentPattern> = Self::make_assignment_pattern);
rt::forward!(Tree as Make<AwaitExpression>: make(&self, start: i32, end: i32) -> Ptr<AwaitExpression> = Self::make_await_expression);
rt::forward!(Tree as Make<BigIntLiteral>: make(&self, start: i32, end: i32) -> Ptr<BigIntLiteral> = Self::make_bigint_literal);
rt::forward!(Tree as Make<BinaryExpression>: make(&self, start: i32, end: i32) -> Ptr<BinaryExpression> = Self::make_binary_expression);
rt::forward!(Tree as Make<BlockStatement>: make(&self, start: i32, end: i32) -> Ptr<BlockStatement> = Self::make_block_statement);
rt::forward!(Tree as Make<BooleanLiteral>: make(&self, start: i32, end: i32) -> Ptr<BooleanLiteral> = Self::make_boolean_literal);
rt::forward!(Tree as Make<BreakStatement>: make(&self, start: i32, end: i32) -> Ptr<BreakStatement> = Self::make_break_statement);
rt::forward!(Tree as Make<CallExpression>: make(&self, start: i32, end: i32) -> Ptr<CallExpression> = Self::make_call_expression);
rt::forward!(Tree as Make<CatchClause>: make(&self, start: i32, end: i32) -> Ptr<CatchClause> = Self::make_catch_clause);
rt::forward!(Tree as Make<ChainExpression>: make(&self, start: i32, end: i32) -> Ptr<ChainExpression> = Self::make_chain_expression);
rt::forward!(Tree as Make<ClassBody>: make(&self, start: i32, end: i32) -> Ptr<ClassBody> = Self::make_class_body);
rt::forward!(Tree as Make<ClassDeclaration>: make(&self, start: i32, end: i32) -> Ptr<ClassDeclaration> = Self::make_class_declaration);
rt::forward!(Tree as Make<ClassExpression>: make(&self, start: i32, end: i32) -> Ptr<ClassExpression> = Self::make_class_expression);
rt::forward!(Tree as Make<ConditionalExpression>: make(&self, start: i32, end: i32) -> Ptr<ConditionalExpression> = Self::make_conditional_expression);
rt::forward!(Tree as Make<ContinueStatement>: make(&self, start: i32, end: i32) -> Ptr<ContinueStatement> = Self::make_continue_statement);
rt::forward!(Tree as Make<DebuggerStatement>: make(&self, start: i32, end: i32) -> Ptr<DebuggerStatement> = Self::make_debugger_statement);
rt::forward!(Tree as Make<DoWhileStatement>: make(&self, start: i32, end: i32) -> Ptr<DoWhileStatement> = Self::make_do_while_statement);
rt::forward!(Tree as Make<EmptyStatement>: make(&self, start: i32, end: i32) -> Ptr<EmptyStatement> = Self::make_empty_statement);
rt::forward!(Tree as Make<ExpressionStatement>: make(&self, start: i32, end: i32) -> Ptr<ExpressionStatement> = Self::make_expression_statement);
rt::forward!(Tree as Make<ForInStatement>: make(&self, start: i32, end: i32) -> Ptr<ForInStatement> = Self::make_for_in_statement);
rt::forward!(Tree as Make<ForOfStatement>: make(&self, start: i32, end: i32) -> Ptr<ForOfStatement> = Self::make_for_of_statement);
rt::forward!(Tree as Make<ForStatement>: make(&self, start: i32, end: i32) -> Ptr<ForStatement> = Self::make_for_statement);
rt::forward!(Tree as Make<FunctionDeclaration>: make(&self, start: i32, end: i32) -> Ptr<FunctionDeclaration> = Self::make_function_declaration);
rt::forward!(Tree as Make<FunctionExpression>: make(&self, start: i32, end: i32) -> Ptr<FunctionExpression> = Self::make_function_expression);
rt::forward!(Tree as Make<Identifier>: make(&self, start: i32, end: i32) -> Ptr<Identifier> = Self::make_identifier);
rt::forward!(Tree as Make<IfStatement>: make(&self, start: i32, end: i32) -> Ptr<IfStatement> = Self::make_if_statement);
rt::forward!(Tree as Make<ImportExpression>: make(&self, start: i32, end: i32) -> Ptr<ImportExpression> = Self::make_import_expression);
rt::forward!(Tree as Make<LabeledStatement>: make(&self, start: i32, end: i32) -> Ptr<LabeledStatement> = Self::make_labeled_statement);
rt::forward!(Tree as Make<LogicalExpression>: make(&self, start: i32, end: i32) -> Ptr<LogicalExpression> = Self::make_logical_expression);
rt::forward!(Tree as Make<MemberExpression>: make(&self, start: i32, end: i32) -> Ptr<MemberExpression> = Self::make_member_expression);
rt::forward!(Tree as Make<MetaProperty>: make(&self, start: i32, end: i32) -> Ptr<MetaProperty> = Self::make_meta_property);
rt::forward!(Tree as Make<MethodDefinition>: make(&self, start: i32, end: i32) -> Ptr<MethodDefinition> = Self::make_method_definition);
rt::forward!(Tree as Make<NativeCallExpression>: make(&self, start: i32, end: i32) -> Ptr<NativeCallExpression> = Self::make_native_call_expression);
rt::forward!(Tree as Make<NewExpression>: make(&self, start: i32, end: i32) -> Ptr<NewExpression> = Self::make_new_expression);
rt::forward!(Tree as Make<NullLiteral>: make(&self, start: i32, end: i32) -> Ptr<NullLiteral> = Self::make_null_literal);
rt::forward!(Tree as Make<NumericLiteral>: make(&self, start: i32, end: i32) -> Ptr<NumericLiteral> = Self::make_numeric_literal);
rt::forward!(Tree as Make<ObjectExpression>: make(&self, start: i32, end: i32) -> Ptr<ObjectExpression> = Self::make_object_expression);
rt::forward!(Tree as Make<ObjectPattern>: make(&self, start: i32, end: i32) -> Ptr<ObjectPattern> = Self::make_object_pattern);
rt::forward!(Tree as Make<PrivateIdentifier>: make(&self, start: i32, end: i32) -> Ptr<PrivateIdentifier> = Self::make_private_identifier);
rt::forward!(Tree as Make<Program>: make(&self, start: i32, end: i32) -> Ptr<Program> = Self::make_program);
rt::forward!(Tree as Make<Property>: make(&self, start: i32, end: i32) -> Ptr<Property> = Self::make_property);
rt::forward!(Tree as Make<PropertyDefinition>: make(&self, start: i32, end: i32) -> Ptr<PropertyDefinition> = Self::make_property_definition);
rt::forward!(Tree as Make<RegExpLiteral>: make(&self, start: i32, end: i32) -> Ptr<RegExpLiteral> = Self::make_regexp_literal);
rt::forward!(Tree as Make<RestElement>: make(&self, start: i32, end: i32) -> Ptr<RestElement> = Self::make_rest_element);
rt::forward!(Tree as Make<ReturnStatement>: make(&self, start: i32, end: i32) -> Ptr<ReturnStatement> = Self::make_return_statement);
rt::forward!(Tree as Make<SequenceExpression>: make(&self, start: i32, end: i32) -> Ptr<SequenceExpression> = Self::make_sequence_expression);
rt::forward!(Tree as Make<SpreadElement>: make(&self, start: i32, end: i32) -> Ptr<SpreadElement> = Self::make_spread_element);
rt::forward!(Tree as Make<StaticBlock>: make(&self, start: i32, end: i32) -> Ptr<StaticBlock> = Self::make_static_block);
rt::forward!(Tree as Make<StringLiteral>: make(&self, start: i32, end: i32) -> Ptr<StringLiteral> = Self::make_string_literal);
rt::forward!(Tree as Make<Super>: make(&self, start: i32, end: i32) -> Ptr<Super> = Self::make_super);
rt::forward!(Tree as Make<SwitchCase>: make(&self, start: i32, end: i32) -> Ptr<SwitchCase> = Self::make_switch_case);
rt::forward!(Tree as Make<SwitchStatement>: make(&self, start: i32, end: i32) -> Ptr<SwitchStatement> = Self::make_switch_statement);
rt::forward!(Tree as Make<TaggedTemplateExpression>: make(&self, start: i32, end: i32) -> Ptr<TaggedTemplateExpression> = Self::make_tagged_template_expression);
rt::forward!(Tree as Make<TemplateElement>: make(&self, start: i32, end: i32) -> Ptr<TemplateElement> = Self::make_template_element);
rt::forward!(Tree as Make<TemplateLiteral>: make(&self, start: i32, end: i32) -> Ptr<TemplateLiteral> = Self::make_template_literal);
rt::forward!(Tree as Make<ThisExpression>: make(&self, start: i32, end: i32) -> Ptr<ThisExpression> = Self::make_this_expression);
rt::forward!(Tree as Make<ThrowStatement>: make(&self, start: i32, end: i32) -> Ptr<ThrowStatement> = Self::make_throw_statement);
rt::forward!(Tree as Make<TryStatement>: make(&self, start: i32, end: i32) -> Ptr<TryStatement> = Self::make_try_statement);
rt::forward!(Tree as Make<UnaryExpression>: make(&self, start: i32, end: i32) -> Ptr<UnaryExpression> = Self::make_unary_expression);
rt::forward!(Tree as Make<UpdateExpression>: make(&self, start: i32, end: i32) -> Ptr<UpdateExpression> = Self::make_update_expression);
rt::forward!(Tree as Make<VariableDeclaration>: make(&self, start: i32, end: i32) -> Ptr<VariableDeclaration> = Self::make_variable_declaration);
rt::forward!(Tree as Make<VariableDeclarator>: make(&self, start: i32, end: i32) -> Ptr<VariableDeclarator> = Self::make_variable_declarator);
rt::forward!(Tree as Make<WhileStatement>: make(&self, start: i32, end: i32) -> Ptr<WhileStatement> = Self::make_while_statement);
rt::forward!(Tree as Make<WithStatement>: make(&self, start: i32, end: i32) -> Ptr<WithStatement> = Self::make_with_statement);
rt::forward!(Tree as Make<YieldExpression>: make(&self, start: i32, end: i32) -> Ptr<YieldExpression> = Self::make_yield_expression);

/// Shallow copy of one node into `arena` (children still point into the
/// source tree; the caller re-clones them).
pub unsafe fn copy_shallow(arena: Ptr<Arena>, node: Ptr<Node>) -> Ptr<Node> {
    match node.kind {
        NodeKind::ExpressionStatement => arena.make((*node).cast::<ExpressionStatement>()).cast(),
        NodeKind::BlockStatement => arena.make_block_statement_2((*node).cast::<BlockStatement>()).cast(),
        NodeKind::EmptyStatement => arena.make((*node).cast::<EmptyStatement>()).cast(),
        NodeKind::DebuggerStatement => arena.make((*node).cast::<DebuggerStatement>()).cast(),
        NodeKind::WithStatement => arena.make((*node).cast::<WithStatement>()).cast(),
        NodeKind::ReturnStatement => arena.make((*node).cast::<ReturnStatement>()).cast(),
        NodeKind::LabeledStatement => arena.make((*node).cast::<LabeledStatement>()).cast(),
        NodeKind::BreakStatement => arena.make((*node).cast::<BreakStatement>()).cast(),
        NodeKind::ContinueStatement => arena.make((*node).cast::<ContinueStatement>()).cast(),
        NodeKind::IfStatement => arena.make((*node).cast::<IfStatement>()).cast(),
        NodeKind::SwitchStatement => arena.make_switch_statement_2((*node).cast::<SwitchStatement>()).cast(),
        NodeKind::ThrowStatement => arena.make((*node).cast::<ThrowStatement>()).cast(),
        NodeKind::TryStatement => arena.make((*node).cast::<TryStatement>()).cast(),
        NodeKind::WhileStatement => arena.make((*node).cast::<WhileStatement>()).cast(),
        NodeKind::DoWhileStatement => arena.make((*node).cast::<DoWhileStatement>()).cast(),
        NodeKind::ForStatement => arena.make((*node).cast::<ForStatement>()).cast(),
        NodeKind::ForInStatement => arena.make((*node).cast::<ForInStatement>()).cast(),
        NodeKind::ForOfStatement => arena.make((*node).cast::<ForOfStatement>()).cast(),
        NodeKind::FunctionDeclaration => {
            arena.make_function_declaration_2((*node).cast::<FunctionDeclaration>()).cast()
        }
        NodeKind::VariableDeclaration => {
            arena.make_variable_declaration_2((*node).cast::<VariableDeclaration>()).cast()
        }
        NodeKind::ClassDeclaration => arena.make((*node).cast::<ClassDeclaration>()).cast(),
        NodeKind::Identifier => arena.make((*node).cast::<Identifier>()).cast(),
        NodeKind::PrivateIdentifier => arena.make((*node).cast::<PrivateIdentifier>()).cast(),
        NodeKind::NullLiteral => arena.make((*node).cast::<NullLiteral>()).cast(),
        NodeKind::BooleanLiteral => arena.make((*node).cast::<BooleanLiteral>()).cast(),
        NodeKind::NumericLiteral => arena.make((*node).cast::<NumericLiteral>()).cast(),
        NodeKind::BigIntLiteral => arena.make((*node).cast::<BigIntLiteral>()).cast(),
        NodeKind::StringLiteral => arena.make_string_literal_2((*node).cast::<StringLiteral>()).cast(),
        NodeKind::RegExpLiteral => arena.make((*node).cast::<RegExpLiteral>()).cast(),
        NodeKind::ThisExpression => arena.make((*node).cast::<ThisExpression>()).cast(),
        NodeKind::Super => arena.make((*node).cast::<Super>()).cast(),
        NodeKind::ArrayExpression => arena.make_array_expression_2((*node).cast::<ArrayExpression>()).cast(),
        NodeKind::ObjectExpression => arena.make_object_expression_2((*node).cast::<ObjectExpression>()).cast(),
        NodeKind::FunctionExpression => arena.make_function_expression_2((*node).cast::<FunctionExpression>()).cast(),
        NodeKind::ArrowFunctionExpression => {
            arena.make_arrow_function_expression_2((*node).cast::<ArrowFunctionExpression>()).cast()
        }
        NodeKind::ClassExpression => arena.make((*node).cast::<ClassExpression>()).cast(),
        NodeKind::UnaryExpression => arena.make((*node).cast::<UnaryExpression>()).cast(),
        NodeKind::UpdateExpression => arena.make((*node).cast::<UpdateExpression>()).cast(),
        NodeKind::BinaryExpression => arena.make((*node).cast::<BinaryExpression>()).cast(),
        NodeKind::LogicalExpression => arena.make((*node).cast::<LogicalExpression>()).cast(),
        NodeKind::AssignmentExpression => arena.make((*node).cast::<AssignmentExpression>()).cast(),
        NodeKind::MemberExpression => arena.make((*node).cast::<MemberExpression>()).cast(),
        NodeKind::ConditionalExpression => arena.make((*node).cast::<ConditionalExpression>()).cast(),
        NodeKind::CallExpression => arena.make_call_expression_2((*node).cast::<CallExpression>()).cast(),
        NodeKind::NewExpression => arena.make_new_expression_2((*node).cast::<NewExpression>()).cast(),
        NodeKind::SequenceExpression => arena.make_sequence_expression_2((*node).cast::<SequenceExpression>()).cast(),
        NodeKind::YieldExpression => arena.make((*node).cast::<YieldExpression>()).cast(),
        NodeKind::AwaitExpression => arena.make((*node).cast::<AwaitExpression>()).cast(),
        NodeKind::TemplateLiteral => arena.make_template_literal_2((*node).cast::<TemplateLiteral>()).cast(),
        NodeKind::TaggedTemplateExpression => arena.make((*node).cast::<TaggedTemplateExpression>()).cast(),
        NodeKind::MetaProperty => arena.make((*node).cast::<MetaProperty>()).cast(),
        NodeKind::ImportExpression => arena.make((*node).cast::<ImportExpression>()).cast(),
        NodeKind::ChainExpression => arena.make((*node).cast::<ChainExpression>()).cast(),
        NodeKind::SpreadElement => arena.make((*node).cast::<SpreadElement>()).cast(),
        NodeKind::ObjectPattern => arena.make_object_pattern_2((*node).cast::<ObjectPattern>()).cast(),
        NodeKind::ArrayPattern => arena.make_array_pattern_2((*node).cast::<ArrayPattern>()).cast(),
        NodeKind::RestElement => arena.make((*node).cast::<RestElement>()).cast(),
        NodeKind::AssignmentPattern => arena.make((*node).cast::<AssignmentPattern>()).cast(),
        NodeKind::NativeCallExpression => {
            arena.make_native_call_expression_2((*node).cast::<NativeCallExpression>()).cast()
        }
        NodeKind::Program => arena.make_program_2((*node).cast::<Program>()).cast(),
        NodeKind::VariableDeclarator => arena.make((*node).cast::<VariableDeclarator>()).cast(),
        NodeKind::SwitchCase => arena.make_switch_case_2((*node).cast::<SwitchCase>()).cast(),
        NodeKind::CatchClause => arena.make((*node).cast::<CatchClause>()).cast(),
        NodeKind::Property => arena.make((*node).cast::<Property>()).cast(),
        NodeKind::ClassBody => arena.make_class_body_2((*node).cast::<ClassBody>()).cast(),
        NodeKind::MethodDefinition => arena.make((*node).cast::<MethodDefinition>()).cast(),
        NodeKind::PropertyDefinition => arena.make((*node).cast::<PropertyDefinition>()).cast(),
        NodeKind::StaticBlock => arena.make_static_block_2((*node).cast::<StaticBlock>()).cast(),
        NodeKind::TemplateElement => arena.make_template_element_2((*node).cast::<TemplateElement>()).cast(),
    }
}

impl Tree {
    pub unsafe fn clone_impl(&self, node: Ptr<Node>, keep_ids: bool) -> Ptr<Node> {
        if node.is_null() {
            return Ptr::null();
        }
        let copy = copy_shallow(self.arena.p(), node);
        copy.m().id = if keep_ids {
            node.id
        } else {
            let v = self.next_id;
            self.m().next_id = v.wrapping_add(1);
            v
        };
        // Re-intern string views that may point into another tree's arena.
        match copy.kind {
            NodeKind::Identifier => {
                let n = (*copy).cast_mut::<Identifier>();
                n.m().name = self.intern(n.name);
            }
            NodeKind::PrivateIdentifier => {
                let n = (*copy).cast_mut::<PrivateIdentifier>();
                n.m().name = self.intern(n.name);
            }
            NodeKind::NumericLiteral => {
                let n = (*copy).cast_mut::<NumericLiteral>();
                n.m().raw = self.intern(n.raw);
            }
            NodeKind::BigIntLiteral => {
                let n = (*copy).cast_mut::<BigIntLiteral>();
                n.m().raw = self.intern(n.raw);
            }
            NodeKind::StringLiteral => {
                let n = (*copy).cast_mut::<StringLiteral>();
                n.m().raw = self.intern(n.raw);
            }
            NodeKind::RegExpLiteral => {
                let n = (*copy).cast_mut::<RegExpLiteral>();
                n.m().pattern = self.intern(n.pattern);
                n.m().regexp_flags = self.intern(n.regexp_flags);
            }
            NodeKind::TemplateElement => {
                let n = (*copy).cast_mut::<TemplateElement>();
                n.m().raw = self.intern(n.raw);
            }
            NodeKind::NativeCallExpression => {
                let n = (*copy).cast_mut::<NativeCallExpression>();
                n.m().name = self.intern(n.name);
            }
            NodeKind::ExpressionStatement => {
                let n = (*copy).cast_mut::<ExpressionStatement>();
                n.m().directive = self.intern(n.directive);
            }
            _ => {}
        }
        for_each_child_slot(copy, move |slot: Ptr<Ptr<Node>>| {
            if !(*slot).is_null() {
                *slot.m() = self.clone_impl(*slot, keep_ids);
            }
        });
        copy
    }

    /// Deep copy of the whole tree. Node ids are preserved, so ids seen in one
    /// view of a program remain valid in the next mutation step, and new nodes
    /// get ids above `id_limit()`. The copy has no source text (strings are
    /// re-interned into the copy's arena).
    pub unsafe fn copy(&self) -> unique_ptr<Self, default_delete<Self>> {
        // The source text is not copied: the clone re-interns every string it
        // needs, and node positions are only compared with each other (and
        // renumbered before every scope analysis). The parser is the only reader
        // of source(), on the tree it builds.
        let mut tree = make_unique::<_, unique_ptr<Self, default_delete<Self>>>(Self::new());
        let _tree = rt::guard(tree.p());
        if !self.root.is_null() {
            tree.set_root(tree.clone_impl(self.root.cast(), /* keep_ids= */ true).cast());
        }
        tree.m().next_id = self.next_id;
        core::mem::forget(_tree);
        tree
    }

    /// Finds the node with the given id (linear walk), or nullptr.
    pub unsafe fn find_node(&self, id: u32) -> Ptr<Node> {
        let mut found: Ptr<Node> = Ptr::null();
        walk(self.root.cast(), {
            let found = found.p();
            move |node: Ptr<Node>| -> bool {
                if !(*found).is_null() {
                    return false;
                }
                if node.id == id {
                    *found.m() = node;
                    return false;
                }
                true
            }
        });
        found
    }
}

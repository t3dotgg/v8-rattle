// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/ast_visit.h

use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrayPattern, ArrowFunctionExpression, AssignmentExpression, AssignmentPattern, AwaitExpression,
    BinaryExpression, BlockStatement, BreakStatement, CallExpression, CatchClause, ChainExpression, ClassBody,
    ClassData, ClassDeclaration, ClassExpression, ConditionalExpression, ContinueStatement, DoWhileStatement,
    Expression, ExpressionStatement, ForInStatement, ForOfStatement, ForStatement, FunctionData, FunctionDeclaration,
    FunctionExpression, IfStatement, ImportExpression, LabeledStatement, LogicalExpression, MemberExpression,
    MethodDefinition, NativeCallExpression, NewExpression, Node, NodeKind, ObjectExpression, ObjectPattern, Program,
    Property, PropertyDefinition, RestElement, ReturnStatement, SequenceExpression, SpreadElement, Statement,
    StaticBlock, SwitchCase, SwitchStatement, TaggedTemplateExpression, TemplateLiteral, ThrowStatement, TryStatement,
    UnaryExpression, UpdateExpression, VariableDeclaration, VariableDeclarator, WhileStatement, WithStatement,
    YieldExpression,
};
use crate::lib::memory::allocator;
use crate::lib::vector::vector;
use rt::{Place as _, Ptr, Text as _};

/// All node pointer types share the representation of Node* (single
/// inheritance chain from Node comes first in every node class), so a slot
/// holding a derived pointer can be handed out as a Node** slot.
#[inline]
pub unsafe fn visit_slot<T: Copy>(slot: Ptr<Ptr<T>>, f: impl Fn(Ptr<Ptr<Node>>) + Copy) {
    let mut child = (*slot).cast::<Node>();
    f(child.p());
    *slot.m() = child.cast();
}

#[inline]
pub unsafe fn visit_slot_node(slot: Ptr<Ptr<Node>>, f: impl Fn(Ptr<Ptr<Node>>) + Copy) {
    let mut child = *slot;
    f(child.p());
    *slot.m() = child;
}

#[inline]
pub unsafe fn visit_list<T: Copy>(list: Ptr<vector<Ptr<T>, allocator<Ptr<T>>>>, f: impl Fn(Ptr<Ptr<Node>>) + Copy) {
    for element in rt::each(list.begin_mut().__i, list.end_mut().__i) {
        visit_slot(element, f);
    }
}

#[inline]
pub unsafe fn visit_list_node(list: Ptr<vector<Ptr<Node>, allocator<Ptr<Node>>>>, f: impl Fn(Ptr<Ptr<Node>>) + Copy) {
    for element in rt::each(list.begin_mut().__i, list.end_mut().__i) {
        visit_slot_node(element, f);
    }
}

#[inline]
pub unsafe fn visit_function(fn_: Ptr<FunctionData>, f: impl Fn(Ptr<Ptr<Node>>) + Copy) {
    visit_slot(fn_.name.p(), f);
    visit_list(fn_.params.p(), f);
    visit_slot(fn_.body.p(), f);
    visit_slot(fn_.expression_body.p(), f);
}

#[inline]
pub unsafe fn visit_class(cls: Ptr<ClassData>, f: impl Fn(Ptr<Ptr<Node>>) + Copy) {
    visit_slot(cls.name.p(), f);
    visit_slot(cls.super_class.p(), f);
    visit_slot(cls.body.p(), f);
}

/// Calls `f(Node**)` for every child slot of `node`, in source order. Slots may
/// hold nullptr (optional children, array holes); they are still visited so
/// that callers can fill them. The callback may replace the slot's content.
pub unsafe fn for_each_child_slot(node: Ptr<Node>, f: impl Fn(Ptr<Ptr<Node>>) + Copy) {
    match node.kind {
        NodeKind::Program => {
            visit_list((*node).cast_mut::<Program>().body.p(), f);
        }
        NodeKind::ExpressionStatement => {
            visit_slot((*node).cast_mut::<ExpressionStatement>().expression.p(), f);
        }
        NodeKind::BlockStatement => {
            visit_list((*node).cast_mut::<BlockStatement>().body.p(), f);
        }
        NodeKind::EmptyStatement | NodeKind::DebuggerStatement => {}
        NodeKind::WithStatement => {
            let n = (*node).cast_mut::<WithStatement>();
            visit_slot(n.object.p(), f);
            visit_slot(n.body.p(), f);
        }
        NodeKind::ReturnStatement => {
            visit_slot((*node).cast_mut::<ReturnStatement>().argument.p(), f);
        }
        NodeKind::LabeledStatement => {
            let n = (*node).cast_mut::<LabeledStatement>();
            visit_slot(n.label.p(), f);
            visit_slot(n.body.p(), f);
        }
        NodeKind::BreakStatement => {
            visit_slot((*node).cast_mut::<BreakStatement>().label.p(), f);
        }
        NodeKind::ContinueStatement => {
            visit_slot((*node).cast_mut::<ContinueStatement>().label.p(), f);
        }
        NodeKind::IfStatement => {
            let n = (*node).cast_mut::<IfStatement>();
            visit_slot(n.test.p(), f);
            visit_slot(n.consequent.p(), f);
            visit_slot(n.alternate.p(), f);
        }
        NodeKind::SwitchStatement => {
            let n = (*node).cast_mut::<SwitchStatement>();
            visit_slot(n.discriminant.p(), f);
            visit_list(n.cases.p(), f);
        }
        NodeKind::SwitchCase => {
            let n = (*node).cast_mut::<SwitchCase>();
            visit_slot(n.test.p(), f);
            visit_list(n.consequent.p(), f);
        }
        NodeKind::ThrowStatement => {
            visit_slot((*node).cast_mut::<ThrowStatement>().argument.p(), f);
        }
        NodeKind::TryStatement => {
            let n = (*node).cast_mut::<TryStatement>();
            visit_slot(n.block.p(), f);
            visit_slot(n.handler.p(), f);
            visit_slot(n.finalizer.p(), f);
        }
        NodeKind::CatchClause => {
            let n = (*node).cast_mut::<CatchClause>();
            visit_slot(n.param.p(), f);
            visit_slot(n.body.p(), f);
        }
        NodeKind::WhileStatement => {
            let n = (*node).cast_mut::<WhileStatement>();
            visit_slot(n.test.p(), f);
            visit_slot(n.body.p(), f);
        }
        NodeKind::DoWhileStatement => {
            let n = (*node).cast_mut::<DoWhileStatement>();
            visit_slot(n.body.p(), f);
            visit_slot(n.test.p(), f);
        }
        NodeKind::ForStatement => {
            let n = (*node).cast_mut::<ForStatement>();
            visit_slot_node(n.init.p(), f);
            visit_slot(n.test.p(), f);
            visit_slot(n.update.p(), f);
            visit_slot(n.body.p(), f);
        }
        NodeKind::ForInStatement => {
            let n = (*node).cast_mut::<ForInStatement>();
            visit_slot_node(n.left.p(), f);
            visit_slot(n.right.p(), f);
            visit_slot(n.body.p(), f);
        }
        NodeKind::ForOfStatement => {
            let n = (*node).cast_mut::<ForOfStatement>();
            visit_slot_node(n.left.p(), f);
            visit_slot(n.right.p(), f);
            visit_slot(n.body.p(), f);
        }
        NodeKind::FunctionDeclaration => {
            let p_ = (*node).cast_mut::<FunctionDeclaration>();
            visit_function(
                if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<Statement>()).cast() },
                f,
            );
        }
        NodeKind::VariableDeclaration => {
            visit_list((*node).cast_mut::<VariableDeclaration>().declarations.p(), f);
        }
        NodeKind::VariableDeclarator => {
            let n = (*node).cast_mut::<VariableDeclarator>();
            visit_slot(n.target.p(), f);
            visit_slot(n.init.p(), f);
        }
        NodeKind::ClassDeclaration => {
            let p_ = (*node).cast_mut::<ClassDeclaration>();
            visit_class(if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<Statement>()).cast() }, f);
        }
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
        | NodeKind::MetaProperty
        | NodeKind::TemplateElement => {}
        NodeKind::ArrayExpression => {
            visit_list((*node).cast_mut::<ArrayExpression>().elements.p(), f);
        }
        NodeKind::ObjectExpression => {
            visit_list_node((*node).cast_mut::<ObjectExpression>().properties.p(), f);
        }
        NodeKind::Property => {
            let n = (*node).cast_mut::<Property>();
            visit_slot(n.key.p(), f);
            visit_slot(n.value.p(), f);
        }
        NodeKind::FunctionExpression => {
            let p_ = (*node).cast_mut::<FunctionExpression>();
            visit_function(
                if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<Expression>()).cast() },
                f,
            );
        }
        NodeKind::ArrowFunctionExpression => {
            let p_ = (*node).cast_mut::<ArrowFunctionExpression>();
            visit_function(
                if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<Expression>()).cast() },
                f,
            );
        }
        NodeKind::ClassExpression => {
            let p_ = (*node).cast_mut::<ClassExpression>();
            visit_class(
                if p_.is_null() { Ptr::null() } else { p_.cast::<u8>().add(size_of::<Expression>()).cast() },
                f,
            );
        }
        NodeKind::UnaryExpression => {
            visit_slot((*node).cast_mut::<UnaryExpression>().argument.p(), f);
        }
        NodeKind::UpdateExpression => {
            visit_slot((*node).cast_mut::<UpdateExpression>().argument.p(), f);
        }
        NodeKind::BinaryExpression => {
            let n = (*node).cast_mut::<BinaryExpression>();
            visit_slot(n.left.p(), f);
            visit_slot(n.right.p(), f);
        }
        NodeKind::LogicalExpression => {
            let n = (*node).cast_mut::<LogicalExpression>();
            visit_slot(n.left.p(), f);
            visit_slot(n.right.p(), f);
        }
        NodeKind::AssignmentExpression => {
            let n = (*node).cast_mut::<AssignmentExpression>();
            visit_slot(n.left.p(), f);
            visit_slot(n.right.p(), f);
        }
        NodeKind::MemberExpression => {
            let n = (*node).cast_mut::<MemberExpression>();
            visit_slot(n.object.p(), f);
            visit_slot(n.property.p(), f);
        }
        NodeKind::ConditionalExpression => {
            let n = (*node).cast_mut::<ConditionalExpression>();
            visit_slot(n.test.p(), f);
            visit_slot(n.consequent.p(), f);
            visit_slot(n.alternate.p(), f);
        }
        NodeKind::CallExpression => {
            let n = (*node).cast_mut::<CallExpression>();
            visit_slot(n.callee.p(), f);
            visit_list(n.arguments.p(), f);
        }
        NodeKind::NewExpression => {
            let n = (*node).cast_mut::<NewExpression>();
            visit_slot(n.callee.p(), f);
            visit_list(n.arguments.p(), f);
        }
        NodeKind::SequenceExpression => {
            visit_list((*node).cast_mut::<SequenceExpression>().expressions.p(), f);
        }
        NodeKind::YieldExpression => {
            visit_slot((*node).cast_mut::<YieldExpression>().argument.p(), f);
        }
        NodeKind::AwaitExpression => {
            visit_slot((*node).cast_mut::<AwaitExpression>().argument.p(), f);
        }
        NodeKind::TemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = (*node).cast_mut::<TemplateLiteral>();
            let mut i: usize = 0;
            while i < n.quasis.size() {
                visit_slot(n.quasis.index_mut(i), f);
                if i < n.expressions.size() {
                    visit_slot(n.expressions.index_mut(i), f);
                }
                i += 1;
            }
        }
        NodeKind::TaggedTemplateExpression => {
            let n = (*node).cast_mut::<TaggedTemplateExpression>();
            visit_slot(n.tag.p(), f);
            visit_slot(n.quasi.p(), f);
        }
        NodeKind::ImportExpression => {
            let n = (*node).cast_mut::<ImportExpression>();
            visit_slot(n.source.p(), f);
            visit_slot(n.options.p(), f);
        }
        NodeKind::ChainExpression => {
            visit_slot((*node).cast_mut::<ChainExpression>().expression.p(), f);
        }
        NodeKind::SpreadElement => {
            visit_slot((*node).cast_mut::<SpreadElement>().argument.p(), f);
        }
        NodeKind::ObjectPattern => {
            visit_list_node((*node).cast_mut::<ObjectPattern>().properties.p(), f);
        }
        NodeKind::ArrayPattern => {
            visit_list((*node).cast_mut::<ArrayPattern>().elements.p(), f);
        }
        NodeKind::RestElement => {
            visit_slot((*node).cast_mut::<RestElement>().argument.p(), f);
        }
        NodeKind::AssignmentPattern => {
            let n = (*node).cast_mut::<AssignmentPattern>();
            visit_slot(n.left.p(), f);
            visit_slot(n.right.p(), f);
        }
        NodeKind::NativeCallExpression => {
            visit_list((*node).cast_mut::<NativeCallExpression>().arguments.p(), f);
        }
        NodeKind::ClassBody => {
            visit_list_node((*node).cast_mut::<ClassBody>().members.p(), f);
        }
        NodeKind::MethodDefinition => {
            let n = (*node).cast_mut::<MethodDefinition>();
            visit_slot(n.key.p(), f);
            visit_slot(n.value.p(), f);
        }
        NodeKind::PropertyDefinition => {
            let n = (*node).cast_mut::<PropertyDefinition>();
            visit_slot(n.key.p(), f);
            visit_slot(n.value.p(), f);
        }
        NodeKind::StaticBlock => {
            visit_list((*node).cast_mut::<StaticBlock>().body.p(), f);
        }
    }
}

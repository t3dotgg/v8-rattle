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
    FunctionExpression, Identifier, IfStatement, ImportExpression, LabeledStatement, LogicalExpression,
    MemberExpression, MethodDefinition, NativeCallExpression, NewExpression, Node, NodeKind, ObjectExpression,
    ObjectPattern, Program, Property, PropertyDefinition, RestElement, ReturnStatement, SequenceExpression,
    SpreadElement, Statement, StaticBlock, SwitchCase, SwitchStatement, TaggedTemplateExpression, TemplateElement,
    TemplateLiteral, ThrowStatement, TryStatement, UnaryExpression, UpdateExpression, VariableDeclaration,
    VariableDeclarator, WhileStatement, WithStatement, YieldExpression,
};
use crate::lib::memory::allocator;
use crate::lib::vector::vector;

/// All node pointer types share the representation of Node* (single
/// inheritance chain from Node comes first in every node class), so a slot
/// holding a derived pointer can be handed out as a Node** slot.
#[inline]
pub unsafe fn visit_slot<T: Copy>(slot: *mut *mut T, f: impl Fn(*mut *mut Node) + Copy) {
    let mut child = *slot as *mut Node;
    f(&raw mut child);
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn visit_slot_node(slot: *mut *mut Node, f: impl Fn(*mut *mut Node) + Copy) {
    let mut child = *slot;
    f(&raw mut child);
    *slot = child;
}

#[inline]
pub unsafe fn visit_list<T: Copy>(list: *mut vector<*mut T, allocator<*mut T>>, f: impl Fn(*mut *mut Node) + Copy) {
    for element in rt::each(
        vector::<*mut T, allocator<*mut T>>::begin_mut(list).__i,
        vector::<*mut T, allocator<*mut T>>::end_mut(list).__i,
    ) {
        visit_slot::<T>(element, f);
    }
}

#[inline]
pub unsafe fn visit_list_node(list: *mut vector<*mut Node, allocator<*mut Node>>, f: impl Fn(*mut *mut Node) + Copy) {
    for element in rt::each(
        vector::<*mut Node, allocator<*mut Node>>::begin_mut(list).__i,
        vector::<*mut Node, allocator<*mut Node>>::end_mut(list).__i,
    ) {
        visit_slot_node(element, f);
    }
}

#[inline]
pub unsafe fn visit_function(fn_: *mut FunctionData, f: impl Fn(*mut *mut Node) + Copy) {
    visit_slot::<Identifier>(&raw mut (*fn_).name, f);
    visit_list::<Expression>(&raw mut (*fn_).params, f);
    visit_slot::<BlockStatement>(&raw mut (*fn_).body, f);
    visit_slot::<Expression>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn visit_class(cls: *mut ClassData, f: impl Fn(*mut *mut Node) + Copy) {
    visit_slot::<Identifier>(&raw mut (*cls).name, f);
    visit_slot::<Expression>(&raw mut (*cls).super_class, f);
    visit_slot::<ClassBody>(&raw mut (*cls).body, f);
}

/// Calls `f(Node**)` for every child slot of `node`, in source order. Slots may
/// hold nullptr (optional children, array holes); they are still visited so
/// that callers can fill them. The callback may replace the slot's content.
pub unsafe fn for_each_child_slot(node: *mut Node, f: impl Fn(*mut *mut Node) + Copy) {
    match (*node).kind {
        NodeKind::Program => {
            visit_list::<Statement>(&raw mut (*Node::cast_mut::<Program>(node)).body, f);
        }
        NodeKind::ExpressionStatement => {
            visit_slot::<Expression>(&raw mut (*Node::cast_mut::<ExpressionStatement>(node)).expression, f);
        }
        NodeKind::BlockStatement => {
            visit_list::<Statement>(&raw mut (*Node::cast_mut::<BlockStatement>(node)).body, f);
        }
        NodeKind::EmptyStatement | NodeKind::DebuggerStatement => {}
        NodeKind::WithStatement => {
            let n = Node::cast_mut::<WithStatement>(node);
            visit_slot::<Expression>(&raw mut (*n).object, f);
            visit_slot::<Statement>(&raw mut (*n).body, f);
        }
        NodeKind::ReturnStatement => {
            visit_slot::<Expression>(&raw mut (*Node::cast_mut::<ReturnStatement>(node)).argument, f);
        }
        NodeKind::LabeledStatement => {
            let n = Node::cast_mut::<LabeledStatement>(node);
            visit_slot::<Identifier>(&raw mut (*n).label, f);
            visit_slot::<Statement>(&raw mut (*n).body, f);
        }
        NodeKind::BreakStatement => {
            visit_slot::<Identifier>(&raw mut (*Node::cast_mut::<BreakStatement>(node)).label, f);
        }
        NodeKind::ContinueStatement => {
            visit_slot::<Identifier>(&raw mut (*Node::cast_mut::<ContinueStatement>(node)).label, f);
        }
        NodeKind::IfStatement => {
            let n = Node::cast_mut::<IfStatement>(node);
            visit_slot::<Expression>(&raw mut (*n).test, f);
            visit_slot::<Statement>(&raw mut (*n).consequent, f);
            visit_slot::<Statement>(&raw mut (*n).alternate, f);
        }
        NodeKind::SwitchStatement => {
            let n = Node::cast_mut::<SwitchStatement>(node);
            visit_slot::<Expression>(&raw mut (*n).discriminant, f);
            visit_list::<SwitchCase>(&raw mut (*n).cases, f);
        }
        NodeKind::SwitchCase => {
            let n = Node::cast_mut::<SwitchCase>(node);
            visit_slot::<Expression>(&raw mut (*n).test, f);
            visit_list::<Statement>(&raw mut (*n).consequent, f);
        }
        NodeKind::ThrowStatement => {
            visit_slot::<Expression>(&raw mut (*Node::cast_mut::<ThrowStatement>(node)).argument, f);
        }
        NodeKind::TryStatement => {
            let n = Node::cast_mut::<TryStatement>(node);
            visit_slot::<BlockStatement>(&raw mut (*n).block, f);
            visit_slot::<CatchClause>(&raw mut (*n).handler, f);
            visit_slot::<BlockStatement>(&raw mut (*n).finalizer, f);
        }
        NodeKind::CatchClause => {
            let n = Node::cast_mut::<CatchClause>(node);
            visit_slot::<Expression>(&raw mut (*n).param, f);
            visit_slot::<BlockStatement>(&raw mut (*n).body, f);
        }
        NodeKind::WhileStatement => {
            let n = Node::cast_mut::<WhileStatement>(node);
            visit_slot::<Expression>(&raw mut (*n).test, f);
            visit_slot::<Statement>(&raw mut (*n).body, f);
        }
        NodeKind::DoWhileStatement => {
            let n = Node::cast_mut::<DoWhileStatement>(node);
            visit_slot::<Statement>(&raw mut (*n).body, f);
            visit_slot::<Expression>(&raw mut (*n).test, f);
        }
        NodeKind::ForStatement => {
            let n = Node::cast_mut::<ForStatement>(node);
            visit_slot_node(&raw mut (*n).init, f);
            visit_slot::<Expression>(&raw mut (*n).test, f);
            visit_slot::<Expression>(&raw mut (*n).update, f);
            visit_slot::<Statement>(&raw mut (*n).body, f);
        }
        NodeKind::ForInStatement => {
            let n = Node::cast_mut::<ForInStatement>(node);
            visit_slot_node(&raw mut (*n).left, f);
            visit_slot::<Expression>(&raw mut (*n).right, f);
            visit_slot::<Statement>(&raw mut (*n).body, f);
        }
        NodeKind::ForOfStatement => {
            let n = Node::cast_mut::<ForOfStatement>(node);
            visit_slot_node(&raw mut (*n).left, f);
            visit_slot::<Expression>(&raw mut (*n).right, f);
            visit_slot::<Statement>(&raw mut (*n).body, f);
        }
        NodeKind::FunctionDeclaration => {
            let p_ = Node::cast_mut::<FunctionDeclaration>(node);
            visit_function(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { rt::base_after::<Statement, _, _>(p_) },
                f,
            );
        }
        NodeKind::VariableDeclaration => {
            visit_list::<VariableDeclarator>(&raw mut (*Node::cast_mut::<VariableDeclaration>(node)).declarations, f);
        }
        NodeKind::VariableDeclarator => {
            let n = Node::cast_mut::<VariableDeclarator>(node);
            visit_slot::<Expression>(&raw mut (*n).target, f);
            visit_slot::<Expression>(&raw mut (*n).init, f);
        }
        NodeKind::ClassDeclaration => {
            let p_ = Node::cast_mut::<ClassDeclaration>(node);
            visit_class(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { rt::base_after::<Statement, _, _>(p_) },
                f,
            );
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
            visit_list::<Expression>(&raw mut (*Node::cast_mut::<ArrayExpression>(node)).elements, f);
        }
        NodeKind::ObjectExpression => {
            visit_list_node(&raw mut (*Node::cast_mut::<ObjectExpression>(node)).properties, f);
        }
        NodeKind::Property => {
            let n = Node::cast_mut::<Property>(node);
            visit_slot::<Expression>(&raw mut (*n).key, f);
            visit_slot::<Expression>(&raw mut (*n).value, f);
        }
        NodeKind::FunctionExpression => {
            let p_ = Node::cast_mut::<FunctionExpression>(node);
            visit_function(
                if p_.is_null() {
                    std::ptr::null_mut::<FunctionData>()
                } else {
                    rt::base_after::<Expression, _, _>(p_)
                },
                f,
            );
        }
        NodeKind::ArrowFunctionExpression => {
            let p_ = Node::cast_mut::<ArrowFunctionExpression>(node);
            visit_function(
                if p_.is_null() {
                    std::ptr::null_mut::<FunctionData>()
                } else {
                    rt::base_after::<Expression, _, _>(p_)
                },
                f,
            );
        }
        NodeKind::ClassExpression => {
            let p_ = Node::cast_mut::<ClassExpression>(node);
            visit_class(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { rt::base_after::<Expression, _, _>(p_) },
                f,
            );
        }
        NodeKind::UnaryExpression => {
            visit_slot::<Expression>(&raw mut (*Node::cast_mut::<UnaryExpression>(node)).argument, f);
        }
        NodeKind::UpdateExpression => {
            visit_slot::<Expression>(&raw mut (*Node::cast_mut::<UpdateExpression>(node)).argument, f);
        }
        NodeKind::BinaryExpression => {
            let n = Node::cast_mut::<BinaryExpression>(node);
            visit_slot::<Expression>(&raw mut (*n).left, f);
            visit_slot::<Expression>(&raw mut (*n).right, f);
        }
        NodeKind::LogicalExpression => {
            let n = Node::cast_mut::<LogicalExpression>(node);
            visit_slot::<Expression>(&raw mut (*n).left, f);
            visit_slot::<Expression>(&raw mut (*n).right, f);
        }
        NodeKind::AssignmentExpression => {
            let n = Node::cast_mut::<AssignmentExpression>(node);
            visit_slot::<Expression>(&raw mut (*n).left, f);
            visit_slot::<Expression>(&raw mut (*n).right, f);
        }
        NodeKind::MemberExpression => {
            let n = Node::cast_mut::<MemberExpression>(node);
            visit_slot::<Expression>(&raw mut (*n).object, f);
            visit_slot::<Expression>(&raw mut (*n).property, f);
        }
        NodeKind::ConditionalExpression => {
            let n = Node::cast_mut::<ConditionalExpression>(node);
            visit_slot::<Expression>(&raw mut (*n).test, f);
            visit_slot::<Expression>(&raw mut (*n).consequent, f);
            visit_slot::<Expression>(&raw mut (*n).alternate, f);
        }
        NodeKind::CallExpression => {
            let n = Node::cast_mut::<CallExpression>(node);
            visit_slot::<Expression>(&raw mut (*n).callee, f);
            visit_list::<Expression>(&raw mut (*n).arguments, f);
        }
        NodeKind::NewExpression => {
            let n = Node::cast_mut::<NewExpression>(node);
            visit_slot::<Expression>(&raw mut (*n).callee, f);
            visit_list::<Expression>(&raw mut (*n).arguments, f);
        }
        NodeKind::SequenceExpression => {
            visit_list::<Expression>(&raw mut (*Node::cast_mut::<SequenceExpression>(node)).expressions, f);
        }
        NodeKind::YieldExpression => {
            visit_slot::<Expression>(&raw mut (*Node::cast_mut::<YieldExpression>(node)).argument, f);
        }
        NodeKind::AwaitExpression => {
            visit_slot::<Expression>(&raw mut (*Node::cast_mut::<AwaitExpression>(node)).argument, f);
        }
        NodeKind::TemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::cast_mut::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < vector::<*mut TemplateElement, allocator<*mut TemplateElement>>::size(&raw const (*n).quasis) {
                visit_slot::<TemplateElement>(
                    vector::<*mut TemplateElement, allocator<*mut TemplateElement>>::index_mut(&raw mut (*n).quasis, i),
                    f,
                );
                if i < vector::<*mut Expression, allocator<*mut Expression>>::size(&raw const (*n).expressions) {
                    visit_slot::<Expression>(
                        vector::<*mut Expression, allocator<*mut Expression>>::index_mut(&raw mut (*n).expressions, i),
                        f,
                    );
                }
                i += 1;
            }
        }
        NodeKind::TaggedTemplateExpression => {
            let n = Node::cast_mut::<TaggedTemplateExpression>(node);
            visit_slot::<Expression>(&raw mut (*n).tag, f);
            visit_slot::<TemplateLiteral>(&raw mut (*n).quasi, f);
        }
        NodeKind::ImportExpression => {
            let n = Node::cast_mut::<ImportExpression>(node);
            visit_slot::<Expression>(&raw mut (*n).source, f);
            visit_slot::<Expression>(&raw mut (*n).options, f);
        }
        NodeKind::ChainExpression => {
            visit_slot::<Expression>(&raw mut (*Node::cast_mut::<ChainExpression>(node)).expression, f);
        }
        NodeKind::SpreadElement => {
            visit_slot::<Expression>(&raw mut (*Node::cast_mut::<SpreadElement>(node)).argument, f);
        }
        NodeKind::ObjectPattern => {
            visit_list_node(&raw mut (*Node::cast_mut::<ObjectPattern>(node)).properties, f);
        }
        NodeKind::ArrayPattern => {
            visit_list::<Expression>(&raw mut (*Node::cast_mut::<ArrayPattern>(node)).elements, f);
        }
        NodeKind::RestElement => {
            visit_slot::<Expression>(&raw mut (*Node::cast_mut::<RestElement>(node)).argument, f);
        }
        NodeKind::AssignmentPattern => {
            let n = Node::cast_mut::<AssignmentPattern>(node);
            visit_slot::<Expression>(&raw mut (*n).left, f);
            visit_slot::<Expression>(&raw mut (*n).right, f);
        }
        NodeKind::NativeCallExpression => {
            visit_list::<Expression>(&raw mut (*Node::cast_mut::<NativeCallExpression>(node)).arguments, f);
        }
        NodeKind::ClassBody => {
            visit_list_node(&raw mut (*Node::cast_mut::<ClassBody>(node)).members, f);
        }
        NodeKind::MethodDefinition => {
            let n = Node::cast_mut::<MethodDefinition>(node);
            visit_slot::<Expression>(&raw mut (*n).key, f);
            visit_slot::<FunctionExpression>(&raw mut (*n).value, f);
        }
        NodeKind::PropertyDefinition => {
            let n = Node::cast_mut::<PropertyDefinition>(node);
            visit_slot::<Expression>(&raw mut (*n).key, f);
            visit_slot::<Expression>(&raw mut (*n).value, f);
        }
        NodeKind::StaticBlock => {
            visit_list::<Statement>(&raw mut (*Node::cast_mut::<StaticBlock>(node)).body, f);
        }
    }
}

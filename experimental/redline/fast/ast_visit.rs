// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/ast_visit.h

use crate::experimental::redline::core_::builder::Call_2;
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
use crate::lib::vector::{VectorExpressionPtrAllocator, VectorNodePtrAllocator, VectorTemplateElement, vector};

/// All node pointer types share the representation of Node* (single
/// inheritance chain from Node comes first in every node class), so a slot
/// holding a derived pointer can be handed out as a Node** slot.
#[inline]
pub unsafe fn visit_slot<T: Copy, F: Copy>(slot: *mut *mut T, f: *mut F)
where
    F: Call_2,
{
    let mut child = *slot as *mut Node;
    <F as Call_2>::call(f, &raw mut child);
    *slot = child as *mut T;
}

#[inline]
pub unsafe fn visit_slot_node<F: Copy>(slot: *mut *mut Node, f: *mut F)
where
    F: Call_2,
{
    let mut child = *slot;
    <F as Call_2>::call(f, &raw mut child);
    *slot = child;
}

#[inline]
pub unsafe fn visit_list<T: Copy, F: Copy>(list: *mut vector<*mut T, allocator<*mut T>>, f: *mut F)
where
    F: Call_2,
{
    for element in rt::each(
        vector::<*mut T, allocator<*mut T>>::begin(list).__i,
        vector::<*mut T, allocator<*mut T>>::end(list).__i,
    ) {
        visit_slot::<T, F>(element, f);
    }
}

#[inline]
pub unsafe fn visit_list_node<F: Copy>(list: *mut VectorNodePtrAllocator, f: *mut F)
where
    F: Call_2,
{
    for element in rt::each(VectorNodePtrAllocator::begin(list).__i, VectorNodePtrAllocator::end(list).__i) {
        visit_slot_node::<F>(element, f);
    }
}

#[inline]
pub unsafe fn visit_function<F: Copy>(fn_: *mut FunctionData, f: *mut F)
where
    F: Call_2,
{
    visit_slot::<Identifier, F>(&raw mut (*fn_).name, f);
    visit_list::<Expression, F>(&raw mut (*fn_).params, f);
    visit_slot::<BlockStatement, F>(&raw mut (*fn_).body, f);
    visit_slot::<Expression, F>(&raw mut (*fn_).expression_body, f);
}

#[inline]
pub unsafe fn visit_class<F: Copy>(cls: *mut ClassData, f: *mut F)
where
    F: Call_2,
{
    visit_slot::<Identifier, F>(&raw mut (*cls).name, f);
    visit_slot::<Expression, F>(&raw mut (*cls).super_class, f);
    visit_slot::<ClassBody, F>(&raw mut (*cls).body, f);
}

/// Calls `f(Node**)` for every child slot of `node`, in source order. Slots may
/// hold nullptr (optional children, array holes); they are still visited so
/// that callers can fill them. The callback may replace the slot's content.
pub unsafe fn for_each_child_slot<F: Copy>(node: *mut Node, f: *mut F)
where
    F: Call_2,
{
    match (*node).kind {
        NodeKind::Program => {
            visit_list::<Statement, F>(&raw mut (*Node::cast::<Program>(node)).body, f);
        }
        NodeKind::ExpressionStatement => {
            visit_slot::<Expression, F>(&raw mut (*Node::cast::<ExpressionStatement>(node)).expression, f);
        }
        NodeKind::BlockStatement => {
            visit_list::<Statement, F>(&raw mut (*Node::cast::<BlockStatement>(node)).body, f);
        }
        NodeKind::EmptyStatement | NodeKind::DebuggerStatement => {}
        NodeKind::WithStatement => {
            let n = Node::cast::<WithStatement>(node);
            visit_slot::<Expression, F>(&raw mut (*n).object, f);
            visit_slot::<Statement, F>(&raw mut (*n).body, f);
        }
        NodeKind::ReturnStatement => {
            visit_slot::<Expression, F>(&raw mut (*Node::cast::<ReturnStatement>(node)).argument, f);
        }
        NodeKind::LabeledStatement => {
            let n = Node::cast::<LabeledStatement>(node);
            visit_slot::<Identifier, F>(&raw mut (*n).label, f);
            visit_slot::<Statement, F>(&raw mut (*n).body, f);
        }
        NodeKind::BreakStatement => {
            visit_slot::<Identifier, F>(&raw mut (*Node::cast::<BreakStatement>(node)).label, f);
        }
        NodeKind::ContinueStatement => {
            visit_slot::<Identifier, F>(&raw mut (*Node::cast::<ContinueStatement>(node)).label, f);
        }
        NodeKind::IfStatement => {
            let n = Node::cast::<IfStatement>(node);
            visit_slot::<Expression, F>(&raw mut (*n).test, f);
            visit_slot::<Statement, F>(&raw mut (*n).consequent, f);
            visit_slot::<Statement, F>(&raw mut (*n).alternate, f);
        }
        NodeKind::SwitchStatement => {
            let n = Node::cast::<SwitchStatement>(node);
            visit_slot::<Expression, F>(&raw mut (*n).discriminant, f);
            visit_list::<SwitchCase, F>(&raw mut (*n).cases, f);
        }
        NodeKind::SwitchCase => {
            let n = Node::cast::<SwitchCase>(node);
            visit_slot::<Expression, F>(&raw mut (*n).test, f);
            visit_list::<Statement, F>(&raw mut (*n).consequent, f);
        }
        NodeKind::ThrowStatement => {
            visit_slot::<Expression, F>(&raw mut (*Node::cast::<ThrowStatement>(node)).argument, f);
        }
        NodeKind::TryStatement => {
            let n = Node::cast::<TryStatement>(node);
            visit_slot::<BlockStatement, F>(&raw mut (*n).block, f);
            visit_slot::<CatchClause, F>(&raw mut (*n).handler, f);
            visit_slot::<BlockStatement, F>(&raw mut (*n).finalizer, f);
        }
        NodeKind::CatchClause => {
            let n = Node::cast::<CatchClause>(node);
            visit_slot::<Expression, F>(&raw mut (*n).param, f);
            visit_slot::<BlockStatement, F>(&raw mut (*n).body, f);
        }
        NodeKind::WhileStatement => {
            let n = Node::cast::<WhileStatement>(node);
            visit_slot::<Expression, F>(&raw mut (*n).test, f);
            visit_slot::<Statement, F>(&raw mut (*n).body, f);
        }
        NodeKind::DoWhileStatement => {
            let n = Node::cast::<DoWhileStatement>(node);
            visit_slot::<Statement, F>(&raw mut (*n).body, f);
            visit_slot::<Expression, F>(&raw mut (*n).test, f);
        }
        NodeKind::ForStatement => {
            let n = Node::cast::<ForStatement>(node);
            visit_slot_node::<F>(&raw mut (*n).init, f);
            visit_slot::<Expression, F>(&raw mut (*n).test, f);
            visit_slot::<Expression, F>(&raw mut (*n).update, f);
            visit_slot::<Statement, F>(&raw mut (*n).body, f);
        }
        NodeKind::ForInStatement => {
            let n = Node::cast::<ForInStatement>(node);
            visit_slot_node::<F>(&raw mut (*n).left, f);
            visit_slot::<Expression, F>(&raw mut (*n).right, f);
            visit_slot::<Statement, F>(&raw mut (*n).body, f);
        }
        NodeKind::ForOfStatement => {
            let n = Node::cast::<ForOfStatement>(node);
            visit_slot_node::<F>(&raw mut (*n).left, f);
            visit_slot::<Expression, F>(&raw mut (*n).right, f);
            visit_slot::<Statement, F>(&raw mut (*n).body, f);
        }
        NodeKind::FunctionDeclaration => {
            let p_ = Node::cast::<FunctionDeclaration>(node);
            visit_function::<F>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_function_data },
                f,
            );
        }
        NodeKind::VariableDeclaration => {
            visit_list::<VariableDeclarator, F>(&raw mut (*Node::cast::<VariableDeclaration>(node)).declarations, f);
        }
        NodeKind::VariableDeclarator => {
            let n = Node::cast::<VariableDeclarator>(node);
            visit_slot::<Expression, F>(&raw mut (*n).target, f);
            visit_slot::<Expression, F>(&raw mut (*n).init, f);
        }
        NodeKind::ClassDeclaration => {
            let p_ = Node::cast::<ClassDeclaration>(node);
            visit_class::<F>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_class_data },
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
            visit_list::<Expression, F>(&raw mut (*Node::cast::<ArrayExpression>(node)).elements, f);
        }
        NodeKind::ObjectExpression => {
            visit_list_node::<F>(&raw mut (*Node::cast::<ObjectExpression>(node)).properties, f);
        }
        NodeKind::Property => {
            let n = Node::cast::<Property>(node);
            visit_slot::<Expression, F>(&raw mut (*n).key, f);
            visit_slot::<Expression, F>(&raw mut (*n).value, f);
        }
        NodeKind::FunctionExpression => {
            let p_ = Node::cast::<FunctionExpression>(node);
            visit_function::<F>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_function_data },
                f,
            );
        }
        NodeKind::ArrowFunctionExpression => {
            let p_ = Node::cast::<ArrowFunctionExpression>(node);
            visit_function::<F>(
                if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_function_data },
                f,
            );
        }
        NodeKind::ClassExpression => {
            let p_ = Node::cast::<ClassExpression>(node);
            visit_class::<F>(
                if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_class_data },
                f,
            );
        }
        NodeKind::UnaryExpression => {
            visit_slot::<Expression, F>(&raw mut (*Node::cast::<UnaryExpression>(node)).argument, f);
        }
        NodeKind::UpdateExpression => {
            visit_slot::<Expression, F>(&raw mut (*Node::cast::<UpdateExpression>(node)).argument, f);
        }
        NodeKind::BinaryExpression => {
            let n = Node::cast::<BinaryExpression>(node);
            visit_slot::<Expression, F>(&raw mut (*n).left, f);
            visit_slot::<Expression, F>(&raw mut (*n).right, f);
        }
        NodeKind::LogicalExpression => {
            let n = Node::cast::<LogicalExpression>(node);
            visit_slot::<Expression, F>(&raw mut (*n).left, f);
            visit_slot::<Expression, F>(&raw mut (*n).right, f);
        }
        NodeKind::AssignmentExpression => {
            let n = Node::cast::<AssignmentExpression>(node);
            visit_slot::<Expression, F>(&raw mut (*n).left, f);
            visit_slot::<Expression, F>(&raw mut (*n).right, f);
        }
        NodeKind::MemberExpression => {
            let n = Node::cast::<MemberExpression>(node);
            visit_slot::<Expression, F>(&raw mut (*n).object, f);
            visit_slot::<Expression, F>(&raw mut (*n).property, f);
        }
        NodeKind::ConditionalExpression => {
            let n = Node::cast::<ConditionalExpression>(node);
            visit_slot::<Expression, F>(&raw mut (*n).test, f);
            visit_slot::<Expression, F>(&raw mut (*n).consequent, f);
            visit_slot::<Expression, F>(&raw mut (*n).alternate, f);
        }
        NodeKind::CallExpression => {
            let n = Node::cast::<CallExpression>(node);
            visit_slot::<Expression, F>(&raw mut (*n).callee, f);
            visit_list::<Expression, F>(&raw mut (*n).arguments, f);
        }
        NodeKind::NewExpression => {
            let n = Node::cast::<NewExpression>(node);
            visit_slot::<Expression, F>(&raw mut (*n).callee, f);
            visit_list::<Expression, F>(&raw mut (*n).arguments, f);
        }
        NodeKind::SequenceExpression => {
            visit_list::<Expression, F>(&raw mut (*Node::cast::<SequenceExpression>(node)).expressions, f);
        }
        NodeKind::YieldExpression => {
            visit_slot::<Expression, F>(&raw mut (*Node::cast::<YieldExpression>(node)).argument, f);
        }
        NodeKind::AwaitExpression => {
            visit_slot::<Expression, F>(&raw mut (*Node::cast::<AwaitExpression>(node)).argument, f);
        }
        NodeKind::TemplateLiteral => {
            // Interleave quasis and expressions in source order.
            let n = Node::cast::<TemplateLiteral>(node);
            let mut i: usize = 0;
            while i < VectorTemplateElement::size(&raw const (*n).quasis) {
                visit_slot::<TemplateElement, F>(VectorTemplateElement::index(&raw mut (*n).quasis, i), f);
                if i < VectorExpressionPtrAllocator::size(&raw const (*n).expressions) {
                    visit_slot::<Expression, F>(VectorExpressionPtrAllocator::index(&raw mut (*n).expressions, i), f);
                }
                i += 1;
            }
        }
        NodeKind::TaggedTemplateExpression => {
            let n = Node::cast::<TaggedTemplateExpression>(node);
            visit_slot::<Expression, F>(&raw mut (*n).tag, f);
            visit_slot::<TemplateLiteral, F>(&raw mut (*n).quasi, f);
        }
        NodeKind::ImportExpression => {
            let n = Node::cast::<ImportExpression>(node);
            visit_slot::<Expression, F>(&raw mut (*n).source, f);
            visit_slot::<Expression, F>(&raw mut (*n).options, f);
        }
        NodeKind::ChainExpression => {
            visit_slot::<Expression, F>(&raw mut (*Node::cast::<ChainExpression>(node)).expression, f);
        }
        NodeKind::SpreadElement => {
            visit_slot::<Expression, F>(&raw mut (*Node::cast::<SpreadElement>(node)).argument, f);
        }
        NodeKind::ObjectPattern => {
            visit_list_node::<F>(&raw mut (*Node::cast::<ObjectPattern>(node)).properties, f);
        }
        NodeKind::ArrayPattern => {
            visit_list::<Expression, F>(&raw mut (*Node::cast::<ArrayPattern>(node)).elements, f);
        }
        NodeKind::RestElement => {
            visit_slot::<Expression, F>(&raw mut (*Node::cast::<RestElement>(node)).argument, f);
        }
        NodeKind::AssignmentPattern => {
            let n = Node::cast::<AssignmentPattern>(node);
            visit_slot::<Expression, F>(&raw mut (*n).left, f);
            visit_slot::<Expression, F>(&raw mut (*n).right, f);
        }
        NodeKind::NativeCallExpression => {
            visit_list::<Expression, F>(&raw mut (*Node::cast::<NativeCallExpression>(node)).arguments, f);
        }
        NodeKind::ClassBody => {
            visit_list_node::<F>(&raw mut (*Node::cast::<ClassBody>(node)).members, f);
        }
        NodeKind::MethodDefinition => {
            let n = Node::cast::<MethodDefinition>(node);
            visit_slot::<Expression, F>(&raw mut (*n).key, f);
            visit_slot::<FunctionExpression, F>(&raw mut (*n).value, f);
        }
        NodeKind::PropertyDefinition => {
            let n = Node::cast::<PropertyDefinition>(node);
            visit_slot::<Expression, F>(&raw mut (*n).key, f);
            visit_slot::<Expression, F>(&raw mut (*n).value, f);
        }
        NodeKind::StaticBlock => {
            visit_list::<Statement, F>(&raw mut (*Node::cast::<StaticBlock>(node)).body, f);
        }
    }
}

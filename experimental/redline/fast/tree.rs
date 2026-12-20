// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/tree.cc, experimental/redline/fast/tree.h

use crate::experimental::fuzztests::modules_fuzztest::Destroy;
use crate::experimental::redline::commands::selftest_selection;
use crate::experimental::redline::core_::builder::Call_2;
use crate::experimental::redline::fast::arena::{Arena, ArenaMakeClosure, ToFn, ToFn_3};
use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrayPattern, ArrowFunctionExpression, AssignmentExpression, AssignmentPattern, AwaitExpression,
    BigIntLiteral, BinaryExpression, BlockStatement, BooleanLiteral, BreakStatement, CallExpression, CatchClause,
    ChainExpression, ClassBody, ClassDeclaration, ClassExpression, ConditionalExpression, Construct, ContinueStatement,
    DebuggerStatement, DoWhileStatement, EmptyStatement, ExpressionStatement, ForInStatement, ForOfStatement,
    ForStatement, FunctionDeclaration, FunctionExpression, Identifier, IfStatement, ImportExpression, LabeledStatement,
    LogicalExpression, MemberExpression, MetaProperty, MethodDefinition, NativeCallExpression, New, NewExpression,
    New_2, Node, NodeKind, NullLiteral, NumericLiteral, ObjectExpression, ObjectPattern, PrivateIdentifier, Program,
    Property, PropertyDefinition, RegExpLiteral, RestElement, ReturnStatement, SequenceExpression, SpreadElement,
    StaticBlock, StringLiteral, Super, SwitchCase, SwitchStatement, TaggedTemplateExpression, TemplateElement,
    TemplateLiteral, ThisExpression, ThrowStatement, TryStatement, UnaryExpression, UpdateExpression,
    VariableDeclaration, VariableDeclarator, WhileStatement, WithStatement, YieldExpression, walk,
};
use crate::experimental::redline::fast::ast_visit::for_each_child_slot;
use crate::lib::memory::{UniquePtrTree, make_unique};
use crate::lib::string::CharTraitsI8;
use crate::lib::string_view::basic_string_view;

/// Owns one program: its arena, the original source text (if any), the root
/// Program node and the node id counter.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tree {
    pub arena: Arena,
    pub root: *mut Program,
    pub source: basic_string_view<i8, CharTraitsI8>,
    pub next_id: u32,
}

impl Tree {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Arena::destroy(&raw mut (*this).arena); }
}

impl Destroy<(), (), (), 0, 0, 0> for Tree {
    #[inline(always)]
    unsafe fn destroy(this: *mut Self) { Tree::destroy(this) }
}

impl Tree {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            arena: Arena::new(),
            root: std::ptr::null_mut::<Program>(),
            source: basic_string_view::<i8, CharTraitsI8>::new(),
            next_id: 0,
        }
    }

    #[inline]
    pub unsafe fn root(this: *const Self) -> *mut Program { (*this).root }

    #[inline]
    pub unsafe fn set_root(this: *mut Self, root: *mut Program) { (*this).root = root; }

    /// Allocates a node with a fresh id.
    #[inline]
    pub unsafe fn make_2<T: Copy>(this: *mut Self, start: i32, end: i32) -> *mut T
    where
        T: New_2,
        ArenaMakeClosure<T>: ToFn,
    {
        let node = Arena::make_2::<T>(&raw mut (*this).arena);
        let v = (*this).next_id;
        (*this).next_id = v.wrapping_add(1);
        (*(node as *mut Node)).id = v;
        (*(node as *mut Node)).start = start;
        (*(node as *mut Node)).end = end;
        node
    }

    #[inline]
    pub unsafe fn make<T: Copy>(this: *mut Self, start: i32, end: i32) -> *mut T
    where
        T: New,
    {
        let node = Arena::make_3::<T>(&raw mut (*this).arena);
        let v = (*this).next_id;
        (*this).next_id = v.wrapping_add(1);
        (*(node as *mut Node)).id = v;
        (*(node as *mut Node)).start = start;
        (*(node as *mut Node)).end = end;
        node
    }

    #[inline]
    pub unsafe fn make_3<T: Copy>(this: *mut Self, start: i32, end: i32) -> *mut T
    where
        T: Construct,
        ArenaMakeClosure<T>: ToFn_3,
    {
        let node = Arena::make_4::<T>(&raw mut (*this).arena);
        let v = (*this).next_id;
        (*this).next_id = v.wrapping_add(1);
        (*(node as *mut Node)).id = v;
        (*(node as *mut Node)).start = start;
        (*(node as *mut Node)).end = end;
        node
    }

    #[inline]
    pub unsafe fn clone_node<T: Copy>(this: *mut Self, node: *const T) -> *mut T {
        Self::clone(this, node as *const Node) as *mut T
    }

    /// The source this tree was parsed from (empty for generated programs).
    #[inline]
    pub unsafe fn source(this: *const Self) -> basic_string_view<i8, CharTraitsI8> { (*this).source }

    #[inline]
    pub unsafe fn set_source(this: *mut Self, source: basic_string_view<i8, CharTraitsI8>) {
        (*this).source = Arena::copy_string(&raw mut (*this).arena, source);
    }

    /// Copies `text` into the arena (for names and raw literal text).
    #[inline]
    pub unsafe fn intern(
        this: *mut Self,
        text: basic_string_view<i8, CharTraitsI8>,
    ) -> basic_string_view<i8, CharTraitsI8> {
        Arena::copy_string(&raw mut (*this).arena, text)
    }

    /// Number of ids handed out so far (upper bound for ids in the tree).
    #[inline]
    pub unsafe fn id_limit(this: *const Self) -> u32 { (*this).next_id }

    /// Deep-copies `node` (from this or any other tree) into this tree. All
    /// nodes get fresh ids; string views are re-interned here.
    #[inline]
    pub unsafe fn clone(this: *mut Self, node: *const Node) -> *mut Node {
        Self::clone_impl(this, node, /* keep_ids= */ false)
    }
}

/// Shallow copy of one node into `arena` (children still point into the
/// source tree; the caller re-clones them).
pub unsafe fn copy_shallow(arena: *mut Arena, node: *const Node) -> *mut Node {
    match (*node).kind {
        NodeKind::ExpressionStatement => {
            Arena::make::<ExpressionStatement>(arena, Node::cast_const::<ExpressionStatement>(node)) as *mut Node
        }
        NodeKind::BlockStatement => {
            Arena::make_5::<BlockStatement>(arena, Node::cast_const::<BlockStatement>(node)) as *mut Node
        }
        NodeKind::EmptyStatement => {
            Arena::make::<EmptyStatement>(arena, Node::cast_const::<EmptyStatement>(node)) as *mut Node
        }
        NodeKind::DebuggerStatement => {
            Arena::make::<DebuggerStatement>(arena, Node::cast_const::<DebuggerStatement>(node)) as *mut Node
        }
        NodeKind::WithStatement => {
            Arena::make::<WithStatement>(arena, Node::cast_const::<WithStatement>(node)) as *mut Node
        }
        NodeKind::ReturnStatement => {
            Arena::make::<ReturnStatement>(arena, Node::cast_const::<ReturnStatement>(node)) as *mut Node
        }
        NodeKind::LabeledStatement => {
            Arena::make::<LabeledStatement>(arena, Node::cast_const::<LabeledStatement>(node)) as *mut Node
        }
        NodeKind::BreakStatement => {
            Arena::make::<BreakStatement>(arena, Node::cast_const::<BreakStatement>(node)) as *mut Node
        }
        NodeKind::ContinueStatement => {
            Arena::make::<ContinueStatement>(arena, Node::cast_const::<ContinueStatement>(node)) as *mut Node
        }
        NodeKind::IfStatement => Arena::make::<IfStatement>(arena, Node::cast_const::<IfStatement>(node)) as *mut Node,
        NodeKind::SwitchStatement => {
            Arena::make_5::<SwitchStatement>(arena, Node::cast_const::<SwitchStatement>(node)) as *mut Node
        }
        NodeKind::ThrowStatement => {
            Arena::make::<ThrowStatement>(arena, Node::cast_const::<ThrowStatement>(node)) as *mut Node
        }
        NodeKind::TryStatement => {
            Arena::make::<TryStatement>(arena, Node::cast_const::<TryStatement>(node)) as *mut Node
        }
        NodeKind::WhileStatement => {
            Arena::make::<WhileStatement>(arena, Node::cast_const::<WhileStatement>(node)) as *mut Node
        }
        NodeKind::DoWhileStatement => {
            Arena::make::<DoWhileStatement>(arena, Node::cast_const::<DoWhileStatement>(node)) as *mut Node
        }
        NodeKind::ForStatement => {
            Arena::make::<ForStatement>(arena, Node::cast_const::<ForStatement>(node)) as *mut Node
        }
        NodeKind::ForInStatement => {
            Arena::make::<ForInStatement>(arena, Node::cast_const::<ForInStatement>(node)) as *mut Node
        }
        NodeKind::ForOfStatement => {
            Arena::make::<ForOfStatement>(arena, Node::cast_const::<ForOfStatement>(node)) as *mut Node
        }
        NodeKind::FunctionDeclaration => {
            Arena::make_5::<FunctionDeclaration>(arena, Node::cast_const::<FunctionDeclaration>(node)) as *mut Node
        }
        NodeKind::VariableDeclaration => {
            Arena::make_5::<VariableDeclaration>(arena, Node::cast_const::<VariableDeclaration>(node)) as *mut Node
        }
        NodeKind::ClassDeclaration => {
            Arena::make::<ClassDeclaration>(arena, Node::cast_const::<ClassDeclaration>(node)) as *mut Node
        }
        NodeKind::Identifier => Arena::make::<Identifier>(arena, Node::cast_const::<Identifier>(node)) as *mut Node,
        NodeKind::PrivateIdentifier => {
            Arena::make::<PrivateIdentifier>(arena, Node::cast_const::<PrivateIdentifier>(node)) as *mut Node
        }
        NodeKind::NullLiteral => Arena::make::<NullLiteral>(arena, Node::cast_const::<NullLiteral>(node)) as *mut Node,
        NodeKind::BooleanLiteral => {
            Arena::make::<BooleanLiteral>(arena, Node::cast_const::<BooleanLiteral>(node)) as *mut Node
        }
        NodeKind::NumericLiteral => {
            Arena::make::<NumericLiteral>(arena, Node::cast_const::<NumericLiteral>(node)) as *mut Node
        }
        NodeKind::BigIntLiteral => {
            Arena::make::<BigIntLiteral>(arena, Node::cast_const::<BigIntLiteral>(node)) as *mut Node
        }
        NodeKind::StringLiteral => {
            Arena::make_5::<StringLiteral>(arena, Node::cast_const::<StringLiteral>(node)) as *mut Node
        }
        NodeKind::RegExpLiteral => {
            Arena::make::<RegExpLiteral>(arena, Node::cast_const::<RegExpLiteral>(node)) as *mut Node
        }
        NodeKind::ThisExpression => {
            Arena::make::<ThisExpression>(arena, Node::cast_const::<ThisExpression>(node)) as *mut Node
        }
        NodeKind::Super => Arena::make::<Super>(arena, Node::cast_const::<Super>(node)) as *mut Node,
        NodeKind::ArrayExpression => {
            Arena::make_5::<ArrayExpression>(arena, Node::cast_const::<ArrayExpression>(node)) as *mut Node
        }
        NodeKind::ObjectExpression => {
            Arena::make_5::<ObjectExpression>(arena, Node::cast_const::<ObjectExpression>(node)) as *mut Node
        }
        NodeKind::FunctionExpression => {
            Arena::make_5::<FunctionExpression>(arena, Node::cast_const::<FunctionExpression>(node)) as *mut Node
        }
        NodeKind::ArrowFunctionExpression => {
            Arena::make_5::<ArrowFunctionExpression>(arena, Node::cast_const::<ArrowFunctionExpression>(node))
                as *mut Node
        }
        NodeKind::ClassExpression => {
            Arena::make::<ClassExpression>(arena, Node::cast_const::<ClassExpression>(node)) as *mut Node
        }
        NodeKind::UnaryExpression => {
            Arena::make::<UnaryExpression>(arena, Node::cast_const::<UnaryExpression>(node)) as *mut Node
        }
        NodeKind::UpdateExpression => {
            Arena::make::<UpdateExpression>(arena, Node::cast_const::<UpdateExpression>(node)) as *mut Node
        }
        NodeKind::BinaryExpression => {
            Arena::make::<BinaryExpression>(arena, Node::cast_const::<BinaryExpression>(node)) as *mut Node
        }
        NodeKind::LogicalExpression => {
            Arena::make::<LogicalExpression>(arena, Node::cast_const::<LogicalExpression>(node)) as *mut Node
        }
        NodeKind::AssignmentExpression => {
            Arena::make::<AssignmentExpression>(arena, Node::cast_const::<AssignmentExpression>(node)) as *mut Node
        }
        NodeKind::MemberExpression => {
            Arena::make::<MemberExpression>(arena, Node::cast_const::<MemberExpression>(node)) as *mut Node
        }
        NodeKind::ConditionalExpression => {
            Arena::make::<ConditionalExpression>(arena, Node::cast_const::<ConditionalExpression>(node)) as *mut Node
        }
        NodeKind::CallExpression => {
            Arena::make_5::<CallExpression>(arena, Node::cast_const::<CallExpression>(node)) as *mut Node
        }
        NodeKind::NewExpression => {
            Arena::make_5::<NewExpression>(arena, Node::cast_const::<NewExpression>(node)) as *mut Node
        }
        NodeKind::SequenceExpression => {
            Arena::make_5::<SequenceExpression>(arena, Node::cast_const::<SequenceExpression>(node)) as *mut Node
        }
        NodeKind::YieldExpression => {
            Arena::make::<YieldExpression>(arena, Node::cast_const::<YieldExpression>(node)) as *mut Node
        }
        NodeKind::AwaitExpression => {
            Arena::make::<AwaitExpression>(arena, Node::cast_const::<AwaitExpression>(node)) as *mut Node
        }
        NodeKind::TemplateLiteral => {
            Arena::make_5::<TemplateLiteral>(arena, Node::cast_const::<TemplateLiteral>(node)) as *mut Node
        }
        NodeKind::TaggedTemplateExpression => {
            Arena::make::<TaggedTemplateExpression>(arena, Node::cast_const::<TaggedTemplateExpression>(node))
                as *mut Node
        }
        NodeKind::MetaProperty => {
            Arena::make::<MetaProperty>(arena, Node::cast_const::<MetaProperty>(node)) as *mut Node
        }
        NodeKind::ImportExpression => {
            Arena::make::<ImportExpression>(arena, Node::cast_const::<ImportExpression>(node)) as *mut Node
        }
        NodeKind::ChainExpression => {
            Arena::make::<ChainExpression>(arena, Node::cast_const::<ChainExpression>(node)) as *mut Node
        }
        NodeKind::SpreadElement => {
            Arena::make::<SpreadElement>(arena, Node::cast_const::<SpreadElement>(node)) as *mut Node
        }
        NodeKind::ObjectPattern => {
            Arena::make_5::<ObjectPattern>(arena, Node::cast_const::<ObjectPattern>(node)) as *mut Node
        }
        NodeKind::ArrayPattern => {
            Arena::make_5::<ArrayPattern>(arena, Node::cast_const::<ArrayPattern>(node)) as *mut Node
        }
        NodeKind::RestElement => Arena::make::<RestElement>(arena, Node::cast_const::<RestElement>(node)) as *mut Node,
        NodeKind::AssignmentPattern => {
            Arena::make::<AssignmentPattern>(arena, Node::cast_const::<AssignmentPattern>(node)) as *mut Node
        }
        NodeKind::NativeCallExpression => {
            Arena::make_5::<NativeCallExpression>(arena, Node::cast_const::<NativeCallExpression>(node)) as *mut Node
        }
        NodeKind::Program => Arena::make_5::<Program>(arena, Node::cast_const::<Program>(node)) as *mut Node,
        NodeKind::VariableDeclarator => {
            Arena::make::<VariableDeclarator>(arena, Node::cast_const::<VariableDeclarator>(node)) as *mut Node
        }
        NodeKind::SwitchCase => Arena::make_5::<SwitchCase>(arena, Node::cast_const::<SwitchCase>(node)) as *mut Node,
        NodeKind::CatchClause => Arena::make::<CatchClause>(arena, Node::cast_const::<CatchClause>(node)) as *mut Node,
        NodeKind::Property => Arena::make::<Property>(arena, Node::cast_const::<Property>(node)) as *mut Node,
        NodeKind::ClassBody => Arena::make_5::<ClassBody>(arena, Node::cast_const::<ClassBody>(node)) as *mut Node,
        NodeKind::MethodDefinition => {
            Arena::make::<MethodDefinition>(arena, Node::cast_const::<MethodDefinition>(node)) as *mut Node
        }
        NodeKind::PropertyDefinition => {
            Arena::make::<PropertyDefinition>(arena, Node::cast_const::<PropertyDefinition>(node)) as *mut Node
        }
        NodeKind::StaticBlock => {
            Arena::make_5::<StaticBlock>(arena, Node::cast_const::<StaticBlock>(node)) as *mut Node
        }
        NodeKind::TemplateElement => {
            Arena::make_5::<TemplateElement>(arena, Node::cast_const::<TemplateElement>(node)) as *mut Node
        }
    }
}

impl Tree {
    pub unsafe fn clone_impl(this: *mut Self, node: *const Node, mut keep_ids: bool) -> *mut Node {
        if node.is_null() {
            return std::ptr::null_mut::<Node>();
        }
        let copy = copy_shallow(&raw mut (*this).arena, node);
        (*copy).id = if keep_ids {
            (*node).id
        } else {
            let v = (*this).next_id;
            (*this).next_id = v.wrapping_add(1);
            v
        };
        // Re-intern string views that may point into another tree's arena.
        match (*copy).kind {
            NodeKind::Identifier => {
                let n = Node::cast::<Identifier>(copy);
                (*n).name = Self::intern(this, (*n).name);
            }
            NodeKind::PrivateIdentifier => {
                let n = Node::cast::<PrivateIdentifier>(copy);
                (*n).name = Self::intern(this, (*n).name);
            }
            NodeKind::NumericLiteral => {
                let n = Node::cast::<NumericLiteral>(copy);
                (*n).raw = Self::intern(this, (*n).raw);
            }
            NodeKind::BigIntLiteral => {
                let n = Node::cast::<BigIntLiteral>(copy);
                (*n).raw = Self::intern(this, (*n).raw);
            }
            NodeKind::StringLiteral => {
                let n = Node::cast::<StringLiteral>(copy);
                (*n).raw = Self::intern(this, (*n).raw);
            }
            NodeKind::RegExpLiteral => {
                let n = Node::cast::<RegExpLiteral>(copy);
                (*n).pattern = Self::intern(this, (*n).pattern);
                (*n).regexp_flags = Self::intern(this, (*n).regexp_flags);
            }
            NodeKind::TemplateElement => {
                let n = Node::cast::<TemplateElement>(copy);
                (*n).raw = Self::intern(this, (*n).raw);
            }
            NodeKind::NativeCallExpression => {
                let n = Node::cast::<NativeCallExpression>(copy);
                (*n).name = Self::intern(this, (*n).name);
            }
            NodeKind::ExpressionStatement => {
                let n = Node::cast::<ExpressionStatement>(copy);
                (*n).directive = Self::intern(this, (*n).directive);
            }
            _ => {}
        }
        for_each_child_slot::<CloneImplClosure>(
            copy,
            &mut CloneImplClosure { this_: this, keep_ids: &raw mut keep_ids },
        );
        copy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CloneImplClosure {
    pub this_: *mut Tree,
    pub keep_ids: *mut bool,
}

impl CloneImplClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            *slot = Tree::clone_impl((*this).this_, *slot, *(*this).keep_ids);
        }
    }
}

impl Call_2 for CloneImplClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, slot: *mut *mut Node) { CloneImplClosure::call(this, slot) }
}

impl Tree {
    /// Deep copy of the whole tree. Node ids are preserved, so ids seen in one
    /// view of a program remain valid in the next mutation step, and new nodes
    /// get ids above `id_limit()`. The copy has no source text (strings are
    /// re-interned into the copy's arena).
    pub unsafe fn copy(this: *const Self) -> UniquePtrTree {
        // The source text is not copied: the clone re-interns every string it
        // needs, and node positions are only compared with each other (and
        // renumbered before every scope analysis). The parser is the only reader
        // of source(), on the tree it builds.
        let mut tree = make_unique::<Self>(Self::new());
        let _tree = rt::guard(&raw mut tree);
        if !(*this).root.is_null() {
            Self::set_root(
                tree.arrow(),
                Self::clone_impl(tree.arrow(), (*this).root as *const Node, /* keep_ids= */ true) as *mut Program,
            );
        }
        (*tree.arrow()).next_id = (*this).next_id;
        core::mem::forget(_tree);
        tree
    }

    /// Finds the node with the given id (linear walk), or nullptr.
    pub unsafe fn find_node(this: *const Self, mut id: u32) -> *mut Node {
        let mut found: *mut Node = std::ptr::null_mut::<Node>();
        walk::<FindNodeClosure, FindNodeClosure>(
            (*this).root as *mut Node,
            &mut FindNodeClosure { found: &raw mut found, id: &raw mut id },
        );
        found
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FindNodeClosure {
    pub found: *mut *mut Node,
    pub id: *mut u32,
}

impl FindNodeClosure {
    #[inline]
    pub unsafe fn call(this: *const Self, node: *mut Node) -> bool {
        if !(*(*this).found).is_null() {
            return false;
        }
        if (*node).id == *(*this).id {
            *(*this).found = node;
            return false;
        }
        true
    }
}

impl selftest_selection::Call_2 for FindNodeClosure {
    #[inline(always)]
    unsafe fn call(this: *const Self, node: *mut Node) -> bool { FindNodeClosure::call(this, node) }
}

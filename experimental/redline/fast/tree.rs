// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/tree.cc, experimental/redline/fast/tree.h

use crate::experimental::redline::fast::arena;
use crate::experimental::redline::fast::arena::{Arena, New, New_2};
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
use crate::include::v8_maybe::Destroy;
use crate::lib::memory::{default_delete, make_unique, unique_ptr};
use crate::lib::string_view::string_view;

/// Owns one program: its arena, the original source text (if any), the root
/// Program node and the node id counter.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tree {
    pub arena: Arena,
    pub root: *mut Program,
    pub source: string_view,
    pub next_id: u32,
}

impl Tree {
    #[inline]
    pub unsafe fn destroy(this: *mut Self) { Arena::destroy(&raw mut (*this).arena); }
}

rt::forward!(Tree as Destroy<(), (), (), 0, 0, 0>: destroy(this: *mut Self) = Self::destroy);

impl Tree {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { arena: Arena::new(), root: std::ptr::null_mut::<Program>(), source: string_view::new(), next_id: 0 }
    }

    #[inline]
    pub unsafe fn root(this: *const Self) -> *mut Program { (*this).root }

    #[inline]
    pub unsafe fn set_root(this: *mut Self, root: *mut Program) { (*this).root = root; }

    /// Allocates a node with a fresh id.
    #[inline]
    pub unsafe fn make_2<T: Copy>(this: *mut Self, start: i32, end: i32) -> *mut T
    where
        T: New_2 + arena::Destroy,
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
    pub unsafe fn make<T: Copy>(this: *mut Self, start: i32, end: i32) -> *mut T
    where
        T: New,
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
    pub unsafe fn clone_node<T: Copy>(this: *mut Self, node: *const T) -> *mut T {
        Self::clone(this, node as *const Node) as *mut T
    }

    /// The source this tree was parsed from (empty for generated programs).
    #[inline]
    pub unsafe fn source(this: *const Self) -> string_view { (*this).source }

    #[inline]
    pub unsafe fn set_source(this: *mut Self, source: string_view) {
        (*this).source = Arena::copy_string(&raw mut (*this).arena, source);
    }

    /// Copies `text` into the arena (for names and raw literal text).
    #[inline]
    pub unsafe fn intern(this: *mut Self, text: string_view) -> string_view {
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
            Arena::make::<ExpressionStatement>(arena, Node::cast::<ExpressionStatement>(node)) as *mut Node
        }
        NodeKind::BlockStatement => {
            Arena::make_4::<BlockStatement>(arena, Node::cast::<BlockStatement>(node)) as *mut Node
        }
        NodeKind::EmptyStatement => {
            Arena::make::<EmptyStatement>(arena, Node::cast::<EmptyStatement>(node)) as *mut Node
        }
        NodeKind::DebuggerStatement => {
            Arena::make::<DebuggerStatement>(arena, Node::cast::<DebuggerStatement>(node)) as *mut Node
        }
        NodeKind::WithStatement => Arena::make::<WithStatement>(arena, Node::cast::<WithStatement>(node)) as *mut Node,
        NodeKind::ReturnStatement => {
            Arena::make::<ReturnStatement>(arena, Node::cast::<ReturnStatement>(node)) as *mut Node
        }
        NodeKind::LabeledStatement => {
            Arena::make::<LabeledStatement>(arena, Node::cast::<LabeledStatement>(node)) as *mut Node
        }
        NodeKind::BreakStatement => {
            Arena::make::<BreakStatement>(arena, Node::cast::<BreakStatement>(node)) as *mut Node
        }
        NodeKind::ContinueStatement => {
            Arena::make::<ContinueStatement>(arena, Node::cast::<ContinueStatement>(node)) as *mut Node
        }
        NodeKind::IfStatement => Arena::make::<IfStatement>(arena, Node::cast::<IfStatement>(node)) as *mut Node,
        NodeKind::SwitchStatement => {
            Arena::make_4::<SwitchStatement>(arena, Node::cast::<SwitchStatement>(node)) as *mut Node
        }
        NodeKind::ThrowStatement => {
            Arena::make::<ThrowStatement>(arena, Node::cast::<ThrowStatement>(node)) as *mut Node
        }
        NodeKind::TryStatement => Arena::make::<TryStatement>(arena, Node::cast::<TryStatement>(node)) as *mut Node,
        NodeKind::WhileStatement => {
            Arena::make::<WhileStatement>(arena, Node::cast::<WhileStatement>(node)) as *mut Node
        }
        NodeKind::DoWhileStatement => {
            Arena::make::<DoWhileStatement>(arena, Node::cast::<DoWhileStatement>(node)) as *mut Node
        }
        NodeKind::ForStatement => Arena::make::<ForStatement>(arena, Node::cast::<ForStatement>(node)) as *mut Node,
        NodeKind::ForInStatement => {
            Arena::make::<ForInStatement>(arena, Node::cast::<ForInStatement>(node)) as *mut Node
        }
        NodeKind::ForOfStatement => {
            Arena::make::<ForOfStatement>(arena, Node::cast::<ForOfStatement>(node)) as *mut Node
        }
        NodeKind::FunctionDeclaration => {
            Arena::make_4::<FunctionDeclaration>(arena, Node::cast::<FunctionDeclaration>(node)) as *mut Node
        }
        NodeKind::VariableDeclaration => {
            Arena::make_4::<VariableDeclaration>(arena, Node::cast::<VariableDeclaration>(node)) as *mut Node
        }
        NodeKind::ClassDeclaration => {
            Arena::make::<ClassDeclaration>(arena, Node::cast::<ClassDeclaration>(node)) as *mut Node
        }
        NodeKind::Identifier => Arena::make::<Identifier>(arena, Node::cast::<Identifier>(node)) as *mut Node,
        NodeKind::PrivateIdentifier => {
            Arena::make::<PrivateIdentifier>(arena, Node::cast::<PrivateIdentifier>(node)) as *mut Node
        }
        NodeKind::NullLiteral => Arena::make::<NullLiteral>(arena, Node::cast::<NullLiteral>(node)) as *mut Node,
        NodeKind::BooleanLiteral => {
            Arena::make::<BooleanLiteral>(arena, Node::cast::<BooleanLiteral>(node)) as *mut Node
        }
        NodeKind::NumericLiteral => {
            Arena::make::<NumericLiteral>(arena, Node::cast::<NumericLiteral>(node)) as *mut Node
        }
        NodeKind::BigIntLiteral => Arena::make::<BigIntLiteral>(arena, Node::cast::<BigIntLiteral>(node)) as *mut Node,
        NodeKind::StringLiteral => {
            Arena::make_4::<StringLiteral>(arena, Node::cast::<StringLiteral>(node)) as *mut Node
        }
        NodeKind::RegExpLiteral => Arena::make::<RegExpLiteral>(arena, Node::cast::<RegExpLiteral>(node)) as *mut Node,
        NodeKind::ThisExpression => {
            Arena::make::<ThisExpression>(arena, Node::cast::<ThisExpression>(node)) as *mut Node
        }
        NodeKind::Super => Arena::make::<Super>(arena, Node::cast::<Super>(node)) as *mut Node,
        NodeKind::ArrayExpression => {
            Arena::make_4::<ArrayExpression>(arena, Node::cast::<ArrayExpression>(node)) as *mut Node
        }
        NodeKind::ObjectExpression => {
            Arena::make_4::<ObjectExpression>(arena, Node::cast::<ObjectExpression>(node)) as *mut Node
        }
        NodeKind::FunctionExpression => {
            Arena::make_4::<FunctionExpression>(arena, Node::cast::<FunctionExpression>(node)) as *mut Node
        }
        NodeKind::ArrowFunctionExpression => {
            Arena::make_4::<ArrowFunctionExpression>(arena, Node::cast::<ArrowFunctionExpression>(node)) as *mut Node
        }
        NodeKind::ClassExpression => {
            Arena::make::<ClassExpression>(arena, Node::cast::<ClassExpression>(node)) as *mut Node
        }
        NodeKind::UnaryExpression => {
            Arena::make::<UnaryExpression>(arena, Node::cast::<UnaryExpression>(node)) as *mut Node
        }
        NodeKind::UpdateExpression => {
            Arena::make::<UpdateExpression>(arena, Node::cast::<UpdateExpression>(node)) as *mut Node
        }
        NodeKind::BinaryExpression => {
            Arena::make::<BinaryExpression>(arena, Node::cast::<BinaryExpression>(node)) as *mut Node
        }
        NodeKind::LogicalExpression => {
            Arena::make::<LogicalExpression>(arena, Node::cast::<LogicalExpression>(node)) as *mut Node
        }
        NodeKind::AssignmentExpression => {
            Arena::make::<AssignmentExpression>(arena, Node::cast::<AssignmentExpression>(node)) as *mut Node
        }
        NodeKind::MemberExpression => {
            Arena::make::<MemberExpression>(arena, Node::cast::<MemberExpression>(node)) as *mut Node
        }
        NodeKind::ConditionalExpression => {
            Arena::make::<ConditionalExpression>(arena, Node::cast::<ConditionalExpression>(node)) as *mut Node
        }
        NodeKind::CallExpression => {
            Arena::make_4::<CallExpression>(arena, Node::cast::<CallExpression>(node)) as *mut Node
        }
        NodeKind::NewExpression => {
            Arena::make_4::<NewExpression>(arena, Node::cast::<NewExpression>(node)) as *mut Node
        }
        NodeKind::SequenceExpression => {
            Arena::make_4::<SequenceExpression>(arena, Node::cast::<SequenceExpression>(node)) as *mut Node
        }
        NodeKind::YieldExpression => {
            Arena::make::<YieldExpression>(arena, Node::cast::<YieldExpression>(node)) as *mut Node
        }
        NodeKind::AwaitExpression => {
            Arena::make::<AwaitExpression>(arena, Node::cast::<AwaitExpression>(node)) as *mut Node
        }
        NodeKind::TemplateLiteral => {
            Arena::make_4::<TemplateLiteral>(arena, Node::cast::<TemplateLiteral>(node)) as *mut Node
        }
        NodeKind::TaggedTemplateExpression => {
            Arena::make::<TaggedTemplateExpression>(arena, Node::cast::<TaggedTemplateExpression>(node)) as *mut Node
        }
        NodeKind::MetaProperty => Arena::make::<MetaProperty>(arena, Node::cast::<MetaProperty>(node)) as *mut Node,
        NodeKind::ImportExpression => {
            Arena::make::<ImportExpression>(arena, Node::cast::<ImportExpression>(node)) as *mut Node
        }
        NodeKind::ChainExpression => {
            Arena::make::<ChainExpression>(arena, Node::cast::<ChainExpression>(node)) as *mut Node
        }
        NodeKind::SpreadElement => Arena::make::<SpreadElement>(arena, Node::cast::<SpreadElement>(node)) as *mut Node,
        NodeKind::ObjectPattern => {
            Arena::make_4::<ObjectPattern>(arena, Node::cast::<ObjectPattern>(node)) as *mut Node
        }
        NodeKind::ArrayPattern => Arena::make_4::<ArrayPattern>(arena, Node::cast::<ArrayPattern>(node)) as *mut Node,
        NodeKind::RestElement => Arena::make::<RestElement>(arena, Node::cast::<RestElement>(node)) as *mut Node,
        NodeKind::AssignmentPattern => {
            Arena::make::<AssignmentPattern>(arena, Node::cast::<AssignmentPattern>(node)) as *mut Node
        }
        NodeKind::NativeCallExpression => {
            Arena::make_4::<NativeCallExpression>(arena, Node::cast::<NativeCallExpression>(node)) as *mut Node
        }
        NodeKind::Program => Arena::make_4::<Program>(arena, Node::cast::<Program>(node)) as *mut Node,
        NodeKind::VariableDeclarator => {
            Arena::make::<VariableDeclarator>(arena, Node::cast::<VariableDeclarator>(node)) as *mut Node
        }
        NodeKind::SwitchCase => Arena::make_4::<SwitchCase>(arena, Node::cast::<SwitchCase>(node)) as *mut Node,
        NodeKind::CatchClause => Arena::make::<CatchClause>(arena, Node::cast::<CatchClause>(node)) as *mut Node,
        NodeKind::Property => Arena::make::<Property>(arena, Node::cast::<Property>(node)) as *mut Node,
        NodeKind::ClassBody => Arena::make_4::<ClassBody>(arena, Node::cast::<ClassBody>(node)) as *mut Node,
        NodeKind::MethodDefinition => {
            Arena::make::<MethodDefinition>(arena, Node::cast::<MethodDefinition>(node)) as *mut Node
        }
        NodeKind::PropertyDefinition => {
            Arena::make::<PropertyDefinition>(arena, Node::cast::<PropertyDefinition>(node)) as *mut Node
        }
        NodeKind::StaticBlock => Arena::make_4::<StaticBlock>(arena, Node::cast::<StaticBlock>(node)) as *mut Node,
        NodeKind::TemplateElement => {
            Arena::make_4::<TemplateElement>(arena, Node::cast::<TemplateElement>(node)) as *mut Node
        }
    }
}

impl Tree {
    pub unsafe fn clone_impl(this: *mut Self, node: *const Node, keep_ids: bool) -> *mut Node {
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
                let n = Node::cast_mut::<Identifier>(copy);
                (*n).name = Self::intern(this, (*n).name);
            }
            NodeKind::PrivateIdentifier => {
                let n = Node::cast_mut::<PrivateIdentifier>(copy);
                (*n).name = Self::intern(this, (*n).name);
            }
            NodeKind::NumericLiteral => {
                let n = Node::cast_mut::<NumericLiteral>(copy);
                (*n).raw = Self::intern(this, (*n).raw);
            }
            NodeKind::BigIntLiteral => {
                let n = Node::cast_mut::<BigIntLiteral>(copy);
                (*n).raw = Self::intern(this, (*n).raw);
            }
            NodeKind::StringLiteral => {
                let n = Node::cast_mut::<StringLiteral>(copy);
                (*n).raw = Self::intern(this, (*n).raw);
            }
            NodeKind::RegExpLiteral => {
                let n = Node::cast_mut::<RegExpLiteral>(copy);
                (*n).pattern = Self::intern(this, (*n).pattern);
                (*n).regexp_flags = Self::intern(this, (*n).regexp_flags);
            }
            NodeKind::TemplateElement => {
                let n = Node::cast_mut::<TemplateElement>(copy);
                (*n).raw = Self::intern(this, (*n).raw);
            }
            NodeKind::NativeCallExpression => {
                let n = Node::cast_mut::<NativeCallExpression>(copy);
                (*n).name = Self::intern(this, (*n).name);
            }
            NodeKind::ExpressionStatement => {
                let n = Node::cast_mut::<ExpressionStatement>(copy);
                (*n).directive = Self::intern(this, (*n).directive);
            }
            _ => {}
        }
        for_each_child_slot(copy, move |slot: *mut *mut Node| {
            if !(*slot).is_null() {
                *slot = Self::clone_impl(this, *slot, keep_ids);
            }
        });
        copy
    }

    /// Deep copy of the whole tree. Node ids are preserved, so ids seen in one
    /// view of a program remain valid in the next mutation step, and new nodes
    /// get ids above `id_limit()`. The copy has no source text (strings are
    /// re-interned into the copy's arena).
    pub unsafe fn copy(this: *const Self) -> unique_ptr<Self, default_delete<Self>> {
        // The source text is not copied: the clone re-interns every string it
        // needs, and node positions are only compared with each other (and
        // renumbered before every scope analysis). The parser is the only reader
        // of source(), on the tree it builds.
        let mut tree = make_unique::<Self, unique_ptr<Self, default_delete<Self>>>(Self::new());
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
    pub unsafe fn find_node(this: *const Self, id: u32) -> *mut Node {
        let mut found: *mut Node = std::ptr::null_mut::<Node>();
        walk((*this).root as *mut Node, {
            let found = &raw mut found;
            move |node: *mut Node| -> bool {
                if !(*found).is_null() {
                    return false;
                }
                if (*node).id == id {
                    *found = node;
                    return false;
                }
                true
            }
        });
        found
    }
}

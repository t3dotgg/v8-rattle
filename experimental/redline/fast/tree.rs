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
    NullLiteral, NumericLiteral, ObjectExpression, ObjectPattern, PrivateIdentifier, Program, Property,
    PropertyDefinition, RegExpLiteral, RestElement, ReturnStatement, SequenceExpression, SpreadElement, StaticBlock,
    StringLiteral, Super, SwitchCase, SwitchStatement, TaggedTemplateExpression, TemplateElement, TemplateLiteral,
    ThisExpression, ThrowStatement, TryStatement, UnaryExpression, UpdateExpression, VariableDeclaration,
    VariableDeclarator, WhileStatement, WithStatement, YieldExpression, fast_Walk_Node_ptr_Lambda_ref_752_dbb6d,
    node_kind,
};
use crate::experimental::redline::fast::ast_visit::fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_af14f;
use crate::lib::__memory::unique_ptr::{make_unique_T_712, unique_ptr_Tree};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::string_view::basic_string_view;

/// Shallow copy of one node into `arena` (children still point into the
/// source tree; the caller re-clones them).
pub unsafe fn CopyShallow(arena: *mut Arena, node: *const Node) -> *mut Node {
    match (*node).kind {
        node_kind::kExpressionStatement => {
            return Arena::New::<ExpressionStatement>(arena, Node::Cast_const::<ExpressionStatement>(node)) as *mut Node;
        }
        node_kind::kBlockStatement => {
            return Arena::New_BlockStatement_1de5(arena, Node::Cast_const::<BlockStatement>(node)) as *mut Node;
        }
        node_kind::kEmptyStatement => {
            return Arena::New::<EmptyStatement>(arena, Node::Cast_const::<EmptyStatement>(node)) as *mut Node;
        }
        node_kind::kDebuggerStatement => {
            return Arena::New::<DebuggerStatement>(arena, Node::Cast_const::<DebuggerStatement>(node)) as *mut Node;
        }
        node_kind::kWithStatement => {
            return Arena::New::<WithStatement>(arena, Node::Cast_const::<WithStatement>(node)) as *mut Node;
        }
        node_kind::kReturnStatement => {
            return Arena::New::<ReturnStatement>(arena, Node::Cast_const::<ReturnStatement>(node)) as *mut Node;
        }
        node_kind::kLabeledStatement => {
            return Arena::New::<LabeledStatement>(arena, Node::Cast_const::<LabeledStatement>(node)) as *mut Node;
        }
        node_kind::kBreakStatement => {
            return Arena::New::<BreakStatement>(arena, Node::Cast_const::<BreakStatement>(node)) as *mut Node;
        }
        node_kind::kContinueStatement => {
            return Arena::New::<ContinueStatement>(arena, Node::Cast_const::<ContinueStatement>(node)) as *mut Node;
        }
        node_kind::kIfStatement => {
            return Arena::New::<IfStatement>(arena, Node::Cast_const::<IfStatement>(node)) as *mut Node;
        }
        node_kind::kSwitchStatement => {
            return Arena::New_SwitchStatement_5529(arena, Node::Cast_const::<SwitchStatement>(node)) as *mut Node;
        }
        node_kind::kThrowStatement => {
            return Arena::New::<ThrowStatement>(arena, Node::Cast_const::<ThrowStatement>(node)) as *mut Node;
        }
        node_kind::kTryStatement => {
            return Arena::New::<TryStatement>(arena, Node::Cast_const::<TryStatement>(node)) as *mut Node;
        }
        node_kind::kWhileStatement => {
            return Arena::New::<WhileStatement>(arena, Node::Cast_const::<WhileStatement>(node)) as *mut Node;
        }
        node_kind::kDoWhileStatement => {
            return Arena::New::<DoWhileStatement>(arena, Node::Cast_const::<DoWhileStatement>(node)) as *mut Node;
        }
        node_kind::kForStatement => {
            return Arena::New::<ForStatement>(arena, Node::Cast_const::<ForStatement>(node)) as *mut Node;
        }
        node_kind::kForInStatement => {
            return Arena::New::<ForInStatement>(arena, Node::Cast_const::<ForInStatement>(node)) as *mut Node;
        }
        node_kind::kForOfStatement => {
            return Arena::New::<ForOfStatement>(arena, Node::Cast_const::<ForOfStatement>(node)) as *mut Node;
        }
        node_kind::kFunctionDeclaration => {
            return Arena::New_5831(arena, Node::Cast_const::<FunctionDeclaration>(node)) as *mut Node;
        }
        node_kind::kVariableDeclaration => {
            return Arena::New_d09e(arena, Node::Cast_const::<VariableDeclaration>(node)) as *mut Node;
        }
        node_kind::kClassDeclaration => {
            return Arena::New::<ClassDeclaration>(arena, Node::Cast_const::<ClassDeclaration>(node)) as *mut Node;
        }
        node_kind::kIdentifier => {
            return Arena::New::<Identifier>(arena, Node::Cast_const::<Identifier>(node)) as *mut Node;
        }
        node_kind::kPrivateIdentifier => {
            return Arena::New::<PrivateIdentifier>(arena, Node::Cast_const::<PrivateIdentifier>(node)) as *mut Node;
        }
        node_kind::kNullLiteral => {
            return Arena::New::<NullLiteral>(arena, Node::Cast_const::<NullLiteral>(node)) as *mut Node;
        }
        node_kind::kBooleanLiteral => {
            return Arena::New::<BooleanLiteral>(arena, Node::Cast_const::<BooleanLiteral>(node)) as *mut Node;
        }
        node_kind::kNumericLiteral => {
            return Arena::New::<NumericLiteral>(arena, Node::Cast_const::<NumericLiteral>(node)) as *mut Node;
        }
        node_kind::kBigIntLiteral => {
            return Arena::New::<BigIntLiteral>(arena, Node::Cast_const::<BigIntLiteral>(node)) as *mut Node;
        }
        node_kind::kStringLiteral => {
            return Arena::New_StringLiteral_StringLiteral_ref(arena, Node::Cast_const::<StringLiteral>(node))
                as *mut Node;
        }
        node_kind::kRegExpLiteral => {
            return Arena::New::<RegExpLiteral>(arena, Node::Cast_const::<RegExpLiteral>(node)) as *mut Node;
        }
        node_kind::kThisExpression => {
            return Arena::New::<ThisExpression>(arena, Node::Cast_const::<ThisExpression>(node)) as *mut Node;
        }
        node_kind::kSuper => return Arena::New::<Super>(arena, Node::Cast_const::<Super>(node)) as *mut Node,
        node_kind::kArrayExpression => {
            return Arena::New_ArrayExpression_405f(arena, Node::Cast_const::<ArrayExpression>(node)) as *mut Node;
        }
        node_kind::kObjectExpression => {
            return Arena::New_ObjectExpression_d185(arena, Node::Cast_const::<ObjectExpression>(node)) as *mut Node;
        }
        node_kind::kFunctionExpression => {
            return Arena::New_5d2f(arena, Node::Cast_const::<FunctionExpression>(node)) as *mut Node;
        }
        node_kind::kArrowFunctionExpression => {
            return Arena::New_b6d2(arena, Node::Cast_const::<ArrowFunctionExpression>(node)) as *mut Node;
        }
        node_kind::kClassExpression => {
            return Arena::New::<ClassExpression>(arena, Node::Cast_const::<ClassExpression>(node)) as *mut Node;
        }
        node_kind::kUnaryExpression => {
            return Arena::New::<UnaryExpression>(arena, Node::Cast_const::<UnaryExpression>(node)) as *mut Node;
        }
        node_kind::kUpdateExpression => {
            return Arena::New::<UpdateExpression>(arena, Node::Cast_const::<UpdateExpression>(node)) as *mut Node;
        }
        node_kind::kBinaryExpression => {
            return Arena::New::<BinaryExpression>(arena, Node::Cast_const::<BinaryExpression>(node)) as *mut Node;
        }
        node_kind::kLogicalExpression => {
            return Arena::New::<LogicalExpression>(arena, Node::Cast_const::<LogicalExpression>(node)) as *mut Node;
        }
        node_kind::kAssignmentExpression => {
            return Arena::New::<AssignmentExpression>(arena, Node::Cast_const::<AssignmentExpression>(node))
                as *mut Node;
        }
        node_kind::kMemberExpression => {
            return Arena::New::<MemberExpression>(arena, Node::Cast_const::<MemberExpression>(node)) as *mut Node;
        }
        node_kind::kConditionalExpression => {
            return Arena::New::<ConditionalExpression>(arena, Node::Cast_const::<ConditionalExpression>(node))
                as *mut Node;
        }
        node_kind::kCallExpression => {
            return Arena::New_CallExpression_ff1c(arena, Node::Cast_const::<CallExpression>(node)) as *mut Node;
        }
        node_kind::kNewExpression => {
            return Arena::New_NewExpression_NewExpression_ref(arena, Node::Cast_const::<NewExpression>(node))
                as *mut Node;
        }
        node_kind::kSequenceExpression => {
            return Arena::New_c9bb(arena, Node::Cast_const::<SequenceExpression>(node)) as *mut Node;
        }
        node_kind::kYieldExpression => {
            return Arena::New::<YieldExpression>(arena, Node::Cast_const::<YieldExpression>(node)) as *mut Node;
        }
        node_kind::kAwaitExpression => {
            return Arena::New::<AwaitExpression>(arena, Node::Cast_const::<AwaitExpression>(node)) as *mut Node;
        }
        node_kind::kTemplateLiteral => {
            return Arena::New_TemplateLiteral_2785(arena, Node::Cast_const::<TemplateLiteral>(node)) as *mut Node;
        }
        node_kind::kTaggedTemplateExpression => {
            return Arena::New::<TaggedTemplateExpression>(arena, Node::Cast_const::<TaggedTemplateExpression>(node))
                as *mut Node;
        }
        node_kind::kMetaProperty => {
            return Arena::New::<MetaProperty>(arena, Node::Cast_const::<MetaProperty>(node)) as *mut Node;
        }
        node_kind::kImportExpression => {
            return Arena::New::<ImportExpression>(arena, Node::Cast_const::<ImportExpression>(node)) as *mut Node;
        }
        node_kind::kChainExpression => {
            return Arena::New::<ChainExpression>(arena, Node::Cast_const::<ChainExpression>(node)) as *mut Node;
        }
        node_kind::kSpreadElement => {
            return Arena::New::<SpreadElement>(arena, Node::Cast_const::<SpreadElement>(node)) as *mut Node;
        }
        node_kind::kObjectPattern => {
            return Arena::New_ObjectPattern_ObjectPattern_ref(arena, Node::Cast_const::<ObjectPattern>(node))
                as *mut Node;
        }
        node_kind::kArrayPattern => {
            return Arena::New_ArrayPattern_ArrayPattern_ref(arena, Node::Cast_const::<ArrayPattern>(node)) as *mut Node;
        }
        node_kind::kRestElement => {
            return Arena::New::<RestElement>(arena, Node::Cast_const::<RestElement>(node)) as *mut Node;
        }
        node_kind::kAssignmentPattern => {
            return Arena::New::<AssignmentPattern>(arena, Node::Cast_const::<AssignmentPattern>(node)) as *mut Node;
        }
        node_kind::kNativeCallExpression => {
            return Arena::New_f36a(arena, Node::Cast_const::<NativeCallExpression>(node)) as *mut Node;
        }
        node_kind::kProgram => {
            return Arena::New_Program_Program_ref(arena, Node::Cast_const::<Program>(node)) as *mut Node;
        }
        node_kind::kVariableDeclarator => {
            return Arena::New::<VariableDeclarator>(arena, Node::Cast_const::<VariableDeclarator>(node)) as *mut Node;
        }
        node_kind::kSwitchCase => {
            return Arena::New_SwitchCase_SwitchCase_ref(arena, Node::Cast_const::<SwitchCase>(node)) as *mut Node;
        }
        node_kind::kCatchClause => {
            return Arena::New::<CatchClause>(arena, Node::Cast_const::<CatchClause>(node)) as *mut Node;
        }
        node_kind::kProperty => return Arena::New::<Property>(arena, Node::Cast_const::<Property>(node)) as *mut Node,
        node_kind::kClassBody => {
            return Arena::New_ClassBody_ClassBody_ref(arena, Node::Cast_const::<ClassBody>(node)) as *mut Node;
        }
        node_kind::kMethodDefinition => {
            return Arena::New::<MethodDefinition>(arena, Node::Cast_const::<MethodDefinition>(node)) as *mut Node;
        }
        node_kind::kPropertyDefinition => {
            return Arena::New::<PropertyDefinition>(arena, Node::Cast_const::<PropertyDefinition>(node)) as *mut Node;
        }
        node_kind::kStaticBlock => {
            return Arena::New_StaticBlock_StaticBlock_ref(arena, Node::Cast_const::<StaticBlock>(node)) as *mut Node;
        }
        node_kind::kTemplateElement => {
            return Arena::New_TemplateElement_e0b4(arena, Node::Cast_const::<TemplateElement>(node)) as *mut Node;
        }
        _ => {}
    }
    std::ptr::null_mut::<Node>()
}

impl Tree {
    pub unsafe fn CloneImpl(this: *mut Self, node: *const Node, mut keep_ids: bool) -> *mut Node {
        if node.is_null() {
            return std::ptr::null_mut::<Node>();
        }
        let copy = CopyShallow(&raw mut (*this).arena_, node);
        (*copy).id = if keep_ids {
            (*node).id
        } else {
            let v_1 = (*this).next_id_;
            (*this).next_id_ = v_1.wrapping_add(1);
            v_1
        };
        // Re-intern string views that may point into another tree's arena.
        match (*copy).kind {
            node_kind::kIdentifier => {
                let n = Node::Cast::<Identifier>(copy);
                (*n).name = Self::Intern(this, (*n).name);
            }
            node_kind::kPrivateIdentifier => {
                let n = Node::Cast::<PrivateIdentifier>(copy);
                (*n).name = Self::Intern(this, (*n).name);
            }
            node_kind::kNumericLiteral => {
                let n = Node::Cast::<NumericLiteral>(copy);
                (*n).raw = Self::Intern(this, (*n).raw);
            }
            node_kind::kBigIntLiteral => {
                let n = Node::Cast::<BigIntLiteral>(copy);
                (*n).raw = Self::Intern(this, (*n).raw);
            }
            node_kind::kStringLiteral => {
                let n = Node::Cast::<StringLiteral>(copy);
                (*n).raw = Self::Intern(this, (*n).raw);
            }
            node_kind::kRegExpLiteral => {
                let n = Node::Cast::<RegExpLiteral>(copy);
                (*n).pattern = Self::Intern(this, (*n).pattern);
                (*n).regexp_flags = Self::Intern(this, (*n).regexp_flags);
            }
            node_kind::kTemplateElement => {
                let n = Node::Cast::<TemplateElement>(copy);
                (*n).raw = Self::Intern(this, (*n).raw);
            }
            node_kind::kNativeCallExpression => {
                let n = Node::Cast::<NativeCallExpression>(copy);
                (*n).name = Self::Intern(this, (*n).name);
            }
            node_kind::kExpressionStatement => {
                let n = Node::Cast::<ExpressionStatement>(copy);
                (*n).directive = Self::Intern(this, (*n).directive);
            }
            _ => {}
        }
        fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_af14f(
            copy,
            &mut Tree_CloneImpl_Lambda { this_: this, keep_ids: &raw mut keep_ids },
        );
        copy
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tree_CloneImpl_Lambda {
    pub this_: *mut Tree,
    pub keep_ids: *mut bool,
}

impl Tree_CloneImpl_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            *slot = Tree::CloneImpl((*this).this_, *slot, *(*this).keep_ids);
        }
    }
}

impl Tree {
    /// Deep copy of the whole tree. Node ids are preserved, so ids seen in one
    /// view of a program remain valid in the next mutation step, and new nodes
    /// get ids above `id_limit()`. The copy has no source text (strings are
    /// re-interned into the copy's arena).
    pub unsafe fn Copy_(this: *const Self) -> unique_ptr_Tree {
        // The source text is not copied: the clone re-interns every string it
        // needs, and node positions are only compared with each other (and
        // renumbered before every scope analysis). The parser is the only reader
        // of source(), on the tree it builds.
        let mut tree = make_unique_T_712::<Self>(Self::new());
        let _tree = rt::guard(&raw mut tree);
        if !(*this).root_.is_null() {
            Self::set_root(
                tree.op_arrow(),
                Self::CloneImpl(tree.op_arrow(), (*this).root_ as *const Node, /* keep_ids= */ true) as *mut Program,
            );
        }
        (*tree.op_arrow()).next_id_ = (*this).next_id_;
        core::mem::forget(_tree);
        tree
    }

    /// Finds the node with the given id (linear walk), or nullptr.
    pub unsafe fn FindNode(this: *const Self, mut id: u32) -> *mut Node {
        let mut found: *mut Node = std::ptr::null_mut::<Node>();
        fast_Walk_Node_ptr_Lambda_ref_752_dbb6d::<Tree_FindNode_Lambda>(
            (*this).root_ as *mut Node,
            &mut Tree_FindNode_Lambda { found: &raw mut found, id: &raw mut id },
        );
        found
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tree_FindNode_Lambda {
    pub found: *mut *mut Node,
    pub id: *mut u32,
}

impl Tree_FindNode_Lambda {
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

/// Owns one program: its arena, the original source text (if any), the root
/// Program node and the node id counter.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tree {
    pub arena_: Arena,
    pub root_: *mut Program,
    pub source_: basic_string_view<i8, char_traits_i8>,
    pub next_id_: u32,
}

impl Tree {
    #[inline]
    pub unsafe fn dtor(this: *mut Self) { Arena::dtor(&raw mut (*this).arena_); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            arena_: Arena::new(),
            root_: std::ptr::null_mut::<Program>(),
            source_: basic_string_view::<i8, char_traits_i8>::new(),
            next_id_: 0,
        }
    }

    #[inline]
    pub unsafe fn root(this: *const Self) -> *mut Program { (*this).root_ }

    #[inline]
    pub unsafe fn set_root(this: *mut Self, root: *mut Program) { (*this).root_ = root; }

    /// Allocates a node with a fresh id.
    #[inline]
    pub unsafe fn New_ArrayExpression(this: *mut Self, start: i32, end: i32) -> *mut ArrayExpression {
        let node = Arena::New_ArrayExpression(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_ArrayPattern(this: *mut Self, start: i32, end: i32) -> *mut ArrayPattern {
        let node = Arena::New_ArrayPattern(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_ArrowFunctionExpression(this: *mut Self, start: i32, end: i32) -> *mut ArrowFunctionExpression {
        let node = Arena::New_ArrowFunctionExpression(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base_Expression.base.id = v_1;
        (*node).base_Expression.base.start = start;
        (*node).base_Expression.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_AssignmentExpression(this: *mut Self, start: i32, end: i32) -> *mut AssignmentExpression {
        let node = Arena::New_AssignmentExpression(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_AssignmentPattern(this: *mut Self, start: i32, end: i32) -> *mut AssignmentPattern {
        let node = Arena::New_AssignmentPattern(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_AwaitExpression(this: *mut Self, start: i32, end: i32) -> *mut AwaitExpression {
        let node = Arena::New_AwaitExpression(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_BigIntLiteral(this: *mut Self, start: i32, end: i32) -> *mut BigIntLiteral {
        let node = Arena::New_BigIntLiteral(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_BinaryExpression(this: *mut Self, start: i32, end: i32) -> *mut BinaryExpression {
        let node = Arena::New_BinaryExpression(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_BlockStatement(this: *mut Self, start: i32, end: i32) -> *mut BlockStatement {
        let node = Arena::New_BlockStatement(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_BooleanLiteral(this: *mut Self, start: i32, end: i32) -> *mut BooleanLiteral {
        let node = Arena::New_BooleanLiteral(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_BreakStatement(this: *mut Self, start: i32, end: i32) -> *mut BreakStatement {
        let node = Arena::New_BreakStatement(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_CallExpression(this: *mut Self, start: i32, end: i32) -> *mut CallExpression {
        let node = Arena::New_CallExpression(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_CatchClause(this: *mut Self, start: i32, end: i32) -> *mut CatchClause {
        let node = Arena::New_CatchClause(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.id = v_1;
        (*node).base.start = start;
        (*node).base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_ChainExpression(this: *mut Self, start: i32, end: i32) -> *mut ChainExpression {
        let node = Arena::New_ChainExpression(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_ClassBody(this: *mut Self, start: i32, end: i32) -> *mut ClassBody {
        let node = Arena::New_ClassBody(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.id = v_1;
        (*node).base.start = start;
        (*node).base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_ClassDeclaration(this: *mut Self, start: i32, end: i32) -> *mut ClassDeclaration {
        let node = Arena::New_ClassDeclaration(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base_Statement.base.id = v_1;
        (*node).base_Statement.base.start = start;
        (*node).base_Statement.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_ClassExpression(this: *mut Self, start: i32, end: i32) -> *mut ClassExpression {
        let node = Arena::New_ClassExpression(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base_Expression.base.id = v_1;
        (*node).base_Expression.base.start = start;
        (*node).base_Expression.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_ConditionalExpression(this: *mut Self, start: i32, end: i32) -> *mut ConditionalExpression {
        let node = Arena::New_ConditionalExpression(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_ContinueStatement(this: *mut Self, start: i32, end: i32) -> *mut ContinueStatement {
        let node = Arena::New_ContinueStatement(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_DebuggerStatement(this: *mut Self, start: i32, end: i32) -> *mut DebuggerStatement {
        let node = Arena::New_DebuggerStatement(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_DoWhileStatement(this: *mut Self, start: i32, end: i32) -> *mut DoWhileStatement {
        let node = Arena::New_DoWhileStatement(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_EmptyStatement(this: *mut Self, start: i32, end: i32) -> *mut EmptyStatement {
        let node = Arena::New_EmptyStatement(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_ExpressionStatement(this: *mut Self, start: i32, end: i32) -> *mut ExpressionStatement {
        let node = Arena::New_ExpressionStatement(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_ForInStatement(this: *mut Self, start: i32, end: i32) -> *mut ForInStatement {
        let node = Arena::New_ForInStatement(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_ForOfStatement(this: *mut Self, start: i32, end: i32) -> *mut ForOfStatement {
        let node = Arena::New_ForOfStatement(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_ForStatement(this: *mut Self, start: i32, end: i32) -> *mut ForStatement {
        let node = Arena::New_ForStatement(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_FunctionDeclaration(this: *mut Self, start: i32, end: i32) -> *mut FunctionDeclaration {
        let node = Arena::New_FunctionDeclaration(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base_Statement.base.id = v_1;
        (*node).base_Statement.base.start = start;
        (*node).base_Statement.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_FunctionExpression(this: *mut Self, start: i32, end: i32) -> *mut FunctionExpression {
        let node = Arena::New_FunctionExpression(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base_Expression.base.id = v_1;
        (*node).base_Expression.base.start = start;
        (*node).base_Expression.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_Identifier(this: *mut Self, start: i32, end: i32) -> *mut Identifier {
        let node = Arena::New_Identifier(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_IfStatement(this: *mut Self, start: i32, end: i32) -> *mut IfStatement {
        let node = Arena::New_IfStatement(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_ImportExpression(this: *mut Self, start: i32, end: i32) -> *mut ImportExpression {
        let node = Arena::New_ImportExpression(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_LabeledStatement(this: *mut Self, start: i32, end: i32) -> *mut LabeledStatement {
        let node = Arena::New_LabeledStatement(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_LogicalExpression(this: *mut Self, start: i32, end: i32) -> *mut LogicalExpression {
        let node = Arena::New_LogicalExpression(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_MemberExpression(this: *mut Self, start: i32, end: i32) -> *mut MemberExpression {
        let node = Arena::New_MemberExpression(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_MetaProperty(this: *mut Self, start: i32, end: i32) -> *mut MetaProperty {
        let node = Arena::New_MetaProperty(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_MethodDefinition(this: *mut Self, start: i32, end: i32) -> *mut MethodDefinition {
        let node = Arena::New_MethodDefinition(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.id = v_1;
        (*node).base.start = start;
        (*node).base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_NativeCallExpression(this: *mut Self, start: i32, end: i32) -> *mut NativeCallExpression {
        let node = Arena::New_NativeCallExpression(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_NewExpression(this: *mut Self, start: i32, end: i32) -> *mut NewExpression {
        let node = Arena::New_NewExpression(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_NullLiteral(this: *mut Self, start: i32, end: i32) -> *mut NullLiteral {
        let node = Arena::New_NullLiteral(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_NumericLiteral(this: *mut Self, start: i32, end: i32) -> *mut NumericLiteral {
        let node = Arena::New_NumericLiteral(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_ObjectExpression(this: *mut Self, start: i32, end: i32) -> *mut ObjectExpression {
        let node = Arena::New_ObjectExpression(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_ObjectPattern(this: *mut Self, start: i32, end: i32) -> *mut ObjectPattern {
        let node = Arena::New_ObjectPattern(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_PrivateIdentifier(this: *mut Self, start: i32, end: i32) -> *mut PrivateIdentifier {
        let node = Arena::New_PrivateIdentifier(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_Program(this: *mut Self, start: i32, end: i32) -> *mut Program {
        let node = Arena::New_Program(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.id = v_1;
        (*node).base.start = start;
        (*node).base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_Property(this: *mut Self, start: i32, end: i32) -> *mut Property {
        let node = Arena::New_Property(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.id = v_1;
        (*node).base.start = start;
        (*node).base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_PropertyDefinition(this: *mut Self, start: i32, end: i32) -> *mut PropertyDefinition {
        let node = Arena::New_PropertyDefinition(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.id = v_1;
        (*node).base.start = start;
        (*node).base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_RegExpLiteral(this: *mut Self, start: i32, end: i32) -> *mut RegExpLiteral {
        let node = Arena::New_RegExpLiteral(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_RestElement(this: *mut Self, start: i32, end: i32) -> *mut RestElement {
        let node = Arena::New_RestElement(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_ReturnStatement(this: *mut Self, start: i32, end: i32) -> *mut ReturnStatement {
        let node = Arena::New_ReturnStatement(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_SequenceExpression(this: *mut Self, start: i32, end: i32) -> *mut SequenceExpression {
        let node = Arena::New_SequenceExpression(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_SpreadElement(this: *mut Self, start: i32, end: i32) -> *mut SpreadElement {
        let node = Arena::New_SpreadElement(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_StaticBlock(this: *mut Self, start: i32, end: i32) -> *mut StaticBlock {
        let node = Arena::New_StaticBlock(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.id = v_1;
        (*node).base.start = start;
        (*node).base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_StringLiteral(this: *mut Self, start: i32, end: i32) -> *mut StringLiteral {
        let node = Arena::New_StringLiteral(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_Super(this: *mut Self, start: i32, end: i32) -> *mut Super {
        let node = Arena::New_Super(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_SwitchCase(this: *mut Self, start: i32, end: i32) -> *mut SwitchCase {
        let node = Arena::New_SwitchCase(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.id = v_1;
        (*node).base.start = start;
        (*node).base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_SwitchStatement(this: *mut Self, start: i32, end: i32) -> *mut SwitchStatement {
        let node = Arena::New_SwitchStatement(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_TaggedTemplateExpression(this: *mut Self, start: i32, end: i32) -> *mut TaggedTemplateExpression {
        let node = Arena::New_TaggedTemplateExpression(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_TemplateElement(this: *mut Self, start: i32, end: i32) -> *mut TemplateElement {
        let node = Arena::New_TemplateElement(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.id = v_1;
        (*node).base.start = start;
        (*node).base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_TemplateLiteral(this: *mut Self, start: i32, end: i32) -> *mut TemplateLiteral {
        let node = Arena::New_TemplateLiteral(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_ThisExpression(this: *mut Self, start: i32, end: i32) -> *mut ThisExpression {
        let node = Arena::New_ThisExpression(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_ThrowStatement(this: *mut Self, start: i32, end: i32) -> *mut ThrowStatement {
        let node = Arena::New_ThrowStatement(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_TryStatement(this: *mut Self, start: i32, end: i32) -> *mut TryStatement {
        let node = Arena::New_TryStatement(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_UnaryExpression(this: *mut Self, start: i32, end: i32) -> *mut UnaryExpression {
        let node = Arena::New_UnaryExpression(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_UpdateExpression(this: *mut Self, start: i32, end: i32) -> *mut UpdateExpression {
        let node = Arena::New_UpdateExpression(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_VariableDeclaration(this: *mut Self, start: i32, end: i32) -> *mut VariableDeclaration {
        let node = Arena::New_VariableDeclaration(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_VariableDeclarator(this: *mut Self, start: i32, end: i32) -> *mut VariableDeclarator {
        let node = Arena::New_VariableDeclarator(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.id = v_1;
        (*node).base.start = start;
        (*node).base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_WhileStatement(this: *mut Self, start: i32, end: i32) -> *mut WhileStatement {
        let node = Arena::New_WhileStatement(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_WithStatement(this: *mut Self, start: i32, end: i32) -> *mut WithStatement {
        let node = Arena::New_WithStatement(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    #[inline]
    pub unsafe fn New_YieldExpression(this: *mut Self, start: i32, end: i32) -> *mut YieldExpression {
        let node = Arena::New_YieldExpression(&raw mut (*this).arena_);
        let v_1 = (*this).next_id_;
        (*this).next_id_ = v_1.wrapping_add(1);
        (*node).base.base.id = v_1;
        (*node).base.base.start = start;
        (*node).base.base.end = end;
        node
    }

    /// The source this tree was parsed from (empty for generated programs).
    #[inline]
    pub unsafe fn source(this: *const Self) -> basic_string_view<i8, char_traits_i8> { (*this).source_ }

    #[inline]
    pub unsafe fn SetSource(this: *mut Self, source: basic_string_view<i8, char_traits_i8>) {
        (*this).source_ = Arena::CopyString(&raw mut (*this).arena_, source);
    }

    /// Copies `text` into the arena (for names and raw literal text).
    #[inline]
    pub unsafe fn Intern(
        this: *mut Self,
        text: basic_string_view<i8, char_traits_i8>,
    ) -> basic_string_view<i8, char_traits_i8> {
        Arena::CopyString(&raw mut (*this).arena_, text)
    }

    /// Number of ids handed out so far (upper bound for ids in the tree).
    #[inline]
    pub unsafe fn id_limit(this: *const Self) -> u32 { (*this).next_id_ }

    /// Deep-copies `node` (from this or any other tree) into this tree. All
    /// nodes get fresh ids; string views are re-interned here.
    #[inline]
    pub unsafe fn Clone_(this: *mut Self, node: *const Node) -> *mut Node {
        Self::CloneImpl(this, node, /* keep_ids= */ false)
    }

    #[inline]
    pub unsafe fn Clone__T<T: Copy>(this: *mut Self, node: *const T) -> *mut T {
        Self::Clone_(this, node as *const Node) as *mut T
    }
}

// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/tree.cc, experimental/redline/fast/tree.h

use crate::experimental::redline::copies::lib::__memory::unique_ptr::{make_unique_Tree_0, unique_ptr_Tree};
use crate::experimental::redline::fast::arena::Arena;
use crate::experimental::redline::fast::ast::{
    ArrayExpression, ArrayPattern, ArrowFunctionExpression, AssignmentExpression, AssignmentPattern, AwaitExpression,
    BigIntLiteral, BinaryExpression, BlockStatement, BooleanLiteral, BreakStatement, CallExpression, CatchClause,
    ChainExpression, ClassBody, ClassDeclaration, ClassExpression, ConditionalExpression, ContinueStatement,
    DebuggerStatement, DoWhileStatement, EmptyStatement, Expression, ExpressionStatement, ForInStatement,
    ForOfStatement, ForStatement, FunctionDeclaration, FunctionExpression, Identifier, IfStatement, ImportExpression,
    LabeledStatement, LogicalExpression, MemberExpression, MetaProperty, MethodDefinition, NativeCallExpression,
    NewExpression, Node, NullLiteral, NumericLiteral, ObjectExpression, ObjectPattern, PrivateIdentifier, Program,
    Property, PropertyDefinition, RegExpLiteral, RestElement, ReturnStatement, SequenceExpression, SpreadElement,
    Statement, StaticBlock, StringLiteral, Super, SwitchCase, SwitchStatement, TaggedTemplateExpression,
    TemplateElement, TemplateLiteral, ThisExpression, ThrowStatement, TryStatement, UnaryExpression, UpdateExpression,
    VariableDeclaration, VariableDeclarator, WhileStatement, WithStatement, YieldExpression,
    fast_Walk_Lambda_Node_ptr_Lambda_ref_752_ae01d, node_kind,
};
use crate::experimental::redline::fast::ast_visit::fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_af14f;
use crate::lib::string_view::string_view;

// Shallow copy of one node into `arena` (children still point into the
// source tree; the caller re-clones them).
pub unsafe fn CopyShallow(arena: *mut Arena, node: *const Node) -> *mut Node {
    match (*node).kind {
        node_kind::kExpressionStatement => {
            return &raw mut (*Arena::New_6dad(arena, Node::Cast_ExpressionStatement_const(node))).base.base;
        }
        node_kind::kBlockStatement => {
            return &raw mut (*Arena::New_BlockStatement_1de5(arena, Node::Cast_BlockStatement_const(node))).base.base;
        }
        node_kind::kEmptyStatement => {
            return &raw mut (*Arena::New_EmptyStatement_8850(arena, Node::Cast_EmptyStatement(node))).base.base;
        }
        node_kind::kDebuggerStatement => {
            return &raw mut (*Arena::New_8ccf(arena, Node::Cast_DebuggerStatement(node))).base.base;
        }
        node_kind::kWithStatement => {
            return &raw mut (*Arena::New_WithStatement_WithStatement_ref(arena, Node::Cast_WithStatement_const(node)))
                .base
                .base;
        }
        node_kind::kReturnStatement => {
            return &raw mut (*Arena::New_ReturnStatement_56fc(arena, Node::Cast_ReturnStatement_const(node))).base.base;
        }
        node_kind::kLabeledStatement => {
            return &raw mut (*Arena::New_LabeledStatement_843e(arena, Node::Cast_LabeledStatement_const(node)))
                .base
                .base;
        }
        node_kind::kBreakStatement => {
            return &raw mut (*Arena::New_BreakStatement_3583(arena, Node::Cast_BreakStatement_const(node))).base.base;
        }
        node_kind::kContinueStatement => {
            return &raw mut (*Arena::New_3409(arena, Node::Cast_ContinueStatement_const(node))).base.base;
        }
        node_kind::kIfStatement => {
            return &raw mut (*Arena::New_IfStatement_IfStatement_ref(arena, Node::Cast_IfStatement_const(node)))
                .base
                .base;
        }
        node_kind::kSwitchStatement => {
            return &raw mut (*Arena::New_SwitchStatement_5529(arena, Node::Cast_SwitchStatement_const(node))).base.base;
        }
        node_kind::kThrowStatement => {
            return &raw mut (*Arena::New_ThrowStatement_e445(arena, Node::Cast_ThrowStatement_const(node))).base.base;
        }
        node_kind::kTryStatement => {
            return &raw mut (*Arena::New_TryStatement_TryStatement_ref(arena, Node::Cast_TryStatement_const(node)))
                .base
                .base;
        }
        node_kind::kWhileStatement => {
            return &raw mut (*Arena::New_WhileStatement_430c(arena, Node::Cast_WhileStatement_const(node))).base.base;
        }
        node_kind::kDoWhileStatement => {
            return &raw mut (*Arena::New_DoWhileStatement_6571(arena, Node::Cast_DoWhileStatement_const(node)))
                .base
                .base;
        }
        node_kind::kForStatement => {
            return &raw mut (*Arena::New_ForStatement_ForStatement_ref(arena, Node::Cast_ForStatement_const(node)))
                .base
                .base;
        }
        node_kind::kForInStatement => {
            return &raw mut (*Arena::New_ForInStatement_b613(arena, Node::Cast_ForInStatement_const(node))).base.base;
        }
        node_kind::kForOfStatement => {
            return &raw mut (*Arena::New_ForOfStatement_7550(arena, Node::Cast_ForOfStatement_const(node))).base.base;
        }
        node_kind::kFunctionDeclaration => {
            return Arena::New_5831(arena, Node::Cast_FunctionDeclaration_const(node)) as *mut Node;
        }
        node_kind::kVariableDeclaration => {
            return &raw mut (*Arena::New_d09e(arena, Node::Cast_VariableDeclaration_const(node))).base.base;
        }
        node_kind::kClassDeclaration => {
            return &raw mut (*Arena::New_ClassDeclaration_92c6(arena, Node::Cast_ClassDeclaration_const(node)))
                .base_Statement
                .base;
        }
        node_kind::kIdentifier => {
            return &raw mut (*Arena::New_Identifier_Identifier_ref(arena, Node::Cast_Identifier_const(node))).base.base;
        }
        node_kind::kPrivateIdentifier => {
            return &raw mut (*Arena::New_c31d(arena, Node::Cast_PrivateIdentifier_const(node))).base.base;
        }
        node_kind::kNullLiteral => {
            return &raw mut (*Arena::New_NullLiteral_NullLiteral_ref(arena, Node::Cast_NullLiteral(node))).base.base;
        }
        node_kind::kBooleanLiteral => {
            return &raw mut (*Arena::New_BooleanLiteral_85ce(arena, Node::Cast_BooleanLiteral_const(node))).base.base;
        }
        node_kind::kNumericLiteral => {
            return &raw mut (*Arena::New_NumericLiteral_940a(arena, Node::Cast_NumericLiteral_const(node))).base.base;
        }
        node_kind::kBigIntLiteral => {
            return &raw mut (*Arena::New_BigIntLiteral_BigIntLiteral_ref(arena, Node::Cast_BigIntLiteral_const(node)))
                .base
                .base;
        }
        node_kind::kStringLiteral => {
            return &raw mut (*Arena::New_StringLiteral_StringLiteral_ref(arena, Node::Cast_StringLiteral_const(node)))
                .base
                .base;
        }
        node_kind::kRegExpLiteral => {
            return &raw mut (*Arena::New_RegExpLiteral_RegExpLiteral_ref(arena, Node::Cast_RegExpLiteral_const(node)))
                .base
                .base;
        }
        node_kind::kThisExpression => {
            return &raw mut (*Arena::New_ThisExpression_1c54(arena, Node::Cast_ThisExpression(node))).base.base;
        }
        node_kind::kSuper => return &raw mut (*Arena::New_Super_Super_ref(arena, Node::Cast_Super(node))).base.base,
        node_kind::kArrayExpression => {
            return &raw mut (*Arena::New_ArrayExpression_405f(arena, Node::Cast_ArrayExpression_const(node))).base.base;
        }
        node_kind::kObjectExpression => {
            return &raw mut (*Arena::New_ObjectExpression_d185(arena, Node::Cast_ObjectExpression_const(node)))
                .base
                .base;
        }
        node_kind::kFunctionExpression => {
            return Arena::New_5d2f(arena, Node::Cast_FunctionExpression_const(node)) as *mut Node;
        }
        node_kind::kArrowFunctionExpression => {
            return Arena::New_b6d2(arena, Node::Cast_ArrowFunctionExpression_const(node)) as *mut Node;
        }
        node_kind::kClassExpression => {
            return &raw mut (*Arena::New_ClassExpression_0c3b(arena, Node::Cast_ClassExpression_const(node)))
                .base_Expression
                .base;
        }
        node_kind::kUnaryExpression => {
            return &raw mut (*Arena::New_UnaryExpression_626b(arena, Node::Cast_UnaryExpression_const(node))).base.base;
        }
        node_kind::kUpdateExpression => {
            return &raw mut (*Arena::New_UpdateExpression_5a96(arena, Node::Cast_UpdateExpression_const(node)))
                .base
                .base;
        }
        node_kind::kBinaryExpression => {
            return &raw mut (*Arena::New_BinaryExpression_fdf2(arena, Node::Cast_BinaryExpression_const(node)))
                .base
                .base;
        }
        node_kind::kLogicalExpression => {
            return &raw mut (*Arena::New_1539(arena, Node::Cast_LogicalExpression_const(node))).base.base;
        }
        node_kind::kAssignmentExpression => {
            return &raw mut (*Arena::New_d22b(arena, Node::Cast_AssignmentExpression_const(node))).base.base;
        }
        node_kind::kMemberExpression => {
            return &raw mut (*Arena::New_MemberExpression_a318(arena, Node::Cast_MemberExpression_const(node)))
                .base
                .base;
        }
        node_kind::kConditionalExpression => {
            return &raw mut (*Arena::New_bb91(arena, Node::Cast_ConditionalExpression_const(node))).base.base;
        }
        node_kind::kCallExpression => {
            return &raw mut (*Arena::New_CallExpression_ff1c(arena, Node::Cast_CallExpression_const(node))).base.base;
        }
        node_kind::kNewExpression => {
            return &raw mut (*Arena::New_NewExpression_NewExpression_ref(arena, Node::Cast_NewExpression_const(node)))
                .base
                .base;
        }
        node_kind::kSequenceExpression => {
            return &raw mut (*Arena::New_c9bb(arena, Node::Cast_SequenceExpression_const(node))).base.base;
        }
        node_kind::kYieldExpression => {
            return &raw mut (*Arena::New_YieldExpression_c41a(arena, Node::Cast_YieldExpression_const(node))).base.base;
        }
        node_kind::kAwaitExpression => {
            return &raw mut (*Arena::New_AwaitExpression_4e65(arena, Node::Cast_AwaitExpression_const(node))).base.base;
        }
        node_kind::kTemplateLiteral => {
            return &raw mut (*Arena::New_TemplateLiteral_2785(arena, Node::Cast_TemplateLiteral_const(node))).base.base;
        }
        node_kind::kTaggedTemplateExpression => {
            return &raw mut (*Arena::New_7337(arena, Node::Cast_TaggedTemplateExpression_const(node))).base.base;
        }
        node_kind::kMetaProperty => {
            return &raw mut (*Arena::New_MetaProperty_MetaProperty_ref(arena, Node::Cast_MetaProperty_const(node)))
                .base
                .base;
        }
        node_kind::kImportExpression => {
            return &raw mut (*Arena::New_ImportExpression_3642(arena, Node::Cast_ImportExpression_const(node)))
                .base
                .base;
        }
        node_kind::kChainExpression => {
            return &raw mut (*Arena::New_ChainExpression_1786(arena, Node::Cast_ChainExpression_const(node))).base.base;
        }
        node_kind::kSpreadElement => {
            return &raw mut (*Arena::New_SpreadElement_SpreadElement_ref(arena, Node::Cast_SpreadElement_const(node)))
                .base
                .base;
        }
        node_kind::kObjectPattern => {
            return &raw mut (*Arena::New_ObjectPattern_ObjectPattern_ref(arena, Node::Cast_ObjectPattern_const(node)))
                .base
                .base;
        }
        node_kind::kArrayPattern => {
            return &raw mut (*Arena::New_ArrayPattern_ArrayPattern_ref(arena, Node::Cast_ArrayPattern_const(node)))
                .base
                .base;
        }
        node_kind::kRestElement => {
            return &raw mut (*Arena::New_RestElement_RestElement_ref(arena, Node::Cast_RestElement_const(node)))
                .base
                .base;
        }
        node_kind::kAssignmentPattern => {
            return &raw mut (*Arena::New_87f8(arena, Node::Cast_AssignmentPattern_const(node))).base.base;
        }
        node_kind::kNativeCallExpression => {
            return &raw mut (*Arena::New_f36a(arena, Node::Cast_NativeCallExpression_const(node))).base.base;
        }
        node_kind::kProgram => {
            return Arena::New_Program_Program_ref(arena, Node::Cast_Program_const(node)) as *mut Node;
        }
        node_kind::kVariableDeclarator => {
            return Arena::New_f4e1(arena, Node::Cast_VariableDeclarator_const(node)) as *mut Node;
        }
        node_kind::kSwitchCase => {
            return Arena::New_SwitchCase_SwitchCase_ref(arena, Node::Cast_SwitchCase_const(node)) as *mut Node;
        }
        node_kind::kCatchClause => {
            return Arena::New_CatchClause_CatchClause_ref(arena, Node::Cast_CatchClause_const(node)) as *mut Node;
        }
        node_kind::kProperty => {
            return Arena::New_Property_Property_ref(arena, Node::Cast_Property_const(node)) as *mut Node;
        }
        node_kind::kClassBody => {
            return Arena::New_ClassBody_ClassBody_ref(arena, Node::Cast_ClassBody_const(node)) as *mut Node;
        }
        node_kind::kMethodDefinition => {
            return Arena::New_MethodDefinition_5ba1(arena, Node::Cast_MethodDefinition_const(node)) as *mut Node;
        }
        node_kind::kPropertyDefinition => {
            return Arena::New_1bfa(arena, Node::Cast_PropertyDefinition_const(node)) as *mut Node;
        }
        node_kind::kStaticBlock => {
            return Arena::New_StaticBlock_StaticBlock_ref(arena, Node::Cast_StaticBlock_const(node)) as *mut Node;
        }
        node_kind::kTemplateElement => {
            return Arena::New_TemplateElement_e0b4(arena, Node::Cast_TemplateElement_const(node)) as *mut Node;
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
                let n = Node::Cast_Identifier(copy);
                (*n).name = Self::Intern(this, (*n).name);
            }
            node_kind::kPrivateIdentifier => {
                let n = Node::Cast_PrivateIdentifier(copy);
                (*n).name = Self::Intern(this, (*n).name);
            }
            node_kind::kNumericLiteral => {
                let n = Node::Cast_NumericLiteral(copy);
                (*n).raw = Self::Intern(this, (*n).raw);
            }
            node_kind::kBigIntLiteral => {
                let n = Node::Cast_BigIntLiteral(copy);
                (*n).raw = Self::Intern(this, (*n).raw);
            }
            node_kind::kStringLiteral => {
                let n = Node::Cast_StringLiteral(copy);
                (*n).raw = Self::Intern(this, (*n).raw);
            }
            node_kind::kRegExpLiteral => {
                let n = Node::Cast_RegExpLiteral(copy);
                (*n).pattern = Self::Intern(this, (*n).pattern);
                (*n).regexp_flags = Self::Intern(this, (*n).regexp_flags);
            }
            node_kind::kTemplateElement => {
                let n = Node::Cast_TemplateElement(copy);
                (*n).raw = Self::Intern(this, (*n).raw);
            }
            node_kind::kNativeCallExpression => {
                let n = Node::Cast_NativeCallExpression(copy);
                (*n).name = Self::Intern(this, (*n).name);
            }
            node_kind::kExpressionStatement => {
                let n = Node::Cast_ExpressionStatement(copy);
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
    pub unsafe fn Copy_(this: *const Self) -> unique_ptr_Tree {
        // The source text is not copied: the clone re-interns every string it
        // needs, and node positions are only compared with each other (and
        // renumbered before every scope analysis). The parser is the only reader
        // of source(), on the tree it builds.
        let mut tree = make_unique_Tree_0();
        let _tree = rt::guard(&raw mut tree);
        if !(*this).root_.is_null() {
            Self::set_root(
                tree.op_arrow(),
                Self::CloneImpl(tree.op_arrow(), (*this).root_ as *const Node, true) as *mut Program,
            );
        }
        (*tree.op_arrow()).next_id_ = (*this).next_id_;
        _tree.forget();
        tree
    }

    pub unsafe fn FindNode(this: *const Self, mut id: u32) -> *mut Node {
        let mut found: *mut Node = std::ptr::null_mut::<Node>();
        fast_Walk_Lambda_Node_ptr_Lambda_ref_752_ae01d(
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

// Owns one program: its arena, the original source text (if any), the root
// Program node and the node id counter.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct Tree {
    pub arena_: Arena,
    pub root_: *mut Program,
    pub source_: string_view,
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
            source_: string_view::__Cr_new_41bb1(),
            next_id_: 0,
        }
    }

    #[inline]
    pub unsafe fn root(this: *const Self) -> *mut Program { (*this).root_ }

    #[inline]
    pub unsafe fn set_root(this: *mut Self, root: *mut Program) { (*this).root_ = root; }

    // Allocates a node with a fresh id.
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

    // The source this tree was parsed from (empty for generated programs).
    #[inline]
    pub unsafe fn source(this: *const Self) -> string_view { (*this).source_ }

    #[inline]
    pub unsafe fn SetSource(this: *mut Self, source: string_view) {
        (*this).source_ = Arena::CopyString(&raw mut (*this).arena_, source);
    }

    // Copies `text` into the arena (for names and raw literal text).
    #[inline]
    pub unsafe fn Intern(this: *mut Self, text: string_view) -> string_view {
        Arena::CopyString(&raw mut (*this).arena_, text)
    }

    // Number of ids handed out so far (upper bound for ids in the tree).
    #[inline]
    pub unsafe fn id_limit(this: *const Self) -> u32 { (*this).next_id_ }

    // Deep-copies `node` (from this or any other tree) into this tree. All
    // nodes get fresh ids; string views are re-interned here.
    #[inline]
    pub unsafe fn Clone_(this: *mut Self, node: *const Node) -> *mut Node { Self::CloneImpl(this, node, false) }

    #[inline]
    pub unsafe fn Clone__Expression(this: *mut Self, node: *const Expression) -> *mut Expression {
        Self::Clone_(this, node as *const Node) as *mut Expression
    }

    #[inline]
    pub unsafe fn Clone__Statement(this: *mut Self, node: *const Statement) -> *mut Statement {
        Self::Clone_(this, node as *const Node) as *mut Statement
    }
}

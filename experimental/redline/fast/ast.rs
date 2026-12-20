// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/ast.cc, experimental/redline/fast/ast.h

use crate::experimental::redline::commands::selftest_selection::GeneratedKinds_Lambda;
use crate::experimental::redline::commands::shell_command::DumpTree_Lambda;
use crate::experimental::redline::copies::lib::__vector::vector::{
    vector_Expression_ptr, vector_Node_ptr, vector_Statement_ptr, vector_SwitchCase_ptr, vector_TemplateElement_ptr,
    vector_VariableDeclarator_ptr,
};
use crate::experimental::redline::core_::ast_builder::Anchor_Lambda;
use crate::experimental::redline::core_::builder::{
    Builder_BuildParentMap_Lambda, Builder_BuildParentMap_Lambda_call_Lambda, Builder_Collect_Lambda,
    Builder_EscapingBindings_Lambda_1173, Builder_MemberSlots_Lambda, Builder_ValueExpressions_Lambda, Renumber_Lambda,
    redline_Builder_ForEachStatementList_Lambda_Lambda_172_221b8,
    redline_Builder_ForEachStatementList_Lambda_Lambda_172_52818,
    redline_Builder_ForEachStatementList_Lambda_Lambda_172_d89f4,
};
use crate::experimental::redline::fast::ast_visit::{
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_010cc,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_031fa,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_03696,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_0433c,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_1bb4b,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_23b76,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_27cbb,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_286a4,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_28d76,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_48c07,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_517a1,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_5b362,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_5d9a1,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_61639,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_65cc6,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_66b52,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_6922a,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_70525,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_79666,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_7d795,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_7dbf6,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_7df8a,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_86622,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_8673d,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_86ffb,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_88dde,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_8cc7f,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_90b8b,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_91b30,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_93b69,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_96b10,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_972c6,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_9908d,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_9994a,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_a174d,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_a8591,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_aa807,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_afb17,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_b285c,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_b298e,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_b487f,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_bf992,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_c132f,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_c98b8,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_cacc4,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_d1eeb,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_d3645,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_d5708,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_d57a4,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_d58b0,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_d82da,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_dc908,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_ebdaf,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_ecc51,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_f5f15,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_fbc7d,
};
use crate::experimental::redline::fast::scope::{
    ScopeBuilder_FillMissingScopes_Lambda, ScopeBuilder_FillMissingScopes_Lambda_call_Lambda,
};
use crate::experimental::redline::fast::tree::Tree_FindNode_Lambda;
use crate::experimental::redline::generators::codegen::Mentions_Lambda;
use crate::experimental::redline::mutators::mutators::{
    ParallelWalk_Lambda_Lambda_277, ParallelWalk_Lambda_Lambda_278, ParallelWalk_Lambda_ref_Lambda_277,
    ParallelWalk_Lambda_ref_Lambda_278, RequirementsAnalyzer_Visit_Lambda_161, RequirementsAnalyzer_Visit_Lambda_171,
    RequirementsAnalyzer_Visit_Lambda_191, RequirementsAnalyzer_Visit_Lambda_196,
    RequirementsAnalyzer_Visit_Lambda_204, RequirementsAnalyzer_Visit_Lambda_209, SpliceMutator_Splice_Lambda_2151,
    SpliceMutator_Splice_Lambda_2158, SpliceMutator_Splice_Lambda_2199, SpliceMutator_Splice_Lambda_2224,
    SpliceMutator_Splice_Lambda_2246, UsesPrivateNameOfEnclosingClass_Lambda, Uses_Lambda,
};
use crate::lib::string::string;
use crate::lib::string_view::string_view;

pub unsafe fn NodeKindName(kind: NodeKind) -> *const i8 {
    match kind {
        node_kind::kExpressionStatement => return c"ExpressionStatement".as_ptr(),
        node_kind::kBlockStatement => return c"BlockStatement".as_ptr(),
        node_kind::kEmptyStatement => return c"EmptyStatement".as_ptr(),
        node_kind::kDebuggerStatement => return c"DebuggerStatement".as_ptr(),
        node_kind::kWithStatement => return c"WithStatement".as_ptr(),
        node_kind::kReturnStatement => return c"ReturnStatement".as_ptr(),
        node_kind::kLabeledStatement => return c"LabeledStatement".as_ptr(),
        node_kind::kBreakStatement => return c"BreakStatement".as_ptr(),
        node_kind::kContinueStatement => return c"ContinueStatement".as_ptr(),
        node_kind::kIfStatement => return c"IfStatement".as_ptr(),
        node_kind::kSwitchStatement => return c"SwitchStatement".as_ptr(),
        node_kind::kThrowStatement => return c"ThrowStatement".as_ptr(),
        node_kind::kTryStatement => return c"TryStatement".as_ptr(),
        node_kind::kWhileStatement => return c"WhileStatement".as_ptr(),
        node_kind::kDoWhileStatement => return c"DoWhileStatement".as_ptr(),
        node_kind::kForStatement => return c"ForStatement".as_ptr(),
        node_kind::kForInStatement => return c"ForInStatement".as_ptr(),
        node_kind::kForOfStatement => return c"ForOfStatement".as_ptr(),
        node_kind::kFunctionDeclaration => return c"FunctionDeclaration".as_ptr(),
        node_kind::kVariableDeclaration => return c"VariableDeclaration".as_ptr(),
        node_kind::kClassDeclaration => return c"ClassDeclaration".as_ptr(),
        node_kind::kIdentifier => return c"Identifier".as_ptr(),
        node_kind::kPrivateIdentifier => return c"PrivateIdentifier".as_ptr(),
        node_kind::kNullLiteral => return c"NullLiteral".as_ptr(),
        node_kind::kBooleanLiteral => return c"BooleanLiteral".as_ptr(),
        node_kind::kNumericLiteral => return c"NumericLiteral".as_ptr(),
        node_kind::kBigIntLiteral => return c"BigIntLiteral".as_ptr(),
        node_kind::kStringLiteral => return c"StringLiteral".as_ptr(),
        node_kind::kRegExpLiteral => return c"RegExpLiteral".as_ptr(),
        node_kind::kThisExpression => return c"ThisExpression".as_ptr(),
        node_kind::kSuper => return c"Super".as_ptr(),
        node_kind::kArrayExpression => return c"ArrayExpression".as_ptr(),
        node_kind::kObjectExpression => return c"ObjectExpression".as_ptr(),
        node_kind::kFunctionExpression => return c"FunctionExpression".as_ptr(),
        node_kind::kArrowFunctionExpression => return c"ArrowFunctionExpression".as_ptr(),
        node_kind::kClassExpression => return c"ClassExpression".as_ptr(),
        node_kind::kUnaryExpression => return c"UnaryExpression".as_ptr(),
        node_kind::kUpdateExpression => return c"UpdateExpression".as_ptr(),
        node_kind::kBinaryExpression => return c"BinaryExpression".as_ptr(),
        node_kind::kLogicalExpression => return c"LogicalExpression".as_ptr(),
        node_kind::kAssignmentExpression => return c"AssignmentExpression".as_ptr(),
        node_kind::kMemberExpression => return c"MemberExpression".as_ptr(),
        node_kind::kConditionalExpression => return c"ConditionalExpression".as_ptr(),
        node_kind::kCallExpression => return c"CallExpression".as_ptr(),
        node_kind::kNewExpression => return c"NewExpression".as_ptr(),
        node_kind::kSequenceExpression => return c"SequenceExpression".as_ptr(),
        node_kind::kYieldExpression => return c"YieldExpression".as_ptr(),
        node_kind::kAwaitExpression => return c"AwaitExpression".as_ptr(),
        node_kind::kTemplateLiteral => return c"TemplateLiteral".as_ptr(),
        node_kind::kTaggedTemplateExpression => return c"TaggedTemplateExpression".as_ptr(),
        node_kind::kMetaProperty => return c"MetaProperty".as_ptr(),
        node_kind::kImportExpression => return c"ImportExpression".as_ptr(),
        node_kind::kChainExpression => return c"ChainExpression".as_ptr(),
        node_kind::kSpreadElement => return c"SpreadElement".as_ptr(),
        node_kind::kObjectPattern => return c"ObjectPattern".as_ptr(),
        node_kind::kArrayPattern => return c"ArrayPattern".as_ptr(),
        node_kind::kRestElement => return c"RestElement".as_ptr(),
        node_kind::kAssignmentPattern => return c"AssignmentPattern".as_ptr(),
        node_kind::kNativeCallExpression => return c"NativeCallExpression".as_ptr(),
        node_kind::kProgram => return c"Program".as_ptr(),
        node_kind::kVariableDeclarator => return c"VariableDeclarator".as_ptr(),
        node_kind::kSwitchCase => return c"SwitchCase".as_ptr(),
        node_kind::kCatchClause => return c"CatchClause".as_ptr(),
        node_kind::kProperty => return c"Property".as_ptr(),
        node_kind::kClassBody => return c"ClassBody".as_ptr(),
        node_kind::kMethodDefinition => return c"MethodDefinition".as_ptr(),
        node_kind::kPropertyDefinition => return c"PropertyDefinition".as_ptr(),
        node_kind::kStaticBlock => return c"StaticBlock".as_ptr(),
        node_kind::kTemplateElement => return c"TemplateElement".as_ptr(),
        _ => {}
    }
    c"?".as_ptr()
}

pub unsafe fn IsStatementKind(kind: NodeKind) -> bool {
    match kind {
        node_kind::kExpressionStatement
        | node_kind::kBlockStatement
        | node_kind::kEmptyStatement
        | node_kind::kDebuggerStatement
        | node_kind::kWithStatement
        | node_kind::kReturnStatement
        | node_kind::kLabeledStatement
        | node_kind::kBreakStatement
        | node_kind::kContinueStatement
        | node_kind::kIfStatement
        | node_kind::kSwitchStatement
        | node_kind::kThrowStatement
        | node_kind::kTryStatement
        | node_kind::kWhileStatement
        | node_kind::kDoWhileStatement
        | node_kind::kForStatement
        | node_kind::kForInStatement
        | node_kind::kForOfStatement
        | node_kind::kFunctionDeclaration
        | node_kind::kVariableDeclaration
        | node_kind::kClassDeclaration => true,
        _ => false,
    }
}

pub unsafe fn IsExpressionKind(kind: NodeKind) -> bool {
    match kind {
        node_kind::kIdentifier
        | node_kind::kPrivateIdentifier
        | node_kind::kNullLiteral
        | node_kind::kBooleanLiteral
        | node_kind::kNumericLiteral
        | node_kind::kBigIntLiteral
        | node_kind::kStringLiteral
        | node_kind::kRegExpLiteral
        | node_kind::kThisExpression
        | node_kind::kSuper
        | node_kind::kArrayExpression
        | node_kind::kObjectExpression
        | node_kind::kFunctionExpression
        | node_kind::kArrowFunctionExpression
        | node_kind::kClassExpression
        | node_kind::kUnaryExpression
        | node_kind::kUpdateExpression
        | node_kind::kBinaryExpression
        | node_kind::kLogicalExpression
        | node_kind::kAssignmentExpression
        | node_kind::kMemberExpression
        | node_kind::kConditionalExpression
        | node_kind::kCallExpression
        | node_kind::kNewExpression
        | node_kind::kSequenceExpression
        | node_kind::kYieldExpression
        | node_kind::kAwaitExpression
        | node_kind::kTemplateLiteral
        | node_kind::kTaggedTemplateExpression
        | node_kind::kMetaProperty
        | node_kind::kImportExpression
        | node_kind::kChainExpression
        | node_kind::kSpreadElement
        | node_kind::kObjectPattern
        | node_kind::kArrayPattern
        | node_kind::kRestElement
        | node_kind::kAssignmentPattern
        | node_kind::kNativeCallExpression => true,
        _ => false,
    }
}

impl Node {
    pub unsafe fn IsPattern(this: *const Self) -> bool {
        match (*this).kind {
            node_kind::kObjectPattern
            | node_kind::kArrayPattern
            | node_kind::kAssignmentPattern
            | node_kind::kRestElement => true,
            _ => false,
        }
    }

    pub unsafe fn IsFunction(this: *const Self) -> bool {
        match (*this).kind {
            node_kind::kFunctionDeclaration | node_kind::kFunctionExpression | node_kind::kArrowFunctionExpression => {
                true
            }
            _ => false,
        }
    }

    pub unsafe fn IsClass(this: *const Self) -> bool {
        (*this).kind == node_kind::kClassDeclaration || (*this).kind == node_kind::kClassExpression
    }
}

pub unsafe fn OperatorText(op: UnaryOp) -> *const i8 {
    match op {
        unary_op::kMinus => return c"-".as_ptr(),
        unary_op::kPlus => return c"+".as_ptr(),
        unary_op::kNot => return c"!".as_ptr(),
        unary_op::kBitNot => return c"~".as_ptr(),
        unary_op::kTypeof => return c"typeof".as_ptr(),
        unary_op::kVoid => return c"void".as_ptr(),
        unary_op::kDelete => return c"delete".as_ptr(),
        _ => {}
    }
    c"?".as_ptr()
}

pub unsafe fn OperatorText_UpdateOp(op: UpdateOp) -> *const i8 {
    match op {
        update_op::kIncrement => return c"++".as_ptr(),
        update_op::kDecrement => return c"--".as_ptr(),
        _ => {}
    }
    c"?".as_ptr()
}

pub unsafe fn OperatorText_BinaryOp(op: BinaryOp) -> *const i8 {
    match op {
        binary_op::kEq => return c"==".as_ptr(),
        binary_op::kNotEq => return c"!=".as_ptr(),
        binary_op::kStrictEq => return c"===".as_ptr(),
        binary_op::kStrictNotEq => return c"!==".as_ptr(),
        binary_op::kLessThan => return c"<".as_ptr(),
        binary_op::kLessThanEq => return c"<=".as_ptr(),
        binary_op::kGreaterThan => return c">".as_ptr(),
        binary_op::kGreaterThanEq => return c">=".as_ptr(),
        binary_op::kShiftLeft => return c"<<".as_ptr(),
        binary_op::kShiftRight => return c">>".as_ptr(),
        binary_op::kShiftRightLogical => return c">>>".as_ptr(),
        binary_op::kAdd => return c"+".as_ptr(),
        binary_op::kSub => return c"-".as_ptr(),
        binary_op::kMul => return c"*".as_ptr(),
        binary_op::kDiv => return c"/".as_ptr(),
        binary_op::kMod => return c"%".as_ptr(),
        binary_op::kExp => return c"**".as_ptr(),
        binary_op::kBitOr => return c"|".as_ptr(),
        binary_op::kBitXor => return c"^".as_ptr(),
        binary_op::kBitAnd => return c"&".as_ptr(),
        binary_op::kIn => return c"in".as_ptr(),
        binary_op::kInstanceof => return c"instanceof".as_ptr(),
        _ => {}
    }
    c"?".as_ptr()
}

pub unsafe fn OperatorText_LogicalOp(op: LogicalOp) -> *const i8 {
    match op {
        logical_op::kOr => return c"||".as_ptr(),
        logical_op::kAnd => return c"&&".as_ptr(),
        logical_op::kNullish => return c"??".as_ptr(),
        _ => {}
    }
    c"?".as_ptr()
}

pub unsafe fn OperatorText_AssignOp(op: AssignOp) -> *const i8 {
    match op {
        assign_op::kAssign => return c"=".as_ptr(),
        assign_op::kAddAssign => return c"+=".as_ptr(),
        assign_op::kSubAssign => return c"-=".as_ptr(),
        assign_op::kMulAssign => return c"*=".as_ptr(),
        assign_op::kDivAssign => return c"/=".as_ptr(),
        assign_op::kModAssign => return c"%=".as_ptr(),
        assign_op::kExpAssign => return c"**=".as_ptr(),
        assign_op::kShiftLeftAssign => return c"<<=".as_ptr(),
        assign_op::kShiftRightAssign => return c">>=".as_ptr(),
        assign_op::kShiftRightLogicalAssign => return c">>>=".as_ptr(),
        assign_op::kBitOrAssign => return c"|=".as_ptr(),
        assign_op::kBitXorAssign => return c"^=".as_ptr(),
        assign_op::kBitAndAssign => return c"&=".as_ptr(),
        assign_op::kOrAssign => return c"||=".as_ptr(),
        assign_op::kAndAssign => return c"&&=".as_ptr(),
        assign_op::kNullishAssign => return c"??=".as_ptr(),
        _ => {}
    }
    c"?".as_ptr()
}

pub unsafe fn BinaryPrecedence(op: BinaryOp) -> i32 {
    match op {
        binary_op::kBitOr => return 4,
        binary_op::kBitXor => return 5,
        binary_op::kBitAnd => return 6,
        binary_op::kEq | binary_op::kNotEq | binary_op::kStrictEq | binary_op::kStrictNotEq => return 7,
        binary_op::kLessThan
        | binary_op::kLessThanEq
        | binary_op::kGreaterThan
        | binary_op::kGreaterThanEq
        | binary_op::kIn
        | binary_op::kInstanceof => return 8,
        binary_op::kShiftLeft | binary_op::kShiftRight | binary_op::kShiftRightLogical => return 9,
        binary_op::kAdd | binary_op::kSub => return 10,
        binary_op::kMul | binary_op::kDiv | binary_op::kMod => return 11,
        binary_op::kExp => return 12,
        _ => {}
    }
    0
}

pub unsafe fn LogicalPrecedence(op: LogicalOp) -> i32 {
    match op {
        logical_op::kNullish => return 1,
        logical_op::kOr => return 2,
        logical_op::kAnd => return 3,
        _ => {}
    }
    0
}

pub unsafe fn VariableKindText(kind: VariableKind) -> *const i8 {
    match kind {
        variable_kind::kVar => return c"var".as_ptr(),
        variable_kind::kLet => return c"let".as_ptr(),
        variable_kind::kConst => return c"const".as_ptr(),
        variable_kind::kUsing => return c"using".as_ptr(),
        variable_kind::kAwaitUsing => return c"await using".as_ptr(),
        _ => {}
    }
    c"?".as_ptr()
}

pub unsafe fn fast_AsFunctionData_Node_ptr_f1f4a(node: *mut Node) -> *mut FunctionData {
    if node.is_null() {
        return std::ptr::null_mut::<FunctionData>();
    }
    match (*node).kind {
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast_FunctionDeclaration(node);
            if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData }
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast_FunctionExpression(node);
            if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData }
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast_ArrowFunctionExpression(node);
            if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData }
        }
        _ => std::ptr::null_mut::<FunctionData>(),
    }
}

pub unsafe fn fast_AsFunctionData_Node_ptr_fd79c(node: *const Node) -> *const FunctionData {
    fast_AsFunctionData_Node_ptr_f1f4a(node as *mut Node)
}

pub unsafe fn fast_AsClassData_Node_ptr_755c8(node: *mut Node) -> *mut ClassData {
    if node.is_null() {
        return std::ptr::null_mut::<ClassData>();
    }
    match (*node).kind {
        node_kind::kClassDeclaration => {
            let p_ = Node::Cast_ClassDeclaration(node);
            if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData }
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast_ClassExpression(node);
            if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData }
        }
        _ => std::ptr::null_mut::<ClassData>(),
    }
}

pub unsafe fn fast_AsClassData_Node_ptr_a6891(node: *const Node) -> *const ClassData {
    fast_AsClassData_Node_ptr_755c8(node as *mut Node)
}

pub unsafe fn CountNodes(node: *const Node) -> usize {
    let mut count: usize = 0;
    fast_Walk_Lambda_Node_ptr_Lambda_ref_752_a77de(node as *mut Node, &mut CountNodes_Lambda { count: &raw mut count });
    count
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CountNodes_Lambda {
    pub count: *mut usize,
}

impl CountNodes_Lambda {
    #[inline]
    pub unsafe fn call(this: *const Self, visited: *mut Node) -> bool {
        *(*this).count = (*(*this).count).wrapping_add(1);
        true
    }
}

pub type NodeKind = u8;
pub mod node_kind {
    pub const kExpressionStatement: u8 = 0;
    pub const kBlockStatement: u8 = 1;
    pub const kEmptyStatement: u8 = 2;
    pub const kDebuggerStatement: u8 = 3;
    pub const kWithStatement: u8 = 4;
    pub const kReturnStatement: u8 = 5;
    pub const kLabeledStatement: u8 = 6;
    pub const kBreakStatement: u8 = 7;
    pub const kContinueStatement: u8 = 8;
    pub const kIfStatement: u8 = 9;
    pub const kSwitchStatement: u8 = 10;
    pub const kThrowStatement: u8 = 11;
    pub const kTryStatement: u8 = 12;
    pub const kWhileStatement: u8 = 13;
    pub const kDoWhileStatement: u8 = 14;
    pub const kForStatement: u8 = 15;
    pub const kForInStatement: u8 = 16;
    pub const kForOfStatement: u8 = 17;
    pub const kFunctionDeclaration: u8 = 18;
    pub const kVariableDeclaration: u8 = 19;
    pub const kClassDeclaration: u8 = 20;
    pub const kIdentifier: u8 = 21;
    pub const kPrivateIdentifier: u8 = 22;
    pub const kNullLiteral: u8 = 23;
    pub const kBooleanLiteral: u8 = 24;
    pub const kNumericLiteral: u8 = 25;
    pub const kBigIntLiteral: u8 = 26;
    pub const kStringLiteral: u8 = 27;
    pub const kRegExpLiteral: u8 = 28;
    pub const kThisExpression: u8 = 29;
    pub const kSuper: u8 = 30;
    pub const kArrayExpression: u8 = 31;
    pub const kObjectExpression: u8 = 32;
    pub const kFunctionExpression: u8 = 33;
    pub const kArrowFunctionExpression: u8 = 34;
    pub const kClassExpression: u8 = 35;
    pub const kUnaryExpression: u8 = 36;
    pub const kUpdateExpression: u8 = 37;
    pub const kBinaryExpression: u8 = 38;
    pub const kLogicalExpression: u8 = 39;
    pub const kAssignmentExpression: u8 = 40;
    pub const kMemberExpression: u8 = 41;
    pub const kConditionalExpression: u8 = 42;
    pub const kCallExpression: u8 = 43;
    pub const kNewExpression: u8 = 44;
    pub const kSequenceExpression: u8 = 45;
    pub const kYieldExpression: u8 = 46;
    pub const kAwaitExpression: u8 = 47;
    pub const kTemplateLiteral: u8 = 48;
    pub const kTaggedTemplateExpression: u8 = 49;
    pub const kMetaProperty: u8 = 50;
    pub const kImportExpression: u8 = 51;
    pub const kChainExpression: u8 = 52;
    pub const kSpreadElement: u8 = 53;
    pub const kObjectPattern: u8 = 54;
    pub const kArrayPattern: u8 = 55;
    pub const kRestElement: u8 = 56;
    pub const kAssignmentPattern: u8 = 57;
    pub const kNativeCallExpression: u8 = 58;
    pub const kProgram: u8 = 59;
    pub const kVariableDeclarator: u8 = 60;
    pub const kSwitchCase: u8 = 61;
    pub const kCatchClause: u8 = 62;
    pub const kProperty: u8 = 63;
    pub const kClassBody: u8 = 64;
    pub const kMethodDefinition: u8 = 65;
    pub const kPropertyDefinition: u8 = 66;
    pub const kStaticBlock: u8 = 67;
    pub const kTemplateElement: u8 = 68;
}

// chain
pub const kNumNodeKinds: i32 = 0
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1
    + 1;

pub type UnaryOp = u8;
pub mod unary_op {
    pub const kMinus: u8 = 0;
    pub const kPlus: u8 = 1;
    pub const kNot: u8 = 2;
    pub const kBitNot: u8 = 3;
    pub const kTypeof: u8 = 4;
    pub const kVoid: u8 = 5;
    pub const kDelete: u8 = 6;
}

pub type UpdateOp = u8;
pub mod update_op {
    pub const kIncrement: u8 = 0;
    pub const kDecrement: u8 = 1;
}

pub type BinaryOp = u8;
pub mod binary_op {
    pub const kEq: u8 = 0;
    pub const kNotEq: u8 = 1;
    pub const kStrictEq: u8 = 2;
    pub const kStrictNotEq: u8 = 3;
    pub const kLessThan: u8 = 4;
    pub const kLessThanEq: u8 = 5;
    pub const kGreaterThan: u8 = 6;
    pub const kGreaterThanEq: u8 = 7;
    pub const kShiftLeft: u8 = 8;
    pub const kShiftRight: u8 = 9;
    pub const kShiftRightLogical: u8 = 10;
    pub const kAdd: u8 = 11;
    pub const kSub: u8 = 12;
    pub const kMul: u8 = 13;
    pub const kDiv: u8 = 14;
    pub const kMod: u8 = 15;
    pub const kExp: u8 = 16;
    pub const kBitOr: u8 = 17;
    pub const kBitXor: u8 = 18;
    pub const kBitAnd: u8 = 19;
    pub const kIn: u8 = 20;
    pub const kInstanceof: u8 = 21;
}

pub type LogicalOp = u8;
pub mod logical_op {
    pub const kOr: u8 = 0;
    pub const kAnd: u8 = 1;
    pub const kNullish: u8 = 2;
}

pub type AssignOp = u8;
pub mod assign_op {
    pub const kAssign: u8 = 0;
    pub const kAddAssign: u8 = 1;
    pub const kSubAssign: u8 = 2;
    pub const kMulAssign: u8 = 3;
    pub const kDivAssign: u8 = 4;
    pub const kModAssign: u8 = 5;
    pub const kExpAssign: u8 = 6;
    pub const kShiftLeftAssign: u8 = 7;
    pub const kShiftRightAssign: u8 = 8;
    pub const kShiftRightLogicalAssign: u8 = 9;
    pub const kBitOrAssign: u8 = 10;
    pub const kBitXorAssign: u8 = 11;
    pub const kBitAndAssign: u8 = 12;
    pub const kOrAssign: u8 = 13;
    pub const kAndAssign: u8 = 14;
    pub const kNullishAssign: u8 = 15;
}

pub type VariableKind = u8;
pub mod variable_kind {
    pub const kVar: u8 = 0;
    pub const kLet: u8 = 1;
    pub const kConst: u8 = 2;
    pub const kUsing: u8 = 3;
    pub const kAwaitUsing: u8 = 4;
}

pub type PropertyKind = u8;
pub mod property_kind {
    pub const kInit: u8 = 0;
    pub const kGet: u8 = 1;
    pub const kSet: u8 = 2;
}

pub type MethodKind = u8;
pub mod method_kind {
    pub const kConstructor: u8 = 0;
    pub const kMethod: u8 = 1;
    pub const kGet: u8 = 2;
    pub const kSet: u8 = 3;
}

pub type MetaPropertyKind = u8;
pub mod meta_property_kind {
    pub const kNewTarget: u8 = 0;
    pub const kImportMeta: u8 = 1;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Node {
    pub kind: NodeKind,
    // Set by the parser for directive prologues / strictness tracking etc.
    pub flags: u8,
    pub id: u32,
    // Byte offsets into the source this node was parsed from, or -1.
    pub start: i32,
    pub end: i32,
}

impl Node {
    #[inline]
    pub unsafe fn new(k: NodeKind) -> Self { Self { kind: k, flags: 0, id: 0, start: -1, end: -1 } }

    #[inline]
    pub unsafe fn Is_ArrayExpression(self) -> bool { self.kind == ArrayExpression::kKind }

    #[inline]
    pub unsafe fn Is_ArrowFunctionExpression(self) -> bool { self.kind == ArrowFunctionExpression::kKind }

    #[inline]
    pub unsafe fn Is_AssignmentExpression(self) -> bool { self.kind == AssignmentExpression::kKind }

    #[inline]
    pub unsafe fn Is_AssignmentPattern(self) -> bool { self.kind == AssignmentPattern::kKind }

    #[inline]
    pub unsafe fn Is_AwaitExpression(self) -> bool { self.kind == AwaitExpression::kKind }

    #[inline]
    pub unsafe fn Is_BinaryExpression(self) -> bool { self.kind == BinaryExpression::kKind }

    #[inline]
    pub unsafe fn Is_BlockStatement(self) -> bool { self.kind == BlockStatement::kKind }

    #[inline]
    pub unsafe fn Is_BreakStatement(self) -> bool { self.kind == BreakStatement::kKind }

    #[inline]
    pub unsafe fn Is_CallExpression(self) -> bool { self.kind == CallExpression::kKind }

    #[inline]
    pub unsafe fn Is_ChainExpression(self) -> bool { self.kind == ChainExpression::kKind }

    #[inline]
    pub unsafe fn Is_ClassBody(self) -> bool { self.kind == ClassBody::kKind }

    #[inline]
    pub unsafe fn Is_ClassDeclaration(self) -> bool { self.kind == ClassDeclaration::kKind }

    #[inline]
    pub unsafe fn Is_ClassExpression(self) -> bool { self.kind == ClassExpression::kKind }

    #[inline]
    pub unsafe fn Is_ContinueStatement(self) -> bool { self.kind == ContinueStatement::kKind }

    #[inline]
    pub unsafe fn Is_DebuggerStatement(self) -> bool { self.kind == DebuggerStatement::kKind }

    #[inline]
    pub unsafe fn Is_EmptyStatement(self) -> bool { self.kind == EmptyStatement::kKind }

    #[inline]
    pub unsafe fn Is_ExpressionStatement(self) -> bool { self.kind == ExpressionStatement::kKind }

    #[inline]
    pub unsafe fn Is_ForInStatement(self) -> bool { self.kind == ForInStatement::kKind }

    #[inline]
    pub unsafe fn Is_ForOfStatement(self) -> bool { self.kind == ForOfStatement::kKind }

    #[inline]
    pub unsafe fn Is_ForStatement(self) -> bool { self.kind == ForStatement::kKind }

    #[inline]
    pub unsafe fn Is_FunctionDeclaration(self) -> bool { self.kind == FunctionDeclaration::kKind }

    #[inline]
    pub unsafe fn Is_FunctionExpression(self) -> bool { self.kind == FunctionExpression::kKind }

    #[inline]
    pub unsafe fn Is_Identifier(self) -> bool { self.kind == Identifier::kKind }

    #[inline]
    pub unsafe fn Is_IfStatement(self) -> bool { self.kind == IfStatement::kKind }

    #[inline]
    pub unsafe fn Is_ImportExpression(self) -> bool { self.kind == ImportExpression::kKind }

    #[inline]
    pub unsafe fn Is_MemberExpression(self) -> bool { self.kind == MemberExpression::kKind }

    #[inline]
    pub unsafe fn Is_MethodDefinition(self) -> bool { self.kind == MethodDefinition::kKind }

    #[inline]
    pub unsafe fn Is_NewExpression(self) -> bool { self.kind == NewExpression::kKind }

    #[inline]
    pub unsafe fn Is_NumericLiteral(self) -> bool { self.kind == NumericLiteral::kKind }

    #[inline]
    pub unsafe fn Is_ObjectExpression(self) -> bool { self.kind == ObjectExpression::kKind }

    #[inline]
    pub unsafe fn Is_PrivateIdentifier(self) -> bool { self.kind == PrivateIdentifier::kKind }

    #[inline]
    pub unsafe fn Is_Program(self) -> bool { self.kind == Program::kKind }

    #[inline]
    pub unsafe fn Is_Property(self) -> bool { self.kind == Property::kKind }

    #[inline]
    pub unsafe fn Is_PropertyDefinition(self) -> bool { self.kind == PropertyDefinition::kKind }

    #[inline]
    pub unsafe fn Is_RestElement(self) -> bool { self.kind == RestElement::kKind }

    #[inline]
    pub unsafe fn Is_ReturnStatement(self) -> bool { self.kind == ReturnStatement::kKind }

    #[inline]
    pub unsafe fn Is_SpreadElement(self) -> bool { self.kind == SpreadElement::kKind }

    #[inline]
    pub unsafe fn Is_StringLiteral(self) -> bool { self.kind == StringLiteral::kKind }

    #[inline]
    pub unsafe fn Is_Super(self) -> bool { self.kind == Super::kKind }

    #[inline]
    pub unsafe fn Is_TemplateLiteral(self) -> bool { self.kind == TemplateLiteral::kKind }

    #[inline]
    pub unsafe fn Is_ThisExpression(self) -> bool { self.kind == ThisExpression::kKind }

    #[inline]
    pub unsafe fn Is_TryStatement(self) -> bool { self.kind == TryStatement::kKind }

    #[inline]
    pub unsafe fn Is_UnaryExpression(self) -> bool { self.kind == UnaryExpression::kKind }

    #[inline]
    pub unsafe fn Is_UpdateExpression(self) -> bool { self.kind == UpdateExpression::kKind }

    #[inline]
    pub unsafe fn Is_VariableDeclaration(self) -> bool { self.kind == VariableDeclaration::kKind }

    #[inline]
    pub unsafe fn Is_VariableDeclarator(self) -> bool { self.kind == VariableDeclarator::kKind }

    #[inline]
    pub unsafe fn As_ArrowFunctionExpression(this: *mut Self) -> *mut ArrowFunctionExpression {
        if (*this).kind == ArrowFunctionExpression::kKind {
            this as *mut ArrowFunctionExpression
        } else {
            std::ptr::null_mut::<ArrowFunctionExpression>()
        }
    }

    #[inline]
    pub unsafe fn As_AssignmentExpression(this: *mut Self) -> *mut AssignmentExpression {
        if (*this).kind == AssignmentExpression::kKind {
            this as *mut AssignmentExpression
        } else {
            std::ptr::null_mut::<AssignmentExpression>()
        }
    }

    #[inline]
    pub unsafe fn As_AssignmentPattern(this: *mut Self) -> *mut AssignmentPattern {
        if (*this).kind == AssignmentPattern::kKind {
            this as *mut AssignmentPattern
        } else {
            std::ptr::null_mut::<AssignmentPattern>()
        }
    }

    #[inline]
    pub unsafe fn As_BlockStatement(this: *mut Self) -> *mut BlockStatement {
        if (*this).kind == BlockStatement::kKind {
            this as *mut BlockStatement
        } else {
            std::ptr::null_mut::<BlockStatement>()
        }
    }

    #[inline]
    pub unsafe fn As_CallExpression(this: *mut Self) -> *mut CallExpression {
        if (*this).kind == CallExpression::kKind {
            this as *mut CallExpression
        } else {
            std::ptr::null_mut::<CallExpression>()
        }
    }

    #[inline]
    pub unsafe fn As_ClassBody(this: *mut Self) -> *mut ClassBody {
        if (*this).kind == ClassBody::kKind { this as *mut ClassBody } else { std::ptr::null_mut::<ClassBody>() }
    }

    #[inline]
    pub unsafe fn As_ClassDeclaration(this: *mut Self) -> *mut ClassDeclaration {
        if (*this).kind == ClassDeclaration::kKind {
            this as *mut ClassDeclaration
        } else {
            std::ptr::null_mut::<ClassDeclaration>()
        }
    }

    #[inline]
    pub unsafe fn As_ClassExpression(this: *mut Self) -> *mut ClassExpression {
        if (*this).kind == ClassExpression::kKind {
            this as *mut ClassExpression
        } else {
            std::ptr::null_mut::<ClassExpression>()
        }
    }

    #[inline]
    pub unsafe fn As_ExpressionStatement(this: *mut Self) -> *mut ExpressionStatement {
        if (*this).kind == ExpressionStatement::kKind {
            this as *mut ExpressionStatement
        } else {
            std::ptr::null_mut::<ExpressionStatement>()
        }
    }

    #[inline]
    pub unsafe fn As_ForInStatement(this: *mut Self) -> *mut ForInStatement {
        if (*this).kind == ForInStatement::kKind {
            this as *mut ForInStatement
        } else {
            std::ptr::null_mut::<ForInStatement>()
        }
    }

    #[inline]
    pub unsafe fn As_ForStatement(this: *mut Self) -> *mut ForStatement {
        if (*this).kind == ForStatement::kKind {
            this as *mut ForStatement
        } else {
            std::ptr::null_mut::<ForStatement>()
        }
    }

    #[inline]
    pub unsafe fn As_FunctionDeclaration(this: *mut Self) -> *mut FunctionDeclaration {
        if (*this).kind == FunctionDeclaration::kKind {
            this as *mut FunctionDeclaration
        } else {
            std::ptr::null_mut::<FunctionDeclaration>()
        }
    }

    #[inline]
    pub unsafe fn As_FunctionExpression(this: *mut Self) -> *mut FunctionExpression {
        if (*this).kind == FunctionExpression::kKind {
            this as *mut FunctionExpression
        } else {
            std::ptr::null_mut::<FunctionExpression>()
        }
    }

    #[inline]
    pub unsafe fn As_Identifier(this: *mut Self) -> *mut Identifier {
        if (*this).kind == Identifier::kKind { this as *mut Identifier } else { std::ptr::null_mut::<Identifier>() }
    }

    #[inline]
    pub unsafe fn As_MemberExpression(this: *mut Self) -> *mut MemberExpression {
        if (*this).kind == MemberExpression::kKind {
            this as *mut MemberExpression
        } else {
            std::ptr::null_mut::<MemberExpression>()
        }
    }

    #[inline]
    pub unsafe fn As_MethodDefinition(this: *mut Self) -> *mut MethodDefinition {
        if (*this).kind == MethodDefinition::kKind {
            this as *mut MethodDefinition
        } else {
            std::ptr::null_mut::<MethodDefinition>()
        }
    }

    #[inline]
    pub unsafe fn As_NewExpression(this: *mut Self) -> *mut NewExpression {
        if (*this).kind == NewExpression::kKind {
            this as *mut NewExpression
        } else {
            std::ptr::null_mut::<NewExpression>()
        }
    }

    #[inline]
    pub unsafe fn As_NumericLiteral(this: *mut Self) -> *mut NumericLiteral {
        if (*this).kind == NumericLiteral::kKind {
            this as *mut NumericLiteral
        } else {
            std::ptr::null_mut::<NumericLiteral>()
        }
    }

    #[inline]
    pub unsafe fn As_ObjectExpression(this: *mut Self) -> *mut ObjectExpression {
        if (*this).kind == ObjectExpression::kKind {
            this as *mut ObjectExpression
        } else {
            std::ptr::null_mut::<ObjectExpression>()
        }
    }

    #[inline]
    pub unsafe fn As_PrivateIdentifier(this: *mut Self) -> *mut PrivateIdentifier {
        if (*this).kind == PrivateIdentifier::kKind {
            this as *mut PrivateIdentifier
        } else {
            std::ptr::null_mut::<PrivateIdentifier>()
        }
    }

    #[inline]
    pub unsafe fn As_Property(this: *mut Self) -> *mut Property {
        if (*this).kind == Property::kKind { this as *mut Property } else { std::ptr::null_mut::<Property>() }
    }

    #[inline]
    pub unsafe fn As_SpreadElement(this: *mut Self) -> *mut SpreadElement {
        if (*this).kind == SpreadElement::kKind {
            this as *mut SpreadElement
        } else {
            std::ptr::null_mut::<SpreadElement>()
        }
    }

    #[inline]
    pub unsafe fn As_StringLiteral(this: *mut Self) -> *mut StringLiteral {
        if (*this).kind == StringLiteral::kKind {
            this as *mut StringLiteral
        } else {
            std::ptr::null_mut::<StringLiteral>()
        }
    }

    #[inline]
    pub unsafe fn As_TryStatement(this: *mut Self) -> *mut TryStatement {
        if (*this).kind == TryStatement::kKind {
            this as *mut TryStatement
        } else {
            std::ptr::null_mut::<TryStatement>()
        }
    }

    #[inline]
    pub unsafe fn As_UnaryExpression(this: *mut Self) -> *mut UnaryExpression {
        if (*this).kind == UnaryExpression::kKind {
            this as *mut UnaryExpression
        } else {
            std::ptr::null_mut::<UnaryExpression>()
        }
    }

    #[inline]
    pub unsafe fn As_UpdateExpression(this: *mut Self) -> *mut UpdateExpression {
        if (*this).kind == UpdateExpression::kKind {
            this as *mut UpdateExpression
        } else {
            std::ptr::null_mut::<UpdateExpression>()
        }
    }

    #[inline]
    pub unsafe fn As_VariableDeclaration(this: *mut Self) -> *mut VariableDeclaration {
        if (*this).kind == VariableDeclaration::kKind {
            this as *mut VariableDeclaration
        } else {
            std::ptr::null_mut::<VariableDeclaration>()
        }
    }

    #[inline]
    pub unsafe fn As_VariableDeclarator(this: *mut Self) -> *mut VariableDeclarator {
        if (*this).kind == VariableDeclarator::kKind {
            this as *mut VariableDeclarator
        } else {
            std::ptr::null_mut::<VariableDeclarator>()
        }
    }

    #[inline]
    pub unsafe fn As_WhileStatement(this: *mut Self) -> *mut WhileStatement {
        if (*this).kind == WhileStatement::kKind {
            this as *mut WhileStatement
        } else {
            std::ptr::null_mut::<WhileStatement>()
        }
    }

    #[inline]
    pub unsafe fn As_ArrowFunctionExpression_const(this: *const Self) -> *const ArrowFunctionExpression {
        if (*this).kind == ArrowFunctionExpression::kKind {
            this as *const ArrowFunctionExpression
        } else {
            std::ptr::null::<ArrowFunctionExpression>()
        }
    }

    #[inline]
    pub unsafe fn As_BreakStatement(this: *const Self) -> *const BreakStatement {
        if (*this).kind == BreakStatement::kKind {
            this as *const BreakStatement
        } else {
            std::ptr::null::<BreakStatement>()
        }
    }

    #[inline]
    pub unsafe fn As_ClassDeclaration_const(this: *const Self) -> *const ClassDeclaration {
        if (*this).kind == ClassDeclaration::kKind {
            this as *const ClassDeclaration
        } else {
            std::ptr::null::<ClassDeclaration>()
        }
    }

    #[inline]
    pub unsafe fn As_ClassExpression_const(this: *const Self) -> *const ClassExpression {
        if (*this).kind == ClassExpression::kKind {
            this as *const ClassExpression
        } else {
            std::ptr::null::<ClassExpression>()
        }
    }

    #[inline]
    pub unsafe fn As_ExpressionStatement_const(this: *const Self) -> *const ExpressionStatement {
        if (*this).kind == ExpressionStatement::kKind {
            this as *const ExpressionStatement
        } else {
            std::ptr::null::<ExpressionStatement>()
        }
    }

    #[inline]
    pub unsafe fn As_FunctionDeclaration_const(this: *const Self) -> *const FunctionDeclaration {
        if (*this).kind == FunctionDeclaration::kKind {
            this as *const FunctionDeclaration
        } else {
            std::ptr::null::<FunctionDeclaration>()
        }
    }

    #[inline]
    pub unsafe fn As_FunctionExpression_const(this: *const Self) -> *const FunctionExpression {
        if (*this).kind == FunctionExpression::kKind {
            this as *const FunctionExpression
        } else {
            std::ptr::null::<FunctionExpression>()
        }
    }

    #[inline]
    pub unsafe fn As_Identifier_const(this: *const Self) -> *const Identifier {
        if (*this).kind == Identifier::kKind { this as *const Identifier } else { std::ptr::null::<Identifier>() }
    }

    #[inline]
    pub unsafe fn As_LogicalExpression(this: *const Self) -> *const LogicalExpression {
        if (*this).kind == LogicalExpression::kKind {
            this as *const LogicalExpression
        } else {
            std::ptr::null::<LogicalExpression>()
        }
    }

    #[inline]
    pub unsafe fn As_MemberExpression_const(this: *const Self) -> *const MemberExpression {
        if (*this).kind == MemberExpression::kKind {
            this as *const MemberExpression
        } else {
            std::ptr::null::<MemberExpression>()
        }
    }

    #[inline]
    pub unsafe fn As_MethodDefinition_const(this: *const Self) -> *const MethodDefinition {
        if (*this).kind == MethodDefinition::kKind {
            this as *const MethodDefinition
        } else {
            std::ptr::null::<MethodDefinition>()
        }
    }

    #[inline]
    pub unsafe fn As_NewExpression_const(this: *const Self) -> *const NewExpression {
        if (*this).kind == NewExpression::kKind {
            this as *const NewExpression
        } else {
            std::ptr::null::<NewExpression>()
        }
    }

    #[inline]
    pub unsafe fn As_NumericLiteral_const(this: *const Self) -> *const NumericLiteral {
        if (*this).kind == NumericLiteral::kKind {
            this as *const NumericLiteral
        } else {
            std::ptr::null::<NumericLiteral>()
        }
    }

    #[inline]
    pub unsafe fn As_ObjectExpression_const(this: *const Self) -> *const ObjectExpression {
        if (*this).kind == ObjectExpression::kKind {
            this as *const ObjectExpression
        } else {
            std::ptr::null::<ObjectExpression>()
        }
    }

    #[inline]
    pub unsafe fn As_PrivateIdentifier_const(this: *const Self) -> *const PrivateIdentifier {
        if (*this).kind == PrivateIdentifier::kKind {
            this as *const PrivateIdentifier
        } else {
            std::ptr::null::<PrivateIdentifier>()
        }
    }

    #[inline]
    pub unsafe fn As_Property_const(this: *const Self) -> *const Property {
        if (*this).kind == Property::kKind { this as *const Property } else { std::ptr::null::<Property>() }
    }

    #[inline]
    pub unsafe fn As_PropertyDefinition(this: *const Self) -> *const PropertyDefinition {
        if (*this).kind == PropertyDefinition::kKind {
            this as *const PropertyDefinition
        } else {
            std::ptr::null::<PropertyDefinition>()
        }
    }

    #[inline]
    pub unsafe fn As_RestElement(this: *const Self) -> *const RestElement {
        if (*this).kind == RestElement::kKind { this as *const RestElement } else { std::ptr::null::<RestElement>() }
    }

    #[inline]
    pub unsafe fn As_SpreadElement_const(this: *const Self) -> *const SpreadElement {
        if (*this).kind == SpreadElement::kKind {
            this as *const SpreadElement
        } else {
            std::ptr::null::<SpreadElement>()
        }
    }

    #[inline]
    pub unsafe fn As_StringLiteral_const(this: *const Self) -> *const StringLiteral {
        if (*this).kind == StringLiteral::kKind {
            this as *const StringLiteral
        } else {
            std::ptr::null::<StringLiteral>()
        }
    }

    #[inline]
    pub unsafe fn As_VariableDeclaration_const(this: *const Self) -> *const VariableDeclaration {
        if (*this).kind == VariableDeclaration::kKind {
            this as *const VariableDeclaration
        } else {
            std::ptr::null::<VariableDeclaration>()
        }
    }

    #[inline]
    pub unsafe fn As_VariableDeclarator_const(this: *const Self) -> *const VariableDeclarator {
        if (*this).kind == VariableDeclarator::kKind {
            this as *const VariableDeclarator
        } else {
            std::ptr::null::<VariableDeclarator>()
        }
    }

    #[inline]
    pub unsafe fn Cast_ArrayExpression(this: *mut Self) -> *mut ArrayExpression { this as *mut ArrayExpression }

    #[inline]
    pub unsafe fn Cast_ArrayPattern(this: *mut Self) -> *mut ArrayPattern { this as *mut ArrayPattern }

    #[inline]
    pub unsafe fn Cast_ArrowFunctionExpression(this: *mut Self) -> *mut ArrowFunctionExpression {
        this as *mut ArrowFunctionExpression
    }

    #[inline]
    pub unsafe fn Cast_AssignmentExpression(this: *mut Self) -> *mut AssignmentExpression {
        this as *mut AssignmentExpression
    }

    #[inline]
    pub unsafe fn Cast_AssignmentPattern(this: *mut Self) -> *mut AssignmentPattern { this as *mut AssignmentPattern }

    #[inline]
    pub unsafe fn Cast_AwaitExpression(this: *mut Self) -> *mut AwaitExpression { this as *mut AwaitExpression }

    #[inline]
    pub unsafe fn Cast_BigIntLiteral(this: *mut Self) -> *mut BigIntLiteral { this as *mut BigIntLiteral }

    #[inline]
    pub unsafe fn Cast_BinaryExpression(this: *mut Self) -> *mut BinaryExpression { this as *mut BinaryExpression }

    #[inline]
    pub unsafe fn Cast_BlockStatement(this: *mut Self) -> *mut BlockStatement { this as *mut BlockStatement }

    #[inline]
    pub unsafe fn Cast_BooleanLiteral(this: *mut Self) -> *mut BooleanLiteral { this as *mut BooleanLiteral }

    #[inline]
    pub unsafe fn Cast_BreakStatement(this: *mut Self) -> *mut BreakStatement { this as *mut BreakStatement }

    #[inline]
    pub unsafe fn Cast_CallExpression(this: *mut Self) -> *mut CallExpression { this as *mut CallExpression }

    #[inline]
    pub unsafe fn Cast_CatchClause(this: *mut Self) -> *mut CatchClause { this as *mut CatchClause }

    #[inline]
    pub unsafe fn Cast_ChainExpression(this: *mut Self) -> *mut ChainExpression { this as *mut ChainExpression }

    #[inline]
    pub unsafe fn Cast_ClassBody(this: *mut Self) -> *mut ClassBody { this as *mut ClassBody }

    #[inline]
    pub unsafe fn Cast_ClassDeclaration(this: *mut Self) -> *mut ClassDeclaration { this as *mut ClassDeclaration }

    #[inline]
    pub unsafe fn Cast_ClassExpression(this: *mut Self) -> *mut ClassExpression { this as *mut ClassExpression }

    #[inline]
    pub unsafe fn Cast_ConditionalExpression(this: *mut Self) -> *mut ConditionalExpression {
        this as *mut ConditionalExpression
    }

    #[inline]
    pub unsafe fn Cast_ContinueStatement(this: *mut Self) -> *mut ContinueStatement { this as *mut ContinueStatement }

    #[inline]
    pub unsafe fn Cast_DoWhileStatement(this: *mut Self) -> *mut DoWhileStatement { this as *mut DoWhileStatement }

    #[inline]
    pub unsafe fn Cast_Expression(this: *mut Self) -> *mut Expression { this as *mut Expression }

    #[inline]
    pub unsafe fn Cast_ExpressionStatement(this: *mut Self) -> *mut ExpressionStatement {
        this as *mut ExpressionStatement
    }

    #[inline]
    pub unsafe fn Cast_ForInStatement(this: *mut Self) -> *mut ForInStatement { this as *mut ForInStatement }

    #[inline]
    pub unsafe fn Cast_ForOfStatement(this: *mut Self) -> *mut ForOfStatement { this as *mut ForOfStatement }

    #[inline]
    pub unsafe fn Cast_ForStatement(this: *mut Self) -> *mut ForStatement { this as *mut ForStatement }

    #[inline]
    pub unsafe fn Cast_FunctionDeclaration(this: *mut Self) -> *mut FunctionDeclaration {
        this as *mut FunctionDeclaration
    }

    #[inline]
    pub unsafe fn Cast_FunctionExpression(this: *mut Self) -> *mut FunctionExpression {
        this as *mut FunctionExpression
    }

    #[inline]
    pub unsafe fn Cast_Identifier(this: *mut Self) -> *mut Identifier { this as *mut Identifier }

    #[inline]
    pub unsafe fn Cast_IfStatement(this: *mut Self) -> *mut IfStatement { this as *mut IfStatement }

    #[inline]
    pub unsafe fn Cast_ImportExpression(this: *mut Self) -> *mut ImportExpression { this as *mut ImportExpression }

    #[inline]
    pub unsafe fn Cast_LabeledStatement(this: *mut Self) -> *mut LabeledStatement { this as *mut LabeledStatement }

    #[inline]
    pub unsafe fn Cast_LogicalExpression(this: *mut Self) -> *mut LogicalExpression { this as *mut LogicalExpression }

    #[inline]
    pub unsafe fn Cast_MemberExpression(this: *mut Self) -> *mut MemberExpression { this as *mut MemberExpression }

    #[inline]
    pub unsafe fn Cast_MetaProperty(this: *mut Self) -> *mut MetaProperty { this as *mut MetaProperty }

    #[inline]
    pub unsafe fn Cast_MethodDefinition(this: *mut Self) -> *mut MethodDefinition { this as *mut MethodDefinition }

    #[inline]
    pub unsafe fn Cast_NativeCallExpression(this: *mut Self) -> *mut NativeCallExpression {
        this as *mut NativeCallExpression
    }

    #[inline]
    pub unsafe fn Cast_NewExpression(this: *mut Self) -> *mut NewExpression { this as *mut NewExpression }

    #[inline]
    pub unsafe fn Cast_NumericLiteral(this: *mut Self) -> *mut NumericLiteral { this as *mut NumericLiteral }

    #[inline]
    pub unsafe fn Cast_ObjectExpression(this: *mut Self) -> *mut ObjectExpression { this as *mut ObjectExpression }

    #[inline]
    pub unsafe fn Cast_ObjectPattern(this: *mut Self) -> *mut ObjectPattern { this as *mut ObjectPattern }

    #[inline]
    pub unsafe fn Cast_PrivateIdentifier(this: *mut Self) -> *mut PrivateIdentifier { this as *mut PrivateIdentifier }

    #[inline]
    pub unsafe fn Cast_Program(this: *mut Self) -> *mut Program { this as *mut Program }

    #[inline]
    pub unsafe fn Cast_Property(this: *mut Self) -> *mut Property { this as *mut Property }

    #[inline]
    pub unsafe fn Cast_PropertyDefinition(this: *mut Self) -> *mut PropertyDefinition {
        this as *mut PropertyDefinition
    }

    #[inline]
    pub unsafe fn Cast_RegExpLiteral(this: *mut Self) -> *mut RegExpLiteral { this as *mut RegExpLiteral }

    #[inline]
    pub unsafe fn Cast_RestElement(this: *mut Self) -> *mut RestElement { this as *mut RestElement }

    #[inline]
    pub unsafe fn Cast_ReturnStatement(this: *mut Self) -> *mut ReturnStatement { this as *mut ReturnStatement }

    #[inline]
    pub unsafe fn Cast_SequenceExpression(this: *mut Self) -> *mut SequenceExpression {
        this as *mut SequenceExpression
    }

    #[inline]
    pub unsafe fn Cast_SpreadElement(this: *mut Self) -> *mut SpreadElement { this as *mut SpreadElement }

    #[inline]
    pub unsafe fn Cast_Statement(this: *mut Self) -> *mut Statement { this as *mut Statement }

    #[inline]
    pub unsafe fn Cast_StaticBlock(this: *mut Self) -> *mut StaticBlock { this as *mut StaticBlock }

    #[inline]
    pub unsafe fn Cast_StringLiteral(this: *mut Self) -> *mut StringLiteral { this as *mut StringLiteral }

    #[inline]
    pub unsafe fn Cast_SwitchCase(this: *mut Self) -> *mut SwitchCase { this as *mut SwitchCase }

    #[inline]
    pub unsafe fn Cast_SwitchStatement(this: *mut Self) -> *mut SwitchStatement { this as *mut SwitchStatement }

    #[inline]
    pub unsafe fn Cast_TaggedTemplateExpression(this: *mut Self) -> *mut TaggedTemplateExpression {
        this as *mut TaggedTemplateExpression
    }

    #[inline]
    pub unsafe fn Cast_TemplateElement(this: *mut Self) -> *mut TemplateElement { this as *mut TemplateElement }

    #[inline]
    pub unsafe fn Cast_TemplateLiteral(this: *mut Self) -> *mut TemplateLiteral { this as *mut TemplateLiteral }

    #[inline]
    pub unsafe fn Cast_ThrowStatement(this: *mut Self) -> *mut ThrowStatement { this as *mut ThrowStatement }

    #[inline]
    pub unsafe fn Cast_TryStatement(this: *mut Self) -> *mut TryStatement { this as *mut TryStatement }

    #[inline]
    pub unsafe fn Cast_UnaryExpression(this: *mut Self) -> *mut UnaryExpression { this as *mut UnaryExpression }

    #[inline]
    pub unsafe fn Cast_UpdateExpression(this: *mut Self) -> *mut UpdateExpression { this as *mut UpdateExpression }

    #[inline]
    pub unsafe fn Cast_VariableDeclaration(this: *mut Self) -> *mut VariableDeclaration {
        this as *mut VariableDeclaration
    }

    #[inline]
    pub unsafe fn Cast_VariableDeclarator(this: *mut Self) -> *mut VariableDeclarator {
        this as *mut VariableDeclarator
    }

    #[inline]
    pub unsafe fn Cast_WhileStatement(this: *mut Self) -> *mut WhileStatement { this as *mut WhileStatement }

    #[inline]
    pub unsafe fn Cast_WithStatement(this: *mut Self) -> *mut WithStatement { this as *mut WithStatement }

    #[inline]
    pub unsafe fn Cast_YieldExpression(this: *mut Self) -> *mut YieldExpression { this as *mut YieldExpression }

    #[inline]
    pub unsafe fn Cast_ArrayExpression_const(this: *const Self) -> *const ArrayExpression {
        this as *const ArrayExpression
    }

    #[inline]
    pub unsafe fn Cast_ArrayPattern_const(this: *const Self) -> *const ArrayPattern { this as *const ArrayPattern }

    #[inline]
    pub unsafe fn Cast_ArrowFunctionExpression_const(this: *const Self) -> *const ArrowFunctionExpression {
        this as *const ArrowFunctionExpression
    }

    #[inline]
    pub unsafe fn Cast_AssignmentExpression_const(this: *const Self) -> *const AssignmentExpression {
        this as *const AssignmentExpression
    }

    #[inline]
    pub unsafe fn Cast_AssignmentPattern_const(this: *const Self) -> *const AssignmentPattern {
        this as *const AssignmentPattern
    }

    #[inline]
    pub unsafe fn Cast_AwaitExpression_const(this: *const Self) -> *const AwaitExpression {
        this as *const AwaitExpression
    }

    #[inline]
    pub unsafe fn Cast_BigIntLiteral_const(this: *const Self) -> *const BigIntLiteral { this as *const BigIntLiteral }

    #[inline]
    pub unsafe fn Cast_BinaryExpression_const(this: *const Self) -> *const BinaryExpression {
        this as *const BinaryExpression
    }

    #[inline]
    pub unsafe fn Cast_BlockStatement_const(this: *const Self) -> *const BlockStatement {
        this as *const BlockStatement
    }

    #[inline]
    pub unsafe fn Cast_BooleanLiteral_const(this: *const Self) -> *const BooleanLiteral {
        this as *const BooleanLiteral
    }

    #[inline]
    pub unsafe fn Cast_BreakStatement_const(this: *const Self) -> *const BreakStatement {
        this as *const BreakStatement
    }

    #[inline]
    pub unsafe fn Cast_CallExpression_const(this: *const Self) -> *const CallExpression {
        this as *const CallExpression
    }

    #[inline]
    pub unsafe fn Cast_CatchClause_const(this: *const Self) -> *const CatchClause { this as *const CatchClause }

    #[inline]
    pub unsafe fn Cast_ChainExpression_const(this: *const Self) -> *const ChainExpression {
        this as *const ChainExpression
    }

    #[inline]
    pub unsafe fn Cast_ClassBody_const(this: *const Self) -> *const ClassBody { this as *const ClassBody }

    #[inline]
    pub unsafe fn Cast_ClassDeclaration_const(this: *const Self) -> *const ClassDeclaration {
        this as *const ClassDeclaration
    }

    #[inline]
    pub unsafe fn Cast_ClassExpression_const(this: *const Self) -> *const ClassExpression {
        this as *const ClassExpression
    }

    #[inline]
    pub unsafe fn Cast_ConditionalExpression_const(this: *const Self) -> *const ConditionalExpression {
        this as *const ConditionalExpression
    }

    #[inline]
    pub unsafe fn Cast_ContinueStatement_const(this: *const Self) -> *const ContinueStatement {
        this as *const ContinueStatement
    }

    #[inline]
    pub unsafe fn Cast_DebuggerStatement(this: *const Self) -> *const DebuggerStatement {
        this as *const DebuggerStatement
    }

    #[inline]
    pub unsafe fn Cast_DoWhileStatement_const(this: *const Self) -> *const DoWhileStatement {
        this as *const DoWhileStatement
    }

    #[inline]
    pub unsafe fn Cast_EmptyStatement(this: *const Self) -> *const EmptyStatement { this as *const EmptyStatement }

    #[inline]
    pub unsafe fn Cast_Expression_const(this: *const Self) -> *const Expression { this as *const Expression }

    #[inline]
    pub unsafe fn Cast_ExpressionStatement_const(this: *const Self) -> *const ExpressionStatement {
        this as *const ExpressionStatement
    }

    #[inline]
    pub unsafe fn Cast_ForInStatement_const(this: *const Self) -> *const ForInStatement {
        this as *const ForInStatement
    }

    #[inline]
    pub unsafe fn Cast_ForOfStatement_const(this: *const Self) -> *const ForOfStatement {
        this as *const ForOfStatement
    }

    #[inline]
    pub unsafe fn Cast_ForStatement_const(this: *const Self) -> *const ForStatement { this as *const ForStatement }

    #[inline]
    pub unsafe fn Cast_FunctionDeclaration_const(this: *const Self) -> *const FunctionDeclaration {
        this as *const FunctionDeclaration
    }

    #[inline]
    pub unsafe fn Cast_FunctionExpression_const(this: *const Self) -> *const FunctionExpression {
        this as *const FunctionExpression
    }

    #[inline]
    pub unsafe fn Cast_Identifier_const(this: *const Self) -> *const Identifier { this as *const Identifier }

    #[inline]
    pub unsafe fn Cast_IfStatement_const(this: *const Self) -> *const IfStatement { this as *const IfStatement }

    #[inline]
    pub unsafe fn Cast_ImportExpression_const(this: *const Self) -> *const ImportExpression {
        this as *const ImportExpression
    }

    #[inline]
    pub unsafe fn Cast_LabeledStatement_const(this: *const Self) -> *const LabeledStatement {
        this as *const LabeledStatement
    }

    #[inline]
    pub unsafe fn Cast_LogicalExpression_const(this: *const Self) -> *const LogicalExpression {
        this as *const LogicalExpression
    }

    #[inline]
    pub unsafe fn Cast_MemberExpression_const(this: *const Self) -> *const MemberExpression {
        this as *const MemberExpression
    }

    #[inline]
    pub unsafe fn Cast_MetaProperty_const(this: *const Self) -> *const MetaProperty { this as *const MetaProperty }

    #[inline]
    pub unsafe fn Cast_MethodDefinition_const(this: *const Self) -> *const MethodDefinition {
        this as *const MethodDefinition
    }

    #[inline]
    pub unsafe fn Cast_NativeCallExpression_const(this: *const Self) -> *const NativeCallExpression {
        this as *const NativeCallExpression
    }

    #[inline]
    pub unsafe fn Cast_NewExpression_const(this: *const Self) -> *const NewExpression { this as *const NewExpression }

    #[inline]
    pub unsafe fn Cast_NullLiteral(this: *const Self) -> *const NullLiteral { this as *const NullLiteral }

    #[inline]
    pub unsafe fn Cast_NumericLiteral_const(this: *const Self) -> *const NumericLiteral {
        this as *const NumericLiteral
    }

    #[inline]
    pub unsafe fn Cast_ObjectExpression_const(this: *const Self) -> *const ObjectExpression {
        this as *const ObjectExpression
    }

    #[inline]
    pub unsafe fn Cast_ObjectPattern_const(this: *const Self) -> *const ObjectPattern { this as *const ObjectPattern }

    #[inline]
    pub unsafe fn Cast_PrivateIdentifier_const(this: *const Self) -> *const PrivateIdentifier {
        this as *const PrivateIdentifier
    }

    #[inline]
    pub unsafe fn Cast_Program_const(this: *const Self) -> *const Program { this as *const Program }

    #[inline]
    pub unsafe fn Cast_Property_const(this: *const Self) -> *const Property { this as *const Property }

    #[inline]
    pub unsafe fn Cast_PropertyDefinition_const(this: *const Self) -> *const PropertyDefinition {
        this as *const PropertyDefinition
    }

    #[inline]
    pub unsafe fn Cast_RegExpLiteral_const(this: *const Self) -> *const RegExpLiteral { this as *const RegExpLiteral }

    #[inline]
    pub unsafe fn Cast_RestElement_const(this: *const Self) -> *const RestElement { this as *const RestElement }

    #[inline]
    pub unsafe fn Cast_ReturnStatement_const(this: *const Self) -> *const ReturnStatement {
        this as *const ReturnStatement
    }

    #[inline]
    pub unsafe fn Cast_SequenceExpression_const(this: *const Self) -> *const SequenceExpression {
        this as *const SequenceExpression
    }

    #[inline]
    pub unsafe fn Cast_SpreadElement_const(this: *const Self) -> *const SpreadElement { this as *const SpreadElement }

    #[inline]
    pub unsafe fn Cast_Statement_const(this: *const Self) -> *const Statement { this as *const Statement }

    #[inline]
    pub unsafe fn Cast_StaticBlock_const(this: *const Self) -> *const StaticBlock { this as *const StaticBlock }

    #[inline]
    pub unsafe fn Cast_StringLiteral_const(this: *const Self) -> *const StringLiteral { this as *const StringLiteral }

    #[inline]
    pub unsafe fn Cast_Super(this: *const Self) -> *const Super { this as *const Super }

    #[inline]
    pub unsafe fn Cast_SwitchCase_const(this: *const Self) -> *const SwitchCase { this as *const SwitchCase }

    #[inline]
    pub unsafe fn Cast_SwitchStatement_const(this: *const Self) -> *const SwitchStatement {
        this as *const SwitchStatement
    }

    #[inline]
    pub unsafe fn Cast_TaggedTemplateExpression_const(this: *const Self) -> *const TaggedTemplateExpression {
        this as *const TaggedTemplateExpression
    }

    #[inline]
    pub unsafe fn Cast_TemplateElement_const(this: *const Self) -> *const TemplateElement {
        this as *const TemplateElement
    }

    #[inline]
    pub unsafe fn Cast_TemplateLiteral_const(this: *const Self) -> *const TemplateLiteral {
        this as *const TemplateLiteral
    }

    #[inline]
    pub unsafe fn Cast_ThisExpression(this: *const Self) -> *const ThisExpression { this as *const ThisExpression }

    #[inline]
    pub unsafe fn Cast_ThrowStatement_const(this: *const Self) -> *const ThrowStatement {
        this as *const ThrowStatement
    }

    #[inline]
    pub unsafe fn Cast_TryStatement_const(this: *const Self) -> *const TryStatement { this as *const TryStatement }

    #[inline]
    pub unsafe fn Cast_UnaryExpression_const(this: *const Self) -> *const UnaryExpression {
        this as *const UnaryExpression
    }

    #[inline]
    pub unsafe fn Cast_UpdateExpression_const(this: *const Self) -> *const UpdateExpression {
        this as *const UpdateExpression
    }

    #[inline]
    pub unsafe fn Cast_VariableDeclaration_const(this: *const Self) -> *const VariableDeclaration {
        this as *const VariableDeclaration
    }

    #[inline]
    pub unsafe fn Cast_VariableDeclarator_const(this: *const Self) -> *const VariableDeclarator {
        this as *const VariableDeclarator
    }

    #[inline]
    pub unsafe fn Cast_WhileStatement_const(this: *const Self) -> *const WhileStatement {
        this as *const WhileStatement
    }

    #[inline]
    pub unsafe fn Cast_WithStatement_const(this: *const Self) -> *const WithStatement { this as *const WithStatement }

    #[inline]
    pub unsafe fn Cast_YieldExpression_const(this: *const Self) -> *const YieldExpression {
        this as *const YieldExpression
    }

    #[inline]
    pub unsafe fn IsStatement(self) -> bool { IsStatementKind(self.kind) }

    #[inline]
    pub unsafe fn IsExpression(self) -> bool { IsExpressionKind(self.kind) }

    #[inline]
    pub unsafe fn kind_name(self) -> *const i8 { NodeKindName(self.kind) }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Statement {
    pub base: Node,
}

impl Statement {
    #[inline]
    pub unsafe fn new(p1: NodeKind) -> Self { Self { base: Node::new(p1) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Expression {
    pub base: Node,
}

impl Expression {
    #[inline]
    pub unsafe fn new(p1: NodeKind) -> Self { Self { base: Node::new(p1) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Program {
    pub base: Node,
    pub body: vector_Statement_ptr,
    pub strict: bool,
}

impl Program {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Node) = (*p1).base;
        vector_Statement_ptr::ctor(&raw mut (*this).body, &raw const (*p1).body);
        (*this).strict = (*p1).strict;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Statement_ptr::dtor(&raw mut (*this).body); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Node::new(node_kind::kProgram), body: vector_Statement_ptr::new(), strict: false }
    }

    pub const kKind: NodeKind = node_kind::kProgram;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionStatement {
    pub base: Statement,
    pub expression: *mut Expression,
    // For directive prologue entries (e.g. "use strict"): the raw string
    // literal text without quotes. Empty for ordinary statements.
    pub directive: string_view,
    pub is_directive: bool,
}

impl ExpressionStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(node_kind::kExpressionStatement),
            expression: std::ptr::null_mut::<Expression>(),
            directive: string_view::__Cr_new_41bb1(),
            is_directive: false,
        }
    }

    pub const kKind: NodeKind = node_kind::kExpressionStatement;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockStatement {
    pub base: Statement,
    pub body: vector_Statement_ptr,
}

impl BlockStatement {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Statement) = (*p1).base;
        vector_Statement_ptr::ctor(&raw mut (*this).body, &raw const (*p1).body);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Statement_ptr::dtor(&raw mut (*this).body); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Statement::new(node_kind::kBlockStatement), body: vector_Statement_ptr::new() }
    }

    pub const kKind: NodeKind = node_kind::kBlockStatement;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct EmptyStatement {
    pub base: Statement,
}

impl EmptyStatement {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Statement::new(node_kind::kEmptyStatement) } }

    pub const kKind: NodeKind = node_kind::kEmptyStatement;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DebuggerStatement {
    pub base: Statement,
}

impl DebuggerStatement {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Statement::new(node_kind::kDebuggerStatement) } }

    pub const kKind: NodeKind = node_kind::kDebuggerStatement;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WithStatement {
    pub base: Statement,
    pub object: *mut Expression,
    pub body: *mut Statement,
}

impl WithStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(node_kind::kWithStatement),
            object: std::ptr::null_mut::<Expression>(),
            body: std::ptr::null_mut::<Statement>(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ReturnStatement {
    pub base: Statement,
    pub argument: *mut Expression,
}

impl ReturnStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Statement::new(node_kind::kReturnStatement), argument: std::ptr::null_mut::<Expression>() }
    }

    pub const kKind: NodeKind = node_kind::kReturnStatement;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LabeledStatement {
    pub base: Statement,
    pub label: *mut Identifier,
    pub body: *mut Statement,
}

impl LabeledStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(node_kind::kLabeledStatement),
            label: std::ptr::null_mut::<Identifier>(),
            body: std::ptr::null_mut::<Statement>(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BreakStatement {
    pub base: Statement,
    pub label: *mut Identifier,
}

impl BreakStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Statement::new(node_kind::kBreakStatement), label: std::ptr::null_mut::<Identifier>() }
    }

    pub const kKind: NodeKind = node_kind::kBreakStatement;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ContinueStatement {
    pub base: Statement,
    pub label: *mut Identifier,
}

impl ContinueStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Statement::new(node_kind::kContinueStatement), label: std::ptr::null_mut::<Identifier>() }
    }

    pub const kKind: NodeKind = node_kind::kContinueStatement;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct IfStatement {
    pub base: Statement,
    pub test: *mut Expression,
    pub consequent: *mut Statement,
    pub alternate: *mut Statement,
}

impl IfStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(node_kind::kIfStatement),
            test: std::ptr::null_mut::<Expression>(),
            consequent: std::ptr::null_mut::<Statement>(),
            alternate: std::ptr::null_mut::<Statement>(),
        }
    }

    pub const kKind: NodeKind = node_kind::kIfStatement;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchCase {
    pub base: Node,
    pub test: *mut Expression,
    pub consequent: vector_Statement_ptr,
}

impl SwitchCase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Node) = (*p1).base;
        (*this).test = (*p1).test;
        vector_Statement_ptr::ctor(&raw mut (*this).consequent, &raw const (*p1).consequent);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Statement_ptr::dtor(&raw mut (*this).consequent); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(node_kind::kSwitchCase),
            test: std::ptr::null_mut::<Expression>(),
            consequent: vector_Statement_ptr::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SwitchStatement {
    pub base: Statement,
    pub discriminant: *mut Expression,
    pub cases: vector_SwitchCase_ptr,
}

impl SwitchStatement {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Statement) = (*p1).base;
        (*this).discriminant = (*p1).discriminant;
        vector_SwitchCase_ptr::ctor(&raw mut (*this).cases, &raw const (*p1).cases);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_SwitchCase_ptr::dtor(&raw mut (*this).cases); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(node_kind::kSwitchStatement),
            discriminant: std::ptr::null_mut::<Expression>(),
            cases: vector_SwitchCase_ptr::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThrowStatement {
    pub base: Statement,
    pub argument: *mut Expression,
}

impl ThrowStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Statement::new(node_kind::kThrowStatement), argument: std::ptr::null_mut::<Expression>() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CatchClause {
    pub base: Node,
    pub param: *mut Expression,
    pub body: *mut BlockStatement,
}

impl CatchClause {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(node_kind::kCatchClause),
            param: std::ptr::null_mut::<Expression>(),
            body: std::ptr::null_mut::<BlockStatement>(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TryStatement {
    pub base: Statement,
    pub block: *mut BlockStatement,
    pub handler: *mut CatchClause,
    pub finalizer: *mut BlockStatement,
}

impl TryStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(node_kind::kTryStatement),
            block: std::ptr::null_mut::<BlockStatement>(),
            handler: std::ptr::null_mut::<CatchClause>(),
            finalizer: std::ptr::null_mut::<BlockStatement>(),
        }
    }

    pub const kKind: NodeKind = node_kind::kTryStatement;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct WhileStatement {
    pub base: Statement,
    pub test: *mut Expression,
    pub body: *mut Statement,
}

impl WhileStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(node_kind::kWhileStatement),
            test: std::ptr::null_mut::<Expression>(),
            body: std::ptr::null_mut::<Statement>(),
        }
    }

    pub const kKind: NodeKind = node_kind::kWhileStatement;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct DoWhileStatement {
    pub base: Statement,
    pub body: *mut Statement,
    pub test: *mut Expression,
}

impl DoWhileStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(node_kind::kDoWhileStatement),
            body: std::ptr::null_mut::<Statement>(),
            test: std::ptr::null_mut::<Expression>(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForStatement {
    pub base: Statement,
    pub init: *mut Node,
    pub test: *mut Expression,
    pub update: *mut Expression,
    pub body: *mut Statement,
}

impl ForStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(node_kind::kForStatement),
            init: std::ptr::null_mut::<Node>(),
            test: std::ptr::null_mut::<Expression>(),
            update: std::ptr::null_mut::<Expression>(),
            body: std::ptr::null_mut::<Statement>(),
        }
    }

    pub const kKind: NodeKind = node_kind::kForStatement;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForInStatement {
    pub base: Statement,
    pub left: *mut Node,
    pub right: *mut Expression,
    pub body: *mut Statement,
}

impl ForInStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(node_kind::kForInStatement),
            left: std::ptr::null_mut::<Node>(),
            right: std::ptr::null_mut::<Expression>(),
            body: std::ptr::null_mut::<Statement>(),
        }
    }

    pub const kKind: NodeKind = node_kind::kForInStatement;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForOfStatement {
    pub base: Statement,
    pub left: *mut Node,
    pub right: *mut Expression,
    pub body: *mut Statement,
    pub is_await: bool,
}

impl ForOfStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(node_kind::kForOfStatement),
            left: std::ptr::null_mut::<Node>(),
            right: std::ptr::null_mut::<Expression>(),
            body: std::ptr::null_mut::<Statement>(),
            is_await: false,
        }
    }

    pub const kKind: NodeKind = node_kind::kForOfStatement;
}

// Fields shared by all function-like nodes. Not a Node itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionData {
    pub name: *mut Identifier,
    pub params: vector_Expression_ptr,
    pub body: *mut BlockStatement,
    pub expression_body: *mut Expression,
    pub is_async: bool,
    pub is_generator: bool,
    pub is_arrow: bool,
    pub strict: bool,
}

impl FunctionData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            name: std::ptr::null_mut::<Identifier>(),
            params: vector_Expression_ptr::new(),
            body: std::ptr::null_mut::<BlockStatement>(),
            expression_body: std::ptr::null_mut::<Expression>(),
            is_async: false,
            is_generator: false,
            is_arrow: false,
            strict: false,
        }
    }

    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        (*this).name = (*p1).name;
        vector_Expression_ptr::ctor(&raw mut (*this).params, &raw const (*p1).params);
        (*this).body = (*p1).body;
        (*this).expression_body = (*p1).expression_body;
        (*this).is_async = (*p1).is_async;
        (*this).is_generator = (*p1).is_generator;
        (*this).is_arrow = (*p1).is_arrow;
        (*this).strict = (*p1).strict;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Expression_ptr::dtor(&raw mut (*this).params); }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionDeclaration {
    pub base_Statement: Statement,
    pub base_FunctionData: FunctionData,
}

impl FunctionDeclaration {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Statement) = (*p1).base_Statement;
        FunctionData::ctor(&raw mut (*this).base_FunctionData, &raw const (*p1).base_FunctionData);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FunctionData::dtor(&raw mut (*this).base_FunctionData); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base_Statement: Statement::new(node_kind::kFunctionDeclaration), base_FunctionData: FunctionData::new() }
    }

    pub const kKind: NodeKind = node_kind::kFunctionDeclaration;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableDeclarator {
    pub base: Node,
    pub target: *mut Expression,
    pub init: *mut Expression,
}

impl VariableDeclarator {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(node_kind::kVariableDeclarator),
            target: std::ptr::null_mut::<Expression>(),
            init: std::ptr::null_mut::<Expression>(),
        }
    }

    pub const kKind: NodeKind = node_kind::kVariableDeclarator;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct VariableDeclaration {
    pub base: Statement,
    pub declaration_kind: VariableKind,
    pub declarations: vector_VariableDeclarator_ptr,
}

impl VariableDeclaration {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Statement) = (*p1).base;
        (*this).declaration_kind = (*p1).declaration_kind;
        vector_VariableDeclarator_ptr::ctor(&raw mut (*this).declarations, &raw const (*p1).declarations);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_VariableDeclarator_ptr::dtor(&raw mut (*this).declarations); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(node_kind::kVariableDeclaration),
            declaration_kind: variable_kind::kVar,
            declarations: vector_VariableDeclarator_ptr::new(),
        }
    }

    pub const kKind: NodeKind = node_kind::kVariableDeclaration;
}

// Fields shared by class declarations and expressions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassData {
    pub name: *mut Identifier,
    pub super_class: *mut Expression,
    pub body: *mut ClassBody,
}

impl ClassData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            name: std::ptr::null_mut::<Identifier>(),
            super_class: std::ptr::null_mut::<Expression>(),
            body: std::ptr::null_mut::<ClassBody>(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassDeclaration {
    pub base_Statement: Statement,
    pub base_ClassData: ClassData,
}

impl ClassDeclaration {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base_Statement: Statement::new(node_kind::kClassDeclaration), base_ClassData: ClassData::new() }
    }

    pub const kKind: NodeKind = node_kind::kClassDeclaration;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Identifier {
    pub base: Expression,
    pub name: string_view,
}

impl Identifier {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(node_kind::kIdentifier), name: string_view::__Cr_new_41bb1() }
    }

    pub const kKind: NodeKind = node_kind::kIdentifier;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivateIdentifier {
    pub base: Expression,
    pub name: string_view,
}

impl PrivateIdentifier {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(node_kind::kPrivateIdentifier), name: string_view::__Cr_new_41bb1() }
    }

    pub const kKind: NodeKind = node_kind::kPrivateIdentifier;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NullLiteral {
    pub base: Expression,
}

impl NullLiteral {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Expression::new(node_kind::kNullLiteral) } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BooleanLiteral {
    pub base: Expression,
    pub value: bool,
}

impl BooleanLiteral {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Expression::new(node_kind::kBooleanLiteral), value: false } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NumericLiteral {
    pub base: Expression,
    pub value: f64,
    pub raw: string_view,
}

impl NumericLiteral {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(node_kind::kNumericLiteral), value: 0.0, raw: string_view::__Cr_new_41bb1() }
    }

    pub const kKind: NodeKind = node_kind::kNumericLiteral;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntLiteral {
    pub base: Expression,
    pub raw: string_view,
}

impl BigIntLiteral {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(node_kind::kBigIntLiteral), raw: string_view::__Cr_new_41bb1() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLiteral {
    pub base: Expression,
    pub value: string,
    pub raw: string_view,
}

impl StringLiteral {
    #[inline]
    pub unsafe fn ctor_StringLiteral_ref(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).value, &raw const (*p1).value);
        (*this).raw = (*p1).raw;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).value); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut Expression) = Expression::new(node_kind::kStringLiteral);
        string::ctor(&raw mut (*this).value);
        (*this).raw = string_view::__Cr_new_41bb1();
    }

    pub const kKind: NodeKind = node_kind::kStringLiteral;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpLiteral {
    pub base: Expression,
    pub pattern: string_view,
    pub regexp_flags: string_view,
}

impl RegExpLiteral {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kRegExpLiteral),
            pattern: string_view::__Cr_new_41bb1(),
            regexp_flags: string_view::__Cr_new_41bb1(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ThisExpression {
    pub base: Expression,
}

impl ThisExpression {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Expression::new(node_kind::kThisExpression) } }

    pub const kKind: NodeKind = node_kind::kThisExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Super {
    pub base: Expression,
}

impl Super {
    #[inline]
    pub unsafe fn new() -> Self { Self { base: Expression::new(node_kind::kSuper) } }

    pub const kKind: NodeKind = node_kind::kSuper;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayExpression {
    pub base: Expression,
    pub elements: vector_Expression_ptr,
}

impl ArrayExpression {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        vector_Expression_ptr::ctor(&raw mut (*this).elements, &raw const (*p1).elements);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Expression_ptr::dtor(&raw mut (*this).elements); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(node_kind::kArrayExpression), elements: vector_Expression_ptr::new() }
    }

    pub const kKind: NodeKind = node_kind::kArrayExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Property {
    pub base: Node,
    pub key: *mut Expression,
    // PrivateIdentifier, or any expr if computed
    pub value: *mut Expression,
    pub property_kind: PropertyKind,
    pub computed: bool,
    pub shorthand: bool,
    pub method: bool,
}

impl Property {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(node_kind::kProperty),
            key: std::ptr::null_mut::<Expression>(),
            value: std::ptr::null_mut::<Expression>(),
            property_kind: property_kind::kInit,
            computed: false,
            shorthand: false,
            method: false,
        }
    }

    pub const kKind: NodeKind = node_kind::kProperty;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectExpression {
    pub base: Expression,
    pub properties: vector_Node_ptr,
}

impl ObjectExpression {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        vector_Node_ptr::ctor(&raw mut (*this).properties, &raw const (*p1).properties);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Node_ptr::dtor(&raw mut (*this).properties); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(node_kind::kObjectExpression), properties: vector_Node_ptr::new() }
    }

    pub const kKind: NodeKind = node_kind::kObjectExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionExpression {
    pub base_Expression: Expression,
    pub base_FunctionData: FunctionData,
}

impl FunctionExpression {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base_Expression;
        FunctionData::ctor(&raw mut (*this).base_FunctionData, &raw const (*p1).base_FunctionData);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FunctionData::dtor(&raw mut (*this).base_FunctionData); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base_Expression: Expression::new(node_kind::kFunctionExpression),
            base_FunctionData: FunctionData::new(),
        }
    }

    pub const kKind: NodeKind = node_kind::kFunctionExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrowFunctionExpression {
    pub base_Expression: Expression,
    pub base_FunctionData: FunctionData,
}

impl ArrowFunctionExpression {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base_Expression;
        FunctionData::ctor(&raw mut (*this).base_FunctionData, &raw const (*p1).base_FunctionData);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { FunctionData::dtor(&raw mut (*this).base_FunctionData); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base_Expression: Expression::new(node_kind::kArrowFunctionExpression),
            base_FunctionData: FunctionData::new(),
        }
    }

    pub const kKind: NodeKind = node_kind::kArrowFunctionExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassExpression {
    pub base_Expression: Expression,
    pub base_ClassData: ClassData,
}

impl ClassExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base_Expression: Expression::new(node_kind::kClassExpression), base_ClassData: ClassData::new() }
    }

    pub const kKind: NodeKind = node_kind::kClassExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UnaryExpression {
    pub base: Expression,
    pub op: UnaryOp,
    pub argument: *mut Expression,
}

impl UnaryExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kUnaryExpression),
            op: unary_op::kMinus,
            argument: std::ptr::null_mut::<Expression>(),
        }
    }

    pub const kKind: NodeKind = node_kind::kUnaryExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct UpdateExpression {
    pub base: Expression,
    pub op: UpdateOp,
    pub prefix: bool,
    pub argument: *mut Expression,
}

impl UpdateExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kUpdateExpression),
            op: update_op::kIncrement,
            prefix: false,
            argument: std::ptr::null_mut::<Expression>(),
        }
    }

    pub const kKind: NodeKind = node_kind::kUpdateExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BinaryExpression {
    pub base: Expression,
    pub op: BinaryOp,
    pub left: *mut Expression,
    pub right: *mut Expression,
}

impl BinaryExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kBinaryExpression),
            op: binary_op::kAdd,
            left: std::ptr::null_mut::<Expression>(),
            right: std::ptr::null_mut::<Expression>(),
        }
    }

    pub const kKind: NodeKind = node_kind::kBinaryExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct LogicalExpression {
    pub base: Expression,
    pub op: LogicalOp,
    pub left: *mut Expression,
    pub right: *mut Expression,
}

impl LogicalExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kLogicalExpression),
            op: logical_op::kAnd,
            left: std::ptr::null_mut::<Expression>(),
            right: std::ptr::null_mut::<Expression>(),
        }
    }

    pub const kKind: NodeKind = node_kind::kLogicalExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssignmentExpression {
    pub base: Expression,
    pub op: AssignOp,
    pub left: *mut Expression,
    pub right: *mut Expression,
}

impl AssignmentExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kAssignmentExpression),
            op: assign_op::kAssign,
            left: std::ptr::null_mut::<Expression>(),
            right: std::ptr::null_mut::<Expression>(),
        }
    }

    pub const kKind: NodeKind = node_kind::kAssignmentExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MemberExpression {
    pub base: Expression,
    pub object: *mut Expression,
    pub property: *mut Expression,
    pub computed: bool,
    pub optional: bool,
}

impl MemberExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kMemberExpression),
            object: std::ptr::null_mut::<Expression>(),
            property: std::ptr::null_mut::<Expression>(),
            computed: false,
            optional: false,
        }
    }

    pub const kKind: NodeKind = node_kind::kMemberExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ConditionalExpression {
    pub base: Expression,
    pub test: *mut Expression,
    pub consequent: *mut Expression,
    pub alternate: *mut Expression,
}

impl ConditionalExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kConditionalExpression),
            test: std::ptr::null_mut::<Expression>(),
            consequent: std::ptr::null_mut::<Expression>(),
            alternate: std::ptr::null_mut::<Expression>(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct CallExpression {
    pub base: Expression,
    pub callee: *mut Expression,
    pub arguments: vector_Expression_ptr,
    pub optional: bool,
}

impl CallExpression {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        (*this).callee = (*p1).callee;
        vector_Expression_ptr::ctor(&raw mut (*this).arguments, &raw const (*p1).arguments);
        (*this).optional = (*p1).optional;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Expression_ptr::dtor(&raw mut (*this).arguments); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kCallExpression),
            callee: std::ptr::null_mut::<Expression>(),
            arguments: vector_Expression_ptr::new(),
            optional: false,
        }
    }

    pub const kKind: NodeKind = node_kind::kCallExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct NewExpression {
    pub base: Expression,
    pub callee: *mut Expression,
    pub arguments: vector_Expression_ptr,
}

impl NewExpression {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        (*this).callee = (*p1).callee;
        vector_Expression_ptr::ctor(&raw mut (*this).arguments, &raw const (*p1).arguments);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Expression_ptr::dtor(&raw mut (*this).arguments); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kNewExpression),
            callee: std::ptr::null_mut::<Expression>(),
            arguments: vector_Expression_ptr::new(),
        }
    }

    pub const kKind: NodeKind = node_kind::kNewExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceExpression {
    pub base: Expression,
    pub expressions: vector_Expression_ptr,
}

impl SequenceExpression {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        vector_Expression_ptr::ctor(&raw mut (*this).expressions, &raw const (*p1).expressions);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Expression_ptr::dtor(&raw mut (*this).expressions); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(node_kind::kSequenceExpression), expressions: vector_Expression_ptr::new() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YieldExpression {
    pub base: Expression,
    pub argument: *mut Expression,
    pub delegate: bool,
}

impl YieldExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kYieldExpression),
            argument: std::ptr::null_mut::<Expression>(),
            delegate: false,
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AwaitExpression {
    pub base: Expression,
    pub argument: *mut Expression,
}

impl AwaitExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(node_kind::kAwaitExpression), argument: std::ptr::null_mut::<Expression>() }
    }

    pub const kKind: NodeKind = node_kind::kAwaitExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateElement {
    pub base: Node,
    pub raw: string_view,
    pub cooked: string,
    pub cooked_valid: bool,
    pub tail: bool,
}

impl TemplateElement {
    #[inline]
    pub unsafe fn ctor_TemplateElement_ref(this: *mut Self, p1: *const Self) {
        *(this as *mut Node) = (*p1).base;
        (*this).raw = (*p1).raw;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).cooked, &raw const (*p1).cooked);
        (*this).cooked_valid = (*p1).cooked_valid;
        (*this).tail = (*p1).tail;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::dtor(&raw mut (*this).cooked); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut Node) = Node::new(node_kind::kTemplateElement);
        (*this).raw = string_view::__Cr_new_41bb1();
        string::ctor(&raw mut (*this).cooked);
        (*this).cooked_valid = true;
        (*this).tail = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateLiteral {
    pub base: Expression,
    pub quasis: vector_TemplateElement_ptr,
    pub expressions: vector_Expression_ptr,
}

impl TemplateLiteral {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        vector_TemplateElement_ptr::ctor(&raw mut (*this).quasis, &raw const (*p1).quasis);
        vector_Expression_ptr::ctor(&raw mut (*this).expressions, &raw const (*p1).expressions);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_Expression_ptr::dtor(&raw mut (*this).expressions);
        vector_TemplateElement_ptr::dtor(&raw mut (*this).quasis);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kTemplateLiteral),
            quasis: vector_TemplateElement_ptr::new(),
            expressions: vector_Expression_ptr::new(),
        }
    }

    pub const kKind: NodeKind = node_kind::kTemplateLiteral;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TaggedTemplateExpression {
    pub base: Expression,
    pub tag: *mut Expression,
    pub quasi: *mut TemplateLiteral,
}

impl TaggedTemplateExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kTaggedTemplateExpression),
            tag: std::ptr::null_mut::<Expression>(),
            quasi: std::ptr::null_mut::<TemplateLiteral>(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MetaProperty {
    pub base: Expression,
    pub meta_kind: MetaPropertyKind,
}

impl MetaProperty {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(node_kind::kMetaProperty), meta_kind: meta_property_kind::kNewTarget }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ImportExpression {
    pub base: Expression,
    pub source: *mut Expression,
    pub options: *mut Expression,
    // `import.defer(...)` (deferred import evaluation proposal).
    pub is_defer: bool,
}

impl ImportExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kImportExpression),
            source: std::ptr::null_mut::<Expression>(),
            options: std::ptr::null_mut::<Expression>(),
            is_defer: false,
        }
    }

    pub const kKind: NodeKind = node_kind::kImportExpression;
}

// Wraps an optional chain (`a?.b.c`) so that short-circuiting extent and
// parenthesization are explicit.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChainExpression {
    pub base: Expression,
    pub expression: *mut Expression,
}

impl ChainExpression {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(node_kind::kChainExpression), expression: std::ptr::null_mut::<Expression>() }
    }

    pub const kKind: NodeKind = node_kind::kChainExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SpreadElement {
    pub base: Expression,
    pub argument: *mut Expression,
}

impl SpreadElement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(node_kind::kSpreadElement), argument: std::ptr::null_mut::<Expression>() }
    }

    pub const kKind: NodeKind = node_kind::kSpreadElement;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ObjectPattern {
    pub base: Expression,
    pub properties: vector_Node_ptr,
}

impl ObjectPattern {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        vector_Node_ptr::ctor(&raw mut (*this).properties, &raw const (*p1).properties);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Node_ptr::dtor(&raw mut (*this).properties); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(node_kind::kObjectPattern), properties: vector_Node_ptr::new() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayPattern {
    pub base: Expression,
    pub elements: vector_Expression_ptr,
}

impl ArrayPattern {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        vector_Expression_ptr::ctor(&raw mut (*this).elements, &raw const (*p1).elements);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Expression_ptr::dtor(&raw mut (*this).elements); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(node_kind::kArrayPattern), elements: vector_Expression_ptr::new() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RestElement {
    pub base: Expression,
    pub argument: *mut Expression,
}

impl RestElement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(node_kind::kRestElement), argument: std::ptr::null_mut::<Expression>() }
    }

    pub const kKind: NodeKind = node_kind::kRestElement;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct AssignmentPattern {
    pub base: Expression,
    pub left: *mut Expression,
    pub right: *mut Expression,
}

impl AssignmentPattern {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kAssignmentPattern),
            left: std::ptr::null_mut::<Expression>(),
            right: std::ptr::null_mut::<Expression>(),
        }
    }

    pub const kKind: NodeKind = node_kind::kAssignmentPattern;
}

// `%Name(args)` with --allow-natives-syntax.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeCallExpression {
    pub base: Expression,
    pub name: string_view,
    pub arguments: vector_Expression_ptr,
}

impl NativeCallExpression {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        (*this).name = (*p1).name;
        vector_Expression_ptr::ctor(&raw mut (*this).arguments, &raw const (*p1).arguments);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Expression_ptr::dtor(&raw mut (*this).arguments); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kNativeCallExpression),
            name: string_view::__Cr_new_41bb1(),
            arguments: vector_Expression_ptr::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct MethodDefinition {
    pub base: Node,
    pub key: *mut Expression,
    pub value: *mut FunctionExpression,
    pub method_kind: MethodKind,
    pub computed: bool,
    pub is_static: bool,
}

impl MethodDefinition {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(node_kind::kMethodDefinition),
            key: std::ptr::null_mut::<Expression>(),
            value: std::ptr::null_mut::<FunctionExpression>(),
            method_kind: method_kind::kMethod,
            computed: false,
            is_static: false,
        }
    }

    pub const kKind: NodeKind = node_kind::kMethodDefinition;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PropertyDefinition {
    pub base: Node,
    pub key: *mut Expression,
    pub value: *mut Expression,
    pub computed: bool,
    pub is_static: bool,
    // `accessor x = 1;` auto-accessor (decorators proposal, --js-decorators).
    pub is_auto_accessor: bool,
}

impl PropertyDefinition {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(node_kind::kPropertyDefinition),
            key: std::ptr::null_mut::<Expression>(),
            value: std::ptr::null_mut::<Expression>(),
            computed: false,
            is_static: false,
            is_auto_accessor: false,
        }
    }

    pub const kKind: NodeKind = node_kind::kPropertyDefinition;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StaticBlock {
    pub base: Node,
    pub body: vector_Statement_ptr,
}

impl StaticBlock {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Node) = (*p1).base;
        vector_Statement_ptr::ctor(&raw mut (*this).body, &raw const (*p1).body);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Statement_ptr::dtor(&raw mut (*this).body); }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: Node::new(node_kind::kStaticBlock), body: vector_Statement_ptr::new() } }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassBody {
    pub base: Node,
    pub members: vector_Node_ptr,
}

impl ClassBody {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Node) = (*p1).base;
        vector_Node_ptr::ctor(&raw mut (*this).members, &raw const (*p1).members);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_Node_ptr::dtor(&raw mut (*this).members); }

    #[inline]
    pub unsafe fn new() -> Self { Self { base: Node::new(node_kind::kClassBody), members: vector_Node_ptr::new() } }

    pub const kKind: NodeKind = node_kind::kClassBody;
}

// Calls `f(Node*)` for every non-null child, in source order.
pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_519ca(node: *mut Node, f: *mut DumpTree_Lambda) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_48c07(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_d43d8 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_3bfc9(node: *mut Node, f: *mut Renumber_Lambda) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_70525(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_54107 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_c3c7f(
    node: *mut Node,
    f: *mut Builder_BuildParentMap_Lambda_call_Lambda,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_dc908(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_59132 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_34d7b(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_Lambda_759_0a935,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_d1eeb(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_9348f { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_5ec06(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_ref_Lambda_759_e4171,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_f5f15(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_dba16 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_63ab9(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_Lambda_759_c25fc,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_0433c(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_94e07 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_c8f25(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_ref_Lambda_759_07cae,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_b285c(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_f1325 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_ef422(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_Lambda_759_adc25,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_86ffb(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_08404 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_282e1(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_ref_Lambda_759_858d9,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_ebdaf(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_0ad3b { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_07459(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_ref_Lambda_759_4d7f4,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_b298e(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_a1d01 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_e1be2(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_Lambda_759_cbd86,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_86622(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_f55c4 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_b3c7d(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_ref_Lambda_759_0ca92,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_d5708(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_e3e0e { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_654c2(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_ref_Lambda_759_e4c45,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_27cbb(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_5be74 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_cbd37(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_ref_Lambda_759_2b536,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_afb17(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_e83cd { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_7a04a(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_ref_Lambda_759_b40c4,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_88dde(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_68c59 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_0b1da(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_ref_Lambda_759_b04ce,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_5b362(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_3e7ff { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_89898(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_ref_Lambda_759_1b80a,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_28d76(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_e41c4 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_4e95f(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_Lambda_759_49add,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_c98b8(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_c0327 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_1e55d(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_Lambda_759_07b6a,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_96b10(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_2218a { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_e0658(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_Lambda_759_bef79,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_7d795(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_2f482 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_41628(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_ref_Lambda_759_9c574,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_cacc4(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_c1f77 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_d19e8(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_Lambda_759_faa24,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_90b8b(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_2a084 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_e992f(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_ref_Lambda_759_cdf7d,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_d57a4(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_b5072 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_26448(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_Lambda_759_d0c1c,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_8673d(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_d6899 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_244f1(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_Lambda_759_292e5,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_1bb4b(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_86960 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_3e350(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_Lambda_759_ac88b,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_d82da(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_1d360 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_07f95(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_Lambda_759_4e154,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_d58b0(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_c64dd { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_30cad(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_Lambda_759_d2cc0,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_8cc7f(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_8c554 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_6b5a1(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_Lambda_759_249ce,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_65cc6(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_0d011 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_07560(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_ref_Lambda_759_4bcb8,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_bf992(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_b1fa1 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_c968d(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_Lambda_759_9dca0,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_03696(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_137ab { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_7cdb3(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_ref_Lambda_759_8dae9,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_9908d(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_61b1f { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_62747(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_ref_Lambda_759_71365,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_6922a(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_40b1b { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_be164(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_ref_Lambda_759_ec891,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_93b69(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_b7fc5 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_a8c8a(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_ref_Lambda_759_58d3b,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_91b30(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_e2976 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_d4404(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_ref_Lambda_759_75b9a,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_517a1(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_ff21f { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_25a71(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_Lambda_759_27e6b,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_23b76(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_db6c8 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_b0353(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_ref_Lambda_759_6cce2,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_a8591(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_085de { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_357e3(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_Lambda_759_c5257,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_010cc(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_574e4 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_22645(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_ref_Lambda_759_8cfbe,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_aa807(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_118d6 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_927ca(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_Lambda_759_367e5,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_031fa(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_df4b5 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_53d05(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_Lambda_759_7a138,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_a174d(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_221f4 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_940ce(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_Lambda_759_7fb3f,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_ecc51(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_f60e9 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_998be(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_ref_Lambda_759_716de,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_d3645(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_ad320 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_95f83(
    node: *mut Node,
    f: *mut fast_Walk_Lambda_Lambda_759_37c59,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_61639(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_7b6e3 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_e0fa2(
    node: *mut Node,
    f: *mut ScopeBuilder_FillMissingScopes_Lambda_call_Lambda,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_79666(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_8b2d0 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_e62bc(
    node: *mut Node,
    f: *mut RequirementsAnalyzer_Visit_Lambda_161,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_66b52(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_a8d41 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_3fceb(
    node: *mut Node,
    f: *mut RequirementsAnalyzer_Visit_Lambda_171,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_b487f(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_2114c { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_fd196(
    node: *mut Node,
    f: *mut RequirementsAnalyzer_Visit_Lambda_191,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_5d9a1(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_fe3aa { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_15549(
    node: *mut Node,
    f: *mut RequirementsAnalyzer_Visit_Lambda_196,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_972c6(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_bdc7d { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_c6027(
    node: *mut Node,
    f: *mut RequirementsAnalyzer_Visit_Lambda_204,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_9994a(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_8fb2d { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_82d65(
    node: *mut Node,
    f: *mut RequirementsAnalyzer_Visit_Lambda_209,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_7df8a(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_17e4d { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_cefca(
    node: *mut Node,
    f: *mut ParallelWalk_Lambda_ref_Lambda_277,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_fbc7d(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_c0110 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_23858(
    node: *mut Node,
    f: *mut ParallelWalk_Lambda_Lambda_277,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_286a4(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_f4f45 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_60cad(
    node: *mut Node,
    f: *mut ParallelWalk_Lambda_Lambda_278,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_7dbf6(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_d8365 { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_69f76(
    node: *mut Node,
    f: *mut ParallelWalk_Lambda_ref_Lambda_278,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_c132f(
        node,
        &mut fast_ForEachChild_Lambda_Lambda_742_46131 { f },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_9348f {
    pub f: *mut fast_Walk_Lambda_Lambda_759_0a935,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_dba16 {
    pub f: *mut fast_Walk_Lambda_ref_Lambda_759_e4171,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_94e07 {
    pub f: *mut fast_Walk_Lambda_Lambda_759_c25fc,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_d43d8 {
    pub f: *mut DumpTree_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_f1325 {
    pub f: *mut fast_Walk_Lambda_ref_Lambda_759_07cae,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_08404 {
    pub f: *mut fast_Walk_Lambda_Lambda_759_adc25,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_0ad3b {
    pub f: *mut fast_Walk_Lambda_ref_Lambda_759_858d9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_a1d01 {
    pub f: *mut fast_Walk_Lambda_ref_Lambda_759_4d7f4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_f55c4 {
    pub f: *mut fast_Walk_Lambda_Lambda_759_cbd86,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_e3e0e {
    pub f: *mut fast_Walk_Lambda_ref_Lambda_759_0ca92,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_5be74 {
    pub f: *mut fast_Walk_Lambda_ref_Lambda_759_e4c45,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_e83cd {
    pub f: *mut fast_Walk_Lambda_ref_Lambda_759_2b536,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_68c59 {
    pub f: *mut fast_Walk_Lambda_ref_Lambda_759_b40c4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_3e7ff {
    pub f: *mut fast_Walk_Lambda_ref_Lambda_759_b04ce,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_e41c4 {
    pub f: *mut fast_Walk_Lambda_ref_Lambda_759_1b80a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_c0327 {
    pub f: *mut fast_Walk_Lambda_Lambda_759_49add,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_2218a {
    pub f: *mut fast_Walk_Lambda_Lambda_759_07b6a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_2f482 {
    pub f: *mut fast_Walk_Lambda_Lambda_759_bef79,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_c1f77 {
    pub f: *mut fast_Walk_Lambda_ref_Lambda_759_9c574,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_2a084 {
    pub f: *mut fast_Walk_Lambda_Lambda_759_faa24,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_b5072 {
    pub f: *mut fast_Walk_Lambda_ref_Lambda_759_cdf7d,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_d6899 {
    pub f: *mut fast_Walk_Lambda_Lambda_759_d0c1c,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_d8365 {
    pub f: *mut ParallelWalk_Lambda_Lambda_278,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_59132 {
    pub f: *mut Builder_BuildParentMap_Lambda_call_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_86960 {
    pub f: *mut fast_Walk_Lambda_Lambda_759_292e5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_1d360 {
    pub f: *mut fast_Walk_Lambda_Lambda_759_ac88b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_c64dd {
    pub f: *mut fast_Walk_Lambda_Lambda_759_4e154,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_8c554 {
    pub f: *mut fast_Walk_Lambda_Lambda_759_d2cc0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_bdc7d {
    pub f: *mut RequirementsAnalyzer_Visit_Lambda_196,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_54107 {
    pub f: *mut Renumber_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_0d011 {
    pub f: *mut fast_Walk_Lambda_Lambda_759_249ce,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_46131 {
    pub f: *mut ParallelWalk_Lambda_ref_Lambda_278,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_b1fa1 {
    pub f: *mut fast_Walk_Lambda_ref_Lambda_759_4bcb8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_137ab {
    pub f: *mut fast_Walk_Lambda_Lambda_759_9dca0,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_61b1f {
    pub f: *mut fast_Walk_Lambda_ref_Lambda_759_8dae9,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_a8d41 {
    pub f: *mut RequirementsAnalyzer_Visit_Lambda_161,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_40b1b {
    pub f: *mut fast_Walk_Lambda_ref_Lambda_759_71365,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_b7fc5 {
    pub f: *mut fast_Walk_Lambda_ref_Lambda_759_ec891,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_e2976 {
    pub f: *mut fast_Walk_Lambda_ref_Lambda_759_58d3b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_ff21f {
    pub f: *mut fast_Walk_Lambda_ref_Lambda_759_75b9a,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_db6c8 {
    pub f: *mut fast_Walk_Lambda_Lambda_759_27e6b,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_c0110 {
    pub f: *mut ParallelWalk_Lambda_ref_Lambda_277,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_085de {
    pub f: *mut fast_Walk_Lambda_ref_Lambda_759_6cce2,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_574e4 {
    pub f: *mut fast_Walk_Lambda_Lambda_759_c5257,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_8b2d0 {
    pub f: *mut ScopeBuilder_FillMissingScopes_Lambda_call_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_118d6 {
    pub f: *mut fast_Walk_Lambda_ref_Lambda_759_8cfbe,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_fe3aa {
    pub f: *mut RequirementsAnalyzer_Visit_Lambda_191,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_df4b5 {
    pub f: *mut fast_Walk_Lambda_Lambda_759_367e5,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_221f4 {
    pub f: *mut fast_Walk_Lambda_Lambda_759_7a138,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_f60e9 {
    pub f: *mut fast_Walk_Lambda_Lambda_759_7fb3f,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_ad320 {
    pub f: *mut fast_Walk_Lambda_ref_Lambda_759_716de,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_f4f45 {
    pub f: *mut ParallelWalk_Lambda_Lambda_277,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_8fb2d {
    pub f: *mut RequirementsAnalyzer_Visit_Lambda_204,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_17e4d {
    pub f: *mut RequirementsAnalyzer_Visit_Lambda_209,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_2114c {
    pub f: *mut RequirementsAnalyzer_Visit_Lambda_171,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_ForEachChild_Lambda_Lambda_742_7b6e3 {
    pub f: *mut fast_Walk_Lambda_Lambda_759_37c59,
}

impl fast_ForEachChild_Lambda_Lambda_742_d43d8 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            DumpTree_Lambda::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_54107 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Renumber_Lambda::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_59132 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Builder_BuildParentMap_Lambda_call_Lambda::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_94e07 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_Lambda_759_c25fc::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_b1fa1 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_ref_Lambda_759_4bcb8::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_dba16 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_ref_Lambda_759_e4171::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_df4b5 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_Lambda_759_367e5::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_221f4 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_Lambda_759_7a138::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_e3e0e {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_ref_Lambda_759_0ca92::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_2218a {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_Lambda_759_07b6a::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_e2976 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_ref_Lambda_759_58d3b::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_f1325 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_ref_Lambda_759_07cae::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_a1d01 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_ref_Lambda_759_4d7f4::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_574e4 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_Lambda_759_c5257::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_8c554 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_Lambda_759_d2cc0::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_7b6e3 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_Lambda_759_37c59::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_c0327 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_Lambda_759_49add::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_118d6 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_ref_Lambda_759_8cfbe::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_0ad3b {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_ref_Lambda_759_858d9::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_c1f77 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_ref_Lambda_759_9c574::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_ff21f {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_ref_Lambda_759_75b9a::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_86960 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_Lambda_759_292e5::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_f60e9 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_Lambda_759_7fb3f::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_68c59 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_ref_Lambda_759_b40c4::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_1d360 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_Lambda_759_ac88b::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_db6c8 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_Lambda_759_27e6b::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_f55c4 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_Lambda_759_cbd86::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_d6899 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_Lambda_759_d0c1c::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_085de {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_ref_Lambda_759_6cce2::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_c64dd {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_Lambda_759_4e154::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_e83cd {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_ref_Lambda_759_2b536::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_e41c4 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_ref_Lambda_759_1b80a::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_40b1b {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_ref_Lambda_759_71365::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_61b1f {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_ref_Lambda_759_8dae9::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_0d011 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_Lambda_759_249ce::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_5be74 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_ref_Lambda_759_e4c45::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_b7fc5 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_ref_Lambda_759_ec891::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_ad320 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_ref_Lambda_759_716de::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_9348f {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_Lambda_759_0a935::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_b5072 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_ref_Lambda_759_cdf7d::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_137ab {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_Lambda_759_9dca0::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_3e7ff {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_ref_Lambda_759_b04ce::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_2f482 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_Lambda_759_bef79::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_2a084 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_Lambda_759_faa24::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_08404 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            fast_Walk_Lambda_Lambda_759_adc25::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_8b2d0 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            ScopeBuilder_FillMissingScopes_Lambda_call_Lambda::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_a8d41 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            RequirementsAnalyzer_Visit_Lambda_161::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_2114c {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            RequirementsAnalyzer_Visit_Lambda_171::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_fe3aa {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            RequirementsAnalyzer_Visit_Lambda_191::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_bdc7d {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            RequirementsAnalyzer_Visit_Lambda_196::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_8fb2d {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            RequirementsAnalyzer_Visit_Lambda_204::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_17e4d {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            RequirementsAnalyzer_Visit_Lambda_209::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_c0110 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            ParallelWalk_Lambda_ref_Lambda_277::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_f4f45 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            ParallelWalk_Lambda_Lambda_277::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_46131 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            ParallelWalk_Lambda_ref_Lambda_278::call((*this).f, *slot);
        }
    }
}

impl fast_ForEachChild_Lambda_Lambda_742_d8365 {
    #[inline]
    pub unsafe fn call(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            ParallelWalk_Lambda_Lambda_278::call((*this).f, *slot);
        }
    }
}

// Pre-order traversal of the whole subtree; `f(Node*)` returns false to skip
// the node's children.
pub unsafe fn fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_33354(node: *mut Node, f: *mut GeneratedKinds_Lambda) {
    if node.is_null() {
        return;
    }
    if !GeneratedKinds_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_89898(node, &mut fast_Walk_Lambda_ref_Lambda_759_1b80a { f });
}

pub unsafe fn fast_Walk_Lambda_Node_ptr_Lambda_ref_752_817bc(node: *mut Node, f: *mut GeneratedKinds_Lambda) {
    if node.is_null() {
        return;
    }
    if !GeneratedKinds_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_26448(node, &mut fast_Walk_Lambda_Lambda_759_d0c1c { f });
}

pub unsafe fn fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_8bc7c(node: *mut Node, f: *mut Anchor_Lambda) {
    if node.is_null() {
        return;
    }
    if !Anchor_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_b0353(node, &mut fast_Walk_Lambda_ref_Lambda_759_6cce2 { f });
}

pub unsafe fn fast_Walk_Lambda_Node_ptr_Lambda_ref_752_1c822(node: *mut Node, f: *mut Anchor_Lambda) {
    if node.is_null() {
        return;
    }
    if !Anchor_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_25a71(node, &mut fast_Walk_Lambda_Lambda_759_27e6b { f });
}

pub unsafe fn fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_c3063(
    node: *mut Node,
    f: *mut Builder_EscapingBindings_Lambda_1173,
) {
    if node.is_null() {
        return;
    }
    if !Builder_EscapingBindings_Lambda_1173::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_07560(node, &mut fast_Walk_Lambda_ref_Lambda_759_4bcb8 { f });
}

pub unsafe fn fast_Walk_Lambda_Node_ptr_Lambda_ref_752_7818e(
    node: *mut Node,
    f: *mut Builder_EscapingBindings_Lambda_1173,
) {
    if node.is_null() {
        return;
    }
    if !Builder_EscapingBindings_Lambda_1173::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_07f95(node, &mut fast_Walk_Lambda_Lambda_759_4e154 { f });
}

pub unsafe fn fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_6fa08(
    node: *mut Node,
    f: *mut Builder_BuildParentMap_Lambda,
) {
    if node.is_null() {
        return;
    }
    if !Builder_BuildParentMap_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_0b1da(node, &mut fast_Walk_Lambda_ref_Lambda_759_b04ce { f });
}

pub unsafe fn fast_Walk_Lambda_Node_ptr_Lambda_ref_752_7506a(node: *mut Node, f: *mut Builder_BuildParentMap_Lambda) {
    if node.is_null() {
        return;
    }
    if !Builder_BuildParentMap_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_940ce(node, &mut fast_Walk_Lambda_Lambda_759_7fb3f { f });
}

pub unsafe fn fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_54004(
    node: *mut Node,
    f: *mut redline_Builder_ForEachStatementList_Lambda_Lambda_172_221b8,
) {
    if node.is_null() {
        return;
    }
    if !redline_Builder_ForEachStatementList_Lambda_Lambda_172_221b8::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_22645(node, &mut fast_Walk_Lambda_ref_Lambda_759_8cfbe { f });
}

pub unsafe fn fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_5a8a3(
    node: *mut Node,
    f: *mut redline_Builder_ForEachStatementList_Lambda_Lambda_172_d89f4,
) {
    if node.is_null() {
        return;
    }
    if !redline_Builder_ForEachStatementList_Lambda_Lambda_172_d89f4::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_5ec06(node, &mut fast_Walk_Lambda_ref_Lambda_759_e4171 { f });
}

pub unsafe fn fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_5b3c1(
    node: *mut Node,
    f: *mut redline_Builder_ForEachStatementList_Lambda_Lambda_172_52818,
) {
    if node.is_null() {
        return;
    }
    if !redline_Builder_ForEachStatementList_Lambda_Lambda_172_52818::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_be164(node, &mut fast_Walk_Lambda_ref_Lambda_759_ec891 { f });
}

pub unsafe fn fast_Walk_Lambda_Node_ptr_Lambda_ref_752_5037c(
    node: *mut Node,
    f: *mut redline_Builder_ForEachStatementList_Lambda_Lambda_172_221b8,
) {
    if node.is_null() {
        return;
    }
    if !redline_Builder_ForEachStatementList_Lambda_Lambda_172_221b8::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_1e55d(node, &mut fast_Walk_Lambda_Lambda_759_07b6a { f });
}

pub unsafe fn fast_Walk_Lambda_Node_ptr_Lambda_ref_752_4f9e4(
    node: *mut Node,
    f: *mut redline_Builder_ForEachStatementList_Lambda_Lambda_172_d89f4,
) {
    if node.is_null() {
        return;
    }
    if !redline_Builder_ForEachStatementList_Lambda_Lambda_172_d89f4::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_53d05(node, &mut fast_Walk_Lambda_Lambda_759_7a138 { f });
}

pub unsafe fn fast_Walk_Lambda_Node_ptr_Lambda_ref_752_4077d(
    node: *mut Node,
    f: *mut redline_Builder_ForEachStatementList_Lambda_Lambda_172_52818,
) {
    if node.is_null() {
        return;
    }
    if !redline_Builder_ForEachStatementList_Lambda_Lambda_172_52818::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_95f83(node, &mut fast_Walk_Lambda_Lambda_759_37c59 { f });
}

pub unsafe fn fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_a02ff(node: *mut Node, f: *mut Builder_MemberSlots_Lambda) {
    if node.is_null() {
        return;
    }
    if !Builder_MemberSlots_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_e992f(node, &mut fast_Walk_Lambda_ref_Lambda_759_cdf7d { f });
}

pub unsafe fn fast_Walk_Lambda_Node_ptr_Lambda_ref_752_2600e(node: *mut Node, f: *mut Builder_MemberSlots_Lambda) {
    if node.is_null() {
        return;
    }
    if !Builder_MemberSlots_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_357e3(node, &mut fast_Walk_Lambda_Lambda_759_c5257 { f });
}

pub unsafe fn fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_7e062(node: *mut Node, f: *mut Builder_Collect_Lambda) {
    if node.is_null() {
        return;
    }
    if !Builder_Collect_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_a8c8a(node, &mut fast_Walk_Lambda_ref_Lambda_759_58d3b { f });
}

pub unsafe fn fast_Walk_Lambda_Node_ptr_Lambda_ref_752_46d66(node: *mut Node, f: *mut Builder_Collect_Lambda) {
    if node.is_null() {
        return;
    }
    if !Builder_Collect_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_c968d(node, &mut fast_Walk_Lambda_Lambda_759_9dca0 { f });
}

pub unsafe fn fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_e2f99(
    node: *mut Node,
    f: *mut Builder_ValueExpressions_Lambda,
) {
    if node.is_null() {
        return;
    }
    if !Builder_ValueExpressions_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_c8f25(node, &mut fast_Walk_Lambda_ref_Lambda_759_07cae { f });
}

pub unsafe fn fast_Walk_Lambda_Node_ptr_Lambda_ref_752_7bc66(node: *mut Node, f: *mut Builder_ValueExpressions_Lambda) {
    if node.is_null() {
        return;
    }
    if !Builder_ValueExpressions_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_63ab9(node, &mut fast_Walk_Lambda_Lambda_759_c25fc { f });
}

pub unsafe fn fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_6eb06(node: *mut Node, f: *mut CountNodes_Lambda) {
    if node.is_null() {
        return;
    }
    if !CountNodes_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_654c2(node, &mut fast_Walk_Lambda_ref_Lambda_759_e4c45 { f });
}

pub unsafe fn fast_Walk_Lambda_Node_ptr_Lambda_ref_752_a77de(node: *mut Node, f: *mut CountNodes_Lambda) {
    if node.is_null() {
        return;
    }
    if !CountNodes_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_34d7b(node, &mut fast_Walk_Lambda_Lambda_759_0a935 { f });
}

pub unsafe fn fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_45838(
    node: *mut Node,
    f: *mut ScopeBuilder_FillMissingScopes_Lambda,
) {
    if node.is_null() {
        return;
    }
    if !ScopeBuilder_FillMissingScopes_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_41628(node, &mut fast_Walk_Lambda_ref_Lambda_759_9c574 { f });
}

pub unsafe fn fast_Walk_Lambda_Node_ptr_Lambda_ref_752_ec2e8(
    node: *mut Node,
    f: *mut ScopeBuilder_FillMissingScopes_Lambda,
) {
    if node.is_null() {
        return;
    }
    if !ScopeBuilder_FillMissingScopes_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_30cad(node, &mut fast_Walk_Lambda_Lambda_759_d2cc0 { f });
}

pub unsafe fn fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_b4031(node: *mut Node, f: *mut Tree_FindNode_Lambda) {
    if node.is_null() {
        return;
    }
    if !Tree_FindNode_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_cbd37(node, &mut fast_Walk_Lambda_ref_Lambda_759_2b536 { f });
}

pub unsafe fn fast_Walk_Lambda_Node_ptr_Lambda_ref_752_ae01d(node: *mut Node, f: *mut Tree_FindNode_Lambda) {
    if node.is_null() {
        return;
    }
    if !Tree_FindNode_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_e0658(node, &mut fast_Walk_Lambda_Lambda_759_bef79 { f });
}

pub unsafe fn fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_82109(node: *mut Node, f: *mut Mentions_Lambda) {
    if node.is_null() {
        return;
    }
    if !Mentions_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_7a04a(node, &mut fast_Walk_Lambda_ref_Lambda_759_b40c4 { f });
}

pub unsafe fn fast_Walk_Lambda_Node_ptr_Lambda_ref_752_33916(node: *mut Node, f: *mut Mentions_Lambda) {
    if node.is_null() {
        return;
    }
    if !Mentions_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_4e95f(node, &mut fast_Walk_Lambda_Lambda_759_49add { f });
}

pub unsafe fn fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_ecc0e(
    node: *mut Node,
    f: *mut SpliceMutator_Splice_Lambda_2151,
) {
    if node.is_null() {
        return;
    }
    if !SpliceMutator_Splice_Lambda_2151::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_d4404(node, &mut fast_Walk_Lambda_ref_Lambda_759_75b9a { f });
}

pub unsafe fn fast_Walk_Lambda_Node_ptr_Lambda_ref_752_11f0e(
    node: *mut Node,
    f: *mut SpliceMutator_Splice_Lambda_2151,
) {
    if node.is_null() {
        return;
    }
    if !SpliceMutator_Splice_Lambda_2151::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_244f1(node, &mut fast_Walk_Lambda_Lambda_759_292e5 { f });
}

pub unsafe fn fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_14d83(
    node: *mut Node,
    f: *mut SpliceMutator_Splice_Lambda_2158,
) {
    if node.is_null() {
        return;
    }
    if !SpliceMutator_Splice_Lambda_2158::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_998be(node, &mut fast_Walk_Lambda_ref_Lambda_759_716de { f });
}

pub unsafe fn fast_Walk_Lambda_Node_ptr_Lambda_ref_752_9f28f(
    node: *mut Node,
    f: *mut SpliceMutator_Splice_Lambda_2158,
) {
    if node.is_null() {
        return;
    }
    if !SpliceMutator_Splice_Lambda_2158::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_927ca(node, &mut fast_Walk_Lambda_Lambda_759_367e5 { f });
}

pub unsafe fn fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_f5790(
    node: *mut Node,
    f: *mut SpliceMutator_Splice_Lambda_2199,
) {
    if node.is_null() {
        return;
    }
    if !SpliceMutator_Splice_Lambda_2199::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_07459(node, &mut fast_Walk_Lambda_ref_Lambda_759_4d7f4 { f });
}

pub unsafe fn fast_Walk_Lambda_Node_ptr_Lambda_ref_752_3ea31(
    node: *mut Node,
    f: *mut SpliceMutator_Splice_Lambda_2199,
) {
    if node.is_null() {
        return;
    }
    if !SpliceMutator_Splice_Lambda_2199::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_3e350(node, &mut fast_Walk_Lambda_Lambda_759_ac88b { f });
}

pub unsafe fn fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_50863(
    node: *mut Node,
    f: *mut SpliceMutator_Splice_Lambda_2224,
) {
    if node.is_null() {
        return;
    }
    if !SpliceMutator_Splice_Lambda_2224::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_7cdb3(node, &mut fast_Walk_Lambda_ref_Lambda_759_8dae9 { f });
}

pub unsafe fn fast_Walk_Lambda_Node_ptr_Lambda_ref_752_cfa74(
    node: *mut Node,
    f: *mut SpliceMutator_Splice_Lambda_2224,
) {
    if node.is_null() {
        return;
    }
    if !SpliceMutator_Splice_Lambda_2224::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_ef422(node, &mut fast_Walk_Lambda_Lambda_759_adc25 { f });
}

pub unsafe fn fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_3685a(
    node: *mut Node,
    f: *mut SpliceMutator_Splice_Lambda_2246,
) {
    if node.is_null() {
        return;
    }
    if !SpliceMutator_Splice_Lambda_2246::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_282e1(node, &mut fast_Walk_Lambda_ref_Lambda_759_858d9 { f });
}

pub unsafe fn fast_Walk_Lambda_Node_ptr_Lambda_ref_752_0ddd2(
    node: *mut Node,
    f: *mut SpliceMutator_Splice_Lambda_2246,
) {
    if node.is_null() {
        return;
    }
    if !SpliceMutator_Splice_Lambda_2246::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_6b5a1(node, &mut fast_Walk_Lambda_Lambda_759_249ce { f });
}

pub unsafe fn fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_d6e28(
    node: *mut Node,
    f: *mut UsesPrivateNameOfEnclosingClass_Lambda,
) {
    if node.is_null() {
        return;
    }
    if !UsesPrivateNameOfEnclosingClass_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_62747(node, &mut fast_Walk_Lambda_ref_Lambda_759_71365 { f });
}

pub unsafe fn fast_Walk_Lambda_Node_ptr_Lambda_ref_752_92fca(
    node: *mut Node,
    f: *mut UsesPrivateNameOfEnclosingClass_Lambda,
) {
    if node.is_null() {
        return;
    }
    if !UsesPrivateNameOfEnclosingClass_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_e1be2(node, &mut fast_Walk_Lambda_Lambda_759_cbd86 { f });
}

pub unsafe fn fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_7ae86(node: *mut Node, f: *mut Uses_Lambda) {
    if node.is_null() {
        return;
    }
    if !Uses_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_b3c7d(node, &mut fast_Walk_Lambda_ref_Lambda_759_0ca92 { f });
}

pub unsafe fn fast_Walk_Lambda_Node_ptr_Lambda_ref_752_77b5c(node: *mut Node, f: *mut Uses_Lambda) {
    if node.is_null() {
        return;
    }
    if !Uses_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_d19e8(node, &mut fast_Walk_Lambda_Lambda_759_faa24 { f });
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_ref_Lambda_759_1b80a {
    pub f: *mut GeneratedKinds_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_Lambda_759_d0c1c {
    pub f: *mut GeneratedKinds_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_Lambda_759_adc25 {
    pub f: *mut SpliceMutator_Splice_Lambda_2224,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_ref_Lambda_759_8dae9 {
    pub f: *mut SpliceMutator_Splice_Lambda_2224,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_ref_Lambda_759_9c574 {
    pub f: *mut ScopeBuilder_FillMissingScopes_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_Lambda_759_d2cc0 {
    pub f: *mut ScopeBuilder_FillMissingScopes_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_Lambda_759_4e154 {
    pub f: *mut Builder_EscapingBindings_Lambda_1173,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_ref_Lambda_759_4bcb8 {
    pub f: *mut Builder_EscapingBindings_Lambda_1173,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_ref_Lambda_759_b04ce {
    pub f: *mut Builder_BuildParentMap_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_Lambda_759_7fb3f {
    pub f: *mut Builder_BuildParentMap_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_ref_Lambda_759_0ca92 {
    pub f: *mut Uses_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_Lambda_759_faa24 {
    pub f: *mut Uses_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_Lambda_759_07b6a {
    pub f: *mut redline_Builder_ForEachStatementList_Lambda_Lambda_172_221b8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_ref_Lambda_759_8cfbe {
    pub f: *mut redline_Builder_ForEachStatementList_Lambda_Lambda_172_221b8,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_ref_Lambda_759_e4171 {
    pub f: *mut redline_Builder_ForEachStatementList_Lambda_Lambda_172_d89f4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_Lambda_759_7a138 {
    pub f: *mut redline_Builder_ForEachStatementList_Lambda_Lambda_172_d89f4,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_ref_Lambda_759_cdf7d {
    pub f: *mut Builder_MemberSlots_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_Lambda_759_c5257 {
    pub f: *mut Builder_MemberSlots_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_ref_Lambda_759_2b536 {
    pub f: *mut Tree_FindNode_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_Lambda_759_bef79 {
    pub f: *mut Tree_FindNode_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_Lambda_759_367e5 {
    pub f: *mut SpliceMutator_Splice_Lambda_2158,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_ref_Lambda_759_716de {
    pub f: *mut SpliceMutator_Splice_Lambda_2158,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_ref_Lambda_759_ec891 {
    pub f: *mut redline_Builder_ForEachStatementList_Lambda_Lambda_172_52818,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_Lambda_759_37c59 {
    pub f: *mut redline_Builder_ForEachStatementList_Lambda_Lambda_172_52818,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_Lambda_759_292e5 {
    pub f: *mut SpliceMutator_Splice_Lambda_2151,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_ref_Lambda_759_75b9a {
    pub f: *mut SpliceMutator_Splice_Lambda_2151,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_Lambda_759_9dca0 {
    pub f: *mut Builder_Collect_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_ref_Lambda_759_58d3b {
    pub f: *mut Builder_Collect_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_Lambda_759_cbd86 {
    pub f: *mut UsesPrivateNameOfEnclosingClass_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_ref_Lambda_759_71365 {
    pub f: *mut UsesPrivateNameOfEnclosingClass_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_ref_Lambda_759_b40c4 {
    pub f: *mut Mentions_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_Lambda_759_49add {
    pub f: *mut Mentions_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_ref_Lambda_759_858d9 {
    pub f: *mut SpliceMutator_Splice_Lambda_2246,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_Lambda_759_249ce {
    pub f: *mut SpliceMutator_Splice_Lambda_2246,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_Lambda_759_c25fc {
    pub f: *mut Builder_ValueExpressions_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_ref_Lambda_759_07cae {
    pub f: *mut Builder_ValueExpressions_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_ref_Lambda_759_4d7f4 {
    pub f: *mut SpliceMutator_Splice_Lambda_2199,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_Lambda_759_ac88b {
    pub f: *mut SpliceMutator_Splice_Lambda_2199,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_Lambda_759_27e6b {
    pub f: *mut Anchor_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_ref_Lambda_759_6cce2 {
    pub f: *mut Anchor_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_Lambda_759_0a935 {
    pub f: *mut CountNodes_Lambda,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct fast_Walk_Lambda_ref_Lambda_759_e4c45 {
    pub f: *mut CountNodes_Lambda,
}

impl fast_Walk_Lambda_Lambda_759_d0c1c {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_33354(child, (*this).f);
    }
}

impl fast_Walk_Lambda_ref_Lambda_759_1b80a {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_33354(child, (*this).f);
    }
}

impl fast_Walk_Lambda_Lambda_759_27e6b {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_8bc7c(child, (*this).f);
    }
}

impl fast_Walk_Lambda_ref_Lambda_759_6cce2 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_8bc7c(child, (*this).f);
    }
}

impl fast_Walk_Lambda_Lambda_759_4e154 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_c3063(child, (*this).f);
    }
}

impl fast_Walk_Lambda_ref_Lambda_759_4bcb8 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_c3063(child, (*this).f);
    }
}

impl fast_Walk_Lambda_Lambda_759_7fb3f {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_6fa08(child, (*this).f);
    }
}

impl fast_Walk_Lambda_ref_Lambda_759_b04ce {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_6fa08(child, (*this).f);
    }
}

impl fast_Walk_Lambda_Lambda_759_07b6a {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_54004(child, (*this).f);
    }
}

impl fast_Walk_Lambda_Lambda_759_7a138 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_5a8a3(child, (*this).f);
    }
}

impl fast_Walk_Lambda_Lambda_759_37c59 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_5b3c1(child, (*this).f);
    }
}

impl fast_Walk_Lambda_ref_Lambda_759_e4171 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_5a8a3(child, (*this).f);
    }
}

impl fast_Walk_Lambda_ref_Lambda_759_ec891 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_5b3c1(child, (*this).f);
    }
}

impl fast_Walk_Lambda_ref_Lambda_759_8cfbe {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_54004(child, (*this).f);
    }
}

impl fast_Walk_Lambda_Lambda_759_c5257 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_a02ff(child, (*this).f);
    }
}

impl fast_Walk_Lambda_ref_Lambda_759_cdf7d {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_a02ff(child, (*this).f);
    }
}

impl fast_Walk_Lambda_Lambda_759_9dca0 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_7e062(child, (*this).f);
    }
}

impl fast_Walk_Lambda_ref_Lambda_759_58d3b {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_7e062(child, (*this).f);
    }
}

impl fast_Walk_Lambda_Lambda_759_c25fc {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_e2f99(child, (*this).f);
    }
}

impl fast_Walk_Lambda_ref_Lambda_759_07cae {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_e2f99(child, (*this).f);
    }
}

impl fast_Walk_Lambda_Lambda_759_0a935 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_6eb06(child, (*this).f);
    }
}

impl fast_Walk_Lambda_ref_Lambda_759_e4c45 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_6eb06(child, (*this).f);
    }
}

impl fast_Walk_Lambda_Lambda_759_d2cc0 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_45838(child, (*this).f);
    }
}

impl fast_Walk_Lambda_ref_Lambda_759_9c574 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_45838(child, (*this).f);
    }
}

impl fast_Walk_Lambda_Lambda_759_bef79 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_b4031(child, (*this).f);
    }
}

impl fast_Walk_Lambda_ref_Lambda_759_2b536 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_b4031(child, (*this).f);
    }
}

impl fast_Walk_Lambda_Lambda_759_49add {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_82109(child, (*this).f);
    }
}

impl fast_Walk_Lambda_ref_Lambda_759_b40c4 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_82109(child, (*this).f);
    }
}

impl fast_Walk_Lambda_Lambda_759_292e5 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_ecc0e(child, (*this).f);
    }
}

impl fast_Walk_Lambda_ref_Lambda_759_75b9a {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_ecc0e(child, (*this).f);
    }
}

impl fast_Walk_Lambda_Lambda_759_367e5 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_14d83(child, (*this).f);
    }
}

impl fast_Walk_Lambda_ref_Lambda_759_716de {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_14d83(child, (*this).f);
    }
}

impl fast_Walk_Lambda_Lambda_759_ac88b {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_f5790(child, (*this).f);
    }
}

impl fast_Walk_Lambda_ref_Lambda_759_4d7f4 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_f5790(child, (*this).f);
    }
}

impl fast_Walk_Lambda_Lambda_759_adc25 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_50863(child, (*this).f);
    }
}

impl fast_Walk_Lambda_ref_Lambda_759_8dae9 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_50863(child, (*this).f);
    }
}

impl fast_Walk_Lambda_Lambda_759_249ce {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_3685a(child, (*this).f);
    }
}

impl fast_Walk_Lambda_ref_Lambda_759_858d9 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_3685a(child, (*this).f);
    }
}

impl fast_Walk_Lambda_Lambda_759_cbd86 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_d6e28(child, (*this).f);
    }
}

impl fast_Walk_Lambda_ref_Lambda_759_71365 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_d6e28(child, (*this).f);
    }
}

impl fast_Walk_Lambda_Lambda_759_faa24 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_7ae86(child, (*this).f);
    }
}

impl fast_Walk_Lambda_ref_Lambda_759_0ca92 {
    #[inline]
    pub unsafe fn call(this: *const Self, child: *mut Node) {
        fast_Walk_Lambda_ref_Node_ptr_Lambda_ref_752_7ae86(child, (*this).f);
    }
}

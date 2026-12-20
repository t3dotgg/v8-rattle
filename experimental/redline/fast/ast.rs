// Copyright 2026 the V8 project authors. All rights reserved.
// Use of this source code is governed by a BSD-style license that can be
// found in the LICENSE file.
//
// From experimental/redline/fast/ast.cc, experimental/redline/fast/ast.h

use crate::experimental::redline::commands::selftest_selection::GeneratedKinds_Lambda;
use crate::experimental::redline::commands::shell_command::DumpTree_Lambda;
use crate::experimental::redline::core_::ast_builder::Anchor_Lambda;
use crate::experimental::redline::core_::builder::{
    Builder_BuildParentMap_Lambda, Builder_BuildParentMap_Lambda_call_Lambda, Builder_Collect_Lambda,
    Builder_EscapingBindings_Lambda_1173, Builder_ForEachStatementList_Lambda, Builder_InsertionSlots_Lambda,
    Builder_MemberSlots_Lambda, Builder_SlotOf_Lambda, Builder_StatementSlots_Lambda, Builder_ValueExpressions_Lambda,
    Renumber_Lambda,
};
use crate::experimental::redline::fast::ast_visit::{
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_48c07,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_5d9a1,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_66b52,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_70525,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_79666,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_7df8a,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_972c6,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_9994a,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_b487f,
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_dc908, fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_11919,
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_19703, fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_197cb,
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_2f91d, fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_32497,
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_356b3, fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_4f301,
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_5752f, fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_63b47,
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_7bf55, fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_7df8b,
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_94ee5, fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_9c9a5,
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_9e76b, fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_ab607,
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_ae079, fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_d113f,
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_d1777, fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_dc0e3,
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_e0eb9, fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_f03e5,
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_f0a3f, fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_f7d13,
};
use crate::experimental::redline::fast::scope::{
    ScopeBuilder_FillMissingScopes_Lambda, ScopeBuilder_FillMissingScopes_Lambda_call_Lambda,
};
use crate::experimental::redline::fast::tree::Tree_FindNode_Lambda;
use crate::experimental::redline::generators::codegen::Mentions_Lambda;
use crate::experimental::redline::mutators::mutators::{
    ParallelWalk_Lambda_277, ParallelWalk_Lambda_278, RequirementsAnalyzer_Visit_Lambda_161,
    RequirementsAnalyzer_Visit_Lambda_171, RequirementsAnalyzer_Visit_Lambda_191,
    RequirementsAnalyzer_Visit_Lambda_196, RequirementsAnalyzer_Visit_Lambda_204,
    RequirementsAnalyzer_Visit_Lambda_209, SpliceMutator_Splice_Lambda_2151, SpliceMutator_Splice_Lambda_2158,
    SpliceMutator_Splice_Lambda_2199, SpliceMutator_Splice_Lambda_2224, SpliceMutator_Splice_Lambda_2246,
    UsesPrivateNameOfEnclosingClass_Lambda, Uses_Lambda,
};
use crate::lib::__string::char_traits::char_traits_i8;
use crate::lib::__vector::vector::{
    __Cr_vector_Expression_ptr_1a37f, __Cr_vector_Node_ptr_bfb49, __Cr_vector_Statement_ptr_35b77,
    vector_SwitchCase_ptr, vector_TemplateElement_ptr, vector_VariableDeclarator_ptr,
};
use crate::lib::string::string;
use crate::lib::string_view::basic_string_view;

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
    /// ObjectPattern/ArrayPattern/AssignmentPattern/Rest
    pub unsafe fn IsPattern(this: *const Self) -> bool {
        match (*this).kind {
            node_kind::kObjectPattern
            | node_kind::kArrayPattern
            | node_kind::kAssignmentPattern
            | node_kind::kRestElement => true,
            _ => false,
        }
    }

    /// FunctionDeclaration/FunctionExpression/Arrow
    pub unsafe fn IsFunction(this: *const Self) -> bool {
        match (*this).kind {
            node_kind::kFunctionDeclaration | node_kind::kFunctionExpression | node_kind::kArrowFunctionExpression => {
                true
            }
            _ => false,
        }
    }

    /// ClassDeclaration/ClassExpression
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

/// Binary operator precedence (higher binds tighter), 1 = `??`, 2 = `||`,
/// 3 = `&&`, 4 = `|`, 5 = `^`, 6 = `&`, 7 = equality, 8 = relational,
/// 9 = shift, 10 = additive, 11 = multiplicative, 12 = `**`.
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

// ---------------------------------------------------------------------------
// Helpers.

/// Returns the FunctionData of a function-like node, or nullptr.
pub unsafe fn fast_AsFunctionData_Node_ptr_f1f4a(node: *mut Node) -> *mut FunctionData {
    if node.is_null() {
        return std::ptr::null_mut::<FunctionData>();
    }
    match (*node).kind {
        node_kind::kFunctionDeclaration => {
            let p_ = Node::Cast::<FunctionDeclaration>(node);
            if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData }
        }
        node_kind::kFunctionExpression => {
            let p_ = Node::Cast::<FunctionExpression>(node);
            if p_.is_null() { std::ptr::null_mut::<FunctionData>() } else { &raw mut (*p_).base_FunctionData }
        }
        node_kind::kArrowFunctionExpression => {
            let p_ = Node::Cast::<ArrowFunctionExpression>(node);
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
            let p_ = Node::Cast::<ClassDeclaration>(node);
            if p_.is_null() { std::ptr::null_mut::<ClassData>() } else { &raw mut (*p_).base_ClassData }
        }
        node_kind::kClassExpression => {
            let p_ = Node::Cast::<ClassExpression>(node);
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
    fast_Walk_Node_ptr_Lambda_ref_752_7cdc9::<CountNodes_Lambda>(
        node as *mut Node,
        &mut CountNodes_Lambda { count: &raw mut count },
    );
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

pub const kNumNodeKinds: i32 = 69;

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

// ---------------------------------------------------------------------------
// Nodes.

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Node {
    pub kind: NodeKind,
    /// Set by the parser for directive prologues / strictness tracking etc.
    pub flags: u8,
    pub id: u32,
    /// Byte offsets into the source this node was parsed from, or -1.
    pub start: i32,
    pub end: i32,
}

impl Node {
    #[inline]
    pub unsafe fn new(k: NodeKind) -> Self { Self { kind: k, flags: 0, id: 0, start: -1, end: -1 } }

    #[inline]
    pub unsafe fn Is<const N: u8>(self) -> bool { self.kind == N }

    #[inline]
    pub unsafe fn As<T: Copy, const N: u8>(this: *mut Self) -> *mut T {
        if (*this).kind == N { this as *mut T } else { std::ptr::null_mut::<T>() }
    }

    #[inline]
    pub unsafe fn As_const<T: Copy, const N: u8>(this: *const Self) -> *const T {
        if (*this).kind == N { this as *const T } else { std::ptr::null::<T>() }
    }

    #[inline]
    pub unsafe fn Cast<T: Copy>(this: *mut Self) -> *mut T { this as *mut T }

    #[inline]
    pub unsafe fn Cast_const<T: Copy>(this: *const Self) -> *const T { this as *const T }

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

// --- Program ---------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Program {
    pub base: Node,
    pub body: __Cr_vector_Statement_ptr_35b77,
    /// has a "use strict" directive
    pub strict: bool,
}

impl Program {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Node) = (*p1).base;
        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_b7b0f(&raw mut (*this).body, &raw const (*p1).body);
        (*this).strict = (*p1).strict;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_vector_Statement_ptr_35b77::__Cr_dtor_6810b(&raw mut (*this).body); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Node::new(node_kind::kProgram), body: __Cr_vector_Statement_ptr_35b77::new(), strict: false }
    }

    pub const kKind: NodeKind = node_kind::kProgram;
}

// --- Statements ------------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ExpressionStatement {
    pub base: Statement,
    pub expression: *mut Expression,
    /// For directive prologue entries (e.g. "use strict"): the raw string
    /// literal text without quotes. Empty for ordinary statements.
    pub directive: basic_string_view<i8, char_traits_i8>,
    pub is_directive: bool,
}

impl ExpressionStatement {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Statement::new(node_kind::kExpressionStatement),
            expression: std::ptr::null_mut::<Expression>(),
            directive: basic_string_view::<i8, char_traits_i8>::new(),
            is_directive: false,
        }
    }

    pub const kKind: NodeKind = node_kind::kExpressionStatement;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BlockStatement {
    pub base: Statement,
    pub body: __Cr_vector_Statement_ptr_35b77,
}

impl BlockStatement {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Statement) = (*p1).base;
        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_b7b0f(&raw mut (*this).body, &raw const (*p1).body);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_vector_Statement_ptr_35b77::__Cr_dtor_6810b(&raw mut (*this).body); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Statement::new(node_kind::kBlockStatement), body: __Cr_vector_Statement_ptr_35b77::new() }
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
    /// nullable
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
    /// nullable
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
    /// nullable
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
    /// nullable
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
    /// nullptr for `default:`
    pub test: *mut Expression,
    pub consequent: __Cr_vector_Statement_ptr_35b77,
}

impl SwitchCase {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Node) = (*p1).base;
        (*this).test = (*p1).test;
        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_b7b0f(&raw mut (*this).consequent, &raw const (*p1).consequent);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_Statement_ptr_35b77::__Cr_dtor_6810b(&raw mut (*this).consequent);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Node::new(node_kind::kSwitchCase),
            test: std::ptr::null_mut::<Expression>(),
            consequent: __Cr_vector_Statement_ptr_35b77::new(),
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
        vector_SwitchCase_ptr::__Cr_ctor_T_b7b0f(&raw mut (*this).cases, &raw const (*p1).cases);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { vector_SwitchCase_ptr::__Cr_dtor_6810b(&raw mut (*this).cases); }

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
    /// Identifier or pattern; nullptr if omitted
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
    /// nullable
    pub handler: *mut CatchClause,
    /// nullable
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
    /// VariableDeclaration or Expression; nullable
    pub init: *mut Node,
    /// nullable
    pub test: *mut Expression,
    /// nullable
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
    /// VariableDeclaration or pattern/Identifier/Member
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

/// Fields shared by all function-like nodes. Not a Node itself.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct FunctionData {
    /// nullable (not Node::id)
    pub name: *mut Identifier,
    /// Identifier / patterns / RestElement
    pub params: __Cr_vector_Expression_ptr_1a37f,
    /// nullptr for concise arrow bodies
    pub body: *mut BlockStatement,
    /// concise arrow body
    pub expression_body: *mut Expression,
    pub is_async: bool,
    pub is_generator: bool,
    pub is_arrow: bool,
    /// body (or enclosing code) is strict
    pub strict: bool,
}

impl FunctionData {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            name: std::ptr::null_mut::<Identifier>(),
            params: __Cr_vector_Expression_ptr_1a37f::new(),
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
        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_b7b0f(&raw mut (*this).params, &raw const (*p1).params);
        (*this).body = (*p1).body;
        (*this).expression_body = (*p1).expression_body;
        (*this).is_async = (*p1).is_async;
        (*this).is_generator = (*p1).is_generator;
        (*this).is_arrow = (*p1).is_arrow;
        (*this).strict = (*p1).strict;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_vector_Expression_ptr_1a37f::__Cr_dtor_6810b(&raw mut (*this).params); }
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
    /// Identifier or pattern
    pub target: *mut Expression,
    /// nullable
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
        vector_VariableDeclarator_ptr::__Cr_ctor_T_b7b0f(&raw mut (*this).declarations, &raw const (*p1).declarations);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        vector_VariableDeclarator_ptr::__Cr_dtor_6810b(&raw mut (*this).declarations);
    }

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

/// Fields shared by class declarations and expressions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassData {
    /// nullable (not Node::id)
    pub name: *mut Identifier,
    /// nullable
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

// --- Expressions -----------------------------------------------------------

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Identifier {
    pub base: Expression,
    /// cooked (escapes resolved), UTF-8
    pub name: basic_string_view<i8, char_traits_i8>,
}

impl Identifier {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(node_kind::kIdentifier), name: basic_string_view::<i8, char_traits_i8>::new() }
    }

    pub const kKind: NodeKind = node_kind::kIdentifier;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct PrivateIdentifier {
    pub base: Expression,
    /// without the leading '#'
    pub name: basic_string_view<i8, char_traits_i8>,
}

impl PrivateIdentifier {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kPrivateIdentifier),
            name: basic_string_view::<i8, char_traits_i8>::new(),
        }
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
    /// source text when parsed, empty when synthesized
    pub raw: basic_string_view<i8, char_traits_i8>,
}

impl NumericLiteral {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kNumericLiteral),
            value: 0.0,
            raw: basic_string_view::<i8, char_traits_i8>::new(),
        }
    }

    pub const kKind: NodeKind = node_kind::kNumericLiteral;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct BigIntLiteral {
    pub base: Expression,
    /// including the trailing 'n'
    pub raw: basic_string_view<i8, char_traits_i8>,
}

impl BigIntLiteral {
    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(node_kind::kBigIntLiteral), raw: basic_string_view::<i8, char_traits_i8>::new() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct StringLiteral {
    pub base: Expression,
    /// cooked, WTF-8 (lone surrogates encoded as 3 bytes)
    pub value: string,
    /// source text including quotes, or empty
    pub raw: basic_string_view<i8, char_traits_i8>,
}

impl StringLiteral {
    #[inline]
    pub unsafe fn ctor_StringLiteral_ref(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        string::__Cr_ctor_string_ref_366d5(&raw mut (*this).value, &raw const (*p1).value);
        (*this).raw = (*p1).raw;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { string::__Cr_dtor_8796b(&raw mut (*this).value); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut Expression) = Expression::new(node_kind::kStringLiteral);
        string::ctor(&raw mut (*this).value);
        (*this).raw = basic_string_view::<i8, char_traits_i8>::new();
    }

    pub const kKind: NodeKind = node_kind::kStringLiteral;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct RegExpLiteral {
    pub base: Expression,
    pub pattern: basic_string_view<i8, char_traits_i8>,
    pub regexp_flags: basic_string_view<i8, char_traits_i8>,
}

impl RegExpLiteral {
    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kRegExpLiteral),
            pattern: basic_string_view::<i8, char_traits_i8>::new(),
            regexp_flags: basic_string_view::<i8, char_traits_i8>::new(),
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
    /// nullptr entries are holes
    pub elements: __Cr_vector_Expression_ptr_1a37f,
}

impl ArrayExpression {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_b7b0f(&raw mut (*this).elements, &raw const (*p1).elements);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_Expression_ptr_1a37f::__Cr_dtor_6810b(&raw mut (*this).elements);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(node_kind::kArrayExpression), elements: __Cr_vector_Expression_ptr_1a37f::new() }
    }

    pub const kKind: NodeKind = node_kind::kArrayExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Property {
    pub base: Node,
    /// Identifier, String/Numeric/BigInt literal,
    /// PrivateIdentifier, or any expr if computed
    pub key: *mut Expression,
    /// FunctionExpression for methods/accessors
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
    /// Property or SpreadElement
    pub properties: __Cr_vector_Node_ptr_bfb49,
}

impl ObjectExpression {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_b7b0f(&raw mut (*this).properties, &raw const (*p1).properties);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_vector_Node_ptr_bfb49::__Cr_dtor_6810b(&raw mut (*this).properties); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(node_kind::kObjectExpression), properties: __Cr_vector_Node_ptr_bfb49::new() }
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
    /// PrivateIdentifier for `#x in obj`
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
    /// Identifier, MemberExpression or pattern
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
    /// may be Super
    pub object: *mut Expression,
    /// Identifier/PrivateIdentifier or expr
    pub property: *mut Expression,
    pub computed: bool,
    /// `a?.b`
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
    /// may be Super
    pub callee: *mut Expression,
    /// SpreadElement allowed
    pub arguments: __Cr_vector_Expression_ptr_1a37f,
    /// `f?.()`
    pub optional: bool,
}

impl CallExpression {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        (*this).callee = (*p1).callee;
        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_b7b0f(&raw mut (*this).arguments, &raw const (*p1).arguments);
        (*this).optional = (*p1).optional;
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_Expression_ptr_1a37f::__Cr_dtor_6810b(&raw mut (*this).arguments);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kCallExpression),
            callee: std::ptr::null_mut::<Expression>(),
            arguments: __Cr_vector_Expression_ptr_1a37f::new(),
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
    pub arguments: __Cr_vector_Expression_ptr_1a37f,
}

impl NewExpression {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        (*this).callee = (*p1).callee;
        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_b7b0f(&raw mut (*this).arguments, &raw const (*p1).arguments);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_Expression_ptr_1a37f::__Cr_dtor_6810b(&raw mut (*this).arguments);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kNewExpression),
            callee: std::ptr::null_mut::<Expression>(),
            arguments: __Cr_vector_Expression_ptr_1a37f::new(),
        }
    }

    pub const kKind: NodeKind = node_kind::kNewExpression;
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct SequenceExpression {
    pub base: Expression,
    pub expressions: __Cr_vector_Expression_ptr_1a37f,
}

impl SequenceExpression {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_b7b0f(&raw mut (*this).expressions, &raw const (*p1).expressions);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_Expression_ptr_1a37f::__Cr_dtor_6810b(&raw mut (*this).expressions);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kSequenceExpression),
            expressions: __Cr_vector_Expression_ptr_1a37f::new(),
        }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct YieldExpression {
    pub base: Expression,
    /// nullable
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
    pub raw: basic_string_view<i8, char_traits_i8>,
    pub cooked: string,
    /// false for invalid escapes in tagged templates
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
    pub unsafe fn dtor(this: *mut Self) { string::__Cr_dtor_8796b(&raw mut (*this).cooked); }

    #[inline]
    pub unsafe fn ctor(this: *mut Self) {
        *(this as *mut Node) = Node::new(node_kind::kTemplateElement);
        (*this).raw = basic_string_view::<i8, char_traits_i8>::new();
        string::ctor(&raw mut (*this).cooked);
        (*this).cooked_valid = true;
        (*this).tail = false;
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TemplateLiteral {
    pub base: Expression,
    /// quasis.size() == expressions.size() + 1
    pub quasis: vector_TemplateElement_ptr,
    pub expressions: __Cr_vector_Expression_ptr_1a37f,
}

impl TemplateLiteral {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        vector_TemplateElement_ptr::__Cr_ctor_T_b7b0f(&raw mut (*this).quasis, &raw const (*p1).quasis);
        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_b7b0f(&raw mut (*this).expressions, &raw const (*p1).expressions);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_Expression_ptr_1a37f::__Cr_dtor_6810b(&raw mut (*this).expressions);
        vector_TemplateElement_ptr::__Cr_dtor_6810b(&raw mut (*this).quasis);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kTemplateLiteral),
            quasis: vector_TemplateElement_ptr::new(),
            expressions: __Cr_vector_Expression_ptr_1a37f::new(),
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
    /// nullable
    pub options: *mut Expression,
    /// `import.defer(...)` (deferred import evaluation proposal).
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

/// Wraps an optional chain (`a?.b.c`) so that short-circuiting extent and
/// parenthesization are explicit.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ChainExpression {
    pub base: Expression,
    /// MemberExpression or CallExpression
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
    /// Property (value is a pattern) or RestElement
    pub properties: __Cr_vector_Node_ptr_bfb49,
}

impl ObjectPattern {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_b7b0f(&raw mut (*this).properties, &raw const (*p1).properties);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_vector_Node_ptr_bfb49::__Cr_dtor_6810b(&raw mut (*this).properties); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(node_kind::kObjectPattern), properties: __Cr_vector_Node_ptr_bfb49::new() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ArrayPattern {
    pub base: Expression,
    /// nullptr entries are holes
    pub elements: __Cr_vector_Expression_ptr_1a37f,
}

impl ArrayPattern {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_b7b0f(&raw mut (*this).elements, &raw const (*p1).elements);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_Expression_ptr_1a37f::__Cr_dtor_6810b(&raw mut (*this).elements);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Expression::new(node_kind::kArrayPattern), elements: __Cr_vector_Expression_ptr_1a37f::new() }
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

/// `%Name(args)` with --allow-natives-syntax.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NativeCallExpression {
    pub base: Expression,
    /// without the '%'
    pub name: basic_string_view<i8, char_traits_i8>,
    pub arguments: __Cr_vector_Expression_ptr_1a37f,
}

impl NativeCallExpression {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Expression) = (*p1).base;
        (*this).name = (*p1).name;
        __Cr_vector_Expression_ptr_1a37f::__Cr_ctor_T_b7b0f(&raw mut (*this).arguments, &raw const (*p1).arguments);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) {
        __Cr_vector_Expression_ptr_1a37f::__Cr_dtor_6810b(&raw mut (*this).arguments);
    }

    #[inline]
    pub unsafe fn new() -> Self {
        Self {
            base: Expression::new(node_kind::kNativeCallExpression),
            name: basic_string_view::<i8, char_traits_i8>::new(),
            arguments: __Cr_vector_Expression_ptr_1a37f::new(),
        }
    }
}

// --- Classes ---------------------------------------------------------------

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
    /// nullable
    pub value: *mut Expression,
    pub computed: bool,
    pub is_static: bool,
    /// `accessor x = 1;` auto-accessor (decorators proposal, --js-decorators).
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
    pub body: __Cr_vector_Statement_ptr_35b77,
}

impl StaticBlock {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Node) = (*p1).base;
        __Cr_vector_Statement_ptr_35b77::__Cr_ctor_T_b7b0f(&raw mut (*this).body, &raw const (*p1).body);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_vector_Statement_ptr_35b77::__Cr_dtor_6810b(&raw mut (*this).body); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Node::new(node_kind::kStaticBlock), body: __Cr_vector_Statement_ptr_35b77::new() }
    }
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ClassBody {
    pub base: Node,
    /// MethodDefinition/PropertyDefinition/StaticBlock
    pub members: __Cr_vector_Node_ptr_bfb49,
}

impl ClassBody {
    #[inline]
    pub unsafe fn ctor(this: *mut Self, p1: *const Self) {
        *(this as *mut Node) = (*p1).base;
        __Cr_vector_Node_ptr_bfb49::__Cr_ctor_T_b7b0f(&raw mut (*this).members, &raw const (*p1).members);
    }

    #[inline]
    pub unsafe fn dtor(this: *mut Self) { __Cr_vector_Node_ptr_bfb49::__Cr_dtor_6810b(&raw mut (*this).members); }

    #[inline]
    pub unsafe fn new() -> Self {
        Self { base: Node::new(node_kind::kClassBody), members: __Cr_vector_Node_ptr_bfb49::new() }
    }

    pub const kKind: NodeKind = node_kind::kClassBody;
}

/// Calls `f(Node*)` for every non-null child, in source order.
pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_519ca(node: *mut Node, f: *mut DumpTree_Lambda) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_48c07(
        node,
        &mut ForEachChild_Lambda_742::<DumpTree_Lambda> { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_3bfc9(node: *mut Node, f: *mut Renumber_Lambda) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_70525(
        node,
        &mut ForEachChild_Lambda_742::<Renumber_Lambda> { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_c3c7f(
    node: *mut Node,
    f: *mut Builder_BuildParentMap_Lambda_call_Lambda,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_dc908(
        node,
        &mut ForEachChild_Lambda_742::<Builder_BuildParentMap_Lambda_call_Lambda> { f },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_84e07<T: Copy>(
    node: *mut Node,
    f: *mut Walk_Lambda<T, CountNodes_Lambda>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_ae079::<T>(
        node,
        &mut ForEachChild_Lambda_742::<Walk_Lambda<T, CountNodes_Lambda>> { f },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_23015<T: Copy>(
    node: *mut Node,
    f: *mut Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda>>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_d113f::<T>(
        node,
        &mut ForEachChild_Lambda_742::<
            Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda>>,
        > {
            f,
        },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_43599<T: Copy>(
    node: *mut Node,
    f: *mut Walk_Lambda<T, Builder_ValueExpressions_Lambda>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_11919::<T>(
        node,
        &mut ForEachChild_Lambda_742::<Walk_Lambda<T, Builder_ValueExpressions_Lambda>> { f },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_5ebe7<T: Copy>(
    node: *mut Node,
    f: *mut Walk_Lambda<T, SpliceMutator_Splice_Lambda_2224>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_f7d13::<T>(
        node,
        &mut ForEachChild_Lambda_742::<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2224>> { f },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_21681<T: Copy>(
    node: *mut Node,
    f: *mut Walk_Lambda<T, SpliceMutator_Splice_Lambda_2246>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_9c9a5::<T>(
        node,
        &mut ForEachChild_Lambda_742::<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2246>> { f },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_ed12b<T: Copy>(
    node: *mut Node,
    f: *mut Walk_Lambda<T, SpliceMutator_Splice_Lambda_2199>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_197cb::<T>(
        node,
        &mut ForEachChild_Lambda_742::<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2199>> { f },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_02c3d<T: Copy>(
    node: *mut Node,
    f: *mut Walk_Lambda<T, UsesPrivateNameOfEnclosingClass_Lambda>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_dc0e3::<T>(
        node,
        &mut ForEachChild_Lambda_742::<Walk_Lambda<T, UsesPrivateNameOfEnclosingClass_Lambda>> { f },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_50885<T: Copy>(
    node: *mut Node,
    f: *mut Walk_Lambda<T, Uses_Lambda>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_7bf55::<T>(
        node,
        &mut ForEachChild_Lambda_742::<Walk_Lambda<T, Uses_Lambda>> { f },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_9297b<T: Copy>(
    node: *mut Node,
    f: *mut Walk_Lambda<T, Tree_FindNode_Lambda>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_94ee5::<T>(
        node,
        &mut ForEachChild_Lambda_742::<Walk_Lambda<T, Tree_FindNode_Lambda>> { f },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_4206d<T: Copy>(
    node: *mut Node,
    f: *mut Walk_Lambda<T, Mentions_Lambda>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_19703::<T>(
        node,
        &mut ForEachChild_Lambda_742::<Walk_Lambda<T, Mentions_Lambda>> { f },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_8b947<T: Copy>(
    node: *mut Node,
    f: *mut Walk_Lambda<T, Builder_BuildParentMap_Lambda>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_2f91d::<T>(
        node,
        &mut ForEachChild_Lambda_742::<Walk_Lambda<T, Builder_BuildParentMap_Lambda>> { f },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_68ca9<T: Copy>(
    node: *mut Node,
    f: *mut Walk_Lambda<T, GeneratedKinds_Lambda>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_f0a3f::<T>(
        node,
        &mut ForEachChild_Lambda_742::<Walk_Lambda<T, GeneratedKinds_Lambda>> { f },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_9ec6b<T: Copy>(
    node: *mut Node,
    f: *mut Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda>>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_e0eb9::<T>(
        node,
        &mut ForEachChild_Lambda_742::<Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda>>> {
            f,
        },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_ceecb<T: Copy>(
    node: *mut Node,
    f: *mut Walk_Lambda<T, ScopeBuilder_FillMissingScopes_Lambda>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_5752f::<T>(
        node,
        &mut ForEachChild_Lambda_742::<Walk_Lambda<T, ScopeBuilder_FillMissingScopes_Lambda>> { f },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_dd7d1<T: Copy>(
    node: *mut Node,
    f: *mut Walk_Lambda<T, Builder_MemberSlots_Lambda>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_7df8b::<T>(
        node,
        &mut ForEachChild_Lambda_742::<Walk_Lambda<T, Builder_MemberSlots_Lambda>> { f },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_ed577<T: Copy>(
    node: *mut Node,
    f: *mut Walk_Lambda<T, SpliceMutator_Splice_Lambda_2151>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_f03e5::<T>(
        node,
        &mut ForEachChild_Lambda_742::<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2151>> { f },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_21bad<T: Copy>(
    node: *mut Node,
    f: *mut Walk_Lambda<T, Builder_EscapingBindings_Lambda_1173>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_ab607::<T>(
        node,
        &mut ForEachChild_Lambda_742::<Walk_Lambda<T, Builder_EscapingBindings_Lambda_1173>> { f },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_bf1a5<T: Copy>(
    node: *mut Node,
    f: *mut Walk_Lambda<T, Builder_Collect_Lambda>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_d1777::<T>(
        node,
        &mut ForEachChild_Lambda_742::<Walk_Lambda<T, Builder_Collect_Lambda>> { f },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_c0de9<T: Copy>(
    node: *mut Node,
    f: *mut Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda>>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_32497::<T>(
        node,
        &mut ForEachChild_Lambda_742::<
            Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda>>,
        > {
            f,
        },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_8a21f<T: Copy>(
    node: *mut Node,
    f: *mut Walk_Lambda<T, Anchor_Lambda>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_356b3::<T>(
        node,
        &mut ForEachChild_Lambda_742::<Walk_Lambda<T, Anchor_Lambda>> { f },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_5b3ef<T: Copy>(
    node: *mut Node,
    f: *mut Walk_Lambda<T, SpliceMutator_Splice_Lambda_2158>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_4f301::<T>(
        node,
        &mut ForEachChild_Lambda_742::<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2158>> { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_e0fa2(
    node: *mut Node,
    f: *mut ScopeBuilder_FillMissingScopes_Lambda_call_Lambda,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_79666(
        node,
        &mut ForEachChild_Lambda_742::<ScopeBuilder_FillMissingScopes_Lambda_call_Lambda> { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_e62bc(
    node: *mut Node,
    f: *mut RequirementsAnalyzer_Visit_Lambda_161,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_66b52(
        node,
        &mut ForEachChild_Lambda_742::<RequirementsAnalyzer_Visit_Lambda_161> { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_3fceb(
    node: *mut Node,
    f: *mut RequirementsAnalyzer_Visit_Lambda_171,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_b487f(
        node,
        &mut ForEachChild_Lambda_742::<RequirementsAnalyzer_Visit_Lambda_171> { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_fd196(
    node: *mut Node,
    f: *mut RequirementsAnalyzer_Visit_Lambda_191,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_5d9a1(
        node,
        &mut ForEachChild_Lambda_742::<RequirementsAnalyzer_Visit_Lambda_191> { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_15549(
    node: *mut Node,
    f: *mut RequirementsAnalyzer_Visit_Lambda_196,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_972c6(
        node,
        &mut ForEachChild_Lambda_742::<RequirementsAnalyzer_Visit_Lambda_196> { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_c6027(
    node: *mut Node,
    f: *mut RequirementsAnalyzer_Visit_Lambda_204,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_9994a(
        node,
        &mut ForEachChild_Lambda_742::<RequirementsAnalyzer_Visit_Lambda_204> { f },
    );
}

pub unsafe fn fast_ForEachChild_Lambda_Node_ptr_Lambda_ref_741_82d65(
    node: *mut Node,
    f: *mut RequirementsAnalyzer_Visit_Lambda_209,
) {
    fast_ForEachChildSlot_Lambda_Node_ptr_Lambda_ref_52_7df8a(
        node,
        &mut ForEachChild_Lambda_742::<RequirementsAnalyzer_Visit_Lambda_209> { f },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_6e2c5<T: Copy>(
    node: *mut Node,
    f: *mut ParallelWalk_Lambda_277<T>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_63b47::<T>(
        node,
        &mut ForEachChild_Lambda_742::<ParallelWalk_Lambda_277<T>> { f },
    );
}

pub unsafe fn fast_ForEachChild_Node_ptr_Lambda_ref_741_5e23b<T: Copy>(
    node: *mut Node,
    f: *mut ParallelWalk_Lambda_278<T>,
) {
    fast_ForEachChildSlot_Node_ptr_Lambda_ref_52_9e76b::<T>(
        node,
        &mut ForEachChild_Lambda_742::<ParallelWalk_Lambda_278<T>> { f },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct ForEachChild_Lambda_742<F> {
    pub f: *mut F,
}

pub type fast_ForEachChild_Lambda_Lambda_742_9348f =
    ForEachChild_Lambda_742<Walk_Lambda<CountNodes_Lambda, CountNodes_Lambda>>;

pub type fast_ForEachChild_Lambda_Lambda_742_94e07 =
    ForEachChild_Lambda_742<Walk_Lambda<Builder_ValueExpressions_Lambda, Builder_ValueExpressions_Lambda>>;

pub type fast_ForEachChild_Lambda_Lambda_742_f1325 =
    ForEachChild_Lambda_742<Walk_Lambda<*mut Builder_ValueExpressions_Lambda, Builder_ValueExpressions_Lambda>>;

pub type fast_ForEachChild_Lambda_Lambda_742_08404 =
    ForEachChild_Lambda_742<Walk_Lambda<SpliceMutator_Splice_Lambda_2224, SpliceMutator_Splice_Lambda_2224>>;

pub type fast_ForEachChild_Lambda_Lambda_742_0ad3b =
    ForEachChild_Lambda_742<Walk_Lambda<*mut SpliceMutator_Splice_Lambda_2246, SpliceMutator_Splice_Lambda_2246>>;

pub type fast_ForEachChild_Lambda_Lambda_742_a1d01 =
    ForEachChild_Lambda_742<Walk_Lambda<*mut SpliceMutator_Splice_Lambda_2199, SpliceMutator_Splice_Lambda_2199>>;

pub type fast_ForEachChild_Lambda_Lambda_742_f55c4 = ForEachChild_Lambda_742<
    Walk_Lambda<UsesPrivateNameOfEnclosingClass_Lambda, UsesPrivateNameOfEnclosingClass_Lambda>,
>;

pub type fast_ForEachChild_Lambda_Lambda_742_e3e0e =
    ForEachChild_Lambda_742<Walk_Lambda<*mut Uses_Lambda, Uses_Lambda>>;

pub type fast_ForEachChild_Lambda_Lambda_742_5be74 =
    ForEachChild_Lambda_742<Walk_Lambda<*mut CountNodes_Lambda, CountNodes_Lambda>>;

pub type fast_ForEachChild_Lambda_Lambda_742_e83cd =
    ForEachChild_Lambda_742<Walk_Lambda<*mut Tree_FindNode_Lambda, Tree_FindNode_Lambda>>;

pub type fast_ForEachChild_Lambda_Lambda_742_68c59 =
    ForEachChild_Lambda_742<Walk_Lambda<*mut Mentions_Lambda, Mentions_Lambda>>;

pub type fast_ForEachChild_Lambda_Lambda_742_3e7ff =
    ForEachChild_Lambda_742<Walk_Lambda<*mut Builder_BuildParentMap_Lambda, Builder_BuildParentMap_Lambda>>;

pub type fast_ForEachChild_Lambda_Lambda_742_e41c4 =
    ForEachChild_Lambda_742<Walk_Lambda<*mut GeneratedKinds_Lambda, GeneratedKinds_Lambda>>;

pub type fast_ForEachChild_Lambda_Lambda_742_c0327 =
    ForEachChild_Lambda_742<Walk_Lambda<Mentions_Lambda, Mentions_Lambda>>;

pub type fast_ForEachChild_Lambda_Lambda_742_2f482 =
    ForEachChild_Lambda_742<Walk_Lambda<Tree_FindNode_Lambda, Tree_FindNode_Lambda>>;

pub type fast_ForEachChild_Lambda_Lambda_742_c1f77 = ForEachChild_Lambda_742<
    Walk_Lambda<*mut ScopeBuilder_FillMissingScopes_Lambda, ScopeBuilder_FillMissingScopes_Lambda>,
>;

pub type fast_ForEachChild_Lambda_Lambda_742_2a084 = ForEachChild_Lambda_742<Walk_Lambda<Uses_Lambda, Uses_Lambda>>;

pub type fast_ForEachChild_Lambda_Lambda_742_b5072 =
    ForEachChild_Lambda_742<Walk_Lambda<*mut Builder_MemberSlots_Lambda, Builder_MemberSlots_Lambda>>;

pub type fast_ForEachChild_Lambda_Lambda_742_d6899 =
    ForEachChild_Lambda_742<Walk_Lambda<GeneratedKinds_Lambda, GeneratedKinds_Lambda>>;

pub type fast_ForEachChild_Lambda_Lambda_742_86960 =
    ForEachChild_Lambda_742<Walk_Lambda<SpliceMutator_Splice_Lambda_2151, SpliceMutator_Splice_Lambda_2151>>;

pub type fast_ForEachChild_Lambda_Lambda_742_1d360 =
    ForEachChild_Lambda_742<Walk_Lambda<SpliceMutator_Splice_Lambda_2199, SpliceMutator_Splice_Lambda_2199>>;

pub type fast_ForEachChild_Lambda_Lambda_742_c64dd =
    ForEachChild_Lambda_742<Walk_Lambda<Builder_EscapingBindings_Lambda_1173, Builder_EscapingBindings_Lambda_1173>>;

pub type fast_ForEachChild_Lambda_Lambda_742_8c554 =
    ForEachChild_Lambda_742<Walk_Lambda<ScopeBuilder_FillMissingScopes_Lambda, ScopeBuilder_FillMissingScopes_Lambda>>;

pub type fast_ForEachChild_Lambda_Lambda_742_0d011 =
    ForEachChild_Lambda_742<Walk_Lambda<SpliceMutator_Splice_Lambda_2246, SpliceMutator_Splice_Lambda_2246>>;

pub type fast_ForEachChild_Lambda_Lambda_742_b1fa1 = ForEachChild_Lambda_742<
    Walk_Lambda<*mut Builder_EscapingBindings_Lambda_1173, Builder_EscapingBindings_Lambda_1173>,
>;

pub type fast_ForEachChild_Lambda_Lambda_742_137ab =
    ForEachChild_Lambda_742<Walk_Lambda<Builder_Collect_Lambda, Builder_Collect_Lambda>>;

pub type fast_ForEachChild_Lambda_Lambda_742_61b1f =
    ForEachChild_Lambda_742<Walk_Lambda<*mut SpliceMutator_Splice_Lambda_2224, SpliceMutator_Splice_Lambda_2224>>;

pub type fast_ForEachChild_Lambda_Lambda_742_40b1b = ForEachChild_Lambda_742<
    Walk_Lambda<*mut UsesPrivateNameOfEnclosingClass_Lambda, UsesPrivateNameOfEnclosingClass_Lambda>,
>;

pub type fast_ForEachChild_Lambda_Lambda_742_e2976 =
    ForEachChild_Lambda_742<Walk_Lambda<*mut Builder_Collect_Lambda, Builder_Collect_Lambda>>;

pub type fast_ForEachChild_Lambda_Lambda_742_ff21f =
    ForEachChild_Lambda_742<Walk_Lambda<*mut SpliceMutator_Splice_Lambda_2151, SpliceMutator_Splice_Lambda_2151>>;

pub type fast_ForEachChild_Lambda_Lambda_742_db6c8 = ForEachChild_Lambda_742<Walk_Lambda<Anchor_Lambda, Anchor_Lambda>>;

pub type fast_ForEachChild_Lambda_Lambda_742_085de =
    ForEachChild_Lambda_742<Walk_Lambda<*mut Anchor_Lambda, Anchor_Lambda>>;

pub type fast_ForEachChild_Lambda_Lambda_742_574e4 =
    ForEachChild_Lambda_742<Walk_Lambda<Builder_MemberSlots_Lambda, Builder_MemberSlots_Lambda>>;

pub type fast_ForEachChild_Lambda_Lambda_742_df4b5 =
    ForEachChild_Lambda_742<Walk_Lambda<SpliceMutator_Splice_Lambda_2158, SpliceMutator_Splice_Lambda_2158>>;

pub type fast_ForEachChild_Lambda_Lambda_742_f60e9 =
    ForEachChild_Lambda_742<Walk_Lambda<Builder_BuildParentMap_Lambda, Builder_BuildParentMap_Lambda>>;

pub type fast_ForEachChild_Lambda_Lambda_742_ad320 =
    ForEachChild_Lambda_742<Walk_Lambda<*mut SpliceMutator_Splice_Lambda_2158, SpliceMutator_Splice_Lambda_2158>>;

impl ForEachChild_Lambda_742<DumpTree_Lambda> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_97d7f(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            DumpTree_Lambda::call((*this).f, *slot);
        }
    }
}

impl ForEachChild_Lambda_742<Renumber_Lambda> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_28069(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Renumber_Lambda::call((*this).f, *slot);
        }
    }
}

impl ForEachChild_Lambda_742<Builder_BuildParentMap_Lambda_call_Lambda> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_52ab0(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Builder_BuildParentMap_Lambda_call_Lambda::call((*this).f, *slot);
        }
    }
}

impl<T: Copy> ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ValueExpressions_Lambda>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_2d077(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Walk_Lambda::<T, Builder_ValueExpressions_Lambda>::fast_call_Node_ptr_const_cb955((*this).f, *slot);
        }
    }
}

impl<T: Copy> ForEachChild_Lambda_742<Walk_Lambda<T, Builder_EscapingBindings_Lambda_1173>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_2e675(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Walk_Lambda::<T, Builder_EscapingBindings_Lambda_1173>::fast_call_Node_ptr_const_f7877((*this).f, *slot);
        }
    }
}

impl<T: Copy>
    ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda>>>
{
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_96689(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Walk_Lambda::<T, Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda>>::fast_call_Node_ptr_const_33cad((*this).f, *slot);
        }
    }
}

impl<T: Copy> ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2158>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_8ee19(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Walk_Lambda::<T, SpliceMutator_Splice_Lambda_2158>::fast_call_Node_ptr_const_a2269((*this).f, *slot);
        }
    }
}

impl<T: Copy> ForEachChild_Lambda_742<Walk_Lambda<T, Uses_Lambda>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_702db(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Walk_Lambda::<T, Uses_Lambda>::fast_call_Node_ptr_const_50959((*this).f, *slot);
        }
    }
}

impl<T: Copy> ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda>>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_b478b(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Walk_Lambda::<T, Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda>>::fast_call_Node_ptr_const_15f55((*this).f, *slot);
        }
    }
}

impl<T: Copy> ForEachChild_Lambda_742<Walk_Lambda<T, Builder_Collect_Lambda>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_bc935(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Walk_Lambda::<T, Builder_Collect_Lambda>::fast_call_Node_ptr_const_5a7f1((*this).f, *slot);
        }
    }
}

impl<T: Copy> ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2199>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_f52ab(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Walk_Lambda::<T, SpliceMutator_Splice_Lambda_2199>::fast_call_Node_ptr_const_479bf((*this).f, *slot);
        }
    }
}

impl<T: Copy> ForEachChild_Lambda_742<Walk_Lambda<T, Builder_MemberSlots_Lambda>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_178d3(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Walk_Lambda::<T, Builder_MemberSlots_Lambda>::fast_call_Node_ptr_const_a8ec7((*this).f, *slot);
        }
    }
}

impl<T: Copy> ForEachChild_Lambda_742<Walk_Lambda<T, ScopeBuilder_FillMissingScopes_Lambda>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_6f5db(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Walk_Lambda::<T, ScopeBuilder_FillMissingScopes_Lambda>::fast_call_Node_ptr_const_ee0d3((*this).f, *slot);
        }
    }
}

impl<T: Copy>
    ForEachChild_Lambda_742<Walk_Lambda<T, Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda>>>
{
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_636ad(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Walk_Lambda::<T, Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda>>::fast_call_Node_ptr_const_b94d9((*this).f, *slot);
        }
    }
}

impl<T: Copy> ForEachChild_Lambda_742<Walk_Lambda<T, Mentions_Lambda>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_81c07(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Walk_Lambda::<T, Mentions_Lambda>::fast_call_Node_ptr_const_9a3c5((*this).f, *slot);
        }
    }
}

impl<T: Copy> ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2246>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_e8c2b(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Walk_Lambda::<T, SpliceMutator_Splice_Lambda_2246>::fast_call_Node_ptr_const_a08d9((*this).f, *slot);
        }
    }
}

impl<T: Copy> ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2151>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_81187(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Walk_Lambda::<T, SpliceMutator_Splice_Lambda_2151>::fast_call_Node_ptr_const_d20ef((*this).f, *slot);
        }
    }
}

impl<T: Copy> ForEachChild_Lambda_742<Walk_Lambda<T, Builder_BuildParentMap_Lambda>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_7bc59(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Walk_Lambda::<T, Builder_BuildParentMap_Lambda>::fast_call_Node_ptr_const_adc41((*this).f, *slot);
        }
    }
}

impl<T: Copy> ForEachChild_Lambda_742<Walk_Lambda<T, Anchor_Lambda>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_8fd4d(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Walk_Lambda::<T, Anchor_Lambda>::fast_call_Node_ptr_const_d3a2d((*this).f, *slot);
        }
    }
}

impl<T: Copy> ForEachChild_Lambda_742<Walk_Lambda<T, UsesPrivateNameOfEnclosingClass_Lambda>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_32133(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Walk_Lambda::<T, UsesPrivateNameOfEnclosingClass_Lambda>::fast_call_Node_ptr_const_3c54d((*this).f, *slot);
        }
    }
}

impl<T: Copy> ForEachChild_Lambda_742<Walk_Lambda<T, GeneratedKinds_Lambda>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_539c9(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Walk_Lambda::<T, GeneratedKinds_Lambda>::fast_call_Node_ptr_const_2266f((*this).f, *slot);
        }
    }
}

impl<T: Copy> ForEachChild_Lambda_742<Walk_Lambda<T, Tree_FindNode_Lambda>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_18c6b(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Walk_Lambda::<T, Tree_FindNode_Lambda>::fast_call_Node_ptr_const_22a51((*this).f, *slot);
        }
    }
}

impl<T: Copy> ForEachChild_Lambda_742<Walk_Lambda<T, SpliceMutator_Splice_Lambda_2224>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_47a39(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Walk_Lambda::<T, SpliceMutator_Splice_Lambda_2224>::fast_call_Node_ptr_const_1aac5((*this).f, *slot);
        }
    }
}

impl<T: Copy> ForEachChild_Lambda_742<Walk_Lambda<T, CountNodes_Lambda>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_222ff(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            Walk_Lambda::<T, CountNodes_Lambda>::fast_call_Node_ptr_const_87043((*this).f, *slot);
        }
    }
}

impl ForEachChild_Lambda_742<ScopeBuilder_FillMissingScopes_Lambda_call_Lambda> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_e1f8f(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            ScopeBuilder_FillMissingScopes_Lambda_call_Lambda::call((*this).f, *slot);
        }
    }
}

impl ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_161> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_24167(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            RequirementsAnalyzer_Visit_Lambda_161::call((*this).f, *slot);
        }
    }
}

impl ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_171> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_4876b(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            RequirementsAnalyzer_Visit_Lambda_171::call((*this).f, *slot);
        }
    }
}

impl ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_191> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_bfd6b(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            RequirementsAnalyzer_Visit_Lambda_191::call((*this).f, *slot);
        }
    }
}

impl ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_196> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_54528(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            RequirementsAnalyzer_Visit_Lambda_196::call((*this).f, *slot);
        }
    }
}

impl ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_204> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_ae059(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            RequirementsAnalyzer_Visit_Lambda_204::call((*this).f, *slot);
        }
    }
}

impl ForEachChild_Lambda_742<RequirementsAnalyzer_Visit_Lambda_209> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_c3fa5(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            RequirementsAnalyzer_Visit_Lambda_209::call((*this).f, *slot);
        }
    }
}

impl<T: Copy> ForEachChild_Lambda_742<ParallelWalk_Lambda_277<T>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_90c6d(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            ParallelWalk_Lambda_277::<T>::call((*this).f, *slot);
        }
    }
}

impl<T: Copy> ForEachChild_Lambda_742<ParallelWalk_Lambda_278<T>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_ptr_const_e07eb(this: *const Self, slot: *mut *mut Node) {
        if !(*slot).is_null() {
            ParallelWalk_Lambda_278::<T>::call((*this).f, *slot);
        }
    }
}

/// Pre-order traversal of the whole subtree; `f(Node*)` returns false to skip
/// the node's children.
pub unsafe fn fast_Walk_Node_ptr_Lambda_ref_752_4b7d9<F: Copy>(node: *mut Node, f: *mut GeneratedKinds_Lambda) {
    if node.is_null() {
        return;
    }
    if !GeneratedKinds_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Node_ptr_Lambda_ref_741_68ca9::<F>(
        node,
        &mut Walk_Lambda::<F, GeneratedKinds_Lambda> { f, _of: std::marker::PhantomData },
    );
}

pub unsafe fn fast_Walk_Node_ptr_Lambda_ref_752_26bfb<F: Copy>(node: *mut Node, f: *mut Anchor_Lambda) {
    if node.is_null() {
        return;
    }
    if !Anchor_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Node_ptr_Lambda_ref_741_8a21f::<F>(
        node,
        &mut Walk_Lambda::<F, Anchor_Lambda> { f, _of: std::marker::PhantomData },
    );
}

pub unsafe fn fast_Walk_Node_ptr_Lambda_ref_752_04ae7<F: Copy>(
    node: *mut Node,
    f: *mut Builder_EscapingBindings_Lambda_1173,
) {
    if node.is_null() {
        return;
    }
    if !Builder_EscapingBindings_Lambda_1173::call(f, node) {
        return;
    }
    fast_ForEachChild_Node_ptr_Lambda_ref_741_21bad::<F>(
        node,
        &mut Walk_Lambda::<F, Builder_EscapingBindings_Lambda_1173> { f, _of: std::marker::PhantomData },
    );
}

pub unsafe fn fast_Walk_Node_ptr_Lambda_ref_752_b61f1<F: Copy>(node: *mut Node, f: *mut Builder_BuildParentMap_Lambda) {
    if node.is_null() {
        return;
    }
    if !Builder_BuildParentMap_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Node_ptr_Lambda_ref_741_8b947::<F>(
        node,
        &mut Walk_Lambda::<F, Builder_BuildParentMap_Lambda> { f, _of: std::marker::PhantomData },
    );
}

pub unsafe fn fast_Walk_Node_ptr_Lambda_ref_752_55b3b<F: Copy>(
    node: *mut Node,
    f: *mut Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda>,
) {
    if node.is_null() {
        return;
    }
    if !Builder_ForEachStatementList_Lambda::<Builder_SlotOf_Lambda>::redline_call_Node_ptr_const_cfc2a(f, node) {
        return;
    }
    fast_ForEachChild_Node_ptr_Lambda_ref_741_9ec6b::<F>(
        node,
        &mut Walk_Lambda::<F, Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda>> {
            f,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn fast_Walk_Node_ptr_Lambda_ref_752_751b3<F: Copy>(
    node: *mut Node,
    f: *mut Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda>,
) {
    if node.is_null() {
        return;
    }
    if !Builder_ForEachStatementList_Lambda::<Builder_StatementSlots_Lambda>::redline_call_Node_ptr_const_87f7f(f, node)
    {
        return;
    }
    fast_ForEachChild_Node_ptr_Lambda_ref_741_23015::<F>(
        node,
        &mut Walk_Lambda::<F, Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda>> {
            f,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn fast_Walk_Node_ptr_Lambda_ref_752_3ec55<F: Copy>(
    node: *mut Node,
    f: *mut Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda>,
) {
    if node.is_null() {
        return;
    }
    if !Builder_ForEachStatementList_Lambda::<Builder_InsertionSlots_Lambda>::redline_call_Node_ptr_const_585b3(f, node)
    {
        return;
    }
    fast_ForEachChild_Node_ptr_Lambda_ref_741_c0de9::<F>(
        node,
        &mut Walk_Lambda::<F, Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda>> {
            f,
            _of: std::marker::PhantomData,
        },
    );
}

pub unsafe fn fast_Walk_Node_ptr_Lambda_ref_752_4096d<F: Copy>(node: *mut Node, f: *mut Builder_MemberSlots_Lambda) {
    if node.is_null() {
        return;
    }
    if !Builder_MemberSlots_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Node_ptr_Lambda_ref_741_dd7d1::<F>(
        node,
        &mut Walk_Lambda::<F, Builder_MemberSlots_Lambda> { f, _of: std::marker::PhantomData },
    );
}

pub unsafe fn fast_Walk_Node_ptr_Lambda_ref_752_93e71<F: Copy>(node: *mut Node, f: *mut Builder_Collect_Lambda) {
    if node.is_null() {
        return;
    }
    if !Builder_Collect_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Node_ptr_Lambda_ref_741_bf1a5::<F>(
        node,
        &mut Walk_Lambda::<F, Builder_Collect_Lambda> { f, _of: std::marker::PhantomData },
    );
}

pub unsafe fn fast_Walk_Node_ptr_Lambda_ref_752_96783<F: Copy>(
    node: *mut Node,
    f: *mut Builder_ValueExpressions_Lambda,
) {
    if node.is_null() {
        return;
    }
    if !Builder_ValueExpressions_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Node_ptr_Lambda_ref_741_43599::<F>(
        node,
        &mut Walk_Lambda::<F, Builder_ValueExpressions_Lambda> { f, _of: std::marker::PhantomData },
    );
}

pub unsafe fn fast_Walk_Node_ptr_Lambda_ref_752_7cdc9<F: Copy>(node: *mut Node, f: *mut CountNodes_Lambda) {
    if node.is_null() {
        return;
    }
    if !CountNodes_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Node_ptr_Lambda_ref_741_84e07::<F>(
        node,
        &mut Walk_Lambda::<F, CountNodes_Lambda> { f, _of: std::marker::PhantomData },
    );
}

pub unsafe fn fast_Walk_Node_ptr_Lambda_ref_752_2c8ff<F: Copy>(
    node: *mut Node,
    f: *mut ScopeBuilder_FillMissingScopes_Lambda,
) {
    if node.is_null() {
        return;
    }
    if !ScopeBuilder_FillMissingScopes_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Node_ptr_Lambda_ref_741_ceecb::<F>(
        node,
        &mut Walk_Lambda::<F, ScopeBuilder_FillMissingScopes_Lambda> { f, _of: std::marker::PhantomData },
    );
}

pub unsafe fn fast_Walk_Node_ptr_Lambda_ref_752_dbb6d<F: Copy>(node: *mut Node, f: *mut Tree_FindNode_Lambda) {
    if node.is_null() {
        return;
    }
    if !Tree_FindNode_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Node_ptr_Lambda_ref_741_9297b::<F>(
        node,
        &mut Walk_Lambda::<F, Tree_FindNode_Lambda> { f, _of: std::marker::PhantomData },
    );
}

pub unsafe fn fast_Walk_Node_ptr_Lambda_ref_752_8550d<F: Copy>(node: *mut Node, f: *mut Mentions_Lambda) {
    if node.is_null() {
        return;
    }
    if !Mentions_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Node_ptr_Lambda_ref_741_4206d::<F>(
        node,
        &mut Walk_Lambda::<F, Mentions_Lambda> { f, _of: std::marker::PhantomData },
    );
}

pub unsafe fn fast_Walk_Node_ptr_Lambda_ref_752_76d79<F: Copy>(
    node: *mut Node,
    f: *mut SpliceMutator_Splice_Lambda_2151,
) {
    if node.is_null() {
        return;
    }
    if !SpliceMutator_Splice_Lambda_2151::call(f, node) {
        return;
    }
    fast_ForEachChild_Node_ptr_Lambda_ref_741_ed577::<F>(
        node,
        &mut Walk_Lambda::<F, SpliceMutator_Splice_Lambda_2151> { f, _of: std::marker::PhantomData },
    );
}

pub unsafe fn fast_Walk_Node_ptr_Lambda_ref_752_24c51<F: Copy>(
    node: *mut Node,
    f: *mut SpliceMutator_Splice_Lambda_2158,
) {
    if node.is_null() {
        return;
    }
    if !SpliceMutator_Splice_Lambda_2158::call(f, node) {
        return;
    }
    fast_ForEachChild_Node_ptr_Lambda_ref_741_5b3ef::<F>(
        node,
        &mut Walk_Lambda::<F, SpliceMutator_Splice_Lambda_2158> { f, _of: std::marker::PhantomData },
    );
}

pub unsafe fn fast_Walk_Node_ptr_Lambda_ref_752_51453<F: Copy>(
    node: *mut Node,
    f: *mut SpliceMutator_Splice_Lambda_2199,
) {
    if node.is_null() {
        return;
    }
    if !SpliceMutator_Splice_Lambda_2199::call(f, node) {
        return;
    }
    fast_ForEachChild_Node_ptr_Lambda_ref_741_ed12b::<F>(
        node,
        &mut Walk_Lambda::<F, SpliceMutator_Splice_Lambda_2199> { f, _of: std::marker::PhantomData },
    );
}

pub unsafe fn fast_Walk_Node_ptr_Lambda_ref_752_2a0e5<F: Copy>(
    node: *mut Node,
    f: *mut SpliceMutator_Splice_Lambda_2224,
) {
    if node.is_null() {
        return;
    }
    if !SpliceMutator_Splice_Lambda_2224::call(f, node) {
        return;
    }
    fast_ForEachChild_Node_ptr_Lambda_ref_741_5ebe7::<F>(
        node,
        &mut Walk_Lambda::<F, SpliceMutator_Splice_Lambda_2224> { f, _of: std::marker::PhantomData },
    );
}

pub unsafe fn fast_Walk_Node_ptr_Lambda_ref_752_fefed<F: Copy>(
    node: *mut Node,
    f: *mut SpliceMutator_Splice_Lambda_2246,
) {
    if node.is_null() {
        return;
    }
    if !SpliceMutator_Splice_Lambda_2246::call(f, node) {
        return;
    }
    fast_ForEachChild_Node_ptr_Lambda_ref_741_21681::<F>(
        node,
        &mut Walk_Lambda::<F, SpliceMutator_Splice_Lambda_2246> { f, _of: std::marker::PhantomData },
    );
}

pub unsafe fn fast_Walk_Node_ptr_Lambda_ref_752_80377<F: Copy>(
    node: *mut Node,
    f: *mut UsesPrivateNameOfEnclosingClass_Lambda,
) {
    if node.is_null() {
        return;
    }
    if !UsesPrivateNameOfEnclosingClass_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Node_ptr_Lambda_ref_741_02c3d::<F>(
        node,
        &mut Walk_Lambda::<F, UsesPrivateNameOfEnclosingClass_Lambda> { f, _of: std::marker::PhantomData },
    );
}

pub unsafe fn fast_Walk_Node_ptr_Lambda_ref_752_cd259<F: Copy>(node: *mut Node, f: *mut Uses_Lambda) {
    if node.is_null() {
        return;
    }
    if !Uses_Lambda::call(f, node) {
        return;
    }
    fast_ForEachChild_Node_ptr_Lambda_ref_741_50885::<F>(
        node,
        &mut Walk_Lambda::<F, Uses_Lambda> { f, _of: std::marker::PhantomData },
    );
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct Walk_Lambda<F, T> {
    pub f: *mut T,
    pub _of: std::marker::PhantomData<F>,
}

pub type fast_Walk_Lambda_Lambda_759_07b6a = Walk_Lambda<
    Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda>,
    Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda>,
>;

pub type fast_Walk_Lambda_ref_Lambda_759_8cfbe = Walk_Lambda<
    *mut Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda>,
    Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda>,
>;

pub type fast_Walk_Lambda_ref_Lambda_759_e4171 = Walk_Lambda<
    *mut Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda>,
    Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda>,
>;

pub type fast_Walk_Lambda_Lambda_759_7a138 = Walk_Lambda<
    Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda>,
    Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda>,
>;

pub type fast_Walk_Lambda_ref_Lambda_759_ec891 = Walk_Lambda<
    *mut Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda>,
    Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda>,
>;

pub type fast_Walk_Lambda_Lambda_759_37c59 = Walk_Lambda<
    Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda>,
    Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda>,
>;

impl<F: Copy> Walk_Lambda<F, GeneratedKinds_Lambda> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_const_2266f(this: *const Self, child: *mut Node) {
        fast_Walk_Node_ptr_Lambda_ref_752_4b7d9::<*mut GeneratedKinds_Lambda>(child, (*this).f);
    }
}

impl<F: Copy> Walk_Lambda<F, Anchor_Lambda> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_const_d3a2d(this: *const Self, child: *mut Node) {
        fast_Walk_Node_ptr_Lambda_ref_752_26bfb::<*mut Anchor_Lambda>(child, (*this).f);
    }
}

impl<F: Copy> Walk_Lambda<F, Builder_EscapingBindings_Lambda_1173> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_const_f7877(this: *const Self, child: *mut Node) {
        fast_Walk_Node_ptr_Lambda_ref_752_04ae7::<*mut Builder_EscapingBindings_Lambda_1173>(child, (*this).f);
    }
}

impl<F: Copy> Walk_Lambda<F, Builder_BuildParentMap_Lambda> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_const_adc41(this: *const Self, child: *mut Node) {
        fast_Walk_Node_ptr_Lambda_ref_752_b61f1::<*mut Builder_BuildParentMap_Lambda>(child, (*this).f);
    }
}

impl<F: Copy> Walk_Lambda<F, Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_const_15f55(this: *const Self, child: *mut Node) {
        fast_Walk_Node_ptr_Lambda_ref_752_55b3b::<*mut Builder_ForEachStatementList_Lambda<Builder_SlotOf_Lambda>>(
            child,
            (*this).f,
        );
    }
}

impl<F: Copy> Walk_Lambda<F, Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_const_33cad(this: *const Self, child: *mut Node) {
        fast_Walk_Node_ptr_Lambda_ref_752_751b3::<
            *mut Builder_ForEachStatementList_Lambda<Builder_StatementSlots_Lambda>,
        >(child, (*this).f);
    }
}

impl<F: Copy> Walk_Lambda<F, Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda>> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_const_b94d9(this: *const Self, child: *mut Node) {
        fast_Walk_Node_ptr_Lambda_ref_752_3ec55::<
            *mut Builder_ForEachStatementList_Lambda<Builder_InsertionSlots_Lambda>,
        >(child, (*this).f);
    }
}

impl<F: Copy> Walk_Lambda<F, Builder_MemberSlots_Lambda> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_const_a8ec7(this: *const Self, child: *mut Node) {
        fast_Walk_Node_ptr_Lambda_ref_752_4096d::<*mut Builder_MemberSlots_Lambda>(child, (*this).f);
    }
}

impl<F: Copy> Walk_Lambda<F, Builder_Collect_Lambda> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_const_5a7f1(this: *const Self, child: *mut Node) {
        fast_Walk_Node_ptr_Lambda_ref_752_93e71::<*mut Builder_Collect_Lambda>(child, (*this).f);
    }
}

impl<F: Copy> Walk_Lambda<F, Builder_ValueExpressions_Lambda> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_const_cb955(this: *const Self, child: *mut Node) {
        fast_Walk_Node_ptr_Lambda_ref_752_96783::<*mut Builder_ValueExpressions_Lambda>(child, (*this).f);
    }
}

impl<F: Copy> Walk_Lambda<F, CountNodes_Lambda> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_const_87043(this: *const Self, child: *mut Node) {
        fast_Walk_Node_ptr_Lambda_ref_752_7cdc9::<*mut CountNodes_Lambda>(child, (*this).f);
    }
}

impl<F: Copy> Walk_Lambda<F, ScopeBuilder_FillMissingScopes_Lambda> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_const_ee0d3(this: *const Self, child: *mut Node) {
        fast_Walk_Node_ptr_Lambda_ref_752_2c8ff::<*mut ScopeBuilder_FillMissingScopes_Lambda>(child, (*this).f);
    }
}

impl<F: Copy> Walk_Lambda<F, Tree_FindNode_Lambda> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_const_22a51(this: *const Self, child: *mut Node) {
        fast_Walk_Node_ptr_Lambda_ref_752_dbb6d::<*mut Tree_FindNode_Lambda>(child, (*this).f);
    }
}

impl<F: Copy> Walk_Lambda<F, Mentions_Lambda> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_const_9a3c5(this: *const Self, child: *mut Node) {
        fast_Walk_Node_ptr_Lambda_ref_752_8550d::<*mut Mentions_Lambda>(child, (*this).f);
    }
}

impl<F: Copy> Walk_Lambda<F, SpliceMutator_Splice_Lambda_2151> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_const_d20ef(this: *const Self, child: *mut Node) {
        fast_Walk_Node_ptr_Lambda_ref_752_76d79::<*mut SpliceMutator_Splice_Lambda_2151>(child, (*this).f);
    }
}

impl<F: Copy> Walk_Lambda<F, SpliceMutator_Splice_Lambda_2158> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_const_a2269(this: *const Self, child: *mut Node) {
        fast_Walk_Node_ptr_Lambda_ref_752_24c51::<*mut SpliceMutator_Splice_Lambda_2158>(child, (*this).f);
    }
}

impl<F: Copy> Walk_Lambda<F, SpliceMutator_Splice_Lambda_2199> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_const_479bf(this: *const Self, child: *mut Node) {
        fast_Walk_Node_ptr_Lambda_ref_752_51453::<*mut SpliceMutator_Splice_Lambda_2199>(child, (*this).f);
    }
}

impl<F: Copy> Walk_Lambda<F, SpliceMutator_Splice_Lambda_2224> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_const_1aac5(this: *const Self, child: *mut Node) {
        fast_Walk_Node_ptr_Lambda_ref_752_2a0e5::<*mut SpliceMutator_Splice_Lambda_2224>(child, (*this).f);
    }
}

impl<F: Copy> Walk_Lambda<F, SpliceMutator_Splice_Lambda_2246> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_const_a08d9(this: *const Self, child: *mut Node) {
        fast_Walk_Node_ptr_Lambda_ref_752_fefed::<*mut SpliceMutator_Splice_Lambda_2246>(child, (*this).f);
    }
}

impl<F: Copy> Walk_Lambda<F, UsesPrivateNameOfEnclosingClass_Lambda> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_const_3c54d(this: *const Self, child: *mut Node) {
        fast_Walk_Node_ptr_Lambda_ref_752_80377::<*mut UsesPrivateNameOfEnclosingClass_Lambda>(child, (*this).f);
    }
}

impl<F: Copy> Walk_Lambda<F, Uses_Lambda> {
    #[inline]
    pub unsafe fn fast_call_Node_ptr_const_50959(this: *const Self, child: *mut Node) {
        fast_Walk_Node_ptr_Lambda_ref_752_cd259::<*mut Uses_Lambda>(child, (*this).f);
    }
}
